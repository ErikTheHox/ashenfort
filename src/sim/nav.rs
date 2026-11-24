//! Navigation: a coarse cost grid, flow fields toward shared destinations, and
//! path smoothing.
//!
//! Costs fall as ground wears, which is the feedback that turns foot traffic
//! into roads. Since 2026-11-20 people keep to the roads there are rather
//! than wear new straight ones: a cell's own wear counts in full (a road is
//! as cheap as it is worn; the blur over the cells four either way only
//! helps ground near a trail, so nearby trails still merge), worn ground is
//! five times as cheap as grass, wear off the roads builds at a quarter of
//! the rate, and packed road fades only slowly. Grid paths are replaced by
//! straight chords wherever the chord costs at most a little more. A bridge costs ten times
//! ordinary ground, so it is crossed only when the water must be.

use crate::config::*;
use crate::rng::hash2;
use crate::world::*;
use rayon::prelude::*;

pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
pub const DIR_GOAL: u8 = 8;
pub const DIR_NONE: u8 = 255;

#[derive(Default)]
pub struct Nav {
    /// Cells per side.
    pub n: usize,
    /// Cost of crossing each cell; 0 = blocked.
    pub cost: Vec<u8>,
    base: Vec<u8>,
    wear: Vec<u8>,
    /// The speed tests' switch (`PLAIN_ROUTE`): a way is traced into lists
    /// made anew for it, not into the thread's own kept between ways.
    pub plain: bool,
}

