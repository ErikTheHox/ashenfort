//! The land's height on a coarse grid, and what water does on it.

/// Values on a square grid of `cell`-pixel squares, read smoothly between
/// the squares' middles.
pub struct Grid {
    pub n: usize,
    pub cell: f32,
    pub v: Vec<f32>,
}

impl Grid {
    /// A grid of `n` x `n` squares, each filled by `f` at the square's middle (in pixels).
    pub fn build(n: usize, cell: usize, f: impl Fn(f32, f32) -> f32 + Sync) -> Grid {
        use rayon::prelude::*;
        let mut v = vec![0.0f32; n * n];
        v.par_chunks_mut(n).enumerate().for_each(|(cy, row)| {
            for (cx, h) in row.iter_mut().enumerate() {
                *h = f((cx as f32 + 0.5) * cell as f32, (cy as f32 + 0.5) * cell as f32);
            }
        });
        Grid { n, cell: cell as f32, v }
    }

    /// The value at a pixel, smoothly between the squares' middles.
    #[inline]
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let n = self.n;
        let (gx, gy) = ((x / self.cell - 0.5).max(0.0), (y / self.cell - 0.5).max(0.0));
        let (x0, y0) = ((gx as usize).min(n - 1), (gy as usize).min(n - 1));
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (tx, ty) = ((gx - x0 as f32).min(1.0), (gy - y0 as f32).min(1.0));
        let at = |cx: usize, cy: usize| self.v[cy * n + cx];
        let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
        let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
        top + (bottom - top) * ty
    }
}

/// Gullies and spurs worn down the slopes, without simulating any water:
/// for each of `octaves`, stripes running straight down the slope, blended
/// from randomly placed points nearby so they wander and branch; each
/// octave half the size of the one before and following the slope that
/// one left, so the small gullies run into the large ones. Only on steep,
/// high ground: flat land and valley floors stay as they are.
pub fn erode(h: &Grid, seed: u32, size: f32, amplitude: f32, octaves: u32, high: (f32, f32), steep: f32) -> Grid {
    use crate::rng::{hash01, smoothstep};
    use rayon::prelude::*;
    let n = h.n;
    let at = |x: usize, y: usize| h.v[y.min(n - 1) * n + x.min(n - 1)];
    let mut v = h.v.clone();
    v.par_chunks_mut(n).enumerate().for_each(|(cy, row)| {
        for (cx, out) in row.iter_mut().enumerate() {
            let base = at(cx, cy);
            if base <= 0.0 {
                continue;
            }
            let (px, py) = ((cx as f32 + 0.5) * h.cell, (cy as f32 + 0.5) * h.cell);
            // The slope, uphill, in height per pixel.
            let (l, r, u, d) = (at(cx.saturating_sub(1), cy), at(cx + 1, cy), at(cx, cy.saturating_sub(1)), at(cx, cy + 1));
            let (mut gx, mut gy) = ((r - l) / (2.0 * h.cell), (d - u) / (2.0 * h.cell));
            let (mut hgt, mut amp, mut wave) = (base, amplitude * smoothstep(high.0, high.1, base), size);
            for o in 0..octaves {
                let slope = gx.hypot(gy);
                if slope < 1e-7 || amp <= 0.0 {
                    break;
                }
                // Stripes run along the slope: their phase goes across it.
                let (ax, ay) = (-gy / slope, gx / slope);
                let (ix, iy) = ((px / wave).floor() as i32, (py / wave).floor() as i32);
                let (mut c, mut s, mut wsum) = (0.0f32, 0.0f32, 0.0f32);
                for jy in iy - 1..=iy + 2 {
                    for jx in ix - 1..=ix + 2 {
                        let k = seed.wrapping_add(o * 7919);
                        let qx = (jx as f32 + hash01(jx as u32, jy as u32, k)) * wave;
                        let qy = (jy as f32 + hash01(jx as u32, jy as u32, k ^ 0x5bd1)) * wave;
                        let r2 = ((px - qx).powi(2) + (py - qy).powi(2)) / (wave * wave);
                        let w = ((-2.0 * r2).exp() - (-4.5f32).exp()).max(0.0);
                        let phase = ((px - qx) * ax + (py - qy) * ay) / wave * std::f32::consts::TAU;
                        c += w * phase.cos();
                        s += w * phase.sin();
                        wsum += w;
                    }
                }
                if wsum <= 0.0 {
                    break;
                }
                // Blended stripes cancel out where they disagree; bring them
                // back to full strength unless they nearly vanish.
                let (c, s) = (c / wsum, s / wsum);
                let len = c.hypot(s).max(1e-6);
                let gain = (2.0 * len).min(1.0) / len;
                let (c, s) = (c * gain, s * gain);
                // Only on slopes: none on flat ground, full on steep.
                let t = (slope / steep).min(1.0);
                let strength = 1.0 - (1.0 - t) * (1.0 - t);
                hgt += amp * c * strength;
                let k = -amp * s * strength * std::f32::consts::TAU / wave;
                gx += k * ax;
                gy += k * ay;
                amp *= 0.5;
                wave *= 0.5;
            }
            // (Land stays land: the sea is where the coast says.)
            *out = hgt.max(0.002);
        }
    });
    Grid { n, cell: h.cell, v }
}

