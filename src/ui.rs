use crate::{battle::*, book::*, knight::*};
use macroquad::prelude::*;
pub const PALE: u32 = 0xfff2d6;
pub const GOLD: u32 = 0xf6c77d;
pub const MUTED: u32 = 0xb0c0c6;
pub const DARK: u32 = 0x0b101b;
pub const MINT: u32 = 0x7cedd3;
pub struct Ui {
    pub font: Font,
    art: Vec<Texture2D>,
    pub time: f32,
    pub mouse: Vec2,
}
pub fn rect(x: f32, y: f32, w: f32, h: f32, rgb: u32, a: f32) {
    draw_rectangle(x, y, w, h, alpha(rgb, a));
}
pub fn line(x: f32, y: f32, w: f32, rgb: u32) {
    rect(x, y, w, 1., rgb, 0.46);
}
pub fn card(x: f32, y: f32, w: f32, h: f32) {
    rect(x, y, w, h, DARK, 0.93);
    draw_rectangle_lines(x, y, w, h, 2., alpha(GOLD, 0.48));
    for xx in [x, x + w] {
        for yy in [y, y + h] {
            diamond(xx, yy, 3., ink(GOLD));
        }
    }
}
fn bar(x: f32, y: f32, w: f32, h: f32, v: f32, col: u32) {
    rect(x - 2., y - 2., w + 4., h + 4., 0x080e19, 0.92);
    rect(x, y, w, h, 0x3a2d38, 1.);
    let t = w * v.clamp(0., 1.);
    rect(x, y, t, h, col, 1.);
    rect(x, y, t, 2., 0xffffff, 0.46);
    if t > 1. {
        rect(x + t - 2., y, 2., h, PALE, 0.86);
    }
}
fn shade(top: bool, length: f32, strength: f32) {
    for i in 0..72 {
        let x = i as f32 / 72.;
        let dy = length / 72.;
        rect(
            0.,
            if top {
                x * length
            } else {
                720. - x * length - dy
            },
            1280.,
            dy + 0.01,
            0x060d18,
            strength * (1. - x).powi(2),
        );
    }
}
impl Ui {
    pub fn load() -> Self {
        let data: [&[u8]; 6] = [
            include_bytes!("../assets/castle.png"),
            include_bytes!("../assets/chapel.png"),
            include_bytes!("../assets/forest.png"),
            include_bytes!("../assets/north.png"),
            include_bytes!("../assets/south.png"),
            include_bytes!("../assets/title.png"),
        ];
        let art = data
            .iter()
            .map(|bytes| {
                let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                t.set_filter(FilterMode::Linear);
                t
            })
            .collect();
        let font = load_ttf_font_from_bytes(include_bytes!("../assets/ash.ttf")).unwrap();
        // Upload one atlas before the first draw. Adding glyphs while drawing can evict earlier text.
        let text = include_str!("../assets/glyphs.txt")
            .chars()
            .collect::<Vec<_>>();
        font.populate_font_cache(&text, 32);
        font.populate_font_cache(&"灰烬之钟".chars().collect::<Vec<_>>(), 90);
        Self {
            font,
            art,
            time: 0.,
            mouse: Vec2::ZERO,
        }
    }
    pub fn text(&self, s: &str, x: f32, y: f32, size: u16, col: u32) {
        let p = TextParams {
            font: Some(&self.font),
            font_size: if size == 90 { 90 } else { 32 },
            font_scale: if size == 90 { 1. } else { size as f32 / 32. },
            color: alpha(0x060917, 0.87),
            ..Default::default()
        };
        draw_text_ex(s, x + 1., y + 2., p.clone());
        draw_text_ex(
            s,
            x,
            y,
            TextParams {
                color: ink(col),
                ..p
            },
        );
    }
    fn width(&self, s: &str, size: u16) -> f32 {
        measure_text(
            s,
            Some(&self.font),
            if size == 90 { 90 } else { 32 },
            if size == 90 { 1. } else { size as f32 / 32. },
        )
        .width
    }
    pub fn center(&self, s: &str, x: f32, y: f32, size: u16, col: u32) {
        self.text(s, x - self.width(s, size) / 2., y, size, col);
    }
    fn right(&self, s: &str, x: f32, y: f32, size: u16, col: u32) {
        self.text(s, x - self.width(s, size), y, size, col);
    }
    pub fn button(&self, s: &str, x: f32, y: f32, w: f32, h: f32, primary: bool) -> bool {
        let on = Rect::new(x, y, w, h).contains(self.mouse);
        let border = if on { PALE } else { GOLD };
        rect(
            x,
            y,
            w,
            h,
            if primary {
                if on {
                    0xc0512d
                } else {
                    0x92341f
                }
            } else if on {
                0x524034
            } else {
                DARK
            },
            0.95,
        );
        draw_rectangle_lines(
            x,
            y,
            w,
            h,
            if primary || on { 3. } else { 1.5 },
            alpha(border, if primary || on { 0.96 } else { 0.62 }),
        );
        if primary {
            diamond(x + 22., y + h / 2., 5., ink(GOLD));
            diamond(x + w - 22., y + h / 2., 5., ink(GOLD));
        }
        self.center(
            s,
            x + w / 2.,
            y + h / 2. + 7.,
            if primary { 23 } else { 19 },
            if on || primary { PALE } else { GOLD },
        );
        on && is_mouse_button_pressed(MouseButton::Left)
    }
    pub fn background(&self, id: usize, act: usize) {
        let (tex, source) = if id < 3 || id == 11 {
            (&self.art[if id == 11 { 5 } else { id }], None)
        } else {
            let t = &self.art[3 + (id - 3) / 4];
            let w = t.width() / 2.;
            let h = t.height() / 2.;
            let k = (id - 3) % 4;
            (
                t,
                Some(Rect::new(
                    (k % 2) as f32 * w + 2.,
                    (k / 2) as f32 * h + 2.,
                    w - 4.,
                    h - 4.,
                )),
            )
        };
        let baseline = [
            0.772, 0.757, 0.746, 0.816, 0.82, 0.82, 0.803, 0.768, 0.79, 0.75, 0.75, 0.764,
        ][id];
        let height = if id == 11 { 720. } else { FLOOR / baseline };
        let top = if height < 720. { 720. - height } else { 0. };
        let color = if act >= 10 && id != 11 {
            [0xbac7ff, 0xffccb4, 0xffbbdb, 0xffe1ab][act % 4]
        } else {
            0xffffff
        };
        draw_texture_ex(
            tex,
            -6.,
            -3.,
            ink(color),
            DrawTextureParams {
                source,
                dest_size: Some(vec2(1292., height + 4.)),
                ..Default::default()
            },
        );
        if top > 2. {
            rect(0., height, 1280., top, DARK, 1.);
        }
        if id != 11 {
            rect(0., FLOOR + 1., 1280., 169., DARK, 0.53);
            rect(0., FLOOR, 1280., 3., 0x080c1b, 0.86);
            line(0., FLOOR, 1280., GOLD);
        }
        shade(true, 247., 0.84);
        shade(false, 184., 0.94);
        for i in 0..70 {
            let n = i as f32;
            let t = self.time;
            let x = (n * 327.764 + t * (8. + n % 12.) + 15. * (t + n).sin()) % 1290.;
            let y = if id == 3 {
                (n * 67. + 42. * t) % 552.
            } else {
                552. - (n * 31.2 + t * (12. + n % 32.)) % 552.
            };
            let c = if id == 3 || id == 2 {
                0xbffff9
            } else {
                0xffb24d
            };
            rect(
                x,
                y,
                1.5 + n % 3.,
                1.6 + n % 3.,
                c,
                0.48 + 0.38 * (t * 2. + n).sin(),
            );
        }
    }
    pub fn title(&self, s: &Save) -> usize {
        self.background(11, 0);
        let x = 301.;
        self.center("A   S   H   B   E   L   L", x, 166., 24, GOLD);
        self.center("灰烬之钟", x, 269., 90, PALE);
        line(107., 303., 173., GOLD);
        diamond(x, 303., 7., ink(GOLD));
        line(322., 303., 173., GOLD);
        self.center("钟响十三次，王国忘了你的名字。", x, 354., 23, PALE);
        let mut choice = 0;
        if self.button(
            if s.done == 0 {
                "踏上征途    ENTER"
            } else {
                "继续旅程    ENTER"
            },
            130.,
            415.,
            342.,
            61.,
            true,
        ) {
            choice = 1;
        }
        if self.button("操作与设置    H", 130., 490., 342., 52., false) {
            choice = 2;
        }
        if self.button("退出游戏    ESC", 130., 556., 342., 52., false) {
            choice = 3;
        }
        self.text(
            &format!("主线进度    {:03}  /  200", s.done),
            131.,
            663.,
            18,
            MUTED,
        );
        self.right("ASHBELL    1.0", 1228., 669., 16, MUTED);
        choice
    }
    pub fn camp(&self, b: &[Chapter], index: usize, s: &Save, mode: usize) -> usize {
        let c = b[index];
        let mut choice = 0;
        self.background(c.scene, index / 10);
        rect(0., 0., 1280., 720., DARK, 0.22);
        self.text("灰烬之钟", 58., 71., 35, PALE);
        self.right(
            &format!("已完成    {:03} / 200      ·      自动存档", s.done),
            1223.,
            65.,
            19,
            PALE,
        );
        card(56., 124., 702., 474.);
        self.text(
            &format!("第 {:02} 幕     /     {}", index / 10 + 1, c.act),
            93.,
            181.,
            23,
            GOLD,
        );
        self.text(
            &format!("{:03}    {}", index + 1, c.title),
            91.,
            260.,
            47,
            PALE,
        );
        line(94., 289., 620., GOLD);
        let chars = c.story.chars().collect::<Vec<_>>();
        let mut split = chars.len().min(25);
        if chars.len() > 25 {
            split = (11..=25)
                .rev()
                .find(|i| "，。！、？".contains(chars[i - 1]))
                .unwrap_or(22);
            if chars.len() - split < 5 {
                split = chars.len() / 2;
            }
            if "，。！、？".contains(chars[split]) {
                split += 1;
            }
        }
        for (i, chunk) in [&chars[..split], &chars[split..]].iter().enumerate() {
            self.text(
                &chunk.iter().collect::<String>(),
                94.,
                343. + i as f32 * 40.,
                24,
                PALE,
            );
        }
        self.text(
            &format!(
                "目标     {}{}",
                RULES[mode],
                if mode == 9 {
                    format!("  ·  {}", c.lord)
                } else {
                    String::new()
                }
            ),
            94.,
            if s.relic > 0 { 419. } else { 456. },
            22,
            GOLD,
        );
        if s.relic > 0 {
            let (name, hint) = RELICS[s.relic - 1];
            if self.button(&format!("信物    {name}   T"), 94., 441., 234., 39., false) {
                choice = 10;
            }
            self.text(hint, 344., 469., 19, MINT);
        }
        for j in 0..10 {
            let k = index / 10 * 10 + j;
            let x = 116. + j as f32 * 64.;
            let col = if k == index {
                PALE
            } else if k <= s.done {
                GOLD
            } else {
                0x566171
            };
            if j != 9 {
                line(x, 518., 64., col);
            }
            diamond(x, 518., if k == index { 13. } else { 7. }, ink(col));
            if k == index {
                diamond(x, 518., 6., ink(0xba442a));
            }
            if k <= s.done
                && self.mouse.distance(vec2(x, 518.)) < 25.
                && is_mouse_button_pressed(MouseButton::Left)
            {
                choice = 20 + j;
            }
        }
        self.center(
            "←  上一章        A / D  切换幕        下一章  →",
            407.,
            567.,
            18,
            MUTED,
        );
        card(787., 124., 436., 474.);
        self.text(&format!("守钟人   Lv. {}", s.level()), 822., 180., 27, PALE);
        self.text(
            &format!(
                "生命 {}     攻击 {}     药剂 {}",
                s.hp(),
                s.power() as i32,
                s.flasks()
            ),
            822.,
            220.,
            20,
            MINT,
        );
        line(822., 242., 366., GOLD);
        self.text(&format!("属性点   {}", s.points()), 822., 281., 20, GOLD);
        if self.button("重置  R", 1080., 252., 106., 38., false) {
            choice = 6;
        }
        for (j, name) in STATS.iter().enumerate() {
            let y = 330. + j as f32 * 48.;
            self.text(&format!("{}    +{}", name, s.stats[j]), 822., y, 21, PALE);
            if self.button(&format!("+    {}", j + 1), 1098., y - 29., 88., 37., false) {
                choice = 3 + j;
            }
        }
        line(822., 451., 366., GOLD);
        if self.button(
            &format!("{}      Q 切换", WEAPONS[s.weapon]),
            822.,
            471.,
            364.,
            45.,
            false,
        ) {
            choice = 2;
        }
        self.center(ARTS[s.weapon], 1004., 555., 20, PALE);
        if self.button("返回    ESC", 56., 625., 176., 55., false) {
            choice = 7;
        }
        if self.button("操作与设置    H", 249., 625., 220., 55., false) {
            choice = 8;
        }
        if self.button("最新章节    TAB", 486., 625., 272., 55., false) {
            choice = 9;
        }
        if self.button(
            if index < s.done {
                "重温本章    ENTER"
            } else {
                "进入战斗    ENTER"
            },
            787.,
            625.,
            436.,
            55.,
            true,
        ) {
            choice = 1;
        }
        choice
    }
    pub fn fight(&self, g: &Battle, c: Chapter) {
        self.background(c.scene, g.index / 10);
        let t = self.time;
        if g.hazard > 0 {
            let x = g.spot;
            rect(x - 78., 0., 156., FLOOR, 0xff5626, 0.2);
            rect(x - 78., FLOOR - 6., 156., 6., 0xff5824, 1.);
            if g.hazard < 7 {
                draw_line(x - 38., 0., x + 16., 287., 12., ink(PALE));
                draw_line(x + 16., 287., x, 550., 12., ink(PALE));
            }
        }
        if g.swing > 0 && g.kind == 4 {
            let u = 1. - g.swing as f32 / g.duration as f32;
            for j in 0..4 {
                draw_circle_lines(
                    g.x,
                    FLOOR - 60.,
                    (u * 780. - j as f32 * 31.).max(1.),
                    10.,
                    alpha(GOLD, 1. - u),
                );
            }
        }
        for e in &g.enemies {
            if e.warn > 0 && !e.spell() {
                let reach = e.reach() + 27.;
                rect(
                    if e.face > 0. { e.x } else { e.x - reach },
                    FLOOR - 8.,
                    reach,
                    7.,
                    0xeb331c,
                    0.96,
                );
            }
            Figure::foe(e, t, g.index / 10).paint();
            let y = if e.boss() {
                FLOOR - 256.
            } else if e.elite {
                FLOOR - 206.
            } else {
                FLOOR - 180.
            };
            if !e.boss() {
                self.center(NAMES[e.kind], e.x, y - 11., 18, PALE);
                bar(e.x - 46., y, 92., 7., e.hp as f32 / e.max as f32, 0xe44834);
            }
            if e.warn > 0 {
                let v = 1. - e.warn as f32 / e.wind as f32;
                let x = e.x;
                let y = y - 51.;
                glow(x, y, 35., 0xe53016);
                diamond(
                    x,
                    y,
                    18. + v * 5.,
                    ink(if e.warn <= 12 { 0xff8027 } else { 0x9a151a }),
                );
                self.center("!", x, y + 8., 26, PALE);
                bar(x - 37., y + 27., 74., 4., v, GOLD);
            }
        }
        if g.charge > 0 {
            glow(g.x, FLOOR - 99., 50. + g.charge as f32, GOLD);
            bar(
                g.x - 58.,
                FLOOR - 181.,
                116.,
                7.,
                g.charge as f32 / 40.,
                GOLD,
            );
        }
        if g.inv == 0 || g.inv % 5 != 1 || g.dash > 0 {
            Figure::hero(g, t).paint();
        }
        for p in &g.bolts {
            let c = if p.back { MINT } else { 0xff2b5d };
            let y = FLOOR - 74.;
            glow(p.x, y, 50., c);
            draw_line(p.x, y, p.x - p.vx * 6., y, 9., alpha(c, 0.72));
            draw_circle(p.x, y, 14., ink(c));
            diamond(p.x, y, 10., ink(PALE));
        }
        for p in &g.sparks {
            draw_line(
                p.x,
                p.y,
                p.x - p.vx * 1.6,
                p.y - p.vy * 1.4,
                3.4,
                alpha(p.tint, p.left as f32 / 9.),
            );
        }
        for s in &g.labels {
            self.center(
                &s.value,
                s.x.clamp(60., 1220.),
                s.y,
                if s.value.ends_with('!') { 39 } else { 29 },
                s.tint,
            );
        }
        if !g.save.still {
            if g.flash > 0 {
                rect(0., 0., 1280., 720., 0xffebc8, g.flash as f32 * 0.037);
            }
            if g.hurt > 0 {
                rect(0., 0., 1280., 720., 0xbd2112, g.hurt as f32 * 0.016);
            }
        }
        shade(true, 225., 0.51);
        self.text(
            &format!("守钟人    Lv. {}", g.save.level()),
            47.,
            51.,
            22,
            PALE,
        );
        self.right(&format!("{} / {}", g.hp, g.save.hp()), 368., 51., 19, PALE);
        bar(
            48.,
            66.,
            320.,
            16.,
            g.hp as f32 / g.save.hp() as f32,
            0xd33621,
        );
        bar(48., 90., 320., 7., g.energy / 100., 0x41cca3);
        bar(48., 105., 320., 7., g.fury / 100., GOLD);
        self.text(
            &format!("{}     ·     药剂 × {}", WEAPONS[g.save.weapon], g.potions),
            47.,
            144.,
            18,
            PALE,
        );
        if g.fury >= 100. {
            self.text("烈焰裁决就绪    U", 47., 177., 21, GOLD);
        }
        self.center(
            &format!("第 {:03} 章   ·   {}", g.index + 1, c.title),
            640.,
            54.,
            26,
            PALE,
        );
        self.center(RULES[g.mode], 640., 90., 19, GOLD);
        self.right(
            &if g.mode == 3 {
                format!("坚守    {} 秒", (1559 - g.t) / 60)
            } else {
                format!("波次    {} / {}", g.wave, g.waves)
            },
            1234.,
            54.,
            24,
            PALE,
        );
        self.right("ESC   暂停", 1234., 91., 18, MUTED);
        if g.mode == 9 {
            if let Some(e) = g.enemies.first() {
                self.center(
                    c.lord,
                    640.,
                    133.,
                    23,
                    if e.phase { 0xff8755 } else { GOLD },
                );
                bar(398., 147., 484., 13., e.hp as f32 / e.max as f32, 0xc13436);
            }
        }
        if g.streak >= 2 {
            self.right(&format!("{}  连击", g.streak), 1224., 191., 35, GOLD);
        }
        if g.next > 0 && g.result == Outcome::Playing {
            self.center("援军将至", 640., 280., 30, PALE);
        }
        self.center(
            if g.mode == 5 {
                "击败咒术师即可驱散他召唤的剑卫"
            } else if g.mode == 9 {
                "首领半血后狂怒    ·    抓住预警末尾的时机弹反"
            } else if g.mode == 4 {
                "盾卫会抵挡轻击    ·    用重击或绕后破防"
            } else {
                "红色预警即将蓄满时按 L 弹反    ·    按住 J 连斩，按住 K 蓄力后松开"
            },
            640.,
            611.,
            20,
            PALE,
        );
        let items = [
            ("A D", "移动"),
            ("J", "轻击"),
            ("K", "重击"),
            ("空格", "翻滚"),
            ("L", "弹反"),
            ("U", "裁决"),
            ("E", "药剂"),
        ];
        for (i, (key, action)) in items.iter().enumerate() {
            let x = 67. + i as f32 * 168.;
            let c = if i == 5 && g.fury < 100. || i == 6 && g.potions == 0 {
                0x78838d
            } else {
                GOLD
            };
            draw_rectangle_lines(x, 642., 62., 40., 2., alpha(c, 0.76));
            self.center(key, x + 31., 670., 20, c);
            self.text(action, x + 77., 670., 21, PALE);
        }
    }
    pub fn help(&self, s: &Save, paused: bool) -> usize {
        rect(0., 0., 1280., 720., DARK, 0.73);
        card(195., 52., 890., 616.);
        self.center(
            if paused {
                "战斗暂停"
            } else {
                "操作与设置"
            },
            640.,
            122.,
            38,
            GOLD,
        );
        for (j, (key, note)) in [
            ("A / D   或   ← / →", "左右移动，停步时自动面向最近敌人"),
            ("J    /    K", "按住轻击三连斩，按住重击蓄力后松开"),
            ("空格    /    L", "无敌翻滚，预警将满时弹反并反射飞弹"),
            ("U    /    E", "金色怒气满时施放裁决，药剂回复一半生命"),
            ("1 / 2 / 3", "营地提升攻击、生命、暴击与体力恢复"),
            ("Q    /    R", "营地切换武器或免费重置属性点"),
        ]
        .iter()
        .enumerate()
        {
            self.text(key, 252., 187. + j as f32 * 47., 21, GOLD);
            self.text(note, 470., 187. + j as f32 * 47., 22, PALE);
        }
        line(250., 458., 780., GOLD);
        let mut choice = 0;
        for (i, item) in [
            if s.muted {
                "声音关  M"
            } else {
                "声音开  M"
            },
            if s.gentle {
                "剧情难度  F"
            } else {
                "标准难度  F"
            },
            if s.still {
                "震屏关  V"
            } else {
                "震屏开  V"
            },
        ]
        .iter()
        .enumerate()
        {
            if self.button(item, 250. + i as f32 * 266., 488., 246., 49., false) {
                choice = i + 1;
            }
        }
        if paused && self.button("撤回营地    B", 251., 574., 317., 53., false) {
            choice = 4;
        }
        if self.button(
            if paused {
                "继续    ESC"
            } else {
                "返回    ESC"
            },
            if paused { 591. } else { 413. },
            574.,
            438.,
            53.,
            true,
        ) {
            choice = 5;
        }
        choice
    }
    pub fn end(&self, g: &Battle, first: bool) -> usize {
        let win = g.result == Outcome::Won;
        rect(0., 0., 1280., 720., DARK, 0.65);
        card(301., 139., 678., 440.);
        self.center(&format!("第 {:03} 章", g.index + 1), 640., 202., 22, GOLD);
        self.center(
            if win { "战斗胜利" } else { "余火未熄" },
            640.,
            287.,
            51,
            PALE,
        );
        self.center(
            &format!(
                "击败 {} 人     ·     最高 {} 连击     ·     {} 秒",
                g.fallen,
                g.highest,
                g.t / 60
            ),
            640.,
            354.,
            23,
            MUTED,
        );
        let tip = if first && (g.index + 1).is_multiple_of(10) {
            "首领信物已装备    ·    营地按 T 切换"
        } else if first {
            "等级提升    ·    获得 1 点自由属性"
        } else if win {
            "重温完成    ·    主线进度保留"
        } else {
            "试试用翻滚躲开重击，或在设置中切换剧情难度"
        };
        self.center(tip, 640., 417., 22, GOLD);
        if self.button(
            if win {
                "继续    ENTER"
            } else {
                "再战    ENTER"
            },
            465.,
            457.,
            350.,
            58.,
            true,
        ) {
            return 1;
        }
        self.center("ESC   返回营地", 640., 554., 17, MUTED);
        0
    }
    pub fn finale(&self) -> bool {
        self.background(11, 0);
        rect(0., 0., 1280., 720., DARK, 0.55);
        self.center("第十四响", 640., 195., 60, PALE);
        self.center("200 / 200    ·    旅程完结", 640., 254., 22, GOLD);
        self.center(
            "里安沿着你刻下的裂纹，轻轻敲了最后一下。",
            640.,
            352.,
            26,
            PALE,
        );
        self.center(
            "钟声越过海港和雪山。每个人都想起了回家的路。",
            640.,
            402.,
            26,
            PALE,
        );
        self.center(
            "清晨，兄弟俩在铁匠铺前挂起一块新招牌。",
            640.,
            452.,
            26,
            PALE,
        );
        self.button("重温旅途    ENTER", 466., 547., 348., 61., true)
    }
}
