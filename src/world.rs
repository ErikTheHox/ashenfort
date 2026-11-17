//! The world: four byte layers over a square pixel map, plus map generation.

use crate::config::*;
use crate::rng::{fbm, hash01, hash2, smoothstep};
use crate::terrain::{erode, Grid};
use crate::time::WINTER;
use rayon::prelude::*;

// Ground types. Each behaves differently: see `fertility`, `pace`, `can_build`.
pub const G_GRASS: u8 = 0; // lush: the best farmland
pub const G_GRASS_DRY: u8 = 1; // poor soil
pub const G_DIRT: u8 = 2; // bare earth: middling soil
pub const G_ROCK: u8 = 3; // grows nothing, slow going; mines quarry it for stone
pub const G_COAL: u8 = 4; // a coal seam in the rock
pub const G_IRON: u8 = 5; // a vein of iron ore in the rock
pub const G_SAND: u8 = 6; // grows nothing, slower still
pub const G_GRAVEL: u8 = 7; // what a quarry leaves behind
pub const G_MARSH: u8 = 8; // very slow, and too wet to build on
pub const G_WATER: u8 = 9;
pub const G_DEEP: u8 = 10;
pub const G_ROAD: u8 = 11; // an old road: packed for good, never grown over
pub const G_MOUNTAIN: u8 = 12; // a mountain range: nobody crosses it, nothing is built on it
pub const G_SEA: u8 = 13; // the open sea: deep, and it never freezes
pub const G_DITCH: u8 = 14; // a drain mill's ditch: a thin stream, waded slowly, never built on
pub const GROUND_KINDS: usize = 15;
pub const GROUND_NAMES: [&str; GROUND_KINDS] = ["lush", "dry", "dirt", "rock", "coal", "iron", "sand", "gravel", "marsh", "water", "deep", "road", "mountain", "sea", "ditch"];

/// How well crops do on this ground, 0..=100. Zero: nothing grows.
#[inline]
pub fn fertility(g: u8) -> u32 {
    [100, 50, 75, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0][g as usize]
}

/// Walking speed on this ground relative to grass.
#[inline]
pub fn pace(g: u8) -> f32 {
    [1.0, 1.0, 1.0, 0.85, 0.85, 0.85, 0.75, 0.9, 0.5, 0.3, 0.3, OLD_ROAD_PACE, 0.0, 0.0, 0.5][g as usize]
}

#[inline]
pub fn can_build(g: u8) -> bool {
    g < G_MARSH
}

/// Packed road, whether worn in by feet or an old road.
#[inline]
pub fn is_road(g: u8, wear: u8) -> bool {
    g == G_ROAD || wear >= WEAR_DIRT
}

/// Ground anyone can walk on: not water, not a mountain.
#[inline]
pub fn passable(g: u8) -> bool {
    !is_water(g) && g != G_MOUNTAIN
}

/// Rock of any kind: stone, coal or iron.
#[inline]
pub fn is_rocky(g: u8) -> bool {
    (G_ROCK..=G_IRON).contains(&g)
}

// Cover: fields, then building materials. A crop pixel holds which crop it is
// and how far it has grown: crop * 8 + stage, stage 1 (just sown) to 7 (ripe),
// so the five crops take 0..40.
// Reaped or dead it is C_STUBBLE.
pub const C_NONE: u8 = 0;
pub const CROPS: usize = 5;
pub const WHEAT: u8 = 0;
pub const POTATO: u8 = 1;
pub const HEMP: u8 = 2;
pub const HOPS: u8 = 3;
pub const BARLEY: u8 = 4;
/// A farm may keep animals instead of growing a crop.
pub const CATTLE: u8 = 5;
pub const SHEEP: u8 = 6;
pub const PIGS: u8 = 7;
pub const FARM_KINDS: usize = 8;
pub const FARM_NAMES: [&str; FARM_KINDS] = ["WHEAT", "POTATOES", "HEMP", "HOPS", "BARLEY", "CATTLE", "SHEEP", "PIGS"];
pub const STAGE_SOWN: u8 = 1;
pub const STAGE_RIPE: u8 = 7;
pub const C_STUBBLE: u8 = 40;
/// The planks in front of a house door: walked on, never sown.
pub const C_PORCH: u8 = 41;
/// A pasture fence: nothing is sown across it, and nobody walks through it.
pub const C_FENCE: u8 = 42;
/// A house's kitchen garden: rows of vegetables behind the back wall.
pub const C_GARDEN: u8 = 43;
/// A fence along a field's edge where it meets a road: it keeps the road off
/// the crop. Unlike a pen's fence it can be climbed, but it is slow going.
pub const C_FIELD_FENCE: u8 = 46;
/// Loose stones lying on the ground: picked up by anyone with nothing better
/// to do, and gone for good once they are.
pub const C_STONES: u8 = 47;
/// A wooden bridge's planks, and its rails: walked on, over the water.
pub const C_BRIDGE: u8 = 44;
pub const C_RAIL: u8 = 45;
/// Everything from here up is part of a building and blocks movement.
pub const C_BUILDING: u8 = 48;
pub const M_EDGE: u8 = 48;
/// Four roof styles, five shades each from brightest to darkest:
/// M_ROOF + style * ROOF_SHADES + shade. The shade is how squarely that face
/// of the roof looks toward the world's one light, in the north-west.
pub const M_ROOF: u8 = 49;
pub const ROOF_SHADES: u8 = 5;
pub const M_ROOF_END: u8 = 69;
pub const M_RIDGE: u8 = 69;
pub const M_CHIMNEY: u8 = 70;
pub const M_DOOR: u8 = 71;
pub const M_STONE: u8 = 72;
pub const M_EMBER: u8 = 73;
pub const M_HAY: u8 = 74;
pub const M_BANNER: u8 = 75;
pub const M_ASH: u8 = 76;
/// A building site: bare earth inside a timber frame.
pub const M_SITE: u8 = 77;
pub const M_FRAME: u8 = 78;
// From here on, things that lie open to the sky.
pub const M_LOGS: u8 = 79;
pub const M_HIDE: u8 = 80;
pub const M_ORE: u8 = 81;
/// A silo's wall, a stone mine's spoil heap and an iron mine's ore heap, each
/// as lit side then dark side.
pub const M_SILO: u8 = 82;
pub const M_SPOIL: u8 = 84;
pub const M_RUST: u8 = 86;
/// Bee hives: the box, and its lid.
pub const M_HIVE: u8 = 88;
/// The water down a well.
pub const M_WELL: u8 = 90;
/// A brewery's copper vats.
pub const M_VAT: u8 = 91;
/// A horse paddock's trodden earth.
pub const M_PADDOCK: u8 = 92;
/// A roof window: dark glass by day, lit from within at night.
pub const M_WINDOW: u8 = 93;
/// A rain barrel: its staves, then the rim on the side toward the light.
pub const M_BARREL: u8 = 94;
/// A washing line, and the laundry on it in three colours.
pub const M_LINE: u8 = 96;
pub const M_CLOTH: u8 = 97;
/// The mortar between the blocks of a stone wall.
pub const M_MORTAR: u8 = 100;
/// A lantern on its post.
pub const M_LANTERN: u8 = 101;
/// A kitchen garden within a house's own square: part of the building's
/// footprint, but drawn as a garden and standing no higher than the ground.
pub const M_GARDEN: u8 = 102;
/// A palisade: pointed stakes along its two faces, the planked walkway
/// between them; and a gate's leaves, which the living pass through and the
/// dead do not.
pub const M_STAKE: u8 = 103;
pub const M_WALK: u8 = 104;
pub const M_GATE: u8 = 105;
/// Every other stake catches the light.
pub const M_STAKE_LIT: u8 = 106;
/// A grave's mound: fresh earth, and grown over.
pub const M_GRAVE: u8 = 107;
pub const M_GRAVE_OLD: u8 = 108;
/// A moat's water, between its banks.
pub const M_MOAT: u8 = 109;
pub const MATERIALS: usize = 110;

/// Part of a wall or a gate? Pieces of wall may overlap one another.
#[inline]
pub fn is_wall(c: u8) -> bool {
    matches!(c, M_STAKE | M_STAKE_LIT | M_WALK | M_GATE)
}

/// Does this cover stand up from the ground - a building, not its garden?
#[inline]
pub fn stands_up(c: u8) -> bool {
    c >= C_BUILDING && c != M_GARDEN
}

/// Materials that lie open to the sky, so snow settles on them.
#[inline]
pub fn takes_snow(m: u8) -> bool {
    (M_ROOF..M_ROOF_END).contains(&m) || (M_LOGS..=M_HIVE + 1).contains(&m) || m == M_GRAVE || m == M_GRAVE_OLD
}

/// A growing (or ripe) crop of any kind.
#[inline]
pub fn is_crop(c: u8) -> bool {
    c < C_STUBBLE && c & 7 != 0
}

#[inline]
pub fn is_ripe(c: u8) -> bool {
    c < C_STUBBLE && c & 7 == STAGE_RIPE
}

/// Which crop a crop pixel is.
#[inline]
pub fn crop_of(c: u8) -> u8 {
    c >> 3
}

#[inline]
pub fn is_bridge(c: u8) -> bool {
    c == C_BRIDGE || c == C_RAIL
}

#[inline]
pub fn is_field(c: u8) -> bool {
    is_crop(c) || c == C_STUBBLE
}

// Canopy: 0 = none, then three shades (lit, mid, dark) each of two deciduous
// species (1-3, 4-6) and conifers (7-9).
pub const CANOPY_KINDS: usize = 10;

