//! The menus outside the game's own panels: the title menu, the loading
//! screen, the game menu Esc opens, the settings and the key list. A menu is
//! a panel of plank buttons under a title, drawn into the UI layer; `hit`
//! says which button is under the mouse. What the buttons do is the
//! window's business (`app.rs`).

use crate::render::font::{text, text_width, CHAR_H, LINE};
use crate::render::{art, Frame};
use crate::config::{IN_BROWSER, MAP_SIZES, WAVE_LATER};
use crate::save::{Header, Slot};
use crate::settings::{shown, Settings, SLOTS};
use crate::ui::scroll::{self, Bar};
use crate::sim::score::Score;
use crate::sim::Setup;
use crate::world::LAYOUTS;

/// The mouse as the menus take it (the owner, 2026-11-29: "button should not
/// trigger until mouse up" - a press on SETTINGS went on, the button still
/// held, into the volume slider that lay under it on the next page). A
/// menu's button acts when the mouse button is let go on it, and a page
/// knows only of a button that went down while it was showing: one held
/// from the page before neither clicks nor drags anything.
#[derive(Default)]
pub struct Clicks {
    /// The page the mouse button went down on, while it is held.
    armed: bool,
    page: u32,
}

impl Clicks {
    /// This frame's input for the menu page `page` (any number of its own;
    /// 0 for no menu): `left_released` and `left_down` only of a press
    /// begun on it.
    pub fn take(&mut self, input: &crate::ui::Input, page: u32) -> crate::ui::Input {
        if page != self.page {
            (self.page, self.armed) = (page, false);
        }
        self.armed |= input.left_pressed;
        let out = crate::ui::Input { left_down: input.left_down && self.armed, left_released: input.left_released && self.armed, ..input.clone() };
        self.armed &= input.left_down;
        out
    }
}

/// The menus' keys this frame (PlayDrop's testers, 2026-12-10: the web
/// demo's title could not be used without a mouse): `way` +1 to the next
/// button (Tab, Down), -1 to the one before (Shift+Tab, Up); `side` -1 or
/// +1 along a row (Left, Right); `press` the focused button (Enter, Space).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MenuKeys {
    pub way: i32,
    pub side: i32,
    pub press: bool,
}

/// From `at`, the next button of `live` that can be pressed `way` along
/// (+1 on, -1 back, 0 stay), round from the end to the start; the first
/// that can be pressed if `at` cannot be (or `at`, if none can).
pub fn step_focus(live: &[bool], at: usize, way: i32) -> usize {
    let n = live.len();
    if !live.get(at).copied().unwrap_or(false) {
        return live.iter().position(|&l| l).unwrap_or(at);
    }
    let step = if way < 0 { n - 1 } else { 1 };
    match way {
        0 => at,
        _ => (1..n).map(|k| (at + k * step) % n).find(|&k| live[k]).unwrap_or(at),
    }
}

const PAD: i32 = 14;
const PLANK_H: i32 = 15;
const GAP: i32 = 3;
const WIDE: i32 = 150;
/// Labels on the planks, and on planks that cannot be pressed now (grey stone).
const INK: [u8; 3] = art::pal::TEXT;
const DIM: [u8; 3] = [0xA8, 0xA4, 0x9C];
/// A panel's title, in gold; writing on it, and the dimmer line under the title.
const TITLE: [u8; 3] = art::pal::ACCENT;
const WRITING: [u8; 3] = art::pal::TEXT;
const WRITING_DIM: [u8; 3] = art::pal::TEXT_DIM;

/// A menu: its title, a line under it, and its buttons, each a label and
/// whether it can be pressed now; and dim lines under some of its buttons
/// (by place).
pub struct Menu {
    pub title: String,
    pub note: String,
    pub items: Vec<(String, bool)>,
    pub under: Vec<(usize, String)>,
}

impl Menu {
    /// Where its panel stands in a frame `w` x `h`, and each button's place.
    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), Vec<(i32, i32, i32, i32)>) {
        let bw = self.items.iter().map(|(l, _)| text_width(l) + 36).fold(WIDE, i32::max);
        let widest = self.under.iter().map(|(_, l)| text_width(l) + 12).fold(text_width(&self.note) + 12, i32::max);
        let pw = bw.max(widest).max(text_width(&self.title)) + 2 * PAD;
        // (A line under a button pushes those below it down by a line.)
        let below = |k: usize| self.under.iter().filter(|(b, _)| *b < k).count() as i32 * LINE;
        let n = self.items.len();
        let ph = PAD * 2 + LINE * 2 + GAP + n as i32 * (PLANK_H + GAP) + below(n);
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        let first = py + PAD + LINE * 2 + GAP;
        let buttons = (0..n).map(|k| ((w - bw) / 2, first + k as i32 * (PLANK_H + GAP) + below(k), bw, PLANK_H)).collect();
        ((px, py, pw, ph), buttons)
    }

    /// Which of its buttons can be pressed now, by place (`step_focus`).
    pub fn live(&self) -> Vec<bool> {
        self.items.iter().map(|&(_, live)| live).collect()
    }

    /// The button at `(mx, my)` that can be pressed, if any.
    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> Option<usize> {
        let (_, buttons) = self.layout(frame.w as i32, frame.h as i32);
        buttons.iter().position(|&(x, y, w, h)| mx >= x && my >= y && mx < x + w && my < y + h).filter(|&k| self.items[k].1)
    }

    /// Drawn in the middle of `frame`, the button under the mouse lit.
    pub fn draw(&self, frame: &mut Frame, over: Option<usize>) {
        let ((px, py, pw, ph), buttons) = self.layout(frame.w as i32, frame.h as i32);
        art::panel_box(frame, px, py, pw, ph);
        text(frame, px + (pw - text_width(&self.title)) / 2, py + PAD, &self.title, TITLE);
        text(frame, px + (pw - text_width(&self.note)) / 2, py + PAD + LINE, &self.note, WRITING_DIM);
        for (k, &(x, y, w, h)) in buttons.iter().enumerate() {
            let (label, live) = &self.items[k];
            let tone = if !*live { art::Tone::Disabled } else if over == Some(k) { art::Tone::Lit } else { art::Tone::Plain };
            art::button_box(frame, x, y, w, h, tone);
            text(frame, x + (w - text_width(label)) / 2, y + (h - CHAR_H) / 2, label, if *live { INK } else { DIM });
        }
        for (k, line) in &self.under {
            let Some(&(_, y, _, h)) = buttons.get(*k) else { continue };
            text(frame, px + (pw - text_width(line)) / 2, y + h + GAP / 2, line, WRITING_DIM);
        }
    }
}

/// The title menu's buttons, by place.
pub const CONTINUE: usize = 0;
pub const NEW_GAME: usize = 1;
pub const LOAD: usize = 2;
pub const SETTINGS: usize = 3;
pub const KEYS: usize = 4;
pub const QUIT: usize = 5;

