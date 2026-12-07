//! The world: four byte layers over a square pixel map, plus map generation.

use crate::config::*;
use crate::rng::{fbm, hash01, hash2, smoothstep};
use crate::terrain::{drain, erode, rivers, smooth, Drainage, Grid, NONE};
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
pub const G_WATER: u8 = 8;
pub const G_DEEP: u8 = 9;
pub const G_ROAD: u8 = 10; // an old road: packed for good, never grown over
pub const G_MOUNTAIN: u8 = 11; // a mountain range: nobody crosses it, nothing is built on it
pub const G_SEA: u8 = 12; // the open sea: deep, and it never freezes
pub const G_DITCH: u8 = 13; // a stream's thin top: waded slowly, never built on
/// A sulphur node's ore (`World::nodes`): no ground of its own - a pit in
/// the rock, drawn at the node (`render::cracks_pass`).
pub const ORE_SULPHUR: u8 = 200;
/// A crystal vein's (`config::MAGIC`): as a sulphur pit, a node in the rock
/// with no ground of its own, drawn at the node - blue crystal in the rock.
pub const ORE_CRYSTAL: u8 = 201;
pub const G_PAVED: u8 = 14; // a stone road the free hands laid: the fastest going, for good
pub const GROUND_KINDS: usize = 15;
pub const GROUND_NAMES: [&str; GROUND_KINDS] = ["lush", "dry", "dirt", "rock", "coal", "iron", "sand", "gravel", "water", "deep", "road", "mountain", "sea", "ditch", "paved"];

/// How well crops do on this ground, 0..=100. Zero: nothing grows.
#[inline]
pub fn fertility(g: u8) -> u32 {
    [100, 50, 75, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0][g as usize]
}

/// Walking speed on this ground relative to grass. Never 0: no way leads
/// over a mountain or the sea, but a way along their edge crosses a pixel
/// of them now and then, and whoever stood on one at no pace stood there
/// for good. They are waded off like water.
#[inline]
pub fn pace(g: u8) -> f32 {
    [1.0, 1.0, 1.0, 0.85, 0.85, 0.85, 0.75, 0.9, 0.3, 0.3, OLD_ROAD_PACE, 0.3, 0.3, 0.5, PAVED_PACE][g as usize]
}

#[inline]
pub fn can_build(g: u8) -> bool {
    g < G_WATER || g == G_PAVED
}

/// A road laid for good, whatever its wear: an old road or a stone road.
#[inline]
pub fn is_laid(g: u8) -> bool {
    g == G_ROAD || g == G_PAVED
}

/// Packed road, whether worn in by feet, an old road or a stone road.
#[inline]
pub fn is_road(g: u8, wear: u8) -> bool {
    is_laid(g) || wear >= WEAR_DIRT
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
// so the three crops take 0..24. Reaped or dead it is C_STUBBLE. (Hops, 3,
// and barley, 4, were taken out on 2026-12-02, the owner's: their numbers
// stay free, as a save keeps a farm's crop and its field's pixels by them -
// `retired_crop`, `Game::after_load`.)
pub const C_NONE: u8 = 0;
pub const CROPS: usize = 3;
pub const WHEAT: u8 = 0;
pub const POTATO: u8 = 1;
pub const HEMP: u8 = 2;
/// A farm may keep animals instead of growing a crop.
pub const CATTLE: u8 = 5;
pub const SHEEP: u8 = 6;
pub const PIGS: u8 = 7;
pub const FARM_KINDS: usize = 8;
pub const FARM_NAMES: [&str; FARM_KINDS] = ["WHEAT", "POTATOES", "HEMP", "", "", "CATTLE", "SHEEP", "PIGS"];

/// A cover pixel of something gone, in a save from before 2026-12-02, and
/// what it is laid back as: a field's of a crop gone (hops or barley),
/// stubble; a grave's mound (107, 108), bare ground.
pub fn retired_cover(c: u8) -> Option<u8> {
    match c {
        _ if (CROPS as u8 * 8..C_STUBBLE).contains(&c) => Some(C_STUBBLE),
        107 | 108 => Some(C_NONE),
        _ => None,
    }
}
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
/// A silo's wall, a stone quarry's spoil heap and an iron mine's ore heap, each
/// as lit side then dark side.
pub const M_SILO: u8 = 82;
/// A wall's trench: where a section is still to go up, or was knocked down.
/// The living go round it as round a site; the dead walk through.
pub const M_TRENCH: u8 = 83;
pub const M_SPOIL: u8 = 84;
/// Lime water in a tannery's barrel: white.
pub const M_LIME: u8 = 85;
pub const M_RUST: u8 = 86;
/// Bee hives: the box, and its lid.
pub const M_HIVE: u8 = 88;
/// The water down a well.
pub const M_WELL: u8 = 90;
/// A brewery's copper vats.
pub const M_VAT: u8 = 91;
/// A mark a walker leaves on the ground: footsteps piled on a spot
/// (`World::footsteps`), or a cart wheel's rut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Steps { x: i32, y: i32, times: u8, count: u32 },
    Rut { x: i32, y: i32 },
}

/// From this many marks on, they are put on the ground on all cores at once
/// (`World::mark_all`); fewer are not worth waking the threads for.
const MARKS_AT_ONCE: usize = 256;

/// The pixels a footstep at (x, y) wears, and by how much each time: the
/// two-by-two under the foot, then the ring round them.
#[inline]
fn footprint(x: i32, y: i32, times: u8) -> [(usize, usize, u8); 12] {
    let (x, y) = (x as usize - 1, y as usize - 1);
    let (step, spill) = (WEAR_STEP.saturating_mul(times), WEAR_SPILL.saturating_mul(times));
    [
        (x, y, step),
        (x + 1, y, step),
        (x, y + 1, step),
        (x + 1, y + 1, step),
        (x - 1, y, spill),
        (x + 2, y, spill),
        (x, y - 1, spill),
        (x, y + 2, spill),
        (x - 1, y + 1, spill),
        (x + 2, y + 1, spill),
        (x + 1, y - 1, spill),
        (x + 1, y + 2, spill),
    ]
}

/// One pixel worn `amount`, `count` times over (as `World::add_wear` that
/// many times): each time by what the ground had come to by then - less
/// off the roads, in full once it is worn to dirt; crops trampled and
/// canopy worn away past their marks. False under a building, which
/// footsteps do not wear.
#[inline]
fn wear_px(wear: &mut u8, cover: &mut u8, canopy: &mut u8, ground: u8, amount: u8, count: u32) -> bool {
    if *cover >= C_BUILDING {
        return false;
    }
    let (mut w, part) = (*wear, amount.div_ceil(OFF_ROAD_WEAR));
    for _ in 0..count {
        w = w.saturating_add(if w < WEAR_DIRT && !is_laid(ground) { part } else { amount });
    }
    *wear = w;
    if w > WEAR_KILLS_CROP && is_field(*cover) {
        *cover = C_NONE;
    }
    if w > WEAR_KILLS_CANOPY && *canopy != 0 {
        *canopy = 0;
    }
    true
}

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
/// Timber: the stakes and planks of a wall's stairs, a gatehouse and a
/// tower; and a gate's leaves, which the living pass through and the dead
/// do not. (A wooden wall's palisade too, till 2026-11-23.)
pub const M_STAKE: u8 = 103;
pub const M_WALK: u8 = 104;
pub const M_GATE: u8 = 105;
/// Every other stake catches the light.
pub const M_STAKE_LIT: u8 = 106;
// (107 and 108 were a grave's mound, fresh and grown over, till the
// graveyard went on 2026-12-02: not to be used again - a save's grave
// pixels are laid back as bare ground, `retired_cover`.)
/// A moat's water, between its banks.
pub const M_MOAT: u8 = 109;
/// A work floor or a storage yard's trodden ground: stood on to fetch and
/// stack, but dear to walk across, so nobody takes a way through it. Drawn
/// flat, as a path.
pub const M_YARD: u8 = 110;
// (111 and 112 were a wooden wall's earth bank, till 2026-11-23.)
/// A stone wall: its masonry faces (the battlements' merlons lit), and the
/// flagstones of its walkway and their joints.
pub const M_MASONRY: u8 = 113;
pub const M_FLAGS: u8 = 115;
/// A storage yard's low rail: it throws only a short shadow, and is
/// stepped over like the floor it rings (`floor`).
pub const M_RAIL: u8 = 117;
/// Sulphur stacked in a sulphur mine's yard, and the block's shaded edge.
pub const M_SULPHUR: u8 = 118;
/// A sulphur quarry's open pit, the middle of the building (the owner,
/// 2026-11-30): the dark hole, its terraced wall lit and in shade, and the
/// sulphur crust round the lip, bright and dull. Sunk, not built up: it
/// throws no shadow.
pub const M_PIT: u8 = 120;
/// Crystals stacked in a crystal mine's yard, and the block's shaded edge
/// (`config::MAGIC`): blue, the owner's (2026-12-01).
pub const M_CRYSTAL: u8 = 125;
/// A crystal mine's pit, as a sulphur quarry's (`M_PIT`): the dark hole,
/// its wall of grey rock lit and in shade, and blue crystal round the lip,
/// bright and dull.
pub const M_CRYSTAL_PIT: u8 = 127;
/// A rune cut in a standing stone and painted red, as rune stones are
/// painted now (the owner, 2026-12-01): a stone circle's, a mage tower's.
/// By night it glows.
pub const M_RUNE: u8 = 132;
/// A trap's ground (`sim::trap`): the point of a stake, the churned earth it
/// stands in, and the lid of a powder mine. Low: everyone walks over them.
pub const M_SPIKE: u8 = 133;
pub const M_CHURNED: u8 = 134;
pub const M_LID: u8 = 135;
/// A yard's edge (the owner, 2026-12-06): planks laid flat on its earth, in
/// two shades, and the joints between them. Walked over as the floor it
/// edges (`floor`), and lying flat, it throws no shadow.
pub const M_PLANK: u8 = 136;
/// A stone bridge's deck (the owner, 2026-12-06): flagstones in two shades,
/// and the joints between them. Walked over (`floor`), a bridge's
/// (`is_bridge`), at a stone road's pace (`World::pace_at`).
pub const M_DECK_STONE: u8 = 139;
/// A stone quarry's open pit (the owner, 2026-12-06: "a "quarry" open pit
/// like design for stone"): its floor at the bottom, its cut faces lit and
/// in shade, the ledges stepped down to it and the worked ground round the
/// lip; a block lying where it was cut, lit and shaded; the derrick's boom
/// overhead. A floor (`floor`): it throws no shadow, and its quarrymen walk
/// all of it, round the blocks and under the boom.
pub const M_QUARRY: u8 = 142;
/// Dressed stone stacked in a stone quarry's yard and on its banker stones,
/// and its shaded edge.
pub const M_CUT_STONE: u8 = 150;
/// Wall stairs (since 2026-12-07): a stone step's tread, and the shade of
/// its riser and of the kerb along the flight. Of the wall (`is_wall`),
/// but no masonry of its band (`is_stone_wall`): climbed by the living
/// and, as the timber stairs were, by the dead.
pub const M_STEP: u8 = 152;
pub const MATERIALS: usize = 154;

/// A stone bridge's deck?
#[inline]
pub fn stone_deck(c: u8) -> bool {
    (M_DECK_STONE..M_DECK_STONE + 3).contains(&c)
}

/// Part of a trap: stakes, or a powder mine?
#[inline]
pub fn is_trap(c: u8) -> bool {
    (M_SPIKE..=M_LID).contains(&c)
}

/// Part of a quarry's pit, a sulphur quarry's or a crystal mine's?
#[inline]
pub fn is_pit(c: u8) -> bool {
    (M_PIT..M_PIT + 5).contains(&c) || (M_CRYSTAL_PIT..M_CRYSTAL_PIT + 5).contains(&c)
}

/// Part of a stone quarry's pit?
#[inline]
pub fn is_quarry(c: u8) -> bool {
    (M_QUARRY..M_QUARRY + 8).contains(&c)
}

/// Part of a stone wall, which the dead cannot climb?
#[inline]
pub fn is_stone_wall(c: u8) -> bool {
    (M_MASONRY..M_FLAGS + 2).contains(&c)
}

/// Part of a wall or a gate? Pieces of wall may overlap one another.
#[inline]
pub fn is_wall(c: u8) -> bool {
    matches!(c, M_STAKE | M_STAKE_LIT | M_WALK | M_GATE) || is_stone_wall(c) || c == M_STEP || c == M_STEP + 1
}

/// A yard's or work floor's trodden ground, or a yard's low rail, or a trap,
/// or a stone quarry's pit:
/// stood on, but dear to walk across.
#[inline]
pub fn floor(c: u8) -> bool {
    c == M_YARD || c == M_RAIL || (M_PLANK..M_PLANK + 3).contains(&c) || is_trap(c) || stone_deck(c) || is_quarry(c)
}

/// Does this cover stand up from the ground - a building, not its garden,
/// nor a trap?
#[inline]
pub fn stands_up(c: u8) -> bool {
    c >= C_BUILDING && c != M_GARDEN && !is_trap(c)
}

/// Materials that lie open to the sky, so snow settles on them.
#[inline]
pub fn takes_snow(m: u8) -> bool {
    (M_ROOF..M_ROOF_END).contains(&m) || (M_LOGS..=M_HIVE + 1).contains(&m)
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
    c == C_BRIDGE || c == C_RAIL || stone_deck(c)
}

#[inline]
pub fn is_field(c: u8) -> bool {
    is_crop(c) || c == C_STUBBLE
}

// Canopy: 0 = none, then three shades (lit, mid, dark) each of two deciduous
// species (1-3, 4-6) and conifers (7-9).
pub const CANOPY_KINDS: usize = 10;

/// How far making the world has got, for the loading screen: a share of the
/// work done (0 to 1) and what is being made now. Set as `World::generate_as`
/// and `Game::with_world` go; read by the window while it waits.
pub static PROGRESS: std::sync::Mutex<(f32, &str)> = std::sync::Mutex::new((0.0, ""));

/// Notes how far making the world has got (`PROGRESS`).
pub fn progress(done: f32, what: &'static str) {
    if let Ok(mut p) = PROGRESS.lock() {
        *p = (done, what);
    }
}

/// A save keeps a world's small parts whole; of the four pixel layers only
/// the chunks that differ from the map as made (`save.rs`).
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct World {
    /// The old roads' bridges, bank to bank, as laid.
    pub old_bridges: Vec<((f32, f32), (f32, f32))>,
    pub size: usize,
    #[serde(skip)]
    pub ground: Vec<u8>,
    #[serde(skip)]
    pub cover: Vec<u8>,
    #[serde(skip)]
    pub wear: Vec<u8>,
    #[serde(skip)]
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
    /// The stone map (since 2026-11-26, the owner: "like the tree map"):
    /// every loose stone, one to each STONE_STEP square at most, as a packed
    /// `Stone` (0: none). Made again from the seed on loading, and a stone
    /// counted there only while any of its pixels is still loose stones in
    /// the saved cover (`recount_stones`): a stone is mined whole, so
    /// nothing else of it need be saved.
    #[serde(skip)]
    pub stones: Vec<u16>,
    /// The stones in each chunk (by where their middles are), at most:
    /// one built over is found out the next time it is looked at.
    #[serde(skip)]
    pub stone_count: Vec<u16>,
    /// The tree map: every tree, one to each TREE_CELL square at most, as a
    /// packed `Tree` (0: none). Made again from the seed on loading; the
    /// canopy layer is drawn from it.
    #[serde(skip)]
    pub trees: Vec<u16>,
    /// The squares whose tree changed since the map was made, and what they
    /// hold now: saved, and laid back on the made map when loading. Noted
    /// only once the map is made (`tree_record`).
    pub tree_edits: std::collections::BTreeMap<u32, u16>,
    #[serde(skip)]
    pub tree_record: bool,
    /// The squares where a felled tree lies, not yet chopped up.
    pub trunks: Vec<u32>,
    /// The lie of the land: a height 0..=255 for every RELIEF_CELL square,
    /// for shading slopes and for where snow settles first.
    pub relief: Vec<u8>,
    /// The mountains' own height map, for drawing only (`peaks.rs`): made
    /// with the map, and again on loading.
    #[serde(skip)]
    pub peaks: crate::peaks::Peaks,
    /// Seed of the generated map; 0 and `natural_forest` false for a blank world.
    pub seed: u32,
    /// Whether forest is this land's natural state, so trees return when it is left alone.
    pub natural_forest: bool,
    /// The nodes mines stand on: position and the ore (G_ROCK, G_COAL, G_IRON).
    pub nodes: Vec<(f32, f32, u8)>,
    /// The home hills' nodes (`home_hills`), one of each ore: made with the
    /// map, and the first of its nodes (`find_nodes`).
    #[serde(skip)]
    pub home: Vec<(f32, f32, u8)>,
    /// The old roads' gates at the map's edge (empty: one road from each
    /// side, `World::gate`).
    pub gates: Vec<(f32, f32)>,
    /// The heads of the fjords, where each ends in a point.
    pub fjord_heads: Vec<(f32, f32)>,
    /// How the mountains stand round the map (`generate_laid`).
    pub layout: Layout,
    /// On a walled map, where the dead come in, at the map's edge: the
    /// eastmost first (empty: from any side, `Game::raid_bearing`).
    pub raid_ways: Vec<(f32, f32)>,
    /// How broad each of them is at its mouth, in px (`Way::half` twice):
    /// a wave's numbers are shared out by it (`Game::wave_bodies`). Empty
    /// in a save from before 2026-11-29 till its map is made again.
    #[serde(default)]
    pub raid_sizes: Vec<f32>,
    /// Which of `raid_ways` are a valley's side gorges (`valley_gorges`):
    /// never a whole wave, a fifth of one at the most (`Game::wave_bodies`).
    #[serde(default)]
    pub raid_gorge: Vec<bool>,
    /// The kind of map it was made as (empty for a blank one).
    #[serde(skip)]
    pub kind: &'static str,
    /// The seed it was made from (`generate_as`), so a save can make it again.
    pub map_seed: u64,
    /// Each chunk's hashes (`chunk_hashes`) as the map was made: a save
    /// keeps only the chunks of each layer that differ from it. Empty if not
    /// worked out.
    #[serde(skip)]
    pub made: Vec<[u64; 4]>,
}

