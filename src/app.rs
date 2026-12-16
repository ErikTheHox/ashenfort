//! The window: the only code that touches macroquad. It turns keyboard and
//! mouse into an `Input` by the player's key bindings (`settings`), lets the
//! `Session` draw the world into a small framebuffer and the UI into a layer
//! over it, and shows both enlarged with hard pixel edges: the world by the
//! zoom's step (a screen pixel to a world pixel at 1x, `config::NEAREST`),
//! the UI always by UI_SCALE, with twice the detail. It also runs the menus: the title menu, the loading screen, and
//! the game menu Esc opens when it has nothing else to close.

use crate::audio::Audio;
use ashenfort::config::*;
use ashenfort::headless::{build_village, ready_town};
use ashenfort::render::Frame;
use ashenfort::save::{self, Slot};
use ashenfort::settings::{Action, Settings};
use ashenfort::scene::Scene;
use ashenfort::sim::Setup;
use ashenfort::ui::menu::*;
use ashenfort::ui::scroll::Hit as ScrollHit;
use ashenfort::ui::sounds::SoundList;
use ashenfort::ui::tools::{Figures, Tools};
use ashenfort::ui::{Input, Key, Session};
use macroquad::color::{Color, BLACK, WHITE};
use macroquad::input::{get_last_key_pressed, is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released, mouse_position, mouse_wheel, KeyCode, MouseButton};
use macroquad::material::gl_use_default_material;
use macroquad::math::vec2;
use macroquad::shapes::{draw_line, draw_triangle};
use macroquad::texture::{draw_texture_ex, get_screen_data, DrawTextureParams};
use macroquad::time::{get_frame_time, get_time};
use macroquad::window::{clear_background, next_frame, screen_dpi_scale, screen_height, screen_width, set_fullscreen, Conf};
/// A frame's share of a second: no frame begins sooner after the last (not
/// in a browser, which paces the frames itself).
#[cfg(not(target_arch = "wasm32"))]
const FRAME_TIME: f64 = 0.0166;

/// Opens the window and runs until it is closed. With `selftest`, builds a
/// village, lets it run for a moment, saves what is on screen to that path and quits.
/// A seed for a new map: another every time.
pub fn fresh_seed() -> u64 {
    // (By the thousandth of a second: a page's clock tells no finer.)
    (ashenfort::clock::unix() * 1000.0) as u64 % 1_000_000 + 2
}

/// Opens the window on the title menu. A new game is set up on its page, on
/// a new map each time - on `setup`'s seed if `fixed` (`--seed`, `--map`).
/// With `selftest` there is no menu: the game is `setup`'s. Nor with `town`:
/// the game is a town of so many houses ready made on `setup`'s map
/// (`headless::ready_town`), and every few seconds how long its frames take
/// is printed - in a browser, to the page's console.
pub fn run(setup: Setup, fixed: bool, selftest: Option<String>, town: Option<u32>, cpu_fog: bool) {
    let conf = Conf {
        window_title: "Ashenfort".to_string(),
        window_width: if film_asked().is_some() { 1920 } else { 1280 }, // (a film's: `film::W`, `H`)
        window_height: if film_asked().is_some() { 1080 } else { 720 },
        // (In a browser the page's own pixels: a screen that packs two or
        // three to each would have the one thread draw four or nine times as much.)
        high_dpi: !IN_BROWSER,
        // (Measuring, a frame is not held back for the screen: `Measure`.)
        fullscreen: ashenfort::probe::on(),
        // (`--as-played`: held back as in play, to see what the screen gets.)
        platform: macroquad::miniquad::conf::Platform { swap_interval: ((ashenfort::probe::on() && !as_played()) || film_asked().is_some()).then_some(0), ..Default::default() },
        ..Default::default()
    };
    macroquad::Window::from_config(conf, main_loop(setup, fixed, selftest, town, cpu_fog));
}

/// The keys that can be bound, by the names `settings.txt` uses. (Esc is
/// not: it opens the menus.)
const KEY_NAMES: [(KeyCode, &str); 86] = [
    (KeyCode::A, "A"), (KeyCode::B, "B"), (KeyCode::C, "C"), (KeyCode::D, "D"), (KeyCode::E, "E"), (KeyCode::F, "F"),
    (KeyCode::G, "G"), (KeyCode::H, "H"), (KeyCode::I, "I"), (KeyCode::J, "J"), (KeyCode::K, "K"), (KeyCode::L, "L"),
    (KeyCode::M, "M"), (KeyCode::N, "N"), (KeyCode::O, "O"), (KeyCode::P, "P"), (KeyCode::Q, "Q"), (KeyCode::R, "R"),
    (KeyCode::S, "S"), (KeyCode::T, "T"), (KeyCode::U, "U"), (KeyCode::V, "V"), (KeyCode::W, "W"), (KeyCode::X, "X"),
    (KeyCode::Y, "Y"), (KeyCode::Z, "Z"),
    (KeyCode::Key0, "0"), (KeyCode::Key1, "1"), (KeyCode::Key2, "2"), (KeyCode::Key3, "3"), (KeyCode::Key4, "4"),
    (KeyCode::Key5, "5"), (KeyCode::Key6, "6"), (KeyCode::Key7, "7"), (KeyCode::Key8, "8"), (KeyCode::Key9, "9"),
    (KeyCode::F1, "F1"), (KeyCode::F2, "F2"), (KeyCode::F3, "F3"), (KeyCode::F4, "F4"), (KeyCode::F5, "F5"), (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"), (KeyCode::F8, "F8"), (KeyCode::F9, "F9"), (KeyCode::F10, "F10"), (KeyCode::F11, "F11"), (KeyCode::F12, "F12"),
    (KeyCode::Space, "SPACE"), (KeyCode::Enter, "ENTER"), (KeyCode::Tab, "TAB"), (KeyCode::Period, "PERIOD"),
    (KeyCode::Comma, "COMMA"), (KeyCode::Slash, "SLASH"), (KeyCode::Minus, "MINUS"), (KeyCode::Equal, "EQUAL"),
    (KeyCode::Semicolon, "SEMICOLON"), (KeyCode::Apostrophe, "APOSTROPHE"),
    // (The key left of Z on a European keyboard, < and >.)
    (KeyCode::World2, "LESS"), (KeyCode::Delete, "DELETE"), (KeyCode::Up, "UP"), (KeyCode::Down, "DOWN"), (KeyCode::Left, "LEFT"), (KeyCode::Right, "RIGHT"),
    (KeyCode::KpAdd, "KPADD"), (KeyCode::KpSubtract, "KPSUBTRACT"), (KeyCode::PageUp, "PAGEUP"), (KeyCode::PageDown, "PAGEDOWN"),
    (KeyCode::Home, "HOME"), (KeyCode::End, "END"), (KeyCode::Insert, "INSERT"), (KeyCode::Backspace, "BACKSPACE"),
    // (GRAVE: the key left of 1.)
    (KeyCode::LeftBracket, "LBRACKET"), (KeyCode::RightBracket, "RBRACKET"), (KeyCode::Backslash, "BACKSLASH"), (KeyCode::GraveAccent, "GRAVE"),
    (KeyCode::Kp0, "KP0"), (KeyCode::Kp1, "KP1"), (KeyCode::Kp2, "KP2"), (KeyCode::Kp3, "KP3"), (KeyCode::Kp4, "KP4"),
    (KeyCode::Kp5, "KP5"), (KeyCode::Kp6, "KP6"), (KeyCode::Kp7, "KP7"), (KeyCode::Kp8, "KP8"), (KeyCode::Kp9, "KP9"),
];

/// The keys another can be bound with, held, as its name begins.
const HELD: [(&str, KeyCode, KeyCode); 3] = [
    ("CTRL+", KeyCode::LeftControl, KeyCode::RightControl),
    ("SHIFT+", KeyCode::LeftShift, KeyCode::RightShift),
    ("ALT+", KeyCode::LeftAlt, KeyCode::RightAlt),
];

fn code(name: &str) -> Option<KeyCode> {
    KEY_NAMES.iter().find(|(_, n)| *n == name).map(|(c, _)| *c)
}

fn held(a: KeyCode, b: KeyCode) -> bool {
    is_key_down(a) || is_key_down(b)
}

/// Whether the key `name` is pressed or held down (`test`). "CTRL+C" is C
/// with Ctrl held - and then C alone is not, if anything is bound to the two
/// (Shift and Alt the same: `HELD`).
fn on(s: &Settings, name: &str, test: fn(KeyCode) -> bool) -> bool {
    match HELD.iter().find_map(|&(with, a, b)| Some((name.strip_prefix(with)?, a, b))) {
        Some((key, a, b)) => code(key).is_some_and(test) && held(a, b),
        None => code(name).is_some_and(test) && !HELD.iter().any(|&(with, a, b)| held(a, b) && s.bound(&format!("{with}{name}"))),
    }
}

/// Whether a key bound to `action` was pressed this frame.
fn pressed(s: &Settings, action: Action) -> bool {
    s.keys_of(action).any(|n| on(s, n, is_key_pressed))
}

/// The menus' keys this frame (`MenuKeys`): Tab and Down on, Shift+Tab and
/// Up back, Left and Right along a row, Enter or Space to press.
fn menu_keys() -> MenuKeys {
    let shift = held(KeyCode::LeftShift, KeyCode::RightShift);
    let tab = is_key_pressed(KeyCode::Tab);
    let on = (tab && !shift) || is_key_pressed(KeyCode::Down);
    let back = (tab && shift) || is_key_pressed(KeyCode::Up);
    MenuKeys {
        way: on as i32 - back as i32,
        side: is_key_pressed(KeyCode::Right) as i32 - is_key_pressed(KeyCode::Left) as i32,
        press: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space),
    }
}