/// The title menu: CONTINUE and LOAD live when there is a save to load;
/// `note` under the title (why a load failed), or the game's line. Under
/// CONTINUE the day and people of the save it loads, and at the foot the
/// longest a town has held on this machine, `best` (the owner, 2026-11-27).
pub fn title_menu(saves: &Saves, note: &str, best: Option<&str>) -> Menu {
    // (A game left off: the peaceful town alone is none - `newest`.)
    let any = newest(saves).is_some();
    let items = [("CONTINUE", any), ("NEW GAME", true), ("LOAD", saves.iter().any(Option::is_some)), ("SETTINGS", true), ("KEY BINDINGS", true), ("QUIT", !IN_BROWSER)];
    let note = if note.is_empty() { "THE END OF THE WORLD, AND A TOWN" } else { note };
    let mut under = Vec::new();
    if let Some(h) = newest(saves).and_then(|slot| saves[slot as usize].as_ref()) {
        under.push((CONTINUE, h.label.clone()));
    }
    if let Some(best) = best {
        under.push((QUIT, format!("LONGEST HELD: {best}")));
    }
    Menu { title: "ASHENFORT".to_string(), note: note.to_string(), items: items.iter().map(|&(l, live)| (l.to_string(), live)).collect(), under }
}

/// The new game page (the owner, 2026-11-23): how the map is laid out, how
/// big it is and when the first wave comes - a row of three planks for each
/// (how hard the dead press was the third till 2026-11-25, when it was
/// taken out: one scaling for every game, `Game::raid_size`; the first
/// wave's day the third since 2026-11-28, `config::WAVE_LATER`), the one
/// picked rimmed in gold - a few lines on what is picked, and START and
/// BACK under them. Under the planks, the map's number (2026-12-05,
/// `genre-comparison.md` item 7): typed, the same number, map and size make
/// the same map, as the score table shows them; left empty, a new map.
pub struct SetupPage {
    /// The plank picked in each row: the map (`world::LAYOUTS`), the size
    /// (`config::MAP_SIZES`), the first wave (`config::WAVE_LATER`).
    pub pick: [usize; 3],
    /// The map's number as typed (digits only, `NUMBER_DIGITS` at most):
    /// empty for a new map.
    pub number: String,
}

/// The most digits the map's number takes.
pub const NUMBER_DIGITS: usize = 9;

/// What the new game page opens with: a valley, the normal size, the
/// first wave in mid-autumn.
pub const SETUP_FIRST: [usize; 3] = [0, if IN_BROWSER { 0 } else { 1 }, 0];
/// The sizes a new game may pick, from the smallest: all three - in a
/// browser the small map only (one thread makes it, in a tab's memory).
const SIZES_OPEN: usize = if IN_BROWSER { 1 } else { 3 };

/// Whether the plank `k` of row `row` can be picked.
fn open(row: usize, k: usize) -> bool {
    row != 1 || k < SIZES_OPEN
}
const SETUP_ROWS: [(&str, [&str; 3]); 3] = [("MAP", ["VALLEY", "PASSES", "OPEN LAND"]), ("SIZE", ["SMALL", "NORMAL", "LARGE"]), ("FIRST WAVE", ["DEFAULT", "+6 DAYS", "+12 DAYS"])];
const SETUP_PLANK_W: i32 = 62;
/// The label of the map's number's row.
const NUMBER_LABEL: &str = "MAP NO.";
const SETUP_BUTTON_W: i32 = 70;

/// The new game page's keyboard focus (`SetupPage::keyed`): 0 to 2 a row
/// of planks (the map, the size, the first wave), then START and BACK. It
/// opens on START: Enter starts a game with what is picked.
pub const SETUP_START: usize = 3;
pub const SETUP_BACK: usize = 4;

/// What is under the mouse on the new game page: a row's plank, START or BACK.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SetupHit {
    Pick(usize, usize),
    Start,
    Back,
}

impl SetupPage {
    /// The game it sets up: on the map of the number typed, or with none
    /// typed, the map `seed` makes.
    pub fn setup(&self, seed: u64) -> Setup {
        let seed = self.number.parse().unwrap_or(seed);
        Setup { layout: LAYOUTS[self.pick[0]], size: MAP_SIZES[self.pick[1]], seed, wave_later: WAVE_LATER[self.pick[2]] }
    }

    /// The keys typed this frame (`Input::typed`): a digit is added to
    /// the number, Backspace ('\u{8}') takes the last one off.
    pub fn type_number(&mut self, typed: &[char]) {
        for &c in typed {
            if c == '\u{8}' {
                self.number.pop();
            } else if c.is_ascii_digit() && self.number.len() < NUMBER_DIGITS {
                self.number.push(c);
            }
        }
    }

    /// What is picked, in a few lines: the map (two), the size, and when
    /// the first wave comes.
    fn lines(&self) -> [String; 4] {
        let map = [
            ["MOUNTAINS NORTH AND SOUTH, A ROAD FROM THE WEST", "THE DEAD COME FROM THE EAST ONLY"],
            ["MOUNTAINS ALL ROUND, THREE OR FOUR WAYS IN", "THE DEAD COME BY ONE WAY FIRST, THEN BY ALL"],
            ["MOUNTAINS HERE AND THERE, ROADS FROM EVERY SIDE", "THE DEAD COME FROM THE EAST FIRST, THEN ANY SIDE"],
        ][self.pick[0]];
        let side = MAP_SIZES[self.pick[1]];
        let size = ["ABOUT HALF THE NORMAL MAP", "ROOM FOR A GREAT TOWN", "FOUR TIMES THE NORMAL MAP"][self.pick[1]];
        let size = if IN_BROWSER { "THE BROWSER DEMO'S ONLY MAP" } else { size };
        let dead = ["THE FIRST WAVE COMES IN MID-AUTUMN, YEAR 1", "THE DEAD COME 6 DAYS LATER: THE FIRST WAVE IN WINTER", "THE DEAD COME 12 DAYS LATER: THE FIRST WAVE IN YEAR 2"][self.pick[2]];
        [map[0].to_string(), map[1].to_string(), format!("{side} X {side} PIXELS: {size}"), dead.to_string()]
    }

