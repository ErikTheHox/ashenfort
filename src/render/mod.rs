//! CPU renderer: composes the visible part of the world into a small framebuffer.

pub mod art;
pub mod figure;
pub mod font;
mod font_atlas;
mod font_glyphs;
mod bubbles;
pub mod fog;
pub mod kept;
mod herd;
mod life;
pub mod light;
pub mod palette;
mod particles;
pub mod pictures;

use crate::peaks;
use crate::config::{ZOOMS, PASS_SHARE, HORSES_PER_MINE, NODE_REACH, SULPHUR_PIT, OLD_RUT, RUT_SHOW, ROCK_WORN_DARK, WEAR_DIRT, WEAR_PACKED, WEAR_TRAMPLED};
use crate::rng::{hash01, hash2, smoothstep, tile_noise};
use crate::sim::building::{Kind, Labour, Pose, Thing, NONE};
use crate::sim::npc::{Cargo, State};
use crate::sim::Game;
use crate::sim::sweep::Task;
use crate::world::*;
use figure::{Act, Figure, Kit};
use palette::{Pal, Rgb};
use rayon::prelude::*;

/// Alpha value marking a pixel that glows on its own and ignores darkness.
pub(crate) const EMISSIVE: u8 = 254;
/// A pixel drawn after the fog of war while the window fogs the frame
/// (`Renderer::gpu_fog`, `Frame::after`): the window's shader leaves it as
/// it is. The light pass has turned every `EMISSIVE` to 255 by then, so the
/// same value marks nothing else.
pub const AFTER_FOG: u8 = 254;

pub struct Frame {
    /// Size in the pixels drawing counts in.
    pub w: usize,
    pub h: usize,
    /// Each of those pixels is a `detail` x `detail` block of finer ones, so
    /// pieces with more to show (the goods icons) can be drawn finer than the
    /// rest. 1 for the world; the UI's layer has 2.
    pub detail: usize,
    /// The finer pixels, `w * detail` by `h * detail`, row-major.
    pub px: Vec<[u8; 4]>,
    /// What may be drawn on (x0, y0, x1, y1, in pixels): the whole frame
    /// but inside `clipped`.
    clip: (i32, i32, i32, i32),
    /// The painted world is shown through it (`Renderer::painted`): a pixel
    /// with no alpha is a hole onto the painting under the frame, its colour
    /// the light falling there. What is blended onto a hole is drawn as
    /// see-through as it was blended (smoke over the painted ground), not
    /// mixed into that light.
    pub hollow: bool,
    /// Hollow, the light under each pixel blended onto a hole (`blend`),
    /// its alpha 1 where there is one (`clear_under` empties it): what the
    /// painting under smoke is lit by. Before 2026-12-06 the window took
    /// the light of the hole to its left - often a building's shadow, so a
    /// fading puff left a streak of shadow (the owner: "Smoke has some
    /// artifacts in the end of it , it goes into shadow like looking").
    pub under: Vec<[u8; 4]>,
    /// The fog of war is the window's to draw (`Renderer::gpu_fog`), and
    /// what is drawn now comes after it - the war map, the speech bubbles,
    /// the interface's marks on the world: a solid pixel drawn is marked
    /// `AFTER_FOG`, so the window does not fog it. What is blended over a
    /// pixel not marked yet is laid over it fogged here first (`fog`).
    pub after: bool,
    /// The sight squares over the view while the window fogs the frame
    /// (`fog::FogAt`): a pixel blended onto after the fog is fogged first,
    /// as `fog::fog_pass` would have.
    pub fog: Option<Box<fog::FogAt>>,
    /// Which squares of `MARK` finer pixels a side have been drawn on since
    /// the last `clear` (1), a row of squares after another - while it is
    /// tracked (`track`: the window's layers, since 2026-12-07); empty
    /// while not. A layer mostly clear - the interface, what moves in the
    /// painted world - is then cleared only where it was drawn on, and the
    /// window hands the graphics card only those squares and the ones
    /// cleared (`wiped`): a 4K layer is 33 MB, and to touch all of it once
    /// takes a millisecond and a half.
    pub marks: Vec<u8>,
    pub wiped: Vec<u8>,
}

/// A square of a tracked frame's marks (`Frame::marks`), in finer pixels.
pub const MARK: usize = 64;

impl Frame {
    pub fn new(w: usize, h: usize) -> Frame {
        Frame { w, h, detail: 1, px: vec![[0, 0, 0, 255]; w * h], clip: (0, 0, w as i32, h as i32), hollow: false, under: Vec::new(), after: false, fog: None, marks: Vec::new(), wiped: Vec::new() }
    }

    /// No light kept under any pixel (`under`): sized to the frame while
    /// hollow, empty while not.
    pub fn clear_under(&mut self) {
        let n = if self.hollow && self.detail == 1 { self.w * self.h } else { 0 };
        if self.under.len() == n && n > 0 {
            // (On every core: a frame one screen pixel to a pixel is big.)
            self.under.par_chunks_mut(self.w).with_min_len(rows_at_once(self.w)).for_each(|row| row.fill([0; 4]));
        } else {
            self.under.clear();
            self.under.resize(n, [0; 4]);
        }
    }

    /// A clear layer to draw over another frame, `detail` finer pixels to a pixel.
    pub fn layer(w: usize, h: usize, detail: usize) -> Frame {
        Frame { w, h, detail, px: vec![[0; 4]; w * h * detail * detail], clip: (0, 0, w as i32, h as i32), hollow: false, under: Vec::new(), after: false, fog: None, marks: Vec::new(), wiped: Vec::new() }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        if w != self.w || h != self.h {
            let (hollow, tracked) = (self.hollow, !self.marks.is_empty());
            *self = if self.detail == 1 { Frame::new(w, h) } else { Frame::layer(w, h, self.detail) };
            self.hollow = hollow;
            if tracked {
                self.track();
            }
        }
    }

    /// How many squares of marks across and down (`marks`).
    pub fn squares(&self) -> (usize, usize) {
        (self.pw().div_ceil(MARK), self.ph().div_ceil(MARK))
    }

    /// From now on what is drawn on is marked (`marks`); it begins clear,
    /// all of it marked as cleared. Nothing, if it is tracked already.
    pub fn track(&mut self) {
        if self.marks.is_empty() {
            let (across, down) = self.squares();
            self.px.fill([0; 4]);
            self.marks = vec![0; across * down];
            self.wiped = vec![1; across * down];
        }
    }

    /// No longer tracked.
    pub fn untrack(&mut self) {
        self.marks = Vec::new();
        self.wiped = Vec::new();
    }

    /// The finer pixel (fx, fy) is drawn on.
    #[inline]
    fn mark(&mut self, fx: usize, fy: usize) {
        if !self.marks.is_empty() {
            let across = self.pw().div_ceil(MARK);
            self.marks[(fy / MARK) * across + fx / MARK] = 1;
        }
    }

    /// All of it is drawn on: by something that writes its pixels itself.
    pub fn mark_all(&mut self) {
        self.marks.fill(1);
    }

    /// Clears a layer: tracked, only the squares drawn on since the last
    /// time - `wiped` says which they were, `marks` begins empty again.
    pub fn clear(&mut self) {
        // (Most of it drawn on - rain, snow: all of it, on every core.)
        if self.marks.iter().filter(|&&m| m != 0).count() * 2 > self.marks.len() {
            self.marks.fill(0);
            self.wiped.fill(1);
        } else if !self.marks.is_empty() {
            let (pw, ph, across) = (self.pw(), self.ph(), self.pw().div_ceil(MARK));
            for k in (0..self.marks.len()).filter(|&k| self.marks[k] != 0) {
                let (x, y) = ((k % across) * MARK, (k / across) * MARK);
                for row in y..(y + MARK).min(ph) {
                    self.px[row * pw + x..row * pw + (x + MARK).min(pw)].fill([0; 4]);
                }
            }
            // (Added to those the window has not been handed yet.)
            for (wiped, mark) in self.wiped.iter_mut().zip(&mut self.marks) {
                *wiped |= std::mem::take(mark);
            }
            return;
        }
        // (On every core: a 4K screen's layer is 33 MB.)
        let row = self.pw().max(1);
        self.px.par_chunks_mut(row).with_min_len(rows_at_once(row)).for_each(|row| row.fill([0; 4]));
    }

    /// Size in finer pixels.
    pub fn pw(&self) -> usize {
        self.w * self.detail
    }

    pub fn ph(&self) -> usize {
        self.h * self.detail
    }

    /// RGBA8 bytes, row-major, ready for a texture upload or a PNG.
    pub fn bytes(&self) -> &[u8] {
        self.px.as_flattened()
    }

    /// Draws with `draw`, nothing it draws landing outside (x, y, w, h):
    /// a part of a panel too tall for the screen.
    pub fn clipped(&mut self, (x, y, w, h): (i32, i32, i32, i32), draw: impl FnOnce(&mut Frame)) {
        let whole = self.clip;
        self.clip = (x.max(whole.0), y.max(whole.1), (x + w).min(whole.2), (y + h).min(whole.3));
        draw(self);
        self.clip = whole;
    }

    /// Each finer pixel of the pixel at (x, y), if it is on the frame.
    #[inline]
    fn each(&mut self, x: i32, y: i32, f: impl Fn(&mut [u8; 4])) {
        let (x0, y0, x1, y1) = self.clip;
        if x >= x0 && y >= y0 && x < x1 && y < y1 {
            let d = self.detail;
            self.mark(x as usize * d, y as usize * d);
            if d == 1 {
                let p = &mut self.px[y as usize * self.w + x as usize];
                if self.after {
                    // (Fogged as `fog_pass` would have, before it is drawn over.)
                    if let (255, Some(fog)) = (p[3], &self.fog) {
                        fog.fog(x, y, p);
                    }
                    f(p);
                    // (Whatever was there: on a pixel drawn after the fog
                    // already - a war map's mark on its ring - and on a
                    // clear one of a tracked frame too. Till 2026-12-07 only
                    // on one not yet marked, so a mark's middle was fogged.)
                    if p[3] == 255 {
                        p[3] = AFTER_FOG;
                    }
                } else {
                    f(p);
                }
                return;
            }
            let pw = self.w * d;
            for v in 0..d {
                let at = (y as usize * d + v) * pw + x as usize * d;
                self.px[at..at + d].iter_mut().for_each(&f);
            }
        }
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgb) {
        self.each(x, y, |p| *p = [c[0], c[1], c[2], 255]);
    }

    /// A pixel that shines by its own light: night does not darken it.
    #[inline]
    pub fn glow(&mut self, x: i32, y: i32, c: Rgb) {
        self.each(x, y, |p| *p = [c[0], c[1], c[2], EMISSIVE]);
    }

    /// Alpha blend, `a` in 0..=256.
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: u32) {
        // Blended at no alpha - a puff of smoke in its last moment - nothing
        // changes. (On a hole of a hollow frame it laid the puff's grey as
        // the light falling there, the hole left open: a puff-shaped shadow
        // on the painting, held still while paused. The owner, 2026-12-06:
        // "still some shadow artifact on the running game".)
        if a == 0 {
            return;
        }
        // Whole, after the fog: laid as `put` lays it, marked, so the window
        // does not fog it - on a hole of a hollow frame too, where it was laid
        // unmarked and the window greyed or blacked it out (the owner,
        // 2026-12-16: the patrol line and the flags "should always be above
        // it because that's what the user placed").
        if a >= 256 && self.after {
            return self.put(x, y, c);
        }
        // (Onto a hole of a hollow frame: the light there kept, `under`.)
        if !self.under.is_empty() {
            let (x0, y0, x1, y1) = self.clip;
            if x >= x0 && y >= y0 && x < x1 && y < y1 {
                let i = y as usize * self.w + x as usize;
                self.mark(x as usize, y as usize);
                let p = &mut self.px[i];
                if p[3] == 0 {
                    self.under[i] = [p[0], p[1], p[2], 1];
                    *p = [c[0], c[1], c[2], a.min(255) as u8];
                } else if p[3] < EMISSIVE {
                    // Over something already see-through there (smoke): the
                    // two stacked, each covering its share of what shows -
                    // so a selected building's green is not lost in a faint
                    // puff's alpha (the owner, 2026-12-06).
                    let (top, low) = (a.min(256), p[3] as u32 * (256 - a.min(256)) / 256);
                    let cover = (top + low).max(1);
                    for k in 0..3 {
                        p[k] = ((c[k] as u32 * top + p[k] as u32 * low) / cover) as u8;
                    }
                    p[3] = cover.min(EMISSIVE as u32 - 1) as u8;
                } else {
                    let after = self.after && p[3] == 255;
                    if let (true, Some(fog)) = (after, &self.fog) {
                        fog.fog(x, y, p);
                    }
                    for k in 0..3 {
                        p[k] = ((p[k] as u32 * (256 - a) + c[k] as u32 * a) >> 8) as u8;
                    }
                    if after {
                        p[3] = AFTER_FOG;
                    }
                }
            }
            return;
        }
        let hollow = self.hollow;
        self.each(x, y, |p| {
            if hollow && p[3] == 0 {
                *p = [c[0], c[1], c[2], a.min(255) as u8];
                return;
            }
            for k in 0..3 {
                p[k] = ((p[k] as u32 * (256 - a) + c[k] as u32 * a) >> 8) as u8;
            }
        });
    }

    /// Paints `c` over the pixel at (x, y) by its alpha (0..=255). On a clear
    /// pixel of a layer it is laid as it is, see-through where it is.
    #[inline]
    pub fn paint(&mut self, x: i32, y: i32, c: [u8; 4]) {
        self.each(x, y, |p| over(p, c));
    }

    /// `paint` on one finer pixel, at (fx, fy) in finer pixels.
    #[inline]
    pub fn paint_fine(&mut self, fx: i32, fy: i32, c: [u8; 4]) {
        let (d, (x0, y0, x1, y1)) = (self.detail as i32, self.clip);
        if fx >= x0 * d && fy >= y0 * d && fx < x1 * d && fy < y1 * d {
            let at = fy as usize * self.pw() + fx as usize;
            self.mark(fx as usize, fy as usize);
            over(&mut self.px[at], c);
        }
    }

    /// Lays a block of finer pixels, `w` to a row and none of them
    /// see-through, with its top left at (fx, fy) in finer pixels: a
    /// picture made before, a row at a time.
    pub fn blit_fine(&mut self, fx: i32, fy: i32, w: usize, block: &[[u8; 4]]) {
        let (d, (x0, y0, x1, y1), pw) = (self.detail as i32, self.clip, self.pw());
        // The part of each row that lands inside the clip.
        let (from, to) = ((x0 * d - fx).max(0), (x1 * d - fx).min(w as i32));
        if w == 0 || from >= to {
            return;
        }
        for (v, row) in block.chunks_exact(w).enumerate() {
            let y = fy + v as i32;
            if y >= y0 * d && y < y1 * d {
                let at = y as usize * pw + (fx + from) as usize;
                for x in ((fx + from) as usize / MARK * MARK..(fx + to) as usize).step_by(MARK) {
                    self.mark(x, y as usize);
                }
                self.px[at..at + (to - from) as usize].copy_from_slice(&row[from as usize..to as usize]);
            }
        }
    }

    /// The finer pixels of the box (x, y, w, h), a row after another, to be
    /// laid again with `blit_fine` - if all of the box may be drawn on.
    pub fn copy_fine(&self, (x, y, w, h): (i32, i32, i32, i32)) -> Option<Vec<[u8; 4]>> {
        let (x0, y0, x1, y1) = self.clip;
        if w <= 0 || h <= 0 || x < x0 || y < y0 || x + w > x1 || y + h > y1 {
            return None;
        }
        let (d, pw) = (self.detail, self.pw());
        let (x, y, w, h) = (x as usize * d, y as usize * d, w as usize * d, h as usize * d);
        Some((y..y + h).flat_map(|v| &self.px[v * pw + x..v * pw + x + w]).copied().collect())
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y.max(0)..(y + h).min(self.h as i32) {
            for xx in x.max(0)..(x + w).min(self.w as i32) {
                self.put(xx, yy, c);
            }
        }
    }

    pub fn rect_blend(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, c, a);
            }
        }
    }

    pub fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
}

#[inline]
fn over(p: &mut [u8; 4], c: [u8; 4]) {
    if c[3] == 0 {
        return;
    }
    // (A solid colour covers what is under it: most of what is painted.)
    if p[3] == 0 || c[3] == 255 {
        *p = c;
        return;
    }
    let a = c[3] as u32;
    for k in 0..3 {
        p[k] = ((p[k] as u32 * (255 - a) + c[k] as u32 * a) / 255) as u8;
    }
    p[3] = 255;
}

/// Where the view is centred, and how many world pixels one framebuffer pixel covers.
#[derive(Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: i32,
}

impl Camera {
    /// World coordinate of framebuffer pixel (0, 0), snapped to the zoom grid so
    /// that zoomed-out sampling does not shimmer while panning.
    pub fn origin(&self, fw: usize, fh: usize) -> (i32, i32) {
        let z = self.zoom;
        let ox = (self.x - (fw as i32 * z) as f32 / 2.0).floor() as i32;
        let oy = (self.y - (fh as i32 * z) as f32 / 2.0).floor() as i32;
        (ox.div_euclid(z) * z, oy.div_euclid(z) * z)
    }

    pub fn to_world(&self, fw: usize, fh: usize, fx: i32, fy: i32) -> (f32, f32) {
        let (ox, oy) = self.origin(fw, fh);
        let z = self.zoom as f32;
        (ox as f32 + (fx as f32 + 0.5) * z, oy as f32 + (fy as f32 + 0.5) * z)
    }

    pub fn to_frame(&self, fw: usize, fh: usize, wx: f32, wy: f32) -> (i32, i32) {
        let (ox, oy) = self.origin(fw, fh);
        (((wx - ox as f32) / self.zoom as f32).floor() as i32, ((wy - oy as f32) / self.zoom as f32).floor() as i32)
    }
}

/// The views the mouse wheel steps through, nearest first, as (screen
/// pixels to a frame pixel, world pixels to a frame pixel). Each step out
/// shows twice the world across, as the nearest step (`pixel`,
/// `config::NEAREST`) with `ZOOMS` once did - but with as many pixels as the screen has: the
/// frame's pixels shrink first, down to `finest` (one screen pixel, or more
/// on a screen too wide for the largest frame), and only then does each
/// stand for more of the world.
pub fn view_ladder(pixel: u32, finest: u32) -> [(u32, i32); ZOOMS.len()] {
    let (mut scale, mut zoom) = (pixel, 1);
    std::array::from_fn(|k| {
        if k > 0 {
            if scale / 2 >= finest.max(1) {
                scale /= 2;
            } else {
                zoom *= 2;
            }
        }
        (scale, zoom)
    })
}

/// Painted, what is drawn smooth over the world's frame by the window at the
/// screen's own pixels, not a world pixel at a time (the owner, 2026-12-08:
/// "borders of buildings are still low poly ... when it being build /
/// placed"): a site's cord and stakes (`life::site_stakes_pass`), a
/// footprint in hand or marked (`ui::Session::smooth`). Triangles filled and
/// lines (their width), on the frame as drawn before it is magnified, each
/// with its colour and how strong (0 to 256, as `Frame::blend`).
#[derive(Default)]
pub struct Smooth {
    pub fills: Vec<([f32; 6], [u8; 3], u32)>,
    pub edges: Vec<([f32; 4], [u8; 3], u32, f32)>,
}

/// A shape (`inside`, in a building's own u and v) as smooth pieces, for
/// the window to draw at the screen's own pixels (the painted world: a
/// footprint marked or in hand, the owner, 2026-12-08: "borders of
/// buildings are still low poly ... when it being build / placed"): its
/// inside as triangles (`fill`) and its edge as short lines (`edge`), over
/// the square `reach` round its middle, by marching squares `step` apart,
/// each crossing found by halving the side it lies on, so a straight edge
/// comes out straight however the building is turned. A row's run of
/// squares wholly inside is one piece.
pub fn smooth_shape(reach: f32, step: f32, inside: impl Fn(f32, f32) -> bool, mut fill: impl FnMut([(f32, f32); 3]), mut edge: impl FnMut((f32, f32), (f32, f32))) {
    let n = ((2.0 * reach / step).ceil() as usize).clamp(1, 1024);
    let at = |i: usize| -reach + i as f32 * step;
    // (The same crossing from either square beside it: from its lower end.)
    let cross = |a: (f32, f32), b: (f32, f32)| {
        let (a, b) = if (a.1, a.0) <= (b.1, b.0) { (a, b) } else { (b, a) };
        let ia = inside(a.0, a.1);
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..10 {
            let t = (lo + hi) / 2.0;
            if inside(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) == ia {
                lo = t;
            } else {
                hi = t;
            }
        }
        let t = (lo + hi) / 2.0;
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    };
    let mut above: Vec<bool> = (0..=n).map(|i| inside(at(i), at(0))).collect();
    let mut below = vec![false; n + 1];
    for j in 0..n {
        let (v0, v1) = (at(j), at(j + 1));
        for (i, b) in below.iter_mut().enumerate() {
            *b = inside(at(i), v1);
        }
        let mut run: Option<usize> = None;
        for i in 0..=n {
            let whole = i < n && above[i] && above[i + 1] && below[i] && below[i + 1];
            if whole {
                run.get_or_insert(i);
                continue;
            }
            if let Some(r) = run.take() {
                let (u0, u1) = (at(r), at(i));
                fill([(u0, v0), (u1, v0), (u1, v1)]);
                fill([(u0, v0), (u1, v1), (u0, v1)]);
            }
            if i == n || !(above[i] || above[i + 1] || below[i] || below[i + 1]) {
                continue;
            }
            // (Round the square, the corners inside and the crossings.)
            let (u0, u1) = (at(i), at(i + 1));
            let corners = [((u0, v0), above[i]), ((u1, v0), above[i + 1]), ((u1, v1), below[i + 1]), ((u0, v1), below[i])];
            let mut poly: Vec<(f32, f32)> = Vec::with_capacity(8);
            let mut crossings: Vec<(f32, f32)> = Vec::with_capacity(4);
            for k in 0..4 {
                let (p, inp) = corners[k];
                let (q, inq) = corners[(k + 1) % 4];
                if inp {
                    poly.push(p);
                }
                if inp != inq {
                    let c = cross(p, q);
                    poly.push(c);
                    crossings.push(c);
                }
            }
            for k in 1..poly.len().saturating_sub(1) {
                fill([poly[0], poly[k], poly[k + 1]]);
            }
            // (Two corners across from each other inside: the edges either
            // side of the square's middle, which the inside joins.)
            if crossings.len() == 4 && !corners[0].1 {
                edge(crossings[1], crossings[2]);
                edge(crossings[3], crossings[0]);
            } else {
                for pair in crossings.chunks_exact(2) {
                    edge(pair[0], pair[1]);
                }
            }
        }
        std::mem::swap(&mut above, &mut below);
    }
}

/// The frame's pixels that lie on the map, across and down, for a frame
/// `fw` x `fh` over a map `size` across: from far out most of a frame is the
/// dark beyond the map's edges, which no pass works out pixel by pixel
/// (`Beyond`; `dokumentation/painted-far-plan.md`, phase A).
pub fn on_map(cam: &Camera, size: usize, fw: usize, fh: usize) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
    let (ox, oy) = cam.origin(fw, fh);
    let (z, size) = (cam.zoom, size as i32);
    // (A frame pixel shows the middle of the block of the world it covers.)
    let along = |o: i32, n: usize| {
        let first = |edge: i32| (edge - o - z / 2 + z - 1).div_euclid(z).clamp(0, n as i32) as usize;
        first(0)..first(size)
    };
    (along(ox, fw), along(oy, fh))
}

/// The dark beyond the map's edges: a grain of four near-blacks, the same
/// every `BEYOND` frame pixels across and down, copied into a frame's rows
/// rather than worked out (`world_pass`), and known again by the light
/// (`light::light_pass`), which lights what nothing was drawn on by the
/// copy. No clouds' shadow falls on it and the frame's corners do not
/// darken it.
pub struct Beyond(Vec<[u8; 4]>);

pub const BEYOND: usize = 256;

impl Beyond {
    pub fn get() -> &'static Beyond {
        static DARK: std::sync::OnceLock<Beyond> = std::sync::OnceLock::new();
        DARK.get_or_init(|| {
            Beyond((0..BEYOND * BEYOND).map(|i| {
                let v = 14 + (hash2((i % BEYOND) as u32, (i / BEYOND) as u32, 3) & 3) as u8;
                [v, v - 2, v, 255]
            }).collect())
        })
    }

    /// The same grain through `lit`, what the light makes of a channel's
    /// value: the dark as it stands lit.
    pub fn lit(&self, lit: &[[u8; 256]; 3]) -> Beyond {
        Beyond(self.0.iter().map(|p| [lit[0][p[0] as usize], lit[1][p[1] as usize], lit[2][p[2] as usize], 255]).collect())
    }

    /// The dark of row `y`'s pixels from `x` on: as many as lie before the
    /// grain starts again, `most` at most.
    pub fn run(&self, x: usize, y: usize, most: usize) -> &[[u8; 4]] {
        let at = x % BEYOND;
        &self.0[(y % BEYOND) * BEYOND + at..][..(BEYOND - at).min(most)]
    }

    /// Lays the dark on a row's pixels `from..to`.
    pub fn fill(&self, row: &mut [[u8; 4]], y: usize, (mut x, to): (usize, usize)) {
        while x < to {
            let dark = self.run(x, y, to - x);
            row[x..x + dark.len()].copy_from_slice(dark);
            x += dark.len();
        }
    }
}

/// Rows of a frame `fw` pixels across that a drawing pass hands one thread
/// at a time: PASS_SHARE pixels' worth, so a small frame wakes few threads.
pub fn rows_at_once(fw: usize) -> usize {
    (PASS_SHARE / fw.max(1)).max(1)
}

/// Edge of the tiling noise texture; a power of two.
const NOISE: usize = 256;

pub struct Renderer {
    time: f32,
    /// How far the rain's heavy bands have blown, in world pixels: the
    /// wind of each frame times its `dt`, added up - real time, whatever
    /// the game's speed. Kept under GUST_WRAP, where the noise repeats.
    gust: (f32, f32),
    pub noise: Vec<u8>,
    particles: particles::Particles,
    /// For each mine, how far its horses have walked from the pen to the gin
    /// (0 in the pen, 1 at the gin): they walk over, not jump.
    gin: Vec<f32>,
    /// The war map: the world greyed, our soldiers blue and the dead red.
    pub war_map: bool,
    /// The strokes of work drawn this frame - an axe come down, a hammer, a
    /// saw drawn - with the worker's trade and where: for the window to
    /// play (`audio.rs`). Only those close enough to be drawn at work.
    pub beats: Vec<(Act, Option<Kind>, f32, f32)>,
    /// Frame pixels to a pixel of the view's nearest step (`config::NEAREST`):
    /// 1 at its own size, up to 4 zoomed out where a frame pixel is one
    /// screen pixel. What should keep its size on screen (rain) is drawn by it.
    pub fine: i32,
    /// Horse carts passing that are no one's: the title scene's on its road
    /// (`scene::Scene`) - each the horse's place, its heading and its load.
    pub passing: Vec<(f32, f32, f32, Option<Cargo>)>,
    /// The painted world (a test, F3; `painted.rs` in the window): open
    /// ground and the trees' crowns are left as holes in the frame
    /// (`Frame::hollow`), for the window to paint under it.
    pub painted: bool,
    /// Painted, a site's cord and stakes this frame, drawn smooth by the
    /// window (`Smooth`).
    pub smooth: Smooth,
    /// The fog of war is drawn by the window's graphics card (`fog_shade.rs`,
    /// since 2026-12-06), not by `fog::fog_pass`: the frame is left
    /// unfogged, and what is drawn after the fog is marked (`Frame::after`).
    /// Off for the headless pictures and the tests, which have no window.
    pub gpu_fog: bool,
    /// Painted, the standing world is kept from frame to frame in tiles
    /// (`ground`, `kept::Kept`), not worked out each frame: the window's,
    /// since 2026-12-07. Then `dirt`, `woods` and `land` are empty - the
    /// window reads `ground`'s.
    pub kept: bool,
    pub ground: kept::Kept,
    /// The lights in the frame last drawn (`light::lamps`).
    pub lamps: Vec<light::Lamp>,
    /// How much of the world's light is left under the status overlay's
    /// signs, of 1 (`Session::frame`): for the window's painting, which the
    /// card lights (`painted::lit`).
    pub dim: f32,
    /// Painted, how worn each frame pixel's ground is, 0 grass to 255 bare
    /// earth (`dirt_of`): where the window paints a road. A row of the frame
    /// to a row.
    pub dirt: Vec<u8>,
    /// Painted, the tree map's crown (`World::canopy`, 0 none) where a frame
    /// pixel is open for a tree: where the window, from afar, paints a wood.
    pub woods: Vec<u8>,
    /// Painted, which texture besides the grass and the earth lies where a
    /// frame pixel is open (`land_of`: rock, sand, gravel, paving, water;
    /// `field_of`: a crop as it grows, stubble, a kitchen garden; a moat's
    /// water, the strips' mask and snow: `world_pass`).
    pub land: Vec<u8>,
    /// Painted, the buildings drawn as pictures (`pictures`) in view, for
    /// the window to draw; and their footprints' pixels in the frame (1),
    /// which the frame leaves open for them.
    pub placed: Vec<pictures::Placed>,
    /// Painted, the walls, stakes and bridges in view, for the window to
    /// lay its strips along; their pixels in the frame are 2 in `cut`.
    pub strips: Vec<Strip>,
    /// Painted, the villagers and the plain skeletons at the nearest view,
    /// for the window to draw over the frame as painted parts
    /// (`Painted::people`); the frame leaves them out.
    pub figures: Vec<figure::Painted>,
    /// The animals, the horses and the carts the same way (`figure::Beast`).
    pub beasts: Vec<figure::Beast>,
    cut: Vec<u8>,
}

