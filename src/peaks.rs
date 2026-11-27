//! The mountains' own height map, for drawing only: the game never reads it.
//! A range is `G_MOUNTAIN` pixel for pixel whatever this says - nobody walks
//! or builds there. It is made from the finished ground (`build`), so the
//! map, its rivers and the saves are as they were (the owner, 2026-11-27:
//! "make the vast gray mountain ranges look more appealing, by using height
//! maps, but still keeping the area unusable").
//!
//! The land's own height (`World::relief`) is too coarse to draw a mountain
//! from - 16 px squares, a range some 80 steps high - and has no valleys:
//! here each range rises from its foot, water is run over it
//! (`terrain::drain`), and every slope rises from the nearest stream bed, so
//! ridges stand between valleys that run out to the foot.

use crate::rng::{fbm, hash01, smoothstep};
use crate::terrain::{drain, erode, Grid};
use crate::world::{World, G_MOUNTAIN, MOUNT_T};
use rayon::prelude::*;

/// Edge of the squares the mountains' height is kept for; and of the
/// squares, in those, of the copy drawn from far out (`Peaks::far`).
pub const PEAK_CELL: usize = 8;
const FAR: usize = 4;

/// A range rises from its foot to its full height over about three times
/// this far in.
const RISE: f32 = 240.0;
/// A stream is where this many squares' rain runs together; its bed is cut
/// deepest - `CUT` of the land's height there - where `FLOW_FULL` do.
const STREAM_LEAST: f32 = 8.0;
const FLOW_FULL: f32 = 3000.0;
const CUT: f32 = 0.72;
/// How fast a mountainside rises from a stream bed or from the foot, in
/// height per pixel (more in some places, less in others).
const SLOPE: f32 = 0.0042;
/// Gullies down the mountainsides: the largest this far apart, this deep.
const GULLY_WAVE: f32 = 56.0;
const GULLY_DEPTH: f32 = 0.03;
/// How many pixels a rise of the whole height counts as, for the light.
pub const STEEPNESS: f32 = 220.0;
/// The heights as kept are this many times the heights as made, so the
/// highest crests come near the top of the scale (a few of a hundred squares
/// over 0.8, where snow lies all year).
pub const STRETCH: f32 = 1.35;

/// What is kept of each square: its height above the foot, how much light
/// its face catches (from the north-west, mostly; `FLAT` on level ground), how steep
/// it is (half its rise per pixel, by `STEEPNESS`), and how much water runs
/// through it. All 0..=65535 (a byte's steps would show as stairs up close).
pub type Peak = [u16; 4];
pub const FLAT: f32 = 0.707;

#[derive(Default, Clone)]
pub struct Peaks {
    /// Squares along a side (0: none made - a blank world).
    pub n: usize,
    pub v: Vec<Peak>,
    /// The same from far out: `FAR` squares to a side in each, and the
    /// light of the broad shapes only, so a range seen whole is not noise.
    pub far: Vec<Peak>,
}

impl Peaks {
    /// The four figures at a pixel, each 0..1, smoothly between squares.
    #[inline]
    pub fn at(&self, x: usize, y: usize, far: bool) -> [f32; 4] {
        if self.n == 0 {
            return [0.4, FLAT, 0.0, 0.0];
        }
        let (v, n, cell) = if far { (&self.far, self.n / FAR, (PEAK_CELL * FAR) as f32) } else { (&self.v, self.n, PEAK_CELL as f32) };
        let (gx, gy) = (((x as f32 + 0.5) / cell - 0.5).max(0.0), ((y as f32 + 0.5) / cell - 0.5).max(0.0));
        let (x0, y0) = ((gx as usize).min(n - 1), (gy as usize).min(n - 1));
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (tx, ty) = ((gx - x0 as f32).min(1.0), (gy - y0 as f32).min(1.0));
        let (a, b, c, d) = (v[y0 * n + x0], v[y0 * n + x1], v[y1 * n + x0], v[y1 * n + x1]);
        std::array::from_fn(|k| {
            let top = a[k] as f32 + (b[k] as f32 - a[k] as f32) * tx;
            let bottom = c[k] as f32 + (d[k] as f32 - c[k] as f32) * tx;
            (top + (bottom - top) * ty) / 65535.0
        })
    }
}

