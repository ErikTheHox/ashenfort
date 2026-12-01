//! The tide (the owner, 2026-11-29: the dead should "swarm the walls like a
//! flow of water", "walk close then engage the entire defense system at the
//! same time like a tidal wave" - `dokumentation/horde-plan.md`): the land
//! round the town given a height, which the dead run down as water does.
//!
//! The height of a cell is how far one of the dead has to go from it to be
//! *in the town*: on the ground about its buildings' doors (TIDE_TOWN
//! round them and round the lines between neighbours), or on the ground
//! behind its works - what the walls
//! and gatehouses shut off from the land outside (`Tide::side`). A wall that shuts the town off is the dam: the ground at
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
//!   that shuts nothing off hardly counts in the height (TIDE_FREE), so
//!   it is climbed where it lies across the straight way to the town, and
//!   passed by where it does not.
//!
//! Beside the height, how far each cell is from the nearest of the town -
//! a standing work, or a building's door (`Tide::near_at`): where a raid
//! halts to gather, and what the horn's delays are worked out from
//! (`Game::keep_musters`).
//!
//! Made over a window round the town when its buildings change, on the
//! fields' threads, and put in force at a set tick as every field is
//! (`Game::keep_tide`). Not saved: made again when the dead next come.

use super::building::Kind;
use super::nav::{Field, FieldWork};
use super::*;

/// On which side of the town's works a place lies (`Tide::side`).
pub const OUTSIDE: u8 = 0;
pub const INSIDE: u8 = 1;
pub const ON_WORKS: u8 = 2;

pub struct Tide {
    /// The way down the height, cell by cell, over the window: DIR_GOAL in
    /// the town, DIR_NONE where no way leads to it. (The height itself is
    /// not kept: only the ways it gives.)
    pub way: Field,
    /// The straight way to the nearest of what the height leads to - the
    /// face of a wall that shuts the town off, the town's own ground - as
    /// a step of length 127; nought there, or with none (`aim_at`).
    aim: Vec<[i8; 2]>,
    /// Pixels to the nearest of the town: a standing work, or a
    /// building's door; u16::MAX with neither.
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

    /// How far a pixel is from the nearest of the town - a standing work or
    /// a building's door - in pixels: None outside the window, or with none.
    pub fn near_at(&self, x: f32, y: f32) -> Option<f32> {
        self.cell(x, y).map(|k| self.near[k]).filter(|&d| d != u16::MAX).map(|d| d as f32)
    }

    /// As `near_at`, and beyond the window too: there as far as the
    /// window's nearest cell is from the town, and the way to that cell
    /// more - so a raid still far out knows how far it has to go
    /// (`Game::keep_musters`: its column opens as it comes near). None with
    /// no town to go to.
    pub fn far_from(&self, x: f32, y: f32) -> Option<f32> {
        let (f, c) = (&self.way, CELL as f32);
        let (lo, hi) = ((f.x0 as f32 * c, f.y0 as f32 * c), ((f.x0 + f.w) as f32 * c - 1.0, (f.y0 + f.h) as f32 * c - 1.0));
        let (ix, iy) = (x.clamp(lo.0, hi.0.max(lo.0)), y.clamp(lo.1, hi.1.max(lo.1)));
        let (dx, dy) = (x - ix, y - iy);
        self.near_at(ix, iy).map(|d| d + (dx * dx + dy * dy).sqrt())
    }

    /// The straight way from a pixel to the nearest of what the height
    /// leads to, as a unit step: what one of the dead charges along on
    /// open ground, where its way down the height goes that way too
    /// (`Game::step_skeleton`). The height's own ways are steps from cell
    /// to cell, eight of them, and run together into lines before every
    /// corner and bump of the town's edge; the straight way does not.
    /// None outside the window, in the town, up on its works, or with no
    /// town to go to.
    pub fn aim_at(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let k = self.cell(x, y).filter(|&k| self.side[k] == OUTSIDE)?;
        let (ax, ay) = (self.aim[k][0] as f32, self.aim[k][1] as f32);
        let l = (ax * ax + ay * ay).sqrt();
        (l > 1.0).then(|| (ax / l, ay / l))
    }

    /// The side of the town's works a pixel lies on: INSIDE on the ground
    /// they shut off from the land outside, ON_WORKS on a wall's or a
    /// gatehouse's own ground (standing or not), else OUTSIDE - as
    /// everything beyond the window is.
    pub fn side(&self, x: f32, y: f32) -> u8 {
        self.cell(x, y).map_or(OUTSIDE, |k| self.side[k])
    }
}