/// No stream rises within START_DRY of the start, and water runs round it.
/// A river is wherever its map kind's `river_flow` of rain runs through a
/// square (a square's own rain is 1, up to 3 on the heights); its half width
/// grows with the root of its flow, from RIVER_HW_LEAST there by
/// RIVER_HW_GROW to the kind's `river_widest`, and it wanders up to the
/// kind's `river_wiggle` either side of the course the water takes.
const START_DRY: f32 = 450.0;
/// Around the start a steppe, room for a small town (the owner,
/// 2026-11-26): no forest within START_STEPPE px of it, the trees coming
/// in over STEPPE_EDGE beyond, the edge ragged (`World::forest_chance`) -
/// nor do seedlings take root there. (With no trees on the first sites to
/// fell, the town starts with STEPPE_WOOD the more.)
const START_STEPPE: f32 = 200.0;
const STEPPE_EDGE: f32 = 80.0;
/// The opening the first town stands in, to where the forest has closed
/// again at the farthest its ragged edge reaches (half STEPPE_EDGE more):
/// no node of any ore within it (`World::find_nodes`).
pub const START_OPENING: f32 = START_STEPPE + STEPPE_EDGE * 1.5;
const RIVER_HW_LEAST: f32 = 3.0;
const RIVER_HW_GROW: f32 = 0.063;
/// Above a river, its stream: from TRICKLE_SHARE of a river's flow on, half
/// as wide as STREAM_HW (least, most) as the flow grows to a river's - a trickle one
/// or two pixels wide, then a brook. Only a stream that runs into a river
/// (or becomes one) is drawn. A trickle up to TRICKLE_HW runs up to
/// MOUNT_CREEP px up a mountainside; below the mountain (or from its source)
/// the first FORD_LEN px of a stream no wider than FORD_HW either side can be
/// waded; then it is water like any other.
const TRICKLE_SHARE: f32 = 0.4;
const STREAM_HW: (f32, f32) = (0.8, 2.5);
const TRICKLE_HW: f32 = 1.2;
const MOUNT_CREEP: f32 = 80.0;
const FORD_LEN: f32 = 150.0;
const FORD_HW: f32 = 2.0;
const CREEP_WALK: usize = 40;
/// The land rises by its map kind's `tilt` over TILT_SPAN in from the sea
/// and the map's edges, so most of the water runs off rather than standing
/// in hollows (less tilt: more lakes).
const TILT_SPAN: f32 = 3500.0;
/// A lake fills a hollow as deep (in height) and as many relief squares
/// across as its map kind's `lake` says; deep water where it is LAKE_DEEP
/// deeper than that; its edge ragged by LAKE_RAGGED, with a sandy shore
/// LAKE_SHORE wide. The ground is moister within BANK_REACH of a river's banks.
const LAKE_DEEP: f32 = 0.02;
const LAKE_RAGGED: f32 = 0.004;
const LAKE_SHORE: f32 = 0.0015;
/// Water in a patch smaller than this many pixels - about a house - is grass.
const SMALL_LAKE: usize = 400;
/// No lake stands this high: up in the mountains a hollow stays dry.
const LAKE_HIGH: f32 = 0.45;
const BANK_REACH: f32 = 110.0;
/// Land this steep (height per pixel) is bare rock.
const ROCK_STEEP: f32 = 0.0016;

/// Mountains anywhere: ranges rise where a slow, warped noise (UPLIFT_SCALE
/// across) runs above the first of the map kind's `uplift`, at full height
/// from the second; their crests follow a ridged noise RANGE_SCALE across, a
/// band the kind's `crest_band` either side of its middle, and lift the land
/// by up to RANGE_LIFT, dipping to
/// saddles here and there (RANGE_SADDLE). None within
/// START_CLEAR of the start (rising over the next half of that again), and
/// none within PASS_CLEAR of an old road's line, fading in to PASS_FADE: the
/// old roads come in through passes. Land above MOUNT_T is mountain.
const UPLIFT_SCALE: f32 = 3200.0;
const RANGE_SCALE: f32 = 1000.0;
const RANGE_LIFT: f32 = 0.75;
/// Saddles across a range where a noise RANGE_SADDLE_SCALE across is below
/// the first of RANGE_SADDLE, the range at full height from the second.
const RANGE_SADDLE: (f32, f32) = (0.36, 0.48);
const RANGE_SADDLE_SCALE: f32 = 650.0;
const START_CLEAR: f32 = 900.0;
/// (On a walled map no more than this share of half its side: on a small
/// one its ranges take up the land, and the ranges inside need room too.)
const START_CLEAR_MOST: f32 = 0.3;
/// On a map of passes the clear ground about the start is this much wider
/// (the owner, 2026-11-25: the ranges round the town stand fair, "maybe add
/// 10% space in the central area").
const PASSES_CLEAR: f32 = 1.1;
/// Inside a map of passes the ranges stand thicker than its kind has them,
/// whatever the kind: where the uplift noise runs above these, with a crest
/// band this broad - with the ranges along its sides about 45% of the map,
/// near twice what the sides alone make (the owner, 2026-11-23).
const PASSES_UPLIFT: (f32, f32) = (0.26, 0.38);
const PASSES_BAND: f32 = 0.33;
const PASS_CLEAR: f32 = 120.0;
const PASS_FADE: f32 = 420.0;
pub const MOUNT_T: f32 = 0.62;
/// The fjord coast, on a map whose half is at least COAST_MIN: the sea along
/// the south or the west edge, its shore COAST_OUT in from the edge and
/// swinging COAST_SWING, a beach COAST_BEACH wide before it; as many fjords
/// as the map kind's `fjords` (least, most) cut in from it, FJORD_LEN (least, most) long, FJORD_HALF
/// either side of their line at the mouth and narrowing to a point at the
/// head, wandering FJORD_WANDER either way. None comes within FJORD_CLEAR of
/// the start, or within FJORD_ROAD of an old road's line; one cut shorter
/// than FJORD_SHORTEST is left out. Along their sides the land rises to
/// mountains, highest FJORD_FLANK out from the water. The fjords' lines are
/// kept as points FJORD_STEP apart.
const COAST_MIN: f32 = 2600.0;
const COAST_OUT: f32 = 380.0;
const COAST_SWING: f32 = 160.0;
const COAST_BEACH: f32 = 25.0;
const FJORD_LEN: (f32, f32) = (1500.0, 4000.0);
const FJORD_HALF: f32 = 150.0;
const FJORD_WANDER: f32 = 500.0;
const FJORD_CLEAR: f32 = 1200.0;
const FJORD_ROAD: f32 = 350.0;
const FJORD_SHORTEST: f32 = 600.0;
const FJORD_FLANK: f32 = 260.0;
const FJORD_STEP: f32 = 8.0;
/// Gullies worn down the slopes: the largest this far apart and this deep,
/// at full depth on slopes this steep (height per pixel) and up.
const EROSION_WAVE: f32 = 192.0;
const EROSION_DEPTH: f32 = 0.06;
const EROSION_STEEP: f32 = 0.0012;

/// A walled map (`Layout::Valley`, `Layout::Passes`): a range stands along
/// a side of the map, as deep as WALL_DEEP (least, most) of the map's side
/// - swinging slowly between them along its length, with spurs and bays
/// WALL_RAGGED of the side deep on that - falling to the floor over the last
/// WALL_FOOT of its depth. A way in cuts through it WAY_FADE of the side
/// beyond its own width, its sides wandering WAY_RAGGED of the side. On a map of passes one side stands open WAY_WIDE (least, most) of
/// the side either way of its middle, and each pass is WAY_PASS of the side
/// either way of its line (half again as broad where there are only two),
/// never under WAY_LEAST px.
const WALL_DEEP: (f32, f32) = (0.11, 0.19);
const WALL_RAGGED: f32 = 0.05;
const WALL_FOOT: f32 = 0.4;
const WAY_FADE: f32 = 0.03;
const WAY_RAGGED: f32 = 0.05;
const WAY_WIDE: (f32, f32) = (0.40, 0.50);
const WAY_PASS: (f32, f32) = (0.08, 0.13);
const WAY_LEAST: f32 = 260.0;
/// In a valley a range stands along the east side too, open WAY_VALLEY of
/// the side either way of a spot along it - half the valley's breadth - and
/// the start lies VALLEY_START of the side in from the west, not in the middle.
const WAY_VALLEY: f32 = 0.175;
const VALLEY_START: f32 = 0.35;
/// A valley's floor winds between its ranges, which fill the rest of the map
/// (`valley_floor`; the owner's picture, 2026-11-23). All in shares of the
/// map's side: from the start westward it reaches VALLEY_HOME either way of
/// a straight line to the road's gate; eastward VALLEY_WIDE (least, most),
/// its middle wandering up to VALLEY_WANDER on the way to the east gap, and
/// at one place it closes to a neck VALLEY_NECK either way (twice as wide
/// since 2026-11-25, the owner: the least and the neck about doubled, the most as
/// far as the rims leave room). Its sides are
/// ragged by up to VALLEY_RAGGED, in spurs and bays VALLEY_BAY across, but
/// never nearer its middle than VALLEY_CORE; the ranges rise to mountain
/// over VALLEY_FOOT, and along the north and south edges stand at least
/// VALLEY_RIM deep.
const VALLEY_HOME: f32 = 0.25;
const VALLEY_WIDE: (f32, f32) = (0.18, 0.30);
const VALLEY_WANDER: f32 = 0.3;
const VALLEY_NECK: f32 = 0.165;
const VALLEY_RAGGED: f32 = 0.18;
const VALLEY_BAY: f32 = 0.09;
const VALLEY_CORE: f32 = 0.035;
const VALLEY_FOOT: f32 = 0.045;
const VALLEY_RIM: f32 = 0.10;
/// Side gorges beside a valley's mouth (`valley_gorges`,
/// dokumentation/valley-ways-plan.md; the owner, 2026-11-30: part of a large
/// wave by smaller paths, so the defence must spread out, the dead still
/// only from the east): one or two by the seed, each GORGE_HALF of the side
/// either way of its line (never under GORGE_HALF_LEAST px), its opening in
/// the east range GORGE_SPUR of the side of rock away from the mouth's,
/// kept GORGE_EDGE of the side off the map's north and south edges; it runs
/// west behind the valley's side range and comes down into the floor
/// GORGE_EXIT (least, most) of the side east of the start.
const GORGE_HALF: f32 = 0.035;
const GORGE_HALF_LEAST: f32 = 130.0;
const GORGE_SPUR: f32 = 0.03;
const GORGE_EDGE: f32 = 0.04;
const GORGE_EXIT: (f32, f32) = (0.06, 0.16);
/// One more gorge, through the north or the south edge by the seed (the
/// owner, 2026-12-03), at the map's east end: GORGE_FAR of the side in from
/// the west (least, most), winding GORGE_WIND of the side.
const GORGE_FAR: (f32, f32) = (0.84, 0.90);
const GORGE_WIND: f32 = 0.2;
/// How high a walled map's ranges stand (the owner, 2026-11-25: high tops
/// everywhere looked bad - more grey rock): bare rock round WALL_ROCK, a
/// little over mountain height, rolling WALL_ROLL either way over
/// WALL_ROLL_SCALE; the snowy peaks only in massifs, where a noise
/// WALL_MASSIF_SCALE across runs above the first of WALL_MASSIF, up to
/// WALL_PEAK at the second. And over it all (the owner, 2026-11-27: "make
/// it mountains with a height map, we don't want the flatness"), ridges and
/// the valleys between them: a ridged noise WALL_RIDGE_SCALE across, a
/// finer one WALL_RIDGE_SCALE / 3 across, together WALL_RELIEF high - from
/// WALL_RELIEF_LOW under the rock's height (never down to mountain height,
/// `MOUNT_T`: the range stays whole) to the rest over it, so the ridges
/// catch the light and only their crests take the winter's snow.
const WALL_ROCK: f32 = 0.74;
const WALL_ROLL: f32 = 0.03;
const WALL_ROLL_SCALE: f32 = 500.0;
const WALL_RIDGE_SCALE: f32 = 1100.0;
const WALL_RELIEF: f32 = 0.20;
const WALL_RELIEF_LOW: f32 = 0.10;
const WALL_MASSIF: (f32, f32) = (0.56, 0.72);
const WALL_MASSIF_SCALE: f32 = 1400.0;
const WALL_PEAK: f32 = 1.05;

/// How the mountains stand round the map, the new game's MAP: a valley
/// between ranges along the north and the south, the only old road in from
/// the west and the dead from the east, through a gap in a range there; passes - ranges all round with one
/// side open and two or three passes through the others, a road and the dead
/// by each; or open land - ranges anywhere, a road from every side (the map
/// as it was before 2026-11-23).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Layout {
    Valley,
    Passes,
    #[default]
    Open,
}

pub const LAYOUTS: [Layout; 3] = [Layout::Valley, Layout::Passes, Layout::Open];

impl Layout {
    pub fn name(self) -> &'static str {
        match self {
            Layout::Valley => "Valley",
            Layout::Passes => "Passes",
            Layout::Open => "Open land",
        }
    }

    /// The word `--layout` knows it by.
    pub fn key(self) -> &'static str {
        match self {
            Layout::Valley => "valley",
            Layout::Passes => "passes",
            Layout::Open => "open",
        }
    }

    pub fn named(key: &str) -> Option<Layout> {
        LAYOUTS.into_iter().find(|l| l.key() == key)
    }

    /// The sides of the map a range stands along (north, south, west, east,
    /// as `World::gate` numbers them).
    fn walled(self) -> &'static [u32] {
        match self {
            // (Its north and south ranges are the sides of its floor: `valley_floor`.)
            Layout::Valley => &[3],
            Layout::Passes => &[0, 1, 2, 3],
            Layout::Open => &[],
        }
    }

    /// Where the game starts: the middle of the map, but in a valley well
    /// to the west of it, away from where the dead come in.
    pub fn start(self, size: usize) -> (f32, f32) {
        let n = size as f32;
        (n * if self == Layout::Valley { VALLEY_START } else { 0.5 }, n * 0.5)
    }

    /// The ways in through a walled map's ranges, the eastmost first; none
    /// on open land.
    fn ways(self, size: usize, s: u32) -> Vec<Way> {
        let n = size as f32;
        let between = |(lo, hi): (f32, f32), k: u32| lo + (hi - lo) * hash01(s, k, 0xA1);
        let mut ways = match self {
            Layout::Open => Vec::new(),
            // (The whole of the west side: no range stands there.)
            // (The dead by the east only, for good: the west is the safe land
            // the town defends - the owner, 2026-11-23.)
            Layout::Valley => vec![Way { side: 3, along: n * between((0.38, 0.62), 65), half: n * WAY_VALLEY, road: false, raid: true }, Way { side: 2, along: n * between((0.4, 0.6), 60), half: n, road: true, raid: false }],
            Layout::Passes => {
                let open = hash2(s, 61, 0xA1) % 4;
                // Two passes or three: with two, one of the other sides has
                // none, and each is half again as broad.
                let none = (hash2(s, 62, 0xA1) % 2 == 0).then(|| hash2(s, 63, 0xA1) % 3);
                let broad = if none.is_some() { 1.5 } else { 1.0 };
                let mut ways = vec![Way { side: open, along: n * 0.5, half: n * between(WAY_WIDE, 64), road: true, raid: true }];
                for (k, side) in (0..4u32).filter(|&e| e != open).enumerate() {
                    if none != Some(k as u32) {
                        ways.push(Way { side, along: n * between((0.3, 0.7), 70 + side), half: (n * between(WAY_PASS, 80 + side) * broad).max(WAY_LEAST), road: true, raid: true });
                    }
                }
                ways
            }
        };
        ways.sort_by(|a, b| b.at(n).0.total_cmp(&a.at(n).0));
        ways
    }
}

/// A way in through a walled map's ranges: the side of the map it is on
/// (north, south, west, east), where along that side its middle lies and how
/// far it reaches either way; whether an old road comes in by it, and
/// whether the dead do.
#[derive(Clone, Copy)]
struct Way {
    side: u32,
    along: f32,
    half: f32,
    road: bool,
    raid: bool,
}

/// A point as a side of the map sees it: how far along the side, and how far in from it.
fn from_side(side: u32, x: f32, y: f32, size: f32) -> (f32, f32) {
    match side {
        0 => (x, y),
        1 => (x, size - y),
        2 => (y, x),
        _ => (y, size - x),
    }
}

impl Way {
    /// Its middle, at the edge of the map (as an old road's gate).
    fn at(&self, size: f32) -> (f32, f32) {
        match self.side {
            0 => (self.along, 6.0),
            1 => (self.along, size - 6.0),
            2 => (6.0, self.along),
            _ => (size - 6.0, self.along),
        }
    }

    /// How far a point is from its mouth: the stretch of the map's edge it opens.
    fn away(&self, x: f32, y: f32, size: f32) -> f32 {
        let (a, d) = from_side(self.side, x, y, size);
        ((a - self.along).abs() - self.half).max(0.0).hypot(d)
    }
}

/// A valley's side gorge (`valley_gorges`): its line, from its opening on the
/// map's edge to where it comes down into the floor, and how far it is open
/// either way of it.
pub struct Gorge {
    pub half: f32,
    pub points: Vec<(f32, f32)>,
}

