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
//! ordinary ground, so it is crossed only when the water must be. Soldiers
//! and the dead wade a stream and a river (`Nav::wade`; soldiers a river
//! since 2026-12-05); villagers keep to their bridges and fords, and a lake
//! or the sea stops everyone.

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
    /// The same to those who wade - soldiers and the dead: a stream's cell
    /// costs COST_WADE (`WADE_MARK`), a river's COST_RIVER (`RIVER_MARK`,
    /// since 2026-12-05). Their ways are searched
    /// over it (`Nav::search`, and the rough grid's blocks), a company's
    /// field made over it. Kept with the blocks (`reblock_cells`).
    pub wade: Vec<u8>,
    base: Vec<u8>,
    wear: Vec<u8>,
    /// What the dead pay more to cross a cell for the rock or the water
    /// close by (`clearance`): their ways keep off natural hard ground.
    clear: Vec<u8>,
    /// How many cells each cell is from the nearest a mountain's rock or
    /// water no one wades shuts (`land_shut`), up to ROOM_MOST: the wide
    /// berth the dead keep on the march (`wide`).
    room: Vec<u8>,
    /// The most room within RIDGE cells of each cell (a square round it),
    /// measured from water the dead wade as well (a river, a stream) as
    /// from rock and water no one wades: about how far the middle of the
    /// valley or pass it lies in is from its sides - the wide berth is kept
    /// within that (`wide`). (By rock alone, the strip between a mountain
    /// and a river was broad, its rock side dear and the far bank free:
    /// half a raid waded over to walk the far bank, and came strung out -
    /// a valley's side gorge, 2026-12-01.)
    ridge: Vec<u8>,
    /// The speed tests' switch (`PLAIN_ROUTE`): a way is traced into lists
    /// made anew for it, not into the thread's own kept between ways.
    pub plain: bool,
    /// The grid in blocks of BLOCK cells a side, for a search's rough way
    /// first (`Nav::search`): `nb` blocks a side, each kept up to date as
    /// its cells change (`reblock_cells`).
    blocks: Vec<Block>,
    nb: usize,
    /// Where the next refresh starts looking for changed chunks: it does at
    /// most REFRESH_CHUNKS, from here round (`refresh`).
    refresh_from: usize,
}

/// The most changed chunks one refresh works out again (since 2026-11-26:
/// a town of 10,000 wore some 1,500 a round, 10-17 ms every 120 ticks - a
/// stutter). The rest wait a round or two: the costs only lag the wear a
/// little, which nobody sees; buildings change theirs at once
/// (`Game::rebuild_nav_around`).
pub const REFRESH_CHUNKS: usize = 512;

/// Cells to a side of a block of the rough grid (`Nav::search`).
pub const BLOCK: usize = 8;

/// The most open regions a block keeps apart (`Block`); any more are
/// taken as one with the last - a rough way that may not be there, the
/// cells' search finding out.
const REGIONS: usize = 4;

/// A block of the rough grid: its open cells in regions - cells joined
/// within the block side by side (a step on the slant needs both cells
/// beside it open, so that is the same) - each cell's region (0: shut),
/// each region's mean cost, and which regions of it are beside which of
/// the block east of it and of the block south of it (a bit for each pair,
/// this block's region times REGIONS plus the other's). A wall across a
/// block parts it, so a rough way never runs through a wall.
#[derive(Clone, Copy)]
struct Block {
    region: [u8; BLOCK * BLOCK],
    cost: [u8; REGIONS],
    east: u16,
    south: u16,
}

impl Default for Block {
    fn default() -> Block {
        Block { region: [0; BLOCK * BLOCK], cost: [0; REGIONS], east: 0, south: 0 }
    }
}

/// The cells a way round may look over (`Nav::search`), square: 1,024
/// cells, 4,096 px - ten times a soldier's SOLDIER_SEARCH_CELLS and more
/// fit in it many times over.
pub const SEARCH_WINDOW: usize = 1024;

/// A cell reached by a search: the search's number (`Scratch::mark`), the
/// least cost to it and the cell it came from.
#[derive(Clone, Copy, Default)]
struct Node {
    mark: u32,
    g: u32,
    came: u32,
    /// Looked at from (`Nav::fine`): never again, a cheaper way to it
    /// found later or not.
    done: bool,
}

/// A search's working memory, kept for the next on the same thread: the
/// cells' and the blocks' (each marked by its search's number), the open
/// lists, the corridor's blocks (marked by theirs) and the rough way.
#[derive(Default)]
struct Scratch {
    nodes: Vec<Node>,
    mark: u32,
    open: std::collections::BinaryHeap<std::cmp::Reverse<(u32, u32, u32)>>,
    rough: Vec<Node>,
    rough_mark: u32,
    corridor: Vec<u32>,
    corridor_mark: u32,
    way: Vec<u32>,
}

/// The next of a search's numbers in `mark`: the cells (or blocks) marked
/// with an older one are as if never reached; on the count's wrapping
/// round, every mark cleared.
fn next_mark(marks: &mut [Node], mark: &mut u32) -> u32 {
    *mark = mark.wrapping_add(1);
    if *mark == 0 {
        marks.iter_mut().for_each(|c| c.mark = 0);
        *mark = 1;
    }
    *mark
}

