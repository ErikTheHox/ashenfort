//! Walls as lines: the geometry, all pure functions.
//!
//! A wall runs along a curve through three points - its two ends and the
//! point it is bent by (a quadratic Bezier through that point halfway). The
//! curve is sampled by length; along it a band WALL_WIDTH across is laid
//! pixel by pixel, each pixel knowing how far along the wall it lies (s) and
//! how far across from the middle (d). From (s, d) comes its material:
//! stakes on the two faces, a plank walkway between. An end that meets rock
//! or water is carried on into it, so no gap is left; where a road crosses
//! the wall a gatehouse goes in. The band is cut into sections, each a
//! building of its own (`Game::place_wall`). Only `* + / sqrt` here: the
//! same on every machine.

use crate::config::*;
use crate::rng::hash2;
use crate::world::*;

pub type P = (f32, f32);

/// A quadratic Bezier: from `a` to `b`, pulled toward `c`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    pub a: P,
    pub c: P,
    pub b: P,
}

impl Curve {
    /// The curve from `a` to `b` that passes through `mid` halfway.
    pub fn through(a: P, mid: P, b: P) -> Curve {
        Curve { a, c: (2.0 * mid.0 - (a.0 + b.0) / 2.0, 2.0 * mid.1 - (a.1 + b.1) / 2.0), b }
    }

    pub fn at(&self, t: f32) -> P {
        let u = 1.0 - t;
        (u * u * self.a.0 + 2.0 * u * t * self.c.0 + t * t * self.b.0, u * u * self.a.1 + 2.0 * u * t * self.c.1 + t * t * self.b.1)
    }

    fn deriv(&self, t: f32) -> P {
        let u = 1.0 - t;
        (2.0 * u * (self.c.0 - self.a.0) + 2.0 * t * (self.b.0 - self.c.0), 2.0 * u * (self.c.1 - self.a.1) + 2.0 * t * (self.b.1 - self.c.1))
    }

    /// The tightest bend along it: the smallest radius of curvature.
    pub fn min_radius(&self) -> f32 {
        // The second derivative is the same all along.
        let dd = (2.0 * (self.b.0 - 2.0 * self.c.0 + self.a.0), 2.0 * (self.b.1 - 2.0 * self.c.1 + self.a.1));
        (0..=64)
            .map(|k| {
                let d = self.deriv(k as f32 / 64.0);
                let speed = (d.0 * d.0 + d.1 * d.1).sqrt();
                let cross = (d.0 * dd.1 - d.1 * dd.0).abs();
                if cross < 1e-6 { f32::MAX } else { speed * speed * speed / cross }
            })
            .fold(f32::MAX, f32::min)
    }
}

/// A point along a wall: where, which way it runs, and how far along it is.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub x: f32,
    pub y: f32,
    pub tx: f32,
    pub ty: f32,
    pub s: f32,
}

impl Sample {
    /// The unit normal: to the left of the way it runs.
    pub fn normal(&self) -> P {
        (-self.ty, self.tx)
    }
}

/// Samples every `step` px of length along the curve. The last one is the
/// end itself.
pub fn samples(curve: &Curve, step: f32) -> Vec<Sample> {
    // A fine table of length by t, then even steps of length looked up in it.
    const FINE: usize = 512;
    let mut table = Vec::with_capacity(FINE + 1);
    let mut len = 0.0;
    let mut prev = curve.at(0.0);
    table.push((0.0f32, 0.0f32));
    for k in 1..=FINE {
        let t = k as f32 / FINE as f32;
        let p = curve.at(t);
        len += ((p.0 - prev.0).powi(2) + (p.1 - prev.1).powi(2)).sqrt();
        table.push((t, len));
        prev = p;
    }
    let n = (len / step).floor() as usize;
    let mut out = Vec::with_capacity(n + 2);
    let mut j = 0;
    for k in 0..=n + 1 {
        let s = (k as f32 * step).min(len);
        while j + 1 < table.len() && table[j + 1].1 < s {
            j += 1;
        }
        let (t0, s0) = table[j];
        let (t1, s1) = table[(j + 1).min(FINE)];
        let t = if s1 > s0 { t0 + (t1 - t0) * (s - s0) / (s1 - s0) } else { t0 };
        let (x, y) = curve.at(t);
        let d = curve.deriv(t);
        let m = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
        out.push(Sample { x, y, tx: d.0 / m, ty: d.1 / m, s });
        if s >= len {
            break;
        }
    }
    out
}

