//! The debug tools (the owner, 2026-11-29; F8): one window with four
//! tabs. STATS, the first (2026-12-06), is the figures: the zoom, the frame
//! and the screen, the time a frame takes, the town and the map - what the
//! game does not hold handed over by the window each frame (`Figures`).
//! AUDIO is the sound list (`sounds`). COMMANDS has the switches -
//! instant build, instant garrison, and whether the dead come on their own -
//! and a button that rebuilds every building at once.
//! ENEMIES spawns a wave: one of the default waves, listed with the day
//! each is due and what it would bring to the town as it stands, or the
//! player's own, its figures typed into a row of fields below the list;
//! from where the next raid would come, or from a side of the map. What
//! they do to the game is `sim::debug`; the window owns only what is shown
//! and typed, and lasts from game to game as the sound list does.

use super::sounds::SoundList;
use super::*;
use crate::sim::dead::RaidMix;
use crate::sim::debug::Side;
use crate::time::SEASON_NAMES;

/// The window's tabs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tab {
    #[default]
    Stats,
    Audio,
    Commands,
    Enemies,
}

const TABS: [(Tab, &str); 4] = [(Tab::Stats, "STATS"), (Tab::Audio, "AUDIO"), (Tab::Commands, "COMMANDS"), (Tab::Enemies, "ENEMIES")];

/// What STATS shows that the game does not hold: the window's figures,
/// handed over each frame (`app.rs`).
#[derive(Clone, Copy, Default)]
pub struct Figures {
    /// Screen pixels to a world pixel: the zoom's step, 8 down to 1/8
    /// (`config::NEAREST`).
    pub zoom: f32,
    /// The frame - the world as drawn - and the screen, in their pixels;
    /// the screen's DPI scale.
    pub frame: (usize, usize),
    pub screen: (u32, u32),
    pub dpi: f32,
    /// Milliseconds a frame, on average, and of the last frame the ticks'
    /// and the world's drawing.
    pub frame_ms: f32,
    pub ticked_ms: f32,
    pub drawn_ms: f32,
    /// The painted world's last frame on the processor - working out what
    /// it lays and handing it to the graphics card - or None, not painted.
    pub painting_ms: Option<f32>,
    /// The game's speed (`SPEEDS`), or None paused.
    pub speed: Option<u32>,
    /// The view's middle, in world pixels.
    pub at: (f32, f32),
}

/// STATS' rows, a figure apiece (`Tools::stats`).
const STAT_ROWS: usize = 14;
const STAT_NAMES: [&str; STAT_ROWS] = ["ZOOM", "IN VIEW", "FRAME", "SCREEN", "FRAME RATE", "A FRAME", "PAINTING", "THREADS", "SPEED", "TIME", "PEOPLE", "THE DEAD", "BUILDINGS", "MAP"];
/// How wide STATS' figures may be written.
const STAT_W: i32 = 130;

/// What is under the mouse on the window's own parts (the sound list's are
/// `sounds::SoundHit`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolHit {
    Close,
    Tab(Tab),
    /// A switch of COMMANDS (`SWITCHES`).
    Switch(usize),
    /// COMMANDS' REBUILD ALL (`Game::rebuild_all`).
    Rebuild,
    /// A page of the default waves back or on.
    Page(i32),
    /// Spawns a default wave (the first is 1).
    Wave(u32),
    /// A figure of the player's own wave (as `sim::debug::WAVE_KINDS`): typed into.
    Figure(usize),
    /// Spawns the player's own wave.
    Own,
    Side(Side),
}

/// COMMANDS' switches: what each is called, and what it does.
const SWITCHES: [(&str, &str); 4] = [
    ("INSTANT BUILD", "WHAT YOU PLACE STANDS AT ONCE, FOR NOTHING"),
    ("INSTANT GARRISON", "A COMPANY YOU RAISE STANDS AT ONCE: NEW PEOPLE, ARMED AND DRILLED"),
    ("THE DEAD COME ON THEIR OWN", "THEIR WAVES ON THEIR DAYS. OFF: ONLY WAVES SPAWNED BY HAND"),
    ("FOG OF WAR", "THE DEAD SEEN ONLY NEAR YOUR OWN. OFF: THE WHOLE MAP SEEN"),
];
/// COMMANDS' button under the switches, and what it does.
const REBUILD: (&str, &str) = ("REBUILD ALL", "FIRES OUT, RUINS RAISED, SITES BUILT: AT ONCE, FOR NOTHING");
const MARKED: &str = "DEBUG TOOLS USED: THIS TOWN'S FALL IS KEPT OUT OF THE TABLE";
const UNMARKED: &str = "USING ONE KEEPS THIS TOWN'S FALL OUT OF THE TABLE";
const HINT: &str = "CLICK A FIGURE TO TYPE IT. A WAVE RISES AT THE MAP'S EDGE";
/// The kinds' names over the list's columns (`sim::debug::WAVE_KINDS`, short).
const SHORT: [&str; 7] = ["SKEL", "ARMD", "GIANT", "HOUND", "CROW", "BLOAT", "NECRO"];
/// The default waves listed.
pub const WAVES: u32 = 48;