thread_local! {
    /// A search's working memory (`Nav::search`).
    static SEARCH: std::cell::RefCell<Scratch> = std::cell::RefCell::new(Scratch::default());
    /// The cells of the way being traced and the cost run up along them
    /// (`Nav::route`): kept between ways, so tracing one asks for no memory.
    static TRACE: std::cell::RefCell<(Vec<(i32, i32)>, Vec<f32>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}

/// One cell's base cost (0 = blocked) and average wear.
fn scan_cell(world: &World, cx: usize, cy: usize) -> (u8, u8) {
    let (mut building, mut water, mut canopy, mut field, mut rough, mut wade, mut wear, mut bridge, mut road, mut yard, mut wall, mut climb) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let (mut stone, mut deep, mut hard, mut rock, mut moat, mut bank, mut trap) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    for y in cy * CELL..cy * CELL + CELL {
        let row = y * world.size + cx * CELL;
        for i in row..row + CELL {
            let (g, c) = (world.ground[i], world.cover[i]);
            // A gate is open to the living.
            if c == M_GATE {
                road += 1;
                continue;
            }
            if is_trap(c) {
                trap += 1;
                continue;
            }
            // (A stone bridge's deck is a floor, but a bridge's.)
            if floor(c) {
                if is_bridge(c) {
                    bridge += 1;
                } else {
                    yard += 1;
                }
                continue;
            }
            if c >= C_BUILDING {
                // Under a building the wear layer holds warmth, not traffic.
                building += 1;
                wall += is_wall(c) as u32;
                climb += ((is_wall(c) && c != M_GATE && !is_stone_wall(c)) || c == M_MOAT || c == M_TRENCH) as u32;
                stone += is_stone_wall(c) as u32;
                moat += (c == M_MOAT) as u32;
                bank += (c == M_SITE) as u32;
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
                // (Deep water, the sea and a mountain are never waded as a
                // stream is; the sea and a mountain not by the dead either.)
                deep += (g != G_WATER) as u32;
                hard += (g == G_SEA || g == G_MOUNTAIN) as u32;
                rock += (g == G_MOUNTAIN) as u32;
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
    } else if trap > 0 {
        // (The dead see plain ground there, `dead_cost`: they walk into it.)
        COST_TRAP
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
    // A cell shut by a moat alone - its water and the earth of its banks,
    // no wall or trench in it: the living wade it (COST_MOAT, no road worn
    // through it), the dead climb it as before (`dead_cost`).
    if base == 0 && moat > 0 && climb == moat && stone == 0 && water < half && building - moat - bank < BLOCK_PIXELS {
        return (COST_MOAT as u8, 0);
    }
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
    // Shut by a stream alone: soldiers and the dead wade it (`Nav::wade`).
    if base == 0 && building == 0 && deep == 0 && narrow(world, cx, cy, WADE_WIDEST, false) {
        return (0, WADE_MARK);
    }
    // Shut by a river alone - no sea, no rock: the dead and soldiers wade
    // it (`Nav::dead_costs`, `Nav::wade`), villagers do not.
    if base == 0 && building == 0 && hard == 0 && water >= half && narrow(world, cx, cy, RIVER_WIDEST, true) {
        return (0, RIVER_MARK);
    }
    // Shut by the land itself - a mountain, or water nobody wades (a lake,
    // the sea, a river too broad): the dead's ways keep clear of it
    // (`clearance`).
    if base == 0 && water >= half {
        return (0, if rock * 2 >= water { ROCK_MARK } else { SHORE_MARK });
    }
    (base as u8, (wear / (CELL * CELL) as u32) as u8)
}

/// Is the water through a cell a stream, not a river or a lake: the
/// shortest way across it - along a row, a column or a diagonal, through
/// the cell's water pixel nearest its middle - no more than `widest` px
/// (WADE_WIDEST; or, `deep` water counted too, RIVER_WIDEST: a river, not a
/// lake - the sea is never either),
/// and the water going on both ways square to it (a stream's course)?
/// (Since 2026-11-26: a line through the outermost pixel of a lake's
/// curved shore, along it, is as short; but square to it the land is on
/// one side, and that shore was a stream to the walking grid - the dead
/// waded into a lake there and stood in it, `tests/pathing.rs`.)
fn narrow(world: &World, cx: usize, cy: usize, widest: u32, deep: bool) -> bool {
    let off = |v: usize, c: usize| (2 * v as i32 - (2 * c * CELL + CELL - 1) as i32).abs();
    let pixels = (cy * CELL..cy * CELL + CELL).flat_map(|y| (cx * CELL..cx * CELL + CELL).map(move |x| (x, y)));
    let wet = |g: u8| if deep { g == G_WATER || g == G_DEEP } else { is_water(g) };
    let Some((x, y)) = pixels.filter(|&(x, y)| wet(world.ground[y * world.size + x])).min_by_key(|&(x, y)| off(x, cx) + off(y, cy)) else { return false };
    // (In tenths of a pixel: a step on the slant is 1.4 px.)
    let most = widest as i32 * 10;
    let water = |px: i32, py: i32| world.inside(px, py) && wet(world.ground[world.idx(px as usize, py as usize)]);
    [(1, 0, 10), (0, 1, 10), (1, 1, 14), (1, -1, 14)].into_iter().any(|(dx, dy, step)| {
        let mut across = step;
        // (Where the run of water through the pixel ends, either way.)
        let mut ends = [(x as i32, y as i32); 2];
        for (end, sign) in ends.iter_mut().zip([1, -1]) {
            let (mut px, mut py) = (x as i32 + dx * sign, y as i32 + dy * sign);
            while across <= most && water(px, py) {
                (*end, across, px, py) = ((px, py), across + step, px + dx * sign, py + dy * sign);
            }
        }
        if across > most {
            return false;
        }
        if !deep {
            // A stream: two pixels of water on along the course, either
            // way, from the pixel itself.
            let on = |sx: i32, sy: i32| (1..=2).all(|k| water(x as i32 + sx * k, y as i32 + sy * k));
            return on(-dy, dx) && on(dy, -dx);
        }
        // A river: a channel - RIVER_COURSE px of water on along its
        // course either way from the middle of the run across it. (Along a
        // lake's shore a run through its rim, cutting the curve, is as
        // short as a river is broad; but from its middle the shore is a
        // few pixels off on the one side. By the stream's rule the whole
        // rim of every lake was a river, and the dead waded along it and
        // stood in it - the raid trials, 2026-11-29.)
        let (mx, my) = ((ends[0].0 + ends[1].0) / 2, (ends[0].1 + ends[1].1) / 2);
        let course = RIVER_COURSE as i32 * 10 / step;
        let on = |sx: i32, sy: i32| (1..=course).all(|k| water(mx + sx * k, my + sy * k));
        on(-dy, dx) && on(dy, -dx)
    })
}

/// The wear that marks a shut cell the dead may climb (a wall or a moat),
/// one shut by a stone wall, which only a giant breaks, and one shut by a
/// stream, which soldiers and the dead wade.
const CLIMB_MARK: u8 = 255;
const STONE_MARK: u8 = 254;
const WADE_MARK: u8 = 253;
/// And one shut by a river, which soldiers and the dead wade (soldiers
/// since 2026-12-05); villagers do not.
const RIVER_MARK: u8 = 250;
/// And one shut by the land itself: a mountain's rock, or water no one
/// wades (a lake, the sea, a river too broad for the dead).
const ROCK_MARK: u8 = 252;
const SHORE_MARK: u8 = 251;

/// What the dead pay more to cross a cell for the natural hard ground
/// close by (a play tester, 2026-11-29: "they will no longer hug the
/// walls"; siege-plan.md, R1): CLEAR_ROCK by how many cells off a
/// mountain's rock lies (the nearest of the three round it), CLEAR_BANK
/// beside water - a shore, or a stream's bank. Dear, not shut: a narrow
/// pass is still a way, and one pushed into the margin has a way out of
/// it. Nothing for what is built (a wall is what they come for), nothing
/// on a bridge's deck (or they would leave it to wade beside it), and a
/// stream's own cells pay for rock alone (crossing stays what it was).
fn clearance(base: &[u8], wear: &[u8], n: usize, cx: usize, cy: usize) -> u8 {
    let (b, w) = (base[cy * n + cx], wear[cy * n + cx]);
    // (A river's cells, which the dead wade, as a stream's.)
    let stream = b == 0 && matches!(w, WADE_MARK | RIVER_MARK);
    if (b == 0 && !stream) || b == COST_BRIDGE as u8 {
        return 0;
    }
    let mut most = 0;
    for y in cy.saturating_sub(3)..(cy + 4).min(n) {
        for x in cx.saturating_sub(3)..(cx + 4).min(n) {
            let j = y * n + x;
            if base[j] != 0 {
                continue;
            }
            let far = x.abs_diff(cx).max(y.abs_diff(cy));
            most = most.max(match wear[j] {
                ROCK_MARK => CLEAR_ROCK[far - 1],
                SHORE_MARK | WADE_MARK | RIVER_MARK if far == 1 && !stream => CLEAR_BANK,
                _ => 0,
            });
        }
    }
    most as u8
}

/// Is a cell natural hard ground, or a stream: what `clearance` is
/// measured from?
#[inline]
fn hard(base: u8, wear: u8) -> bool {
    base == 0 && matches!(wear, ROCK_MARK | SHORE_MARK | WADE_MARK | RIVER_MARK)
}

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
    // (A moat is no cheaper for the road beside it.)
    let w = if b == COST_MOAT { 0 } else { own.max(sum / weight).min(WEAR_FULL_ROAD) };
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

/// A cell's cost to the dead (`Nav::dead_costs`), from its cost to the
/// living, its base cost and its wear - a shut cell's wear its mark - and
/// what it costs more for the rock or water close by (`clearance`).
#[inline]
fn dead_cost(cost: u8, base: u8, wear: u8, clear: u32) -> u8 {
    // (Never as dear as a wall's: the tide tells a wall's cell by its cost.)
    let open = |c: u32| (c + clear).min(COST_CLIMB - 1) as u8;
    match (base, wear) {
        (0, CLIMB_MARK) => COST_CLIMB as u8,
        (0, STONE_MARK) => COST_STONE as u8,
        (0, WADE_MARK) => open(COST_WADE),
        (0, RIVER_MARK) => open(COST_RIVER),
        (0, _) => cost,
        // (A moat, open to the living: to the dead as before.)
        (b, _) if b as u32 == COST_MOAT => COST_CLIMB as u8,
        _ => open(COST_GRASS),
    }
}

/// The wide berth the dead keep from rock and water no one wades on the
/// march (WIDE_CELLS, the owner, 2026-12-01): what a cell `room` cells off
/// it costs them more - WIDE_PEAK beside it, falling away to nought
/// WIDE_CELLS off, as the square of how near. Besides the near margin
/// (`clearance`), which stays. Within a valley or pass narrower than two berths - `ridge`, the most
/// room about - the berth is that room: its middle costs nothing more, so
/// a narrow pass is as dear to go through as it was, and which way the dead
/// take is as it was; only where in it they walk is not.
#[inline]
pub fn wide(room: u8, ridge: u8) -> u32 {
    let span = WIDE_CELLS.min(ridge as f32);
    let r = room as f32;
    if span <= 0.0 || r >= span {
        return 0;
    }
    let near = (span - r) / span;
    (WIDE_PEAK * near * near).round() as u32
}

/// The most of `src` within `r` either way of each place, into `out`: by
/// blocks of 2r + 1 (van Herk), the ends padded with nought.
fn window_max(src: &[u8], r: usize, out: &mut [u8]) {
    let (n, k) = (src.len(), 2 * r + 1);
    let padded: Vec<u8> = std::iter::repeat_n(0, r).chain(src.iter().copied()).chain(std::iter::repeat_n(0, r + k)).collect();
    let m = padded.len();
    let (mut g, mut h) = (vec![0u8; m], vec![0u8; m]);
    for i in 0..m {
        g[i] = if i % k == 0 { padded[i] } else { g[i - 1].max(padded[i]) };
    }
    for i in (0..m).rev() {
        h[i] = if i % k == k - 1 || i == m - 1 { padded[i] } else { h[i + 1].max(padded[i]) };
    }
    for i in 0..n {
        // (The window over padded[i..i + k]: from its start to its block's
        // end, and from the next block's start to its end.)
        out[i] = h[i].max(g[i + k - 1]);
    }
}

// (A bridge's cell is told by its base cost alone too: `cell_cost`, `reblock`.)
const _: () = assert!(COST_BRIDGE != COST_GRASS && COST_BRIDGE != COST_ROUGH && COST_BRIDGE != COST_FIELD && COST_BRIDGE != COST_FOREST && COST_BRIDGE != COST_WADE && COST_BRIDGE != COST_ROAD && COST_BRIDGE != COST_YARD && COST_BRIDGE != COST_TRAP);

// (A moat's cell is told by its base cost alone: no other ground's may be it.)
const _: () = assert!(COST_MOAT != COST_GRASS && COST_MOAT != COST_ROUGH && COST_MOAT != COST_FIELD && COST_MOAT != COST_FOREST && COST_MOAT != COST_WADE && COST_MOAT != COST_ROAD && COST_MOAT != COST_YARD && COST_MOAT != COST_BRIDGE);

// (The tide tells a wall's cell by its cost, `tide::TideAsk::make`: no
// open cell's may come to a wall's, nor past a byte.)
const _: () = assert!(COST_WADE + CLEAR_ROCK[0] < COST_CLIMB && COST_RIVER + CLEAR_ROCK[0] < COST_CLIMB && COST_GRASS + CLEAR_ROCK[0] < COST_CLIMB && COST_GRASS + CLEAR_BANK < COST_CLIMB);

/// How a search for a way (`Nav::search`) ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Search {
    Found,
    /// No way: every cell reachable was looked at.
    Nowhere,
    /// Given up after the cells it was allowed to look at.
    TooFar,
}

impl Nav {
    pub fn new(world: &World) -> Nav {
        let n = world.size / CELL;
        let nb = n.div_ceil(BLOCK);
        let mut nav = Nav { n, cost: vec![0; n * n], wade: vec![0; n * n], base: vec![0; n * n], wear: vec![0; n * n], clear: vec![0; n * n], room: vec![0; n * n], ridge: vec![0; n * n], plain: false, blocks: vec![Block::default(); nb * nb], nb, refresh_from: 0 };
        nav.rebuild(world);
        nav
    }

    /// Recomputes the cells of every chunk in which wear or fields changed.
    pub fn refresh(&mut self, world: &mut World) {
        let n = self.n;
        let per_row = world.size / CHUNK;
        let cells = CHUNK / CELL;
        let all = world.chunk_dirty.len();
        let from = self.refresh_from % all.max(1);
        let dirty: Vec<usize> = (0..all).map(|k| (from + k) % all).filter(|&c| world.chunk_dirty[c]).take(REFRESH_CHUNKS).collect();
        if dirty.len() == REFRESH_CHUNKS {
            self.refresh_from = dirty[REFRESH_CHUNKS - 1] + 1;
        }
        let origin = |c: usize| ((c % per_row) * cells, (c / per_row) * cells);

        // Scanning pixels is the expensive part: do the chunks in parallel.
        let scanned: Vec<Vec<(u8, u8)>> = dirty
            .par_iter()
            .map(|&c| {
                let (x0, y0) = origin(c);
                (0..cells * cells).map(|k| scan_cell(world, x0 + k % cells, y0 + k / cells)).collect()
            })
            .collect();
        // (Where the land's hard ground is other than it was - a bridge
        // laid, a stream dammed - the dead's margin round it is too.)
        let mut reshaped: Vec<usize> = Vec::new();
        for (&c, chunk) in dirty.iter().zip(&scanned) {
            let (x0, y0) = origin(c);
            let mut other = false;
            for (k, &(base, wear)) in chunk.iter().enumerate() {
                let i = (y0 + k / cells) * n + x0 + k % cells;
                other |= hard(self.base[i], self.wear[i]) != hard(base, wear) || (self.base[i] == COST_BRIDGE as u8) != (base == COST_BRIDGE as u8);
                (self.base[i], self.wear[i]) = (base, wear);
            }
            if other {
                reshaped.push(c);
            }
        }
        for c in reshaped {
            let (x0, y0) = origin(c);
            self.reclear(x0.saturating_sub(3), y0.saturating_sub(3), (x0 + cells + 2).min(n - 1), (y0 + cells + 2).min(n - 1));
            self.reroom(x0, y0, (x0 + cells - 1).min(n - 1), (y0 + cells - 1).min(n - 1));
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
        // (Each block once, in order, however many chunks it lies under.)
        let mut marked = vec![false; self.nb * self.nb];
        for &c in &dirty {
            let (xa, xb, ya, yb) = border(c);
            self.rewade(xa, ya, xb - 1, yb - 1);
            self.blocks_over(xa, ya, xb - 1, yb - 1, |k| marked[k] = true);
        }
        let list: Vec<usize> = (0..marked.len()).filter(|&k| marked[k]).collect();
        self.reblock(&list);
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
        self.clear.par_chunks_mut(n.max(1)).enumerate().for_each(|(cy, row)| {
            for (cx, c) in row.iter_mut().enumerate() {
                *c = clearance(base, wear, n, cx, cy);
            }
        });
        self.reroom(0, 0, n.saturating_sub(1), n.saturating_sub(1));
        self.reblock_all();
    }

    /// The dead's margin (`clearance`) worked out again over cells (x0, y0)
    /// to (x1, y1).
    fn reclear(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                self.clear[cy * self.n + cx] = clearance(&self.base, &self.wear, self.n, cx, cy);
            }
        }
    }

    /// `room` and `ridge` worked out again where the land has changed in
    /// cells (x0, y0) to (x1, y1) - rock or water no one wades come or gone,
    /// a bridge laid: room as far as ROOM_MOST from them, ridge RIDGE
    /// further (each from what lies round it, a chamfer pass down and one
    /// back up for the room, the most along rows and then down columns
    /// for the ridge).
    fn reroom(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        let n = self.n;
        if n == 0 {
            return;
        }
        let (m, r) = (ROOM_MOST as usize, RIDGE);
        let grow = |a: usize, b: usize, by: usize| (a.saturating_sub(by), (b + by).min(n - 1));
        // (Ridge over this; room over it and RIDGE more, from a chamfer
        // over that and ROOM_MOST more.)
        let ((rx0, rx1), (ry0, ry1)) = (grow(x0, x1, m + r), grow(y0, y1, m + r));
        let ((ox0, ox1), (oy0, oy1)) = (grow(rx0, rx1, r), grow(ry0, ry1, r));
        let ((ax, bx), (ay, by)) = (grow(ox0, ox1, m), grow(oy0, oy1, m));
        let (w, h) = (bx - ax + 1, by - ay + 1);
        // (In tenths of a cell: 10 a step, 14 on the slant.)
        let chamfer = |seed: &dyn Fn(usize, usize) -> bool| {
            let mut d: Vec<u16> = (0..w * h).map(|k| if seed(ax + k % w, ay + k / w) { 0 } else { u16::MAX }).collect();
            for pass in 0..2 {
                for k in 0..w * h {
                    let k = if pass == 0 { k } else { w * h - 1 - k };
                    let (x, y) = ((k % w) as i32, (k / w) as i32);
                    for (dx, dy, step) in [(-1i32, 0i32, 10u16), (-1, -1, 14), (0, -1, 10), (1, -1, 14)] {
                        let (dx, dy) = if pass == 0 { (dx, dy) } else { (-dx, -dy) };
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                            let v = d[ny as usize * w + nx as usize].saturating_add(step);
                            if v < d[k] {
                                d[k] = v;
                            }
                        }
                    }
                }
            }
            d
        };
        let d = chamfer(&|x, y| self.land_shut(x, y) != 0);
        let sides = chamfer(&|x, y| self.side_of_way(x, y));
        let cells = |d: &[u16], cx: usize, cy: usize| ((d[(cy - ay) * w + cx - ax] as u32 + 5) / 10).min(ROOM_MOST) as u8;
        let mut wet = vec![0u8; (ox1 - ox0 + 1) * (oy1 - oy0 + 1)];
        for cy in oy0..=oy1 {
            for cx in ox0..=ox1 {
                self.room[cy * n + cx] = cells(&d, cx, cy);
                wet[(cy - oy0) * (ox1 - ox0 + 1) + cx - ox0] = cells(&sides, cx, cy);
            }
        }
        // The ridge: the most room along each row within RIDGE, then down
        // each column (`window_max`).
        let (ow, oh) = (ox1 - ox0 + 1, oy1 - oy0 + 1);
        let mut along = vec![0u8; ow * oh];
        for y in 0..oh {
            window_max(&wet[y * ow..(y + 1) * ow], r, &mut along[y * ow..(y + 1) * ow]);
        }
        let (mut col, mut out) = (vec![0u8; oh], vec![0u8; oh]);
        for x in 0..ow {
            for y in 0..oh {
                col[y] = along[y * ow + x];
            }
            window_max(&col, r, &mut out);
            for y in 0..oh {
                let (cx, cy) = (ox0 + x, oy0 + y);
                if (rx0..=rx1).contains(&cx) && (ry0..=ry1).contains(&cy) {
                    self.ridge[cy * n + cx] = out[y];
                }
            }
        }
    }

    /// The most room within RIDGE cells (`ridge`); ROOM_MOST off the map.
    #[inline]
    pub fn ridge_at(&self, cx: i32, cy: i32) -> u8 {
        if cx < 0 || cy < 0 || cx >= self.n as i32 || cy >= self.n as i32 { ROOM_MOST as u8 } else { self.ridge[cy as usize * self.n + cx as usize] }
    }

    /// Is a cell one a valley or pass is measured across to (`ridge`): rock,
    /// water no one wades, or water the dead wade - a river, a stream.
    fn side_of_way(&self, cx: usize, cy: usize) -> bool {
        let i = cy * self.n + cx;
        self.base[i] == 0 && matches!(self.wear[i], ROCK_MARK | SHORE_MARK | WADE_MARK | RIVER_MARK)
    }

    /// Cells from the nearest rock or water no one wades (`room`), up to
    /// ROOM_MOST; ROOM_MOST off the map.
    #[inline]
    pub fn room_at(&self, cx: i32, cy: i32) -> u8 {
        if cx < 0 || cy < 0 || cx >= self.n as i32 || cy >= self.n as i32 { ROOM_MOST as u8 } else { self.room[cy as usize * self.n + cx as usize] }
    }

    /// The wide berth's cost on a cell the dead walk or wade (`wide`): what
    /// it adds to their cost there, the margin aside; nought on any other.
    #[inline]
    fn wide_of(&self, i: usize) -> u32 {
        let (b, w) = (self.base[i], self.wear[i]);
        let walked = if b == 0 { matches!(w, WADE_MARK | RIVER_MARK) } else { b as u32 != COST_MOAT };
        if walked { wide(self.room[i], self.ridge[i]) } else { 0 }
    }

    /// The wide berth over a window of the grid (`dead_costs_in`'s): what
    /// the tide adds as it fades by the town (`tide::TideAsk::make`).
    pub fn wide_in(&self, (x0, y0, w, h): (usize, usize, usize, usize)) -> Vec<u8> {
        let n = self.n;
        (0..w * h).map(|k| self.wide_of((y0 + k / w) * n + x0 + k % w) as u8).collect()
    }

    /// Is a cell shut by the land itself: 1 by a mountain's rock, 2 by water
    /// no one wades (a lake, the sea, a river too broad for the dead), 0 not?
    /// What the raid trials measure a march's room from
    /// (`headless::follow_raid`).
    pub fn land_shut(&self, cx: usize, cy: usize) -> u8 {
        let i = cy * self.n + cx;
        match (self.base[i], self.wear[i]) {
            (0, ROCK_MARK) => 1,
            (0, SHORE_MARK) => 2,
            _ => 0,
        }
    }

    /// What the dead pay more to cross a cell for the rock or water close
    /// by (`clearance`): nought on open ground, and off the map.
    #[inline]
    pub fn clear_at(&self, cx: i32, cy: i32) -> u8 {
        if cx < 0 || cy < 0 || cx >= self.n as i32 || cy >= self.n as i32 { 0 } else { self.clear[cy as usize * self.n + cx as usize] }
    }

    /// Every block of the rough grid worked out again from the cells (after
    /// the costs were set by hand, as the speed tests do).
    pub fn reblock_all(&mut self) {
        let n = self.n;
        if n > 0 {
            self.reblock_cells(0, 0, n - 1, n - 1);
        }
    }

    /// The blocks over cells (x0, y0) to (x1, y1) worked out again - and the
    /// blocks west and north of them, whose crossings east and south are
    /// over these cells' edge.
    fn reblock_cells(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        self.rewade(x0, y0, x1, y1);
        let mut list = Vec::new();
        self.blocks_over(x0, y0, x1, y1, |k| list.push(k));
        self.reblock(&list);
    }

    /// The costs to those who wade, over cells (x0, y0) to (x1, y1): the
    /// blocks go by them.
    fn rewade(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        let n = self.n;
        for y in y0..=y1.min(n.saturating_sub(1)) {
            for x in x0..=x1.min(n.saturating_sub(1)) {
                let i = y * n + x;
                // (A river's too since 2026-12-05, the owner's: soldiers ford it as the dead do.)
                self.wade[i] = match (self.cost[i], self.base[i], self.wear[i]) {
                    (0, 0, WADE_MARK) => COST_WADE as u8,
                    (0, 0, RIVER_MARK) => COST_RIVER as u8,
                    _ => self.cost[i],
                };
            }
        }
    }

    /// Each block over cells (x0, y0) to (x1, y1), and those west and north
    /// of them: to be worked out again (`reblock`).
    fn blocks_over(&self, x0: usize, y0: usize, x1: usize, y1: usize, mut each: impl FnMut(usize)) {
        let nb = self.nb;
        if nb == 0 {
            return;
        }
        let (bx0, by0) = ((x0 / BLOCK).saturating_sub(1), (y0 / BLOCK).saturating_sub(1));
        let (bx1, by1) = ((x1 / BLOCK).min(nb - 1), (y1 / BLOCK).min(nb - 1));
        for by in by0..=by1 {
            (bx0..=bx1).for_each(|bx| each(by * nb + bx));
        }
    }

    /// These blocks worked out again: their regions first, all of them
    /// and on every core; then their crossings, which need the neighbours'
    /// regions. (Each block once, however many changed patches it lies
    /// under: the refresh of a town's worn chunks did the same blocks some
    /// five times over, one by one - the owner's check, 2026-11-26.)
    fn reblock(&mut self, list: &[usize]) {
        let (nb, n) = (self.nb, self.n);
        if nb == 0 {
            return;
        }
        let made: Vec<Block> = list.par_iter().map(|&k| self.regions(k % nb, k / nb)).collect();
        for (&k, block) in list.iter().zip(made) {
            self.blocks[k] = block;
        }
        for &k in list {
            let (bx, by) = (k % nb, k / nb);
            let (cx, cy) = (bx * BLOCK, by * BLOCK);
            let at = |b: &Block, x: usize, y: usize| b.region[(y % BLOCK) * BLOCK + x % BLOCK];
            let here = self.blocks[by * nb + bx];
            let mut east = 0u16;
            if bx + 1 < nb {
                let there = &self.blocks[by * nb + bx + 1];
                let ex = cx + BLOCK - 1;
                for y in cy..(cy + BLOCK).min(n) {
                    let (a, b) = (at(&here, ex, y), at(there, ex + 1, y));
                    if a != 0 && b != 0 {
                        east |= 1 << ((a as usize - 1) * REGIONS + b as usize - 1);
                    }
                }
            }
            let mut south = 0u16;
            if by + 1 < nb {
                let there = &self.blocks[(by + 1) * nb + bx];
                let sy = cy + BLOCK - 1;
                for x in cx..(cx + BLOCK).min(n) {
                    let (a, b) = (at(&here, x, sy), at(there, x, sy + 1));
                    if a != 0 && b != 0 {
                        south |= 1 << ((a as usize - 1) * REGIONS + b as usize - 1);
                    }
                }
            }
            let block = &mut self.blocks[by * nb + bx];
            (block.east, block.south) = (east, south);
        }
    }

    /// A block's open cells in regions (`Block`), and each region's mean
    /// cost; its crossings left to `reblock_cells`. (By the costs to those
    /// who wade, `wade`: only soldiers and the dead search for a way.)
    fn regions(&self, bx: usize, by: usize) -> Block {
        let n = self.n;
        let (cx, cy) = (bx * BLOCK, by * BLOCK);
        let open = |x: usize, y: usize| cx + x < n && cy + y < n && self.wade[(cy + y) * n + cx + x] != 0;
        let mut block = Block::default();
        let (mut sum, mut count) = ([0u32; REGIONS], [0u32; REGIONS]);
        let mut regions = 0usize;
        let mut stack = Vec::new();
        for start in 0..BLOCK * BLOCK {
            if block.region[start] != 0 || !open(start % BLOCK, start / BLOCK) {
                continue;
            }
            regions = (regions + 1).min(REGIONS);
            let r = regions as u8;
            block.region[start] = r;
            stack.push(start);
            while let Some(k) = stack.pop() {
                let (x, y) = (k % BLOCK, k / BLOCK);
                let c = self.wade[(cy + y) * n + cx + x] as u32;
                (sum[r as usize - 1], count[r as usize - 1]) = (sum[r as usize - 1] + c, count[r as usize - 1] + 1);
                let around = [(x + 1 < BLOCK).then(|| k + 1), (x > 0).then(|| k - 1), (y + 1 < BLOCK).then(|| k + BLOCK), (y > 0).then(|| k - BLOCK)];
                for j in around.into_iter().flatten() {
                    if block.region[j] == 0 && open(j % BLOCK, j / BLOCK) {
                        block.region[j] = r;
                        stack.push(j);
                    }
                }
            }
        }
        for r in 0..REGIONS {
            block.cost[r] = if count[r] == 0 { 0 } else { (sum[r] / count[r]).clamp(1, 255) as u8 };
        }
        block
    }

    /// Recomputes the cells touching a pixel rectangle (after building there).
    pub fn rebuild_rect(&mut self, world: &World, x0: i32, y0: i32, x1: i32, y1: i32) {
        let n = self.n as i32;
        let c = CELL as i32;
        let (cx0, cy0) = ((x0 / c - 1).max(0), (y0 / c - 1).max(0));
        let (cx1, cy1) = ((x1 / c + 1).min(n - 1), (y1 / c + 1).min(n - 1));
        let mut land = false;
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                let i = (cy * n + cx) as usize;
                let was = (self.land_shut(cx as usize, cy as usize), self.side_of_way(cx as usize, cy as usize));
                (self.base[i], self.wear[i]) = scan_cell(world, cx as usize, cy as usize);
                land |= was != (self.land_shut(cx as usize, cy as usize), self.side_of_way(cx as usize, cy as usize));
            }
        }
        // (A bridge over a lake or a river, a moat dug into a stream: the
        // room the dead keep there is other.)
        if land {
            self.reroom(cx0 as usize, cy0 as usize, cx1 as usize, cy1 as usize);
        }
        let (ya, yb, xa, xb) = ((cy0 - 2).max(0), (cy1 + 2).min(n - 1), (cx0 - 2).max(0), (cx1 + 2).min(n - 1));
        for cy in ya..=yb {
            for cx in xa..=xb {
                self.cost[(cy * n + cx) as usize] = cell_cost(&self.base, &self.wear, self.n, cx as usize, cy as usize);
            }
        }
        // (A bridge laid, a moat dug into a stream: the dead's margin too.)
        self.reclear((cx0 - 3).max(0) as usize, (cy0 - 3).max(0) as usize, (cx1 + 3).min(n - 1) as usize, (cy1 + 3).min(n - 1) as usize);
        self.reblock_cells(xa as usize, ya as usize, xb as usize, yb as usize);
    }

    /// The costs the dead go by: every open cell alike (since 2026-11-23:
    /// they keep to no road and go round no wood - the way they come is
    /// the straight one, and they trample it themselves, `Game::trample`)
    /// but for the margin they keep from rock and water (`clearance`,
    /// since 2026-11-29);
    /// a cell shut only by a moat or a wall's timber costs COST_CLIMB, one
    /// shut by a stone wall COST_STONE, a stream's COST_WADE.
    pub fn dead_costs(&self) -> Vec<u8> {
        // (On every core: a map's 16 million cells took the tick some 10 ms.)
        (0..self.n * self.n).into_par_iter().map(|i| dead_cost(self.cost[i], self.base[i], self.wear[i], self.clear[i] as u32 + self.wide_of(i))).collect()
    }

    /// `dead_costs` over a window of the grid alone - `w` by `h` cells from
    /// (x0, y0) - row by row (`tide::TideAsk`).
    pub fn dead_costs_in(&self, (x0, y0, w, h): (usize, usize, usize, usize)) -> Vec<u8> {
        let n = self.n;
        let mut out = vec![0u8; w * h];
        out.par_chunks_mut(w.max(1)).enumerate().for_each(|(ly, row)| {
            let from = (y0 + ly) * n + x0;
            for (lx, c) in row.iter_mut().enumerate() {
                *c = dead_cost(self.cost[from + lx], self.base[from + lx], self.wear[from + lx], self.clear[from + lx] as u32);
            }
        });
        out
    }

    #[inline]
    pub fn cost_at(&self, cx: i32, cy: i32) -> u8 {
        if cx < 0 || cy < 0 || cx >= self.n as i32 || cy >= self.n as i32 { 0 } else { self.cost[cy as usize * self.n + cx as usize] }
    }

    /// `cost_at` to those who wade a stream (`wade`): soldiers and the dead.
    #[inline]
    pub fn wade_at(&self, cx: i32, cy: i32) -> u8 {
        if cx < 0 || cy < 0 || cx >= self.n as i32 || cy >= self.n as i32 { 0 } else { self.wade[cy as usize * self.n + cx as usize] }
    }

    /// Is this cell shut by a stream, which soldiers and the dead wade
    /// (not a river: `river_at`)?
    pub fn stream_at(&self, cx: i32, cy: i32) -> bool {
        cx >= 0 && cy >= 0 && cx < self.n as i32 && cy < self.n as i32 && {
            let i = cy as usize * self.n + cx as usize;
            self.cost[i] == 0 && self.base[i] == 0 && self.wear[i] == WADE_MARK
        }
    }

    /// Is this cell shut by a river, which soldiers and the dead wade
    /// (RIVER_WIDEST; soldiers since 2026-12-05)?
    pub fn river_at(&self, cx: i32, cy: i32) -> bool {
        cx >= 0 && cy >= 0 && cx < self.n as i32 && cy < self.n as i32 && {
            let i = cy as usize * self.n + cx as usize;
            self.base[i] == 0 && self.wear[i] == RIVER_MARK
        }
    }

    /// Is this cell open to the dead on foot: open to those who wade
    /// (`wade_at`), or a river's?
    pub fn dead_at(&self, cx: i32, cy: i32) -> bool {
        self.wade_at(cx, cy) != 0 || self.river_at(cx, cy)
    }

    /// A* over the cost grid to those who wade (`wade`: only soldiers and
    /// the dead search) from cell `from` to cell `to`, by the steps a
    /// flow field takes (`build_field`: no corner cut past a blocked cell):
    /// the cells of the cheapest way into `out`, `from` left out and `to`
    /// last (`Search::Found`); `Search::Nowhere` if every cell reachable
    /// was looked at and none is `to`, `Search::TooFar` if it gave up
    /// after `cap` cells. Goal-
    /// directed, so a way round far off - a river by its bridge, a wall by
    /// its gatehouse - costs only the ground it looks at (since 2026-11-22,
    /// the owner's: soldiers stood for good where a short field found none).
    pub fn search(&self, from: (i32, i32), to: (i32, i32), cap: usize, out: &mut Vec<(i32, i32)>) -> Search {
        SEARCH.with_borrow_mut(|scratch| self.search_in(scratch, from, to, cap, out))
    }

    /// `search`, in the thread's own scratch (`Scratch`), in two steps
    /// (since 2026-11-25, the owner's: a magnitude more reach for the same
    /// time). A rough way first, over the grid in blocks of BLOCK cells
    /// (`rough`): none there, none at all - a block is taken as open right
    /// through, and two as joined wherever any open cells of theirs are
    /// side by side, so the rough grid never shuts a way the cells leave
    /// open. Then the cells' way, looked for only in a corridor of blocks
    /// round the rough one (`fine`) - a ring of one, then of three; failing
    /// both, over every cell as before. Ends near each other: the cells'
    /// way at once.
    fn search_in(&self, sc: &mut Scratch, from: (i32, i32), to: (i32, i32), cap: usize, out: &mut Vec<(i32, i32)>) -> Search {
        out.clear();
        if self.wade_at(from.0, from.1) == 0 || self.wade_at(to.0, to.1) == 0 {
            return Search::Nowhere;
        }
        let b = BLOCK as i32;
        if (from.0 - to.0).abs().max((from.1 - to.1).abs()) <= 2 * b || self.nb == 0 {
            return self.fine(sc, from, to, cap, None, out);
        }
        match self.rough(sc, from, to, cap / BLOCK) {
            Search::Found => {}
            other => return other,
        }
        for ring in [1, 3] {
            let mark = self.mark_corridor(sc, ring);
            if self.fine(sc, from, to, cap, Some(mark), out) == Search::Found {
                return Search::Found;
            }
        }
        self.fine(sc, from, to, cap, None, out)
    }

    /// A* over the rough grid's regions from the cell `from`'s to the cell
    /// `to`'s, its way's blocks into `Scratch::way`. TooFar after `cap`
    /// regions.
    fn rough(&self, sc: &mut Scratch, from: (i32, i32), to: (i32, i32), cap: usize) -> Search {
        use std::cmp::Reverse;
        let (nb, b) = (self.nb as i32, BLOCK as i32);
        let nodes_wanted = self.blocks.len() * REGIONS;
        if sc.rough.len() < nodes_wanted {
            sc.rough = vec![Node::default(); nodes_wanted];
            sc.rough_mark = 0;
        }
        let mark = next_mark(&mut sc.rough, &mut sc.rough_mark);
        let (nodes, open) = (&mut sc.rough, &mut sc.open);
        open.clear();
        sc.way.clear();
        // A region by its block and number (from 0), as one key.
        let node = |(x, y): (i32, i32)| {
            let k = ((y / b) * nb + x / b) as usize;
            let r = self.blocks[k].region[((y % b) * b + x % b) as usize];
            (k * REGIONS + r as usize - 1) as u32
        };
        let (start, goal) = (node(from), node(to));
        let goal_block = (to.0 / b, to.1 / b);
        // (As the cells' search guesses, a block's width of grass a step.)
        let floor = 2 * COST_GRASS * BLOCK as u32;
        let guess = |x: i32, y: i32| {
            let (dx, dy) = ((x - goal_block.0).unsigned_abs(), (y - goal_block.1).unsigned_abs());
            let (lo, hi) = (dx.min(dy), dx.max(dy));
            floor * (7 * lo + 5 * (hi - lo))
        };
        let block_xy = |k: u32| {
            let bk = k as i32 / REGIONS as i32;
            (bk % nb, bk / nb)
        };
        nodes[start as usize] = Node { mark, g: 0, came: u32::MAX, done: false };
        let (sx, sy) = block_xy(start);
        open.push(Reverse((guess(sx, sy), 0, start)));
        let mut looked = 0;
        while let Some(Reverse((_, g, k))) = open.pop() {
            if nodes[k as usize].g != g {
                continue;
            }
            if k == goal {
                let mut c = k;
                while c != u32::MAX {
                    sc.way.push(c / REGIONS as u32);
                    c = nodes[c as usize].came;
                }
                return Search::Found;
            }
            looked += 1;
            if looked > cap {
                return Search::TooFar;
            }
            let (x, y) = block_xy(k);
            let (bk, r) = ((k as usize) / REGIONS, (k as usize) % REGIONS);
            let here = &self.blocks[bk];
            let c0 = here.cost[r] as u32;
            // The regions it is beside: east and south by its own bits,
            // west and north by the neighbour's.
            let mut next = |nbk: usize, links: u16, mine_first: bool| {
                for o in 0..REGIONS {
                    let bit = if mine_first { r * REGIONS + o } else { o * REGIONS + r };
                    if links & (1 << bit) == 0 {
                        continue;
                    }
                    let nk = (nbk * REGIONS + o) as u32;
                    let ng = g + (c0 + self.blocks[nbk].cost[o] as u32) * 5 * BLOCK as u32;
                    let node = &mut nodes[nk as usize];
                    if node.mark != mark || ng < node.g {
                        *node = Node { mark, g: ng, came: k, done: false };
                        let (nx, ny) = (nbk as i32 % nb, nbk as i32 / nb);
                        open.push(Reverse((ng + guess(nx, ny), ng, nk)));
                    }
                }
            };
            if x + 1 < nb {
                next(bk + 1, here.east, true);
            }
            if y + 1 < nb {
                next(bk + nb as usize, here.south, true);
            }
            if x > 0 {
                next(bk - 1, self.blocks[bk - 1].east, false);
            }
            if y > 0 {
                next(bk - nb as usize, self.blocks[bk - nb as usize].south, false);
            }
        }
        Search::Nowhere
    }

    /// Marks the corridor round the rough way (`Scratch::way`): its blocks
    /// and those within `ring` of them. Its number.
    fn mark_corridor(&self, sc: &mut Scratch, ring: i32) -> u32 {
        let nb = self.nb as i32;
        if sc.corridor.len() < self.blocks.len() {
            sc.corridor = vec![0; self.blocks.len()];
            sc.corridor_mark = 0;
        }
        sc.corridor_mark = sc.corridor_mark.wrapping_add(1);
        if sc.corridor_mark == 0 {
            sc.corridor.iter_mut().for_each(|m| *m = 0);
            sc.corridor_mark = 1;
        }
        let mark = sc.corridor_mark;
        for &k in &sc.way {
            let (x, y) = (k as i32 % nb, k as i32 / nb);
            for by in (y - ring).max(0)..=(y + ring).min(nb - 1) {
                for bx in (x - ring).max(0)..=(x + ring).min(nb - 1) {
                    sc.corridor[(by * nb + bx) as usize] = mark;
                }
            }
        }
        mark
    }

    /// A* over the cells from `from` to `to` - in the corridor marked
    /// `corridor` only, if one is given - every cell reached kept in flat
    /// arrays over a window of SEARCH_WINDOW cells round the two ends, marked
    /// by the search's number so nothing is cleared between searches (a hash
    /// map of the cells reached before 2026-11-25). A way that would leave
    /// the window is out of reach (`TooFar`).
    fn fine(&self, sc: &mut Scratch, from: (i32, i32), to: (i32, i32), cap: usize, corridor: Option<u32>, out: &mut Vec<(i32, i32)>) -> Search {
        use std::cmp::Reverse;
        out.clear();
        let n = self.n as i32;
        // (Over the costs to those who wade: soldiers and the dead search.
        // A bridge was searched as the ground till 2026-12-06, when it cost
        // ten times it; it costs as a road since.)
        let cost = |x: i32, y: i32| self.wade_at(x, y) as u32;
        // The window: SEARCH_WINDOW square (the whole grid, if smaller),
        // centred between the two ends; both must be in it.
        let w = SEARCH_WINDOW.min(self.n) as i32;
        let corner = |a: i32, b: i32| ((a + b) / 2 - w / 2).clamp(0, n - w);
        let (ox, oy) = (corner(from.0, to.0), corner(from.1, to.1));
        let inside = |x: i32, y: i32| x >= ox && y >= oy && x < ox + w && y < oy + w;
        if !inside(from.0, from.1) || !inside(to.0, to.1) {
            return Search::TooFar;
        }
        let cells = (w * w) as usize;
        if sc.nodes.len() < cells {
            sc.nodes = vec![Node::default(); cells];
            sc.mark = 0;
        }
        let mark = next_mark(&mut sc.nodes, &mut sc.mark);
        let (nodes, open, lane) = (&mut sc.nodes, &mut sc.open, &sc.corridor);
        open.clear();
        let (b, nb) = (BLOCK as i32, self.nb as i32);
        let in_lane = |x: i32, y: i32| corridor.is_none_or(|m| lane[((y / b) * nb + x / b) as usize] == m);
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
        // (Each cell by its place in the window; the heap keeps the place on
        // the whole grid too, to order ties as the search always has.)
        let key = |x: i32, y: i32| (y * n + x) as u32;
        let local = |x: i32, y: i32| ((y - oy) * w + (x - ox)) as usize;
        let start = key(from.0, from.1);
        nodes[local(from.0, from.1)] = Node { mark, g: 0, came: u32::MAX, done: false };
        open.push(Reverse((guess(from.0, from.1), 0u32, start)));
        let (mut looked, mut clipped) = (0, false);
        while let Some(Reverse((_, g, k))) = open.pop() {
            let (x, y) = (k as i32 % n, k as i32 / n);
            // (Once looked at from, never again: the guess - grass all the
            // way - is over the true cost on roads, and every cheaper way
            // found to a cell looked at again and all beyond it combed the
            // ground many times over.)
            let here = &mut nodes[local(x, y)];
            if here.g != g || here.done {
                continue;
            }
            here.done = true;
            if (x, y) == to {
                let mut c = k;
                while c != start {
                    let (cx, cy) = (c as i32 % n, c as i32 / n);
                    out.push((cx, cy));
                    c = nodes[local(cx, cy)].came;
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
                if c1 == 0 || diagonal && (cost(x + dx, y) == 0 || cost(x, y + dy) == 0) || !in_lane(nx, ny) {
                    continue;
                }
                if !inside(nx, ny) {
                    clipped = true;
                    continue;
                }
                let ng = g + (c0 + c1) * if diagonal { 7 } else { 5 };
                let node = &mut nodes[local(nx, ny)];
                if node.mark != mark || (ng < node.g && !node.done) {
                    *node = Node { mark, g: ng, came: k, done: false };
                    open.push(Reverse((ng + guess(nx, ny), ng, key(nx, ny))));
                }
            }
        }
        // (Shut in by the window's edge, not by the ground: out of reach.)
        if clipped { Search::TooFar } else { Search::Nowhere }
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
    build_field_floored(cost, n, goal, radius, 0)
}

/// As `build_field`, every open cell costing at least `floor`: a company's
/// march, with `floor` COST_GRASS, goes the straight way rather than by a
/// road - it marches no faster on one (the owner, 2026-12-16: "troops
/// should prefer to take a straightest route").
pub fn build_field_floored(cost: &[u8], n: usize, goal: (usize, usize), radius: Option<usize>, floor: u8) -> Field {
    let mut work = FieldWork::new(cost, n, goal, radius);
    if floor > 0 {
        work.local.iter_mut().filter(|c| **c > 0).for_each(|c| *c = (*c).max(floor));
    }
    work.work(usize::MAX);
    work.field()
}

/// A flow field being worked out (`build_field` does it in one go). It can
/// be worked on a little at a time - so many cells, then left till later -
/// and comes out the same however it is cut up: in a browser, where there
/// is one thread, the fields are worked out a little each tick
/// (`sim::work_fields`) rather than holding the page still.
pub struct FieldWork {
    /// The window: its corner on the map, and its size.
    at: (usize, usize, usize, usize),
    /// The window's costs, padded by a shut cell each side, `pw` across.
    pw: usize,
    local: Vec<u8>,
    pdir: Vec<u8>,
    dist: Vec<u32>,
    buckets: Vec<Vec<u32>>,
    /// Cells waiting in the buckets, and the distance reached.
    queued: usize,
    d: u32,
}

/// The largest step is (255 + 255) * 7 < BUCKETS, so a circular array suffices.
const BUCKETS: usize = 4096;

impl FieldWork {
    /// The work set up: nothing worked out yet.
    pub fn new(cost: &[u8], n: usize, goal: (usize, usize), radius: Option<usize>) -> FieldWork {
        let (x0, y0, x1, y1) = match radius {
            Some(r) => (goal.0.saturating_sub(r), goal.1.saturating_sub(r), (goal.0 + r + 1).min(n), (goal.1 + r + 1).min(n)),
            None => (0, 0, n, n),
        };
        let (w, h) = (x1 - x0, y1 - y0);
        let pw = w + 2;
        // (A goal that is shut: a field of nowhere to go, with nothing to work out.)
        if cost[goal.1 * n + goal.0] == 0 {
            return FieldWork { at: (x0, y0, w, h), pw, local: Vec::new(), pdir: vec![DIR_NONE; pw * (h + 2)], dist: Vec::new(), buckets: Vec::new(), queued: 0, d: 0 };
        }
        // The window padded by a shut cell each side.
        let mut local = vec![0u8; pw * (h + 2)];
        for ly in 0..h {
            let row = (ly + y0) * n + x0;
            local[(ly + 1) * pw + 1..(ly + 1) * pw + 1 + w].copy_from_slice(&cost[row..row + w]);
        }
        let mut pdir = vec![DIR_NONE; local.len()];
        let mut dist = vec![u32::MAX; local.len()];
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); BUCKETS];
        let g = (goal.1 - y0 + 1) * pw + (goal.0 - x0 + 1);
        dist[g] = 0;
        pdir[g] = DIR_GOAL;
        buckets[0].push(g as u32);
        FieldWork { at: (x0, y0, w, h), pw, local, pdir, dist, buckets, queued: 1, d: 0 }
    }

    /// The work set up for a field with many goals (`tide::TideAsk`): over
    /// `cost`, the costs of a window of the grid alone - `at`, its corner
    /// and size in cells - toward the nearest of `seeds`, cells of the
    /// window (row by row) that are open.
    pub fn seeded(cost: &[u8], at: (usize, usize, usize, usize), seeds: impl Iterator<Item = usize>) -> FieldWork {
        let (_, _, w, h) = at;
        let pw = w + 2;
        let mut local = vec![0u8; pw * (h + 2)];
        for ly in 0..h {
            local[(ly + 1) * pw + 1..(ly + 1) * pw + 1 + w].copy_from_slice(&cost[ly * w..(ly + 1) * w]);
        }
        let mut pdir = vec![DIR_NONE; local.len()];
        let mut dist = vec![u32::MAX; local.len()];
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); BUCKETS];
        let mut queued = 0;
        for k in seeds {
            let g = (k / w + 1) * pw + k % w + 1;
            if local[g] != 0 && dist[g] != 0 {
                (dist[g], pdir[g]) = (0, DIR_GOAL);
                buckets[0].push(g as u32);
                queued += 1;
            }
        }
        FieldWork { at, pw, local, pdir, dist, buckets, queued, d: 0 }
    }

    /// How far each cell of the window is from the goal, as the field goes
    /// (the costs of the cells stepped from and onto, 5 times straight, 7
    /// aslant: 50 a pixel over open ground to the dead); u32::MAX where no
    /// way leads.
    pub fn heights(&self) -> Vec<u32> {
        let ((_, _, w, h), pw) = (self.at, self.pw);
        let mut out = vec![u32::MAX; w * h];
        if self.dist.is_empty() {
            return out;
        }
        for ly in 0..h {
            out[ly * w..(ly + 1) * w].copy_from_slice(&self.dist[(ly + 1) * pw + 1..(ly + 1) * pw + 1 + w]);
        }
        out
    }

    /// Works on, through at most `most` cells and then to the end of the
    /// distance it is at. How many cells it went through; none left when
    /// the field is whole (`done`).
    pub fn work(&mut self, most: usize) -> usize {
        self.work_on(most, u32::MAX)
    }

    /// Works on till every cell nearer the goals than `stop` has its way:
    /// further goals, `stop` from the first (`goal_from_here`), are then
    /// set (`tide::TideAsk`: a wall's face, as far from the town as the
    /// wall takes to climb).
    pub fn work_to(&mut self, stop: u32) {
        self.work_on(usize::MAX, stop);
        self.d = self.d.max(stop);
    }

    /// A further goal: cell `k` of the window (row by row), as far from
    /// the first goals as the work has come (`work_to`), its way `dir` -
    /// if no way found till now is as short.
    pub fn goal_from_here(&mut self, k: usize, dir: u8) {
        let (_, _, w, _) = self.at;
        let g = (k / w + 1) * self.pw + k % w + 1;
        if !self.local.is_empty() && self.local[g] != 0 && self.dist[g] > self.d {
            (self.dist[g], self.pdir[g]) = (self.d, dir);
            self.buckets[self.d as usize & (BUCKETS - 1)].push(g as u32);
            self.queued += 1;
        }
    }

    fn work_on(&mut self, most: usize, stop: u32) -> usize {
        let pw = self.pw;
        // Each way's step, and its two parts (for the corners it passes).
        let across: [isize; 8] = DIRS.map(|(dx, _)| dx as isize);
        let down: [isize; 8] = DIRS.map(|(_, dy)| dy as isize * pw as isize);
        let step: [isize; 8] = std::array::from_fn(|k| across[k] + down[k]);
        let (local, pdir, dist, buckets) = (&self.local, &mut self.pdir, &mut self.dist, &mut self.buckets);
        let (mut queued, mut d, mut worked) = (self.queued, self.d, 0usize);
        while queued > 0 && worked < most && d < stop {
            let slot = d as usize & (BUCKETS - 1);
            let mut items = std::mem::take(&mut buckets[slot]);
            worked += items.len();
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
        (self.queued, self.d) = (queued, d);
        worked
    }

    /// Whether the field is whole.
    pub fn done(&self) -> bool {
        self.queued == 0
    }

    /// The field, as far as it has been worked out.
    pub fn field(&self) -> Field {
        let ((x0, y0, w, h), pw) = (self.at, self.pw);
        let mut dir = vec![DIR_NONE; w * h];
        for ly in 0..h {
            dir[ly * w..(ly + 1) * w].copy_from_slice(&self.pdir[(ly + 1) * pw + 1..(ly + 1) * pw + 1 + w]);
        }
        Field { x0, y0, w, h, dir }
    }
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

    /// A grid of open grass `n` cells a side with some cells shut, each by
    /// its mark; its dead's costs.
    fn dead_grid(n: usize, shut: &[(usize, usize, u8)], decks: &[(usize, usize)]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let (mut base, mut wear) = (vec![COST_GRASS as u8; n * n], vec![0u8; n * n]);
        for &(x, y, mark) in shut {
            (base[y * n + x], wear[y * n + x]) = (0, mark);
        }
        for &(x, y) in decks {
            base[y * n + x] = COST_BRIDGE as u8;
        }
        let dead = (0..n * n).map(|i| dead_cost(base[i], base[i], wear[i], clearance(&base, &wear, n, i % n, i / n) as u32)).collect();
        (base, wear, dead)
    }

    /// The dead keep off natural hard ground (siege-plan.md, R1): a cell
    /// costs them more the nearer a mountain's rock it lies - one, two,
    /// three cells off - and beside water; nothing more beside a house or
    /// a wall, which are what they come for, nor on a bridge's deck; a
    /// stream's own cells cost what they did.
    #[test]
    fn the_dead_pay_for_ground_close_to_rock_and_water() {
        let n = 24;
        let column = |x: usize, mark: u8| (0..n).map(move |y| (x, y, mark));
        // Rock down column 4, a house's wall down 12, a stone wall down 20.
        let shut: Vec<(usize, usize, u8)> = column(4, ROCK_MARK).chain(column(12, 0)).chain(column(20, STONE_MARK)).collect();
        let (.., dead) = dead_grid(n, &shut, &[]);
        let at = |x: usize| dead[10 * n + x] as u32;
        assert_eq!([at(5), at(6), at(7), at(8)], [COST_GRASS + CLEAR_ROCK[0], COST_GRASS + CLEAR_ROCK[1], COST_GRASS + CLEAR_ROCK[2], COST_GRASS], "one to four cells off the rock");
        assert_eq!([at(11), at(13), at(19), at(21)], [COST_GRASS; 4], "beside a house, beside a wall");
        assert_eq!((at(12), at(20)), (0, COST_STONE), "the house shut, the wall a wall");
        // A lake's shore down column 4; a stream down 12 with a deck over
        // it at row 10; rock beside the stream at row 3.
        let shut: Vec<(usize, usize, u8)> = column(4, SHORE_MARK).chain(column(12, WADE_MARK).filter(|c| c.1 != 10)).chain([(13, 3, ROCK_MARK)]).collect();
        let (.., dead) = dead_grid(n, &shut, &[(12, 10)]);
        let at = |x: usize, y: usize| dead[y * n + x] as u32;
        assert_eq!([at(5, 16), at(6, 16)], [COST_GRASS + CLEAR_BANK, COST_GRASS], "a shore's margin is one cell");
        assert_eq!([at(11, 16), at(12, 16), at(13, 16)], [COST_GRASS + CLEAR_BANK, COST_WADE, COST_GRASS + CLEAR_BANK], "a stream: its banks dear, its own cells as they were");
        assert_eq!(at(12, 10), COST_GRASS, "a deck costs no more for the water under it");
        assert_eq!(at(12, 4), COST_WADE + CLEAR_ROCK[0], "a stream's cell beside rock");
    }

    /// A pass two cells wide between rock is dear and still a way: the
    /// margin shuts nothing.
    #[test]
    fn a_narrow_pass_is_still_a_way_for_the_dead() {
        let n = 32;
        let shut: Vec<(usize, usize, u8)> = (0..n).filter(|&y| y != 15 && y != 16).map(|y| (16, y, ROCK_MARK)).collect();
        let (.., dead) = dead_grid(n, &shut, &[]);
        assert_eq!(dead[15 * n + 16] as u32, COST_GRASS + CLEAR_ROCK[0]);
        let field = build_field(&dead, n, (28, 15), None);
        assert_ne!(field.dir_at(4, 15), DIR_NONE, "through the pass to the far side");
    }
}