/// `scale`: screen pixels per world frame pixel.
fn read_input(scale: f32, s: &Settings, burst: &mut ashenfort::ui::WheelBurst) -> Input {
    let dpi = screen_dpi_scale();
    let (mx, my) = mouse_position();
    let wheel = mouse_wheel().1;
    let axis = |neg: bool, pos: bool| pos as i32 as f32 - neg as i32 as f32;
    let down = |action: Action| s.keys_of(action).any(|n| on(s, n, is_key_down));
    // (Either of an action's keys; once, if both are pressed together.)
    let mut keys: Vec<Key> = s.keys.iter().filter_map(|(a, names)| if let Action::Game(k) = *a { names.iter().any(|n| on(s, n, is_key_pressed)).then_some(k) } else { None }).collect();
    if is_key_pressed(KeyCode::Escape) {
        keys.push(Key::Cancel);
    }
    Input {
        mx: (mx * dpi / UI_SCALE as f32) as i32,
        my: (my * dpi / UI_SCALE as f32) as i32,
        world_mouse: Some(((mx * dpi / scale) as i32, (my * dpi / scale) as i32)),
        left_pressed: is_mouse_button_pressed(MouseButton::Left),
        left_released: is_mouse_button_released(MouseButton::Left),
        left_down: is_mouse_button_down(MouseButton::Left),
        right_down: is_mouse_button_down(MouseButton::Right),
        middle_down: is_mouse_button_down(MouseButton::Middle),
        ctrl: held(KeyCode::LeftControl, KeyCode::RightControl),
        shift: held(KeyCode::LeftShift, KeyCode::RightShift),
        alt: held(KeyCode::LeftAlt, KeyCode::RightAlt),
        // One step per notch: the raw value is +-1 on Linux and +-120 on
        // Windows. In a browser, one per burst of events (`WheelBurst`).
        wheel: if IN_BROWSER { burst.step(wheel, get_time()) } else { (wheel > 0.0) as i32 - (wheel < 0.0) as i32 },
        pan: (
            axis(down(Action::Pan(2)), down(Action::Pan(3))),
            axis(down(Action::Pan(0)), down(Action::Pan(1))),
        ),
        rotate: axis(down(Action::Turn(-1)), down(Action::Turn(1))),
        zoom: pressed(s, Action::Zoom(1)) as i32 - pressed(s, Action::Zoom(-1)) as i32,
        status: down(Action::Status),
        keys,
        middle: s.keys.iter().filter_map(|(a, names)| if let Action::Game(k) = *a { names.iter().any(|n| n == "MIDDLE").then_some(k) } else { None }).collect(),
        typed: {
            // (Letters too, for a search field: none with Ctrl held, when
            // they are commands - Ctrl+F, the search itself, as '\u{6}'.)
            let ctrl = held(KeyCode::LeftControl, KeyCode::RightControl);
            let mut typed: Vec<char> = std::iter::from_fn(macroquad::input::get_char_pressed).filter(|c| c.is_ascii_digit() || (!ctrl && (c.is_ascii_alphabetic() || *c == ' '))).map(|c| c.to_ascii_uppercase()).collect();
            if ctrl && is_key_pressed(KeyCode::F) {
                typed.push('\u{6}');
            }
            if is_key_pressed(KeyCode::Backspace) {
                typed.push('\u{8}');
            }
            // (Tab, to the next figure: with Shift, the one before.)
            if is_key_pressed(KeyCode::Tab) {
                typed.push('\t');
            }
            typed
        },
    }
}

/// A page of the menus, over the title or the game.
enum Page {
    Main,
    /// The new game page, on the title (its picks are the window's, kept from game to game).
    NewGame,
    Load(Saves),
    /// The settings.
    Settings,
    /// Asking before leaving the game for the title (`TO_TITLE`) or the desktop (`QUIT_GAME`).
    Confirm(usize),
    /// Saying the game was saved (true) or could not be, till OK is clicked.
    Saved(bool),
    /// The key list: its first row shown, the row and key slot (main or
    /// second) waiting for a key, and how far below its top the scrollbar's
    /// thumb is held.
    Keys(usize, Option<(usize, usize)>, Option<i32>),
    /// The town has fallen: the ten longest-held towns, and where this one came.
    Over(Vec<ashenfort::sim::score::Score>, Option<usize>),
}

impl Page {
    /// A number of its own for each page (`menu::Clicks`).
    fn number(&self) -> u32 {
        match self {
            Page::Main => 0,
            Page::NewGame => 1,
            Page::Load(_) => 2,
            Page::Settings => 3,
            Page::Confirm(_) => 4,
            Page::Saved(_) => 5,
            Page::Keys(..) => 6,
            Page::Over(..) => 7,
        }
    }
}

/// What the window shows: the title menu, the loading screen while a world
/// is made or a save loaded, or the game.
enum Screen {
    /// The saves there are, a line under the title (why a load failed), and the page open.
    /// (`best`: the longest a town has held on this machine, for the title menu.)
    Title { saves: Saves, note: String, page: Page, best: Option<String> },
    Loading(std::sync::mpsc::Receiver<Result<Session, String>>),
    /// The game; the day it was last autosaved on; the game menu's page and
    /// its note, if it is open; and whether the game was paused before.
    Playing { session: Box<Session>, saved_day: u32, menu: Option<Page>, note: String, was_paused: bool },
}

fn saves() -> Saves {
    [save::peek(Slot::Save), save::peek(Slot::Autosave), save::peek(Slot::Peaceful)]
}

/// How long the longest-held town on this machine held, in words.
fn best() -> Option<String> {
    save::scores().into_iter().max_by_key(|s| s.days).map(|s| s.held())
}

fn title(note: &str) -> Screen {
    Screen::Title { saves: saves(), note: note.to_string(), page: Page::Main, best: best() }
}

