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