    /// The panel, each row's three planks, and START and BACK.
    #[allow(clippy::type_complexity)]
    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), [[(i32, i32, i32, i32); 3]; 4], [(i32, i32, i32, i32); 2]) {
        let label_w = SETUP_ROWS.iter().map(|(n, _)| text_width(n)).chain([text_width(NUMBER_LABEL)]).max().unwrap_or(0) + 10;
        let rows_w = label_w + 3 * SETUP_PLANK_W + 2 * GAP;
        // (As wide as its longest line can be, whatever is picked, so the panel keeps its size.)
        let lines_w = (0..3).flat_map(|k| SetupPage { pick: [k; 3], number: String::new() }.lines()).map(|l| text_width(&l)).max().unwrap_or(0);
        let pw = rows_w.max(lines_w) + 2 * PAD;
        let ph = 2 * PAD + 2 * LINE + GAP + 4 * (PLANK_H + GAP) + GAP + 4 * LINE + 2 * GAP + PLANK_H;
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        let top = py + PAD + 2 * LINE + GAP;
        let x0 = px + (pw - rows_w) / 2 + label_w;
        // (The fourth row the number's field, as wide as the three planks: in [3][0].)
        let mut planks = [0, 1, 2, 3].map(|r| [0, 1, 2].map(|k| (x0 + k * (SETUP_PLANK_W + GAP), top + r * (PLANK_H + GAP), SETUP_PLANK_W, PLANK_H)));
        planks[3][0].2 = 3 * SETUP_PLANK_W + 2 * GAP;
        let by = py + ph - PAD - PLANK_H;
        let mid = px + pw / 2;
        ((px, py, pw, ph), planks, [(mid - GAP - SETUP_BUTTON_W, by, SETUP_BUTTON_W, PLANK_H), (mid + GAP, by, SETUP_BUTTON_W, PLANK_H)])
    }

    /// The middle of the plank or button `hit` names, where a click lands on it.
    pub fn spot(&self, frame: &Frame, hit: SetupHit) -> (i32, i32) {
        let (_, planks, buttons) = self.layout(frame.w as i32, frame.h as i32);
        let (x, y, w, h) = match hit {
            SetupHit::Pick(row, k) => planks[row][k],
            SetupHit::Start => buttons[0],
            SetupHit::Back => buttons[1],
        };
        (x + w / 2, y + h / 2)
    }

    /// This frame's menu keys on the page, the focus `focus`
    /// (`SETUP_START`...): Up, Down and Tab move it over the rows, START and
    /// BACK; Left and Right pick the plank beside in its row, or go between
    /// START and BACK; Enter or Space presses START or BACK.
    pub fn keyed(&mut self, focus: &mut usize, keys: MenuKeys) -> Option<SetupHit> {
        *focus = step_focus(&[true; 5], *focus, keys.way);
        match *focus {
            row @ 0..=2 if keys.side != 0 => {
                let k = self.pick[row] as i32 + keys.side;
                if (0..3).contains(&k) && open(row, k as usize) {
                    self.pick[row] = k as usize;
                }
                None
            }
            SETUP_START | SETUP_BACK if keys.side != 0 => {
                *focus = if keys.side > 0 { SETUP_BACK } else { SETUP_START };
                None
            }
            SETUP_START if keys.press => Some(SetupHit::Start),
            SETUP_BACK if keys.press => Some(SetupHit::Back),
            _ => None,
        }
    }

    /// The focus that the mouse over `hit` puts on (`keyed`).
    pub fn focus_of(hit: SetupHit) -> usize {
        match hit {
            SetupHit::Pick(row, _) => row,
            SetupHit::Start => SETUP_START,
            SetupHit::Back => SETUP_BACK,
        }
    }

    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> Option<SetupHit> {
        let (_, planks, buttons) = self.layout(frame.w as i32, frame.h as i32);
        let inside = |&(x, y, w, h): &(i32, i32, i32, i32)| mx >= x && my >= y && mx < x + w && my < y + h;
        if let Some(k) = buttons.iter().position(inside) {
            return Some(if k == 0 { SetupHit::Start } else { SetupHit::Back });
        }
        (0..3).find_map(|r| planks[r].iter().position(inside).filter(|&k| open(r, k)).map(|k| SetupHit::Pick(r, k)))
    }

    /// Drawn in the middle of `frame`: the plank or button under the mouse,
    /// `over`, lit, and the keyboard's focus (`keyed`) - a row's name in gold
    /// and a gold line round its planks, or START or BACK lit.
    pub fn draw(&self, frame: &mut Frame, over: Option<SetupHit>, focus: Option<usize>) {
        let ((px, py, pw, ph), planks, buttons) = self.layout(frame.w as i32, frame.h as i32);
        art::panel_box(frame, px, py, pw, ph);
        let title = "NEW GAME";
        text(frame, px + (pw - text_width(title)) / 2, py + PAD, title, TITLE);
        let note = "THE MAP, HOW BIG, AND WHEN THE DEAD COME";
        text(frame, px + (pw - text_width(note)) / 2, py + PAD + LINE, note, WRITING_DIM);
        let label_x = planks[0][0].0 - (SETUP_ROWS.iter().map(|(n, _)| text_width(n)).chain([text_width(NUMBER_LABEL)]).max().unwrap_or(0) + 10);
        // The map's number: what is typed, with a mark where the next digit goes.
        let (x, y, w, h) = planks[3][0];
        text(frame, label_x, y + (h - CHAR_H) / 2, NUMBER_LABEL, WRITING);
        art::button_box(frame, x, y, w, h, art::Tone::Plain);
        let (shown, ink) = if self.number.is_empty() { ("A NEW MAP, OR TYPE A NUMBER".to_string(), DIM) } else { (format!("{}_", self.number), INK) };
        text(frame, x + (w - text_width(&shown)) / 2, y + (h - CHAR_H) / 2, &shown, ink);
        for (r, (name, labels)) in SETUP_ROWS.iter().enumerate() {
            let focused = focus == Some(r);
            text(frame, label_x, planks[r][0].1 + (PLANK_H - CHAR_H) / 2, name, if focused { TITLE } else { WRITING });
            if focused {
                let ((x0, y0, _, _), (x2, _, w2, _)) = (planks[r][0], planks[r][2]);
                frame.outline(x0 - 2, y0 - 2, x2 + w2 - x0 + 4, PLANK_H + 4, TITLE);
            }
            for (k, &(x, y, w, h)) in planks[r].iter().enumerate() {
                if self.pick[r] == k {
                    art::chosen_box(frame, x, y, w, h);
                } else if !open(r, k) {
                    art::button_box(frame, x, y, w, h, art::Tone::Disabled);
                } else {
                    art::button_box(frame, x, y, w, h, if over == Some(SetupHit::Pick(r, k)) { art::Tone::Lit } else { art::Tone::Plain });
                }
                text(frame, x + (w - text_width(labels[k])) / 2, y + (h - CHAR_H) / 2, labels[k], if open(r, k) { INK } else { DIM });
            }
        }
        let lines_y = planks[3][0].1 + PLANK_H + 2 * GAP;
        for (k, line) in self.lines().iter().enumerate() {
            text(frame, px + (pw - text_width(line)) / 2, lines_y + k as i32 * LINE, line, WRITING_DIM);
        }
        for (k, &(x, y, w, h)) in buttons.iter().enumerate() {
            let lit = over == Some(if k == 0 { SetupHit::Start } else { SetupHit::Back }) || focus == Some(SETUP_START + k);
            art::button_box(frame, x, y, w, h, if lit { art::Tone::Lit } else { art::Tone::Plain });
            let label = if k == 0 { "START" } else { "BACK" };
            if k == 0 {
                // Green, with a check, as the library's YES.
                frame.rect_blend(x + 2, y + 2, w - 4, h - 4, [0x3C, 0x8A, 0x3C], if lit { 150 } else { 110 });
                let lx = x + (w - (10 + text_width(label))) / 2;
                art::glyph(frame, &art::CHECK, lx, y + (h - 6) / 2, art::pal::TEXT);
                text(frame, lx + 10, y + (h - CHAR_H) / 2, label, INK);
            } else {
                text(frame, x + (w - text_width(label)) / 2, y + (h - CHAR_H) / 2, label, INK);
            }
        }
    }
}

