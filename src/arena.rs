use crate::{battle::*, knight::*, ui::Ui};
use macroquad::miniquad::{Comparison, PipelineParams};
use macroquad::{
    camera::{Camera, Projection},
    prelude::*,
};
use std::cell::RefCell;

pub struct Arena {
    _stone: Texture2D,
    shaded: Material,
    depth: Material,
    map: RenderTarget,
    camera: RefCell<Option<(usize, i32, Vec3, f32)>>,
    scene: RefCell<Option<(usize, Model)>>,
}
fn shader(depth: bool) -> Material {
    let fragment = if depth {
        r#"#version 100
precision highp float;
void main(){
 float z=gl_FragCoord.z*255.;
 gl_FragColor=vec4(floor(z)/255.,fract(z),0.,1.);
}"#
    } else {
        include_str!("arena.frag")
    };
    let uniforms = if depth {
        vec![]
    } else {
        use UniformType::*;
        vec![
            ("SunVP", Mat4),
            ("Eye", Float3),
            ("Sun", Float3),
            ("Hue", Float3),
            ("Focus", Float3),
            ("Rival", Float3),
            ("Pulse", Float4),
        ]
        .into_iter()
        .map(|(n, t)| UniformDesc::new(n, t))
        .collect()
    };
    load_material(
        ShaderSource::Glsl {
            vertex: include_str!("arena.vert"),
            fragment,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                ..Default::default()
            },
            uniforms,
            textures: if depth {
                vec![]
            } else {
                vec!["Stone".into(), "Shadow".into(), "Sky".into()]
            },
        },
    )
    .expect("arena shader")
}
impl Arena {
    pub fn new() -> Self {
        let map = render_target_ex(
            1536,
            1536,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        map.texture.set_filter(FilterMode::Nearest);
        let stone = Texture2D::from_file_with_format(
            include_bytes!("../assets/stone.png"),
            Some(ImageFormat::Png),
        );
        // The shader samples the paving at grazing angles. Trilinear filtering
        // prevents the fine mortar pattern from shimmering during a roll.
        let texture = stone.raw_miniquad_id();
        // SAFETY: this runs on the render thread before issuing any draws.
        let gl = unsafe { macroquad::window::get_internal_gl() };
        use macroquad::miniquad::{MipmapFilterMode, TextureWrap};
        gl.quad_context
            .texture_set_wrap(texture, TextureWrap::Repeat, TextureWrap::Repeat);
        gl.quad_context.texture_generate_mipmaps(texture);
        gl.quad_context
            .texture_set_filter(texture, FilterMode::Linear, MipmapFilterMode::Linear);
        let shaded = shader(false);
        shaded.set_texture("Stone", stone.clone());
        shaded.set_texture("Shadow", map.texture.clone());
        Self {
            map,
            _stone: stone,
            shaded,
            depth: shader(true),
            camera: RefCell::new(None),
            scene: RefCell::new(None),
        }
    }
    pub fn render(&self, ui: &Ui, g: &Battle, scene: usize, sky: &Texture2D) {
        let t = g.t as f32 / 60.;
        let hero = pos(g.x, g.z);
        let rival = g
            .enemies
            .iter()
            .min_by_key(|e| ((e.x - g.x).hypot(e.z - g.z)) as i32)
            .map_or(hero + Vec3::X * g.face, |e| pos(e.x, e.z));
        let mut lo = hero;
        let mut hi = hero;
        for e in &g.enemies {
            let p = pos(e.x, e.z);
            lo = lo.min(p);
            hi = hi.max(p)
        }
        let span = hi - lo;
        let boss = g.mode == 9;
        let focus = (hi + lo) * 0.5;
        let mut target = focus + Vec3::Y * if boss { 1.37 } else { 1.01 };
        let mut dist =
            if boss { 5.52 } else { 4.26 } + (span.x - 2.15).max(0.) * 0.82 + span.z * 0.71;
        // Smooth large jumps when reinforcements arrive or a target falls.
        let mut camera = self.camera.borrow_mut();
        if let Some((id, tick, last, range)) = *camera {
            if id == g.index && g.t >= tick && g.t - tick < 8 {
                let frames = g.t - tick;
                target = last.lerp(target, 1. - 0.78f32.powi(frames));
                dist = range
                    + (dist - range)
                        * (1. - (if range < dist { 0.63f32 } else { 0.88f32 }).powi(frames));
            }
        }
        *camera = Some((g.index, g.t, target, dist));
        if !g.save.still {
            target += vec3((t * 128.).cos(), (t * 81.).sin() * 0.65, 0.) * g.shake * 0.004;
        }
        let (orbit_s, orbit_c) = (g.orbit - 0.32).sin_cos();
        let eye = target
            + vec3(
                orbit_s * dist,
                (dist - 4.2) * 0.295 + 0.65,
                orbit_c * dist + span.z * 0.13,
            );
        let (w, h) = (screen_width(), screen_height());
        let k = (w / 1280.).min(h / 720.);
        let viewport = Some((
            ((w - 1280. * k) * 0.5) as i32,
            ((h - 720. * k) * 0.5) as i32,
            (1280. * k) as i32,
            (720. * k) as i32,
        ));
        let cam = Camera3D {
            up: Vec3::Y,
            position: eye,
            target,
            aspect: Some(16. / 9.),
            fovy: 40f32.to_radians(),
            viewport,
            z_near: 0.045,
            z_far: 65.,
            ..Default::default()
        };
        let cold = matches!(scene, 2 | 3 | 6 | 8);
        let sun = vec3(-0.76, 0.55, -0.78).normalize();
        let light = Camera3D {
            up: Vec3::Y,
            position: focus + sun * 17.,
            target: focus,
            aspect: Some(1.),
            fovy: 22.,
            projection: Projection::Orthographics,
            z_near: 0.1,
            z_far: 36.,
            render_target: Some(self.map.clone()),
            ..Default::default()
        };
        let people = fighters(g, t);
        let mut arena = self.scene.borrow_mut();
        if arena.as_ref().is_none_or(|(s, _)| *s != scene) {
            *arena = Some((scene, scenery(scene)))
        }
        let scenery = &arena.as_ref().unwrap().1;
        // The high valley sits beyond the arena. Its parallax is smaller than the parapet's.
        draw_texture_ex(
            sky,
            -65. - target.x * 3. - 32. * g.orbit,
            -124. - dist * 10.,
            if cold {
                Color::new(0.81, 0.91, 1., 1.)
            } else {
                WHITE
            },
            DrawTextureParams {
                dest_size: Some(vec2(1410., 793.)),
                ..Default::default()
            },
        );
        push_camera_state();
        set_camera(&light);
        clear_background(WHITE);
        gl_use_material(&self.depth);
        people.draw();
        scenery.draw();
        set_camera(&cam);
        let mat = &self.shaded;
        let hue = match scene {
            2 | 3 | 8 => vec3(0.82, 1.36, 1.95),
            6 | 9 => vec3(1.4, 1.3, 1.65),
            4 | 7 => vec3(2.53, 0.79, 0.35),
            _ => vec3(2.44, 1.55, 0.84),
        };
        mat.set_texture("Sky", sky.clone());
        mat.set_uniform("SunVP", light.matrix());
        for (key, val) in [
            ("Eye", eye),
            ("Hue", hue),
            ("Sun", sun),
            ("Focus", hero),
            ("Rival", rival),
        ] {
            mat.set_uniform(key, val)
        }
        let impact = if g.stop > 0 || g.flash > 0 {
            (hero + rival) * 0.5 + Vec3::Y * 1.07
        } else {
            hero + vec3(g.face * 0.65, g.charge as f32 * 0.021, 0.)
        };
        mat.set_uniform("Pulse", impact.extend(1. + 0.17 * (t * 16.).sin()));
        gl_use_material(mat);
        scenery.draw();
        people.draw();
        gl_use_default_material();
        pop_camera_state();
        let proj = cam.matrix();
        let screen = |p: Vec3| {
            let q = proj * p.extend(1.);
            vec2(640. * (1. + q.x / q.w), 360. * (1. - q.y / q.w))
        };
        for i in -3..=3 {
            let p = vec3(i as f32 * 4.5, 1.18, -3.98);
            let u = screen(p);
            let scale = (u.y - screen(p + Vec3::Y).y).abs();
            if u.x < -90. || u.x > 1370. {
                continue;
            }
            if g.enemies
                .iter()
                .any(|e| (screen(pos(e.x, e.z)).x - u.x).abs() < 78.)
                || (screen(hero).x - u.x).abs() < 81.
            {
                continue;
            }
            let r = scale * 0.23;
            glow(u.x, u.y, r * 2.54, 0xff6413);
            for j in 0..29 {
                let y = j as f32;
                let f = (t * 1.51 + y * 0.239).fract();
                let w = y * 2.399;
                let x = r * (w.cos() * 0.74 * (1. - f) + (t * 7. + y).sin() * 0.08 + 0.28 * f);
                let a = u + vec2(x, r * (0.33 - f * 1.79));
                let q = vec2(
                    0.14 * r * (w + t * 13.).sin(),
                    -r * (0.39 + 0.48 * w.sin().abs()),
                );
                let width = r * (1. - f) * 0.26;
                draw_triangle(
                    a - vec2(width, 0.),
                    a + vec2(width, 0.),
                    a + q,
                    alpha(if f < 0.4 { 0xffe38a } else { 0xff5415 }, 0.86 * (1. - f)),
                );
            }
        }
        let snow = scene == 3;
        let rain = matches!(scene, 6 | 7 | 9);
        if scene == 9 && !g.save.still && g.t % 399 < 5 {
            crate::ui::rect(0., 0., 1280., 720., 0x9ed6ff, 0.13);
        }
        for i in 0..if snow || rain { 360 } else { 107 } {
            let n = i as f32;
            let h = (n * 5.13 + t * (if rain { 10.5 } else { 0.31 + n % 1.7 })) % 5.;
            let a = screen(vec3(
                (n * 3.123 + t * 0.227) % 18. - 9.,
                if snow || rain { 5. - h } else { h },
                (n * 8.21) % 6. - 4.46,
            ));
            if rain {
                draw_line(a.x, a.y, a.x + 4., a.y + 17., 1., alpha(0xb6e0ff, 0.235));
                continue;
            }
            if snow {
                draw_circle(
                    a.x,
                    a.y,
                    1. + n % 1.67,
                    alpha(0xf2f7ff, 0.49 + 0.28 * n.cos()),
                );
                continue;
            }
            draw_line(
                a.x,
                a.y,
                a.x + 1.2,
                a.y - 2.6,
                1.63,
                alpha(
                    if cold { 0x9ecaff } else { 0xffc177 },
                    0.55 + 0.39 * (t * 4. + n).cos(),
                ),
            );
        }
        for e in &g.enemies {
            let p = pos(e.x, e.z);
            let a = screen(
                p + Vec3::Y
                    * if e.boss() {
                        3.08
                    } else if e.elite {
                        2.39
                    } else {
                        2.13
                    },
            );
            if !e.boss() {
                ui.center(NAMES[e.kind], a.x, a.y - 11., 17, 0xf6efdc);
                crate::ui::bar(
                    a.x - 45.,
                    a.y,
                    90.,
                    5.,
                    e.hp as f32 / e.max as f32,
                    0xcf4529,
                );
            }
            if e.warn > 0 {
                let f = 1. - e.warn as f32 / e.wind as f32;
                let y = if e.boss() {
                    (a.y - 4.).max(193.)
                } else {
                    a.y - 56.
                };
                glow(a.x, y, 46., 0xff2804);
                diamond(
                    a.x,
                    y,
                    16. + f * 5.,
                    ink(if e.warn <= 12 { 0xff6e1b } else { 0x970e0e }),
                );
                ui.center("!", a.x, y + 7., 22, 0xfff1c5);
                crate::ui::bar(a.x - 37., y + 25., 74., 4., f, 0xffbd4a);
            }
        }
        if g.charge > 0 {
            let a = screen(hero + Vec3::Y * 2.12);
            crate::ui::bar(a.x - 52., a.y, 104., 6., g.charge as f32 / 40., 0xffba42);
        }
        if g.swing > 0 && g.kind != 4 {
            let f = 1. - g.swing as f32 / g.duration as f32;
            if (0.14..0.8).contains(&f) {
                let at = |u: f32| {
                    let angle = (1.31 - u * 3.2) * if g.kind == 1 { -1. } else { 1. };
                    screen(
                        hero + vec3(
                            g.face * (0.4 + 1.28 * angle.cos()),
                            1.04 + 0.96 * angle.sin(),
                            0.33 - (u - 0.4) * 0.8,
                        ),
                    )
                };
                let mut a = at(f);
                for j in 1..=32 {
                    let x = j as f32 / 32.;
                    let b = at(f - x * (f - 0.12).min(0.34));
                    let opacity = (1. - x) * (1. - f);
                    for (width, c, k) in [
                        (41., 0xff8522, 0.15),
                        (13., 0xffb43d, 0.51),
                        (3.5, 0xfff1bb, 1.46),
                    ] {
                        draw_line(a.x, a.y, b.x, b.y, width * (1. - x), alpha(c, k * opacity));
                    }
                    a = b;
                }
            }
        }
        for b in &g.bolts {
            let a = screen(pos(b.x, b.z) + Vec3::Y * 0.88);
            let w = screen(pos(b.x - b.vx * 6., b.z) + Vec3::Y * 0.88);
            let tint = if b.back { 0x50fddd } else { 0xff1453 };
            glow(a.x, a.y, 64., tint);
            draw_line(a.x, a.y, w.x, w.y, 11., alpha(tint, 0.75));
            draw_circle(a.x, a.y, 12., ink(tint));
            diamond(a.x, a.y, 9., WHITE);
        }
        let point = |x: f32, y: f32, z: f32| {
            screen(vec3((x - 640.) / 88., (FLOOR - y) / 88., z / 88. + 0.13))
        };
        for p in &g.sparks {
            let a = point(p.x, p.y, p.z);
            let b = point(p.x - p.vx * 1.31, p.y - p.vy * 1.31, p.z - p.vz * 1.31);
            let f = p.left as f32 / 13.;
            draw_line(a.x, a.y, b.x, b.y, 6.4, alpha(p.tint, 0.26 * f));
            draw_line(a.x, a.y, b.x, b.y, 2.25, alpha(p.tint, f));
        }
        for s in &g.labels {
            let a = point(s.x, s.y, s.z);
            ui.center(
                &s.value,
                a.x.clamp(60., 1220.),
                a.y.clamp(147., 551.),
                if s.value.ends_with('!') { 39 } else { 29 },
                s.tint,
            );
        }
    }
}
