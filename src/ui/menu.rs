//! The menus outside the game's own panels: the title menu, the loading
//! screen, and (later) the Esc menu with settings and key bindings. A menu is
//! a panel of plank buttons under a title, drawn into the UI layer; `hit`
//! says which button is under the mouse.

use crate::render::font::{text, text_width, CHAR_H, LINE};
use crate::render::{art, Frame};

const PAD: i32 = 14;
const PLANK_H: i32 = 15;
const GAP: i32 = 4;
const WIDE: i32 = 150;
/// Labels on the planks, and on planks that cannot be pressed now.
const INK: [u8; 3] = [222, 214, 196];
const DIM: [u8; 3] = [130, 122, 108];
/// Writing on the paper: the title, and the line under it.
const PAPER_INK: [u8; 3] = [46, 32, 22];
const PAPER_DIM: [u8; 3] = [104, 80, 56];

/// A menu: its title, a line under it, and its buttons, each a label and
/// whether it can be pressed now.
pub struct Menu {
    pub title: String,
    pub note: String,
    pub items: Vec<(String, bool)>,
}

impl Menu {
    /// Where its panel stands in a frame `w` x `h`, and each button's place.
    fn layout(&self, w: i32, h: i32) -> ((i32, i32, i32, i32), Vec<(i32, i32, i32, i32)>) {
        let pw = WIDE.max(text_width(&self.note) + 12).max(text_width(&self.title)) + 2 * PAD;
        let ph = PAD * 2 + LINE * 2 + GAP + self.items.len() as i32 * (PLANK_H + GAP);
        let (px, py) = ((w - pw) / 2, (h - ph) / 2);
        let first = py + PAD + LINE * 2 + GAP;
        let buttons = (0..self.items.len() as i32).map(|k| ((w - WIDE) / 2, first + k * (PLANK_H + GAP), WIDE, PLANK_H)).collect();
        ((px, py, pw, ph), buttons)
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
        text(frame, px + (pw - text_width(&self.title)) / 2, py + PAD, &self.title, PAPER_INK);
        text(frame, px + (pw - text_width(&self.note)) / 2, py + PAD + LINE, &self.note, PAPER_DIM);
        for (k, &(x, y, w, h)) in buttons.iter().enumerate() {
            let (label, live) = &self.items[k];
            let tone = if over == Some(k) && *live { art::Tone::Lit } else { art::Tone::Plain };
            art::button_box(frame, x, y, w, h, tone);
            text(frame, x + (w - text_width(label)) / 2, y + (h - CHAR_H) / 2, label, if *live { INK } else { DIM });
        }
    }
}

/// The title menu's buttons, by place.
pub const NEW_GAME: usize = 1;
pub const QUIT: usize = 5;

/// The title menu. (Continue, Load, Settings and Key bindings come with
/// saving and the Esc menu.)
pub fn title_menu() -> Menu {
    let items = [("CONTINUE", false), ("NEW GAME", true), ("LOAD", false), ("SETTINGS", false), ("KEY BINDINGS", false), ("QUIT", true)];
    Menu { title: "FINAL DEFENSE".to_string(), note: "THE END OF THE WORLD, AND A TOWN".to_string(), items: items.iter().map(|&(l, live)| (l.to_string(), live)).collect() }
}

/// The loading screen: what is being made and a bar as full as the work
/// done (0 to 1), in the middle of the frame.
pub fn draw_loading(frame: &mut Frame, done: f32, what: &str) {
    let (w, h) = (frame.w as i32, frame.h as i32);
    let (pw, ph) = (WIDE + 2 * PAD + 40, PAD * 2 + LINE * 3 + PLANK_H);
    let (px, py) = ((w - pw) / 2, (h - ph) / 2);
    art::panel_box(frame, px, py, pw, ph);
    let title = "FINAL DEFENSE";
    text(frame, px + (pw - text_width(title)) / 2, py + PAD, title, PAPER_INK);
    text(frame, px + (pw - text_width(what)) / 2, py + PAD + LINE + 2, what, PAPER_DIM);
    let (bx, by, bw) = (px + PAD, py + PAD + LINE * 2 + 6, pw - 2 * PAD);
    art::slot_box(frame, bx, by, bw, PLANK_H - 4, art::Tone::Plain);
    let fill = ((bw - 4) as f32 * done.clamp(0.0, 1.0)) as i32;
    frame.rect(bx + 2, by + 2, fill, PLANK_H - 8, [196, 150, 72]);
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