impl Gorge {
    /// How far a point is from its line.
    fn off(&self, x: f32, y: f32) -> f32 {
        self.points.windows(2).map(|p| {
            let ((ax, ay), (bx, by)) = (p[0], p[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
            (x - ax - dx * t).hypot(y - ay - dy * t)
        }).fold(f32::MAX, f32::min)
    }

    /// Its opening on the map's edge (as a way in's middle, `Way::at`).
    pub fn at(&self, size: f32) -> (f32, f32) {
        let (x, y) = self.points[0];
        (x.clamp(6.0, size - 6.0), y.clamp(6.0, size - 6.0))
    }
}

/// A valley's side gorges (GORGE_HALF and on; dokumentation/valley-ways-plan.md):
/// one or two by the seed, north or south of the mouth, each where there is
/// room. The opening lies GORGE_SPUR of rock beyond the mouth's own edge as
/// the range stands; the line runs straight in through the east range, then
/// west through the middle of the rock between the map's edge and the
/// floor, and down into the floor GORGE_EXIT east of the start. Last, the one
/// through the north or the south edge (GORGE_FAR).
fn valley_gorges(size: usize, s: u32, start: (f32, f32), ways: &[Way]) -> Vec<Gorge> {
    let n = size as f32;
    let Some(mouth) = ways.iter().find(|w| w.raid) else { return Vec::new() };
    let lift = |x: f32, y: f32| wall_lift(x, y, n, start, s, Layout::Valley, ways, &[]);
    let rock = |x: f32, y: f32| lift(x, y) >= 0.5;
    let half = (n * GORGE_HALF).max(GORGE_HALF_LEAST);
    let (spur, keep) = (n * GORGE_SPUR, half + n * GORGE_EDGE);
    // The mouth's opening, 40 px in from the edge.
    let ex = n - 40.0;
    let edge_of = |dir: f32| {
        let mut y = mouth.along;
        // (Where the range stands full: its foot is still walked on.)
        while y > 0.0 && y < n && lift(ex, y) < 0.98 {
            y += 8.0 * dir;
        }
        y
    };
    let along = |side: u32| ways.iter().find(|w| w.side == side).map_or(n / 2.0, |w| w.along);
    let mid = |x: f32| valley_floor(x, n, s, start, along(2), along(3)).0;
    // The floor's edge in a column toward the north (dir -1) or the south (+1).
    let floor_edge = |x: f32, dir: f32| {
        let mut y = mid(x);
        while y > 0.0 && y < n && !rock(x, y) {
            y += 16.0 * dir;
        }
        y
    };
    let two = hash01(s, 67, 0xA1) < 0.5;
    let north_first = hash01(s, 68, 0xA1) < 0.5;
    let mut gorges = Vec::new();
    for (k, dir) in (if north_first { [-1.0f32, 1.0] } else { [1.0, -1.0] }).into_iter().enumerate() {
        if gorges.len() == 1 + two as usize {
            break;
        }
        let y0 = edge_of(dir) + dir * (spur + half);
        if y0 < keep || y0 > n - keep {
            continue;
        }
        let exit = start.0 + n * (GORGE_EXIT.0 + (GORGE_EXIT.1 - GORGE_EXIT.0) * hash01(s, 69 + k as u32, 0xA1));
        let through = n * (1.0 - WALL_DEEP.1 - WALL_RAGGED);
        let end = (exit, floor_edge(exit, dir) - dir * n * 0.03);
        // (The straight way from the east range to the floor, kept in the
        // rock: never nearer the floor than a spur and its own breadth, nor
        // the map's edge than GORGE_EDGE; wandering a little either way.)
        let at = |x: f32| {
            let t = ((through - x) / (through - exit).max(1.0)).clamp(0.0, 1.0);
            let line = y0 + (end.1 - y0) * t + (fbm(x / (n * 0.15), 17.0 + k as f32, 2, s ^ 0xE8) - 0.5) * n * 0.08;
            let fe = floor_edge(x, dir);
            let clear = if dir < 0.0 { line.min(fe - spur - half) } else { line.max(fe + spur + half) };
            clear.clamp(keep, n - keep)
        };
        let mut points = vec![(n + 40.0, y0), (through, y0)];
        let step = n * 0.03;
        let mut x = through - step;
        while x > exit + 2.0 * step {
            points.push((x, at(x)));
            x -= step;
        }
        points.push(end);
        gorges.push(Gorge { half, points });
    }
    // (Down to the floor, or into the side gorge it meets on the way.)
    let (dir, mut y) = if hash01(s, 71, 0xA1) < 0.5 { (-1.0, -40.0) } else { (1.0, n + 40.0) };
    let far = n * (GORGE_FAR.0 + (GORGE_FAR.1 - GORGE_FAR.0) * hash01(s, 72, 0xA1));
    let mut points = Vec::new();
    loop {
        let x = far + (fbm(y / (n * 0.12), 23.0, 2, s ^ 0xE9) - 0.5) * n * GORGE_WIND;
        points.push((x, y));
        if (floor_edge(x, dir) - y) * dir > n * 0.03 || gorges.iter().any(|g| g.off(x, y) < g.half) {
            break;
        }
        y -= dir * n * 0.03;
    }
    gorges.push(Gorge { half, points });
    gorges
}

/// A valley's floor at `x`: where its middle lies and how far it reaches
/// either way, between the road's gate in the west (`west` along that side),
/// the start, and the gap in the east (`east`).
fn valley_floor(x: f32, size: f32, s: u32, start: (f32, f32), west: f32, east: f32) -> (f32, f32) {
    if x <= start.0 {
        return (west + (start.1 - west) * x / start.0, size * VALLEY_HOME);
    }
    let u = (x - start.0) / (size - start.0);
    // (The wandering settles toward the start and the gap, so the floor meets both.)
    let wander = (fbm(x / (size * 0.22), 71.0, 2, s ^ 0xE4) - 0.5) * 2.0 * VALLEY_WANDER * size * smoothstep(0.0, 0.25, u) * smoothstep(1.0, 0.8, u);
    let mid = (start.1 + (east - start.1) * u + wander).clamp(size * 0.3, size * 0.7);
    let wide = size * (VALLEY_WIDE.0 + (VALLEY_WIDE.1 - VALLEY_WIDE.0) * smoothstep(0.35, 0.65, fbm(x / (size * 0.16), 91.0, 2, s ^ 0xE6)));
    let neck_at = start.0 + (size - start.0) * (0.3 + 0.4 * hash01(s, 66, 0xA1));
    let wide = wide + (size * VALLEY_NECK - wide) * smoothstep(size * 0.10, size * 0.03, (x - neck_at).abs());
    (mid, wide + (size * VALLEY_HOME - wide) * smoothstep(size * 0.18, size * 0.04, x - start.0))
}

/// How far up a walled map's ranges a point stands, 0..1 (to `wall_top`): a range
/// along each walled side, its inner edge ragged, cut where a way in runs
/// through it toward the middle of the map.
fn wall_lift(x: f32, y: f32, size: f32, start: (f32, f32), s: u32, layout: Layout, ways: &[Way], gorges: &[Gorge]) -> f32 {
    let mut lift = 0.0f32;
    if layout == Layout::Valley {
        let along = |side: u32| ways.iter().find(|w| w.side == side).map_or(size / 2.0, |w| w.along);
        let (mid, wide) = valley_floor(x, size, s, start, along(2), along(3));
        let ragged = (fbm(x / (size * VALLEY_BAY), y / (size * VALLEY_BAY), 3, s ^ 0xE5) - 0.5) * 2.0 * VALLEY_RAGGED * size;
        let edge = (wide + ragged).max(size * VALLEY_CORE);
        lift = smoothstep(edge, edge + size * VALLEY_FOOT, (y - mid).abs()).max(smoothstep(size * VALLEY_RIM, size * VALLEY_RIM * 0.6, y.min(size - y)));
    }
    for &side in layout.walled() {
        let (a, d) = from_side(side, x, y, size);
        let swing = smoothstep(0.3, 0.7, fbm(a / (size * 0.2), side as f32 * 37.0, 2, s ^ 0xE1));
        let ragged = (fbm(x / 330.0, y / 330.0, 3, s ^ 0xE2) - 0.5) * 2.0 * WALL_RAGGED;
        let deep = size * (WALL_DEEP.0 + (WALL_DEEP.1 - WALL_DEEP.0) * swing + ragged).max(0.07);
        let mut up = smoothstep(deep, deep * (1.0 - WALL_FOOT), d);
        if up <= 0.0 {
            continue;
        }
        for w in ways.iter().filter(|w| w.side == side) {
            // (Its line runs from its mouth toward the start, as its road does.)
            let (ax, ay) = w.at(size);
            let (dx, dy) = (start.0 - ax, start.1 - ay);
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
            let wander = (fbm(x / 420.0, y / 420.0, 3, s ^ 0xE3) - 0.5) * 2.0 * WAY_RAGGED * size;
            up *= smoothstep(w.half, w.half + size * WAY_FADE, (x - ax - dx * t).hypot(y - ay - dy * t) + wander.min(w.half * 0.5));
        }
        lift = lift.max(up);
    }
    // The side gorges cut through whatever stands there, the rim too.
    for g in gorges {
        if lift <= 0.0 {
            break;
        }
        let wander = (fbm(x / 420.0, y / 420.0, 3, s ^ 0xE7) - 0.5) * 0.6 * g.half;
        lift *= smoothstep(g.half, g.half * 1.5, g.off(x, y) + wander);
    }
    lift
}

/// How high a walled map's range stands at a point, where it stands full:
/// mostly bare rock just over mountain height, rolling a little; peaks only
/// in its massifs, crested.
fn wall_top(x: f32, y: f32, s: u32) -> f32 {
    // (A ridged noise: 1 along its crests, falling away either side.)
    let ridged = |scale: f32, salt: u32| (1.0 - (fbm(x / scale, y / scale, 3, s ^ salt) * 2.0 - 1.0).abs()).powi(3);
    let relief = WALL_RELIEF * (0.7 * ridged(WALL_RIDGE_SCALE, 0xD9) + 0.3 * ridged(WALL_RIDGE_SCALE / 3.0, 0xDA)) - WALL_RELIEF_LOW;
    let roll = (fbm(x / WALL_ROLL_SCALE, y / WALL_ROLL_SCALE, 2, s ^ 0xD8) - 0.5) * 2.0 * WALL_ROLL + relief;
    let massif = smoothstep(WALL_MASSIF.0, WALL_MASSIF.1, fbm(x / WALL_MASSIF_SCALE, y / WALL_MASSIF_SCALE, 3, s ^ 0xD7));
    if massif <= 0.0 {
        return WALL_ROCK + roll;
    }
    let crests = 1.0 - (fbm(x / 300.0, y / 300.0, 4, s ^ 0xD5) * 2.0 - 1.0).abs();
    WALL_ROCK + roll + (WALL_PEAK - WALL_ROCK) * massif * (0.6 + 0.4 * crests)
}

/// A kind of map: the same way of making the land with other knobs set
/// (`MAP_KINDS`). A map's seed picks its kind (`MapKind::of`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapKind {
    /// Its name, and the word `--map` knows it by.
    pub name: &'static str,
    pub key: &'static str,
    /// The sea along the south or west edge with this many fjords (least,
    /// most); none on a map inland.
    pub fjords: Option<(u32, u32)>,
    /// Mountain ranges rise where the uplift noise runs above the first,
    /// standing full from the second (lower: more ranges); their crest band
    /// is this wide; and on a map with a sea, the uplift is this much higher
    /// toward the edge across from it.
    pub uplift: (f32, f32),
    pub crest_band: f32,
    pub far_uplift: f32,
    /// A hollow holds a lake when it is at least this deep and this many
    /// relief squares across.
    pub lake: (f32, usize),
    /// How much the land rises in from the edges and the sea (less: the
    /// water stands in more hollows).
    pub tilt: f32,
    /// A river is wherever this much rain runs; at its widest it is this
    /// half wide; it wanders this far either side.
    pub river_flow: f32,
    pub river_widest: f32,
    pub river_wiggle: f32,
}

/// The kinds of map: a fjord coast with ranges inland; highlands, broken
/// ranges everywhere with many small streams and lakes; lake land, low and
/// wet with many lakes and few mountains; and river plains, broad rivers
/// meandering to a fjord or two, the ranges standing on the far side.
pub const MAP_KINDS: [MapKind; 4] = [
    MapKind { name: "Fjord coast", key: "fjord", fjords: Some((2, 4)), uplift: (0.405, 0.545), crest_band: 0.165, far_uplift: 0.0, lake: (0.008, 40), tilt: 0.12, river_flow: 4000.0, river_widest: 13.0, river_wiggle: 50.0 },
    MapKind { name: "Highlands", key: "highlands", fjords: None, uplift: (0.34, 0.46), crest_band: 0.187, far_uplift: 0.0, lake: (0.008, 24), tilt: 0.12, river_flow: 3000.0, river_widest: 11.0, river_wiggle: 45.0 },
    MapKind { name: "Lake land", key: "lakes", fjords: None, uplift: (0.42, 0.54), crest_band: 0.21, far_uplift: 0.0, lake: (0.003, 12), tilt: 0.03, river_flow: 4000.0, river_widest: 12.0, river_wiggle: 50.0 },
    MapKind { name: "River plains", key: "plains", fjords: Some((1, 2)), uplift: (0.53, 0.65), crest_band: 0.16, far_uplift: 0.16, lake: (0.012, 60), tilt: 0.12, river_flow: 6000.0, river_widest: 20.0, river_wiggle: 90.0 },
];

impl MapKind {
    /// The kind of map a seed makes.
    pub fn of(seed: u64) -> &'static MapKind {
        let s = seed as u32 ^ (seed >> 32) as u32;
        &MAP_KINDS[(hash2(s, 50, 0xAB) % MAP_KINDS.len() as u32) as usize]
    }

    /// The kind `--map` names: fjord, highlands, lakes or plains.
    pub fn named(key: &str) -> Option<&'static MapKind> {
        MAP_KINDS.iter().find(|k| k.key == key)
    }
}

/// The fjord coast: the sea along one edge of the map and the fjords cut
/// in from it. Worked out in the coast's own terms: how far in from the
/// sea's edge of the map (`a`) and how far along it (`b`).
struct Coast {
    /// The sea along the west edge (else the south).
    west: bool,
    size: f32,
    /// How far in from the edge the shore lies, at each pixel along it.
    shore: Vec<f32>,
    /// The fjords' lines, mouth to head: points with the half width there.
    fjords: Vec<Vec<(f32, f32, f32)>>,
    /// At each relief square, how far it lies from a fjord's water (below 0
    /// in it), up to FJORD_FLANK * 3.
    near: Grid,
}

impl Coast {
    fn new(size: usize, s: u32, west: bool, fjords: (u32, u32), roads: &[((f32, f32), (f32, f32))]) -> Coast {
        let shore = (0..size).map(|i| COAST_OUT + (fbm(i as f32 / 1400.0, 0.5, 3, s ^ 0xF0) - 0.5) * 2.0 * COAST_SWING + (fbm(i as f32 / 260.0, 4.5, 2, s ^ 0xF1) - 0.5) * 120.0).collect();
        let cells = size / RELIEF_CELL;
        let mut coast = Coast { west, size: size as f32, shore, fjords: Vec::new(), near: Grid { n: cells, cell: RELIEF_CELL as f32, v: Vec::new() } };
        let count = fjords.0 + hash2(s, 40, 0xF2) % (fjords.1 - fjords.0 + 1);
        for k in 0..count {
            let r = |i: u32| hash01(s, 41 + k * 8 + i, 0xF3);
            // Spread along the coast, each heading in at a slant of its own.
            let b = size as f32 * (k as f32 + 0.2 + 0.6 * r(0)) / count as f32;
            let slant = (r(1) - 0.5) * 0.8;
            let len = FJORD_LEN.0 + (FJORD_LEN.1 - FJORD_LEN.0) * r(2);
            let seed = s ^ (k + 1).wrapping_mul(0x9E37);
            let main = coast.line((1.0, b), unit(1.0, slant), len, FJORD_HALF, roads, seed);
            if main.len() as f32 * FJORD_STEP < FJORD_SHORTEST {
                continue;
            }
            // A long fjord may have an arm, branching off at a slant to one side.
            if main.len() as f32 * FJORD_STEP > 2000.0 {
                let at = (main.len() as f32 * (0.35 + 0.25 * r(3))) as usize;
                let (from, to) = (coast.edge(main[at - 1].0, main[at - 1].1), coast.edge(main[at + 1].0, main[at + 1].1));
                let along = unit(to.0 - from.0, to.1 - from.1);
                let turn = (0.7 + 0.7 * r(4)) * if r(5) < 0.5 { 1.0 } else { -1.0 };
                let arm_len = (main.len() - at) as f32 * FJORD_STEP * (0.3 + 0.2 * r(6));
                let start = coast.edge(main[at].0, main[at].1);
                let arm = coast.line(start, unit(along.0 - along.1 * turn, along.1 + along.0 * turn), arm_len, main[at].2 * 0.8, roads, seed ^ 0x5A);
                if arm.len() as f32 * FJORD_STEP >= FJORD_SHORTEST / 2.0 {
                    coast.fjords.push(arm);
                }
            }
            coast.fjords.push(main);
        }
        // How far each relief square lies from the fjords' water.
        let reach = FJORD_FLANK * 3.0;
        let mut v = vec![reach; cells * cells];
        for &(x, y, hw) in coast.fjords.iter().flatten().step_by(2) {
            let r = ((hw + reach) / RELIEF_CELL as f32).ceil() as i32;
            let (cx, cy) = ((x / RELIEF_CELL as f32) as i32, (y / RELIEF_CELL as f32) as i32);
            for qy in (cy - r).max(0)..(cy + r + 1).min(cells as i32) {
                for qx in (cx - r).max(0)..(cx + r + 1).min(cells as i32) {
                    let (px, py) = ((qx as f32 + 0.5) * RELIEF_CELL as f32, (qy as f32 + 0.5) * RELIEF_CELL as f32);
                    let c = qy as usize * cells + qx as usize;
                    v[c] = v[c].min((px - x).hypot(py - y) - hw);
                }
            }
        }
        coast.near.v = v;
        coast
    }

    /// A point in the coast's terms: in from the sea's edge, and along it.
    fn edge(&self, x: f32, y: f32) -> (f32, f32) {
        if self.west { (x, y) } else { (self.size - y, x) }
    }

    /// The map point for (in from the sea's edge, along it).
    fn world(&self, a: f32, b: f32) -> (f32, f32) {
        if self.west { (a, b) } else { (b, self.size - a) }
    }