thread_local! {
    /// The cells of the way being traced and the cost run up along them
    /// (`Nav::route`): kept between ways, so tracing one asks for no memory.
    static TRACE: std::cell::RefCell<(Vec<(i32, i32)>, Vec<f32>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}

/// One cell's base cost (0 = blocked) and average wear.
fn scan_cell(world: &World, cx: usize, cy: usize) -> (u8, u8) {
    let (mut building, mut water, mut canopy, mut field, mut rough, mut wade, mut wear, mut bridge, mut road, mut yard, mut wall, mut climb) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let mut stone = 0u32;
    for y in cy * CELL..cy * CELL + CELL {
        let row = y * world.size + cx * CELL;
        for i in row..row + CELL {
            let (g, c) = (world.ground[i], world.cover[i]);
            // A gate is open to the living.
            if c == M_GATE {
                road += 1;
                continue;
            }
            if floor(c) {
                yard += 1;
                continue;
            }
            if c >= C_BUILDING {
                // Under a building the wear layer holds warmth, not traffic.
                building += 1;
                wall += is_wall(c) as u32;
                climb += ((is_wall(c) && c != M_GATE && !is_stone_wall(c)) || c == M_MOAT || c == M_TRENCH) as u32;
                stone += is_stone_wall(c) as u32;
                continue;
            }
            // A fence is a wall: no way, and so no road, goes through it.
            if c == C_FENCE {
                building += BLOCK_PIXELS;
                continue;
            }
            field += (is_field(c) || c == C_FIELD_FENCE) as u32;
            if is_bridge(c) {
                bridge += 1;
            } else if !passable(g) {
                water += 1;
            } else if g == G_DITCH {
                wade += 1;
            } else if is_laid(g) {
                road += 1;
            } else if is_rocky(g) || g == G_SAND || g == G_GRAVEL {
                rough += 1;
            }
            canopy += (world.canopy[i] != 0) as u32;
            wear += world.wear[i] as u32;
        }
    }
    let half = (CELL * CELL / 2) as u32;
    // (Where a wall meets rock or water, the two together shut the cell: a
    // wall's end leaves no gap against a mountain.)
    let base = if building >= BLOCK_PIXELS || water >= half || (wall > 0 && building + water >= BLOCK_PIXELS) {
        0
    } else if bridge > 0 {
        COST_BRIDGE
    } else if yard > 0 {
        COST_YARD
    } else if road * 4 >= CELL as u32 * CELL as u32 {
        COST_ROAD
    } else if wade >= half {
        COST_WADE
    } else if canopy >= half {
        COST_FOREST
    } else if field >= half {
        COST_FIELD
    } else if rough >= half {
        COST_ROUGH
    } else {
        COST_GRASS
    };
    // A cell shut by a wall or a moat (and not by rock or water) is marked
    // by a wear of 255 - a shut cell's wear is never read otherwise: the
    // dead climb it (`Nav::dead_costs`).
    if base == 0 && climb > 0 && stone == 0 && water < half && building - climb < BLOCK_PIXELS {
        return (0, CLIMB_MARK);
    }
    // Shut by a stone wall: the dead go by any other way, but where there is
    // none their way leads to the wall, for a giant to club it down.
    if base == 0 && stone > 0 && water < half && building - climb - stone < BLOCK_PIXELS {
        return (0, STONE_MARK);
    }
    (base as u8, (wear / (CELL * CELL) as u32) as u8)
}

/// The wear that marks a shut cell the dead may climb (a wall or a moat),
/// and one shut by a stone wall, which only a giant breaks.
const CLIMB_MARK: u8 = 255;
const STONE_MARK: u8 = 254;

fn cell_cost(base: &[u8], wear: &[u8], n: usize, cx: usize, cy: usize) -> u8 {
    let b = base[cy * n + cx];
    // Nothing makes a bridge cheaper to cross.
    if b == 0 || b == COST_BRIDGE as u8 || b == COST_YARD as u8 {
        return b;
    }
    // Wear is blurred over the cells four either way, weighted toward the
    // middle, so a trail pulls a parallel one onto it and they merge.
    let (mut sum, mut weight) = (0u32, 0u32);
    for dy in -4i32..=4 {
        for dx in -4i32..=4 {
            let (x, y) = (cx as i32 + dx, cy as i32 + dy);
            if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 {
                continue;
            }
            let j = y as usize * n + x as usize;
            if base[j] == 0 {
                continue;
            }
            let k = ((5 - dx.abs()) * (5 - dy.abs())) as u32;
            sum += wear[j] as u32 * k;
            weight += k;
        }
    }
    blurred_cost(base, wear, n, cx, cy, sum, weight)
}

/// `cell_cost` once the wear about the cell is added up (`sum` over `weight`).
fn blurred_cost(base: &[u8], wear: &[u8], n: usize, cx: usize, cy: usize, sum: u32, weight: u32) -> u8 {
    let b = base[cy * n + cx] as u32;
    // (A cell's own wear counts in full: a road is as cheap as it is worn,
    // and the grass beside it does not share in that - so a corner of the
    // road is not cut short. The blur only helps ground near a trail.)
    let own = wear[cy * n + cx] as u32;
    let w = own.max(sum / weight).min(WEAR_FULL_ROAD);
    let mut c = b - b.saturating_sub(COST_ROAD) * w / WEAR_FULL_ROAD;
    // A touch of fixed noise keeps paths from running ruler-straight
    // (rounded, so a road's low cost is not floored away).
    c = (c * (97 + hash2(cx as u32, cy as u32, 11) % 7) + 50) / 100;
    // Keep people from scraping along walls.
    let shut = |x: usize, y: usize| base[y * n + x] == 0;
    if (cx > 0 && shut(cx - 1, cy)) || (cx + 1 < n && shut(cx + 1, cy)) || (cy > 0 && shut(cx, cy - 1)) || (cy + 1 < n && shut(cx, cy + 1)) {
        c += 5;
    }
    c.clamp(1, 255) as u8
}

/// `cell_cost` of every cell of a block (x in `xs`, y in `ys`), row by row:
/// the same costs, the blur added up along the rows first and then down
/// them - 18 cells looked at for each, not 81.
fn block_costs(base: &[u8], wear: &[u8], n: usize, xs: std::ops::Range<usize>, ys: std::ops::Range<usize>) -> Vec<u8> {
    let w = xs.len();
    let (top, bottom) = (ys.start.saturating_sub(4), (ys.end + 4).min(n));
    // Each cell's wear and weight along its own row, four either way.
    let mut along = vec![(0u32, 0u32); (bottom - top) * w];
    for y in top..bottom {
        for x in xs.clone() {
            let (mut sum, mut weight) = (0, 0);
            for j in x.saturating_sub(4)..(x + 5).min(n) {
                if base[y * n + j] != 0 {
                    let k = 5 - j.abs_diff(x) as u32;
                    sum += wear[y * n + j] as u32 * k;
                    weight += k;
                }
            }
            along[(y - top) * w + x - xs.start] = (sum, weight);
        }
    }
    let mut out = Vec::with_capacity(ys.len() * w);
    for y in ys {
        for x in xs.clone() {
            let b = base[y * n + x];
            if b == 0 || b == COST_BRIDGE as u8 || b == COST_YARD as u8 {
                out.push(b);
                continue;
            }
            let (mut sum, mut weight) = (0, 0);
            for row in y.saturating_sub(4)..(y + 5).min(n) {
                let k = 5 - row.abs_diff(y) as u32;
                let (s, wt) = along[(row - top) * w + x - xs.start];
                sum += s * k;
                weight += wt * k;
            }
            out.push(blurred_cost(base, wear, n, x, y, sum, weight));
        }
    }
    out
}

/// How a search for a way (`Nav::search`) ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Search {
    Found,
    /// No way: every cell reachable was looked at.
    Nowhere,
    /// Given up after the cells it was allowed to look at.
    TooFar,
}

