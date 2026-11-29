//! The tide (the owner, 2026-11-29: the dead should "swarm the walls like a
//! flow of water", "walk close then engage the entire defense system at the
//! same time like a tidal wave" - `dokumentation/horde-plan.md`): the land
//! round the town given a height, which the dead run down as water does.
//!
//! The height of a cell is how far one of the dead has to go from it to be
//! *in the town*: at one of its buildings' doors, or on the ground behind
//! its works - what the walls and gatehouses shut off from the land outside
//! (`Tide::side`). A wall that shuts the town off is the dam: the ground at
//! its foot is as high as the wall takes to climb (TIDE_WALL), all along
//! it, and a standing gatehouse is no lower than the wall it stands in (the
//! owner: "just another stretch of the wall"). So:
//!
//! - before a wall with the town behind it every cell's way down leads
//!   straight to the nearest of the wall's face - the whole face is the
//!   goal, not one spot of it - and there over it, at a crawl;
//! - where a section is down, or was never built, the ground behind is low
//!   and near, and those within TIDE_WALL of the hole go through it, the
//!   rest over the wall where they stand;
//! - with no wall between them and the town they go straight for it, and
//!   for no wall off to the side (the owner: "if there is a straight line
//!   to town, enemies should not go out of their way to hit it"): a wall
//!   that shuts nothing off is only dear to cross, as it is on the way to
//!   the hall, and is crossed where it lies across the straight way.
//!
//! Beside the height, how far each cell is from the nearest standing work
//! (`Tide::near_at`): where a raid halts to gather, and what the horn's
//! delays are worked out from (`Game::keep_musters`).
//!
//! Made over a window round the town when its buildings change, on the
//! fields' threads, and put in force at a set tick as every field is
//! (`Game::keep_tide`). Not saved: made again when the dead next come.

use super::building::Kind;
use super::nav::{Field, FieldWork};
use super::*;

/// The height's unit: so many of the field's own (50 a pixel of open
/// ground) to one, to fit a `u16` - 6.25 a pixel.
const HEIGHT_UNIT: u32 = 8;

/// On which side of the town's works a place lies (`Tide::side`).
pub const OUTSIDE: u8 = 0;
pub const INSIDE: u8 = 1;
pub const ON_WORKS: u8 = 2;

pub struct Tide {
    /// The way down, cell by cell, over the window: DIR_GOAL in the town.
    pub way: Field,
    /// The height (HEIGHT_UNIT); u16::MAX where no way leads to the town.
    height: Vec<u16>,
    /// Pixels to the nearest standing work - or, with no works, to the
    /// nearest of the town's buildings; u16::MAX with neither.
    near: Vec<u16>,
    /// OUTSIDE, INSIDE or ON_WORKS.
    side: Vec<u8>,
    /// The buildings' mark it was made for (`Game::tide_mark`).
    pub mark: u64,
}

impl Tide {
    /// The window's cell under a pixel, if it lies in the window.
    fn cell(&self, x: f32, y: f32) -> Option<usize> {
        let f = &self.way;
        let (cx, cy) = ((x / CELL as f32).floor() as i64 - f.x0 as i64, (y / CELL as f32).floor() as i64 - f.y0 as i64);
        (cx >= 0 && cy >= 0 && cx < f.w as i64 && cy < f.h as i64).then(|| cy as usize * f.w + cx as usize)
    }

    /// Whether the window holds this pixel.
    pub fn covers(&self, x: f32, y: f32) -> bool {
        self.cell(x, y).is_some()
    }

    /// How far a pixel is from the nearest standing work (or building, with
    /// no works), in pixels: None outside the window, or with none.
    pub fn near_at(&self, x: f32, y: f32) -> Option<f32> {
        self.cell(x, y).map(|k| self.near[k]).filter(|&d| d != u16::MAX).map(|d| d as f32)
    }

    /// The side of the town's works a pixel lies on: INSIDE on the ground
    /// they shut off from the land outside, ON_WORKS on a wall's or a
    /// gatehouse's own ground (standing or not), else OUTSIDE - as
    /// everything beyond the window is.
    pub fn side(&self, x: f32, y: f32) -> u8 {
        self.cell(x, y).map_or(OUTSIDE, |k| self.side[k])
    }

    /// The height of cell (cx, cy) of the map, in pixels of open ground
    /// walked: None outside the window, or where no way leads to the town.
    pub fn height_at(&self, cx: i32, cy: i32) -> Option<f32> {
        let f = &self.way;
        let (lx, ly) = (cx - f.x0 as i32, cy - f.y0 as i32);
        if lx < 0 || ly < 0 || lx >= f.w as i32 || ly >= f.h as i32 {
            return None;
        }
        Some(self.height[ly as usize * f.w + lx as usize]).filter(|&h| h != u16::MAX).map(|h| h as f32 * HEIGHT_UNIT as f32 / 50.0)
    }
}

