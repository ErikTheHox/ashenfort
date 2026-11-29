//! The sound list (the owner, 2026-11-23; F8): a debug window of what is
//! heard, to find the sounds that are wrong and name them. HEARD: the
//! sounds locked, kept at the top; then what goes on sounding - the beds
//! that are heard and the tune; then the sounds started, the newest first,
//! one played again and again on one row. ALL: every sound file there is, a
//! page at a time. Each row: a lock, a button that plays the file as it is
//! (full, in the middle, unvaried - the window does that, `asks`), the
//! file's name, what it is played as, how loud, how often and how long ago.
//! The rows hold still while the mouse is over the window. The window owns
//! it, not the game: it lasts from game to game. Since 2026-11-29 it is the
//! AUDIO tab of the debug tools' window (`ui::tools`), which keeps its
//! tabs in the room left at the top (`SoundList::strip`).

use super::*;
use crate::render::font::width_as_is;
use std::collections::VecDeque;

/// What a sound is played as: an effect of what happens, the town's life
/// (work, carts, animals), a bed (forest, river, rain, the crowd), a tune.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voice {
    Effect,
    Town,
    Bed,
    Music,
}

impl Voice {
    fn name(self) -> &'static str {
        match self {
            Voice::Effect => "EFFECT",
            Voice::Town => "TOWN",
            Voice::Bed => "BED",
            Voice::Music => "MUSIC",
        }
    }
}

/// A sound as the window played it: the file, how loud (decibels) and for
/// how many seconds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Played {
    pub name: &'static str,
    pub voice: Voice,
    pub db: f32,
    pub secs: f32,
}