/// A cell's number hashed by one multiplication (`Nav::search`'s cells
/// reached): far quicker than the standard hash, and the same everywhere.
#[derive(Default)]
struct CellHash(u64);

impl std::hash::Hasher for CellHash {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }
    fn write_u32(&mut self, k: u32) {
        self.0 = (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

impl Nav {
    pub fn new(world: &World) -> Nav {
        let n = world.size / CELL;
        let mut nav = Nav { n, cost: vec![0; n * n], base: vec![0; n * n], wear: vec![0; n * n], plain: false };
        nav.rebuild(world);
        nav
    }

    /// Recomputes the cells of every chunk in which wear or fields changed.
    pub fn refresh(&mut self, world: &mut World) {
        let n = self.n;
        let per_row = world.size / CHUNK;
        let cells = CHUNK / CELL;
        let dirty: Vec<usize> = (0..world.chunk_dirty.len()).filter(|&c| world.chunk_dirty[c]).collect();
        let origin = |c: usize| ((c % per_row) * cells, (c / per_row) * cells);

        // Scanning pixels is the expensive part: do the chunks in parallel.
        let scanned: Vec<Vec<(u8, u8)>> = dirty
            .par_iter()
            .map(|&c| {
                let (x0, y0) = origin(c);
                (0..cells * cells).map(|k| scan_cell(world, x0 + k % cells, y0 + k / cells)).collect()
            })
            .collect();
        for (&c, chunk) in dirty.iter().zip(&scanned) {
            let (x0, y0) = origin(c);
            for (k, &(base, wear)) in chunk.iter().enumerate() {
                let i = (y0 + k / cells) * n + x0 + k % cells;
                (self.base[i], self.wear[i]) = (base, wear);
            }
        }
        // Costs blur wear over the cells four either way, so include a four-cell border.
        let (base, wear) = (&self.base, &self.wear);
        let border = |c: usize| {
            let (x0, y0) = origin(c);
            (x0.saturating_sub(4), (x0 + cells + 4).min(n), y0.saturating_sub(4), (y0 + cells + 4).min(n))
        };
        let costs: Vec<Vec<u8>> = dirty
            .par_iter()
            .map(|&c| {
                let (xa, xb, ya, yb) = border(c);
                block_costs(base, wear, n, xa..xb, ya..yb)
            })
            .collect();
        for (&c, chunk) in dirty.iter().zip(&costs) {
            let (xa, xb, ya, _) = border(c);
            for (row, values) in chunk.chunks(xb - xa).enumerate() {
                self.cost[(ya + row) * n + xa..(ya + row) * n + xb].copy_from_slice(values);
            }
            world.chunk_dirty[c] = false;
        }
    }

    /// Recomputes every cell from the world.
    pub fn rebuild(&mut self, world: &World) {
        let n = self.n;
        self.base.par_chunks_mut(n).zip(self.wear.par_chunks_mut(n)).enumerate().for_each(|(cy, (b, w))| {
            for cx in 0..n {
                (b[cx], w[cx]) = scan_cell(world, cx, cy);
            }
        });
        let (base, wear) = (&self.base, &self.wear);
        self.cost.par_chunks_mut(n).enumerate().for_each(|(cy, row)| {
            for (cx, c) in row.iter_mut().enumerate() {
                *c = cell_cost(base, wear, n, cx, cy);
            }
        });
    }

    /// Recomputes the cells touching a pixel rectangle (after building there).
    pub fn rebuild_rect(&mut self, world: &World, x0: i32, y0: i32, x1: i32, y1: i32) {
        let n = self.n as i32;
        let c = CELL as i32;
        let (cx0, cy0) = ((x0 / c - 1).max(0), (y0 / c - 1).max(0));
        let (cx1, cy1) = ((x1 / c + 1).min(n - 1), (y1 / c + 1).min(n - 1));
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                let i = (cy * n + cx) as usize;
                (self.base[i], self.wear[i]) = scan_cell(world, cx as usize, cy as usize);
            }
        }
        for cy in (cy0 - 2).max(0)..=(cy1 + 2).min(n - 1) {
            for cx in (cx0 - 2).max(0)..=(cx1 + 2).min(n - 1) {
                self.cost[(cy * n + cx) as usize] = cell_cost(&self.base, &self.wear, self.n, cx as usize, cy as usize);
            }
        }
    }

    /// The costs the dead go by: every open cell alike (since 2026-11-23:
    /// they keep to no road and go round no wood - the way they come is
    /// the straight one, and they trample it themselves, `Game::trample`);
    /// a cell shut only by a moat or a wall's timber costs COST_CLIMB, one
    /// shut by a stone wall COST_STONE.
    pub fn dead_costs(&self) -> Vec<u8> {
        self.cost
            .iter()
            .zip(self.base.iter().zip(self.wear.iter()))
            .map(|(&c, (&b, &w))| match (b, w) {
                (0, CLIMB_MARK) => COST_CLIMB as u8,
                (0, STONE_MARK) => COST_STONE as u8,
                (0, _) => c,
                _ => COST_GRASS as u8,
            })
            .collect()
    }

    #[inline]
    pub fn cost_at(&self, cx: i32, cy: i32) -> u8 {
        if cx < 0 || cy < 0 || cx >= self.n as i32 || cy >= self.n as i32 { 0 } else { self.cost[cy as usize * self.n + cx as usize] }
    }

    /// A* over the cost grid from cell `from` to cell `to`, by the steps a
    /// flow field takes (`build_field`: no corner cut past a blocked cell):
    /// the cells of the cheapest way into `out`, `from` left out and `to`
    /// last (`Search::Found`); `Search::Nowhere` if every cell reachable
    /// was looked at and none is `to`, `Search::TooFar` if it gave up
    /// after `cap` cells. Goal-
    /// directed, so a way round far off - a river by its bridge, a wall by
    /// its gatehouse - costs only the ground it looks at (since 2026-11-22,
    /// the owner's: soldiers stood for good where a short field found none).
    pub fn search(&self, from: (i32, i32), to: (i32, i32), cap: usize, out: &mut Vec<(i32, i32)>) -> Search {
        use std::cmp::Reverse;
        use std::collections::{BinaryHeap, HashMap};
        out.clear();
        let n = self.n as i32;
        // (A bridge as dear as the ground: to soldiers it is no way out of
        // their way, and at ten times it, all the bank nearer was looked at
        // before it.)
        let cost = |x: i32, y: i32| match self.cost_at(x, y) as u32 {
            COST_BRIDGE => COST_GRASS,
            c => c,
        };
        if cost(from.0, from.1) == 0 || cost(to.0, to.1) == 0 {
            return Search::Nowhere;
        }
        // (Guessed as open grass all the way: a road can make the way
        // found a little dearer than the cheapest, but the search goes for
        // the goal instead of combing every cell nearer than it - a guess
        // as cheap as a packed road, a fifth of grass, ran out of cells
        // short of a bridge 270 px off.)
        let floor = 2 * COST_GRASS;
        let guess = |x: i32, y: i32| {
            let (dx, dy) = ((x - to.0).unsigned_abs(), (y - to.1).unsigned_abs());
            let (lo, hi) = (dx.min(dy), dx.max(dy));
            floor * (7 * lo + 5 * (hi - lo))
        };
        let key = |x: i32, y: i32| (y * n + x) as u32;
        let start = key(from.0, from.1);
        // Each cell reached: the least cost to it, and the cell it came from.
        let mut reached: HashMap<u32, (u32, u32), std::hash::BuildHasherDefault<CellHash>> = HashMap::default();
        let mut open = BinaryHeap::new();
        reached.insert(start, (0, u32::MAX));
        open.push(Reverse((guess(from.0, from.1), 0u32, start)));
        let mut looked = 0;
        while let Some(Reverse((_, g, k))) = open.pop() {
            if reached[&k].0 != g {
                continue;
            }
            let (x, y) = (k as i32 % n, k as i32 / n);
            if (x, y) == to {
                let mut c = k;
                while c != start {
                    out.push((c as i32 % n, c as i32 / n));
                    c = reached[&c].1;
                }
                out.reverse();
                return Search::Found;
            }
            looked += 1;
            if looked > cap {
                return Search::TooFar;
            }
            let c0 = cost(x, y);
            for (d, &(dx, dy)) in DIRS.iter().enumerate() {
                let (nx, ny) = (x + dx, y + dy);
                let c1 = cost(nx, ny);
                let diagonal = d & 1 == 1;
                if c1 == 0 || diagonal && (cost(x + dx, y) == 0 || cost(x, y + dy) == 0) {
                    continue;
                }
                let ng = g + (c0 + c1) * if diagonal { 7 } else { 5 };
                let nk = key(nx, ny);
                if reached.get(&nk).is_none_or(|&(was, _)| ng < was) {
                    reached.insert(nk, (ng, k));
                    open.push(Reverse((ng + guess(nx, ny), ng, nk)));
                }
            }
        }
        Search::Nowhere
    }

    /// Follows `field` from the cell under `start` to the field's goal and writes
    /// smoothed pixel waypoints into `out`. With `reverse` the waypoints run the
    /// other way, from the goal back to `start`. The last waypoint is `end`.
    /// Returns false if there is no way, or the field is out of date.
    pub fn route(&self, field: &Field, start: (f32, f32), end: (f32, f32), reverse: bool, seed: u32, stray: f32, out: &mut Vec<(f32, f32)>) -> bool {
        if self.plain {
            return self.route_in(&mut Vec::new(), &mut Vec::new(), field, start, end, reverse, seed, stray, out);
        }
        TRACE.with_borrow_mut(|(cells, cum)| self.route_in(cells, cum, field, start, end, reverse, seed, stray, out))
    }

    /// `route`, the way traced into `cells` and `cum`.
    #[allow(clippy::too_many_arguments)]
    fn route_in(&self, cells: &mut Vec<(i32, i32)>, cum: &mut Vec<f32>, field: &Field, start: (f32, f32), end: (f32, f32), reverse: bool, seed: u32, stray: f32, out: &mut Vec<(f32, f32)>) -> bool {
        out.clear();
        let c = CELL as f32;
        let (mut cx, mut cy) = ((start.0 / c).floor() as i32, (start.1 / c).floor() as i32);
        if field.dir_at(cx, cy) == DIR_NONE {
            // Standing on a cell the field does not reach (just pushed out of a
            // new building, say, or shut in by a new fence): start from the
            // nearest cell that it does, up to 12 cells off.
            let reached = |x: i32, y: i32| field.dir_at(x, y) != DIR_NONE && self.cost_at(x, y) != 0;
            let near = (1..=12).find_map(|r: i32| {
                let ring = (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]);
                ring.filter(|&(dx, dy)| reached(cx + dx, cy + dy)).min_by_key(|&(dx, dy)| dx * dx + dy * dy)
            });
            let Some((dx, dy)) = near else { return false };
            cx += dx;
            cy += dy;
        }

        // Trace the cell path and its running cost.
        cells.clear();
        cells.push((cx, cy));
        cum.clear();
        cum.push(0.0);
        let limit = (field.w + field.h) * 4;
        loop {
            let d = field.dir_at(cx, cy);
            if d == DIR_GOAL {
                break;
            }
            if d == DIR_NONE || cells.len() > limit {
                return false;
            }
            let (dx, dy) = DIRS[d as usize];
            let c0 = self.cost_at(cx, cy) as f32;
            cx += dx;
            cy += dy;
            let c1 = self.cost_at(cx, cy);
            if c1 == 0 {
                return false; // Built over since the field was made.
            }
            cum.push(cum[cum.len() - 1] + (c0 + c1 as f32) * if dx != 0 && dy != 0 { 7.0 } else { 5.0 });
            cells.push((cx, cy));
        }
        if reverse {
            cells.reverse();
            let total = cum[cum.len() - 1];
            cum.reverse();
            cum.iter_mut().for_each(|v| *v = total - *v);
        }

        // String pulling: jump as far ahead as a straight chord stays no dearer
        // than the grid path it replaces.
        let last = cells.len() - 1;
        let mut a = 0;
        while a < last {
            let mut best = a + 1;
            let mut step = 2;
            loop {
                let b = (a + step).min(last);
                if b <= best || !self.chord_ok(cells[a], cells[b], cum[b] - cum[a]) {
                    break;
                }
                best = b;
                if b == last {
                    break;
                }
                step += (step / 2).max(1);
            }
            a = best;
            if a < last {
                // Each walker strays a little, so busy routes widen instead of
                // becoming a one-pixel line. (Carts keep closer to the line.)
                let h = hash2(seed, a as u32, 21);
                let jx = ((h & 255) as f32 / 255.0 * 2.0 - 1.0) * stray;
                let jy = (((h >> 8) & 255) as f32 / 255.0 * 2.0 - 1.0) * stray;
                out.push((cells[a].0 as f32 * c + c / 2.0 + jx, cells[a].1 as f32 * c + c / 2.0 + jy));
            }
        }
        out.push(end);
        true
    }

    /// True if walking straight between two cell centres crosses nothing blocked
    /// and costs at most slightly more than `grid_cost`.
    fn chord_ok(&self, a: (i32, i32), b: (i32, i32), grid_cost: f32) -> bool {
        let (ax, ay) = (a.0 as f32 + 0.5, a.1 as f32 + 0.5);
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let len = (dx * dx + dy * dy).sqrt();
        let steps = (len * 2.0).ceil() as i32;
        let mut sum = 0u32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let c = self.cost_at((ax + dx * t) as i32, (ay + dy * t) as i32);
            if c == 0 {
                return false;
            }
            sum += c as u32;
        }
        let chord = sum as f32 / (steps + 1) as f32 * len * 10.0;
        chord <= grid_cost * CHORD_SLACK + 0.5
    }
}

