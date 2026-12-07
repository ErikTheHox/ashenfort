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

use super::building::{Kind, Pose};
use super::Game;
use crate::config::*;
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
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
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
    extend_toward(samples, front, (end.tx * sign, end.ty * sign), extra, step);
}

/// Carries a run of samples on past an end by `extra` px the way `t` (a unit
/// vector pointing out of the end): a tail turned toward rock it was not
/// heading for.
pub fn extend_toward(samples: &mut Vec<Sample>, front: bool, t: P, extra: f32, step: f32) {
    let Some(&end) = (if front { samples.first() } else { samples.last() }) else { return };
    let sign = if front { -1.0 } else { 1.0 };
    let n = (extra / step).ceil() as usize;
    // (The samples run the way the line does: out of its front end is backwards.)
    let (tx, ty) = (t.0 * sign, t.1 * sign);
    let more: Vec<Sample> = (1..=n)
        .map(|k| {
            let d = (k as f32 * step).min(extra);
            Sample { x: end.x + t.0 * d, y: end.y + t.1 * d, tx, ty, s: end.s + d * sign }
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

/// A corner of a wall's path where its turret stands: where, how far
/// along the wall its middle is, and how much of the wall's length either
/// side of that is the turn on the spot (`path`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Corner {
    pub x: f32,
    pub y: f32,
    pub s: f32,
    pub swing: f32,
}

impl Corner {
    /// How far along the wall from its middle the turret reaches.
    pub fn reach(&self) -> f32 {
        self.swing + TURRET_R
    }
}

/// Is the turn at `p`, come to from `a` and left for `b`, a corner (a
/// turret's) and not a rounded bend: sharper than WALL_TURRET_COS, or its
/// legs so short the rounding would be tighter than WALL_MIN_RADIUS. With it
/// the cosine of the turn and how far from the point the rounding reaches.
fn turn(a: P, p: P, b: P) -> (bool, f32, f32) {
    let (la, lb) = ((p.0 - a.0).hypot(p.1 - a.1), (b.0 - p.0).hypot(b.1 - p.1));
    let cos = ((p.0 - a.0) * (b.0 - p.0) + (p.1 - a.1) * (b.1 - p.1)) / (la * lb).max(1e-6);
    let reach = WALL_ROUND.min(la / 2.0).min(lb / 2.0);
    // The rounding's tightest radius, at its middle: reach x cos^2(turn / 2)
    // / sin(turn / 2).
    let sin_half = ((1.0 - cos).max(0.0) / 2.0).sqrt();
    let radius = if sin_half < 1e-4 { f32::MAX } else { reach * (1.0 + cos) / 2.0 / sin_half };
    (cos < WALL_TURRET_COS || radius < WALL_MIN_RADIUS, cos, reach)
}

/// The centre line of a wall drawn through `pts`, as one run of samples
/// every `step` px (the owner, 2026-12-07: one continuous wall for all its
/// stops): straight between the points, each point between the ends rounded
/// by a quadratic bend with the point as its control, from up to WALL_ROUND
/// before it to as far after - or, at a corner (`turn`), run straight to
/// the point and turned on the spot. There the samples stay at the point
/// while the way it runs swings round, a half width of length to each unit
/// it turns: so the band is whole round the outside of the corner, and
/// someone walking the top goes round it step by step, never across it at
/// one. With the samples, each corner. (Points under 2 px from the one
/// before are passed over.)
pub fn path(pts: &[P], step: f32) -> (Vec<Sample>, Vec<Corner>) {
    let mut p: Vec<P> = Vec::with_capacity(pts.len());
    for &q in pts {
        if p.last().is_none_or(|l| (l.0 - q.0).hypot(l.1 - q.1) >= 2.0) {
            p.push(q);
        }
    }
    let (mut out, mut corners): (Vec<Sample>, Vec<Corner>) = (Vec::new(), Vec::new());
    if p.len() < 2 {
        return (out, corners);
    }
    // (A stretch of curve joined on: its samples carried on from the last.)
    fn join(out: &mut Vec<Sample>, c: &Curve, step: f32) {
        let s0 = out.last().map_or(0.0, |l| l.s);
        let more = samples(c, step);
        out.extend(more.into_iter().skip(if s0 > 0.0 { 1 } else { 0 }).map(|q| Sample { s: q.s + s0, ..q }));
    }
    let straight = |a: P, b: P| Curve { a, c: ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), b };
    let unit = |v: P| {
        let m = v.0.hypot(v.1).max(1e-6);
        (v.0 / m, v.1 / m)
    };
    let mut from = p[0];
    for i in 1..p.len() - 1 {
        let (a, q, b) = (p[i - 1], p[i], p[i + 1]);
        let (corner, _, reach) = turn(a, q, b);
        let (u, v) = (unit((q.0 - a.0, q.1 - a.1)), unit((b.0 - q.0, b.1 - q.1)));
        if !corner {
            let (qa, qb) = ((q.0 - u.0 * reach, q.1 - u.1 * reach), (q.0 + v.0 * reach, q.1 + v.1 * reach));
            if (qa.0 - from.0).hypot(qa.1 - from.1) > 0.01 {
                join(&mut out, &straight(from, qa), step);
            }
            join(&mut out, &Curve { a: qa, c: q, b: qb }, step);
            from = qb;
            continue;
        }
        join(&mut out, &straight(from, q), step);
        // Turned on the spot, by way of the way halfway round (two swings of
        // a quarter turn or less each, so none passes through nothing).
        let mid = if (u.0 + v.0).hypot(u.1 + v.1) > 0.2 {
            unit((u.0 + v.0, u.1 + v.1))
        } else if u.0 * v.1 - u.1 * v.0 >= 0.0 {
            (-u.1, u.0)
        } else {
            (u.1, -u.0)
        };
        let s0 = out.last().map_or(0.0, |l| l.s);
        let mut s = s0;
        for (t0, t1) in [(u, mid), (mid, v)] {
            let arc = WALL_WIDTH / 2.0 * (t1.0 - t0.0).hypot(t1.1 - t0.1);
            let n = (arc / step).ceil().max(1.0) as usize;
            for k in 1..=n {
                let f = k as f32 / n as f32;
                let t = unit((t0.0 + (t1.0 - t0.0) * f, t0.1 + (t1.1 - t0.1) * f));
                out.push(Sample { x: q.0, y: q.1, tx: t.0, ty: t.1, s: s + arc * f });
            }
            s += arc;
        }
        corners.push(Corner { x: q.0, y: q.1, s: (s0 + s) / 2.0, swing: (s - s0) / 2.0 });
        from = q;
    }
    join(&mut out, &straight(from, p[p.len() - 1]), step);
    (out, corners)
}

/// What a pixel of a corner's turret is made of, `(dx, dy)` from its middle
/// (None beyond it): a ring of battlements all round - merlon and slit by
/// turns, counted round the ring by the pixel's place on the square about
/// the middle (no angle is worked out) - a joint within it, and flagstones
/// with a cross of joints.
fn turret_material(dx: f32, dy: f32) -> Option<u8> {
    let r = dx.hypot(dy);
    if r > TURRET_R {
        return None;
    }
    Some(if r > TURRET_R - 2.5 {
        // (Round the square: 0 to 8 for a full turn.)
        let (ax, ay) = (dx.abs(), dy.abs());
        let along = if ax >= ay { dy / ax.max(1e-6) } else { 2.0 - dx / ay.max(1e-6) } + if (ax >= ay && dx < 0.0) || (ax < ay && dy < 0.0) { 4.0 } else { 0.0 };
        if ((along + 8.0) * 3.0) as i32 % 2 == 0 { M_MASONRY + 1 } else { M_MASONRY }
    } else if r > TURRET_R - 3.5 || dx.abs() < 0.6 || dy.abs() < 0.6 {
        M_FLAGS + 1
    } else {
        M_FLAGS
    })
}

/// The point `s` along a run of samples (by length, tails included),
/// between the two samples either side of it.
pub fn at_s(samples: &[Sample], s: f32) -> Sample {
    let k = samples.partition_point(|p| p.s < s);
    if k == 0 {
        return samples[0];
    }
    let Some(&b) = samples.get(k) else { return *samples.last().unwrap() };
    let a = samples[k - 1];
    let f = if b.s > a.s { (s - a.s) / (b.s - a.s) } else { 0.0 };
    let (tx, ty) = (a.tx + (b.tx - a.tx) * f, a.ty + (b.ty - a.ty) * f);
    let m = (tx * tx + ty * ty).sqrt().max(1e-6);
    Sample { x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f, tx: tx / m, ty: ty / m, s }
}

/// Wall stairs' pixels (`Kind::Rampart`), what each is made of and how far
/// up the flight it is (0 at its foot, 255 at its head): FLIGHT_LEN along
/// the wall round `st`, from the band's edge FLIGHT_DEPTH out on the side
/// `inside` (±1), rising along the wall the way `rise` (±1: toward its end,
/// or its start) - stone steps two pixels deep, each riser in shade, a kerb
/// along the open side, and at the head a landing level with the walkway.
pub fn flight_pixels(samples: &[Sample], st: f32, inside: f32, width: f32, rise: f32) -> Vec<(u16, u16, u8, u8)> {
    let half = width / 2.0;
    let mut out: Vec<(u16, u16, u8, u8)> = Vec::new();
    for i in 0..(FLIGHT_LEN * 2.0) as i32 {
        // (How far up the flight, from its foot.)
        let up = 0.25 + i as f32 * 0.5;
        let p = at_s(samples, st + rise * (up - FLIGHT_LEN / 2.0));
        let (nx, ny) = p.normal();
        for j in 0..(FLIGHT_DEPTH * 2.0) as i32 {
            let d = half + 0.25 + j as f32 * 0.5;
            let (x, y) = ((p.x + nx * inside * d).floor(), (p.y + ny * inside * d).floor());
            if x < 0.0 || y < 0.0 || out.iter().any(|&(ox, oy, ..)| (ox as f32, oy as f32) == (x, y)) {
                continue;
            }
            let (kerb, landing) = (d - half >= FLIGHT_DEPTH - 1.0, up >= FLIGHT_LEN - 3.0);
            let m = if kerb || !landing && up as i32 % 3 == 2 { M_STEP + 1 } else { M_STEP };
            out.push((x as u16, y as u16, m, (up / FLIGHT_LEN * 255.0) as u8));
        }
    }
    out
}

/// A stair's pixels and what each is made of: wall stairs lying along the
/// wall (`flight_pixels`, `rise` ±1) - or, `rise` 0, the timber stairs of
/// a save from before 2026-12-07: STAIR_WIDTH along the wall at
/// `st`, from the band's edge STAIR_DEPTH out on the side `inside` (±1) -
/// treads of plank, stringers of stake either side.
pub fn stair_pixels(samples: &[Sample], st: f32, inside: f32, width: f32, rise: f32) -> Vec<(u16, u16, u8)> {
    if rise != 0.0 {
        return flight_pixels(samples, st, inside, width, rise).into_iter().map(|(x, y, m, _)| (x, y, m)).collect();
    }
    let half = width / 2.0;
    let mut out: Vec<(u16, u16, u8)> = Vec::new();
    let steps = (STAIR_WIDTH * 2.0) as i32;
    for i in 0..steps {
        let s = st - STAIR_WIDTH / 2.0 + 0.25 + i as f32 * 0.5;
        let p = at_s(samples, s);
        let (nx, ny) = p.normal();
        for j in 0..(STAIR_DEPTH * 2.0) as i32 {
            let d = half + 0.25 + j as f32 * 0.5;
            let (x, y) = ((p.x + nx * inside * d).floor(), (p.y + ny * inside * d).floor());
            if x < 0.0 || y < 0.0 || out.iter().any(|&(ox, oy, _)| (ox as f32, oy as f32) == (x, y)) {
                continue;
            }
            let side = i == 0 || i == steps - 1;
            let m = if side { M_STAKE } else if (d - half).floor() as i32 % 2 == 0 { M_WALK } else { M_STAKE_LIT };
            out.push((x as u16, y as u16, m));
        }
    }
    out
}

/// Where the stairs `st` along `l` stand, on its inside, as a rampart's pose.
fn stair_pose(l: &Line, st: f32) -> Pose {
    let inside = -l.outside;
    let mid = l.point(st, l.lane(st));
    let (nx, ny) = at_s(&l.samples, st).normal();
    Pose { mirror: false, span: 0, kind: Kind::Rampart, x: mid.0, y: mid.1, dx: nx * inside, dy: ny * inside }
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
    // The ground it lies over in squares of TILE px, only those it touches
    // kept: a wall right round a town is long, not wide (one grid over all
    // of its box was tens of megabytes, every frame it was drawn out).
    const TILE: usize = 32;
    let (tw, th) = (w.div_ceil(TILE), h.div_ceil(TILE));
    let mut tiles: Vec<Option<Box<[(f32, f32)]>>> = (0..tw * th).map(|_| None).collect();
    let steps = (width * 2.0).round() as i32;
    for p in samples {
        let (nx, ny) = p.normal();
        for k in 0..=steps {
            let d = -half + k as f32 * 0.5;
            let (x, y) = ((p.x + nx * d).floor() as i32 - gx, (p.y + ny * d).floor() as i32 - gy);
            if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
                continue;
            }
            let (x, y) = (x as usize, y as usize);
            // (Not yet laid: infinitely far across.)
            let tile = tiles[y / TILE * tw + x / TILE].get_or_insert_with(|| vec![(0.0, f32::INFINITY); TILE * TILE].into_boxed_slice());
            let cell = &mut tile[y % TILE * TILE + x % TILE];
            if d.abs() < cell.1.abs() {
                *cell = (p.s, d);
            }
        }
    }
    let mut out = Vec::new();
    for (t, tile) in tiles.iter().enumerate() {
        let Some(tile) = tile else { continue };
        let (ox, oy) = (t % tw * TILE + gx as usize, t / tw * TILE + gy as usize);
        out.extend(tile.iter().enumerate().filter(|(_, c)| c.1.is_finite()).map(|(i, &(s, d))| Px { x: (ox + i % TILE) as u16, y: (oy + i / TILE) as u16, s, d }));
    }
    out
}