/// The saves the menus look at, each as its header or none: the player's,
/// the autosave, and the peaceful town (as `Slot`).
pub type Saves = [Option<Header>; 3];

/// The save that CONTINUE loads: the newer of the player's two this build
/// can load (never the peaceful town: it is not a game left off).
pub fn newest(saves: &Saves) -> Option<Slot> {
    let fits = |k: usize| saves[k].as_ref().filter(|h| h.fits()).map(|h| h.written);
    match (fits(0), fits(1)) {
        (Some(a), Some(b)) => Some(if b > a { Slot::Autosave } else { Slot::Save }),
        (Some(_), None) => Some(Slot::Save),
        (None, Some(_)) => Some(Slot::Autosave),
        (None, None) => None,
    }
}

/// The list LOAD opens: the save, the autosave (each with its day and
/// people, or why it cannot be loaded), the peaceful town while its file
/// lies in the save folder (`Slot::Peaceful`), and BACK.
pub fn load_menu(saves: &Saves) -> Menu {
    let row = |name: &str, h: &Option<Header>| match h {
        Some(h) if h.fits() => (format!("{name}: {}", h.label), true),
        Some(_) => (format!("{name}: TOO OLD TO LOAD"), false),
        None => (format!("{name}: NONE"), false),
    };
    let mut items = vec![row("SAVE", &saves[0])];
    // (In a browser the player's save alone, kept by the browser: `save.rs`.)
    if !IN_BROWSER {
        items.push(row("AUTOSAVE", &saves[1]));
    }
    if saves[2].is_some() {
        items.push(row("PEACEFUL TOWN", &saves[2]));
    }
    items.push(("BACK".to_string(), true));
    let note = if IN_BROWSER { "KEPT IN THIS BROWSER ONLY" } else { "THE AUTOSAVE IS MADE EACH MIDNIGHT" };
    Menu { title: "LOAD".to_string(), note: note.to_string(), items, under: Vec::new() }
}

/// The saves the load list's rows load, top to bottom; BACK is the row
/// after them.
pub fn load_slots(saves: &Saves) -> Vec<Slot> {
    let mut slots = vec![Slot::Save];
    if !IN_BROWSER {
        slots.push(Slot::Autosave);
    }
    if saves[2].is_some() {
        slots.push(Slot::Peaceful);
    }
    slots
}

/// The game menu's buttons, by place (LOAD, SETTINGS and KEYS as on the title menu).
pub const RESUME: usize = 0;
pub const SAVE: usize = 1;
pub const TO_TITLE: usize = 5;
pub const QUIT_GAME: usize = 6;

/// The menu Esc opens in the game, the game paused behind it; `note` under
/// its title (what saving did).
/// The map a game is on, as the new game page would make it again: its
/// kind, its size and its number (`SetupPage::number`).
pub fn map_line(layout: crate::world::Layout, size: usize, seed: u64) -> String {
    let size = MAP_SIZES.iter().position(|&s| s == size).map_or_else(|| format!("{size} PX"), |k| SETUP_ROWS[1].1[k].to_string());
    format!("{}, {size}, MAP NO. {seed}", layout.name().to_uppercase())
}

/// The game menu; under its last button the map the game is on
/// (`map_line`), so it can be played again or by a friend.
pub fn game_menu(note: &str, map: &str) -> Menu {
    // (A page cannot close itself: in a browser QUIT is greyed. SAVE there
    // is the one save the browser keeps: `save.rs`.)
    let items = [("RESUME", true), ("SAVE", true), ("LOAD", true), ("SETTINGS", true), ("KEY BINDINGS", true), ("QUIT TO THE TITLE", true), ("QUIT", !IN_BROWSER)];
    let note = if !note.is_empty() { note } else { "THE GAME IS PAUSED" };
    Menu { title: "ASHENFORT".to_string(), note: note.to_string(), items: items.iter().map(|&(l, live)| (l.to_string(), live)).collect(), under: vec![(items.len() - 1, map.to_string())] }
}

/// The game over page's buttons, by place.
pub const OVER_NEW: usize = 0;
pub const OVER_WATCH: usize = 1;
pub const OVER_TITLE: usize = 2;
const OVER_ITEMS: [&str; 3] = ["NEW GAME", "KEEP WATCHING", "QUIT TO THE TITLE"];
/// This game's row in the table.
const MARKED: [u8; 3] = art::pal::DANGER;

/// The game over page: the fallen town's record and the ten longest-held
/// towns on this machine (this one marked, where it came), with NEW GAME,
/// KEEP WATCHING and QUIT TO THE TITLE under them.
pub struct Board<'a> {
    pub score: &'a Score,
    pub table: &'a [Score],
    pub rank: Option<usize>,
    /// It fell with its town hall, torn down by the dead (`Game::hall_fell`);
    /// else with the last of its people.
    pub hall: bool,
}