/// A strip the painted window lays along a line (`Game::lines`: a wall's,
/// stakes'), or a bridge's deck (`Game::buildings`).
#[derive(Clone, Copy)]
pub enum Strip {
    Line(u16),
    Bridge(u16),
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer { time: 0.0, gust: (0.0, 0.0), noise: tile_noise(NOISE, 77), particles: particles::Particles::new(), gin: Vec::new(), war_map: false, beats: Vec::new(), fine: 1, passing: Vec::new(), painted: false, smooth: Smooth::default(), dirt: Vec::new(), woods: Vec::new(), land: Vec::new(), placed: Vec::new(), strips: Vec::new(), figures: Vec::new(), beasts: Vec::new(), cut: Vec::new(), gpu_fog: false, kept: false, ground: kept::Kept::default(), lamps: Vec::new(), dim: 1.0 }
    }

    /// Draws the world as seen by `cam`. `dt` is the visual time step in
    /// seconds: it moves smoke and flicker, and is zero while paused.
    /// Whether the standing world is kept in tiles and drawn by the
    /// window's card (`kept`), not worked out into the frame: painted, when
    /// the window asks for it and fogs the frame itself.
    pub fn keeps(&self) -> bool {
        self.painted && self.kept && self.gpu_fog
    }

    pub fn render(&mut self, game: &Game, cam: &Camera, frame: &mut Frame, dt: f32) {
        self.time += dt;
        let flicker = (self.time * 9.0) as u32;
        let pal = Pal::new(&game.clock);
        // The rain's heavy bands, blown along with the wind.
        let (wx, wy) = particles::wind(game);
        self.gust = ((self.gust.0 + wx * dt * GUST_SPEED).rem_euclid(GUST_WRAP), (self.gust.1 + wy * dt * GUST_SPEED).rem_euclid(GUST_WRAP));
        let gust = self.gust;
        let span = crate::probe::span("masks cleared, buildings' and strips' pixels");
        frame.hollow = self.painted;
        frame.after = false;
        // (Kept, the standing world is not worked out a frame at a time:
        // no masks of the frame's size, `kept::Kept` - and it is not in the
        // frame: the window's card draws it from the tiles, lit and fogged
        // (`painted::Painted::draw`), and the frame is a tracked layer, clear
        // but for what is drawn from here on: what moves.)
        let keep = self.keeps();
        if keep {
            frame.track();
            frame.clear();
            // (The light under what is blended on is not read: not cleared.)
            if frame.under.len() != frame.w * frame.h {
                frame.under = vec![[0; 4]; frame.w * frame.h];
            }
        } else {
            frame.untrack();
            frame.clear_under();
        }
        let masks = if keep { 0 } else { frame.w * frame.h };
        for mask in [&mut self.dirt, &mut self.woods, &mut self.land, &mut self.cut] {
            mask.resize(masks, 0);
        }
        self.placed.clear();
        self.strips.clear();
        self.figures.clear();
        self.beasts.clear();
        self.smooth = Smooth::default();
        if self.painted {
            painted_buildings(game, cam, (frame.w, frame.h), &mut self.cut, &mut self.placed);
            painted_strips(game, cam, (frame.w, frame.h), &mut self.cut, &mut self.strips);
        }
        drop(span);
        let span = crate::probe::span("world_pass");
        if keep {
            self.ground.keep(game, cam, &pal, &self.noise, flicker, gust, shadow_steps(&game.clock, cam.zoom), (frame.w, frame.h));
        } else {
            world_pass(&game.world, cam, &pal, &self.noise, flicker, gust, shadow_steps(&game.clock, cam.zoom), (self.painted, [&mut self.dirt, &mut self.woods, &mut self.land], &self.cut), frame);
        }
        drop(span);
        let span = crate::probe::span("cracks_pass");
        cracks_pass(&game.world, cam, frame);
        drop(span);
        // (Painted, at the nearest view, the animals and the carts are the
        // painting's: `Painted::beasts`.)
        let span = crate::probe::span("things and people");
        let mut beasts = (self.painted && cam.zoom == 1).then_some(&mut self.beasts);
        life::clutter_pass(game, cam, &pal, self.painted, beasts.as_deref_mut(), frame);
        life::pen_stakes_pass(game, cam, &pal, frame);
        life::site_stakes_pass(game, cam, &pal, self.painted.then_some(&mut self.smooth), frame);
        animals_pass(game, cam, self.time, beasts.as_deref_mut(), frame);
        horses_pass(game, cam, self.time, dt, &mut self.gin, beasts.as_deref_mut(), frame);
        camps_pass(game, cam, flicker, frame);
        life::war_camp_pass(game, cam, frame);
        carts_pass(game, cam, beasts.as_deref_mut(), frame);
        // (Before the light: lit as the rest.)
        for (k, &(x, y, heading, load)) in self.passing.iter().enumerate() {
            let (wx, wy) = (x - heading.cos() * 11.0, y - heading.sin() * 11.0);
            cart(frame, cam, beasts.as_deref_mut(), (wx, wy, heading), figure::WAGON, load);
            steed(frame, cam, beasts.as_deref_mut(), (x, y, heading), 9.0, k as u32);
        }
        sails_pass(game, cam, self.time, frame);
        yards_pass(game, cam, self.painted, beasts.as_deref_mut(), frame);
        if let Some(out) = beasts.as_deref_mut() {
            things_pass(game, cam, (frame.w, frame.h), out);
        }
        piles_pass(game, cam, beasts.as_deref_mut(), frame);
        stacks_pass(game, cam, beasts.as_deref_mut(), frame);
        ballistas_pass(game, cam, frame);
        cannons_pass(game, cam, frame);
        kilns_pass(game, cam, self.time, beasts.as_deref_mut(), frame);
        boats_pass(game, cam, self.time, beasts.as_deref_mut(), frame);
        snowmen_pass(game, cam, frame);
        self.beats.clear();
        people_pass(game, cam, self.time, dt, &mut self.beats, self.painted.then_some(&mut self.figures), beasts.as_deref_mut(), frame);
        life::critters_pass(game, cam, &pal, self.time, beasts.as_deref_mut(), frame);
        play_pass(game, cam, self.time, frame);
        soldiers_pass(game, cam, self.time, self.painted.then_some(&mut self.figures), frame);
        dead_pass(game, cam, self.time, self.painted.then_some(&mut self.figures), beasts.as_deref_mut(), frame);
        hurt_pass(game, cam, frame);
        arrows_pass(game, cam, frame);
        blasts_pass(game, cam, frame);
        zaps_pass(game, cam, frame);
        flames_pass(game, cam, self.time, frame);
        drop(span);
        let span = crate::probe::span("clouds_pass");
        clouds_pass(game, cam, &pal, &self.noise, frame);
        drop(span);
        let span = crate::probe::span("particles");
        self.particles.update(game, cam, frame.w, frame.h, dt);
        self.particles.draw(game, cam, &self.noise, gust, self.fine.max(1), frame);
        drop(span);
        let span = crate::probe::span("light_pass");
        self.lamps = light::lamps(game, cam, &pal, flicker, (frame.w, frame.h));
        light::light_pass(game, cam, &pal, &self.lamps, frame);
        drop(span);
        let _span = crate::probe::span("fog, war map, bubbles");
        // (Or the window's, by the graphics card: what is drawn from here
        // on is marked, not to be fogged there.)
        if !self.gpu_fog {
            fog::fog_pass(game, cam, frame);
        }
        frame.after = self.gpu_fog;
        frame.fog = if self.gpu_fog { fog::FogAt::of(game, cam, frame.w, frame.h).map(Box::new) } else { None };
        summoners_pass(game, cam, self.time, frame);
        if self.war_map {
            war_map_pass(game, cam, frame);
            return;
        }
        bubbles::bubbles_pass(game, cam, self.time, frame);
    }

    /// The seconds the world has been drawn, the game's pauses left out:
    /// what moves in it (the painted water too) stands still while paused.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Lets smoke build up before a still picture is taken.
    pub fn warm_up(&mut self, game: &Game, cam: &Camera, frame: &Frame) {
        for _ in 0..360 {
            self.particles.update(game, cam, frame.w, frame.h, 1.0 / 30.0);
        }
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Colour of one world pixel. `wear` is passed in because zoomed-out views use
/// the maximum over the block they cover; `hill` is the land's height here
/// and `slope` its rise from 12 pixels to the north-west to 12 to the
/// south-east (a face that rises so is turned to the light), worked out a
/// row at a time (`world_pass`).
#[inline]
fn world_pixel(scene: &Scene, x: usize, y: usize, wear: u8, hill: f32, slope: f32, cut: u8) -> ([u8; 4], bool) {
    let Scene { w, pal, noise, flicker, shadow, .. } = *scene;
    let i = y * w.size + x;
    let h = hash2(x as u32, y as u32, 7);
    let roll = (h >> 8) & 255;
    // Smooth noise, so that snow, ripening and ground tone come in patches.
    let patch = noise[(y & (NOISE - 1)) * NOISE + (x & (NOISE - 1))] as u32;
    // The lie of the land: snow comes first to the heights and leaves them last.
    let snow_roll = if pal.snow_ground.max(pal.snow_wall) > 0 { (((patch * 3 + roll) >> 2) as f32 * (1.3 - 0.6 * hill)) as u32 } else { 256 };
    let field_roll = (patch * 3 + roll) >> 2;
    let snow = pal.snow[((h >> 3) & 1) as usize];
    let mut alpha = 255;
    // Per-pixel grain on top of a slow drift in tone.
    let mut f = 222 + ((h >> 24) & 31) + (patch >> 3);
    let can = w.canopy[i];
    // (A mountain's faces are lit by its own height map, not the land's.)
    let mut peak = false;
    // Painted, a tree's crown, open ground and what stands up of a painted
    // building (`cut`: its roofs and walls and a stone quarry's pit, not its
    // beds or yards; but a door, a window or a rune lit at night, and where a
    // fire has burnt it to ash - its fire, embers, is a hole too since
    // 2026-12-08: the picture's own fire, `ember_hole`), what stands finished of a wall,
    // stakes, a moat's water or a bridge in view (`cut` 2, `strip_cover`), a
    // thing by a door painted at the nearest view (`cut` 4, `things_pass`),
    // ash of a painted building's own plan (`cut` 5: a fire pit's bed), a
    // field's crop or stubble, a kitchen garden and a work floor are holes in
    // the frame, white but for the shading of the slopes and the shadows on
    // them: the light that falls on the painting there. (Water drawn bright,
    // `glint`, stays the frame's.)
    let cov = w.cover[i];
    let hollow = scene.painted
        && (can != 0
            || (cut == 2 && strip_cover(cov))
            || is_crop(cov)
            || matches!(cov, M_YARD | C_STUBBLE | C_GARDEN | M_GARDEN)
            || (cut == 1 && stands_up(cov) && (!floor(cov) || is_quarry(cov)) && cov != M_ASH && !(matches!(cov, M_DOOR | M_WINDOW | M_RUNE) && pal.daylight < 0.5))
            || (cut == 3 && stands_up(cov) && !matches!(cov, M_EMBER | M_ASH))
            || cut == 4
            || cut == 5
            || (cov == C_NONE
                && painted_ground(w.ground[i])
                && (!matches!(w.ground[i], G_WATER | G_DEEP | G_SEA) || glint(scene, x, y, w.ground[i], 0).is_none())));
    // Where the frame would show snow on a hole, the window lays its
    // painted snow (`world_pass`): on open ground as `snow_lies` (a stream's
    // thin top too: no lake; a stone road in its joints), stubble and a
    // garden as the frame's, on a cold roof here and there (the frame's
    // dusting), and under a crown where the frame whitens the crown.
    let snowed = hollow
        && match cov {
            _ if can != 0 => roll < pal.snow_canopy[can as usize],
            C_STUBBLE => field_roll < pal.stubble_thr && pal.stubble[1] == pal.snow[0],
            C_GARDEN | M_GARDEN => snow_roll < pal.snow_wall,
            C_NONE => match w.ground[i] {
                G_WATER | G_DEEP | G_SEA => false,
                // (On a stone road only in its joints, as the frame's.)
                G_PAVED => snow_roll < pal.snow_road && cobble(x, y).is_none(),
                _ => wear < WEAR_DIRT && snow_lies(w, pal, x, y, snow_roll),
            },
            _ => cut == 1 && takes_snow(cov) && (h >> 16) & 255 < 100 && snow_roll < pal.snow_roof * (255 - w.wear[i] as u32) / 255,
        };
    let c: Rgb = if hollow {
        // (Trodden snow greyer, as on a stone road.)
        (f, alpha) = (if snowed && cov == C_NONE && (wear >= WEAR_TRAMPLED || w.ground[i] == G_PAVED) { 210 } else { 256 }, 0);
        if cov == M_EMBER && can == 0 {
            ember_hole(w.wear[i], x, y, flicker, &mut f)
        } else {
            [255; 3]
        }
    } else if can != 0 {
        if roll < pal.snow_canopy[can as usize] { snow } else { pal.canopy[can as usize] }
    } else {
        // (A work floor is trodden ground, drawn below as the paths are.)
        if (stands_up(cov) && cov != M_YARD) || is_trap(cov) {
            if cov == M_EMBER {
                // A fire with no wood smoulders: dull red embers, never
                // grey (grey ash read as water at night, like a well's).
                if w.wear[i] == 0 {
                    [112, 44, 26]
                } else {
                    alpha = EMISSIVE;
                    pal.ember[((h >> 5).wrapping_add(flicker) % 3) as usize]
                }
            } else if (cov == M_DOOR || cov == M_WINDOW || cov == M_RUNE) && pal.daylight < 0.5 {
                alpha = EMISSIVE;
                pal.mat[cov as usize]
            } else if (M_CLOTH..M_CLOTH + 3).contains(&cov) && !pal.laundry {
                // The washing is taken in at night, in the rain and while snow lies.
                pal.mat[M_LINE as usize]
            } else if takes_snow(cov) && snow_roll < pal.snow_roof * (255 - w.wear[i] as u32) / 255 {
                // Under a building the wear layer holds its warmth: a heated
                // roof stays clear while a cold one is dusted white. The roof
                // and the shading of its faces always show through.
                palette::mix(pal.mat[cov as usize], snow, 0.28)
            } else {
                pal.mat[cov as usize]
            }
        } else if is_crop(cov) {
            // Each crop is laid out its own way, so fields can be told apart:
            // wheat in close furrows, potatoes in ridged rows with bare earth
            // between, hemp in tall lines up and down.
            let (crop, stage) = (crop_of(cov), (cov & 7) as usize);
            let color = pal.crop[crop as usize][stage];
            let up = stage > 2;
            match crop {
                POTATO if up && y.is_multiple_of(3) => pal.soil,
                HEMP if up && x & 1 == 0 => {
                    f = (f * 200) >> 8;
                    color
                }
                WHEAT if y & 1 == 0 => {
                    f = (f * 232) >> 8;
                    color
                }
                _ => color,
            }
        } else if cov == C_FIELD_FENCE {
            // Split rails: a post every few pixels, pale wood between.
            if (x + y).is_multiple_of(4) { pal.mat[M_RIDGE as usize] } else { pal.mat[M_LOGS as usize] }
        } else if cov == C_FENCE {
            // Posts, a little lighter where the rail catches the light.
            if (x + y) & 1 == 0 { pal.mat[M_FRAME as usize] } else { pal.mat[M_RIDGE as usize] }
        } else if is_bridge(cov) {
            // Planks across the deck, rails along its sides.
            if cov == C_RAIL {
                pal.mat[M_RIDGE as usize]
            } else {
                if ((x + y) / 2).is_multiple_of(3) {
                    f = (f * 214) >> 8;
                }
                pal.mat[M_FRAME as usize]
            }
        } else if cov == C_PORCH {
            // Planks.
            if (x + y) & 1 == 0 {
                f = (f * 226) >> 8;
            }
            pal.mat[M_FRAME as usize]
        } else if cov == C_GARDEN || cov == M_GARDEN {
            // Rows of green on dark earth, with something red or yellow
            // ripening here and there; bare under the snow. Through spring
            // the green comes up pixel by pixel, through autumn it browns
            // and is gone, and all winter the beds lie bare
            // (`Clock::garden`).
            let (grown, dying) = pal.garden;
            let stage = crate::time::garden_plant(grown, ((h >> 8) & 255) as f32 / 255.0);
            if snow_roll < pal.snow_wall {
                snow
            } else if (x + y).is_multiple_of(3) || stage <= 0.0 {
                pal.soil
            } else if dying {
                palette::mix(pal.crop[POTATO as usize][5], pal.withered, 1.0 - stage)
            } else if h & 7 == 0 && stage >= 1.0 {
                [[190, 60, 44], [214, 178, 84]][((h >> 4) & 1) as usize]
            } else {
                pal.crop[POTATO as usize][5]
            }
        } else if cov == C_STUBBLE {
            pal.stubble[(field_roll < pal.stubble_thr) as usize]
        } else if cov == C_STONES {
            // Loose stones, lit on one side; snow settles on them.
            if snow_roll < pal.snow_ground {
                snow
            } else {
                // A stone of many pixels: lit on its upper left edge, in its
                // own shadow on its lower right.
                let at = |dx: i32, dy: i32| w.inside(x as i32 + dx, y as i32 + dy) && w.cover[w.idx((x as i32 + dx) as usize, (y as i32 + dy) as usize)] == C_STONES;
                let dark = |c: [u8; 3], k: f32| [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8];
                let (lit, body) = (pal.mat[M_STONE as usize], dark(pal.mat[M_SPOIL as usize + 1], 0.88));
                if !at(-1, -1) || !at(0, -1) {
                    lit
                } else if !at(1, 1) || !at(0, 1) {
                    dark(body, 0.62)
                } else if h & 3 == 0 {
                    dark(body, 0.85)
                } else {
                    body
                }
            }
        } else if w.ground[i] == G_MOUNTAIN {
            peak = true;
            mountain_pixel(scene, x, y, &mut f, snow)
        } else if w.ground[i] == G_PAVED {
            // A stone road: tight, slightly angular cobbles, each a little
            // out of its row, between darker joints (`cobble`); each its own
            // shade, lit on the side toward the light and shaded on the
            // other. Snow lies in the joints.
            let shades = &pal.ground[G_PAVED as usize];
            match cobble(x, y) {
                None if snow_roll < pal.snow_road => pal.snow_trodden,
                None => shades[3],
                Some((stone, lit)) => shades[(9 + (stone % 4) as i32 + lit * 2) as usize],
            }
        } else {
            let g = w.ground[i];
            // An old road looks as worn as roads get, whatever the traffic;
            // so does a work floor (under it the wear layer holds warmth).
            let wear = if cov == M_YARD { WEAR_PACKED } else if g == G_ROAD { wear.max(WEAR_PACKED) } else { wear };
            // Wheel ruts, in broken lines, deeper in some places than others:
            // the deeper, the more of a line.
            let rut = if scene.ruts && !is_water(g) { (rut_depth(w, x, y, g) as u32 * (128 + patch) >> 8) as u8 } else { 0 };
            let rutted = rut > RUT_SHOW && ((h >> 20) & 255) < ((rut - RUT_SHOW) as u32 * 3 + 30).min(200);
            if wear < WEAR_DIRT && !is_water(g) && snow_lies(w, pal, x, y, snow_roll) {
                // Paths stay dark through the snow; light traffic only packs it
                // down; wheels cut it to slush.
                if rutted {
                    palette::mix(pal.snow_trodden, RUT_MUD, 0.45)
                } else if wear >= WEAR_TRAMPLED {
                    pal.snow_trodden
                } else {
                    snow
                }
            } else if pal.wet > 0.05 && (rutted || wear >= WEAR_PACKED) && {
                // Small puddles, most of all in the ruts.
                let fine = noise[((y * 3) & (NOISE - 1)) * NOISE + ((x * 3) & (NOISE - 1))] as f32;
                fine < pal.wet * if rutted { 50.0 } else { 14.0 }
            } {
                // Puddles stand in the ruts and the low spots of the roads
                // while the ground is wet, rippling while it rains.
                if pal.rain > 0.0 && (hash2(x as u32, y as u32, flicker) & 255) < (pal.rain * (2.0 + 40.0 * rain_gust(noise, scene.gust, x as f32, y as f32))) as u32 { palette::mix(pal.puddle, [220, 228, 234], 0.5) } else { pal.puddle }
            } else if rutted {
                f = (f * 230) >> 8;
                palette::mix(pal.ground[g as usize][((wear as u32 + (h & 15)) >> 4).min(15) as usize], RUT_MUD, 0.38)
            } else {
                if wear < 24 && !is_water(g) {
                    // Tufts and pebbles.
                    if h & 63 == 0 {
                        f = (f * 200) >> 8;
                    } else if h & 127 == 3 {
                        f = (f * 284) >> 8;
                    }
                }
                // Dither between wear levels.
                let lvl = ((wear as u32 + (h & 15)) >> 4).min(15);
                if g == G_ROCK && wear < 24 && (h >> 16) & 63 == 0 {
                    // Now and then a tuft in a crack of the rock.
                    pal.scrub
                } else if let Some(c) = glint(scene, x, y, g, lvl as usize) {
                    c
                } else {
                    pal.ground[g as usize][lvl as usize]
                }
            }
        }
    };
    // A way worn over bare rock darker, the more trodden the darker (the
    // owner, 2026-12-05: "MNake rods on stone visible by making it
    // darker"): the rock's own colour barely turns, and painted, the rock's
    // texture lies over it whole. As light, so it falls on the painting too.
    // (Coal and iron as well: painted, they are the rock with veins in it.)
    if cov == C_NONE && can == 0 && matches!(w.ground[i], G_ROCK | G_COAL | G_IRON) {
        f = (f as f32 * (1.0 - ROCK_WORN_DARK * worn_share(wear))) as u32;
    }
    // Shading of the slopes, lit from the north-west, to give the land shape:
    // faint on the lowland, strong high on the mountainsides.
    if !peak {
        let steep = smoothstep(0.3, 0.55, hill);
        let most = 0.12 + 0.2 * steep;
        f = (f as f32 * (1.0 + (slope * (2.5 + 7.5 * steep)).clamp(-most, most))) as u32;
    }
    // Whatever stands up from the ground throws a shadow the way the clock's
    // hour hand points: the pixels toward the light, a step or a few away,
    // are the ones that can shade this one. Trees cast only a short one.
    if can == 0 && (!stands_up(w.cover[i]) || floor(w.cover[i])) && w.ground[i] != G_MOUNTAIN {
        let shaded = shadow.iter().take_while(|s| s.0 != 0 || s.1 != 0).enumerate().any(|(k, &(dx, dy))| {
            let (sx, sy) = (x as i32 + dx, y as i32 + dy);
            w.inside(sx, sy) && {
                let j = sy as usize * w.size + sx as usize;
                // (A site's bare earth lies flat, and so does a work floor
                // and a yard's planks; a low rail, like a tree, casts only
                // a short shadow.)
                (stands_up(w.cover[j]) && !matches!(w.cover[j], M_SITE | M_TRENCH | M_MOAT) && !floor(w.cover[j]) && !is_pit(w.cover[j])) || w.ground[j] == G_MOUNTAIN || (k == 0 && (w.canopy[j] != 0 || w.cover[j] == M_RAIL))
            }
        });
        if shaded {
            f = (f * pal.shadow) >> 8;
        }
    }
    (
        [((c[0] as u32 * f) >> 8).min(255) as u8, ((c[1] as u32 * f) >> 8).min(255) as u8, ((c[2] as u32 * f) >> 8).min(255) as u8, alpha],
        snowed,
    )
}

/// A cobble's width, in pixels; how far a stone may lie from its place in
/// the rows, as a share of that; and how near the line between two stones
/// a pixel must be to be the joint between them.
const COBBLE: f32 = 5.0;
const COBBLE_STRAY: f32 = 0.6;
const COBBLE_JOINT: f32 = 0.4;

/// Where a pixel of a stone road lies among its cobbles: None in a joint,
/// else the stone's own number and how it lies to the light, which comes
/// from the north-west - 1 on the stone's lit side, -1 on its far side, 0
/// between. The stones are laid as a honeycomb - rows COBBLE apart, every
/// other row set over by half a stone - and each strays from its place, so
/// they are of a size and run no one way: a road looks the same whichever
/// way it goes. A pixel is its nearest stone's. Tight and slightly
/// angular (the owner, 2026-12-06: "cobble stone that is tighter ... less
/// dirt, maybe even a lightly edgy"): the joint is a band of even width
/// along the line halfway between two stones, so the stones meet in
/// straight edges and sharp corners (round cobbles, 4 px, before: the
/// joint where the next stone was nearly as near, which widened at the
/// corners; and setts in rows for an afternoon).
#[inline]
fn cobble(x: usize, y: usize) -> Option<(u32, i32)> {
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    let rise = COBBLE * 0.866;
    let row = (py / rise) as i32;
    // The nearest stone (how far, squared; its number; where), and the next (how far, squared; where).
    let (mut near, mut next) = ((f32::MAX, 0, (0.0, 0.0)), (f32::MAX, (0.0, 0.0)));
    for j in row - 1..=row + 1 {
        let over = 0.5 * (j & 1) as f32;
        let col = (px / COBBLE - over).floor() as i32;
        for i in col - 1..=col + 1 {
            let h = hash2(i as u32, j as u32, 91);
            let stray = |h: u32| ((h & 255) as f32 / 255.0 - 0.5) * COBBLE_STRAY;
            let at = ((i as f32 + over + 0.5 + stray(h)) * COBBLE, (j as f32 + 0.5 + stray(h >> 8)) * rise);
            let d = (at.0 - px).powi(2) + (at.1 - py).powi(2);
            if d < near.0 {
                (next, near) = ((near.0, near.2), (d, h >> 16, at));
            } else if d < next.0 {
                next = (d, at);
            }
        }
    }
    // (How far the pixel is from the line halfway between the two.)
    let apart = (next.1.0 - near.2.0).hypot(next.1.1 - near.2.1);
    if (next.0 - near.0) / (2.0 * apart) < COBBLE_JOINT {
        return None;
    }
    // (Its lit side: toward the light from the stone's middle.)
    let toward = (near.2.0 - px) + (near.2.1 - py);
    Some((near.1, if toward > 1.2 { 1 } else if toward < -1.2 { -1 } else { 0 }))
}

/// How a range is laid out up its height (`peaks.rs`, 0 at the foot to 1):
/// scree and heath below PEAK_LOW where it is not too steep, pale rock from
/// PEAK_PALE, snow from the first of PEAK_SNOW all year and from the second
/// while snow lies on the land - never on a face steeper than SNOW_STEEP.
const PEAK_LOW: f32 = 0.2;
const PEAK_PALE: f32 = 0.6;
const PEAK_SNOW: (f32, f32) = (0.8, 0.52);
/// Ice lies in the valleys over PEAK_ICE: the glaciers.
const PEAK_ICE: f32 = 0.6;
const SNOW_STEEP: f32 = 0.8;
/// The light on a face comes in this many steps, dithered between them.
const PEAK_STEPS: f32 = 6.0;
/// Ledges in the rock, seen from close by: this many up the whole height.
const PEAK_LEDGES: f32 = 34.0;

/// A pixel of a mountain range, drawn from the mountains' own height map
/// (`World::peaks`): the faces turned to the north-west light, the others
/// dark and blue; scree and heath low down, bare rock, pale rock and snow on
/// the heights; a dark line of cliff where it meets the land.
#[inline]
fn mountain_pixel(scene: &Scene, x: usize, y: usize, f: &mut u32, snow: Rgb) -> Rgb {
    const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
    let (w, pal) = (scene.w, scene.pal);
    let z = scene.zoom.max(1) as usize;
    let [height, mut light, steep, wet] = w.peaks.at(x, y, z >= 16);
    let patch = scene.noise[((y * 2) & (NOISE - 1)) * NOISE + ((x * 2) & (NOISE - 1))] as f32 / 255.0;
    // A tarn: still water in a high hollow, its shore ragged; ice in winter.
    if wet + (patch - 0.5) * 0.4 > peaks::TARN {
        *f = (*f * if pal.snow_ground > 0 { 250 } else { 205 }) >> 8;
        return pal.ground[G_WATER as usize][0];
    }
    let stream = (wet / peaks::STREAM).min(1.0);
    // The rock's own roughness, lit the same way: outcrops some 20 px
    // across, and from close by the stones on them.
    let rough = |by: usize, far: usize| {
        let at = |x: usize, y: usize| scene.noise[((y * by) & (NOISE - 1)) * NOISE + ((x * by) & (NOISE - 1))] as f32;
        (at(x + far, y + far) - at(x, y)) / 255.0
    };
    if z <= 2 {
        // From close by the faces are sharp: the light by the rise of the
        // rock over a few pixels, not a square's.
        let (near, far) = (w.peaks.high(x.saturating_sub(3), y.saturating_sub(3)), w.peaks.high(x + 3, y + 3));
        let rise = (far - near) / peaks::STRETCH * peaks::STEEPNESS / 6.0;
        let sharp = (rise + std::f32::consts::SQRT_2) / (2.0 * (1.0 + 4.0 * steep * steep).sqrt());
        light = 0.45 * light + 0.55 * sharp.clamp(0.0, 1.0);
        // Ledges in the rock, along the lie of the mountainside: lit where
        // one steps up toward the far side, in shadow where it drops.
        let ledge = |h: f32, x: usize, y: usize| (h * PEAK_LEDGES + scene.noise[(y & (NOISE - 1)) * NOISE + (x & (NOISE - 1))] as f32 / 170.0).floor();
        let (here, beyond) = (ledge(height, x, y), ledge(w.peaks.high(x + z, y + z), x + z, y + z));
        if beyond > here {
            light += 0.1;
        } else if beyond < here {
            light -= 0.14;
        }
    }
    if z <= 4 {
        light += rough(1, 3) * 0.7;
    }
    // (Dithered by the frame's pixels, so it holds from far out too - and
    // only a little: flat faces with ragged edges, not a mesh.)
    let dither = BAYER[((y / z) & 3) * 4 + ((x / z) & 3)] / 16.0;
    let light = ((light * PEAK_STEPS + 0.35 + dither * 0.3).floor() / PEAK_STEPS).clamp(0.0, 1.0);
    // (Not beside a trickle running down it: mountain again just beyond the water.)
    let at = |px: i32, py: i32| if w.inside(px, py) { w.ground[py as usize * w.size + px as usize] } else { G_MOUNTAIN };
    let cliff = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
        let (px, py) = (x as i32 + dx, y as i32 + dy);
        let g = at(px, py);
        g != G_MOUNTAIN && !(g == G_WATER && (at(px + dx, py + dy) == G_MOUNTAIN || at(px + 2 * dx, py + 2 * dy) == G_MOUNTAIN))
    });
    // How high up, the zones' edges ragged and dithered.
    let up = height + (patch - 0.5) * 0.12 + (dither - 0.5) * 0.05;
    let rock = pal.ground[G_MOUNTAIN as usize][0];
    let snowed = !cliff && steep < SNOW_STEEP && up > if pal.snow_ground > 0 { PEAK_SNOW.1 } else { PEAK_SNOW.0 };
    let c = if snowed {
        snow
    } else if up > PEAK_ICE && stream > 0.3 {
        // A glacier down a high valley, crevasses across it.
        if (x + 2 * y) % 9 == 0 { [118, 150, 176] } else { [176, 200, 216] }
    } else if up < PEAK_LOW && steep < 0.55 {
        // Scree, and heath in patches on it.
        if patch > 0.55 { palette::mix(rock, pal.scrub, 0.4) } else { palette::mix(rock, pal.ground[G_GRAVEL as usize][0], 0.7) }
    } else if up > PEAK_PALE {
        palette::mix(rock, [168, 170, 178], 0.45)
    } else {
        rock
    };
    // The light: snow is bright even on the far faces.
    let (least, most) = if snowed { (0.7, 1.16) } else { (0.56, 1.3) };
    let k = if light < peaks::FLAT { least + (1.0 - least) * light / peaks::FLAT } else { 1.0 + (most - 1.0) * (light - peaks::FLAT) / (1.0 - peaks::FLAT) };
    // (Darker down in the valleys, where the water runs.)
    *f = (*f as f32 * k * (1.0 - 0.3 * stream)) as u32;
    if cliff {
        *f = (*f * 150) >> 8;
    } else if !snowed && hash2(x as u32, y as u32, 0x6B) & 31 == 0 {
        // A crack in the rock.
        *f = (*f * 205) >> 8;
    }
    // The far faces are blue with the sky's light, the near ones warm.
    if light < peaks::FLAT { palette::mix(c, [58, 66, 96], (peaks::FLAT - light) * 0.5) } else { palette::mix(c, [190, 178, 150], (light - peaks::FLAT) * 0.5) }
}