    /// A fjord's line from (a, b), heading in along `dir` (in the coast's
    /// terms): points FJORD_STEP apart, wandering from side to side, up to
    /// `len` long - shorter where it would come near the start or an old
    /// road's line, or leave the map. Its half width narrows from about
    /// `wide` at the start to nothing at the end: a point.
    fn line(&self, (a0, b0): (f32, f32), dir: (f32, f32), len: f32, wide: f32, roads: &[((f32, f32), (f32, f32))], seed: u32) -> Vec<(f32, f32, f32)> {
        let half = self.size / 2.0;
        let mut points = Vec::new();
        for i in 0..=(len / FJORD_STEP) as usize {
            let t = i as f32 * FJORD_STEP;
            let side = ((fbm(t / 900.0, 1.7, 2, seed) - 0.5) * 2.0 * FJORD_WANDER + (fbm(t / 220.0, 5.1, 2, seed ^ 0x77) - 0.5) * 120.0) * smoothstep(0.0, 600.0, t);
            let (x, y) = self.world(a0 + dir.0 * t - dir.1 * side, b0 + dir.1 * t + dir.0 * side);
            let off_road = roads.iter().all(|&((ax, ay), (bx, by))| {
                let (dx, dy) = (bx - ax, by - ay);
                let u = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
                (x - ax - dx * u).hypot(y - ay - dy * u) > FJORD_ROAD + wide
            });
            if x < 0.0 || y < 0.0 || x >= self.size || y >= self.size || (x - half).hypot(y - half) < FJORD_CLEAR || !off_road {
                break;
            }
            points.push((x, y, 0.0));
        }
        let last = points.len().saturating_sub(1).max(1) as f32;
        for (i, p) in points.iter_mut().enumerate() {
            let t = i as f32 / last;
            p.2 = wide * (1.0 - t).powf(0.7) * (0.8 + 0.4 * fbm(i as f32 * FJORD_STEP / 500.0, 3.3, 2, seed ^ 0x55));
        }
        points
    }

    /// How far out into the open sea along the coast a point lies (below 0 on land).
    fn strip(&self, x: f32, y: f32) -> f32 {
        let (a, b) = self.edge(x, y);
        self.shore[(b.max(0.0) as usize).min(self.shore.len() - 1)] - a
    }

    /// How far into the sea or a fjord a point lies (below 0 on land), by
    /// the relief grid for the fjords.
    fn depth(&self, x: f32, y: f32) -> f32 {
        self.strip(x, y).max(-self.near.at(x, y))
    }

    /// How far the land rises to mountains along a fjord's side, 0..1:
    /// nothing at the water, most FJORD_FLANK out, gone three times as far.
    fn flank(&self, x: f32, y: f32) -> f32 {
        let d = self.near.at(x, y);
        smoothstep(0.0, FJORD_FLANK, d) * smoothstep(FJORD_FLANK * 3.0, FJORD_FLANK, d)
    }

