use crate::battle::*;
use macroquad::prelude::*;
pub fn ink(rgb: u32) -> Color {
    Color::from_hex(rgb)
}
pub fn alpha(rgb: u32, a: f32) -> Color {
    let mut c = ink(rgb);
    c.a = a.clamp(0., 1.);
    c
}
pub fn diamond(x: f32, y: f32, r: f32, c: Color) {
    draw_poly(x, y, 4, r, 0., c);
}
pub fn glow(x: f32, y: f32, r: f32, c: u32) {
    for i in 1..=8 {
        draw_circle(x, y, r * i as f32 / 8., alpha(c, 0.04));
    }
}
use std::f32::consts::{PI, TAU};
use vec3 as v;
use Vec3 as V;
const STEEL: u32 = 0x91969e;
const GILT: u32 = 0xe7a753;
const DARK: u32 = 0x28262c;
const SKIN: u32 = 0x503126;
const EDGE: u32 = 0xe7f5ff;
const LIT: u32 = 0x1000000;
const CLOTH: u32 = 0x2000000;
pub const STONE: u32 = 0x3000000;
pub const FLOORING: u32 = 0x4000000;
pub const FIRE: u32 = LIT + 0xff8a1b;
pub fn pos(x: f32, z: f32) -> V {
    v((x - 640.) / 88., 0., z / 88.)
}
struct Pose {
    act: usize,
    origin: V,
    yaw: f32,
    size: f32,
    hero: bool,
    boss: bool,
    style: usize,
    t: f32,
    walk: f32,
    swing: f32,
    pull: f32,
    hit: f32,
    roll: f32,
    guard: bool,
    flash: f32,
    phase: bool,
    reverse: bool,
}
pub struct Model {
    parts: Vec<Mesh>,
    pub transform: Mat4,
    flash: f32,
}
impl Model {
    pub fn new() -> Self {
        Self {
            parts: vec![],
            transform: Mat4::IDENTITY,
            flash: 0.,
        }
    }
    pub fn draw(&self) {
        for m in &self.parts {
            draw_mesh(m)
        }
    }
    fn quad_n(&mut self, p: [V; 4], ns: [V; 4], c: u32) {
        if self.parts.last().is_none_or(|m| m.indices.len() >= 23988) {
            self.parts.push(Mesh {
                vertices: Vec::with_capacity(16000),
                indices: Vec::with_capacity(24000),
                texture: None,
            })
        }
        let m = self.parts.last_mut().unwrap();
        let i = m.vertices.len() as u16;
        for k in 0..4 {
            m.vertices.push(Vertex {
                position: self.transform.transform_point3(p[k]),
                uv: vec2(self.flash, 0.),
                normal: self
                    .transform
                    .transform_vector3(ns[k])
                    .normalize_or_zero()
                    .extend((c >> 24) as f32),
                color: [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255],
            });
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn quad(&mut self, a: V, b: V, d: V, e: V, c: u32) {
        let n = (b - a).cross(e - a).normalize_or_zero();
        self.quad_n([a, b, d, e], [n; 4], c)
    }
    pub fn block(&mut self, p: V, r: V, c: u32) {
        let x = V::X * r.x;
        let y = V::Y * r.y;
        let z = V::Z * r.z;
        for (a, b, d) in [(x, y, z), (z, x, y), (y, z, x)] {
            for s in [-1., 1.] {
                let q = p + d * s;
                let b = b * s;
                self.quad(q - a - b, q + a - b, q + a + b, q - a + b, c)
            }
        }
    }
    // Lathed armour, with separate radial and longitudinal normals for every bevel.
    #[allow(clippy::too_many_arguments)]
    fn lathe(&mut self, a: V, b: V, axis: V, ratio: f32, profile: &[(f32, f32)], n: usize, c: u32) {
        let dir = (b - a).normalize_or_zero();
        let u = axis.normalize_or_zero();
        let w = dir.cross(u);
        let ring = |i: usize| {
            let (s, k) = (i as f32 * TAU / n as f32).sin_cos();
            (u * k * ratio + w * s, u * k / ratio + w * s)
        };
        let length = a.distance(b).max(0.0001);
        for pair in profile.windows(2) {
            let ((t, r), (l, h)) = (pair[0], pair[1]);
            let (p, q) = (a.lerp(b, t), a.lerp(b, l));
            let mut left = ring(0);
            let normal = |x: V| (x * (l - t) * length + dir * (r - h)).normalize_or_zero();
            for i in 1..=n {
                let right = ring(i);
                let (x, y) = (left.0, right.0);
                let (nx, ny) = (normal(left.1), normal(right.1));
                self.quad_n(
                    [p + x * r, p + y * r, q + y * h, q + x * h],
                    [nx, ny, ny, nx],
                    c,
                );
                left = right
            }
        }
    }
    pub fn rod(&mut self, a: V, b: V, r: f32, h: f32, n: usize, c: u32) {
        let axis = if (b - a).normalize_or_zero().y.abs() > 0.91 {
            V::Z
        } else {
            V::Y
        };
        self.lathe(
            a,
            b,
            (b - a).cross(axis),
            1.,
            &[(0., 0.), (0., r), (1., h), (1., 0.)],
            n,
            c,
        )
    }
    fn shell(&mut self, p: V, dy: f32, ratio: f32, profile: &[(f32, f32)], c: u32) {
        self.lathe(p, p + V::Y * dy, V::X, ratio, profile, 20, c)
    }
    fn sphere(&mut self, p: V, r: V, c: u32) {
        let mut profile = vec![];
        for i in 0..=7 {
            let (s, k) = (i as f32 * PI / 7.).sin_cos();
            profile.push(((1. - k) * 0.5, r.z * s))
        }
        self.lathe(
            p - V::Y * r.y,
            p + V::Y * r.y,
            V::X,
            r.x / r.z,
            &profile,
            14,
            c,
        )
    }
    fn panel(&mut self, a: V, b: V, r: f32, h: f32, c: u32) {
        let axis = (b - a).cross(V::Z);
        self.lathe(
            a,
            b,
            axis,
            1.,
            &[
                (0., r * 0.65),
                (0.08, r),
                (0.22, r * 1.04),
                (0.89, h),
                (1., h * 0.73),
            ],
            12,
            c,
        );
        self.rod(
            a.lerp(b, 0.76),
            a.lerp(b, 0.81),
            h * 1.12,
            h * 1.09,
            12,
            GILT,
        );
    }
    pub fn circle(&mut self, p: V, r: f32, width: f32, c: u32) {
        for i in 0..96 {
            let radial = |k: f32| {
                let (s, t) = (k * TAU / 96.).sin_cos();
                v(s, 0., t)
            };
            let (a, b) = (radial(i as f32), radial(i as f32 + 1.));
            self.quad(
                p + a * r,
                p + b * r,
                p + b * (r + width),
                p + a * (r + width),
                c,
            );
        }
    }
    fn blade(&mut self, p: V, d: V, style: usize, ex: f32, glow: bool) {
        let side = V::Z.cross(d).normalize_or_zero();
        let edge = d.cross(side);
        let point = |x: f32, y: f32, z: f32| p + d * x + side * y + edge * z;
        let a = if style == 1 { -0.57 } else { -0.22 };
        self.rod(point(a, 0., 0.), p + d * 0.20, 0.027, 0.022, 10, SKIN);
        self.sphere(p + d * a, V::splat(0.048), GILT);
        let gold = if glow { LIT + 0xffca54 } else { GILT };
        let tip = p + d * ex;
        if matches!(style, 1 | 2 | 3 | 7) {
            self.rod(p + d * 0.15, tip, 0.026, 0.033, 10, SKIN);
            for t in [0.18, ex * 0.81, ex] {
                self.rod(p + d * t, p + d * (t + 0.05), 0.044, 0.042, 10, gold)
            }
            if style == 1 {
                self.rod(tip, tip + d * 0.39, 0.066, 0.002, 6, EDGE)
            } else if style == 3 {
                self.sphere(tip, v(0.102, 0.12, 0.102), LIT + 0x9b51fd);
                for s in [-1., 1.] {
                    self.rod(
                        tip - d * 0.16,
                        tip + d * 0.18 + side * 0.14 * s,
                        0.055,
                        0.001,
                        8,
                        gold,
                    )
                }
            } else {
                self.rod(tip - side * 0.23, tip + side * 0.23, 0.134, 0.13, 8, DARK);
                for s in [-1., 1.] {
                    self.rod(
                        tip + side * 0.14 * s,
                        tip + side * 0.19 * s,
                        0.15,
                        0.153,
                        8,
                        gold,
                    );
                    if style == 2 {
                        self.rod(
                            tip + side * 0.2 * s,
                            tip + side * 0.31 * s,
                            0.153,
                            0.206,
                            5,
                            STEEL,
                        )
                    }
                }
                self.rod(tip, tip + d * 0.21, 0.069, 0.002, 7, gold)
            }
            return;
        }
        for s in [-1., 1.] {
            self.rod(
                point(0.145, 0., 0.),
                point(0.115, s * 0.19, 0.),
                0.042,
                0.022,
                7,
                gold,
            );
            self.rod(
                point(0.115, s * 0.19, 0.),
                point(0.047, s * 0.222, 0.),
                0.022,
                0.001,
                7,
                gold,
            );
            for h in [-1., 1.] {
                let col = if glow {
                    LIT + 0xffe3a3
                } else if s * h > 0. {
                    EDGE
                } else {
                    0x95aec9
                };
                self.quad(
                    point(0.14, 0., h * 0.018),
                    point(0.14, s * 0.06, 0.),
                    point(ex * 0.86, s * 0.035, 0.),
                    point(ex * 0.86, 0., h * 0.009),
                    col,
                );
                self.quad(
                    point(ex * 0.86, 0., h * 0.009),
                    point(ex * 0.86, s * 0.035, 0.),
                    tip,
                    tip,
                    col,
                );
                self.rod(
                    point(0.15, 0., h * 0.017),
                    point(ex * 0.70, 0., h * 0.013),
                    0.008,
                    0.003,
                    5,
                    GILT,
                );
            }
        }
        self.sphere(p + d * 0.145, V::splat(0.057), gold);
    }
    fn knight(&mut self, pose: Pose) {
        let Pose {
            act,
            origin,
            yaw,
            size,
            hero,
            boss,
            style,
            t,
            walk,
            swing,
            pull,
            hit,
            roll,
            guard,
            flash,
            phase,
            reverse,
        } = pose;
        let root = Mat4::from_scale_rotation_translation(
            V::splat(size),
            Quat::from_rotation_y(yaw),
            origin,
        );
        let bend = if roll > 0. { 0.38 } else { 0. };
        let crouch =
            (0.012 * (4. * t).sin() + 0.035 * walk.abs() + 0.085 * pull + 0.051 * hit) + bend;
        let center = v(0., 0.93 - crouch, 0.);
        let sweep = (swing * PI).sin();
        let twist = if swing > 0. {
            (0.32 - swing) * 2.6 * sweep
        } else {
            0.24 + pull * 0.54
        };
        let thrust = sweep * 0.22;
        let steel = if hero {
            0x596370
        } else if boss {
            [0x4a3435, 0x263f38, 0x31334a, 0x274962, 0x43304c][act % 5]
        } else {
            0x453f46
        };
        let trim = if hero {
            GILT
        } else if boss {
            [0xe69546, 0xc9b789, 0xf0dcc2, 0x79cccf, 0xf3b353][act % 5]
        } else {
            0xbc926e
        };
        let cloth = CLOTH
            + if hero {
                0xd91321
            } else if boss {
                [0x770e26, 0x124731, 0x391d56, 0x193978, 0x501135][act % 5]
            } else {
                [0x183e4e, 0x2d3555, 0x473225, 0x592576, 0x1b3930, 0x301c2f][style.min(5)]
            };
        let fire = LIT
            + if hero {
                0x7dcfff
            } else if phase {
                0xff1505
            } else {
                0xff5024
            };
        self.flash = flash;
        let root = root
            * Mat4::from_translation(center)
            * Mat4::from_rotation_z(-TAU * roll)
            * Mat4::from_translation(-center);
        self.transform = root;
        for side in [-1., 1.] {
            let hip = center + v(0., 0., side * 0.119);
            let foot = v(
                side * (0.23 + 0.15 * walk),
                0.111
                    + ((walk.abs() * (1. - walk.abs())).max(0.) * 0.28 * side * walk.signum())
                        .max(0.)
                    + bend * 0.65,
                side * 0.209,
            );
            let knee = hip.lerp(foot, 0.49) + v(0.135 + bend * 0.44, 0.022, side * 0.06);
            self.sphere(foot + v(0.054, -0.041, 0.), v(0.184, 0.084, 0.087), DARK);
            for j in 0..4 {
                self.sphere(
                    foot + v(0.17 - j as f32 * 0.039, -0.048 + j as f32 * 0.01, 0.),
                    v(0.067, 0.06, 0.087),
                    steel,
                );
            }
            self.panel(hip, knee, 0.113, 0.094, DARK);
            self.panel(knee, foot, 0.113, 0.074, steel);
            for a in [-0.7_f32, 0., 0.7] {
                let dir = v(a.cos(), 0., a.sin());
                self.rod(
                    knee.lerp(foot, 0.125) + dir * 0.11,
                    knee.lerp(foot, 0.83) + dir * 0.072,
                    0.015,
                    0.004,
                    6,
                    if a == 0. { trim } else { steel },
                );
            }
            for i in 0..3 {
                let f = 0.58 + i as f32 * 0.113;
                self.panel(
                    hip.lerp(knee, f),
                    hip.lerp(knee, f + 0.16),
                    0.117,
                    0.113,
                    steel,
                );
            }
            self.sphere(knee, v(0.124, 0.114, 0.118), steel);
            self.rod(
                knee + V::X * 0.026,
                knee + V::X * 0.156,
                0.085,
                0.013,
                8,
                trim,
            );
        }
        self.transform = root
            * Mat4::from_translation(center)
            * Mat4::from_rotation_z(hit * 0.42 - 0.13 - pull * 0.07 - thrust * 0.79)
            * Mat4::from_rotation_y(twist);
        let o = V::ZERO;
        // Segmented fauld, breastplate and gorget.
        for i in 0..4 {
            let h = i as f32;
            let p = v(0., -0.235 + h * 0.078, 0.);
            let r = 0.302 - h * 0.021;
            self.shell(
                p,
                0.142,
                0.77,
                &[(0., r), (0.1, r * 1.02), (1., r * 0.86)],
                steel,
            );
            self.shell(p, 0.013, 0.77, &[(0., r * 1.02), (1., r * 1.03)], trim);
        }
        self.shell(
            o,
            0.61,
            0.76,
            &[
                (0., 0.217),
                (0.31, 0.221),
                (0.63, 0.309),
                (0.82, 0.298),
                (1., 0.132),
            ],
            steel,
        );
        self.shell(
            v(0., 0.048, 0.),
            0.085,
            0.8,
            &[(0., 0.238), (1., 0.23)],
            SKIN,
        );
        self.block(v(0.183, 0.09, 0.), v(0.022, 0.051, 0.065), trim);
        for j in 0..3 {
            self.shell(
                v(0., 0.155 + j as f32 * 0.043, 0.),
                0.037,
                0.78,
                &[
                    (0., 0.233 + j as f32 * 0.011),
                    (1., 0.235 + j as f32 * 0.011),
                ],
                steel,
            );
        }
        for side in [-1., 1.] {
            for j in 0..3 {
                self.rod(
                    v(0.185, 0.183, side * 0.03),
                    v(0.183, 0.464, side * (0.09 + j as f32 * 0.049)),
                    0.007,
                    0.012,
                    6,
                    trim,
                );
            }
            self.sphere(v(0.163, 0.506, side * 0.178), V::splat(0.046), trim);
        }
        self.sphere(v(0.233, 0.394, 0.), v(0.026, 0.079, 0.069), trim);
        self.sphere(v(0.254, 0.398, 0.), v(0.014, 0.05, 0.036), fire);
        // Wind-bent pleated cape, double braid along the edge.
        if hero || boss || style == 3 {
            let cape = |i: usize, j: usize| {
                let f = i as f32 / 17.;
                let w = j as f32 / 11. - 1.;
                let ripple = (t * 4. - f * 4. + w * 2.).sin();
                let bottom = (w * 19.).sin() * 0.044 + (w * 29.).sin() * 0.036;
                v(
                    -0.165 - f * (0.36 + 0.16 * ripple + 0.3 * thrust) - 0.24 * f * f
                        + 0.052 * (w * 14. + f * 2.).cos(),
                    0.539 - f * (1.18 - crouch + bottom) + 0.069 * ripple * f,
                    0.26 * w + f * (0.21 * w + 0.12 * ripple),
                )
            };
            for i in 0..17 {
                for j in 0..22 {
                    let c = if (j == 1 || j == 20 || i == 15) && hero {
                        CLOTH + 0xb77833
                    } else {
                        cloth
                    };
                    self.quad(
                        cape(i, j),
                        cape(i + 1, j),
                        cape(i + 1, j + 1),
                        cape(i, j + 1),
                        c,
                    );
                }
            }
        }
        if hero {
            for k in [0., 1.] {
                let scarf = |i: usize, e: f32| {
                    let u = i as f32 / 21.;
                    let wave = (u * 7. - t * 4. + k).sin();
                    v(
                        -0.1 - u * (1.24 - k * 0.34),
                        0.57 - u * 0.23 + u * wave * 0.145 + (1. - u * 0.68) * e * 0.112
                            - u * k * 0.126,
                        0.154 - k * 0.19 + u * (0.22 + 0.13 * wave),
                    )
                };
                for i in 0..21 {
                    self.quad(
                        scarf(i, 0.),
                        scarf(i + 1, 0.),
                        scarf(i + 1, 1.),
                        scarf(i, 1.),
                        cloth,
                    )
                }
            }
        }
        self.sphere(v(-0.035, 0.552, 0.), v(0.229, 0.118, 0.28), cloth);
        self.sphere(v(0.013, 0.59, 0.), v(0.177, 0.076, 0.22), cloth);
        // Helmet with flared bevor, visor, breathing slots and crown.
        let torso = self.transform;
        self.transform = torso
            * Mat4::from_translation(v(0.048, 0.58, 0.))
            * Mat4::from_rotation_y(-twist * 0.89)
            * Mat4::from_rotation_z(0.072 - 0.22 * hit);
        self.shell(
            o,
            0.369,
            1.12,
            &[
                (0., 0.098),
                (0.18, 0.14),
                (0.56, 0.16),
                (0.78, 0.143),
                (0.94, 0.096),
                (1., 0.),
            ],
            steel,
        );
        self.shell(
            v(0.048, 0.018, 0.),
            0.181,
            1.27,
            &[(0., 0.083), (0.44, 0.13), (0.82, 0.144), (1., 0.143)],
            steel,
        );
        self.shell(
            v(0.022, 0.204, 0.),
            0.047,
            1.27,
            &[(0., 0.149), (0.4, 0.155), (1., 0.145)],
            trim,
        );
        self.rod(v(0.162, 0.205, 0.), v(0., 0.38, 0.), 0.024, 0.015, 6, trim);
        for s in [-1., 1.] {
            let a = v(0.251, 0.165, 0.);
            let b = v(0.06, 0.199, s * 0.181);
            self.quad(a, b, b + V::Y * 0.034, a + V::Y * 0.042, 0x020205);
            self.rod(
                a + v(0., 0.012, 0.),
                b + v(0., 0.013, 0.),
                0.006,
                0.004,
                6,
                fire,
            );
            self.rod(a, b, 0.009, 0.006, 6, trim);
            self.rod(
                v(0.231, 0.171, 0.),
                v(0.155, 0.02, 0.),
                0.012,
                0.006,
                6,
                trim,
            );
            for j in 0..4 {
                let z = s * (0.032 + j as f32 * 0.021);
                let x = 0.221 - z.abs() * 0.44;
                self.rod(v(x, 0.143, z), v(x - 0.022, 0.08, z), 0.006, 0.004, 5, DARK);
            }
            if boss {
                let h = v(-0.065, 0.424, s * 0.272);
                self.rod(v(0., 0.176, s * 0.116), h, 0.083, 0.049, 9, trim);
                self.rod(h, v(0.049, 0.644, s * 0.238), 0.052, 0.001, 9, trim);
                for i in 0..4 {
                    let z = i as f32 * 0.04 * s;
                    self.rod(
                        v(0.104, 0.235, z),
                        v(0.145, 0.465 - z.abs() * 0.93, z),
                        0.04,
                        0.001,
                        6,
                        trim,
                    )
                }
            }
        }
        self.transform = torso;
        for side in [-1., 1.] {
            let armed = side > 0. || style == 5;
            let reach = if armed { thrust * 1.24 } else { 0. };
            let raised = if armed {
                pull * 0.63 + if guard { 0.37 } else { 0. } + sweep * 0.16
            } else {
                0.127
            };
            let shoulder = v(0., 0.481, side * 0.303);
            let elbow = v(
                -0.061 + reach + 0.13 * raised,
                0.164 + raised * 0.58,
                side * (0.368 + 0.11 * sweep),
            );
            let wrist = v(
                0.264 + reach - 0.185 * pull,
                0.171 + raised,
                side * (0.313 - 0.152 * sweep),
            );
            self.panel(shoulder, elbow, 0.123, 0.081, DARK);
            self.sphere(elbow, V::splat(0.103), steel);
            self.panel(elbow, wrist, 0.105, 0.069, steel);
            for i in 0..3 {
                let n = i as f32;
                let p = shoulder + v(0., -0.154 + n * 0.058, side * (0.054 - 0.022 * n));
                let r = 0.15 + n * 0.018;
                self.shell(
                    p,
                    0.16,
                    1.11,
                    &[
                        (0., r),
                        (0.18, r * 1.05),
                        (0.62, r * 0.93),
                        (0.91, r * 0.56),
                        (1., 0.),
                    ],
                    steel,
                );
                self.shell(p, 0.015, 1.11, &[(0., r * 1.026), (1., r * 1.04)], trim);
                if boss {
                    self.rod(
                        shoulder + v(0., 0., side * 0.111),
                        shoulder + v(-0.13 + n * 0.125, 0.224, side * 0.377),
                        0.059,
                        0.001,
                        8,
                        trim,
                    )
                }
            }
            for i in 0..7 {
                let a = i as f32 * 0.4 - 1.2;
                let pt = |x: f32, y: f32, r: f32| {
                    shoulder + v(x.sin() * r * 1.08, y, side * (x.cos() * r + 0.016))
                };
                self.rod(
                    pt(a, -0.026, 0.195),
                    pt(a, 0.075, 0.156),
                    0.007,
                    0.004,
                    5,
                    trim,
                );
                self.rod(
                    pt(a, 0.075, 0.156),
                    pt(a, 0.117, 0.069),
                    0.004,
                    0.002,
                    5,
                    trim,
                );
            }
            for i in 0..5 {
                let a = i as f32 * 0.55 - 1.1;
                self.sphere(
                    shoulder + v(0.19 * a.sin(), 0.008, side * 0.19 * a.cos()),
                    V::splat(0.014),
                    trim,
                );
            }
            self.sphere(wrist, v(0.089, 0.082, 0.078), DARK);
            for k in 0..4 {
                self.sphere(
                    wrist + v(0.035, k as f32 * 0.032 - 0.046, side * 0.041),
                    v(0.056, 0.022, 0.043),
                    steel,
                )
            }
            if armed {
                let a = 0.51
                    + 1.65 * pull
                    + if guard { 0.85 } else { 0. }
                    + if swing > 0. {
                        (1.03 - 3.1 * swing) * sweep
                    } else {
                        0.
                    };
                let a = if reverse { 0.53 - a + 1.25 * sweep } else { a };
                let d = v(a.cos(), a.sin(), (0.32 - swing) * sweep * side).normalize();
                self.blade(
                    wrist,
                    d,
                    style,
                    if style == 5 {
                        0.765
                    } else if style == 1 {
                        1.38
                    } else if style == 2 || style == 7 {
                        0.94
                    } else {
                        1.17
                    },
                    phase || guard || pull > 0.84,
                );
            } else if style == 4 || (!hero && style == 0) {
                let p = wrist + v(0.095, 0.052, 0.);
                let r = if style == 4 { 0.454 } else { 0.319 };
                self.rod(p, p + V::X * 0.071, r, r * 0.95, 18, trim);
                self.rod(
                    p + V::X * 0.071,
                    p + V::X * 0.116,
                    r * 0.9,
                    r * 0.27,
                    18,
                    steel,
                );
                self.rod(
                    p + V::X * 0.109,
                    p + V::X * 0.174,
                    r * 0.28,
                    0.056,
                    12,
                    trim,
                );
            }
        }
        self.transform = Mat4::IDENTITY;
        self.flash = 0.;
    }
}

pub fn fighters(g: &Battle, t: f32) -> Model {
    let mut m = Model::new();
    let active = g.swing > 0;
    let swing = if active {
        1. - g.swing as f32 / g.duration as f32
    } else {
        0.
    };
    let pull = (g.charge as f32 / 40.).min(1.)
        + if active {
            (1. - swing * 3.5).max(0.)
        } else {
            0.
        };
    let face = if g.face > 0. { -0.12 } else { PI + 0.12 };
    let hero = pos(g.x, g.z);
    m.knight(Pose {
        act: g.index / 10,
        origin: hero,
        yaw: face,
        size: 1.,
        hero: true,
        boss: false,
        style: [0, 5, 7][g.save.weapon],
        t,
        walk: g.stride.sin(),
        swing,
        pull,
        hit: g.hurt as f32 / 12.,
        roll: g.dash as f32 / 14.,
        guard: g.guarding > 0,
        flash: g.hurt as f32 * 0.034,
        phase: g.kind == 4 && active,
        reverse: g.kind == 1 && active,
    });
    if g.guarding > 0 || g.dash > 0 {
        m.circle(hero + V::Y * 0.022, 0.49, 0.024, LIT + 0x58f9fa)
    }
    if g.kind == 4 && active {
        for i in 0..3 {
            m.circle(
                hero + V::Y * 0.028,
                swing * 6. + i as f32 * 0.144,
                0.054,
                LIT + 0xffbc41,
            )
        }
    }
    if g.hazard > 0 {
        let p = pos(g.spot, g.spot_z) + V::Y * 0.018;
        m.circle(p, 0.875, 0.034, LIT + 0xff3214);
        m.circle(p, 0.875 * (1. - g.hazard as f32 / 59.), 0.017, FIRE);
        if g.hazard < 7 {
            m.rod(p, p + V::Y * 11., 0.15, 0.03, 7, LIT + 0xfff5cc)
        }
    }
    for e in &g.enemies {
        let p = pos(e.x, e.z);
        let size = if e.boss() {
            1.29
        } else if e.elite {
            1.1
        } else {
            0.985
        };
        let angle = if e.face > 0. { 0.22 } else { PI - 0.22 };
        let pull = if e.warn > 0 {
            1. - e.warn as f32 / e.wind as f32
        } else {
            0.
        };
        m.knight(Pose {
            act: g.index / 10,
            origin: p,
            yaw: angle,
            size,
            hero: false,
            boss: e.boss(),
            style: if e.boss() && e.style == 4 { 2 } else { e.style },
            t,
            walk: e.step.sin(),
            swing: if e.swing > 0 {
                0.33 + 0.67 * (1. - e.swing as f32 / 17.)
            } else {
                0.
            },
            pull,
            hit: (e.stun as f32 / 14.).min(1.),
            roll: 0.,
            guard: false,
            flash: e.flash as f32 * 0.056,
            phase: e.phase,
            reverse: false,
        });
        if e.warn > 0 {
            m.circle(
                p + V::Y * 0.016,
                0.49 * size,
                0.016 + 0.027 * pull,
                LIT + 0xff3510,
            );
        }
    }
    m
}
pub fn scenery(scene: usize) -> Model {
    let mut m = Model::new();
    let rock = STONE + 0x707880;
    let gold = 0xb28555;
    m.block(v(0., -0.22, 0.), v(17., 0.219, 13.), FLOORING + 0xbec7d5);
    for r in [2.51, 2.55, 2.94, 3.02, 5.5, 5.58, 5.64] {
        m.circle(v(0., 0.003, 0.), r, 0.014, gold)
    }
    for i in 0..64 {
        let angle = i as f32 * PI / 32.;
        m.transform = Mat4::from_rotation_y(angle);
        let h = if i % 4 == 0 { 0.39 } else { 0.173 };
        let y = 0.005;
        for s in [-1., 1.] {
            m.quad(
                v(0., y, 2.92),
                v(0.076 * s, y, 2.81),
                v(0., y, 2.92 - h),
                v(0.046 * s, y, 2.81),
                gold,
            );
        }
    }
    m.transform = Mat4::IDENTITY;
    for i in -18..=18 {
        let x = i as f32 * 0.888;
        let p = v(x, 0., -5.33);
        m.block(p + V::Y * 0.175, v(0.441, 0.177, 0.32), rock);
        m.block(p + V::Y * 0.37, v(0.441, 0.041, 0.346), rock);
        if i % 2 == 0 {
            m.block(p + V::Y * 0.49, v(0.294, 0.124, 0.29), rock)
        }
    }
    for i in -4..=4 {
        let p = v(i as f32 * 4.5 + 2.25, 0., -5.67);
        let h = if matches!(scene, 1 | 5 | 10) {
            6.6
        } else if matches!(scene, 2 | 8) {
            2.4
        } else {
            1.14 + (i as f32 * 5.2).cos() * 0.44
        };
        m.rod(p, p + V::Y * h, 0.286, 0.228, 10, rock);
        for (y, r) in [
            (0., 0.43),
            (0.38, 0.351),
            (0.57, 0.326),
            (h - 0.18, 0.283),
            (h, 0.342),
        ] {
            m.rod(p + V::Y * y, p + V::Y * (y + 0.115), r, r * 0.975, 8, rock)
        }
        if h > 2.8 {
            for j in 0..14 {
                let arc = |k: usize| {
                    let (s, c) = (PI * k as f32 / 14.).sin_cos();
                    p + v(2.25 - c * 2.25, 3. + s * 2.6, 0.)
                };
                m.rod(arc(j), arc(j + 1), 0.24, 0.24, 8, rock);
            }
        } else if i % 2 == 0 {
            let start = p + V::Y * h;
            m.rod(start, start + V::Y * 2.21, 0.035, 0.026, 9, gold);
            m.rod(start + V::Y * 2.2, start + V::Y * 2.45, 0.075, 0., 7, gold);
            let at = |i: usize, j: f32| {
                let f = i as f32 / 14.;
                start
                    + v(
                        f * 1.07,
                        2.09 - j * (0.96 - 0.16 * f) - f * 0.225,
                        (f * 10.).sin() * 0.096,
                    )
            };
            for k in 0..14 {
                m.quad(
                    at(k, 0.),
                    at(k + 1, 0.),
                    at(k + 1, 1.),
                    at(k, 1.),
                    CLOTH + 0x851321,
                )
            }
        }
    }
    for i in -3..=3 {
        let p = v(i as f32 * 4.5, 0., -3.98);
        for (y, a, b, r) in [
            (0., 0.28, 0.25, 0.22),
            (0.28, 0.95, 0.113, 0.08),
            (0.9, 1.03, 0.155, 0.324),
            (1.03, 1.08, 0.335, 0.342),
        ] {
            m.rod(
                p + V::Y * y,
                p + V::Y * a,
                b,
                r,
                12,
                if y > 0.8 { gold } else { DARK },
            );
        }
        for k in 0..8 {
            let a = k as f32 * PI * 0.25;
            let q = p + v(a.sin() * 0.303, 1.05, a.cos() * 0.303);
            m.rod(q, q + V::Y * 0.22, 0.045, 0.001, 6, gold)
        }
    }
    // Scattered rubble beyond the playable edge.
    for i in 0..170 {
        let k = i as f32;
        let p = v(
            (k * 17.12).sin() * 11.,
            0.016,
            -4.26 + 0.653 * (k * 14.63).sin(),
        );
        let r = 0.04 + 0.024 * k.cos();
        m.block(p, v(r * 1.4, r, r * 1.6), rock)
    }
    m
}
