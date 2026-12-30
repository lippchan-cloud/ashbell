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
struct Rig {
    origin: Vec2,
    zoom: Vec2,
    lit: bool,
    turn: Vec2,
}
impl Rig {
    fn at(&self, x: f32, h: f32) -> Vec2 {
        self.origin + self.turn.rotate(self.zoom * vec2(x, -h))
    }
    fn poly(&self, col: u32, xy: &[(f32, f32)]) {
        let v = |i: usize| self.at(xy[i].0, xy[i].1);
        let c = if self.lit { ink(0xfff4cb) } else { ink(col) };
        for j in 2..xy.len() {
            draw_triangle(v(0), v(j - 1), v(j), c);
        }
    }
    fn bar(&self, x: f32, y: f32, w: f32, h: f32, col: u32) {
        self.poly(col, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
    }
    fn limb(&self, a: (f32, f32), b: (f32, f32), w: f32, col: u32) {
        let a = self.at(a.0, a.1);
        let b = self.at(b.0, b.1);
        draw_line(
            a.x,
            a.y,
            b.x,
            b.y,
            w * self.zoom.y,
            if self.lit { WHITE } else { ink(col) },
        );
    }
    fn weapon(&self, hilt: (f32, f32), ang: f32, typ: usize, metal: u32, trim: u32) {
        let at = self.at(hilt.0, hilt.1);
        let axis = vec2(ang.cos(), -ang.sin()) * self.zoom;
        let normal = vec2(ang.sin(), ang.cos()) * self.zoom;
        let p = |u: f32, v: f32| at + axis * u + normal * v;
        let shape = |col: u32, xy: &[(f32, f32)]| {
            let v = |i: usize| p(xy[i].0, xy[i].1);
            for i in 2..xy.len() {
                draw_triangle(v(0), v(i - 1), v(i), ink(col));
            }
        };
        let line = |a, b, w: f32, col| {
            let c = p(a, 0.);
            let d = p(b, 0.);
            draw_line(c.x, c.y, d.x, d.y, w * self.zoom.y, ink(col));
        };
        let dark = 0x141523;
        let len = match typ {
            1 => 126.,
            2 | 7 => 78.,
            3 => 92.,
            5 => 61.,
            _ => 96.,
        };
        line(-24., len - 10., 9., dark);
        line(-23., len - 10., 4., 0x7a4733);
        let butt = p(-22., 0.);
        diamond(butt.x, butt.y, 6. * self.zoom.y, ink(trim));
        if typ == 3 {
            let gem = p(len, 0.);
            glow(gem.x, gem.y, 44., 0xe148ff);
            draw_circle_lines(gem.x, gem.y, 15. * self.zoom.y, 3., ink(trim));
            diamond(gem.x, gem.y, 10. * self.zoom.y, ink(0xff82eb));
            return;
        }
        if typ == 2 || typ == 7 {
            shape(
                dark,
                &[
                    (len - 24., -26.),
                    (len + 10., -31.),
                    (len + 7., 26.),
                    (len - 27., 21.),
                ],
            );
            shape(
                metal,
                &[
                    (len - 20., -22.),
                    (len + 6., -26.),
                    (len + 3., 21.),
                    (len - 21., 18.),
                ],
            );
            shape(
                trim,
                &[
                    (len - 13., -22.),
                    (len - 6., -23.),
                    (len - 6., 19.),
                    (len - 13., 19.),
                ],
            );
            if typ == 2 {
                shape(
                    0xeeece0,
                    &[
                        (len - 32., 19.),
                        (len + 12., 21.),
                        (len + 4., 31.),
                        (len - 23., 30.),
                    ],
                );
            } else {
                shape(
                    0xffdc86,
                    &[
                        (len - 23., -25.),
                        (len + 6., -27.),
                        (len + 6., -21.),
                        (len - 23., -18.),
                    ],
                );
            }
            return;
        }
        let start = if typ == 1 { len - 35. } else { 11. };
        shape(
            dark,
            &[
                (start, -8.),
                (len - 13., -6.),
                (len + 6., 0.),
                (len - 11., 6.),
                (start, 8.),
            ],
        );
        shape(
            metal,
            &[(start, -5.), (len - 13., -4.), (len + 3., 0.), (start, 4.)],
        );
        shape(
            0xfaf6d9,
            &[(start, 1.), (len + 3., 0.), (len - 12., 4.), (start, 6.)],
        );
        shape(
            trim,
            &[
                (start - 5., -19.),
                (start + 3., -14.),
                (start + 2., 14.),
                (start - 5., 19.),
            ],
        );
        let gem = p(start, 0.);
        diamond(gem.x, gem.y, 6. * self.zoom.y, ink(0x863322));
    }
}

pub struct Figure {
    pub x: f32,
    pub face: f32,
    pub size: f32,
    pub class: usize,
    pub equip: usize,
    pub boss: bool,
    pub elite: bool,
    pub step: f32,
    pub wind: bool,
    pub anim: f32,
    pub hurt: bool,
    pub dash: bool,
    pub upward: bool,
    pub roll: f32,
    pub parry: bool,
    pub heavy: bool,
    pub clock: f32,
    pub act: usize,
}
impl Figure {
    pub fn hero(g: &Battle, t: f32) -> Self {
        Self {
            x: g.x,
            face: g.face,
            size: 1.1,
            class: 7,
            equip: [0, 5, 7][g.save.weapon],
            boss: false,
            elite: false,
            step: g.stride,
            wind: g.charge > 0,
            anim: if g.swing > 0 {
                1. - g.swing as f32 / g.duration as f32
            } else {
                -1.
            },
            hurt: g.hurt > 7,
            dash: g.dash > 0,
            upward: g.kind == 1,
            roll: g.dash as f32 / 14.,
            parry: g.guarding > 0,
            heavy: g.kind >= 2,
            clock: t,
            act: g.index / 10,
        }
    }
    pub fn foe(e: &Foe, t: f32, act: usize) -> Self {
        Self {
            x: e.x,
            face: e.face,
            size: if e.boss() {
                1.53
            } else if e.elite {
                1.19
            } else {
                0.99
            },
            class: e.kind,
            equip: e.style,
            boss: e.boss(),
            elite: e.elite,
            step: e.step,
            wind: e.warn > 0,
            anim: if e.swing > 0 {
                1. - e.swing as f32 / 22.
            } else {
                -1.
            },
            hurt: e.flash > 4,
            dash: false,
            upward: false,
            roll: 0.,
            parry: false,
            heavy: e.boss() || e.kind == 2,
            clock: t,
            act,
        }
    }
    pub fn paint(&self) {
        let hero = self.class == 7;
        let dark = 0x0d1221;
        let trim = if hero || self.boss || self.elite {
            0xffc664
        } else {
            0xb89e89
        };
        let (base, mid, light, cloth) = if hero {
            (0x263449, 0x68849a, 0xd2edf2, 0xe03021)
        } else if self.boss {
            (
                0x21172a,
                0x694755,
                0xd99868,
                [0x8e193a, 0x12656c, 0x553597, 0xbf4726, 0x244685][self.act % 5],
            )
        } else {
            (
                0x241e31,
                0x5c5264,
                0xb6a4a0,
                [0x803452, 0x444470, 0x975035, 0x8c36b1, 0x276857, 0x822647][self.class],
            )
        };
        let moving = self.step.sin();
        let swing = self.anim >= 0.;
        let dive = if self.dash {
            23.
        } else if self.wind {
            7.
        } else {
            0.
        };
        let lean = if self.dash {
            24.
        } else if swing {
            10.
        } else if self.wind {
            -7.
        } else {
            0.
        };
        let bob = (self.clock * 3.3 + self.x * 0.003).sin() * 1.6 - dive;
        let turn = Vec2::from_angle(-self.roll * self.face * std::f32::consts::TAU);
        let pivot = vec2(0., self.size * 52.);
        let rig = Rig {
            origin: vec2(self.x, FLOOR) - pivot + turn.rotate(pivot)
                - vec2(0., (self.roll * std::f32::consts::PI).sin() * 9.),
            turn,
            zoom: vec2(self.size * self.face, self.size),
            lit: self.hurt,
        };
        let r = &rig;
        draw_ellipse(
            self.x,
            FLOOR + 1.,
            59. * self.size,
            8. * self.size,
            0.,
            alpha(0x070916, 0.74),
        );
        // Split cape and articulated greaves
        let wave = (self.clock * 5.).sin() * 6.;
        let tail = if self.dash { 39. } else { 69. };
        r.poly(
            dark,
            &[
                (3., 99. + bob),
                (-23., 94. + bob),
                (-tail, 19. + wave),
                (-4., 33.),
            ],
        );
        r.poly(
            cloth,
            &[
                (-12., 93. + bob),
                (-27., 84. + bob),
                (-tail + 6., 24. + wave),
                (-29., 36.),
                (-6., 62.),
            ],
        );
        r.poly(0x411f36, &[(-14., 88. + bob), (-37., 33.), (-12., 42.)]);
        for side in [-1., 1.] {
            let foot = side * (23. + moving * 12.);
            let knee = side * 15. + 7. + dive * 0.42;
            let end = (foot, 7.);
            let joint = (knee, 32. + bob * 0.4);
            r.limb((side * 9., 55. + bob), joint, 19., dark);
            r.limb(joint, end, 18., dark);
            r.limb((side * 9., 55. + bob), joint, 13., base);
            r.limb(joint, end, 12., mid);
            r.limb((knee + 5., 32. + bob * 0.4), (foot + 5., 11.), 3., light);
            r.bar(foot - 9., 0., 24., 10., dark);
            r.bar(foot - 5., 6., 17., 5., base);
            r.bar(knee - 8., joint.1 - 5., 17., 9., base);
            r.bar(knee - 5., joint.1 + 1., 14., 3., trim);
        }
        let torso = Rig {
            origin: r.at(lean * 0.48, bob),
            ..rig
        };
        let a = &torso;
        a.poly(
            dark,
            &[
                (-25., 97.),
                (20., 99.),
                (19., 60.),
                (29., 39.),
                (-26., 40.),
                (-20., 61.),
            ],
        );
        a.poly(
            mid,
            &[(-19., 94.), (15., 94.), (21., 82.), (9., 63.), (-13., 64.)],
        );
        a.poly(
            base,
            &[(-19., 90.), (4., 72.), (18., 79.), (8., 62.), (-17., 65.)],
        );
        a.poly(light, &[(10., 92.), (17., 89.), (21., 83.), (16., 80.)]);
        a.bar(-18., 56., 36., 7., 0x5d3224);
        a.bar(1., 55., 10., 9., trim);
        a.bar(4., 58., 5., 4., dark);
        for n in 0..3 {
            let h = 42. + n as f32 * 5.;
            a.bar(-22. + n as f32, h, 42., 3.5, mid);
        }
        a.poly(cloth, &[(-4., 55.), (11., 55.), (15., 28.), (3., 35.)]);
        a.bar(3., 39., 3., 14., trim);
        let helm = Rig {
            origin: r.at(lean + 4., bob),
            ..rig
        };
        let h = &helm;
        // Scarf, visor, crest
        h.poly(
            dark,
            &[
                (-22., 110.),
                (-13., 127.),
                (9., 130.),
                (19., 118.),
                (17., 95.),
                (0., 90.),
                (-17., 95.),
            ],
        );
        h.poly(
            mid,
            &[
                (-18., 111.),
                (-10., 125.),
                (7., 126.),
                (16., 117.),
                (13., 98.),
                (-13., 97.),
            ],
        );
        h.poly(
            base,
            &[
                (-18., 109.),
                (-8., 122.),
                (-5., 101.),
                (11., 96.),
                (-13., 97.),
            ],
        );
        h.poly(
            light,
            &[
                (-13., 121.),
                (-6., 127.),
                (8., 127.),
                (15., 118.),
                (3., 122.),
            ],
        );
        h.bar(-9., 107., 28., 8., dark);
        h.bar(-8., 115., 26., 2., trim);
        h.bar(2., 109., 15., 3., if hero { 0x87ebfd } else { 0xff542c });
        h.bar(10., 96., 3., 27., trim);
        for i in 0..3 {
            h.bar(i as f32 * 4. - 2., 99., 2., 5., dark);
        }
        if self.class == 3 || self.class == 5 {
            h.poly(
                cloth,
                &[
                    (-25., 97.),
                    (-24., 121.),
                    (-9., 137.),
                    (18., 121.),
                    (-8., 117.),
                ],
            );
        }
        if self.boss || self.class == 2 {
            for s in [-1., 1.] {
                h.poly(
                    trim,
                    &[
                        (s * 12., 121.),
                        (s * 26., 131.),
                        (s * 31., 146.),
                        (s * 28., 122.),
                        (s * 16., 113.),
                    ],
                );
            }
        }
        if self.boss || self.elite {
            for x in [-12., 0., 12.] {
                h.poly(
                    trim,
                    &[
                        (x - 6., 123.),
                        (x, if x == 0. { 147. } else { 138. }),
                        (x + 6., 123.),
                    ],
                );
            }
            h.bar(-16., 121., 33., 4., trim);
        }
        h.bar(-20., 90., 37., 9., cloth);
        if hero || self.boss {
            h.poly(
                cloth,
                &[
                    (-11., 98.),
                    (-38., 108. + wave),
                    (-68., 100. + wave),
                    (-tail - 21., 111. + wave),
                    (-60., 87. + wave),
                    (-39., 95. + wave),
                ],
            );
            h.poly(
                0xff6c36,
                &[
                    (-13., 97.),
                    (-40., 105. + wave),
                    (-75., 100. + wave),
                    (-37., 100. + wave),
                ],
            );
            h.poly(
                cloth,
                &[
                    (-15., 97.),
                    (-52., 83. - wave),
                    (-tail - 10., 84. + wave),
                    (-49., 76. - wave),
                ],
            );
        }
        let ang = if self.parry {
            1.43
        } else if self.wind {
            2.06
        } else if swing {
            let v = ((self.anim - 0.095) * 2.65).clamp(0., 1.);
            if self.upward {
                -0.74 + v * 2.12 - ((self.anim - 0.61) * 2.).max(0.)
            } else if self.heavy {
                2.27 - v * 3.04 + ((self.anim - 0.68) * 4.6).max(0.)
            } else {
                1.83 - v * 2.43 + ((self.anim - 0.65) * 3.).max(0.)
            }
        } else if self.dash {
            -0.12
        } else if self.equip == 1 {
            0.16
        } else {
            0.69
        };
        let palm = if self.wind {
            (6., 105.)
        } else if swing {
            if self.upward {
                (48., 53. + self.anim * 42.)
            } else {
                (47., 79. - self.anim * 17.)
            }
        } else {
            (32., 63.)
        };
        if swing && self.anim > 0.12 && self.anim < 0.71 {
            let center = a.at(palm.0, palm.1);
            let rgb = if hero {
                if self.heavy {
                    0xffb639
                } else {
                    0x93f9ff
                }
            } else {
                0xff4431
            };
            let rad = if self.heavy { 121. } else { 104. };
            let arc = |n: f32, d: f32| center + r.zoom * vec2(n.cos(), -n.sin()) * d;
            for i in 0..28 {
                let u = i as f32 / 28.;
                let theta = ang + u * if self.upward { -1.75 } else { 2.24 };
                let b = theta + if self.upward { -0.069 } else { 0.085 };
                let thick = rad * (1. - u) * 0.42;
                let c = alpha(rgb, (1. - u) * 0.77);
                draw_triangle(arc(theta, rad), arc(b, rad), arc(theta, rad - thick), c);
                draw_triangle(arc(theta, rad - thick), arc(b, rad), arc(b, rad - thick), c);
                let p = arc(theta, rad);
                let q = arc(b, rad);
                draw_line(p.x, p.y, q.x, q.y, 6. * (1. - u), alpha(0xfff9e5, 1. - u));
            }
        }
        if self.equip == 5 && !self.dash {
            a.weapon((-13., 65.), -0.71, 5, mid, trim);
        }
        if !self.dash {
            a.weapon(palm, ang, self.equip, light, trim);
        } else {
            draw_circle_lines(self.x, FLOOR - 65., 66., 3., alpha(0x9ed6fb, 0.4));
        }
        a.limb((-15., 83.), (-4., 62.), 21., dark);
        a.limb((-4., 62.), palm, 18., dark);
        a.limb((-13., 81.), (-4., 62.), 15., mid);
        a.limb((-4., 64.), palm, 12., mid);
        a.limb((-2., 67.), (palm.0, palm.1 + 4.), 3., light);
        a.poly(
            dark,
            &[
                (-32., 78.),
                (-26., 92.),
                (-11., 96.),
                (0., 87.),
                (-5., 74.),
                (-26., 71.),
            ],
        );
        a.poly(
            mid,
            &[
                (-29., 80.),
                (-24., 90.),
                (-12., 93.),
                (-4., 86.),
                (-7., 78.),
            ],
        );
        a.poly(light, &[(-26., 87.), (-16., 94.), (-7., 90.), (-16., 90.)]);
        // Brass rivets and edges catch light even against dark scenery.
        for x in [-25., -18., -11.] {
            a.bar(x, 81., 2.2, 2.2, trim);
        }
        if hero || self.boss || self.elite {
            a.limb((-18., 88.), (-4., 84.), 2., trim);
            a.limb((-19., 75.), (-8., 55.), 2., trim);
            h.limb((-14., 106.), (-8., 98.), 2., trim);
            h.limb((-13., 122.), (5., 126.), 2., trim);
            for i in 0..3 {
                a.bar(-20. + i as f32 * 6., 46., 2., 5., trim);
            }
        }
        if self.boss {
            let sig = h.at(-3., 128.);
            diamond(sig.x, sig.y, 7., ink(cloth));
            diamond(sig.x, sig.y, 3., ink(trim));
            for i in 0..=self.act % 4 {
                let x = -28. + 6. * i as f32;
                a.poly(
                    trim,
                    &[(x, 91.), (x - 5., 105. + i as f32 * 2.), (x + 5., 90.)],
                );
            }
        }
        a.bar(-28., 77., 22., 3., trim);
        a.bar(palm.0 - 5., palm.1 - 6., 12., 12., base);
        if self.class == 4 || self.parry {
            let x = 25.;
            a.poly(
                trim,
                &[
                    (x - 21., 91.),
                    (x + 20., 93.),
                    (x + 18., 55.),
                    (x, 35.),
                    (x - 18., 54.),
                ],
            );
            a.poly(
                base,
                &[
                    (x - 17., 88.),
                    (x + 17., 89.),
                    (x + 14., 55.),
                    (x, 41.),
                    (x - 14., 56.),
                ],
            );
            a.bar(x - 2., 48., 4., 36., trim);
            a.bar(x - 12., 70., 24., 4., trim);
            if self.parry {
                let v = a.at(x, 68.);
                draw_circle_lines(v.x, v.y, 58., 4., ink(0x96fff7));
            }
        }
    }
}