/// What a tide is made from, taken from the game as it stands
/// (`Game::tide_ask`): handed to another thread, which makes it (`make`).
pub struct TideAsk {
    /// The window: its corner and size, in cells.
    at: (usize, usize, usize, usize),
    /// The dead's costs over it (`Nav::dead_costs_in`).
    cost: Vec<u8>,
    /// The cells of the window - row by row - that walls and gatehouses
    /// lie on, standing or not: what shuts the town off.
    ring: Vec<u32>,
    /// Those of them that stand.
    standing: Vec<u32>,
    /// Those of the standing works: walls, gatehouses, towers, ballistas.
    works: Vec<u32>,
    /// And those before the doors of the town's buildings.
    doors: Vec<u32>,
    mark: u64,
}

impl TideAsk {
    pub fn make(self) -> Tide {
        let (_, _, w, h) = self.at;
        let n = w * h;
        let mut side = vec![OUTSIDE; n];
        for &k in &self.ring {
            side[k as usize] = ON_WORKS;
        }
        // The land outside: what can be walked to from the window's edge
        // without crossing a wall or a gatehouse (step by step, never
        // aslant: a wall is not slipped through at a corner).
        let open = |k: usize, side: &[u8]| self.cost[k] != 0 && side[k] != ON_WORKS;
        let mut out = vec![false; n];
        let mut queue: Vec<u32> = Vec::new();
        let edge = (0..w).flat_map(|x| [x, (h - 1) * w + x]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1]));
        for k in edge {
            if open(k, &side) && !out[k] {
                out[k] = true;
                queue.push(k as u32);
            }
        }
        while let Some(k) = queue.pop() {
            let (k, x, y) = (k as usize, k as usize % w, k as usize / w);
            for (ok, j) in [(x > 0, k.wrapping_sub(1)), (x + 1 < w, k + 1), (y > 0, k.wrapping_sub(w)), (y + 1 < h, k + w)] {
                if ok && !out[j] && open(j, &side) {
                    out[j] = true;
                    queue.push(j as u32);
                }
            }
        }
        // Behind the works: the open ground that cannot.
        for k in 0..n {
            if !out[k] && open(k, &side) {
                side[k] = INSIDE;
            }
        }
        // (And what is shut beside it - a house's edge, a yard's fence: one
        // of the living stands on such a cell as often as not. Twice over.)
        for _ in 0..2 {
            let was = side.clone();
            for y in 1..h.saturating_sub(1) {
                for x in 1..w - 1 {
                    let k = y * w + x;
                    if self.cost[k] == 0 && was[k] == OUTSIDE && [k - 1, k + 1, k - w, k + w, k - w - 1, k - w + 1, k + w - 1, k + w + 1].into_iter().any(|j| was[j] == INSIDE) {
                        side[k] = INSIDE;
                    }
                }
            }
        }
        // Over the standing works, the way to the nearest ground behind
        // them - and which of them shut the town off: those with such
        // ground within TIDE_THICK. (A wall that stands free, or runs out
        // from the town, shuts nothing off.)
        let mut standing = vec![false; n];
        for &k in &self.standing {
            standing[k as usize] = true;
        }
        let behind: Vec<bool> = (0..n).map(|k| side[k] == INSIDE && self.cost[k] != 0).collect();
        let plain = COST_GRASS as u8;
        let across: Vec<u8> = (0..n).map(|k| if standing[k] || behind[k] { plain } else { 0 }).collect();
        let mut over = FieldWork::seeded(&across, self.at, (0..n).filter(|&k| behind[k]));
        over.work(usize::MAX);
        let (over_way, over_far) = (over.field(), over.heights());
        drop((over, across));
        let thick = (TIDE_THICK * 50.0) as u32;
        let shuts = |k: usize| standing[k] && over_far[k] <= thick;
        // The height. A wall that shuts the town off is not walked through:
        // the open ground at its foot is as high as the wall takes to climb
        // (TIDE_WALL of walking), all along it - so before it every way
        // leads straight to the nearest of its face, and round to a hole in
        // it only from as near as that. Any other standing wall is dear, as
        // to the way to the hall; a section down or not yet up, open ground.
        let mut cost = self.cost;
        for &k in &self.ring {
            let k = k as usize;
            cost[k] = match (standing[k], cost[k]) {
                (true, _) if shuts(k) => 0,
                (true, _) => COST_STONE as u8,
                (false, 0) => 0,
                (false, c) if c == COST_STONE as u8 => c,
                (false, _) => plain,
            };
        }
        let town = (0..n).filter(|&k| behind[k]).chain(self.doors.iter().map(|&k| k as usize));
        let mut work = FieldWork::seeded(&cost, self.at, town);
        work.work_to((TIDE_WALL * 50.0) as u32);
        for k in (0..n).filter(|&k| side[k] == OUTSIDE && cost[k] != 0) {
            let (x, y) = (k % w, k / w);
            // (East, south, west, north: `nav::DIRS`.)
            let foot = [(x + 1 < w, k + 1, 0u8), (y + 1 < h, k + w, 2), (x > 0, k.wrapping_sub(1), 4), (y > 0, k.wrapping_sub(w), 6)];
            if let Some(&(_, _, dir)) = foot.iter().find(|&&(ok, j, _)| ok && shuts(j)) {
                work.goal_from_here(k, dir);
            }
        }
        work.work(usize::MAX);
        let mut way = work.field();
        let mut height: Vec<u16> = work.heights().into_iter().map(|d| if d == u32::MAX { u16::MAX } else { (d / HEIGHT_UNIT).min(u16::MAX as u32 - 1) as u16 }).collect();
        drop(work);
        // (Up on a wall that shuts the town off: on over it.)
        for k in (0..n).filter(|&k| shuts(k)) {
            (way.dir[k], height[k]) = (over_way.dir[k], (over_far[k] / HEIGHT_UNIT) as u16);
        }
        let near = spread_out(if self.works.is_empty() { &self.doors } else { &self.works }, w, h);
        Tide { way, height, near, side, mark: self.mark }
    }
}