impl Board<'_> {
    const W: i32 = 416;
    /// The writing kept clear of the frame.
    const IN: i32 = PAD + 8;
    const ROWS: i32 = 7;

    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), Vec<(i32, i32, i32, i32)>) {
        let rows = self.table.len().max(1) as i32;
        let ph = PAD * 2 + LINE * 2 + GAP * 3 + LINE * Self::ROWS + LINE * (1 + rows) + PLANK_H;
        let (px, py) = ((w - Self::W) / 2, (h - ph) / 2);
        let bw = (Self::W - 2 * Self::IN - 2 * GAP) / 3;
        let by = py + ph - PAD - PLANK_H;
        let buttons = (0..3).map(|k| (px + Self::IN + k * (bw + GAP), by, bw, PLANK_H)).collect();
        ((px, py, Self::W, ph), buttons)
    }

    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> Option<usize> {
        let (_, buttons) = self.layout(frame.w as i32, frame.h as i32);
        buttons.iter().position(|&(x, y, w, h)| mx >= x && my >= y && mx < x + w && my < y + h)
    }

    pub fn draw(&self, frame: &mut Frame, over: Option<usize>) {
        let ((px, py, pw, _), buttons) = self.layout(frame.w as i32, frame.h as i32);
        let s = self.score;
        art::panel_box(frame, px, py, pw, buttons[0].1 + PLANK_H + PAD - py);
        let title = if self.hall { "THE TOWN HALL FELL" } else { "THE TOWN HAS FALLEN" };
        text(frame, px + (pw - text_width(title)) / 2, py + PAD, title, TITLE);
        let place = match self.rank {
            Some(0) => ", THE LONGEST ON THIS MACHINE".to_string(),
            Some(k) => format!(", THE {} LONGEST ON THIS MACHINE", nth(k + 1)),
            None => String::new(),
        };
        let note = format!("IT HELD {}{place}", s.held());
        text(frame, px + (pw - text_width(&note)) / 2, py + PAD + LINE, &note, WRITING_DIM);
        // The record: what the town was, and what its people died of.
        let left = [("PEOPLE AT MOST", s.peak), ("CAME TO IT", s.immigrants), ("BORN IN IT", s.born), ("RAIDS", s.raids), ("THE DEAD SLAIN", s.slain), ("BUILDINGS BURNT", s.burnt), ("BUILDINGS SMASHED", s.smashed)];
        let right = [("DEATHS", s.deaths()), ("CUT DOWN BY THE DEAD", s.killed), ("SOLDIERS FALLEN", s.fallen), ("STARVED", s.starved), ("FROZEN", s.frozen), ("OF OLD AGE", s.old)];
        let top = py + PAD + LINE * 2 + GAP;
        let half = pw / 2;
        for (col, rows) in [(0, &left[..]), (1, &right[..])] {
            let (x0, x1) = (px + Self::IN + col * (half - 4), px + half * (col + 1) - Self::IN + (1 - col) * 4);
            for (k, (label, n)) in rows.iter().enumerate() {
                let y = top + k as i32 * LINE;
                let ink = if col == 1 && k == 0 { WRITING } else { WRITING_DIM };
                text(frame, x0 + if col == 1 && k > 0 { 6 } else { 0 }, y, label, ink);
                let v = n.to_string();
                text(frame, x1 - text_width(&v), y, &v, WRITING);
            }
        }
        // The ten longest-held towns, this one in red.
        let ty = top + Self::ROWS * LINE + GAP;
        text(frame, px + Self::IN, ty, "THE LONGEST-HELD TOWNS ON THIS MACHINE", WRITING);
        for (k, t) in self.table.iter().enumerate() {
            let y = ty + LINE * (1 + k as i32);
            let ink = if self.rank == Some(k) { MARKED } else { WRITING_DIM };
            text(frame, px + Self::IN, y, &format!("{}.", k + 1), ink);
            text(frame, px + Self::IN + 18, y, &t.held(), ink);
            text(frame, px + Self::IN + 120, y, &format!("{} {}", t.map, t.seed), ink);
            let most = format!("{} AT MOST", t.peak);
            text(frame, px + pw - Self::IN - text_width(&most), y, &most, ink);
        }
        for (k, &(x, y, w, h)) in buttons.iter().enumerate() {
            let tone = if over == Some(k) { art::Tone::Lit } else { art::Tone::Plain };
            art::button_box(frame, x, y, w, h, tone);
            text(frame, x + (w - text_width(OVER_ITEMS[k])) / 2, y + (h - CHAR_H) / 2, OVER_ITEMS[k], INK);
        }
    }
}

/// "2ND", "11TH".
fn nth(n: usize) -> String {
    let th = match (n % 100, n % 10) {
        (11..=13, _) => "TH",
        (_, 1) => "ST",
        (_, 2) => "ND",
        (_, 3) => "RD",
        _ => "TH",
    };
    format!("{n}{th}")
}

/// The settings page's rows, by place. (The pixel size, the first, gone
/// since 2026-12-06: `config::NEAREST`; the painted world's switch since
/// 2026-12-10, the world always painted.)
pub const FULLSCREEN: usize = 0;
pub const AUTOSAVE: usize = 1;
pub const MASTER: usize = 2;
pub const EFFECTS: usize = 3;
pub const AMBIENCE: usize = 4;
pub const MUSIC: usize = 5;
const SETTING_ROWS: usize = 6;
const SETTING_NAMES: [&str; SETTING_ROWS] = ["FULLSCREEN", "AUTOSAVE EACH MIDNIGHT", "MASTER VOLUME", "SOUND EFFECTS", "AMBIENCE", "MUSIC"];

/// What is under the mouse on the settings page: a row's widget (and, on a
/// slider, the level 0 to 10 at the mouse), or a button.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SetHit {
    Row(usize, u8),
    /// Everything on the page as the game comes - not the keys (the owner,
    /// 2026-11-27).
    Defaults,
    Back,
}

/// The settings, as the library's settings dialog: each row its name and a
/// widget - fullscreen a checkbox, the autosave a
/// toggle, the volumes - all of them, then each - sliders - and DEFAULTS
/// and BACK under them.
pub struct SettingsPage<'a> {
    pub s: &'a Settings,
}

/// A settings row's height, and where its widget starts and how wide it is.
/// (14 since the eighth row, 2026-12-05: the page is then 177 UI pixels
/// high, inside a 1280 x 720 window's 180.)
const SET_ROW: i32 = 14;
const SET_WIDGET_W: i32 = 90;