const PAD: i32 = 9;
/// The tabs' strip at the top, with the gap under it.
pub const STRIP: i32 = 16;
const TAB_H: i32 = 11;
const ROW: i32 = 10;
const BUTTON: i32 = 9;
const SWITCH_ROW: i32 = 22;
const FIELD_H: i32 = 11;
const PLAY: [&str; 5] = ["#....", "###..", "#####", "###..", "#...."];

type Rect = (i32, i32, i32, i32);

fn within((x, y, w, h): Rect, mx: i32, my: i32) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

/// A day as the list tells it: "Y2 SUMMER 3".
fn day_name(day: u32) -> String {
    format!("Y{} {} {}", day / YEAR_DAYS + 1, SEASON_NAMES[((day / SEASON_DAYS) % 4) as usize], day % SEASON_DAYS + 1)
}

#[derive(Default)]
pub struct Tools {
    pub open: bool,
    pub tab: Tab,
    /// The AUDIO tab.
    pub sounds: SoundList,
    /// The page of the default waves shown.
    page: usize,
    /// The player's own wave, a figure for each kind; the figure being
    /// typed, and its digits so far.
    pub own: [u32; 7],
    typing: Option<(usize, String)>,
    /// Where a spawned wave comes from.
    pub side: Side,
    /// What the last spawn did, or why it could not.
    pub note: String,
    /// What the last REBUILD ALL did.
    rebuilt: Option<u32>,
    /// Where the window was dragged to, and where it is held while dragged.
    at: Option<(i32, i32)>,
    grab: Option<(i32, i32)>,
    /// The window's figures for STATS.
    pub figures: Figures,
}

impl Tools {
    pub fn new(sounds: SoundList) -> Tools {
        Tools { sounds, own: [50, 0, 0, 0, 0, 0, 0], ..Default::default() }
    }

    /// The sound list kept in step: open while its tab is, its tabs under
    /// the window's, where the window is.
    fn sync(&mut self) {
        (self.sounds.open, self.sounds.strip, self.sounds.at) = (self.open && self.tab == Tab::Audio, STRIP, self.at);
    }

    /// COMMANDS' size.
    fn commands_size() -> (i32, i32) {
        let lines = SWITCHES.iter().flat_map(|s| [s.0, s.1]).chain([REBUILD.1, MARKED, UNMARKED]);
        (2 * PAD + 14 + lines.map(text_width).max().unwrap_or(0), 2 * PAD + STRIP + (SWITCHES.len() as i32 + 1) * SWITCH_ROW + CHAR_H + 9)
    }

    /// ENEMIES' columns: how wide the wave's name, its day, and each figure.
    fn columns() -> [i32; 3] {
        let day = SEASON_NAMES.iter().map(|s| text_width(&format!("Y9 {s} 8"))).max().unwrap_or(0);
        let figure = SHORT.iter().map(|s| text_width(s)).max().unwrap_or(0).max(text_width("99999"));
        [text_width("YOUR OWN").max(text_width("WAVE 99")) + 6, day + 8, figure + 7]
    }

    /// How many default waves ENEMIES lists at once, by the screen's
    /// height: the window three quarters of it under the top bar, at most
    /// (as the sound list: clear of the build menu).
    fn rows(fh: i32) -> usize {
        (((fh - TOP_BAR) * 3 / 4 - Self::enemies_rest()) / ROW).clamp(3, 10) as usize
    }

    /// ENEMIES' height but for the list's rows.
    fn enemies_rest() -> i32 {
        2 * PAD + STRIP + 13 + ROW + 5 + (FIELD_H + 2) + 14 + CHAR_H + 5
    }