pub struct World {
    /// The old roads' bridges, bank to bank, as laid.
    pub old_bridges: Vec<((f32, f32), (f32, f32))>,
    pub size: usize,
    pub ground: Vec<u8>,
    pub cover: Vec<u8>,
    pub wear: Vec<u8>,
    pub canopy: Vec<u8>,
    /// One flag per CHUNK x CHUNK block: true if any pixel in it may have wear.
    pub chunk_worn: Vec<bool>,
    /// Wheel ruts, how deep each pixel is worn by cart wheels (0..=255), kept
    /// only for the chunks a cart has crossed. Only to look at: walking and
    /// sowing go by `wear`.
    pub ruts: Vec<Option<Box<[u8]>>>,
    /// True if something that affects walking cost changed in the chunk since
    /// navigation last looked at it.
    pub chunk_dirty: Vec<bool>,
    /// True if the chunk may hold growing crops.
    pub chunk_crop: Vec<bool>,
    /// Pixels of loose stones in each chunk (at most; stones built over are
    /// found out the next time the chunk is searched), and on the whole map.
    pub chunk_stones: Vec<u16>,
    pub stones_left: u32,
    /// The lie of the land: a height 0..=255 for every RELIEF_CELL square,
    /// for shading slopes and for where snow settles first.
    pub relief: Vec<u8>,
    /// Seed of the generated map; 0 and `natural_forest` false for a blank world.
    pub seed: u32,
    /// Whether forest is this land's natural state, so trees return when it is left alone.
    pub natural_forest: bool,
    /// The nodes mines stand on: position and the ore (G_ROCK, G_COAL, G_IRON).
    pub nodes: Vec<(f32, f32, u8)>,
    /// The old roads' gates at the map's edge (empty: one road from each
    /// side, `World::gate`), and the ways into the valley the game starts in:
    /// the middle of each, and the way out from it.
    pub gates: Vec<(f32, f32)>,
    pub ways_in: Vec<((f32, f32), (f32, f32))>,
}

/// The river: how far it swings from side to side and over what length (long
/// sweeps, with tighter bends on top), how far from the start it passes, its
/// half width in pixels where it runs as a stream, and how wide it spreads
/// where it opens into a lake-like pool (up to 96 pixels across).
const RIVER_SWING: f32 = 1100.0;
const RIVER_BEND: f32 = 1400.0;
const RIVER_WIGGLE: (f32, f32) = (160.0, 280.0);
const RIVER_PASS: f32 = 260.0;
const RIVER_HALF_WIDTH: (f32, f32) = (4.8, 10.8);
const RIVER_POOL: f32 = 75.0;
/// No lake forms within LAKE_GAP of a river's banks, so the only lakes a
/// river runs through are its own pools - one way in, one way out. Marsh
/// lies only within MARSH_REACH of a river's banks.
const LAKE_GAP: f32 = 150.0;
const MARSH_REACH: f32 = 45.0;
/// The lakes' noise is this coarse: the larger, the larger the lakes - and
/// coarser still out beyond a valley's range, over LAKE_BLEND.
const LAKE_SCALE: f32 = 560.0;
const LAKE_SCALE_WILD: f32 = 1100.0;
const LAKE_BLEND: f32 = 400.0;
/// How sharply the river turns is measured over this many pixels either way;
/// a turn that bows this far out of line doubles its width, and a sharper one
/// up to triples it. Straight stretches stay narrow.
const RIVER_BEND_SPAN: usize = 40;
const RIVER_BEND_WIDEN: f32 = 6.0;
const RIVER_BEND_MOST: f32 = 2.0;
/// Where an arm runs this close to the main stream - a strip of land
/// narrower than this between them - the two run as one; and below where an
/// arm joins, the river is this much wider.
const RIVER_MERGE: f32 = 24.0;
const RIVER_JOIN_WIDEN: f32 = 0.35;

/// Where a river runs: its centre across the map, at every step along it.
/// It flows one way from edge to edge, never doubling back and never closing
/// a loop. Here and there an arm comes in from the edge to join it, and below
/// the join the river runs wider.
struct River {
    /// Whether it runs west to east (else north to south).
    across: bool,
    /// Centre line of each channel at every point along: the main stream and
    /// its side channels, with each one's half width.
    channels: Vec<Vec<(f32, f32)>>,
    /// How far the main stream bows at each point, and to which side.
    bends: Vec<f32>,
    /// For each side channel at every point along: how much of the land
    /// between it and the main stream is water, out from its inner bank.
    fills: Vec<Vec<f32>>,
}

impl River {
    /// A river across the map, west to east or north to south (`across`, or
    /// as the seed has it), swinging `swing` from side to side.
    fn new(size: usize, seed: u32, across: Option<bool>, swing: f32) -> River {
        let half = size as f32 / 2.0;
        let across = across.unwrap_or(hash01(seed, 7, 0x79) < 0.5);
        let raw = |t: f32| {
            (fbm(t / RIVER_BEND, 0.5, 3, seed ^ 0x77) - 0.5) * 2.0 * swing
                + (fbm(t / RIVER_WIGGLE.1, 2.5, 2, seed ^ 0x7B) - 0.5) * 2.0 * RIVER_WIGGLE.0
        };
        // Passing the start a little way off, on one side or the other.
        let side = if hash01(seed, 8, 0x79) < 0.5 { 1.0 } else { -1.0 };
        let shift = half + side * RIVER_PASS - raw(half);
        // A stream that narrows and widens, and here and there opens into a
        // pool - a lake of its own.
        let stream = |t: f32| RIVER_HALF_WIDTH.0 + (RIVER_HALF_WIDTH.1 - RIVER_HALF_WIDTH.0) * smoothstep(0.3, 0.7, fbm(t / 300.0, 1.5, 2, seed ^ 0x7A));
        let pool = |t: f32| smoothstep(0.60, 0.74, fbm(t / 900.0, 3.5, 2, seed ^ 0x7C));
        let centre: Vec<f32> = (0..size).map(|t| raw(t as f32) + shift).collect();
        // Water spreads on the bends: the sharper the turn, the wider the river.
        let bow = |t: usize| {
            let (a, b) = (t.saturating_sub(RIVER_BEND_SPAN), (t + RIVER_BEND_SPAN).min(size - 1));
            (centre[a] + centre[b]) / 2.0 - centre[t]
        };
        let bends: Vec<f32> = (0..size).map(bow).collect();
        let bend = |t: usize| bends[t].abs();
        // Two arms, each joining the main stream from the side away from the
        // start, drawing further from it all the way to the edge of the map:
        // where it joins, how long it takes to draw away, and how far.
        let arms: Vec<(f32, f32, f32)> = (0..2u32)
            .map(|k| {
                let from = size as f32 * (0.1 + 0.4 * k as f32 + 0.3 * hash01(seed, 9 + k, 0x79));
                let len = 900.0 + 900.0 * hash01(seed, 11 + k, 0x79);
                (from, len, side * (250.0 + 350.0 * hash01(seed, 13 + k, 0x79)))
            })
            .collect();
        // (The stream spreads on its bends, and below each arm; a pool is smooth-sided.)
        let main: Vec<(f32, f32)> = (0..size)
            .map(|t| {
                let joined: f32 = arms.iter().map(|&(from, _, _)| 1.0 + RIVER_JOIN_WIDEN * smoothstep(0.0, 150.0, from - t as f32)).product();
                let spread = stream(t as f32) * joined * (1.0 + (bend(t) / RIVER_BEND_WIDEN).min(RIVER_BEND_MOST));
                (centre[t], spread + (RIVER_POOL - spread).max(0.0) * pool(t as f32))
            })
            .collect();
        let mut channels = vec![main];
        let mut fills = Vec::new();
        for &(from, len, out) in &arms {
            let (branch, fill): (Vec<(f32, f32)>, Vec<f32>) = (0..size)
                .map(|t| {
                    let u = (t as f32 - from) / len;
                    let (c, wd) = channels[0][t];
                    // Below where it joins the arm does not exist.
                    // (It never opens into a pool: a lake has one river in and one out.)
                    if u < 0.0 {
                        return ((f32::MAX, 0.0), 0.0);
                    }
                    let off = out * smoothstep(0.0, 1.0, u) + out * 0.3 * (u - 1.0).max(0.0);
                    let hw = (wd * 0.7).min(RIVER_HALF_WIDTH.1 * 0.7);
                    // Where only a strip of land would part them, the land
                    // between is water: one river, the land opening as a
                    // wedge as they draw apart.
                    let gap = off.abs() - hw - wd;
                    let fill = (gap + wd * 0.5).max(0.0) * (1.0 - smoothstep(RIVER_MERGE, 2.0 * RIVER_MERGE, gap));
                    ((c + off, hw), fill)
                })
                .unzip();
            channels.push(branch);
            fills.push(fill);
        }
        River { across, channels, bends, fills }
    }

