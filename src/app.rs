//! The window: the only code that touches macroquad. It turns keyboard and
//! mouse into an `Input`, lets the `Session` draw the world into a small
//! framebuffer and the UI into a layer over it, and shows both enlarged with
//! hard pixel edges: the world by the pixel size F2 picks, the UI always by
//! UI_SCALE, with twice the detail.

use final_defense::config::*;
use final_defense::headless::build_village;
use final_defense::render::Frame;
use final_defense::sim::building::Kind;
use final_defense::save::{self, Header, Slot};
use final_defense::ui::menu::{draw_backdrop, draw_loading, load_menu, newest, title_menu, BACK, CONTINUE, LOAD, NEW_GAME, QUIT};
use final_defense::ui::{Input, Key, Session, Tool};
use macroquad::color::{BLACK, WHITE};
use macroquad::input::{is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, mouse_position, mouse_wheel, KeyCode, MouseButton};
use macroquad::math::vec2;
use macroquad::texture::{draw_texture_ex, get_screen_data, DrawTextureParams, FilterMode, Texture2D};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame, screen_dpi_scale, screen_height, screen_width, set_fullscreen, Conf};
use std::time::{Duration, Instant};

const FRAME_TIME: Duration = Duration::from_micros(16_600);

/// Opens the window and runs until it is closed. With `selftest`, builds a
/// village, lets it run for a moment, saves what is on screen to that path and quits.
pub fn run(size: usize, seed: u64, selftest: Option<String>) {
    let conf = Conf {
        window_title: "Final Defense".to_string(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    };
    macroquad::Window::from_config(conf, main_loop(size, seed, selftest));
}

fn held(a: KeyCode, b: KeyCode) -> bool {
    is_key_down(a) || is_key_down(b)
}

/// `scale`: screen pixels per world frame pixel.
fn read_input(scale: f32) -> Input {
    let dpi = screen_dpi_scale();
    let (mx, my) = mouse_position();
    let wheel = mouse_wheel().1;
    let axis = |neg: bool, pos: bool| pos as i32 as f32 - neg as i32 as f32;
    let mut keys = Vec::new();
    let bindings = [
        (KeyCode::Space, Key::Pause),
        (KeyCode::Key1, Key::Speed(0)),
        (KeyCode::Key2, Key::Speed(1)),
        (KeyCode::Key3, Key::Speed(2)),
        (KeyCode::Key4, Key::Speed(3)),
        (KeyCode::T, Key::Tool(Tool::Build(Kind::TownHall))),
        (KeyCode::H, Key::Tool(Tool::Build(Kind::House))),
        (KeyCode::Period, Key::Tool(Tool::Build(Kind::Farm))),
        (KeyCode::R, Key::Flip(1)),
        (KeyCode::F, Key::Flip(-1)),
        (KeyCode::P, Key::Tool(Tool::Build(Kind::FirePit))),
        (KeyCode::L, Key::Tool(Tool::Build(Kind::Woodcutter))),
        (KeyCode::U, Key::Tool(Tool::Build(Kind::Forager))),
        (KeyCode::Key9, Key::Tool(Tool::Build(Kind::Hunter))),
        (KeyCode::Slash, Key::Tool(Tool::Build(Kind::Mine))),
        (KeyCode::C, Key::Tool(Tool::Build(Kind::CoalMine))),
        (KeyCode::I, Key::Tool(Tool::Build(Kind::IronMine))),
        (KeyCode::G, Key::Tool(Tool::Build(Kind::Warehouse))),
        (KeyCode::K, Key::Tool(Tool::Build(Kind::Tavern))),
        (KeyCode::Comma, Key::Tool(Tool::Build(Kind::Market))),
        (KeyCode::N, Key::Tool(Tool::Build(Kind::Mill))),
        (KeyCode::B, Key::Tool(Tool::Build(Kind::Bakery))),
        (KeyCode::O, Key::Tool(Tool::Build(Kind::Dock))),
        (KeyCode::Y, Key::Tool(Tool::Build(Kind::Smithy))),
        (KeyCode::V, Key::Tool(Tool::Build(Kind::Well))),
        (KeyCode::Z, Key::Tool(Tool::Build(Kind::Bridge))),
        (KeyCode::Key5, Key::Tool(Tool::Build(Kind::StorageYard))),
        (KeyCode::Key0, Key::Tool(Tool::Build(Kind::Carpenter))),
        (KeyCode::F4, Key::Tool(Tool::Build(Kind::Weaponsmith))),
        (KeyCode::F5, Key::Tool(Tool::Build(Kind::Arrowsmith))),
        (KeyCode::F6, Key::Tool(Tool::Build(Kind::Armory))),
        (KeyCode::F9, Key::Tool(Tool::Build(Kind::ArrowSupply))),
        (KeyCode::F7, Key::Tool(Tool::Build(Kind::Archery))),
        (KeyCode::F8, Key::Tool(Tool::Build(Kind::Barracks))),
        (KeyCode::F10, Key::Tool(Tool::Build(Kind::Leatherworker))),
        (KeyCode::F12, Key::Tool(Tool::Build(Kind::Swordsmen))),
        (KeyCode::F3, Key::Tool(Tool::Build(Kind::Logistics))),
        (KeyCode::Key6, Key::Tool(Tool::Build(Kind::Brewery))),
        (KeyCode::Key7, Key::Tool(Tool::Build(Kind::TownHouse))),
        (KeyCode::Key8, Key::Tool(Tool::Build(Kind::Stable))),
        (KeyCode::X, Key::Tool(Tool::Bulldoze)),
        (KeyCode::Escape, Key::Cancel),
        (KeyCode::Enter, Key::Confirm),
        (KeyCode::F1, Key::Help),
        (KeyCode::Tab, Key::People),
        (KeyCode::J, Key::Snap),
        (KeyCode::M, Key::WarMap),
    ];
    for (code, key) in bindings {
        if is_key_pressed(code) {
            keys.push(key);
        }
    }
    Input {
        mx: (mx * dpi / UI_SCALE as f32) as i32,
        my: (my * dpi / UI_SCALE as f32) as i32,
        world_mouse: Some(((mx * dpi / scale) as i32, (my * dpi / scale) as i32)),
        left_pressed: is_mouse_button_pressed(MouseButton::Left),
        left_down: is_mouse_button_down(MouseButton::Left),
        right_down: is_mouse_button_down(MouseButton::Right),
        middle_down: is_mouse_button_down(MouseButton::Middle),
        ctrl: held(KeyCode::LeftControl, KeyCode::RightControl),
        shift: held(KeyCode::LeftShift, KeyCode::RightShift),
        // One step per notch: the raw value is +-1 on Linux and +-120 on Windows.
        wheel: (wheel > 0.0) as i32 - (wheel < 0.0) as i32,
        pan: (axis(held(KeyCode::A, KeyCode::Left), held(KeyCode::D, KeyCode::Right)), axis(held(KeyCode::W, KeyCode::Up), held(KeyCode::S, KeyCode::Down))),
        rotate: axis(is_key_down(KeyCode::Q), is_key_down(KeyCode::E)),
        keys,
    }
}

/// What the window shows: the title menu (or the list LOAD opens), the
/// loading screen while a world is made or a save loaded, or the game.
enum Screen {
    /// The saves there are, a line under the title (why a load failed), and
    /// whether the load list is open.
    Title { saves: [Option<Header>; 2], note: String, list: bool },
    Loading(std::sync::mpsc::Receiver<Result<Session, String>>),
    /// The game, and the day it was last autosaved on.
    Playing(Box<Session>, u32),
}

fn title(note: &str) -> Screen {
    Screen::Title { saves: [save::peek(Slot::Save), save::peek(Slot::Autosave)], note: note.to_string(), list: false }
}

/// A session made on a thread of its own (a new world, or a save loaded)
/// while the loading screen shows how far it has got.
fn loading(make: impl FnOnce() -> Result<Session, String> + Send + 'static) -> Screen {
    final_defense::world::progress(0.0, "");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(make());
    });
    Screen::Loading(rx)
}

