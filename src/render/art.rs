//! The UI's painted pieces: oak, iron and parchment, made with PixelLab
//! (`tools/pixellab.py`) and kept under `assets/ui/`. They are built into the
//! game, decoded once, cropped to what is painted, and drawn by slicing: a
//! panel's corners stay as they are while its edges and middle are tiled to
//! any size (`nine`).

use super::Frame;
use std::sync::OnceLock;

/// A decoded piece, cropped to its painted part.
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    px: Vec<[u8; 4]>,
}

impl Sprite {
    fn load(bytes: &[u8]) -> Sprite {
        let img = image::load_from_memory(bytes).expect("ui art decodes").to_rgba8();
        let (w, h) = (img.width() as i32, img.height() as i32);
        let at = |x: i32, y: i32| img.get_pixel(x as u32, y as u32).0;
        // The painted part: the box round every pixel that is not clear.
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if at(x, y)[3] > 0 {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        let px = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
        Sprite { w: x1 - x0, h: y1 - y0, px }
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }
}

macro_rules! piece {
    ($name:ident, $file:literal) => {
        pub fn $name() -> &'static Sprite {
            static S: OnceLock<Sprite> = OnceLock::new();
            S.get_or_init(|| Sprite::load(include_bytes!(concat!("../../assets/ui/", $file))))
        }
    };
}

// A window: an oak frame with round iron bolts at the corners, parchment within.
piece!(panel, "panel.png");
// A thin oak frame round parchment, for small notes.
piece!(frame, "frame.png");
// An oak plank with iron bands at its ends.
piece!(button, "button.png");
// A long oak beam with bolted iron bands near its ends.
piece!(bar, "bar.png");
// A square recess in dark wood, rimmed with iron.
piece!(slot, "slot.png");

/// How far in from each side a piece's corners reach (left/right, top/bottom).
pub const PANEL_EDGE: (i32, i32) = (16, 16);
pub const FRAME_EDGE: (i32, i32) = (9, 9);
pub const BUTTON_EDGE: (i32, i32) = (8, 5);
pub const BAR_EDGE: (i32, i32) = (16, 5);

/// How light a piece is drawn: as painted, lit up (pointed at), or pressed
/// in (darker).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Lit,
    Pressed,
}

/// One painted pixel over the frame, by its alpha.
#[inline]
fn paint(frame: &mut Frame, x: i32, y: i32, c: [u8; 4], tone: Tone) {
    if c[3] == 0 || x < 0 || y < 0 || x as usize >= frame.w || y as usize >= frame.h {
        return;
    }
    let shade = |v: u8| match tone {
        Tone::Plain => v as u32,
        Tone::Lit => (v as u32 * 5 / 4 + 10).min(255),
        Tone::Pressed => v as u32 * 3 / 4,
    };
    let a = c[3] as u32;
    let p = &mut frame.px[y as usize * frame.w + x as usize];
    for k in 0..3 {
        p[k] = ((p[k] as u32 * (255 - a) + shade(c[k]) * a) / 255) as u8;
    }
    p[3] = 255;
}

/// The piece as it is, its top left at (x, y).
pub fn blit(frame: &mut Frame, s: &Sprite, x: i32, y: i32) {
    for v in 0..s.h {
        for u in 0..s.w {
            paint(frame, x + u, y + v, s.at(u, v), Tone::Plain);
        }
    }
}

/// The piece fitted to `w` x `h`: its corners (`edge` in from each side) as
/// painted, its edges and middle tiled to fill the rest.
pub fn nine(frame: &mut Frame, s: &Sprite, x: i32, y: i32, w: i32, h: i32, edge: (i32, i32), tone: Tone) {
    let (ex, ey) = (edge.0.min(w / 2).min(s.w / 2), edge.1.min(h / 2).min(s.h / 2));
    // Which pixel of the piece falls at offset `d` of `len`, on a side `size`
    // long with corners `e`: the corners mapped as they are, the middle tiled.
    let src = |d: i32, len: i32, size: i32, e: i32| -> i32 {
        if d < e {
            d
        } else if d >= len - e {
            size - (len - d)
        } else {
            let mid = (size - 2 * e).max(1);
            e + (d - e) % mid
        }
    };
    for v in 0..h {
        let sv = src(v, h, s.h, ey);
        for u in 0..w {
            paint(frame, x + u, y + v, s.at(src(u, w, s.w, ex), sv), tone);
        }
    }
}

/// A window of parchment in an oak frame.
pub fn panel_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    nine(frame, panel(), x, y, w, h, PANEL_EDGE, Tone::Plain);
}

/// A small note: parchment in a thin oak frame.
pub fn note_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    nine(frame, self::frame(), x, y, w, h, FRAME_EDGE, Tone::Plain);
}

/// A plank button, lit when pointed at, darker when pressed or chosen.
pub fn button_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone) {
    nine(frame, button(), x, y, w, h, BUTTON_EDGE, tone);
}

/// A beam `w` long, at its own height, centred on `y`.
pub fn beam(frame: &mut Frame, x: i32, y: i32, w: i32) {
    let s = bar();
    nine(frame, s, x, y - s.h / 2, w, s.h, BAR_EDGE, Tone::Plain);
}

/// The iron-rimmed recess, fitted to `w` x `h`.
pub fn slot_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone) {
    nine(frame, slot(), x, y, w, h, (6, 6), tone);
}