    /// Is this river pixel on a sand bar? Where the main stream bends, sand
    /// builds up on the inside of the turn, out from the bank: a pixel is
    /// sand if the bank - the first dry land inward, whichever channel runs
    /// between - is near enough, so a bar always grows from the land and
    /// never floats free of it. Not in the river's pools.
    fn bar(&self, x: usize, y: usize, seed: u32) -> bool {
        let (t, c) = if self.across { (x, y as f32) } else { (y, x as f32) };
        let (centre, hw) = self.channels[0][t];
        let bow = self.bends[t];
        // The inside of the turn is the side the chord lies on.
        let side = bow.signum();
        let pool = hw > RIVER_HALF_WIDTH.1 * (1.0 + RIVER_BEND_MOST);
        if pool || bow.abs() < RIVER_BEND_WIDEN * 0.6 || (c - centre) * side <= 0.0 {
            return false;
        }
        let at = |k: i32| {
            let b = c + side * k as f32;
            if self.across { (x as f32, b) } else { (b, y as f32) }
        };
        let dry = |(bx, by): (f32, f32)| bx < 0.0 || by < 0.0 || self.depth(bx as usize, by as usize).0 == 0.0;
        let Some(k) = (1..(hw * 3.0) as i32 + 2).find(|&k| dry(at(k))) else { return false };
        // How far out from the bank, measured square to the course as the
        // banks are; the sharper the bend, the wider the bar.
        let next = self.channels[0][(t + 1).min(self.channels[0].len() - 1)].0;
        let stretch = if next == f32::MAX { 1.0 } else { (1.0 + (next - centre).powi(2)).sqrt() };
        let lump = fbm(x as f32 / 9.0, y as f32 / 9.0, 2, seed ^ 0x7D) * 0.3;
        // It tapers away where the bend eases, rather than stopping short.
        let bend = bow.abs() / RIVER_BEND_WIDEN - 0.6;
        let width = hw * (0.5 - lump + bend.min(1.0) * 0.15) * (bend / 0.2).min(1.0);
        (k as f32 - 0.5) / stretch < width
    }

    /// How far a pixel lies from the nearest bank of any channel (0 in the river).
    fn bank(&self, x: usize, y: usize) -> f32 {
        let (t, c) = if self.across { (x, y as f32) } else { (y, x as f32) };
        let mut nearest = f32::MAX;
        for ch in &self.channels {
            let (centre, hw) = ch[t];
            if hw == 0.0 || centre == f32::MAX {
                continue;
            }
            nearest = nearest.min(((c - centre).abs() - hw).max(0.0));
        }
        nearest
    }

    /// How deep in the river a pixel lies: 0 outside, 1 at a channel's edge
    /// rising to 2 in its middle; and how wide the channel is there. Distance
    /// is measured square to the channel's course, so bends are as wide as
    /// straight stretches.
    fn depth(&self, x: usize, y: usize) -> (f32, f32) {
        let (t, c) = if self.across { (x, y as f32) } else { (y, x as f32) };
        let (mut best, mut wide) = (0.0f32, 0.0f32);
        for (k, ch) in self.channels.iter().enumerate() {
            let (centre, hw) = ch[t];
            if hw == 0.0 {
                continue;
            }
            let next = ch[(t + 1).min(ch.len() - 1)].0;
            let stretch = if next == f32::MAX { 1.0 } else { (1.0 + (next - centre).powi(2)).sqrt() };
            let d = (c - centre).abs() / stretch;
            if d < hw && 2.0 - d / hw > best {
                (best, wide) = (2.0 - d / hw, hw);
            }
            // The land a side channel fills toward the main stream, shallow.
            if k > 0 {
                let toward = (self.channels[0][t].0 - centre).signum();
                let past = (c - centre) * toward - hw * stretch;
                if past >= 0.0 && past < self.fills[k - 1][t] && best < 1.2 {
                    (best, wide) = (1.2, hw);
                }
            }
        }
        (best, wide)
    }
}

/// The valley the game starts in: the range's spine VALLEY_SPINE out from
/// the start at the back and the sides, its corners cut VALLEY_CORNER back,
/// half as wide as RIDGE_HALF (least, most), wandering up to RIDGE_WANDER
/// either way (less near its ends and passes); a pass PASS_HALF wide
/// either side of its middle, the range narrowing to it over PASS_TAPER; the
/// shore COAST_OUT out toward the sea, swinging COAST_SWING; on the open side
/// the range stops COAST_GAP short of the shore, on the other it runs
/// HEADLAND out into the sea. The river in the valley swings VALLEY_RIVER_SWING.
/// A map whose half is less than VALLEY_MIN has no valley.
const VALLEY_SPINE: f32 = 1650.0;
const VALLEY_CORNER: f32 = 500.0;
const RIDGE_HALF: (f32, f32) = (35.0, 95.0);
const RIDGE_WANDER: f32 = 420.0;
const PASS_HALF: f32 = 35.0;
const PASS_TAPER: f32 = 80.0;
const COAST_OUT: f32 = 1750.0;
const COAST_SWING: f32 = 220.0;
const COAST_GAP: f32 = 260.0;
const HEADLAND: f32 = 250.0;
const VALLEY_RIVER_SWING: f32 = 450.0;
const VALLEY_MIN: f32 = 2600.0;
/// The range's massif: its half width (least, most) out from the crest
/// line, how high it lifts the land at most, and how far either side of a
/// pass it is cut down to a saddle. Land above MOUNT_T is mountain.
const MASSIF_HALF: (f32, f32) = (280.0, 560.0);
const MASSIF_LIFT: f32 = 0.7;
const MASSIF_SADDLE: f32 = 600.0;
const MOUNT_T: f32 = 0.62;
/// The bay: the coast runs straight across the valley's mouth out to
/// BAY_HEAD either side, then turns away, BAY_TURN px further out for every
/// px further across.
const BAY_HEAD: f32 = 2000.0;
const BAY_TURN: f32 = 3.0;
/// Gullies worn down the slopes: the largest this far apart and this deep,
/// at full depth on slopes this steep (height per pixel) and up.
const EROSION_WAVE: f32 = 192.0;
const EROSION_DEPTH: f32 = 0.06;
const EROSION_STEEP: f32 = 0.0012;

/// The valley the game starts in, on a map large enough for it: a mountain
/// range round three sides, the sea along the fourth, and three ways in - a
/// pass through the range at the back, one through a side, and a gap between
/// the other side's end and the shore. Everything is worked out in the
/// valley's own terms: how far toward the sea (`a`) and across (`b`).
struct Valley {
    centre: (f32, f32),
    /// Unit vectors: toward the sea, and square to it.
    sea: (f32, f32),
    side: (f32, f32),
    /// How far toward the sea the shore lies, at every step across.
    coast: Vec<f32>,
    /// The range's spine, from where it runs into the sea round the back
    /// to where it stops short of the shore, and its length; and its two
    /// passes, by length along it.
    spine: [(f32, f32); 6],
    length: f32,
    passes: [f32; 2],
    seed: u32,
}