/// How far each cell of a `w` by `h` grid is from the nearest of `seeds`,
/// in pixels as the crow flies (within a fiftieth: two sweeps of steps
/// straight, aslant and a knight's move - 5, 7 and 11 for a cell's side);
/// u16::MAX with no seeds.
fn spread_out(seeds: &[u32], w: usize, h: usize) -> Vec<u16> {
    const FAR: u32 = u32::MAX / 2;
    let mut d = vec![FAR; w * h];
    for &k in seeds {
        d[k as usize] = 0;
    }
    if seeds.is_empty() {
        return vec![u16::MAX; w * h];
    }
    const STEPS: [(i32, i32, u32); 8] = [(-1, 0, 5), (0, -1, 5), (-1, -1, 7), (1, -1, 7), (-2, -1, 11), (2, -1, 11), (-1, -2, 11), (1, -2, 11)];
    for back in [false, true] {
        for k in 0..w * h {
            let k = if back { w * h - 1 - k } else { k };
            let (x, y) = ((k % w) as i32, (k / w) as i32);
            let mut best = d[k];
            for &(dx, dy, step) in &STEPS {
                let (nx, ny) = if back { (x - dx, y - dy) } else { (x + dx, y + dy) };
                if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                    best = best.min(d[ny as usize * w + nx as usize] + step);
                }
            }
            d[k] = best;
        }
    }
    d.into_iter().map(|v| (v * CELL as u32 / 5).min(u16::MAX as u32 - 1) as u16).collect()
}

/// The tide being made on another thread: the tick it is put in force,
/// and where it comes from.
pub(super) struct TideJob {
    pub install_at: u64,
    pub rx: std::sync::mpsc::Receiver<Tide>,
}