/// A session made on a thread of its own (a new world, or a save loaded)
/// while the loading screen shows how far it has got. In a browser there is
/// one thread: the making waits (`WAITING`) till the loading screen has been
/// shown, and then holds the page still while it is done.
fn loading(make: impl FnOnce() -> Result<Session, String> + Send + 'static) -> Screen {
    ashenfort::world::progress(0.0, if IN_BROWSER { "MAKING THE WORLD: A MOMENT" } else { "" });
    let (tx, rx) = std::sync::mpsc::channel();
    let job = move || {
        let _ = tx.send(make());
    };
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(job);
    #[cfg(target_arch = "wasm32")]
    WAITING.with(|w| *w.borrow_mut() = Some((Box::new(job), 0)));
    Screen::Loading(rx)
}

// In a browser: the session to be made, and how many frames of the loading
// screen have been shown since it was asked for.
#[cfg(target_arch = "wasm32")]
thread_local! {
    #[allow(clippy::type_complexity)]
    static WAITING: std::cell::RefCell<Option<(Box<dyn FnOnce()>, u32)>> = const { std::cell::RefCell::new(None) };
}

/// In a browser, once a frame: the waiting session is made, if the loading
/// screen has been up for two frames (so that it is on the page by then).
#[cfg(target_arch = "wasm32")]
fn make_waiting() {
    let due = WAITING.with(|w| {
        let mut w = w.borrow_mut();
        match w.as_mut() {
            Some((_, shown)) if *shown < 2 => {
                *shown += 1;
                None
            }
            Some(_) => w.take(),
            None => None,
        }
    });
    if let Some((job, _)) = due {
        job();
    }
}

/// What a page asks of the window, beyond changing itself.
enum Ask {
    Nothing,
    /// Back to the main page (or out of the game menu).
    Back,
    Load(Slot),
}

/// The pages the title and the game menu share: the load list, the
/// settings and the key list. Draws `page` and acts on the input.
fn shared_page(page: &mut Page, ui: &mut Frame, input: &Input, settings: &mut Settings, audio: &mut Audio, store: bool) -> Ask {
    let esc = input.keys.contains(&Key::Cancel);
    // (A button acts when the mouse button is let go on it: `Clicks`.)
    let click = input.left_released;
    let changed = |s: &Settings| {
        if store && let Err(e) = s.store() {
            eprintln!("settings not kept: {e}");
        }
    };
    match page {
        Page::Main | Page::NewGame | Page::Over(..) | Page::Confirm(_) | Page::Saved(_) => Ask::Nothing,
        Page::Load(saves) => {
            let menu = load_menu(saves);
            let over = menu.hit(ui, input.mx, input.my);
            menu.draw(ui, over);
            let slots = load_slots(saves);
            match (esc, click.then_some(over).flatten()) {
                (true, _) => Ask::Back,
                (_, Some(k)) => slots.get(k).map_or(Ask::Back, |&slot| Ask::Load(slot)),
                _ => Ask::Nothing,
            }
        }
        Page::Settings => {
            let over = {
                let page = SettingsPage { s: settings };
                let over = page.hit(ui, input.mx, input.my);
                page.draw(ui, over);
                over
            };
            if esc {
                return Ask::Back;
            }
            match over {
                Some(SetHit::Back) if click => return Ask::Back,
                // Everything on the page as the game comes; the keys kept.
                Some(SetHit::Defaults) if click => {
                    let keys = std::mem::take(&mut settings.keys);
                    let was = settings.fullscreen;
                    *settings = Settings { keys, ..Settings::default() };
                    // (Only when it changes: a window asked to leave a
                    // fullscreen it is not in may complain - a browser does.)
                    if settings.fullscreen != was {
                        set_fullscreen(settings.fullscreen);
                    }
                    audio.set_volumes(settings);
                }
                Some(SetHit::Row(FULLSCREEN, _)) if click => {
                    settings.fullscreen = !settings.fullscreen;
                    set_fullscreen(settings.fullscreen);
                }
                Some(SetHit::Row(AUTOSAVE, _)) if click => settings.autosave = !settings.autosave,
                // A volume: set where the slider is pressed, and follows the mouse while held.
                Some(SetHit::Row(k, level)) if input.left_down && (MASTER..=MUSIC).contains(&k) => {
                    let v = match k {
                        MASTER => &mut settings.master,
                        EFFECTS => &mut settings.effects,
                        AMBIENCE => &mut settings.ambience,
                        _ => &mut settings.music,
                    };
                    if *v == level {
                        return Ask::Nothing;
                    }
                    *v = level;
                    audio.set_volumes(settings);
                }
                _ => return Ask::Nothing,
            }
            changed(settings);
            Ask::Nothing
        }
        Page::Keys(scroll, picking, drag) => {
            let list = KeyList::new(settings, *scroll, *picking);
            let over = list.hit(ui, input.mx, input.my);
            // (The thumb lit while it is held, wherever the mouse is.)
            list.draw(ui, drag.map(|grab| KeyHit::Bar(ScrollHit::Thumb(grab))).or(over));
            if let Some((row, slot)) = *picking {
                // Esc keeps the key it has; another key the game knows is bound.
                match get_last_key_pressed() {
                    Some(KeyCode::Escape) => *picking = None,
                    Some(c) => {
                        if let Some(&(_, name)) = KEY_NAMES.iter().find(|(k, _)| *k == c) {
                            let with = HELD.iter().find(|&&(_, a, b)| held(a, b)).map_or("", |h| h.0);
                            settings.rebind(row, slot, &format!("{with}{name}"));
                            *picking = None;
                            changed(settings);
                        }
                    }
                    // (The middle button: for the game's own keys.)
                    None if is_mouse_button_pressed(MouseButton::Middle) && matches!(settings.keys[row].0, Action::Game(_)) => {
                        settings.rebind(row, slot, "MIDDLE");
                        *picking = None;
                        changed(settings);
                    }
                    None => {}
                }
                return Ask::Nothing;
            }
            // The thumb held: the list follows the mouse till the button is let go.
            if let Some(grab) = *drag {
                match list.bar(ui) {
                    Some(bar) if input.left_down => *scroll = bar.dragged(input.my - grab),
                    _ => *drag = None,
                }
                return Ask::Nothing;
            }
            let room = list.shown(ui.h);
            *scroll = (*scroll as i32 - input.wheel).clamp(0, list.rows.len().saturating_sub(room) as i32) as usize;
            // A right click takes a key away.
            if is_mouse_button_pressed(MouseButton::Right)
                && let Some(KeyHit::Slot(r, j)) = over
            {
                settings.clear(r, j);
                changed(settings);
                return Ask::Nothing;
            }
            // (The thumb is taken hold of as the button goes down.)
            if let (true, Some(KeyHit::Bar(ScrollHit::Thumb(grab)))) = (input.left_pressed, over) {
                *drag = Some(grab);
                return Ask::Nothing;
            }
            match (esc, click.then_some(over).flatten()) {
                (true, _) | (_, Some(KeyHit::Back)) => Ask::Back,
                (_, Some(KeyHit::Reset)) => {
                    settings.keys = Settings::default().keys;
                    changed(settings);
                    Ask::Nothing
                }
                (_, Some(KeyHit::Slot(r, j))) => {
                    *picking = Some((r, j));
                    Ask::Nothing
                }
                (_, Some(KeyHit::Bar(ScrollHit::Thumb(_)))) => {
                    Ask::Nothing
                }
                (_, Some(KeyHit::Bar(ScrollHit::Page(down)))) => {
                    if let Some(bar) = list.bar(ui) {
                        *scroll = bar.paged(down);
                    }
                    Ask::Nothing
                }
                _ => Ask::Nothing,
            }
        }
    }
}