impl Valley {
    fn new(size: usize, seed: u32) -> Option<Valley> {
        let half = size as f32 / 2.0;
        if half < VALLEY_MIN {
            return None;
        }
        let sea = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)][(hash2(seed, 21, 0xA0) % 4) as usize];
        let side = (-sea.1, sea.0);
        let coast: Vec<f32> = (0..size)
            .map(|i| {
                let b = i as f32 - half;
                COAST_OUT + (fbm(b / 1400.0, 0.5, 3, seed ^ 0xA1) - 0.5) * 2.0 * COAST_SWING + (fbm(b / 260.0, 4.5, 2, seed ^ 0xA2) - 0.5) * 120.0
            })
            .collect();
        let shore = |b: f32| coast[((b + half) as usize).min(size - 1)];
        // The range runs into the sea on one side, and stops short of it on the open one.
        let open = if hash01(seed, 22, 0xA0) < 0.5 { 1.0 } else { -1.0 };
        let (w, c) = (VALLEY_SPINE, VALLEY_CORNER);
        let spine = [(shore(-open * w) + HEADLAND, -open * w), (c - w, -open * w), (-w, -open * (w - c)), (-w, open * (w - c)), (c - w, open * w), (shore(open * w) - COAST_GAP, open * w)];
        let lens: Vec<f32> = spine.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).collect();
        // A pass at the back, within 500 px of the middle; one in the side
        // running into the sea, between 800 px behind the start and 600 before it.
        let back = lens[0] + lens[1] + lens[2] / 2.0 + (hash01(seed, 23, 0xA0) - 0.5) * 1000.0;
        let flank = spine[0].0 - (-800.0 + hash01(seed, 24, 0xA0) * 1400.0);
        Some(Valley { centre: (half, half), sea, side, coast, spine, length: lens.iter().sum(), passes: [back, flank], seed })
    }

    /// A point in the valley's own terms: toward the sea, and across.
    fn local(&self, x: f32, y: f32) -> (f32, f32) {
        let (dx, dy) = (x - self.centre.0, y - self.centre.1);
        (dx * self.sea.0 + dy * self.sea.1, dx * self.side.0 + dy * self.side.1)
    }

    /// The map point for (toward the sea, across).
    fn world(&self, a: f32, b: f32) -> (f32, f32) {
        (self.centre.0 + self.sea.0 * a + self.side.0 * b, self.centre.1 + self.sea.1 * a + self.side.1 * b)
    }

    fn shore(&self, b: f32) -> f32 {
        let half = self.centre.0;
        self.coast[((b + half).max(0.0) as usize).min(self.coast.len() - 1)]
    }

    /// How far out into the sea a point lies (below 0 on land). The sea is
    /// a bay with the valley at its head: beyond the range's ends the coast
    /// turns away, the bay widening toward the open sea, its coast swinging
    /// in long points and bays with smaller ones on them.
    fn sea_depth(&self, x: f32, y: f32) -> f32 {
        let (a, b) = self.local(x, y);
        let out = (b.abs() - BAY_HEAD).max(0.0);
        let wild = smoothstep(BAY_HEAD - 200.0, BAY_HEAD + 600.0, b.abs());
        let ragged = ((fbm(x / 2200.0, y / 2200.0, 3, self.seed ^ 0xA9) - 0.5) * 4500.0 + (fbm(x / 400.0, y / 400.0, 3, self.seed ^ 0xAA) - 0.5) * 700.0) * wild;
        a - self.shore(b) - out * BAY_TURN - ragged
    }

    /// The nearest point of the range's spine to (a, b): how far off it,
    /// and how far along the spine.
    fn spine_at(&self, a: f32, b: f32) -> (f32, f32) {
        let (mut best, mut at, mut run) = (f32::MAX, 0.0, 0.0);
        for pair in self.spine.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let len = dx.hypot(dy);
            let t = (((a - p.0) * dx + (b - p.1) * dy) / (len * len)).clamp(0.0, 1.0);
            let d = (a - p.0 - dx * t).hypot(b - p.1 - dy * t);
            if d < best {
                (best, at) = (d, run + t * len);
            }
            run += len;
        }
        (best, at)
    }

    /// How far into the range a point lies: 1 on its crest, 0 at its foot,
    /// below 0 off it (-1 far off). The spine wanders, the range is wider
    /// in some places than others, and at a pass it narrows to nothing.
    /// How far a point lies from the range's crest line, and how far along
    /// it; None if it is more than `reach` beyond the furthest the line wanders.
    fn crest_at(&self, x: f32, y: f32, reach: f32) -> Option<(f32, f32)> {
        let (a, b) = self.local(x, y);
        let (off, along) = self.spine_at(a, b);
        if off > RIDGE_WANDER + reach {
            return None;
        }
        // It wanders in long sweeps and short kinks - but holds still at its
        // ends and its passes, so the ways in are where they are said to be.
        let still = [along, self.length - along].into_iter().chain(self.passes.iter().map(|&p| (along - p).abs())).map(|d| smoothstep(150.0, 700.0, d)).fold(1.0f32, f32::min);
        let wander = |seed: u32, off: f32| ((fbm(x / 1600.0 + off, y / 1600.0, 2, self.seed ^ seed) - 0.5) * 2.0 * RIDGE_WANDER + (fbm(x / 300.0 + off, y / 300.0, 2, self.seed ^ seed ^ 0x55) - 0.5) * 120.0) * still;
        Some(self.spine_at(a + wander(0xA3, 0.0), b + wander(0xA4, 9.1)))
    }

    /// 0 in a pass, rising to 1 at `taper` beyond its edge.
    fn open(&self, s: f32, taper: f32) -> f32 {
        self.passes.iter().map(|&p| smoothstep(PASS_HALF, PASS_HALF + taper, (s - p).abs())).fold(1.0f32, f32::min)
    }

    /// How far the range's massif lifts the land, 0..1: broad and sloping
    /// to its crest, with peaks and spurs of sharp crests on it; cut down to
    /// a saddle at each pass, and sinking away toward the gap by the shore.
    fn massif(&self, x: f32, y: f32) -> f32 {
        let Some((d, s)) = self.crest_at(x, y, MASSIF_HALF.1 + 60.0) else { return 0.0 };
        let wide = MASSIF_HALF.0 + (MASSIF_HALF.1 - MASSIF_HALF.0) * smoothstep(0.3, 0.7, fbm(s / 900.0, 3.1, 2, self.seed ^ 0xA7));
        let slope = smoothstep(wide, 0.25 * wide, d);
        let crests = 1.0 - (fbm(x / 300.0, y / 300.0, 4, self.seed ^ 0xA8) * 2.0 - 1.0).abs();
        let saddle = 0.15 + 0.85 * self.open(s, MASSIF_SADDLE);
        let end = smoothstep(0.0, 600.0, self.length - s);
        slope * (0.55 + 0.45 * crests) * saddle * end
    }

    fn ridge(&self, x: f32, y: f32) -> f32 {
        let Some((d, s)) = self.crest_at(x, y, 2.0 * RIDGE_HALF.1) else { return -1.0 };
        let open = self.open(s, PASS_TAPER);
        let half = (RIDGE_HALF.0 + (RIDGE_HALF.1 - RIDGE_HALF.0) * smoothstep(0.3, 0.7, fbm(s / 450.0, 7.3, 2, self.seed ^ 0xA5))) * open;
        // A ragged foot.
        let ragged = (fbm(x / 40.0, y / 40.0, 2, self.seed ^ 0xA6) - 0.5) * 0.6;
        if half < 1.0 { -1.0 } else { (1.0 - d / half + ragged).max(-1.0) }
    }

    /// The three ways in - the back pass, the side pass, the gap by the
    /// shore - each with its middle, the way out from it, and the gate at the
    /// map's edge its old road comes in from.
    fn ways(&self, size: usize) -> Vec<((f32, f32), (f32, f32), (f32, f32))> {
        let (half, edge) = (size as f32 / 2.0, size as f32 / 2.0 - 6.0);
        let open = self.spine[5].1.signum();
        let along = |s: f32| {
            let mut run = 0.0;
            for pair in self.spine.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                let len = (q.0 - p.0).hypot(q.1 - p.1);
                if s <= run + len {
                    let t = (s - run) / len;
                    return (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                }
                run += len;
            }
            self.spine[5]
        };
        let roam = |k: u32| (hash01(self.seed, 30 + k, 0xA0) - 0.5) * 2.0;
        let (back, flank) = (along(self.passes[0]), along(self.passes[1]));
        let gap = (self.shore(open * VALLEY_SPINE) - COAST_GAP / 2.0, open * VALLEY_SPINE);
        let inland = |a: f32| a.clamp(-half + 600.0, self.shore(open * edge) - 300.0);
        [
            (back, (-1.0, 0.0), (-edge, (back.1 + roam(0) * 1200.0).clamp(-half + 600.0, half - 600.0))),
            (flank, (0.0, -open), (inland(flank.0 + roam(1) * 1200.0), -open * edge)),
            (gap, (0.0, open), (inland(gap.0 - 300.0 - roam(2).abs() * 900.0), open * edge)),
        ]
        .into_iter()
        .map(|(mid, out, gate)| (self.world(mid.0, mid.1), (self.sea.0 * out.0 + self.side.0 * out.1, self.sea.1 * out.0 + self.side.1 * out.1), self.world(gate.0, gate.1)))
        .collect()
    }
}

/// Edge of the squares the land's height is kept for.
pub const RELIEF_CELL: usize = 16;