    /// STATS: each row's figure (`STAT_NAMES`; `Figures`, and the game).
    fn stats(&self, game: &Game) -> [String; STAT_ROWS] {
        let f = &self.figures;
        let (built, sites) = game.buildings.iter().flatten().fold((0, 0), |(b, s), x| if x.built { (b + 1, s) } else { (b, s + 1) });
        let minutes = (game.clock.day_frac() * 24.0 * 60.0) as u32;
        let ms = |v: f32| format!("{v:.1} MS");
        [
            // (1X: a world pixel to a screen pixel - real pixels.)
            format!("{}X", f.zoom),
            format!("{} X {} WORLD PX", (f.screen.0 as f32 / f.zoom.max(0.01)) as u32, (f.screen.1 as f32 / f.zoom.max(0.01)) as u32),
            format!("{} X {} PX", f.frame.0, f.frame.1),
            format!("{} X {} PX, DPI {:.2}", f.screen.0, f.screen.1, f.dpi),
            format!("{:.0} A SECOND, {}", 1000.0 / f.frame_ms.max(0.1), ms(f.frame_ms)),
            format!("TICKS {}, DRAWING {}", ms(f.ticked_ms), ms(f.drawn_ms)),
            f.painting_ms.map_or("OFF".to_string(), ms),
            rayon::current_num_threads().to_string(),
            f.speed.map_or("PAUSED".to_string(), |x| format!("X{x}")),
            format!("{} {:02}:{:02}", day_name(game.clock.day()), minutes / 60, minutes % 60),
            game.npcs.len().to_string(),
            game.skeletons.len().to_string(),
            format!("{built}, {sites} SITES"),
            format!("{0} X {0}, SEED {1}, AT {2:.0}, {3:.0}", game.world.size, game.world.seed, f.at.0, f.at.1),
        ]
    }

    /// STATS' size; and how wide its names' column.
    fn stats_size() -> (i32, i32) {
        (2 * PAD + Self::stats_names() + STAT_W, 2 * PAD + STRIP + STAT_ROWS as i32 * ROW + 4)
    }

    fn stats_names() -> i32 {
        STAT_NAMES.map(text_width).into_iter().max().unwrap_or(0) + 8
    }

    /// The window (x, y, w, h) of STATS, COMMANDS or ENEMIES (AUDIO's is the sound list's).
    fn panel(&self, fw: i32, fh: i32) -> Rect {
        if self.tab == Tab::Audio {
            return self.sounds.rect(fw, fh);
        }
        let (w, h) = match self.tab {
            Tab::Stats => Self::stats_size(),
            Tab::Commands => Self::commands_size(),
            _ => {
                let [wave, day, figure] = Self::columns();
                (2 * PAD + BUTTON + 4 + wave + day + 8 * figure, Self::enemies_rest() + Self::rows(fh) as i32 * ROW)
            }
        };
        let (x, y) = on_screen(self.at.unwrap_or((fw - w - 2, RIGHT_TOP)), w, h, fw, fh);
        (x, y, w, h)
    }

    /// The tabs.
    fn tabs((x, y, ..): Rect) -> [Rect; TABS.len()] {
        let mut tx = x + PAD;
        TABS.map(|(_, name)| {
            let w = text_width(name) + 10;
            tx += w + 2;
            (tx - w - 2, y + PAD - 2, w, TAB_H)
        })
    }

    /// COMMANDS: switch `k`'s row (the box at its left).
    fn switch((x, y, w, _): Rect, k: usize) -> Rect {
        (x + PAD, y + PAD + STRIP + k as i32 * SWITCH_ROW, w - 2 * PAD, SWITCH_ROW - 2)
    }

    /// COMMANDS: the REBUILD ALL button, under the switches.
    fn rebuild((x, y, ..): Rect) -> Rect {
        (x + PAD, y + PAD + STRIP + SWITCHES.len() as i32 * SWITCH_ROW, text_width(REBUILD.0) + 10, TAB_H)
    }

