//! A scrollbar for a list (the key list, by rows) or a card (a pinned
//! card, by pixels) taller than the room it has (the owner, 2026-11-23): a
//! groove at its right with a gold thumb, as long as the
//! share in view and drawn as the slider's knob. The thumb is dragged, a
//! press on the groove moves a page; the wheel is the caller's.

use crate::render::art::{self, pal};
use crate::render::Frame;

/// A scrollbar's width: the groove's rim and a thumb as wide as a slider's knob.
pub const W: i32 = 9;
/// The shortest a thumb is.
const MIN: i32 = 9;

/// What is under the mouse on a scrollbar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    /// The thumb, so far below its top.
    Thumb(i32),
    /// The groove above (false) or below (true) the thumb: a page up or down.
    Page(bool),
}

/// A scrollbar `h` high at `x`, `y`: `shown` of `total` rows (or pixels)
/// in view, from `first` on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bar {
    pub x: i32,
    pub y: i32,
    pub h: i32,
    pub first: usize,
    pub shown: usize,
    pub total: usize,
}

impl Bar {
    /// The furthest `first` goes: the last rows in view.
    pub fn last(&self) -> usize {
        self.total.saturating_sub(self.shown)
    }

    /// How far the thumb moves inside the groove's rim, and its length.
    fn travel(&self) -> (i32, i32) {
        let inner = self.h - 2;
        let long = if self.total == 0 { inner } else { (inner as i64 * self.shown as i64 / self.total as i64) as i32 };
        let long = long.clamp(MIN.min(inner), inner);
        (inner - long, long)
    }

    /// The thumb's box.
    pub fn thumb(&self) -> (i32, i32, i32, i32) {
        let (free, long) = self.travel();
        let last = self.last();
        let down = if last == 0 { 0 } else { (free as i64 * self.first.min(last) as i64 / last as i64) as i32 };
        (self.x + 1, self.y + 1 + down, W - 2, long)
    }

    /// The first in view with the thumb dragged to `top`; while it has not
    /// moved, the first as it is (a press on the thumb moves nothing).
    pub fn dragged(&self, top: i32) -> usize {
        let (free, _) = self.travel();
        if free <= 0 || top == self.thumb().1 {
            return self.first.min(self.last());
        }
        let down = (top - self.y - 1).clamp(0, free) as i64;
        ((down * self.last() as i64 + free as i64 / 2) / free as i64) as usize
    }

    /// The first in view a page further up or down.
    pub fn paged(&self, down: bool) -> usize {
        if down { (self.first + self.shown).min(self.last()) } else { self.first.saturating_sub(self.shown) }
    }

    /// The thumb or the groove at `(mx, my)`.
    pub fn hit(&self, mx: i32, my: i32) -> Option<Hit> {
        if mx < self.x || mx >= self.x + W || my < self.y || my >= self.y + self.h {
            return None;
        }
        let (_, ty, _, long) = self.thumb();
        Some(if my < ty {
            Hit::Page(false)
        } else if my >= ty + long {
            Hit::Page(true)
        } else {
            Hit::Thumb(my - ty)
        })
    }

    /// The groove, and the thumb in it: gold, lighter when pointed at or held.
    pub fn draw(&self, frame: &mut Frame, lit: bool) {
        art::slot_box(frame, self.x, self.y, W, self.h, art::Tone::Plain);
        let (x, y, w, h) = self.thumb();
        let shade = [0x9A, 0x66, 0x38];
        frame.rect(x, y, w, h, if lit { pal::TRIM_LIGHT } else { pal::TRIM });
        frame.rect(x + 1, y + 1, w - 2, 1, pal::TRIM_LIGHT);
        frame.rect(x + 1, y + h - 2, w - 2, 1, shade);
        frame.outline(x, y, w, h, pal::EDGE);
        // A grip of three lines across its middle.
        for k in [-2, 0, 2] {
            frame.rect(x + 2, y + h / 2 + k, w - 4, 1, shade);
        }
    }
}