/// The colour a deep wheel rut darkens the ground toward: wet mud.
const RUT_MUD: Rgb = [70, 56, 44];

/// How deep the wheel ruts are at a pixel: worn by the carts, or the two
/// ruts every old road has - the second pixel in from either edge.
#[inline]
fn rut_depth(w: &World, x: usize, y: usize, g: u8) -> u8 {
    let worn = w.rut_at(x, y);
    if g != G_ROAD {
        return worn;
    }
    let road = |dx: i32, dy: i32| {
        let (px, py) = (x as i32 + dx, y as i32 + dy);
        !w.inside(px, py) || {
            let j = py as usize * w.size + px as usize;
            w.ground[j] == G_ROAD || is_bridge(w.cover[j])
        }
    };
    let inner = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(dx, dy)| road(dx, dy));
    let second = [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|&(dx, dy)| !road(dx, dy));
    if inner && second { worn.max(OLD_RUT) } else { worn }
}

/// Does snow lie on this pixel of open ground? Out in the open it comes
/// first; near a worn road or a building it comes late.
#[inline]
fn snow_lies(w: &World, pal: &Pal, x: usize, y: usize, roll: u32) -> bool {
    let (ground, road, wall) = (pal.snow_ground, pal.snow_road, pal.snow_wall);
    // Most of the time the answer is the same wherever the pixel is.
    if roll >= ground.max(wall) {
        return false;
    }
    if roll < road.min(wall) {
        return true;
    }
    // The heaviest wear close by (the further ring counts half), and whether
    // a building stands within a few pixels.
    const RING: [(i32, i32); 16] =
        [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2), (7, 0), (-7, 0), (0, 7), (0, -7), (5, 5), (-5, 5), (5, -5), (-5, -5)];
    let (mut worn, mut built) = (w.wear[y * w.size + x] as u32, false);
    for (k, (dx, dy)) in RING.iter().enumerate() {
        let (px, py) = (x as i32 + dx, y as i32 + dy);
        if w.inside(px, py) {
            let j = py as usize * w.size + px as usize;
            if stands_up(w.cover[j]) {
                built = true;
            } else {
                worn = worn.max(w.wear[j] as u32 >> (k / 8));
            }
        }
    }
    let sheltered = (worn * 2).min(255);
    roll < if built { wall } else { (ground * (255 - sheltered) + road * sheltered) / 255 }
}

/// What every pixel of the world pass needs to know.
#[derive(Clone, Copy)]
struct Scene<'a> {
    w: &'a World,
    pal: &'a Pal,
    noise: &'a [u8],
    flicker: u32,
    /// How far the rain's bands have blown (`rain_gust`).
    gust: (f32, f32),
    /// Where to look for whatever casts a shadow onto a pixel: offsets toward
    /// the light, nearest first, ending at the first (0, 0). All (0, 0) at
    /// night and from far out, where a shadow a few pixels long is only noise.
    shadow: [(i32, i32); 8],
    /// Close enough to see wheel ruts.
    ruts: bool,
    /// World pixels to a pixel of the frame.
    zoom: i32,
    /// The painted world is drawn under the frame (`Renderer::painted`).
    painted: bool,
}

/// The shadow offsets for this moment. Shadows fall the way the hour hand
/// points - north at noon, south at six in the morning, west at nine, east at
/// three - long when the sun is low and short at midday.
fn shadow_steps(clock: &crate::time::Clock, zoom: i32) -> [(i32, i32); 8] {
    let mut steps = [(0, 0); 8];
    let (rise, set) = clock.sun();
    let t = clock.day_frac();
    if zoom > 2 || t <= rise || t >= set {
        return steps;
    }
    let hour = (t * 24.0) % 12.0;
    let a = hour / 12.0 * std::f32::consts::TAU;
    let (fall_x, fall_y) = (a.sin(), -a.cos());
    let height = ((t - rise) / (set - rise) * std::f32::consts::PI).sin();
    let length = (8.0 - 6.0 * height).round() as usize;
    for (k, step) in steps.iter_mut().enumerate().take(length.clamp(2, 8)) {
        let r = (k + 1) as f32;
        *step = ((-fall_x * r).round() as i32, (-fall_y * r).round() as i32);
    }
    steps
}

#[allow(clippy::too_many_arguments)]
fn world_pass(w: &World, cam: &Camera, pal: &Pal, noise: &[u8], flicker: u32, gust: (f32, f32), shadow: [(i32, i32); 8], (painted, [dirt, woods, land], cut): (bool, [&mut [u8]; 3], &[u8]), frame: &mut Frame) {
    let scene = Scene { w, pal, noise, flicker, gust, shadow, ruts: cam.zoom <= 2, zoom: cam.zoom, painted };
    let (ox, oy) = cam.origin(frame.w, frame.h);
    let z = cam.zoom;
    let size = w.size as i32;
    let fw = frame.w;
    // The frame's pixels that lie on the map, along either axis: from far
    // out most of a frame is the dark beyond its edges, copied in.
    let (xs, ys) = on_map(cam, w.size, fw, frame.h);
    let dark = Beyond::get();
    // (Each thread its own three rows of heights: here, and to either side for the slope.)
    frame.px.par_chunks_mut(fw).zip(dirt.par_chunks_mut(fw)).zip(woods.par_chunks_mut(fw)).zip(land.par_chunks_mut(fw)).zip(cut.par_chunks(fw)).enumerate().with_min_len(rows_at_once(fw)).for_each_init(|| [vec![0.0f32; fw], vec![0.0f32; fw], vec![0.0f32; fw]], |[hill, north, south], (fy, ((((row, dirt), woods), land), cut))| {
        let wy = oy + fy as i32 * z;
        // (Beyond the map: all of a row above or below it, and a row's ends.)
        let xs = if ys.contains(&fy) { xs.clone() } else { 0..0 };
        for (from, to) in [(0, xs.start), (xs.end, fw)] {
            dark.fill(row, fy, (from, to));
            for mask in [&mut *dirt, &mut *woods, &mut *land] {
                mask[from..to].fill(0);
            }
        }
        if !xs.is_empty() {
            let (x, y) = (ox + xs.start as i32 * z + z / 2, wy + z / 2);
            w.height_row(x, y, z, &mut hill[xs.clone()]);
            w.height_row(x - 12, y - 12, z, &mut north[xs.clone()]);
            w.height_row(x + 12, y + 12, z, &mut south[xs.clone()]);
        }
        for (fx, px) in row.iter_mut().enumerate().take(xs.end).skip(xs.start) {
            let wx = ox + fx as i32 * z;
            // Sample the middle of the block this framebuffer pixel covers.
            let (sx, sy) = (wx + z / 2, wy + z / 2);
            let wear = if z == 1 {
                w.wear[sy as usize * w.size + sx as usize]
            } else {
                // Thin paths must not vanish when zoomed out: take the block maximum.
                // From very far out every other row (or every fourth) is enough.
                let (x0, x1) = (wx.max(0) as usize, (wx + z).min(size) as usize);
                let mut m = 0u8;
                // (One pass over the wear and the ground together.) An old
                // road shows from afar like a worn one.
                let mut road = false;
                for yy in (wy.max(0)..(wy + z).min(size)).step_by((z as usize / 8).max(1)) {
                    let r = yy as usize * w.size + x0..yy as usize * w.size + x1;
                    for (&wear, &ground) in w.wear[r.clone()].iter().zip(&w.ground[r]) {
                        m = m.max(wear);
                        road |= is_laid(ground);
                    }
                }
                if road { m.max(crate::config::WEAR_PACKED) } else { m }
            };
            let snowed;
            (*px, snowed) = world_pixel(&scene, sx as usize, sy as usize, wear, hill[fx], south[fx] - north[fx], if painted { cut[fx] } else { 0 });
            if painted {
                let i = sy as usize * w.size + sx as usize;
                // (A moat's water is the window's water that never freezes,
                // as the sea's, 8; a wall, stakes and a bridge are its
                // strips, 7; a work floor is bare earth; snow is 20.)
                let (bare, lay) = match w.cover[i] {
                    // (A site, all of it, bare earth under its picture.)
                    _ if cut[fx] == 3 => (255, 0),
                    M_YARD => (255, 0),
                    // (A kitchen garden's beds dug earth, its plants drawn on it.)
                    C_GARDEN | M_GARDEN => (255, if snowed { 20 } else { 0 }),
                    // (Near, a field's crop of any kind and age is tilled
                    // soil, 9, its plants drawn on it one by one; stubble
                    // 12 as ever. From `FIELD_ZOOM` out, each its tiled
                    // picture: `field_of`.)
                    c if z < crate::config::FIELD_ZOOM && is_crop(c) => (dirt_of(w.ground[i], wear), if snowed { 20 } else { 9 }),
                    c if cut[fx] == 2 && strip_cover(c) => (0, if c == M_MOAT { 8 } else { 7 }),
                    c => (dirt_of(w.ground[i], wear), if snowed { 20 } else { field_of(c).unwrap_or_else(|| land_of(w.ground[i])) }),
                };
                (dirt[fx], woods[fx], land[fx]) = if px[3] == 0 { (bare, w.canopy[i], lay) } else { (0, 0, 0) };
            }
        }
    });
}

/// Painted, the buildings in view drawn as pictures (`pictures::placed`):
/// where each lies, and its footprint's pixels in the frame (`cut`, 1; a
/// site's, all of it, 3). At the nearest view the pixels of the things by
/// their doors the window paints (`whole_things`) too, 4.
fn painted_buildings(game: &Game, cam: &Camera, (fw, fh): (usize, usize), cut: &mut [u8], placed: &mut Vec<pictures::Placed>) {
    cut.fill(0);
    let (ox, oy) = cam.origin(fw, fh);
    let z = cam.zoom;
    let (x1, y1) = ((ox + fw as i32 * z) as f32, (oy + fh as i32 * z) as f32);
    for b in game.buildings.iter().flatten() {
        let Some(p) = pictures::placed(b) else { continue };
        // (Half the picture's diagonal: all of it, however it is turned.)
        let reach = pictures::PICTURES[p.picture].side * 0.71;
        if p.x + reach < ox as f32 || p.x - reach > x1 || p.y + reach < oy as f32 || p.y - reach > y1 {
            continue;
        }
        placed.push(p);
        // (Kept, a tile's own masks say where: `kept::Kept`.)
        if cut.is_empty() {
            continue;
        }
        // (Its work floor - a yard - stays the frame's, with what stands on
        // it; a site's is site.)
        let site = p.built < 1.0;
        let yard = b.pose.floor_part().map(|k| b.pose.parts()[k]).filter(|_| !site);
        let slots = b.slots();
        b.pose.pixels(0.0, |x, y, u, v| {
            if yard.is_some_and(|f| f.holds(u, v, 0.0)) {
                return;
            }
            let (fx, fy) = ((x - ox).div_euclid(z), (y - oy).div_euclid(z));
            if fx >= 0 && fy >= 0 && (fx as usize) < fw && (fy as usize) < fh {
                // (Ash of its own plan - a fire's bed, a forge's soot - is
                // the picture's, 5; ash a fire has left stays the frame's.)
                let own_ash = !site && game.world.inside(x, y) && game.world.cover[game.world.idx(x as usize, y as usize)] == M_ASH && b.pose.own_ash(b.style, slots, u, v);
                cut[fy as usize * fw + fx as usize] = if site { 3 } else if own_ash { 5 } else { 1 };
            }
        });
    }
    if cut.is_empty() || z != 1 {
        return;
    }
    for b in game.buildings.iter().flatten() {
        let reach = b.pose.reach_all() + 2.0;
        if b.pose.x + reach < ox as f32 || b.pose.x - reach > x1 || b.pose.y + reach < oy as f32 || b.pose.y - reach > y1 {
            continue;
        }
        whole_things(&game.world, &b.pose, |_, _, px| {
            for &(x, y) in px {
                let (fx, fy) = (x - ox, y - oy);
                if fx >= 0 && fy >= 0 && (fx as usize) < fw && (fy as usize) < fh {
                    cut[fy as usize * fw + fx as usize] = 4;
                }
            }
        });
        // (A rail's sides painted whole, `whole_rails`: their pixels open.)
        let mut whole = [true; 5];
        b.pose.rails(|x, y, _, _, side, _| {
            whole[side as usize] &= game.world.inside(x, y) && RAIL_COVER.contains(&game.world.cover[game.world.idx(x as usize, y as usize)]);
        });
        b.pose.rails(|x, y, _, _, side, _| {
            let (fx, fy) = (x - ox, y - oy);
            if whole[side as usize] && fx >= 0 && fy >= 0 && (fx as usize) < fw && (fy as usize) < fh {
                cut[fy as usize * fw + fx as usize] = 5;
            }
        });
    }
}

/// Calls `f(thing, across, pixels)` for each thing by a building's door
/// (`Pose::yard_things`), each of a farm's hives and a smithy's anvil
/// (`Pose::anvil`) that stands whole on the map - every pixel of it as it
/// was stamped, none left out for a door's cell or under another building,
/// a farm's hives once set out: what it is, whether its long side lies
/// along the building's v, and its pixels.
fn whole_things(w: &World, pose: &Pose, mut f: impl FnMut(Thing, bool, &[(i32, i32)])) {
    let stamped = |x: i32, y: i32, m: &[u8]| w.inside(x, y) && m.contains(&w.cover[y as usize * w.size + x as usize]);
    // (Each pixel: its thing's number, the thing, which way, where, whether stamped.)
    let mut all: Vec<(u16, Thing, bool, (i32, i32), bool)> = Vec::new();
    pose.yard_things(|x, y, m, piece| {
        if let Some(p) = piece {
            all.push((p.n, p.thing, p.across, (x, y), stamped(x, y, &[m])));
        }
    });
    if pose.kind == Kind::Farm {
        let mut k = 0u16;
        pose.hives(|x, y, _| {
            all.push((u16::MAX - 4 + k / 9, Thing::Hive, false, (x, y), stamped(x, y, &[M_HIVE, M_HIVE + 1])));
            k += 1;
        });
    }
    pose.anvil(|x, y| all.push((u16::MAX, Thing::Anvil, pose.yard_turned(), (x, y), stamped(x, y, &[M_ORE]))));
    pose.mushroom_racks(|x, y| all.push((u16::MAX - 5, Thing::MushroomRacks, false, (x, y), stamped(x, y, &[M_FRAME, M_LOGS, M_LIME, M_RUST, M_YARD]))));
    pose.floor_things(|x, y, n, thing, across, m| all.push((u16::MAX - 20 + n, thing, across, (x, y), stamped(x, y, m))));
    let mut px = Vec::new();
    for run in all.chunk_by(|a, b| a.0 == b.0) {
        if run.iter().all(|p| p.4) {
            px.clear();
            px.extend(run.iter().map(|p| p.3));
            f(run[0].1, run[0].2, &px);
        }
    }
}

/// Painted, at the nearest view: the things by the doors in view and the
/// smithies' anvils (`whole_things`), each its picture over the hole the
/// frame leaves for it (`cut` 4) - in the middle of its pixels, its long
/// side along theirs and as long as `Pose::yard` stamps it, a little more
/// (`figure::THING`).
fn things_pass(game: &Game, cam: &Camera, (fw, fh): (usize, usize), out: &mut Vec<figure::Beast>) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let (ox, oy) = cam.origin(fw, fh);
    let (x1, y1) = ((ox + fw as i32 * cam.zoom) as f32, (oy + fh as i32 * cam.zoom) as f32);
    for b in game.buildings.iter().flatten() {
        let p = &b.pose;
        let reach = p.reach_all() + 2.0;
        if p.x + reach < ox as f32 || p.x - reach > x1 || p.y + reach < oy as f32 || p.y - reach > y1 {
            continue;
        }
        whole_things(&game.world, p, |thing, across, px| {
            let n = px.len() as f32;
            let (sx, sy) = px.iter().fold((0.0, 0.0), |(sx, sy), &(x, y)| (sx + x as f32 + 0.5, sy + y as f32 + 0.5));
            // Its look; how many pixels long `Pose::yard` stamps it (a bench
            // or a seat a pixel wide, as many as it has); how much of the
            // picture's width its plan fills (`tools/people_plans.py`, of
            // 128); the rack turned round, its pole by the house; a dark
            // bench darker, an alehouse's table warmer than its pale picture.
            let (pick, long, wide, turn, load) = match thing {
                Thing::Barrel => (figure::GOOD_BARREL, 2.0, 108.0, 0.0, None),
                Thing::WaterBarrel => (figure::GOOD_BARREL, 3.0, 108.0, 0.0, None),
                Thing::Crate => (figure::GOOD_CRATE, 3.0, 108.0, 0.0, None),
                Thing::StoneCrate => (figure::GOOD_OPEN_CRATE, 3.0, 108.0, 0.0, Some(figure::STONE_LOAD)),
                Thing::Basket => (figure::GOOD_BASKET, 3.0, 108.0, 0.0, None),
                Thing::Bench => (figure::THING_BENCH, n, 120.0, 0.0, None),
                Thing::DarkBench => (figure::THING_BENCH, n, 120.0, 0.0, Some([84, 62, 44])),
                Thing::WashingLine => (figure::THING_WASHING, 9.0, 120.0, 0.0, None),
                Thing::HayBale => (figure::THING_HAY, 2.0, 76.0, 0.0, None),
                Thing::Trough => (figure::THING_TROUGH, 6.0, 120.0, 0.0, None),
                Thing::Woodpile => (figure::THING_WOODPILE, 12.0, 128.0, 0.0, None),
                Thing::ChoppingBlock => (figure::THING_BLOCK, 3.0, 104.0, 0.0, None),
                Thing::Hive => (figure::THING_HIVE, 3.0, 104.0, 0.0, None),
                Thing::AleTable => (figure::THING_TABLE, 4.0, 124.0, 0.0, Some([130, 96, 64])),
                Thing::LogSeat => (figure::THING_SEAT, n, 120.0, 0.0, None),
                Thing::SmokingRack => (figure::THING_RACK, 7.0, 120.0, PI, None),
                Thing::Anvil => (figure::THING_ANVIL, 2.0, 120.0, 0.0, None),
                Thing::MushroomRacks => (figure::THING_MUSHROOM_RACKS, 13.0, 117.0, PI, None),
                Thing::Quench => (figure::THING_TROUGH, 4.0, 120.0, 0.0, None),
                Thing::Coal => (figure::GOOD_HEAP, 2.0, 112.0, 0.0, Some(load_tone(Cargo::Coal))),
                Thing::ToolRack => (figure::THING_TOOL_RACK, 5.0, 120.0, 0.0, None),
                Thing::Grindstone => (figure::THING_GRINDSTONE, 3.0, 112.0, 0.0, None),
                Thing::MailStand => (figure::THING_MAIL_STAND, 1.0, 100.0, 0.0, None),
                Thing::OreHeap => (figure::GOOD_HEAP, 2.0, 112.0, 0.0, Some(load_tone(Cargo::IronOre))),
                Thing::Slag => (figure::GOOD_HEAP, 2.0, 112.0, 0.0, Some([104, 98, 92])),
            };
            let heading = p.dy.atan2(p.dx) - if across { FRAC_PI_2 } else { 0.0 } + turn;
            let scale = (long + 0.3) * 128.0 / wide;
            out.push(figure::Beast { x: sx / n, y: sy / n, heading, kind: figure::THING, pick, scale, load, lift: 0.0, club: 0.0 });
        });
        // Its rails (`whole_rails`): a painted strip along each straight
        // side, as long and as thick as the frame's pixels of it.
        whole_rails(&game.world, p, |split, (u0, u1), (v0, v1)| {
            let (along_u, (along, across)) = if u1 - u0 >= v1 - v0 { (true, (u1 - u0, v1 - v0)) } else { (false, (v1 - v0, u1 - u0)) };
            let (x, y) = p.world((u0 + u1) / 2.0, (v0 + v1) / 2.0);
            let (ax, ay) = if along_u { p.world(1.0, 0.0) } else { p.world(0.0, 1.0) };
            let heading = (ay - p.y).atan2(ax - p.x);
            out.push(figure::Beast { x, y, heading, kind: figure::RAIL, pick: split as u8, scale: across + 1.0, load: None, lift: along + 1.0, club: 0.0 });
        });
    }
}

/// What the frame stamps as a rail of a yard or a work floor
/// (`Pose::rails`).
const RAIL_COVER: [u8; 6] = [M_PLANK, M_PLANK + 1, M_PLANK + 2, M_FRAME, M_LOGS, M_STAKE];

/// Calls `f(split, (u0, u1), (v0, v1))` for each straight side of a yard's
/// or a work floor's rail (`Pose::rails`) whose pixels all lie on the map
/// as stamped (none charred or under another building): which rail, and
/// how far its pixels' middles reach in the building's terms.
fn whole_rails(w: &World, pose: &Pose, mut f: impl FnMut(bool, (f32, f32), (f32, f32))) {
    let mut sides: [(bool, bool, [f32; 4]); 5] = [(true, false, [f32::MAX, f32::MIN, f32::MAX, f32::MIN]); 5];
    let mut any = false;
    pose.rails(|x, y, u, v, side, split| {
        let s = &mut sides[side as usize];
        s.0 &= w.inside(x, y) && RAIL_COVER.contains(&w.cover[y as usize * w.size + x as usize]);
        s.1 = split;
        s.2 = [s.2[0].min(u), s.2[1].max(u), s.2[2].min(v), s.2[3].max(v)];
        any = true;
    });
    if !any {
        return;
    }
    for &(whole, split, [u0, u1, v0, v1]) in &sides {
        if whole && u0 <= u1 {
            f(split, (u0, u1), (v0, v1));
        }
    }
}

/// Painted, the walls, stakes and bridges in view (`Strip`), and the
/// pixels of their finished sections and of the moats' in view in the frame
/// (`cut`, 2, where no picture is), which it leaves open. (A section going
/// up, or breached, is the frame's, as a building's site is: a row of
/// stakes half raised is churned earth there, like the earth between them.)
fn painted_strips(game: &Game, cam: &Camera, (fw, fh): (usize, usize), cut: &mut [u8], strips: &mut Vec<Strip>) {
    let (ox, oy) = cam.origin(fw, fh);
    let z = cam.zoom;
    let (x0, y0, x1, y1) = (ox as f32 - 16.0, oy as f32 - 16.0, (ox + fw as i32 * z) as f32 + 16.0, (oy + fh as i32 * z) as f32 + 16.0);
    let mut mark = |x: i32, y: i32| {
        if cut.is_empty() {
            return;
        }
        let (fx, fy) = ((x - ox).div_euclid(z), (y - oy).div_euclid(z));
        if fx >= 0 && fy >= 0 && (fx as usize) < fw && (fy as usize) < fh && cut[fy as usize * fw + fx as usize] == 0 {
            cut[fy as usize * fw + fx as usize] = 2;
        }
    };
    let turrets: Vec<(f32, f32)> = game.lines.iter().flatten().flat_map(|l| l.corners.iter().map(|c| (c.x, c.y))).filter(|c| c.0 > x0 - 16.0 && c.0 < x1 + 16.0 && c.1 > y0 - 16.0 && c.1 < y1 + 16.0).collect();
    for (i, l) in game.lines.iter().enumerate() {
        let Some(l) = l else { continue };
        if !l.samples.iter().any(|p| p.x > x0 && p.x < x1 && p.y > y0 && p.y < y1) {
            continue;
        }
        if l.kind != Kind::Moat {
            strips.push(Strip::Line(i as u16));
        }
        // (A corner's turret is the frame's: the strip is only as wide as
        // the wall, and a round turret is not a length of it. Any wall's:
        // where a wall's end sits on this one, the turret is that wall's.)
        let turret = |x: u16, y: u16| turrets.iter().any(|c| (x as f32 + 0.5 - c.0).hypot(y as f32 + 0.5 - c.1) <= crate::config::TURRET_R);
        for b in l.sections.iter().filter_map(|&b| game.buildings.get(b as usize)?.as_ref()).filter(|b| b.built) {
            for &(x, y, ..) in b.line.as_deref().map_or(&[][..], |p| &p.px) {
                if !turret(x, y) {
                    mark(x as i32, y as i32);
                }
            }
        }
    }
    for (i, b) in game.buildings.iter().enumerate() {
        // (A stone bridge is the frame's: the strip is a wooden one's planks.)
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind() == Kind::Bridge && b.style != crate::sim::building::STONE_BRIDGE) else { continue };
        let reach = b.pose.radius();
        if b.pose.x + reach < x0 || b.pose.x - reach > x1 || b.pose.y + reach < y0 || b.pose.y - reach > y1 {
            continue;
        }
        strips.push(Strip::Bridge(i as u16));
        b.pose.pixels(0.0, |x, y, _, _| mark(x, y));
    }
}

/// What the painted window lays a strip over, or its water, in a line's or
/// a bridge's pixels (`painted_strips`): a stone wall's masonry, its
/// walkway's flags, stakes and the earth they stand in, a moat's water, a
/// bridge's deck and rails. (A wall's stairs, a moat's banks and what is
/// still a trench stay the frame's.)
#[inline]
fn strip_cover(c: u8) -> bool {
    is_stone_wall(c) || matches!(c, M_MOAT | M_SPIKE | M_CHURNED) || is_bridge(c)
}

/// The ground the painted world paints (`Renderer::painted`): grass, poor
/// soil, bare earth, the old roads, rock with its coal and iron, sand,
/// gravel, paving and water. The mountains are drawn in the frame as they
/// always were.
#[inline]
fn painted_ground(g: u8) -> bool {
    matches!(g, G_GRASS | G_GRASS_DRY | G_DIRT | G_ROAD | G_ROCK | G_COAL | G_IRON | G_SAND | G_GRAVEL | G_PAVED | G_WATER | G_DEEP | G_SEA | G_DITCH)
}

/// Painted, which of the window's textures lies on open ground, besides
/// the grass and the earth (0): rock 1, sand 2, gravel 3, paving 4,
/// shallow water 5 (a stream's thin top too), deep water 6, the sea 8 (deep
/// water that never freezes, as a moat's); a coal seam 21 and an iron
/// vein 22 (rock with veins through it).
fn land_of(g: u8) -> u8 {
    match g {
        G_COAL => 21,
        G_IRON => 22,
        G_ROCK => 1,
        G_SAND => 2,
        G_GRAVEL => 3,
        G_PAVED => 4,
        G_WATER | G_DITCH => 5,
        G_DEEP => 6,
        G_SEA => 8,
        _ => 0,
    }
}