impl SettingsPage<'_> {
    /// The panel, each row's widget box (x, y, w, h), and the DEFAULTS and
    /// BACK buttons side by side.
    #[allow(clippy::type_complexity)]
    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), Vec<(i32, i32, i32, i32)>, [(i32, i32, i32, i32); 2]) {
        let label_w = SETTING_NAMES.iter().map(|n| text_width(n)).max().unwrap_or(0) + 12;
        let pw = 2 * PAD + label_w + SET_WIDGET_W;
        let ph = 2 * PAD + 2 * LINE + GAP + SETTING_ROWS as i32 * SET_ROW + GAP + PLANK_H;
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        let top = py + PAD + 2 * LINE + GAP;
        let wx = px + PAD + label_w;
        let widgets = (0..SETTING_ROWS as i32)
            .map(|k| {
                let y = top + k * SET_ROW;
                match k as usize {
                    FULLSCREEN => (wx, y + 3, 10, 10),
                    AUTOSAVE => (wx, y + 3, 18, 9),
                    _ => (wx + 3, y + 2, SET_WIDGET_W - 22, 11),
                }
            })
            .collect::<Vec<_>>();
        let (by, half) = (top + SETTING_ROWS as i32 * SET_ROW + GAP, (WIDE - GAP) / 2);
        let buttons = [((w - WIDE) / 2, by, half, PLANK_H), ((w - WIDE) / 2 + half + GAP, by, half, PLANK_H)];
        ((px, py, pw, ph), widgets, buttons)
    }

    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> Option<SetHit> {
        let (_, widgets, [defaults, back]) = self.layout(frame.w as i32, frame.h as i32);
        let inside = |(x, y, w, h): (i32, i32, i32, i32), pad: i32| mx >= x - pad && my >= y - pad && mx < x + w + pad && my < y + h + pad;
        if inside(back, 0) {
            return Some(SetHit::Back);
        }
        if inside(defaults, 0) {
            return Some(SetHit::Defaults);
        }
        widgets.iter().enumerate().find(|&(_, &b)| inside(b, 3)).map(|(k, &(x, _, w, _))| {
            let level = (((mx - x) as f32 / (w - 1).max(1) as f32).clamp(0.0, 1.0) * 10.0).round() as u8;
            SetHit::Row(k, level)
        })
    }

    pub fn draw(&self, frame: &mut Frame, over: Option<SetHit>) {
        let ((px, py, pw, _), widgets, [defaults, back]) = self.layout(frame.w as i32, frame.h as i32);
        art::panel_box(frame, px, py, pw, (back.1 + back.3 + PAD) - py);
        let title = "SETTINGS";
        text(frame, px + (pw - text_width(title)) / 2, py + PAD, title, TITLE);
        let note = "CHANGES ARE KEPT AT ONCE";
        text(frame, px + (pw - text_width(note)) / 2, py + PAD + LINE, note, WRITING_DIM);
        let s = self.s;
        for (k, &(x, y, w, h)) in widgets.iter().enumerate() {
            let lit = matches!(over, Some(SetHit::Row(r, _)) if r == k);
            let row_y = y - (if k == FULLSCREEN || k == AUTOSAVE { 3 } else { 2 });
            text(frame, px + PAD, row_y + (SET_ROW - CHAR_H) / 2, SETTING_NAMES[k], WRITING);
            match k {
                FULLSCREEN => art::checkbox(frame, x, y, s.fullscreen, lit),
                AUTOSAVE => art::toggle(frame, x, y, s.autosave, lit),
                _ => {
                    let v = [s.master, s.effects, s.ambience, s.music][k - MASTER];
                    art::slider(frame, x, y, w, v as f32 / 10.0, lit);
                    let shown = if v == 0 { "OFF".to_string() } else { v.to_string() };
                    text(frame, x + w + 6, y + (h - CHAR_H) / 2, &shown, WRITING_DIM);
                }
            }
        }
        for ((bx, by, bw, bh), (label, hit)) in [defaults, back].into_iter().zip([("DEFAULTS", SetHit::Defaults), ("BACK", SetHit::Back)]) {
            art::button_box(frame, bx, by, bw, bh, if over == Some(hit) { art::Tone::Lit } else { art::Tone::Plain });
            text(frame, bx + (bw - text_width(label)) / 2, by + (bh - CHAR_H) / 2, label, INK);
        }
    }
}

/// What is under the mouse on the key list.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KeyHit {
    /// A row's key: its main (0) or second (1).
    Slot(usize, usize),
    Reset,
    Back,
    /// The scrollbar, there when the rows do not all fit.
    Bar(scroll::Hit),
}

/// The key list: every action and its two keys, as many rows as the screen
/// has room for from `scroll` on, a scrollbar at their right when not all
/// fit; the row and slot `picking` waits for a key. The rows from `fixed` on
/// are dim: keys that cannot be changed.
pub struct KeyList {
    pub rows: Vec<(String, [String; SLOTS])>,
    fixed: usize,
    pub scroll: usize,
    pub picking: Option<(usize, usize)>,
}

const ROW: i32 = LINE + 1;

/// Where the key list's parts stand: the panel, how many rows show, the
/// first row's top, the key columns' right edge, the scrollbar and the two
/// buttons.
struct KeyLayout {
    panel: (i32, i32, i32, i32),
    shown: usize,
    top: i32,
    right: i32,
    bar: Option<Bar>,
    buttons: [(i32, i32, i32, i32); 2],
}

impl KeyList {
    pub fn new(s: &Settings, scroll: usize, picking: Option<(usize, usize)>) -> KeyList {
        let rows = s.keys.iter().map(|(a, k)| (a.label(), k.clone().map(|k| shown(&k)))).chain(s.fixed_keys()).collect();
        KeyList { rows, fixed: s.keys.len(), scroll, picking }
    }

    /// A key column's width.
    fn column() -> i32 {
        text_width("PRESS A KEY") + 10
    }

    /// Where its parts stand in a frame `w` x `h`.
    fn layout(&self, w: i32, h: i32) -> KeyLayout {
        let label = self.rows.iter().map(|(l, _)| text_width(l)).max().unwrap_or(0);
        let room = h - 2 * PAD - 2 * LINE - 2 * GAP - PLANK_H - 32;
        let shown = ((room / ROW).max(3) as usize).min(self.rows.len());
        // (The scrollbar, when there is one, widens the panel by its own width.)
        let side = if shown < self.rows.len() { scroll::W + GAP } else { 0 };
        let pw = label + SLOTS as i32 * KeyList::column() + 12 + 2 * PAD + side;
        let ph = 2 * PAD + 2 * LINE + 2 * GAP + shown as i32 * ROW + PLANK_H;
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        let top = py + PAD + 2 * LINE + GAP;
        let bar = (side > 0).then_some(Bar { x: px + pw - PAD - scroll::W, y: top - 1, h: shown as i32 * ROW, first: self.scroll, shown, total: self.rows.len() });
        let bw = (pw - 2 * PAD - GAP) / 2;
        let by = py + ph - PAD - PLANK_H;
        KeyLayout { panel: (px, py, pw, ph), shown, top, right: px + pw - PAD - side, bar, buttons: [(px + PAD, by, bw, PLANK_H), (px + PAD + bw + GAP, by, bw, PLANK_H)] }
    }

    /// How many rows show at once in a frame this high.
    pub fn shown(&self, h: usize) -> usize {
        self.layout(0, h as i32).shown
    }

    /// The scrollbar in `frame`, when not all the rows fit.
    pub fn bar(&self, frame: &Frame) -> Option<Bar> {
        self.layout(frame.w as i32, frame.h as i32).bar
    }

    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> Option<KeyHit> {
        let KeyLayout { shown, top, right, bar, buttons, .. } = self.layout(frame.w as i32, frame.h as i32);
        let inside = |(x, y, w, h): (i32, i32, i32, i32)| mx >= x && my >= y && mx < x + w && my < y + h;
        if inside(buttons[0]) {
            return Some(KeyHit::Reset);
        }
        if inside(buttons[1]) {
            return Some(KeyHit::Back);
        }
        if let Some(hit) = bar.and_then(|b| b.hit(mx, my)) {
            return Some(KeyHit::Bar(hit));
        }
        let k = (my - top).div_euclid(ROW);
        // Which key column: the second at the right, the main before it.
        let slot = (0..SLOTS).find(|&j| mx >= right - (SLOTS - j) as i32 * KeyList::column() && mx < right - (SLOTS - 1 - j) as i32 * KeyList::column())?;
        (my >= top && (k as usize) < shown).then(|| KeyHit::Slot(self.scroll + k as usize, slot)).filter(|h| matches!(h, KeyHit::Slot(r, _) if *r < self.fixed))
    }