/// What is under the mouse on the sound list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundHit {
    Close,
    /// HEARD (false) or ALL (true).
    Tab(bool),
    Lock(&'static str),
    Play(&'static str),
    /// A page back or on, of ALL.
    Page(i32),
}

/// A row as shown: the file, what it is played as, how loud (not a tune),
/// how many times on end, when it last started, and whether it sounds now.
#[derive(Clone, Copy)]
struct Row {
    name: &'static str,
    voice: Voice,
    db: Option<f32>,
    times: u32,
    at: Option<f64>,
    live: bool,
}

/// Sounds started that are kept.
const HISTORY: usize = 40;
const PAD: i32 = 9;
const ROW: i32 = 10;
const HEAD: i32 = 15;
const BUTTON: i32 = 9;
const TAB: (i32, i32) = (34, 11);
const LOCK: [&str; 5] = [".###.", "#...#", "#####", "#####", "#####"];
const PLAY: [&str; 5] = ["#....", "###..", "#####", "###..", "#...."];

#[derive(Default)]
pub struct SoundList {
    pub open: bool,
    /// ALL, not HEARD; and its page.
    pub all: bool,
    page: usize,
    /// Every sound file, and what it is played as.
    files: Vec<(&'static str, Voice)>,
    /// The sounds started, the newest first: each, how many times on end,
    /// and when last.
    heard: VecDeque<(Played, u32, f64)>,
    /// What goes on sounding: the beds heard and the tune (the window says, each frame).
    pub playing: Vec<Played>,
    pub locked: Vec<&'static str>,
    /// Files whose play button was pressed, for the window to play.
    pub asks: Vec<&'static str>,
    /// The rows as they stood when the mouse came over the list.
    still: Option<Vec<Row>>,
    /// Where it was dragged to, and where it is held while dragged.
    pub(crate) at: Option<(i32, i32)>,
    grab: Option<(i32, i32)>,
    /// Room left at its top, above its own tabs, for the debug tools' tabs:
    /// it is their AUDIO tab (`ui::tools`).
    pub strip: i32,
}

impl SoundList {
    pub fn new(files: Vec<(&'static str, Voice)>) -> SoundList {
        SoundList { files, ..Default::default() }
    }

    /// A sound started at `now` (seconds): a row of its own, or one more of
    /// the newest row's.
    pub fn heard(&mut self, p: Played, now: f64) {
        match self.heard.front_mut() {
            Some((last, times, at)) if last.name == p.name => (*last, *times, *at) = (p, *times + 1, now),
            _ => {
                self.heard.push_front((p, 1, now));
                self.heard.truncate(HISTORY);
            }
        }
    }

    /// A file's row: as it goes on sounding, else as it was last heard, else bare.
    fn row(&self, name: &'static str, voice: Voice, now: f64) -> Row {
        if let Some(p) = self.playing.iter().find(|p| p.name == name) {
            return Row { name, voice: p.voice, db: (p.voice != Voice::Music).then_some(p.db), times: 1, at: None, live: true };
        }
        match self.heard.iter().find(|(p, ..)| p.name == name) {
            Some(&(p, times, at)) => Row { name, voice: p.voice, db: Some(p.db), times, at: Some(at), live: now < at + p.secs as f64 },
            None => Row { name, voice, db: None, times: 1, at: None, live: false },
        }
    }

    /// The rows, `n` at most. HEARD: the locked, what goes on sounding, the
    /// sounds started (the newest first). ALL: a page of every file.
    fn rows(&self, n: usize, now: f64) -> Vec<Row> {
        let voice_of = |name: &str| self.files.iter().find(|f| f.0 == name).map_or(Voice::Effect, |f| f.1);
        if self.all {
            return self.files.iter().skip(self.page * n).take(n).map(|&(name, voice)| self.row(name, voice, now)).collect();
        }
        let mut rows: Vec<Row> = self.locked.iter().map(|&name| self.row(name, voice_of(name), now)).collect();
        let free = |name: &str| !self.locked.contains(&name);
        rows.extend(self.playing.iter().filter(|p| free(p.name)).map(|p| self.row(p.name, p.voice, now)));
        rows.extend(self.heard.iter().filter(|(p, ..)| free(p.name)).map(|&(p, times, at)| Row { name: p.name, voice: p.voice, db: Some(p.db), times, at: Some(at), live: now < at + p.secs as f64 }));
        rows.truncate(n);
        rows
    }

    /// The columns' widths: the names, what they are played as, how loud, how often and when.
    fn columns(&self) -> [i32; 4] {
        let names = self.files.iter().map(|f| width_as_is(f.0)).max().unwrap_or(0).max(60);
        [names + 6, text_width("EFFECT") + 6, text_width("-36 DB") + 6, text_width("X99 59 MIN")]
    }

    /// The window (x, y, w, h) and how many rows it has, by the screen's height.
    fn panel(&self, fw: i32, fh: i32) -> ((i32, i32, i32, i32), usize) {
        let w = 2 * PAD + 2 * (BUTTON + 2) + 2 + self.columns().iter().sum::<i32>();
        // (Three quarters of the screen's height under the top bar, at most.)
        let n = (((fh - TOP_BAR) * 3 / 4 - 2 * PAD - HEAD - self.strip) / ROW).clamp(6, 18);
        let h = 2 * PAD + HEAD + n * ROW + self.strip;
        let (x, y) = on_screen(self.at.unwrap_or((fw - w - 2, RIGHT_TOP)), w, h, fw, fh);
        ((x, y, w, h), n as usize)
    }

    /// Where the window is (x, y, w, h).
    pub fn rect(&self, fw: i32, fh: i32) -> (i32, i32, i32, i32) {
        self.panel(fw, fh).0
    }

    /// The pages of ALL, `n` rows to a page.
    fn pages(&self, n: usize) -> usize {
        self.files.len().div_ceil(n.max(1)).max(1)
    }

    /// The two tabs, and the two page arrows of ALL.
    fn heads(&self, (x, y, ..): (i32, i32, i32, i32)) -> [(i32, i32, i32, i32); 4] {
        let (tx, ty) = (x + PAD, y + PAD - 2 + self.strip);
        let ax = tx + 2 * (TAB.0 + 2) + 6;
        [(tx, ty, TAB.0, TAB.1), (tx + TAB.0 + 2, ty, TAB.0, TAB.1), (ax, ty, TAB.1, TAB.1), (ax + TAB.1 + text_width("99/99") + 8, ty, TAB.1, TAB.1)]
    }

    /// Row `k`'s lock and play buttons.
    fn buttons(&self, (x, y, ..): (i32, i32, i32, i32), k: usize) -> [(i32, i32, i32, i32); 2] {
        let ry = y + PAD + HEAD + self.strip + k as i32 * ROW;
        [(x + PAD, ry, BUTTON, BUTTON), (x + PAD + BUTTON + 2, ry, BUTTON, BUTTON)]
    }

    /// What is under the mouse, with the list `now`.
    pub fn hit(&self, fw: i32, fh: i32, mx: i32, my: i32, now: f64) -> Option<SoundHit> {
        let (panel, n) = self.panel(fw, fh);
        let on = |(x, y, w, h): (i32, i32, i32, i32)| (x..x + w).contains(&mx) && (y..y + h).contains(&my);
        if on(close_spot(panel.0, panel.1, panel.2)) {
            return Some(SoundHit::Close);
        }
        let heads = self.heads(panel);
        if let Some(k) = (0..2).find(|&k| on(heads[k])) {
            return Some(SoundHit::Tab(k == 1));
        }
        if let (true, Some(k)) = (self.all, (2..4).find(|&k| on(heads[k]))) {
            return Some(SoundHit::Page(if k == 2 { -1 } else { 1 }));
        }
        let rows = self.still.clone().unwrap_or_else(|| self.rows(n, now));
        rows.iter().enumerate().find_map(|(k, r)| {
            let [lock, play] = self.buttons(panel, k);
            if on(lock) {
                Some(SoundHit::Lock(r.name))
            } else if on(play) && r.voice != Voice::Music {
                Some(SoundHit::Play(r.name))
            } else {
                None
            }
        })
    }

    /// Where `hit` is, to press it (for tests).
    pub fn spot(&self, fw: i32, fh: i32, hit: SoundHit, now: f64) -> Option<(i32, i32)> {
        let (panel, n) = self.panel(fw, fh);
        let mid = |(x, y, w, h): (i32, i32, i32, i32)| (x + w / 2, y + h / 2);
        let row = |name: &str| self.still.clone().unwrap_or_else(|| self.rows(n, now)).iter().position(|r| r.name == name);
        match hit {
            SoundHit::Close => Some(mid(close_spot(panel.0, panel.1, panel.2))),
            SoundHit::Tab(all) => Some(mid(self.heads(panel)[all as usize])),
            SoundHit::Page(d) => Some(mid(self.heads(panel)[if d < 0 { 2 } else { 3 }])),
            SoundHit::Lock(name) => row(name).map(|k| mid(self.buttons(panel, k)[0])),
            SoundHit::Play(name) => row(name).map(|k| mid(self.buttons(panel, k)[1])),
        }
    }

    /// The names in the rows, top to bottom (for tests).
    pub fn names(&self, fw: i32, fh: i32, now: f64) -> Vec<&'static str> {
        self.still.clone().unwrap_or_else(|| self.rows(self.panel(fw, fh).1, now)).iter().map(|r| r.name).collect()
    }

    /// The mouse on the list: a press on it does what is pressed, or takes
    /// hold of the window to drag it, and goes no further - the input for
    /// the game is the one given back. Over the list its rows hold still.
    pub fn take(&mut self, input: &Input, fw: i32, fh: i32, now: f64) -> Input {
        if !self.open {
            (self.still, self.grab) = (None, None);
            return input.clone();
        }
        if !input.left_down {
            self.grab = None;
        }
        if let Some((ox, oy)) = self.grab {
            self.at = Some((input.mx - ox, input.my - oy));
        }
        let ((x, y, w, h), n) = self.panel(fw, fh);
        let over = (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my);
        if !over {
            self.still = None;
            return input.clone();
        }
        if self.still.is_none() {
            self.still = Some(self.rows(n, now));
        }
        if !input.left_pressed {
            return Input { wheel: 0, ..input.clone() };
        }
        match self.hit(fw, fh, input.mx, input.my, now) {
            Some(SoundHit::Close) => self.open = false,
            Some(SoundHit::Tab(all)) => (self.all, self.still) = (all, None),
            Some(SoundHit::Page(d)) => {
                let pages = self.pages(n) as i32;
                (self.page, self.still) = ((self.page as i32 + d).rem_euclid(pages) as usize, None);
            }
            Some(SoundHit::Lock(name)) => match self.locked.iter().position(|&l| l == name) {
                Some(k) => _ = self.locked.remove(k),
                None => self.locked.push(name),
            },
            Some(SoundHit::Play(name)) => self.asks.push(name),
            None => self.grab = Some((input.mx - x, input.my - y)),
        }
        Input { left_pressed: false, wheel: 0, ..input.clone() }
    }

    /// Draws the list over the game's UI, the mouse at (mx, my).
    pub fn draw(&self, ui: &mut Frame, mx: i32, my: i32, now: f64) {
        if !self.open {
            return;
        }
        let (panel @ (x, y, w, h), n) = self.panel(ui.w as i32, ui.h as i32);
        let on = |(x, y, w, h): (i32, i32, i32, i32)| (x..x + w).contains(&mx) && (y..y + h).contains(&my);
        let tone = |lit: bool| if lit { art::Tone::Lit } else { art::Tone::Plain };
        let (ink, dim) = (art::pal::TEXT, art::pal::TEXT_DIM);
        art::panel_box(ui, x, y, w, h);
        let heads = self.heads(panel);
        for (k, name) in ["HEARD", "ALL"].into_iter().enumerate() {
            let (bx, by, bw, bh) = heads[k];
            if self.all == (k == 1) {
                art::chosen_box(ui, bx, by, bw, bh);
            } else {
                art::button_box(ui, bx, by, bw, bh, tone(on(heads[k])));
            }
            text(ui, bx + (bw - text_width(name)) / 2, by + (bh - CHAR_H) / 2, name, ink);
        }
        if self.all {
            for (k, arrow) in ["<", ">"].into_iter().enumerate() {
                let (bx, by, bw, bh) = heads[2 + k];
                art::button_box(ui, bx, by, bw, bh, tone(on(heads[2 + k])));
                text(ui, bx + (bw - text_width(arrow)) / 2, by + (bh - CHAR_H) / 2, arrow, ink);
            }
            let page = format!("{}/{}", self.page + 1, self.pages(n));
            let (left, right) = (heads[2].0 + heads[2].2, heads[3].0);
            text(ui, left + (right - left - text_width(&page)) / 2, heads[2].1 + (TAB.1 - CHAR_H) / 2, &page, ink);
        }
        let close @ (cx, cy, cw, ch) = close_spot(x, y, w);
        art::button_box(ui, cx, cy, cw, ch, tone(on(close)));
        art::glyph(ui, &art::CROSS, cx + (cw - 5) / 2, cy + (ch - 5) / 2, ink);

        let rows = self.still.clone().unwrap_or_else(|| self.rows(n, now));
        if rows.is_empty() {
            text(ui, x + PAD, y + PAD + HEAD + self.strip, "NOTHING HEARD YET", dim);
        }
        let cols = self.columns();
        for (k, r) in rows.iter().enumerate() {
            let [lock @ (lx, ly, ..), play @ (px, py, ..)] = self.buttons(panel, k);
            if self.locked.contains(&r.name) {
                art::chosen_box(ui, lx, ly, BUTTON, BUTTON);
            } else {
                art::button_box(ui, lx, ly, BUTTON, BUTTON, tone(on(lock)));
            }
            art::glyph(ui, &LOCK, lx + 2, ly + 2, ink);
            if r.voice != Voice::Music {
                art::button_box(ui, px, py, BUTTON, BUTTON, tone(on(play)));
                art::glyph(ui, &PLAY, px + 2, py + 2, ink);
            }
            // (What sounds now in full ink, what is over dimmed.)
            let c = if r.live { ink } else { dim };
            let (mut tx, ty) = (px + BUTTON + 4, ly + (BUTTON - CHAR_H) / 2);
            text_as_is(ui, tx, ty, r.name, c);
            tx += cols[0];
            text(ui, tx, ty, r.voice.name(), c);
            tx += cols[1];
            if let Some(db) = r.db {
                text(ui, tx, ty, &format!("{db:.0} DB"), c);
            }
            tx += cols[2];
            let ago = match r.at {
                _ if r.live => "NOW".to_string(),
                Some(at) if now - at < 100.0 => format!("{:.0} SEC", (now - at).max(0.0)),
                Some(at) => format!("{:.0} MIN", (now - at) / 60.0),
                None => String::new(),
            };
            let times = if r.times > 1 { format!("X{} ", r.times) } else { String::new() };
            text(ui, tx, ty, &format!("{times}{ago}"), c);
        }
    }
}