/// Painted, which of the window's field textures lies on a field's
/// cover (`Renderer::land`): each crop young (sown, its shoots:
/// stages 1 and 2), growing (3 to 5) and ripe (6 and 7) - wheat 9 to 11,
/// potatoes 13 to 15, hemp 17 to 19 - and stubble 12. (A kitchen garden is
/// dug earth: its plants are the painted world's own.)
fn field_of(c: u8) -> Option<u8> {
    if is_crop(c) {
        Some(9 + crop_of(c) * 4 + match c & 7 { 1 | 2 => 0, 3..=5 => 1, _ => 2 })
    } else {
        match c {
            C_STUBBLE => Some(12),
            _ => None,
        }
    }
}

/// A pixel of water drawn bright, if it is one: a trickle down a
/// mountainside, foaming as it runs; surf breaking on the shore; rain
/// rippling it, as it does the puddles - the harder it rains, the more,
/// most under the bands sweeping over, in the water's shade `lvl`.
/// (Painted, these stay the frame's, over the painted water.)
fn glint(scene: &Scene, x: usize, y: usize, g: u8, lvl: usize) -> Option<Rgb> {
    let Scene { w, pal, noise, flicker, .. } = *scene;
    if !is_water(g) {
        return None;
    }
    let near = |(dx, dy): &(i32, i32)| {
        let (px, py) = (x as i32 + dx, y as i32 + dy);
        w.inside(px, py).then(|| w.ground[py as usize * w.size + px as usize])
    };
    const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let water = pal.ground[g as usize][0];
    if g == G_WATER && SIDES.iter().filter(|d| near(d) == Some(G_MOUNTAIN)).count() >= 2 {
        Some(palette::mix(water, [214, 228, 238], if hash2(x as u32, y as u32, flicker / 4) & 3 == 0 { 0.8 } else { 0.55 }))
    } else if g == G_WATER && scene.ruts && hash2(x as u32, y as u32, flicker / 4) & 3 == 0 && SIDES.iter().any(|d| near(d).is_some_and(|n| !is_water(n))) {
        Some(palette::mix(water, [214, 224, 230], 0.6))
    } else if scene.ruts && pal.rain > 0.0 && (hash2(x as u32, y as u32, flicker) & 255) < (pal.rain * (1.0 + 30.0 * rain_gust(noise, scene.gust, x as f32, y as f32))) as u32 {
        Some(palette::mix(pal.ground[g as usize][lvl], [220, 228, 234], 0.5))
    } else {
        None
    }
}

/// How worn ground is, 0 up to trampled to 1 packed.
#[inline]
fn worn_share(wear: u8) -> f32 {
    (wear.saturating_sub(WEAR_TRAMPLED) as f32 / (WEAR_PACKED - WEAR_TRAMPLED) as f32).min(1.0)
}

/// How bare painted ground is, 0 grass to 255 earth: by its wear, from
/// trampled to packed; bare earth and the old roads all earth.
#[inline]
fn dirt_of(g: u8, wear: u8) -> u8 {
    if g == G_DIRT || g == G_ROAD {
        return 255;
    }
    (wear.saturating_sub(WEAR_TRAMPLED) as u32 * 255 / (WEAR_PACKED - WEAR_TRAMPLED) as u32).min(255) as u8
}

/// Cracks in the ground at every node a mine or a quarry can stand on (the
/// owner, 2026-11-29: "a in game indication where the mines/quarry can be
/// built"), whatever is in hand: a few fissures out from the node's middle
/// to about NODE_REACH, each wandering and some forking, widest and darkest
/// at the middle - the same for that node every time (by its place). A pale
/// lip along each (its lit edge) shows them on a coal seam's black as the
/// dark does on rock. Only on open ground: a building, a tree's crown and
/// water hide them, so a worked node shows what its mine leaves bare.
fn cracks_pass(w: &World, cam: &Camera, frame: &mut Frame) {
    use std::f32::consts::TAU;
    const CRACK: Rgb = [20, 18, 20];
    const LIP: Rgb = [176, 170, 158];
    // (How far a fissure runs at most, how often it turns, and the share
    // of its length it is two pixels wide.)
    const LONGEST: f32 = NODE_REACH + 6.0;
    const TURN_EVERY: u32 = 4;
    const WIDE: f32 = 0.45;
    let (fw, fh) = (frame.w, frame.h);
    let margin = (LONGEST / cam.zoom as f32).ceil() as i32 + 1;
    // Zoomed out, a frame pixel to every `z` world pixels across: a pit
    // looked at there, a fissure marked every `z`th step, its dark as deep
    // as `z` marks laid over each other (2026-12-06: 15 ms a frame at 1:8).
    let z = cam.zoom.max(1);
    let open_ground = |x: i32, y: i32| {
        w.inside(x, y) && {
            let i = w.idx(x as usize, y as usize);
            w.cover[i] == C_NONE && w.canopy[i] == 0 && !is_water(w.ground[i])
        }
    };
    let mut marks: Vec<(i32, i32, u32)> = Vec::new();
    for &(x, y, ore) in &w.nodes {
        let (cx, cy) = cam.to_frame(fw, fh, x, y);
        if cx < -margin || cy < -margin || cx > fw as i32 + margin || cy > fh as i32 + margin {
            continue;
        }
        // A sulphur node is a pit, not cracks (the owner, 2026-11-30: "a
        // pit hole like design instead of cracks, sulphur yellow, brown,
        // steamy"): a dark hole, its brown wall, a crust of yellow round
        // its ragged lip and specks of it beyond - the same for that node
        // every time. (Its steam: `particles`.)
        // A crystal vein the same (`config::MAGIC`): grey rock, and blue
        // crystal round the lip - the owner's colour, 2026-12-01.
        if ore == crate::world::ORE_SULPHUR || ore == crate::world::ORE_CRYSTAL {
            let crystal = ore == crate::world::ORE_CRYSTAL;
            let hole: Rgb = if crystal { [18, 20, 28] } else { [24, 19, 14] };
            let wall: [Rgb; 2] = if crystal { [[104, 102, 108], [70, 70, 78]] } else { [[92, 64, 34], [62, 43, 24]] };
            let crust: [Rgb; 3] = if crystal { [[176, 226, 255], [112, 178, 240], [64, 110, 196]] } else { [[236, 212, 76], [208, 178, 52], [168, 132, 44]] };
            let reach = SULPHUR_PIT as i32 + 4;
            for dy in (-reach..=reach).step_by(z as usize) {
                for dx in (-reach..=reach).step_by(z as usize) {
                    let (px, py) = (x.floor() as i32 + dx, y.floor() as i32 + dy);
                    if !open_ground(px, py) {
                        continue;
                    }
                    // (The lip wanders in and out round the pit, by the angle.)
                    let (fx, fy) = (dx as f32, dy as f32 * 1.15);
                    let turn = (fy.atan2(fx) / TAU + 0.5) * 11.0;
                    let corner = |k: u32| hash01(x as u32 + k % 11, y as u32, 0x5F17);
                    let (a, b) = (corner(turn as u32), corner(turn as u32 + 1));
                    let lip = SULPHUR_PIT * (0.82 + 0.3 * (a + (b - a) * turn.fract()));
                    let d = fx.hypot(fy) / lip;
                    let grain = hash01(px as u32, py as u32, 0x5F18);
                    let (colour, alpha) = if d < 0.42 {
                        (hole, 245)
                    } else if d < 0.74 {
                        (wall[(d > 0.58) as usize ^ (grain < 0.2) as usize], 235)
                    } else if d < 1.0 {
                        (crust[(grain * 2.99) as usize], 225)
                    } else if d < 1.4 && grain < 0.75 - d * 0.5 {
                        (crust[1 + (grain * 20.0) as usize % 2], 150)
                    } else {
                        continue;
                    };
                    let (fx, fy) = cam.to_frame(fw, fh, px as f32 + 0.5, py as f32 + 0.5);
                    frame.blend(fx, fy, colour, alpha);
                }
            }
            continue;
        }
        let roll = |k: u32| hash01(x as u32, y as u32, 0xC4AC + k);
        let arms = 5 + (roll(0) * 3.0) as u32;
        // Each fissure still to draw: where it starts, its heading, how
        // long, how dark at its start, and whether it is one from the
        // middle (which is wide at first, and may fork).
        let mut open: Vec<((f32, f32), f32, f32, f32, bool)> =
            (0..arms).map(|a| ((x, y), (a as f32 + roll(1 + a)) / arms as f32 * TAU, LONGEST * (0.55 + 0.45 * roll(20 + a)), 1.0, true)).collect();
        marks.clear();
        let mut drawn = 0;
        while let Some(((mut px, mut py), mut heading, long, dark, main)) = open.pop() {
            drawn += 1;
            let salt = 100 * drawn;
            for step in 0..long as u32 {
                if step % TURN_EVERY == 0 {
                    heading += (roll(salt + step) - 0.5) * 1.3;
                }
                if main && step == (long * 0.45) as u32 && roll(salt + 97) < 0.7 {
                    let side = if roll(salt + 98) < 0.5 { -0.9 } else { 0.9 };
                    open.push(((px, py), heading + side, long * 0.4, dark * 0.8, false));
                }
                px += heading.cos();
                py += heading.sin();
                if step % z as u32 != 0 {
                    continue;
                }
                let mut alpha = (dark * (236.0 - 96.0 * step as f32 / long)) as u32;
                if z > 1 {
                    alpha = (255.0 * (1.0 - (1.0 - alpha as f32 / 255.0).powi(z))) as u32;
                }
                marks.push((px.floor() as i32, py.floor() as i32, alpha));
                if main && (step as f32) < long * WIDE {
                    marks.push(((px - heading.sin()).floor() as i32, (py + heading.cos()).floor() as i32, alpha));
                }
            }
        }
        // The lips first, so no fissure's lip lies over another's dark.
        for (lip, &(dx, dy)) in [(true, &(1, 1)), (false, &(0, 0))] {
            for &(mx, my, alpha) in &marks {
                if open_ground(mx, my) && open_ground(mx + dx, my + dy) {
                    let (fx, fy) = cam.to_frame(fw, fh, (mx + dx) as f32 + 0.5, (my + dy) as f32 + 0.5);
                    if lip {
                        frame.blend(fx, fy, LIP, alpha / 3);
                    } else {
                        frame.blend(fx, fy, CRACK, alpha);
                    }
                }
            }
        }
    }
}

/// How fast the rain's heavy bands blow over, against the wind's speed
/// (`particles::wind`, 2 to 11): 8 to 44 world pixels a second (until
/// 2026-11-21 three times that).
const GUST_SPEED: f32 = 4.0;
/// A gust offset this far along either axis gives the same bands as none: a
/// whole number of the noise's tiles in both of `rain_gust`'s layers.
const GUST_WRAP: f32 = 12_800.0;

/// How hard the rain falls at a world point, against the shower's own
/// strength: 0 in a lull, 1 under a heavy band (patches some 15 to 160
/// world pixels across). Two layers of the noise blow with the wind, the
/// broad one slower and veering off to one side, so the bands change shape
/// as they sweep over rather than sliding past as one piece.
pub(crate) fn rain_gust(noise: &[u8], (gx, gy): (f32, f32), x: f32, y: f32) -> f32 {
    let at = |x: f32, y: f32| noise[((y.floor() as i64 & (NOISE as i64 - 1)) as usize) * NOISE + (x.floor() as i64 & (NOISE as i64 - 1)) as usize] as f32 / 255.0;
    let (bx, by) = (gx * 0.5 - gy * 0.3, gy * 0.5 + gx * 0.3);
    let v = at((x - gx) * 0.6, (y - gy) * 0.6) * 0.6 + at((x - bx) * 0.2 + 97.0, (y - by) * 0.2 + 31.0) * 0.4;
    smoothstep(0.25, 0.75, v)
}

/// How far the clouds glide each tick, in world pixels (x, y).
const CLOUD_DRIFT: (f32, f32) = (0.06, 0.024);

/// The shadows of clouds drifting over the land: soft-edged patches of shade
/// on everything, in a pattern laid over the whole world that moves on with
/// the clock. The more cloud, the more shade; none at night or in the rain.
/// The clouds' shadows, if any fall in this view: how far they have
/// drifted (x, y), where in the noise their edge is and how deep their shade.
pub fn clouds(game: &Game, cam: &Camera, pal: &Pal) -> Option<[f32; 4]> {
    if cam.zoom > 4 || pal.cloud < 0.02 || pal.daylight < 0.05 {
        return None;
    }
    // The whole pattern glides one way, as a piece: a cloud keeps its shape
    // and moves on across the land, out of sight and off the map.
    Some([game.clock.tick as f32 * CLOUD_DRIFT.0, game.clock.tick as f32 * CLOUD_DRIFT.1, 250.0 - pal.cloud * 130.0, 0.2 * pal.daylight])
}

/// How much of the light the clouds leave at world (wx, wy), of 1
/// (`clouds`' drift, edge and depth; as `clouds_pass`, not dithered).
pub fn cloud_shade(noise: &[u8], [drift_x, drift_y, edge, depth]: [f32; 4], wx: f32, wy: f32) -> f32 {
    let cell = |v: f32| (v as i32 & (NOISE as i32 - 1)) as usize;
    let (cx, cy) = (wx - drift_x, wy - drift_y);
    let v = noise[cell(cy * 0.25) * NOISE + cell(cx * 0.25)] as f32 * 0.6 + noise[cell(cy * 0.1) * NOISE + cell(cx * 0.1)] as f32 * 0.4;
    1.0 - depth * crate::rng::smoothstep(edge - 14.0, edge + 14.0, v)
}

/// The clouds' noise (`NOISE` across, tiling), for the window's shader.
pub const CLOUD_NOISE: usize = NOISE;

fn clouds_pass(game: &Game, cam: &Camera, pal: &Pal, noise: &[u8], frame: &mut Frame) {
    let Some([drift_x, drift_y, edge, depth]) = clouds(game, cam, pal) else { return };
    let (ox, oy) = cam.origin(frame.w, frame.h);
    let z = cam.zoom as f32;
    let fw = frame.w;
    // (A tracked frame: only what is drawn on it, in the squares drawn on.)
    let (across, marks) = (frame.squares().0, frame.marks.clone());
    // (The noise's place for a coordinate: it tiles, NOISE across.)
    let cell = |v: f32| (v as i32 & (NOISE as i32 - 1)) as usize;
    // (No shadow falls on the dark beyond the map's edges: `Beyond`.)
    let (xs, ys) = on_map(cam, game.world.size, fw, frame.h);
    frame.px.par_chunks_mut(fw).enumerate().skip(ys.start).take(ys.len()).with_min_len(rows_at_once(fw)).for_each(|(fy, row)| {
        if !marks.is_empty() && marks[(fy / MARK) * across..][..across].iter().all(|&m| m == 0) {
            return;
        }
        let wy = oy as f32 + (fy as f32 + 0.5) * z;
        // (The two rows of the noise this row of the frame runs along.)
        let cy = wy - drift_y;
        let (fine, broad) = (&noise[cell(cy * 0.25) * NOISE..][..NOISE], &noise[cell(cy * 0.1) * NOISE..][..NOISE]);
        for (fx, p) in (xs.start as u32..).zip(row[xs.clone()].iter_mut()) {
            if !marks.is_empty() && p[3] == 0 {
                continue;
            }
            let wx = ox as f32 + (fx as f32 + 0.5) * z;
            let cx = wx - drift_x;
            let v = fine[cell(cx * 0.25)] as f32 * 0.6 + broad[cell(cx * 0.1)] as f32 * 0.4;
            // (Too thin a cloud to shade this pixel however the dither falls.)
            if v + 7.5 <= edge - 14.0 {
                continue;
            }
            let dither = (hash2(fx, fy as u32, 11) & 15) as f32 - 7.5;
            let shade = crate::rng::smoothstep(edge - 14.0, edge + 14.0, v + dither);
            if shade > 0.0 {
                let m = 1.0 - depth * shade;
                for k in 0..3 {
                    p[k] = (p[k] as f32 * m) as u8;
                }
            }
        }
    });
}

/// Logs felled and lying at a building; a storage yard's crates.
/// Stock you can see (`Pose::piles`): each pile's cells filled by what it
/// counts, back row first, in the colour of what is in it - a store's in the
/// colours of the goods it holds, by their shares.
/// The stacks of goods lying where the player pulled a building down
/// (`Kind::Stack`): a heap of each good it holds, in the good's own colours
/// (`load_colour`), the more of it the bigger - two to six pixels across -
/// gathered round its middle, the most first, with a shadow to the
/// south-east.
fn stacks_pass(game: &Game, cam: &Camera, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    // (Where each heap lies from the middle, the first there.)
    const PLACES: [(f32, f32); 9] = [(0.0, 0.0), (7.0, 1.0), (-7.0, 0.0), (1.0, 7.0), (-1.0, -7.0), (7.0, -6.0), (-6.0, 7.0), (7.0, 7.0), (-7.0, -7.0)];
    for &s in &game.stacks {
        let Some(b) = game.buildings[s as usize].as_ref() else { continue };
        let (fx, fy) = cam.to_frame(frame.w, frame.h, b.pose.x, b.pose.y);
        if fx < -16 || fy < -16 || fx > frame.w as i32 + 16 || fy > frame.h as i32 + 16 {
            continue;
        }
        let mut goods: Vec<(u32, Cargo)> = Cargo::ALL.iter().map(|&c| (b.goods[c as usize], c)).filter(|&(n, _)| n > 0).collect();
        goods.sort_by(|a, c| c.0.cmp(&a.0).then((a.1 as usize).cmp(&(c.1 as usize))));
        for (k, &(n, cargo)) in goods.iter().take(PLACES.len()).enumerate() {
            let side = ((n as f32).sqrt().round() as i32).clamp(2, 6);
            let (ox, oy) = PLACES[k];
            // (Painted, a heap of the good's picture - loose for what is
            // tipped out, else sacks and crates - tinted to it; `GOOD`.)
            if let Some(out) = beasts.as_deref_mut() {
                let shape = match good_look(cargo) {
                    figure::GOOD_HEAP | figure::GOOD_LOGS | figure::GOOD_STONE => good_look(cargo),
                    _ => figure::GOOD_PILE,
                };
                out.push(figure::Beast { x: b.pose.x + ox, y: b.pose.y + oy, heading: k as f32 * 1.3, kind: figure::GOOD, pick: shape, scale: side as f32 + 0.6, load: Some(load_tone(cargo)), lift: 0.0, club: 0.0 });
                continue;
            }
            let (x0, y0) = (b.pose.x + ox - side as f32 / 2.0, b.pose.y + oy - side as f32 / 2.0);
            for dy in 0..=side {
                for dx in 0..=side {
                    let (wx, wy) = (x0 + dx as f32, y0 + dy as f32);
                    let (px, py) = cam.to_frame(frame.w, frame.h, wx, wy);
                    // (Its shadow: the pixel past its south-east edge.)
                    if dx == side || dy == side {
                        if dx > 0 && dy > 0 {
                            frame.blend(px, py, [12, 10, 8], 90);
                        }
                        continue;
                    }
                    // (A heap, not a block: its corners cut.)
                    let corner = (dx == 0 || dx == side - 1) && (dy == 0 || dy == side - 1) && side > 2;
                    if !corner {
                        frame.put(px, py, load_colour(cargo, wx, wy));
                    }
                }
            }
        }
    }
}

fn piles_pass(game: &Game, cam: &Camera, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    use crate::sim::building::Count;
    if cam.zoom > 2 {
        return;
    }
    let winter = game.clock.season() == crate::time::WINTER;
    let snowed = game.clock.snow() > 0.5;
    // What the market stalls show: the foods the town holds most of.
    let mut wares: Vec<(u32, Cargo)> = crate::sim::npc::MEALS.iter().map(|&c| (game.stock(c), c)).filter(|&(n, _)| n > 0).collect();
    wares.sort_by(|a, b| b.0.cmp(&a.0));
    for b in game.buildings.iter().flatten().filter(|b| b.built && !b.pose.piles().is_empty()) {
        let (bx, by) = cam.to_frame(frame.w, frame.h, b.pose.x, b.pose.y);
        if bx < -60 || by < -60 || bx > frame.w as i32 + 60 || by > frame.h as i32 + 60 {
            continue;
        }
        // (A store's goods by their shares, the most first.)
        let mut held: Vec<(u32, Cargo)> = Cargo::ALL.iter().map(|&c| (b.goods[c as usize], c)).filter(|&(n, _)| n > 0).collect();
        held.sort_by(|a, b| b.0.cmp(&a.0));
        let total: u32 = held.iter().map(|&(n, _)| n).sum();
        for p in b.pose.piles() {
            let n = match p.count {
                // (The racks bare in winter, the counter bare with no keeper.)
                Count::Made if winter => 0,
                Count::Wares if b.workers == 0 => 0,
                Count::Wares => wares.len().min(p.cols as usize * p.rows as usize),
                _ => b.pile_cells(p),
            };
            for k in 0..n {
                let (u, v) = (p.at.0 + (k % p.cols as usize) as f32, p.at.1 + (k / p.cols as usize) as f32);
                let cargo = if p.count == Count::Wares {
                    wares[k].1
                } else if p.count == Count::Fill {
                    let mut share = ((k as u32 * 2 + 1) * total).div_ceil(n as u32 * 2);
                    held.iter().find(|&&(h, _)| {
                        let here = share <= h;
                        share = share.saturating_sub(h);
                        here
                    }).map_or(p.cargo, |&(_, c)| c)
                } else {
                    p.cargo
                };
                let (x, y) = b.pose.yard_point((u, v));
                // (Painted, each its picture a little larger than its pixel,
                // so a pile's lie against each other: `GOOD`; no snow.)
                if let Some(out) = beasts.as_deref_mut() {
                    out.push(figure::Beast { x, y, heading: b.pose.dy.atan2(b.pose.dx), kind: figure::GOOD, pick: good_look(cargo), scale: 1.5, load: Some(load_tone(cargo)), lift: 0.0, club: 0.0 });
                    continue;
                }
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                // (Snow lying on the top of the pile.)
                let snow_top = snowed && (k / p.cols as usize == 0 || k + p.cols as usize >= n);
                frame.put(fx, fy, if snow_top { [228, 232, 236] } else { load_colour(cargo, u, v) });
            }
        }
    }
}

fn yards_pass(game: &Game, cam: &Camera, painted: bool, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    // A mine's track from the shaft door to the ore yard: two rails on
    // sleepers.
    // (A stone quarry has none: its derrick lifts the blocks out.)
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind().vein().is_some() && b.kind() != Kind::Mine) {
        let [a, z] = b.kind().track();
        let len = (z.0 - a.0).hypot(z.1 - a.1);
        let (tu, tv) = ((z.0 - a.0) / len, (z.1 - a.1) / len);
        for k in 0..=(len * 2.0) as i32 {
            let s = k as f32 * 0.5;
            let (u, v) = (a.0 + tu * s, a.1 + tv * s);
            for side in [-1.0f32, 1.0] {
                let (x, y) = b.pose.world(u - tv * side, v + tu * side);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, [78, 72, 66]);
            }
            if k % 4 == 0 {
                let (x, y) = b.pose.world(u, v);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, [96, 70, 44]);
            }
        }
    }
    // Felled wood lying at a building, waiting to be fetched (or for its
    // builders): logs stacked beside the door, a row for every three.
    // (Painted, the painting's.)
    for b in game.buildings.iter().flatten().filter(|b| b.felled > 0 && !painted) {
        let rows = (b.felled as u32).div_ceil(3).min(6) as i32;
        let front = b.kind().front();
        for row in 0..rows {
            for col in 0..4 {
                let (x, y) = b.pose.world(-6.0 - col as f32, front + 2.0 + row as f32);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, if col == 0 || col == 3 { [96, 70, 44] } else { [126, 92, 58] });
            }
        }
    }
    // A storage yard's squares: one good to each, in crates - up to four to
    // a square, as many as it is full of that good - each crate's lid open
    // on what is in it.
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_yard()) {
        // Wood, stone, coal and ore in whole squares of their own, as many as
        // they fill; then everything else in crates of a quarter square each,
        // side by side in the squares left.
        use crate::config::{YARD_BULKY, YARD_HOLDS, YARD_SQUARES};
        // (What a square holds: one to an item.)
        const YARD_SQUARE: u32 = YARD_HOLDS / YARD_SQUARES as u32;
        let squares = b.kind().squares();
        // (Rows of three: a yard's one, a large yard's two.)
        let at = |square: usize| (-11.0 + (square % 3) as f32 * 8.0, 1.0 - (squares / 3) as f32 * 4.0 + (square / 3) as f32 * 8.0);
        let mut crates: Vec<(usize, i32, Cargo)> = Vec::new();
        // Coal and ore tipped out in a heap, one to a square, spreading out
        // round the middle as it fills (the owner, 2026-11-21: in crates
        // they read as progress bars).
        let mut heaps: Vec<(usize, f32, Cargo)> = Vec::new();
        let mut square = 0;
        for cargo in Cargo::ALL.iter().copied().filter(|&c| b.goods[c as usize] > 0 && YARD_BULKY.contains(&(c as usize))) {
            let mut left = b.goods[cargo as usize];
            while left > 0 && square < squares {
                let here = left.min(YARD_SQUARE);
                left -= here;
                if matches!(cargo, Cargo::Coal | Cargo::IronOre) {
                    heaps.push((square, here as f32 / YARD_SQUARE as f32, cargo));
                } else {
                    for k in 0..(here * 4).div_ceil(YARD_SQUARE) as i32 {
                        crates.push((square, k, cargo));
                    }
                }
                square += 1;
            }
        }
        let heading = b.pose.dy.atan2(b.pose.dx);
        for (square, full, cargo) in heaps {
            let (u0, v0) = at(square);
            // (Over the square's seven pixels, in the sizes that come out
            // round: a small heap, a middling one, the square full.)
            let r = if full < 0.25 { 1.5 } else if full < 0.6 { 2.3 } else { 3.2 };
            // (Painted, the loose heap's picture tinted to it: `GOOD`.)
            if let Some(out) = beasts.as_deref_mut() {
                let (x, y) = b.pose.world(u0 + 3.0, v0 + 3.0);
                out.push(figure::Beast { x, y, heading: heading + square as f32, kind: figure::GOOD, pick: figure::GOOD_HEAP, scale: 2.0 * r + 0.8, load: Some(load_tone(cargo)), lift: 0.0, club: 0.0 });
                continue;
            }
            for dv in 0..7 {
                for du in 0..7 {
                    let (a, c) = (du as f32 - 3.0, dv as f32 - 3.0);
                    let d = a.hypot(c);
                    if d > r {
                        continue;
                    }
                    let (u, v) = (u0 + du as f32, v0 + dv as f32);
                    // Its foot in shadow; the crown, toward the light, paler.
                    let colour = if d > r - 0.9 {
                        if cargo == Cargo::Coal { [16, 15, 19] } else { [62, 64, 72] }
                    } else if c < 0.0 && a <= 0.0 && d <= r * 0.5 {
                        if cargo == Cargo::Coal { [78, 76, 86] } else { [146, 148, 158] }
                    } else {
                        load_colour(cargo, u, v)
                    };
                    let (x, y) = b.pose.world(u, v);
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                    frame.put(fx, fy, colour);
                }
            }
        }
        let mut k = 0;
        for cargo in Cargo::ALL.iter().copied().filter(|&c| b.goods[c as usize] > 0 && !YARD_BULKY.contains(&(c as usize))) {
            for _ in 0..(b.goods[cargo as usize] * 4).div_ceil(YARD_SQUARE) {
                if square + k / 4 < squares {
                    crates.push((square + k / 4, (k % 4) as i32, cargo));
                }
                k += 1;
            }
        }
        for (square, c, cargo) in crates {
            let (u0, v0) = at(square);
            let (cu, cv) = (u0 + (c % 2) as f32 * 4.0, v0 + (c / 2) as f32 * 4.0);
            // (Painted, an open crate, the good inside it: `GOOD`.)
            if let Some(out) = beasts.as_deref_mut() {
                let (x, y) = b.pose.world(cu + 1.0, cv + 1.0);
                out.push(figure::Beast { x, y, heading, kind: figure::GOOD, pick: figure::GOOD_OPEN_CRATE, scale: 3.4, load: Some(load_tone(cargo)), lift: 0.0, club: 0.0 });
                continue;
            }
            for dv in 0..3 {
                for du in 0..3 {
                    let colour = if du == 1 && dv == 1 {
                        load_colour(cargo, cu, cv)
                    } else if du == 2 || dv == 2 {
                        [96, 70, 44]
                    } else {
                        [138, 102, 64]
                    };
                    let (x, y) = b.pose.world(cu + du as f32, cv + dv as f32);
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                    frame.put(fx, fy, colour);
                }
            }
        }
    }
}

