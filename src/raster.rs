//! Perspective, near-plane clipping, per-pixel depth, atmospheric fog and depth-tested light.
use crate::{
    spatial::{mix, project, rgb, scale, v, Camera, Rgb, Rng, F, NEAR, V},
    world::World,
    H, W,
};
use std::f32::consts::TAU;

pub struct Raster {
    z: Vec<f32>,
    stars: Vec<(V, f32)>,
    specks: Vec<(V, f32)>,
    sky: u32,
}
impl Raster {
    pub fn new() -> Self {
        let mut rng = Rng(0xaf36c5dd);
        let stars = (0..235)
            .map(|_| {
                let a = rng.unit() * TAU;
                let y = rng.span(0.1, 0.93);
                let r = (1. - y * y).sqrt();
                (v(a.cos() * r, y, a.sin() * r), rng.unit())
            })
            .collect();
        let specks = (0..285)
            .map(|_| {
                (
                    v(
                        rng.span(-76., 76.),
                        rng.span(0.32, 3.8),
                        rng.span(-102., 91.),
                    ),
                    rng.unit(),
                )
            })
            .collect();
        Self {
            z: vec![0.; W * H],
            stars,
            specks,
            sky: 0,
        }
    }
    fn sky(&mut self, buf: &mut [u32], cam: Camera, seconds: f32, chapter: u8) {
        let dusk = (chapter.min(6) as f32) / 6.;
        let night = mix([19, 25, 61], [27, 27, 64], dusk);
        let edge = mix([172, 118, 156], [212, 131, 152], dusk);
        let horizon = H as f32 * 0.5 - F * cam.pitch.tan();
        for y in 0..H {
            let h = ((horizon - y as f32) / 310.).clamp(0., 1.);
            let row = mix(edge, night, h.powf(0.52));
            buf[y * W..(y + 1) * W].fill(rgb(row));
        }
        self.sky = rgb(edge);
        // A soft violet ribbon of distant clouds sits above the terrain horizon.
        for i in 0..18 {
            let th = i as f32 * TAU / 18.;
            let s = (i * 17 % 11) as f32;
            let direction = v(th.sin(), 0.102 + 0.009 * s, th.cos());
            if let Some((x, y, d)) = project(cam.tr_dir(direction)) {
                let n = 1.0 + d * 0.13;
                oval(buf, x, y, 125. * n, 8.0 + 1.5 * s, [236, 162, 183], 0.07);
                oval(
                    buf,
                    x + 53.,
                    y - 7.,
                    98.,
                    5.3 + 0.67 * s,
                    [246, 188, 198],
                    0.055,
                );
            }
        }
        for &(s, p) in &self.stars {
            if let Some((x, y, _)) = project(cam.tr_dir(s)) {
                if y >= horizon - 24. {
                    continue;
                }
                let c = 0.36 + p * 0.33 + 0.16 * (seconds * 0.8 + p * 38.).cos();
                if p > 0.90 {
                    oval(buf, x, y, 4., 4., [223, 215, 255], c * 0.35);
                }
                self.dot(buf, x, y, 1., [243, 230, 255], c, 0.);
            }
        }
        // The moon is fixed in world-space: turning the camera moves it across the sky.
        if let Some((x, y, _)) = project(cam.tr_dir(v(-0.31, 0.33, -0.73))) {
            oval(buf, x, y, 84., 84., [254, 196, 207], 0.12);
            oval(buf, x, y, 52., 52., [249, 215, 229], 0.16);
            disk(buf, x, y, 32., [255, 223, 203]);
            oval(buf, x - 8., y + 6., 11., 8., [212, 165, 176], 0.21);
            oval(buf, x + 8., y - 10., 10., 7., [211, 165, 175], 0.14);
            oval(buf, x + 13., y + 9., 7., 5., [216, 170, 176], 0.19);
        }
    }
    pub fn view(
        &mut self,
        buf: &mut [u32],
        world: &World,
        cam: Camera,
        seconds: f32,
        chapter: u8,
        bridge: bool,
    ) {
        self.z.fill(0.);
        self.sky(buf, cam, seconds, chapter);
        let fog = mix([147, 112, 151], [179, 117, 146], chapter as f32 / 6.);
        for m in &world.meshes {
            if m.closed_gate && bridge {
                continue;
            }
            let at = cam.tr(m.anchor);
            if at.z + m.radius < NEAR
                || at.z - m.radius > 164.
                || at.x.abs() - m.radius > (at.z + m.radius) * 0.91
                || at.y.abs() - m.radius > (at.z + m.radius) * 0.61
            {
                continue;
            }
            let haze = (((m.anchor - cam.p).len() - 22.) / 123.)
                .clamp(0., 0.94)
                .powf(1.6);
            for q in &m.tris {
                let a = cam.tr(q.a);
                let b = cam.tr(q.b);
                let c = cam.tr(q.c);
                let col = rgb(mix(q.tone, fog, haze));
                if a.z >= NEAR && b.z >= NEAR && c.z >= NEAR {
                    self.tri(buf, [a, b, c], col);
                } else if a.z >= NEAR || b.z >= NEAR || c.z >= NEAR {
                    self.clip(buf, [a, b, c], col);
                }
            }
        }
        for l in &world.lights {
            if let Some((x, y, d)) = cam.project(l.p) {
                if d < 0.0105 {
                    continue;
                }
                let m = (l.size * F * d).clamp(3., 43.);
                let wave = (seconds * 2.35 + l.p.x * 0.94 + l.p.z * 0.75).sin();
                self.glow(buf, x, y, m, l.tone, 0.225 + 0.036 * wave, d * 1.065);
            }
        }
        for &(p, seed) in &self.specks {
            let r = 0.25 + seed * 0.95;
            let d = v(
                p.x + (seconds * r + seed * 84.).sin() * 0.79,
                p.y + 0.23 * (seconds * 0.83 + seed * 61.).sin(),
                p.z + 0.43 * (seconds * (1.9 - r) + seed * 52.).cos(),
            );
            if let Some((x, y, iz)) = cam.project(d) {
                if iz < 0.021 || iz > 0.83 {
                    continue;
                }
                let a = (0.50 + 0.43 * (seconds * r + seed * 100.).cos())
                    * (0.78 + chapter as f32 * 0.036);
                let r = (1.15 + iz * 3.).clamp(1.2, 3.4);
                self.dot(
                    buf,
                    x,
                    y,
                    r,
                    if seed > 0.65 {
                        [255, 203, 221]
                    } else {
                        [244, 219, 168]
                    },
                    a,
                    iz,
                );
            }
        }
        // Moving points on the canal: parallel glints follow water rather than the camera.
        for k in 0..230 {
            let p = k as f32;
            let x =
                ((p * 17.863 + seconds * (0.37 + p.rem_euclid(5.) * 0.076)).rem_euclid(178.)) - 89.;
            let z = (p * 7.327).rem_euclid(11.9) - 5.95;
            if let Some((x, y, d)) = cam.project(v(x, -0.298, z)) {
                if d < 0.016 || d > 1.8 {
                    continue;
                }
                let a = 0.09 + 0.28 * (seconds * 0.47 + p).sin().max(0.);
                for ux in -4i32..=4 {
                    self.dot(
                        buf,
                        x + ux as f32,
                        y,
                        0.59,
                        [141, 156, 217],
                        a * (1. - ux.abs() as f32 / 6.),
                        d,
                    );
                }
            }
        }
    }
    fn clip(&mut self, buf: &mut [u32], input: [V; 3], col: u32) {
        let mut out = [v(0., 0., 0.); 4];
        let mut k = 0;
        let mut last = input[2];
        for p in input {
            if (p.z >= NEAR) != (last.z >= NEAR) {
                let u = (NEAR - last.z) / (p.z - last.z);
                let t = last + (p - last) * u;
                out[k] = v(t.x, t.y, NEAR);
                k += 1;
            }
            if p.z >= NEAR {
                out[k] = p;
                k += 1;
            }
            last = p;
        }
        if k >= 3 {
            self.tri(buf, [out[0], out[1], out[2]], col);
        }
        if k == 4 {
            self.tri(buf, [out[0], out[2], out[3]], col);
        }
    }
    fn tri(&mut self, buf: &mut [u32], p: [V; 3], col: u32) {
        let a = project(p[0]).unwrap();
        let b = project(p[1]).unwrap();
        let c = project(p[2]).unwrap();
        let minx = a.0.min(b.0).min(c.0).floor().max(0.) as usize;
        let maxx = a.0.max(b.0).max(c.0).ceil().min((W - 1) as f32) as usize;
        let miny = a.1.min(b.1).min(c.1).floor().max(0.) as usize;
        let maxy = a.1.max(b.1).max(c.1).ceil().min((H - 1) as f32) as usize;
        if minx > maxx || miny > maxy || minx >= W || miny >= H {
            return;
        }
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if area.abs() < 0.040 {
            return;
        }
        let r = 1. / area;
        let (s0, s1) = ((b.1 - c.1) * r, (c.1 - a.1) * r);
        let (t0, t1) = ((c.0 - b.0) * r, (a.0 - c.0) * r);
        for y in miny..=maxy {
            let fy = y as f32 + 0.5;
            let fx = minx as f32 + 0.5;
            let mut a0 = s0 * (fx - b.0) + t0 * (fy - b.1);
            let mut a1 = s1 * (fx - c.0) + t1 * (fy - c.1);
            let q = y * W;
            for x in minx..=maxx {
                if a0 >= -0.00005 && a1 >= -0.00005 && a0 + a1 <= 1.00005 {
                    let z = c.2 + a0 * (a.2 - c.2) + a1 * (b.2 - c.2);
                    if z > self.z[q + x] {
                        self.z[q + x] = z;
                        buf[q + x] = col;
                    }
                }
                a0 += s0;
                a1 += s1;
            }
        }
    }
    fn dot(&self, buf: &mut [u32], x: f32, y: f32, r: f32, c: Rgb, a: f32, iz: f32) {
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        let sz = r.ceil() as i32;
        for j in -sz..=sz {
            for i in -sz..=sz {
                if i * i + j * j > sz * sz {
                    continue;
                }
                let (u, w) = (x0 + i, y0 + j);
                if u < 0 || w < 0 || u >= W as i32 || w >= H as i32 {
                    continue;
                }
                let k = w as usize * W + u as usize;
                if iz > 0. && self.z[k] > iz {
                    continue;
                }
                let fall = 1. - (i * i + j * j) as f32 / (sz * sz + 1) as f32;
                buf[k] = blend(buf[k], c, a * fall);
            }
        }
    }
    fn glow(&self, buf: &mut [u32], x: f32, y: f32, r: f32, c: Rgb, a: f32, iz: f32) {
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        if x0 >= 0
            && y0 >= 0
            && x0 < W as i32
            && y0 < H as i32
            && self.z[y0 as usize * W + x0 as usize] > iz * 1.07
        {
            return;
        }
        for j in y0 - r as i32..=y0 + r as i32 {
            for i in x0 - r as i32..=x0 + r as i32 {
                if i < 0 || j < 0 || i >= W as i32 || j >= H as i32 {
                    continue;
                }
                let d = ((i as f32 - x).powi(2) + (j as f32 - y).powi(2)) / (r * r);
                if d >= 1. {
                    continue;
                }
                let k = j as usize * W + i as usize;
                if self.z[k] > iz * 1.125 {
                    continue;
                }
                let level = a * (1. - d).powi(3);
                buf[k] = blend(buf[k], scale(c, 1.12), level);
            }
        }
    }
}
pub fn blend(px: u32, c: Rgb, a: f32) -> u32 {
    let f = (a.clamp(0., 1.) * 255.) as u32;
    blend8(px, c, f)
}
pub fn blend8(px: u32, c: Rgb, f: u32) -> u32 {
    let u = 255 - f;
    let r = (((px >> 16) & 255) * u + c[0] as u32 * f + 127) / 255;
    let g = (((px >> 8) & 255) * u + c[1] as u32 * f + 127) / 255;
    let b = ((px & 255) * u + c[2] as u32 * f + 127) / 255;
    (r << 16) | (g << 8) | b
}
fn oval(buf: &mut [u32], cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb, alpha: f32) {
    let miny = (cy - ry).floor().max(0.) as usize;
    let maxy = (cy + ry).ceil().min(H as f32 - 1.) as usize;
    let minx = (cx - rx).floor().max(0.) as usize;
    let maxx = (cx + rx).ceil().min(W as f32 - 1.) as usize;
    for y in miny..=maxy {
        for x in minx..=maxx {
            let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
            if d < 1. {
                buf[y * W + x] = blend(buf[y * W + x], c, alpha * (1. - d).powi(2));
            }
        }
    }
}
fn disk(buf: &mut [u32], cx: f32, cy: f32, rx: f32, c: Rgb) {
    let miny = (cy - rx).floor().max(0.) as usize;
    let maxy = (cy + rx).ceil().min(H as f32 - 1.) as usize;
    let minx = (cx - rx).floor().max(0.) as usize;
    let maxx = (cx + rx).ceil().min(W as f32 - 1.) as usize;
    for y in miny..=maxy {
        for x in minx..=maxx {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d < rx {
                buf[y * W + x] = blend(buf[y * W + x], c, ((rx - d) * 0.71).min(1.));
            }
        }
    }
}