/// Is this pixel water soldiers and the dead wade (`Game::wades`, the
/// dead's `Lay::wades`): a stream's shallow water, or a river's, shallow or
/// deep (RIVER_WIDEST: the dead since 2026-11-29, soldiers since
/// 2026-12-05) - in the cell or beside it, its edge in a cell left open. A
/// lake's and the sea's are nobody's.
pub fn wades(world: &World, nav: &Nav, x: f32, y: f32) -> bool {
    if !world.inside(x as i32, y as i32) {
        return false;
    }
    let g = world.ground[world.idx(x as usize, y as usize)];
    if g != G_WATER && g != G_DEEP {
        return false;
    }
    let c = CELL as i32;
    let (cx, cy) = (x as i32 / c, y as i32 / c);
    // (A river's water in a river's own cell, or in an open cell beside
    // one - not in a shut cell beside it: at a river's mouth that is the
    // lake's, with no way on, and one pushed in there stood in it.)
    let own = nav.river_at(cx, cy);
    let open = nav.cost_at(cx, cy) != 0;
    // (And a stream too thin to shut its own cell - a pixel or two of it
    // across rock: the walking grid has the cell open and leads the way
    // over it, so its water is waded. Till 2026-12-07 it was not, and a
    // lair's dead chasing soldiers over such a stream stood on its bank in
    // a heap, the owner's save.)
    g == G_WATER && open || (-1..=1).any(|dy| (-1..=1).any(|dx| g == G_WATER && nav.stream_at(cx + dx, cy + dy) || (own || open) && nav.river_at(cx + dx, cy + dy)))
}