/// A charcoal kiln, drawn over its bare earth: the wood stacked as high as
/// it is filled; once lit, a dark mound of earth over it with embers
/// breathing through; burned out, a heap of coal waiting for carts. At the
/// nearest view with the painting on (`beasts`), the painting's - the wood
/// stack's and the mound's pictures, the coal a loose heap tinted to it, as
/// wide as the frame's (2026-12-08, the owner: "charcol burner its texture
/// is not up to date").
fn kilns_pass(game: &Game, cam: &Camera, time: f32, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    use crate::config::{KILN_COAL, KILN_WOOD};
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::CharcoalBurner) {
        let (r, burning) = if b.kiln > 0 {
            (8.5, true)
        } else if b.stored > 0 {
            (6.5 * (b.stored as f32 / KILN_COAL as f32).sqrt().max(0.4), false)
        } else {
            (8.5 * (b.input as f32 / KILN_WOOD as f32).sqrt(), false)
        };
        if r < 1.0 {
            continue;
        }
        if let Some(out) = beasts.as_deref_mut() {
            let (x, y) = b.pose.world(0.0, -17.0);
            let (pick, load) = if burning {
                (figure::THING_KILN_MOUND, None)
            } else if b.stored > 0 {
                (figure::GOOD_HEAP, Some(load_tone(Cargo::Coal)))
            } else {
                (figure::THING_KILN_WOOD, None)
            };
            // (Each its own way round, as the building stands.)
            let heading = b.pose.dy.atan2(b.pose.dx);
            out.push(figure::Beast { x, y, heading, kind: figure::GOOD, pick, scale: 2.0 * r + 0.6, load, lift: 0.0, club: 0.0 });
            continue;
        }
        let ri = r.ceil() as i32;
        for dv in -ri..=ri {
            for du in -ri..=ri {
                let (u, v) = (du as f32, dv as f32);
                if u * u + v * v > r * r {
                    continue;
                }
                let h = hash2((du + 16) as u32, (dv + 16) as u32, 77);
                let colour: Rgb = if burning {
                    // Embers glowing through the turf, now here, now there.
                    let glow = (h % 23 == 0) && ((time * 1.5 + (h % 7) as f32).sin() > 0.3);
                    if glow { [214, 96, 40] } else if h % 3 == 0 { [52, 44, 38] } else { [74, 62, 48] }
                } else if b.stored > 0 {
                    load_colour(Cargo::Coal, u, v)
                } else {
                    load_colour(Cargo::Wood, u, v + (h % 2) as f32)
                };
                let (x, y) = b.pose.world(u, v - 17.0);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, colour);
            }
        }
    }
}

/// The summoner camps (danger-plan.md, the owner, 2026-12-07: "a marker
/// for these summoner camps so that they can be detected"), over the fog:
/// a ring of the necromancers' green round each, slowly pulsing, and each
/// necromancer's staff light - asleep at the camp or up - so the camp
/// shows from the first day wherever it lies.
fn summoners_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    const GREEN: Rgb = [150, 255, 160];
    let z = cam.zoom.max(1) as f32;
    let pulse = (0.5 + 0.5 * (time * 2.0).sin()) * 0.4 + 0.6;
    for l in game.lairs.iter().filter(|l| l.summoner) {
        let (cx, cy) = cam.to_frame(frame.w, frame.h, l.at.0, l.at.1);
        let r = (40.0 / z).max(5.0);
        if (cx as f32) < -r || (cy as f32) < -r || cx as f32 > frame.w as f32 + r || cy as f32 > frame.h as f32 + r {
            continue;
        }
        // (Dashed: twelve arcs, a gap between each.)
        let steps = (r * 6.0) as i32;
        for k in 0..steps {
            let a = k as f32 / steps as f32 * std::f32::consts::TAU;
            if (k * 24 / steps) % 2 == 1 {
                continue;
            }
            frame.blend(cx + (a.cos() * r).round() as i32, cy + (a.sin() * r).round() as i32, GREEN, (256.0 * pulse) as u32);
        }
        let awake = game.skeletons.iter().filter(|s| l.awake.contains(&s.id));
        for s in l.asleep.iter().chain(awake).filter(|s| s.kind == crate::sim::dead::DeadKind::Necromancer) {
            let (fx, fy) = cam.to_frame(frame.w, frame.h, s.x, s.y - 5.0);
            frame.glow(fx, fy, GREEN);
            // (Near, a small cross of it.)
            if z <= 2.0 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    frame.blend(fx + dx, fy + dy, GREEN, (160.0 * pulse) as u32);
                }
            }
        }
    }
}

/// The war map, over the picture as it is (no longer greyed: the owner,
/// 2026-11-23): our garrisons and towers as blue squares, our soldiers as
/// blue dots and the dead as red ones, each ringed dark so it stands out on
/// any ground. Above them, what wants the commander's hand (`war_alerts`).
fn war_map_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    let big = if cam.zoom >= 4 { 1 } else { 2 };
    const OURS: Rgb = [70, 150, 255];
    const THEIRS: Rgb = [240, 48, 40];
    let mut marks: Vec<(f32, f32, i32, Rgb)> = Vec::new();
    for b in game.buildings.iter().flatten().filter(|b| b.built && (crate::sim::war::is_garrison(b.kind()) || matches!(b.kind(), Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar))) {
        marks.push((b.pose.x, b.pose.y, big + 1, [40, 90, 190]));
    }
    marks.extend(game.soldiers.iter().filter(|s| s.visible()).map(|s| (s.x, s.y, big - 1, OURS)));
    marks.extend(game.dead_seen().map(|d| (d.x, d.y, if d.giant() { big + 1 } else { big - 1 }, THEIRS)));
    marks.extend(game.lairs_known().flat_map(|l| &l.asleep).map(|d| (d.x, d.y, if d.giant() { big + 1 } else { big - 1 }, [150, 70, 62])));
    // Every ring first, then every middle: a crowd reads as one patch of
    // colour with a dark edge, not as a dark blot.
    for ring in [true, false] {
        for &(x, y, r, c) in &marks {
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
            let r = r.max(1) + ring as i32;
            for dy in -r..=r {
                for dx in -r..=r {
                    frame.put(fx + dx, fy + dy, if ring { [16, 16, 24] } else { c });
                }
            }
        }
    }
    // The alerts, each a 5x5 sign above its building - a breach on the wall
    // itself - side by side when there are several, ringed dark.
    let mut at: Vec<((f32, f32), usize)> = Vec::new();
    for (x, y, alert) in war_alerts(game) {
        let k = at.iter().filter(|&&(p, _)| p == (x, y)).count();
        at.push(((x, y), k));
        let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
        let (ox, oy) = (fx - 2 + k as i32 * 7, if alert == WarAlert::Breach { fy - 2 } else { fy - big - 9 });
        let (sign, colour) = alert.sign();
        for ring in [true, false] {
            for (row, bits) in sign.iter().enumerate() {
                for col in 0..5 {
                    if bits >> (4 - col) & 1 == 0 {
                        continue;
                    }
                    let (px, py) = (ox + col, oy + row as i32);
                    if ring {
                        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            frame.put(px + dx, py + dy, [16, 16, 24]);
                        }
                    } else {
                        frame.put(px, py, colour);
                    }
                }
            }
        }
    }
}

/// What the war map flags for the commander (`war_alerts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WarAlert {
    /// A wall section or gatehouse a giant knocked down, not raised again yet.
    Breach,
    /// A garrison raising soldiers without the kit for the next one.
    NoKit,
    /// A garrison with soldiers and no food in store.
    NoFood,
    /// A tower under half its arrows, or a ballista under half its bolts.
    LowArrows,
}

impl WarAlert {
    /// Its sign, five rows of five pixels, and colour: a cross for a
    /// breach, a shield for kit, a bowl for food, an arrow for arrows.
    fn sign(self) -> ([u8; 5], Rgb) {
        const WARN: Rgb = [250, 206, 60];
        match self {
            WarAlert::Breach => ([0b10001, 0b01010, 0b00100, 0b01010, 0b10001], [255, 120, 40]),
            WarAlert::NoKit => ([0b11111, 0b11111, 0b11111, 0b01110, 0b00100], WARN),
            WarAlert::NoFood => ([0b00000, 0b10001, 0b11111, 0b11111, 0b01110], WARN),
            WarAlert::LowArrows => ([0b00100, 0b01110, 0b10101, 0b00100, 0b00100], WARN),
        }
    }
}

/// What wants the commander's hand, where: broken walls, garrisons short of
/// kit for the soldiers they are raising or of food for those they have,
/// and towers and ballistas low on what they shoot.
pub fn war_alerts(game: &Game) -> Vec<(f32, f32, WarAlert)> {
    use crate::sim::npc::{Cargo, MEALS};
    use crate::sim::war;
    let food = |b: &crate::sim::building::Building| MEALS.iter().map(|&c| b.goods[c as usize]).sum::<u32>();
    let mut alerts = Vec::new();
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref() else { continue };
        let at = (b.pose.x, b.pose.y);
        if b.broken {
            alerts.push((at.0, at.1, WarAlert::Breach));
        }
        if !b.built {
            continue;
        }
        match b.kind() {
            Kind::Garrison => {
                // (Each company still raising by its own arm's kit: one
                // garrison raises both since 2026-11-26.)
                if game.companies.iter().filter(|c| c.home == i as u16 && c.short()).any(|c| war::kit(c.arm).iter().any(|&(k, n)| game.kit_to_hand(k, i as u16) < n)) {
                    alerts.push((at.0, at.1, WarAlert::NoKit));
                }
                if b.residents > 0 && food(b) == 0 {
                    alerts.push((at.0, at.1, WarAlert::NoFood));
                }
            }
            Kind::Tower if Cargo::QUIVER.iter().map(|&c| b.goods[c as usize]).sum::<u32>() < crate::config::TOWER_ARROWS / 2 => {
                alerts.push((at.0, at.1, WarAlert::LowArrows));
            }
            Kind::Ballista if b.goods[Cargo::Bolts as usize] < crate::config::BALLISTA_BOLTS / 2 => {
                alerts.push((at.0, at.1, WarAlert::LowArrows));
            }
            Kind::CannonTower if b.goods[Cargo::FireShells as usize] < crate::config::CANNON_SHELLS / 2 => {
                alerts.push((at.0, at.1, WarAlert::LowArrows));
            }
            Kind::MageTower if b.goods[Cargo::RuneStones as usize] < crate::config::MAGE_STONES / 2 => {
                alerts.push((at.0, at.1, WarAlert::LowArrows));
            }
            Kind::ThunderMortar if b.goods[Cargo::ThunderShells as usize] < crate::config::MORTAR_SHELLS / 2 => {
                alerts.push((at.0, at.1, WarAlert::LowArrows));
            }
            _ => {}
        }
    }
    alerts
}

/// Those just struck (HURT_TICKS): a spark on them, red on a soldier, pale
/// gold on one of the dead.
fn hurt_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    let w = &game.world;
    let soldiers = game.soldiers.iter().filter(|s| s.visible() && w.inside(s.x as i32, s.y as i32) && w.canopy[w.idx(s.x as usize, s.y as usize)] == 0);
    let struck = soldiers.map(|s| (s.hurt, s.x, s.y, [226, 40, 30])).chain(game.dead_seen().map(|s| (s.hurt, s.x, s.y, [255, 190, 70])));
    for (_, x, y, colour) in struck.filter(|s| game.clock.tick < s.0) {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            if cam.zoom == 1 || (dx, dy) == (0, 0) {
                frame.blend(fx + dx, fy - 1 + dy, colour, 220);
            }
        }
    }
}

/// How far one just struck is knocked back, by the way it faces.
fn recoil(game: &Game, hurt: u64, face: u8) -> (i32, i32) {
    if game.clock.tick < hurt { [(0, -1), (-1, 0), (0, 1), (1, 0)][face as usize] } else { (0, 0) }
}

/// Villagers: a figure with hands and tools at full zoom (`figure`), a head
/// and a body further out, a single pixel from afar. Anyone under the trees
/// is hidden by the canopy.
/// The dead: bare bone, a rusted blade swung at whatever they strike.
fn dead_pass(game: &Game, cam: &Camera, time: f32, mut painted: Option<&mut Vec<figure::Painted>>, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    let w = &game.world;
    let z = cam.zoom;
    // (Those asleep in their lairs stand still.)
    let asleep = game.lairs_known().flat_map(|l| l.asleep.iter().map(|s| (s, true)));
    for (s, asleep) in game.dead_seen().map(|s| (s, false)).chain(asleep).filter(|(s, _)| w.inside(s.x as i32, s.y as i32)) {
        let time = if asleep { 0.0 } else { time };
        let (fx, fy) = cam.to_frame(frame.w, frame.h, s.x, s.y);
        if fx < -14 || fy < -14 || fx > frame.w as i32 + 13 || fy > frame.h as i32 + 13 {
            continue;
        }
        let (dx, dy) = (s.look.0 - s.x, s.look.1 - s.y);
        let face = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy > 0.0 { 0 } else { 2 };
        let back = recoil(game, s.hurt, face);
        let (fx, fy) = (fx + back.0, fy + back.1);
        // Painted at the nearest view (2026-12-07): the hound, the bloated
        // dead, the crow and the giant each its picture, turned to where it
        // looks (`figure::Beast`), instead of the frame's pixels.
        let heading = if dx.hypot(dy) > 0.3 { dy.atan2(dx) } else { figure::heading(face) };
        let near = 4 / z >= 4;
        let mut beast = |kind: u8, pick: u8, (ox, oy): (f32, f32), lift: f32, club: f32| match beasts.as_deref_mut().filter(|_| near) {
            Some(out) => {
                out.push(figure::Beast { x: s.x + back.0 as f32 + ox, y: s.y + back.1 as f32 + oy, heading, kind, pick, scale: 1.0, load: None, lift, club });
                true
            }
            None => false,
        };
        if s.kind == crate::sim::dead::DeadKind::Crow {
            let beat = ((time + (hash2(s.id, 0, 31) & 255) as f32 / 64.0) * 7.0) as u32;
            let pecking = s.striking || s.low > 0;
            // (Its wings folded as it drops to peck, a pixel over the ground.)
            if !beast(figure::CROW, (beat % 2 == 1 || pecking) as u8, (0.0, 0.0), if pecking { 1.0 } else { crate::config::CROW_LIFT as f32 }, 0.0) {
                draw_carrion_crow(frame, fx, fy, face, beat % 2 == 0, pecking, z);
            }
            continue;
        }
        if s.kind == crate::sim::dead::DeadKind::Bloated {
            let at = (time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * 2.0;
            // (Swaying from side to side as it lumbers: the frame's pixel
            // to the side and back, smoothly.)
            let sway = 0.5 - 0.5 * (at * std::f32::consts::PI).cos();
            if !beast(figure::BLOATED, 0, (sway * -heading.sin(), sway * heading.cos()), 0.0, 0.0) {
                draw_bloated(frame, fx, fy, at as u32, z);
            }
            continue;
        }
        if s.kind == crate::sim::dead::DeadKind::Hound {
            let step = ((time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * 8.0) as u32;
            // (Lunging half a pixel as it bites.)
            let lunge = if s.striking && step % 2 == 0 { 0.5 } else { 0.0 };
            if !beast(figure::HOUND, 0, (lunge * heading.cos(), lunge * heading.sin()), 0.0, 0.0) {
                draw_hound(frame, fx, fy, face, step, s.striking, z);
            }
            continue;
        }
        if s.giant() {
            // How far the club has come down: 0 held up over the shoulder, 1 struck.
            let swing = crate::config::GIANT_SWING;
            let down = if s.striking { (swing - s.wait) as f32 / (swing / 3) as f32 } else { 0.0 };
            let step = ((time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * 2.0) as u32;
            if !beast(figure::GIANT, 0, (0.0, 0.0), 0.0, down.min(1.0)) {
                draw_giant(frame, fx, fy, face, down.min(1.0), step, z);
            }
            continue;
        }
        let necro = s.kind == crate::sim::dead::DeadKind::Necromancer;
        // Painted at the nearest view: a plain skeleton, one of the armoured
        // dead and the necromancer, each its own parts (`figure::Look`).
        let look = match s.kind {
            crate::sim::dead::DeadKind::Skeleton => Some(figure::Look::Skeleton),
            crate::sim::dead::DeadKind::Armoured => Some(figure::Look::Armoured),
            crate::sim::dead::DeadKind::Necromancer => Some(figure::Look::Necromancer),
            _ => None,
        }
        .filter(|_| painted.is_some() && 4 / z >= 4);
        let (head, body): (Rgb, Rgb) = match s.kind {
            _ if necro => ([206, 200, 182], [78, 52, 98]),
            // Rusted iron: a grey helm, a plate gone brown.
            crate::sim::dead::DeadKind::Armoured => ([150, 146, 140], [128, 92, 66]),
            _ => ([232, 228, 212], [196, 190, 172]),
        };
        if necro && 4 / z < 4 {
            frame.put(fx, fy - 2, [150, 255, 160]);
        } else if necro && look.is_none() {
            // Its staff beside it, a pale green light at the head, flaring
            // while it raises the fallen.
            let (sx, sy) = (fx + if face == 3 { -2 } else { 2 }, fy);
            for k in 0..4 {
                frame.put(sx, sy - k, [92, 76, 58]);
            }
            let flare = if s.striking { 2 } else { 1 };
            for dy in -flare..=flare {
                for dx in -flare..=flare {
                    if dx * dx + dy * dy <= flare * flare {
                        frame.blend(sx + dx, sy - 5 + dy, [150, 255, 160], if s.striking { 150 } else { 90 });
                    }
                }
            }
            frame.put(sx, sy - 5, [200, 255, 200]);
        }
        if 4 / z >= 4 {
            let act = if s.striking && !necro { Act::Slash } else if asleep || necro && s.step == (0.0, 0.0) { Act::Stand } else { Act::Walk };
            let (frames, fps) = act.frames();
            let at = (time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * fps * 0.6;
            let step = at as u32 % frames;
            let fig = Figure { face, act, step, head, body, load: None, lamp: false, kit: Kit::None };
            // (Painted, its own parts, turned to where it looks: the
            // necromancer in a hood darker than its robe, its staff held
            // out while it raises the fallen.)
            match (painted.as_deref_mut(), look) {
                (Some(out), Some(look)) => {
                    let fig = if necro { Figure { act: if s.striking { Act::Slash } else { act }, head: [62, 42, 80], kit: Kit::Staff, ..fig } } else { fig };
                    out.push(figure::Painted { x: s.x + back.0 as f32, y: s.y + back.1 as f32, heading: if dx.hypot(dy) > 0.3 { dy.atan2(dx) } else { figure::heading(face) }, t: at.fract(), look, fig });
                }
                _ => figure::draw(frame, fx, fy, &fig),
            }
        } else {
            // Pale against the forest even far off.
            frame.put(fx, fy - 1, head);
            frame.put(fx, fy, body);
            if z <= 4 {
                frame.put(fx + 1, fy, head);
            }
        }
    }
}

/// One of the bloated dead from above: a swollen, sickly round body,
/// blotched, a small pale head, swaying as it lumbers; further out, a
/// sickly blot.
fn draw_bloated(frame: &mut Frame, x: i32, y: i32, step: u32, z: i32) {
    const SKIN: Rgb = [184, 176, 124];
    const BLOTCH: Rgb = [132, 118, 80];
    let sway = if step % 2 == 0 { 0 } else { 1 };
    frame.blend(x, y + 2, [0, 0, 0], 70);
    if 4 / z < 4 {
        frame.put(x, y, SKIN);
        frame.put(x + 1, y, BLOTCH);
        return;
    }
    let x = x + sway;
    for dy in -2..=2i32 {
        for dx in -2..=2i32 {
            if dx * dx + dy * dy <= 5 {
                let c = if (dx + 2 * dy).rem_euclid(5) == 0 { BLOTCH } else { SKIN };
                frame.put(x + dx, y + dy, c);
            }
        }
    }
    frame.put(x, y - 3, [200, 196, 172]);
}

/// A carrion crow of the dead from above, aloft: its shadow on the ground,
/// and over it a black body, a pale beak the way it flies, the wings out
/// and beating; dropping onto whoever it pecks. Further out, a black fleck
/// over its shadow.
fn draw_carrion_crow(frame: &mut Frame, x: i32, y: i32, face: u8, open: bool, pecking: bool, z: i32) {
    const BLACK: Rgb = [20, 18, 22];
    const WING: Rgb = [34, 30, 36];
    let lift = if pecking { 1 } else { crate::config::CROW_LIFT };
    for dx in -1..=1 {
        frame.blend(x + dx, y, [0, 0, 0], 70);
    }
    let y = y - lift;
    if 4 / z < 4 {
        frame.put(x, y, BLACK);
        return;
    }
    // (u along the way it flies, v across it.)
    let mut put = |u: i32, v: i32, c: Rgb| {
        let (dx, dy) = match face {
            0 => (-v, u),
            1 => (u, v),
            2 => (v, -u),
            _ => (-u, -v),
        };
        frame.put(x + dx, y + dy, c);
    };
    for u in -2..=0 {
        put(u, 0, BLACK);
    }
    put(1, 0, [44, 40, 46]);
    put(2, 0, [212, 200, 164]);
    let wing: &[(i32, i32)] = if open { &[(0, 1), (0, 2), (-1, 3)] } else { &[(0, 1), (-1, 2)] };
    for &(u, v) in wing {
        put(u, v, WING);
        put(u, -v, WING);
    }
}

/// A hound of the dead seen from above, low and long: a pale spine with
/// the ribs showing dark between, a long skull, a tail, the legs going as
/// it runs; its jaw open when it bites. Further out, two pale pixels.
fn draw_hound(frame: &mut Frame, x: i32, y: i32, face: u8, step: u32, biting: bool, z: i32) {
    // (u along the way it faces, v across it.)
    let mut put = |u: i32, v: i32, c: Rgb| {
        let (dx, dy) = match face {
            0 => (-v, u),
            1 => (u, v),
            2 => (v, -u),
            _ => (-u, -v),
        };
        frame.put(x + dx, y + dy, c);
    };
    const BONE: Rgb = [214, 208, 190];
    const SPINE: Rgb = [176, 168, 150];
    const GAP: Rgb = [70, 64, 58];
    if 4 / z < 4 {
        put(0, 0, BONE);
        put(1, 0, SPINE);
        return;
    }
    for u in -2..=1 {
        put(u, 0, SPINE);
        for v in [-1, 1] {
            put(u, v, if u % 2 == 0 { BONE } else { GAP });
        }
    }
    // The skull, the jaw open when it bites, and the tail.
    put(2, 0, BONE);
    put(2, -1, SPINE);
    put(2, 1, SPINE);
    put(3, 0, [232, 228, 212]);
    if biting {
        put(3, 1, BONE);
    }
    put(-3, 0, SPINE);
    put(-4, if step % 2 == 0 { 1 } else { -1 }, SPINE);
    // The legs, front and back pairs out of step.
    let stride = if step % 2 == 0 { 1 } else { 0 };
    for (u, v) in [(1 + stride, -2), (1 - stride, 2), (-2 - stride, -2), (-2 + stride, 2)] {
        put(u, v, SPINE);
    }
}

/// A giant seen from straight above, about three times a villager: a
/// shadow, broad grey shoulders edged dark, a bald head, the left arm
/// swinging as it walks, and a club in the right hand - held up over the
/// shoulder, and brought down in front as `down` goes from 0 to 1. Further
/// out, a grey blot.
fn draw_giant(frame: &mut Frame, x: i32, y: i32, face: u8, down: f32, step: u32, z: i32) {
    const SKIN: Rgb = [130, 128, 112];
    const BACK: Rgb = [104, 102, 90];
    const EDGE: Rgb = [58, 56, 50];
    const HEAD: Rgb = [176, 168, 144];
    const CLUB: Rgb = [110, 78, 48];
    const KNOB: Rgb = [70, 50, 32];
    if z >= 2 {
        let r = (6 / z).max(1);
        for v in -r / 2..=r / 2 {
            for u in -r..=r {
                frame.put(x + u, y + v, if v < 0 { HEAD } else { SKIN });
            }
        }
        return;
    }
    // Its shadow on the ground, a little to the south-east.
    for v in -3..=4 {
        for u in -6..=7 {
            if (u * u * 12 + v * v * 36) as f32 <= 440.0 {
                frame.blend(x + u + 1, y + v + 2, [0, 0, 0], 90);
            }
        }
    }
    let (fx, fy) = figure::forward(face);
    // (Its right hand: to the left of the way it faces, seen from above.)
    let (rx, ry) = (-fy, fx);
    let mut put = |u: i32, v: i32, c: Rgb| frame.put(x + u * rx + v * fx, y + u * ry + v * fy, c);
    // The arms first, under the shoulders: the left swinging as it walks,
    // the right forward to the club.
    let swing = if step % 2 == 0 { 1 } else { -1 };
    for v in -1..=1 {
        put(-7, v + swing, SKIN);
        put(-8, v + swing, EDGE);
        put(7, v, SKIN);
        put(8, v, EDGE);
    }
    // Shoulders and back, edged dark, darker behind.
    for v in -4..=4 {
        for u in -7..=7 {
            let inside = |u: i32, v: i32| u * u * 12 + v * v * 36 <= 440;
            if !inside(u, v) {
                continue;
            }
            let edge = !inside(u + 1, v) || !inside(u - 1, v) || !inside(u, v + 1) || !inside(u, v - 1);
            put(u, v, if edge { EDGE } else if v < 0 { BACK } else { SKIN });
        }
    }
    // The bald head, ringed in shadow, a little forward of the middle.
    for v in -2..=4 {
        for u in -3..=3 {
            let d = u * u + (v - 1) * (v - 1);
            if d <= 3 {
                put(u, v, HEAD);
            } else if d <= 6 {
                put(u, v, EDGE);
            }
        }
    }
    // The club: from the right hand, back over the shoulder at rest, swung
    // over in an arc to lie on the ground in front - two pixels thick, a
    // heavy knob at the end.
    let angle = std::f32::consts::PI * down;
    let (ca, sa) = (angle.cos(), angle.sin());
    let (hu, hv) = (7.0, 0.0);
    let at = |k: f32| ((hu + sa * k * 0.35).round() as i32, (hv - ca * k).round() as i32);
    for k in 1..=7 {
        let (u, v) = at(k as f32);
        put(u, v, CLUB);
        put(u + 1, v, CLUB);
    }
    let (ku, kv) = at(9.0);
    for dv in -1..=1 {
        for du in -1..=1 {
            put(ku + du, kv + dv, if du == 0 && dv == 0 { CLUB } else { KNOB });
        }
    }
    put(7, 0, HEAD);
}

/// Arrows in flight: a dark shaft and a pale head, along the way they fly;
/// a ballista's bolt twice as long, its head heavier.
fn arrows_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    for a in &game.arrows_flying {
        let d = a.vx.hypot(a.vy).max(0.01);
        let (ux, uy) = (a.vx / d, a.vy / d);
        // A fire shell: a black ball, two pixels across, its fuse's spark
        // and a wisp of its smoke behind it.
        if a.shell {
            // (A thunder shell lobbed high: raised on its arc over its
            // shadow, a red spark - its rune stone - at its heart.)
            let lift = if a.thunder { thunder_lift(game, a) } else { 0.0 };
            if a.thunder {
                let (sx, sy) = cam.to_frame(frame.w, frame.h, a.x, a.y);
                frame.blend(sx, sy, [10, 10, 12], 110);
                frame.blend(sx + 1, sy, [10, 10, 12], 110);
            }
            let (fx, fy) = cam.to_frame(frame.w, frame.h, a.x, a.y - lift);
            if a.thunder {
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    frame.put(fx + dx, fy + dy, [26, 26, 30]);
                }
                frame.glow(fx, fy, [255, 70, 52]);
                continue;
            }
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                frame.put(fx + dx, fy + dy, [26, 26, 30]);
            }
            let (sx, sy) = cam.to_frame(frame.w, frame.h, a.x - ux * 2.0, a.y - uy * 2.0);
            frame.glow(sx, sy, [255, 190, 70]);
            for k in 2..5 {
                let (tx, ty) = cam.to_frame(frame.w, frame.h, a.x - ux * (k * 2) as f32, a.y - uy * (k * 2) as f32);
                frame.blend(tx, ty, [150, 146, 140], 120 - k * 20);
            }
            continue;
        }
        let (len, head) = if a.bolt { (6, 2) } else { (3, 1) };
        for k in 0..len {
            let (fx, fy) = cam.to_frame(frame.w, frame.h, a.x - ux * k as f32, a.y - uy * k as f32);
            frame.put(fx, fy, if k < head { [200, 200, 210] } else { [96, 70, 44] });
        }
    }
}

/// How high a thunder shell is on its arc, in px: none as it leaves the
/// mortar and as it lands, a third of the way it goes at the middle.
fn thunder_lift(game: &Game, a: &crate::sim::war::Arrow) -> f32 {
    let speed = a.vx.hypot(a.vy).max(0.01);
    let Some(from) = game.buildings.get(a.from as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)) else { return 0.0 };
    let gone = (a.x - from.0).hypot(a.y - from.1);
    let all = gone + a.left as f32 * speed;
    let f = (gone / all.max(0.01)).clamp(0.0, 1.0);
    4.0 * f * (1.0 - f) * all / 3.0
}

/// Each ballista's bolt-thrower on its platform, turned to its aim (or the
/// way it faces): the stock along the aim, the bow arms bent back across its
/// front with iron tips, the string drawn to the nut, and a bolt in the
/// groove while its store has one.
fn ballistas_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    const STOCK: Rgb = [46, 32, 22];
    const ARM: Rgb = [64, 44, 28];
    const IRON: Rgb = [196, 198, 208];
    const STRING: Rgb = [236, 228, 204];
    for &t in &game.towers {
        let Some(b) = game.buildings[t as usize].as_ref().filter(|b| b.built && b.kind() == Kind::Ballista) else { continue };
        let (x, y) = (b.pose.x, b.pose.y);
        let aim = game.ballista_aim(t).unwrap_or((x + b.pose.dx * 10.0, y + b.pose.dy * 10.0));
        let d = (aim.0 - x).hypot(aim.1 - y).max(0.01);
        let (ux, uy) = ((aim.0 - x) / d, (aim.1 - y) / d);
        let (px, py) = (-uy, ux);
        let mut put = |along: f32, across: f32, c: Rgb| {
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x + ux * along + px * across, y + uy * along + py * across);
            frame.put(fx, fy, c);
        };
        for k in -5..=4 {
            put(k as f32, 0.0, STOCK);
            put(k as f32, 1.0, STOCK);
        }
        // The arms, swept back from the front of the stock.
        for j in 1..=5 {
            let back = 3.0 - j as f32 * 0.5;
            for side in [-1.0, 1.0] {
                put(back, side * j as f32 + 0.5, if j == 5 { IRON } else { ARM });
            }
        }
        // The string, from the tips back to the nut.
        for j in 0..=4 {
            let f = j as f32 / 4.0;
            for side in [-1.0, 1.0] {
                put(0.5 - f * 4.5, side * 5.0 * (1.0 - f) + 0.5, STRING);
            }
        }
        if b.goods[Cargo::Bolts as usize] > 0 {
            for k in -4..=5 {
                put(k as f32, 0.5, if k >= 4 { IRON } else { [176, 132, 84] });
            }
        }
    }
}