/// How readily trees grow on each ground type.
const TREE_FACTOR: [f32; GROUND_KINDS] = [1.0, 1.0, 1.0, 0.3, 0.3, 0.3, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

#[inline]
pub fn is_water(g: u8) -> bool {
    g == G_WATER || g == G_DEEP || g == G_SEA
}

#[inline]
pub fn is_arable(g: u8) -> bool {
    fertility(g) > 0
}

impl World {
    /// A flat grass world, for tests.
    pub fn blank(size: usize) -> World {
        assert!(size.is_multiple_of(CHUNK));
        let n = size * size;
        let chunks = (size / CHUNK) * (size / CHUNK);
        World {
            size,
            old_bridges: Vec::new(),
            ground: vec![G_GRASS; n],
            cover: vec![C_NONE; n],
            wear: vec![0; n],
            canopy: vec![0; n],
            chunk_worn: vec![false; chunks],
            ruts: vec![None; chunks],
            chunk_dirty: vec![false; chunks],
            chunk_crop: vec![false; chunks],
            chunk_stones: vec![0; chunks],
            stones_left: 0,
            relief: vec![0; (size / RELIEF_CELL) * (size / RELIEF_CELL)],
            seed: 0,
            natural_forest: false,
            nodes: Vec::new(),
            gates: Vec::new(),
            ways_in: Vec::new(),
        }
    }

    /// Forest is the default state of the land: dense, closed forest over more
    /// than half the map, right up to the small glade in the middle where the
    /// game starts. In it lie lakes ringed with marsh, rocky highlands, and
    /// glades of lush or dry grass, and through it winds a river that can only
    /// be crossed by bridge. On a map large enough, the start lies in a valley:
    /// a mountain range round three sides, the sea along the fourth, three
    /// ways in, and the river running down it from the range to the sea.
    pub fn generate(size: usize, seed: u64) -> World {
        let mut w = World::blank(size);
        let s = seed as u32 ^ (seed >> 32) as u32;
        let half = size as f32 / 2.0;
        w.seed = s;
        w.natural_forest = true;
        let valley = Valley::new(size, s);
        let ways = valley.as_ref().map_or(Vec::new(), |v| v.ways(size));
        // The river never runs through the start, but is never far from it.
        // In the valley it runs down its length, rising in the range.
        let river = match &valley {
            Some(v) => River::new(size, s, Some(v.sea.0 != 0.0), VALLEY_RIVER_SWING),
            None => River::new(size, s, None, RIVER_SWING),
        };
        // The lie of the land, first, on a coarse grid: how hilly, and how high.
        let cells = size / RELIEF_CELL;
        let hills = Grid::build(cells, RELIEF_CELL, |x, y| hilliness(x, y, s));
        let height = Grid::build(cells, RELIEF_CELL, |x, y| land_height(x, y, half, s, hills.at(x, y), valley.as_ref()));
        // Worn by the weather into gullies and spurs, the crest standing above it all.
        let mut height = erode(&height, s ^ 0xE0, EROSION_WAVE, EROSION_DEPTH, 3, (0.15, 0.45), EROSION_STEEP);
        let crest = Grid::build(cells, RELIEF_CELL, |x, y| crest_height(x, y, valley.as_ref()));
        height.v.iter_mut().zip(&crest.v).for_each(|(h, &c)| *h = h.max(c));
        w.ground.par_chunks_mut(size).enumerate().for_each(|(y, row)| {
            for (x, g) in row.iter_mut().enumerate() {
                let (fx, fy) = (x as f32, y as f32);
                // 1 at the start, 0 from 700 px out: the start is kept dry and gentle.
                let from_start = ((fx - half).powi(2) + (fy - half).powi(2)).sqrt();
                let home = (1.0 - from_start / 700.0).max(0.0);
                // Per-pixel jitter turns hard borders into dithered ones.
                let j = (hash01(x as u32, y as u32, s ^ 0xCC) - 0.5) * 0.045;
                let h = height.at(fx, fy);
                // How far up a mountainside: 0 below it, 1 where mountain begins.
                let high = smoothstep(MOUNT_T - 0.25, MOUNT_T, h);
                // The valley's range and the sea come before anything else.
                if let Some(v) = &valley {
                    let ridge = v.ridge(fx, fy) + j * 2.0;
                    let sea = v.sea_depth(fx, fy) + j * 200.0;
                    if ridge > 0.0 {
                        *g = G_MOUNTAIN;
                        continue;
                    } else if sea > 0.0 {
                        *g = if sea > 40.0 { G_SEA } else { G_WATER };
                        continue;
                    } else if sea > -25.0 {
                        *g = G_SAND;
                        continue;
                    } else if h > MOUNT_T - 0.04 && h + (fbm(fx / 40.0, fy / 40.0, 2, s ^ 0xA6) - 0.5) * 0.12 > MOUNT_T {
                        // The massif's peaks and spurs, ragged at the foot.
                        *g = G_MOUNTAIN;
                        continue;
                    } else if ridge > -0.25 && hash01(x as u32, y as u32, s ^ 0xA6) < 0.35 {
                        // Scree at the foot of the range.
                        *g = G_GRAVEL;
                        continue;
                    }
                }
                // The river rises in the range at the back of the valley.
                let behind = valley.as_ref().is_some_and(|v| v.local(fx, fy).0 < -VALLEY_SPINE);
                let bank = if behind { f32::MAX } else { river.bank(x, y) };
                let (depth, _) = if behind { (0.0, 0.0) } else { river.depth(x, y) };
                let sand_bar = depth > 0.0 && river.bar(x, y, s);
                let river = depth;
                // No lake near a river: its own pools are its lakes; none in
                // the ways into the valley.
                let way = ways.iter().map(|w| (w.0.0 - fx).hypot(w.0.1 - fy)).fold(f32::MAX, f32::min);
                let wild = valley.as_ref().map_or(0.0, |v| {
                    let (a, b) = v.local(fx, fy);
                    smoothstep(0.0, LAKE_BLEND, (-VALLEY_SPINE - a).max(b.abs() - VALLEY_SPINE))
                });
                let mut lake = fbm(fx / LAKE_SCALE, fy / LAKE_SCALE, 4, s ^ 0x11);
                if wild > 0.0 {
                    lake += (fbm(fx / LAKE_SCALE_WILD, fy / LAKE_SCALE_WILD, 4, s ^ 0x13) - lake) * wild;
                }
                let lake = lake + home * 0.2 + (1.0 - bank / LAKE_GAP).max(0.0) * 0.25 + (1.0 - way / 300.0).max(0.0) * 0.3 + high * 0.6;
                *g = if lake < 0.275 {
                    G_DEEP
                } else if lake < 0.305 {
                    G_WATER
                } else if river > 0.0 {
                    // No fords: the river is crossed by bridge or not at all.
                    // Sand bars lie on the insides of the bends.
                    if sand_bar {
                        G_SAND
                    } else if river > 1.5 {
                        G_DEEP
                    } else {
                        G_WATER
                    }
                } else if lake + j * 0.3 < 0.32 {
                    G_SAND
                } else {
                    let wet = fbm(fx / 110.0, fy / 110.0, 2, s ^ 0x12) + j;
                    let hill = hills.at(fx, fy) + j * 0.6 - home * 0.2;
                    let stone = fbm(fx / 150.0, fy / 150.0, 4, s ^ 0x23) + j;
                    // Wetter near water; large dry regions elsewhere.
                    let moist = fbm(fx / 640.0, fy / 640.0, 3, s ^ 0x33) + j + (0.40 - lake).max(0.0) * 1.5 + home * 0.15;
                    let patch = fbm(fx / 60.0, fy / 60.0, 3, s ^ 0x34) + j;
                    // Marsh along the rivers, thickest by the banks.
                    if bank < MARSH_REACH && wet + (1.0 - bank / MARSH_REACH) * 0.12 > 0.55 {
                        G_MARSH
                    } else if (hill > 0.665 && stone + j * 0.8 > 0.50) || stone > 0.725 || high + (stone - 0.5) * 0.8 + j > 0.5 {
                        // Rock stands in solid masses with clean edges. Here
                        // and there a seam of coal or a vein of iron runs through it.
                        if fbm(fx / 70.0, fy / 70.0, 2, s ^ 0x24) + j * 0.3 > 0.69 {
                            G_COAL
                        } else if fbm(fx / 70.0, fy / 70.0, 2, s ^ 0x25) + j * 0.3 > 0.70 {
                            G_IRON
                        } else {
                            G_ROCK
                        }
                    } else if high + j > 0.3 && hash01(x as u32, y as u32, s ^ 0xA7) < 0.3 {
                        // Scree down the mountainsides.
                        G_GRAVEL
                    } else if patch > 0.71 {
                        G_DIRT
                    } else if moist < 0.47 || hill > 0.62 || high > 0.3 {
                        G_GRASS_DRY
                    } else {
                        G_GRASS
                    }
                };
            }
        });

        // Whatever the noise gave, there is always coal and iron near the start:
        // two outcrops a short walk from the middle, in different directions.
        let turn = hash01(s, 1, 0x26) * std::f32::consts::TAU;
        for (k, vein) in [(0.0f32, G_COAL), (1.0, G_IRON)] {
            let angle = turn + k * (2.0 + hash01(s, 2, 0x26) * 2.2);
            let reach = 230.0 + hash01(s, 3 + k as u32, 0x26) * 70.0;
            w.outcrop(half + angle.cos() * reach, half + angle.sin() * reach, vein, s);
        }

        // The renderer shades the slopes and lays the snow by the same height.
        w.relief = height.v.iter().map(|&h| (h.clamp(0.0, 1.0) * 255.0) as u8).collect();
        w.ways_in = ways.iter().map(|&(mid, out, _)| (mid, out)).collect();
        w.gates = ways.iter().map(|&(_, _, gate)| gate).collect();
        w.lay_old_roads();

        // Trees on a jittered grid; later trees overlap earlier ones.
        const STEP: usize = 5;
        for gy in 0..size / STEP {
            for gx in 0..size / STEP {
                let (ux, uy) = (gx as u32, gy as u32);
                let tx = (gx * STEP) as f32 + hash01(ux, uy, s ^ 0x44) * STEP as f32;
                let ty = (gy * STEP) as f32 + hash01(ux, uy, s ^ 0x55) * STEP as f32;
                if hash01(ux, uy, s ^ 0x66) < w.forest_chance(tx, ty) {
                    w.plant(tx, ty, 3.4 + hash01(ux, uy, s ^ 0x77) * 3.2);
                }
            }
        }
        w.scatter_stones(s);
        w
    }

    /// Lays a pixel of loose stones, on open ground that can bear it.
    pub fn put_stones(&mut self, x: usize, y: usize) {
        let i = self.idx(x, y);
        if self.cover[i] == C_NONE && self.canopy[i] == 0 && can_build(self.ground[i]) {
            self.cover[i] = C_STONES;
            self.chunk_stones[(y / CHUNK) * (self.size / CHUNK) + x / CHUNK] += 1;
            self.stones_left += 1;
        }
    }

    /// Picks up a pixel of loose stones, if there are any there.
    pub fn take_stones(&mut self, x: usize, y: usize) -> bool {
        let i = self.idx(x, y);
        if self.cover[i] != C_STONES {
            return false;
        }
        self.cover[i] = C_NONE;
        let c = (y / CHUNK) * (self.size / CHUNK) + x / CHUNK;
        self.chunk_stones[c] = self.chunk_stones[c].saturating_sub(1);
        self.stones_left = self.stones_left.saturating_sub(1);
        self.touch(x, y);
        true
    }

    /// Loose stones in the open: a few pixels at a time, most on rock and
    /// gravel, fewer on poor ground and hardly any on lush grass.
    fn scatter_stones(&mut self, s: u32) {
        const STEP: usize = 6;
        let size = self.size;
        for gy in 1..size / STEP - 1 {
            for gx in 1..size / STEP - 1 {
                let (ux, uy) = (gx as u32, gy as u32);
                let (x, y) = (gx * STEP + (hash2(ux, uy, s ^ 0x88) % STEP as u32) as usize, gy * STEP + (hash2(ux, uy, s ^ 0x99) % STEP as u32) as usize);
                let i = self.idx(x, y);
                let chance = match self.ground[i] {
                    G_ROCK | G_GRAVEL => 0.10,
                    G_GRASS_DRY | G_DIRT | G_SAND => 0.012,
                    G_GRASS => 0.002,
                    _ => 0.0,
                };
                if hash01(ux, uy, s ^ 0xAA) >= chance {
                    continue;
                }
                let h = hash2(ux, uy, s ^ 0xBB);
                for (k, (dx, dy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
                    if k == 0 || (h >> k) & 1 == 1 {
                        self.put_stones(x + dx, y + dy);
                    }
                }
            }
        }
    }

    /// Where an old road reaches the edge of the map. The roads run in from
    /// all four sides; where along each side depends on the map.
    /// How many old roads there are: one through each way into the valley,
    /// or one from each side of a map without one.
    pub fn roads(&self) -> u32 {
        if self.gates.is_empty() { OLD_ROADS } else { self.gates.len() as u32 }
    }

    pub fn gate(&self, road: u32) -> (f32, f32) {
        if !self.gates.is_empty() {
            return self.gates[road as usize % self.gates.len()];
        }
        let size = self.size as f32;
        let along = size * (0.15 + 0.7 * hash01(self.seed, road, 0x31));
        match road % 4 {
            0 => (along, 6.0),
            1 => (along, size - 6.0),
            2 => (6.0, along),
            _ => (size - 6.0, along),
        }
    }

    /// Lays the old roads: from each gate, winding gently, in to the edge of
    /// the starting glade - through its way into the valley, if there is one,
    /// straight through a pass. Where a road meets water an old wooden bridge
    /// carries it across; everywhere else the water is for the villagers to bridge.
    fn lay_old_roads(&mut self) {
        let half = self.size as f32 / 2.0;
        let routes: Vec<Vec<(f32, f32)>> = if self.ways_in.is_empty() {
            (0..OLD_ROADS).map(|road| vec![self.gate(road), (half, half)]).collect()
        } else {
            self.ways_in.iter().zip(&self.gates).map(|(&(mid, out), &gate)| vec![gate, (mid.0 + out.0 * 90.0, mid.1 + out.1 * 90.0), (mid.0 - out.0 * 90.0, mid.1 - out.1 * 90.0), (half, half)]).collect()
        };
        for (road, legs) in routes.iter().enumerate() {
            // The road's course, point by point, for one way of winding: leg
            // by leg, the last ending a little way out from the start, where
            // the town will reach it.
            let course = |way: u32| -> Vec<(f32, f32)> {
                let mut out = Vec::new();
                for (k, pair) in legs.windows(2).enumerate() {
                    let (from, to) = (pair[0], pair[1]);
                    let len = (to.0 - from.0).hypot(to.1 - from.1);
                    let (ux, uy) = ((to.0 - from.0) / len, (to.1 - from.1) / len);
                    let length = if k == legs.len() - 2 { len - 110.0 } else { len };
                    let winds = legs.len() == 2 || k != 1;
                    let steps = (length / 1.5) as usize;
                    out.extend((0..=steps).map(|s| {
                        let along = s as f32 / steps as f32 * length;
                        // Wide sweeps, with tighter bends on top. The sweeps settle
                        // over the first and last stretch so the road meets its gate,
                        // its pass and the glade; the bends go on winding almost to the end.
                        let lane = road as f32 + way as f32 * 11.0 + k as f32 * 37.0;
                        let sweep = (fbm(along / 520.0, lane * 3.7, 3, self.seed ^ 0x32) - 0.5) * 2.0 * 400.0;
                        let bend = (fbm(along / 110.0, lane * 5.3, 2, self.seed ^ 0x33) - 0.5) * 2.0 * 70.0;
                        let fade = |span: f32| (along / span).min(1.0) * ((length - along) / span).clamp(0.0, 1.0);
                        let swing = if winds { sweep * fade(600.0) + bend * fade(40.0) } else { 0.0 };
                        (from.0 + ux * along - uy * swing, from.1 + uy * along + ux * swing)
                    }));
                }
                out
            };
            let wet = |w: &World, (x, y): (f32, f32)| is_water(w.ground[w.idx((x as usize).min(w.size - 1), (y as usize).min(w.size - 1))]);
            // Of the ways of winding, the one with least to cross: every bridge
            // costs as much as a long stretch over water, so a road would
            // rather go round - and old roads bridge rivers, not lakes.
            let crossing = |c: &[(f32, f32)]| {
                let span = |run: usize| if run == 0 { 0 } else { OLD_BRIDGE_COST + run + run * run / OLD_BRIDGE_SPAN };
                let (mut cost, mut run) = (0, 0);
                for &p in c {
                    if wet(self, p) {
                        run += 1;
                    } else {
                        cost += span(run);
                        run = 0;
                    }
                }
                cost + span(run)
            };
            let course = (0..OLD_ROAD_WAYS).map(course).min_by_key(|c| crossing(c)).unwrap_or_default();
            // Water between two points on the road, a pixel at a time.
            let over = |w: &World, a: (f32, f32), b: (f32, f32)| {
                let len = (b.0 - a.0).hypot(b.1 - a.1);
                (0..=len as usize).filter(|&k| wet(w, (a.0 + (b.0 - a.0) * k as f32 / len.max(1.0), a.1 + (b.1 - a.1) * k as f32 / len.max(1.0)))).count()
            };
            let mut k = 0;
            while k < course.len() {
                if !wet(self, course[k]) {
                    self.lay_road(course[k]);
                    k += 1;
                    continue;
                }
                // Water: an old bridge carries the road straight across. Of the
                // points on the road a little way back on this bank and a little
                // way on along the far one, the pair with least water between.
                let mut end = k;
                while end < course.len() - 1 && wet(self, course[end]) {
                    end += 1;
                }
                let near = (k.saturating_sub(OLD_BRIDGE_REACH)..k).filter(|&a| !wet(self, course[a]));
                let far: Vec<usize> = (end..(end + OLD_BRIDGE_REACH).min(course.len())).filter(|&b| !wet(self, course[b])).collect();
                let (a, b) = near
                    .flat_map(|a| far.iter().map(move |&b| (a, b)))
                    .min_by_key(|&(a, b)| over(self, course[a], course[b]) * 4 + (b - a))
                    .unwrap_or((k.saturating_sub(1), end));
                // Round the water on dry land, if that is not far; else across.
                match self.way_round(course[a], course[b]) {
                    Some(way) => {
                        for pair in way.windows(2) {
                            let (p, q) = (pair[0], pair[1]);
                            let steps = ((q.0 - p.0).hypot(q.1 - p.1) / 1.5).ceil().max(1.0) as usize;
                            for s in 0..=steps {
                                let t = s as f32 / steps as f32;
                                self.lay_road((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
                            }
                        }
                    }
                    None => self.lay_old_bridge(course[a], course[b]),
                }
                k = b;
            }
        }
    }

    /// A way on dry land from one bank point to another, keeping a few pixels
    /// from the water: a search over a coarse grid within OLD_DETOUR_MARGIN of
    /// the two, straightened where the land allows. None if it is more than
    /// OLD_DETOUR times as long as the straight way, or there is none.
    fn way_round(&self, from: (f32, f32), to: (f32, f32)) -> Option<Vec<(f32, f32)>> {
        const CELL: f32 = 4.0;
        let straight = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
        let (x0, y0) = ((from.0.min(to.0) - OLD_DETOUR_MARGIN).max(0.0), (from.1.min(to.1) - OLD_DETOUR_MARGIN).max(0.0));
        let (x1, y1) = ((from.0.max(to.0) + OLD_DETOUR_MARGIN).min(self.size as f32 - 1.0), (from.1.max(to.1) + OLD_DETOUR_MARGIN).min(self.size as f32 - 1.0));
        let (w, h) = (((x1 - x0) / CELL) as usize + 1, ((y1 - y0) / CELL) as usize + 1);
        let centre = |c: usize| (x0 + (c % w) as f32 * CELL, y0 + (c / w) as f32 * CELL);
        let wet_at = |x: f32, y: f32| !passable(self.ground[self.idx((x as usize).min(self.size - 1), (y as usize).min(self.size - 1))]);
        // Dry, and dry for a few pixels round: the road is six wide.
        let dry = |c: usize| {
            let (x, y) = centre(c);
            [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)].iter().all(|&(dx, dy)| !wet_at(x + dx, y + dy))
        };
        let cell = |(x, y): (f32, f32)| (((y - y0) / CELL).round() as usize).min(h - 1) * w + (((x - x0) / CELL).round() as usize).min(w - 1);
        let (start, goal) = (cell(from), cell(to));
        let limit = (straight * OLD_DETOUR / CELL) as u32;
        let mut seen = vec![u32::MAX; w * h];
        let mut queue = std::collections::VecDeque::from([start]);
        seen[start] = 0;
        while let Some(c) = queue.pop_front() {
            if c == goal || seen[c] > limit {
                break;
            }
            let (cx, cy) = ((c % w) as i32, (c / w) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let n = ny as usize * w + nx as usize;
                if seen[n] == u32::MAX && (n == goal || dry(n)) {
                    seen[n] = seen[c] + 1;
                    queue.push_back(n);
                }
            }
        }
        if seen[goal] == u32::MAX {
            return None;
        }
        // Back from the goal, each step to a neighbour one nearer the start.
        let mut cells = vec![goal];
        let mut c = goal;
        while c != start {
            let (cx, cy) = ((c % w) as i32, (c / w) as i32);
            let back = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].iter().map(|&(dx, dy)| (cx + dx, cy + dy)).filter(|&(x, y)| x >= 0 && y >= 0 && x < w as i32 && y < h as i32).map(|(x, y)| y as usize * w + x as usize).find(|&n| seen[n] == seen[c] - 1)?;
            cells.push(back);
            c = back;
        }
        cells.reverse();
        // Straightened: from each point, on to the furthest one in plain sight over dry land.
        let points: Vec<(f32, f32)> = std::iter::once(from).chain(cells[1..cells.len() - 1].iter().map(|&c| centre(c))).chain(std::iter::once(to)).collect();
        let clear = |a: (f32, f32), b: (f32, f32)| {
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            (0..=(len / 2.0) as usize).all(|k| {
                let t = k as f32 * 2.0 / len.max(1.0);
                !wet_at(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
            })
        };
        let mut way = vec![from];
        let mut i = 0;
        while i < points.len() - 1 {
            let j = (i + 1..points.len()).rev().find(|&j| clear(points[i], points[j])).unwrap_or(i + 1);
            way.push(points[j]);
            i = j;
        }
        let length: f32 = way.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum();
        (length <= straight * OLD_DETOUR).then_some(way)
    }

    /// One step of an old road: a round patch of packed earth six pixels across.
    fn lay_road(&mut self, (cx, cy): (f32, f32)) {
        for (ox, oy) in (-2i32..=3).flat_map(|ox| (-2i32..=3).map(move |oy| (ox, oy))).filter(|&(ox, oy)| (2 * ox - 1).pow(2) + (2 * oy - 1).pow(2) <= 36) {
            let (x, y) = (cx as i32 + ox, cy as i32 + oy);
            if self.inside(x, y) {
                let i = self.idx(x as usize, y as usize);
                if passable(self.ground[i]) {
                    self.ground[i] = G_ROAD;
                }
            }
        }
    }

    /// An old wooden bridge in a straight line from one bank to the other: a
    /// deck thirteen pixels wide, railed at its sides, the road running on to it.
    fn lay_old_bridge(&mut self, from: (f32, f32), to: (f32, f32)) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let mut bridged = false;
        let (ux, uy) = (dx / len, dy / len);
        for k in 0..=(len * 2.0) as i32 {
            let (cx, cy) = (from.0 + ux * k as f32 / 2.0, from.1 + uy * k as f32 / 2.0);
            let i = self.idx((cx as usize).min(self.size - 1), (cy as usize).min(self.size - 1));
            if !is_water(self.ground[i]) {
                self.lay_road((cx, cy));
                continue;
            }
            bridged = true;
            for o in -6i32..=6 {
                let (x, y) = ((cx - uy * o as f32) as i32, (cy + ux * o as f32) as i32);
                if self.inside(x, y) {
                    let j = self.idx(x as usize, y as usize);
                    self.cover[j] = if o.abs() >= 5 { C_RAIL } else { C_BRIDGE };
                }
            }
        }
        // (Where the narrowest way turned out to be dry, there is no bridge.)
        if bridged {
            self.old_bridges.push((from, to));
        }
    }

    /// Finds the nodes mines can stand on: in every NODE_CELL square, the
    /// middle of each ore if there is enough of it; then, richest first, no
    /// two of a kind closer than NODE_SPACING.
    pub fn find_nodes(&mut self) {
        const STEP: usize = 4;
        let samples = (NODE_CELL / STEP) * (NODE_CELL / STEP);
        let cells = self.size / NODE_CELL;
        let mut found: Vec<(usize, f32, f32, u8)> = Vec::new();
        for cy in 0..cells {
            for cx in 0..cells {
                let mut sums = [(0usize, 0usize, 0usize); 3];
                for y in (cy * NODE_CELL..(cy + 1) * NODE_CELL).step_by(STEP) {
                    for x in (cx * NODE_CELL..(cx + 1) * NODE_CELL).step_by(STEP) {
                        let k = match self.ground[self.idx(x, y)] {
                            G_ROCK => 0,
                            G_COAL => 1,
                            G_IRON => 2,
                            _ => continue,
                        };
                        sums[k] = (sums[k].0 + 1, sums[k].1 + x, sums[k].2 + y);
                    }
                }
                for (k, &(n, sx, sy)) in sums.iter().enumerate() {
                    if n as f32 >= samples as f32 * NODE_SHARE {
                        found.push((n, (sx / n) as f32 + 0.5, (sy / n) as f32 + 0.5, [G_ROCK, G_COAL, G_IRON][k]));
                    }
                }
            }
        }
        found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        self.nodes.clear();
        for (_, x, y, ore) in found {
            if !self.nodes.iter().any(|&(nx, ny, o)| o == ore && (nx - x).powi(2) + (ny - y).powi(2) < NODE_SPACING * NODE_SPACING) {
                self.nodes.push((x, y, ore));
            }
        }
        // Coal and iron show only where they can be mined: a seam away from
        // every node of its ore is plain rock.
        const KEEP: f32 = 96.0;
        for cy in 0..cells {
            for cx in 0..cells {
                let (mx, my) = (((cx * 2 + 1) * NODE_CELL / 2) as f32, ((cy * 2 + 1) * NODE_CELL / 2) as f32);
                let reach = KEEP + NODE_CELL as f32;
                let near: Vec<(f32, f32, u8)> = self.nodes.iter().copied().filter(|&(x, y, o)| o != G_ROCK && (x - mx).powi(2) + (y - my).powi(2) < reach * reach).collect();
                for y in cy * NODE_CELL..(cy + 1) * NODE_CELL {
                    for x in cx * NODE_CELL..(cx + 1) * NODE_CELL {
                        let i = self.idx(x, y);
                        let g = self.ground[i];
                        if (g == G_COAL || g == G_IRON) && !near.iter().any(|&(nx, ny, o)| o == g && (nx - x as f32).powi(2) + (ny - y as f32).powi(2) < KEEP * KEEP) {
                            self.ground[i] = G_ROCK;
                        }
                    }
                }
            }
        }
    }

    /// The height of the land at a point, 0..=1, smoothly between cells.
    #[inline]
    pub fn height(&self, x: f32, y: f32) -> f32 {
        let cells = self.size / RELIEF_CELL;
        let (gx, gy) = ((x / RELIEF_CELL as f32 - 0.5).max(0.0), (y / RELIEF_CELL as f32 - 0.5).max(0.0));
        let (x0, y0) = ((gx as usize).min(cells - 1), (gy as usize).min(cells - 1));
        let (x1, y1) = ((x0 + 1).min(cells - 1), (y0 + 1).min(cells - 1));
        let (tx, ty) = (gx - x0 as f32, gy - y0 as f32);
        let at = |cx: usize, cy: usize| self.relief[cy * cells + cx] as f32;
        let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
        let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
        (top + (bottom - top) * ty) / 255.0
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.size + x
    }

    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.size && (y as usize) < self.size
    }

    /// Raises a rocky outcrop around a point, with a seam of `vein` through it.
    fn outcrop(&mut self, cx: f32, cy: f32, vein: u8, seed: u32) {
        for y in (cy - 70.0) as i32..(cy + 70.0) as i32 {
            for x in (cx - 70.0) as i32..(cx + 70.0) as i32 {
                if !self.inside(x, y) {
                    continue;
                }
                let i = self.idx(x as usize, y as usize);
                // A ragged blob of rock about 45 px across, the seam at its heart.
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                let ragged = 0.55 + 0.9 * fbm(x as f32 / 40.0, y as f32 / 40.0, 3, seed ^ 0x27);
                let grain = hash01(x as u32, y as u32, seed ^ 0x28) * 1.5;
                if is_water(self.ground[i]) || d + grain > 46.0 * ragged {
                    continue;
                }
                self.ground[i] = if d + grain < 22.0 * ragged { vein } else { G_ROCK };
            }
        }
    }

    /// Chance of a tree at a point: the forest's natural density there, less on
    /// rock, in marsh and on dry ground, none on sand or water or above the treeline.
    pub fn forest_chance(&self, x: f32, y: f32) -> f32 {
        let g = self.ground[(y as usize).min(self.size - 1) * self.size + (x as usize).min(self.size - 1)];
        // Above the treeline, high on the mountainsides, nothing grows.
        let treeline = 1.0 - smoothstep(MOUNT_T - 0.3, MOUNT_T - 0.13, self.height(x, y));
        forest_density(x, y, self.size as f32 / 2.0, self.seed) * TREE_FACTOR[g as usize] * treeline
    }

    /// Grows a tree of the given crown radius; its species follows the region.
    pub fn plant(&mut self, x: f32, y: f32, r: f32) {
        let (ux, uy, s) = (x as u32, y as u32, self.seed);
        let conifer = hash01(ux, uy, s ^ 0x88) < fbm(x / 300.0, y / 300.0, 2, s ^ 0x99) * 1.3 - 0.35;
        let species = if conifer { 2 } else { (hash2(ux, uy, s ^ 0xDD) % 5 < 2) as u8 };
        self.stamp_tree(x, y, r, species);
    }

    fn stamp_tree(&mut self, cx: f32, cy: f32, r: f32, species: u8) {
        let base = 1 + species * 3;
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                if !self.inside(x, y) {
                    continue;
                }
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d2 = dx * dx + dy * dy;
                if d2 > r * r {
                    continue;
                }
                let i = self.idx(x as usize, y as usize);
                // No crown hangs over water or an old road.
                if is_water(self.ground[i]) || self.ground[i] == G_ROAD {
                    continue;
                }
                // Lit from the north-west, dark rim on the far side.
                let lit = (-dx - dy) / (r * 1.414);
                let rim = d2 > (r - 1.1) * (r - 1.1);
                let shade = if lit > 0.28 {
                    0
                } else if lit < -0.30 || (rim && lit < 0.05) {
                    2
                } else {
                    1
                };
                self.canopy[i] = base + shade;
            }
        }
    }

    /// Adds wear to one pixel, with its side effects: crops are trampled and
    /// canopy over a busy trail is worn away.
    #[inline]
    pub fn add_wear(&mut self, x: usize, y: usize, amount: u8) {
        let i = y * self.size + x;
        if self.cover[i] >= C_BUILDING {
            // Under a building the wear layer holds its warmth instead.
            return;
        }
        let w = self.wear[i].saturating_add(amount);
        self.wear[i] = w;
        let c = (y / CHUNK) * (self.size / CHUNK) + x / CHUNK;
        self.chunk_worn[c] = true;
        self.chunk_dirty[c] = true;
        if w > WEAR_KILLS_CROP && is_field(self.cover[i]) {
            self.cover[i] = C_NONE;
        }
        if w > WEAR_KILLS_CANOPY && self.canopy[i] != 0 {
            self.canopy[i] = 0;
        }
    }

    /// Notes that something affecting walking cost changed at a pixel.
    #[inline]
    pub fn touch(&mut self, x: usize, y: usize) {
        self.chunk_dirty[(y / CHUNK) * (self.size / CHUNK) + x / CHUNK] = true;
    }

    /// Sets the field cover of a pixel (sown, or reaped to stubble).
    #[inline]
    pub fn set_field(&mut self, x: usize, y: usize, cover: u8) {
        let c = (y / CHUNK) * (self.size / CHUNK) + x / CHUNK;
        self.cover[y * self.size + x] = cover;
        self.chunk_dirty[c] = true;
        self.chunk_crop[c] |= is_crop(cover);
    }

    /// Lets crops grow in a slice of the chunks that hold any: every such chunk
    /// gets its turn once per GROW_TICKS. Each crop pixel moves on a stage with
    /// some probability, a little faster on better soil, so a field ripens pixel
    /// by pixel. In winter whatever still stands dies back to stubble.
    pub fn grow_crops(&mut self, tick: u64, season: usize) {
        let per_row = self.size / CHUNK;
        let round = (tick / GROW_TICKS as u64) as u32;
        // Chance out of 256 per turn on the best soil: spring, summer, autumn.
        let chance = [12u32, 16, 8, 0][season];
        let mut c = (tick % GROW_TICKS as u64) as usize;
        while c < per_row * per_row {
            if self.chunk_crop[c] {
                let (cx, cy) = (c % per_row, c / per_row);
                let mut any = false;
                for y in cy * CHUNK..(cy + 1) * CHUNK {
                    for x in cx * CHUNK..(cx + 1) * CHUNK {
                        let i = y * self.size + x;
                        let cover = self.cover[i];
                        if !is_crop(cover) {
                            continue;
                        }
                        any = true;
                        let roll = hash2(x as u32, y as u32, round) & 255;
                        if season == WINTER {
                            if roll < 80 {
                                self.cover[i] = C_STUBBLE;
                            }
                        } else if !is_ripe(cover) && roll < chance * (60 + fertility(self.ground[i]) * 2 / 5) / 100 {
                            self.cover[i] = cover + 1;
                        }
                    }
                }
                self.chunk_crop[c] = any;
            }
            c += GROW_TICKS as usize;
        }
    }

    /// Wear left by one footstep: the two-by-two pixels under the foot, and a
    /// little on the ring of pixels round them.
    pub fn footstep(&mut self, x: i32, y: i32) {
        if x < 2 || y < 2 || x as usize >= self.size - 1 || y as usize >= self.size - 1 {
            return;
        }
        let (x, y) = (x as usize - 1, y as usize - 1);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.add_wear(x + dx, y + dy, WEAR_STEP);
        }
        for k in 0..2 {
            self.add_wear(x - 1, y + k, WEAR_SPILL);
            self.add_wear(x + 2, y + k, WEAR_SPILL);
            self.add_wear(x + k, y - 1, WEAR_SPILL);
            self.add_wear(x + k, y + 2, WEAR_SPILL);
        }
    }

    /// A cart wheel rolls over a pixel and wears its rut a little deeper.
    pub fn rut(&mut self, x: i32, y: i32) {
        if !self.inside(x, y) {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        let c = (y / CHUNK) * (self.size / CHUNK) + x / CHUNK;
        let chunk = self.ruts[c].get_or_insert_with(|| vec![0; CHUNK * CHUNK].into_boxed_slice());
        let p = &mut chunk[(y % CHUNK) * CHUNK + x % CHUNK];
        *p = p.saturating_add(RUT_STEP);
    }

    /// How deep the rut is at a pixel.
    #[inline]
    pub fn rut_at(&self, x: usize, y: usize) -> u8 {
        match &self.ruts[(y / CHUNK) * (self.size / CHUNK) + x / CHUNK] {
            Some(chunk) => chunk[(y % CHUNK) * CHUNK + x % CHUNK],
            None => 0,
        }
    }

    /// Daily: ruts fill in a little, in proportion, so they last as long as
    /// carts keep to them; a chunk with none left is let go.
    pub fn fill_ruts(&mut self) {
        for slot in self.ruts.iter_mut() {
            if let Some(chunk) = slot {
                let mut any = false;
                for p in chunk.iter_mut().filter(|p| **p > 0) {
                    *p -= (*p / RUT_FILL).max(1);
                    any |= *p > 0;
                }
                if !any {
                    *slot = None;
                }
            }
        }
    }

    /// Decays a slice of the worn chunks; every chunk gets its turn once per
    /// WEAR_DECAY_TICKS. Decay is proportional, so wear settles at a level that
    /// reflects traffic instead of being all or nothing.
    pub fn decay_wear(&mut self, tick: u64) {
        let per_row = self.size / CHUNK;
        let chunks = per_row * per_row;
        let phase = (tick % WEAR_DECAY_TICKS as u64) as usize;
        let mut c = phase;
        while c < chunks {
            if self.chunk_worn[c] {
                let (cx, cy) = (c % per_row, c / per_row);
                let mut any = false;
                for y in cy * CHUNK..(cy + 1) * CHUNK {
                    let row = &mut self.wear[y * self.size + cx * CHUNK..y * self.size + (cx + 1) * CHUNK];
                    for w in row.iter_mut() {
                        if *w > 0 {
                            *w -= (*w >> 5).max(1);
                            any |= *w > 0;
                        }
                    }
                }
                self.chunk_worn[c] = any;
                self.chunk_dirty[c] = true;
            }
            c += WEAR_DECAY_TICKS as usize;
        }
    }

    /// Digest of the whole world, for the determinism test. Blocks are hashed
    /// with their index and summed, so the parallel reduction order cannot matter.
    pub fn checksum(&self) -> u64 {
        let fold = |v: &Vec<u8>| -> u64 {
            v.par_chunks(4096)
                .enumerate()
                .map(|(i, c)| {
                    let mut h = 0xCBF2_9CE4_8422_2325u64 ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    for &b in c {
                        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01B3);
                    }
                    h
                })
                .reduce(|| 0, |a, b| a.wrapping_add(b))
        };
        fold(&self.ground) ^ fold(&self.cover).rotate_left(13) ^ fold(&self.wear).rotate_left(29) ^ fold(&self.canopy).rotate_left(43)
    }
}

