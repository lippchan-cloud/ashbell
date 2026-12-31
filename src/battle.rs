use crate::book::Save;
pub const FLOOR: f32 = 550.;
pub const NAMES: [&str; 7] = ["剑卫", "长枪兵", "巨斧手", "咒术师", "盾卫", "刺客", "领主"];
pub const RULES: [&str; 10] = [
    "击退全部守军",
    "击败精英决斗者",
    "突破两侧伏兵",
    "坚守二十五秒",
    "击破重甲守卫",
    "优先击杀咒术师",
    "避开落雷并清场",
    "迎击连续增援",
    "击败双生精英",
    "斩杀领主",
];
pub const SWORD: usize = 0;
pub const IMPACT: usize = 1;
pub const SLAM: usize = 2;
pub const GUARD: usize = 3;
pub const ROLL: usize = 4;
pub const HURT: usize = 5;
pub const ROAR: usize = 6;
pub const CLEAR: usize = 7;
pub const SELECT: usize = 8;
pub const HEAL: usize = 9;

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub dir: f32,
    pub depth: f32,
    pub light: bool,
    pub heavy: bool,
    pub dodge: bool,
    pub guard: bool,
    pub ult: bool,
    pub heal: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Playing,
    Won,
    Lost,
}
pub struct Foe {
    pub z: f32,
    pub x: f32,
    pub face: f32,
    pub vx: f32,
    pub hp: i32,
    pub max: i32,
    pub kind: usize,
    pub elite: bool,
    pub cd: i32,
    pub warn: i32,
    pub wind: i32,
    pub stun: i32,
    pub flash: i32,
    pub swing: i32,
    pub step: f32,
    pub style: usize,
    pub phase: bool,
    pub poise: i32,
    pub turns: usize,
}
impl Foe {
    pub fn reach(&self) -> f32 {
        [103., 175., 139., 550., 115., 198., 186.][self.kind]
    }
    pub fn boss(&self) -> bool {
        self.kind == 6
    }
    pub fn spell(&self) -> bool {
        self.style == 3
    }
}
pub struct Spark {
    pub z: f32,
    pub vz: f32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub left: i32,
    pub tint: u32,
}
pub struct Text {
    pub z: f32,
    pub x: f32,
    pub y: f32,
    pub value: String,
    pub tint: u32,
    pub life: i32,
}
pub struct Bolt {
    pub z: f32,
    pub x: f32,
    pub vx: f32,
    pub back: bool,
}
pub struct Battle {
    pub orbit: f32,
    pub z: f32,
    pub spot_z: f32,
    dash_z: f32,
    pub save: Save,
    pub index: usize,
    pub mode: usize,
    pub t: i32,
    pub x: f32,
    pub face: f32,
    pub stride: f32,
    pub hp: i32,
    pub potions: i32,
    pub fury: f32,
    pub energy: f32,
    pub inv: i32,
    pub hurt: i32,
    pub dash: i32,
    pub guarding: i32,
    pub parry_cd: i32,
    pub charge: i32,
    pub swing: i32,
    pub duration: i32,
    pub kind: usize,
    pub combo: i32,
    pub streak: i32,
    pub highest: i32,
    pub combo_timer: i32,
    pub force: f32,
    pub stop: i32,
    pub shake: f32,
    pub flash: i32,
    pub enemies: Vec<Foe>,
    pub sparks: Vec<Spark>,
    pub labels: Vec<Text>,
    pub bolts: Vec<Bolt>,
    pub sfx: Vec<usize>,
    pub result: Outcome,
    pub waves: usize,
    pub wave: usize,
    pub fallen: usize,
    pub next: i32,
    pub hazard: i32,
    pub spot: f32,
    chain: i32,
    buffer: i32,
    // Timers are measured in active simulation frames. Hit-stop preserves queued actions.
    queue_heal: i32,
    queue_ult: i32,
    queue_guard: i32,
    queue_dodge: i32,
    lag: i32,
    rand: u32,
    contact: bool,
}
fn tick(t: &mut i32) {
    *t = (*t - 1).max(0)
}
fn bounded(x: f32) -> f32 {
    x.clamp(54., 1226.)
}
impl Battle {
    pub fn mode(index: usize) -> usize {
        if index % 10 == 9 {
            9
        } else {
            (index % 10 + (index / 10) * 4) % 9
        }
    }
    pub fn new(index: usize, save: &Save) -> Self {
        let mode = Self::mode(index);
        let mut s = Self {
            orbit: 0.,
            save: save.clone(),
            index,
            mode,
            t: 0,
            x: 330.,
            z: 0.,
            spot_z: 0.,
            dash_z: 0.,
            face: 1.,
            stride: 0.,
            hp: save.hp(),
            potions: save.flasks(),
            fury: if save.wears(10) { 100. } else { 0. },
            energy: 100.,
            inv: 0,
            hurt: 0,
            dash: 0,
            guarding: 0,
            parry_cd: 0,
            charge: 0,
            swing: 0,
            duration: 1,
            kind: 0,
            combo: 0,
            streak: 0,
            highest: 0,
            combo_timer: 0,
            force: 1.,
            stop: 0,
            shake: 0.,
            flash: 0,
            enemies: vec![],
            sparks: vec![],
            labels: vec![],
            bolts: vec![],
            sfx: vec![],
            result: Outcome::Playing,
            waves: [2, 1, 2, 99, 2, 2, 3, 4, 1, 1][mode],
            wave: 0,
            fallen: 0,
            next: 0,
            hazard: 0,
            spot: 0.,
            chain: 0,
            buffer: 0,
            queue_heal: 0,
            queue_ult: 0,
            queue_guard: 0,
            queue_dodge: 0,
            lag: 0,
            rand: 17 + index as u32,
            contact: false,
        };
        s.spawn();
        s
    }
    fn random(&mut self) -> f32 {
        self.rand = self.rand.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rand >> 8) as f32 / 16777216.
    }
    fn spawn(&mut self) {
        self.wave += 1;
        if self.wave > 1 && self.save.wears(12) {
            self.hp = (self.hp + self.save.hp() / 9).min(self.save.hp());
        }
        let act = self.index / 10;
        let count = match self.mode {
            0 => {
                if self.wave == 1 {
                    1
                } else {
                    2
                }
            }
            1 | 7 | 9 => 1,
            3 => {
                if self.wave % 2 == 1 {
                    1
                } else {
                    2
                }
            }
            4 => {
                if self.wave == 1 {
                    1
                } else {
                    2
                }
            }
            6 => {
                if self.wave == 2 {
                    2
                } else {
                    1
                }
            }
            _ => 2,
        };
        for j in 0..count {
            let mut kind = (act * 5 + self.index + self.wave * 2 + j * 3 + 4) % 6;
            if self.index == 0 {
                kind = if j == 0 { 0 } else { 1 }
            }
            if self.mode == 4 && j == 0 {
                kind = 4
            }
            if self.mode == 5 {
                kind = if j == 0 { 3 } else { 0 }
            }
            if self.mode == 9 {
                kind = 6;
            }
            let elite = self.mode == 1 || self.mode == 8 || (self.mode == 4 && j == 0);
            let mult = if kind == 6 {
                6.0 + act as f32 * 0.11
            } else if self.mode == 1 {
                3.6
            } else if elite {
                1.95
            } else {
                1.
            };
            let base = if self.index == 0 {
                52.
            } else {
                76. + self.index as f32 * 2.65
            };
            let hp = (base * mult * [1., 0.96, 1.28, 0.81, 1.14, 0.87, 1.][kind]) as i32;
            let right = (self.x < 640.) ^ (j == 1 && self.mode != 5 && self.index > 0);
            let x = if right {
                if j == 0 && self.mode != 5 {
                    851. + self.random() * 177.
                } else {
                    1140. - j as f32 * 278.
                }
            } else if j == 0 {
                120.
            } else {
                235.
            };
            self.enemies.push(Foe {
                z: if j == 0 { 0. } else { -76. },
                x,
                face: if right { -1. } else { 1. },
                vx: 0.,
                hp,
                max: hp,
                kind,
                elite,
                cd: 25 + j as i32 * 25,
                warn: 0,
                wind: 0,
                stun: 0,
                flash: 0,
                swing: 0,
                step: 0.,
                style: kind,
                phase: false,
                poise: 0,
                turns: 0,
            });
        }
    }
    fn fx_z(&self, x: f32) -> f32 {
        if (self.x - x).abs() < 1. {
            return self.z;
        }
        if self.hazard > 0 && (self.spot - x).abs() < 1. {
            return self.spot_z;
        }
        self.enemies
            .iter()
            .min_by_key(|e| (e.x - x).abs() as i32)
            .map_or(self.z, |e| e.z)
    }
    fn say(&mut self, x: f32, y: f32, v: impl ToString, tint: u32) {
        self.labels.push(Text {
            z: self.fx_z(x),
            x,
            y,
            value: v.to_string(),
            tint,
            life: 45,
        });
    }
    fn burst(&mut self, x: f32, y: f32, n: usize, tint: u32) {
        let z = self.fx_z(x);
        for _ in 0..n {
            let a = self.random() * 6.2831855;
            let speed = 2. + self.random() * 13.;
            let left = 10 + (self.random() * 19.) as i32;
            self.sparks.push(Spark {
                z,
                vz: (a * 4.1).cos() * speed * 0.46,
                x,
                y,
                vx: speed * a.cos(),
                vy: speed * a.sin() - 2.,
                left,
                tint,
            });
        }
    }
    pub fn range(&self) -> f32 {
        if self.kind == 4 {
            468.
        } else {
            [154., 134., 171.][self.save.weapon] + [0., 10., 29., 42.][self.kind]
        }
    }
    fn attack(&mut self, k: usize) {
        self.kind = k;
        self.force = if k == 3 {
            1. + (self.charge.min(40) as f32) / 42.
        } else {
            1.
        };
        self.charge = 0;
        let len = [16., 17., 25., 31., 39.][k] * [1., 0.76, 1.24][self.save.weapon];
        self.duration = (len / self.save.agility().sqrt()).round().max(9.) as i32;
        self.swing = self.duration;
        self.contact = false;
        self.sfx.push(if k == 4 { ROAR } else { SWORD });
        if k == 4 {
            if self.save.wears(16) {
                self.hp = (self.hp + self.save.hp() / 5).min(self.save.hp());
            }
            self.fury = 0.;
            self.inv = self.duration + 10;
            self.flash = 9;
        }
        if k < 3 {
            self.combo = (k as i32 + 1) % 3;
            self.chain = self.duration + 19;
        } else {
            self.combo = 0;
        }
        self.buffer = 0;
    }
    fn strike(&mut self) {
        let k = self.kind;
        let mut hits = 0;
        let mut broke = false;
        let mut heavy = k >= 2;
        let bonus = match self.save.relic {
            13 if self.hp * 2 < self.save.hp() => 1.37,
            17 if k == 3 => 1.25,
            20 => 1.3,
            _ => 1.,
        };
        let power = bonus
            * self.save.power()
            * [1., 0.76, 1.36][self.save.weapon]
            * [1., 1.17, 1.72, 2.12, 4.6][k]
            * self.force;
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let d = e.x - self.x;
            if e.hp <= 0
                || d.hypot(e.z - self.z) > self.range() + if e.boss() { 26. } else { 0. }
                || (k != 4 && (d * self.face < -39. || (e.z - self.z).abs() > 82.))
            {
                continue;
            }
            let critical = self.random()
                < 0.07
                    + if self.save.wears(9) { 0.12 } else { 0. }
                    + (self.save.stats[2] as f32 * 0.003).min(0.38);
            let e = &mut self.enemies[i];
            let shield = e.kind == 4 && e.stun == 0 && e.face * d <= 0. && k < 2;
            let damage = (power
                * if shield {
                    0.28
                } else if critical {
                    1.65
                } else {
                    1.
                }) as i32;
            e.hp -= damage;
            e.flash = 5;
            e.poise += if k >= 3 && self.save.wears(8) {
                8
            } else if k >= 3 {
                4
            } else if k == 2 {
                2
            } else {
                1
            };
            let broken = e.poise
                >= if e.boss() {
                    if e.phase {
                        13
                    } else {
                        10
                    }
                } else if e.elite {
                    7
                } else {
                    4
                };
            if broken || k == 4 || (!e.boss() && !e.elite && !shield && (e.warn == 0 || k >= 2)) {
                e.stun = if broken {
                    38
                } else if k >= 2 {
                    19
                } else {
                    9
                };
                if self.save.weapon == 2 {
                    e.stun += 6
                }
                e.warn = 0;
                e.swing = 0;
                if broken {
                    e.poise = 0;
                    broke = true;
                }
            }
            if self.save.wears(1) {
                self.energy = (self.energy + 2.).min(100.);
            }
            if broken && self.save.wears(7) {
                self.hp = (self.hp + self.save.hp() / 16).min(self.save.hp());
            }
            let dir = d.signum();
            e.vx = dir
                * if e.boss() {
                    1.3
                } else if k >= 2 {
                    13.
                } else {
                    4.
                };
            let x = e.x;
            let dead = e.hp <= 0;
            heavy |= dead || critical;
            self.streak += 1;
            self.highest = self.highest.max(self.streak);
            self.combo_timer = 102;
            if k != 4 {
                self.fury = (self.fury + if self.save.weapon == 1 { 11. } else { 9. }).min(100.);
            }
            let tint = if critical || k >= 2 {
                0xffce65
            } else {
                0xfff8df
            };
            self.say(
                x + dir * 76.,
                FLOOR - 127. - (self.streak % 3) as f32 * 27.,
                if shield {
                    format!("格挡 {damage}")
                } else if critical {
                    format!("{damage}!")
                } else {
                    damage.to_string()
                },
                tint,
            );
            if broken && !dead {
                self.say(x, FLOOR - 220., "破势", 0xffb042);
            }
            self.burst(
                x - dir * 24.,
                FLOOR - 72.,
                if heavy { 32 } else { 17 },
                tint,
            );
            if dead {
                self.burst(x, FLOOR - 50., 46, 0xf76632);
            }
            hits += 1;
        }
        if hits > 0 {
            self.shake = if k >= 3 {
                13.
            } else if heavy {
                8.
            } else {
                4.
            };
            self.stop = if k >= 3 || broke {
                6
            } else if heavy {
                4
            } else {
                2
            };
            self.sfx.push(if heavy { SLAM } else { IMPACT });
            if k >= 3 {
                self.flash = 5;
            }
        }
    }
    fn incoming(&mut self, from: Option<usize>, dir: f32, scale: f32) -> bool {
        if self.inv > 0 || self.dash > 0 {
            return false;
        }
        if self.guarding > 0 {
            self.burst(self.x, FLOOR - 82., 40, 0x80fff7);
            self.say(self.x, FLOOR - 176., "完美弹反", 0x8bfff5);
            self.inv = 22;
            self.guarding = 0;
            self.parry_cd = 0;
            self.energy = 100.;
            self.fury = (self.fury + if self.save.wears(4) { 53. } else { 32. }).min(100.);
            self.stop = 6;
            self.shake = 8.;
            self.flash = 6;
            self.sfx.push(GUARD);
            if self.save.weapon == 0 {
                self.hp = (self.hp + self.save.hp() / 16).min(self.save.hp());
            }
            if let Some(i) = from {
                let e = &mut self.enemies[i];
                e.stun = 66;
                e.vx = -dir * 7.;
                e.warn = 0;
                e.swing = 0;
                e.poise = 0;
                e.hp -= (self.save.power() * 1.7) as i32;
            }
            return true;
        }
        let dmg = ((13. + self.index as f32 * 0.33)
            * scale
            * if self.save.gentle { 0.52 } else { 1. }) as i32;
        self.hp = (self.hp - dmg).max(0);
        self.inv = if self.save.wears(11) { 69 } else { 44 };
        self.hurt = 13;
        self.stop = 4;
        self.shake = 9.;
        self.streak = 0;
        self.x = bounded(self.x + dir * 31.);
        self.charge = 0;
        self.swing = 0;
        self.sfx.push(HURT);
        self.say(self.x, FLOOR - 159., format!("-{dmg}"), 0xff8669);
        self.burst(self.x, FLOOR - 76., 22, 0xf74430);
        false
    }
    fn player(&mut self, b: Input) {
        tick(&mut self.inv);
        tick(&mut self.hurt);
        tick(&mut self.dash);
        tick(&mut self.guarding);
        tick(&mut self.parry_cd);
        tick(&mut self.lag);
        tick(&mut self.chain);
        tick(&mut self.buffer);
        tick(&mut self.combo_timer);
        if self.chain == 0 {
            self.combo = 0;
        }
        if self.combo_timer == 0 {
            self.streak = 0;
        }
        if self.lag == 0 {
            self.energy = (self.energy
                + (if self.save.wears(15) { 1.24 } else { 0.84 }) * self.save.agility())
            .min(100.);
        }
        if self.hurt > 0 {
            return;
        }
        if self.dash > 0 {
            self.z = (self.z + self.dash_z * 14.).clamp(-270., 270.);
            self.x = bounded(self.x + self.face * 14. * (1. - self.dash_z.powi(2)).max(0.).sqrt());
            if self.dash % 3 == 0 {
                self.burst(self.x, FLOOR - 14., 4, 0x8ad5de);
            }
            return;
        }
        let cost = if self.save.wears(2) { 20. } else { 28. };
        if self.queue_dodge > 0 && self.energy >= cost {
            self.queue_dodge = 0;
            self.queue_guard = 0;
            if b.dir != 0. {
                self.face = b.dir;
            }
            self.dash_z = b.depth / b.depth.hypot(b.dir).max(1.);
            self.dash = 14;
            self.inv = 19;
            self.energy -= cost;
            if self.save.wears(19) {
                self.fury = (self.fury + 14.).min(100.);
            }
            self.swing = 0;
            self.guarding = 0;
            self.charge = 0;
            self.lag = 21;
            self.sfx.push(ROLL);
            return;
        }
        if self.queue_guard > 0 && self.parry_cd == 0 && self.swing < self.duration / 2 + 1 {
            self.queue_guard = 0;
            self.guarding = if self.save.wears(3) { 19 } else { 13 };
            self.parry_cd = 34;
            self.charge = 0;
            self.swing = 0;
            self.sfx.push(ROLL);
        }
        if self.guarding > 0 {
            return;
        }
        if self.swing > 0 {
            self.swing -= 1;
            let elapsed = self.duration - self.swing;
            if elapsed <= self.duration / 3 && self.kind != 4 {
                let nearest = self
                    .enemies
                    .iter()
                    .any(|e| (e.x - self.x).abs() < 62. && (e.x - self.x) * self.face >= 0.);
                if !nearest {
                    self.x = bounded(self.x + self.face * if self.kind >= 2 { 7. } else { 4. });
                }
            }
            if !self.contact && elapsed >= self.duration / 3 {
                self.strike();
                self.contact = true;
            }
            return;
        }
        let delta = if b.heavy { 2.1 } else { 6.2 } / b.dir.hypot(b.depth).max(1.);
        self.z = (self.z + b.depth * delta).clamp(-270., 270.);
        if b.dir != 0. || b.depth != 0. {
            self.stride += 0.26;
        }
        if b.dir != 0. {
            self.face = b.dir;
            self.x = bounded(self.x + b.dir * delta);
        } else if let Some(e) = self
            .enemies
            .iter()
            .min_by_key(|e| (e.x - self.x).hypot(e.z - self.z) as i32)
        {
            self.face = if e.x < self.x { -1. } else { 1. };
        }
        if self.queue_heal > 0 && self.potions > 0 && self.hp < self.save.hp() {
            self.queue_heal = 0;
            self.potions -= 1;
            if self.save.wears(18) {
                self.fury = 100.;
                self.energy = 100.;
            }
            self.hp = (self.hp + self.save.hp() / 2).min(self.save.hp());
            self.burst(self.x, FLOOR - 64., 35, 0x55f0ab);
            self.sfx.push(HEAL);
        }
        if self.queue_ult > 0 && self.fury >= 100. {
            self.queue_ult = 0;
            self.attack(4);
        } else if b.heavy && self.energy >= 23. {
            self.charge = (self.charge + 1).min(42);
            if self.charge == 40 {
                self.sfx.push(SELECT);
                self.burst(self.x, FLOOR - 74., 20, 0xfbb948);
            }
        } else if self.charge > 0 {
            self.energy -= 23.;
            self.lag = 17;
            self.attack(3);
        } else if b.light || self.buffer > 0 {
            self.attack(self.combo as usize);
        }
    }
    fn ai(&mut self) {
        let act = self.index / 10;
        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            if e.hp <= 0 {
                continue;
            }
            tick(&mut e.flash);
            tick(&mut e.stun);
            tick(&mut e.cd);
            tick(&mut e.swing);
            e.x = bounded(e.x + e.vx);
            e.vx *= 0.79;
            if e.stun > 0 {
                continue;
            }
            if e.boss() && !e.phase && e.hp * 2 <= e.max {
                e.phase = true;
                e.warn = 0;
                e.cd = 30;
                self.sfx.push(ROAR);
                let x = e.x;
                self.say(x, FLOOR - 216., "狂怒", 0xffac57);
                self.burst(x, FLOOR - 82., 38, 0xff5029);
                continue;
            }
            let d = self.x - e.x;
            if e.warn > 0 {
                e.warn -= 1;
                if e.warn > 0 {
                    continue;
                }
                e.swing = 17;
                e.turns += 1;
                e.cd = if e.phase {
                    35
                } else if e.elite || e.boss() {
                    52
                } else {
                    75
                } + (i as i32 * 7);
                if e.spell() {
                    self.bolts.push(Bolt {
                        z: e.z,
                        back: false,
                        x: e.x,
                        vx: e.face * 8.,
                    });
                    if e.phase {
                        self.bolts.push(Bolt {
                            z: e.z,
                            back: false,
                            x: e.x - e.face * 90.,
                            vx: e.face * 7.5,
                        });
                    }
                    self.sfx.push(SWORD);
                } else {
                    let dir = e.face;
                    let hit = d * dir >= -30.
                        && d.hypot(e.z - self.z) < e.reach() + 27.
                        && (self.z - e.z).abs() < if e.boss() { 90. } else { 62. };
                    if e.style == 5 {
                        e.x = bounded(e.x + dir * 96.);
                    }
                    let scale = if e.boss() {
                        1.5
                    } else if e.style == 2 {
                        1.35
                    } else {
                        1.
                    };
                    self.sfx.push(SWORD);
                    if hit {
                        self.incoming(Some(i), dir, scale);
                    }
                }
                continue;
            }
            if e.swing > 0 {
                continue;
            }
            e.face = d.signum();
            if e.boss() {
                let cycle = if e.phase {
                    act + e.turns * (2 + act / 7) + 1
                } else {
                    act + e.turns * (1 + act / 7)
                };
                e.style = [0, 2, 3, 5, 1, 4, 2][cycle % 7];
            }
            let lateral = (self.z - e.z).clamp(-2.6, 2.6);
            e.z += lateral;
            let target = if e.spell() { 378. } else { e.reach() * 0.82 };
            let movement = if d.abs() > target {
                e.face
            } else if d.abs() < if e.spell() { 260. } else { 57. } {
                -e.face
            } else {
                0.
            };
            if movement != 0. {
                let speed = [2.7, 2.4, 2.1, 1.8, 2.15, 4.3, 3.4][e.kind] + act as f32 * 0.035;
                e.x = bounded(e.x + movement * speed);
                e.step += 0.17;
            }
            if d.abs() <= e.reach() && (e.z - self.z).abs() < 20. && e.cd == 0 {
                e.wind = [32, 34, 47, 43, 35, 25][e.style] + if self.save.gentle { 9 } else { 0 }
                    - if e.phase { 6 } else { 0 };
                e.warn = e.wind;
            }
        }
        for i in 1..self.enemies.len() {
            let (left, right) = self.enemies.split_at_mut(i);
            for a in left {
                let b = &mut right[0];
                let d = b.x - a.x;
                if d.abs() < 75. && (b.z - a.z).abs() < 57. {
                    let push = (75. - d.abs()) * 0.12 * d.signum();
                    a.x = bounded(a.x - push);
                    b.x = bounded(b.x + push);
                }
            }
        }
    }
    fn projectiles(&mut self) {
        for mut bolt in std::mem::take(&mut self.bolts) {
            bolt.x += bolt.vx;
            if !(0.0..=1280.).contains(&bolt.x) {
                continue;
            }
            if bolt.back {
                if let Some(e) = self
                    .enemies
                    .iter_mut()
                    .find(|e| (e.x - bolt.x).hypot(e.z - bolt.z) < 39.)
                {
                    e.hp -=
                        (self.save.power() * if self.save.wears(14) { 6.8 } else { 3.4 }) as i32;
                    e.stun = 50;
                    e.flash = 8;
                    self.stop = 4;
                    self.sfx.push(SLAM);
                    self.burst(bolt.x, FLOOR - 78., 23, 0x8affee);
                    continue;
                }
            } else if (bolt.x - self.x).hypot(bolt.z - self.z) < 31. {
                if self.incoming(None, bolt.vx.signum(), 1.12) {
                    bolt.back = true;
                    bolt.vx *= -1.65;
                } else {
                    continue;
                }
            }
            self.bolts.push(bolt);
        }
        if self.mode == 6
            || (self.mode == 9 && self.index >= 19 && self.enemies.iter().any(|e| e.phase))
        {
            if self.t % (150 - (self.index / 10) as i32 * 2) == 70 {
                self.hazard = 59;
                self.spot = self.x;
                self.spot_z = self.z;
            }
            if self.hazard > 0 {
                self.hazard -= 1;
                if self.hazard == 1 {
                    self.burst(self.spot, FLOOR - 10., 53, 0xffa342);
                    self.sfx.push(SLAM);
                    self.shake = 7.;
                    if (self.x - self.spot).hypot(self.z - self.spot_z) < 79. {
                        self.incoming(None, 1., 1.4);
                    }
                }
            }
        }
    }
    pub fn update(&mut self, b: Input) {
        self.shake *= 0.85;
        tick(&mut self.flash);
        for p in &mut self.sparks {
            p.x += p.vx;
            p.y += p.vy;
            p.z += p.vz;
            p.vz *= 0.95;
            p.vy += 0.46;
            p.vx *= 0.947;
            p.left -= 1;
        }
        self.sparks.retain(|p| p.left > 0 && p.y < FLOOR + 3.);
        for s in &mut self.labels {
            s.y -= 1.28;
            s.life -= 1;
        }
        self.labels.retain(|s| s.life > 0);
        if self.result != Outcome::Playing {
            return;
        }
        if b.heal && self.hp < self.save.hp() {
            self.queue_heal = 44;
        }
        if b.ult && self.fury >= 100. {
            self.queue_ult = 44;
        }
        if b.dodge {
            self.queue_dodge = 6;
        }
        if b.guard {
            self.queue_guard = 8;
        }
        if b.light {
            self.buffer = 8;
        }
        if self.stop > 0 {
            self.stop -= 1;
            return;
        }
        self.t += 1;
        self.player(b);
        tick(&mut self.queue_heal);
        tick(&mut self.queue_ult);
        tick(&mut self.queue_guard);
        tick(&mut self.queue_dodge);
        self.ai();
        self.projectiles();
        // The sorcerer binds the summoned guard to the battlefield.
        if self.mode == 5 && self.enemies.iter().any(|e| e.kind == 3 && e.hp <= 0) {
            for e in &mut self.enemies {
                e.hp = 0;
            }
        }
        let before = self.enemies.len();
        self.enemies.retain(|e| e.hp > 0);
        self.fallen += before - self.enemies.len();
        if self.hp <= 0 {
            self.result = Outcome::Lost;
            return;
        }
        if (self.mode == 3 && self.t >= 1500)
            || (self.enemies.is_empty() && self.wave == self.waves)
        {
            self.result = Outcome::Won;
            self.sfx.push(CLEAR);
            return;
        }
        if self.enemies.is_empty() {
            self.next += 1;
            if self.next >= if self.mode == 7 { 22 } else { 54 } {
                self.spawn();
                self.next = 0;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evade_in_depth() {
        let mut g = Battle::new(0, &Save::default());
        g.enemies[0].x = g.x + 99.;
        g.enemies[0].warn = 16;
        let hp = g.hp;
        for i in 0..20 {
            g.update(Input {
                depth: 1.,
                dodge: i == 0,
                ..Default::default()
            });
        }
        assert!(g.z > 160.);
        assert_eq!(g.hp, hp);
        let enemy = g.enemies[0].hp;
        g.strike();
        assert_eq!(enemy, g.enemies[0].hp);
    }
    #[test]
    fn parry_and_roll() {
        let mut g = Battle::new(0, &Save::default());
        g.enemies[0].x = g.x + 90.;
        g.enemies[0].warn = 1;
        g.enemies[0].wind = 32;
        g.update(Input {
            guard: true,
            ..Default::default()
        });
        assert_eq!(g.hp, 110);
        assert!(g.enemies[0].stun > 50);
        g.stop = 0;
        g.inv = 0;
        g.enemies[0].stun = 0;
        g.enemies[0].warn = 1;
        g.update(Input {
            dodge: true,
            ..Default::default()
        });
        assert_eq!(g.hp, 110);
        assert_eq!(g.energy, 72.);
    }
    #[test]
    fn charge_and_damage() {
        let mut g = Battle::new(0, &Save::default());
        g.enemies[0].x = g.x + 130.;
        for _ in 0..41 {
            g.update(Input {
                heavy: true,
                ..Default::default()
            });
        }
        assert_eq!(g.charge, 41);
        for _ in 0..12 {
            g.update(Input::default());
        }
        assert_eq!(g.fallen, 1);
        assert!(g.stop > 0);
    }
    #[test]
    fn buffered_heal_and_finisher() {
        let mut b = Battle::new(9, &Save::default());
        b.hp = 25;
        b.swing = 7;
        b.duration = 11;
        b.fury = 100.;
        b.update(Input {
            heal: true,
            ult: true,
            ..Default::default()
        });
        for _ in 0..8 {
            b.update(Input::default());
        }
        assert_eq!((b.potions, b.hp, b.kind, b.fury as i32), (1, 80, 4, 0));
    }
    #[test]
    fn reflection_and_survival() {
        let mut b = Battle::new(3, &Save::default());
        b.bolts.push(Bolt {
            z: 0.,
            x: b.x + 22.,
            vx: -8.,
            back: false,
        });
        b.update(Input {
            guard: true,
            ..Default::default()
        });
        assert!(b.bolts[0].back && b.bolts[0].vx > 0.);
        b.stop = 0;
        b.t = 1499;
        b.update(Input::default());
        assert_eq!(b.result, Outcome::Won);
    }
    #[test]
    fn defeat_and_difficulty() {
        let mut b = Battle::new(0, &Save::default());
        let mut easy = Battle::new(
            0,
            &Save {
                gentle: true,
                ..Save::default()
            },
        );
        for _ in 0..320 {
            b.update(Input::default());
            easy.update(Input::default());
        }
        assert!(b.hp < easy.hp);
        for _ in 0..1800 {
            b.update(Input::default());
        }
        assert_eq!(b.result, Outcome::Lost);
        assert_eq!(b.save.done, 0);
    }
    #[test]
    fn play_all() {
        let mut s = Save::default();
        for i in 0..200 {
            s.weapon = i % 3;
            let mut g = Battle::new(i, &s);
            for _ in 0..10800 {
                if g.result != Outcome::Playing {
                    break;
                }
                let near = g.enemies.iter().min_by_key(|e| (e.x - g.x).abs() as i32);
                let d = near.map_or(0., |e| e.x - g.x);
                let danger = g.enemies.iter().any(|e| {
                    e.warn > 0 && e.warn <= 8 && !e.spell() && (g.x - e.x).abs() < e.reach() + 25.
                }) || g.bolts.iter().any(|p| !p.back && (p.x - g.x).abs() < 65.)
                    || g.hazard > 0 && g.hazard < 7;
                let dir = if d.abs() > 102. { d.signum() } else { 0. };
                g.update(Input {
                    dir,
                    light: d.abs() < 132. && !danger,
                    guard: danger,
                    heal: g.hp * 2 < s.hp(),
                    ult: d.abs() < 270. && g.fury >= 100.,
                    ..Default::default()
                });
                g.sfx.clear();
            }
            assert_eq!(
                g.result,
                Outcome::Won,
                "chapter {} mode {} hp {} remaining {} ticks {}",
                i + 1,
                g.mode,
                g.hp,
                g.enemies.len(),
                g.t
            );
            assert!(s.clear(i));
            s.stats[if i % 4 == 3 { 1 } else { 0 }] += 1;
        }
    }
}