    /// ENEMIES: where its parts are, the list `n` rows long.
    fn enemies(&self, (x, y, ..): Rect, n: usize) -> Parts {
        let [wave, day, figure] = Self::columns();
        let top = y + PAD + STRIP;
        let ax = x + PAD + text_width("DEFAULT WAVES") + 8;
        let list = top + 13 + ROW;
        let own = list + n as i32 * ROW + 5;
        let figures = x + PAD + BUTTON + 4 + wave + day;
        let mut sx = x + PAD + text_width("FROM") + 6;
        let sides = Side::ALL.map(|s| {
            let w = text_width(s.name()) + 8;
            sx += w + 2;
            (sx - w - 2, own + FIELD_H + 4, w, TAB_H)
        });
        Parts { top, arrows: [(ax, top, TAB_H, TAB_H), (ax + TAB_H + text_width("9/9") + 8, top, TAB_H, TAB_H)], list, own, figures, figure, name: x + PAD + BUTTON + 4, day: x + PAD + BUTTON + 4 + wave, sides, note: own + FIELD_H + 4 + TAB_H + 4 }
    }

    /// The pages of the default waves, `n` to a page.
    fn pages(n: usize) -> usize {
        (WAVES as usize).div_ceil(n.max(1))
    }

    /// What is under the mouse on the window's own parts: its tabs and its
    /// close button on any tab, and all of COMMANDS and ENEMIES.
    pub fn hit(&self, fw: i32, fh: i32, mx: i32, my: i32) -> Option<ToolHit> {
        let panel @ (x, y, w, _) = self.panel(fw, fh);
        let on = |r: Rect| within(r, mx, my);
        if let Some(k) = (0..TABS.len()).find(|&k| on(Self::tabs(panel)[k])) {
            return Some(ToolHit::Tab(TABS[k].0));
        }
        match self.tab {
            Tab::Audio => None,
            _ if on(close_spot(x, y, w)) => Some(ToolHit::Close),
            Tab::Stats => None,
            Tab::Commands if on(Self::rebuild(panel)) => Some(ToolHit::Rebuild),
            Tab::Commands => (0..SWITCHES.len()).find(|&k| on(Self::switch(panel, k))).map(ToolHit::Switch),
            Tab::Enemies => {
                let n = Self::rows(fh);
                let p = self.enemies(panel, n);
                if let Some(k) = (0..2).find(|&k| on(p.arrows[k])) {
                    return Some(ToolHit::Page(if k == 0 { -1 } else { 1 }));
                }
                if let Some(k) = (0..n).find(|&k| on((x + PAD, p.list + k as i32 * ROW, BUTTON, BUTTON))) {
                    let wave = (self.page * n + k) as u32 + 1;
                    return (wave <= WAVES).then_some(ToolHit::Wave(wave));
                }
                if on((x + PAD, p.own + 1, BUTTON, BUTTON)) {
                    return Some(ToolHit::Own);
                }
                if let Some(k) = (0..7).find(|&k| on(p.field(k))) {
                    return Some(ToolHit::Figure(k));
                }
                Side::ALL.iter().zip(p.sides).find(|&(_, r)| on(r)).map(|(&s, _)| ToolHit::Side(s))
            }
        }
    }

    /// Where `hit` is, to press it (for tests).
    pub fn spot(&self, fw: i32, fh: i32, hit: ToolHit) -> Option<(i32, i32)> {
        let panel @ (x, y, w, _) = self.panel(fw, fh);
        let mid = |(x, y, w, h): Rect| (x + w / 2, y + h / 2);
        let n = Self::rows(fh);
        let p = self.enemies(panel, n);
        match hit {
            ToolHit::Close => Some(mid(close_spot(x, y, w))),
            ToolHit::Tab(tab) => TABS.iter().position(|t| t.0 == tab).map(|k| mid(Self::tabs(panel)[k])),
            ToolHit::Switch(k) => Some(mid(Self::switch(panel, k))),
            ToolHit::Rebuild => Some(mid(Self::rebuild(panel))),
            ToolHit::Page(d) => Some(mid(p.arrows[(d > 0) as usize])),
            ToolHit::Wave(wave) => (wave as usize).checked_sub(1 + self.page * n).filter(|&k| k < n).map(|k| mid((x + PAD, p.list + k as i32 * ROW, BUTTON, BUTTON))),
            ToolHit::Figure(k) => Some(mid(p.field(k))),
            ToolHit::Own => Some(mid((x + PAD, p.own + 1, BUTTON, BUTTON))),
            ToolHit::Side(s) => Side::ALL.iter().position(|&a| a == s).map(|k| mid(p.sides[k])),
        }
    }