/// Each cannon tower's cannon on its platform, turned to where it last shot
/// (or the way the tower faces): an oak carriage, the black barrel on it
/// with a lighter band along its top, and for a moment after a shot the
/// flash at its muzzle.
fn cannons_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    use crate::config::{CANNON_CREW, CANNON_RELOAD};
    const CARRIAGE: Rgb = [84, 58, 34];
    const BARREL: Rgb = [34, 34, 40];
    const BAND: Rgb = [84, 86, 96];
    for &t in &game.towers {
        let Some(b) = game.buildings[t as usize].as_ref().filter(|b| b.built && b.kind() == Kind::CannonTower) else { continue };
        let (x, y) = (b.pose.x, b.pose.y);
        let aim = if b.aim == (0.0, 0.0) { (x + b.pose.dx * 10.0, y + b.pose.dy * 10.0) } else { b.aim };
        let d = (aim.0 - x).hypot(aim.1 - y).max(0.01);
        let (ux, uy) = ((aim.0 - x) / d, (aim.1 - y) / d);
        let (px, py) = (-uy, ux);
        // (Just shot: thrown back a pixel, its muzzle alight.)
        let shot = b.winding as u32 + 8 * CANNON_CREW as u32 > CANNON_RELOAD as u32 * CANNON_CREW as u32;
        let back = if shot { -1.0 } else { 0.0 };
        for k in -4..=1 {
            for j in -2..=2 {
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x + ux * (k as f32 + back) + px * j as f32, y + uy * (k as f32 + back) + py * j as f32);
                frame.put(fx, fy, CARRIAGE);
            }
        }
        for k in -3..=6 {
            for j in -1..=1 {
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x + ux * (k as f32 + back) + px * j as f32, y + uy * (k as f32 + back) + py * j as f32);
                frame.put(fx, fy, if j == 0 && k < 6 { BAND } else { BARREL });
            }
        }
        if shot {
            for k in 7..=10 {
                for j in -1..=1 {
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x + ux * k as f32 + px * j as f32, y + uy * k as f32 + py * j as f32);
                    frame.glow(fx, fy, if k < 9 && j == 0 { [255, 244, 200] } else { [255, 190, 70] });
                }
            }
        }
    }
    // A thunder mortar just shot: its bore aflame, a red flash round it.
    for &t in &game.towers {
        let Some(b) = game.buildings[t as usize].as_ref().filter(|b| b.built && b.kind() == Kind::ThunderMortar) else { continue };
        let full = crate::config::MORTAR_RELOAD as u32 * crate::config::MORTAR_CREW as u32;
        if b.winding as u32 + 16 * crate::config::MORTAR_CREW as u32 <= full {
            continue;
        }
        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                let d2 = dx * dx + dy * dy;
                if d2 <= 9 {
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, b.pose.x + dx as f32, b.pose.y + dy as f32);
                    frame.glow(fx, fy, if d2 <= 2 { [255, 244, 210] } else { [255, 96, 60] });
                }
            }
        }
    }
}

/// The mage towers' bolts of lightning (`Game::zaps`): a jagged line from the
/// tower's crystal to the first it struck and on along every jump, a white
/// core in a red glow - the rune stones' colour - for ZAP_TICKS, the glow
/// gone after the first half. Each bolt keeps its own crooks while seen.
fn zaps_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    use crate::config::ZAP_TICKS;
    const CORE: Rgb = [255, 244, 240];
    const GLOW: Rgb = [236, 58, 44];
    let mut line: Vec<(i32, i32)> = Vec::new();
    for z in &game.zaps {
        let age = game.clock.tick.saturating_sub(z.tick);
        if age >= ZAP_TICKS {
            continue;
        }
        // The bolt's pixels: from the crystal on the tower's top (a little
        // above its middle) to each it struck in turn, in sharp crooks of
        // about 5 px, each crook the same while it is seen.
        line.clear();
        let mut points = vec![(z.from.0, z.from.1 - 3.0)];
        points.extend(z.struck.iter().copied());
        for (k, pair) in points.windows(2).enumerate() {
            let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
            let len = (bx - ax).hypot(by - ay).max(0.01);
            let (px, py) = (-(by - ay) / len, (bx - ax) / len);
            let steps = (len / 5.0).ceil().max(1.0) as u32;
            let mut last = (ax, ay);
            for s in 1..=steps {
                let f = s as f32 / steps as f32;
                let crook = if s == steps { 0.0 } else { (hash01(z.tick as u32 + k as u32 * 131, s, 0x2A9) - 0.5) * 7.0 };
                let next = (ax + (bx - ax) * f + px * crook, ay + (by - ay) * f + py * crook);
                let n = ((next.0 - last.0).hypot(next.1 - last.1) * 2.0).ceil().max(1.0) as u32;
                for t in 0..=n {
                    let g = t as f32 / n as f32;
                    line.push(cam.to_frame(frame.w, frame.h, last.0 + (next.0 - last.0) * g, last.1 + (next.1 - last.1) * g));
                }
                last = next;
            }
        }
        // A red glow about it for the first half of its life, then the
        // white core alone, drawn over the glow.
        if age < ZAP_TICKS / 2 {
            for &(fx, fy) in &line {
                for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    frame.glow(fx + ox, fy + oy, GLOW);
                }
            }
        }
        for &(fx, fy) in &line {
            frame.glow(fx, fy, CORE);
        }
    }
}

/// Where fire shells came down (`Game::blasts`): for a moment the burst, a
/// white-hot disc as wide as its blast; then its wave of fire - flames
/// dancing along the ring as it grows, embers and charred ground within -
/// and, the fire out, the ground it burned fading as its smoke clears.
fn blasts_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    use crate::config::{BLAST_SMOKE_TICKS, CANNON_FIRE_TICKS};
    const FLAME: [Rgb; 3] = [[255, 214, 96], [244, 132, 44], [196, 62, 30]];
    let tick = game.clock.tick;
    for (k, b) in game.blasts.iter().enumerate() {
        // (A thunder shell's wider: `Blast::reach`.)
        let (blast_r, fire_r) = b.reach();
        let reach = fire_r.ceil() as i32 + 1;
        let (cx, cy) = cam.to_frame(frame.w, frame.h, b.x, b.y);
        let margin = reach / cam.zoom as i32 + 2;
        if cx < -margin || cy < -margin || cx > frame.w as i32 + margin || cy > frame.h as i32 + margin {
            continue;
        }
        let age = tick.saturating_sub(b.tick);
        let ring = b.ring(tick);
        // (How far the fire got, and how much of its mark is left.)
        let burned = ring.unwrap_or(fire_r);
        let fade = 1.0 - age.saturating_sub(CANNON_FIRE_TICKS) as f32 / BLAST_SMOKE_TICKS as f32;
        let beat = (tick / 2) as u32;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d > burned + 1.0 {
                    continue;
                }
                let (x, y) = (b.x as i32 + dx, b.y as i32 + dy);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x as f32 + 0.5, y as f32 + 0.5);
                let h = hash2(x as u32, y as u32, 0xB1A5 + k as u32);
                if age < 3 && d < blast_r * (0.5 + age as f32 * 0.25) {
                    frame.glow(fx, fy, if d < blast_r * 0.5 { [255, 250, 226] } else { FLAME[0] });
                } else if ring.is_some_and(|r| d > r - 3.0) && hash2(x as u32, y as u32, beat) % 4 != 0 {
                    frame.glow(fx, fy, FLAME[(h % 3) as usize]);
                } else if ring.is_some() && hash2(x as u32, y as u32, beat) % 9 == 0 {
                    frame.glow(fx, fy, FLAME[1 + (h % 2) as usize]);
                } else if (h % 100) as f32 / 100.0 < 0.8 * fade {
                    frame.blend(fx, fy, if h & 8 == 0 { [36, 32, 30] } else { [58, 52, 48] }, (180.0 * fade) as u32);
                }
            }
        }
    }
}

/// Flames dancing over the roof of every building on fire.
fn flames_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    const FLAME: [Rgb; 3] = [[255, 214, 96], [244, 132, 44], [196, 62, 30]];
    let beat = (time * 8.0) as u32;
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.burning > 0) else { continue };
        let r = b.kind().radius();
        let (cx, cy) = cam.to_frame(frame.w, frame.h, b.pose.x, b.pose.y);
        let rf = (r / cam.zoom as f32) as i32 + 2;
        if cx < -rf || cy < -rf || cx > frame.w as i32 + rf || cy > frame.h as i32 + rf {
            continue;
        }
        // More flame as the fire takes hold, then less as it burns out.
        let t = b.burning as f32 / crate::config::BURN_TICKS as f32;
        let tongues = (r * r * 0.25 * (t * 4.0).min(1.0).min((1.0 - t) * 3.0 + 0.2)) as u32;
        for k in 0..tongues {
            let h = hash2(i as u32, k, beat + k % 3);
            let (u, v) = (((h & 255) as f32 / 255.0 - 0.5) * 2.0 * r, (((h >> 8) & 255) as f32 / 255.0 - 0.5) * 2.0 * r);
            let (x, y) = b.pose.world(u, v);
            if !b.pose.contains(x, y, 0.0) {
                continue;
            }
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
            let c = FLAME[((h >> 16) % 3) as usize];
            frame.put(fx, fy, c);
            frame.put(fx, fy - 1, FLAME[0]);
        }
    }
}

/// The soldiers out of doors: swordsmen in iron caps and red, with
/// sword and shield; bowmen hooded in green, with the bow. With the
/// painting on, at the nearest view, each is handed to it instead
/// (`figure::Painted`, `Look::Soldier`), turned to the very way it goes.
fn soldiers_pass(game: &Game, cam: &Camera, time: f32, mut painted: Option<&mut Vec<figure::Painted>>, frame: &mut Frame) {
    use figure::{Head, Look};
    use crate::sim::war::Arm;
    let w = &game.world;
    let z = cam.zoom;
    for s in game.soldiers.iter().filter(|s| s.visible() && w.inside(s.x as i32, s.y as i32)) {
        if w.canopy[w.idx(s.x as usize, s.y as usize)] != 0 {
            continue;
        }
        let (fx, fy) = cam.to_frame(frame.w, frame.h, s.x, s.y);
        if fx < -8 || fy < -8 || fx > frame.w as i32 + 7 || fy > frame.h as i32 + 7 {
            continue;
        }
        let tint = (hash2(s.id, 0, 17) & 7) as u8;
        let (head, mut body, kit): (Rgb, Rgb, Kit) = match s.arm {
            Arm::Bow => ([70, 96, 58], [62 + tint, 92 + tint, 58], Kit::Bow),
            Arm::Sword => ([150, 152, 160], [128 + tint, 50 + tint, 46], Kit::Sword),
            // The militia: bare-headed, in undyed homespun.
            Arm::Militia => ([104, 70, 42], [150 + tint, 132 + tint, 98], Kit::Spear(s.shield)),
            // A raider: helmed, in a blue surcoat, on their horse (`horses_pass`).
            Arm::Raider => ([150, 152, 160], [52 + tint, 70 + tint, 128], Kit::Sword),
        };
        // Armour over it: mail grey, leather brown.
        match s.armour {
            2 => body = [128 + tint, 130 + tint, 138],
            1 => body = [118 + tint, 82 + tint, 50],
            _ => {}
        }
        if 4 / z >= 4 {
            let walking = s.path.get(s.next).filter(|_| !s.drilling);
            let toward = walking.copied().unwrap_or(s.look);
            let (dx, dy) = (toward.0 - s.x, toward.1 - s.y);
            let face = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy > 0.0 { 0 } else { 2 };
            let back = recoil(game, s.hurt, face);
            let (fx, fy) = (fx + back.0, fy + back.1);
            // Painted: where it stands, knocked back as the frame's, and
            // turned to where it goes (or looks).
            let heading = if dx.hypot(dy) > 0.3 { dy.atan2(dx) } else { figure::heading(face) };
            let mut put = |fig: Figure, head: Head, armour: u8, t: f32| match painted.as_deref_mut() {
                Some(out) => out.push(figure::Painted { x: s.x + back.0 as f32, y: s.y + back.1 as f32, heading, t, look: Look::Soldier { head, armour }, fig }),
                None => figure::draw(frame, fx, fy, &fig),
            };
            let fighting = s.fought < 16;
            // At a ballista: winding its windlass while it has an aim, no bow.
            let ballista = game.ballista_at(s.x, s.y);
            // A mage tower's mage: a red robe and hood, a staff, raised as it
            // casts (the owner's red, 2026-12-01).
            if let Some(t) = game.mage_at(s.x, s.y) {
                let cast = game.buildings[t as usize].as_ref().is_some_and(|b| b.winding as u32 + 30 > crate::config::MAGE_RELOAD as u32 * crate::config::MAGE_CREW as u32);
                let act = if cast { Act::Slash } else { Act::Stand };
                let step = if cast { 1 } else { 0 };
                let robe = [134 + tint, 34 + tint / 2, 36];
                put(Figure { face, act, step, head: [96, 26, 30], body: robe, load: None, lamp: false, kit: Kit::Staff }, Head::Hood, 0, 0.0);
                continue;
            }
            // (Nor a weapon in hand till a recruit has fetched it.)
            let unarmed = s.kit_due.iter().any(|c| matches!(c, crate::sim::npc::Cargo::Swords | crate::sim::npc::Cargo::Bows));
            let kit = if ballista.is_some() || unarmed { Kit::None } else { kit };
            let act = if let Some(b) = ballista {
                if game.ballista_aim(b).is_some() { Act::Crank } else { Act::Stand }
            } else if fighting || s.drilling {
                match kit {
                    Kit::Bow => Act::Shoot,
                    _ => Act::Slash,
                }
            } else if !s.arm.mounted() && (walking.is_some() || s.up.is_some_and(|u| u.moving)) {
                // (A rider sits their horse: no stride.)
                Act::Walk
            } else {
                Act::Stand
            };
            let (frames, fps) = act.frames();
            // In a fight the blow lands on the beat: the thrust out, the arrow loosed.
            let at = (time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * fps;
            let (step, t) = if fighting { (1, 0.0) } else { (at as u32 % frames, at.fract()) };
            let cap = match s.arm {
                Arm::Bow => Head::Hood,
                Arm::Sword | Arm::Raider => Head::Helm,
                Arm::Militia => Head::Hair,
            };
            put(Figure { face, act, step, head, body, load: None, lamp: false, kit }, cap, s.armour, t);
        } else {
            frame.put(fx, fy - 1, head);
            frame.put(fx, fy, body);
        }
    }
}

fn people_pass(game: &Game, cam: &Camera, time: f32, dt: f32, beats: &mut Vec<(Act, Option<Kind>, f32, f32)>, mut painted: Option<&mut Vec<figure::Painted>>, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    let w = &game.world;
    let z = cam.zoom;
    let day = game.clock.day();
    for n in &game.npcs {
        // (A miller at the stones is indoors.)
        let indoors = n.state == State::Work
            && (n.tx - n.x).abs() < 0.6
            && (n.ty - n.y).abs() < 0.6
            && game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).and_then(|b| b.pose.spot_at(n.tx, n.ty)).is_some_and(|s| s.labour == Labour::Inside);
        // (One hiding in a tower, up on it at an open place, is in sight.)
        if indoors || (!n.visible() && game.on_tower(n).is_none()) || !w.inside(n.x as i32, n.y as i32) {
            continue;
        }
        // A fisher at work is out in a boat, drawn with the boats (close enough to see one)
        // - but for winter, when they stand at the pier's end over a hole in the ice.
        let fishing = z <= 2 && n.state == State::Work && game.clock.season() != crate::time::WINTER && game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::Dock);
        // At a tree, a woodcutter stands back from the trunk, facing it, and
        // is drawn even under the crown so the axe can be seen.
        let chopping = matches!(n.state, State::Chop | State::Buck) && (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6;
        if fishing || (!chopping && w.canopy[w.idx(n.x as usize, n.y as usize)] != 0) {
            continue;
        }
        // Home from the tavern after a mug too many, weaving.
        let drunk = n.state == State::ToHome && n.ale_day == day && game.clock.day_frac() > 0.7 && n.adult(day);
        let sway = if drunk { (time * 2.3 + n.id as f32).sin() * 1.6 } else { 0.0 };
        let (fx, fy) = cam.to_frame(frame.w, frame.h, n.x + sway, n.y - sway * 0.5);
        if fx < -6 || fy < -6 || fx > frame.w as i32 + 5 || fy > frame.h as i32 + 5 {
            continue;
        }
        let tint = (hash2(n.id, 0, 17) & 15) as u8;
        // Seen from above, a bare head is hair: dark, brown, fair or grey.
        let hair: Rgb = [[62, 46, 34], [104, 70, 42], [168, 136, 82], [140, 136, 130]][(hash2(n.id, 0, 31) % 4) as usize];
        let trade = game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map(|b| b.kind());
        let watch = game.hall == Some(n.job);
        let (head, body): (Rgb, Rgb) = match n.state {
            // Those leaving for good: a grey-green cloak. Guards: a red tabard.
            _ if n.guest => ([176, 150, 116], [84 + tint, 100 + tint, 84]),
            _ if watch => ([150, 150, 160], [140 + tint, 40 + tint, 36]),
            State::Arrive => ([150, 124, 100], [74 + tint, 66 + tint, 62]),
            State::Build | State::ToBuild => (hair, [128 + tint, 104 + tint, 70]),
            State::Work | State::ToWork | State::ToSpot | State::ToForage | State::Chop | State::Buck | State::Forage => match trade {
                // Straw hats in the fields, red for the axe, green for the
                // forager, buckskin for the bow, grey dust for the mines.
                Some(Kind::Woodcutter) => (hair, [132 + tint, 62 + tint, 50]),
                // (And the mushroom growers: 2026-12-02.)
                Some(Kind::Forager | Kind::MushroomFarm) => (hair, [62 + tint, 92 + tint, 58]),
                Some(Kind::Hunter) => (hair, [112 + tint, 84 + tint, 54]),
                Some(Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine) => ([120, 116, 112], [84 + tint, 82 + tint, 86]),
                // Floury aprons, a fisher's blue, a stall-keeper's red.
                Some(Kind::Mill | Kind::Bakery) => (hair, [214 + tint, 208 + tint, 196]),
                Some(Kind::Dock) => (hair, [62 + tint, 96 + tint, 124]),
                Some(Kind::Smithy) => (hair, [70 + tint, 54 + tint, 44]),
                Some(Kind::Market) => (hair, [150 + tint, 70 + tint, 60]),
                _ => ([196, 170, 104], [118 + tint, 86 + tint, 54]),
            },
            // The homeless in rags.
            _ if n.home == NONE && n.adult(day) && !n.on_the_way() => (hair, [92 + tint / 2, 84 + tint / 2, 72]),
            // Children in whatever their mothers dyed: red, ochre, green, blue.
            _ if !n.adult(day) => (hair, [[168, 64, 52], [196, 150, 64], [92, 132, 70], [70, 104, 160]][(hash2(n.id, 0, 37) % 4) as usize]),
            _ => (hair, [86 + tint, 92 + tint, 112 + tint]),
        };
        // Pixels across: a grown villager is 4 at full zoom, a child 2, and
        // both shrink with the world as the view zooms out.
        let size = (if n.adult(day) { 4 } else { 2 }) / z;
        if size >= 4 {
            // A farmer out in the fields, and what the farm is doing there.
            let field = (trade == Some(Kind::Farm) && n.state == State::Work).then(|| game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).and_then(|b| b.sweep.as_ref())).flatten();
            // At a work yard: which spot they are making for, and whether
            // they are there.
            let yard_work = (n.state == State::Work).then(|| game.buildings.get(n.job as usize).and_then(|b| b.as_ref())).flatten().and_then(|b| {
                let s = b.pose.spot_at(n.tx, n.ty)?;
                Some((s.labour, (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6))
            });
            let (act, toward) = if let Some(&p) = n.path.get(n.next).filter(|_| walking(n.state)) {
                (Act::Walk, Some(p))
            } else if chopping {
                (Act::Chop, None)
            } else if let Some(h) = field.filter(|s| s.task == Task::Sow && s.sowers.contains(&n.id)).map(|s| s.heading) {
                // The sower, casting seed along the row.
                (Act::Sow, Some((n.x + h.0, n.y + h.1)))
            } else if n.state == State::Mow || field.is_some_and(|s| matches!(s.task, Task::Mow | Task::Harvest)) {
                (Act::Mow, Some((n.tx, n.ty)))
            } else if let Some((labour, at)) = yard_work {
                // A smith on their round of the work yard: walking to the
                // next spot, or at it, turned to the work.
                if !at {
                    (Act::Walk, Some((n.tx, n.ty)))
                } else {
                    let act = match labour {
                        Labour::Hammer => Act::Hammer,
                        Labour::Pump => Act::Pump,
                        Labour::Grind | Labour::Winch => Act::Crank,
                        Labour::Saw => Act::Saw,
                        Labour::Stir => Act::Stir,
                        Labour::Scrape => Act::Scrape,
                        Labour::Whittle => Act::Whittle,
                        Labour::Peel => Act::Peel,
                        Labour::Knead => Act::Knead,
                        Labour::Pitch | Labour::Tip => Act::Pitch,
                        Labour::Groom => Act::Scrape,
                        Labour::Pick => Act::Chop,
                        Labour::Fetch | Labour::Quench | Labour::Inside => Act::Stand,
                    };
                    (act, Some(n.look))
                }
            } else if n.state == State::Build && (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6 {
                (Act::Hammer, game.buildings.get(n.site as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)))
            } else if matches!(n.state, State::Chat | State::Cheer) || (matches!(n.state, State::Loiter | State::Rest) && (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6) {
                // Turned to whoever they are talking with, or the building
                // just finished; or, in their place, to the fire, the table,
                // the street or the work they are watching.
                (Act::Stand, Some(n.look))
            } else {
                (Act::Stand, Some((n.tx, n.ty)))
            };
            let aim = toward.map(|(x, y)| (x - n.x, y - n.y)).filter(|(dx, dy)| dx.abs().max(dy.abs()) > 0.3);
            let face = match aim {
                Some((dx, dy)) => {
                    if dx.abs() > dy.abs() {
                        if dx > 0.0 { 1 } else { 3 }
                    } else if dy > 0.0 {
                        0
                    } else {
                        2
                    }
                }
                _ => (hash2(n.id, 0, 23) % 4) as u8,
            };
            let (frames, fps) = act.frames();
            let offset = (hash2(n.id, 0, 29) & 255) as f32 / 64.0;
            let at = (time + offset) * fps;
            let step = at as u32 % frames;
            // A stroke of work: once a round of its frames, as it comes down.
            // (Not a builder's on a site: the sites are heard as a bed.)
            let round = |t: f32| ((t + offset) * fps / frames as f32).floor();
            if dt > 0.0 && round(time) != round(time - dt) && n.state != State::Build && matches!(act, Act::Chop | Act::Hammer | Act::Saw | Act::Mow | Act::Dig | Act::Pitch) {
                beats.push((act, trade, n.x, n.y));
            }
            // Logs, a basket of mushrooms and berries, meat, fish, stone; else a
            // sack. Or all they own in a bundle, on the way to a new house.
            // In a bucket line every other one holds a bucket, by turns.
            let bucket = n.state == State::Fire && n.next >= n.path.len() && (n.tx - n.x).hypot(n.ty - n.y) <= 1.0 && ((time * 2.0) as u32 + n.work) % 2 == 0;
            let load = if bucket {
                Some(figure::BUCKET_LOAD)
            } else if n.bundle && n.carry == 0 {
                Some(figure::BUNDLE_LOAD)
            } else if yard_work.is_some_and(|(_, at)| !at) {
                // A bar to the forge, the hot work to the anvil and trough,
                // the tool to the rack.
                Some(figure::BAR_LOAD)
            } else {
                None
            };
            let load = load.or((n.carry > 0).then_some(match n.cargo {
                Cargo::Wood => figure::WOOD_LOAD,
                Cargo::Food => figure::FOOD_LOAD,
                Cargo::Meat => figure::MEAT_LOAD,
                Cargo::Fish => figure::FISH_LOAD,
                Cargo::Leather => figure::LEATHER_LOAD,
                Cargo::Stone => figure::STONE_LOAD,
                _ => [222, 200, 140],
            }));
            let (ox, oy) = if chopping { figure::forward(face) } else { (0, 0) };
            // The watch carry swords; up on a tower, the tower's bows. A
            // villager's own bow in hand walking or standing about, drawn
            // while shooting.
            let up = game.on_tower(n).is_some();
            let shooting = n.state == State::Shoot;
            let kit = if up || shooting || (n.bow && matches!(act, Act::Walk | Act::Stand)) { Kit::Bow } else if watch && n.adult(day) { Kit::Sword } else if yard_work == Some((Labour::Pick, true)) { Kit::Pick } else { Kit::None };
            let act = if shooting || (up && game.skeletons.iter().any(|d| (d.x - n.x).hypot(d.y - n.y) < crate::config::BOW_RANGE * crate::config::TOWER_REACH)) { Act::Shoot } else { act };
            let face = if up || shooting { face_toward(n.look.0 - n.x, n.look.1 - n.y).unwrap_or(face) } else { face };
            let fig = Figure { face, act, step, head, body, load, lamp: watch && !up, kit };
            match painted.as_deref_mut() {
                Some(out) => {
                    // (Turned to the very heading: to where they shoot, or
                    // walk and work.)
                    let (dx, dy) = if up || shooting { (n.look.0 - n.x, n.look.1 - n.y) } else { aim.unwrap_or((0.0, 0.0)) };
                    let heading = if dx.hypot(dy) > 0.3 { dy.atan2(dx) } else { figure::heading(face) };
                    // (The watch under an iron cap, as the swordsmen.)
                    let look = if watch { figure::Look::Soldier { head: figure::Head::Helm, armour: 0 } } else { figure::Look::Villager };
                    out.push(figure::Painted { x: n.x + sway - (ox * 4) as f32, y: n.y - sway * 0.5 - (oy * 4) as f32, heading, t: at.fract(), look, fig });
                }
                None => figure::draw(frame, fx - ox * 4, fy - oy * 4, &fig),
            }
            // A miner on the way to tip the ore cart pushes it ahead along the track.
            if yard_work.is_some_and(|(l, at)| l == Labour::Tip && !at) {
                let (dx, dy) = (n.tx - n.x, n.ty - n.y);
                let d = dx.hypot(dy).max(0.01);
                let ore = match trade {
                    Some(Kind::CoalMine) => Cargo::Coal,
                    Some(Kind::IronMine) => Cargo::Iron,
                    Some(Kind::SulphurMine) => Cargo::Sulphur,
                    Some(Kind::CrystalMine) => Cargo::Crystals,
                    _ => Cargo::Stone,
                };
                cart(frame, cam, beasts.as_deref_mut(), (n.x + dx / d * 4.0, n.y + dy / d * 4.0, dy.atan2(dx)), figure::HAND_CART, Some(ore));
            }
            // Sparks off the anvil as the hammer comes down, and off the grindstone.
            if matches!(trade, Some(Kind::Smithy | Kind::Weaponsmith)) && yard_work.is_some_and(|(l, at)| at && matches!(l, Labour::Hammer | Labour::Grind)) && step % 2 == 1 {
                let (sx, sy) = cam.to_frame(frame.w, frame.h, n.look.0, n.look.1);
                for k in 0..1 + hash2(n.id, (time * 8.0) as u32, 0x5A) % 3 {
                    let h = hash2(n.id, k + (time * 8.0) as u32, 0x5B);
                    frame.glow(sx + (h % 5) as i32 - 2, sy + ((h >> 4) % 5) as i32 - 2, [255, 214, 120]);
                }
            }
        } else if size == 2 {
            // 2 x 2 with a shadow pixel to the south-east.
            frame.blend(fx + 1, fy + 1, [0, 0, 0], 90);
            frame.put(fx - 1, fy - 1, head);
            frame.put(fx, fy - 1, head);
            frame.put(fx - 1, fy, body);
            frame.put(fx, fy, body);
            if n.carry > 0 {
                frame.put(fx + 1, fy, [222, 200, 140]);
            }
            if watch {
                frame.glow(fx + 1, fy - 1, [255, 214, 120]);
            }
        } else if size == 1 {
            frame.put(fx, fy - 1, head);
            frame.put(fx, fy, body);
        } else {
            frame.put(fx, fy, head);
        }
    }
}

/// What the children at play have with them: a ball thrown between two
/// lines, snowballs, kites on the wind, splashes in the puddles.
fn play_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    use crate::sim::npc::Play;
    if cam.zoom > 1 {
        return;
    }
    let w = &game.world;
    let wet = game.clock.weather().wet;
    let (strength, toward) = game.clock.wind();
    let (wx, wy) = ((toward * std::f32::consts::TAU).cos(), (toward * std::f32::consts::TAU).sin());
    let mut sides: std::collections::BTreeMap<u32, (Play, Vec<(f32, f32)>, Vec<(f32, f32)>)> = std::collections::BTreeMap::new();
    for n in game.npcs.iter().filter(|n| n.state == State::Play && w.inside(n.x as i32, n.y as i32)) {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, n.x, n.y);
        if fx < -40 || fy < -40 || fx > frame.w as i32 + 40 || fy > frame.h as i32 + 40 {
            continue;
        }
        let Some((play, gang, slot)) = game.playing(n) else { continue };
        match play {
            Play::Ball | Play::Snowballs => {
                let e = sides.entry(gang).or_insert((play, Vec::new(), Vec::new()));
                if slot % 2 == 0 { e.1.push((n.x, n.y)) } else { e.2.push((n.x, n.y)) }
            }
            // Half the gang holds a kite; the rest run along.
            Play::Kites if slot % 2 == 0 => {
                // Up on the wind, bobbing, its string slack from the hand.
                let bob = (time * 2.0 + slot as f32).sin() * 1.5;
                let reach = 12.0 + strength * 8.0;
                let (kx, ky) = (n.x + wx * reach - wy * bob, n.y + wy * reach + wx * bob);
                let (kfx, kfy) = cam.to_frame(frame.w, frame.h, kx, ky);
                let steps = (kfx - fx).abs().max((kfy - fy).abs()).max(1);
                for k in (1..steps).step_by(2) {
                    frame.blend(fx + (kfx - fx) * k / steps, fy + (kfy - fy) * k / steps, [230, 226, 214], 120);
                }
                for k in 1..4 {
                    let sway = ((time * 4.0 + k as f32).sin() * 0.8) as i32;
                    frame.put(kfx + (wx * (k + 1) as f32) as i32 - (wy as i32) * sway, kfy + (wy * (k + 1) as f32) as i32 + (wx as i32) * sway, [226, 220, 200]);
                }
                let colour = [[196, 58, 48], [214, 178, 84], [70, 110, 170]][(n.id % 3) as usize];
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    frame.put(kfx + dx, kfy + dy, colour);
                }
            }
            Play::Puddles if wet > 0.2 && is_road(w.ground[w.idx(n.x as usize, n.y as usize)], w.wear[w.idx(n.x as usize, n.y as usize)]) => {
                for k in 0..2u32 {
                    let h = hash2(n.id, (time * 8.0) as u32, k);
                    frame.blend(fx + (h & 3) as i32 - 2, fy + ((h >> 2) & 3) as i32 - 1, [214, 226, 236], 170);
                }
            }
            _ => {}
        }
    }
    // A ball, or snowballs, flying from one side to the other, high in the
    // middle of the throw, its shadow on the ground beneath.
    for (gang, (play, a, b)) in sides {
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let throws = if play == Play::Snowballs { 2 } else { 1 };
        for k in 0..throws {
            let phase = time * 0.8 + (gang % 97) as f32 * 0.31 + k as f32 * 0.5;
            let i = phase.floor() as usize;
            let (mut from, mut to) = (a[(i / 2 + k) % a.len()], b[(i / 2 + k * 3) % b.len()]);
            if i % 2 == 1 {
                std::mem::swap(&mut from, &mut to);
            }
            let t = phase.fract();
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
            frame.blend(fx, fy, [0, 0, 0], 70);
            let lift = ((t * std::f32::consts::PI).sin() * 4.0) as i32;
            frame.put(fx, fy - lift, if play == Play::Snowballs { [242, 246, 250] } else { [232, 214, 168] });
        }
    }
}