async fn main_loop(size: usize, seed: u64, selftest: Option<String>) {
    let new_game = || loading(move || Ok(Session::new(size, seed)));
    let mut screen = if selftest.is_some() { new_game() } else { title("") };
    let mut frame = Frame::new(1, 1);
    let mut ui = Frame::layer(1, 1, UI_DETAIL);
    let mut texture: Option<Texture2D> = None;
    let mut ui_texture: Option<Texture2D> = None;
    let mut scale_ix = 0;
    let mut fullscreen = false;
    let mut frames = 0u32;
    loop {
        let started = Instant::now();
        if is_key_pressed(KeyCode::F2) {
            scale_ix = (scale_ix + 1) % PIXEL_SCALES.len();
        }
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }

        // The framebuffer covers the window at `scale` screen pixels per pixel.
        let dpi = screen_dpi_scale();
        let scale = PIXEL_SCALES[scale_ix] as f32;
        let fw = ((screen_width() * dpi / scale).ceil() as usize).clamp(160, 2048);
        let fh = ((screen_height() * dpi / scale).ceil() as usize).clamp(90, 2048);
        if frame.w != fw || frame.h != fh {
            frame.resize(fw, fh);
            texture = None;
        }
        // The UI's layer: always UI_SCALE screen pixels to a pixel.
        let uw = ((screen_width() * dpi / UI_SCALE as f32).ceil() as usize).clamp(160, 2048);
        let uh = ((screen_height() * dpi / UI_SCALE as f32).ceil() as usize).clamp(90, 2048);
        if ui.w != uw || ui.h != uh {
            ui.resize(uw, uh);
            ui_texture = None;
        }

        let mut next = None;
        match &mut screen {
            Screen::Title { saves, note, list } => {
                draw_backdrop(&mut frame);
                ui.clear();
                let menu = if *list { load_menu(saves) } else { title_menu(saves, note) };
                let input = read_input(scale);
                let over = menu.hit(&ui, input.mx, input.my);
                menu.draw(&mut ui, over);
                let load = |slot: Slot| loading(move || save::read(slot));
                match (*list, input.left_pressed.then_some(over).flatten()) {
                    (false, Some(CONTINUE)) => next = newest(saves).map(load),
                    (false, Some(NEW_GAME)) => next = Some(new_game()),
                    (false, Some(LOAD)) => *list = true,
                    (false, Some(QUIT)) => return,
                    (true, Some(BACK)) => *list = false,
                    (true, Some(k)) => next = Some(load([Slot::Save, Slot::Autosave][k])),
                    (true, None) if input.keys.contains(&Key::Cancel) => *list = false,
                    _ => {}
                }
            }
            Screen::Loading(rx) => {
                draw_backdrop(&mut frame);
                ui.clear();
                let (done, what) = final_defense::world::PROGRESS.lock().map_or((0.0, ""), |p| *p);
                draw_loading(&mut ui, done, what);
                match rx.try_recv() {
                    Ok(Ok(mut session)) => {
                        if selftest.is_some() {
                            let c = size as f32 / 2.0;
                            build_village(&mut session.game, c, c);
                            session.speed = SPEEDS.len() - 1;
                        }
                        let day = session.game.clock.day();
                        next = Some(Screen::Playing(Box::new(session), day));
                    }
                    Ok(Err(why)) => next = Some(title(&why)),
                    // Making the world failed: back to the title rather than waiting forever.
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => next = Some(title("THE WORLD COULD NOT BE MADE")),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                }
            }
            Screen::Playing(session, saved_day) => {
                session.frame(&read_input(scale), get_frame_time().min(0.1), &mut frame, &mut ui);
                frames += 1;
                // The autosave, as each new day begins (not in a selftest).
                let day = session.game.clock.day();
                if day != *saved_day && selftest.is_none() {
                    *saved_day = day;
                    if let Err(e) = save::write(Slot::Autosave, session) {
                        eprintln!("autosave failed: {e}");
                    }
                }
            }
        }
        if let Some(s) = next {
            screen = s;
        }

        let tex = texture.get_or_insert_with(|| {
            let t = Texture2D::from_rgba8(fw as u16, fh as u16, frame.bytes());
            t.set_filter(FilterMode::Nearest);
            t
        });
        tex.update_from_bytes(fw as u32, fh as u32, frame.bytes());
        clear_background(BLACK);
        let dest = vec2(fw as f32 * scale / dpi, fh as f32 * scale / dpi);
        draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(dest), ..Default::default() });
        let (pw, ph) = (ui.pw(), ui.ph());
        let tex = ui_texture.get_or_insert_with(|| {
            let t = Texture2D::from_rgba8(pw as u16, ph as u16, ui.bytes());
            t.set_filter(FilterMode::Nearest);
            t
        });
        tex.update_from_bytes(pw as u32, ph as u32, ui.bytes());
        let dest = vec2(uw as f32 * UI_SCALE as f32 / dpi, uh as f32 * UI_SCALE as f32 / dpi);
        draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(dest), ..Default::default() });

        if let Some(path) = &selftest
            && frames == 240
            && let Screen::Playing(session, _) = &screen
        {
            get_screen_data().export_png(path);
            println!("selftest: {} frames, {} villagers, wrote {path}", frames, session.game.npcs.len());
            return;
        }
        next_frame().await;
        // Vsync is only a hint, so cap the frame rate ourselves as well.
        if let Some(rest) = FRAME_TIME.checked_sub(started.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}