    /// The figure being typed (as `sim::debug::WAVE_KINDS`), if one is.
    pub fn typing(&self) -> Option<usize> {
        self.typing.as_ref().map(|t| t.0)
    }

    /// The mouse and the keys on the window: a press on it does what is
    /// pressed, or takes hold of the window to drag it, and goes no further;
    /// while a figure is being typed the keys are its own - digits,
    /// Backspace, Enter or Esc to leave it, Tab to type the next. The input for the game is the
    /// one given back.
    pub fn take(&mut self, input: &Input, game: &mut Game, fw: i32, fh: i32, now: f64) -> Input {
        if !self.open {
            (self.grab, self.typing) = (None, None);
        }
        self.sync();
        // The window's tabs, on any of them.
        let hit = if self.open { self.hit(fw, fh, input.mx, input.my) } else { None };
        if let (true, Some(ToolHit::Tab(tab))) = (input.left_pressed, hit) {
            (self.tab, self.typing) = (tab, None);
            self.sync();
            return Input { left_pressed: false, wheel: 0, ..input.clone() };
        }
        if !self.open || self.tab == Tab::Audio {
            let out = self.sounds.take(input, fw, fh, now);
            // (Dragged by the list, closed by its X.)
            self.at = self.sounds.at;
            if self.open && !self.sounds.open {
                self.open = false;
            }
            return out;
        }
        // A figure being typed takes the keys.
        let mut out = input.clone();
        if let Some((k, mut digits)) = self.typing.take() {
            for &ch in &input.typed {
                if ch == '\u{8}' {
                    digits.pop();
                } else if ch.is_ascii_digit() && digits.len() < 5 {
                    digits.push(ch);
                }
                self.own[k] = digits.parse().unwrap_or(0);
            }
            if !input.keys.contains(&Key::Confirm) && !input.keys.contains(&Key::Cancel) {
                // (Tab, the next figure along the row; Shift and Tab, the one before.)
                let n = crate::sim::debug::WAVE_KINDS.len();
                self.typing = Some(if input.typed.contains(&'\t') { ((k + if input.shift { n - 1 } else { 1 }) % n, String::new()) } else { (k, digits) });
            }
            (out.keys, out.typed) = (Vec::new(), Vec::new());
        }
        if !input.left_down {
            self.grab = None;
        }
        if let Some((ox, oy)) = self.grab {
            self.at = Some((input.mx - ox, input.my - oy));
        }
        let panel @ (x, y, ..) = self.panel(fw, fh);
        if !within(panel, input.mx, input.my) {
            // (A click elsewhere leaves the figure.)
            if input.left_pressed {
                self.typing = None;
            }
            return out;
        }
        // (Over the list, the wheel turns its pages.)
        if self.tab == Tab::Enemies && input.wheel != 0 {
            self.turn(-input.wheel, fh);
        }
        out.wheel = 0;
        if !input.left_pressed {
            return out;
        }
        out.left_pressed = false;
        self.typing = None;
        match hit {
            Some(ToolHit::Close) => self.open = false,
            Some(ToolHit::Switch(k)) => {
                match k {
                    0 => game.debug.instant_build = !game.debug.instant_build,
                    1 => game.debug.instant_garrison = !game.debug.instant_garrison,
                    2 => game.raids = !game.raids,
                    _ => game.debug.no_fog = !game.debug.no_fog,
                }
                game.debug.used = true;
            }
            Some(ToolHit::Rebuild) => self.rebuilt = Some(game.rebuild_all()),
            Some(ToolHit::Page(d)) => self.turn(d, fh),
            Some(ToolHit::Wave(wave)) => self.spawn(game, game.wave_as_due(wave), &format!("WAVE {wave}")),
            Some(ToolHit::Own) => self.spawn(game, RaidMix::of(self.own), "YOUR OWN WAVE"),
            Some(ToolHit::Figure(k)) => self.typing = Some((k, String::new())),
            Some(ToolHit::Side(side)) => self.side = side,
            Some(ToolHit::Tab(_)) => {}
            None => self.grab = Some((input.mx - x, input.my - y)),
        }
        out
    }

    /// A page of the default waves on (or back), round.
    fn turn(&mut self, by: i32, fh: i32) {
        let pages = Self::pages(Self::rows(fh)) as i32;
        self.page = (self.page as i32 + by).rem_euclid(pages) as usize;
    }