/// Where the water goes on a height grid: filled from the outlets inward
/// (Priority-Flood, Barnes et al.), so every square drains to an outlet.
pub struct Drainage {
    /// The level water stands at in each square: its height, or the brim
    /// of the hollow it lies in (a lake where that is above its height).
    pub level: Vec<f32>,
    /// The square each one drains into (NONE at an outlet).
    pub down: Vec<u32>,
    /// How much rain runs through each square: its own and all above it.
    pub flow: Vec<f32>,
}

pub const NONE: u32 = u32::MAX;

/// The 8 neighbours of a square on an n x n grid.
fn neighbours(n: usize, c: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((c % n) as i32, (c / n) as i32);
    [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].into_iter().filter_map(move |(dx, dy)| {
        let (nx, ny) = (x + dx, y + dy);
        (nx >= 0 && ny >= 0 && nx < n as i32 && ny < n as i32).then_some(ny as usize * n + nx as usize)
    })
}

/// Floods the grid from its outlets (squares where `outlet` says, and the
/// grid's edge), lowest first; each square drains into the one it was
/// reached from. `rain` falls on each square.
pub fn drain(h: &[f32], n: usize, rain: &[f32], outlet: impl Fn(usize) -> bool) -> Drainage {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    // f32 heights as keys that sort the same way; ties by square, so it is deterministic.
    let key = |v: f32| {
        let b = v.to_bits();
        if b >> 31 == 1 { !b } else { b | 0x8000_0000 }
    };
    const RISE: f32 = 1e-5;
    let mut level = h.to_vec();
    let mut lake = h.to_vec();
    let mut down = vec![NONE; n * n];
    let mut seen = vec![false; n * n];
    let mut queue = BinaryHeap::new();
    for c in 0..n * n {
        let (x, y) = (c % n, c / n);
        if outlet(c) || x == 0 || y == 0 || x == n - 1 || y == n - 1 {
            seen[c] = true;
            queue.push(Reverse((key(level[c]), c)));
        }
    }
    let mut order = Vec::with_capacity(n * n);
    while let Some(Reverse((_, c))) = queue.pop() {
        order.push(c);
        for k in neighbours(n, c) {
            if !seen[k] {
                seen[k] = true;
                // A hollow fills to its brim, sloping ever so slightly so water still runs out.
                level[k] = h[k].max(level[c] + RISE);
                lake[k] = h[k].max(lake[c]);
                down[k] = c as u32;
                queue.push(Reverse((key(level[k]), k)));
            }
        }
    }
    let mut flow = rain.to_vec();
    for &c in order.iter().rev() {
        if down[c] != NONE {
            flow[down[c] as usize] += flow[c];
        }
    }
    Drainage { level: lake, down, flow }
}

/// The rivers: every square with at least `least` flowing through it, as
/// chains of squares from source to mouth. A chain runs on down while it
/// is the larger stream at each meeting; a smaller one ends where it joins
/// (that square is its last, and is in the larger one's chain too).
pub fn rivers(d: &Drainage, n: usize, least: f32) -> Vec<Vec<usize>> {
    let river = |c: usize| d.flow[c] >= least;
    // At each square, the stream that carries on through it: the largest coming in.
    let mut main = vec![NONE; n * n];
    let mut fed = vec![false; n * n];
    for c in (0..n * n).filter(|&c| river(c)) {
        let to = d.down[c];
        if to == NONE {
            continue;
        }
        let to = to as usize;
        fed[to] = true;
        let m = main[to];
        if m == NONE || d.flow[c] > d.flow[m as usize] || (d.flow[c] == d.flow[m as usize] && (c as u32) < m) {
            main[to] = c as u32;
        }
    }
    let mut chains = Vec::new();
    for source in (0..n * n).filter(|&c| river(c) && !fed[c]) {
        let mut chain = vec![source];
        let mut c = source;
        while d.down[c] != NONE {
            let to = d.down[c] as usize;
            chain.push(to);
            if main[to] != c as u32 {
                break;
            }
            c = to;
        }
        chains.push(chain);
    }
    chains
}

/// A smooth course through points: a Catmull-Rom curve through every
/// `step`-th point (and every point `keep` marks, and the ends), `per`
/// points along each piece.
pub fn smooth(points: &[(f32, f32)], keep: impl Fn(usize) -> bool, step: usize, per: usize) -> Vec<(f32, f32, usize)> {
    let picked: Vec<usize> = (0..points.len()).filter(|&i| i == 0 || i == points.len() - 1 || i % step == 0 || keep(i)).collect();
    if picked.len() < 2 {
        return picked.iter().map(|&i| (points[i].0, points[i].1, i)).collect();
    }
    let p = |k: i32| points[picked[k.clamp(0, picked.len() as i32 - 1) as usize]];
    let mut out = Vec::new();
    for k in 0..picked.len() as i32 - 1 {
        let (p0, p1, p2, p3) = (p(k - 1), p(k), p(k + 1), p(k + 2));
        for s in 0..per {
            let t = s as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3);
            // (Which source point it is nearest, for widths along it.)
            let near = if t < 0.5 { picked[k as usize] } else { picked[k as usize + 1] };
            out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1), near));
        }
    }
    let last = *picked.last().unwrap();
    out.push((points[last].0, points[last].1, last));
    out
}