impl Game {
    /// A mark of all the tide is made from: every building's place, kind
    /// and whether it stands - a wall's section or a gatehouse by quarters
    /// of what is up. (Not whether it burns: one of the dead come to a door
    /// goes on from there by itself, `step_skeleton`.)
    fn tide_mark(&self) -> u64 {
        self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i, b))).fold(0xcbf2_9ce4_8422_2325u64, |h, (i, b)| {
            let up = if b.kind().laid() { (b.progress as u64 * 4 / b.kind().build_work().max(1) as u64).min(4) } else { 0 };
            let bits = (i as u64) ^ (b.kind() as u64) << 20 ^ (b.built as u64) << 28 ^ (b.broken as u64) << 29 ^ up << 30 ^ (b.pose.x.to_bits() as u64) << 33 ^ (b.pose.y.to_bits() as u64).rotate_left(11);
            (h ^ bits).wrapping_mul(0x100_0000_01B3)
        })
    }

    /// What the tide is made from, as the town stands: over a window round
    /// its buildings - those within TIDE_REACH of the hall - and
    /// TIDE_MARGIN more. None with no hall.
    fn tide_ask(&self, mark: u64) -> Option<TideAsk> {
        let (hx, hy) = self.hall.and_then(|h| self.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y))?;
        let within = |b: &&Building| (b.pose.x - hx).abs() <= TIDE_REACH && (b.pose.y - hy).abs() <= TIDE_REACH;
        let (mut x0, mut y0, mut x1, mut y1) = (hx, hy, hx, hy);
        for b in self.buildings.iter().flatten().filter(within) {
            (x0, y0, x1, y1) = (x0.min(b.pose.x), y0.min(b.pose.y), x1.max(b.pose.x), y1.max(b.pose.y));
        }
        let (c, n) = (CELL as f32, self.nav.n);
        let lo = |v: f32| (((v - TIDE_MARGIN) / c).floor().max(0.0) as usize).min(n - 1);
        let hi = |v: f32| (((v + TIDE_MARGIN) / c).ceil().max(0.0) as usize).min(n - 1);
        let (cx0, cy0, cx1, cy1) = (lo(x0), lo(y0), hi(x1), hi(y1));
        let at = (cx0, cy0, cx1 - cx0 + 1, cy1 - cy0 + 1);
        let (w, h) = (at.2, at.3);
        let cost = self.nav.dead_costs_in(at);
        // (The cell of the window under a pixel.)
        let cell = |x: i32, y: i32| {
            let (lx, ly) = (x.div_euclid(CELL as i32) - cx0 as i32, y.div_euclid(CELL as i32) - cy0 as i32);
            (lx >= 0 && ly >= 0 && lx < w as i32 && ly < h as i32).then(|| (ly as usize * w + lx as usize) as u32)
        };
        let (mut ring, mut standing, mut works, mut doors) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        // (Each cell once for a building: its pixels come row by row.)
        let cells_of = |b: &Building, out: &mut Vec<u32>| {
            let from = out.len();
            let mut add = |x: i32, y: i32| {
                if let Some(k) = cell(x, y).filter(|k| out[from..].last() != Some(k)) {
                    out.push(k);
                }
            };
            match b.line.as_deref() {
                Some(p) => p.px.iter().for_each(|&(x, y, ..)| add(x as i32, y as i32)),
                None => b.pose.pixels(0.0, |x, y, _, _| add(x, y)),
            }
            out[from..].sort_unstable();
            let mut kept = from;
            for k in from..out.len() {
                if kept == from || out[kept - 1] != out[k] {
                    out[kept] = out[k];
                    kept += 1;
                }
            }
            out.truncate(kept);
        };
        for b in self.buildings.iter().flatten().filter(within) {
            let kind = b.kind();
            if matches!(kind, Kind::StoneWall | Kind::Gate) {
                let from = ring.len();
                cells_of(b, &mut ring);
                if b.built {
                    works.extend_from_slice(&ring[from..]);
                    standing.extend_from_slice(&ring[from..]);
                }
            } else if kind.work() {
                if b.built {
                    cells_of(b, &mut works);
                }
            } else if b.built && dead::prize(kind) && let Some(k) = cell(b.door.0 as i32, b.door.1 as i32) {
                doors.push(k);
            }
        }
        Some(TideAsk { at, cost, ring, standing, works, doors, mark })
    }

    /// The tide kept while the dead are about: made anew - on another
    /// thread, no oftener than every TIDE_EVERY ticks - when the town's
    /// buildings are no longer those it was made for, and put in force
    /// TIDE_INSTALL ticks on (the game's window puts it in force when it
    /// is ready, `never_wait`; a test waits for it, so it comes out the
    /// same every time). Dropped when the last of the dead is gone.
    pub(super) fn keep_tide(&mut self) {
        let tick = self.clock.tick;
        if self.skeletons.is_empty() {
            (self.tide, self.tide_job) = (None, None);
            return;
        }
        if let Some(job) = self.tide_job.as_ref().filter(|j| tick >= j.install_at) {
            let got = if self.never_wait { job.rx.try_recv().ok() } else { job.rx.recv().ok() };
            if let Some(tide) = got {
                (self.tide, self.tide_job) = (Some(tide), None);
            } else if !self.never_wait {
                self.tide_job = None;
            }
        }
        if self.tide_job.is_some() || tick < self.tide_next || !tick.is_multiple_of(10) {
            return;
        }
        let mark = self.tide_mark();
        if self.tide.as_ref().is_some_and(|t| t.mark == mark) {
            return;
        }
        let Some(ask) = self.tide_ask(mark) else { return };
        let (tx, rx) = std::sync::mpsc::channel();
        // (In a browser there is one thread: made here and now.)
        #[cfg(not(target_arch = "wasm32"))]
        background().spawn(move || {
            let _ = tx.send(ask.make());
        });
        #[cfg(target_arch = "wasm32")]
        let _ = tx.send(ask.make());
        self.tide_job = Some(TideJob { install_at: tick + TIDE_INSTALL, rx });
        self.tide_next = tick + TIDE_EVERY;
    }

    /// The tide made here and now for the town as it stands, and put in
    /// force: for a test or a measure that will not wait for it.
    pub fn make_tide(&mut self) {
        let mark = self.tide_mark();
        (self.tide, self.tide_job) = (self.tide_ask(mark).map(TideAsk::make), None);
    }
}