    pub fn draw(&self, frame: &mut Frame, over: Option<KeyHit>) {
        let KeyLayout { panel: (px, py, pw, ph), shown, top, right, bar, buttons } = self.layout(frame.w as i32, frame.h as i32);
        art::panel_box(frame, px, py, pw, ph);
        let title = "KEY BINDINGS";
        let note = match self.picking {
            Some(_) => "PRESS A KEY - ESC KEEPS THE ONE IT HAS",
            None if self.rows.len() > shown => "CLICK: CHANGE - RIGHT-CLICK: CLEAR - WHEEL: SCROLL",
            None => "CLICK: CHANGE - RIGHT-CLICK: CLEAR",
        };
        text(frame, px + (pw - text_width(title)) / 2, py + PAD, title, TITLE);
        text(frame, px + (pw - text_width(note)) / 2, py + PAD + LINE, note, WRITING_DIM);
        if let Some(bar) = bar {
            bar.draw(frame, matches!(over, Some(KeyHit::Bar(scroll::Hit::Thumb(_)))));
        }
        for (k, (label, keys)) in self.rows.iter().enumerate().skip(self.scroll).take(shown) {
            let y = top + (k - self.scroll) as i32 * ROW;
            let fixed = k >= self.fixed;
            text(frame, px + PAD, y, label, if fixed { WRITING_DIM } else { WRITING });
            // Each key in its column, the one pointed at or waiting lit; an
            // empty slot a dash (none on a fixed row: nothing goes there).
            for (j, key) in keys.iter().enumerate() {
                let x = right - (SLOTS - j) as i32 * KeyList::column();
                if over == Some(KeyHit::Slot(k, j)) || self.picking == Some((k, j)) {
                    frame.rect_blend(x - 2, y - 1, KeyList::column(), ROW, art::pal::TRIM, 40);
                }
                let (key, colour) = if self.picking == Some((k, j)) {
                    ("PRESS A KEY", art::pal::WARNING)
                } else if key.is_empty() && !fixed {
                    ("-", WRITING_DIM)
                } else {
                    (key.as_str(), if fixed { WRITING_DIM } else { WRITING })
                };
                text(frame, x + KeyList::column() - 6 - text_width(key), y, key, colour);
            }
        }
        for (b, (label, hit)) in buttons.iter().zip([("RESET ALL", KeyHit::Reset), ("BACK", KeyHit::Back)]) {
            let (x, y, w, h) = *b;
            art::button_box(frame, x, y, w, h, if over == Some(hit) { art::Tone::Lit } else { art::Tone::Plain });
            text(frame, x + (w - text_width(label)) / 2, y + (h - CHAR_H) / 2, label, INK);
        }
    }
}

/// The loading screen: what is being made and a bar as full as the work
/// done (0 to 1), in the middle of the frame.
pub fn draw_loading(frame: &mut Frame, done: f32, what: &str) {
    let (w, h) = (frame.w as i32, frame.h as i32);
    let (pw, ph) = (WIDE + 2 * PAD + 40, PAD * 2 + LINE * 3 + PLANK_H);
    let (px, py) = ((w - pw) / 2, (h - ph) / 2);
    art::panel_box(frame, px, py, pw, ph);
    let title = "ASHENFORT";
    text(frame, px + (pw - text_width(title)) / 2, py + PAD, title, TITLE);
    text(frame, px + (pw - text_width(what)) / 2, py + PAD + LINE + 2, what, WRITING_DIM);
    let (bx, by, bw) = (px + PAD, py + PAD + LINE * 2 + 6, pw - 2 * PAD);
    art::slot_box(frame, bx, by, bw, PLANK_H - 4, art::Tone::Plain);
    let fill = ((bw - 4) as f32 * done.clamp(0.0, 1.0)) as i32;
    frame.rect(bx + 2, by + 2, fill, PLANK_H - 8, art::pal::TRIM);
}

/// Darkens all of a layer, the game's panels and what shows through it
/// alike, for a menu to stand out over the game.
pub fn dim(layer: &mut Frame) {
    for y in 0..layer.h as i32 {
        for x in 0..layer.w as i32 {
            layer.paint(x, y, [0, 0, 0, 120]);
        }
    }
}

/// The ground behind the title and loading screens: dark earth, a little
/// grain in it.
pub fn draw_backdrop(frame: &mut Frame) {
    for y in 0..frame.h as i32 {
        for x in 0..frame.w as i32 {
            let n = crate::rng::hash2(x as u32, y as u32, 0xB4) % 7;
            let fade = (y * 24 / frame.h.max(1) as i32) as u8;
            frame.put(x, y, [26 + n as u8 + fade / 3, 24 + n as u8 + fade / 4, 22 + n as u8]);
        }
    }
}

/// The answers on a confirmation, by place.
pub const YES: usize = 0;
pub const NO: usize = 1;

/// A question to answer before something that cannot be undone, as the
/// library's confirmation: a title, the question, a line on what is lost,
/// and YES (green, a check) and NO (red, a cross).
pub struct Confirm<'a> {
    pub title: &'a str,
    pub question: &'a str,
    pub line: &'a str,
}

impl Confirm<'_> {
    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), [(i32, i32, i32, i32); 2]) {
        let pw = (text_width(self.line).max(text_width(self.question)) + 2 * PAD + 8).max(2 * 70 + GAP + 2 * PAD);
        let ph = 2 * PAD + 3 * LINE + 2 * GAP + PLANK_H;
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        let by = py + ph - PAD - PLANK_H;
        let bw = 70;
        let mid = px + pw / 2;
        ((px, py, pw, ph), [(mid - GAP - bw, by, bw, PLANK_H), (mid + GAP, by, bw, PLANK_H)])
    }

    /// YES or NO under the mouse.
    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> Option<usize> {
        let (_, buttons) = self.layout(frame.w as i32, frame.h as i32);
        buttons.iter().position(|&(x, y, w, h)| mx >= x && my >= y && mx < x + w && my < y + h)
    }

    pub fn draw(&self, frame: &mut Frame, over: Option<usize>) {
        let ((px, py, pw, ph), buttons) = self.layout(frame.w as i32, frame.h as i32);
        art::panel_box(frame, px, py, pw, ph);
        text(frame, px + (pw - text_width(self.title)) / 2, py + PAD, self.title, TITLE);
        text(frame, px + (pw - text_width(self.question)) / 2, py + PAD + LINE + GAP, self.question, WRITING);
        text(frame, px + (pw - text_width(self.line)) / 2, py + PAD + 2 * LINE + GAP, self.line, WRITING_DIM);
        for (k, &(x, y, w, h)) in buttons.iter().enumerate() {
            let lit = over == Some(k);
            art::button_box(frame, x, y, w, h, if lit { art::Tone::Lit } else { art::Tone::Plain });
            // Green for yes, red for no, as the library's.
            let (tint, label) = if k == YES { ([0x3C, 0x8A, 0x3C], "YES") } else { ([0x9A, 0x30, 0x28], "NO") };
            frame.rect_blend(x + 2, y + 2, w - 4, h - 4, tint, if lit { 150 } else { 110 });
            let lw = 7 + 3 + text_width(label);
            let lx = x + (w - lw) / 2;
            if k == YES {
                art::glyph(frame, &art::CHECK, lx, y + (h - 6) / 2, art::pal::TEXT);
            } else {
                art::glyph(frame, &art::CROSS, lx + 1, y + (h - 5) / 2, art::pal::TEXT);
            }
            text(frame, lx + 10, y + (h - CHAR_H) / 2, label, INK);
        }
    }
}