    /// Spawns a wave, and says what came of it.
    fn spawn(&mut self, game: &mut Game, mix: RaidMix, name: &str) {
        let from = if self.side == Side::Next { "WHERE THE NEXT WOULD".to_string() } else { format!("IN THE {}", self.side.name()) };
        self.note = match game.spawn_wave(mix, self.side) {
            Ok(n) => format!("{name}: {n} RISE {from}"),
            Err(why) => why.to_string(),
        };
    }

    /// Draws the window over the game's UI, the mouse at (mx, my).
    pub fn draw(&self, ui: &mut Frame, game: &Game, mx: i32, my: i32, now: f64) {
        if !self.open {
            return;
        }
        let (fw, fh) = (ui.w as i32, ui.h as i32);
        let panel @ (x, y, w, h) = self.panel(fw, fh);
        let on = |r: Rect| within(r, mx, my);
        let tone = |lit: bool| if lit { art::Tone::Lit } else { art::Tone::Plain };
        let (ink, dim) = (art::pal::TEXT, art::pal::TEXT_DIM);
        let button = |ui: &mut Frame, r @ (bx, by, bw, bh): Rect, name: &str, chosen: bool| {
            if chosen {
                art::chosen_box(ui, bx, by, bw, bh);
            } else {
                art::button_box(ui, bx, by, bw, bh, tone(on(r)));
            }
            text(ui, bx + (bw - text_width(name)) / 2, by + (bh - CHAR_H) / 2, name, ink);
        };
        if self.tab == Tab::Audio {
            self.sounds.draw(ui, mx, my, now);
        } else {
            art::panel_box(ui, x, y, w, h);
            let close @ (cx, cy, cw, ch) = close_spot(x, y, w);
            art::button_box(ui, cx, cy, cw, ch, tone(on(close)));
            art::glyph(ui, &art::CROSS, cx + (cw - 5) / 2, cy + (ch - 5) / 2, ink);
        }
        for ((tab, name), r) in TABS.into_iter().zip(Self::tabs(panel)) {
            button(ui, r, name, self.tab == tab);
        }
        match self.tab {
            Tab::Audio => {}
            Tab::Stats => {
                let names = x + PAD + Self::stats_names();
                for (k, (name, figure)) in STAT_NAMES.into_iter().zip(self.stats(game)).enumerate() {
                    let ry = y + PAD + STRIP + k as i32 * ROW + (ROW - CHAR_H) / 2;
                    text(ui, x + PAD, ry, name, dim);
                    text(ui, names, ry, &figure, ink);
                }
            }
            Tab::Commands => {
                let set = [game.debug.instant_build, game.debug.instant_garrison, game.raids, !game.debug.no_fog];
                for (k, (name, what)) in SWITCHES.into_iter().enumerate() {
                    let row @ (rx, ry, ..) = Self::switch(panel, k);
                    art::checkbox(ui, rx, ry, set[k], on(row));
                    text(ui, rx + 14, ry + (10 - CHAR_H) / 2, name, ink);
                    text(ui, rx + 14, ry + 11, what, dim);
                }
                let r @ (rx, ry, ..) = Self::rebuild(panel);
                button(ui, r, REBUILD.0, false);
                let done = self.rebuilt.map(|n| format!("{n} BUILDINGS PUT RIGHT"));
                text(ui, rx, ry + 13, done.as_deref().unwrap_or(REBUILD.1), if done.is_some() { ink } else { dim });
                let (line, colour) = if game.debug.used { (MARKED, art::pal::WARNING) } else { (UNMARKED, dim) };
                text(ui, x + PAD, y + PAD + STRIP + (SWITCHES.len() as i32 + 1) * SWITCH_ROW + 4, line, colour);
            }
            Tab::Enemies => {
                let n = Self::rows(fh);
                let p = self.enemies(panel, n);
                let mid = (TAB_H - CHAR_H) / 2;
                text(ui, x + PAD, p.top + mid, "DEFAULT WAVES", ink);
                for (k, arrow) in ["<", ">"].into_iter().enumerate() {
                    button(ui, p.arrows[k], arrow, false);
                }
                let page = format!("{}/{}", self.page + 1, Self::pages(n));
                let (left, right) = (p.arrows[0].0 + TAB_H, p.arrows[1].0);
                text(ui, left + (right - left - text_width(&page)) / 2, p.top + mid, &page, ink);
                let about = format!("THE DEAD ON THE MAP: {}", game.skeletons.len());
                text(ui, x + w - PAD - text_width(&about), p.top + mid, &about, if game.skeletons.is_empty() { dim } else { art::pal::WARNING });
                // The columns' heads; then each wave: its day, all it brings, and each kind.
                let figure = |ui: &mut Frame, col: usize, y: i32, s: &str, c: [u8; 3]| text(ui, p.figures + (col as i32 + 1) * p.figure - 4 - text_width(s), y, s, c);
                let head = p.top + 13 + (ROW - CHAR_H) / 2;
                text(ui, p.day, head, "DUE", dim);
                for (col, name) in ["ALL"].into_iter().chain(SHORT).enumerate() {
                    figure(ui, col, head, name, dim);
                }
                let today = game.clock.day();
                let row = |ui: &mut Frame, ry: i32, r: Rect, name: &str, due: Option<u32>, mix: &RaidMix| {
                    art::button_box(ui, r.0, r.1, r.2, r.3, tone(on(r)));
                    art::glyph(ui, &PLAY, r.0 + 2, r.1 + 2, ink);
                    text(ui, p.name, ry, name, ink);
                    // (A day gone by dimmed; the days to come in full.)
                    match due {
                        Some(day) => text(ui, p.day, ry, &day_name(day), if day < today { dim } else { ink }),
                        None => text(ui, p.day, ry, "NOW", dim),
                    }
                    figure(ui, 0, ry, &mix.total().to_string(), ink);
                };
                for k in 0..n {
                    let wave = (self.page * n + k) as u32 + 1;
                    if wave > WAVES {
                        break;
                    }
                    let (by, mix) = (p.list + k as i32 * ROW, game.wave_as_due(wave));
                    let ty = by + (BUTTON - CHAR_H) / 2;
                    row(ui, ty, (x + PAD, by, BUTTON, BUTTON), &format!("WAVE {wave}"), Some(game.raid_day(wave - 1)), &mix);
                    for (col, count) in mix.counts().into_iter().enumerate() {
                        let (s, c) = if count == 0 { ("-".to_string(), dim) } else { (count.to_string(), ink) };
                        figure(ui, col + 1, ty, &s, c);
                    }
                }
                // The player's own wave: a field for each kind.
                let ty = p.own + (FIELD_H - CHAR_H) / 2;
                row(ui, ty, (x + PAD, p.own + 1, BUTTON, BUTTON), "YOUR OWN", None, &RaidMix::of(self.own));
                for k in 0..7 {
                    let field @ (bx, by, bw, bh) = p.field(k);
                    let typed = self.typing.as_ref().filter(|t| t.0 == k).map(|t| format!("{}_", t.1));
                    art::slot_box(ui, bx, by, bw, bh, tone(typed.is_some() || on(field)));
                    let (s, c) = match typed {
                        Some(s) => (s, art::pal::ACCENT),
                        None => (self.own[k].to_string(), if self.own[k] > 0 { ink } else { dim }),
                    };
                    text(ui, bx + bw - 3 - text_width(&s), ty, &s, c);
                }
                text(ui, x + PAD, p.sides[0].1 + mid, "FROM", dim);
                for (side, r) in Side::ALL.into_iter().zip(p.sides) {
                    button(ui, r, side.name(), self.side == side);
                }
                let (line, colour) = if self.note.is_empty() { (HINT, dim) } else { (self.note.as_str(), ink) };
                text(ui, x + PAD, p.note, line, colour);
            }
        }
    }
}

/// Where ENEMIES' parts are (`Tools::enemies`): its top line and the page
/// arrows on it, the list's first row, the player's own wave's row, where
/// the figures' columns begin and how wide each is, where a wave's name and
/// its day are written, the sides' buttons, and the line at the bottom.
struct Parts {
    top: i32,
    arrows: [Rect; 2],
    list: i32,
    own: i32,
    figures: i32,
    figure: i32,
    name: i32,
    day: i32,
    sides: [Rect; 5],
    note: i32,
}

impl Parts {
    /// The field of the player's own wave's kind `k`: under that kind's column.
    fn field(&self, k: usize) -> Rect {
        (self.figures + (k as i32 + 1) * self.figure + 1, self.own, self.figure - 2, FIELD_H)
    }
}