/// `--measure` (`running.md`): the game stepped through every view of the
/// ladder, fullscreen: at each, `MEASURE_WARM` frames unmeasured, then
/// `MEASURE_FRAMES` with the view still and as many with it gliding
/// as fast as the keys pan, there and back; for each a table of
/// where a frame's time went (`ashenfort::probe`), then the window closes.
/// With `--as-played` the frames are held back for the screen as in play.
/// With `--shots DIR` the game stands paused and a picture of the window is
/// written at each view (to lay one build's beside another's).
#[derive(Default)]
struct Measure {
    frames: u32,
    /// When the last frame began, and each measured frame's milliseconds.
    last: f64,
    took: Vec<f64>,
    /// The sums as the last frame began, and the slowest frame's own since the last table.
    sums: Vec<(&'static str, f64)>,
    slowest: (f64, Vec<(&'static str, f64)>),
    /// Where the view stood as the measuring began: every step looks from there.
    from: Option<(f32, f32)>,
    shots: Option<String>,
    /// A picture of the window to write as this frame ends.
    shoot: Option<String>,
}

const MEASURE_WARM: u32 = 120;
const MEASURE_FRAMES: u32 = 150;

/// `--film NAME`: the film or set of pictures to make (`ashenfort::film`),
/// written into `--out DIR` (`film`).
fn film_asked() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    return std::env::args().skip_while(|a| a != "--film").nth(1);
    #[cfg(target_arch = "wasm32")]
    None
}

/// `--measure --as-played`: vsync and the frame cap left on.
fn as_played() -> bool {
    std::env::args().any(|a| a == "--as-played")
}

impl Measure {
    /// The frames measured since the last table: their table.
    fn table(&mut self, what: &str, (scale, zoom): (u32, i32), frame: (usize, usize), people: usize) {
        let n = self.took.len().max(1) as f64;
        let mean = self.took.iter().sum::<f64>() / n;
        self.took.sort_by(f64::total_cmp);
        let (most, worst) = (self.took[self.took.len() * 99 / 100], self.took[self.took.len() - 1]);
        println!("view {scale}:{zoom} {what}; frame {} x {}; {people} people; {mean:.1} ms a frame ({:.0} a second), the slowest in a hundred {most:.1}, the slowest {worst:.1}", frame.0, frame.1, 1000.0 / mean);
        for (name, ms) in ashenfort::probe::take() {
            println!("  {:<44}{:>7.2}", name, ms / n);
        }
        println!("  the slowest frame, {:.1} ms:", self.slowest.0);
        for (name, ms) in std::mem::take(&mut self.slowest).1.into_iter().filter(|s| s.1 >= 1.0) {
            println!("    {:<42}{:>7.2}", name, ms);
        }
        self.sums.clear();
        self.took.clear();
    }

    /// Before a frame of the game: sets its view. False when all is measured.
    fn step(&mut self, session: &mut Session, frame: (usize, usize)) -> bool {
        // (Last, the nearest view magnified: `Session::magnified`.)
        let mut ladder = ashenfort::render::view_ladder(session.pixel, 1).to_vec();
        ladder.push(ladder[0]);
        let last = ladder.len() - 1;
        let each = MEASURE_WARM + 2 * MEASURE_FRAMES;
        let (k, at) = ((self.frames / each) as usize, self.frames % each);
        let now = ashenfort::clock::seconds();
        if at > MEASURE_WARM || (at == 0 && k > 0) || (1..=3).contains(&at) {
            self.took.push((now - self.last) * 1000.0);
            // (What the slowest frame of a leg went on: the sums' growth over it.)
            let sums = ashenfort::probe::peek();
            if (now - self.last) * 1000.0 > self.slowest.0 {
                let was = |name: &str| self.sums.iter().find(|s| s.0 == name).map_or(0.0, |s| s.1);
                self.slowest = ((now - self.last) * 1000.0, sums.iter().map(|&(name, ms)| (name, ms - was(name))).collect());
            }
        }
        self.sums = ashenfort::probe::peek();
        self.last = now;
        // (`--run-on TICKS`: the game run on so long first - to noon, to winter:
        // not the same twice, its paths are found on other threads.)
        if self.frames == 0 {
            let on = std::env::args().skip_while(|a| a != "--run-on").nth(1).and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
            (0..on).for_each(|_| session.game.tick());
            // (`--rain`: the clock alone on to the next heavy rain.)
            while std::env::args().any(|a| a == "--rain") && session.game.clock.weather().rain < 0.9 {
                session.game.clock.tick += 20;
            }
            // (`--keep FILE`: saved there as it then stands, to measure from again.)
            if let Some(path) = std::env::args().skip_while(|a| a != "--keep").nth(1) {
                let _ = std::fs::write(path, ashenfort::save::encode(session));
            }
        }
        let people = session.game.npcs.len();
        if at == 0 && k > 0 {
            self.table("gliding", ladder[k - 1], frame, people);
        }
        if at == 0 {
            ashenfort::probe::take();
        }
        if k >= ladder.len() {
            return false;
        }
        // (The frames that make a step of the zoom: every tile of the view.)
        if at == 3 {
            let first = self.took.iter().copied().fold(0.0, f64::max);
            println!("to view {}:{}{}, the slowest of the step's first frames {first:.1} ms", ladder[k].0, ladder[k].1, if k == last { " magnified" } else { "" });
            // (And what the three of them took, all told.)
            for (name, ms) in ashenfort::probe::take().into_iter().filter(|(_, ms)| *ms >= 3.0) {
                println!("  {:<44}{:>7.2}", name, ms);
            }
        }
        if at == MEASURE_WARM {
            self.took.clear();
            self.slowest = Default::default();
            self.sums.clear();
            ashenfort::probe::take();
            // (Taken as the frame ends: `main_loop`.)
            self.shoot = self.shots.as_ref().map(|dir| format!("{dir}/view_{k}.png"));
        }
        if at == MEASURE_WARM + MEASURE_FRAMES {
            self.table("still", ladder[k], frame, people);
        }
        (session.scale, session.cam.zoom, session.magnified) = (ladder[k].0, ladder[k].1, k == last);
        let from = *self.from.get_or_insert((session.cam.x, session.cam.y));
        if at == 0 {
            (session.cam.x, session.cam.y) = from;
        }
        session.paused = self.shots.is_some();
        // (Gliding: out for half the frames, back for the other half.)
        if at >= MEASURE_WARM + MEASURE_FRAMES {
            let back = at >= MEASURE_WARM + MEASURE_FRAMES * 3 / 2;
                        // (As fast as the keys pan, `Session::move_camera`: 17 frame
            // pixels a frame at 4K from 1:1 out; `--glide N`: N of them.)
            let keys = 260.0 / 60.0 * session.pixel as f32 / ladder[k].0 as f32;
            let glide = std::env::args().skip_while(|a| a != "--glide").nth(1).and_then(|n| n.parse().ok()).unwrap_or(keys);
            let by = glide * ladder[k].1 as f32 * if back { -1.0 } else { 1.0 };
            (session.cam.x, session.cam.y) = (session.cam.x + by, session.cam.y + by * 0.5);
        }
        self.frames += 1;
        true
    }
}

async fn main_loop(setup: Setup, fixed: bool, selftest: Option<String>, town: Option<u32>, cpu_fog: bool) {
    // A selftest leaves the player's settings and saves alone - and so does
    // a ready-made town, and a film; a page has nowhere to keep them.
    let store = selftest.is_none() && town.is_none() && !IN_BROWSER && !ashenfort::probe::on() && film_asked().is_none();
    let mut settings = if store { Settings::load() } else { Settings::default() };
    // The painted world's textures and shaders, made the first time it shows.
    // (Always the game's look since 2026-12-10, the owner: "we are not gonna
    // keep that in the game any more" - its switch, F3 and a setting, gone.)
    let mut painter: Option<crate::painted::Painted> = None;
    // (The fog of war's sight squares and shader, made the first time they are wanted.)
    let mut fog_shade: Option<crate::fog_shade::FogShade> = None;
    // In a browser its pictures are fetched first (`painted::fetch`), at
    // the start; till they have come the frame draws all.
    let mut fetching = false;
    // Screen pixels to a world pixel at the view's nearest step: NEAREST, or
    // in a browser as few as the window is small enough for (BROWSER_FRAME_PX).
    let pixel = if IN_BROWSER {
        let px = screen_width() * screen_height() * screen_dpi_scale().powi(2);
        BROWSER_PIXELS.into_iter().find(|&p| px / (p as f32).powi(2) <= BROWSER_FRAME_PX).unwrap_or(BROWSER_PIXELS[BROWSER_PIXELS.len() - 1])
    } else {
        NEAREST
    };
    let mut audio = Audio::new(&settings);
    // The debug tools (F8): the sound list - what is heard - and the
    // commands and enemies; kept from game to game.
    let mut tools = Tools::new(SoundList::new(Audio::files()));
    let mut clicks = ashenfort::ui::menu::Clicks::default();
    let mut wheel_burst = ashenfort::ui::WheelBurst::default();
    if settings.fullscreen {
        set_fullscreen(true);
    }
    let new_game = |setup: Setup| {
        println!("map: {}, {} px (seed {})", setup.layout.name(), setup.size, setup.seed);
        loading(move || Ok(Session::new_game(&setup)))
    };
    // The new game page's picks, kept from game to game while the window is open.
    let mut picks = SETUP_FIRST;
    // And the map's number typed there (`SetupPage::number`).
    let mut number = String::new();
    // The keyboard's focus on the title menu and on the new game page
    // (`step_focus`, `SetupPage::keyed`): each page opens on its own first
    // (the title's first live button, the new game page's START); the
    // mouse moved over a button puts it there. And the page it is on, and
    // where the mouse was.
    let (mut title_focus, mut setup_focus, mut focus_page, mut last_mouse) = (CONTINUE, SETUP_START, 0, (0, 0));
    // The title's scene, while the title is up.
    let mut scene: Option<Scene> = None;
    // (`--measure --save FILE`: that save rather than a town or a new game.)
    let measured_save = std::env::args().skip_while(|a| a != "--save").nth(1).filter(|_| ashenfort::probe::on());
    let mut measure = Measure { shots: std::env::args().skip_while(|a| a != "--shots").nth(1), ..Default::default() };
    // A film (`--film NAME`): its script on a thread of its own, the window
    // drawing what it is handed, painted, with no interface.
    #[cfg(not(target_arch = "wasm32"))]
    let (film, mut screen) = match film_asked() {
        Some(name) => {
            let out = std::env::args().skip_while(|a| a != "--out").nth(1).unwrap_or_else(|| "film".into());
            let (booth, session) = ashenfort::film::start(name, out);
            (Some(booth), Some(Screen::Playing { session, saved_day: 0, menu: None, note: String::new(), was_paused: false }))
        }
        None => (None, None),
    };
    #[cfg(target_arch = "wasm32")]
    let (film, mut screen): (Option<()>, Option<Screen>) = (None, None);
    // (The frame of it in hand: what the script asked for.)
    #[cfg(not(target_arch = "wasm32"))]
    let mut take: Option<ashenfort::film::Take> = None;
    let mut screen = match town {
        _ if screen.is_some() => screen.take().unwrap_or_else(|| title("")),
        _ if measured_save.is_some() => {
            let path = measured_save.clone().unwrap_or_default();
            loading(move || ashenfort::save::read_file(std::path::Path::new(&path)))
        }
        // A town ready made, the view on its hall (a selftest's too, when asked).
        Some(houses) => loading(move || {
            let mut session = Session::start(&setup);
            let (x, y) = ready_town(&mut session.game, houses, true).ok_or("NO GROUND FOR A TOWN")?.0;
            (session.cam.x, session.cam.y, session.debug) = (x, y, true);
            Ok(session)
        }),
        None if selftest.is_some() => new_game(setup),
        None => title(""),
    };
    // (A ready-made town's frames: how many since the last line printed, and
    // how long they, their ticks and their drawing took.)
    let mut measured = (0u32, [0.0f64; 3], ashenfort::clock::seconds());
    let mut frame = Frame::new(1, 1);
    let mut ui = Frame::layer(1, 1, UI_DETAIL);
    // (Cleared and handed to the card only where it is drawn on: `Frame::marks`.)
    ui.track();
    let mut texture = crate::sparse::Sparse::default();
    let mut ui_texture = crate::sparse::Sparse::default();
    let mut frames = 0u32;
    // Milliseconds a frame, on average (STATS, F8); and the painted world's
    // last, None while it is not drawn.
    let mut frame_ms = 16.7f32;
    let mut painting_ms = None;
    // The fewest screen pixels a world pixel may be on this machine, and how
    // long the world takes to draw at it (`DRAW_SLOW_MS`): on a PC one,
    // always; in a browser no finer than its nearest step, till the drawing
    // proves quick (BROWSER_FRAME_PX).
    let (mut coarse, mut slow) = (if IN_BROWSER { pixel } else { 1u32 }, 0.0f32);
    // In a browser the page may leave fullscreen without the game's doing
    // (the browser's own Esc), or refuse to enter it: the setting follows
    // what the page shows - at once when that changes, and after a second
    // of the two not agreeing (what was asked for was not given).
    #[cfg(target_arch = "wasm32")]
    let (mut full, mut apart) = (crate::browser::fullscreen(), 0u32);
    loop {
        // A film's next frame: its session in the window's place till it is drawn.
        #[cfg(not(target_arch = "wasm32"))]
        if let (Some(booth), Screen::Playing { session, .. }) = (&film, &mut screen) {
            let Ok(mut asked) = booth.takes.recv() else { return };
            std::mem::swap(session, &mut asked.session);
            take = Some(asked);
        }
        let started = ashenfort::clock::seconds();
        #[cfg(target_arch = "wasm32")]
        {
            let now = crate::browser::fullscreen();
            apart = if now == settings.fullscreen { 0 } else { apart + 1 };
            if now != full || apart > 60 {
                (settings.fullscreen, apart) = (now, 0);
            }
            full = now;
        }
        let picking = matches!(screen, Screen::Title { page: Page::Keys(_, Some(_), _), .. } | Screen::Playing { menu: Some(Page::Keys(_, Some(_), _)), .. });
        if !fetching && !crate::painted::ready() {
            fetching = true;
            macroquad::experimental::coroutines::start_coroutine(crate::painted::fetch());
        }
        if !picking && pressed(&settings, Action::Sounds) {
            tools.open = !tools.open;
            // (Opened in a game: every tower's ammunition full at once - `Game::fill_tower_ammo`.)
            if let (true, Screen::Playing { session, .. }) = (tools.open, &mut screen) {
                session.game.fill_tower_ammo();
            }
        }
        if !picking && pressed(&settings, Action::Fullscreen) {
            settings.fullscreen = !settings.fullscreen;
            set_fullscreen(settings.fullscreen);
            if store {
                let _ = settings.store();
            }
        }

        // The framebuffer covers the window at `scale` screen pixels per pixel:
        // the nearest step's, or in a game the view's - finer zoomed out (down
        // to one, or as few as keep the frame within FRAME_MAX across).
        let dpi = screen_dpi_scale();
        let finest = ((screen_width().max(screen_height()) * dpi / FRAME_MAX as f32).ceil() as u32).max(1).max(coarse);
        let scale = match &mut screen {
            Screen::Playing { session, .. } => {
                // (A film's view is its script's.)
                if film.is_none() {
                    session.set_view(pixel, finest);
                }
                session.scale
            }
            // (The title no finer than shows more than its town: TITLE_FRAME.)
            Screen::Title { .. } => {
                let (w, h) = (screen_width() * dpi / TITLE_FRAME.0, screen_height() * dpi / TITLE_FRAME.1);
                pixel.max(w.max(h).ceil() as u32)
            }
            _ => pixel,
        } as f32;
        let fw = ((screen_width() * dpi / scale).ceil() as usize).clamp(160, FRAME_MAX);
        let fh = ((screen_height() * dpi / scale).ceil() as usize).clamp(90, FRAME_MAX);
        if frame.w != fw || frame.h != fh {
            frame.resize(fw, fh);
        }
        // The UI's layer: always UI_SCALE screen pixels to a pixel.
        let uw = ((screen_width() * dpi / UI_SCALE as f32).ceil() as usize).clamp(160, 2048);
        let uh = ((screen_height() * dpi / UI_SCALE as f32).ceil() as usize).clamp(90, 2048);
        if ui.w != uw || ui.h != uh {
            ui.resize(uw, uh);
        }

        // (Only a game's world is a tracked frame: `Renderer::render`.)
        if !matches!(screen, Screen::Playing { .. }) {
            frame.untrack();
        }
        let input = read_input(scale, &settings, &mut wheel_burst);
        // `Some(Some(s))`: on to another screen; `Some(None)`: the game menu closes.
        let mut next: Option<Option<Screen>> = None;
        let mut open_menu = false;
        let mut open_over: Option<Page> = None;
        // (Out of a game - the world being made - the town and its work fall
        // quiet; the title has its scene's, below.)
        if !matches!(screen, Screen::Title { .. }) {
            scene = None;
            if !matches!(screen, Screen::Playing { .. }) {
                audio.hush();
            }
        }
        // The menus' mouse: a button acts when let go, on its own page only.
        let menu_page = match &screen {
            Screen::Title { page, .. } => 1 + page.number(),
            Screen::Playing { menu: Some(page), .. } => 100 + page.number(),
            _ => 0,
        };
        let menu_input = clicks.take(&input, menu_page);
        let keys = menu_keys();
        if menu_page != focus_page {
            (title_focus, setup_focus, focus_page) = (CONTINUE, SETUP_START, menu_page);
        }
        let moved = (input.mx, input.my) != last_mouse;
        last_mouse = (input.mx, input.my);
        match &mut screen {
            Screen::Title { saves, note, page, best } => {
                let input = menu_input;
                // The scene behind the menu (the owner, 2026-11-24): a little
                // town at dusk, rain and thunder half the time; heard as a
                // town is, with the tavern's tunes.
                let s = scene.get_or_insert_with(|| Scene::new(fresh_seed() % 2 == 0));
                let dt = get_frame_time().min(0.1);
                s.step(dt);
                // Painted as a game is (the owner,
                // 2026-12-10: "rebuild the homescreen with the new graphic").
                s.renderer.painted = crate::painted::ready();
                s.renderer.gpu_fog = !cpu_fog;
                s.renderer.kept = crate::painted::ground_kept();
                s.draw(&mut frame, dt);
                audio.hear(&mut s.game.sounds, &s.cam, frame.w, frame.h, 1.0);
                audio.life(&s.game, &s.renderer.beats, &s.cam, frame.w, frame.h, 1.0, dt, Some("tavern"));
                ui.clear();
                let load = |slot: Slot| loading(move || save::read(slot));
                if let Page::Main = page {
                    let menu = title_menu(saves, note, best.as_deref());
                    let over = menu.hit(&ui, input.mx, input.my);
                    if let Some(k) = over.filter(|_| moved) {
                        title_focus = k;
                    }
                    title_focus = step_focus(&menu.live(), title_focus, keys.way);
                    menu.draw(&mut ui, Some(title_focus));
                    let pressed = input.left_released.then_some(over).flatten().or(keys.press.then_some(title_focus));
                    match pressed {
                        Some(CONTINUE) => next = newest(saves).map(|slot| Some(load(slot))),
                        Some(NEW_GAME) => *page = Page::NewGame,
                        Some(LOAD) => *page = Page::Load(saves.clone()),
                        Some(SETTINGS) => *page = Page::Settings,
                        Some(KEYS) => *page = Page::Keys(0, None, None),
                        Some(QUIT) => return,
                        _ => {}
                    }
                } else if let Page::NewGame = page {
                    let mut setup_page = SetupPage { pick: picks, number: std::mem::take(&mut number) };
                    setup_page.type_number(&input.typed);
                    let over = setup_page.hit(&ui, input.mx, input.my);
                    if let Some(hit) = over.filter(|_| moved) {
                        setup_focus = SetupPage::focus_of(hit);
                    }
                    let keyed = setup_page.keyed(&mut setup_focus, keys);
                    picks = setup_page.pick;
                    setup_page.draw(&mut ui, over, Some(setup_focus));
                    match (input.keys.contains(&Key::Cancel), input.left_released.then_some(over).flatten().or(keyed)) {
                        (true, _) | (_, Some(SetupHit::Back)) => *page = Page::Main,
                        (_, Some(SetupHit::Pick(row, k))) => picks[row] = k,
                        (_, Some(SetupHit::Start)) => next = Some(Some(new_game(setup_page.setup(if fixed { setup.seed } else { fresh_seed() })))),
                        _ => {}
                    }
                    number = setup_page.number;
                } else {
                    match shared_page(page, &mut ui, &input, &mut settings, &mut audio, store) {
                        Ask::Back => *page = Page::Main,
                        Ask::Load(slot) => next = Some(Some(load(slot))),
                        Ask::Nothing => {}
                    }
                }
            }
            Screen::Loading(rx) => {
                draw_backdrop(&mut frame);
                ui.clear();
                let (done, what) = ashenfort::world::PROGRESS.lock().map_or((0.0, ""), |p| *p);
                draw_loading(&mut ui, done, what);
                match rx.try_recv() {
                    Ok(Ok(mut session)) => {
                        if selftest.is_some() {
                            let (x, y) = session.game.world.start();
                            build_village(&mut session.game, x, y);
                            session.speed = SPEEDS.len() - 1;
                        }
                        session.keys = settings.game_keys();
                        session.map_side = settings.minimap;
                        // On a PC the view opens at 1x: a screen pixel to a world
                        // pixel (`config::NEAREST`). (In a browser at its nearest
                        // step, as ever: its frame is no finer, so 1x there would
                        // be the world drawn coarser.)
                        if !IN_BROWSER {
                            (session.scale, session.cam.zoom) = (1, 1);
                        }
                        // The war map on from the start (the owner, 2026-11-26): T,
                        // or its button under the gear, turns it off.
                        session.renderer.war_map = true;
                        // (A town loaded already fallen: its fall was recorded then.)
                        session.over_seen = session.game.over.is_some();
                        let saved_day = session.game.clock.day();
                        next = Some(Some(Screen::Playing { session: Box::new(session), saved_day, menu: None, note: String::new(), was_paused: false }));
                    }
                    Ok(Err(why)) => next = Some(Some(title(&why))),
                    // Making the world failed: back to the title rather than waiting forever.
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => next = Some(Some(title("THE WORLD COULD NOT BE MADE"))),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                }
            }
            Screen::Playing { session, saved_day, menu: None, note, was_paused } => {
                // (In the window a tick never waits for the background work.)
                // (Filmed, it is stepped by the film's script, the same every run.)
                session.game.never_wait = film.is_none();
                session.game.lod = film.is_none();
                // (A press on the debug tools is theirs, and the keys while a figure is typed there.)
                let now = get_time();
                let input = tools.take(&input, &mut session.game, ui.w as i32, ui.h as i32, now);
                session.painted = crate::painted::ready();
                session.renderer.gpu_fog = !cpu_fog;
                session.renderer.kept = crate::painted::ground_kept();
                if ashenfort::probe::on() && !measure.step(session, (frame.w, frame.h)) {
                    return;
                }
                let span = ashenfort::probe::span("session.frame (ticks, world, interface)");
                // (For pictures every frame is a sixtieth of a second: the same each run.)
                let dt = if measure.shots.is_some() { 1.0 / 60.0 } else { get_frame_time().min(0.1) };
                // (A film's frame: its own time, and no hand on the game.)
                #[cfg(not(target_arch = "wasm32"))]
                let (dt, input) = match &take {
                    Some(t) => (t.dt, Input { mx: -1000, my: -1000, ..Default::default() }),
                    None => (dt, input),
                };
                session.frame(&input, dt, &mut frame, &mut ui);
                drop(span);
                ashenfort::probe::add("  ticks", session.ticked_ms as f64);
                ashenfort::probe::add("  world", session.drawn_ms as f64);
                // The minimap's corner let go at a new size: kept.
                if session.map_drag.is_none() && session.map_side != settings.minimap {
                    settings.minimap = session.map_side;
                    if store {
                        let _ = settings.store();
                    }
                }
                // In a browser, too slow for the finest pixels: they double
                // (DRAW_SLOW_MS) - judged only while the view is at the
                // finest, so zooming in and out does not undo it. (On a PC
                // a world pixel at 1x is one screen pixel, always.)
                if IN_BROWSER && session.scale == finest {
                    slow = slow * 0.95 + session.drawn_ms * 0.05;
                    if slow > DRAW_SLOW_MS && coarse < session.pixel {
                        (coarse, slow) = (coarse * 2, slow / 4.0);
                    } else if slow < DRAW_SLOW_MS / 5.0 && coarse > 1 {
                        (coarse, slow) = (coarse / 2, slow * 4.0);
                    }
                }
                // How far out the view is, to the ear: world pixels to a screen
                // pixel - 1x, the view a game opens at, and nearer heard as
                // close (since 2026-12-06; the nearest step, 4x, was before).
                let view = session.cam.zoom as f32 / session.scale as f32;
                audio.hear(&mut session.game.sounds, &session.cam, frame.w, frame.h, view);
                audio.life(&session.game, &session.renderer.beats, &session.cam, frame.w, frame.h, view, get_frame_time().min(0.1), None);
                // The sound list: what was started, what goes on, and what it asks to hear.
                for p in audio.notes.drain(..) {
                    tools.sounds.heard(p, now);
                }
                tools.sounds.playing = audio.playing();
                for name in tools.sounds.asks.drain(..) {
                    audio.audition(name);
                }
                // STATS' figures (F8): the zoom as screen pixels to a world pixel.
                frame_ms = frame_ms * 0.9 + get_frame_time() * 1000.0 * 0.1;
                tools.figures = Figures {
                    zoom: scale * if session.magnified { 2.0 } else { 1.0 } / session.cam.zoom as f32,
                    frame: (frame.w, frame.h),
                    screen: ((screen_width() * dpi) as u32, (screen_height() * dpi) as u32),
                    dpi,
                    frame_ms,
                    ticked_ms: session.ticked_ms,
                    drawn_ms: session.drawn_ms,
                    painting_ms,
                    speed: (!session.paused).then(|| SPEEDS[session.speed]),
                    at: (session.cam.x, session.cam.y),
                };
                tools.draw(&mut ui, &session.game, input.mx, input.my, now);
                frames += 1;
                // The town has fallen: its score into the table, and the game
                // over page, the game paused behind it.
                if session.game.over.is_some() && !session.over_seen {
                    session.over_seen = true;
                    // (Not a town the debug tools were used in: `sim::debug`.)
                    let (table, rank) = if store && !session.game.debug.used {
                        save::record(session.game.score())
                    } else {
                        let mut table = save::scores();
                        let rank = ashenfort::sim::score::rank(&mut table, session.game.score());
                        (table, rank)
                    };
                    (*was_paused, session.paused) = (false, true);
                    open_over = Some(Page::Over(table, rank));
                } else if session.game_menu {
                    // Esc found nothing to close: the game menu, the game paused behind it.
                    session.game_menu = false;
                    *was_paused = session.paused;
                    session.paused = true;
                    note.clear();
                    open_menu = true;
                } else {
                    // The autosave, as each new day begins.
                    let day = session.game.clock.day();
                    if day != *saved_day {
                        *saved_day = day;
                        if store && settings.autosave {
                            save::write_behind(Slot::Autosave, session);
                        }
                    }
                }
            }
            Screen::Playing { session, menu: Some(page), note, was_paused, .. } => {
                let input = menu_input;
                // The game drawn, still, under the menu (no input reaches it).
                let still = Input { mx: -1000, my: -1000, world_mouse: Some((-1000, -1000)), ..Default::default() };
                session.painted = crate::painted::ready();
                session.renderer.gpu_fog = !cpu_fog;
                session.renderer.kept = crate::painted::ground_kept();
                session.frame(&still, 0.0, &mut frame, &mut ui);
                session.game.sounds.clear();
                dim(&mut ui);
                let close = |session: &mut Session, was_paused: bool| session.paused = was_paused;
                if let Page::Over(table, rank) = page {
                    let score = session.game.score();
                    let board = Board { score: &score, table, rank: *rank, hall: session.game.hall_fell };
                    let over = board.hit(&ui, input.mx, input.my);
                    board.draw(&mut ui, over);
                    let pressed = input.left_released.then_some(over).flatten();
                    if input.keys.contains(&Key::Cancel) || pressed == Some(OVER_WATCH) {
                        close(session, false);
                        next = Some(None);
                    }
                    match pressed {
                        Some(OVER_NEW) => next = Some(Some(Screen::Title { saves: saves(), note: String::new(), page: Page::NewGame, best: best() })),
                        Some(OVER_TITLE) => next = Some(Some(title(""))),
                        _ => {}
                    }
                } else if let Page::Main = page {
                    let w = &session.game.world;
                    let menu = game_menu(note, &map_line(w.layout, w.size, w.map_seed));
                    let over = menu.hit(&ui, input.mx, input.my);
                    menu.draw(&mut ui, over);
                    if input.keys.contains(&Key::Cancel) {
                        close(session, *was_paused);
                        next = Some(None);
                    }
                    match input.left_released.then_some(over).flatten() {
                        Some(RESUME) => {
                            close(session, *was_paused);
                            next = Some(None);
                        }
                        Some(SAVE) => match save::write(Slot::Save, session) {
                            Ok(()) => {
                                *note = format!("SAVED: {}", save::peek(Slot::Save).map_or(String::new(), |h| h.label));
                                *page = Page::Saved(true);
                            }
                            Err(_) => {
                                *note = "COULD NOT SAVE".to_string();
                                *page = Page::Saved(false);
                            }
                        },
                        Some(LOAD) => *page = Page::Load(saves()),
                        Some(SETTINGS) => *page = Page::Settings,
                        Some(KEYS) => *page = Page::Keys(0, None, None),
                        Some(TO_TITLE) => *page = Page::Confirm(TO_TITLE),
                        Some(QUIT_GAME) => *page = Page::Confirm(QUIT_GAME),
                        _ => {}
                    }
                } else if let Page::Saved(ok) = *page {
                    // What saving did, said till OK (or Enter, or Esc).
                    let notice = Notice {
                        title: if ok { "GAME SAVED" } else { "COULD NOT SAVE" },
                        line: if ok { note.as_str() } else { "THE GAME WAS NOT SAVED - TRY AGAIN" },
                    };
                    let over = notice.hit(&ui, input.mx, input.my);
                    notice.draw(&mut ui, over);
                    if input.keys.contains(&Key::Cancel) || input.keys.contains(&Key::Confirm) || (input.left_released && over) {
                        *page = Page::Main;
                    }
                } else if let Page::Confirm(what) = *page {
                    // Leaving the game: asked first, unsaved play being lost.
                    let ask = Confirm {
                        title: "CONFIRMATION",
                        question: if what == QUIT_GAME { "QUIT THE GAME?" } else { "QUIT TO THE TITLE?" },
                        line: "WHAT IS NOT SAVED IS LOST",
                    };
                    let over = ask.hit(&ui, input.mx, input.my);
                    ask.draw(&mut ui, over);
                    match (input.keys.contains(&Key::Cancel), input.left_released.then_some(over).flatten()) {
                        (true, _) | (_, Some(NO)) => *page = Page::Main,
                        (_, Some(YES)) if what == QUIT_GAME => return,
                        (_, Some(YES)) => next = Some(Some(title(""))),
                        _ => {}
                    }
                } else {
                    let ask = shared_page(page, &mut ui, &input, &mut settings, &mut audio, store);
                    session.keys = settings.game_keys();
                    match ask {
                        Ask::Back => *page = Page::Main,
                        Ask::Load(slot) => next = Some(Some(loading(move || save::read(slot)))),
                        Ask::Nothing => {}
                    }
                }
            }
        }
        match next {
            Some(Some(s)) => screen = s,
            Some(None) | None => {
                if let Screen::Playing { menu, .. } = &mut screen {
                    if let Some(page) = open_over.take() {
                        *menu = Some(page);
                    } else if open_menu {
                        *menu = Some(Page::Main);
                    } else if next.is_some() {
                        *menu = None;
                    }
                }
            }
        }

        // (Whole, or only what changed of it: a tracked frame, `Sparse`.)
        let span = ashenfort::probe::span("frame upload");
        let tex = texture.update(&mut frame);
        drop(span);
        clear_background(BLACK);
        // The sight squares over the view, for the fog of war: the painting's,
        // and the frame's when the graphics card draws it (`--cpu-fog` not).
        // The world drawn under it: a game's, or the title's town (its game,
        // view, renderer, and whether the nearest view is magnified).
        let world = match &screen {
            Screen::Playing { session, .. } => Some((&session.game, &session.cam, &session.renderer, session.magnified)),
            Screen::Title { .. } => scene.as_ref().map(|s| (&s.game, &s.cam, &s.renderer, false)),
            _ => None,
        };
        let m = |magnified: bool| if magnified { 2 } else { 1 };
        let fog = match world {
            Some((game, cam, renderer, magnified)) if renderer.painted || renderer.gpu_fog => {
                let fog = fog_shade.get_or_insert_with(crate::fog_shade::FogShade::new);
                let (vw, vh) = (frame.w / m(magnified), frame.h / m(magnified));
                let z = cam.zoom as f32;
                fog.look_out(game, cam.origin(vw, vh), (vw as f32 * z, vh as f32 * z));
                Some(&*fog)
            }
            _ => None,
        };
        // The painted world under the frame, where it left holes for it.
        painting_ms = None;
        if let (Some((game, cam, renderer, magnified)), Some(fog)) = (world, fog)
            && renderer.painted
        {
            let started = ashenfort::clock::seconds();
            let painter = painter.get_or_insert_with(crate::painted::Painted::new);
            painter.draw(game, cam, &frame, renderer, scale / dpi, m(magnified), fog);
            painter.over();
            ashenfort::probe::add("painted (all)", (ashenfort::clock::seconds() - started) * 1000.0);
            painting_ms = Some(((ashenfort::clock::seconds() - started) * 1000.0) as f32);
        }
        let dest = vec2(fw as f32 * scale / dpi, fh as f32 * scale / dpi);
        match fog {
            Some(fog) if world.is_some_and(|(_, _, renderer, _)| renderer.gpu_fog) => fog.draw(tex, dest),
            _ => draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(dest), ..Default::default() }),
        }
        gl_use_default_material();
        // Painted, what is drawn smooth at the screen's own pixels
        // (`render::Smooth`): a site's cord and stakes, a footprint in hand or
        // marked - under the people, as the frame's were.
        if let Screen::Playing { session, .. } = &screen
            && session.renderer.painted
        {
            let s = scale / dpi * if session.magnified { 2.0 } else { 1.0 };
            let colour = |c: [u8; 3], a: u32| Color::from_rgba(c[0], c[1], c[2], a.min(255) as u8);
            for smooth in [&session.renderer.smooth, &*session.smooth.borrow()] {
                for &(t, c, a) in &smooth.fills {
                    draw_triangle(vec2(t[0] * s, t[1] * s), vec2(t[2] * s, t[3] * s), vec2(t[4] * s, t[5] * s), colour(c, a));
                }
                for &(l, c, a, wide) in &smooth.edges {
                    draw_line(l[0] * s, l[1] * s, l[2] * s, l[3] * s, (wide * s).max(1.5 / dpi), colour(c, a));
                }
            }
        }
        // The people, painted, over the frame where it left them out.
        if let Some((_, cam, renderer, magnified)) = world
            && let Some(painter) = painter.as_ref().filter(|_| renderer.painted)
        {
            let _span = ashenfort::probe::span("painted people");
            painter.people(cam, &frame, renderer, scale / dpi, m(magnified));
        }
        // The lines from what was clicked on to its people (or a villager's
        // home and work): one screen pixel thin, under the interface.
        if let Screen::Playing { session, .. } = &screen {
            let px = |f: f32| (((f + 0.5) * scale).floor() + 0.5) / dpi;
            for &[x0, y0, x1, y1] in &session.links {
                draw_line(px(x0), px(y0), px(x1), px(y1), 1.0 / dpi, WHITE);
            }
        }
        // (Only what changed of it handed to the card: most frames, a figure or two.)
        let span = ashenfort::probe::span("interface upload");
        let tex = ui_texture.update(&mut ui);
        drop(span);
        let dest = vec2(uw as f32 * UI_SCALE as f32 / dpi, uh as f32 * UI_SCALE as f32 / dpi);
        // (A film has no interface over it, but where it asks for it.)
        #[cfg(not(target_arch = "wasm32"))]
        let bare = take.as_ref().is_some_and(|t| !t.ui);
        #[cfg(target_arch = "wasm32")]
        let bare = false;
        if !bare {
            draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(dest), ..Default::default() });
        }
        // A film's frame drawn: the picture read back (its rows from the top)
        // and the session handed back to the script.
        #[cfg(not(target_arch = "wasm32"))]
        if let (Some(booth), Some(mut asked), Screen::Playing { session, .. }) = (&film, take.take(), &mut screen) {
            let mut px = Vec::new();
            if asked.keep {
                let shot = get_screen_data();
                let (w, h) = (shot.width as usize, shot.height as usize);
                assert_eq!((w, h), (ashenfort::film::W, ashenfort::film::H), "a film wants a window of 1920 x 1080 (xvfb-run -a -s \"-screen 0 1920x1080x24\")");
                px = shot.bytes.chunks_exact(w * 4).rev().flatten().copied().collect();
            }
            std::mem::swap(session, &mut asked.session);
            if booth.taken.send(ashenfort::film::Taken { session: asked.session, px }).is_err() {
                return;
            }
        }

        if let Some(path) = &selftest
            && frames == 240
            && let Screen::Playing { session, .. } = &screen
        {
            get_screen_data().export_png(path);
            println!("selftest: {} frames, {} villagers, wrote {path}", frames, session.game.npcs.len());
            return;
        }
        // A ready-made town: every five seconds, what its frames took.
        if town.is_some()
            && let Screen::Playing { session, .. } = &screen
        {
            let now = ashenfort::clock::seconds();
            // (From the town's first frame, not from the making of it.)
            if measured.0 == 0 {
                measured.2 = now;
            }
            measured.0 += 1;
            measured.1 = [measured.1[0] + (now - started) * 1000.0, measured.1[1] + session.ticked_ms as f64, measured.1[2] + session.drawn_ms as f64];
            if now - measured.2 >= 5.0 {
                let n = measured.0 as f64;
                let line = format!(
                    "frames: {:.0} a second; a frame's work {:.1} ms (ticks {:.1}, drawing {:.1}); {} x {} px; {} people; day {}",
                    n / (now - measured.2), measured.1[0] / n, measured.1[1] / n, measured.1[2] / n, frame.w, frame.h, session.game.npcs.len(), session.game.clock.day()
                );
                println!("{line}");
                macroquad::logging::info!("{}", line);
                measured = (0, [0.0; 3], now);
            }
        }
        if let Some(path) = measure.shoot.take() {
            get_screen_data().export_png(&path);
        }
        let span = ashenfort::probe::span("next_frame (the card's work, the swap)");
        next_frame().await;
        drop(span);
        // In a browser, a session waiting to be made is made now, the
        // loading screen on the page.
        #[cfg(target_arch = "wasm32")]
        make_waiting();
        // Vsync is only a hint, so cap the frame rate ourselves as well.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let rest = FRAME_TIME - (ashenfort::clock::seconds() - started);
            if rest > 0.0 && (!ashenfort::probe::on() || as_played()) {
                std::thread::sleep(std::time::Duration::from_secs_f64(rest));
            }
        }
    }
}