/// The battlements along a stone wall's outer face: every BATTLEMENT pixels
/// along, a merlon MERLON pixels long, then a killing slit to the next.
pub const BATTLEMENT: i32 = 6;
pub const MERLON: i32 = 3;

/// What a band pixel of a stone wall is made of, `o` across from the middle
/// toward the dead: battlements along the outer face - a merlon, lit, then a
/// killing slit (`BATTLEMENT`, `MERLON`) - flagstones on the walkway, a joint
/// every four along and down the middle, and masonry on the inner face.
fn stone_material(s: f32, o: f32, half: f32) -> u8 {
    let along = s.floor() as i32;
    if o > half - 3.0 {
        if along.rem_euclid(BATTLEMENT) < MERLON { M_MASONRY + 1 } else { M_MASONRY }
    } else if o < -(half - 2.0) {
        M_MASONRY
    } else if along.rem_euclid(4) == 0 || (o - (-1.5)).abs() < 0.5 {
        M_FLAGS + 1
    } else {
        M_FLAGS
    }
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

/// Which way from `end` the nearest impassable pixel (or wall) lies, within
/// WALL_GROUND_SNAP; None if there is none.
pub fn nearest_wall_of_rock(world: &World, end: P, walled: &dyn Fn(i32, i32) -> bool) -> Option<P> {
    let r = WALL_GROUND_SNAP;
    let (cx, cy) = (end.0.floor() as i32, end.1.floor() as i32);
    let mut best: Option<(i32, i32, i32)> = None;
    for dy in -r..=r {
        for dx in -r..=r {
            let d2 = dx * dx + dy * dy;
            if d2 == 0 || d2 > r * r || best.is_some_and(|(b, ..)| d2 >= b) {
                continue;
            }
            let (x, y) = (cx + dx, cy + dy);
            if world.inside(x, y) && (!passable(world.ground[world.idx(x as usize, y as usize)]) || walled(x, y)) {
                best = Some((d2, dx, dy));
            }
        }
    }
    best.map(|(d2, dx, dy)| {
        let d = (d2 as f32).sqrt();
        (dx as f32 / d, dy as f32 / d)
    })
}

/// Where along a wall a road crosses it: road (`road(x, y)`) lying just off
/// both faces. Each run of such places is one crossing, at its middle;
/// crossings closer than GATEHOUSE_MERGE are one; none within half a
/// gatehouse and 4 px of either end (`len` long).
pub fn crossings(samples: &[Sample], width: f32, len: f32, road: &dyn Fn(i32, i32) -> bool) -> Vec<f32> {
    let half = width / 2.0;
    // (A little way along as well as out, so a narrow road crossing at a
    // slant is found too.)
    let side = |p: &Sample, sign: f32| {
        let (nx, ny) = p.normal();
        (2..=10).any(|k| {
            let d = sign * (half + k as f32);
            (-3..=3).any(|j| {
                let a = j as f32 * 2.0;
                road((p.x + nx * d + p.tx * a).floor() as i32, (p.y + ny * d + p.ty * a).floor() as i32)
            })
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

/// A wall's or moat's section: its own pixels along the line - (x, y,
/// material, how far along the section it lies, 0 to 255) - sorted by (y, x).
/// Every pixel of a line belongs to one section or gatehouse, so a section
/// burnt or pulled down leaves its neighbours whole.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Piece {
    pub line: u16,
    pub px: Vec<(u16, u16, u8, u8)>,
}

impl Piece {
    /// Writes the section into the world, `progress` (0 to 1) of it standing:
    /// the rest is a trench along its line. A wall goes up along its line,
    /// from one end of the section to the other.
    pub fn stamp(&self, world: &mut World, progress: f32) {
        let up = (progress * 256.0) as u32;
        for &(x, y, m, along) in &self.px {
            let i = world.idx(x as usize, y as usize);
            // (Loose stones lie till they are mined, as on any site.)
            if world.cover[i] == C_STONES && progress < 1.0 {
                continue;
            }
            // (Stakes not yet up: the earth they go in, walked over.)
            world.cover[i] = if (along as u32) < up { m } else if is_trap(m) { M_CHURNED } else { M_TRENCH };
            world.wear[i] = 0;
        }
        if let Some(&(x, y, ..)) = self.px.first() {
            world.touch(x as usize, y as usize);
        }
        if let Some(&(x, y, ..)) = self.px.last() {
            world.touch(x as usize, y as usize);
        }
    }

    /// Takes the section out of the world: its pixels open ground again.
    pub fn unstamp(&self, world: &mut World) {
        for &(x, y, ..) in &self.px {
            let i = world.idx(x as usize, y as usize);
            if world.cover[i] >= C_BUILDING || world.cover[i] == M_SITE {
                world.cover[i] = C_NONE;
            }
        }
        for &(x, y, ..) in self.px.iter().step_by(64) {
            world.touch(x as usize, y as usize);
        }
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && self.px.binary_search_by(|&(px, py, ..)| (py, px).cmp(&(y as u16, x as u16))).is_ok()
    }
}

/// How a line's end is held.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum End {
    /// Open: the dead may walk round it.
    Free,
    /// Carried into rock or water, which seals it.
    Ground,
    /// Joined to another line of the same kind.
    Line(u16),
}

/// A wall or a moat as a whole: its centre line (samples every half pixel,
/// tails into rock or water included), how long it is between its ends,
/// which side faces the dead (+1: the samples' left), its ends, where its
/// gatehouses stand along it, and its sections and gatehouses.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub kind: Kind,
    pub samples: Vec<Sample>,
    pub len: f32,
    pub outside: f32,
    pub ends: [End; 2],
    pub gate_s: Vec<f32>,
    pub sections: Vec<u16>,
    pub gates: Vec<u16>,
    /// Towers set on it: the walkway runs through them.
    pub towers: Vec<u16>,
    /// How far along each stair up to its walkway stands (on the inside):
    /// its wall stairs' (`ramparts`) - and, in a save from before
    /// 2026-12-07, those it was laid with.
    pub stairs: Vec<f32>,
    /// Those of `stairs` that lie along the wall (wall stairs, since
    /// 2026-12-07), and which way each rises along it (±1); the others
    /// stand straight out from it, as all did till then (`Line::rise`).
    pub flights: Vec<(f32, f32)>,
    /// Ramparts set onto it (`Kind::Rampart`): each one's building and the
    /// stair in `stairs` that is its.
    pub ramparts: Vec<(u16, f32)>,
    /// The corners of its path, a turret on each (`wall::path`; none on a
    /// wall laid as one length, nor in a save from before 2026-12-07) -
    /// and one where an end of it sits on another wall (`swing` 0).
    pub corners: Vec<Corner>,
    /// The stones of other walls its turrets took in, and what each was
    /// made of before: laid back so when the turret goes (`lower_turrets`).
    pub taken: Vec<(u16, u16, u8)>,
}

/// A line worked out but not yet placed: what the ghost shows and what is
/// built, from one function, so the two cannot differ.
#[derive(Clone)]
pub struct Plan {
    pub kind: Kind,
    pub samples: Vec<Sample>,
    pub len: f32,
    pub outside: f32,
    pub ends: [End; 2],
    /// Each section's pose, door and pixels.
    pub sections: Vec<(Pose, (u16, u16), Vec<(u16, u16, u8, u8)>)>,
    pub gates: Vec<(Pose, f32)>,
    /// Its corners, a turret on each.
    pub corners: Vec<Corner>,
    /// Pixels in the way (a building, a bridge), shown red.
    pub bad: Vec<(u16, u16)>,
    /// Stones of a wall already standing that a turret of this one takes
    /// in: theirs still, laid anew as the turret's (`raise_turret`).
    pub taken: Vec<(u16, u16)>,
    pub error: Option<&'static str>,
}

impl Plan {
    /// Every pixel it would lay, as (x, y).
    pub fn pixels(&self) -> impl Iterator<Item = (u16, u16)> + '_ {
        self.sections.iter().flat_map(|(_, _, px)| px.iter().map(|&(x, y, ..)| (x, y)))
    }
}

/// How wide a line of this kind is.
pub fn width(kind: Kind) -> f32 {
    if kind.wall_line() { WALL_WIDTH } else { MOAT_DEPTH }
}

/// A wall's or a moat's own pixel (so a new line may run into it at a join).
fn laid(c: u8) -> bool {
    is_wall(c) || c == M_MOAT || is_trap(c)
}

impl Game {
    /// The remembered wall point (`Game::wall_nodes`) nearest `p`, if any lies
    /// within `reach`.
    pub fn wall_node_near(&self, p: P, reach: f32) -> Option<P> {
        let d = |q: &P| (q.0 - p.0).hypot(q.1 - p.1);
        self.wall_nodes.iter().copied().filter(|q| d(q) <= reach).min_by(|a, b| d(a).total_cmp(&d(b)))
    }

    /// The stretches of a line still there - its sections, gatehouses and
    /// towers, built or going up - as (from, to) along it.
    pub fn standing(&self, l: &Line) -> Vec<(f32, f32)> {
        let parts: Vec<&super::building::Building> = l.sections.iter().chain(&l.gates).chain(&l.towers).filter_map(|&i| self.buildings.get(i as usize)?.as_ref()).collect();
        let holds = |b: &super::building::Building, p: &Sample| {
            (b.pose.x - p.x).hypot(b.pose.y - p.y) < WALL_SECTION + 8.0
                && match b.line.as_deref() {
                    Some(q) => (-1..=1).any(|dy| (-1..=1).any(|dx| q.holds(p.x as i32 + dx, p.y as i32 + dy))),
                    None => b.pose.contains(p.x, p.y, 1.0),
                }
        };
        let mut out: Vec<(f32, f32)> = Vec::new();
        let (mut last, mut was) = (false, 0);
        for p in l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len) {
            // (The piece the last sample lay on first: the next mostly does too.)
            let on = if parts.get(was).is_some_and(|b| holds(b, p)) { Some(was) } else { parts.iter().position(|b| holds(b, p)) };
            let here = on.is_some();
            was = on.unwrap_or(was);
            match out.last_mut() {
                Some(r) if here && last => r.1 = p.s,
                _ if here => out.push((p.s, p.s)),
                _ => {}
            }
            last = here;
        }
        out
    }

    /// After a piece of line `id` is pulled down: a line with nothing left
    /// is forgotten (nothing joins it, nor is its inside lined), and the
    /// wall points remembered for snapping (`wall_nodes`) are those where a
    /// line still stands, and the ends of what stands of this one.
    pub(super) fn trim_line(&mut self, id: u16) {
        let Some(l) = self.lines[id as usize].as_ref() else { return };
        let stretches = self.standing(l);
        let ends: Vec<P> = stretches.iter().flat_map(|&(a, b)| [a, b]).map(|s| at_s(&l.samples, s)).map(|p| (p.x, p.y)).collect();
        if stretches.is_empty() {
            self.lines[id as usize] = None;
        }
        let lines: Vec<(&Line, Vec<(f32, f32)>)> = self.lines.iter().flatten().map(|l| (l, self.standing(l))).collect();
        let stands = |q: P| lines.iter().any(|(l, st)| l.samples.iter().any(|p| (p.x - q.0).hypot(p.y - q.1) <= WALL_SNAP && st.iter().any(|&(a, b)| p.s >= a && p.s <= b)));
        let mut nodes: Vec<P> = self.wall_nodes.iter().copied().filter(|&q| stands(q)).collect();
        for q in ends {
            if !nodes.iter().any(|n| (n.0 - q.0).hypot(n.1 - q.1) <= WALL_SNAP) {
                nodes.push(q);
            }
        }
        self.wall_nodes = nodes;
    }

    /// Works out a wall or moat from `a` to `b`, bent through `bend` (else
    /// straight): its ends joined to a line of its kind within WALL_SNAP, or
    /// carried into rock or water; its band; its gatehouses where roads cross
    /// (a moat leaves a gap there instead); its sections; and whether it may
    /// be built, and if not why.
    pub fn plan_line(&self, kind: Kind, a: P, bend: Option<P>, b: P, flip: bool) -> Plan {
        let mut ends = [End::Free, End::Free];
        let (a, b) = (self.snap_end(kind, a, &mut ends[0]), self.snap_end(kind, b, &mut ends[1]));
        let mid = bend.unwrap_or(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
        let curve = Curve::through(a, mid, b);
        let samples = samples(&curve, 0.5);
        let len = samples.last().map_or(0.0, |p| p.s);
        // The side away from the middle of the village faces the dead.
        let m = samples[samples.len() / 2];
        let (cx, cy) = self.centre();
        let (nx, ny) = m.normal();
        let away = if (m.x - cx) * nx + (m.y - cy) * ny >= 0.0 { 1.0 } else { -1.0 };
        let outside = if flip { -away } else { away };
        let plan = self.plan_samples(kind, samples, len, outside, ends, &[], &[]);
        // (No length or bend refused: any layout the player draws (the
        // owner, 2026-11-25: "it should allow pretty much any layout"; before,
        // WALL_MIN_LEN to WALL_MAX_LEN, bent no tighter than WALL_MIN_RADIUS -
        // a pass narrower than WALL_MIN_LEN could not be walled at all).)
        plan
    }

    /// Works out a wall, moat or stakes drawn through `pts` as one line
    /// (`wall::path`): its two ends joined or sealed as `plan_line`'s, every
    /// point between rounded or made a corner with its turret. One side of
    /// it faces the dead all along: `side` (+1: the left of the way it was
    /// drawn), or by itself (`path_side`) with None.
    pub fn plan_path(&self, kind: Kind, pts: &[P], side: Option<f32>) -> Plan {
        let mut ends = [End::Free, End::Free];
        let mut pts = pts.to_vec();
        let closed = pts.len() >= 4 && (pts[0].0 - pts[pts.len() - 1].0).hypot(pts[0].1 - pts[pts.len() - 1].1) < 1.0;
        if closed {
            // Drawn back onto its own start, a ring: it begins and ends
            // halfway along its first length, so its first point is turned
            // as every other is.
            let m = ((pts[0].0 + pts[1].0) / 2.0, (pts[0].1 + pts[1].1) / 2.0);
            pts[0] = m;
            pts.push(m);
        } else if let [first, .., last] = &mut pts[..] {
            (*first, *last) = (self.snap_end(kind, *first, &mut ends[0]), self.snap_end(kind, *last, &mut ends[1]));
        }
        let (samples, mut corners) = path(&pts, 0.5);
        let len = samples.last().map_or(0.0, |p| p.s);
        // An end joined onto another wall is a corner too, with its turret
        // (`joined`, the owner, 2026-12-07: "small towers on those
        // overlaps"); `place_line` makes the turret whole (`raise_turret`).
        for (end, s) in [(ends[0], 0.0), (ends[1], len)] {
            let End::Line(i) = end else { continue };
            let at = at_s(&samples, s);
            if kind.wall_line() && self.joined(i, &at, s == 0.0).is_some() {
                corners.push(Corner { x: at.x, y: at.y, s, swing: 0.0 });
            }
        }
        let outside = side.unwrap_or_else(|| self.path_side(&samples, ends));
        self.plan_samples(kind, samples, len, outside, ends, &[], &corners)
    }

    /// Where the end `at` of a wall (`first`: its start) is joined onto wall
    /// `onto` in a way that gets a turret: met along its length, at any
    /// angle, or run on from its end at a turn sharper than
    /// WALL_TURRET_COS (not carried straight on). The sample of `onto`
    /// nearest it.
    fn joined(&self, onto: u16, at: &Sample, first: bool) -> Option<Sample> {
        let l = self.lines.get(onto as usize)?.as_ref().filter(|l| l.kind.wall_line())?;
        let far = |q: &Sample| (q.x - at.x).hypot(q.y - at.y);
        let q = *l.samples.iter().filter(|q| q.s >= 0.0 && q.s <= l.len).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        // (A wall laid since in the place of the one it joined, gone: no
        // join unless it stands there too.)
        if far(&q) > WALL_WIDTH / 2.0 + 2.0 {
            return None;
        }
        let (start, end) = (q.s < 1.0, q.s > l.len - 1.0);
        // (The cosine of the turn from the one wall into the other.)
        let cos = (q.tx * at.tx + q.ty * at.ty) * if first == end { 1.0 } else { -1.0 };
        (!(start || end) || cos < WALL_TURRET_COS).then_some(q)
    }

    /// Makes the turret at corner `c` of wall `id` whole. Where it lies on
    /// a wall already there, that wall keeps its stones - a wall is never
    /// opened for a turret, not while the new one is going up either - and
    /// they are laid anew as the turret's (its section's own pixels, their
    /// material changed; stairs are left). What of it lies on open ground
    /// and is no section's yet goes to this wall's section nearest it.
    pub(super) fn raise_turret(&mut self, id: u16, c: Corner) {
        let near: Vec<u16> = self.lines.iter().flatten().filter(|l| l.kind.wall_line()).flat_map(|l| l.sections.iter().copied())
            .filter(|&b| self.buildings.get(b as usize).and_then(|b| b.as_ref()).is_some_and(|b| (b.pose.x - c.x).abs() < 80.0 && (b.pose.y - c.y).abs() < 80.0 && b.line.is_some()))
            .collect();
        let at = |p: &Piece, x: u16, y: u16| p.px.binary_search_by(|&(px, py, ..)| (py, px).cmp(&(y, x))).ok();
        let r = TURRET_R.ceil() as i32 + 1;
        let mut open: Vec<(u16, u16, u8)> = Vec::new();
        for y in c.y as i32 - r..=c.y as i32 + r {
            for x in c.x as i32 - r..=c.x as i32 + r {
                if !self.world.inside(x, y) {
                    continue;
                }
                let Some(m) = turret_material(x as f32 + 0.5 - c.x, y as f32 + 0.5 - c.y) else { continue };
                let (x, y) = (x as u16, y as u16);
                let i = self.world.idx(x as usize, y as usize);
                let holder = near.iter().copied().find_map(|b| Some((b, at(self.buildings[b as usize].as_ref()?.line.as_deref()?, x, y)?)));
                match holder {
                    Some((b, k)) => {
                        let Some(p) = self.buildings[b as usize].as_mut().and_then(|b| b.line.as_mut()) else { continue };
                        let (was, theirs) = (p.px[k].2, p.line != id);
                        if is_stone_wall(was) {
                            p.px[k].2 = m;
                            if is_stone_wall(self.world.cover[i]) {
                                self.world.cover[i] = m;
                            }
                            // (Another wall's: remembered as it was.)
                            if let Some(l) = self.lines[id as usize].as_mut().filter(|l| theirs && was != m && !l.taken.iter().any(|t| (t.0, t.1) == (x, y))) {
                                l.taken.push((x, y, was));
                            }
                        }
                    }
                    None => {
                        let (g, cov) = (self.world.ground[i], self.world.cover[i]);
                        if passable(g) && !laid(cov) && cov != M_GATE && cov != M_TRENCH && !is_bridge(cov) && cov < C_BUILDING && cov != C_FENCE {
                            open.push((x, y, m));
                        }
                    }
                }
            }
        }
        // What is no section's yet: this wall's section nearest the turret
        // takes it, going up with the stones it has there.
        let own: Vec<u16> = self.lines.get(id as usize).and_then(|l| l.as_ref()).map_or(Vec::new(), |l| l.sections.clone());
        let far = |&(x, y, ..): &(u16, u16, u8, u8)| (x as f32 + 0.5 - c.x).hypot(y as f32 + 0.5 - c.y);
        let nearest = own.iter().filter_map(|&b| {
            let p = self.buildings.get(b as usize)?.as_ref()?.line.as_deref()?;
            let k = p.px.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
            Some((b, far(k), k.3))
        }).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((b, _, along)) = nearest.filter(|_| !open.is_empty())
            && let Some(building) = self.buildings[b as usize].as_mut()
        {
            let built = building.built;
            if let Some(p) = building.line.as_mut() {
                p.px.extend(open.iter().map(|&(x, y, m)| (x, y, m, along)));
                p.px.sort_by_key(|&(x, y, ..)| (y, x));
            }
            for &(x, y, m) in &open {
                let i = self.world.idx(x as usize, y as usize);
                (self.world.cover[i], self.world.wear[i]) = (if built { m } else { M_TRENCH }, 0);
            }
        }
        for (dx, dy) in [(-r, -r), (r, -r), (-r, r), (r, r), (0, 0)] {
            let (x, y) = (c.x as i32 + dx, c.y as i32 + dy);
            if self.world.inside(x, y) {
                self.world.touch(x as usize, y as usize);
            }
        }
        self.nav.rebuild_rect(&self.world, c.x as i32 - r - 4, c.y as i32 - r - 4, c.x as i32 + r + 4, c.y as i32 + r + 4);
        self.nav_dirty = true;
    }

    /// A section of wall `id` gone: a turret of it where an end sat on
    /// another wall, with none of its own stones left by it, goes too - the
    /// other wall's stones it took in laid back as they were.
    pub(super) fn lower_turrets(&mut self, id: u16) {
        let Some(l) = self.lines.get(id as usize).and_then(|l| l.as_ref()) else { return };
        let own: Vec<u16> = l.sections.clone();
        let stands = |c: &Corner| own.iter().any(|&b| self.buildings.get(b as usize).and_then(|b| b.as_ref()).and_then(|b| b.line.as_deref()).is_some_and(|p| p.px.iter().any(|&(x, y, ..)| (x as f32 + 0.5 - c.x).hypot(y as f32 + 0.5 - c.y) <= TURRET_R + 1.0)));
        let gone: Vec<Corner> = l.corners.iter().copied().filter(|c| c.swing == 0.0 && !stands(c)).collect();
        if gone.is_empty() {
            return;
        }
        let of = |x: u16, y: u16| gone.iter().any(|c| (x as f32 + 0.5 - c.x).hypot(y as f32 + 0.5 - c.y) <= TURRET_R + 1.0);
        let back: Vec<(u16, u16, u8)> = l.taken.iter().copied().filter(|&(x, y, _)| of(x, y)).collect();
        if let Some(l) = self.lines[id as usize].as_mut() {
            l.corners.retain(|c| !gone.contains(c));
            l.taken.retain(|&(x, y, _)| !of(x, y));
        }
        let walls: Vec<u16> = self.lines.iter().flatten().filter(|l| l.kind.wall_line()).flat_map(|l| l.sections.iter().copied()).collect();
        for (x, y, was) in back {
            let i = self.world.idx(x as usize, y as usize);
            for &b in &walls {
                let Some(p) = self.buildings.get_mut(b as usize).and_then(|b| b.as_mut()).and_then(|b| b.line.as_mut()) else { continue };
                if let Ok(k) = p.px.binary_search_by(|&(px, py, ..)| (py, px).cmp(&(y, x))) {
                    if is_stone_wall(p.px[k].2) {
                        p.px[k].2 = was;
                        if is_stone_wall(self.world.cover[i]) {
                            self.world.cover[i] = was;
                        }
                    }
                    break;
                }
            }
        }
        for c in gone {
            self.world.touch(c.x as usize, c.y as usize);
        }
    }

    /// A save's walls joined before a join had its turret (2026-12-07): each
    /// end of a wall that sits on another wall (`joined`) and has no turret
    /// gets one - not under a gatehouse or a tower, nor where a turret
    /// stands already, nor where the wall under the end is broken. How
    /// many it raised.
    pub(super) fn raise_join_turrets(&mut self) -> usize {
        let mut raised = 0;
        for id in 0..self.lines.len() as u16 {
            for end in 0..2 {
                let Some(l) = self.lines[id as usize].as_ref().filter(|l| l.kind.wall_line() && !l.sections.is_empty()) else { continue };
                let End::Line(onto) = l.ends[end] else { continue };
                let s = if end == 0 { 0.0 } else { l.len };
                let at = at_s(&l.samples, s);
                if onto == id || self.joined(onto, &at, end == 0).is_none() {
                    continue;
                }
                let turret = self.lines.iter().flatten().filter(|l| l.kind.wall_line()).flat_map(|l| l.corners.iter()).any(|c| (c.x - at.x).hypot(c.y - at.y) < TURRET_R);
                let under = self.buildings.iter().flatten().any(|b| (b.kind() == Kind::Gate || b.kind().sits_on_wall()) && b.pose.contains(at.x, at.y, 2.0));
                // (Wall under the end, standing or going up: a turret
                // does not fill a breach.)
                let cover = self.world.inside(at.x as i32, at.y as i32).then(|| self.world.cover[self.world.idx(at.x as usize, at.y as usize)]);
                if turret || under || !cover.is_some_and(|c| is_stone_wall(c) || c == M_TRENCH) {
                    continue;
                }
                let c = Corner { x: at.x, y: at.y, s, swing: 0.0 };
                if let Some(l) = self.lines[id as usize].as_mut() {
                    l.corners.push(c);
                }
                self.raise_turret(id, c);
                raised += 1;
            }
        }
        raised
    }

    /// Which side of a path faces the dead when the player has not said
    /// (+1: the left of the way it runs). It carries on the facing of a
    /// wall its end runs on from (not one it meets square on); closed on
    /// itself, the side away from its own middle; else the side that lies
    /// away from the middle of the village along most of its length.
    pub fn path_side(&self, samples: &[Sample], ends: [End; 2]) -> f32 {
        let (Some(first), Some(last)) = (samples.first(), samples.last()) else { return 1.0 };
        for (end, at) in [(ends[0], first), (ends[1], last)] {
            let End::Line(i) = end else { continue };
            let Some(l) = self.lines.get(i as usize).and_then(|l| l.as_ref()) else { continue };
            let Some(q) = l.samples.iter().min_by(|a, b| (a.x - at.x).hypot(a.y - at.y).total_cmp(&(b.x - at.x).hypot(b.y - at.y))) else { continue };
            let ((nx, ny), (mx, my)) = (q.normal(), at.normal());
            let dot = (nx * mx + ny * my) * l.outside;
            if dot.abs() > 0.5 {
                return dot.signum();
            }
        }
        let closed = (first.x - last.x).hypot(first.y - last.y) <= WALL_SNAP && last.s > 4.0 * WALL_SNAP;
        let (cx, cy) = if closed {
            let n = samples.len() as f32;
            (samples.iter().map(|p| p.x).sum::<f32>() / n, samples.iter().map(|p| p.y).sum::<f32>() / n)
        } else {
            self.centre()
        };
        let away: i32 = samples.iter().map(|p| if (p.x - cx) * -p.ty + (p.y - cy) * p.tx >= 0.0 { 1 } else { -1 }).sum();
        if away >= 0 { 1.0 } else { -1.0 }
    }

    /// A moat or stakes along the whole of a wall, on its outside, with a
    /// gap before each of its gatehouses.
    pub fn plan_along(&self, kind: Kind, line: u16) -> Option<Plan> {
        let l = self.lines.get(line as usize)?.as_ref().filter(|l| l.kind.wall_line())?;
        let gap = if kind == Kind::Stakes { STAKES_GAP } else { MOAT_GAP };
        let off = WALL_WIDTH / 2.0 + gap + MOAT_DEPTH / 2.0;
        let samples: Vec<Sample> = l
            .samples
            .iter()
            .filter(|p| p.s >= 0.0 && p.s <= l.len)
            .map(|p| {
                let (nx, ny) = p.normal();
                Sample { x: p.x + nx * l.outside * off, y: p.y + ny * l.outside * off, ..*p }
            })
            .collect();
        let gaps: Vec<f32> = l.gate_s.clone();
        Some(self.plan_samples(kind, samples, l.len, l.outside, [End::Free, End::Free], &gaps, &[]))
    }

    /// Moves a line's end onto the end - or the middle - of a line of its kind
    /// within WALL_SNAP, noting the join.
    fn snap_end(&self, kind: Kind, p: P, end: &mut End) -> P {
        let mut best: Option<(f32, P, u16)> = None;
        for (i, l) in self.lines.iter().enumerate() {
            // (A wooden and a stone wall join each other.)
            let Some(l) = l.as_ref().filter(|l| l.kind == kind || (l.kind.wall_line() && kind.wall_line())) else { continue };
            // (Onto what of it stands, not a stretch pulled down.)
            if !l.samples.iter().any(|q| (q.x - p.0).hypot(q.y - p.1) < WALL_SNAP) {
                continue;
            }
            let st = self.standing(l);
            for q in l.samples.iter().filter(|q| st.iter().any(|&(a, b)| q.s >= a && q.s <= b)) {
                let d = (q.x - p.0).hypot(q.y - p.1);
                // An end is taken over a point along the way at the same distance.
                let d = if q.s == 0.0 || q.s >= l.len { d - 2.0 } else { d };
                if d < WALL_SNAP && best.is_none_or(|(bd, ..)| d < bd) {
                    best = Some((d, (q.x, q.y), i as u16));
                }
            }
        }
        match best {
            Some((_, q, i)) => {
                *end = End::Line(i);
                q
            }
            None => p,
        }
    }

    /// The rest of `plan_line`, from the centre line's samples.
    fn plan_samples(&self, kind: Kind, mut samples: Vec<Sample>, len: f32, outside: f32, mut ends: [End; 2], gaps: &[f32], corners: &[Corner]) -> Plan {
        let w = &self.world;
        let wid = width(kind);
        let mut plan = Plan { kind, samples: Vec::new(), len, outside, ends, sections: Vec::new(), gates: Vec::new(), corners: if kind.wall_line() { corners.to_vec() } else { Vec::new() }, bad: Vec::new(), taken: Vec::new(), error: None };
        if samples.len() < 2 {
            plan.error = Some("TOO SHORT");
            return plan;
        }
        let walled = |x: i32, y: i32| w.inside(x, y) && { let c = w.cover[w.idx(x as usize, y as usize)]; laid(c) || c == M_TRENCH };
        // The centre line may not cross the mountains between its ends, nor
        // water - but a wall may cross a river up to WALL_WATER_SPAN wide,
        // standing in it (the owner, 2026-11-23): its fords, from and to.
        // Over the mountains, wider water and the sea it is simply not
        // laid - they shut the way themselves (the owner, 2026-11-25: any
        // layout; before, the whole wall was refused).
        let mut fords: Vec<(f32, f32)> = Vec::new();
        let mut wet: Option<f32> = None;
        for p in &samples {
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            let edge = 32;
            if x < edge || y < edge || x >= w.size as i32 - edge || y >= w.size as i32 - edge {
                plan.error = Some("TOO CLOSE TO THE EDGE");
                break;
            }
            let g = w.ground[w.idx(x as usize, y as usize)];
            let within = p.s > 2.0 && p.s < len - 2.0;
            if within && kind.wall_line() && is_water(g) && g != G_SEA {
                wet.get_or_insert(p.s);
                continue;
            }
            if let Some(from) = wet.take().filter(|&from| p.s - from <= WALL_WATER_SPAN) {
                fords.push((from, p.s));
            }
        }
        // Each end: joined to a line runs on half a width into it, so the
        // corner closes; else carried into rock or water if there is any
        // within reach.
        for front in [true, false] {
            let k = if front { 0 } else { 1 };
            let e = if front { samples[0] } else { *samples.last().unwrap() };
            let t = if front { (-e.tx, -e.ty) } else { (e.tx, e.ty) };
            match ends[k] {
                End::Line(_) => extend(&mut samples, front, wid / 2.0, 0.5),
                _ => {
                    if let Some(tail) = seal(w, (e.x, e.y), t, wid, &walled) {
                        extend(&mut samples, front, tail, 0.5);
                        ends[k] = End::Ground;
                    } else if let Some(to) = nearest_wall_of_rock(w, (e.x, e.y), &walled).filter(|to| to.0 * t.0 + to.1 * t.1 > -0.5) {
                        // Heading past it at a slant: a short spur turned
                        // toward the nearest rock or water within reach -
                        // never back along the wall itself (to the river
                        // it crosses, say).
                        if let Some(tail) = seal(w, (e.x, e.y), to, wid, &walled) {
                            extend_toward(&mut samples, front, to, tail, 0.5);
                            ends[k] = End::Ground;
                        }
                    }
                }
            }
        }
        plan.ends = ends;
        // Gatehouses where roads cross a wall; a moat leaves a gap there.
        let road = |x: i32, y: i32| {
            w.inside(x, y) && {
                let i = w.idx(x as usize, y as usize);
                is_road(w.ground[i], w.wear[i]) && passable(w.ground[i]) && w.cover[i] < C_BUILDING
            }
        };
        let mut crossing = crossings(&samples, wid, len, &road);
        // (None on a corner: a gatehouse there stands clear of the turret,
        // on the nearer side of it - or, with no room left, not at all.)
        let clear = |c: &Corner| c.reach() + GATEHOUSE_LEN / 2.0 + 2.0;
        let keep = GATEHOUSE_LEN / 2.0 + 4.0;
        for c in corners {
            for g in crossing.iter_mut().filter(|g| (**g - c.s).abs() < clear(c)) {
                *g = if *g < c.s { c.s - clear(c) } else { c.s + clear(c) };
            }
        }
        crossing.retain(|&g| g >= keep && g <= len - keep && !corners.iter().any(|c| (g - c.s).abs() < clear(c) - 0.01));
        let mut gaps: Vec<f32> = gaps.to_vec();
        if kind.wall_line() {
            for &s in &crossing {
                let Some(p) = samples.iter().find(|p| p.s >= s).copied() else { continue };
                let (nx, ny) = p.normal();
                let pose = Pose { mirror: false, span: 0, kind: Kind::Gate, x: p.x, y: p.y, dx: nx * outside, dy: ny * outside };
                // (None where it would stand on a building: the wall goes
                // round that as it is.)
                let mut clear = true;
                pose.pixels(0.0, |x, y, _, _| {
                    let c = w.cover[w.idx(x as usize, y as usize)];
                    clear &= !(c >= C_BUILDING && !laid(c));
                });
                if clear {
                    plan.gates.push((pose, s));
                }
            }
        } else {
            gaps.extend(crossing);
        }
        // The band, less what is rock, water or wall already.
        let band = raster(&samples, wid);
        let n = sections(len);
        let mut parts: Vec<Vec<(u16, u16, u8, u8)>> = vec![Vec::new(); n];
        let half = wid / 2.0;
        // A corner's turret: its pixels, each with what it is made of and
        // how far along the wall the corner is. (A wall's alone.)
        let mut turret: std::collections::HashMap<(u16, u16), (u8, f32)> = Default::default();
        for c in plan.corners.clone() {
            let r = TURRET_R.ceil() as i32 + 1;
            for y in c.y as i32 - r..=c.y as i32 + r {
                for x in c.x as i32 - r..=c.x as i32 + r {
                    if x >= 0 && y >= 0 && let Some(m) = turret_material(x as f32 + 0.5 - c.x, y as f32 + 0.5 - c.y) {
                        turret.insert((x as u16, y as u16), (m, c.s));
                    }
                }
            }
        }
        let mut add = |x: u16, y: u16, s: f32, d: f32, made: Option<u8>, plan: &mut Plan| {
            let (xi, yi) = (x as i32, y as i32);
            if !w.inside(xi, yi) {
                return;
            }
            let i = w.idx(x as usize, y as usize);
            let (g, c) = (w.ground[i], w.cover[i]);
            // (A wall still going up - its trench - is a wall already: a new
            // length joins it there, as it would a finished one.)
            // (In a ford, the river under it too.)
            let ford = is_water(g) && g != G_SEA && fords.iter().any(|&(a, b)| s >= a - wid && s <= b + wid);
            if (!passable(g) && !ford) || laid(c) || c == M_GATE || c == M_TRENCH {
                // (A turret's pixel on a wall that stands: that wall's
                // still, to be laid anew as the turret's.)
                if made.is_some() && is_stone_wall(c) {
                    plan.taken.push((x, y));
                }
                return;
            }
            if gaps.iter().any(|&g| (s - g).abs() < GATEHOUSE_LEN / 2.0 + 4.0) && !kind.wall_line() {
                return;
            }
            if plan.gates.iter().any(|(gp, _)| gp.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0)) {
                return;
            }
            // (A building, fence or bridge in the way: the wall leaves it
            // standing and goes on either side - the owner, 2026-11-25.)
            if is_bridge(c) || c >= C_BUILDING || c == C_FENCE {
                return;
            }
            let k = section_of(s, len, n);
            let (s0, s1) = (len * k as f32 / n as f32, len * (k + 1) as f32 / n as f32);
            let along = (((s - s0) / (s1 - s0).max(1.0)).clamp(0.0, 1.0) * 255.0) as u8;
            let m = if let Some(m) = made {
                m
            } else if kind == Kind::Moat {
                if d.abs() < half - 1.5 { M_MOAT } else { M_SITE }
            } else if kind == Kind::Stakes {
                // Rows of points, every other row set half a step along.
                let (across, along) = ((d + half) as i32, s.max(0.0) as i32);
                if across % 4 < 2 && (along + across / 4 % 2 * 3) % 6 < 2 { M_SPIKE } else { M_CHURNED }
            } else {
                stone_material(s, d * outside, half)
            };
            parts[k].push((x, y, m, along));
        };
        for p in &band {
            // (Under a turret, the turret's.)
            let made = turret.remove(&(p.x, p.y)).map(|t| t.0);
            add(p.x, p.y, p.s, p.d, made, &mut plan);
        }
        // (What of a turret stands out past the band, in a fixed order.)
        let mut rest: Vec<((u16, u16), (u8, f32))> = turret.into_iter().collect();
        rest.sort_by_key(|&((x, y), _)| (y, x));
        for ((x, y), (m, s)) in rest {
            add(x, y, s, 0.0, Some(m), &mut plan);
        }
        // (No stairs: each is set on the wall by the player, `add_rampart`
        // - the owner, 2026-12-07. Till then a wall was laid with its own.)
        // Each section: posed at its middle, facing out, its door a step
        // inside the wall (or outside, if that is where there is ground).
        for (k, mut px) in parts.into_iter().enumerate() {
            if px.is_empty() {
                continue;
            }
            px.sort_by_key(|&(x, y, ..)| (y, x));
            let s_mid = len * (k as f32 + 0.5) / n as f32;
            let p = *samples.iter().find(|p| p.s >= s_mid).unwrap_or(&samples[samples.len() / 2]);
            let (nx, ny) = p.normal();
            let pose = Pose { mirror: false, span: 0, kind, x: p.x, y: p.y, dx: nx * outside, dy: ny * outside };
            let open = |x: f32, y: f32| w.inside(x as i32, y as i32) && {
                let i = w.idx(x as usize, y as usize);
                passable(w.ground[i]) && w.cover[i] < C_BUILDING
            };
            let step = half + 3.0;
            let (ix, iy) = (p.x - nx * outside * step, p.y - ny * outside * step);
            let (ox, oy) = (p.x + nx * outside * step, p.y + ny * outside * step);
            let door = if open(ix, iy) { (ix as u16, iy as u16) } else if open(ox, oy) { (ox as u16, oy as u16) } else { (p.x as u16, p.y as u16) };
            plan.sections.push((pose, door, px));
        }
        if plan.sections.is_empty() && plan.error.is_none() {
            plan.error = Some("NOTHING TO BUILD HERE");
        }
        plan.samples = samples;
        plan
    }

    /// Lays out a planned line: its sections and gatehouses marked as sites
    /// (or put up whole, with `built`), all or nothing. The line's index.
    pub fn place_line(&mut self, plan: Plan, built: bool) -> Result<u16, &'static str> {
        if let Some(e) = plan.error {
            return Err(e);
        }
        if self.hall.is_none() {
            return Err("BUILD A TOWN HALL FIRST");
        }
        if plan.sections.iter().any(|s| !self.known(s.0.x, s.0.y)) {
            return Err("NOT EXPLORED YET");
        }
        if plan.sections.iter().any(|s| self.held_by_lair(s.0.x, s.0.y)) {
            return Err("THE DEAD HOLD THIS GROUND");
        }
        let id = match self.lines.iter().position(|l| l.is_none()) {
            Some(i) => i,
            None => {
                self.lines.push(None);
                self.lines.len() - 1
            }
        } as u16;
        let mut line = Line { kind: plan.kind, samples: plan.samples, len: plan.len, outside: plan.outside, ends: plan.ends, gate_s: Vec::new(), sections: Vec::new(), gates: Vec::new(), towers: Vec::new(), stairs: Vec::new(), flights: Vec::new(), taken: Vec::new(), ramparts: Vec::new(), corners: plan.corners };
        for (pose, door, px) in plan.sections {
            let idx = self.place_with(pose, Some(door), Some(Box::new(Piece { line: id, px })))?;
            line.sections.push(idx);
        }
        for (pose, s) in plan.gates {
            let door = pose.world(0.0, -(WALL_WIDTH / 2.0 + 6.0));
            let idx = self.place_with(pose, Some((door.0 as u16, door.1 as u16)), None)?;
            line.gates.push(idx);
            line.gate_s.push(s);
        }
        if built {
            for &i in line.sections.iter().chain(line.gates.iter()) {
                self.finish(i);
            }
        }
        let corners = line.corners.clone();
        self.lines[id as usize] = Some(line);
        // (A turret that takes in a wall already there: made whole.)
        for c in corners {
            self.raise_turret(id, c);
        }
        Ok(id)
    }

    /// The line a wall's (or moat's) section belongs to, if `building` is one.
    pub fn line_of(&self, building: u16) -> Option<u16> {
        self.buildings.get(building as usize)?.as_ref()?.line.as_ref().map(|p| p.line)
    }

    /// Cuts a gatehouse into a wall where `(x, y)` is on it: the wall's
    /// pixels under it are taken out of their sections (a section left with
    /// none goes), and the gatehouse is marked there as a site.
    pub fn cut_gate(&mut self, x: f32, y: f32) -> Result<u16, &'static str> {
        let (id, s, pose) = self.gate_at(x, y)?;
        self.cut_wall(id, &pose);
        // A moat or stakes already before it get the gap one dug after it
        // would (`plan_along`; till 2026-12-05 they ran on across its way).
        let reach = WALL_WIDTH / 2.0 + STAKES_GAP + MOAT_DEPTH + 2.0;
        let before = |x: u16, y: u16| {
            let (rx, ry) = (x as f32 + 0.5 - pose.x, y as f32 + 0.5 - pose.y);
            let (out, along) = (rx * pose.dx + ry * pose.dy, ry * pose.dx - rx * pose.dy);
            out > 0.0 && out < reach && along.abs() < GATEHOUSE_LEN / 2.0 + 4.0
        };
        let ditches: Vec<u16> = (0..self.lines.len() as u16).filter(|&i| self.lines[i as usize].as_ref().is_some_and(|l| matches!(l.kind, Kind::Moat | Kind::Stakes))).collect();
        for m in ditches {
            self.cut_line(m, &before);
        }
        let r = (reach + GATEHOUSE_LEN) as i32;
        self.nav.rebuild_rect(&self.world, pose.x as i32 - r, pose.y as i32 - r, pose.x as i32 + r, pose.y as i32 + r);
        self.nav_dirty = true;
        let door = pose.world(0.0, -(WALL_WIDTH / 2.0 + 6.0));
        let idx = self.place_with(pose, Some((door.0 as u16, door.1 as u16)), None)?;
        if let Some(l) = self.lines[id as usize].as_mut() {
            l.gates.push(idx);
            l.gate_s.push(s);
        }
        Ok(idx)
    }

    /// The stairs onto a wall with a step at `(x, y)`, built or going up:
    /// wall stairs set on it, or (in a save from before 2026-12-07) the
    /// wall's own, laid with it - its line, how
    /// far along it they stand (one of `Line::stairs`) and their place as a
    /// rampart's pose. Clear takes them alone (`pull_down_stairs`).
    pub fn stairs_at(&self, x: f32, y: f32) -> Option<(u16, f32, Pose)> {
        if !self.world.inside(x as i32, y as i32) || self.world.cover[self.world.idx(x as usize, y as usize)] < C_BUILDING {
            return None;
        }
        let at = (x as u16, y as u16);
        self.lines.iter().enumerate().filter_map(|(id, l)| Some((id as u16, l.as_ref().filter(|l| l.kind.wall_line())?))).find_map(|(id, l)| {
            l.stairs.iter().find_map(|&st| {
                let pose = stair_pose(l, st);
                let near = (pose.x - x).abs() <= FLIGHT_LEN && (pose.y - y).abs() <= FLIGHT_LEN;
                (near && stair_pixels(&l.samples, st, -l.outside, WALL_WIDTH, l.rise(st)).iter().any(|&(sx, sy, _)| (sx, sy) == at)).then_some((id, st, pose))
            })
        })
    }

    /// Pulls down the stairs `st` along wall `id` alone (the owner,
    /// 2026-11-30: "allow the destruction of ramparts up onto the wall
    /// during construction and after"): wall stairs as the building they
    /// are; an older save's own, the wall's, taken out of the section they
    /// were laid with, its pixels open ground again. The wall stands as it
    /// was. (Wall stairs, a building of their own, leave their stack as
    /// any: `salvage`.)
    pub fn pull_down_stairs(&mut self, id: u16, st: f32) {
        let Some(l) = self.lines.get(id as usize).and_then(|l| l.as_ref()) else { return };
        if let Some(&(r, _)) = l.ramparts.iter().find(|r| r.1 == st) {
            let _ = self.salvage(r);
            return;
        }
        let pose = stair_pose(l, st);
        let steps = stair_pixels(&l.samples, st, -l.outside, WALL_WIDTH, l.rise(st));
        for i in l.sections.clone() {
            let Some(p) = self.buildings[i as usize].as_mut().and_then(|b| b.line.as_mut()) else { continue };
            let (gone, rest): (Vec<_>, Vec<_>) = p.px.iter().copied().partition(|q| steps.iter().any(|s| (s.0, s.1) == (q.0, q.1)));
            if !gone.is_empty() {
                p.px = rest;
                Piece { line: id, px: gone }.unstamp(&mut self.world);
            }
        }
        if let Some(l) = self.lines[id as usize].as_mut() {
            l.stairs.retain(|&s| s != st);
        }
        self.rebuild_nav_around(&pose);
    }

    /// Where wall stairs set at `(x, y)` would stand (`Kind::Rampart`),
    /// rising along the wall toward its end (`rise` 1) or its start (-1): on
    /// which wall and how far along it their middle is, their pose, their
    /// door - the stair's foot - and their pixels; or why they cannot. On
    /// the wall's inside, lying along it (the owner, 2026-12-07), at the
    /// place along it nearest the click, which must be on the wall or within
    /// the flight's depth of it: on its sections (built or going up) from
    /// foot to head, clear of its ends, its corners and the stairs it has,
    /// the steps and their foot on open ground. (A road may be built over:
    /// where they go is the player's to say.)
    #[allow(clippy::type_complexity)]
    pub fn rampart_at(&self, x: f32, y: f32, rise: f32) -> Result<(u16, f32, Pose, (u16, u16), Vec<(u16, u16, u8, u8)>), &'static str> {
        const NO_WALL: &str = "WALL STAIRS GO ON A WALL";
        let reach = FLIGHT_DEPTH as i32 + 2;
        let near = |b: &&super::building::Building| (b.pose.x - x).abs() < WALL_SECTION * 1.5 + 16.0 && (b.pose.y - y).abs() < WALL_SECTION * 1.5 + 16.0;
        let section = self
            .buildings
            .iter()
            .flatten()
            .filter(near)
            .find(|b| b.kind().wall_line() && b.line.as_ref().is_some_and(|p| (-reach..=reach).any(|dy| (-reach..=reach).any(|dx| p.holds(x as i32 + dx, y as i32 + dy)))))
            .ok_or(NO_WALL)?;
        let id = section.line.as_ref().map(|p| p.line).ok_or(NO_WALL)?;
        let l = self.lines.get(id as usize).and_then(|l| l.as_ref()).filter(|l| l.kind.wall_line()).ok_or(NO_WALL)?;
        let p = *l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len).min_by(|a, b| (a.x - x).hypot(a.y - y).total_cmp(&(b.x - x).hypot(b.y - y))).ok_or(NO_WALL)?;
        let st = p.s;
        let flight = FLIGHT_LEN / 2.0;
        let keep = flight + 4.0;
        if st < keep || st > l.len - keep {
            return Err("TOO NEAR THE END OF THE WALL");
        }
        // (Clear of each other from foot to head, feet and all.)
        let room = flight + FLIGHT_FOOT + 1.0;
        if l.stairs.iter().any(|&o| (o - st).abs() < room + if l.rise(o) == 0.0 { STAIR_WIDTH / 2.0 } else { room }) {
            return Err("THE WALL HAS STAIRS THERE ALREADY");
        }
        if l.corners.iter().any(|c| (c.s - st).abs() < c.reach() + flight + 2.0) {
            return Err("TOO NEAR A CORNER OF THE WALL");
        }
        // The wall's own pieces round it: the steps stand against them.
        let pieces: Vec<&Piece> = l.sections.iter().filter_map(|&i| self.buildings.get(i as usize)?.as_ref()).filter(|b| (b.pose.x - p.x).abs() < WALL_SECTION * 1.5 + 16.0 && (b.pose.y - p.y).abs() < WALL_SECTION * 1.5 + 16.0).filter_map(|b| b.line.as_deref()).collect();
        let walled = |x: i32, y: i32| pieces.iter().any(|q| q.holds(x, y));
        // (Not where a gatehouse or a tower has taken the wall's place, at
        // its foot, its middle or its head.)
        let wall_by = |s: f32| {
            let q = l.point(s, 0.0);
            (-1..=1).any(|dy| (-1..=1).any(|dx| walled(q.0 as i32 + dx, q.1 as i32 + dy)))
        };
        if ![st - flight, st, st + flight].into_iter().all(wall_by) {
            return Err("A GATEHOUSE OR A TOWER STANDS THERE");
        }
        let inside = -l.outside;
        let w = &self.world;
        let open = |x: f32, y: f32| {
            w.inside(x as i32, y as i32) && {
                let i = w.idx(x as usize, y as usize);
                let (g, c) = (w.ground[i], w.cover[i]);
                passable(g) && c < C_BUILDING && c != C_FENCE && !is_bridge(c)
            }
        };
        let steps: Vec<(u16, u16, u8, u8)> = flight_pixels(&l.samples, st, inside, WALL_WIDTH, rise).into_iter().filter(|&(x, y, ..)| !walled(x as i32, y as i32)).collect();
        // (Inside a tight bend the flight is squeezed to nothing.)
        if steps.len() < (FLIGHT_LEN * FLIGHT_DEPTH * 0.6) as usize {
            return Err("THE WALL BENDS TOO TIGHTLY THERE");
        }
        // (The foot as `Line::foot` has it, and the ground from there in to
        // the wall, before the lowest step.)
        let (fs, fd) = (st - rise * (flight + FLIGHT_FOOT), inside * (WALL_WIDTH / 2.0 + STAIR_FOOT));
        let foot = l.point(fs, fd);
        let way_in = (0..=STAIR_FOOT as i32).map(|k| l.point(fs, inside * (WALL_WIDTH / 2.0 + 1.5 + k as f32))).all(|q| open(q.0, q.1) || walled(q.0 as i32, q.1 as i32));
        let cell = ((foot.0 / CELL as f32).floor() as i32, (foot.1 / CELL as f32).floor() as i32);
        if !steps.iter().all(|&(x, y, ..)| open(x as f32 + 0.5, y as f32 + 0.5)) || !way_in || !open(foot.0, foot.1) || self.nav.wade_at(cell.0, cell.1) == 0 {
            return Err("SOMETHING IS IN THE WAY");
        }
        let (nx, ny) = p.normal();
        let mid = l.point(st, inside * (WALL_WIDTH / 2.0 + FLIGHT_DEPTH / 2.0));
        let pose = Pose { mirror: rise < 0.0, span: 0, kind: Kind::Rampart, x: mid.0, y: mid.1, dx: nx * inside, dy: ny * inside };
        // (They go up from their foot to their head, as they are built.)
        let mut px = steps;
        px.sort_by_key(|&(x, y, ..)| (y, x));
        Ok((id, st, pose, (foot.0 as u16, foot.1 as u16), px))
    }

    /// Marks out wall stairs on the wall at `(x, y)` (`rampart_at`): a site
    /// of their own that the builders raise, their stair one of the wall's
    /// from then on - walked once it stands.
    pub fn add_rampart(&mut self, x: f32, y: f32, rise: f32) -> Result<u16, &'static str> {
        if let Some(why) = self.locked(Kind::Rampart) {
            return Err(why);
        }
        let (id, st, pose, door, px) = self.rampart_at(x, y, rise)?;
        let idx = self.place_with(pose, Some(door), Some(Box::new(Piece { line: id, px })))?;
        if let Some(l) = self.lines[id as usize].as_mut() {
            l.stairs.push(st);
            l.stairs.sort_by(f32::total_cmp);
            l.flights.retain(|f| f.0 != st);
            l.flights.push((st, rise));
            l.ramparts.push((idx, st));
        }
        Ok(idx)
    }

    /// Wall stairs set along wall `id`, built, one to about every `every`
    /// px of it where there is room - for the scenes, the scenarios and the
    /// tests, which have no player to set them (the game sets none). How
    /// many.
    pub fn stairs_along(&mut self, id: u16, every: f32) -> usize {
        let Some(len) = self.lines.get(id as usize).and_then(|l| l.as_ref()).map(|l| l.len) else { return 0 };
        let n = (len / every).ceil().max(1.0) as usize;
        let mut set = 0;
        for k in 0..n {
            let s = len * (k as f32 + 0.5) / n as f32;
            // (There, or a little to either side.)
            for off in [0.0, 12.0, -12.0, 24.0, -24.0] {
                let Some(at) = self.lines[id as usize].as_ref().map(|l| l.point((s + off).clamp(0.0, len), 0.0)) else { return set };
                if let Ok(i) = self.add_rampart(at.0, at.1, 1.0) {
                    self.finish(i);
                    set += 1;
                    break;
                }
            }
        }
        set
    }

    /// The wall a tower at `pose` stands on, if it is one: a section of it
    /// under the tower.
    pub fn wall_under(&self, pose: &Pose) -> Option<u16> {
        self.lines.iter().enumerate().filter(|(_, l)| l.as_ref().is_some_and(|l| l.kind.wall_line())).find_map(|(i, l)| {
            l.as_ref()?.sections.iter().any(|&b| self.buildings[b as usize].as_ref().and_then(|b| b.line.as_ref()).is_some_and(|p| p.px.iter().any(|&(x, y, ..)| pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0)))).then_some(i as u16)
        })
    }

    /// A tower in hand near a wall is set on it: over the wall's middle where
    /// it is nearest, its door on the inside. (Elsewhere it stays as it is.)
    /// Where that is on a corner's turret, exactly on the turret (the
    /// owner, 2026-12-07: "a tower can be placed exactly on top"), its door
    /// down the middle of the corner's inside.
    pub fn fit_tower(&self, pose: Pose) -> Pose {
        let reach = pose.kind.radius().max(Kind::Tower.radius()) + WALL_WIDTH / 2.0;
        let mut best: Option<(f32, Pose)> = None;
        for l in self.lines.iter().flatten().filter(|l| l.kind.wall_line()) {
            for p in l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len) {
                let d = (p.x - pose.x).hypot(p.y - pose.y);
                if d < reach && best.as_ref().is_none_or(|b| d < b.0) {
                    let (nx, ny) = p.normal();
                    best = Some((d, Pose { x: p.x.floor() + 0.5, y: p.y.floor() + 0.5, dx: -nx * l.outside, dy: -ny * l.outside, ..pose }));
                }
            }
        }
        let Some((_, on)) = best else { return pose };
        // The turret it would stand over, of whichever wall.
        let far = |c: &Corner| (c.x - on.x).hypot(c.y - on.y);
        let turret = self.lines.iter().flatten().filter(|l| l.kind.wall_line()).flat_map(|l| l.corners.iter().map(move |c| (l, c))).filter(|(_, c)| far(c) < TURRET_R).min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        let Some((l, c)) = turret else { return on };
        // A corner along a wall: the middle of its inside, between the
        // wall's two ways there (no angle worked out). Where a wall's end
        // sits on another wall: that wall's inside (else as it was) - or,
        // the wall that ends there standing on that inside, the wider of
        // the two corners beside it, down its middle.
        let (a, b) = (at_s(&l.samples, (c.s - c.swing - 1.0).max(0.0)).normal(), at_s(&l.samples, (c.s + c.swing + 1.0).min(l.len)).normal());
        let (mx, my) = (a.0 + b.0, a.1 + b.1);
        let m = mx.hypot(my);
        let onto = |end: End| {
            let End::Line(j) = end else { return None };
            let o = self.lines.get(j as usize)?.as_ref()?;
            let q = o.samples.iter().filter(|q| q.s >= 0.0 && q.s <= o.len).min_by(|a, b| (a.x - c.x).hypot(a.y - c.y).total_cmp(&(b.x - c.x).hypot(b.y - c.y)))?;
            let (ix, iy) = (-q.normal().0 * o.outside, -q.normal().1 * o.outside);
            // (The way this wall leaves the join.)
            let e = at_s(&l.samples, c.s);
            let (vx, vy) = if c.s == 0.0 { (e.tx, e.ty) } else { (-e.tx, -e.ty) };
            if vx * ix + vy * iy < 0.3 {
                return Some((ix, iy));
            }
            let turn = if vx * q.tx + vy * q.ty <= 0.0 { 1.0 } else { -1.0 };
            let (bx, by) = (vx + q.tx * turn, vy + q.ty * turn);
            let b = bx.hypot(by).max(1e-6);
            Some((bx / b, by / b))
        };
        let (dx, dy) = if c.swing > 0.0 && m > 0.2 {
            (-mx / m * l.outside, -my / m * l.outside)
        } else {
            onto(l.ends[if c.s == 0.0 { 0 } else { 1 }]).unwrap_or((on.dx, on.dy))
        };
        Pose { x: c.x.floor() + 0.5, y: c.y.floor() + 0.5, dx, dy, ..on }
    }

    /// Takes line `id`'s pixels under `pose` - and any stair reaching under
    /// it - out of their sections, for a gatehouse or tower to stand there
    /// (a section left with none goes).
    pub(super) fn cut_wall(&mut self, id: u16, pose: &Pose) {
        // A stair where it goes is taken out with the wall under it.
        let mut stair_px: std::collections::HashSet<(u16, u16)> = Default::default();
        if let Some(l) = self.lines[id as usize].as_mut() {
            let mut kept = Vec::new();
            for &st in &l.stairs {
                let px: Vec<(u16, u16)> = stair_pixels(&l.samples, st, -l.outside, WALL_WIDTH, l.rise(st)).into_iter().map(|(x, y, _)| (x, y)).collect();
                if px.iter().any(|&(x, y)| pose.contains(x as f32 + 0.5, y as f32 + 0.5, 1.0)) {
                    stair_px.extend(px);
                } else {
                    kept.push(st);
                }
            }
            l.flights.retain(|f| kept.contains(&f.0));
            l.stairs = kept;
        }
        // (Ramparts whose stair that was go with it.)
        let gone: Vec<u16> = self.lines[id as usize].as_ref().map_or(Vec::new(), |l| l.ramparts.iter().filter(|r| !l.stairs.contains(&r.1)).map(|r| r.0).collect());
        for r in gone {
            let _ = self.demolish(r);
        }
        self.cut_line(id, &|x, y| pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0) || stair_px.contains(&(x, y)));
    }

    /// Takes the pixels `cut` picks out of line `id`'s sections, open ground
    /// again; a section left with none is pulled down.
    fn cut_line(&mut self, id: u16, cut: &dyn Fn(u16, u16) -> bool) {
        let sections = self.lines[id as usize].as_ref().map_or(Vec::new(), |l| l.sections.clone());
        for i in sections {
            let Some(b) = self.buildings[i as usize].as_mut() else { continue };
            let Some(piece) = b.line.as_mut() else { continue };
            type Px4 = (u16, u16, u8, u8);
            let (inside, rest): (Vec<Px4>, Vec<Px4>) = piece.px.iter().copied().partition(|&(x, y, ..)| cut(x, y));
            if inside.is_empty() {
                continue;
            }
            for &(x, y, ..) in &inside {
                let k = self.world.idx(x as usize, y as usize);
                self.world.cover[k] = C_NONE;
                self.world.touch(x as usize, y as usize);
            }
            piece.px = rest;
            if piece.px.is_empty() {
                let at = (inside[0].0 as f32 + 0.5, inside[0].1 as f32 + 0.5);
                // (The section is gone; it has no pixels left to be found by.)
                b.line = Some(Box::new(Piece { line: id, px: inside.clone() }));
                let _ = self.bulldoze(at.0, at.1);
            }
        }
    }

    /// Where a gatehouse cut in at `(x, y)` would stand: on which wall, how far
    /// along it, and its pose - or why it cannot.
    pub fn gate_at(&self, x: f32, y: f32) -> Result<(u16, f32, Pose), &'static str> {
        let section = (0..self.buildings.len() as u16)
            .find(|&i| self.buildings[i as usize].as_ref().is_some_and(|b| b.kind().wall_line() && b.line.as_ref().is_some_and(|p| (-3..=3).any(|dy| (-3..=3).any(|dx| p.holds(x as i32 + dx, y as i32 + dy))))))
            .ok_or("PUT A GATEHOUSE ON A WALL")?;
        let id = self.line_of(section).ok_or("PUT A GATEHOUSE ON A WALL")?;
        let l = self.lines[id as usize].as_ref().ok_or("PUT A GATEHOUSE ON A WALL")?;
        let p = *l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len).min_by(|a, b| (a.x - x).hypot(a.y - y).total_cmp(&(b.x - x).hypot(b.y - y))).ok_or("PUT A GATEHOUSE ON A WALL")?;
        let keep = GATEHOUSE_LEN / 2.0 + 4.0;
        if p.s < keep || p.s > l.len - keep {
            return Err("TOO NEAR THE END OF THE WALL");
        }
        if l.gate_s.iter().any(|&g| (g - p.s).abs() < GATEHOUSE_LEN + 4.0) {
            return Err("THERE IS A GATEHOUSE THERE ALREADY");
        }
        let (nx, ny) = p.normal();
        let pose = Pose { mirror: false, span: 0, kind: Kind::Gate, x: p.x, y: p.y, dx: nx * l.outside, dy: ny * l.outside };
        // Nothing but the wall under it.
        let mut clear = true;
        pose.pixels(0.0, |x, y, _, _| {
            let c = self.world.cover[self.world.idx(x as usize, y as usize)];
            clear &= c < C_BUILDING || laid(c) || c == M_SITE || c == M_TRENCH;
        });
        if !clear {
            return Err("SOMETHING IS IN THE WAY");
        }
        Ok((id, p.s, pose))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::hash2;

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

    /// A wall through three points, at every turn from 10 to 170 degrees
    /// either way, on long legs and short: its samples run on without a
    /// break, someone on its top moves no further than they walk, and the
    /// band is solid - every pixel within a little under half its width of
    /// the middle is laid, round the outside of a corner too. A turn past
    /// 60 degrees is a corner; a gentle one on long legs is rounded, on legs
    /// too short to round it a corner again.
    #[test]
    fn a_path_is_whole_round_every_turn() {
        for leg in [70.0f32, 8.0] {
            for k in 1..=17 {
                for sign in [1.0f32, -1.0] {
                    let a = (k as f32 * 10.0).to_radians() * sign;
                    let pts = [(200.0 - leg, 200.0), (200.0, 200.0), (200.0 + a.cos() * leg, 200.0 + a.sin() * leg)];
                    let (sm, corners) = path(&pts, 0.5);
                    assert_eq!(corners.len(), (k > 6 || leg < 20.0 && k >= 4) as usize, "a corner or a bend at {} degrees on legs of {leg}", k * 10);
                    assert_eq!(((sm[0].x, sm[0].y), (sm[sm.len() - 1].x, sm[sm.len() - 1].y)), (pts[0], pts[2]), "from end to end");
                    for w in sm.windows(2) {
                        assert!(w[1].s > w[0].s && w[1].s - w[0].s < 0.51 && (w[1].x - w[0].x).hypot(w[1].y - w[0].y) < 0.51, "samples run on at {} degrees", k * 10);
                        for d in [-6.0f32, 6.0] {
                            let (p, q) = ((w[0].x + w[0].normal().0 * d, w[0].y + w[0].normal().1 * d), (w[1].x + w[1].normal().0 * d, w[1].y + w[1].normal().1 * d));
                            assert!((p.0 - q.0).hypot(p.1 - q.1) <= (w[1].s - w[0].s) * 2.0 + 0.01, "a step on the top no longer than the way along at {} degrees, legs {leg}: {:.2} for {:.2}", k * 10, (p.0 - q.0).hypot(p.1 - q.1), w[1].s - w[0].s);
                        }
                    }
                    let set: std::collections::HashSet<(u16, u16)> = raster(&sm, WALL_WIDTH).iter().map(|p| (p.x, p.y)).collect();
                    let r = WALL_WIDTH / 2.0 - 1.2;
                    // (Its ends are cut square: not what lies past them.)
                    let len = sm[sm.len() - 1].s;
                    for p in sm.iter().filter(|p| p.s >= 8.0 && p.s <= len - 8.0) {
                        for dy in -7..=7 {
                            for dx in -7..=7 {
                                let (x, y) = ((p.x + dx as f32).floor(), (p.y + dy as f32).floor());
                                if (x + 0.5 - p.x).hypot(y + 0.5 - p.y) <= r {
                                    assert!(set.contains(&(x as u16, y as u16)), "a hole in the band at {x},{y}: {} degrees, legs {leg}", k * 10);
                                }
                            }
                        }
                    }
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
