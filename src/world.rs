//! Hand-built garden landmarks on top of a deterministic procedural landscape.
use crate::{
    spatial::{mix, scale, v, Rgb, Rng, V},
    story::{AMBER, MINT, MOON, ROSE, SITES},
};
use std::f32::consts::{PI, TAU};

pub struct Tri {
    pub a: V,
    pub b: V,
    pub c: V,
    pub tone: Rgb,
}
pub struct Mesh {
    pub anchor: V,
    pub radius: f32,
    pub tris: Vec<Tri>,
    pub closed_gate: bool,
}
pub struct Light {
    pub p: V,
    pub tone: Rgb,
    pub size: f32,
}
pub struct World {
    pub meshes: Vec<Mesh>,
    pub lights: Vec<Light>,
    solids: Vec<(f32, f32, f32, f32)>,
}
const GRASS: Rgb = [53, 89, 90];
const PATH: Rgb = [171, 148, 153];
const LIMESTONE: Rgb = [211, 166, 142];
const GOLD: Rgb = [187, 131, 88];
const WOOD: Rgb = [87, 67, 87];
const METAL: Rgb = [71, 72, 105];
const LEAF: Rgb = [72, 125, 113];
const PETAL: Rgb = [205, 132, 166];
const CHALK: Rgb = [218, 183, 166];

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            meshes: Vec::new(),
            lights: Vec::new(),
            solids: Vec::new(),
        };
        world.terrain();
        world.paths();
        world.canal();
        world.gate();
        world.pink_alley();
        world.greenhouse();
        world.moon_terrace();
        world.flower_gardens();
        world.pavilion();
        world.gazebo();
        world.greenery();
        world
    }
    pub fn allowed(&self, x: f32, z: f32, bridge_open: bool) -> bool {
        if !(-75.8..=75.8).contains(&x) || !(-106.8..=93.8).contains(&z) {
            return false;
        }
        if z.abs() < 6.25 && (!bridge_open || x.abs() >= 3.1) {
            return false;
        }
        !self
            .solids
            .iter()
            .any(|&(x0, x1, z0, z1)| x > x0 && x < x1 && z > z0 && z < z1)
    }
    fn add(&mut self, tris: Vec<Tri>) {
        self.mesh(tris, false);
    }
    fn mesh(&mut self, tris: Vec<Tri>, closed_gate: bool) {
        if tris.is_empty() {
            return;
        }
        let (mut lo, mut hi) = (tris[0].a, tris[0].a);
        for q in &tris {
            for p in [q.a, q.b, q.c] {
                lo = v(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = v(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
            }
        }
        let anchor = (lo + hi) * 0.5;
        let radius = (hi - lo).len() * 0.5;
        self.meshes.push(Mesh {
            anchor,
            radius,
            tris,
            closed_gate,
        });
    }
    fn light(&mut self, p: V, tone: Rgb, size: f32) {
        self.lights.push(Light { p, tone, size });
    }
    fn terrain(&mut self) {
        let mut r = Rng(0xa439_39f8);
        for (z0, z1) in [(-116., -6.24), (6.24, 102.)] {
            for ix in 0..10 {
                for iz in 0..7 {
                    let x0 = -88. + 17.6 * ix as f32;
                    let z = z0 + (z1 - z0) * iz as f32 / 7.;
                    let mut b = Vec::new();
                    for i in 0..2 {
                        for j in 0..2 {
                            let x = x0 + i as f32 * (17.6 / 2.);
                            let y = z + (z1 - z0) * j as f32 / 14.;
                            let dx = 17.6 / 2.;
                            let dz = (z1 - z0) / 14.;
                            let tint = mix(
                                GRASS,
                                [76, 110, 97],
                                0.24 + 0.38 * (y * 0.058 + x * 0.042).sin(),
                            );
                            let p = v(x, 0., y);
                            let q = v(x + dx, 0., y);
                            let s = v(x, 0., y + dz);
                            let t = v(x + dx, 0., y + dz);
                            tri_raw(&mut b, p, s, t, scale(tint, r.span(0.94, 1.08)));
                            tri_raw(&mut b, p, t, q, scale(tint, r.span(0.95, 1.1)));
                        }
                    }
                    self.add(b);
                }
            }
        }
        // Distant terraces with chunky silhouettes; decorative, outside walkable bounds.
        for j in 0..16 {
            let z = j as f32 * 15.3 - 120.;
            for sign in [-1., 1.] {
                let mut b = Vec::new();
                hill(
                    &mut b,
                    v(sign * r.span(83., 91.), -1.6, z),
                    r.span(9., 19.),
                    r.span(3.9, 8.2),
                    [35, 58, 77],
                    &mut r,
                );
                self.add(b);
            }
        }
        for j in 0..13 {
            let mut b = Vec::new();
            hill(
                &mut b,
                v(-92. + j as f32 * 15., -1.4, -117.),
                r.span(11., 17.),
                r.span(4., 12.),
                [39, 57, 79],
                &mut r,
            );
            self.add(b);
        }
    }
    fn paths(&mut self) {
        let roads: &[(&[(f32, f32)], f32)] = &[
            (
                &[
                    (0., 94.),
                    (0., 75.),
                    (1., 60.),
                    (-1., 46.),
                    (0., 28.),
                    (0., 6.24),
                ],
                2.8,
            ),
            (
                &[
                    (0., 71.),
                    (-16., 68.),
                    (-30., 59.),
                    (-44., 55.),
                    (-58., 56.),
                ],
                2.35,
            ),
            (
                &[(0., 71.), (17., 68.), (37., 62.), (49., 57.), (55., 54.)],
                2.35,
            ),
            (
                &[
                    (-58., 56.),
                    (-61., 43.),
                    (-57., 30.),
                    (-47., 22.),
                    (-38., 18.),
                    (-24., 14.),
                    (0., 10.),
                ],
                1.9,
            ),
            (
                &[
                    (55., 54.),
                    (54., 38.),
                    (44., 26.),
                    (26., 20.),
                    (12., 16.),
                    (0., 11.),
                ],
                1.86,
            ),
            (
                &[
                    (0., -6.24),
                    (0., -13.),
                    (-3., -27.),
                    (-4., -42.),
                    (-11., -55.),
                    (-24., -61.),
                ],
                2.45,
            ),
            (
                &[
                    (-2., -17.),
                    (-18., -21.),
                    (-36., -25.),
                    (-50., -28.),
                    (-55., -31.),
                ],
                2.15,
            ),
            (
                &[
                    (-1., -17.),
                    (18., -20.),
                    (32., -30.),
                    (43., -29.),
                    (57., -29.),
                ],
                2.13,
            ),
            (&[(57., -29.), (64., -44.), (59., -64.), (48., -72.)], 1.85),
            (
                &[(-55., -31.), (-51., -44.), (-41., -52.), (-24., -61.)],
                1.85,
            ),
            (
                &[
                    (48., -72.),
                    (28., -69.),
                    (7., -67.),
                    (-12., -65.),
                    (-24., -61.),
                ],
                2.15,
            ),
            (
                &[
                    (-24., -61.),
                    (-17., -74.),
                    (-10., -81.),
                    (0., -89.),
                    (0., -96.),
                ],
                2.45,
            ),
        ];
        for (i, (knots, width)) in roads.iter().enumerate() {
            let mut r = Rng(0x891d_111d + (i as u32) * 3927);
            let line = spline(knots);
            let n = line.len();
            for a in (0..n - 1).step_by(5) {
                let mut b = Vec::new();
                for j in a..(a + 5).min(n - 1) {
                    let (p, l) = line[j];
                    let (q, m) = line[j + 1];
                    let y = 0.035 + i as f32 * 0.0025;
                    let p = v(p.x, y, p.z);
                    let q = v(q.x, y, q.z);
                    let w = width * (0.98 + 0.05 * (j as f32 * 0.27).sin());
                    quad_raw(
                        &mut b,
                        p - l * (w + 0.18),
                        p + l * (w + 0.18),
                        q + m * (w + 0.18),
                        q - m * (w + 0.18),
                        [103, 108, 122],
                    );
                    let lift = v(0., 0.008, 0.);
                    quad_raw(
                        &mut b,
                        p - l * w + lift,
                        p + l * w + lift,
                        q + m * w + lift,
                        q - m * w + lift,
                        scale(PATH, r.span(0.935, 1.065)),
                    );
                    for _ in 0..2 {
                        let t = r.unit();
                        let x = p * (1. - t)
                            + q * t
                            + l * r.span(-w * 0.88, w * 0.88)
                            + v(0., 0.014, 0.);
                        let s = r.span(0.07, 0.22);
                        let angle = r.span(0., TAU);
                        let d = v(angle.cos(), 0., angle.sin()) * s;
                        let k = v(-d.z, 0., d.x) * 0.48;
                        quad_raw(
                            &mut b,
                            x - d,
                            x + k,
                            x + d,
                            x - k,
                            scale(PATH, r.span(0.83, 1.14)),
                        );
                    }
                }
                self.add(b);
            }
            if [0, 1, 2, 5, 6, 7, 10, 11].contains(&i) {
                for k in (3..n - 2).step_by(4) {
                    let (p, l) = line[k];
                    if p.z.abs() < 11. || SITES.iter().any(|s| p.flat(s.pos()) < 4.2) {
                        continue;
                    }
                    let side = if k % 2 == 0 { 1. } else { -1. };
                    let p = p + l * (width + 0.68) * side;
                    let tone = if i >= 5 {
                        [249, 205, 144]
                    } else {
                        [255, 182, 124]
                    };
                    self.path_light(p, tone);
                }
            }
        }
    }
    fn canal(&mut self) {
        let mut r = Rng(0x821f_d913);
        for i in 0..12 {
            let mut b = Vec::new();
            let x = -93. + i as f32 * 15.5;
            for k in 0..3 {
                let z = -6.24 + k as f32 * 4.16;
                rect(
                    &mut b,
                    x,
                    z,
                    x + 15.5,
                    z + 4.16,
                    -0.36,
                    scale([47, 81, 120], r.span(0.92, 1.09)),
                );
            }
            for z in [-6.25, 6.25] {
                quad(
                    &mut b,
                    v(x, 0., z),
                    v(x + 15.5, 0., z),
                    v(x + 15.5, -0.41, z * 0.965),
                    v(x, -0.41, z * 0.965),
                    [147, 131, 144],
                );
                for j in 0..8 {
                    let a = x + j as f32 * (15.5 / 8.);
                    rect(
                        &mut b,
                        a,
                        z - 0.18,
                        a + 1.86,
                        z + 0.18,
                        0.059,
                        scale(LIMESTONE, r.span(0.82, 1.04)),
                    );
                }
            }
            for _ in 0..28 {
                let j = r.span(x + 0.4, x + 14.7);
                let z = r.span(-5.96, 5.96);
                let w = r.span(0.18, 2.1);
                let t = r.span(0.11, 0.57);
                let p = v(j, -0.35, z);
                let color = mix([63, 93, 131], [170, 145, 176], t);
                quad_raw(
                    &mut b,
                    p + v(-w, 0., 0.),
                    p + v(w * 0.45, 0., -0.033),
                    p + v(w, 0., 0.),
                    p + v(-w * 0.37, 0., 0.035),
                    color,
                );
            }
            self.add(b);
        }
        // Sturdy flattened cedar deck, decorative rails and sign on the approach.
        let mut b = Vec::new();
        for j in 0..34 {
            let z = -8.0 + j as f32 * 0.47;
            let col = mix([126, 97, 103], [173, 131, 111], r.unit());
            rect(&mut b, -3.18, z, 3.18, z + 0.447, 0.092, col);
        }
        for s in [-1., 1.] {
            cub(
                &mut b,
                v(s * 3.23 - 0.14, -0.2, -7.95),
                v(s * 3.23 + 0.14, 0.18, 7.95),
                WOOD,
            );
            rod(
                &mut b,
                v(s * 3.25, 0.96, -8.),
                v(s * 3.25, 0.96, 8.),
                0.07,
                5,
                GOLD,
            );
            rod(
                &mut b,
                v(s * 3.25, 0.47, -8.),
                v(s * 3.25, 0.47, 8.),
                0.055,
                5,
                METAL,
            );
            for j in 0..8 {
                let z = -7.65 + j as f32 * 2.18;
                cub(
                    &mut b,
                    v(s * 3.24 - 0.09, 0.08, z - 0.09),
                    v(s * 3.24 + 0.09, 1.08, z + 0.09),
                    METAL,
                );
                cap(&mut b, v(s * 3.24, 1.09, z), 0.17, 0.20, [182, 130, 117]);
            }
        }
        self.add(b);
        for (j, (x, z)) in [(-3.23, 7.72), (3.23, 7.72), (-3.23, 4.92), (3.23, 4.92)]
            .into_iter()
            .enumerate()
        {
            self.lantern(v(x, 0.10, z), 1.85, [AMBER, MOON, MINT, ROSE][j], 0.72);
        }
        let mut b = Vec::new();
        for s in [-1., 1.] {
            for j in 0..5 {
                let x = s * (0.33 + 0.50 * j as f32);
                rod(
                    &mut b,
                    v(x, 0.12, 6.68),
                    v(x, 1.45 + 0.08 * j as f32, 6.68),
                    0.065,
                    5,
                    METAL,
                );
                cap(
                    &mut b,
                    v(x, 1.53 + 0.08 * j as f32, 6.68),
                    0.125,
                    0.18,
                    AMBER,
                );
            }
            rod(
                &mut b,
                v(s * 0.16, 0.30, 6.68),
                v(s * 3.23, 0.30, 6.68),
                0.078,
                5,
                METAL,
            );
            rod(
                &mut b,
                v(s * 0.16, 1.24, 6.68),
                v(s * 3.23, 1.47, 6.68),
                0.08,
                5,
                METAL,
            );
        }
        self.mesh(b, true);
        self.lectern(v(1.7, 0., 9.2), AMBER);
    }
    fn gate(&mut self) {
        let mut b = Vec::new();
        for s in [-1., 1.] {
            let x = s * 2.95;
            cub(
                &mut b,
                v(x - 0.43, 0., 75.8),
                v(x + 0.43, 2.96, 76.73),
                LIMESTONE,
            );
            cub(
                &mut b,
                v(x - 0.55, 0.12, 75.66),
                v(x + 0.55, 0.4, 76.86),
                [135, 119, 141],
            );
            cub(
                &mut b,
                v(x - 0.54, 2.7, 75.65),
                v(x + 0.54, 2.94, 76.89),
                CHALK,
            );
            cap(&mut b, v(x, 3.01, 76.26), 0.47, 0.51, GOLD);
        }
        for j in 0..12 {
            let a = PI * j as f32 / 12.;
            let c = PI * (j + 1) as f32 / 12.;
            for (ra, rb, color) in [(2.64, 2.91, LIMESTONE), (2.91, 3.07, GOLD)] {
                let p = |rad: f32, t: f32, z: f32| v(rad * t.cos(), 2.69 + rad * 0.59 * t.sin(), z);
                quad(
                    &mut b,
                    p(ra, a, 75.82),
                    p(rb, a, 75.82),
                    p(rb, c, 75.82),
                    p(ra, c, 75.82),
                    color,
                );
                quad(
                    &mut b,
                    p(ra, a, 76.72),
                    p(rb, a, 76.72),
                    p(rb, c, 76.72),
                    p(ra, c, 76.72),
                    color,
                );
                quad(
                    &mut b,
                    p(rb, a, 75.82),
                    p(rb, c, 75.82),
                    p(rb, c, 76.72),
                    p(rb, a, 76.72),
                    color,
                );
            }
        }
        self.add(b);
        self.lantern(v(-3.7, 0., 79.2), 2.1, ROSE, 0.75);
        self.lantern(v(3.72, 0., 79.2), 2.1, ROSE, 0.75);
        self.lectern(v(-1.28, 0., 72.1), AMBER);
        for (x, z, h) in [
            (-8., 78., 6.1),
            (8., 79., 6.7),
            (-10., 66., 5.6),
            (10., 67., 5.9),
        ] {
            self.tree(
                v(x, 0., z),
                h,
                if x < 0. { PETAL } else { [179, 123, 164] },
                x.to_bits(),
            );
        }
    }
    fn pink_alley(&mut self) {
        let s = SITES[1].pos();
        let mut b = Vec::new();
        disk(&mut b, s, 5.05, 0.048, 14, [145, 125, 155]);
        disk(&mut b, s, 4.72, 0.054, 14, PATH);
        bench(&mut b, s + v(-0.15, 0., -2.1), true);
        bench(&mut b, s + v(-0.15, 0., 2.55), false);
        cub(
            &mut b,
            s + v(-0.54, 0.43, -1.62),
            s + v(-0.26, 0.49, -1.3),
            [222, 181, 164],
        );
        disk(&mut b, s + v(-0.41, 0., -1.45), 0.093, 0.54, 7, CHALK);
        self.add(b);
        self.lectern(s + v(1.82, 0., -1.02), ROSE);
        self.lantern(s + v(-3.75, 0., 0.6), 2.2, ROSE, 0.73);
        self.lantern(s + v(3.77, 0., 0.5), 2.2, AMBER, 0.75);
        for (i, (x, z, h)) in [
            (-4.3, -4.1, 7.1),
            (3.6, -4.66, 6.8),
            (-5.2, 3.65, 5.8),
            (3.5, 5.17, 5.8),
        ]
        .into_iter()
        .enumerate()
        {
            self.tree(
                s + v(x, 0., z),
                h,
                mix(PETAL, [226, 156, 182], i as f32 * 0.16),
                0x51c4_629d_u32.wrapping_mul(i as u32 + 1),
            );
        }
    }
    fn greenhouse(&mut self) {
        let s = SITES[2].pos();
        let p = s + v(0., 0., -9.);
        let mut b = Vec::new();
        disk(&mut b, s, 5.15, 0.047, 15, [123, 138, 150]);
        disk(&mut b, s, 4.82, 0.056, 15, [166, 160, 169]);
        cub(
            &mut b,
            p + v(-5.7, -0.08, -4.5),
            p + v(5.7, 0.21, 4.5),
            [155, 148, 169],
        );
        for side in [-1., 1.] {
            let x = side * 5.45;
            // Lavender glass. No alpha dependency: thin cream borders + softly lit panes.
            for j in 0..6 {
                let z = -4. + j as f32 * 1.6;
                rod(&mut b, p + v(x, 0.2, z), p + v(x, 3.8, z), 0.078, 4, CHALK);
                rod(
                    &mut b,
                    p + v(x, 3.8, z),
                    p + v(0., 6.12, z),
                    0.078,
                    4,
                    CHALK,
                );
                if j == 5 {
                    continue;
                }
                let color = mix([87, 142, 150], [157, 161, 188], 0.43 + j as f32 * 0.051);
                let z0 = z + 0.05;
                let z1 = z + 1.55;
                quad_raw(
                    &mut b,
                    p + v(x, 0.47, z0),
                    p + v(x, 3.7, z0),
                    p + v(x, 3.7, z1),
                    p + v(x, 0.47, z1),
                    color,
                );
                quad_raw(
                    &mut b,
                    p + v(x, 3.82, z0),
                    p + v(0., 6.07, z0),
                    p + v(0., 6.07, z1),
                    p + v(x, 3.82, z1),
                    mix(color, [155, 174, 205], 0.35),
                );
                rod(
                    &mut b,
                    p + v(x + side * 0.013, 1.11, z0 + 0.17),
                    p + v(x + side * 0.013, 3.29, z0 + 1.24),
                    0.021,
                    3,
                    [184, 205, 216],
                );
            }
            for y in [0.38, 1.86, 3.8] {
                rod(&mut b, p + v(x, y, -4.), p + v(x, y, 4.), 0.075, 4, CHALK);
            }
        }
        rod(
            &mut b,
            p + v(0., 6.13, -4.04),
            p + v(0., 6.13, 4.04),
            0.094,
            5,
            CHALK,
        );
        for sign in [-1., 1.] {
            let z = sign * 4.01;
            for k in 0..6 {
                let x = -5.45 + k as f32 * 1.812;
                rod(&mut b, p + v(x, 0.2, z), p + v(x, 3.83, z), 0.078, 4, CHALK);
                let c = if j_parity(k) {
                    [131, 174, 169]
                } else {
                    [129, 170, 182]
                };
                quad_raw(
                    &mut b,
                    p + v(x + 0.06, 0.48, z),
                    p + v(x + 0.06, 3.74, z),
                    p + v(x + 1.76, 3.74, z),
                    p + v(x + 1.76, 0.48, z),
                    c,
                );
            }
            tri_raw(
                &mut b,
                p + v(-5.44, 3.84, z),
                p + v(0., 6.11, z),
                p + v(5.44, 3.84, z),
                [140, 170, 192],
            );
            rod(
                &mut b,
                p + v(-5.45, 3.81, z),
                p + v(5.45, 3.81, z),
                0.079,
                4,
                CHALK,
            );
        }
        cub(
            &mut b,
            p + v(-0.72, 0.27, 4.035),
            p + v(0.72, 2.54, 4.11),
            [67, 112, 132],
        );
        for (x, y) in [(-0.72, 0.), (0.72, 0.)] {
            rod(
                &mut b,
                p + v(x, y + 0.16, 4.16),
                p + v(x, y + 2.6, 4.16),
                0.067,
                4,
                GOLD,
            );
        }
        rod(
            &mut b,
            p + v(-0.76, 2.61, 4.16),
            p + v(0.76, 2.61, 4.16),
            0.069,
            4,
            GOLD,
        );
        self.add(b);
        self.solids
            .push((p.x - 5.73, p.x + 5.73, p.z - 4.4, p.z + 4.4));
        self.lectern(s + v(-1.68, 0., -1.2), MINT);
        self.lantern(s + v(-3.1, 0., -1.8), 2.05, MINT, 0.74);
        self.lantern(s + v(3.1, 0., -1.8), 2.05, AMBER, 0.72);
        self.light(p + v(0., 2.2, 4.18), [232, 197, 143], 0.82);
    }
    fn moon_terrace(&mut self) {
        let s = SITES[3].pos();
        let center = s + v(0., 0., -2.65);
        let mut b = Vec::new();
        cyl(
            &mut b,
            v(s.x, -0.06, s.z),
            v(s.x, 0.13, s.z),
            4.75,
            14,
            [130, 134, 170],
        );
        disk(&mut b, s, 4.45, 0.144, 14, [184, 166, 171]);
        let head = center + v(0., 1.43, 0.);
        for a in [0., TAU / 3., 2. * TAU / 3.] {
            rod(
                &mut b,
                center + v(a.cos() * 0.66, 0.15, a.sin() * 0.66),
                head,
                0.056,
                6,
                METAL,
            );
        }
        let aim = v(-0.36, 0.38, -0.78);
        cyl(
            &mut b,
            head - aim * 0.65,
            head + aim * 1.32,
            0.23,
            10,
            [118, 125, 161],
        );
        cyl(&mut b, head + aim * 1.15, head + aim * 1.5, 0.30, 10, GOLD);
        disk3(&mut b, head + aim * 1.51, aim, 0.21, 10, [168, 207, 239]);
        for k in 0..10 {
            let a = -PI * 0.95 + PI * 0.2 * k as f32;
            let x = 4.46 * a.cos();
            let z = 4.46 * a.sin() - 0.12;
            rod(
                &mut b,
                s + v(x, 0.15, z),
                s + v(x, 0.89, z),
                0.055,
                5,
                METAL,
            );
            if k > 0 {
                let a = a - PI * 0.2;
                rod(
                    &mut b,
                    s + v(x, 0.82, z),
                    s + v(4.46 * a.cos(), 0.82, 4.46 * a.sin() - 0.12),
                    0.037,
                    4,
                    GOLD,
                );
            }
        }
        self.add(b);
        self.lectern(s + v(1.7, 0., 0.92), MOON);
        self.lantern(s + v(-3.9, 0., -1.4), 1.8, MOON, 0.64);
        self.lantern(s + v(3.9, 0., -1.4), 1.8, MOON, 0.64);
    }
    fn flower_gardens(&mut self) {
        for j in 0..3 {
            let s = SITES[j + 5].pos();
            let tone = SITES[j + 5].tone;
            let mut r = Rng(0x5af9_f666_u32.wrapping_add(j as u32 * 103161));
            let mut b = Vec::new();
            disk(&mut b, s, 3.65, 0.045, 12, [125, 121, 147]);
            disk(&mut b, s, 3.43, 0.053, 12, mix(PATH, tone, 0.13));
            for k in 0..3 {
                let a = -0.95 * PI + PI * 0.45 * k as f32;
                let origin = s + v(a.cos() * 3.24, 0., a.sin() * 3.24);
                cartwheel(&mut b, origin, 1.24, tone);
                for n in 0..10 {
                    let a = r.span(0., TAU);
                    let len = r.span(0.15, 0.94);
                    let color = mix(tone, [255, 224, 233], r.span(0., 0.38));
                    let p = origin + v(a.cos() * len, 0.24, a.sin() * len);
                    flower(&mut b, p, r.span(0.42, 1.15), color, j, n as f32);
                }
            }
            rod(
                &mut b,
                s + v(-2.31, 0.02, -0.6),
                s + v(-2.31, 2.27, -0.6),
                0.065,
                5,
                METAL,
            );
            rod(
                &mut b,
                s + v(2.31, 0.02, -0.6),
                s + v(2.31, 2.27, -0.6),
                0.065,
                5,
                METAL,
            );
            rod(
                &mut b,
                s + v(-2.33, 2.27, -0.6),
                s + v(2.33, 2.27, -0.6),
                0.065,
                5,
                METAL,
            );
            self.add(b);
            self.lectern(s + v(1.27, 0., 0.28), tone);
            for k in 0..5 {
                let p = s + v(
                    -1.82 + k as f32 * 0.91,
                    2.12 - 0.24 * (PI * k as f32 / 4.).sin(),
                    -0.6,
                );
                let mut b = Vec::new();
                diamond(&mut b, p, 0.12, 0.19, tone);
                self.add(b);
                self.light(p, tone, 0.36);
            }
        }
    }
    fn pavilion(&mut self) {
        let s = SITES[8].pos();
        let c = s + v(0., 0., -2.35);
        let mut b = Vec::new();
        disk(&mut b, c, 5.6, 0.075, 12, [169, 143, 169]);
        disk(&mut b, c, 5.28, 0.087, 12, PATH);
        for j in 0..8 {
            let a = TAU * (j as f32 + 0.5) / 8.;
            let q = c + v(a.cos() * 4.76, 0., a.sin() * 4.76);
            cyl(
                &mut b,
                q + v(0., 0.08, 0.),
                q + v(0., 3.48, 0.),
                0.13,
                7,
                CHALK,
            );
            let k = TAU * (j as f32 + 1.5) / 8.;
            let r = c + v(k.cos() * 4.76, 3.42, k.sin() * 4.76);
            rod(&mut b, q + v(0., 3.42, 0.), r, 0.10, 5, GOLD);
            tri(
                &mut b,
                c + v(0., 4.47, 0.),
                q + v(0., 3.48, 0.),
                r + v(0., 0.06, 0.),
                if j % 2 == 0 {
                    [97, 106, 150]
                } else {
                    [120, 115, 157]
                },
            );
        }
        cap(&mut b, c + v(0., 4.5, 0.), 0.26, 0.46, GOLD);
        for (j, tone) in [AMBER, MOON, MINT, ROSE].into_iter().enumerate() {
            let p = c + v((j as f32 - 1.5) * 1.57, 0., -0.48);
            cyl(
                &mut b,
                p + v(0., 0.07, 0.),
                p + v(0., 0.73, 0.),
                0.31,
                8,
                [101, 86, 125],
            );
            cyl(
                &mut b,
                p + v(0., 0.73, 0.),
                p + v(0., 0.86, 0.),
                0.38,
                8,
                GOLD,
            );
            diamond(&mut b, p + v(0., 1.15, 0.), 0.19, 0.29, tone);
            self.light(p + v(0., 1.14, 0.), tone, 0.58);
        }
        self.add(b);
        self.lantern(s + v(-4., 0., 2.75), 1.82, MOON, 0.67);
        self.lantern(s + v(4., 0., 2.75), 1.82, AMBER, 0.67);
    }
    fn gazebo(&mut self) {
        let s = SITES[9].pos();
        let c = s + v(0., 0., -3.1);
        let mut b = Vec::new();
        disk(&mut b, c, 8.62, 0.058, 16, [155, 133, 158]);
        disk(&mut b, c, 8.14, 0.068, 16, [185, 154, 166]);
        cyl(
            &mut b,
            c + v(0., -0.012, 0.),
            c + v(0., 0.09, 0.),
            5.64,
            8,
            [164, 135, 154],
        );
        for j in 0..8 {
            let a = TAU * (j as f32 + 0.5) / 8.;
            let k = TAU * (j as f32 + 1.5) / 8.;
            let q = c + v(a.cos() * 5.17, 0., a.sin() * 5.17);
            let r = c + v(k.cos() * 5.17, 0., k.sin() * 5.17);
            cyl(
                &mut b,
                q + v(0., 0.09, 0.),
                q + v(0., 4.4, 0.),
                0.22,
                8,
                CHALK,
            );
            cyl(
                &mut b,
                q + v(0., 0.09, 0.),
                q + v(0., 0.44, 0.),
                0.33,
                8,
                LIMESTONE,
            );
            rod(
                &mut b,
                q + v(0., 4.16, 0.),
                r + v(0., 4.16, 0.),
                0.13,
                6,
                GOLD,
            );
            tri(
                &mut b,
                c + v(0., 6.25, 0.),
                q + v(0., 4.4, 0.),
                r + v(0., 4.4, 0.),
                if j % 2 == 0 {
                    [177, 114, 148]
                } else {
                    [152, 104, 144]
                },
            );
            rod(
                &mut b,
                c + v(0., 6.22, 0.),
                q + v(0., 4.4, 0.),
                0.062,
                4,
                [184, 126, 150],
            );
            if a.sin() < 0.68 && k.sin() < 0.68 {
                rod(
                    &mut b,
                    q + v(0., 1.04, 0.),
                    r + v(0., 1.04, 0.),
                    0.07,
                    5,
                    GOLD,
                );
                rod(
                    &mut b,
                    q + v(0., 0.53, 0.),
                    r + v(0., 0.53, 0.),
                    0.055,
                    5,
                    METAL,
                );
            }
        }
        cap(&mut b, c + v(0., 6.23, 0.), 0.32, 0.59, GOLD);
        bench(&mut b, c + v(1.85, 0.09, -2.61), true);
        bench(&mut b, c + v(-1.8, 0.09, -2.61), true);
        self.add(b);
        self.lectern(s + v(-0.88, 0., -0.24), ROSE);
        self.lantern(c + v(-5.8, 0., 4.4), 2.3, AMBER, 0.79);
        self.lantern(c + v(5.8, 0., 4.4), 2.3, ROSE, 0.79);
        // Suspended rose-glass heart: both faces, two-tone beveled perimeter.
        let h = c + v(0., 2.87, -0.32);
        let mut b = Vec::new();
        rod(
            &mut b,
            h + v(0., 1.47, 0.),
            h + v(0., 3.34, 0.),
            0.023,
            4,
            GOLD,
        );
        let heart = |t: f32, z: f32| {
            let x = 16. * t.sin().powi(3);
            let y = 13. * t.cos() - 5. * (2. * t).cos() - 2. * (3. * t).cos() - (4. * t).cos();
            h + v(x * 0.071, y * 0.071 + 0.06, z)
        };
        for j in 0..32 {
            let a = TAU * j as f32 / 32.;
            let d = TAU * (j + 1) as f32 / 32.;
            let tone = mix([213, 86, 139], [255, 181, 197], 0.38 + 0.19 * a.sin());
            tri_raw(
                &mut b,
                h + v(0., 0., 0.19),
                heart(a, 0.095),
                heart(d, 0.095),
                tone,
            );
            tri_raw(
                &mut b,
                h + v(0., 0., -0.19),
                heart(d, -0.095),
                heart(a, -0.095),
                tone,
            );
            quad(
                &mut b,
                heart(a, -0.095),
                heart(d, -0.095),
                heart(d, 0.095),
                heart(a, 0.095),
                [147, 91, 151],
            );
        }
        self.add(b);
        self.light(h, ROSE, 1.06);
        for (k, (x, z)) in [(-9., -3.), (9.2, -2.8), (-7.3, 4.), (7.5, 5.)]
            .into_iter()
            .enumerate()
        {
            self.tree(
                c + v(x, 0., z),
                6.1 + k as f32 * 0.43,
                PETAL,
                0xb7dc_5f32_u32.wrapping_add(k as u32 * 16101),
            );
        }
    }
    fn greenery(&mut self) {
        let mut r = Rng(0xb912_1c1c);
        // Lines of birches and shrubs frame the walk, but leave the short cuts freely traversable.
        for i in 0..208 {
            let p = v(r.span(-74., 74.), 0., r.span(-104., 91.));
            if p.z.abs() < 8.5
                || p.x.abs() < 6.
                || SITES.iter().any(|s| p.flat(s.pos()) < 7.5)
                || path_near(p)
            {
                continue;
            }
            if i % 4 != 3 {
                let color = if i % 7 == 0 {
                    mix(PETAL, [124, 128, 171], r.unit())
                } else {
                    mix(LEAF, [103, 115, 158], r.unit())
                };
                self.grove_tree(p, r.span(3.8, 7.4), color, &mut r);
            } else {
                let mut b = Vec::new();
                for j in 0..4 {
                    let s = r.span(0.31, 0.84);
                    let x = p + v((j as f32 - 1.5) * 0.47, 0.22, r.span(-0.55, 0.55));
                    crown(
                        &mut b,
                        x,
                        s,
                        s * 0.95,
                        mix(LEAF, [145, 110, 157], r.unit()),
                        &mut r,
                    );
                }
                self.add(b);
            }
        }
        for ix in 0..14 {
            for iz in 0..14 {
                let mut b = Vec::new();
                for _ in 0..5 {
                    let x = -76. + (ix as f32 + r.unit()) * (152. / 14.);
                    let z = -106. + (iz as f32 + r.unit()) * (200. / 14.);
                    let p = v(x, 0., z);
                    if z.abs() < 6.7 || path_near(p) {
                        continue;
                    }
                    let h = r.span(0.17, 0.54);
                    let color = mix(LEAF, [121, 152, 138], r.unit());
                    let s = r.span(0.043, 0.12);
                    let d = r.span(-0.12, 0.12);
                    tri_raw(
                        &mut b,
                        p + v(-s, 0.021, 0.),
                        p + v(d, h, 0.07),
                        p + v(s, 0.02, 0.),
                        color,
                    );
                    tri_raw(
                        &mut b,
                        p + v(0., 0.025, -s),
                        p + v(0.04, h * 0.82, 0.04),
                        p + v(0., 0.022, s),
                        scale(color, 0.86),
                    );
                }
                self.add(b);
            }
        }
    }
    fn path_light(&mut self, p: V, tone: Rgb) {
        let mut b = Vec::new();
        rod(&mut b, p, p + v(0., 1.4, 0.), 0.051, 4, METAL);
        tube(
            &mut b,
            p + v(0., 1.39, 0.),
            p + v(0., 1.69, 0.),
            0.13,
            0.158,
            4,
            tone,
            false,
        );
        tube(
            &mut b,
            p + v(0., 1.69, 0.),
            p + v(0., 1.89, 0.),
            0.22,
            0.,
            4,
            GOLD,
            false,
        );
        self.add(b);
        self.light(p + v(0., 1.56, 0.), tone, 0.50);
    }
    fn grove_tree(&mut self, p: V, h: f32, col: Rgb, r: &mut Rng) {
        let mut b = Vec::new();
        let d = v(r.span(-0.32, 0.32), 0., r.span(-0.31, 0.31));
        let q = p + v(0., h * 0.64, 0.) + d;
        let width = h * r.span(0.21, 0.29);
        rod(&mut b, p, q, h * 0.027, 4, [111, 94, 113]);
        crown(&mut b, q, h * 0.233, h * 0.20, scale(col, 0.83), r);
        crown(&mut b, q + v(d.x, h * 0.16, d.z), width, h * 0.21, col, r);
        self.add(b);
    }
    fn lantern(&mut self, p: V, h: f32, tone: Rgb, size: f32) {
        let mut b = Vec::new();
        cyl(
            &mut b,
            p + v(0., 0.018, 0.),
            p + v(0., 0.24, 0.),
            0.16,
            6,
            METAL,
        );
        rod(
            &mut b,
            p + v(0., 0.21, 0.),
            p + v(0., h - 0.25, 0.),
            0.046,
            6,
            METAL,
        );
        cyl(
            &mut b,
            p + v(0., h - 0.30, 0.),
            p + v(0., h - 0.24, 0.),
            0.22,
            7,
            GOLD,
        );
        cyl(
            &mut b,
            p + v(0., h - 0.23, 0.),
            p + v(0., h + 0.11, 0.),
            0.16,
            6,
            tone,
        );
        for j in 0..6 {
            let a = TAU * j as f32 / 6.;
            let q = p + v(a.cos() * 0.17, h - 0.25, a.sin() * 0.17);
            rod(&mut b, q, q + v(0., 0.41, 0.), 0.019, 4, GOLD);
        }
        cap(&mut b, p + v(0., h + 0.12, 0.), 0.245, 0.19, METAL);
        self.add(b);
        self.light(p + v(0., h - 0.057, 0.), tone, size);
    }
    fn lectern(&mut self, p: V, tone: Rgb) {
        let mut b = Vec::new();
        cyl(
            &mut b,
            p + v(0., 0.02, 0.),
            p + v(0., 0.11, 0.),
            0.28,
            7,
            METAL,
        );
        rod(
            &mut b,
            p + v(0., 0.10, 0.),
            p + v(0., 0.91, 0.),
            0.087,
            6,
            WOOD,
        );
        quad(
            &mut b,
            p + v(-0.42, 1.03, -0.30),
            p + v(0.42, 1.03, -0.30),
            p + v(0.42, 0.86, 0.23),
            p + v(-0.42, 0.86, 0.23),
            WOOD,
        );
        quad_raw(
            &mut b,
            p + v(-0.32, 1.033, -0.25),
            p + v(0.32, 1.033, -0.25),
            p + v(0.32, 0.883, 0.18),
            p + v(-0.32, 0.883, 0.18),
            mix(CHALK, tone, 0.43),
        );
        for j in 0..4 {
            let z = -0.16 + j as f32 * 0.083;
            let y = 1.036 - (z + 0.25) * 0.348;
            rod(
                &mut b,
                p + v(-0.22, y + 0.012, z),
                p + v(0.21 - 0.031 * j as f32, y + 0.012, z),
                0.009,
                3,
                [120, 103, 127],
            );
        }
        self.add(b);
        self.light(p + v(0., 1.04, 0.), tone, 0.43);
    }
    fn tree(&mut self, p: V, h: f32, col: Rgb, seed: u32) {
        let mut r = Rng(seed | 1);
        let mut b = Vec::new();
        let d = v(r.span(-0.31, 0.31), 0., r.span(-0.25, 0.25));
        let crown_p = p + v(0., h * 0.66, 0.) + d;
        let trunk = if col[0] > 116 {
            [110, 84, 108]
        } else {
            [129, 111, 125]
        };
        rod(&mut b, p + v(0., 0.025, 0.), crown_p, h * 0.027, 6, trunk);
        let width = h * r.span(0.23, 0.31);
        for j in 0..4 {
            let a = TAU * j as f32 / 4. + r.span(-0.30, 0.30);
            let jx = a.cos() * width * 0.71;
            let jz = a.sin() * width * 0.71;
            let y = h * r.span(0.58, 0.79);
            let branch = p + v(jx, y, jz);
            rod(
                &mut b,
                p + v(d.x * 0.61, h * 0.36, d.z * 0.61),
                branch,
                h * 0.013,
                5,
                trunk,
            );
            crown(
                &mut b,
                branch + v(0., 0.21, 0.),
                width * r.span(0.54, 0.74),
                h * r.span(0.13, 0.22),
                scale(col, r.span(0.81, 1.06)),
                &mut r,
            );
        }
        crown(
            &mut b,
            crown_p + v(0., h * 0.15, 0.),
            width * 0.8,
            h * 0.23,
            col,
            &mut r,
        );
        self.add(b);
    }
}

fn j_parity(k: usize) -> bool {
    k % 2 == 0
}
fn tri_raw(b: &mut Vec<Tri>, a: V, c: V, d: V, tone: Rgb) {
    b.push(Tri {
        a,
        b: c,
        c: d,
        tone,
    });
}
fn tri(b: &mut Vec<Tri>, a: V, c: V, d: V, tone: Rgb) {
    let n = (c - a).cross(d - a).norm();
    // Warm faces to the west and a cool blue bounce on all shaded facets.
    let key = if n.y.abs() > 0.86 {
        n.y.abs() * 0.68
    } else {
        n.dot(v(-0.48, 0.70, 0.32)).abs()
    };
    let light = (0.73 + key * 0.30).min(1.07);
    let col = scale(tone, light);
    let col = mix(
        col,
        [col[0].saturating_sub(8), col[1], col[2].saturating_add(12)],
        (1. - key) * 0.55,
    );
    tri_raw(b, a, c, d, col);
}
fn quad(b: &mut Vec<Tri>, a: V, c: V, d: V, e: V, t: Rgb) {
    tri(b, a, c, d, t);
    tri(b, a, d, e, t);
}
fn quad_raw(b: &mut Vec<Tri>, a: V, c: V, d: V, e: V, t: Rgb) {
    tri_raw(b, a, c, d, t);
    tri_raw(b, a, d, e, t);
}
fn rect(b: &mut Vec<Tri>, x: f32, z: f32, u: f32, w: f32, y: f32, tone: Rgb) {
    quad_raw(b, v(x, y, z), v(x, y, w), v(u, y, w), v(u, y, z), tone);
}
fn cub(b: &mut Vec<Tri>, lo: V, hi: V, tone: Rgb) {
    let a = v(lo.x, lo.y, lo.z);
    let c = v(hi.x, lo.y, lo.z);
    let d = v(hi.x, hi.y, lo.z);
    let e = v(lo.x, hi.y, lo.z);
    let f = v(lo.x, lo.y, hi.z);
    let g = v(hi.x, lo.y, hi.z);
    let h = v(hi.x, hi.y, hi.z);
    let i = v(lo.x, hi.y, hi.z);
    quad(b, a, e, d, c, scale(tone, 0.88));
    quad(b, f, g, h, i, tone);
    quad(b, a, f, i, e, scale(tone, 0.9));
    quad(b, c, d, h, g, scale(tone, 0.85));
    quad(b, e, i, h, d, scale(tone, 1.06));
    quad(b, a, c, g, f, scale(tone, 0.73));
}
fn axis(a: V, c: V) -> (V, V) {
    let d = (c - a).norm();
    let up = if d.y.abs() > 0.94 {
        v(1., 0., 0.)
    } else {
        v(0., 1., 0.)
    };
    let u = d.cross(up).norm();
    (u, d.cross(u))
}
fn rod(b: &mut Vec<Tri>, a: V, c: V, r: f32, n: usize, t: Rgb) {
    tube(b, a, c, r, r, n, t, false);
}
fn cyl(b: &mut Vec<Tri>, a: V, c: V, r: f32, n: usize, t: Rgb) {
    tube(b, a, c, r, r, n, t, true);
}
fn tube(b: &mut Vec<Tri>, a: V, c: V, r: f32, q: f32, n: usize, t: Rgb, closed: bool) {
    let (u, w) = axis(a, c);
    for j in 0..n {
        let a0 = j as f32 / n as f32 * TAU;
        let a1 = (j + 1) as f32 / n as f32 * TAU;
        let p = u * a0.cos() + w * a0.sin();
        let s = u * a1.cos() + w * a1.sin();
        if q < 0.0001 {
            tri(b, a + p * r, a + s * r, c, t);
        } else {
            quad(b, a + p * r, a + s * r, c + s * q, c + p * q, t);
        }
        if closed {
            tri(b, a, a + s * r, a + p * r, scale(t, 0.85));
            if q > 0.0001 {
                tri(b, c, c + p * q, c + s * q, scale(t, 1.03));
            }
        }
    }
}
fn disk(b: &mut Vec<Tri>, p: V, r: f32, y: f32, n: usize, tone: Rgb) {
    let p = v(p.x, y, p.z);
    disk3(b, p, v(0., 1., 0.), r, n, tone);
}
fn disk3(b: &mut Vec<Tri>, p: V, a: V, r: f32, n: usize, tone: Rgb) {
    let (u, w) = axis(p, p + a);
    for j in 0..n {
        let a = j as f32 / n as f32 * TAU;
        let c = (j + 1) as f32 / n as f32 * TAU;
        tri_raw(
            b,
            p,
            p + (u * a.cos() + w * a.sin()) * r,
            p + (u * c.cos() + w * c.sin()) * r,
            tone,
        );
    }
}
fn cap(b: &mut Vec<Tri>, p: V, r: f32, h: f32, tone: Rgb) {
    tube(b, p, p + v(0., h, 0.), r, 0., 7, tone, true);
}
fn diamond(b: &mut Vec<Tri>, p: V, r: f32, h: f32, tone: Rgb) {
    tube(b, p, p + v(0., h, 0.), r, 0., 5, tone, false);
    tube(
        b,
        p,
        p - v(0., h * 0.71, 0.),
        r,
        0.,
        5,
        scale(tone, 0.79),
        false,
    );
}
fn hill(b: &mut Vec<Tri>, p: V, r: f32, h: f32, tone: Rgb, rng: &mut Rng) {
    let rim: Vec<_> = (0..8)
        .map(|i| {
            let a = i as f32 * TAU / 8.;
            p + v(
                a.cos() * r * rng.span(0.77, 1.24),
                rng.span(-0.7, 0.7),
                a.sin() * r * rng.span(0.77, 1.12),
            )
        })
        .collect();
    let top = p + v(rng.span(-1.6, 1.6), h, rng.span(-1.8, 1.8));
    for i in 0..8 {
        tri(
            b,
            rim[i],
            rim[(i + 1) % 8],
            top,
            scale(tone, rng.span(0.89, 1.16)),
        );
    }
}
fn crown(b: &mut Vec<Tri>, p: V, r: f32, h: f32, tone: Rgb, rng: &mut Rng) {
    let high = p + v(rng.span(-0.23, 0.23) * r, h, 0.);
    let low = p + v(0., -h * 0.71, 0.);
    let ring: Vec<_> = (0..7)
        .map(|i| {
            let a = TAU * i as f32 / 7.;
            let r = r * rng.span(0.81, 1.1);
            p + v(a.cos() * r, rng.span(-0.16, 0.23) * h, a.sin() * r)
        })
        .collect();
    for i in 0..7 {
        let r = ring[i];
        let q = ring[(i + 1) % 7];
        tri(b, high, q, r, scale(tone, rng.span(0.91, 1.13)));
        tri(b, low, r, q, scale(tone, rng.span(0.67, 0.91)));
    }
}
fn bench(b: &mut Vec<Tri>, p: V, north: bool) {
    let s = if north { -1. } else { 1. };
    for x in [-1.04, 1.04] {
        for z in [-0.28, 0.29] {
            rod(b, p + v(x, 0.02, z), p + v(x, 0.47, z), 0.068, 5, METAL);
        }
        rod(
            b,
            p + v(x, 0.42, s * 0.26),
            p + v(x, 0.99, s * 0.33),
            0.043,
            5,
            METAL,
        );
    }
    for j in 0..4 {
        let z = -0.31 + j as f32 * 0.16;
        cub(
            b,
            p + v(-1.29, 0.44, z),
            p + v(1.29, 0.53, z + 0.124),
            [146, 108, 132],
        );
    }
    for j in 0..3 {
        let y = 0.68 + j as f32 * 0.12;
        cub(
            b,
            p + v(-1.29, y, s * 0.31 - 0.043),
            p + v(1.29, y + 0.09, s * 0.31 + 0.043),
            [151, 114, 143],
        );
    }
}
fn cartwheel(b: &mut Vec<Tri>, p: V, r: f32, tone: Rgb) {
    cyl(
        b,
        p + v(0., 0.03, 0.),
        p + v(0., 0.28, 0.),
        r,
        9,
        mix([148, 118, 145], tone, 0.28),
    );
    disk(b, p, r * 0.89, 0.284, 9, [76, 98, 105]);
}
fn flower(b: &mut Vec<Tri>, p: V, h: f32, tone: Rgb, kind: usize, n: f32) {
    let q = p + v(0.11 * (n * 3.1).cos(), h, 0.08 * (n * 5.7).sin());
    tri_raw(b, p + v(-0.027, 0., 0.), q, p + v(0.027, 0., 0.), LEAF);
    tri_raw(b, p + v(0., 0., -0.027), q, p + v(0., 0., 0.027), LEAF);
    for side in [-1., 1.] {
        let a = p + (q - p) * 0.35;
        let d = a + v(0.17 * side, 0.12, 0.054);
        tri(b, a, d, a + v(0.02 * side, 0.14, -0.065), LEAF);
    }
    if kind == 0 {
        for j in 0..3 {
            let e = q - v(0., j as f32 * 0.104, 0.);
            let r = 0.082 + j as f32 * 0.026;
            let col = scale(tone, 1. - 0.061 * j as f32);
            tri_raw(
                b,
                e + v(-r, 0., 0.),
                e + v(0., 0.1, 0.),
                e + v(r, 0., 0.),
                col,
            );
            tri_raw(
                b,
                e + v(0., 0., -r),
                e + v(0., 0.1, 0.),
                e + v(0., 0., r),
                col,
            );
        }
    } else {
        for j in 0..if kind == 1 { 4 } else { 6 } {
            let a = j as f32 * TAU / if kind == 1 { 4. } else { 6. };
            let u = v(a.cos(), 0., a.sin());
            let k = v(-u.z, 0., u.x);
            quad_raw(
                b,
                q,
                q + u * 0.11 + k * 0.067 + v(0., 0.041, 0.),
                q + u * 0.185 + v(0., 0.028, 0.),
                q + u * 0.103 - k * 0.07,
                tone,
            );
        }
        let y = q + v(0., 0.036, 0.);
        quad_raw(
            b,
            y + v(-0.052, 0., 0.),
            y + v(0., 0., -0.052),
            y + v(0.052, 0., 0.),
            y + v(0., 0., 0.052),
            AMBER,
        );
    }
}
fn spline(knots: &[(f32, f32)]) -> Vec<(V, V)> {
    let p = |i: usize| v(knots[i].0, 0., knots[i].1);
    let mut pts = Vec::new();
    for i in 0..knots.len() - 1 {
        let (a, b, c, d) = (
            p(i.saturating_sub(1)),
            p(i),
            p(i + 1),
            p((i + 2).min(knots.len() - 1)),
        );
        let steps = ((c - b).len() / 2.12).ceil() as usize;
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let q = b * 2.
                + (c - a) * t
                + (a * 2. - b * 5. + c * 4. - d) * t * t
                + (b * 3. - a - c * 3. + d) * t * t * t;
            pts.push(q * 0.5);
        }
    }
    pts.push(p(knots.len() - 1));
    let go = |j: usize| {
        let t = (pts[(j + 1).min(pts.len() - 1)] - pts[j.saturating_sub(1)]).norm();
        (pts[j], v(-t.z, 0., t.x))
    };
    (0..pts.len()).map(go).collect()
}
fn path_near(p: V) -> bool {
    // Broad clear areas around path corridors, not collision barriers.
    if p.z > 7. {
        let x = p.x.abs();
        p.x.abs() < 6.
            || ((56.0..=73.0).contains(&p.z) && x < 60.)
            || (p.x < 0.
                && (15.0..=62.0).contains(&p.z)
                && ((p.x + 50.).abs() < 9. || (p.z - 20.).abs() < 6.))
            || ((p.z - (15. + p.x * 0.59)).abs() < 5.5 && p.x >= 0.)
    } else {
        p.x.abs() < 7.
            || ((p.z + 25.).abs() < 7. && p.x.abs() < 60.)
            || (p.x < 0. && (p.z - (p.x * 0.63 - 34.)).abs() < 6.)
            || ((p.z + 67.).abs() < 6. && (-27.0..59.0).contains(&p.x))
            || (p.x > 53. && (-73.0..-27.0).contains(&p.z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canal_has_only_the_unlockable_crossing() {
        let garden = World::new();
        for j in -12..=12 {
            let z = j as f32 * 0.5;
            assert!(!garden.allowed(0., z, false));
            assert!(garden.allowed(0., z, true));
            assert!(!garden.allowed(-3.2, z, true));
            assert!(!garden.allowed(3.2, z, true));
        }
        assert!(garden.allowed(-42., 6.3, false));
        assert!(garden.allowed(42., -6.3, true));
        assert!(!garden.allowed(76., 24., true));
        assert!(!garden.allowed(0., -107., true));
    }

    #[test]
    fn landmark_interaction_areas_are_clear() {
        let garden = World::new();
        let triangles = garden
            .meshes
            .iter()
            .map(|mesh| mesh.tris.len())
            .sum::<usize>();
        assert!((15_000..26_000).contains(&triangles));
        assert!(garden.meshes.iter().any(|mesh| mesh.closed_gate));
        for site in SITES.iter() {
            for j in 0..=8 {
                let r = if j == 8 { 0. } else { 3.2 };
                let a = TAU * j as f32 / 8.;
                assert!(
                    garden.allowed(site.x + r * a.cos(), site.z + r * a.sin(), true),
                    "interaction blocked near {}",
                    site.title
                );
            }
        }
    }
}