/// A message with one button, OK: what has just happened (the game saved,
/// owner 2026-11-21: "make some announcement it saved").
pub struct Notice<'a> {
    pub title: &'a str,
    pub line: &'a str,
}

impl Notice<'_> {
    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), (i32, i32, i32, i32)) {
        let bw = 70;
        let pw = (text_width(self.line).max(text_width(self.title)) + 2 * PAD + 8).max(bw + 2 * PAD + 60);
        let ph = 2 * PAD + 2 * LINE + 2 * GAP + PLANK_H;
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        ((px, py, pw, ph), (px + (pw - bw) / 2, py + ph - PAD - PLANK_H, bw, PLANK_H))
    }

    /// Whether OK is under the mouse.
    pub fn hit(&self, frame: &Frame, mx: i32, my: i32) -> bool {
        let (_, (x, y, w, h)) = self.layout(frame.w as i32, frame.h as i32);
        mx >= x && my >= y && mx < x + w && my < y + h
    }

    pub fn draw(&self, frame: &mut Frame, over: bool) {
        let ((px, py, pw, ph), (x, y, w, h)) = self.layout(frame.w as i32, frame.h as i32);
        art::panel_box(frame, px, py, pw, ph);
        text(frame, px + (pw - text_width(self.title)) / 2, py + PAD, self.title, TITLE);
        text(frame, px + (pw - text_width(self.line)) / 2, py + PAD + LINE + GAP, self.line, WRITING_DIM);
        art::button_box(frame, x, y, w, h, if over { art::Tone::Lit } else { art::Tone::Plain });
        // Green, as a confirmation's YES.
        frame.rect_blend(x + 2, y + 2, w - 4, h - 4, [0x3C, 0x8A, 0x3C], if over { 150 } else { 110 });
        let lw = 7 + 3 + text_width("OK");
        let lx = x + (w - lw) / 2;
        art::glyph(frame, &art::CHECK, lx, y + (h - 6) / 2, art::pal::TEXT);
        text(frame, lx + 10, y + (h - CHAR_H) / 2, "OK", INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The title menu by keyboard (PlayDrop's testers, 2026-12-10): with no
    /// save it opens on NEW GAME, Tab and Down go on over the live buttons
    /// only and round from the end, Up and Shift+Tab back; with a save it
    /// opens on CONTINUE.
    #[test]
    fn the_title_menu_is_stepped_by_keyboard() {
        let empty = title_menu(&[None, None, None], "", None).live();
        let mut at = step_focus(&empty, CONTINUE, 0);
        assert_eq!(at, NEW_GAME, "an empty game opens on NEW GAME");
        let mut seen = Vec::new();
        for _ in 0..empty.iter().filter(|&&l| l).count() {
            at = step_focus(&empty, at, 1);
            seen.push(at);
        }
        assert!(seen.iter().all(|&k| empty[k]), "only live buttons: {seen:?}");
        assert_eq!(*seen.last().unwrap(), NEW_GAME, "round to the start again: {seen:?}");
        assert_eq!(step_focus(&empty, NEW_GAME, -1), *seen[..seen.len() - 1].last().unwrap(), "back from the first, the last live");
        let mut saved = empty.clone();
        saved[CONTINUE] = true;
        assert_eq!(step_focus(&saved, CONTINUE, 0), CONTINUE, "with a save it opens on CONTINUE");
    }

    /// The new game page by keyboard: it opens on START and Enter starts;
    /// Up goes to the first wave's row, where Left and Right pick (never a
    /// plank that cannot be picked); Down from BACK round to the map's row.
    #[test]
    fn the_new_game_page_is_played_by_keyboard() {
        let mut page = SetupPage { pick: SETUP_FIRST, number: String::new() };
        let mut focus = SETUP_START;
        let key = |way, side, press| MenuKeys { way, side, press };
        assert_eq!(page.keyed(&mut focus, key(0, 0, true)), Some(SetupHit::Start));
        assert_eq!(page.keyed(&mut focus, key(-1, 0, false)), None);
        assert_eq!(focus, 2, "up from START, the first wave's row");
        page.keyed(&mut focus, key(0, 1, false));
        assert_eq!(page.pick[2], 1, "right: the next plank");
        page.keyed(&mut focus, key(0, 1, false));
        page.keyed(&mut focus, key(0, 1, false));
        assert_eq!(page.pick[2], 2, "no further than the last");
        assert_eq!(page.keyed(&mut focus, key(0, 0, true)), None, "Enter on a row starts nothing");
        page.keyed(&mut focus, key(-1, 0, false));
        page.keyed(&mut focus, key(0, 1, false));
        assert!(open(1, page.pick[1]), "the size only as far as can be picked: {}", page.pick[1]);
        (focus, page.pick) = (SETUP_START, SETUP_FIRST);
        page.keyed(&mut focus, key(0, 1, false));
        assert_eq!(page.keyed(&mut focus, key(0, 0, true)), Some(SetupHit::Back), "right from START, BACK");
        page.keyed(&mut focus, key(1, 0, false));
        assert_eq!(focus, 0, "on from BACK, round to the map's row");
    }

    /// The title menu (the owner, 2026-11-27): the day and people of the save
    /// CONTINUE loads under it, the longest-held town at the foot; with
    /// neither, no lines; and its buttons still pressed where they are drawn.
    #[test]
    fn the_title_menu_shows_the_save_and_the_record() {
        let save = Header { label: "Y1 SUMMER 4, 42 PEOPLE".to_string(), written: 2, map: crate::save::MAP_TURN, build: String::new(), old: false };
        let menu = title_menu(&[Some(save), None, None], "", Some("2 YEARS 5 DAYS"));
        assert_eq!(menu.under, vec![(CONTINUE, "Y1 SUMMER 4, 42 PEOPLE".to_string()), (QUIT, "LONGEST HELD: 2 YEARS 5 DAYS".to_string())]);
        assert!(title_menu(&[None, None, None], "", None).under.is_empty());
        let frame = Frame::layer(480, 270, crate::config::UI_DETAIL);
        let (_, buttons) = menu.layout(480, 270);
        for (k, &(x, y, w, h)) in buttons.iter().enumerate() {
            assert_eq!(menu.hit(&frame, x + w / 2, y + h / 2), Some(k), "button {k} pressed where it is drawn");
        }
        assert!(buttons[NEW_GAME].1 - buttons[CONTINUE].1 > buttons[LOAD].1 - buttons[NEW_GAME].1, "the line under CONTINUE pushes the rest down");
    }
}
