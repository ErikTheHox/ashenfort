//! The fog of war (`sim::sight`): land out of sight grey and dim, land not
//! explored black.

use super::{rows_at_once, Camera, Frame};
use crate::config::*;
use crate::sim::Game;
use rayon::prelude::*;

/// A colour as seen so well (0 to 255): out of sight, grey and dim.
pub fn fogged(c: [u8; 3], seen: u8) -> [u8; 3] {
    let grey = (c[0] as u32 * 77 + c[1] as u32 * 150 + c[2] as u32 * 29) >> 8;
    let seen = seen as u32;
    c.map(|v| {
        let dim = (v as u32 + grey) * FOG_LIGHT / 512;
        ((v as u32 * seen + dim * (255 - seen)) / 255) as u8
    })
}

pub fn fog_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    let (n, shown, lit) = (game.sight.n, &game.sight.shown, &game.sight.lit);
    if shown.is_empty() {
        return;
    }
    let (ox, oy) = cam.origin(frame.w, frame.h);
    let (z, cell) = (cam.zoom as f32, SIGHT_CELL as f32);
    // (Between the middles of four squares: the two each way, and how far on.)
    let between = |p: f32| {
        let p = (p / cell - 0.5).clamp(0.0, (n - 1) as f32);
        (p as usize, (p as usize + 1).min(n - 1), p.fract())
    };
    // (The same squares across for every row: where each begins, and how far
    // on from its middle each of the frame's columns is.)
    let (w, hollow) = (frame.w, frame.hollow);
    let columns: Vec<(usize, usize, f32)> = (0..w).map(|fx| between(ox as f32 + (fx as f32 + 0.5) * z)).collect();
    let starts: Vec<usize> = (0..w).filter(|&fx| fx == 0 || columns[fx].0 != columns[fx - 1].0).chain([w]).collect();
    frame.px.par_chunks_mut(w).enumerate().with_min_len(rows_at_once(w)).for_each(|(fy, row)| {
        let (y0, y1, ty) = between(oy as f32 + (fy as f32 + 0.5) * z);
        let at = |v: &[u8], x: usize| if v.is_empty() { 255.0 } else { v[y0 * n + x] as f32 * (1.0 - ty) + v[y1 * n + x] as f32 * ty };
        for span in starts.windows(2) {
            let (x0, x1, _) = columns[span[0]];
            let (a, b, la, lb) = (at(shown, x0), at(shown, x1), at(lit, x0), at(lit, x1));
            if a + b >= 509.0 && la + lb >= 509.0 {
                continue;
            }
            // (A hole onto the painted world: that is fogged as it is painted.)
            for (p, c) in row[span[0]..span[1]].iter_mut().zip(&columns[span[0]..span[1]]).filter(|(p, _)| !(hollow && p[3] == 0)) {
                let [r, g, b] = fogged([p[0], p[1], p[2]], (a + (b - a) * c.2) as u8);
                let l = (la + (lb - la) * c.2) as u32;
                let [r, g, b] = [r, g, b].map(|v| (v as u32 * l / 255) as u8);
                *p = [r, g, b, p[3]];
            }
        }
    });
}

/// The sight squares over a frame's view (`Frame::fog`), while the window
/// fogs the frame (`Renderer::gpu_fog`): what is blended onto it after the
/// fog is laid over the ground fogged here first, as `fog_pass` would have
/// fogged it, so a wall's plan or a ghost out of sight does not show the
/// ground under it unfogged.
#[derive(Clone)]
pub struct FogAt {
    /// The squares kept, from (x0, y0), w x h of the map's n x n.
    pub(crate) x0: usize,
    pub(crate) y0: usize,
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) shown: Vec<u8>,
    /// Empty: all explored.
    pub(crate) lit: Vec<u8>,
    /// The world under the frame's pixel (0, 0), and world pixels to a
    /// frame pixel.
    pub(crate) origin: (f32, f32),
    pub(crate) z: f32,
}

impl FogAt {
    /// The squares over the view of a frame `fw` x `fh`; none with no fog.
    pub fn of(game: &Game, cam: &Camera, fw: usize, fh: usize) -> Option<FogAt> {
        let (n, shown, lit) = (game.sight.n, &game.sight.shown, &game.sight.lit);
        if shown.is_empty() || n == 0 {
            return None;
        }
        let (ox, oy) = cam.origin(fw, fh);
        let (z, cell) = (cam.zoom as f32, SIGHT_CELL as f32);
        let square = |p: f32| (p / cell - 0.5).clamp(0.0, (n - 1) as f32) as usize;
        let (x0, y0) = (square(ox as f32), square(oy as f32));
        let (x1, y1) = ((square(ox as f32 + fw as f32 * z) + 1).min(n - 1), (square(oy as f32 + fh as f32 * z) + 1).min(n - 1));
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let part = |v: &[u8]| if v.is_empty() { Vec::new() } else { (y0..=y1).flat_map(|y| v[y * n + x0..=y * n + x1].iter().copied()).collect() };
        Some(FogAt { x0, y0, w, h, shown: part(shown), lit: part(lit), origin: (ox as f32, oy as f32), z })
    }

    /// The same for a frame twice as fine over the same view (the
    /// magnified world, `Session::magnified`).
    pub fn finer(&self) -> FogAt {
        FogAt { z: self.z / 2.0, ..self.clone() }
    }

    /// Fogs the frame's pixel (x, y), `p`, as `fog_pass` does.
    pub fn fog(&self, x: i32, y: i32, p: &mut [u8; 4]) {
        let cell = SIGHT_CELL as f32;
        // (Between the middles of four squares: the two each way, and how
        // far on - kept to the squares kept.)
        let between = |p: f32, first: usize, len: usize| {
            let p = (p / cell - 0.5 - first as f32).clamp(0.0, (len - 1) as f32);
            (p as usize, (p as usize + 1).min(len - 1), p.fract())
        };
        let (a0, a1, tx) = between(self.origin.0 + (x as f32 + 0.5) * self.z, self.x0, self.w);
        let (b0, b1, ty) = between(self.origin.1 + (y as f32 + 0.5) * self.z, self.y0, self.h);
        let at = |v: &[u8]| {
            if v.is_empty() {
                return 255.0;
            }
            let row = |x: usize| v[b0 * self.w + x] as f32 * (1.0 - ty) + v[b1 * self.w + x] as f32 * ty;
            row(a0) + (row(a1) - row(a0)) * tx
        };
        let (seen, lit) = (at(&self.shown), at(&self.lit));
        if seen >= 254.5 && lit >= 254.5 {
            return;
        }
        let [r, g, b] = fogged([p[0], p[1], p[2]], seen as u8);
        let l = lit as u32;
        [p[0], p[1], p[2]] = [r, g, b].map(|v| (v as u32 * l / 255) as u8);
    }
}