/// The mountains of a finished map.
pub fn build(w: &World) -> Peaks {
    let (c, n, s) = (PEAK_CELL, w.size / PEAK_CELL, w.seed);
    // A square is mountain where most of its pixels are.
    let rock: Vec<bool> = (0..n * n).into_par_iter().map(|i| {
        let (cx, cy) = (i % n, i / n);
        (0..c).map(|dy| w.ground[(cy * c + dy) * w.size + cx * c..][..c].iter().filter(|&&g| g == G_MOUNTAIN).count()).sum::<usize>() * 2 >= c * c
    }).collect();
    if !rock.iter().any(|&r| r) {
        return Peaks::default();
    }
    // How far in from the foot each square lies, in pixels. (Beyond the
    // map's edge the range goes on: no foot there.)
    let mut inward: Vec<f32> = rock.iter().map(|&r| if r { 1e9 } else { 0.0 }).collect();
    sweep(&mut inward, n, |_| 1.0);
    // The land before the water: rising from the foot, in broad swells,
    // highest where the land's own height has its massifs.
    let base = Grid::build(n, c, |x, y| {
        let i = (y as usize / c) * n + x as usize / c;
        if !rock[i] {
            return 0.0;
        }
        let rise = 1.0 - (-inward[i] / RISE).exp();
        let wx = x + (fbm(x / 900.0, y / 900.0, 2, s ^ 0x71) - 0.5) * 500.0;
        let wy = y + (fbm(x / 900.0, y / 900.0, 2, s ^ 0x72) - 0.5) * 500.0;
        let swell = fbm(wx / 650.0, wy / 650.0, 4, s ^ 0x73);
        let massif = smoothstep(MOUNT_T + 0.1, 1.0, w.height(x, y));
        // (A little roughness, so the streams wander.)
        let rough = (fbm(x / 70.0, y / 70.0, 2, s ^ 0x74) - 0.5) * 0.05 + (hash01(x as u32, y as u32, s ^ 0x75) - 0.5) * 0.01;
        (rise * (0.25 + 0.45 * swell + 0.35 * massif) + rough).max(0.004)
    });
    // Rain on the rock runs down to the foot.
    let rain: Vec<f32> = rock.iter().map(|&r| r as u8 as f32).collect();
    let water = drain(&base.v, n, &rain, |i| !rock[i]);
    // Every slope rises from the foot or from the nearest stream's bed, cut
    // the deeper the more water runs in it: valleys with ridges between.
    let mut height: Vec<f32> = (0..n * n).map(|i| {
        if !rock[i] {
            0.0
        } else if water.flow[i] >= STREAM_LEAST {
            let t = ((water.flow[i] / STREAM_LEAST).ln() / (FLOW_FULL / STREAM_LEAST).ln()).min(1.0);
            water.level[i] * (1.0 - CUT * t)
        } else {
            1e9
        }
    }).collect();
    let slope: Vec<f32> = (0..n * n).into_par_iter().map(|i| {
        let (x, y) = ((i % n * c) as f32, (i / n * c) as f32);
        SLOPE * (0.6 + 0.9 * fbm(x / 420.0, y / 420.0, 2, s ^ 0x76))
    }).collect();
    sweep(&mut height, n, |i| slope[i]);
    sweep(&mut height, n, |i| slope[i]);
    // Gullies down the mountainsides.
    let worn = erode(&Grid { n, cell: c as f32, v: height }, s ^ 0x77, GULLY_WAVE, GULLY_DEPTH, 2, (0.03, 0.12), SLOPE * 0.6);
    let height: Vec<f32> = worn.v.iter().zip(&rock).map(|(&h, &r)| if r { h.clamp(0.0, 1.0) } else { 0.0 }).collect();
    let stream: Vec<f32> = (0..n * n).map(|i| if rock[i] && water.flow[i] >= STREAM_LEAST { ((water.flow[i] / STREAM_LEAST).ln() / (FLOW_FULL / STREAM_LEAST).ln()).min(1.0) } else { 0.0 }).collect();
    // From far out: each square the mean of FAR x FAR.
    let m = n / FAR;
    let mean = |v: &[f32]| -> Vec<f32> {
        (0..m * m).into_par_iter().map(|i| {
            let (cx, cy) = (i % m * FAR, i / m * FAR);
            (0..FAR).flat_map(|dy| (0..FAR).map(move |dx| (dx, dy))).map(|(dx, dy)| v[(cy + dy) * n + cx + dx]).sum::<f32>() / (FAR * FAR) as f32
        }).collect()
    };
    let far = lit(&mean(&height), &mean(&stream), m, (c * FAR) as f32);
    Peaks { n, v: lit(&height, &stream, n, c as f32), far }
}