    /// Lays the fjords' water: deep sea down the middle, a shallow band at
    /// the edges, ragged; the narrowest last stretch shallow all across.
    fn lay(&self, w: &mut World, s: u32) {
        for line in &self.fjords {
            for pair in line.windows(2) {
                let ((ax, ay, aw), (bx, by, bw)) = (pair[0], pair[1]);
                let steps = (FJORD_STEP / (aw.min(bw) / 3.0).max(1.0)).ceil() as usize;
                for k in 0..steps {
                    let t = k as f32 / steps as f32;
                    let (cx, cy, hw) = (ax + (bx - ax) * t, ay + (by - ay) * t, aw + (bw - aw) * t);
                    let r = (hw * 1.15).ceil() as i32;
                    for oy in -r..=r {
                        for ox in -r..=r {
                            let (x, y) = (cx as i32 + ox, cy as i32 + oy);
                            if !w.inside(x, y) {
                                continue;
                            }
                            let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                            let i = w.idx(x as usize, y as usize);
                            // (The ragged edge's noise only where the edge can be.)
                            if d < hw * 0.85 - 10.0 {
                                w.ground[i] = G_SEA;
                                continue;
                            } else if d >= hw * 1.15 {
                                continue;
                            }
                            let edge = hw * (0.85 + 0.3 * fbm(x as f32 / 40.0, y as f32 / 40.0, 2, s ^ 0xF6));
                            if d < edge - 10.0 {
                                w.ground[i] = G_SEA;
                            } else if d < edge && w.ground[i] != G_SEA {
                                w.ground[i] = G_WATER;
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A unit vector along (x, y).
fn unit(x: f32, y: f32) -> (f32, f32) {
    let l = x.hypot(y).max(1e-6);
    (x / l, y / l)
}

/// The old roads' gates on a map with the sea along one edge: one on each
/// of the other three edges, kept away from the sea's side of the map.
fn land_gates(size: usize, s: u32, west: bool) -> Vec<(f32, f32)> {
    let size = size as f32;
    // (north, south, west, east), as World::gate numbers them.
    (0..4u32)
        .filter(|&e| e != if west { 2 } else { 1 })
        .map(|e| {
            let (lo, hi) = match (west, e) {
                (true, 0 | 1) => (0.3, 0.85),
                (false, 2 | 3) => (0.15, 0.7),
                _ => (0.15, 0.85),
            };
            let along = size * (lo + (hi - lo) * hash01(s, e, 0x31));
            match e {
                0 => (along, 6.0),
                1 => (along, size - 6.0),
                2 => (6.0, along),
                _ => (size - 6.0, along),
            }
        })
        .collect()
}

/// Edge of the squares the land's height is kept for.
pub const RELIEF_CELL: usize = 16;

/// How readily trees grow on each ground type.
const TREE_FACTOR: [f32; GROUND_KINDS] = [1.0, 1.0, 1.0, 0.3, 0.3, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

#[inline]
pub fn is_water(g: u8) -> bool {
    g == G_WATER || g == G_DEEP || g == G_SEA
}

#[inline]
pub fn is_arable(g: u8) -> bool {
    fertility(g) > 0
}

/// Grass a horse can graze: unworn ground that grows something, with
/// nothing on it but stubble grown over.
pub fn is_grass(w: &World, x: i32, y: i32) -> bool {
    w.inside(x, y) && {
        let i = w.idx(x as usize, y as usize);
        is_arable(w.ground[i]) && matches!(w.cover[i], C_NONE | C_STUBBLE) && w.canopy[i] == 0 && w.wear[i] < WEAR_DIRT
    }
}

impl World {
    /// A flat grass world, for tests.
    /// The four pixel layers, in the order a save keeps them.
    pub fn layers(&self) -> [&Vec<u8>; 4] {
        [&self.ground, &self.cover, &self.wear, &self.canopy]
    }

    /// A hash of each CHUNK x CHUNK block's pixels in each of the four pixel
    /// layers, row by row of blocks. Words are mixed in one at a time, each
    /// step a one-to-one map, so a block changed in one word hashes anew.
    pub fn chunk_hashes(&self) -> Vec<[u64; 4]> {
        let n = self.size / CHUNK;
        (0..n * n)
            .into_par_iter()
            .map(|c| {
                let (x0, y0) = (c % n * CHUNK, c / n * CHUNK);
                self.layers().map(|layer| {
                    let mut h = 0xcbf2_9ce4_8422_2325u64;
                    for y in y0..y0 + CHUNK {
                        for w in layer[y * self.size + x0..][..CHUNK].chunks_exact(8) {
                            h = (h ^ u64::from_le_bytes(w.try_into().unwrap())).wrapping_mul(0x0100_0000_01b3);
                        }
                    }
                    h
                })
            })
            .collect()
    }

    /// Chunk `c`'s pixels in one of the four pixel layers, row by row.
    pub fn chunk_bytes(&self, c: usize, layer: usize) -> Vec<u8> {
        let n = self.size / CHUNK;
        let (x0, y0) = (c % n * CHUNK, c / n * CHUNK);
        let from = self.layers()[layer];
        let mut bytes = Vec::with_capacity(CHUNK * CHUNK);
        for y in y0..y0 + CHUNK {
            bytes.extend_from_slice(&from[y * self.size + x0..][..CHUNK]);
        }
        bytes
    }

    /// Lays `chunk_bytes` back on chunk `c` of a layer.
    pub fn put_chunk_bytes(&mut self, c: usize, layer: usize, bytes: &[u8]) {
        let n = self.size / CHUNK;
        let (x0, y0, size) = (c % n * CHUNK, c / n * CHUNK, self.size);
        let layer = match layer {
            0 => &mut self.ground,
            1 => &mut self.cover,
            2 => &mut self.wear,
            _ => &mut self.canopy,
        };
        for (y, row) in (y0..y0 + CHUNK).zip(bytes.chunks_exact(CHUNK)) {
            layer[y * size + x0..][..CHUNK].copy_from_slice(row);
        }
    }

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
            stones: vec![0; size.div_ceil(STONE_STEP).pow(2)],
            stone_count: vec![0; chunks],
            trees: vec![0; size.div_ceil(TREE_CELL).pow(2)],
            tree_edits: std::collections::BTreeMap::new(),
            tree_record: false,
            trunks: Vec::new(),
            relief: vec![0; (size / RELIEF_CELL) * (size / RELIEF_CELL)],
            peaks: Default::default(),
            seed: 0,
            natural_forest: false,
            nodes: Vec::new(),
            home: Vec::new(),
            gates: Vec::new(),
            fjord_heads: Vec::new(),
            layout: Layout::Open,
            raid_ways: Vec::new(),
            raid_gorge: Vec::new(),
            raid_sizes: Vec::new(),
            kind: "",
            map_seed: 0,
            made: Vec::new(),
        }
    }

    /// Forest is the default state of the land: dense, closed forest over more
    /// than half the map, right up to the small glade in the middle where the
    /// game starts. In it lie lakes, rocky highlands, and
    /// glades of lush or dry grass, and through it winds a river that can only
    /// be crossed by bridge. Mountain ranges rise where the land lifts them,
    /// anywhere but near the start and on the old roads' lines.
    pub fn generate(size: usize, seed: u64) -> World {
        World::generate_as(size, seed, MapKind::of(seed))
    }

    /// A map of the given kind, whatever kind its seed would pick: open land.
    pub fn generate_as(size: usize, seed: u64, kind: &MapKind) -> World {
        World::generate_laid(size, seed, kind, Layout::Open)
    }

    /// A map of the given kind with its mountains laid out as `layout` says:
    /// on a walled map no sea, an old road by each way in that has one
    /// (`gates`), and the dead by theirs (`raid_ways`).
    pub fn generate_laid(size: usize, seed: u64, kind: &MapKind, layout: Layout) -> World {
        let mut w = World::blank(size);
        w.kind = kind.name;
        w.layout = layout;
        w.map_seed = seed;
        let s = seed as u32 ^ (seed >> 32) as u32;
        let half = size as f32 / 2.0;
        let start = layout.start(size);
        w.seed = s;
        w.natural_forest = true;
        // On a map large enough the sea lies along the south or the west edge,
        // and the old roads come in from the other three.
        let west = hash01(s, 20, 0xF0) < 0.5;
        let sea = (layout == Layout::Open && half >= COAST_MIN && kind.fjords.is_some()).then_some(west);
        if let Some(west) = sea {
            w.gates = land_gates(size, s, west);
        }
        let ways = layout.ways(size, s);
        if !ways.is_empty() {
            w.gates = ways.iter().filter(|w| w.road).map(|w| w.at(size as f32)).collect();
            w.raid_ways = ways.iter().filter(|w| w.raid).map(|w| w.at(size as f32)).collect();
            w.raid_sizes = ways.iter().filter(|w| w.raid).map(|w| 2.0 * w.half).collect();
        }
        // A valley's side gorges: ways for the dead after the mouth.
        let gorges = if layout == Layout::Valley { valley_gorges(size, s, start, &ways) } else { Vec::new() };
        w.raid_gorge = vec![false; w.raid_ways.len()];
        for g in &gorges {
            w.raid_ways.push(g.at(size as f32));
            w.raid_sizes.push(2.0 * g.half);
            w.raid_gorge.push(true);
        }
        // The old roads' lines, from their gates to the start: the mountains
        // leave passes along them, and no lake or fjord lies on them - on a
        // walled map, the line of every way in.
        let mut roads: Vec<((f32, f32), (f32, f32))> = if ways.is_empty() { (0..w.roads()).map(|r| (w.gate(r), start)).collect() } else { ways.iter().map(|w| (w.at(size as f32), start)).collect() };
        // (A valley's floor winds: the line east is the floor's middle, piece by piece.)
        if layout == Layout::Valley {
            let (n, along) = (size as f32, |side: u32| ways.iter().find(|w| w.side == side).map_or(half, |w| w.along));
            let at = |k: usize| {
                let x = start.0 + (n - start.0) * k as f32 / 24.0;
                (x, valley_floor(x, n, s, start, along(2), along(3)).0)
            };
            roads = (0..24).map(|k| (at(k), at(k + 1))).chain(ways.iter().filter(|w| w.side == 2).map(|w| (w.at(n), start))).collect();
            // (No lake in a gorge, no mountain across it.)
            roads.extend(gorges.iter().flat_map(|g| g.points.windows(2).map(|p| (p[0], p[1]))));
        }
        let coast = sea.map(|west| Coast::new(size, s, west, kind.fjords.unwrap_or((0, 0)), &roads));
        // Each stage's share of the bar is its share of the time on a 16384 px map.
        progress(0.0, "LAYING OUT THE LAND");
        // The lie of the land, first, on a coarse grid: how hilly, and how high.
        let cells = size / RELIEF_CELL;
        let hills = Grid::build(cells, RELIEF_CELL, |x, y| hilliness(x, y, s));
        let height = Grid::build(cells, RELIEF_CELL, |x, y| land_height(x, y, half, start, s, hills.at(x, y), &roads, coast.as_ref(), kind, layout, &ways, &gorges));
        progress(0.01, "WEARING THE HILLS");
        // Worn by the weather into gullies and spurs.
        let height = erode(&height, s ^ 0xE0, EROSION_WAVE, EROSION_DEPTH, 3, (0.15, 0.45), EROSION_STEEP);
        progress(0.015, "RUNNING THE RIVERS");
        // Where the rain runs: down to the sea or off the map, pooling in
        // hollows on the way. Water runs round the start (it stands as if on
        // a rise), and no stream rises there; more rain falls on the heights.
        let centre = |c: usize| (((c % cells) as f32 + 0.5) * RELIEF_CELL as f32, ((c / cells) as f32 + 0.5) * RELIEF_CELL as f32);
        let from_start = |c: usize| {
            let (x, y) = centre(c);
            (x - start.0).hypot(y - start.1)
        };
        // (Small unevenness turns the water this way and that, as it does.)
        let lie: Vec<f32> = (0..cells * cells)
            .map(|c| {
                let (x, y) = centre(c);
                height.v[c] + 0.3 * smoothstep(START_DRY, START_DRY * 0.4, from_start(c)) + (fbm(x / 90.0, y / 90.0, 2, s ^ 0xC3) - 0.5) * 0.012
            })
            .collect();
        let rain: Vec<f32> = (0..cells * cells).map(|c| if height.v[c] <= 0.0 || from_start(c) < START_DRY { 0.0 } else { 1.0 + 2.0 * smoothstep(0.3, 0.7, height.v[c]) }).collect();
        let drainage = drain(&lie, cells, &rain, |c| height.v[c] <= 0.0);
        let lakes = lake_grid(&lie, &drainage, cells, start, &roads, kind);
        let courses = river_courses(&drainage, cells, s, kind);
        // How far each square lies from a river's bank: the ground is moister there.
        let mut banks = Grid { n: cells, cell: RELIEF_CELL as f32, v: vec![1e6; cells * cells] };
        let reach = ((kind.river_widest + BANK_REACH) / RELIEF_CELL as f32).ceil() as i32 + 1;
        for &(x, y, hw) in courses.iter().flatten().filter(|p| p.2 >= RIVER_HW_LEAST) {
            let (cx, cy) = ((x / RELIEF_CELL as f32) as i32, (y / RELIEF_CELL as f32) as i32);
            for qy in (cy - reach).max(0)..(cy + reach + 1).min(cells as i32) {
                for qx in (cx - reach).max(0)..(cx + reach + 1).min(cells as i32) {
                    let c = qy as usize * cells + qx as usize;
                    let (px, py) = centre(c);
                    banks.v[c] = banks.v[c].min(((px - x).hypot(py - y) - hw).max(0.0));
                }
            }
        }
        progress(0.025, "SHAPING THE GROUND");
        // How steep the land is, in height per pixel.
        let steep = Grid::build(cells, RELIEF_CELL, |x, y| {
            let e = RELIEF_CELL as f32;
            (height.at(x + e, y) - height.at(x - e, y)).hypot(height.at(x, y + e) - height.at(x, y - e)) / (2.0 * e)
        });
        // Most of the making is here: the loading screen's bar moves with the rows.
        let rows_done = std::sync::atomic::AtomicUsize::new(0);
        w.ground.par_chunks_mut(size).enumerate().for_each(|(y, row)| {
            let n = rows_done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n % 256 == 0 {
                progress(0.025 + 0.695 * n as f32 / size as f32, "SHAPING THE GROUND");
            }
            for (x, g) in row.iter_mut().enumerate() {
                let (fx, fy) = (x as f32, y as f32);
                // 1 at the start, 0 from 700 px out: the start is kept dry and gentle.
                let from_start = (fx - start.0).hypot(fy - start.1);
                let home = (1.0 - from_start / 700.0).max(0.0);
                // Per-pixel jitter turns hard borders into dithered ones.
                let j = (hash01(x as u32, y as u32, s ^ 0xCC) - 0.5) * 0.045;
                let h = height.at(fx, fy);
                // How far up a mountainside: 0 below it, 1 where mountain begins.
                let high = smoothstep(MOUNT_T - 0.25, MOUNT_T, h);
                // The open sea along the coast, a beach before it.
                if let Some(c) = &coast {
                    let sea = c.strip(fx, fy) + j * 200.0;
                    if sea > 0.0 {
                        *g = if sea > 40.0 { G_SEA } else { G_WATER };
                        continue;
                    } else if sea > -COAST_BEACH {
                        *g = G_SAND;
                        continue;
                    }
                }
                // The mountains' peaks and spurs, ragged at the foot.
                if h > MOUNT_T - 0.04 && h + (fbm(fx / 40.0, fy / 40.0, 2, s ^ 0xA6) - 0.5) * 0.12 > MOUNT_T {
                    *g = G_MOUNTAIN;
                    continue;
                }
                // A lake fills a hollow to its brim, with a sandy shore; its
                // edge is ragged.
                let mut lake = lakes.at(fx, fy);
                if lake > -kind.lake.0 * 0.999 {
                    lake += (fbm(fx / 30.0, fy / 30.0, 2, s ^ 0x11) - 0.5) * LAKE_RAGGED + j * 0.02;
                }
                let bank = banks.at(fx, fy);
                *g = if lake > LAKE_DEEP {
                    G_DEEP
                } else if lake > 0.0 {
                    G_WATER
                } else if lake > -LAKE_SHORE {
                    G_SAND
                } else {
                    let hill = hills.at(fx, fy) + j * 0.6 - home * 0.2;
                    let stone = fbm(fx / 150.0, fy / 150.0, 4, s ^ 0x23) + j;
                    // Wetter near water and in the low ground, drier up on the
                    // heights; large dry regions elsewhere.
                    let moist = fbm(fx / 640.0, fy / 640.0, 3, s ^ 0x33) + j + (1.0 - bank / 400.0).max(0.0) * 0.15 + home * 0.15 + (0.2 - h) * 0.5;
                    let patch = fbm(fx / 60.0, fy / 60.0, 3, s ^ 0x34) + j;
                    // Bare rock where the land is steep.
                    let cliff = steep.at(fx, fy) / ROCK_STEEP;
                    if (hill > 0.665 && stone + j * 0.8 > 0.50) || stone > 0.725 || high + (stone - 0.5) * 0.8 + j > 0.5 || cliff + (stone - 0.5) + j > 1.0 {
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
        progress(0.72, "FILLING THE FJORDS AND RIVERS");
        // The fjords' water, cut in sharp to their heads.
        if let Some(c) = &coast {
            c.lay(&mut w, s);
            w.fjord_heads = c.fjords.iter().filter_map(|l| l.last().map(|&(x, y, _)| (x, y))).collect();
        }
        // The rivers, down their courses. No fords: crossed by bridge or not at all.
        for course in &courses {
            w.lay_river(course);
        }
        w.drop_small_lakes();

        // The renderer shades the slopes and lays the snow by the same height.
        w.relief = height.v.iter().map(|&h| (h.clamp(0.0, 1.0) * 255.0) as u8).collect();
        progress(0.79, "LAYING THE OLD ROADS");
        w.lay_old_roads();
        // Whatever the noise gave, one of each ore near the start (two
        // outcrops of coal and iron a short walk out till 2026-12-02, too
        // small to make a node on most maps).
        w.home_hills();

        progress(0.8, "GROWING THE FORESTS");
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
        // (The forest as grown is the map's own: only later changes are saved.)
        w.tree_record = true;
        // How the mountains look (never how they are: `peaks.rs`).
        w.peaks = crate::peaks::build(&w);
        w
    }

    /// No pond smaller than a house: a patch of water under SMALL_LAKE pixels
    /// is grass instead, and so is the sand shore round it once it borders
    /// no water.
    fn drop_small_lakes(&mut self) {
        let n = self.size;
        let mut seen = vec![0u64; (n * n).div_ceil(64)];
        let mut mark = |i: usize| {
            let fresh = seen[i / 64] & (1 << (i % 64)) == 0;
            seen[i / 64] |= 1 << (i % 64);
            fresh
        };
        let around = |i: usize| {
            let (x, y) = (i % n, i / n);
            [(x > 0).then(|| i - 1), (x + 1 < n).then(|| i + 1), (y > 0).then(|| i - n), (y + 1 < n).then(|| i + n)].into_iter().flatten()
        };
        let (mut stack, mut patch, mut shore) = (Vec::new(), Vec::new(), Vec::new());
        for start in 0..n * n {
            if !is_water(self.ground[start]) || !mark(start) {
                continue;
            }
            stack.push(start);
            patch.clear();
            let mut count = 0;
            while let Some(i) = stack.pop() {
                count += 1;
                if count < SMALL_LAKE {
                    patch.push(i);
                }
                for j in around(i) {
                    if is_water(self.ground[j]) && mark(j) {
                        stack.push(j);
                    }
                }
            }
            if count < SMALL_LAKE {
                for &i in &patch {
                    self.ground[i] = G_GRASS;
                    shore.extend(around(i).filter(|&j| self.ground[j] == G_SAND));
                }
            }
        }
        // The shore left behind: each stretch of sand that borders no water now.
        let mut sand = Vec::new();
        for start in shore {
            if self.ground[start] != G_SAND {
                continue;
            }
            sand.clear();
            sand.push(start);
            self.ground[start] = G_GRASS;
            let (mut k, mut wet) = (0, false);
            while k < sand.len() && sand.len() < SMALL_LAKE * 4 {
                let i = sand[k];
                k += 1;
                for j in around(i) {
                    if self.ground[j] == G_SAND {
                        self.ground[j] = G_GRASS;
                        sand.push(j);
                    } else if is_water(self.ground[j]) {
                        wet = true;
                    }
                }
            }
            // A beach that runs on to open water, or a long one, stays sand.
            if wet || k < sand.len() {
                for &i in &sand {
                    self.ground[i] = G_SAND;
                }
            }
        }
    }

    /// Loose stones in the open, in fields (since 2026-11-20, the owner's,
    /// as Banished has them; scattered pixels before): where a slow noise
    /// rises, stones of 3 to 9 pixels across lie a few to a field - most on
    /// rock and gravel, fewer on poor ground, rarely on lush grass - and a
    /// third as many under the trees (since 2026-11-26, the owner: hidden by
    /// the crowns till they are felled). Each goes into the stone map.
    fn scatter_stones(&mut self, s: u32) {
        let size = self.size;
        for gy in 1..size / STONE_STEP - 1 {
            for gx in 1..size / STONE_STEP - 1 {
                let (ux, uy) = (gx as u32, gy as u32);
                let (x, y) = (gx * STONE_STEP + (hash2(ux, uy, s ^ 0x88) % STONE_STEP as u32) as usize, gy * STONE_STEP + (hash2(ux, uy, s ^ 0x99) % STONE_STEP as u32) as usize);
                let i = self.idx(x, y);
                let ground = match self.ground[i] {
                    G_ROCK | G_GRAVEL => 1.0,
                    G_GRASS_DRY | G_DIRT | G_SAND => 0.45,
                    G_GRASS => 0.12,
                    _ => 0.0,
                };
                // The field: where the slow noise is high enough.
                let field = fbm(x as f32 / 220.0, y as f32 / 220.0, 2, s ^ 0x5A);
                let shade = if self.canopy[i] != 0 { STONES_UNDER_TREES } else { 1.0 };
                let chance = ground * smoothstep(0.58, 0.72, field) * 0.7 * shade;
                if hash01(ux, uy, s ^ 0xAA) >= chance {
                    continue;
                }
                let size = 1 + (hash01(ux, uy, s ^ 0xBB) * STONE_MOST as f32).min(STONE_MOST as f32 - 1.0) as u8;
                self.lay_stone(x as f32, y as f32, size);
            }
        }
    }

    /// Lays a loose stone of `size` (1 to STONE_MOST: the stone it gives)
    /// with its middle at a point, into its STONE_STEP square of the stone
    /// map, its pixels on whatever open ground there is under it (under the
    /// trees too). False if none of it could lie there.
    pub fn lay_stone(&mut self, x: f32, y: f32, size: u8) -> bool {
        if !self.inside(x as i32, y as i32) {
            return false;
        }
        let (gx, gy) = (x as usize / STONE_STEP, y as usize / STONE_STEP);
        let stone = Stone { x: x as u16, y: y as u16, size: size.clamp(1, STONE_MOST) };
        let cell = gy * self.size.div_ceil(STONE_STEP) + gx;
        // (A stone already in the square goes first.)
        self.forget_stone(cell);
        let mut laid = false;
        for (px, py) in stone.pixels(self.seed) {
            if self.inside(px, py) {
                let i = self.idx(px as usize, py as usize);
                if self.cover[i] == C_NONE && can_build(self.ground[i]) {
                    self.cover[i] = C_STONES;
                    laid = true;
                }
            }
        }
        if laid {
            self.stones[cell] = stone.pack();
            let c = self.chunk_of(x as usize, y as usize);
            self.stone_count[c] += 1;
        }
        laid
    }

    /// The chunk a pixel is in.
    fn chunk_of(&self, x: usize, y: usize) -> usize {
        (y / CHUNK) * (self.size / CHUNK) + x / CHUNK
    }

    /// The stone of a square of the stone map, if one lies there still -
    /// by the map, which a stone built over is in till it is looked at
    /// (`stone_lies`).
    pub fn stone(&self, cell: usize) -> Option<Stone> {
        Stone::unpack(self.stones.get(cell).copied().unwrap_or(0), cell, self.size)
    }

    /// Does the stone of a square lie there still: in the map, and some of
    /// its pixels still loose stones? One built over, or under a road, is
    /// taken off the map when it is found out.
    pub fn stone_lies(&mut self, cell: usize) -> bool {
        let Some(stone) = self.stone(cell) else { return false };
        let seed = self.seed;
        if stone.pixels(seed).any(|(x, y)| self.inside(x, y) && self.cover[self.idx(x as usize, y as usize)] == C_STONES) {
            return true;
        }
        self.forget_stone(cell);
        false
    }

    /// Takes a stone off the stone map (its pixels as they are).
    fn forget_stone(&mut self, cell: usize) {
        if let Some(stone) = self.stone(cell) {
            self.stones[cell] = 0;
            let c = self.chunk_of(stone.x as usize, stone.y as usize);
            self.stone_count[c] = self.stone_count[c].saturating_sub(1);
        }
    }

    /// Mines a stone whole: its pixels cleared, and the stone it gives.
    pub fn mine_stone(&mut self, cell: usize) -> u8 {
        let Some(stone) = self.stone(cell) else { return 0 };
        for (x, y) in stone.pixels(self.seed) {
            if self.inside(x, y) {
                let i = self.idx(x as usize, y as usize);
                if self.cover[i] == C_STONES {
                    self.cover[i] = C_NONE;
                    self.touch(x as usize, y as usize);
                }
            }
        }
        self.forget_stone(cell);
        stone.size
    }

    /// The square of the stone map whose stone lies on a pixel, if any.
    pub fn stone_at(&self, x: i32, y: i32) -> Option<usize> {
        let cols = self.size.div_ceil(STONE_STEP) as i32;
        let (gx, gy) = (x.div_euclid(STONE_STEP as i32), y.div_euclid(STONE_STEP as i32));
        (gy - 1..=gy + 1)
            .filter(|&cy| cy >= 0 && cy < cols)
            .flat_map(|cy| (gx - 1..=gx + 1).filter(|&cx| cx >= 0 && cx < cols).map(move |cx| (cy * cols + cx) as usize))
            .find(|&c| self.stone(c).is_some_and(|s| s.holds(self.seed, x, y)))
    }

    /// The squares of the stone map whose stones' middles lie in a chunk.
    pub fn stones_in_chunk(&self, chunk: usize) -> impl Iterator<Item = (usize, Stone)> + '_ {
        let per_row = self.size / CHUNK;
        let (x0, y0) = ((chunk % per_row) * CHUNK, (chunk / per_row) * CHUNK);
        let cols = self.size.div_ceil(STONE_STEP);
        (y0 / STONE_STEP..((y0 + CHUNK).div_ceil(STONE_STEP)).min(cols))
            .flat_map(move |gy| (x0 / STONE_STEP..((x0 + CHUNK).div_ceil(STONE_STEP)).min(cols)).map(move |gx| gy * cols + gx))
            .filter_map(move |c| self.stone(c).map(|s| (c, s)))
            .filter(move |(_, s)| (x0..x0 + CHUNK).contains(&(s.x as usize)) && (y0..y0 + CHUNK).contains(&(s.y as usize)))
    }

    /// The stone map set by the cover as it lies (a save laid back on the
    /// map made anew): a stone with none of its pixels still loose stones
    /// was mined or built over; and each chunk's count again.
    pub fn recount_stones(&mut self) {
        for cell in 0..self.stones.len() {
            self.stone_lies(cell);
        }
        self.stone_count = vec![0; self.stone_count.len()];
        for cell in 0..self.stones.len() {
            if let Some(s) = self.stone(cell) {
                let c = self.chunk_of(s.x as usize, s.y as usize);
                self.stone_count[c] += 1;
            }
        }
    }

    /// Where an old road reaches the edge of the map. The roads run in from
    /// all four sides; where along each side depends on the map.
    /// How many old roads there are.
    pub fn roads(&self) -> u32 {
        if self.gates.is_empty() { OLD_ROADS } else { self.gates.len() as u32 }
    }

    /// Where the game starts (`Layout::start`).
    pub fn start(&self) -> (f32, f32) {
        self.layout.start(self.size)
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

    /// Lays the old roads: from each gate, winding gently, in to the middle of
    /// the map, where they all cross, through the passes the mountains leave
    /// them. They are worn paths like any other (`lay_road`): built over,
    /// walked on, and grown over where nobody walks them. Where a
    /// road meets water an old wooden bridge carries it across; everywhere else
    /// the water is for the villagers to bridge.
    fn lay_old_roads(&mut self) {
        let mut routes: Vec<Vec<(f32, f32)>> = (0..self.roads()).map(|road| vec![self.gate(road), self.start()]).collect();
        // In a valley the road runs on east down the middle of the floor to
        // the gap, its bridges standing: nobody comes by it but the dead,
        // and no river cuts the valley in two.
        if let (Layout::Valley, Some(&(ex, ey)), Some(&(_, wy))) = (self.layout, self.raid_ways.first(), self.gates.first()) {
            let (n, start) = (self.size as f32, self.start());
            let floor = (1..24).map(|k| {
                let x = ex + (start.0 - ex) * k as f32 / 24.0;
                (x, valley_floor(x, n, self.seed, start, wy, ey).0)
            });
            routes.push(std::iter::once((ex, ey)).chain(floor).chain([start]).collect());
        }
        for (road, legs) in routes.iter().enumerate() {
            // The road's course, point by point, for one way of winding: leg
            // by leg, the last running on to the middle, where the roads cross.
            let course = |way: u32| -> Vec<(f32, f32)> {
                let mut out = Vec::new();
                for (k, pair) in legs.windows(2).enumerate() {
                    let (from, to) = (pair[0], pair[1]);
                    let length = (to.0 - from.0).hypot(to.1 - from.1);
                    let (ux, uy) = ((to.0 - from.0) / length, (to.1 - from.1) / length);
                    let winds = legs.len() == 2 || k != 1;
                    let steps = (length / 1.5) as usize;
                    out.extend((0..=steps).map(|s| {
                        let along = s as f32 / steps as f32 * length;
                        // Wide sweeps, with tighter bends on top. The sweeps settle
                        // over the first and last stretch so the road meets its gate,
                        // its pass and the middle; the bends go on winding almost to the end.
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
            // A mountain is never crossed: a way over one counts as far worse than any water.
            let crossing = |c: &[(f32, f32)]| {
                let span = |run: usize| if run == 0 { 0 } else { OLD_BRIDGE_COST + run + run * run / OLD_BRIDGE_SPAN };
                let (mut cost, mut run) = (0, 0);
                for &p in c {
                    if self.ground[self.idx((p.0 as usize).min(self.size - 1), (p.1 as usize).min(self.size - 1))] == G_MOUNTAIN {
                        cost += 100_000;
                    }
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

    /// A stream down its course, source to mouth: water as wide as it runs
    /// there, deep in the middle of the larger rivers. It does not run into
    /// the sea's own water, and not over a mountain - but for a trickle's
    /// last MOUNT_CREEP px down a mountainside. Below the mountain (or from its
    /// source) its first FORD_LEN px, while no wider than FORD_HW either side,
    /// is shallow enough to wade (a ditch); after that it is water. Where
    /// there was water before it - a lake, a river laid before - it leaves
    /// that water as it was (the owner, 2026-11-24: no deep river channels
    /// across the lakes): what it lays is worked out against the ground as
    /// it stood before it, then laid.
    fn lay_river(&mut self, course: &[(f32, f32, f32)]) {
        let on_mountain = |w: &World, (x, y, _): (f32, f32, f32)| w.inside(x as i32, y as i32) && w.ground[w.idx(x as usize, y as usize)] == G_MOUNTAIN;
        // How far up a mountain it may run: from the mouth up, a trickle's
        // first MOUNT_CREEP px on the mountain; nothing above that.
        let mut from = 0;
        let mut climbed = 0.0;
        for k in (1..course.len()).rev() {
            let (p, q) = (course[k - 1], course[k]);
            if on_mountain(self, p) {
                climbed += (q.0 - p.0).hypot(q.1 - p.1);
                if climbed > MOUNT_CREEP || p.2 > TRICKLE_HW {
                    from = k;
                    break;
                }
            }
        }
        let mut waded = 0.0;
        // What it lays, pixel by pixel: deep water over shallow, shallow over
        // a ford's ditch.
        let mut laid: std::collections::HashMap<usize, u8> = std::collections::HashMap::new();
        let rank = |g: u8| match g {
            G_DEEP => 2,
            G_WATER => 1,
            _ => 0,
        };
        for pair in course[from..].windows(2) {
            let ((ax, ay, aw), (bx, by, bw)) = (pair[0], pair[1]);
            let len = (bx - ax).hypot(by - ay);
            let up = on_mountain(self, pair[0]);
            // (On a mountain the count starts again: the ford is below it.)
            waded = if up { 0.0 } else { waded + len };
            let ford = !up && waded <= FORD_LEN && aw.max(bw) <= FORD_HW;
            let steps = (len / 1.5).ceil().max(1.0) as usize;
            for k in 0..steps {
                let t = k as f32 / steps as f32;
                let (cx, cy, hw) = (ax + (bx - ax) * t, ay + (by - ay) * t, aw + (bw - aw) * t);
                let r = hw.ceil() as i32;
                for oy in -r..=r {
                    for ox in -r..=r {
                        let (x, y) = (cx as i32 + ox, cy as i32 + oy);
                        if !self.inside(x, y) {
                            continue;
                        }
                        let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                        let i = self.idx(x as usize, y as usize);
                        let g = self.ground[i];
                        if d > hw || is_water(g) || (g == G_MOUNTAIN && !up) {
                            continue;
                        }
                        let lay = if ford {
                            G_DITCH
                        } else if hw > 5.0 && d < hw * 0.55 {
                            G_DEEP
                        } else {
                            G_WATER
                        };
                        let at = laid.entry(i).or_insert(lay);
                        if rank(lay) > rank(*at) {
                            *at = lay;
                        }
                    }
                }
            }
        }
        for (i, g) in laid {
            self.ground[i] = g;
        }
    }

    /// One step of an old road: a round patch six pixels across worn to the
    /// full, the ground under it as it was - it fades like any path.
    fn lay_road(&mut self, (cx, cy): (f32, f32)) {
        for (ox, oy) in (-2i32..=3).flat_map(|ox| (-2i32..=3).map(move |oy| (ox, oy))).filter(|&(ox, oy)| (2 * ox - 1).pow(2) + (2 * oy - 1).pow(2) <= 36) {
            let (x, y) = (cx as i32 + ox, cy as i32 + oy);
            if self.inside(x, y) && passable(self.ground[self.idx(x as usize, y as usize)]) {
                self.add_wear(x as usize, y as usize, u8::MAX);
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

    /// Finds the nodes mines can stand on: the home hills' (`home`); then in
    /// every NODE_CELL square, the middle of each ore if there is enough of
    /// it (none within START_OPENING of the start nor
    /// NODE_EDGE of the map's edge), richest first, no two of a kind closer
    /// than NODE_SPACING.
    pub fn find_nodes(&mut self) {
        const STEP: usize = 4;
        let samples = (NODE_CELL / STEP) * (NODE_CELL / STEP);
        let cells = self.size / NODE_CELL;
        let mut found: Vec<(usize, f32, f32, u8)> = Vec::new();
        // (Where a sulphur pit could be: the middle of the rock of each
        // square with enough of it, with the seed's roll for that square.)
        let mut pits: Vec<(f32, f32, f32)> = Vec::new();
        // (And where a crystal vein could be: the same squares, with a roll
        // of their own.)
        let mut veins: Vec<(f32, f32, f32)> = Vec::new();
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
                let (n, sx, sy) = sums[0];
                if n as f32 >= samples as f32 * NODE_SHARE {
                    pits.push((hash01(cx as u32, cy as u32, self.seed ^ 0x5017), (sx / n) as f32 + 0.5, (sy / n) as f32 + 0.5));
                    veins.push((hash01(cx as u32, cy as u32, self.seed ^ 0xC475), (sx / n) as f32 + 0.5, (sy / n) as f32 + 0.5));
                }
            }
        }
        // No quarry in the opening the first town stands in (the owner,
        // 2026-11-29; no mine of any ore since 2026-12-02, "not directly in
        // his spawn area"): a node's spot there is passed over, and the
        // next richest outside it stands for that ore. (A generated map's:
        // a blank land has no opening.)
        let (sx, sy) = self.start();
        let opening = self.natural_forest;
        // Nor any node within NODE_EDGE of the map's edge (the owner,
        // 2026-12-02; a generated map's, as the opening).
        let n = self.size as f32;
        // Nor on the home hills' rock, but for their own.
        let home = &self.home;
        let inland = |x: f32, y: f32| !opening || x.min(y).min(n - x).min(n - y) >= NODE_EDGE && home.iter().all(|h| (h.0 - x).hypot(h.1 - y) > HOME_ROCK);
        found.retain(|&(_, x, y, _)| inland(x, y) && (!opening || (x - sx).hypot(y - sy) > START_OPENING));
        found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        // The home hills' first (`home_hills`): one of each ore near the
        // start, whatever is richer near them.
        self.nodes.clear();
        let on = |ore: u8| (ore != ORE_SULPHUR || BLACK_POWDER) && (ore != ORE_CRYSTAL || MAGIC);
        self.nodes.extend(self.home.iter().copied().filter(|n| on(n.2)));
        for (_, x, y, ore) in found {
            if !self.nodes.iter().any(|&(nx, ny, o)| o == ore && (nx - x).powi(2) + (ny - y).powi(2) < NODE_SPACING * NODE_SPACING) {
                self.nodes.push((x, y, ore));
            }
        }
        // Sulphur (`config::BLACK_POWDER`; the owner, 2026-11-30: "the sites
        // will be fewer, like half or a third of coal sites"): pits in the
        // rock, SULPHUR_SHARE as many as there are coal nodes and at least
        // one - by the seed's roll, none within SULPHUR_CLEAR of another
        // node (a mine's yard to each) nor NODE_SPACING of another pit, nor
        // in the opening the first town stands in.
        // Crystal veins after them (`config::MAGIC`, magic-plan.md): the
        // same, CRYSTAL_SHARE as many as there are iron nodes.
        let iron = self.nodes.iter().filter(|n| n.2 == G_IRON).count();
        for (on, ore, mut spots, want) in [
            (BLACK_POWDER, ORE_SULPHUR, pits, ((self.nodes.iter().filter(|n| n.2 == G_COAL).count() as f32 * SULPHUR_SHARE).round() as usize).max(1)),
            (MAGIC, ORE_CRYSTAL, veins, ((iron as f32 * CRYSTAL_SHARE).round() as usize).max(1)),
        ] {
            if !on {
                continue;
            }
            spots.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
            // (The home hills' own counted among them.)
            let mut dug = self.nodes.iter().filter(|n| n.2 == ore).count();
            for (_, x, y) in spots {
                // (Where its quarry fits: the middle of the rock, else the
                // nearest spot in its square - none, and the square is
                // passed over.)
                let Some((x, y)) = (dug < want).then(|| self.pit_spot(x, y, NODE_CELL as f32 / 2.0)).flatten() else { continue };
                let near = |r: f32, pit: bool| self.nodes.iter().any(|&(nx, ny, o)| (o == ore) == pit && (nx - x).powi(2) + (ny - y).powi(2) < r * r);
                if inland(x, y) && !near(SULPHUR_CLEAR, false) && !near(NODE_SPACING, true) && (!opening || (x - sx).hypot(y - sy) > START_OPENING) {
                    self.nodes.push((x, y, ore));
                    dug += 1;
                }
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

    /// Whether a sulphur quarry or a crystal mine could stand with its
    /// middle at (x, y), turned any way: every pixel within PIT_FIT of it on
    /// the map and on ground a building may stand on (no mountain, water or
    /// stream) - what `Pose::can_place_over` asks of its footprint, which
    /// lies within it. A spot being chosen (`fresh`) has its middle in the
    /// rock too, and is clear of anything built.
    pub fn pit_fits(&self, x: f32, y: f32, fresh: bool) -> bool {
        let (n, r) = (self.size as f32, PIT_FIT);
        let edge = r.max(32.0);
        if x < edge || y < edge || x > n - edge || y > n - edge || fresh && self.ground[self.idx(x as usize, y as usize)] != G_ROCK {
            return false;
        }
        let (x0, y0) = ((x - r).floor() as i32, (y - r).floor() as i32);
        (y0..=(y + r).ceil() as i32).all(|py| {
            (x0..=(x + r).ceil() as i32).all(|px| {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                if dx * dx + dy * dy > r * r {
                    return true;
                }
                if !self.inside(px, py) {
                    return false;
                }
                let i = self.idx(px as usize, py as usize);
                can_build(self.ground[i]) && (!fresh || self.cover[i] < C_BUILDING && !is_bridge(self.cover[i]))
            })
        })
    }

    /// The nearest spot to (x, y), no further than `reach`, where a pit
    /// quarry fits (`pit_fits`): (x, y) itself if it does, else the nearest
    /// on a grid of 4 px round it.
    pub fn pit_spot(&self, x: f32, y: f32, reach: f32) -> Option<(f32, f32)> {
        if self.pit_fits(x, y, true) {
            return Some((x, y));
        }
        let n = (reach / 4.0) as i32;
        let mut round: Vec<(i32, i32)> = (-n..=n).flat_map(|j| (-n..=n).map(move |i| (i, j))).filter(|&(i, j)| i * i + j * j <= n * n).collect();
        round.sort_by_key(|&(i, j)| (i * i + j * j, j, i));
        round.into_iter().map(|(i, j)| (x + 4.0 * i as f32, y + 4.0 * j as f32)).find(|&(px, py)| self.pit_fits(px, py, true))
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

    /// `height` at each point of a row: `out[k]` at (x + k * step, y), for
    /// a step of 1 or more. The same sums as `height`, so the same heights -
    /// but the row's part of them done once, and the points taken a cell of
    /// the relief at a time (drawing asks three heights of every pixel on
    /// screen: this was most of drawing the land).
    pub fn height_row(&self, x: i32, y: i32, step: i32, out: &mut [f32]) {
        let (cell, cells) = (RELIEF_CELL as i32, self.size / RELIEF_CELL);
        let gy = (y as f32 / RELIEF_CELL as f32 - 0.5).max(0.0);
        let y0 = (gy as usize).min(cells - 1);
        let y1 = (y0 + 1).min(cells - 1);
        let ty = gy - y0 as f32;
        let (upper, lower) = (&self.relief[y0 * cells..(y0 + 1) * cells], &self.relief[y1 * cells..(y1 + 1) * cells]);
        let mut k = 0;
        while k < out.len() {
            // The cell this point is in (`gx as usize` in `height`), and
            // how many of the points from it on are in the same one.
            let at = x + k as i32 * step;
            let x0 = (at - cell / 2).div_euclid(cell).clamp(0, cells as i32 - 1) as usize;
            let x1 = (x0 + 1).min(cells - 1);
            let n = if x1 == x0 { out.len() - k } else { (((x1 as i32 * cell + cell / 2 - at + step - 1) / step) as usize).min(out.len() - k) };
            let (left, right) = ((upper[x0] as f32, upper[x1] as f32 - upper[x0] as f32), (lower[x0] as f32, lower[x1] as f32 - lower[x0] as f32));
            for (j, h) in (0i32..).zip(&mut out[k..k + n]) {
                let gx = ((at as f32 + j as f32 * step as f32) / RELIEF_CELL as f32 - 0.5).max(0.0);
                let tx = gx - x0 as f32;
                let top = left.0 + left.1 * tx;
                let bottom = right.0 + right.1 * tx;
                *h = (top + (bottom - top) * ty) / 255.0;
            }
            k += n;
        }
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.size + x
    }

    #[inline]
    /// Can one walk straight from `a` to `b` - every pixel on the way open
    /// ground or a work floor (`M_YARD`), no fence, and never squeezing
    /// between two pixels in the way that touch only at a corner? (Workers
    /// on their rounds go by this.)
    pub fn clear_line(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let ok = |x: i32, y: i32| {
            self.inside(x, y) && {
                let i = self.idx(x as usize, y as usize);
                let c = self.cover[i];
                (c < C_BUILDING || floor(c)) && c != C_FENCE && passable(self.ground[i])
            }
        };
        let steps = ((b.0 - a.0).hypot(b.1 - a.1) * 2.0).ceil() as i32;
        let mut prev = (a.0.floor() as i32, a.1.floor() as i32);
        (1..=steps).all(|k| {
            let t = k as f32 / steps as f32;
            let cell = ((a.0 + (b.0 - a.0) * t).floor() as i32, (a.1 + (b.1 - a.1) * t).floor() as i32);
            let corner = cell.0 != prev.0 && cell.1 != prev.1 && !ok(cell.0, prev.1) && !ok(prev.0, cell.1);
            prev = cell;
            ok(cell.0, cell.1) && !corner
        })
    }

    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.size && (y as usize) < self.size
    }

    /// The home hills (HOME_HILLS): stone by itself, coal and iron together,
    /// a sulphur pit and a crystal vein, each lot in its own rock, a way of
    /// its own from the start (`home`, put first by `find_nodes`). A lot goes
    /// in the first of 200 random spots about its distance from the start
    /// with dry, open land within HOME_CLEAR of its nodes (no water,
    /// mountain, stream or old road), NODE_EDGE from the map's edge and
    /// HOME_APART from the other lots - else where least is in the way.
    fn home_hills(&mut self) {
        use std::f32::consts::TAU;
        let (s, (sx, sy), n, q) = (self.seed, self.start(), self.size as f32, (HOME_CLEAR / 3.0) as i32);
        let lots: [(&[u8], f32); 4] = [(&[G_ROCK], HOME_HILLS), (&[G_COAL, G_IRON], HOME_HILLS), (&[ORE_SULPHUR], HOME_FAR), (&[ORE_CRYSTAL], HOME_FAR)];
        for (lot, (ores, far)) in lots.into_iter().enumerate() {
            let mut best: (usize, Vec<(f32, f32, u8)>) = (usize::MAX, Vec::new());
            for k in 0..200 {
                let roll = |c: u32| hash01(s ^ lot as u32, k, 0x26 + c);
                let (a, b, r) = (roll(0) * TAU, roll(1) * TAU, far * (0.9 + 0.2 * roll(2)));
                let (cx, cy) = (sx + a.cos() * r, sy + a.sin() * r);
                // (Two ores together lie HOME_PAIR apart, any way turned.)
                let off = if ores.len() > 1 { HOME_PAIR / 2.0 } else { 0.0 };
                let at: Vec<(f32, f32, u8)> = ores.iter().zip([off, -off]).map(|(&ore, o)| ((cx + b.cos() * o).floor() + 0.5, (cy + b.sin() * o).floor() + 0.5, ore)).collect();
                if at.iter().any(|&(x, y, _)| x.min(y).min(n - x).min(n - y) < HOME_CLEAR + NODE_EDGE) {
                    continue;
                }
                // What is in the way: on a 3 px grid, the points round the
                // nodes no building may stand on; another lot, worse.
                let blocked = |&(x, y, _): &(f32, f32, u8)| {
                    let shut = |&(i, j): &(i32, i32)| {
                        let p = self.idx((x as i32 + 3 * i) as usize, (y as i32 + 3 * j) as usize);
                        i * i + j * j <= q * q && (!can_build(self.ground[p]) || self.wear[p] > 0)
                    };
                    (-q..=q).flat_map(|j| (-q..=q).map(move |i| (i, j))).filter(shut).count()
                };
                let crowded = self.home.iter().any(|&(hx, hy, _)| (hx - cx).hypot(hy - cy) < HOME_APART);
                let cost = at.iter().map(blocked).sum::<usize>() + if crowded { 1 << 16 } else { 0 };
                if cost < best.0 {
                    best = (cost, at);
                }
                if cost == 0 {
                    break;
                }
            }
            // (None on a map too small to keep it off the edge - smaller than
            // any a game is played on, `MAP_SIZES`.)
            self.outcrop(&best.1, s ^ lot as u32);
            self.home.extend(best.1);
        }
    }

    /// Lays bare rock round a lot of nodes, with a seam of coal or iron at
    /// its node - over open land only: water, mountain, a stream or an old
    /// road (the only wear on a new map) stays as it is. Ragged, with smaller
    /// rocks broken off round it.
    fn outcrop(&mut self, nodes: &[(f32, f32, u8)], seed: u32) {
        let Some(&(cx, cy, _)) = nodes.first() else { return };
        let r = HOME_PAIR + HOME_ROCK;
        for y in (cy - r) as i32..(cy + r) as i32 {
            for x in (cx - r) as i32..(cx + r) as i32 {
                if !self.inside(x, y) {
                    continue;
                }
                let i = self.idx(x as usize, y as usize);
                let (fx, fy) = (x as f32, y as f32);
                let Some((d, ore)) = nodes.iter().map(|n| ((n.0 - fx).hypot(n.1 - fy), n.2)).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
                if d > HOME_ROCK || !can_build(self.ground[i]) || self.wear[i] > 0 {
                    continue;
                }
                let grain = hash01(x as u32, y as u32, seed ^ 0x28) * 0.04;
                let lump = (fbm(fx / 46.0, fy / 46.0, 4, seed ^ 0x27) - 0.5) * 2.4 - grain;
                let seam = (fbm(fx / 22.0, fy / 22.0, 3, seed ^ 0x29) - 0.5) * 1.6 - grain;
                if (ore == G_COAL || ore == G_IRON) && d / 30.0 - seam < 0.75 {
                    self.ground[i] = ore;
                } else if d / 80.0 - lump.max(seam * 0.3 - 0.05) < 0.65 {
                    self.ground[i] = G_ROCK;
                }
            }
        }
    }

    /// Chance of a tree at a point: the forest's natural density there, less on
    /// rock, none on sand or water or above the treeline, nor on the steppe
    /// round the start (START_STEPPE), nor on the home hills' rock (so they
    /// are seen); of all that, FOREST_SHARE.
    pub fn forest_chance(&self, x: f32, y: f32) -> f32 {
        let g = self.ground[(y as usize).min(self.size - 1) * self.size + (x as usize).min(self.size - 1)];
        if matches!(g, G_ROCK | G_COAL | G_IRON) && self.home.iter().any(|&(hx, hy, _)| (hx - x).powi(2) + (hy - y).powi(2) < HOME_ROCK * HOME_ROCK) {
            return 0.0;
        }
        // Above the treeline, high on the mountainsides, nothing grows.
        let treeline = 1.0 - smoothstep(MOUNT_T - 0.3, MOUNT_T - 0.13, self.height(x, y));
        // (The steppe round the start, its edge ragged.)
        let (sx, sy) = self.start();
        let ragged = (fbm(x / 70.0, y / 70.0, 2, self.seed ^ 0xE5) - 0.5) * STEPPE_EDGE;
        let steppe = smoothstep(START_STEPPE, START_STEPPE + STEPPE_EDGE, (x - sx).hypot(y - sy) + ragged);
        forest_density(x, y, self.seed) * TREE_FACTOR[g as usize] * treeline * steppe * FOREST_SHARE
    }

    /// Grows a tree of the given crown radius; its species follows the region.
    /// It goes into the tree map, in its TREE_CELL square (a tree already
    /// there is replaced), its middle on that pixel's middle and its crown
    /// to the nearest TREE_R_STEP.
    pub fn plant(&mut self, x: f32, y: f32, r: f32) {
        self.plant_as(x, y, r, false);
    }

    /// `plant`, and with `growing` it is on its way up still (`Tree::growing`).
    pub fn plant_as(&mut self, x: f32, y: f32, r: f32, growing: bool) {
        let (ux, uy, s) = (x as u32, y as u32, self.seed);
        let conifer = hash01(ux, uy, s ^ 0x88) < fbm(x / 300.0, y / 300.0, 2, s ^ 0x99) * 1.3 - 0.35;
        let species = if conifer { 2 } else { (hash2(ux, uy, s ^ 0xDD) % 5 < 2) as u8 };
        if !self.inside(x as i32, y as i32) {
            return;
        }
        let tree = Tree { x: ux as u16, y: uy as u16, step: ((r - 1.0) / TREE_R_STEP).round().clamp(0.0, 15.0) as u8, species, state: TreeState::Standing, fall: growing as u8 };
        self.set_tree(tree.cell(self.size), Some(tree));
        self.stamp_tree(tree.cx(), tree.cy(), tree.r(), species);
    }

    /// Sets the tree of a square, noting the change for saving.
    pub fn set_tree(&mut self, cell: usize, tree: Option<Tree>) {
        let packed = tree.map_or(0, |t| t.pack());
        // (The trunks lying are listed, to be found without a search.)
        let was = self.tree(cell).is_some_and(|t| t.state == TreeState::Felled);
        let now = tree.is_some_and(|t| t.state == TreeState::Felled);
        if now && !was {
            self.trunks.push(cell as u32);
        } else if was && !now {
            self.trunks.retain(|&c| c as usize != cell);
        }
        if self.trees[cell] != packed {
            self.trees[cell] = packed;
            if self.tree_record {
                self.tree_edits.insert(cell as u32, packed);
            }
        }
    }

    /// The tree of a square, if any.
    pub fn tree(&self, cell: usize) -> Option<Tree> {
        Tree::unpack(self.trees.get(cell).copied().unwrap_or(0), cell, self.size)
    }

    /// A standing tree still has its crown's middle: one built over, burnt
    /// or cleared since is gone, whatever the map says.
    pub fn standing(&self, cell: usize) -> Option<Tree> {
        self.tree(cell).filter(|t| t.state == TreeState::Standing && self.canopy[self.idx(t.x as usize, t.y as usize)] != 0)
    }

    /// The squares round a point, `reach` squares each way, in the map's
    /// order (the order the trees were grown in, the later on top).
    pub fn cells_round(&self, x: f32, y: f32, reach: i32) -> impl Iterator<Item = usize> + '_ {
        let cols = self.size.div_ceil(TREE_CELL) as i32;
        let (gx, gy) = (x as i32 / TREE_CELL as i32, y as i32 / TREE_CELL as i32);
        (gy - reach..=gy + reach).filter(move |&cy| cy >= 0 && cy < cols).flat_map(move |cy| (gx - reach..=gx + reach).filter(move |&cx| cx >= 0 && cx < cols).map(move |cx| (cy * cols + cx) as usize))
    }

    /// The standing tree whose crown shows at a point: of those whose crown
    /// holds it, the one on top.
    pub fn tree_at_point(&self, x: f32, y: f32) -> Option<usize> {
        let reach = (7.0 / TREE_CELL as f32).ceil() as i32 + 1;
        self.cells_round(x, y, reach).filter(|&c| self.standing(c).is_some_and(|t| (t.cx() - x).powi(2) + (t.cy() - y).powi(2) <= t.r() * t.r())).last()
    }

    /// The tree not yet felled that is rooted at a pixel, and its square.
    pub fn rooted(&self, x: u16, y: u16) -> Option<(usize, Tree)> {
        let cell = (y as usize / TREE_CELL) * self.size.div_ceil(TREE_CELL) + x as usize / TREE_CELL;
        self.tree(cell).filter(|t| t.state == TreeState::Standing && (t.x, t.y) == (x, y)).map(|t| (cell, t))
    }

    /// Is the tree whose crown shows at a point (a pixel's middle) still
    /// growing?
    pub fn growing_at(&self, x: f32, y: f32) -> bool {
        self.tree_at_point(x, y).and_then(|c| self.tree(c)).is_some_and(|t| t.growing())
    }

    /// Fells the tree of a square: its whole crown goes, and the crowns of
    /// the standing trees about it are drawn again over the gap, in their
    /// order - only that small round is drawn anew. With `lay` (which way it
    /// falls, `Tree::fall`), its trunk is left lying, to be chopped up; else
    /// it is gone. Returns the crown pixels that came down.
    pub fn fell_tree(&mut self, cell: usize, lay: Option<u8>) -> u32 {
        let Some(t) = self.tree(cell) else { return 0 };
        let (cx, cy, r) = (t.cx(), t.cy(), t.r());
        // The trees about it, before its crown is gone (a crown's middle may
        // lie under this one).
        let reach = (2.0 * 7.0 / TREE_CELL as f32).ceil() as i32 + 1;
        let near: Vec<Tree> = self.cells_round(cx, cy, reach).filter(|&c| c != cell).filter_map(|c| self.standing(c)).filter(|n| (n.cx() - cx).hypot(n.cy() - cy) < n.r() + r).collect();
        let mut down = 0;
        let ri = r.ceil() as i32;
        for y in cy as i32 - ri..=cy as i32 + ri {
            for x in cx as i32 - ri..=cx as i32 + ri {
                if self.inside(x, y) && (x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2) <= r * r {
                    let i = self.idx(x as usize, y as usize);
                    down += (self.canopy[i] != 0) as u32;
                    self.canopy[i] = 0;
                }
            }
        }
        for n in near {
            self.stamp_tree_within(n, (cx, cy, r));
        }
        self.set_tree(cell, lay.map(|fall| Tree { state: TreeState::Felled, fall: fall & 3, ..t }));
        for (px, py) in [(cx - r, cy - r), (cx + r, cy - r), (cx - r, cy + r), (cx + r, cy + r)] {
            let top = self.size as f32 - 1.0;
            self.touch(px.clamp(0.0, top) as usize, py.clamp(0.0, top) as usize);
        }
        down
    }

    /// A felled tree still lying where it fell: not built over or sown since.
    pub fn trunk(&self, cell: usize) -> Option<Tree> {
        self.tree(cell).filter(|t| t.state == TreeState::Felled && matches!(self.cover[self.idx(t.x as usize, t.y as usize)], C_NONE | C_STONES))
    }

    /// The felled tree lying nearest a point, within `reach` px: its square.
    pub fn trunk_near(&self, x: f32, y: f32, reach: f32) -> Option<usize> {
        self.trunks.iter().map(|&c| c as usize).filter_map(|c| self.trunk(c).map(|t| (c, (t.cx() - x).hypot(t.cy() - y)))).filter(|&(_, d)| d < reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(c, _)| c)
    }

    /// A felled tree whose stump is at a point, on any ground - a site's
    /// too, which `trunk_at` leaves out (a site's builders cut up the trees
    /// they fell there: `Game::clear_site`).
    pub fn felled_at(&self, x: f32, y: f32) -> Option<usize> {
        let cell = (y as usize / TREE_CELL) * self.size.div_ceil(TREE_CELL) + x as usize / TREE_CELL;
        self.tree(cell).filter(|t| t.state == TreeState::Felled && t.x == x as u16 && t.y == y as u16).map(|_| cell)
    }

    /// The felled tree whose stump is at a point, if any.
    pub fn trunk_at(&self, x: f32, y: f32) -> Option<usize> {
        let cell = (y as usize / TREE_CELL) * self.size.div_ceil(TREE_CELL) + x as usize / TREE_CELL;
        self.trunk(cell).filter(|t| t.x == x as u16 && t.y == y as u16).map(|_| cell)
    }

    /// Draws a tree's crown again, only within the round `clip`, and only
    /// on open ground: not over a building, a field, water or a path.
    fn stamp_tree_within(&mut self, t: Tree, (kx, ky, kr): (f32, f32, f32)) {
        let (cx, cy, r) = (t.cx(), t.cy(), t.r());
        let base = 1 + t.species * 3;
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                if !self.inside(x, y) {
                    continue;
                }
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let (dx, dy) = (px - cx, py - cy);
                let d2 = dx * dx + dy * dy;
                if d2 > r * r || (px - kx).powi(2) + (py - ky).powi(2) > kr * kr {
                    continue;
                }
                let i = self.idx(x as usize, y as usize);
                let c = self.cover[i];
                if is_water(self.ground[i]) || self.ground[i] == G_DITCH || is_road(self.ground[i], self.wear[i]) || self.wear[i] > WEAR_KILLS_CANOPY || !(c == C_NONE || c == C_STONES) {
                    continue;
                }
                self.canopy[i] = base + crown_shade(dx, dy, r, d2);
            }
        }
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
                // No crown hangs over water, a stream or a road.
                if is_water(self.ground[i]) || self.ground[i] == G_DITCH || is_road(self.ground[i], self.wear[i]) {
                    continue;
                }
                self.canopy[i] = base + crown_shade(dx, dy, r, d2);
            }
        }
    }

    /// Is this pixel of a site's earth a moat's bank: the moat's water
    /// within two pixels of it? (Waded with it: the dead, `Lay::blocked`,
    /// and soldiers, `Game::wades`.)
    pub fn moat_bank(&self, x: f32, y: f32) -> bool {
        let (px, py) = (x as i32, y as i32);
        (-2..=2).any(|dy| (-2..=2).any(|dx| self.inside(px + dx, py + dy) && self.cover[self.idx((px + dx) as usize, (py + dy) as usize)] == M_MOAT))
    }

    /// How quick walking is on the pixel `i`, against plain ground (no snow).
    #[inline]
    pub fn pace_at(&self, i: usize) -> f32 {
        let wear = self.wear[i];
        if self.cover[i] == M_MOAT || is_trap(self.cover[i]) {
            // Wading a moat (since 2026-11-30, the owner's), a cart too; and
            // picking a way through stakes.
            MOAT_WADE_PACE
        } else if stone_deck(self.cover[i]) {
            // (A stone bridge as a stone road: the owner, 2026-12-06.)
            PAVED_PACE
        } else if is_bridge(self.cover[i]) {
            ROAD_PACE
        } else if self.ground[i] == G_PAVED {
            PAVED_PACE
        } else if self.ground[i] == G_ROAD {
            OLD_ROAD_PACE
        } else if wear >= WEAR_TRAMPLED {
            // The more a path has been walked, the faster it is.
            1.0 + (ROAD_PACE - 1.0) * wear as f32 / 255.0
        } else {
            pace(self.ground[i]) * if self.canopy[i] != 0 { 0.85 } else { 1.0 }
        }
    }

    /// Adds wear to one pixel, with its side effects: crops are trampled and
    /// canopy over a busy trail is worn away.
    #[inline]
    pub fn add_wear(&mut self, x: usize, y: usize, amount: u8) {
        let i = y * self.size + x;
        // (Under a building the wear layer holds its warmth instead.)
        // Off the roads - ground not yet worn to dirt - feet wear it at
        // OFF_ROAD_WEAR of the rate: only lasting traffic makes a new road,
        // and a few cutting a corner leave nothing (the owner, 2026-11-20).
        if wear_px(&mut self.wear[i], &mut self.cover[i], &mut self.canopy[i], self.ground[i], amount, 1) {
            let c = (y / CHUNK) * (self.size / CHUNK) + x / CHUNK;
            self.chunk_worn[c] = true;
            self.chunk_dirty[c] = true;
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

    /// `count` footsteps on one spot, one after another, each worth `times`
    /// (a step standing for several ticks, off screen, lays its footsteps
    /// where it ends): the two-by-two pixels under the foot worn, and a
    /// little the ring of pixels round them - each pixel visited once, and
    /// worn by what the footsteps before had left it.
    pub fn footsteps(&mut self, x: i32, y: i32, times: u8, count: u32) {
        if count == 0 || !self.trodden(x, y) {
            return;
        }
        for (px, py, amount) in footprint(x, y, times) {
            let i = py * self.size + px;
            if wear_px(&mut self.wear[i], &mut self.cover[i], &mut self.canopy[i], self.ground[i], amount, count) {
                let c = (py / CHUNK) * (self.size / CHUNK) + px / CHUNK;
                self.chunk_worn[c] = true;
                self.chunk_dirty[c] = true;
            }
        }
    }

    /// Whether a footstep at a pixel wears the ground: not at the map's very edge.
    #[inline]
    fn trodden(&self, x: i32, y: i32) -> bool {
        x >= 2 && y >= 2 && (x as usize) < self.size - 1 && (y as usize) < self.size - 1
    }

    /// A mark a walker left (`Mark`), put on the ground.
    pub fn mark(&mut self, mark: Mark) {
        match mark {
            Mark::Steps { x, y, times, count } => self.footsteps(x, y, times, count),
            Mark::Rut { x, y } => self.rut(x, y),
        }
    }

    /// Many walkers' marks, in the order given (the walkers', list after
    /// list): on all cores at once when there are enough of them - the map
    /// in bands of chunks, each band's pixels worn by its own thread in
    /// that same order - and the ground comes out the same to the pixel as
    /// marking them one by one, whatever the number of cores.
    pub fn mark_all(&mut self, marks: &[Vec<Mark>]) {
        if marks.iter().map(Vec::len).sum::<usize>() < MARKS_AT_ONCE {
            marks.iter().flatten().for_each(|&m| self.mark(m));
            return;
        }
        let (size, per_row) = (self.size, self.size / CHUNK);
        // Each band its own list; a pile lying across two bands is in both.
        let mut bands: Vec<Vec<(i32, i32, u8, u32)>> = vec![Vec::new(); per_row];
        for &mark in marks.iter().flatten() {
            match mark {
                Mark::Steps { x, y, times, count } if count > 0 && self.trodden(x, y) => {
                    let (top, foot) = ((y as usize - 2) / CHUNK, (y as usize + 1) / CHUNK);
                    bands[top].push((x, y, times, count));
                    if foot != top {
                        bands[foot].push((x, y, times, count));
                    }
                }
                Mark::Steps { .. } => {}
                Mark::Rut { x, y } => self.rut(x, y),
            }
        }
        let ground = &self.ground;
        let rows = size * CHUNK;
        (self.wear.par_chunks_mut(rows), self.cover.par_chunks_mut(rows), self.canopy.par_chunks_mut(rows), self.chunk_worn.par_chunks_mut(per_row), self.chunk_dirty.par_chunks_mut(per_row), bands.par_iter())
            .into_par_iter()
            .enumerate()
            .for_each(|(band, (wear, cover, canopy, worn, dirty, piles))| {
                for &(x, y, times, count) in piles {
                    for (px, py, amount) in footprint(x, y, times) {
                        if py / CHUNK != band {
                            continue;
                        }
                        let i = (py - band * CHUNK) * size + px;
                        if wear_px(&mut wear[i], &mut cover[i], &mut canopy[i], ground[py * size + px], amount, count) {
                            worn[px / CHUNK] = true;
                            dirty[px / CHUNK] = true;
                        }
                    }
                }
            });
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
                    let at = y * self.size + cx * CHUNK;
                    let row = &mut self.wear[at..at + CHUNK];
                    let cover = &self.cover[at..at + CHUNK];
                    for (w, &c) in row.iter_mut().zip(cover) {
                        if *w > 0 {
                            // A road worn to packed fades slowly - two points
                            // a turn above WEAR_FAST_DECAY, one down to
                            // WEAR_PACKED, some 10 days unwalked - what is
                            // less, by a share of its wear as before. (Under
                            // a building the layer holds its heat: one point.)
                            *w -= if *w >= WEAR_FAST_DECAY && c < C_BUILDING { 2 } else if *w >= WEAR_PACKED { 1 } else { (*w >> 5).max(1) };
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

/// The lakes: for every relief square, how far its water stands above the
/// lake's edge (below 0 off a lake). A lake fills a hollow the water pools
/// in, deep and wide enough; none near the start, high in the mountains, or on the
/// line an old road will take (they were laid on dry ground).
fn lake_grid(lie: &[f32], d: &Drainage, n: usize, start: (f32, f32), roads: &[((f32, f32), (f32, f32))], kind: &MapKind) -> Grid {
    let (depth, squares) = kind.lake;
    let cell = RELIEF_CELL as f32;
    let centre = |c: usize| (((c % n) as f32 + 0.5) * cell, ((c / n) as f32 + 0.5) * cell);
    let mut v: Vec<f32> = (0..n * n).map(|c| d.level[c] - lie[c] - depth).collect();
    let allowed = |c: usize| {
        let (x, y) = centre(c);
        let off_road = |&(a, b): &((f32, f32), (f32, f32))| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
            (x - a.0 - dx * t).hypot(y - a.1 - dy * t) > 450.0
        };
        // (No lake up in the mountains: a basin there is scree and rock.)
        (x - start.0).hypot(y - start.1) > START_DRY + 150.0 && roads.iter().all(off_road) && d.level[c] < LAKE_HIGH
    };
    // Each hollow on its own: too small a one, or one reaching where no lake may be, is dry.
    let mut seen = vec![false; n * n];
    for c0 in 0..n * n {
        if seen[c0] || v[c0] <= 0.0 {
            continue;
        }
        let mut hollow = vec![c0];
        seen[c0] = true;
        let mut k = 0;
        while k < hollow.len() {
            let c = hollow[k];
            k += 1;
            let (x, y) = (c % n, c / n);
            for nb in [(x > 0).then(|| c - 1), (x + 1 < n).then(|| c + 1), (y > 0).then(|| c - n), (y + 1 < n).then(|| c + n)].into_iter().flatten() {
                if !seen[nb] && v[nb] > 0.0 {
                    seen[nb] = true;
                    hollow.push(nb);
                }
            }
        }
        if hollow.len() < squares || !hollow.iter().all(|&c| allowed(c)) {
            for c in hollow {
                v[c] = -depth;
            }
        }
    }
    Grid { n, cell, v }
}

/// The rivers' courses, each a line of points with the river's half width
/// there: the way the water runs, smoothed, wandering a little from side to side.
fn river_courses(d: &Drainage, n: usize, s: u32, kind: &MapKind) -> Vec<Vec<(f32, f32, f32)>> {
    let (river, trickle) = (kind.river_flow, kind.river_flow * TRICKLE_SHARE);
    let cell = RELIEF_CELL as f32;
    // Every stream from a trickle up, but only those that reach a river: a
    // chain's last square is where it joins a larger one, or its mouth.
    let mut chains: Vec<Vec<usize>> = rivers(d, n, trickle).into_iter().filter(|c| d.flow[*c.last().unwrap()] >= river).collect();
    // A stream rising below a mountain (within CREEP_WALK squares) starts up
    // its side: from the source, up the way the most water comes down, until
    // a little way onto the mountain (`lay_river` draws no more than
    // MOUNT_CREEP of it there).
    let reach = (MOUNT_CREEP / cell) as usize + 1;
    for chain in chains.iter_mut() {
        let (mut up, mut c, mut high) = (Vec::new(), chain[0], 0);
        while up.len() < CREEP_WALK && high < reach {
            let (x, y) = ((c % n) as i32, (c / n) as i32);
            let feeds = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].into_iter().filter_map(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                (nx >= 0 && ny >= 0 && nx < n as i32 && ny < n as i32).then_some(ny as usize * n + nx as usize)
            });
            let Some(k) = feeds.filter(|&k| d.down[k] == c as u32).max_by(|&a, &b| d.flow[a].total_cmp(&d.flow[b]).then(b.cmp(&a))) else { break };
            up.push(k);
            high += (d.level[k] >= MOUNT_T) as usize;
            c = k;
        }
        if high > 0 {
            up.reverse();
            up.extend_from_slice(chain);
            *chain = up;
        }
    }
    // Where one river joins another the two must meet: the join is a point on both.
    let mut join = vec![false; n * n];
    for chain in &chains {
        let last = *chain.last().unwrap();
        if d.down[last] != NONE {
            join[last] = true;
        }
    }
    // Long meanders, and smaller bends on them.
    let wiggle = |x: f32, y: f32| {
        let off = |k: u32| (fbm(x / 400.0, y / 400.0, 2, s ^ k) - 0.5) * 2.0 * kind.river_wiggle + (fbm(x / 90.0, y / 90.0, 2, s ^ k ^ 0x40) - 0.5) * 0.5 * kind.river_wiggle;
        (x + off(0xC1), y + off(0xC2))
    };
    chains
        .iter()
        .map(|chain| {
            let points: Vec<(f32, f32)> = chain.iter().map(|&c| (((c % n) as f32 + 0.5) * cell, ((c / n) as f32 + 0.5) * cell)).collect();
            // (A joining stream keeps its own width to the end.)
            let width = |i: usize| {
                let i = if i + 1 == chain.len() && chain.len() > 1 && join[chain[i]] { i - 1 } else { i };
                let f = d.flow[chain[i]].sqrt();
                if f >= river.sqrt() {
                    (RIVER_HW_LEAST + RIVER_HW_GROW * (f - river.sqrt())).min(kind.river_widest)
                } else {
                    let t = (f - trickle.sqrt()) / (river.sqrt() - trickle.sqrt());
                    STREAM_HW.0 + (STREAM_HW.1 - STREAM_HW.0) * t.clamp(0.0, 1.0)
                }
            };
            smooth(&points, |i| join[chain[i]], 3, 6)
                .into_iter()
                .map(|(x, y, i)| {
                    let (x, y) = wiggle(x, y);
                    (x, y, width(i))
                })
                .collect()
        })
        .collect()
}

/// How hilly the land is at a point, 0..1: smooth noise, its pattern bent
/// so the hills lie in winding bands rather than round blobs.
fn hilliness(x: f32, y: f32, s: u32) -> f32 {
    let wx = x + (fbm(x / 1300.0, y / 1300.0, 2, s ^ 0xB1) - 0.5) * 700.0;
    let wy = y + (fbm(x / 1300.0, y / 1300.0, 2, s ^ 0xB2) - 0.5) * 700.0;
    fbm(wx / 700.0, wy / 700.0, 4, s ^ 0x22)
}

/// The height of the land at a point, about 0..1: low rolling hills on
/// broad swells, a little higher at the start, rising gently toward the map's
/// edges (where the water runs off), and the mountain ranges on that.
#[allow(clippy::too_many_arguments)]
fn land_height(x: f32, y: f32, half: f32, start: (f32, f32), s: u32, hill: f32, roads: &[((f32, f32), (f32, f32))], coast: Option<&Coast>, kind: &MapKind, layout: Layout, ways: &[Way], gorges: &[Gorge]) -> f32 {
    let home = smoothstep(700.0, 150.0, (x - start.0).hypot(y - start.1));
    let broad = fbm(x / 2600.0, y / 2600.0, 3, s ^ 0xB3);
    let mut low = 0.16 * hill + 0.08 * broad + 0.04 * home;
    let (left, top, right, bottom) = (x, y, 2.0 * half - x, 2.0 * half - y);
    let mut out = left.min(top).min(right).min(bottom).max(0.0);
    // On a walled map the water runs out by the ways in: the land rises
    // away from their mouths, not from the sides the ranges stand along.
    if !ways.is_empty() {
        out = ways.iter().map(|w| w.away(x, y, 2.0 * half)).fold(f32::MAX, f32::min);
    }
    // By the sea the land sinks to the shore, and rises inland from it;
    // below the sea it is below nothing.
    if let Some(c) = coast {
        let sea = c.depth(x, y);
        if sea > 0.0 {
            return -0.02 - 0.00003 * sea.min(3000.0);
        }
        out = (if c.west { top.min(right).min(bottom) } else { left.min(top).min(right) }).max(0.0).min(-sea);
        low *= 0.2 + 0.8 * smoothstep(0.0, 400.0, -sea);
    }
    let base = low + kind.tilt * smoothstep(0.0, TILT_SPAN, out);
    let land = base + RANGE_LIFT * range_lift(x, y, half, start, s, roads, coast, kind, layout);
    // (A walled map's ranges rise from the land to their own height, not by
    // a lift on it: the same grey rock however high the land beneath.)
    let wall = wall_lift(x, y, 2.0 * half, start, s, layout, ways, gorges);
    if wall <= 0.0 { land } else { land.max(base + (wall_top(x, y, s) - base).max(0.0) * wall) }
}

/// How far a mountain range lifts the land at a point, 0..1. Ranges stand
/// where a slow uplift noise is high, in patches, so they break into massifs
/// with low ground between; along each, a crest line where a ridged noise
/// peaks, with peaks and spurs on it. The noise is warped so the ranges bend.
/// Along a fjord's sides the land rises to mountains too. None near the
/// start or on an old road's line.
fn range_lift(x: f32, y: f32, half: f32, start: (f32, f32), s: u32, roads: &[((f32, f32), (f32, f32))], coast: Option<&Coast>, kind: &MapKind, layout: Layout) -> f32 {
    let line = |&((ax, ay), (bx, by)): &((f32, f32), (f32, f32))| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
        smoothstep(PASS_CLEAR, PASS_FADE, (x - ax - dx * t).hypot(y - ay - dy * t))
    };
    let open = match layout {
        Layout::Open => START_CLEAR,
        Layout::Passes => PASSES_CLEAR * START_CLEAR.min(half * START_CLEAR_MOST),
        Layout::Valley => START_CLEAR.min(half * START_CLEAR_MOST),
    };
    let clear = smoothstep(open, open * 1.5, (x - start.0).hypot(y - start.1)) * roads.iter().map(line).fold(1.0f32, f32::min);
    if clear <= 0.0 {
        return 0.0;
    }
    let wx = x + (fbm(x / 1800.0, y / 1800.0, 2, s ^ 0xD1) - 0.5) * 1400.0;
    let wy = y + (fbm(x / 1800.0, y / 1800.0, 2, s ^ 0xD2) - 0.5) * 1400.0;
    // (On some maps the ranges stand mostly on the side across from the sea.)
    let far = coast.map_or(0.0, |c| kind.far_uplift * smoothstep(0.3, 0.9, c.edge(x, y).0 / c.size));
    let (rise, band) = if layout == Layout::Passes { (PASSES_UPLIFT, PASSES_BAND) } else { (kind.uplift, kind.crest_band) };
    let uplift = smoothstep(rise.0, rise.1, fbm(wx / UPLIFT_SCALE, wy / UPLIFT_SCALE, 3, s ^ 0xD3) + far);
    let flank = coast.map_or(0.0, |c| c.flank(x, y));
    if uplift <= 0.0 && flank <= 0.0 {
        return 0.0;
    }
    let ridge = (uplift * smoothstep(band, 0.0, (fbm(wx / RANGE_SCALE, wy / RANGE_SCALE, 4, s ^ 0xD4) - 0.5).abs())).max(flank);
    let crests = 1.0 - (fbm(x / 300.0, y / 300.0, 4, s ^ 0xD5) * 2.0 - 1.0).abs();
    // Saddles: here and there along a range the crest dips below the
    // mountains, a pass across it, so no range closes into a ring.
    let saddle = 0.45 + 0.55 * smoothstep(RANGE_SADDLE.0, RANGE_SADDLE.1, fbm(x / RANGE_SADDLE_SCALE, y / RANGE_SADDLE_SCALE, 2, s ^ 0xD6));
    clear * ridge * (0.55 + 0.45 * crests) * saddle
}

/// Chance of a tree at a point. Forest is the rule: where the noise is above
/// its middle the canopy is closed, a narrow band below that is open woodland,
/// and only the rest - and a small glade around the start - is open ground.
fn forest_density(x: f32, y: f32, seed: u32) -> f32 {
    let f = fbm(x / 480.0, y / 480.0, 4, seed ^ 0xAA);
    // (Nothing special about the middle: the player picks where to settle.)
    let v = f - 0.36;
    // A few lone trees everywhere.
    let lone = if hash2(x as u32 / 24, y as u32 / 24, seed ^ 0xBB).is_multiple_of(7) { 0.035 } else { 0.004 };
    (v * 20.0).clamp(lone, 1.0)
}

/// A crown pixel's shade: lit from the north-west, a dark rim on the far side.
fn crown_shade(dx: f32, dy: f32, r: f32, d2: f32) -> u8 {
    let lit = (-dx - dy) / (r * 1.414);
    let rim = d2 > (r - 1.1) * (r - 1.1);
    if lit > 0.28 {
        0
    } else if lit < -0.30 || (rim && lit < 0.05) {
        2
    } else {
        1
    }
}

/// What a tree of the tree map is now: standing, or felled and lying where
/// it fell until it is chopped up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TreeState {
    Standing,
    Felled,
}

/// A loose stone on the stone map (`World::stones`): where its middle is,
/// and its size - the stone it gives, mined whole in one trip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stone {
    pub x: u16,
    pub y: u16,
    pub size: u8,
}

impl Stone {
    /// How far its pixels reach from its middle: 1.5 px for the smallest,
    /// 4.5 for the largest.
    pub fn r(&self) -> f32 {
        0.75 + 0.75 * self.size as f32
    }

    /// Its pixels: round, and a little lumpy.
    pub fn pixels(self, seed: u32) -> impl Iterator<Item = (i32, i32)> {
        let (r, ir) = (self.r(), self.r().ceil() as i32);
        let (x, y) = (self.x as i32, self.y as i32);
        (-ir..=ir)
            .flat_map(move |dy| (-ir..=ir).map(move |dx| (dx, dy)))
            .filter(move |&(dx, dy)| {
                let lump = 0.85 + 0.3 * hash01((x * 16 + dx + 8) as u32, (y * 16 + dy + 8) as u32, seed ^ 0xCC);
                ((dx * dx + dy * dy) as f32) <= r * r * lump
            })
            .map(move |(dx, dy)| (x + dx, y + dy))
    }

    /// Is a pixel one of its own?
    pub fn holds(&self, seed: u32, x: i32, y: i32) -> bool {
        (x - self.x as i32).abs() <= 5 && (y - self.y as i32).abs() <= 5 && self.pixels(seed).any(|p| p == (x, y))
    }

    /// Packed in a `u16` for its square of the stone map: where in the
    /// square (4 + 4 bits), its size (3 bits), and a bit set (0: none).
    pub fn pack(&self) -> u16 {
        let (dx, dy) = (self.x as usize % STONE_STEP, self.y as usize % STONE_STEP);
        (1 << 11) | ((self.size as u16) << 8) | ((dy as u16) << 4) | dx as u16
    }

    pub fn unpack(packed: u16, cell: usize, size: usize) -> Option<Stone> {
        if packed & (1 << 11) == 0 {
            return None;
        }
        let cols = size.div_ceil(STONE_STEP);
        let (gx, gy) = (cell % cols, cell / cols);
        let (dx, dy) = ((packed & 15) as usize, ((packed >> 4) & 15) as usize);
        Some(Stone { x: (gx * STONE_STEP + dx) as u16, y: (gy * STONE_STEP + dy) as u16, size: ((packed >> 8) & 7) as u8 })
    }

    pub fn cx(&self) -> f32 {
        self.x as f32 + 0.5
    }

    pub fn cy(&self) -> f32 {
        self.y as f32 + 0.5
    }
}

/// A tree of the tree map: the pixel its crown is round, its crown's size
/// (`step`: 1.0 + step * TREE_R_STEP px across), its kind (0 and 1 broadleaf,
/// 2 conifer), its state, and - felled - the way it fell (0 east, 1 south,
/// 2 west, 3 north); standing, 1 while it is still growing. Packed into two
/// bytes: where in its square (3 + 3 bits), the step (4), the kind (2), the
/// state (2), the fall (2).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tree {
    pub x: u16,
    pub y: u16,
    pub step: u8,
    pub species: u8,
    pub state: TreeState,
    pub fall: u8,
}

impl Tree {
    pub fn cx(&self) -> f32 {
        self.x as f32 + 0.5
    }

    pub fn cy(&self) -> f32 {
        self.y as f32 + 0.5
    }

    pub fn r(&self) -> f32 {
        1.0 + self.step as f32 * TREE_R_STEP
    }

    /// A sapling on its way up (`Game::saplings`): left to grow, felled only
    /// to clear the ground.
    pub fn growing(&self) -> bool {
        self.state == TreeState::Standing && self.fall == 1
    }

    /// The wood it gives, chopped up: by the size of its crown.
    pub fn wood(&self) -> u8 {
        let area = (std::f32::consts::PI * self.r() * self.r()) as u32;
        ((area * WOOD_PER_TREE as u32 + TREE_PIXELS / 2) / TREE_PIXELS).clamp(1, WOOD_CARRY as u32) as u8
    }

    /// Its square in the tree map.
    pub fn cell(&self, size: usize) -> usize {
        (self.y as usize / TREE_CELL) * size.div_ceil(TREE_CELL) + self.x as usize / TREE_CELL
    }

    pub fn pack(&self) -> u16 {
        let (dx, dy) = (self.x as usize % TREE_CELL, self.y as usize % TREE_CELL);
        let state = match self.state {
            TreeState::Standing => 1,
            TreeState::Felled => 2,
        };
        dx as u16 | (dy as u16) << 3 | (self.step as u16 & 15) << 6 | (self.species as u16 & 3) << 10 | state << 12 | (self.fall as u16 & 3) << 14
    }

    pub fn unpack(packed: u16, cell: usize, size: usize) -> Option<Tree> {
        let state = match packed >> 12 & 3 {
            1 => TreeState::Standing,
            2 => TreeState::Felled,
            _ => return None,
        };
        let cols = size.div_ceil(TREE_CELL);
        let (gx, gy) = (cell % cols, cell / cols);
        Some(Tree {
            x: (gx * TREE_CELL) as u16 + (packed & 7),
            y: (gy * TREE_CELL) as u16 + (packed >> 3 & 7),
            step: (packed >> 6 & 15) as u8,
            species: (packed >> 10 & 3) as u8,
            state,
            fall: (packed >> 14 & 3) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A river laid across a lake leaves the lake's water as it was - no
    /// deep channel through its shallows (the owner, 2026-11-24) - and is
    /// deep down its middle on the land either side.
    #[test]
    fn a_river_does_not_deepen_the_lake_it_crosses() {
        let mut w = World::blank(256);
        for y in 100..156 {
            for x in 100..156 {
                let i = w.idx(x, y);
                w.ground[i] = G_WATER;
            }
        }
        w.lay_river(&[(20.0, 128.0, 8.0), (128.0, 128.0, 8.0), (236.0, 128.0, 8.0)]);
        assert!((100..156).all(|x| w.ground[w.idx(x, 128)] == G_WATER), "the lake's shallows as they were");
        assert_eq!(w.ground[w.idx(60, 128)], G_DEEP, "deep in its middle on land");
        assert_eq!(w.ground[w.idx(60, 135)], G_WATER, "shallow at its sides");
    }

    /// A row of heights is `height` at each of its points: on the map and
    /// off either edge of it, a pixel at a time and many.
    #[test]
    fn a_row_of_heights_is_each_points() {
        let w = World::generate(512, 3);
        for (x, y, step) in [(0, 0, 1), (-40, 7, 1), (300, 200, 1), (5, 511, 2), (-100, 250, 4), (-900, 96, 8), (3, -20, 32), (490, 600, 3)] {
            let mut row = vec![0.0; 150];
            w.height_row(x, y, step, &mut row);
            let each: Vec<f32> = (0..150).map(|k| w.height((x + k * step) as f32, y as f32)).collect();
            assert_eq!(row, each, "from {x},{y} by {step}");
        }
    }
}