/// How hilly the land is at a point, 0..1: smooth noise, its pattern bent
/// so the hills lie in winding bands rather than round blobs.
fn hilliness(x: f32, y: f32, s: u32) -> f32 {
    let wx = x + (fbm(x / 1300.0, y / 1300.0, 2, s ^ 0xB1) - 0.5) * 700.0;
    let wy = y + (fbm(x / 1300.0, y / 1300.0, 2, s ^ 0xB2) - 0.5) * 700.0;
    fbm(wx / 700.0, wy / 700.0, 4, s ^ 0x22)
}

/// The height of the land at a point, about 0..1 (below 0 in the sea): low
/// rolling hills on broad swells, a little higher at the start; in a valley
/// rising gently away from the sea and up the range's massif to its crest,
/// which stands above MOUNT_T all along (`crest_height`).
fn land_height(x: f32, y: f32, half: f32, s: u32, hill: f32, valley: Option<&Valley>) -> f32 {
    let home = smoothstep(700.0, 150.0, (x - half).hypot(y - half));
    let broad = fbm(x / 2600.0, y / 2600.0, 3, s ^ 0xB3);
    let mut h = 0.03 + 0.16 * smoothstep(0.3, 0.75, hill) + 0.08 * smoothstep(0.3, 0.7, broad) + 0.04 * home;
    if let Some(v) = valley {
        let sea = v.sea_depth(x, y);
        if sea > 0.0 {
            return -0.02 - 0.00003 * sea.min(3000.0);
        }
        h = h * (0.2 + 0.8 * smoothstep(0.0, 400.0, -sea)) + 0.06 * smoothstep(0.0, 2500.0, -sea);
        h += MASSIF_LIFT * v.massif(x, y);
    }
    h
}