/// For every cell in a window, the direction of the next step toward the goal.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Field {
    pub x0: usize,
    pub y0: usize,
    pub w: usize,
    pub h: usize,
    /// (Saved as one block: `save::bytes`.)
    #[serde(with = "crate::save::bytes")]
    pub dir: Vec<u8>,
}

impl Field {
    #[inline]
    pub fn dir_at(&self, cx: i32, cy: i32) -> u8 {
        let (lx, ly) = (cx - self.x0 as i32, cy - self.y0 as i32);
        if lx < 0 || ly < 0 || lx >= self.w as i32 || ly >= self.h as i32 { DIR_NONE } else { self.dir[ly as usize * self.w + lx as usize] }
    }

    /// Can the goal be reached from this pixel?
    pub fn reaches(&self, x: f32, y: f32) -> bool {
        self.dir_at((x / CELL as f32).floor() as i32, (y / CELL as f32).floor() as i32) != DIR_NONE
    }
}

/// Dijkstra outward from `goal` over the cost grid (Dial's bucket queue: step
/// costs are small integers). `radius` limits the field to a window of cells.
///
/// (Worked on a copy of the window's costs with a border of shut cells round
/// it, so a neighbour is a fixed step away in the array - no bounds to check
/// and no division per cell; the same directions as before, cell for cell,
/// 2026-11-21: `tests/field_speed.rs`.)
pub fn build_field(cost: &[u8], n: usize, goal: (usize, usize), radius: Option<usize>) -> Field {
    let (x0, y0, x1, y1) = match radius {
        Some(r) => (goal.0.saturating_sub(r), goal.1.saturating_sub(r), (goal.0 + r + 1).min(n), (goal.1 + r + 1).min(n)),
        None => (0, 0, n, n),
    };
    let (w, h) = (x1 - x0, y1 - y0);
    if cost[goal.1 * n + goal.0] == 0 {
        return Field { x0, y0, w, h, dir: vec![DIR_NONE; w * h] };
    }
    // The window padded by a shut cell each side.
    let pw = w + 2;
    let mut local = vec![0u8; pw * (h + 2)];
    for ly in 0..h {
        let row = (ly + y0) * n + x0;
        local[(ly + 1) * pw + 1..(ly + 1) * pw + 1 + w].copy_from_slice(&cost[row..row + w]);
    }
    // Each way's step, and its two parts (for the corners it passes).
    let across: [isize; 8] = DIRS.map(|(dx, _)| dx as isize);
    let down: [isize; 8] = DIRS.map(|(_, dy)| dy as isize * pw as isize);
    let step: [isize; 8] = std::array::from_fn(|k| across[k] + down[k]);
    let mut pdir = vec![DIR_NONE; local.len()];
    let mut dist = vec![u32::MAX; local.len()];
    // The largest step is (255 + 255) * 7 < BUCKETS, so a circular array suffices.
    const BUCKETS: usize = 4096;
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); BUCKETS];
    let g = (goal.1 - y0 + 1) * pw + (goal.0 - x0 + 1);
    dist[g] = 0;
    pdir[g] = DIR_GOAL;
    buckets[0].push(g as u32);
    let mut queued = 1usize;
    let mut d = 0u32;
    while queued > 0 {
        let slot = d as usize & (BUCKETS - 1);
        let mut items = std::mem::take(&mut buckets[slot]);
        for &item in &items {
            queued -= 1;
            let i = item as usize;
            if dist[i] != d {
                continue;
            }
            let c0 = local[i] as u32;
            for k in 0..8 {
                let j = (i as isize + step[k]) as usize;
                let c1 = local[j] as u32;
                if c1 == 0 {
                    continue;
                }
                let diagonal = k & 1 == 1;
                // No cutting corners past blocked cells.
                if diagonal && (local[(i as isize + across[k]) as usize] == 0 || local[(i as isize + down[k]) as usize] == 0) {
                    continue;
                }
                let nd = d + (c0 + c1) * if diagonal { 7 } else { 5 };
                if nd < dist[j] {
                    dist[j] = nd;
                    pdir[j] = ((k + 4) % 8) as u8;
                    buckets[nd as usize & (BUCKETS - 1)].push(j as u32);
                    queued += 1;
                }
            }
        }
        items.clear();
        buckets[slot] = items;
        d += 1;
    }
    let mut dir = vec![DIR_NONE; w * h];
    for ly in 0..h {
        dir[ly * w..(ly + 1) * w].copy_from_slice(&pdir[(ly + 1) * pw + 1..(ly + 1) * pw + 1 + w]);
    }
    Field { x0, y0, w, h, dir }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block's costs worked out in two passes are those worked out cell
    /// by cell: on a grid of every kind of ground, shut cells among them,
    /// out to the map's edges.
    #[test]
    fn a_blocks_costs_are_each_cells() {
        let n = 40;
        let pick = |i: usize, salt: u32| hash2(i as u32, salt, 0x5A);
        let base: Vec<u8> = (0..n * n).map(|i| [0, COST_ROAD as u8, COST_GRASS as u8, COST_FOREST as u8, COST_BRIDGE as u8, COST_YARD as u8, COST_GRASS as u8][pick(i, 1) as usize % 7]).collect();
        let wear: Vec<u8> = (0..n * n).map(|i| pick(i, 2) as u8).collect();
        for (xs, ys) in [(0..n, 0..n), (3..17, 20..40), (30..40, 0..9)] {
            let block = block_costs(&base, &wear, n, xs.clone(), ys.clone());
            let each: Vec<u8> = ys.flat_map(|y| xs.clone().map(move |x| (x, y))).map(|(x, y)| cell_cost(&base, &wear, n, x, y)).collect();
            assert_eq!(block, each);
        }
    }
}