/// What a tide is made from, taken from the game as it stands
/// (`Game::tide_ask`): handed to another thread, which makes it (`make`).
pub struct TideAsk {
    /// The window: its corner and size, in cells.
    at: (usize, usize, usize, usize),
    /// The dead's costs over it (`Nav::dead_costs_in`), and the wide berth
    /// they keep from rock and water on the march (`Nav::wide_in`), which
    /// fades by the town.
    cost: Vec<u8>,
    wide: Vec<u8>,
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
        // it only from as near as that. Any other standing wall hardly
        // counts (TIDE_FREE): the way to the town goes straight on over it,
        // and round its end only from a few steps off - a mindless charge,
        // the owner's "stupid charge against the walls"; dear, as on the
        // way to the hall, the whole raid walked round it. A section down
        // or not yet up is open ground.
        // (From the works and the doors alike: where no wall stands before
        // the town its first houses are what a raid halts short of. Short
        // of the works alone, the wings of a front broader than the wall
        // walked on into the town while its middle waited for the horn.)
        let near: Vec<u16> = nearest(self.works.iter().chain(&self.doors).copied(), w, h).into_iter().map(|v| if v == NOWHERE { u16::MAX } else { px(v).min(u16::MAX as f32 - 1.0) as u16 }).collect();
        let mut cost = self.cost;
        // The wide berth from rock and water, fading by the town: whole
        // beyond WIDE_FADE_OUT of its works and doors, none within
        // WIDE_FADE_IN - so close to the town they go for the stretch of
        // wall they come to, rock beside it or not (the owner, 2026-12-01).
        for k in 0..n {
            if self.wide[k] > 0 && cost[k] != 0 {
                let f = ((near[k] as f32 - WIDE_FADE_IN) / (WIDE_FADE_OUT - WIDE_FADE_IN)).clamp(0.0, 1.0);
                cost[k] = (cost[k] as u32 + (self.wide[k] as f32 * f).round() as u32).min(COST_CLIMB - 1) as u8;
            }
        }
        for &k in &self.ring {
            let k = k as usize;
            cost[k] = match (standing[k], cost[k]) {
                (true, _) if shuts(k) => 0,
                (true, _) => TIDE_FREE,
                (false, 0) => 0,
                (false, c) if c == COST_STONE as u8 => c,
                (false, _) => plain,
            };
        }
        // The town: the ground behind the works, and before them the ground
        // about its buildings' doors - within TIDE_TOWN of them, and of the
        // straight lines between doors no further apart than TIDE_CLOSE: a
        // row of houses has one even edge, as a wall has. (Each door alone
        // a goal, or a round of ground about each, every way ran together
        // into one line before it: a raid came on in as many files as the
        // town had houses.)
        let open_doors: Vec<(i32, i32)> = self.doors.iter().filter(|&&k| side[k as usize] == OUTSIDE).map(|&k| ((k as usize % w) as i32, (k as usize / w) as i32)).collect();
        let close = (TIDE_CLOSE / CELL as f32) as i32;
        let mut by_square: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
        for (i, &(x, y)) in open_doors.iter().enumerate() {
            by_square.entry((x / close, y / close)).or_default().push(i);
        }
        let mut lines: Vec<u32> = Vec::new();
        for (i, &(ax, ay)) in open_doors.iter().enumerate() {
            lines.push((ay * w as i32 + ax) as u32);
            for (sx, sy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (ax / close + dx, ay / close + dy))) {
                for &j in by_square.get(&(sx, sy)).into_iter().flatten().filter(|&&j| j > i) {
                    let (dx, dy) = (open_doors[j].0 - ax, open_doors[j].1 - ay);
                    let steps = dx.abs().max(dy.abs());
                    if dx * dx + dy * dy <= close * close {
                        lines.extend((1..=steps).map(|t| ((ay + dy * t / steps) * w as i32 + ax + dx * t / steps) as u32));
                    }
                }
            }
        }
        let about = nearest(lines.iter().copied(), w, h);
        let mut town: Vec<bool> = (0..n).map(|k| behind[k] || side[k] == OUTSIDE && cost[k] != 0 && px(about[k]) <= TIDE_TOWN).collect();
        drop((about, lines));
        let mut work = FieldWork::seeded(&cost, self.at, (0..n).filter(|&k| town[k]));
        work.work_to((TIDE_WALL * 50.0) as u32);
        for k in (0..n).filter(|&k| side[k] == OUTSIDE && cost[k] != 0) {
            let (x, y) = (k % w, k / w);
            // (East, south, west, north: `nav::DIRS`.)
            let foot = [(x + 1 < w, k + 1, 0u8), (y + 1 < h, k + w, 2), (x > 0, k.wrapping_sub(1), 4), (y > 0, k.wrapping_sub(w), 6)];
            if let Some(&(_, _, dir)) = foot.iter().find(|&&(ok, j, _)| ok && shuts(j)) {
                work.goal_from_here(k, dir);
                town[k] = true;
            }
        }
        work.work(usize::MAX);
        let mut way = work.field();
        drop(work);
        // (Up on a wall that shuts the town off: on over it.)
        for k in (0..n).filter(|&k| shuts(k)) {
            way.dir[k] = over_way.dir[k];
        }
        // The straight way to the nearest of all that: the town's ground,
        // and the foot of the walls that shut it off.
        let aim = nearest((0..n as u32).filter(|&k| town[k as usize]), w, h)
            .into_iter()
            .map(|v| {
                let l = ((v[0] as f32).powi(2) + (v[1] as f32).powi(2)).sqrt();
                if v == NOWHERE || l == 0.0 { [0, 0] } else { [(v[0] as f32 / l * 127.0) as i8, (v[1] as f32 / l * 127.0) as i8] }
            })
            .collect();
        Tide { way, aim, near, side, mark: self.mark }
    }
}

