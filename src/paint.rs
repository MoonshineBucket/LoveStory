//! Portable Russian/English alpha atlas and compact, resolution-independent UI primitives.
use crate::{
    raster::{blend, blend8},
    spatial::{rgb, Rgb},
    H, W,
};
static ATLAS: &[u8] = include_bytes!("../assets/ui.atlas");
pub const SMALL: usize = 0;
pub const BODY: usize = 1;
pub const LABEL: usize = 2;
pub const HEADING: usize = 3;
pub const HERO: usize = 4;
pub const TINY: usize = 5;

fn le16(a: usize) -> usize {
    u16::from_le_bytes([ATLAS[a], ATLAS[a + 1]]) as usize
}
fn le32(a: usize) -> usize {
    u32::from_le_bytes(ATLAS[a..a + 4].try_into().unwrap()) as usize
}
pub fn height(f: usize) -> i32 {
    le16(le32(4 + f * 4) + 2) as i32
}
#[derive(Clone, Copy)]
struct Glyph {
    off: usize,
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    advance: i32,
}
fn glyph(f: usize, ch: char) -> Option<Glyph> {
    let base = le32(4 + f * 4);
    let mut lo = 0;
    let mut hi = le16(base);
    let target = ch as usize;
    while lo < hi {
        let mid = (lo + hi) / 2;
        let a = base + 4 + mid * 12;
        match le16(a).cmp(&target) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => {
                return Some(Glyph {
                    off: le32(a + 2),
                    w: ATLAS[a + 6] as i32,
                    h: ATLAS[a + 7] as i32,
                    x: ATLAS[a + 8] as i8 as i32,
                    y: ATLAS[a + 9] as i8 as i32,
                    advance: ATLAS[a + 10] as i32,
                })
            }
        }
    }
    None
}
pub fn measure(f: usize, s: &str) -> i32 {
    s.chars()
        .map(|ch| {
            glyph(f, ch)
                .or_else(|| glyph(f, '?'))
                .map_or(0, |g| g.advance)
        })
        .sum()
}
pub struct Canvas<'a> {
    pub p: &'a mut [u32],
}
impl Canvas<'_> {
    pub fn shade(&mut self, c: Rgb, alpha: f32) {
        for p in self.p.iter_mut() {
            *p = blend(*p, c, alpha);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: f32) {
        let xa = x.max(0).min(W as i32) as usize;
        let xb = (x + w).max(0).min(W as i32) as usize;
        let ya = y.max(0).min(H as i32) as usize;
        let yb = (y + h).max(0).min(H as i32) as usize;
        if xb <= xa || yb <= ya {
            return;
        }
        for yy in ya..yb {
            let row = &mut self.p[yy * W + xa..yy * W + xb];
            if a >= 0.999 {
                row.fill(rgb(c));
            } else {
                for p in row.iter_mut() {
                    *p = blend(*p, c, a);
                }
            }
        }
    }
    pub fn round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, c: Rgb, a: f32) {
        for u in 0..h {
            let d = (r - u.min(h - u - 1)).max(0);
            let indent = if d > 0 {
                r - ((r * r - d * d).max(0) as f32).sqrt().floor() as i32
            } else {
                0
            };
            self.rect(x + indent, y + u, w - 2 * indent, 1, c, a);
        }
    }
    pub fn card(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.round(x - 2, y + 5, w + 4, h + 1, 19, [5, 9, 21], 0.46);
        self.round(x, y, w, h, 17, [124, 116, 153], 0.72);
        self.round(x + 1, y + 1, w - 2, h - 2, 16, [21, 24, 44], 0.963);
    }
    pub fn circle(&mut self, x: i32, y: i32, r: i32, c: Rgb, a: f32) {
        for j in -r..=r {
            let l = ((r * r - j * j) as f32).sqrt() as i32;
            self.rect(x - l, y + j, l * 2 + 1, 1, c, a);
        }
    }
    pub fn line(&mut self, mut x: i32, mut y: i32, x2: i32, y2: i32, c: Rgb, a: f32) {
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let dy = -(y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.rect(x, y, 1, 1, c, a);
            if x == x2 && y == y2 {
                break;
            }
            let q = 2 * err;
            if q >= dy {
                err += dy;
                x += sx;
            }
            if q <= dx {
                err += dx;
                y += sy;
            }
        }
    }
    pub fn text(&mut self, f: usize, mut x: i32, y: i32, s: &str, c: Rgb) {
        for ch in s.chars() {
            let Some(g) = glyph(f, ch).or_else(|| glyph(f, '?')) else {
                continue;
            };
            let a = x + g.x;
            let b = y + g.y;
            for j in 0..g.h {
                for i in 0..g.w {
                    let (u, w) = (a + i, b + j);
                    if u < 0 || w < 0 || u >= W as i32 || w >= H as i32 {
                        continue;
                    }
                    let alpha = ATLAS[g.off + (j * g.w + i) as usize] as u32;
                    if alpha > 0 {
                        let k = w as usize * W + u as usize;
                        self.p[k] = blend8(self.p[k], c, alpha);
                    }
                }
            }
            x += g.advance;
        }
    }
    pub fn center(&mut self, f: usize, x: i32, y: i32, s: &str, c: Rgb) {
        self.text(f, x - measure(f, s) / 2, y, s, c);
    }
    pub fn wrap(&mut self, f: usize, x: i32, mut y: i32, max: i32, s: &str, c: Rgb) -> i32 {
        for para in s.split('\n') {
            let mut a = String::new();
            for p in para.split_whitespace() {
                if !a.is_empty() && measure(f, &a) + measure(f, p) + measure(f, " ") > max {
                    self.text(f, x, y, &a, c);
                    y += height(f);
                    a.clear();
                }
                if !a.is_empty() {
                    a.push(' ');
                }
                a.push_str(p);
            }
            self.text(f, x, y, &a, c);
            y += height(f);
        }
        y
    }
}