/// Carries a run of samples on straight past its first (`front`) or last
/// end by `extra` px, along the way it runs there: a wall's tail into rock.
pub fn extend(samples: &mut Vec<Sample>, front: bool, extra: f32, step: f32) {
    let Some(&end) = (if front { samples.first() } else { samples.last() }) else { return };
    let sign = if front { -1.0 } else { 1.0 };
    let n = (extra / step).ceil() as usize;
    let more: Vec<Sample> = (1..=n)
        .map(|k| {
            let d = (k as f32 * step).min(extra) * sign;
            Sample { x: end.x + end.tx * d, y: end.y + end.ty * d, s: end.s + d, ..end }
        })
        .collect();
    if front {
        let mut v: Vec<Sample> = more.into_iter().rev().collect();
        v.append(samples);
        *samples = v;
    } else {
        samples.extend(more);
    }
}

/// A pixel of a wall's band: where, how far along (s) and how far across
/// from the middle (d, + to the left of the way it runs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Px {
    pub x: u16,
    pub y: u16,
    pub s: f32,
    pub d: f32,
}

/// Every pixel within `width / 2` across of the samples, each once, with
/// the (s, d) of the nearest sample to it across; in no particular order.
pub fn raster(samples: &[Sample], width: f32) -> Vec<Px> {
    if samples.is_empty() {
        return Vec::new();
    }
    let half = width / 2.0;
    let pad = half + 2.0;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in samples {
        (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
    }
    let (gx, gy) = ((x0 - pad).floor().max(0.0) as i32, (y0 - pad).floor().max(0.0) as i32);
    let (w, h) = (((x1 + pad).ceil() as i32 - gx + 1) as usize, ((y1 + pad).ceil() as i32 - gy + 1) as usize);
    let mut grid: Vec<Option<(f32, f32)>> = vec![None; w * h];
    let steps = (width * 2.0).round() as i32;
    for p in samples {
        let (nx, ny) = p.normal();
        for k in 0..=steps {
            let d = -half + k as f32 * 0.5;
            let (x, y) = ((p.x + nx * d).floor() as i32 - gx, (p.y + ny * d).floor() as i32 - gy);
            if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
                continue;
            }
            let cell = &mut grid[y as usize * w + x as usize];
            if cell.is_none_or(|(_, od)| d.abs() < od.abs()) {
                *cell = Some((p.s, d));
            }
        }
    }
    grid.iter()
        .enumerate()
        .filter_map(|(i, c)| c.map(|(s, d)| Px { x: (i % w) as u16 + gx as u16, y: (i / w) as u16 + gy as u16, s, d }))
        .collect()
}

/// What a band pixel is made of: stakes in the outer WALL_FACE of each
/// side, every other one catching the light; between them the walkway, a
/// plank across every third pixel along.
pub fn material(s: f32, d: f32, width: f32) -> u8 {
    if d.abs() > width / 2.0 - WALL_FACE {
        if (s.floor() as i32).rem_euclid(2) == 0 { M_STAKE } else { M_STAKE_LIT }
    } else if (s.floor() as i32).rem_euclid(3) == 0 {
        M_STAKE
    } else {
        M_WALK
    }
}

/// The tips of the stakes on the outside face, sticking out a pixel here
/// and there so the line reads as built by hand: the extra pixels, as
/// (s, d) with |d| past the band.
pub fn stake_tips(samples: &[Sample], width: f32, outside: f32, seed: u32) -> Vec<(f32, f32)> {
    samples
        .iter()
        .filter(|p| p.s.fract() < 0.25 && p.s >= 0.0 && hash2(p.s as u32, seed, 0x57) % 3 == 0)
        .map(|p| (p.s, outside * (width / 2.0 + 0.5)))
        .collect()
}