/// Snowmen the children have built: a round body, a head with coal eyes
/// and a carrot, stick arms. They stand till the thaw.
fn snowmen_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let w = &game.world;
    for &(x, y) in &game.snowmen {
        if !w.inside(x as i32, y as i32) || stands_up(w.cover[w.idx(x as usize, y as usize)]) {
            continue;
        }
        let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
        if fx < -6 || fy < -6 || fx > frame.w as i32 + 6 || fy > frame.h as i32 + 6 {
            continue;
        }
        if cam.zoom == 2 {
            frame.put(fx, fy, [236, 240, 244]);
            continue;
        }
        let mut marks: Vec<(i32, i32, Rgb)> = Vec::new();
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                if dx * dx + dy * dy <= 5 {
                    marks.push((dx, dy + 1, if dx + dy > 1 { [196, 204, 214] } else { [236, 240, 244] }));
                }
            }
        }
        for (dx, dy) in [(-1, -3), (0, -3), (1, -3), (-1, -2), (0, -2), (1, -2)] {
            marks.push((dx, dy, [246, 248, 250]));
        }
        marks.extend([(-1, -3, [30, 28, 30]), (1, -3, [30, 28, 30]), (0, -2, [226, 120, 40]), (-3, 0, [96, 70, 44]), (-4, -1, [96, 70, 44]), (3, 0, [96, 70, 44]), (4, -1, [96, 70, 44])]);
        for &(dx, dy, _) in &marks {
            frame.blend(fx + dx + 1, fy + dy + 1, [0, 0, 0], 60);
        }
        for (dx, dy, c) in marks {
            frame.put(fx + dx, fy + dy, c);
        }
    }
}

/// States in which a villager is walking a path.
/// The way a figure faces to look along (dx, dy), if that is any way at all.
fn face_toward(dx: f32, dy: f32) -> Option<u8> {
    if dx.abs().max(dy.abs()) < 0.3 {
        None
    } else if dx.abs() > dy.abs() {
        Some(if dx > 0.0 { 1 } else { 3 })
    } else {
        Some(if dy > 0.0 { 0 } else { 2 })
    }
}

fn walking(s: State) -> bool {
    matches!(
        s,
        State::ToWork | State::ToSpot | State::ToForage | State::ToStones | State::ToPave | State::ToMow | State::ToStore | State::ToFetch | State::ToPier | State::ToLoiter | State::ToHome | State::ToBuild | State::Arrive | State::Leave | State::Flee | State::Fire | State::Supply
    )
}

/// Windmill sails: four arms turning over the tower, the cap turned into the
/// wind, faster the harder it blows.
fn sails_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let (strength, toward) = game.clock.wind();
    // How far round the sails have gone: they creep in a calm and race in a gale.
    let turn = time * (0.3 + strength * 3.0);
    let z = cam.zoom as f32;
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind() == Kind::Mill) else { continue };
        // A windmill: its sails on the cap, at the edge of the tower facing
        // into the wind, standing across it - seen from above, a turning
        // white cross, foreshortened.
        let into = toward * std::f32::consts::TAU;
        let (hx, hy) = (b.pose.x - into.cos() * 11.0, b.pose.y - into.sin() * 11.0);
        let across = (toward + 0.25) * std::f32::consts::TAU;
        let (ax, ay) = (across.cos(), across.sin());
        let (wx, wy) = (-ay, ax);
        for arm in 0..4 {
            let a = turn + i as f32 + arm as f32 * std::f32::consts::FRAC_PI_2;
            let (s, c) = a.sin_cos();
            // The cloth of each sail lies to one side of its arm, a pixel wide.
            let (px, py) = (-ax * s + wx * c * 0.35, -ay * s + wy * c * 0.35);
            let len = (px * px + py * py).sqrt().max(0.01);
            for k in 1..17 {
                let r = k as f32;
                let (x, y) = (hx + ax * c * r + wx * s * r * 0.35, hy + ay * c * r + wy * s * r * 0.35);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, if k < 3 { [70, 54, 40] } else if (k as f32 * z) as i32 % 3 == 0 { [196, 190, 176] } else { [238, 234, 226] });
                if k >= 4 {
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x + px / len, y + py / len);
                    frame.put(fx, fy, [214, 208, 194]);
                }
            }
        }
    }
}

/// The fishers' boats: one for each fisher out, rowing slowly about the
/// water off the pier. Only to look at.
fn boats_pass(game: &Game, cam: &Camera, time: f32, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let w = &game.world;
    // Each dock's fishers, in order of who came first: each has a boat of their own.
    let mut crews: Vec<Vec<&crate::sim::npc::Npc>> = vec![Vec::new(); game.buildings.len()];
    for n in game.npcs.iter() {
        if let Some(crew) = crews.get_mut(n.job as usize) {
            crew.push(n);
        }
    }
    for crew in crews.iter_mut() {
        crew.sort_by_key(|n| n.id);
    }
    // A boat nine pixels long along its heading, the fisher amidships if manned;
    // under a bridge, hidden by its deck (the owner, 2026-12-01). At the
    // nearest view with the painting on, the painting's (`figure::BOAT`;
    // 2026-12-07), but with its middle under a bridge the frame's still (a
    // boat moored at a fishery lies across the edge of its deck: painted,
    // over it).
    let put = |frame: &mut Frame, px: f32, py: f32, c: [u8; 3]| {
        let (px, py) = (px.round() as i32, py.round() as i32);
        let (wx, wy) = cam.to_world(frame.w, frame.h, px, py);
        if !(w.inside(wx as i32, wy as i32) && is_bridge(w.cover[w.idx(wx as usize, wy as usize)])) {
            frame.put(px, py, c);
        }
    };
    let bridged = |x: f32, y: f32| w.inside(x as i32, y as i32) && is_bridge(w.cover[w.idx(x as usize, y as usize)]);
    let boat = |frame: &mut Frame, out: Option<&mut Vec<figure::Beast>>, x: f32, y: f32, a: f32, manned: bool| {
        let (hx, hy) = (a.cos(), a.sin());
        if let Some(out) = out.filter(|_| (-1..=1).all(|k| !bridged(x + hx * k as f32, y + hy * k as f32))) {
            out.push(figure::Beast { x, y, heading: a, kind: figure::BOAT, pick: manned as u8, scale: 1.0, load: None, lift: 0.0, club: 0.0 });
            return;
        }
        let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
        let (sx, sy) = (-hy, hx);
        for k in -4i32..=4 {
            let (bx, by) = (fx as f32 + hx * k as f32, fy as f32 + hy * k as f32);
            put(frame, bx, by, [110, 78, 48]);
            if k.abs() <= 3 {
                let fisher = manned && k.abs() <= 1;
                put(frame, bx + sx, by + sy, [86, 62, 40]);
                put(frame, bx - sx, by - sy, if fisher { [62, 96, 124] } else { [96, 70, 44] });
            }
        }
    };
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind() == Kind::Dock) else { continue };
        let wet = |x: f32, y: f32| w.inside(x as i32, y as i32) && is_water(w.ground[w.idx(x as usize, y as usize)]);
        // Each boat keeps to a spot of open water, drifting a little about it:
        // out where the dock last fished (the middle of a fish region, which
        // can be dry land), else off the pier's tip, else at the tip itself -
        // and always in water rowed to straight from the tip, not a lake beyond.
        let tip = b.pose.pier_tip();
        let reached = |x: f32, y: f32| {
            let steps = ((x - tip.0).hypot(y - tip.1) / 3.0) as i32 + 1;
            (0..=steps).all(|k| {
                let f = k as f32 / steps as f32;
                wet(tip.0 + (x - tip.0) * f, tip.1 + (y - tip.1) * f)
            })
        };
        let ring = |(tx, ty): (f32, f32)| -> Vec<(f32, f32)> {
            (0..24)
                .map(|j| {
                    let (a, r) = (j as f32 * 2.4, 12.0 + (j % 4) as f32 * 12.0);
                    (tx + a.cos() * r, ty + a.sin() * r)
                })
                .filter(|&(x, y)| (-6..=6).all(|d| wet(x + d as f32, y) && wet(x, y + d as f32)) && reached(x, y))
                .collect()
        };
        // In winter the boats lie upturned on the shore beside the hut,
        // their keels up; the rest of the year nets hang drying on poles
        // before it.
        let land = |x: f32, y: f32| w.inside(x as i32, y as i32) && !is_water(w.ground[w.idx(x as usize, y as usize)]);
        if game.clock.season() == crate::time::WINTER {
            let heading = b.pose.dy.atan2(b.pose.dx);
            for k in 0..b.kind().jobs() as usize {
                let (x, y) = b.pose.world(if k % 2 == 0 { -13.0 } else { 13.0 }, 12.0 + (k / 2) as f32 * 4.0);
                if land(x, y) {
                    match beasts.as_deref_mut() {
                        Some(out) => out.push(figure::Beast { x, y, heading, kind: figure::UPTURNED, pick: 0, scale: 1.0, load: None, lift: 0.0, club: 0.0 }),
                        None => upturned(frame, cam, x, y, heading),
                    }
                }
            }
            // Those fishing stand at the pier's end, each over a hole cut in the
            // ice beside the pier, off the planks: the first on one side, the
            // second on the other.
            for (k, n) in crews[i].iter().enumerate().filter(|(_, n)| n.state == State::Work) {
                let side = if k % 2 == 0 { 3.0 } else { -3.0 };
                let (ox, oy) = (n.x - b.pose.dy * side, n.y + b.pose.dx * side);
                if wet(ox, oy) {
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, ox, oy);
                    frame.put(fx, fy, [26, 40, 52]);
                }
            }
            continue;
        }
        // (Painted, the nets' picture across the rack's middle, its poles at
        // its ends, where both poles stand on land.)
        let rack = beasts.as_deref_mut().filter(|_| [4.0, 10.0].iter().all(|&u| {
            let (x, y) = b.pose.world(u, 10.0);
            land(x, y)
        }));
        if let Some(out) = rack {
            let ((x, y), (x1, y1)) = (b.pose.world(7.0, 10.0), b.pose.world(7.0, 11.0));
            out.push(figure::Beast { x, y, heading: (y1 - y).atan2(x1 - x), kind: figure::NETS, pick: 0, scale: 1.0, load: None, lift: 0.0, club: 0.0 });
        }
        for (u, v) in (4..=10).flat_map(|u| (9..=11).map(move |v| (u, v))).filter(|_| beasts.is_none()) {
            let (x, y) = b.pose.world(u as f32, v as f32);
            if !land(x, y) {
                continue;
            }
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
            if u == 4 || u == 10 {
                frame.put(fx, fy, [96, 70, 44]);
            } else if (u + v) % 2 == 0 {
                frame.put(fx, fy, [168, 158, 136]);
            }
        }
        // Moored boats lie along the pier.
        let along = b.pose.dy.atan2(b.pose.dx);
        for k in 0..b.kind().jobs() as usize {
            let moor = b.pose.mooring(k);
            let Some(n) = crews[i].get(k).filter(|n| n.state == State::Work) else {
                // (Painted, a moored boat lies just off the deck's edge, out
                // on the water, its whole length clear of the planks - the
                // frame's lies under them, its ends showing.)
                let off = if beasts.is_some() {
                    let (w0, w1) = (b.pose.world(0.0, 0.0), b.pose.world(0.0, -1.0));
                    let (ox, oy, ax, ay) = (w1.0 - w0.0, w1.1 - w0.1, along.cos(), along.sin());
                    (0..=12).map(|s| (moor.0 + ox * s as f32, moor.1 + oy * s as f32)).find(|&(x, y)| (-5..=5).all(|k| !bridged(x + ax * k as f32, y + ay * k as f32)))
                } else {
                    None
                };
                let (x, y) = off.unwrap_or(moor);
                boat(frame, beasts.as_deref_mut(), x, y, along, false);
                continue;
            };
            // Out to the water the boat set out for.
            let mut spots = ring((n.tx, n.ty));
            if spots.is_empty() {
                spots = ring(tip);
            }
            if spots.is_empty() {
                spots.push(tip);
            }
            let sail = (((n.tx - tip.0).hypot(n.ty - tip.1) / crate::config::BOAT_PACE) as u32).max(1) as f32;
            let (sx, sy) = spots[(k * 7 + i) % spots.len()];
            // How far out: rowing out, fishing there, or rowing back.
            let t = if n.timer > 0 { n.timer as f32 / sail } else { (n.work as f32 / sail).min(1.0) };
            let drift = time * 0.3 + k as f32;
            let at = t >= 1.0;
            let (x, y) = (moor.0 + (sx - moor.0) * t + if at { drift.sin() * 1.5 } else { 0.0 }, moor.1 + (sy - moor.1) * t + if at { (drift * 0.7).cos() } else { 0.0 });
            let heading = if at { 0.0 } else { (sy - moor.1).atan2(sx - moor.0) };
            boat(frame, beasts.as_deref_mut(), x, y, heading, true);
        }
    }
}

/// A boat lying upturned on the shore: its tarred bottom up, the keel along
/// its middle.
fn upturned(frame: &mut Frame, cam: &Camera, x: f32, y: f32, a: f32) {
    let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
    let (hx, hy) = (a.cos(), a.sin());
    let (sx, sy) = (-hy, hx);
    for k in -4i32..=4 {
        let (bx, by) = (fx as f32 + hx * k as f32, fy as f32 + hy * k as f32);
        frame.put(bx.round() as i32, by.round() as i32, [52, 44, 38]);
        if k.abs() <= 3 {
            frame.put((bx + sx).round() as i32, (by + sy).round() as i32, [78, 64, 50]);
            frame.put((bx - sx).round() as i32, (by - sy).round() as i32, [70, 58, 46]);
        }
    }
}

/// Horses: the spare ones in their paddock, and one walking the capstan
/// beside each horse-powered mine.
fn horses_pass(game: &Game, cam: &Camera, time: f32, dt: f32, gin: &mut Vec<f32>, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    use crate::sim::building::{BALES, STABLE_PEN};
    use std::f32::consts::PI;
    if cam.zoom > 2 {
        return;
    }
    let horse = |frame: &mut Frame, beasts: Option<&mut Vec<figure::Beast>>, x: f32, y: f32, a: f32, h: u32| steed(frame, cam, beasts, (x, y, a), 7.0, h);
    // (Which picture a building's `k`th horse is.)
    let id = |b: &crate::sim::building::Building, k: usize| hash2(b.pose.x as u32, b.pose.y as u32, k as u32);
    // Directions in a building's own frame, turned into the world's.
    let heading = |b: &crate::sim::building::Building, du: f32, dv: f32| (du * b.pose.dx + dv * b.pose.dy).atan2(-du * b.pose.dy + dv * b.pose.dx);
    let mut working = vec![false; game.buildings.len()];
    for n in game.npcs.iter().filter(|n| n.state == State::Work) {
        if let Some(w) = working.get_mut(n.job as usize) {
            *w = true;
        }
    }
    // Each mine's horses: walking the gin while its miners work and the
    // pair is fed, else resting in the pen by the hay - and walking over
    // between the two.
    gin.resize(game.buildings.len(), 0.0);
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind().quarries().is_some()) else { continue };
        let (gu, gv) = b.kind().gin();
        let at_work = working[i] && b.horsed;
        gin[i] = (gin[i] + if at_work { dt } else { -dt } * 0.4).clamp(0.0, 1.0);
        for k in 0..(b.horses as usize).min(HORSES_PER_MINE as usize) {
            let a = time * 0.6 + i as f32 + k as f32 * PI;
            let ring = (gu + a.cos() * 5.0, gv + a.sin() * 5.0);
            let pen = (gu - 2.0 + k as f32 * 4.0, gv + 17.0);
            if gin[i] >= 1.0 {
                let (x, y) = b.pose.world(ring.0, ring.1);
                horse(frame, beasts.as_deref_mut(), x, y, heading(b, -a.sin(), a.cos()), id(b, k));
            } else {
                let t = gin[i];
                let (u, v) = (pen.0 + (ring.0 - pen.0) * t, pen.1 + (ring.1 - pen.1) * t);
                let (x, y) = b.pose.world(u, v);
                let face = if t > 0.0 && t < 1.0 { heading(b, ring.0 - pen.0, ring.1 - pen.1) } else { heading(b, 0.0, -1.0) };
                horse(frame, beasts.as_deref_mut(), x, y, face, id(b, k));
            }
        }
    }
    // A forester's hand cart, parked at the hut's side while it is home.
    for b in game.buildings.iter().flatten().filter(|b| b.built && !b.cart_away && b.kind().own_hand_cart()) {
        let (cx, cy) = b.pose.world(-12.0, b.kind().front() + 5.0);
        let (ax, ay) = b.pose.world(-13.0, b.kind().front() + 5.0);
        cart(frame, cam, beasts.as_deref_mut(), (cx, cy, (ay - cy).atan2(ax - cx)), figure::HAND_CART, None);
    }
    // A fire brigade's fire wagon before its cistern while it is home: its
    // horse in the shafts once it has one, else as a cart pulled by hand.
    for b in game.buildings.iter().flatten().filter(|b| b.built && !b.cart_away && b.kind() == Kind::FireBrigade) {
        if b.horses > 0 {
            let (cx, cy) = b.pose.world(-12.0, b.kind().front() + 6.0);
            let (hx, hy) = b.pose.world(-1.0, b.kind().front() + 6.0);
            let along = (hy - cy).atan2(hx - cx);
            cart(frame, cam, beasts.as_deref_mut(), (cx, cy, along), figure::FIRE_WAGON, None);
            horse(frame, beasts.as_deref_mut(), hx, hy, along, id(b, 0));
        } else {
            let (cx, cy) = b.pose.world(-14.5, b.kind().front() + 3.0);
            let (ax, ay) = b.pose.world(-15.5, b.kind().front() + 3.0);
            cart(frame, cam, beasts.as_deref_mut(), (cx, cy, (ay - cy).atan2(ax - cx)), figure::WATER_CART, None);
        }
    }
    // A mine's own horse cart, parked at its side with its horse hitched,
    // while it is home.
    for b in game.buildings.iter().flatten().filter(|b| b.built && !b.cart_away && !matches!(b.kind(), Kind::FireBrigade | Kind::Mason) && b.kind().own_cart().is_some_and(|gin| b.horses as u32 > gin)) {
        let (u, v) = (12.0, b.kind().front() + 9.0);
        let side = 11.0;
        let (cx, cy) = b.pose.world(u, v);
        let (hx, hy) = b.pose.world(u + side, v);
        let along = (hy - cy).atan2(hx - cx);
        cart(frame, cam, beasts.as_deref_mut(), (cx, cy, along), figure::WAGON, None);
        horse(frame, beasts.as_deref_mut(), hx, hy, along, id(b, 0));
    }
    // A mason's horse carts in its yard, a row each, those that are home.
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Mason) {
        for (k, &v) in crate::sim::building::MASON_CARTS.iter().take(b.horses as usize).enumerate() {
            let (cx, cy) = b.pose.world(crate::sim::building::MASON_YARD_U - 5.0, v);
            let (hx, hy) = b.pose.world(crate::sim::building::MASON_YARD_U + 6.0, v);
            let along = (hy - cy).atan2(hx - cx);
            cart(frame, cam, beasts.as_deref_mut(), (cx, cy, along), figure::WAGON, None);
            horse(frame, beasts.as_deref_mut(), hx, hy, along, id(b, k));
        }
    }
    // A raider's horse, under them, turned as they are (`soldiers_pass`),
    // in its horse armour if it has some.
    let w = &game.world;
    for s in game.soldiers.iter().filter(|s| s.arm.mounted() && s.visible() && w.inside(s.x as i32, s.y as i32)) {
        if w.canopy[w.idx(s.x as usize, s.y as usize)] != 0 {
            continue;
        }
        let toward = s.path.get(s.next).filter(|_| !s.drilling).copied().unwrap_or(s.look);
        let (dx, dy) = (toward.0 - s.x, toward.1 - s.y);
        let heading = if dx.hypot(dy) > 0.3 { dy.atan2(dx) } else { std::f32::consts::FRAC_PI_2 };
        let pick = hash2(s.id, 0, 0x48);
        match beasts.as_deref_mut() {
            Some(out) => out.push(figure::Beast { x: s.x, y: s.y, heading, kind: figure::HORSE, pick: (pick >> 3 & 1) as u8, scale: 1.0, load: s.barding.then_some(BARDING), lift: 0.0, club: 0.0 }),
            None => {
                crate::render::horse(frame, cam, s.x, s.y, heading, 7.0);
                if s.barding {
                    sprite(frame, cam, s.x, s.y, heading, 3.5, |u, v| (u.abs() < 2.0 && v.abs() < 1.6).then_some(BARDING));
                }
            }
        }
    }
    // Horses on their way to where they are to be kept.
    // (Each its picture by where it set out from, for the whole way.)
    for h in &game.led {
        let (tx, ty) = h.path.get(h.next).copied().unwrap_or((h.x + 1.0, h.y));
        let (sx, sy) = h.path.first().copied().unwrap_or((0.0, 0.0));
        horse(frame, beasts.as_deref_mut(), h.x, h.y, (ty - h.y).atan2(tx - h.x), hash2(sx as u32, sy as u32, h.to as u32));
    }
    // A settler leads their horse, behind them.
    for n in game.npcs.iter().filter(|n| n.horse == 1 && n.visible() && n.state != State::Home) {
        let (tx, ty) = n.path.get(n.next).copied().unwrap_or((n.x + 1.0, n.y));
        let d = (tx - n.x).hypot(ty - n.y).max(0.001);
        let (ux, uy) = ((tx - n.x) / d, (ty - n.y) / d);
        horse(frame, beasts.as_deref_mut(), n.x - ux * 6.0, n.y - uy * 6.0, uy.atan2(ux), n.id);
    }
    // Horses kept at a logistics center stand at its rail, nose to the hay,
    // eight at most (those out with a horse cart are drawn with it).
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Logistics) {
        let here = b.horses as u32;
        let tied = here.min(crate::sim::building::RAIL_SPOTS.len() as u32);
        for (k, &u) in crate::sim::building::RAIL_SPOTS[..tied as usize].iter().enumerate() {
            let (x, y) = b.pose.world(u + 0.5, b.kind().front() + crate::sim::building::RAIL_OUT);
            horse(frame, beasts.as_deref_mut(), x, y, heading(b, 0.0, -1.0), id(b, k));
        }
    }
    // Spare horses kept at a farm, in its pen by the barn.
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Farm && b.horses > 0) {
        // No pen yet: by the barn's side.
        let (px, py, r) = b.sweep.as_ref().map(|s| s.ring_at).filter(|r| r.2 > 0.0).unwrap_or_else(|| {
            let (x, y) = b.pose.world(-26.0, 0.0);
            (x, y, 10.0)
        });
        for k in 0..b.horses as usize {
            let a = time * 0.03 + k as f32 * 2.6 + b.pose.x;
            horse(frame, beasts.as_deref_mut(), px + a.cos() * r * 0.4, py + a.sin() * r * 0.4, a + std::f32::consts::FRAC_PI_2, id(b, k));
        }
    }
    // The spare horses at the horse farms, in pairs: from a grazing spot
    // to one of the hay bales and back, now and then.
    let stables: Vec<&crate::sim::building::Building> = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Stable).collect();
    for (s, b) in stables.iter().enumerate() {
        // (Those away pulling horse carts are no longer counted here.)
        let share = b.horses as u32;
        let (pu, pv) = STABLE_PEN;
        let spot = |pair: u32, step: i64| -> (f32, f32) {
            if step.rem_euclid(2) == 1 {
                let (bu, bv) = BALES[((step / 2) as usize + pair as usize) % BALES.len()];
                (pu + bu - 2.5, pv + bv + 0.5)
            } else {
                b.pose.pen_spot(hash2(pair, step as u32, s as u32 + 77), 5.0)
            }
        };
        for pair in 0..share.div_ceil(2) {
            let phase = time * 0.05 + pair as f32 * 0.37 + s as f32 * 0.21;
            let (step, frac) = (phase.floor() as i64, phase.fract());
            let (from, to) = (spot(pair, step - 1), spot(pair, step));
            // The first third of each spell is spent walking over.
            let t = (frac * 3.0).min(1.0);
            let (u, v) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let a = if t < 1.0 { heading(b, to.0 - from.0, to.1 - from.1) } else { heading(b, 1.0, 0.3) };
            for k in 0..(share - pair * 2).min(2) {
                let (x, y) = b.pose.world(u + k as f32 * 1.0, v + k as f32 * 3.0);
                horse(frame, beasts.as_deref_mut(), x, y, a, id(b, (pair * 2 + k) as usize));
            }
        }
    }
    // The sheep at the sheep farms, a flock walking their pen together:
    // white, the head dark at full zoom. Pigs, pink, wandering it one by
    // one, rooting about (`herd`).
    for (s, b) in game.buildings.iter().flatten().filter(|b| b.built && matches!(b.kind(), Kind::PigFarm | Kind::SheepFarm)).enumerate() {
        let spot = |h: u32, m: f32| {
            let (u, v) = b.pose.pen_spot(h, m);
            b.pose.world(u, v)
        };
        let sheep = b.kind() == Kind::SheepFarm;
        for k in 0..b.flock as u32 {
            let h = hash2(k, s as u32, 93);
            let at = if sheep { herd::sheep(hash2(s as u32, 91, 0), k, b.flock as u32, time, spot) } else { herd::pig(h, time, spot) };
            let ([body, side, head], kind) = if sheep { ([[222, 216, 200], [206, 200, 184], [70, 64, 60]], 0) } else { ([[222, 150, 150], [206, 136, 136], [176, 102, 104]], 1) };
            grazer(frame, cam, beasts.as_deref_mut(), &at, kind, h, [(0, body), (-1, side), (1, head)]);
        }
    }
}