/// The height of the range's crest band at a point, which stands above
/// MOUNT_T all along whatever wears the land down (0 off it).
fn crest_height(x: f32, y: f32, valley: Option<&Valley>) -> f32 {
    let ridge = valley.map_or(-1.0, |v| v.ridge(x, y));
    if ridge > 0.0 { MOUNT_T + 0.05 + 0.15 * ridge.min(1.0) } else { 0.0 }
}

/// Chance of a tree at a point. Forest is the rule: where the noise is above
/// its middle the canopy is closed, a narrow band below that is open woodland,
/// and only the rest - and a small glade around the start - is open ground.
fn forest_density(x: f32, y: f32, half: f32, seed: u32) -> f32 {
    let d = ((x - half).powi(2) + (y - half).powi(2)).sqrt();
    let f = fbm(x / 480.0, y / 480.0, 4, seed ^ 0xAA);
    // Open within ~80 px of the start, thinning forest out to ~190: the first
    // houses are built of the trees that stand where the town will be.
    let glade = (1.0 - (d - 80.0) / 110.0).clamp(0.0, 1.0);
    // Whatever the noise says, there are woods around the start: thickest
    // some 350 px out, where the town's timber will come from.
    let home_woods = (1.0 - (d - 350.0).abs() / 350.0).max(0.0);
    let v = f - 0.36 - glade * 0.6 + home_woods * 0.22;
    // A few lone trees everywhere.
    let lone = if hash2(x as u32 / 24, y as u32 / 24, seed ^ 0xBB).is_multiple_of(7) { 0.035 } else { 0.004 };
    (v * 20.0).clamp(lone, 1.0)
}