/// No seed at all (`nearest`).
const NOWHERE: [i16; 2] = [i16::MAX, i16::MAX];

/// How long such a step is, in pixels (f32::MAX for NOWHERE).
fn px(v: [i16; 2]) -> f32 {
    if v == NOWHERE { f32::MAX } else { ((v[0] as f32).powi(2) + (v[1] as f32).powi(2)).sqrt() * CELL as f32 }
}

/// For each cell of a `w` by `h` grid, the step to the nearest of `seeds`
/// as the crow flies, in cells across and down; NOWHERE with no seeds. (By
/// handing the nearest on from neighbour to neighbour, down the grid and
/// up it again, each row both ways: all but exact, and whole numbers - the
/// same on every machine.)
fn nearest(seeds: impl Iterator<Item = u32>, w: usize, h: usize) -> Vec<[i16; 2]> {
    let mut v = vec![NOWHERE; w * h];
    for k in seeds {
        v[k as usize] = [0, 0];
    }
    let len = |a: [i16; 2]| if a == NOWHERE { i64::MAX } else { a[0] as i64 * a[0] as i64 + a[1] as i64 * a[1] as i64 };
    // (Cell `j` lies (dx, dy) from cell `k`: its nearest is that much
    // further from `k`.)
    let pass = |v: &mut [[i16; 2]], k: usize, j: usize, dx: i16, dy: i16| {
        if v[j] != NOWHERE {
            let c = [v[j][0] + dx, v[j][1] + dy];
            if len(c) < len(v[k]) {
                v[k] = c;
            }
        }
    };
    for back in [false, true] {
        for row in 0..h {
            let y = if back { h - 1 - row } else { row };
            // (The row before this one, as the sweep goes.)
            let (other, dy) = if back { (y + 1 < h, 1i16) } else { (y > 0, -1i16) };
            let above = |k: usize| if back { k + w } else { k - w };
            for x in 0..w {
                let k = y * w + x;
                if other {
                    pass(&mut v, k, above(k), 0, dy);
                    if x > 0 {
                        pass(&mut v, k, above(k) - 1, -1, dy);
                    }
                    if x + 1 < w {
                        pass(&mut v, k, above(k) + 1, 1, dy);
                    }
                }
                if x > 0 {
                    pass(&mut v, k, k - 1, -1, 0);
                }
            }
            for x in (0..w.saturating_sub(1)).rev() {
                let k = y * w + x;
                pass(&mut v, k, k + 1, 1, 0);
            }
        }
    }
    v
}

