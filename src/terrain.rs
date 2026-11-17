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
