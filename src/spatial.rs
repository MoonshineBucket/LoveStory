//! Tiny vector and perspective camera types shared by movement, rasterization, and HUD.
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default)]
pub struct V {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v(x: f32, y: f32, z: f32) -> V {
    V { x, y, z }
}
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        v(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        v(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, t: f32) -> V {
        v(self.x * t, self.y * t, self.z * t)
    }
}
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn cross(self, b: V) -> V {
        v(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V {
        self * (1. / self.len().max(0.00001))
    }
    pub fn dist(self, b: V) -> f32 {
        (self - b).len()
    }
    pub fn flat(self, b: V) -> f32 {
        ((self.x - b.x).powi(2) + (self.z - b.z).powi(2)).sqrt()
    }
}
pub type Rgb = [u8; 3];
pub fn rgb(c: Rgb) -> u32 {
    ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t + 0.5) as u8)
}
pub fn scale(c: Rgb, k: f32) -> Rgb {
    c.map(|a| (a as f32 * k).clamp(0., 255.) as u8)
}
pub struct Rng(pub u32);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16_777_216.
    }
    pub fn span(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}
#[derive(Clone, Copy)]
pub struct Camera {
    pub p: V,
    pub yaw: f32,
    pub pitch: f32,
    sy: f32,
    cy: f32,
    sp: f32,
    cp: f32,
}
impl Camera {
    pub fn new(p: V, yaw: f32, pitch: f32) -> Self {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        Self {
            p,
            yaw,
            pitch,
            sy,
            cy,
            sp,
            cp,
        }
    }
    pub fn tr_dir(self, d: V) -> V {
        let dep = d.x * self.sy - d.z * self.cy;
        v(
            d.x * self.cy + d.z * self.sy,
            d.y * self.cp + dep * self.sp,
            dep * self.cp - d.y * self.sp,
        )
    }
    pub fn tr(self, p: V) -> V {
        self.tr_dir(p - self.p)
    }
    pub fn project(self, p: V) -> Option<(f32, f32, f32)> {
        project(self.tr(p))
    }
}
pub const F: f32 = 597.;
pub const NEAR: f32 = 0.16;
pub fn project(p: V) -> Option<(f32, f32, f32)> {
    if p.z < NEAR {
        return None;
    }
    let iz = 1. / p.z;
    Some((
        crate::W as f32 * 0.5 + F * p.x * iz,
        crate::H as f32 * 0.5 - F * p.y * iz,
        iz,
    ))
}
