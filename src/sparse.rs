//! A frame's texture, brought up to date by handing the graphics card only
//! what changed (2026-12-07). A tracked frame (`Frame::marks`) says which
//! squares were drawn on since it was last cleared and which were cleared
//! since it was last handed over; of those, the squares whose pixels are
//! not what the card has (`sent`) are handed over, each run of them along a
//! row in one piece. A whole 4K frame is 33 MB and takes 5 to 6 ms to hand
//! over, and as long again to clear and look through; the interface's layer
//! is clear but for its panels, and the same from one frame to the next but
//! for a figure here and there; kept (`render::kept`), the world's frame is
//! clear but for what moves.

use ashenfort::render::{Frame, MARK};
use macroquad::prelude::*;
use rayon::prelude::*;

#[derive(Default)]
pub struct Sparse {
    texture: Option<Texture2D>,
    size: (usize, usize),
    /// What the card has, while the frame is tracked.
    sent: Vec<[u8; 4]>,
    /// A run of squares' pixels, row after row, while it is handed over.
    run: Vec<[u8; 4]>,
    /// The squares handed over as part of a whole frame (most of it had
    /// changed: rain, snow), `sent` not brought up to date: handed over
    /// the next time they are drawn on or cleared, whatever `sent` says.
    stale: Vec<u8>,
}

/// A row of `sent`, to be written by the one core that has its square.
#[derive(Clone, Copy)]
struct Raw(*mut [u8; 4]);
unsafe impl Send for Raw {}
unsafe impl Sync for Raw {}
impl Raw {
    fn get(self) -> *mut [u8; 4] {
        self.0
    }
}

impl Sparse {
    /// The texture, holding `frame`'s finer pixels. (A frame not tracked
    /// is handed over whole.)
    pub fn update(&mut self, frame: &mut Frame) -> &Texture2D {
        let (w, h) = (frame.pw(), frame.ph());
        let tracked = !frame.marks.is_empty();
        if self.size != (w, h) || self.texture.is_none() || tracked == self.sent.is_empty() {
            let t = Texture2D::from_rgba8(w as u16, h as u16, frame.bytes());
            t.set_filter(FilterMode::Nearest);
            (self.texture, self.size) = (Some(t), (w, h));
            self.sent.clear();
            if tracked {
                self.sent.extend_from_slice(&frame.px);
            }
            self.stale = vec![0; frame.marks.len()];
            frame.wiped.fill(0);
            return self.texture.as_ref().unwrap();
        }
        let texture = self.texture.as_ref().unwrap();
        if !tracked {
            texture.update_from_bytes(w as u32, h as u32, frame.bytes());
            return texture;
        }
        // The squares drawn on or cleared whose pixels the card has not:
        // looked through, and kept, on every core (each its own rows of `sent`).
        let across = frame.squares().0;
        let touched: Vec<usize> = (0..frame.marks.len()).filter(|&k| frame.marks[k] | frame.wiped[k] != 0).collect();
        // (Most of it: all of it at once, not looked through.)
        if touched.len() * 2 > frame.marks.len() {
            texture.update_from_bytes(w as u32, h as u32, frame.bytes());
            for k in touched {
                self.stale[k] = 1;
            }
            frame.wiped.fill(0);
            return texture;
        }
        let (px, sent, stale) = (&frame.px, Raw(self.sent.as_mut_ptr()), &self.stale);
        let changed: Vec<usize> = touched
            .into_par_iter()
            .filter(|&k| {
                let (x, y) = ((k % across) * MARK, (k / across) * MARK);
                let (wide, tall) = (MARK.min(w - x), MARK.min(h - y));
                let mut differs = stale[k] != 0;
                for row in y..y + tall {
                    let new = &px[row * w + x..][..wide];
                    // (No other square has these pixels of `sent`.)
                    let old = unsafe { std::slice::from_raw_parts_mut(sent.get().add(row * w + x), wide) };
                    if new.as_flattened() != old.as_flattened() {
                        old.copy_from_slice(new);
                        differs = true;
                    }
                }
                differs
            })
            .collect();
        for &k in &changed {
            self.stale[k] = 0;
        }
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let mut k = 0;
        while k < changed.len() {
            // (A run of squares side by side in one row of them.)
            let mut n = 1;
            while k + n < changed.len() && changed[k + n] == changed[k] + n && changed[k + n] / across == changed[k] / across {
                n += 1;
            }
            let (x, y) = ((changed[k] % across) * MARK, (changed[k] / across) * MARK);
            let (wide, tall) = ((n * MARK).min(w - x), MARK.min(h - y));
            self.run.clear();
            for row in y..y + tall {
                self.run.extend_from_slice(&frame.px[row * w + x..][..wide]);
            }
            ctx.texture_update_part(texture.raw_miniquad_id(), x as i32, y as i32, wide as i32, tall as i32, self.run.as_flattened());
            k += n;
        }
        // (Handed over: the next clearing's squares are added to none.)
        frame.wiped.fill(0);
        texture
    }
}
