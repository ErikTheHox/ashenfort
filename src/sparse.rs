//! A tracked frame's texture (`Frame::marks`, 2026-12-07), brought up to
//! date by handing the graphics card only the squares drawn on since the
//! frame was last cleared and the squares cleared since it was last handed
//! over. A whole 4K layer is
//! 33 MB and takes 5 to 6 ms to hand over, and as long again to clear and
//! look through; the interface's layer is clear but for its panels, and the
//! same from one frame to the next but for a figure here and there.

use macroquad::prelude::*;

use ashenfort::render::{Frame, MARK};

#[derive(Default)]
pub struct Sparse {
    texture: Option<Texture2D>,
    size: (usize, usize),
    /// A square's pixels, row after row, while it is handed over.
    square: Vec<[u8; 4]>,
}

impl Sparse {
    /// Forgets the texture: the next `update` makes it anew, whole.
    pub fn forget(&mut self) {
        self.texture = None;
    }

    /// The texture, holding `frame`'s finer pixels. (A frame not tracked
    /// is handed over whole.)
    pub fn update(&mut self, frame: &mut Frame) -> &Texture2D {
        let (w, h) = (frame.pw(), frame.ph());
        if self.size != (w, h) || self.texture.is_none() {
            let t = Texture2D::from_rgba8(w as u16, h as u16, frame.bytes());
            t.set_filter(FilterMode::Nearest);
            (self.texture, self.size) = (Some(t), (w, h));
            frame.wiped.fill(0);
            return self.texture.as_ref().unwrap();
        }
        let texture = self.texture.as_ref().unwrap();
        if frame.marks.is_empty() {
            texture.update_from_bytes(w as u32, h as u32, frame.bytes());
            return texture;
        }
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let across = frame.squares().0;
        for k in (0..frame.marks.len()).filter(|&k| frame.marks[k] | frame.wiped[k] != 0) {
            let (x, y) = ((k % across) * MARK, (k / across) * MARK);
            let (wide, tall) = (MARK.min(w - x), MARK.min(h - y));
            self.square.clear();
            for row in y..y + tall {
                self.square.extend_from_slice(&frame.px[row * w + x..][..wide]);
            }
            ctx.texture_update_part(texture.raw_miniquad_id(), x as i32, y as i32, wide as i32, tall as i32, self.square.as_flattened());
        }
        // (Handed over: the next clearing's squares are added to none.)
        frame.wiped.fill(0);
        texture
    }
}