/// The lowest of each square's own figure and its neighbours' plus what the
/// way from them costs (`per` pixel, at the square): two passes over the
/// grid, down and back up.
fn sweep(v: &mut [f32], n: usize, per: impl Fn(usize) -> f32) {
    let (near, far) = (PEAK_CELL as f32, PEAK_CELL as f32 * std::f32::consts::SQRT_2);
    let pass = |v: &mut [f32], order: &mut dyn Iterator<Item = usize>, dir: i32| {
        for i in order {
            let (x, y) = ((i % n) as i32, (i / n) as i32);
            let cost = per(i);
            for (dx, dy, d) in [(-dir, 0, near), (0, -dir, near), (-dir, -dir, far), (dir, -dir, far)] {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && py >= 0 && px < n as i32 && py < n as i32 {
                    let from = v[py as usize * n + px as usize] + cost * d;
                    if from < v[i] {
                        v[i] = from;
                    }
                }
            }
        }
    };
    pass(v, &mut (0..n * n), 1);
    pass(v, &mut (0..n * n).rev(), -1);
}

/// Each square's four figures from the heights: the light as it falls from
/// the north-west, half way up the sky, on the square's face.
fn lit(height: &[f32], stream: &[f32], n: usize, cell: f32) -> Vec<Peak> {
    let at = |x: usize, y: usize| height[y.min(n - 1) * n + x.min(n - 1)];
    (0..n * n).into_par_iter().map(|i| {
        let (x, y) = (i % n, i / n);
        let k = STEEPNESS / (2.0 * cell);
        let (gx, gy) = ((at(x + 1, y) - at(x.saturating_sub(1), y)) * k, (at(x, y + 1) - at(x, y.saturating_sub(1))) * k);
        // (Most of it from the north-west, a little from the north and the
        // west: ridges that run along the light show too.)
        let long = (gx * gx + gy * gy + 1.0).sqrt();
        let light = (0.6 * (gx + gy + std::f32::consts::SQRT_2) / (2.0 * long) + 0.2 * (gx + 1.0) / (std::f32::consts::SQRT_2 * long) + 0.2 * (gy + 1.0) / (std::f32::consts::SQRT_2 * long)).clamp(0.0, 1.0);
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 65535.0) as u16;
        [byte(height[i] * STRETCH), byte(light), byte(gx.hypot(gy) * 0.5), byte(stream[i])]
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mountains' height map stands only on the mountains, is the same
    /// for the same map, and leaves the ground as it was.
    #[test]
    fn the_peaks_stand_on_the_mountains_only() {
        let w = World::generate_laid(2048, 1, &crate::world::MAP_KINDS[0], crate::world::Layout::Valley);
        let (c, n) = (PEAK_CELL, w.peaks.n);
        assert_eq!(n, 2048 / c);
        let mountain = |i: usize| (0..c * c).filter(|k| w.ground[(i / n * c + k / c) * w.size + i % n * c + k % c] == G_MOUNTAIN).count();
        assert!((0..n * n).all(|i| (w.peaks.v[i][0] > 0) == (mountain(i) * 2 >= c * c)), "a height on every mountain square and on no other");
        assert!(w.peaks.v.iter().filter(|p| p[0] > 0).count() > n * n / 5, "the valley's ranges are there");
        let ground = w.ground.clone();
        let again = build(&w);
        assert!(again.v == w.peaks.v && again.far == w.peaks.far, "the same map, the same mountains");
        assert!(ground == w.ground);
    }
}