/// How far to carry a wall's end on, from `end` along `t` (its outward way),
/// so it seals against rock or water: walking out a pixel at a time up to
/// WALL_GROUND_SNAP, until two rows straight across the band are wholly
/// impassable (or wall already, by `walled`); then WALL_OVERLAP further.
/// None if there is nothing to seal against within reach.
pub fn seal(world: &World, end: P, t: P, width: f32, walled: &dyn Fn(i32, i32) -> bool) -> Option<f32> {
    let (nx, ny) = (-t.1, t.0);
    let half = width / 2.0;
    let mut shut = 0;
    for k in 0..=WALL_GROUND_SNAP {
        let (cx, cy) = (end.0 + t.0 * k as f32, end.1 + t.1 * k as f32);
        let row_shut = (0..=(width as i32)).all(|j| {
            let d = -half + j as f32;
            let (x, y) = ((cx + nx * d).floor() as i32, (cy + ny * d).floor() as i32);
            !world.inside(x, y) || !passable(world.ground[world.idx(x as usize, y as usize)]) || walled(x, y)
        });
        shut = if row_shut { shut + 1 } else { 0 };
        if shut >= 2 {
            return Some(k as f32 + WALL_OVERLAP);
        }
    }
    None
}

/// Where along a wall a road crosses it: road (`road(x, y)`) lying just off
/// both faces. Each run of such places is one crossing, at its middle;
/// crossings closer than GATEHOUSE_MERGE are one; none within half a
/// gatehouse and 4 px of either end (`len` long).
pub fn crossings(samples: &[Sample], width: f32, len: f32, road: &dyn Fn(i32, i32) -> bool) -> Vec<f32> {
    let half = width / 2.0;
    let side = |p: &Sample, sign: f32| {
        let (nx, ny) = p.normal();
        (2..=8).any(|k| {
            let d = sign * (half + k as f32);
            road((p.x + nx * d).floor() as i32, (p.y + ny * d).floor() as i32)
        })
    };
    let mut runs: Vec<(f32, f32)> = Vec::new();
    let mut open: Option<f32> = None;
    for p in samples.iter().filter(|p| p.s >= 0.0 && p.s <= len) {
        let crosses = side(p, 1.0) && side(p, -1.0);
        match (crosses, open) {
            (true, None) => open = Some(p.s),
            (false, Some(from)) => {
                runs.push((from, p.s));
                open = None;
            }
            _ => {}
        }
    }
    if let Some(from) = open {
        runs.push((from, len));
    }
    let keep = GATEHOUSE_LEN / 2.0 + 4.0;
    let mut out: Vec<f32> = Vec::new();
    for (from, to) in runs {
        let mid = ((from + to) / 2.0).clamp(keep, (len - keep).max(keep));
        if len < 2.0 * keep {
            continue;
        }
        match out.last_mut() {
            Some(last) if mid - *last < GATEHOUSE_MERGE => *last = (*last + mid) / 2.0,
            _ => out.push(mid),
        }
    }
    out
}

/// How many sections a wall `len` long is cut into, and which one a pixel
/// at `s` belongs to (a tail past either end to the end's section).
pub fn sections(len: f32) -> usize {
    ((len / WALL_SECTION).round() as usize).max(1)
}

