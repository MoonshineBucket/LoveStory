//! Embed the application's original heart icon in a Windows resource.
use std::{env, fs, path::PathBuf, process::Command};

fn w(v: &mut Vec<u8>, n: u16) {
    v.extend(n.to_le_bytes());
}
fn d(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_le_bytes());
}
fn align(v: &mut Vec<u8>) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
}
fn entry(out: &mut Vec<u8>, ty: u16, id: u16, buf: &[u8]) {
    d(out, buf.len() as u32);
    d(out, 32);
    w(out, 0xffff);
    w(out, ty);
    w(out, 0xffff);
    w(out, id);
    d(out, 0);
    w(out, if ty == 0 { 0 } else { 0x1030 });
    w(out, 0);
    d(out, 0);
    d(out, 0);
    out.extend(buf);
    align(out);
}
fn heart(x: f32, y: f32) -> bool {
    let q = x * x + y * y - 1.;
    q * q * q < x * x * y * y * y
}
fn icon_image(n: usize) -> Vec<u8> {
    let mut b = Vec::new();
    d(&mut b, 40);
    d(&mut b, n as u32);
    d(&mut b, 2 * n as u32);
    w(&mut b, 1);
    w(&mut b, 32);
    d(&mut b, 0);
    d(&mut b, (n * n * 4) as u32);
    for _ in 0..4 {
        d(&mut b, 0);
    }
    let stride = ((n + 31) / 32) * 4;
    let mut mask = vec![0u8; n * stride];
    for y in 0..n {
        for x in 0..n {
            let u = (x as f32 + 0.5) / n as f32 * 2. - 1.;
            let v = (y as f32 + 0.5) / n as f32 * 2. - 1.;
            let q = (u.abs() - 0.72).max(0.);
            let w = (v.abs() - 0.72).max(0.);
            let inside = q * q + w * w <= 0.28f32.powi(2);
            if !inside {
                mask[y * stride + x / 8] |= 0x80 >> (x % 8);
            }
            let mut c = if u * u + v * v < 0.76 {
                [40, 35, 67]
            } else {
                [24, 24, 51]
            };
            if heart(u / 0.61, (v + 0.105) / 0.67) {
                c = if u + 0.41 * v > 0.54 {
                    [222, 120, 152]
                } else if u + 0.21 * v < -0.07 {
                    [252, 188, 183]
                } else {
                    [244, 151, 171]
                };
            }
            for (sx, sy) in [(-0.74, 0.41), (0.72, 0.32), (0.46, 0.78)] {
                if (u - sx).abs() + (v - sy).abs() < 0.105 {
                    c = [251, 221, 167];
                }
            }
            b.extend([c[2], c[1], c[0], if inside { 255 } else { 0 }]);
        }
    }
    b.extend(mask);
    b
}
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let target = env::var("TARGET").unwrap();
    if !target.contains("windows") {
        return;
    }
    let o = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut r = Vec::new();
    entry(&mut r, 0, 0, &[]);
    let mut g = Vec::new();
    w(&mut g, 0);
    w(&mut g, 1);
    w(&mut g, 3);
    for (i, n) in [16usize, 32, 64].into_iter().enumerate() {
        let img = icon_image(n);
        g.extend([n as u8, n as u8, 0, 0]);
        w(&mut g, 1);
        w(&mut g, 32);
        d(&mut g, img.len() as u32);
        w(&mut g, (i + 1) as u16);
        entry(&mut r, 3, (i + 1) as u16, &img);
    }
    entry(&mut r, 14, 101, &g);
    let f = o.join("love-icon.res");
    fs::write(&f, r).unwrap();
    if target.ends_with("msvc") {
        println!("cargo:rustc-link-arg={}", f.display());
        return;
    }
    let obj = o.join("love-icon.o");
    for t in env::var("WINDRES")
        .ok()
        .into_iter()
        .chain(["x86_64-w64-mingw32-windres".into(), "windres".into()])
    {
        if Command::new(t)
            .args(["-J", "res", "-O", "coff", "-i"])
            .arg(&f)
            .arg("-o")
            .arg(&obj)
            .status()
            .is_ok_and(|s| s.success())
        {
            println!("cargo:rustc-link-arg={}", obj.display());
            return;
        }
    }
    println!("cargo:warning=windres not installed; using default Windows icon.");
}
