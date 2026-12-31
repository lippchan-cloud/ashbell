#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod arena;
mod battle;
mod book;
mod cloud;
mod knight;
mod sound;
mod ui;
use battle::*;
use book::{chapters, Save, N};
use macroquad::prelude::*;
use sound::Soundscape;
use ui::*;
use KeyCode::*;
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Account,
    Title,
    Camp,
    Fight,
    Paused,
    Guide,
    Score,
    Finale,
}
fn config() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        draw_call_vertex_capacity: 18000,
        draw_call_index_capacity: 36000,
        miniquad_conf: Conf {
            window_title: "灰烬之钟  ·  Ashbell".into(),
            window_width: 1280,
            window_height: 720,
            high_dpi: false,
            window_resizable: true,
            sample_count: 4,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn pressed(k: KeyCode) -> bool {
    is_key_pressed(k)
}
fn read_input(b: &mut Input) {
    b.dir = (is_key_down(D) || is_key_down(Right)) as i8 as f32
        - (is_key_down(A) || is_key_down(Left)) as i8 as f32;
    b.depth = (is_key_down(S) || is_key_down(Down)) as i8 as f32
        - (is_key_down(W) || is_key_down(Up)) as i8 as f32;
    b.light |= is_key_down(J) || pressed(J) || is_mouse_button_down(MouseButton::Left);
    b.heavy |= is_key_down(K) || pressed(K) || is_mouse_button_down(MouseButton::Right);
    b.dodge |= pressed(Space);
    b.guard |= pressed(L);
    b.ult |= pressed(U);
    b.heal |= pressed(E);
}
fn setup(ui: &mut Ui, shake: f32) {
    clear_background(BLACK);
    let (w, h) = (screen_width(), screen_height());
    let scale = (w / 1280.).min(h / 720.).max(0.01);
    let (dx, dy) = ((w - scale * 1280.) / 2., (h - scale * 720.) / 2.);
    let (mx, my) = mouse_position();
    ui.mouse = vec2((mx - dx) / scale, (my - dy) / scale);
    let mut cam = Camera2D::from_display_rect(Rect::new(
        shake * (ui.time * 141.).sin(),
        shake * (ui.time * 240.).cos() * 0.6,
        1280.,
        720.,
    ));
    cam.zoom.y = cam.zoom.y.abs();
    cam.viewport = Some((
        dx as i32,
        dy as i32,
        (1280. * scale) as i32,
        (720. * scale) as i32,
    ));
    set_camera(&cam);
}
#[macroquad::main(config)]
async fn main() {
    let mut ui = Ui::load();
    let book = chapters();
    let qa = std::env::args().any(|a| a == "--screens");
    let path = Save::path();
    let mut save = if qa {
        Save::default()
    } else {
        Save::read(&path)
    };
    let sound = Soundscape::load(save.muted || qa).await;
    let mut index = save.done.min(N - 1);
    let mut game = Battle::new(index, &save);
    let mut page = Page::Title;
    let mut back = page;
    let mut first = false;
    let mut failed = false;
    let mut finish = 0;
    let mut acc = 0.;
    let mut input = Input::default();
    let mut cloud = cloud::Cloud::default();
    let mut fullscreen = false;
    if qa {
        for frame in 0..23 {
            ui.time = 0.5;
            setup(&mut ui, 0.);
            match frame {
                0 => {
                    ui.title(&save);
                    cloud.entry(&ui, true);
                }
                1 => {
                    ui.camp(&book, 0, &save, 0);
                    cloud.entry(&ui, false);
                }
                2..=5 => {
                    let id = [0, 19, 199, 45][frame - 2];
                    let mut b = Battle::new(
                        id,
                        &Save {
                            done: id,
                            ..Default::default()
                        },
                    );
                    b.x = if frame == 2 { 481. } else { 501. };
                    b.enemies[0].x = if frame == 4 {
                        751.
                    } else if frame == 2 {
                        624.
                    } else {
                        674.
                    };
                    if frame != 2 {
                        b.enemies[0].cd = 0;
                    }
                    for i in 0..if frame == 2 {
                        12
                    } else if frame == 4 {
                        1
                    } else {
                        17
                    } {
                        b.update(Input {
                            light: i > 0,
                            ..Default::default()
                        });
                    }
                    ui.fight(&b, book[id]);
                }
                12..=22 => {
                    let realm = frame - 12;
                    let id = book.iter().position(|c| c.scene == realm).unwrap();
                    let mut b = Battle::new(
                        id,
                        &Save {
                            done: id,
                            weapon: id / 10 % 3,
                            ..Default::default()
                        },
                    );
                    b.x = 505.;
                    b.z = 34.;
                    b.enemies.truncate(1);
                    b.enemies[0].x = 701.;
                    b.enemies[0].z = -17.;
                    b.t = 320;
                    b.orbit = if frame % 2 == 0 { -0.26 } else { 0.44 };
                    ui.fight(&b, book[id]);
                }
                10 => {
                    cloud.dialog(&ui, &save);
                }
                11 => {
                    ui.fight(&game, book[0]);
                }
                6 => {
                    ui.title(&save);
                    cloud.entry(&ui, true);
                    ui.help(&save, true);
                }
                7 => {
                    ui.finale();
                }
                9 => {
                    ui.camp(
                        &book,
                        199,
                        &Save {
                            done: 199,
                            relic: 17,
                            stats: [76, 45, 78],
                            ..Save::default()
                        },
                        9,
                    );
                }
                _ => {
                    ui.fight(&game, book[0]);
                    ui.end(&game, false);
                }
            }
            get_screen_data().export_png(&format!("screen-{frame}.png"));
            next_frame().await;
        }
        return;
    }
    loop {
        if let Some(loaded) = cloud.tick() {
            save = loaded;
            index = save.done.min(N - 1);
            sound.mute(save.muted);
            failed = false;
            page = Page::Camp;
        }
        let previous = save.clone();
        let mut switched = false;
        let from = page;
        let dt = get_frame_time().min(0.1);
        ui.time += dt;
        let shake = if save.still || page != Page::Fight {
            0.
        } else {
            game.shake
        };
        setup(&mut ui, shake);
        if pressed(F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        let enter = pressed(Enter) || pressed(KpEnter);
        let esc = pressed(Escape);
        match page {
            Page::Account => {
                let logged = cloud.active();
                if cloud.dialog(&ui, &save) {
                    if logged && !cloud.active() {
                        save = Save::read(&path);
                        index = save.done.min(N - 1);
                        switched = true;
                        failed = false;
                    }
                    page = back;
                }
            }
            Page::Title => {
                let cmd = ui.title(&save);
                if enter || cmd == 1 {
                    page = Page::Camp;
                }
                if pressed(H) || cmd == 2 {
                    back = page;
                    page = Page::Guide;
                }
                if esc || cmd == 3 {
                    break;
                }
                if pressed(P) || cloud.entry(&ui, true) {
                    back = Page::Title;
                    cloud.open(false);
                    page = Page::Account
                }
            }
            Page::Camp => {
                let mode = Battle::mode(index);
                let cmd = ui.camp(&book, index, &save, mode);
                let latest = save.done.min(N - 1);
                if pressed(Left) {
                    index = index.saturating_sub(1);
                }
                if pressed(Right) {
                    index = (index + 1).min(latest);
                }
                if pressed(A) {
                    index = index.saturating_sub(10);
                }
                if pressed(D) {
                    index = (index + 10).min(latest);
                }
                if cmd >= 20 {
                    index = (index / 10 * 10 + cmd - 20).min(latest);
                }
                if cmd == 9 || pressed(Tab) {
                    index = latest;
                }
                if (cmd == 10 || pressed(T)) && save.done >= 10 {
                    save.relic = save.relic % (save.done / 10) + 1;
                }
                if cmd == 2 || pressed(Q) {
                    save.weapon = (save.weapon + 1) % 3;
                }
                if cmd == 6 || pressed(R) {
                    save.stats = [0; 3];
                }
                for (i, key) in [Key1, Key2, Key3].into_iter().enumerate() {
                    if (pressed(key) || cmd == 3 + i) && save.points() > 0 {
                        save.stats[i] += 1;
                    }
                }
                if enter || cmd == 1 {
                    game = Battle::new(index, &save);
                    page = Page::Fight;
                    finish = 0;
                    acc = 0.;
                    input = Input::default();
                } else if esc || cmd == 7 {
                    page = Page::Title;
                } else if cmd == 8 || pressed(H) {
                    back = page;
                    page = Page::Guide;
                }
                if pressed(P) || cloud.entry(&ui, false) {
                    back = Page::Camp;
                    cloud.open(false);
                    page = Page::Account
                }
            }
            Page::Fight => {
                if (esc || pressed(H)) && finish == 0 {
                    page = Page::Paused;
                } else {
                    let orbit = (is_key_down(X) as i8 - is_key_down(Z) as i8) as f32;
                    game.orbit = (game.orbit + orbit * dt * 1.39).clamp(-0.55, 1.15);
                    if pressed(C) {
                        game.orbit = 0.;
                    }
                    read_input(&mut input);
                    acc += dt;
                    let step = acc >= 1. / 60.;
                    while acc >= 1. / 60. {
                        game.update(input);
                        {
                            input = Input {
                                dir: input.dir,
                                depth: input.depth,
                                light: input.light,
                                heavy: input.heavy,
                                ..Default::default()
                            };
                        }
                        acc -= 1. / 60.;
                        if game.result != Outcome::Playing {
                            if finish == 0 {
                                first = game.result == Outcome::Won && save.clear(index);
                            }
                            finish += 1;
                            if finish > 36 {
                                page = Page::Score;
                                break;
                            }
                        }
                    }
                    if step {
                        input = Input::default();
                    }
                    for id in game.sfx.drain(..) {
                        if !save.muted {
                            sound.play(id);
                        }
                    }
                }
                ui.fight(&game, book[index]);
            }
            Page::Guide | Page::Paused => {
                let paused = page == Page::Paused;
                if paused {
                    ui.fight(&game, book[index]);
                } else {
                    ui.background(11, 0);
                }
                let cmd = ui.help(&save, paused);
                if cmd == 1 || pressed(M) {
                    save.muted = !save.muted;
                }
                if cmd == 2 || pressed(F) {
                    save.gentle = !save.gentle;
                }
                if cmd == 3 || pressed(V) {
                    save.still = !save.still;
                }
                game.save.gentle = save.gentle;
                game.save.still = save.still;
                if esc || cmd == 5 || enter || pressed(H) {
                    page = if paused { Page::Fight } else { back };
                }
                if paused && (cmd == 4 || pressed(B)) {
                    page = Page::Camp;
                }
            }
            Page::Score => {
                ui.fight(&game, book[index]);
                let cmd = ui.end(&game, first);
                if enter || cmd == 1 {
                    if game.result == Outcome::Lost {
                        game = Battle::new(index, &save);
                        finish = 0;
                        acc = 0.;
                        page = Page::Fight;
                        input = Input::default();
                    } else if index + 1 == N {
                        page = Page::Finale;
                    } else {
                        index += 1;
                        page = Page::Camp;
                        if index == 1 && first && !cloud.active() {
                            back = page;
                            cloud.open(true);
                            page = Page::Account
                        }
                    }
                } else if esc {
                    page = Page::Camp;
                }
            }
            Page::Finale => {
                if ui.finale() || enter || esc {
                    page = Page::Camp;
                }
            }
        }
        if from != Page::Account && from != Page::Guide && from != Page::Paused && pressed(M) {
            save.muted = !save.muted;
        }
        if previous != save {
            if !switched {
                failed = if cloud.active() {
                    cloud.change(&save)
                } else {
                    save.write(&path)
                }
                .is_err();
            }
            if previous.muted != save.muted {
                sound.mute(save.muted);
            }
        }
        if (from != page || previous != save) && !save.muted && page != Page::Score {
            sound.play(SELECT);
        }
        if failed {
            ui.center(
                "无法写入存档，请检查磁盘空间与目录权限",
                640.,
                112.,
                19,
                0xff7052,
            );
        }
        next_frame().await;
    }
}