pub fn section_of(s: f32, len: f32, n: usize) -> usize {
    ((s / len.max(1.0) * n as f32).floor().max(0.0) as usize).min(n - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight(len: f32) -> Curve {
        Curve::through((100.0, 100.0), (100.0 + len / 2.0, 100.0), (100.0 + len, 100.0))
    }

    #[test]
    fn the_curve_passes_its_points() {
        let c = Curve::through((10.0, 10.0), (60.0, 40.0), (110.0, 10.0));
        let (m, a, b) = (c.at(0.5), c.at(0.0), c.at(1.0));
        assert!((m.0 - 60.0).abs() < 1e-3 && (m.1 - 40.0).abs() < 1e-3, "through the bend point: {m:?}");
        assert_eq!((a, b), ((10.0, 10.0), (110.0, 10.0)));
        assert!(straight(100.0).min_radius() > 1e6, "a straight wall has no bend");
    }

    #[test]
    fn samples_run_by_length() {
        let s = samples(&straight(100.0), 0.5);
        assert!((s.last().unwrap().s - 100.0).abs() < 0.01);
        assert!(s.windows(2).all(|w| (w[1].s - w[0].s - 0.5).abs() < 0.01 || w[1].s == 100.0));
    }

    /// The band is whole: across it at every step along there are at least
    /// WALL_WIDTH - 1 pixels, at every angle and round a bend.
    #[test]
    fn the_band_is_whole() {
        for k in 0..=26 {
            let a = k as f32 * 7.0f32.to_radians();
            let (ux, uy) = (a.cos(), a.sin());
            for bend in [0.0f32, 30.0, 60.0] {
                let (a0, b0) = ((300.0, 300.0), (300.0 + ux * 160.0, 300.0 + uy * 160.0));
                let mid = (300.0 + ux * 80.0 - uy * bend, 300.0 + uy * 80.0 + ux * bend);
                let c = Curve::through(a0, mid, b0);
                if c.min_radius() < WALL_MIN_RADIUS {
                    continue;
                }
                let sm = samples(&c, 0.5);
                let band = raster(&sm, WALL_WIDTH);
                let set: std::collections::HashSet<(u16, u16)> = band.iter().map(|p| (p.x, p.y)).collect();
                for p in sm.iter().filter(|p| p.s.fract() == 0.0) {
                    let (nx, ny) = p.normal();
                    let across = (0..=32).filter(|&j| {
                        let d = -WALL_WIDTH / 2.0 + j as f32 * 0.5;
                        set.contains(&((p.x + nx * d).floor() as u16, (p.y + ny * d).floor() as u16))
                    });
                    assert!(across.count() >= 30, "a hole across the band at {a} rad, bend {bend}, s {}", p.s);
                }
            }
        }
    }

    #[test]
    fn sections_partition_the_wall() {
        for len in [24.0f32, 50.0, 100.0, 333.0, 640.0] {
            let n = sections(len);
            let each = len / n as f32;
            assert!(each >= WALL_SECTION * 0.66 && each <= WALL_SECTION * 1.5 || n == 1, "{len}: {n} sections of {each}");
            assert_eq!(section_of(-5.0, len, n), 0);
            assert_eq!(section_of(len + 5.0, len, n), n - 1);
        }
    }

    #[test]
    fn an_end_seals_against_rock_and_water() {
        for (ground, tilt) in [(G_MOUNTAIN, 0.0f32), (G_MOUNTAIN, 0.4), (G_WATER, 0.0)] {
            let mut w = World::blank(256);
            // A ragged face at x ~ 150, leaning by `tilt`.
            for y in 0..256usize {
                let face = 150.0 + (y as f32 - 128.0) * tilt + (hash2(y as u32, 0, 9) % 4) as f32;
                for x in face as usize..256 {
                    w.ground[y * 256 + x] = ground;
                }
            }
            let tail = seal(&w, (138.0, 128.0), (1.0, 0.0), WALL_WIDTH, &|_, _| false);
            assert!(tail.is_some(), "sealed against {ground} at tilt {tilt}");
        }
        let w = World::blank(256);
        assert_eq!(seal(&w, (100.0, 128.0), (1.0, 0.0), WALL_WIDTH, &|_, _| false), None, "nothing to seal against");
    }

    #[test]
    fn roads_across_get_a_gatehouse() {
        let c = straight(200.0);
        let sm = samples(&c, 0.5);
        // A road across at x 200 (s 100), 6 px wide.
        let across = |x: i32, _y: i32| (197..203).contains(&x);
        let g = crossings(&sm, WALL_WIDTH, 200.0, &across);
        assert_eq!(g.len(), 1);
        assert!((g[0] - 100.0).abs() < 3.0, "centred on the road: {}", g[0]);
        // A road along under the wall: none.
        let along = |_x: i32, y: i32| (98..102).contains(&y);
        assert!(crossings(&sm, WALL_WIDTH, 200.0, &along).is_empty());
        // Two roads 100 px apart: two; 20 px apart: one.
        let two = |x: i32, _y: i32| (147..151).contains(&x) || (247..251).contains(&x);
        assert_eq!(crossings(&sm, WALL_WIDTH, 200.0, &two).len(), 2);
        let near = |x: i32, _y: i32| (187..191).contains(&x) || (207..211).contains(&x);
        assert_eq!(crossings(&sm, WALL_WIDTH, 200.0, &near).len(), 1);
    }
}