/// A pen's or a pasture's animal, if not the painting's (`beasts`) then the
/// frame's: a pixel and, at full zoom, `marks` along its heading's side
/// (pixels ahead, the colour).
fn grazer(frame: &mut Frame, cam: &Camera, beasts: Option<&mut Vec<figure::Beast>>, at: &herd::At, kind: u8, h: u32, marks: [(i32, Rgb); 3]) {
    if let Some(out) = beasts {
        out.push(figure::Beast { x: at.x, y: at.y, heading: at.heading, kind, pick: (h >> 3 & 1) as u8, scale: 1.0, load: None, lift: 0.0, club: 0.0 });
        return;
    }
    let (fx, fy) = cam.to_frame(frame.w, frame.h, at.x, at.y);
    let ahead = if at.heading.cos() > 0.0 { 1 } else { -1 };
    for (k, (dx, colour)) in marks.into_iter().enumerate() {
        if k == 0 || cam.zoom == 1 {
            frame.put(fx + dx * ahead, fy, colour);
        }
    }
}

/// The light on a painted building's fire (its picture's own: an oven's, a
/// forge's, a fire pit's), where the frame would draw its embers: alight,
/// the whole fire brightening and dimming together with the flicker (one
/// beat to each 8 world pixels, so no pixel's step shows on the painting);
/// gone out (no wood: `wear` 0), the picture's flames dulled to dark
/// coals, as the frame's dull red.
fn ember_hole(wear: u8, x: usize, y: usize, flicker: u32, f: &mut u32) -> Rgb {
    if wear == 0 {
        return [104, 86, 80];
    }
    *f = (*f * (206 + hash2((x >> 3) as u32, (y >> 3) as u32, flicker) % 50)) >> 8;
    [255; 3]
}

/// Draws something lying along `heading` (radians) at world point (x, y),
/// pixel by pixel in its own terms: `paint(u, v)` is the colour `u` pixels
/// ahead of its middle and `v` to its right, if any. Every pixel on screen is
/// turned back into those terms, so the shape is solid at any angle, and it
/// shrinks with the view. A shadow falls a pixel to the south-east.
fn sprite(frame: &mut Frame, cam: &Camera, x: f32, y: f32, heading: f32, reach: f32, paint: impl Fn(f32, f32) -> Option<Rgb>) {
    let (fw, fh) = (frame.w, frame.h);
    let (cx, cy) = cam.to_frame(fw, fh, x, y);
    let r = (reach / cam.zoom as f32).ceil() as i32 + 1;
    if cx < -r || cy < -r || cx > fw as i32 + r || cy > fh as i32 + r {
        return;
    }
    let (s, c) = heading.sin_cos();
    let mut marks: Vec<(i32, i32, Rgb)> = Vec::new();
    for py in cy - r..=cy + r {
        for px in cx - r..=cx + r {
            let (wx, wy) = cam.to_world(fw, fh, px, py);
            let (dx, dy) = (wx - x, wy - y);
            if let Some(colour) = paint(dx * c + dy * s, dy * c - dx * s) {
                marks.push((px, py, colour));
            }
        }
    }
    for &(px, py, _) in &marks {
        frame.blend(px + 1, py + 1, [0, 0, 0], 70);
    }
    for (px, py, colour) in marks {
        frame.put(px, py, colour);
    }
}

/// A horse at (x, y) facing `heading`, `len` world pixels from nose to tail,
/// the painting's at the nearest view with it on (`beasts`; `h` picks its
/// picture), else the frame's (`horse`).
fn steed(frame: &mut Frame, cam: &Camera, beasts: Option<&mut Vec<figure::Beast>>, (x, y, heading): (f32, f32, f32), len: f32, h: u32) {
    match beasts {
        Some(out) => out.push(figure::Beast { x, y, heading, kind: figure::HORSE, pick: (h >> 3 & 1) as u8, scale: len / 7.0, load: None, lift: 0.0, club: 0.0 }),
        None => horse(frame, cam, x, y, heading, len),
    }
}

/// The iron grey of a raider's horse armour (`Soldier::barding`).
pub const BARDING: Rgb = [138, 142, 152];

/// A horse from above, `len` pixels from nose to tail: the head and the dark
/// mane down the neck, the body three wide, the tail.
pub(crate) fn horse(frame: &mut Frame, cam: &Camera, x: f32, y: f32, heading: f32, len: f32) {
    let half = len / 2.0;
    sprite(frame, cam, x, y, heading, half + 1.0, |u, v| {
        let v = v.abs();
        if u > half || u < -half {
            None
        } else if u > half - 2.0 {
            (v < 0.6).then_some([70, 48, 34])
        } else if u < 1.0 - half {
            (v < 0.6).then_some([52, 36, 28])
        } else if v < 0.6 {
            Some(if u > half - 4.0 { [52, 36, 28] } else { [128, 84, 52] })
        } else if v < 1.6 {
            Some([110, 72, 44])
        } else {
            None
        }
    });
}

/// Where a walker was `back` pixels ago, along the way they have come, and
/// which way they were going there: so what they pull follows the road round
/// its bends. Before the first turn it lies straight back.
pub(crate) fn trail(n: &crate::sim::npc::Npc, back: f32) -> (f32, f32, f32) {
    let (mut x, mut y) = (n.x, n.y);
    let ahead = n.path.get(n.next).copied().filter(|&(tx, ty)| (tx - x).hypot(ty - y) > 0.3);
    let mut heading = ahead.map(|(tx, ty)| (ty - y).atan2(tx - x));
    let mut left = back;
    for k in (0..n.next.min(n.path.len())).rev() {
        let (px, py) = n.path[k];
        let d = (px - x).hypot(py - y);
        if d < 0.01 {
            continue;
        }
        let along = (y - py).atan2(x - px);
        if d >= left {
            return (x + (px - x) * left / d, y + (py - y) * left / d, along);
        }
        (x, y, left) = (px, py, left - d);
        heading = Some(along);
    }
    let a = heading.unwrap_or(0.0);
    (x - a.cos() * left, y - a.sin() * left, a)
}

/// The colour of a load lying in a cart, at (u, v) in the cart's terms:
/// logs along it, stone and ore in lumps, everything else in sacks.
fn load_colour(cargo: Cargo, u: f32, v: f32) -> Rgb {
    let h = hash2((u * 2.0 + 64.0) as u32, (v * 2.0 + 64.0) as u32, cargo as u32);
    let lump = |a: Rgb, b: Rgb| if h & 3 == 0 { b } else { a };
    match cargo {
        Cargo::Wood => {
            if (v + 8.0).floor() as i32 % 2 == 0 { [136, 100, 62] } else { [104, 76, 48] }
        }
        Cargo::Stone => lump([150, 146, 138], [112, 108, 102]),
        // Coal in round black lumps, three pixels to a lump with the one
        // between them darkest: shaded on the north side, catching the light
        // on the south.
        Cargo::Coal => {
            let (row, col) = ((v + 64.0).floor() as i32, (u + 64.0).floor() as i32);
            let (a, b) = ((col + (row / 3) % 2).rem_euclid(3), row.rem_euclid(3));
            if a == 2 || b == 2 {
                [18, 17, 21]
            } else if b == 0 {
                [36, 34, 40]
            } else {
                [70, 68, 76]
            }
        }
        // (Grey, the owner's, 2026-11-21: rust-brown read as dirt.)
        Cargo::IronOre => lump([106, 108, 118], [82, 84, 94]),
        Cargo::Sulphur => lump([226, 200, 70], [170, 138, 48]),
        // (Black powder's barrels, dark; fire shells and cannons, black iron.)
        Cargo::Powder => lump([74, 52, 36], [34, 30, 30]),
        Cargo::FireShells => lump([34, 34, 40], [74, 74, 82]),
        Cargo::Cannons => lump([58, 60, 68], [30, 30, 36]),
        // (Magic: crystals blue, rune stones red - the owner, 2026-12-01.)
        Cargo::Crystals => lump([120, 184, 236], [52, 92, 168]),
        Cargo::RuneStones => lump([206, 58, 48], [120, 28, 30]),
        Cargo::ThunderShells => lump([34, 34, 40], [196, 52, 44]),
        Cargo::HorseArmour => lump([150, 152, 160], [110, 72, 44]),
        Cargo::Iron => {
            if (u + 8.0).floor() as i32 % 3 == 0 { [96, 98, 108] } else { [168, 170, 180] }
        }
        Cargo::RoofTiles => lump([168, 82, 58], [130, 58, 42]),
        Cargo::Hay => lump([214, 178, 84], [176, 144, 66]),
        Cargo::Ale | Cargo::Barrels => lump([110, 80, 52], [146, 110, 70]),
        Cargo::Meat | Cargo::Fish => lump([150, 62, 52], [170, 184, 192]),
        Cargo::Leather => lump([150, 96, 56], [118, 72, 42]),
        _ => lump([206, 186, 140], [170, 150, 108]),
    }
}

/// A load's colour as a whole (`load_colour` over a bed, averaged): what a
/// painted cart's heap is tinted to.
/// How a good lying out is painted (`figure::GOOD`): food in baskets, wood
/// as logs, stone in blocks, iron in bars, bread as loaves, meat, fish and
/// hides as they are carried; what is tipped out in a loose heap; what is
/// kept in barrels a barrel; grain, flour and the like a sack; the rest -
/// tools, arms, clothes - a closed crate.
pub(crate) fn good_look(cargo: Cargo) -> u8 {
    match cargo {
        Cargo::Food => figure::GOOD_BASKET,
        Cargo::Wood => figure::GOOD_LOGS,
        Cargo::Stone => figure::GOOD_STONE,
        Cargo::Iron => figure::GOOD_IRON,
        Cargo::Bread => figure::GOOD_BREAD,
        Cargo::Meat => figure::GOOD_MEAT,
        Cargo::Fish => figure::GOOD_FISH,
        Cargo::Hides | Cargo::Leather => figure::GOOD_HIDE,
        Cargo::Coal | Cargo::IronOre | Cargo::Sulphur | Cargo::Crystals | Cargo::Clay | Cargo::Hay | Cargo::Hemp | Cargo::RoofTiles | Cargo::RuneStones => figure::GOOD_HEAP,
        Cargo::Ale | Cargo::Barrels | Cargo::Powder | Cargo::Honey => figure::GOOD_BARREL,
        Cargo::Grain | Cargo::Flour | Cargo::Potatoes | Cargo::Wool | Cargo::Yarn => figure::GOOD_SACK,
        _ => figure::GOOD_CRATE,
    }
}

fn load_tone(cargo: Cargo) -> Rgb {
    let mut sum = [0u32; 3];
    for k in 0..64 {
        let c = load_colour(cargo, (k % 8) as f32 * 0.5 - 2.0, (k / 8) as f32 * 0.5 - 2.0);
        (0..3).for_each(|i| sum[i] += c[i] as u32);
    }
    sum.map(|s| (s / 64) as u8)
}

/// A cart, its shafts toward `heading`: `kind` one of `figure`'s carts,
/// `load` what it carries. At the nearest view with the painting on
/// (`beasts`) the painting's, as a horse is (`steed`; the owner, 2026-12-06:
/// "We also need to render the horse carts, they are still the old
/// design") - the load a heap tinted to it, or logs - else the frame's.
pub(crate) fn cart(frame: &mut Frame, cam: &Camera, beasts: Option<&mut Vec<figure::Beast>>, (x, y, heading): (f32, f32, f32), kind: u8, load: Option<Cargo>) {
    match beasts {
        Some(out) => {
            let load = load.filter(|_| matches!(kind, figure::WAGON | figure::HAND_CART)).map(|c| if c == Cargo::Wood { figure::WOOD_LOAD } else { load_tone(c) });
            out.push(figure::Beast { x, y, heading, kind, pick: 0, scale: 1.0, load, lift: 0.0, club: 0.0 });
        }
        None => match kind {
            figure::HAND_CART => sprite(frame, cam, x, y, heading, 4.5, |u, v| hand_cart(u, v, false, load)),
            figure::WATER_CART => sprite(frame, cam, x, y, heading, 4.5, water_cart),
            figure::FIRE_WAGON => sprite(frame, cam, x, y, heading, 6.0, fire_wagon),
            _ => sprite(frame, cam, x, y, heading, 6.0, |u, v| wagon(u, v, kind == figure::COVERED, load)),
        },
    }
}

const RIM: Rgb = [104, 74, 46];
const WHEEL: Rgb = [40, 30, 24];

/// A cart's bed at (u, v), `long` and `wide` either way of its middle: the
/// rim, and within it canvas over hoops, the load, or bare planks.
fn bed(u: f32, v: f32, long: f32, wide: f32, canvas: bool, load: Option<Cargo>) -> Option<Rgb> {
    if u.abs() > long || v.abs() > wide {
        None
    } else if u.abs() > long - 0.6 || v.abs() > wide - 0.6 {
        Some(RIM)
    } else if canvas {
        Some(if (u + 16.0).floor() as i32 % 3 == 0 { [180, 170, 146] } else { [214, 204, 176] })
    } else if let Some(cargo) = load {
        Some(load_colour(cargo, u, v))
    } else {
        Some(if (u + 16.0).floor() as i32 % 2 == 0 { [138, 104, 66] } else { [160, 124, 82] })
    }
}

/// A hand cart, its bed four long and four wide with the wheels outside it,
/// and its shafts ahead (`u` forward, `v` across); what it carries under
/// cloth - the dead in their shrouds - or showing.
pub(crate) fn hand_cart(u: f32, v: f32, cloth: bool, load: Option<Cargo>) -> Option<Rgb> {
    let side = v.abs();
    if u > 2.0 {
        (u <= 3.5 && (1.0..2.0).contains(&side)).then_some(RIM)
    } else if side > 2.0 {
        (side <= 3.0 && (-1.0..=1.0).contains(&u)).then_some(WHEEL)
    } else {
        bed(u, v, 2.0, 2.0, cloth, load)
    }
}

/// A fire brigade's water cart: a hand cart with a barrel lying along it -
/// dark staves, two iron hoops, the water showing at the filling hole.
pub(crate) fn water_cart(u: f32, v: f32) -> Option<Rgb> {
    let cart = hand_cart(u, v, false, None)?;
    Some(if u.abs() > 1.4 || v.abs() > 1.4 {
        cart
    } else if u.abs() < 0.5 && v.abs() < 0.5 {
        [70, 112, 152]
    } else if (u.abs() - 1.0).abs() < 0.3 {
        [74, 76, 82]
    } else {
        [98, 68, 40]
    })
}

/// A fire brigade's fire wagon without its horse: a horse cart's bed, its
/// rim painted red, with a long water tank lying along it - dark staves,
/// three iron hoops, the water showing at the filling hole.
pub(crate) fn fire_wagon(u: f32, v: f32) -> Option<Rgb> {
    let cart = wagon(u, v, false, None)?;
    if u.abs() > 4.5 || v.abs() > 2.5 {
        return Some(cart);
    }
    Some(if u.abs() > 3.9 || v.abs() > 1.9 {
        [176, 52, 40]
    } else if u.abs() < 0.6 && v.abs() < 0.6 {
        [70, 112, 152]
    } else if [0.0f32, 2.2, -2.2].iter().any(|&h| (u - h).abs() < 0.35) {
        [74, 76, 82]
    } else {
        [98, 68, 40]
    })
}

/// A horse cart or a settlers' wagon without its horse: a bed nine long and
/// five wide on four wheels, shafts ahead; a wagon's load under canvas, as
/// are the dead in their shrouds.
pub(crate) fn wagon(u: f32, v: f32, cloth: bool, load: Option<Cargo>) -> Option<Rgb> {
    let side = v.abs();
    if u > 4.5 {
        (u <= 6.0 && (1.0..2.0).contains(&side)).then_some(RIM)
    } else if side > 2.5 {
        (side <= 3.5 && (2.0..=3.5).contains(&u.abs())).then_some(WHEEL)
    } else {
        bed(u, v, 4.5, 2.5, cloth, load)
    }
}

/// Carts behind their haulers, solid at any angle and following the road:
/// a hand cart on two wheels with its shafts in the hauler's hands; a horse
/// cart or a settlers' wagon on four, its horse before it with the driver
/// riding it (the horse drawn under them). What is carried lies in the cart;
/// a wagon goes under canvas.
fn carts_pass(game: &Game, cam: &Camera, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    for n in game.npcs.iter().filter(|n| (n.cart > 0 || n.wagon) && n.visible()) {
        let load = (n.carry > 0).then_some(n.cargo);
        let water = game.with_water_cart(n);
        if n.cart == 1 && !n.wagon {
            cart(frame, cam, beasts.as_deref_mut(), trail(n, 5.5), if water { figure::WATER_CART } else { figure::HAND_CART }, load);
            continue;
        }
        let (hx, hy, ha) = trail(n, 0.0);
        let kind = if water { figure::FIRE_WAGON } else if n.wagon { figure::COVERED } else { figure::WAGON };
        cart(frame, cam, beasts.as_deref_mut(), trail(n, 11.0), kind, load);
        steed(frame, cam, beasts.as_deref_mut(), (hx, hy, ha), 9.0, n.id);
    }
    // A cart its hauler has taken home for the night stands parked in the
    // road before the house, along it - a horse cart with its horse.
    for n in game.npcs.iter().filter(|n| n.cart > 0 && n.state == State::Home) {
        let Some(home) = game.buildings.get(n.home as usize).and_then(|b| b.as_ref()) else { continue };
        let p = &home.pose;
        let along = p.dy.atan2(p.dx) + std::f32::consts::FRAC_PI_2;
        let side = if n.id % 2 == 0 { 1.0 } else { -1.0 };
        if n.cart == 1 {
            let (x, y) = p.world(side * 5.0, p.front() + 6.0);
            cart(frame, cam, beasts.as_deref_mut(), (x, y, along), figure::HAND_CART, None);
        } else {
            let (x, y) = p.world(side * 7.0 - 5.0, p.front() + 8.0);
            cart(frame, cam, beasts.as_deref_mut(), (x, y, along), figure::WAGON, None);
            let (hx, hy) = p.world(side * 7.0 + 6.0, p.front() + 8.0);
            steed(frame, cam, beasts.as_deref_mut(), (hx, hy, along), 9.0, n.id);
        }
    }
}

/// Camps on the road: a fire in a ring of stones, and a tent for every two
/// who stopped there for the night.
fn camps_pass(game: &Game, cam: &Camera, flicker: u32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let z = cam.zoom;
    // (A spot only chosen, nobody there yet, shows nothing.)
    for (i, c) in game.camps.iter().enumerate().filter(|(_, c)| c.people > 0) {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, c.x, c.y);
        if fx < -30 || fy < -30 || fx > frame.w as i32 + 30 || fy > frame.h as i32 + 30 {
            continue;
        }
        let tents = (c.people.div_ceil(2) as i32).clamp(1, 6);
        for k in 0..tents {
            let a = k as f32 / tents as f32 * std::f32::consts::TAU + i as f32;
            let (tx, ty) = cam.to_frame(frame.w, frame.h, c.x + a.cos() * 16.0, c.y + a.sin() * 16.0);
            // Canvas over a ridge pole, the sunward side lighter, the door dark.
            let (half, tall) = if z == 1 { (3, 2) } else { (1, 1) };
            for dy in -tall..=tall {
                for dx in -half..=half {
                    let colour = if dy == 0 { [150, 138, 110] } else if dy < 0 { [222, 212, 184] } else { [188, 178, 150] };
                    frame.put(tx + dx, ty + dy, colour);
                }
            }
            frame.put(tx + half, ty, [40, 34, 30]);
        }
        // The fire: stones round it, and the flames never still.
        let glow = [[255, 196, 84], [255, 150, 60], [240, 110, 50]][(hash2(i as u32, flicker, 43) % 3) as usize];
        if z == 1 {
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                frame.put(fx + dx, fy + dy, [112, 108, 104]);
            }
        }
        frame.put(fx, fy, glow);
    }
}

/// Cattle, sheep and pigs inside their fences. Purely for the eye: each cow
/// ambles slowly around a spot of its own, inside the ring; the sheep go
/// about it as a flock and the pigs one by one (`herd`).
fn animals_pass(game: &Game, cam: &Camera, time: f32, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(sweep) = b.as_ref().filter(|b| b.built).and_then(|b| b.sweep.as_ref()).filter(|s| s.fenced) else { continue };
        let Some(b) = b else { continue };
        let (cx, cy, radius) = sweep.ring_at;
        // The fence wanders in and out; keep the animals well inside it.
        let reach = radius * 0.75 - 1.0;
        let (body, spot): (Rgb, Rgb) = match sweep.animals {
            CATTLE => ([104, 70, 48], [214, 206, 190]),
            SHEEP => ([222, 216, 200], [70, 64, 60]),
            _ => ([214, 150, 140], [170, 110, 104]),
        };
        // A spot of the pasture `m` pixels inside the ring.
        let place = |h: u32, m: f32| {
            let (a, r) = ((h & 1023) as f32 / 1023.0 * std::f32::consts::TAU, (((h >> 10) & 255) as f32 / 255.0).sqrt() * (reach - m).max(0.0));
            (cx + a.cos() * r, cy + a.sin() * r)
        };
        for k in 0..sweep.herd as u32 {
            let h = hash2(i as u32, k, 71);
            // The cattle each round a home spot of its own; the sheep a flock
            // and the pigs wandering (`herd`).
            let at = match sweep.animals {
                CATTLE => {
                    let (hx, hy) = place(h, 2.0);
                    let at = |t: f32| (hx + t.cos() * 1.5, hy + (t * 0.7).sin() * 1.5);
                    let t = time * 0.12 + (h >> 18) as f32;
                    let ((x, y), (nx, ny)) = (at(t), at(t + 0.05));
                    herd::At { x, y, heading: (ny - y).atan2(nx - x) }
                }
                SHEEP => herd::sheep(hash2(i as u32, 71, 0), k, sweep.herd as u32, time, place),
                _ => herd::pig(h, time, place),
            };
            if !b.pose.contains(at.x, at.y, 2.0) {
                let kind = match sweep.animals { SHEEP => 0, CATTLE => 2, _ => 1 };
                grazer(frame, cam, beasts.as_deref_mut(), &at, kind, h, [(0, body), (1, if sweep.animals == SHEEP { body } else { spot }), (2, spot)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tracked layer cleared is clear, and all drawn on it lies in
    /// marked squares - at a square's edge too.
    #[test]
    fn a_tracked_layer_is_cleared_where_it_was_drawn_on() {
        let mut f = Frame::layer(40, 40, 4);
        f.track();
        let edge = (MARK / 4) as i32;
        f.rect(edge - 2, edge - 2, 4, 4, [9, 9, 9]);
        f.paint_fine(MARK as i32 * 2 - 1, 3, [1, 2, 3, 255]);
        f.blit_fine(MARK as i32 - 3, 100, 6, &[[5, 5, 5, 255]; 12]);
        let across = f.squares().0;
        for (k, p) in f.px.iter().enumerate().filter(|(_, p)| p[3] != 0) {
            let (x, y) = (k % f.pw(), k / f.pw());
            assert_eq!(f.marks[(y / MARK) * across + x / MARK], 1, "{x}, {y} drawn on ({p:?}), its square not marked");
        }
        assert!(f.px.iter().any(|p| p[3] != 0));
        f.clear();
        assert!(f.px.iter().all(|p| *p == [0; 4]) && f.marks.iter().all(|&m| m == 0) && f.wiped.iter().any(|&m| m == 1));
    }

    /// A stone road's cobbles are tight (the owner, 2026-12-06: "tighter
    /// ... less dirt"): fewer joint pixels than a third (the round cobbles
    /// had 36%), but more than a fifth, so the stones stay apart.
    #[test]
    fn a_stone_roads_cobbles_are_tight() {
        let joints = (0..100).flat_map(|y| (0..100).map(move |x| (x, y))).filter(|&(x, y)| cobble(x, y).is_none()).count();
        assert!((2_000..3_300).contains(&joints), "{joints} of 10,000 pixels joints");
    }

    /// While the window fogs the frame (`Renderer::gpu_fog`), what is drawn
    /// after the fog - the war map, the bubbles, the interface's marks - is
    /// marked, so the window leaves it unfogged; nothing before it is. A
    /// blend after it lies over the ground fogged first, as on the
    /// processor, so out of sight it does not show the ground unfogged.
    #[test]
    fn drawn_after_the_fog_is_marked() {
        let mut f = Frame::new(3, 1);
        f.put(0, 0, [100, 100, 100]);
        assert_eq!(f.px[0][3], 255, "before the fog: not marked");
        f.after = true;
        // (All of it out of sight, explored.)
        f.fog = Some(Box::new(fog::FogAt { x0: 0, y0: 0, w: 1, h: 1, shown: vec![0], lit: vec![255], origin: (0.0, 0.0), z: 1.0 }));
        f.put(1, 0, [10, 20, 30]);
        f.blend(0, 0, [200, 0, 0], 128);
        let ground = fog::fogged([100, 100, 100], 0);
        let mixed: [u8; 3] = std::array::from_fn(|k| ((ground[k] as u32 * 128 + [200, 0, 0][k] * 128) >> 8) as u8);
        assert_eq!(f.px[1], [10, 20, 30, AFTER_FOG], "a put after it: marked, as drawn");
        assert_eq!(f.px[0], [mixed[0], mixed[1], mixed[2], AFTER_FOG], "a blend after it: over the ground fogged, marked");
        // Painted, a whole mark (a flag, the patrol line) blended onto a
        // hole: marked too, above the fog.
        f.hollow = true;
        f.clear_under();
        f.px[2] = [0, 0, 0, 0];
        f.blend(2, 0, [250, 226, 120], 256);
        assert_eq!(f.px[2], [250, 226, 120, AFTER_FOG], "a whole blend onto a hole after it: marked");
    }

    /// Painted (a hollow frame), smoke blended onto a hole keeps the light
    /// there (`Frame::under`), and a selected building's green blended over
    /// faint smoke still shows nearly whole (the owner, 2026-12-06: "it goes
    /// into shadow like looking", "the green overlay disapears where there
    /// is smoke").
    #[test]
    fn smoke_on_a_hole_keeps_its_light_and_lets_green_show() {
        let mut f = Frame::new(2, 1);
        f.hollow = true;
        f.clear_under();
        f.px = vec![[200, 190, 180, 0], [200, 190, 180, 0]];
        f.blend(0, 0, [140, 136, 132], 20);
        assert_eq!(f.under[0], [200, 190, 180, 1], "the light under the puff kept");
        assert_eq!(f.px[0], [140, 136, 132, 20], "the puff laid as see-through as it was blended");
        assert_eq!(f.under[1][3], 0, "nothing kept where nothing was blended");
        f.blend(0, 0, [120, 220, 120], 220);
        let p = f.px[0];
        assert!(p[3] >= 220 && p[1] > 210 && p[0] < 130, "the green over the faint puff, as good as whole: {p:?}");
    }

    /// Beyond the map's edges nothing is worked out (`Beyond`,
    /// `painted-far-plan.md`, phase A): `on_map` is the pixels whose middle
    /// lies on the map, and the dark the light copies in where nothing was
    /// drawn is the dark it makes pixel by pixel where something was.
    #[test]
    fn the_dark_beyond_the_map_is_copied_as_it_would_be_lit() {
        let (fw, fh) = (600, 300);
        let cam = Camera { x: 100.0, y: 180.0, zoom: 2 };
        let ((xs, ys), (ox, oy)) = (on_map(&cam, 256, fw, fh), cam.origin(fw, fh));
        assert!(!xs.is_empty() && !ys.is_empty() && xs.len() < fw && ys.len() < fh);
        for fx in 0..fw {
            assert_eq!(xs.contains(&fx), (0..256).contains(&(ox + fx as i32 * 2 + 1)), "column {fx}");
        }
        for fy in 0..fh {
            assert_eq!(ys.contains(&fy), (0..256).contains(&(oy + fy as i32 * 2 + 1)), "row {fy}");
        }
        // By night, a frame wholly beyond the map: lit as it is, and lit
        // with a speck drawn in every run of the grain.
        let mut game = Game::with_world(crate::world::World::blank(256), 1);
        game.clock.tick = (0..crate::config::DAY_TICKS as u64).step_by(60).find(|&t| {
            game.clock.tick = t;
            Pal::new(&game.clock).daylight < 0.1
        }).expect("a night");
        let pal = Pal::new(&game.clock);
        assert!(pal.ambient.iter().all(|&a| a < 0.9), "the night dims: {:?}", pal.ambient);
        let away = Camera { x: -9000.0, y: -9000.0, zoom: 2 };
        let lit = |speck: bool| {
            let mut frame = Frame::new(fw, fh);
            for (y, row) in frame.px.chunks_mut(fw).enumerate() {
                Beyond::get().fill(row, y, (0, fw));
                for p in row.iter_mut().step_by(97).filter(|_| speck) {
                    *p = [200, 120, 40, 255];
                }
            }
            light::light_pass(&game, &away, &pal, &light::lamps(&game, &away, &pal, 0, (frame.w, frame.h)), &mut frame);
            frame.px
        };
        let (plain, specked) = (lit(false), lit(true));
        assert!(plain.iter().zip(Beyond::get().0.iter().cycle()).any(|(a, b)| a != b), "the dark is lit");
        for (i, (a, b)) in plain.iter().zip(&specked).enumerate().filter(|(i, _)| (i % fw) % 97 != 0) {
            assert_eq!(a, b, "pixel {}, {}", i % fw, i / fw);
        }
    }

    /// A puff in its last moment, blended at no alpha, leaves a hole as it
    /// was: open, with the light falling there - not the puff's grey, which
    /// the painting under it would be lit by as a shadow.
    #[test]
    fn a_puff_at_no_alpha_leaves_a_hole_alone() {
        let mut f = Frame::new(1, 1);
        f.hollow = true;
        f.clear_under();
        f.px = vec![[200, 190, 180, 0]];
        f.blend(0, 0, [206, 199, 193], 0);
        assert_eq!((f.px[0], f.under[0][3]), ([200, 190, 180, 0], 0));
    }
}