/// Where the town's soldiers stand, for the dead's slight pull toward them
/// (the owner, 2026-11-29: "aim for large concentrations of military
/// might", but "just a slight pull"): how many are out in each square of
/// MIGHT_SQUARE px over the tide's window, smoothed over some 100 px. Made
/// anew every MIGHT_TICKS (`Game::step_dead`).
pub struct Might {
    at: (f32, f32),
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Might {
    /// From where each of them stands.
    pub fn of(tide: &Tide, soldiers: impl Iterator<Item = (f32, f32)>) -> Might {
        let (f, c) = (&tide.way, CELL as f32);
        let at = (f.x0 as f32 * c, f.y0 as f32 * c);
        let (w, h) = (((f.w as f32 * c) / MIGHT_SQUARE).ceil() as usize + 1, ((f.h as f32 * c) / MIGHT_SQUARE).ceil() as usize + 1);
        let mut v = vec![0.0f32; w * h];
        for (x, y) in soldiers {
            let (sx, sy) = (((x - at.0) / MIGHT_SQUARE).floor(), ((y - at.1) / MIGHT_SQUARE).floor());
            if sx >= 0.0 && sy >= 0.0 && (sx as usize) < w && (sy as usize) < h {
                v[sy as usize * w + sx as usize] += 1.0;
            }
        }
        // (Four times over its neighbours, along the rows and down them:
        // each counts for four squares round, thinning outward.)
        let mut next = vec![0.0f32; w * h];
        for _ in 0..4 {
            for y in 0..h {
                for x in 0..w {
                    next[y * w + x] = (v[y * w + x.saturating_sub(1)] + v[y * w + x] + v[y * w + (x + 1).min(w - 1)]) / 3.0;
                }
            }
            for y in 0..h {
                for x in 0..w {
                    v[y * w + x] = (next[y.saturating_sub(1) * w + x] + next[y * w + x] + next[(y + 1).min(h - 1) * w + x]) / 3.0;
                }
            }
        }
        Might { at, w, h, v }
    }

    /// From a pixel, the way toward where more of them stand, as a unit
    /// step, and how hard it draws - 0 to 1, half with MIGHT_HALF more of
    /// them a square that way. None beyond the window, or with none near.
    pub fn pull_at(&self, x: f32, y: f32) -> Option<((f32, f32), f32)> {
        let (sx, sy) = (((x - self.at.0) / MIGHT_SQUARE).floor(), ((y - self.at.1) / MIGHT_SQUARE).floor());
        if sx < 1.0 || sy < 1.0 || sx as usize + 1 >= self.w || sy as usize + 1 >= self.h {
            return None;
        }
        let k = sy as usize * self.w + sx as usize;
        let (gx, gy) = ((self.v[k + 1] - self.v[k - 1]) / 2.0, (self.v[k + self.w] - self.v[k - self.w]) / 2.0);
        let m = (gx * gx + gy * gy).sqrt();
        (m > 1.0e-4).then(|| ((gx / m, gy / m), m / (m + MIGHT_HALF)))
    }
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
        let (cost, wide) = (self.nav.dead_costs_in(at), self.nav.wide_in(at));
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
                // (A tower or a ballista: one of the works a raid halts
                // short of - no door of the town's: no skeleton harms one,
                // `dead::skeleton_proof`, the owner, 2026-11-30. A prize as
                // good as any house from 2026-11-29 till then.)
                if b.built {
                    cells_of(b, &mut works);
                }
            } else if b.built && dead::prize(kind) && let Some(k) = cell(b.door.0 as i32, b.door.1 as i32) {
                doors.push(k);
            }
        }
        Some(TideAsk { at, cost, wide, ring, standing, works, doors, mark })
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
            (self.tide, self.tide_job, self.might) = (None, None, None);
            return;
        }
        if let Some(job) = self.tide_job.as_ref().filter(|j| tick >= j.install_at) {
            // (Not ready yet in the window: next tick. Never coming - its
            // maker gone - it is asked for again.)
            match if self.never_wait { job.rx.try_recv() } else { job.rx.recv().map_err(|_| std::sync::mpsc::TryRecvError::Disconnected) } {
                Ok(tide) => (self.tide, self.tide_job) = (Some(tide), None),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.tide_job = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        // (And where the soldiers stand, for the pull toward them: those
        // out of doors or up on the works, and the villagers up on the
        // towers.)
        if tick.is_multiple_of(MIGHT_TICKS) || self.might.is_none() {
            self.might = self.tide.as_ref().map(|t| {
                let up = self.npcs.iter().filter(|n| self.tower_up.contains(&n.id)).map(|n| (n.x, n.y));
                Might::of(t, self.soldiers.iter().filter(|m| m.visible()).map(|m| (m.x, m.y)).chain(up))
            });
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
