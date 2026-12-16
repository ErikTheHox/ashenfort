//! Buildings: shapes made of rotated rectangles and discs, rasterised into the
//! world's cover layer. Every kind has its own outline, so they can be told
//! apart at a glance.

use super::npc::Cargo;
use super::sweep::Sweep;
use crate::config::*;
use crate::rng::{hash01, hash2};
use crate::world::*;

/// "No building" in the u16 references villagers keep.
pub const NONE: u16 = u16::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    TownHall,
    House,
    Farm,
    FirePit,
    Woodcutter,
    Forager,
    Mine,
    CoalMine,
    IronMine,
    Warehouse,
    Mill,
    Bakery,
    Market,
    Dock,
    Smithy,
    Bridge,
    Brewery,
    TownHouse,
    Stable,
    StorageYard,
    Carpenter,
    Logistics,
    // The military: built only by the player.
    Weaponsmith,
    Arrowsmith,
    Armory,
    ArrowSupply,
    Leatherworker,
    /// The garrison: raises companies of swordsmen and of bowmen (one
    /// building since 2026-11-26, the owner's: the bowmen's and the
    /// swordsmen's garrisons merged).
    Garrison,
    // Fortifications: the player's alone.
    Gate,
    Tower,
    // Tents pitched by soldiers stationed out at a rally point.
    FieldCamp,
    // A ditch of water before the walls.
    Moat,
    /// Smelts iron ore with coal into iron ingots.
    Smelter,
    /// A hut by a charcoal kiln: a stack of wood, covered over and burned
    /// slowly into coal.
    CharcoalBurner,
    // A company's camp (`sim::camp`): a tent for four soldiers, a ring of
    // stones for a fire, and a pile of firewood. (Its kitchen tent is the
    // `FieldCamp`.)
    Tent,
    CampFire,
    WoodPile,
    /// A hunter's lodge: its people range far out after small game, and bring
    /// back meat and hides.
    Hunter,
    /// Tans hides into leather in great vats, with wood for the bark.
    Tannery,
    /// A bolt-thrower on a low timber platform, manned by two town guards.
    Ballista,
    /// The wall, of stone, laid as a line (`sim::wall`): the dead cannot
    /// climb it, only giants club it down. (The only wall since 2026-11-23:
    /// the owner took the wooden one out, to keep it simple.)
    StoneWall,
    /// Weaves yarn into clothes on the loom in its lean-to.
    Weaver,
    /// Keeps a flock of sheep in a fenced pen: wool at shearing, meat and
    /// hides at the autumn cull.
    SheepFarm,
    /// Digs clay from a pit by the water, for the brick kiln.
    ClayPit,
    /// The brick kiln (the tile kiln until 2026-11-25): fires clay into
    /// bricks, with wood - for tier-3 roofs and the smiths' buildings.
    TileKiln,
    /// Mows the open grass round it for hay, spring to autumn, and stacks it
    /// beside its shed.
    HayCutter,
    /// Keeps pigs in a fenced pen behind its sty, fed on any food but
    /// meat carried to it; the herd grows while fed and is thinned for meat and hides.
    PigFarm,
    /// An inn on a town house's plot, in one of three shapes, its tables
    /// before it and along its free side: where villagers drink of an
    /// evening (the tavern, and the travellers it lodged, gone since
    /// 2026-12-02, the owner's).
    Alehouse,
    /// The fire brigade (`sim::fire`): a cart house with a cistern beside
    /// it and one water cart, which a volunteer pulls to a fire near by.
    /// Nobody works there.
    FireBrigade,
    /// The town planner (`Game::planner_at`): the villagers mark out
    /// buildings of their own only within the build area round it, or round
    /// the town hall, which plans too - each area as wide as its slider
    /// says, and weighted by what is to stand there (`Zone`). One clerk
    /// sits in it; only the player builds one.
    TownPlanner,
    /// The woodwright (the owner, 2026-11-26): a workshop under planks
    /// making the militia's wooden spears and shields from wood, open with
    /// a forester; the weaponsmith, the iron arms only since, waits for one.
    Woodwright,
    /// The training ground (the owner, 2026-11-27): fenced, trodden earth
    /// with a row of pells, where by day the soldiers of the garrisons
    /// within a walk drill (`Game::train`) - up to TRAIN_DAYS of it, for
    /// up to TRAIN_MOST more damage and defence. Only the player builds one.
    TrainingGround,
    /// The paving yard (the owner, 2026-11-27): a tool shed and a railed
    /// yard of stacked setts, where the town's stone roads are set going -
    /// each yard ROAD_BUDGET stone a day to begin with, up to
    /// ROAD_BUDGET_MAX (`Building::road_stone`, the slider on its panel;
    /// the town plan's till then). With none built, no road is paved. The
    /// player builds them (the headless stand-in too: `stand_in_defence`).
    PavingYard,
    /// Wall stairs (the owner, 2026-12-07: "remove the ramparts, make it a
    /// wall access, a stone structure"; "let all stairs be placed by the
    /// player to give him max freedom. stairs up on the wall can be along
    /// the wall"): the way up to a wall's walkway - a flight of stone
    /// steps lying along its inner face (`wall::flight_pixels`), set where
    /// the player clicks the wall (`Game::add_rampart`). A wall is laid
    /// with none, and only the player builds them. (Ramparts till then,
    /// since 2026-11-29: a timber stair straight out from the wall, between
    /// those a wall was laid with. The kind keeps its name in the code and
    /// its place in the list, for the saves.)
    Rampart,
    /// The spinner (the owner, 2026-11-29: the farmers spinning in winter was
    /// "not logical for a player"): spins wool, and hemp, into yarn for the
    /// weaver, all year, at the wheel in its lean-to.
    Spinner,
    /// The black powder buildings (the owner, 2026-11-30;
    /// `config::BLACK_POWDER`, `dokumentation/black-powder-plan.md`), the
    /// player's to place. A sulphur mine: a mine on a sulphur pit
    /// (`world::ORE_SULPHUR`), dear to build - bricks and iron ingots besides
    /// wood and stone - and only once a brick kiln and a smelter stand.
    SulphurMine,
    /// The black powder maker: sulphur, coal and a barrel into a barrel of
    /// black powder, in a stone house with a round edge-runner mill.
    PowderMaker,
    /// The cannon maker: a foundry with its furnace and a small yard, where
    /// a cannon is cast of iron ingots, wood and coal in CANNON_DAYS.
    CannonMaker,
    /// The bomb forge: iron ingots and a barrel of black powder into fire
    /// shells, what a cannon tower shoots.
    BombForge,
    /// The explosive storage: a stone shed and a railed yard, twice an
    /// arrow supply's size, that gathers and keeps fire shells and black
    /// powder.
    ExplosiveStorage,
    /// The cannon tower: a round tower of stone, set onto a wall as a tower
    /// is, its cannon worked by a crew of CANNON_CREW (or as many of a
    /// company posted by it). It shoots fire shells at the middle of the
    /// densest of the dead within CANNON_RANGE: a blast, and a wave of fire
    /// growing out of it (`Game::fire_cannon`, `Game::blast`). Built with a
    /// cannon, and iron ingots.
    CannonTower,
    /// The magic buildings (the owner, 2026-12-01; `config::MAGIC`,
    /// `dokumentation/magic-plan.md`), the player's to place. A crystal
    /// mine: a quarry on a crystal vein (`world::ORE_CRYSTAL`) as a sulphur
    /// quarry is on its pit, which blasts the crystals out with black powder
    /// - a barrel for each batch.
    CrystalMine,
    /// The mushroom farm (the owner, 2026-12-02): a dark log shed where
    /// mushrooms are grown on wood all year, winter too, its log stack and
    /// a rack of mushroom logs out beside it.
    MushroomFarm,
    /// The stone circle: a ring of standing stones with runes cut in them
    /// and painted red, an altar stone in the middle, where its keepers
    /// infuse a crystal and a stone into a rune stone. By night the runes glow.
    StoneCircle,
    /// The mage tower: a round tower of stone, as the cannon tower, with
    /// five rune stones standing round it as its corners and a red crystal
    /// on its top; set onto a wall as a tower is. Its mage casts chain
    /// lightning from its rune stones (`Game::cast`).
    MageTower,
    /// The thunder mortar, the top weapon: a squat iron mortar in a round
    /// emplacement of stone, behind the wall - never on it - lobbing thunder
    /// shells over it (`Game::fire_mortar`, `Game::thunder_blast`). Built
    /// with two cannons and five rune stones.
    ThunderMortar,
    /// The mason's (the owner, 2026-12-03): a lodge, and beside it
    /// an open yard of building materials with its two horse carts. Its
    /// masons mend and build (`sim::mason`).
    Mason,
    /// A stack of goods on the ground where the player pulled a building
    /// down (`Game::salvage`): what it was built of, three quarters, and
    /// all it held. Never stamped on the map - walked over, built over -
    /// drawn by `render::stacks_pass`; the haulers carry it off and it is
    /// gone once empty.
    Stack,
    /// A yard (the owner, 2026-12-03): a large yard (`StorageYard`), half
    /// the size and holding half as much.
    Yard,
    /// The traps (the owner, 2026-12-04; `sim::trap`), which the dead do not
    /// see. Stakes: a band of them laid as a moat is, that slows and wounds
    /// whoever of the dead goes through.
    Stakes,
    /// A powder mine: a barrel of black powder in the ground, which goes off
    /// under the dead and is dug in anew once they have gone.
    PowderMine,
}

/// NONE, for a field saved before it was kept.
pub(super) fn no_building() -> u16 {
    NONE
}

/// What a store does with one kind of goods, besides taking what is handed
/// in. `Auto` is the player's default: the store works out which of the
/// other three it is from what stands around it (`Game::plan_flows`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Flow {
    #[default]
    Auto,
    /// Gather it here: haulers bring it from stores that keep or empty it.
    Pull,
    /// Send it away: haulers carry it off to a store nearer those who use it.
    Empty,
    /// Neither: it stays where it was handed in.
    Keep,
}

impl Flow {
    pub fn name(self) -> &'static str {
        ["AUTO", "PULL", "EMPTY", "KEEP"][self as usize]
    }
}

/// How many kinds of building there are.
pub const KINDS: usize = 75;
/// The goods a building may be built of (`Kind::build_costs`).
pub const BUILD_GOODS: usize = 8;

/// What a planner's build area is weighted by (`Building::zone`, after its
/// size; `Kind::zone`): the homes and what serves them, the farmland and
/// the food trades, the workshops and mines, and the stores. Anything else
/// goes anywhere within the area.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone {
    Homes,
    Farmland,
    Workshops,
    Stores,
}
pub const ZONES: usize = 4;
pub const ZONE_NAMES: [&str; ZONES] = ["HOMES", "FARMLAND", "WORKSHOPS", "STORES"];

/// A planner's sliders as they start: the whole build area, every zone at
/// full weight.
pub fn full_zone() -> [u8; 1 + ZONES] {
    [100; 1 + ZONES]
}

/// A paving yard's stone a day as it starts (`Building::road_stone`).
pub fn road_stone() -> u8 {
    ROAD_BUDGET
}

#[derive(Clone, Copy)]
pub enum Shape {
    /// Half width (along u) and half depth (along v).
    Rect(f32, f32),
    /// Radius.
    Disc(f32),
    /// A regular octagon, its faces this far from its middle (the
    /// ballista's tower, since 2026-11-30): four faces square to u and v,
    /// four on the diagonals.
    Oct(f32),
}

/// One piece of a footprint, centred at local (u, v).
#[derive(Clone, Copy)]
pub struct Part {
    pub u: f32,
    pub v: f32,
    pub shape: Shape,
}

impl Part {
    /// Does the piece, grown by `margin`, hold the local point?
    #[inline]
    pub fn holds(&self, u: f32, v: f32, margin: f32) -> bool {
        let (du, dv) = (u - self.u, v - self.v);
        match self.shape {
            Shape::Rect(hw, hd) => du.abs() <= hw + margin && dv.abs() <= hd + margin,
            Shape::Disc(r) => r + margin > 0.0 && du * du + dv * dv <= (r + margin) * (r + margin),
            Shape::Oct(a) => {
                let a = a + margin;
                a > 0.0 && du.abs() <= a && dv.abs() <= a && du.abs() + dv.abs() <= a * std::f32::consts::SQRT_2
            }
        }
    }
}

/// How far a footprint reaches from its middle.
fn reach(parts: &[Part]) -> f32 {
    let one = |p: &Part| match p.shape {
        Shape::Rect(hw, hd) => ((p.u.abs() + hw).powi(2) + (p.v.abs() + hd).powi(2)).sqrt(),
        Shape::Disc(r) => (p.u * p.u + p.v * p.v).sqrt() + r,
        // (To a corner: the face's distance over cos 22.5 degrees.)
        Shape::Oct(a) => (p.u * p.u + p.v * p.v).sqrt() + a * 1.0824,
    };
    parts.iter().map(one).fold(0.0, f32::max)
}

const fn rect(u: f32, v: f32, hw: f32, hd: f32) -> Part {
    Part { u, v, shape: Shape::Rect(hw, hd) }
}

const fn disc(u: f32, v: f32, r: f32) -> Part {
    Part { u, v, shape: Shape::Disc(r) }
}

const fn oct(u: f32, v: f32, a: f32) -> Part {
    Part { u, v, shape: Shape::Oct(a) }
}

// Every kind is drawn at twice the old scale, on the way to a world at twice
// the scale (dokumentation/roadmap.md).
const TOWN_HALL: [Part; 2] = [rect(0.0, 0.0, 10.5, 20.5), rect(0.0, 0.0, 28.5, 12.5)];
const HOUSE: [Part; 1] = [rect(0.0, 0.0, 9.5, 9.5)];
// Two storeys of stone and timber, as wide as two cottages.
/// Two cottages' plots side by side, wall to wall (since 2026-11-21, when
/// two cottages in a row came to be joined into one; before, 45 x 24): 39
/// wide since 2026-11-23, the two cottages and the pixel between them (42
/// before, when they stood two apart).
const TOWN_HOUSE: [Part; 1] = [rect(0.0, 0.0, 19.5, 9.5)];
const FARM: [Part; 3] = FARM_LAYOUTS[FARM_LAYOUT as usize];
/// The one way a farm stands since 2026-11-25 (the owner): its silo at its
/// side, its shed behind the barn (`Game::fit_layout`).
pub const FARM_LAYOUT: u8 = 2;
/// A farm's layouts (`Pose::span`): the barn, then its silo and its shed.
/// Until 2026-11-25 each was set where there was room - the silo at one side
/// or behind, the shed at the other side or behind; the others are kept for
/// the farms standing in saves from before.
pub const FARM_LAYOUTS: [[Part; 3]; 6] = [
    [rect(0.0, 0.0, 14.5, 8.5), disc(21.0, -2.0, 7.0), rect(-20.0, 1.0, 5.5, 4.5)],
    [rect(0.0, 0.0, 14.5, 8.5), disc(-21.0, -2.0, 7.0), rect(20.0, 1.0, 5.5, 4.5)],
    [rect(0.0, 0.0, 14.5, 8.5), disc(21.0, -2.0, 7.0), rect(0.0, -13.0, 6.5, 4.5)],
    [rect(0.0, 0.0, 14.5, 8.5), disc(-21.0, -2.0, 7.0), rect(0.0, -13.0, 6.5, 4.5)],
    [rect(0.0, 0.0, 14.5, 8.5), disc(10.5, -15.5, 7.0), rect(-20.0, 1.0, 5.5, 4.5)],
    [rect(0.0, 0.0, 14.5, 8.5), disc(-10.5, -15.5, 7.0), rect(20.0, 1.0, 5.5, 4.5)],
];
const FIRE_PIT: [Part; 1] = [disc(0.0, 0.0, 7.0)];
// A round stone watchtower.
// A stable; its fenced pen behind is one of its yard things.
// Where a mine's horse gin stands, in its own coordinates (the pen before it,
// 12 further toward the front), and a stable's pen: its middle, its radius
// and the hay bales set out in it.
pub const GIN: (f32, f32) = (-31.0, 2.0);

/// What a worker does at a work spot (the renderer shows it as an act).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Labour {
    /// Taking a bar from the rack, or hanging up what was made.
    Fetch,
    /// Working the forge's bellows.
    Pump,
    /// At the anvil.
    Hammer,
    /// Holding the hot work in the trough.
    Quench,
    /// At the grindstone.
    Grind,
    /// Sawing a log on the sawhorse, or planing at the bench.
    Saw,
    /// Stirring a vat or a pit.
    Stir,
    /// Scraping a hide on the beam.
    Scrape,
    /// Fletching an arrow at the bench.
    Whittle,
    /// Indoors, out of sight (the miller at the stones).
    Inside,
    /// The peel at the oven's mouth: loaves in, loaves out.
    Peel,
    /// Kneading dough at the table.
    Knead,
    /// Pitching hay with a fork.
    Pitch,
    /// Grooming a horse: short strokes of the brush.
    Groom,
    /// Tipping an ore cart into the yard.
    Tip,
    /// Breaking stone with a pick.
    Pick,
    /// Winding a derrick's windlass.
    Winch,
}

/// A work spot: where to stand and where to look, in the work yard's own
/// terms (from its middle); and, at the anvil, where the second smith stands.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub stand: (f32, f32),
    pub look: (f32, f32),
    pub labour: Labour,
    pub striker: Option<(f32, f32)>,
}

const fn spot(stand: (f32, f32), look: (f32, f32), labour: Labour) -> Spot {
    Spot { stand, look, labour, striker: None }
}

/// A smith's round of the work yard: a bar from the rack, to the forge's
/// bellows, to the anvil (the striker opposite), to the trough, and the
/// tool hung on the rack. Each leg is a straight walk on open ground.
pub const FORGE_SPOTS: [Spot; 4] = [
    spot((-3.0, 2.0), (-3.0, 4.0), Labour::Fetch),
    spot((0.0, -4.0), (0.0, -7.0), Labour::Pump),
    Spot { stand: (0.0, -2.0), look: (-0.5, 0.0), labour: Labour::Hammer, striker: Some((2.0, -1.0)) },
    spot((2.0, 2.0), (4.0, 2.0), Labour::Quench),
];
/// The weaponsmith's: a turn at the grindstone between the forge and the anvil.
pub const ARMS_SPOTS: [Spot; 5] = [
    spot((-3.0, 2.0), (-3.0, 4.0), Labour::Fetch),
    spot((0.0, -4.0), (0.0, -7.0), Labour::Pump),
    spot((-4.0, -1.0), (-4.0, -4.0), Labour::Grind),
    Spot { stand: (0.0, -2.0), look: (-0.5, 0.0), labour: Labour::Hammer, striker: Some((2.0, -1.0)) },
    spot((2.0, 2.0), (4.0, 2.0), Labour::Quench),
];
/// The smelter's: ore from the heap, the bellows, coal from its heap, the
/// bellows again.
pub const SMELTER_SPOTS: [Spot; 4] = [
    spot((-2.0, 2.0), (-4.5, 3.5), Labour::Fetch),
    spot((0.0, -3.0), (0.0, -6.0), Labour::Pump),
    spot((2.0, -1.0), (4.5, -2.5), Labour::Fetch),
    spot((0.0, -3.0), (0.0, -6.0), Labour::Pump),
];
/// The carpenter's: the log on the sawhorse, the plane at the bench, the
/// hammer at the cart.
pub const CARPENTER_SPOTS: [Spot; 3] = [
    spot((-1.0, -1.0), (-1.0, -3.0), Labour::Saw),
    spot((-4.0, 1.0), (-4.0, 3.0), Labour::Saw),
    spot((1.0, 0.0), (3.0, 3.0), Labour::Hammer),
];
/// The miller's: a sack of grain from the bay, in at the door to the
/// stones, and out with the flour to the bay.
pub const MILL_SPOTS: [Spot; 3] = [spot((1.0, 1.5), (1.0, 3.0), Labour::Fetch), spot((16.0, 1.5), (16.0, -1.0), Labour::Inside), spot((-1.0, 1.5), (-1.0, 3.0), Labour::Fetch)];
/// The brewer's: a barrel by the door and one from the store, then the vats
/// stirred from their far side, and back down to the store.
pub const BREWERY_SPOTS: [Spot; 6] = [
    spot((-7.0, 11.0), (-9.0, 11.0), Labour::Fetch),
    spot((6.5, 11.0), (8.0, 12.0), Labour::Fetch),
    spot((5.5, 5.0), (-2.0, 5.0), Labour::Stir),
    spot((6.5, -7.0), (-2.0, -7.0), Labour::Stir),
    spot((5.5, 5.0), (-2.0, 5.0), Labour::Stir),
    spot((6.5, 11.0), (8.0, 12.0), Labour::Fetch),
];
/// The arrowsmith's: shafts from the drying racks, fletched at the bench.
pub const ARROW_SPOTS: [Spot; 3] = [spot((-1.0, -3.0), (-1.0, -6.0), Labour::Fetch), spot((-1.0, 1.0), (-3.0, 1.0), Labour::Whittle), spot((-1.0, 3.5), (-3.0, 3.5), Labour::Whittle)];
/// A miner's: down the shaft (out of sight), the ore cart pushed along the
/// track and tipped into the ore yard, down again, and a turn with the pick
/// at the spoil heap.
pub const MINE_SPOTS: [Spot; 4] = [
    spot((0.0, 10.5), (0.0, 8.0), Labour::Inside),
    spot((-6.0, 13.5), (-8.5, 14.5), Labour::Tip),
    spot((0.0, 10.5), (0.0, 8.0), Labour::Inside),
    spot((8.0, 14.5), (7.5, 12.0), Labour::Pick),
];
/// A stone quarry's (the owner, 2026-12-06: "have npc work on fixed
/// sites"): each quarryman keeps one place all day (`Kind::fixed_places`),
/// by their place among their workmates. Two cut at the faces - on the pit's
/// floor and on its ledge - one winds the derrick's windlass, one dresses
/// blocks at the banker stone by the yard; upgraded, two more cut, a second
/// dresses and one stands at the lip by the derrick.
pub const QUARRY_SPOTS: [Spot; 8] = [
    spot((-1.5, -1.5), (-1.5, -4.0), Labour::Pick),
    spot((14.0, 7.5), (14.0, 5.5), Labour::Winch),
    spot((-4.5, 12.5), (-6.5, 12.5), Labour::Hammer),
    spot((5.5, -3.0), (7.5, -3.0), Labour::Pick),
    spot((-5.5, 2.0), (-7.5, 2.0), Labour::Pick),
    spot((-4.5, 15.5), (-6.5, 15.5), Labour::Hammer),
    spot((1.0, 1.5), (1.0, 4.0), Labour::Pick),
    spot((10.5, -1.0), (6.0, -1.0), Labour::Fetch),
];
/// A stone quarry's derrick: its mast at the pit's side, its boom out over
/// the pit to where a block hangs, two timber legs back from the mast, and
/// the windlass beside it.
pub const DERRICK_MAST: (f32, f32) = (12.0, 2.0);
pub const DERRICK_TIP: (f32, f32) = (2.5, -0.5);
pub const DERRICK_LEGS: [(f32, f32); 2] = [(19.0, -2.5), (19.0, 6.5)];
/// The banker stones the dressers work at, before the yard.
pub const BANKERS: [(f32, f32); 2] = [(-7.0, 12.0), (-7.0, 15.0)];
/// A sulphur quarrier's: down into the pit at the hoist (out of sight), a
/// load tipped into the yard, down again, and a turn with the pick at the
/// spoil heap.
pub const SULPHUR_SPOTS: [Spot; 4] = [
    spot((0.0, 15.5), (0.0, 12.0), Labour::Inside),
    spot((-9.0, 16.0), (-11.0, 16.0), Labour::Tip),
    spot((0.0, 15.5), (0.0, 12.0), Labour::Inside),
    spot((8.0, 18.0), (7.5, 15.5), Labour::Pick),
];

/// The breeder's: hay from the stack before the stable, round by the gate
/// in the pen's fence to a bale (the fork), a horse groomed, and back out
/// for water at the trough.
pub const STABLE_SPOTS: [Spot; 4] = [
    spot((5.5, 12.0), (5.5, 9.5), Labour::Fetch),
    spot((-5.5, -17.0), (-3.5, -19.5), Labour::Pitch),
    spot((-6.0, -27.0), (-3.5, -27.0), Labour::Groom),
    spot((-7.5, 12.0), (-7.5, 9.5), Labour::Fetch),
];

/// What a pile of stock you can see counts (`Pose::piles`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Count {
    /// What it has been brought to work on.
    Input,
    /// What it has made and nobody has carried away yet.
    Stored,
    /// One good it holds.
    Goods(Cargo),
    /// How full it is, of everything it keeps.
    Fill,
    /// What it has made this year (a dock's catch, on its drying racks).
    Made,
    /// The foods the town holds most of, one of each (a market stall's
    /// counter, while its keeper is there).
    Wares,
}

/// A pile of stock you can see, render only: a block of `cols` x `rows`
/// cells from `at` (the back left one) in its work floor's own terms (or,
/// without a floor, its own), one cell for every `per` units counted, each
/// drawn as `cargo` looks.
#[derive(Clone, Copy, Debug)]
pub struct Pile {
    pub at: (f32, f32),
    pub cols: u8,
    pub rows: u8,
    pub count: Count,
    pub per: u32,
    pub cargo: Cargo,
}

const fn pile(at: (f32, f32), cols: u8, rows: u8, count: Count, per: u32, cargo: Cargo) -> Pile {
    Pile { at, cols, rows, count, per, cargo }
}

/// The mill's bay: grain sacks waiting, flour sacks made, side by side.
const MILL_PILES: [Pile; 2] = [pile((-4.0, -2.0), 4, 2, Count::Input, 1, Cargo::Grain), pile((1.0, -2.0), 4, 2, Count::Stored, 1, Cargo::Flour)];
/// The bakery's: loaves on the cooling rack, flour sacks by the oven.
const BAKERY_PILES: [Pile; 2] = [pile((-2.0, 4.0), 6, 2, Count::Stored, 1, Cargo::Bread), pile((-5.0, -4.0), 2, 2, Count::Input, 2, Cargo::Flour)];
/// The mushroom farm's: the wood it grows on, stacked, and baskets of
/// forage picked.
const MUSHROOM_PILES: [Pile; 2] = [pile((-6.0, 4.0), 5, 2, Count::Input, 1, Cargo::Wood), pile((1.0, 4.0), 5, 2, Count::Stored, 2, Cargo::Food)];
/// The brewery's barrel store: empty barrels waiting, full ones made.
const BREWERY_PILES: [Pile; 2] = [pile((7.0, 8.0), 2, 2, Count::Goods(Cargo::Barrels), 1, Cargo::Barrels), pile((7.0, 11.0), 2, 2, Count::Stored, 1, Cargo::Ale)];
const BREWERY3_PILES: [Pile; 2] = [pile((7.0, 10.5), 2, 2, Count::Goods(Cargo::Barrels), 1, Cargo::Barrels), pile((7.0, 13.5), 2, 2, Count::Stored, 1, Cargo::Ale)];
/// The smithy's rack: bars of iron to work, tools made.
const FORGE_PILES: [Pile; 2] = [pile((-5.0, 4.0), 5, 1, Count::Input, 2, Cargo::Iron), pile((-5.0, 3.0), 5, 1, Count::Stored, 1, Cargo::Tools)];
/// The smelter's: ingots stacked by the slag.
const SMELTER_PILES: [Pile; 1] = [pile((3.0, 4.0), 3, 2, Count::Stored, 1, Cargo::Iron)];
/// A dock's drying racks before the hut, as full as the year's catch.
const DOCK_PILES: [Pile; 1] = [pile((-8.0, 9.0), 5, 2, Count::Made, 20, Cargo::Fish)];
/// The logistics center's hay for its horses, in a corner of the cart yard.
const LOGISTICS_PILES: [Pile; 1] = [pile((40.0, -10.0), 4, 3, Count::Goods(Cargo::Hay), 5, Cargo::Hay)];
/// A market stall's counter.
const MARKET_PILES: [Pile; 1] = [pile((-3.0, 5.0), 6, 1, Count::Wares, 1, Cargo::Food)];
/// A warehouse's crates before the door, as full as it is.
const WAREHOUSE_PILES: [Pile; 1] = [pile((-7.0, 13.0), 6, 2, Count::Fill, 1, Cargo::Food)];

/// The brewer's with three vats.
pub const BREWERY3_SPOTS: [Spot; 8] = [
    spot((-7.0, 13.5), (-9.0, 13.5), Labour::Fetch),
    spot((6.5, 13.5), (8.0, 14.5), Labour::Fetch),
    spot((5.0, 7.5), (-2.0, 7.5), Labour::Stir),
    spot((5.0, -1.5), (-2.0, -1.5), Labour::Stir),
    spot((5.5, -11.0), (-2.0, -11.0), Labour::Stir),
    spot((5.0, -1.5), (-2.0, -1.5), Labour::Stir),
    spot((5.0, 7.5), (-2.0, 7.5), Labour::Stir),
    spot((6.5, 13.5), (8.0, 14.5), Labour::Fetch),
];
/// The mushroom grower's: in at the shed's door to the beds (out of
/// sight), a log from the stack, and the caps picked at the racks.
pub const MUSHROOM_SPOTS: [Spot; 4] = [
    spot((-17.5, 9.0), (-17.5, 7.0), Labour::Inside),
    spot((-4.0, 2.5), (-4.0, 4.5), Labour::Fetch),
    spot((-3.0, 1.5), (-3.0, -0.5), Labour::Fetch),
    spot((3.0, 1.5), (3.0, -0.5), Labour::Fetch),
];
/// The baker's: loaves set on the rack, wood from the pile into the oven,
/// the peel at its mouth, the dough kneaded at the table, the peel again.
pub const BAKERY_SPOTS: [Spot; 5] = [
    spot((0.0, 2.5), (0.0, 4.5), Labour::Fetch),
    spot((2.5, -4.0), (5.0, -4.0), Labour::Fetch),
    spot((0.0, -3.0), (0.0, -7.0), Labour::Peel),
    spot((2.5, -0.5), (5.0, -0.5), Labour::Knead),
    spot((0.0, -3.0), (0.0, -7.0), Labour::Peel),
];
/// The leatherworker's: leather from the rack, cut at the table, then sewn
/// at the bench - for two shares of the round, the longest part.
pub const LEATHER_SPOTS: [Spot; 4] = [
    spot((-2.0, -3.0), (-2.0, -6.0), Labour::Fetch),
    spot((0.0, -2.0), (3.0, -2.0), Labour::Knead),
    spot((-3.0, 0.0), (-3.0, 2.0), Labour::Whittle),
    spot((-3.0, 0.0), (-3.0, 2.0), Labour::Whittle),
];
/// The tanners': a hide from the pile, into the lime vat, the hair scraped
/// off on the beam, into one tan vat and the other, stirring, and the
/// leather stacked - along the open side of the vats.
pub const TANNERY_SPOTS: [Spot; 6] = [
    spot((3.5, -12.5), (5.0, -14.5), Labour::Fetch),
    spot((3.0, -10.5), (-3.0, -10.5), Labour::Stir),
    spot((3.5, -6.5), (6.5, -5.0), Labour::Scrape),
    spot((3.0, 0.0), (-3.0, 0.0), Labour::Stir),
    spot((3.0, 10.5), (-3.0, 10.5), Labour::Stir),
    spot((3.5, 12.5), (5.0, 14.5), Labour::Fetch),
];
/// The tannery's stock: hides waiting by the lime vat, the leather made by
/// the last vat, and the wood for the bark between.
const TANNERY_PILES: [Pile; 3] = [
    pile((3.0, -15.0), 5, 2, Count::Input, 1, Cargo::Hides),
    pile((3.0, 14.0), 5, 2, Count::Stored, 2, Cargo::Leather),
    pile((6.0, 5.0), 2, 2, Count::Goods(Cargo::Wood), 1, Cargo::Wood),
];
/// Where the hay bales in a horse farm's pen are set out from (`BALES`).
pub const STABLE_PEN: (f32, f32) = (0.0, -33.0);
/// A horse farm's pen: behind the stable and the barn, as wide as both.
pub const STABLE_PEN_BOX: PenBox = PenBox { u: (-13.0, 29.0), v: (-53.0, -9.0), gate: (-20.0, -10.0), lane_to: 14.0 };
pub const BALES: [(f32, f32); 4] = [(-10.0, -3.0), (8.0, -9.0), (3.0, 10.0), (-4.0, 13.0)];
// The stable, and its barn for the hay beside it.
const STABLE: [Part; 2] = [rect(0.0, 0.0, 12.0, 8.0), rect(21.0, -3.0, 7.5, 10.5)];
// A brewhouse with two round copper vats beside it.
// The vats stand on a work floor, which reaches out before the brewhouse.
const BREWERY: [Part; 4] = [rect(0.0, 0.0, 12.5, 10.0), disc(19.0, -3.0, 6.0), disc(19.0, 9.0, 5.0), rect(21.0, 4.0, 9.5, 13.0)];
// Or three vats in a row on a longer floor (the floor last: `Pose::floor_part`).
const BREWERY_3: [Part; 5] = [rect(0.0, 0.0, 12.5, 10.0), disc(19.0, -5.0, 4.5), disc(19.0, 4.5, 4.5), disc(19.0, 13.5, 4.0), rect(21.0, 6.0, 9.5, 15.0)];
// A deck of planks, its length along v: from bank to bank, the door at one
// end. BRIDGE_HALF_WIDE either side of its middle: 17 px across (25 for
// the afternoon of 2026-12-06, the owner's "grand and big"; then "make the
// thinner like 30% thinner", 17 the nearest - a deck is a middle row and as
// many either side). A save's bridges laid wider are laid anew (`save`).
pub const BRIDGE_HALF_WIDE: f32 = 8.5;
/// The most BRIDGE_HALF_WIDE has been (2026-12-06), for a save's bridges.
pub const BRIDGE_WIDEST: f32 = 12.5;
/// Beyond its rails, BRIDGE_OUT more each side: its piers' heads in the
/// water beside it, every BRIDGE_PIERS px along, and at its ends a tall post
/// either side with a lantern (the owner's "grand", 2026-12-06).
pub const BRIDGE_OUT: f32 = 2.0;
const BRIDGE_PIERS: f32 = 20.0;
/// A lantern's place on a bridge's end post: how far out from its middle,
/// how far in from its end.
const BRIDGE_LANTERN: (f32, f32) = (BRIDGE_HALF_WIDE + 0.5, 1.0);
/// A bridge's style once it is of stone (`Game::upgraded`; a wooden one's is
/// 0 or 1, as any building's, and goes by nothing).
pub const STONE_BRIDGE: u8 = 7;
const BRIDGE: [Part; 1] = [rect(0.0, 0.0, BRIDGE_HALF_WIDE + BRIDGE_OUT, 30.0)];
/// Bridges come in every half-length from BRIDGE_SHORTEST to BRIDGE_LONGEST
/// (30 till 2026-12-06: BRIDGE_WATER_MOST of water and onto both banks).
pub const BRIDGE_SHORTEST: u8 = 8;
pub const BRIDGE_LONGEST: u8 = 90;
const _: () = assert!(BRIDGE_LONGEST as f32 * 2.0 >= BRIDGE_WATER_MOST + 2.0 * BRIDGE_ONTO_LAND as f32 + 2.0);
static BRIDGES: [[Part; 1]; (BRIDGE_LONGEST - BRIDGE_SHORTEST + 1) as usize] = {
    let mut all = [BRIDGE; (BRIDGE_LONGEST - BRIDGE_SHORTEST + 1) as usize];
    let mut i = 0;
    while i < all.len() {
        all[i] = [rect(0.0, 0.0, BRIDGE_HALF_WIDE + BRIDGE_OUT, (BRIDGE_SHORTEST as usize + i) as f32)];
        i += 1;
    }
    all
};
// A cabin, and beside it the cutting line, where the trees are cut to
// length, under a long roof.
const WOODCUTTER: [Part; 2] = [rect(0.0, 0.0, 8.5, 6.5), rect(-15.0, 0.0, 3.5, 11.5)];
// A round hut, with a tent pitched beside it.
const FORAGER: [Part; 2] = [disc(0.0, 0.0, 9.0), rect(14.0, 1.0, 4.5, 6.5)];
// A hay cutter's: a shingled shed, and beside it a round stack of hay.
const HAY_CUTTER: [Part; 2] = [rect(0.0, 0.0, 6.5, 5.0), disc(12.0, 0.5, 5.0)];
// A hunter's lodge: a log cabin under shingles, and beside it a frame of
// hides stretched to dry.
const HUNTER: [Part; 2] = [rect(0.0, 0.0, 8.5, 6.5), rect(-14.5, 0.5, 4.5, 6.0)];
// The shaft house, the ore yard behind it, the headframe tower over the
// shaft with its winding wheel, and a tool shed at the other side.
// The ore yard (the second part) at one side of the front, before the tool shed.
const MINE: [Part; 4] = [rect(0.0, 0.0, 8.5, 8.5), rect(-14.0, 15.0, 6.5, 4.5), disc(15.0, 2.0, 6.0), rect(-15.0, 2.0, 4.5, 6.5)];
/// An upgraded mine's footprint: two more sheds behind it, either side
/// (`Pose::span` MINE_SHEDS).
const MINE_UPGRADED: [Part; 6] = [MINE[0], MINE[1], MINE[2], MINE[3], rect(-15.0, -13.0, 4.5, 6.5), rect(15.0, -13.0, 4.5, 6.5)];
/// A mine's `span` once its upgrade's sheds stand.
pub const MINE_SHEDS: u8 = 1;
/// A mine's track, from its shaft door to its ore yard (drawn only).
pub const MINE_TRACK: [(f32, f32); 2] = [(0.0, 9.5), (-7.0, 14.0)];
/// A sulphur quarry (the owner, 2026-11-30: "make it a quary and auto lock
/// it to the round hole, make that part of the design, support buildigns
/// around"): its pit in the middle - set on a sulphur pit's middle, so it
/// turns round the hole - the hoist over the pit's front lip, the sulphur
/// yard at its front corner, the miners' hut and the tool shed at one side,
/// the horse gin and its pen at the other (`Kind::gin`).
const SULPHUR_QUARRY: [Part; 4] = [disc(0.0, 0.0, SULPHUR_PIT), rect(-17.0, 16.0, 6.5, 4.5), rect(-21.0, -1.0, 5.5, 6.5), rect(-20.0, -14.0, 4.5, 3.5)];
/// Upgraded: two more sheds behind the pit.
const SULPHUR_QUARRY_UPGRADED: [Part; 6] = [SULPHUR_QUARRY[0], SULPHUR_QUARRY[1], SULPHUR_QUARRY[2], SULPHUR_QUARRY[3], rect(-7.5, -20.0, 4.5, 4.5), rect(7.5, -20.0, 4.5, 4.5)];
/// A sulphur quarry's track, from the hoist to its yard.
pub const SULPHUR_TRACK: [(f32, f32); 2] = [(-1.0, 14.5), (-10.0, 15.5)];
/// Where a sulphur quarry's horse gin stands: on the side away from the hut.
pub const SULPHUR_GIN: (f32, f32) = (32.0, 2.0);
const WAREHOUSE: [Part; 1] = [rect(0.0, 0.0, 18.5, 10.5)];
/// An alehouse: one hall, the same in every shape, on a town house's plot
/// (`Pose::span` picks the shape): with a round stone tower at a back corner;
/// with a gabled wing running back at one side; or with a plank lean-to at
/// one side and a kitchen behind. Before it, one row of four tables
/// (ALEHOUSE_TABLES, ALEHOUSE_ROW out from the front) and a lantern at each
/// front corner (ALEHOUSE_LANTERNS, out from the front); along its free
/// side - the one its tower, wing or lean-to is not on - two more tables
/// and two more lanterns (ALEHOUSE_SIDE_TABLES, ALEHOUSE_SIDE_LANTERNS, as
/// on its +u side: since 2026-12-02, the owner's - 24 seats, not 16, "2
/// sides of the buildign can be tables"). `Pose::alehouse_yard` lays them
/// out for a shape.
const ALEHOUSE_TOWER: [Part; 2] = [rect(0.0, 0.0, 11.5, 8.5), disc(-15.0, -4.0, 7.5)];
const ALEHOUSE_WING: [Part; 2] = [rect(0.0, 0.0, 11.5, 8.5), rect(16.0, -4.5, 5.0, 12.5)];
const ALEHOUSE_KITCHEN: [Part; 3] = [rect(0.0, 0.0, 11.5, 8.5), rect(-15.5, 1.0, 4.5, 7.0), rect(3.0, -12.5, 6.5, 4.5)];
pub const ALEHOUSE_TABLES: [f32; 4] = [-11.0, -6.0, 2.0, 7.0];
pub const ALEHOUSE_ROW: f32 = 1.0;
pub const ALEHOUSE_LANTERNS: [(f32, f32); 2] = [(-13.5, 1.0), (13.5, 1.0)];
pub const ALEHOUSE_SIDE_TABLES: [(f32, f32); 2] = [(15.0, -7.0), (15.0, 0.0)];
pub const ALEHOUSE_SIDE_LANTERNS: [(f32, f32); 2] = [(21.0, -10.0), (21.0, -2.0)];
/// How far an alehouse's ground reaches from its middle, its yard's far
/// corners with it (`Pose::reach_all`).
const ALEHOUSE_REACH: f32 = 28.0;

// behind the other, the hitching yard between them.
// A round tower, and its sails: seen from above, a long bar across the back.
// A round tower with a shed beside it; its sails are drawn turning.
// Before the shed, the sack bay.
const MILL: [Part; 3] = [disc(0.0, 0.0, 10.0), rect(-16.0, 2.0, 4.5, 6.0), rect(-16.0, 11.0, 4.5, 2.5)];
// A house with a round oven behind it.
// The oven beside the bakehouse, a work floor before its mouth.
const BAKERY: [Part; 3] = [rect(0.0, 0.0, 10.5, 8.5), disc(18.0, -3.0, 6.5), rect(18.0, 9.0, 6.5, 5.5)];
/// A mushroom farm (the owner, 2026-12-02): a low log shed under thatch,
/// dark inside, where the mushrooms are grown on wood; beside it a yard of
/// trodden earth with two racks of mushroom logs, the logs it grows on
/// stacked and the baskets of what was picked.
const MUSHROOM_FARM: [Part; 2] = [rect(0.0, 0.0, 9.5, 7.5), rect(17.5, 0.0, 7.5, 7.5)];
// A market stall: one, minded by one; the villagers set them up in pairs,
// side by side.
const MARKET: [Part; 1] = [rect(0.0, 0.0, 6.0, 4.5)];
// A fishery: a hut on the bank, a landing of planks behind it toward the
// water, and a short pier out from it. Its deck along the water's edge is
// laid to the bank when it is finished (`Pose::shore_deck`).
// (Its pier 8 px past the landing since 2026-11-20 - 16 before; long piers sat badly in rivers.)
const DOCK: [Part; 3] = [rect(0.0, 0.0, 8.5, 6.5), rect(0.0, -9.5, 2.5, 3.0), rect(0.0, -16.5, 2.5, 4.0)];
// Or with a smokehouse on the bank beside the hut, where it stands on dry
// ground.
const DOCK_SMOKE: [Part; 4] = [DOCK[0], DOCK[1], DOCK[2], rect(SMOKEHOUSE.0, SMOKEHOUSE.1, 4.0, 4.0)];
/// Where a dock's smokehouse is, in its own terms.
const SMOKEHOUSE: (f32, f32) = (16.5, 1.0);
// A workshop with a square forge at its side.
// The workshop, its forge at the side, and the work yard before the forge
// (`FORGE_SPOTS`).
const SMITHY: [Part; 3] = [rect(0.0, 0.0, 10.5, 8.5), rect(17.0, 0.0, 6.0, 6.0), rect(17.0, 12.0, 6.5, 6.0)];
// Or its work yard beyond the forge, turned a quarter round (`Pose::yard_turned`).
const SMITHY_BEYOND: [Part; 3] = [rect(0.0, 0.0, 10.5, 8.5), rect(17.0, 0.0, 6.0, 6.0), rect(30.5, 0.0, 6.0, 6.5)];
// A smelter: a workshop, and the round stone furnace at its side.
// (And before the furnace its work floor, as a smithy's.)
const SMELTER: [Part; 3] = [rect(0.0, 0.0, 9.5, 7.5), disc(15.5, 0.0, 6.0), rect(15.5, 11.5, 6.5, 5.5)];
// A charcoal burner's camp: a square tent, and behind it the kiln - a wide
// circle of bare earth where the wood is stacked and burned.
const CHARCOAL_BURNER: [Part; 2] = [rect(0.0, 0.0, 5.5, 5.5), disc(0.0, -17.0, 10.0)];
// An open yard of trodden earth within a low rail, its gate in front.
const STORAGE_YARD: [Part; 1] = [rect(0.0, 0.0, 12.5, 8.5)];
// The same, one row of squares deep.
const YARD: [Part; 1] = [rect(0.0, 0.0, 12.5, 4.5)];
// The fire brigade: the cart house, and at its side the round cistern the
// water cart is filled from. (The cart stands before the cistern while it
// is home: drawn by `render`, not part of the footprint.)
const FIRE_BRIGADE: [Part; 2] = [rect(0.0, 0.0, 8.5, 6.5), disc(-14.5, 0.0, 5.0)];
// The town planner: a square office, and out of the middle of its back wall
// a round room (`PLANNER_BAY`: half of it within the walls, half beyond).
const TOWN_PLANNER: [Part; 2] = [rect(0.0, 0.0, 9.5, 9.5), disc(0.0, PLANNER_BAY.0, PLANNER_BAY.1)];
// The paving yard: a tool shed, and behind it a railed yard of setts.
const PAVING_YARD: [Part; 2] = [rect(0.0, 0.0, 8.5, 6.0), rect(0.0, -15.0, 11.5, 8.5)];
/// A town planner's round room: how far behind the middle, and its radius.
const PLANNER_BAY: (f32, f32) = (-9.5, 6.5);
// A mason's: the lodge, and at its side the yard - the materials stacked at
// the back of it, the two horse carts in front of them.
const MASON: [Part; 2] = [rect(0.0, 0.0, 9.5, 7.5), rect(MASON_YARD_U, 0.0, 12.5, 12.5)];
/// The middle of a mason's yard, and where its horse carts stand there: a row each.
pub const MASON_YARD_U: f32 = 22.0;
pub const MASON_CARTS: [f32; crate::config::MASON_HORSES as usize] = [3.0, 9.0];
/// The wood, stone, bricks and iron ingots in a mason's yard.
const MASON_PILES: [Pile; 4] = [
    pile((11.0, -10.0), 5, 2, Count::Goods(Cargo::Wood), 5, Cargo::Wood),
    pile((18.0, -10.0), 5, 4, Count::Goods(Cargo::Stone), 5, Cargo::Stone),
    pile((25.0, -10.0), 5, 2, Count::Goods(Cargo::RoofTiles), 5, Cargo::RoofTiles),
    pile((31.0, -10.0), 2, 2, Count::Goods(Cargo::Iron), 5, Cargo::Iron),
];
// The trading post: a planked shed.
// A logistics center: a long cart shed open to the yard, its barn of a
// stable behind, and at its side the cart yard - open ground where the horse
// carts stand with their horses; the hitching rail before it is one of its
// yard things.
const LOGISTICS: [Part; 3] = [rect(0.0, 0.0, 16.5, 8.5), rect(0.0, -15.0, 12.5, 6.5), rect(31.0, 0.0, 13.5, 12.5)];
/// Where a logistics center's horse carts stand in its cart yard, in its
/// own terms: three rows across it, the horse ahead.
pub const CART_YARD_ROWS: [f32; 3] = [-8.0, 0.0, 8.0];
pub const CART_YARD_U: f32 = 31.0;
/// Where a logistics center's horses stand at the rail, along its front (u),
/// and how far out (v, past the front).
pub const RAIL_SPOTS: [f32; 8] = [-15.5, -12.0, -8.5, -5.0, 5.0, 8.5, 12.0, 15.5];
pub const RAIL_OUT: f32 = 9.0;
// A carpenter's workshop under planks, with an open lean-to for the sawing.
// Before the lean-to, the work floor: the sawhorse, a bench, the cart being built.
const CARPENTER: [Part; 3] = [rect(0.0, 0.0, 11.5, 8.5), rect(-18.0, -1.0, 6.5, 7.5), rect(-18.0, 12.0, 6.5, 5.5)];
/// The workshops that fetch their own (`Kind::fetches`).
pub const FETCHERS: [Kind; 20] = [
    Kind::Mill, Kind::Bakery, Kind::MushroomFarm, Kind::Smithy, Kind::Smelter, Kind::Spinner, Kind::Weaver, Kind::Tannery, Kind::TileKiln, Kind::Leatherworker, Kind::Brewery, Kind::Carpenter, Kind::Weaponsmith, Kind::Arrowsmith, Kind::Woodwright, Kind::PowderMaker, Kind::CannonMaker, Kind::BombForge, Kind::StoneCircle, Kind::CrystalMine,
];

// The stone circle (magic, `config::MAGIC`): a ring of trodden earth
// CIRCLE_R across the middle, eight standing stones round it with the gap
// of the way in at its front, and the altar stone in the middle
// (`Pose::circle`); its keepers' round, carving at a stone and at the
// altar, by turns. 48 px across since 2026-12-01 (the owner: "make
// the stones larger, even the site can be alot larger"; 30 till then).
pub const CIRCLE_R: f32 = 24.0;
const STONE_CIRCLE: [Part; 1] = [disc(0.0, 0.0, CIRCLE_R)];
/// A hewn slab of stone, set upright: its middle; the way its long side
/// runs (a unit); half its length and depth; how much is knocked off its
/// corners; its rune (`RUNES`).
struct Slab {
    at: (f32, f32),
    along: (f32, f32),
    half: (f32, f32),
    corner: f32,
    rune: usize,
}

const fn slab(at: (f32, f32), along: (f32, f32), long: f32, deep: f32, corner: f32, rune: usize) -> Slab {
    Slab { at, along, half: (long, deep), corner, rune }
}

impl Slab {
    fn holds(&self, u: f32, v: f32) -> bool {
        let (du, dv) = (u - self.at.0, v - self.at.1);
        let a = (du * self.along.0 + dv * self.along.1).abs();
        let b = (dv * self.along.0 - du * self.along.1).abs();
        a <= self.half.0 && b <= self.half.1 && a + b <= self.half.0 + self.half.1 - self.corner
    }
}

/// The standing stones, on a ring about 19 px out, every eighth of a turn
/// from a sixteenth past the front (none in the way in): about 7 px long
/// and 6 deep each, set along the ring, each a little turned, its own
/// size and its own rune.
const CIRCLE_STONES: [Slab; 8] = [
    slab((7.23, 17.46), (0.879, -0.477), 3.9, 3.0, 1.4, 0),
    slab((17.00, 7.04), (0.446, -0.895), 3.5, 2.8, 1.8, 1),
    slab((17.28, -7.16), (-0.431, -0.903), 4.1, 3.1, 1.2, 2),
    slab((7.27, -17.55), (-0.870, -0.492), 3.6, 2.9, 1.6, 3),
    slab((-7.00, -16.91), (-0.887, 0.462), 4.0, 3.0, 1.5, 4),
    slab((-17.37, -7.19), (-0.431, 0.903), 3.7, 3.2, 1.9, 5),
    slab((-17.09, 7.08), (0.508, 0.862), 3.8, 2.9, 1.3, 6),
    slab((-7.23, 17.46), (0.887, 0.462), 3.6, 3.0, 1.7, 7),
];
/// The altar: a flat slab across the middle, 10 px by 6.
const ALTAR: Slab = slab((0.0, 0.0), (1.0, 0.0), 5.0, 3.0, 1.6, 0);
/// The runes cut in the standing stones, 3 px by 5, a row each, the left
/// pixel the high bit: algiz, raido, gebo, berkano, othala, thurisaz,
/// fehu, eihwaz.
const RUNES: [[u8; 5]; 8] = [
    [0b101, 0b101, 0b010, 0b010, 0b010],
    [0b110, 0b101, 0b110, 0b101, 0b101],
    [0b101, 0b101, 0b010, 0b101, 0b101],
    [0b110, 0b101, 0b110, 0b101, 0b110],
    [0b010, 0b101, 0b010, 0b101, 0b101],
    [0b100, 0b110, 0b101, 0b110, 0b100],
    [0b101, 0b110, 0b101, 0b110, 0b100],
    [0b110, 0b010, 0b010, 0b010, 0b011],
];
pub const CIRCLE_SPOTS: [Spot; 4] = [
    spot((13.1, 5.4), (17.0, 7.0), Labour::Hammer),
    spot((0.0, 5.0), (0.0, 0.0), Labour::Stir),
    spot((-13.1, -5.4), (-17.4, -7.2), Labour::Hammer),
    spot((0.0, -5.0), (0.0, 0.0), Labour::Stir),
];

// The black powder buildings (`config::BLACK_POWDER`). A powder maker's: a
// stone house, and at its side the round trough of its edge-runner mill.
const POWDER_MAKER: [Part; 2] = [rect(0.0, 0.0, 9.5, 7.5), disc(14.5, 0.0, 5.0)];
// A cannon maker's: the foundry, its round furnace at one side, and at the
// other a small railed yard where the cast cannons wait.
const CANNON_MAKER: [Part; 3] = [rect(0.0, 0.0, 12.5, 8.5), disc(-18.0, 0.0, 5.5), rect(18.5, 0.0, 6.0, 8.5)];
// A bomb forge: a forge under shingles, its hearth at the side.
const BOMB_FORGE: [Part; 2] = [rect(0.0, 0.0, 10.5, 7.5), rect(15.5, 0.0, 5.0, 5.0)];
// An explosive storage: a stone shed and a railed yard beside it, 24 x 18
// px together - twice an arrow supply each way.
const EXPLOSIVE_STORAGE: [Part; 2] = [rect(0.0, 0.0, 6.0, 9.0), rect(12.0, 0.0, 6.0, 9.0)];
/// The cannons cast, waiting in the cannon maker's yard; the barrels of
/// powder and the fire shells an explosive storage holds, in its yard.
const CANNON_PILES: [Pile; 1] = [pile((16.0, 3.0), 3, 2, Count::Stored, 1, Cargo::Cannons)];
const EXPLOSIVE_PILES: [Pile; 2] = [pile((8.0, -7.0), 5, 2, Count::Goods(Cargo::Powder), 2, Cargo::Powder), pile((8.0, 1.0), 5, 4, Count::Goods(Cargo::FireShells), 5, Cargo::FireShells)];
// A weaponsmith's: a forge-workshop with its hearth at the side.
const WEAPONSMITH: [Part; 3] = [rect(0.0, 0.0, 11.5, 8.5), rect(18.0, 0.0, 6.0, 6.0), rect(18.0, 12.0, 6.5, 6.0)];
// An arrowsmith's: a thatched workshop, and a lean-to where the shafts dry.
const ARROWSMITH: [Part; 2] = [rect(0.0, 0.0, 10.5, 7.5), rect(-16.5, -1.0, 5.5, 6.5)];
// The armory: a strong stone house.
const ARMORY: [Part; 1] = [rect(0.0, 0.0, 14.5, 10.5)];
// A camp's kitchen tent: a long tent of canvas over the stores, the pot
// hung before its open end.
const FIELD_CAMP: [Part; 1] = [rect(0.0, 0.0, 6.5, 4.5)];
// A soldiers' tent for four, its door toward the camp fire.
const TENT: [Part; 1] = [rect(0.0, 0.0, 3.5, 4.0)];
// A camp fire: a ring of stones.
const CAMP_FIRE: [Part; 1] = [disc(0.0, 0.0, 2.5)];
// A camp's wood pile: one square of stacked firewood.
const WOOD_PILE: [Part; 1] = [rect(0.0, 0.0, 3.5, 3.5)];
// A hall of stone with a tower of its own, where the war is planned.
// An arrow supply: a covered box of arrows, as big as a market stall.
const ARROW_SUPPLY: [Part; 1] = [rect(0.0, 0.0, 6.0, 4.5)];
// A leatherworker's: a workshop, and a frame where hides are stretched.
// Before the frame, the work floor: two tanning pits and the scraping beam.
// The tannery: a long plank shed; on the work floor six barrels in three
// pairs - lime water (white), then red and brown tan liquor
// (`TANNERY_BARRELS`); and across the shed a frame of hides stretched to dry.
const TANNERY: [Part; 3] = [rect(0.0, 0.0, 10.5, 7.5), rect(-15.5, 0.0, 4.5, 6.5), rect(20.0, 1.0, 9.0, 16.5)];
/// The tannery's barrels on its work floor, in the floor's own terms, and
/// what each holds: a pair of each, in the order the hides go through them.
const TANNERY_BARRELS: [((f32, f32), u8); 6] =
    [((-5.5, -10.5), M_LIME), ((-0.5, -10.5), M_LIME), ((-5.5, 0.0), M_BANNER), ((-0.5, 0.0), M_BANNER), ((-5.5, 10.5), M_RUST + 1), ((-0.5, 10.5), M_RUST + 1)];
/// A sheep farm's shearing shed, and the fold beside it.
const SHEEP_FARM: [Part; 2] = [rect(0.0, 0.0, 10.0, 7.0), rect(17.5, -2.0, 6.0, 8.0)];
/// Where a sheep farm's hay rack and a pig farm's trough are set out from,
/// inside the pen's gate.
pub const SHEEP_PEN: (f32, f32) = (0.0, -30.0);
/// A sheep or pig farm's pen: behind the shed and the fold, as wide as both.
pub const SHEEP_PEN_BOX: PenBox = PenBox { u: (-11.0, 24.0), v: (-48.0, -8.0), gate: (-18.0, -9.0), lane_to: 13.0 };

/// An animal farm's pen (square since 2026-11-22, the owner's, filling up
/// to the farm's buildings; round before), in the farm's own terms: a box
/// across `u`, from its far end to its near side against the back of the
/// buildings along `v`, the far corners rounded (PEN_CORNER). Its gate is
/// in the side at the shed's end (low u), open between `gate`; the lane
/// along that side of the shed, out to PEN_LANE and from the gate up to
/// `lane_to` before the door, is the way in, kept clear like the pen.
#[derive(Clone, Copy, Debug)]
pub struct PenBox {
    pub u: (f32, f32),
    pub v: (f32, f32),
    pub gate: (f32, f32),
    pub lane_to: f32,
}

impl PenBox {
    /// Is (u, v) inside, grown by `m` (shrunk where it is less than 0)?
    pub fn holds(&self, u: f32, v: f32, m: f32) -> bool {
        let (u0, u1, v0, v1) = (self.u.0 - m, self.u.1 + m, self.v.0 - m, self.v.1 + m);
        if u < u0 || u > u1 || v < v0 || v > v1 {
            return false;
        }
        let r = (PEN_CORNER + m).max(0.0);
        let cu = if u < u0 + r { u0 + r } else if u > u1 - r { u1 - r } else { return true };
        let (du, dv) = (u - cu, v - (v0 + r));
        dv >= 0.0 || du * du + dv * dv <= r * r
    }

    /// Is (u, v) in the lane beside it, the way in?
    pub fn lane(&self, u: f32, v: f32) -> bool {
        u >= self.u.0 - PEN_LANE && u < self.u.0 && v >= self.gate.0 - 1.0 && v <= self.lane_to
    }

    /// Calls `put(u, v, material)` round its fence, half a pixel apart:
    /// open at the gate, a post either side of it.
    fn fence(&self, put: &mut impl FnMut(f32, f32, u8)) {
        let ((u0, u1), (v0, v1), r) = (self.u, self.v, PEN_CORNER);
        let run = |a: f32, b: f32| (0..=((b - a) * 2.0) as u32).map(move |k| a + k as f32 * 0.5);
        for u in run(u0, u1) {
            put(u, v1, C_FENCE);
        }
        for u in run(u0 + r, u1 - r) {
            put(u, v0, C_FENCE);
        }
        for v in run(v0 + r, v1) {
            put(u1, v, C_FENCE);
            let (g0, g1) = self.gate;
            if v < g0 - 1.0 || v > g1 + 1.0 {
                put(u0, v, C_FENCE);
            } else if v <= g0 || v >= g1 {
                put(u0, v, M_FRAME);
            }
        }
        // The far corners, stepped both ways so none is left open.
        for t in run(0.0, r) {
            let s = (r * r - t * t).sqrt();
            for (du, dv) in [(t, s), (s, t)] {
                put(u0 + r - du, v0 + r - dv, C_FENCE);
                put(u1 - r + du, v0 + r - dv, C_FENCE);
            }
        }
    }
}
/// How round an animal farm's pen's far corners are, and how wide the lane
/// kept clear beside it.
pub const PEN_CORNER: f32 = 10.0;
pub const PEN_LANE: f32 = 6.0;
/// The shepherd's round: hay from the fold to the rack inside the pen's
/// gate, a sheep tended out in the pen, water from the trough.
pub const SHEEP_SPOTS: [Spot; 3] = [
    spot((-5.5, -15.0), (-3.5, -17.5), Labour::Pitch),
    spot((-6.0, -26.0), (-3.5, -26.0), Labour::Groom),
    spot((5.5, 10.0), (5.5, 7.5), Labour::Fetch),
];
/// A weaver's cottage, and the lean-to at its side where the loom stands.
const WEAVER: [Part; 2] = [rect(0.0, 0.0, 9.5, 7.0), rect(15.0, 0.0, 5.5, 6.0)];
/// A spinner's: a cottage, a little smaller than the weaver's, and the
/// lean-to at its side where the wheel stands.
const SPINNER: [Part; 2] = [rect(0.0, 0.0, 8.5, 6.5), rect(13.5, 0.0, 5.0, 5.5)];
/// A clay pit: two work sheds side by side - tools, and the clay cut to
/// blocks - and the square pit behind them (square since 2026-11-20, round
/// with one shed before).
const CLAY_PIT: [Part; 3] = [rect(-8.0, 0.0, 5.5, 4.5), rect(8.0, 0.0, 5.5, 4.5), rect(0.0, -17.0, 11.0, 10.0)];
/// The clay diggers at the pit's sides, cutting into it; and at the sheds'
/// doors, stacking what was cut.
pub const CLAY_SPOTS: [Spot; 4] = [
    spot((-13.0, -17.0), (-9.0, -17.0), Labour::Pitch),
    spot((13.0, -17.0), (9.0, -17.0), Labour::Pitch),
    spot((-8.0, 6.5), (-8.0, 4.5), Labour::Fetch),
    spot((8.0, 6.5), (8.0, 4.5), Labour::Fetch),
];
/// A tile kiln's workshop, its round kiln at one side and the racks where
/// the tiles dry at the other.
const TILE_KILN: [Part; 3] = [rect(0.0, 0.0, 8.5, 6.5), disc(17.0, -1.0, 7.0), rect(-15.0, 0.0, 4.5, 6.5)];
const LEATHERWORKER: [Part; 3] = [rect(0.0, 0.0, 10.5, 7.5), rect(16.5, 0.0, 5.0, 6.5), rect(16.5, 12.5, 6.5, 5.5)];
// A length of palisade, as deep as a market stall is wide - a walkway along
// the top - and a gate, the same.
// A wall's or moat's section has its own pixels along its line (`wall.rs`);
// this rectangle round it is only for coarse things: its reach, culling,
// the ground rebuilt round it.
const WALL: [Part; 1] = [rect(0.0, 0.0, WALL_SECTION * 0.75, WALL_WIDTH / 2.0 + 6.0)];
const POWDER_MINE: [Part; 1] = [disc(0.0, 0.0, 2.5)];
const MOAT: [Part; 1] = [rect(0.0, 0.0, WALL_SECTION * 0.75, MOAT_DEPTH / 2.0 + 6.0)];
// Wall stairs: a flight's ground, along the wall and out from its inner face
// (its pixels are its own: `wall::Piece`).
const RAMPART: [Part; 1] = [rect(0.0, 0.0, FLIGHT_LEN / 2.0, FLIGHT_DEPTH / 2.0)];
// A gatehouse set into a wall: GATEHOUSE_LEN along it, standing proud of
// both faces; a corner stone at each corner, further out still.
const GATE_U: f32 = GATEHOUSE_LEN / 2.0;
const GATE_V: f32 = WALL_WIDTH / 2.0 + 4.0;
const GATEHOUSE: [Part; 5] = [
    rect(0.0, 0.0, GATE_U, GATE_V),
    rect(GATE_U, GATE_V, GATE_CORNER / 2.0, GATE_CORNER / 2.0),
    rect(-GATE_U, GATE_V, GATE_CORNER / 2.0, GATE_CORNER / 2.0),
    rect(GATE_U, -GATE_V, GATE_CORNER / 2.0, GATE_CORNER / 2.0),
    rect(-GATE_U, -GATE_V, GATE_CORNER / 2.0, GATE_CORNER / 2.0),
];
// A wooden tower: a platform on posts, standing well proud of the wall on
// every side; a square bastion of logs at each corner and a box at the
// middle of each edge but the door's, further out still.
const TOWER: [Part; 8] = [
    rect(0.0, 0.0, 11.0, 11.0),
    rect(11.5, 11.5, 3.0, 3.0),
    rect(-11.5, 11.5, 3.0, 3.0),
    rect(11.5, -11.5, 3.0, 3.0),
    rect(-11.5, -11.5, 3.0, 3.0),
    rect(0.0, -12.5, 3.0, 2.0),
    rect(12.5, 0.0, 2.0, 3.0),
    rect(-12.5, 0.0, 2.0, 3.0),
];
// A ballista's tower (the owner, 2026-11-30): an octagon of stone, 25 px
// across its faces - a tower's square platform and its bastions till then.
const BALLISTA: [Part; 1] = [oct(0.0, 0.0, 12.5)];
// A cannon tower: round, of stone, as broad as a wooden tower's platform
// and its bastions.
const CANNON_TOWER: [Part; 1] = [disc(0.0, 0.0, 13.0)];
// A stack of goods on the ground (`Kind::Stack`): no more than its middle.
const STACK: [Part; 1] = [disc(0.0, 0.0, STACK_R)];
// A thunder mortar: a round emplacement of stone, as broad as a cannon
// tower, low, the mortar in its middle.
const THUNDER_MORTAR: [Part; 1] = [disc(0.0, 0.0, 13.0)];
// A mage tower: round, as a cannon tower (the owner, 2026-12-01: "the tower
// can aslo be round like cannon"), a little narrower, and its five rune
// stones as its corners, round it every fifth of a turn - none before its
// door.
const MAGE_TOWER: [Part; 6] = [
    disc(0.0, 0.0, 11.5),
    disc(7.9, 10.9, 2.5),
    disc(12.8, -4.2, 2.5),
    disc(0.0, -13.5, 2.5),
    disc(-12.8, -4.2, 2.5),
    disc(-7.9, 10.9, 2.5),
];
const BARRACKS: [Part; 2] = [rect(0.0, 0.0, 18.5, 9.5), rect(0.0, -19.5, 15.5, 9.0)];
// The training ground: one fenced square of trodden earth (`TRAIN_SLOTS`).
const TRAINING_GROUND: [Part; 1] = [rect(0.0, 0.0, 22.5, 22.5)];
/// Where the `k`th soldier on a training ground drills, in its local
/// coordinates: in rows of eight, 5 px apart across and 4 deep, the first
/// row nearest the pells at its back, the last by the gate - TRAIN_PLACES
/// of them.
pub fn train_slot(k: usize) -> (f32, f32) {
    (-17.5 + (k % 8) as f32 * 5.0, -10.0 + (k / 8) as f32 * 4.0)
}
/// The row of pells - straw-bound posts to cut at - across its back, one
/// before each file, faced from the rows.
pub const PELLS_V: f32 = -15.0;
/// Where a dock's pier ends, in local coordinates: this must be over water.
const PIER_TIP: (f32, f32) = (0.0, -19.0);

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::TownHall => "TOWN HALL",
            Kind::House => "HOUSE",
            Kind::TownHouse => "TOWN HOUSE",
            Kind::Farm => "FARM",
            Kind::FirePit => "FIRE PIT",
            Kind::Woodcutter => "FORESTER",
            Kind::Forager => "FORAGER",
            Kind::Hunter => "HUNTER'S LODGE",
            Kind::Tannery => "TANNERY",
            Kind::Ballista => "BALLISTA",
            Kind::Mine => "STONE QUARRY",
            Kind::CoalMine => "COAL MINE",
            Kind::IronMine => "IRON MINE",
            Kind::SulphurMine => "SULPHUR QUARRY",
            Kind::PowderMaker => "BLACK POWDER MAKER",
            Kind::CannonMaker => "CANNON MAKER",
            Kind::BombForge => "BOMB FORGE",
            Kind::ExplosiveStorage => "EXPLOSIVE STORAGE",
            Kind::CannonTower => "CANNON TOWER",
            Kind::CrystalMine => "CRYSTAL MINE",
            Kind::MushroomFarm => "MUSHROOM FARM",
            Kind::StoneCircle => "STONE CIRCLE",
            Kind::MageTower => "MAGE TOWER",
            Kind::ThunderMortar => "THUNDER MORTAR",
            Kind::Stack => "STACK",
            Kind::Warehouse => "BARN",
            Kind::Alehouse => "ALEHOUSE",
            Kind::FireBrigade => "FIRE BRIGADE",
            Kind::TownPlanner => "TOWN PLANNER",
            Kind::Mill => "WINDMILL",
            Kind::Bakery => "BAKERY",
            Kind::Market => "MARKET",
            Kind::Dock => "FISHERY",
            Kind::Smithy => "SMITHY",
            Kind::Bridge => "BRIDGE",
            Kind::Brewery => "BREWERY",
            Kind::Stable => "HORSE FARM",
            Kind::StorageYard => "LARGE YARD",
            Kind::Yard => "YARD",
            Kind::Tent => "TENT",
            Kind::CampFire => "CAMP FIRE",
            Kind::WoodPile => "WOOD PILE",
            Kind::Smelter => "SMELTER",
            Kind::CharcoalBurner => "CHARCOAL BURNER",
            Kind::Carpenter => "CARPENTER",
            Kind::Logistics => "HAULER",
            Kind::Weaponsmith => "WEAPONSMITH",
            Kind::Arrowsmith => "FLETCHER",
            Kind::Woodwright => "WOODWRIGHT",
            Kind::TrainingGround => "TRAINING GROUND",
            Kind::PavingYard => "PAVING YARD",
            Kind::Mason => "MASON",
            Kind::Rampart => "WALL STAIRS",
            Kind::Armory => "ARMORY",
            Kind::ArrowSupply => "ARROW SUPPLY",
            Kind::Leatherworker => "LEATHERWORKER",
            Kind::Garrison => "GARRISON",
            Kind::StoneWall => "STONE WALL",
            Kind::Weaver => "WEAVER",
            Kind::Spinner => "SPINNER",
            Kind::ClayPit => "CLAY PIT",
            Kind::TileKiln => "BRICK KILN",
            Kind::HayCutter => "HAY CUTTER",
            Kind::SheepFarm => "SHEEP FARM",
            Kind::PigFarm => "PIG FARM",
            Kind::Gate => "GATEHOUSE",
            Kind::Tower => "TOWER",
            Kind::Moat => "MOAT",
            Kind::Stakes => "STAKES",
            Kind::PowderMine => "POWDER MINE",
            Kind::FieldCamp => "KITCHEN TENT",
        }
    }

    /// The footprint: one or more parts in local coordinates (u along the
    /// front, v toward the door), the first being the main body with the door
    /// in its front edge. Square houses; a barn with a round silo; a hunter's
    /// cabin with a drying shed; a woodcutter's hut with a log stack behind
    /// it; mines with a yard of storage slots; a long warehouse; and a
    /// cross-shaped town hall.
    pub fn parts(self) -> &'static [Part] {
        match self {
            Kind::TownHall => &TOWN_HALL,
            Kind::House => &HOUSE,
            Kind::TownHouse => &TOWN_HOUSE,
            Kind::Farm => &FARM,
            Kind::FirePit => &FIRE_PIT,
            Kind::Woodcutter => &WOODCUTTER,
            Kind::Forager => &FORAGER,
            Kind::Hunter => &HUNTER,
            Kind::Tannery => &TANNERY,
            // (A ballista stands on a tower's structure: the owner, 2026-11-22.)
            Kind::Ballista => &BALLISTA,
            Kind::Mine | Kind::CoalMine | Kind::IronMine => &MINE,
            Kind::SulphurMine | Kind::CrystalMine => &SULPHUR_QUARRY,
            Kind::MushroomFarm => &MUSHROOM_FARM,
            Kind::StoneCircle => &STONE_CIRCLE,
            Kind::MageTower => &MAGE_TOWER,
            Kind::ThunderMortar => &THUNDER_MORTAR,
            Kind::Stack => &STACK,
            Kind::PowderMaker => &POWDER_MAKER,
            Kind::CannonMaker => &CANNON_MAKER,
            Kind::BombForge => &BOMB_FORGE,
            Kind::ExplosiveStorage => &EXPLOSIVE_STORAGE,
            Kind::CannonTower => &CANNON_TOWER,
            Kind::Warehouse => &WAREHOUSE,
            Kind::Alehouse => &ALEHOUSE_TOWER,
            Kind::FireBrigade => &FIRE_BRIGADE,
            Kind::TownPlanner => &TOWN_PLANNER,
            Kind::Mill => &MILL,
            Kind::Bakery => &BAKERY,
            Kind::Market => &MARKET,
            Kind::Dock => &DOCK,
            Kind::Smithy => &SMITHY,
            Kind::Bridge => &BRIDGE,
            Kind::Brewery => &BREWERY,
            Kind::Stable => &STABLE,
            Kind::StorageYard => &STORAGE_YARD,
            Kind::Yard => &YARD,
            Kind::Tent => &TENT,
            Kind::CampFire => &CAMP_FIRE,
            Kind::WoodPile => &WOOD_PILE,
            Kind::Smelter => &SMELTER,
            Kind::CharcoalBurner => &CHARCOAL_BURNER,
            Kind::Carpenter | Kind::Woodwright => &CARPENTER,
            Kind::Logistics => &LOGISTICS,
            Kind::Weaponsmith => &WEAPONSMITH,
            Kind::Arrowsmith => &ARROWSMITH,
            Kind::Armory => &ARMORY,
            Kind::ArrowSupply => &ARROW_SUPPLY,
            Kind::Garrison => &BARRACKS,
            Kind::Leatherworker => &LEATHERWORKER,
            Kind::StoneWall => &WALL,
            Kind::Weaver => &WEAVER,
            Kind::Spinner => &SPINNER,
            Kind::ClayPit => &CLAY_PIT,
            Kind::TileKiln => &TILE_KILN,
            Kind::HayCutter => &HAY_CUTTER,
            Kind::SheepFarm | Kind::PigFarm => &SHEEP_FARM,
            Kind::Gate => &GATEHOUSE,
            Kind::Tower => &TOWER,
            Kind::FieldCamp => &FIELD_CAMP,
            Kind::Moat | Kind::Stakes => &MOAT,
            Kind::PowderMine => &POWDER_MINE,
            Kind::TrainingGround => &TRAINING_GROUND,
            Kind::PavingYard => &PAVING_YARD,
            Kind::Mason => &MASON,
            Kind::Rampart => &RAMPART,
        }
    }

    /// How far the front edge, where the door is, lies from the centre.
    pub fn front(self) -> f32 {
        match self.parts()[0].shape {
            Shape::Rect(_, hd) => hd,
            Shape::Disc(r) | Shape::Oct(r) => r,
        }
    }

    /// Radius of a circle around the centre that holds the whole footprint.
    /// How far it reaches from its middle - in its largest layout.
    pub fn radius(self) -> f32 {
        (0..self.layouts()).map(|k| reach(Pose { mirror: false, span: k, kind: self, x: 0.0, y: 0.0, dx: 1.0, dy: 0.0 }.parts())).fold(0.0, f32::max)
    }

    /// Which of a planner's zones it counts as, if any (`Game::zoned`).
    pub fn zone(self) -> Option<Zone> {
        match self {
            k if k.is_home() => Some(Zone::Homes),
            Kind::FirePit | Kind::Market | Kind::Alehouse | Kind::FireBrigade => Some(Zone::Homes),
            Kind::Farm | Kind::Forager | Kind::Hunter | Kind::Dock | Kind::HayCutter | Kind::SheepFarm | Kind::PigFarm | Kind::Stable | Kind::Mill | Kind::Bakery | Kind::Brewery | Kind::MushroomFarm => Some(Zone::Farmland),
            Kind::Woodcutter | Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::Smelter | Kind::CharcoalBurner | Kind::ClayPit | Kind::TileKiln | Kind::Smithy | Kind::Carpenter | Kind::Woodwright | Kind::PavingYard | Kind::Mason | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Leatherworker | Kind::Tannery | Kind::Weaver | Kind::Spinner | Kind::Logistics | Kind::PowderMaker | Kind::CannonMaker | Kind::BombForge | Kind::CrystalMine => Some(Zone::Workshops),
            Kind::Warehouse | Kind::StorageYard | Kind::Yard | Kind::Armory | Kind::ExplosiveStorage => Some(Zone::Stores),
            _ => None,
        }
    }

    /// An alehouse: where villagers drink of an evening (a tavern too, and
    /// travellers lodged at both, till 2026-12-02).
    pub fn is_inn(self) -> bool {
        self == Kind::Alehouse
    }

    /// Keeps ground clear beyond its footprint (`Pose::owns`).
    pub fn keeps_ground(self) -> bool {
        matches!(self, Kind::Alehouse | Kind::SheepFarm | Kind::PigFarm | Kind::Stable)
    }

    /// How many layouts it has to choose from (`Pose::span`, `Game::fit_layout`).
    pub fn layouts(self) -> u8 {
        match self {
            Kind::Farm => FARM_LAYOUTS.len() as u8,
            Kind::Brewery | Kind::Smithy | Kind::Dock => 2,
            Kind::Alehouse => 3,
            _ => 1,
        }
    }

    /// Where its smoke rises, in local coordinates, if it has a fire.
    pub fn chimney(self) -> Option<(f32, f32)> {
        match self {
            Kind::House => Some((5.0, -8.0)),
            Kind::TownHouse => Some((-15.0, -7.0)),
            Kind::TownHall => Some((-18.0, -6.0)),
            Kind::Alehouse => Some((-7.0, -5.0)),
            Kind::Bakery => Some((18.0, -3.0)),
            Kind::Smithy => Some((17.0, 0.0)),
            Kind::Smelter => Some((15.5, 0.0)),
            Kind::CharcoalBurner => Some((0.0, -17.0)),
            Kind::Weaponsmith => Some((18.0, 0.0)),
            Kind::Brewery => Some((-6.0, -4.0)),
            Kind::FirePit | Kind::CampFire => Some((0.0, 0.0)),
            _ => None,
        }
    }

    /// Ticks of labour it takes to build one. Homes and huts go up quickly;
    /// the trades' buildings, the stores and the bridges take a long time.
    pub fn build_work(self) -> u32 {
        match self {
            Kind::Ballista => 4800,
            Kind::TownHall => 7200,
            Kind::House => 4000,
            Kind::TownHouse => 8000,
            // (A camp's pieces are pitched by the soldiers in moments: `sim::camp`.)
            Kind::StoneWall => 7680,
            Kind::FirePit | Kind::StorageYard | Kind::ArrowSupply | Kind::FieldCamp | Kind::Tent | Kind::CampFire | Kind::WoodPile | Kind::Rampart | Kind::Stack => 1280,
            Kind::Yard | Kind::PowderMine => 640,
            Kind::Moat | Kind::Stakes => 1600,
            Kind::Gate => 2400,
            Kind::Woodcutter | Kind::Forager | Kind::Hunter | Kind::CharcoalBurner | Kind::HayCutter => 2880,
            Kind::Smelter => 9600,
            Kind::Alehouse | Kind::FireBrigade | Kind::TownPlanner | Kind::TrainingGround | Kind::PavingYard | Kind::StoneCircle | Kind::Mason => 6400,
            Kind::Warehouse | Kind::Mill => 12800,
            Kind::Farm | Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine | Kind::SheepFarm => 11200,
            Kind::PowderMaker | Kind::CannonMaker | Kind::BombForge | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar => 9600,
            Kind::ExplosiveStorage => 2560,
            Kind::PigFarm => 9600,
            Kind::MushroomFarm => 6400,
            Kind::Bakery | Kind::Smithy | Kind::Bridge | Kind::Brewery | Kind::Stable | Kind::Carpenter | Kind::Woodwright | Kind::Logistics | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Armory | Kind::Leatherworker | Kind::Tannery | Kind::Tower | Kind::Weaver | Kind::Spinner | Kind::TileKiln => 9600,
            Kind::Garrison => 12800,
            Kind::Dock => 8000,
            Kind::Market | Kind::ClayPit => 6400,
        }
    }

    /// Wood it takes to build one. The town hall is raised from what the first
    /// settlers bring, so it cannot be stopped by an empty woodpile. A forester
    /// waits for its wood like the rest; idle hands fell trees meanwhile.
    pub fn wood_cost(self) -> u32 {
        self.raised(self.base_wood())
    }

    /// A cost raised by COST_RAISE, rounded up to a multiple of 5 (the owner,
    /// 2026-12-01: no odd figures, and dearer) - but a house's and a wall
    /// section's as they were (the owner, 2026-11-26: "increase the
    /// material cost of buildings by 20-40%, houses should be 0% change").
    fn raised(self, cost: u32) -> u32 {
        // (Nor the training ground's: the owner's own figures, 2026-11-27.)
        // (Nor a gatehouse's, which is a part of the wall: 2026-11-29.)
        // (Nor the black powder buildings': the owner's own figures, 2026-11-30.)
        // (Nor the magic buildings', as theirs: 2026-12-01.)
        // (Nor a forester's or a stone quarry's: the owner's own figures, 2026-11-30.)
        // (Nor a mason's, the same: 2026-12-03.)
        if self.is_home() || self.black_powder() || self.magic() || matches!(self, Kind::StoneWall | Kind::Gate | Kind::Stakes | Kind::TrainingGround | Kind::Rampart | Kind::Woodcutter | Kind::Mine | Kind::Mason) { cost } else { ((cost as f32 * COST_RAISE / 5.0).ceil() as u32) * 5 }
    }

    fn base_wood(self) -> u32 {
        match self {
            // (Soldiers carry their own tents; a moat is only dug.)
            // (A fire pit is a ring of stones: the owner, 2026-11-27.)
            // (Wall stairs are of stone: `stone_cost`.)
            Kind::TownHall | Kind::FieldCamp | Kind::Moat | Kind::StoneWall | Kind::Rampart | Kind::Tent | Kind::CampFire | Kind::WoodPile | Kind::FirePit | Kind::Stack => 0,
            Kind::StorageYard | Kind::ArrowSupply => 8,
            Kind::Yard => 4,
            Kind::Stakes => STAKES_WOOD,
            // (A gatehouse is of stone, as its wall: `stone_cost`.)
            Kind::Gate => 0,
            Kind::Forager | Kind::Hunter | Kind::CharcoalBurner | Kind::ClayPit | Kind::HayCutter => 10,
            Kind::Smelter => 25,
            // (A forester's and a stone quarry's, as they are: `raised`.)
            Kind::Woodcutter => FORESTER_WOOD,
            Kind::Mine => QUARRY_WOOD,
            Kind::House | Kind::TownHouse | Kind::CoalMine | Kind::IronMine | Kind::Market | Kind::Dock | Kind::Alehouse | Kind::FireBrigade | Kind::TownPlanner => 20,
            Kind::Farm | Kind::Bakery | Kind::Smithy | Kind::Brewery | Kind::Stable | Kind::Carpenter | Kind::Woodwright | Kind::Leatherworker | Kind::Tannery | Kind::Weaver | Kind::Spinner | Kind::SheepFarm | Kind::PigFarm | Kind::TileKiln | Kind::MushroomFarm => 25,
            Kind::Warehouse | Kind::Mill | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Armory => 30,
            Kind::Garrison => 50,
            Kind::Logistics => 50,
            // (The least a bridge takes: `Pose::build_costs` by its length.)
            Kind::Bridge => 2 * BRIDGE_SHORTEST as u32 * BRIDGE_WOOD_A_PX,
            Kind::Tower => 60,
            Kind::Ballista => 30,
            Kind::TrainingGround => TRAIN_WOOD,
            Kind::PavingYard | Kind::Mason => 20,
            Kind::SulphurMine | Kind::PowderMaker | Kind::CannonMaker | Kind::BombForge | Kind::ExplosiveStorage | Kind::CannonTower | Kind::PowderMine => self.powder_cost()[0],
            Kind::CrystalMine | Kind::StoneCircle | Kind::MageTower | Kind::ThunderMortar => self.powder_cost()[0],
        }
    }

    /// Stone it takes to build one, besides the wood: a fire pit
    /// FIRE_PIT_STONE and no wood (the owner, 2026-11-27: "make firepit
    /// cost stone 5 instead of wood"), as it is.
    pub fn stone_cost(self) -> u32 {
        if self == Kind::FirePit {
            return FIRE_PIT_STONE;
        }
        // (A tower's and a ballista's, of stone since 2026-11-30: the
        // owner's figure, as it is.)
        if matches!(self, Kind::Tower | Kind::Ballista) {
            return TOWER_STONE;
        }
        // (A coal mine's: the owner's figure, 2026-11-30, as it is. An iron
        // mine is of bricks besides: `brick_cost`.)
        if self == Kind::CoalMine {
            return MINE_STONE;
        }
        // (An iron mine's and a smithy's: the owner's figures, 2026-12-01,
        // as they are.)
        if self == Kind::IronMine {
            return IRON_MINE_STONE;
        }
        if self == Kind::Smithy {
            return SMITH_STONE;
        }
        self.raised(match self {
            Kind::TownHouse | Kind::Armory | Kind::StoneWall => 20,
            // (Wall stairs: of stone since 2026-12-07, the owner's figure;
            // ramparts of 10 wood till then.)
            Kind::Rampart => WALL_STAIRS_STONE,
            // (A gatehouse: of stone since 2026-11-29, 15 wood till then.)
            Kind::Gate => 30,
            Kind::TrainingGround => TRAIN_STONE,
            Kind::Smelter | Kind::TileKiln => 15,
            Kind::PavingYard => 10,
            Kind::Mason => 25,
            k if k.black_powder() || k.magic() => k.powder_cost()[1],
            _ => 0,
        })
    }

    /// Bricks it takes to build one, besides the wood and stone: the
    /// smithy and smelter SMITH_BRICKS (the owner, 2026-11-25; the
    /// weaponsmith too till 2026-11-26, when it was opened from the start
    /// for the militia's wooden arms).
    pub fn brick_cost(self) -> u32 {
        // (An iron mine's, to slow it down: the owner's figure, 2026-11-30, as it is.)
        if self == Kind::IronMine {
            return IRON_MINE_BRICKS;
        }
        self.raised(match self {
            Kind::Smithy => SMITH_BRICKS,
            // (Twice the smithy's: the owner, 2026-11-26.)
            Kind::Smelter | Kind::Weaponsmith => ARMS_BRICKS,
            k if k.black_powder() || k.magic() => k.powder_cost()[2],
            _ => 0,
        })
    }

    /// Iron ingots it takes to build one, besides the rest (the owner,
    /// 2026-11-30: the sulphur mine and the cannon tower; a tower since
    /// 2026-12-01), as they are.
    pub fn iron_cost(self) -> u32 {
        match self {
            // (A tower's: the owner, 2026-12-01, as it is.)
            Kind::Tower => TOWER_IRON,
            Kind::Mason => MASON_IRON,
            _ => self.powder_cost()[3],
        }
    }

    /// Cannons it takes to build one: a cannon tower's, a thunder mortar's
    /// MORTAR_CANNONS.
    pub fn cannon_cost(self) -> u32 {
        match self {
            Kind::CannonTower => 1,
            Kind::ThunderMortar => MORTAR_CANNONS,
            _ => 0,
        }
    }

    /// A machine its crew works, standing at their places round it: a
    /// ballista, a cannon tower's cannon.
    pub fn gun(self) -> bool {
        matches!(self, Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar)
    }

    /// What a black powder or magic building is built of - wood, stone,
    /// bricks, iron ingots - as it is (`config`); nothing for any other kind.
    fn powder_cost(self) -> [u32; 4] {
        match self {
            Kind::SulphurMine => SULPHUR_MINE_COST,
            Kind::PowderMaker => POWDER_MAKER_COST,
            Kind::CannonMaker => CANNON_MAKER_COST,
            Kind::BombForge => BOMB_FORGE_COST,
            Kind::ExplosiveStorage => EXPLOSIVE_STORAGE_COST,
            Kind::CannonTower => CANNON_TOWER_COST,
            Kind::CrystalMine => CRYSTAL_MINE_COST,
            Kind::StoneCircle => STONE_CIRCLE_COST,
            Kind::MageTower => MAGE_TOWER_COST,
            Kind::ThunderMortar => THUNDER_MORTAR_COST,
            _ => [0; 4],
        }
    }

    /// One of the black powder feature's buildings (`config::BLACK_POWDER`;
    /// the owner, 2026-11-30): only the player places them, and only while
    /// it is on (`Game::locked`).
    pub fn black_powder(self) -> bool {
        matches!(self, Kind::SulphurMine | Kind::PowderMaker | Kind::CannonMaker | Kind::BombForge | Kind::ExplosiveStorage | Kind::CannonTower | Kind::PowderMine)
    }

    /// One of the magic buildings (`config::MAGIC`; the owner, 2026-12-01):
    /// only the player places them, and only while it is on.
    pub fn magic(self) -> bool {
        matches!(self, Kind::CrystalMine | Kind::StoneCircle | Kind::MageTower | Kind::ThunderMortar)
    }

    /// Whether this game has it: no black powder building with that switch
    /// off, nor a magic one with magic off.
    pub fn in_game(self) -> bool {
        (BLACK_POWDER || !self.black_powder()) && (MAGIC || !self.magic())
    }

    /// A quarry set on a pit node, its middle the pit (`Game::fit_pit`): a
    /// sulphur quarry, a crystal mine.
    pub fn pit_quarry(self) -> bool {
        matches!(self, Kind::SulphurMine | Kind::CrystalMine)
    }

    /// Does each of its workers keep one work spot all day, by their place
    /// among their workmates, rather than going round them all? A stone
    /// quarry's (`QUARRY_SPOTS`).
    pub fn fixed_places(self) -> bool {
        self == Kind::Mine
    }

    /// What it takes to build one, good by good: wood, stone, bricks, iron
    /// ingots, cannons, rune stones, crystals, black powder (BUILD_GOODS of them).
    pub fn build_costs(self) -> [(Cargo, u32); BUILD_GOODS] {
        [(Cargo::Wood, self.wood_cost()), (Cargo::Stone, self.stone_cost()), (Cargo::RoofTiles, self.brick_cost()), (Cargo::Iron, self.iron_cost()), (Cargo::Cannons, self.cannon_cost()), (Cargo::RuneStones, self.rune_cost()), (Cargo::Crystals, self.crystal_cost()), (Cargo::Powder, (self == Kind::PowderMine) as u32)]
    }

    /// Crystals it takes to build one: a stone circle's STONE_CIRCLE_CRYSTALS
    /// (the owner, 2026-12-02).
    pub fn crystal_cost(self) -> u32 {
        if self == Kind::StoneCircle { STONE_CIRCLE_CRYSTALS } else { 0 }
    }

    /// Rune stones it takes to build one: a mage tower's five, set in the
    /// stones round it (the owner, 2026-12-01).
    pub fn rune_cost(self) -> u32 {
        match self {
            Kind::MageTower => MAGE_TOWER_RUNES,
            Kind::ThunderMortar => MORTAR_RUNES,
            _ => 0,
        }
    }

    /// A wall, laid as a line (`sim::wall`).
    pub fn wall_line(self) -> bool {
        matches!(self, Kind::StoneWall)
    }

    /// A yard, of either size: open all round, crates in squares.
    pub fn is_yard(self) -> bool {
        matches!(self, Kind::StorageYard | Kind::Yard)
    }

    /// How many squares of crates a yard has.
    pub fn squares(self) -> usize {
        if self == Kind::Yard { YARD_SQUARES / 2 } else { YARD_SQUARES }
    }

    /// What a yard or a barn holds in all, one to an item, shared by every
    /// good it keeps (`Building::room`); None for any other store, whose
    /// goods each have room of their own.
    pub fn holds(self) -> Option<u32> {
        match self {
            Kind::StorageYard | Kind::Yard => Some(YARD_HOLDS * self.squares() as u32 / YARD_SQUARES as u32),
            Kind::Warehouse => Some(BARN_HOLDS),
            _ => None,
        }
    }

    /// A store whose goods the player ticks and sets targets for
    /// (`Building::barred`, `Building::targets`): a yard, a barn, and the
    /// soldiers' stores that are nobody's own kit (since 2026-12-03).
    pub fn has_targets(self) -> bool {
        self.holds().is_some() || matches!(self, Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage)
    }

    /// A home: a house, or a town house.
    pub fn is_home(self) -> bool {
        matches!(self, Kind::House | Kind::TownHouse)
    }

    /// How many a home sleeps, and how many of them may be grown.
    pub fn beds(self) -> (u8, u8) {
        match self {
            Kind::TownHouse => (TOWN_HOUSE_CAPACITY, TOWN_HOUSE_ADULTS),
            _ => (HOUSE_CAPACITY, HOUSE_ADULTS),
        }
    }

    /// How many villagers can work on one site at a time.
    pub fn max_builders(self) -> u8 {
        match self {
            Kind::TownHall => 6,
            Kind::Farm | Kind::Warehouse | Kind::Mill | Kind::Bridge => 4,
            Kind::FirePit => 2,
            _ => 3,
        }
    }

    /// How many villagers it employs once built. (The town hall keeps the
    /// night watch, as many as the village's size calls for; a market's
    /// stalls are minded by farm children.)
    pub fn jobs(self) -> u8 {
        match self {
            Kind::Farm => 4,
            Kind::Logistics => LOGISTICS_STAFF + LOGISTICS_TEMPS,
            Kind::Woodcutter => 4,
            Kind::Mason => MASONS,
            // (4 since 2026-11-24, the owner's; 3 before.)
            Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine => 4,
            Kind::CrystalMine => CRYSTAL_MINERS as u8,
            Kind::MushroomFarm => MUSHROOM_GROWERS,
            Kind::StoneCircle => CIRCLE_KEEPERS,
            Kind::Forager | Kind::Hunter | Kind::HayCutter | Kind::Mill | Kind::Bakery | Kind::Dock | Kind::Smithy | Kind::Smelter | Kind::Brewery | Kind::Stable | Kind::Carpenter | Kind::Woodwright | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Leatherworker | Kind::Tannery | Kind::Weaver | Kind::Spinner | Kind::ClayPit | Kind::TileKiln | Kind::PowderMaker | Kind::BombForge => 2,
            Kind::CannonMaker => 3,
            // (A herd's keeper: two till 2026-12-04.)
            Kind::CharcoalBurner | Kind::Market | Kind::TownPlanner | Kind::SheepFarm | Kind::PigFarm => 1,
            _ => 0,
        }
    }

    /// What one who works here is called: the title of their note (the
    /// owner, 2026-11-22: "FARMER" rather than "WORKS AT THE FARM").
    pub fn worker(self) -> &'static str {
        match self {
            Kind::TownHall => "GUARD",
            Kind::Farm => "FARMER",
            Kind::Woodcutter => "FORESTER",
            Kind::Forager => "FORAGER",
            Kind::Hunter => "HUNTER",
            Kind::Tannery => "TANNER",
            Kind::Mine => "QUARRIER",
            Kind::CoalMine => "COAL MINER",
            Kind::IronMine => "IRON MINER",
            Kind::SulphurMine => "SULPHUR MINER",
            Kind::CrystalMine => "CRYSTAL MINER",
            Kind::StoneCircle => "RUNE KEEPER",
            Kind::PowderMaker => "POWDER MAKER",
            Kind::CannonMaker => "CANNON FOUNDER",
            Kind::BombForge => "BOMB MAKER",
            Kind::Mill => "MILLER",
            Kind::Bakery => "BAKER",
            Kind::Market => "STALLHOLDER",
            Kind::TownPlanner => "PLANNER",
            Kind::Dock => "FISHER",
            Kind::Smithy => "SMITH",
            Kind::Brewery => "BREWER",
            Kind::Stable => "STABLEHAND",
            Kind::Smelter => "SMELTER",
            Kind::CharcoalBurner => "CHARCOAL BURNER",
            Kind::Carpenter => "CARPENTER",
            Kind::Logistics => "HAULER",
            Kind::Mason => "MASON",
            Kind::Weaponsmith => "WEAPONSMITH",
            Kind::Arrowsmith => "FLETCHER",
            Kind::Woodwright => "WOODWRIGHT",
            Kind::Armory | Kind::Garrison => "GARRISON SMITH",
            Kind::Leatherworker => "LEATHERWORKER",
            Kind::Weaver => "WEAVER",
            Kind::Spinner => "SPINNER",
            Kind::ClayPit => "CLAY DIGGER",
            Kind::TileKiln => "BRICK MAKER",
            Kind::HayCutter => "HAY CUTTER",
            Kind::SheepFarm => "SHEPHERD",
            Kind::PigFarm => "SWINEHERD",
            Kind::MushroomFarm => "MUSHROOM GROWER",
            _ => "WORKER",
        }
    }

    /// Which of its parts is a work floor (a smithy's yard and the like), if any.
    pub fn floor_part(self) -> Option<usize> {
        match self {
            Kind::Smithy | Kind::Weaponsmith | Kind::Smelter | Kind::Carpenter | Kind::Woodwright | Kind::Leatherworker | Kind::Mill | Kind::Bakery => Some(2),
            Kind::Brewery => Some(3),
            Kind::Tannery => Some(2),
            Kind::Arrowsmith | Kind::MushroomFarm => Some(1),
            _ => None,
        }
    }

    /// Trades whose work goes faster with tools.
    /// A tower or a ballista: set down by a wall, it goes onto it
    /// (`Game::fit_tower`), the wall under it cut away.
    pub fn sits_on_wall(self) -> bool {
        matches!(self, Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower)
    }

    pub fn uses_tools(self) -> bool {
        self.tool_boost().is_some()
    }

    /// How much faster its work goes with a tool for every place: TOOL_BOOST
    /// on the farms; MINE_TOOL_BOOST at the mines and quarries (the owner,
    /// 2026-12-02); FORESTER_TOOL_BOOST at the foresters'
    /// (the owner, 2026-12-01); WORKSHOP_TOOL_BOOST at
    /// the workshops that use them (the owner, 2026-11-30 - the smithy
    /// makes its own; the weaver's, spinner's, leatherworker's and tannery,
    /// and the food trades, have none).
    pub fn tool_boost(self) -> Option<f32> {
        match self {
            Kind::Woodcutter => Some(FORESTER_TOOL_BOOST),
            Kind::Mason => Some(MASON_TOOL_BOOST),
            Kind::Farm => Some(TOOL_BOOST),
            Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine => Some(MINE_TOOL_BOOST),
            Kind::PowderMaker | Kind::CannonMaker | Kind::BombForge | Kind::Carpenter | Kind::Arrowsmith | Kind::Weaponsmith | Kind::Woodwright | Kind::Smelter | Kind::TileKiln => Some(WORKSHOP_TOOL_BOOST),
            _ => None,
        }
    }

    /// A workplace that keeps a horse cart of its own, and how many horses it
    /// keeps besides the cart's: a mine its gin's pair; a fire brigade its
    /// fire wagon, and no more (`sim::fire`); a mass grave the cart its
    /// diggers fetch the dead with (since 2026-11-27). None for the rest.
    pub fn own_cart(self) -> Option<u32> {
        match self {
            k if k.quarries().is_some() => Some(crate::config::HORSES_PER_MINE),
            Kind::FireBrigade => Some(0),
            // (A cart to each of its horses: `Building::carts_out`.)
            Kind::Mason => Some(crate::config::MASON_HORSES - crate::config::MINE_CART_HORSES),
            _ => None,
        }
    }

    /// A workplace that keeps a hand cart of its own: a forester's hut.
    pub fn own_hand_cart(self) -> bool {
        self == Kind::Woodcutter
    }

    /// A workshop whose own workers fetch what it works with, keeping a day's
    /// worth (`day_units`) and a hand cart from the carpenter's to fetch it
    /// with (the owner, 2026-11-23).
    pub fn fetches(self) -> bool {
        FETCHERS.contains(&self)
    }

    /// Can it be upgraded (`Game::upgrade`): a mine to twice the
    /// miners, a logistics center to twice the haulers (owner, 2026-11-21),
    /// a mason's to twice the masons (2026-12-16).
    pub fn upgradable(self) -> bool {
        matches!(self, Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine | Kind::Logistics | Kind::Mason | Kind::Bridge)
    }

    /// What an upgrade of one takes, brought to it (`Game::upgrade`).
    pub fn upgrade_cost(self) -> &'static [(super::npc::Cargo, u32)] {
        match self {
            Kind::Logistics => &LOGISTICS_UPGRADE,
            Kind::Mason => &MASON_UPGRADE,
            _ => &MINE_UPGRADE,
        }
    }

    /// Where a mine's horse gin stands, in its own terms (the pen before
    /// it, 12 further toward the front).
    pub fn gin(self) -> (f32, f32) {
        if self.pit_quarry() { SULPHUR_GIN } else { GIN }
    }

    /// A mine's track, from where what is dug comes up to its yard.
    pub fn track(self) -> [(f32, f32); 2] {
        if self.pit_quarry() { SULPHUR_TRACK } else { MINE_TRACK }
    }

    /// The ground a mine digs out, if this is a mine: its miners dig, its
    /// horses walk the gin, its own horse cart takes what it dug away.
    pub fn quarries(self) -> Option<u8> {
        match self {
            Kind::Mine => Some(G_ROCK),
            Kind::CoalMine => Some(G_COAL),
            Kind::IronMine => Some(G_IRON),
            Kind::SulphurMine => Some(ORE_SULPHUR),
            _ => None,
        }
    }

    /// The node it must stand on: a mine's (`quarries`), or a crystal
    /// mine's vein - a workshop since 2026-12-02 (the owner's: "like a
    /// producer, like smithy"), black powder into crystals, with no horses
    /// and no dig of its own.
    pub fn vein(self) -> Option<u8> {
        if self == Kind::CrystalMine { Some(ORE_CRYSTAL) } else { self.quarries() }
    }

    /// Where the bench outside a workplace stands: the first of its four
    /// pixels along the front wall. Workers take their breaks on it.
    pub fn bench(self) -> Option<f32> {
        match self {
            Kind::Mill | Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine => Some(-8.0),
            Kind::Bakery | Kind::Brewery => Some(5.0),
            Kind::Smithy | Kind::Smelter | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Leatherworker => Some(4.0),
            Kind::Carpenter | Kind::Woodwright => Some(8.0),
            // (On the side away from the barrels: the way round to them stays clear.)
            Kind::Tannery => Some(-8.0),
            _ => None,
        }
    }

    /// The places to sit at a building of this kind, in its own
    /// coordinates: where one sits, and what one is turned toward there.
    /// Round a fire pit, on its benches; on the bench outside a workplace.
    /// (An alehouse's tables are by its shape: `Pose::seats`.)
    pub fn seats(self) -> Vec<((f32, f32), (f32, f32))> {
        let front = self.front();
        match self {
            Kind::FirePit => [(2.0, 10.0), (10.0, 2.0)].into_iter().flat_map(|(a, b)| [(a, b), (-a, b), (a, -b), (-a, -b)]).map(|at| (at, (0.0, 0.0))).collect(),
            kind => kind.bench().map_or(Vec::new(), |u| [u + 0.5, u + 2.5].map(|u| ((u, front + 1.5), (u, front + 9.0))).to_vec()),
        }
    }

    /// Laid in lengths, piece by piece, with no front to it: walls, gates, moats.
    pub fn laid(self) -> bool {
        matches!(self, Kind::StoneWall | Kind::Gate | Kind::Moat | Kind::Stakes)
    }

    /// Goods are kept in the town hall and in warehouses.
    pub fn is_store(self) -> bool {
        matches!(self, Kind::TownHall | Kind::Warehouse | Kind::StorageYard | Kind::Yard | Kind::Logistics | Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar | Kind::Garrison | Kind::FieldCamp | Kind::WoodPile)
    }

    /// The soldiers' buildings and their stores: loads into them go before
    /// any civil load (`Game::claim_errand`).
    pub fn is_military(self) -> bool {
        matches!(self, Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar | Kind::Garrison | Kind::FieldCamp | Kind::WoodPile)
    }


    /// How much of a good one store of this kind holds (none, if it is no
    /// store or does not take that good): looked up in a table made of
    /// `store_room_plain` the first time a kind is asked after - it is asked
    /// thousands of times a tick, of every store, by everyone with a load.
    #[inline]
    pub fn store_room(self, cargo: usize) -> u32 {
        static TABLE: [std::sync::OnceLock<[u32; GOODS]>; KINDS] = [const { std::sync::OnceLock::new() }; KINDS];
        TABLE[self as usize].get_or_init(|| std::array::from_fn(|c| self.store_room_plain(c)))[cargo]
    }

    /// `store_room`, worked out by its rules (the plain way: the table is
    /// made of it, and the speed tests set it against the table).
    pub fn store_room_plain(self, cargo: usize) -> u32 {
        match self {
            // (Carts in slots of their own, outside its total.)
            Kind::StorageYard | Kind::Warehouse | Kind::Yard if is_cart(cargo) => {
                let slots = CART_SLOTS[[Kind::StorageYard, Kind::Warehouse, Kind::Yard].iter().position(|&k| k == self).unwrap_or(0)];
                if cargo == super::npc::Cargo::Carts as usize { slots.0 } else { slots.1 }
            }
            // (Its whole room, when it holds nothing else: `holds`.)
            Kind::Warehouse if barn_takes(cargo) => self.holds().unwrap_or(0),
            Kind::StorageYard | Kind::Yard if yard_takes(cargo) => self.holds().unwrap_or(0),
            // What the trader deals in, and nothing else.
            Kind::Logistics => match cargo {
                c if c == super::npc::Cargo::Carts as usize => LOGISTICS_STORE.0,
                c if c == super::npc::Cargo::HorseCarts as usize => LOGISTICS_STORE.1,
                c if c == super::npc::Cargo::Hay as usize => LOGISTICS_STORE.2,
                _ => 0,
            },
            Kind::Armory => super::npc::Cargo::ARMS.iter().position(|&a| a as usize == cargo).map_or(0, |k| ARMORY_STORE[k]),
            Kind::ArrowSupply if super::npc::Cargo::QUIVER.iter().any(|&c| c as usize == cargo) => ARROW_SUPPLY_STORE,
            Kind::ExplosiveStorage if cargo == super::npc::Cargo::FireShells as usize => EXPLOSIVE_SHELLS,
            Kind::ExplosiveStorage if cargo == super::npc::Cargo::Powder as usize => EXPLOSIVE_POWDER,
            Kind::Tower if super::npc::Cargo::QUIVER.iter().any(|&c| c as usize == cargo) => TOWER_ARROWS,
            // (And bows for a crew of its own.)
            Kind::Tower if cargo == super::npc::Cargo::Bows as usize => TOWER_ARCHERS as u32,
            Kind::Ballista if cargo == super::npc::Cargo::Bolts as usize => BALLISTA_BOLTS,
            Kind::CannonTower if cargo == super::npc::Cargo::FireShells as usize => CANNON_SHELLS,
            Kind::MageTower if cargo == super::npc::Cargo::RuneStones as usize => MAGE_STONES,
            Kind::ThunderMortar if cargo == super::npc::Cargo::ThunderShells as usize => MORTAR_SHELLS,
            Kind::ExplosiveStorage if cargo == super::npc::Cargo::ThunderShells as usize => EXPLOSIVE_THUNDER,
            // (And ale for a crew of its own.)
            Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar if cargo == super::npc::Cargo::Ale as usize => POST_ALE,
            // (And two days' meals for a crew of its own, who eat from it.)
            Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar if matches!(super::npc::Cargo::ALL[cargo], super::npc::Cargo::Food | super::npc::Cargo::Bread | super::npc::Cargo::Fish | super::npc::Cargo::Meat) => {
                2 * match self {
                    Kind::Tower => TOWER_ARCHERS,
                    Kind::CannonTower => CANNON_CREW,
                    Kind::MageTower => MAGE_CREW,
                    Kind::ThunderMortar => MORTAR_CREW,
                    _ => BALLISTA_CREW,
                } as u32
            }
            // A camp's wood pile keeps a little firewood.
            Kind::WoodPile if cargo == super::npc::Cargo::Wood as usize => CAMP_WOOD,
            // A camp's horse pen keeps hay for its riders' horses.
            // A camp's kitchen tent keeps food, water, arrows and hay for its soldiers.
            Kind::FieldCamp => {
                use super::npc::Cargo;
                match Cargo::ALL[cargo] {
                    c if super::npc::MEALS.contains(&c) => CAMP_FOOD,
                    Cargo::Arrows | Cargo::WoodArrows => CAMP_ARROWS,
                    Cargo::Hay => CAMP_HAY,
                    Cargo::Ale => CAMP_ALE,
                    _ => 0,
                }
            }
            // A garrison keeps its soldiers' kit - the swordsmen's, the
            // bowmen's and the militia's (one garrison for all three, the
            // owner's: bowmen since 2026-11-26, the militia since 2026-11-30,
            // their own hall till then) - armour, arrows and food.
            Kind::Garrison => {
                use super::npc::Cargo;
                let c = Cargo::ALL[cargo];
                let kit = matches!(c, Cargo::Swords | Cargo::Shields | Cargo::Mail | Cargo::Bows | Cargo::Arrows | Cargo::WoodArrows | Cargo::LeatherArmour | Cargo::WoodSpears | Cargo::WoodShields | Cargo::HorseArmour);
                if kit {
                    GARRISON_KIT
                } else if super::npc::MEALS.contains(&c) {
                    GARRISON_FOOD
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    /// Hubs are destinations many villagers share; each gets a flow field.
    pub fn is_hub(self) -> bool {
        // (Nobody is routed to a tent or a camp fire by its field: soldiers
        // walk to theirs, the homeless from the hub they stand at.)
        !matches!(self, Kind::House | Kind::TownHouse | Kind::Bridge | Kind::StoneWall | Kind::Gate | Kind::Moat | Kind::Stakes | Kind::PowderMine | Kind::Tent | Kind::CampFire | Kind::Rampart)
    }

    /// One of the town's works against the dead: a wall, a gatehouse, a
    /// tower or a ballista - what a raid gathers out of reach of before it
    /// storms (`dead::Muster`). (The thunder mortar since 2026-12-05: the
    /// dead walked by it as if it were not there.)
    pub fn work(self) -> bool {
        matches!(self, Kind::StoneWall | Kind::Gate | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar)
    }

    /// How far (in cells) a hub's flow field reaches.
    pub fn field_radius(self) -> usize {
        match self {
            Kind::TownHall => HALL_RADIUS,
            // (A charcoal burner is sited as a lodge is, at the forest's edge.)
            Kind::Woodcutter | Kind::Forager | Kind::Hunter | Kind::CharcoalBurner => LODGE_RADIUS,
            // Houses up to TAVERN_WALK_SECS away along the roads drink here.
            Kind::Alehouse => INN_RADIUS,
            // Iron is scarce, and may be found far out: its miners walk far.
            Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine => (IRON_SEARCH / CELL as f32) as usize + 24,
            // So may a coal or stone quarry be, up to MINE_SEARCH out: its field
            // reaches the hall, so its miners can come by way of it.
            Kind::Mine | Kind::CoalMine => (MINE_SEARCH / CELL as f32) as usize + 24,
            // A town planner's reaches as far as a walk to a spot it plans
            // may go (`PLAN_WALK`).
            Kind::TownPlanner => (PLAN_WALK * PLAN_REACH / CELL as f32) as usize + 8,
            _ => HUB_RADIUS,
        }
    }
}

/// A thing by a door (or a smithy's anvil) the painted window draws as a
/// picture at the nearest view (`Pose::yard_things`, `Pose::anvil`; the
/// owner, 2026-12-07: `npc-fidelity-plan.md`, *Yard things*).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thing {
    Barrel,
    WaterBarrel,
    Crate,
    StoneCrate,
    Basket,
    Bench,
    DarkBench,
    WashingLine,
    HayBale,
    Trough,
    Woodpile,
    ChoppingBlock,
    Hive,
    AleTable,
    LogSeat,
    SmokingRack,
    Anvil,
    /// A mushroom farm's two racks of logs, as one (`Pose::mushroom_racks`).
    MushroomRacks,
    /// What stands on a smithy's, a weaponsmith's and a smelter's work floor
    /// (`Pose::floor_things`): the quenching trough, the coal by the forge,
    /// the rack of tools along the front, a weaponsmith's grindstone and its
    /// stand of mail; a smelter's heaps of ore and coal and its slag.
    Quench,
    Coal,
    ToolRack,
    Grindstone,
    MailStand,
    OreHeap,
    Slag,
}

/// Which thing a pixel of a yard is part of (`Pose::yard_things`): `n` the
/// same for all its pixels, which come one after another; `across` if its
/// long side lies along the building's v, not its u.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub n: u16,
    pub thing: Thing,
    pub across: bool,
}

/// Where a building stands and which way its door faces. (dx, dy) is a unit vector.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Pose {
    pub kind: Kind,
    /// A bridge's half-length, fitted to the water it crosses (0: the
    /// longest, BRIDGE_LONGEST); a market set up by the villagers (1); and
    /// for a cottage, the side its kitchen garden is on (0 behind, 1 to its
    /// left, 2 to its right).
    pub span: u8,
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
    /// Flipped side to side: everything on its left is on its right. (F, as
    /// it is placed, flips it so and gives it a half turn: front to back.)
    pub mirror: bool,
}

impl Pose {
    /// The footprint: the kind's, but a bridge's as long as its span.
    pub fn parts(&self) -> &'static [Part] {
        if self.kind == Kind::Bridge && self.span >= BRIDGE_SHORTEST {
            &BRIDGES[(self.span.min(BRIDGE_LONGEST) - BRIDGE_SHORTEST) as usize]
        } else {
            match (self.kind, self.layout()) {
                (Kind::Farm, k) => &FARM_LAYOUTS[k as usize],
                (Kind::Brewery, 1) => &BREWERY_3,
                (Kind::Smithy, 1) => &SMITHY_BEYOND,
                (Kind::Dock, 1) => &DOCK_SMOKE,
                (Kind::SulphurMine | Kind::CrystalMine, _) if self.span == MINE_SHEDS => &SULPHUR_QUARRY_UPGRADED,
                (Kind::Mine | Kind::CoalMine | Kind::IronMine, _) if self.span == MINE_SHEDS => &MINE_UPGRADED,
                (Kind::Alehouse, 1) => &ALEHOUSE_WING,
                (Kind::Alehouse, 2) => &ALEHOUSE_KITCHEN,
                _ => self.kind.parts(),
            }
        }
    }

    /// Which of its parts is its work floor, if any (by its layout).
    pub fn floor_part(&self) -> Option<usize> {
        if self.kind == Kind::Brewery && self.layout() == 1 { Some(4) } else { self.kind.floor_part() }
    }

    /// Is its part `k` walked on - a work floor - so that its rim is open
    /// ground, not an outline?
    pub fn walked_part(&self, k: usize) -> bool {
        self.floor_part() == Some(k)
    }

    /// Which of its kind's layouts it has.
    pub fn layout(&self) -> u8 {
        self.span % self.kind.layouts().max(1)
    }

    /// Is its work yard turned a quarter round (a smithy's yard beyond its
    /// forge)? Then the yard's own terms (a, b) are (-v, u) of the part.
    /// A yard's edge, two pixels deep (the owner, 2026-12-06: "can just be
    /// plans place on the dirt marking of the yard area"): planks laid along
    /// it, four pixels long, each in one of two shades, a dark joint between
    /// them - along its long sides by `u`, along its ends by `v`.
    fn yard_plank(&self, u: f32, v: f32) -> u8 {
        let Shape::Rect(_, hd) = self.parts()[0].shape else { return M_PLANK };
        let (along, side) = if v.abs() > hd - 2.0 { (u, 1 + (v > 0.0) as u32) } else { (v, 3 + (u > 0.0) as u32) };
        let a = along.round() as i32;
        if a.rem_euclid(5) == 0 {
            M_PLANK + 2
        } else {
            M_PLANK + (hash2(a.div_euclid(5) as u32 * 5 + side, hash2(self.x as u32, self.y as u32, 67), 68) % 2) as u8
        }
    }

    pub fn yard_turned(&self) -> bool {
        self.kind == Kind::Smithy && self.layout() == 1
    }

    /// The way round from the door to its work floor, where a straight walk
    /// is blocked: points outside it, in its own terms, door end first.
    pub fn route(&self) -> &'static [(f32, f32)] {
        match (self.kind, self.layout()) {
            (Kind::Arrowsmith, _) => &[(-12.0, 9.0)],
            // Round the last barrels to the tannery's floor.
            (Kind::Tannery, _) => &[(24.0, 21.0)],
            (Kind::Smithy, 1) => &[(24.0, 9.5)],
            // Out before the shed's door and along its front to the yard
            // (a straight walk cuts the shed's corner).
            (Kind::MushroomFarm, _) => &[(0.0, 10.0), (12.5, 10.0)],
            // Out before the door, down the lane along the stable's side to
            // the gate in the pen's side, and in.
            (Kind::Stable, _) => &[(0.0, 13.0), (-16.0, 13.0), (-16.0, -15.0), (-8.0, -15.0)],
            // Down the lane along the shed's side to the pen's gate, and in
            // past a sheep farm's hay rack. (Clear of the trough before the
            // shed, which ends at v 10; the rack ends at u -2. A pig farm's
            // spots are in sight of each other without the last legs.)
            (Kind::SheepFarm | Kind::PigFarm, _) => &[(0.0, 11.5), (-14.0, 11.5), (-14.0, -13.5), (-7.0, -13.5), (0.0, -14.0), (1.0, -21.0)],
            _ => &[],
        }
    }

    /// Where a worker at `at` heads next on the way to `to` when the
    /// straight walk there is blocked: along its route (`Pose::route`, a
    /// corridor round the building) toward the end nearest `to` - of the
    /// route's points in sight, the one furthest that way; else back to the
    /// latest of the round's `earlier` spots in sight (each leg of a round is
    /// open); else straight on.
    pub fn way_to(&self, at: (f32, f32), to: (f32, f32), earlier: &[(f32, f32)], clear: &dyn Fn((f32, f32), (f32, f32)) -> bool) -> (f32, f32) {
        let d = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let route: Vec<(f32, f32)> = self.route().iter().map(|&(u, v)| self.world(u, v)).collect();
        if let Some(end) = (0..route.len()).min_by(|&a, &b| d(route[a], to).total_cmp(&d(route[b], to))) {
            let next = (0..route.len()).filter(|&k| clear(at, route[k])).min_by_key(|&k| k.abs_diff(end));
            if let Some(k) = next.filter(|&k| d(route[k], at) > 0.7) {
                return route[k];
            }
        }
        earlier.iter().rev().copied().find(|&p| d(p, at) > 0.7 && clear(at, p)).unwrap_or(to)
    }

    /// A bridge's pixel at (u, v) (`material`; the owner's "grand",
    /// 2026-12-06): its deck of planks (`C_BRIDGE`) between rails 2 px wide
    /// (`C_RAIL`), the outer pixel of each a post (`M_STAKE`) every fourth;
    /// at each end, either side, a tall post 4 px across and 3 along over
    /// the rail and beyond it, a lantern on it (`M_LANTERN`,
    /// `bridge_lanterns`); beyond the rails a pier's head every BRIDGE_PIERS
    /// px from its middle, 3 px along, more than 10 px from either end (and
    /// stamped only on water, `stamp`); nothing else (`C_NONE`: the water).
    /// Of stone (`STONE_BRIDGE`): the deck flagstones (`M_DECK_STONE`) in
    /// courses 4 px along, the joints across them staggered course by
    /// course; the rails a parapet of blocks (`M_STONE`, `M_MORTAR`); the end
    /// posts stone pillars; the piers' heads pointed cutwaters.
    fn bridge_material(&self, style: u8, u: f32, v: f32) -> u8 {
        let (au, av, end) = (u.abs(), v.abs(), self.front());
        let rail = BRIDGE_HALF_WIDE - 2.0;
        let stone = style == STONE_BRIDGE;
        let timber = if stone { M_STONE } else { M_STAKE };
        if au > rail && av > end - 3.0 {
            let (lu, lv) = BRIDGE_LANTERN;
            return if (au - lu).abs() < 0.6 && (av - (end - lv)).abs() < 0.6 { M_LANTERN } else { timber };
        }
        if au > BRIDGE_HALF_WIDE {
            let pier = (v / BRIDGE_PIERS).round() * BRIDGE_PIERS;
            // (Stone, its point out into the stream.)
            let along = if stone && au > BRIDGE_HALF_WIDE + 1.0 { 0.5 } else { 1.5 };
            return if (v - pier).abs() < along && pier.abs() <= end - 10.0 { timber } else { C_NONE };
        }
        let (cu, cv) = (u.round() as i32, v.round() as i32);
        if au > rail {
            return match (stone, au > rail + 1.0) {
                (true, _) => if cv.rem_euclid(5) == 0 { M_MORTAR } else { M_STONE },
                (false, true) if cv.rem_euclid(4) == 0 => M_STAKE,
                (false, _) => C_RAIL,
            };
        }
        if !stone {
            return C_BRIDGE;
        }
        let course = cv.div_euclid(4);
        let across = cu + course * 3;
        if cv.rem_euclid(4) == 0 || across.rem_euclid(6) == 0 {
            M_DECK_STONE + 2
        } else {
            M_DECK_STONE + (hash2(course as u32, across.div_euclid(6) as u32, 61) & 1) as u8
        }
    }

    /// A bridge's four lanterns, on its tall posts at its ends, in the world.
    pub fn bridge_lanterns(&self) -> [(f32, f32); 4] {
        let (lu, lv) = BRIDGE_LANTERN;
        let v = self.front() - lv;
        [(lu, v), (-lu, v), (lu, -v), (-lu, -v)].map(|(u, v)| self.world(u, v))
    }

    /// What it takes to build this one, good by good: its kind's
    /// (`Kind::build_costs`), but a bridge's wood by its length.
    pub fn build_costs(&self) -> [(Cargo, u32); BUILD_GOODS] {
        let mut costs = self.kind.build_costs();
        if self.kind == Kind::Bridge {
            costs[0].1 = self.long() * BRIDGE_WOOD_A_PX;
        }
        costs
    }

    /// The work it takes to build this one: its kind's, but a bridge's by
    /// its length.
    pub fn build_work(&self) -> u32 {
        if self.kind == Kind::Bridge { self.long() * BRIDGE_WORK_A_PX } else { self.kind.build_work() }
    }

    /// What its upgrade takes, brought to it (`Game::upgrade`): its kind's
    /// (`Kind::upgrade_cost`), but a bridge's stone by its length - and
    /// UPGRADE_BRICKS bricks, as every upgrade.
    pub fn upgrade_cost(&self) -> Vec<(Cargo, u32)> {
        if self.kind == Kind::Bridge {
            vec![(Cargo::Stone, self.long() * BRIDGE_STONE_A_PX), (Cargo::RoofTiles, UPGRADE_BRICKS)]
        } else {
            self.kind.upgrade_cost().to_vec()
        }
    }

    /// The work its upgrade takes: UPGRADE_WORK, but a bridge's by its length.
    pub fn upgrade_work(&self) -> u32 {
        if self.kind == Kind::Bridge { self.long() * BRIDGE_STONE_WORK_A_PX } else { UPGRADE_WORK }
    }

    /// A bridge's length, end to end, in pixels.
    pub fn long(&self) -> u32 {
        (2.0 * self.front()).round() as u32
    }

    /// Half the depth of the main part: how far the door is from the centre.
    pub fn front(&self) -> f32 {
        match self.parts()[0].shape {
            Shape::Rect(_, hd) => hd,
            Shape::Disc(r) | Shape::Oct(r) => r,
        }
    }

    /// Radius of a circle around the centre that holds the whole footprint.
    pub fn radius(&self) -> f32 {
        if self.kind == Kind::Bridge { self.front() + BRIDGE_HALF_WIDE + BRIDGE_OUT + 1.0 } else { reach(self.parts()) }
    }

    /// Local coordinates of a world point: u runs along the front edge, v toward the door.
    #[inline]
    pub fn local(&self, px: f32, py: f32) -> (f32, f32) {
        let (rx, ry) = (px - self.x, py - self.y);
        let u = -rx * self.dy + ry * self.dx;
        (if self.mirror { -u } else { u }, rx * self.dx + ry * self.dy)
    }

    /// The world point at local (u, v).
    #[inline]
    pub fn world(&self, u: f32, v: f32) -> (f32, f32) {
        let u = if self.mirror { -u } else { u };
        (self.x - u * self.dy + v * self.dx, self.y + u * self.dx + v * self.dy)
    }

    /// The work spots of its work yard (`parts()[2]`), in the order walked,
    /// if it has one.
    pub fn work_spots(&self) -> &'static [Spot] {
        match (self.kind, self.layout()) {
            (Kind::Smithy, _) => &FORGE_SPOTS,
            (Kind::Weaponsmith, _) => &ARMS_SPOTS,
            (Kind::Smelter, _) => &SMELTER_SPOTS,
            (Kind::Carpenter | Kind::Woodwright, _) => &CARPENTER_SPOTS,
            (Kind::Leatherworker, _) => &LEATHER_SPOTS,
            (Kind::Tannery, _) => &TANNERY_SPOTS,
            (Kind::SheepFarm | Kind::PigFarm, _) => &SHEEP_SPOTS,
            (Kind::ClayPit, _) => &CLAY_SPOTS,
            (Kind::Mill, _) => &MILL_SPOTS,
            (Kind::Brewery, 1) => &BREWERY3_SPOTS,
            (Kind::Brewery, _) => &BREWERY_SPOTS,
            (Kind::Arrowsmith, _) => &ARROW_SPOTS,
            (Kind::Bakery, _) => &BAKERY_SPOTS,
            (Kind::MushroomFarm, _) => &MUSHROOM_SPOTS,
            (Kind::Stable, _) => &STABLE_SPOTS,
            (Kind::SulphurMine | Kind::CrystalMine, _) => &SULPHUR_SPOTS,
            (Kind::StoneCircle, _) => &CIRCLE_SPOTS,
            (Kind::Mine, _) => &QUARRY_SPOTS,
            (Kind::CoalMine | Kind::IronMine, _) => &MINE_SPOTS,
            _ => &[],
        }
    }

    /// Its piles of stock you can see (render only).
    pub fn piles(&self) -> &'static [Pile] {
        match (self.kind, self.layout()) {
            (Kind::Mill, _) => &MILL_PILES,
            (Kind::CannonMaker, _) => &CANNON_PILES,
            (Kind::ExplosiveStorage, _) => &EXPLOSIVE_PILES,
            (Kind::Bakery, _) => &BAKERY_PILES,
            (Kind::MushroomFarm, _) => &MUSHROOM_PILES,
            (Kind::Brewery, 1) => &BREWERY3_PILES,
            (Kind::Brewery, _) => &BREWERY_PILES,
            (Kind::Smithy | Kind::Weaponsmith, _) => &FORGE_PILES,
            (Kind::Smelter, _) => &SMELTER_PILES,
            (Kind::Tannery, _) => &TANNERY_PILES,
            (Kind::Warehouse, _) => &WAREHOUSE_PILES,
            (Kind::Dock, _) => &DOCK_PILES,
            (Kind::Logistics, _) => &LOGISTICS_PILES,
            (Kind::Mason, _) => &MASON_PILES,
            (Kind::Market, _) => &MARKET_PILES,
            _ => &[],
        }
    }

    /// The spot of its round whose place (or striker's place) is at `(x, y)`.
    pub fn spot_at(&self, x: f32, y: f32) -> Option<&'static Spot> {
        let near = |(px, py): (f32, f32)| (px - x).abs() < 0.6 && (py - y).abs() < 0.6;
        self.work_spots().iter().find(|s| near(self.yard_point(s.stand)) || s.striker.is_some_and(|k| near(self.yard_point(k))))
    }

    /// A point of the work yard (from its middle; with no floor, from the
    /// building's middle), in the world.
    pub fn yard_point(&self, (u, v): (f32, f32)) -> (f32, f32) {
        let y = self.parts()[self.floor_part().unwrap_or(0)];
        let (u, v) = if self.yard_turned() { (v, -u) } else { (u, v) };
        self.world(y.u + u, y.v + v)
    }

    /// Where its smoke rises, in the world, if it has a fire: turned and
    /// mirrored with it, and on a cottage, over its own chimney (which side
    /// that is goes by its shape).
    pub fn chimney_point(&self) -> Option<(f32, f32)> {
        // (A dock's smoke rises from its smokehouse, if it has one.)
        if self.kind == Kind::Dock {
            return (self.layout() == 1).then(|| self.world(SMOKEHOUSE.0, SMOKEHOUSE.1));
        }
        let (u, v) = self.kind.chimney()?;
        if self.kind == Kind::House {
            let (shape, flip) = self.house_shape();
            let stack = if shape == 2 { -6.0 } else { 5.0 };
            return Some(self.world(if flip { -stack } else { stack }, -7.0));
        }
        Some(self.world(u, v))
    }

    #[inline]
    /// The ground a building keeps for itself beyond its footprint, that
    /// nothing else may be built on (since 2026-11-20, the owner's): a
    /// tavern's drinking yard, its tables and benches; a trading post's ring
    /// before it, room for the largest caravan to camp (`post_ring`); an
    /// animal farm's pen and the lane to its gate, from the day they are
    /// marked out (since 2026-11-22, the owner's: their fences go up only
    /// when they are finished).
    /// The pixels of the loose things round the buildings near this one
    /// (`yard`, `woodbox`) as they lie stamped - a barrel, a crate, a stack,
    /// a box of firewood - that are no part of any building's own body:
    /// built over, not in the way (`can_place_over`).
    pub fn clutter_round(&self, world: &World, buildings: &[Option<Building>]) -> std::collections::HashSet<(i32, i32)> {
        let near: Vec<&Pose> = buildings.iter().flatten().map(|b| &b.pose).filter(|p| {
            let d = p.reach_all() + self.reach_all() + 8.0;
            p.kind != Kind::Stack && !p.kind.laid() && (p.x - self.x).abs() <= d && (p.y - self.y).abs() <= d
        }).collect();
        let mut out = std::collections::HashSet::new();
        let body = |x: i32, y: i32| near.iter().any(|p| p.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0));
        for p in &near {
            p.yard(|x, y, m| {
                if world.inside(x, y) && world.cover[world.idx(x as usize, y as usize)] == m && !body(x, y) {
                    out.insert((x, y));
                }
            });
            p.woodbox(|x, y| {
                if world.inside(x, y) && world.cover[world.idx(x as usize, y as usize)] == M_LOGS && !body(x, y) {
                    out.insert((x, y));
                }
            });
        }
        out
    }

    /// What stops this building being placed where it is, as pixels to
    /// mark under its ghost (the owner, 2026-12-10: "something strange is
    /// in the way"): its pixels on another building, on ground another
    /// keeps clear, on water or a mountain; and the step of each
    /// neighbour's door it would shut. (`over`: the sites that give way.)
    pub fn blockers(&self, world: &World, buildings: &[Option<Building>], over: &[Pose]) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        if self.kind.laid() || matches!(self.kind, Kind::Bridge | Kind::Dock) {
            return out;
        }
        let gone = |x: i32, y: i32| over.iter().any(|o| o.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0));
        let others: Vec<&Pose> = buildings.iter().flatten().map(|b| &b.pose).filter(|p| p.kind.keeps_ground() && !(p.x == self.x && p.y == self.y && p.kind == self.kind)).collect();
        let clutter = std::cell::OnceCell::new();
        self.pixels(0.0, |x, y, _, _| {
            if !world.inside(x, y) {
                return;
            }
            let i = world.idx(x as usize, y as usize);
            let c = world.cover[i];
            let on_built = c >= C_BUILDING && !gone(x, y) && !clutter.get_or_init(|| self.clutter_round(world, buildings)).contains(&(x, y));
            let kept = others.iter().any(|p| p.owns(x as f32 + 0.5, y as f32 + 0.5));
            if on_built || kept || is_bridge(c) || is_water(world.ground[i]) || world.ground[i] == G_MOUNTAIN || !can_build(world.ground[i]) {
                out.push((x, y));
            }
        });
        for b in buildings.iter().flatten() {
            if (b.pose.x - self.x).abs() > 80.0 || (b.pose.y - self.y).abs() > 80.0 || b.kind() == Kind::Stack || b.kind().laid() {
                continue;
            }
            if self.shuts_door(world, b.door) {
                let (dx, dy) = (b.door.0 as i32, b.door.1 as i32);
                out.extend((dy - 1..=dy + 1).flat_map(|y| (dx - 1..=dx + 1).map(move |x| (x, y))));
            }
        }
        out
    }

    /// Would this building, placed, shut the door at `door`? Its step and
    /// the pixels round it must stay open, the cell it opens onto
    /// walkable (fewer than BLOCK_PIXELS of its pixels built on), and one
    /// cell beside that too - so a building may stand closer than the
    /// door's whole cell (the owner, 2026-12-10: till then nothing of it
    /// on the door's cell at all).
    pub fn shuts_door(&self, world: &World, door: (u16, u16)) -> bool {
        let (dx, dy) = (door.0 as i32, door.1 as i32);
        let on = |x: i32, y: i32| self.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0);
        if (dy - 1..=dy + 1).any(|y| (dx - 1..=dx + 1).any(|x| on(x, y))) {
            return true;
        }
        // (Shut by this building, not shut already: a door hemmed in before
        // is no reason to refuse every building near it.)
        let c = CELL as i32;
        let shut = |cx: i32, cy: i32, with: bool| {
            let n = (cy * c..cy * c + c).flat_map(|y| (cx * c..cx * c + c).map(move |x| (x, y))).filter(|&(x, y)| !world.inside(x, y) || world.cover[world.idx(x as usize, y as usize)] >= C_BUILDING || (with && on(x, y))).count();
            n as u32 >= BLOCK_PIXELS
        };
        let (cx, cy) = (dx / c, dy / c);
        let beside = |with: bool| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(ox, oy)| shut(cx + ox, cy + oy, with));
        (shut(cx, cy, true) && !shut(cx, cy, false)) || (beside(true) && !beside(false))
    }

    pub fn owns(&self, px: f32, py: f32) -> bool {
        let (u, v) = self.local(px, py);
        let front = self.front();
        match self.kind {
            // Its drinking yard before it, and along its free side (`alehouse_yard`).
            Kind::Alehouse => {
                let side = self.alehouse_side();
                (u.abs() <= 13.5 && v >= front && v <= front + 8.0) || ((11.5..=22.5).contains(&(u * side)) && v >= -11.0 && v <= front + 8.0)
            }
            Kind::SheepFarm | Kind::PigFarm | Kind::Stable => self.pen_box().is_some_and(|p| p.holds(u, v, 0.5) || p.lane(u, v)),
            _ => false,
        }
    }

    /// How far from its middle a building's ground reaches: its footprint,
    /// or for an animal farm, its pen's, or an alehouse's yard's.
    pub fn reach_all(&self) -> f32 {
        if let Some(p) = self.pen_box() {
            let far = |u: f32| (u * u + p.v.0 * p.v.0).sqrt();
            return self.radius().max(far(p.u.0 - PEN_LANE)).max(far(p.u.1)) + 1.0;
        }
        if self.kind == Kind::Alehouse {
            return self.radius().max(ALEHOUSE_REACH);
        }
        self.radius()
    }

    pub fn contains(&self, px: f32, py: f32, margin: f32) -> bool {
        let (u, v) = self.local(px, py);
        self.parts().iter().any(|p| p.holds(u, v, margin))
    }

    /// True if the straight walk from `a` to `b` passes through the footprint
    /// (round parts are treated as their bounding squares).
    pub fn crosses(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (au, av) = self.local(a.0, a.1);
        let (bu, bv) = self.local(b.0, b.1);
        self.parts().iter().any(|part| {
            let (hw, hd) = match part.shape {
                Shape::Rect(hw, hd) => (hw, hd),
                Shape::Disc(r) | Shape::Oct(r) => (r, r),
            };
            // Clip the segment against the two slabs of the rectangle.
            let (mut t0, mut t1) = (0.0f32, 1.0f32);
            for (p, d, h) in [(au - part.u, bu - au, hw), (av - part.v, bv - av, hd)] {
                if d.abs() < 1e-6 {
                    if p.abs() > h {
                        return false;
                    }
                } else {
                    let (ta, tb) = ((-h - p) / d, (h - p) / d);
                    t0 = t0.max(ta.min(tb));
                    t1 = t1.min(ta.max(tb));
                    if t0 > t1 {
                        return false;
                    }
                }
            }
            true
        })
    }

    /// Calls `f(x, y, u, v)` for every pixel whose centre lies inside the footprint
    /// grown by `margin`.
    pub fn pixels(&self, margin: f32, mut f: impl FnMut(i32, i32, f32, f32)) {
        let r = self.radius() + margin + 1.0;
        for py in (self.y - r).floor() as i32..=(self.y + r).ceil() as i32 {
            for px in (self.x - r).floor() as i32..=(self.x + r).ceil() as i32 {
                let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
                if self.contains(cx, cy, margin) {
                    let (u, v) = self.local(cx, cy);
                    f(px, py, u, v);
                }
            }
        }
    }

    /// Is this outline pixel a window? Seen from above, windows are in the
    /// walls - the outline - of the long sides, each two pixels wide: front
    /// and back, but only the front of an alehouse.
    fn wall_window(&self, u: f32, v: f32) -> bool {
        let (wall, at, back): (f32, &[f32], bool) = match self.kind {
            Kind::House => (10.5, &[-4.5, 3.5], true),
            Kind::TownHouse => (10.5, &[-16.5, -6.5, 6.5, 16.5], true),
            Kind::TownHall => (12.5, &[-20.5, -14.5, 14.5, 20.5], true),
            Kind::Alehouse => (8.5, &[-8.5, -4.5, 4.5, 8.5], false),
            _ => return false,
        };
        (v > wall - 1.0 || (back && v < 1.0 - wall)) && at.iter().any(|&w| (u - w).abs() < 1.0)
    }

    /// Material of the footprint pixel at local (u, v). `slots` is how many of
    /// a mine's storage slots are full.
    ///
    /// The whole world is lit by one light in the north-west. Every roof face
    /// is shaded by how squarely it looks toward that light, whatever way the
    /// building is turned, in five steps from brightest to darkest.
    /// A sulphur quarry's pit, its middle: the dark hole, the wall stepped
    /// down to it in terraces - lit on the side the light falls on, in
    /// shade on the other - the sulphur crust round the lip, and over the
    /// front lip the hoist: its two side beams and the drum between them,
    /// the rope down into the pit.
    fn pit(&self, u: f32, v: f32) -> u8 {
        // (A crystal mine's: grey rock and blue crystal - its own colours.)
        let m_pit = if self.kind == Kind::CrystalMine { M_CRYSTAL_PIT } else { M_PIT };
        let (au, dv) = (u.abs(), v - (SULPHUR_PIT - 3.0));
        if (3.5..4.5).contains(&au) && dv.abs() < 2.5 {
            return M_FRAME;
        }
        if au < 3.5 && dv.abs() < 0.75 {
            return M_LOGS;
        }
        if au < 0.5 && (-5.0..0.0).contains(&dv) {
            return M_FRAME;
        }
        let r = u.hypot(v);
        let d = r / SULPHUR_PIT;
        let grain = hash2((self.x + u * 7.0) as u32, (self.y + v * 7.0) as u32, 71) % 8;
        if d < 0.36 {
            return m_pit;
        }
        if d < 0.8 {
            // (The wall faces in: toward the light where it lies on the far
            // side from it. Every third pixel out a terrace's edge, darker.)
            let u = if self.mirror { -u } else { u };
            let (ox, oy) = (-u * self.dy + v * self.dx, u * self.dx + v * self.dy);
            let lit = ox + oy > 0.0;
            let edge = (r.round() as i32).rem_euclid(3) == 0;
            return if lit && !edge { m_pit + 1 } else { m_pit + 2 };
        }
        match grain {
            0 => m_pit + 1,
            1..=2 => m_pit + 4,
            _ => m_pit + 3,
        }
    }

    /// A stone quarry's pit (the owner, 2026-12-06), squared and cut in
    /// steps: the worked ground round the lip, a face down to a ledge, a
    /// face down to the floor. A face is fresh pale stone where it is turned
    /// to the light, in shade where it is not, with the joints of the blocks
    /// cut out of it; cut blocks lie on the ledge and the floor; the
    /// derrick's boom reaches out over it, a block hanging from its tip.
    fn quarry(&self, u: f32, v: f32) -> u8 {
        if let Some(m) = self.boom(u, v) {
            return m;
        }
        let ring = u.abs().max(v.abs());
        // (The face on the side the point lies, turned in: lit where it
        // lies on the far side from the light, as a sulphur pit's wall.)
        let (fu, fv) = if u.abs() > v.abs() { (u.signum(), 0.0) } else { (0.0, v.signum()) };
        let fu = if self.mirror { -fu } else { fu };
        let lit = (-fu * self.dy + fv * self.dx) + (fu * self.dx + fv * self.dy) > 0.0;
        let along = if u.abs() > v.abs() { v } else { u };
        let joint = (along.floor() as i32).rem_euclid(3) == 0;
        let face = if !lit { M_QUARRY + 2 } else if joint { M_QUARRY + 3 } else { M_QUARRY + 1 };
        let grain = hash2((self.x + u * 7.0) as u32, (self.y + v * 7.0) as u32, 73) % 8;
        // A block lying where it was cut: two by two, on a cell of its own.
        let (cu, cv) = ((u + 9.0).div_euclid(3.0) as u32, (v + 9.0).div_euclid(3.0) as u32);
        let in_cell = (u + 9.0).rem_euclid(3.0) < 2.0 && (v + 9.0).rem_euclid(3.0) < 2.0;
        let block = in_cell && hash2(cu + self.x as u32, cv + self.y as u32, 74) % 5 == 0;
        let shade_edge = (u + 9.0).rem_euclid(3.0) >= 1.0 && (v + 9.0).rem_euclid(3.0) >= 1.0;
        if ring > 7.5 {
            if grain == 0 { M_QUARRY + 3 } else { M_QUARRY + 4 }
        } else if ring > 6.5 || (3.5..=4.5).contains(&ring) {
            face
        } else if block && ring < 6.0 && !(4.0..=5.0).contains(&ring) {
            M_QUARRY + 5 + shade_edge as u8
        } else if ring > 4.5 {
            if grain < 2 { M_QUARRY + 4 } else { M_QUARRY + 3 }
        } else if grain == 0 {
            M_QUARRY + 2
        } else {
            M_QUARRY
        }
    }

    /// A stone quarry's derrick boom, from its mast out over the pit, and
    /// the block hanging at its tip (walked under, `M_QUARRY`); and its
    /// mast and two legs back from it.
    fn boom(&self, u: f32, v: f32) -> Option<u8> {
        let near = |(au, av): (f32, f32), (bu, bv): (f32, f32)| {
            let (du, dv) = (bu - au, bv - av);
            let t = (((u - au) * du + (v - av) * dv) / (du * du + dv * dv)).clamp(0.0, 1.0);
            (u - au - du * t).hypot(v - av - dv * t) < 0.6
        };
        let (tu, tv) = DERRICK_TIP;
        if (u - tu).abs() < 1.0 && (v - tv).abs() < 1.0 {
            return Some(M_QUARRY + 5 + (u > tu && v > tv) as u8);
        }
        if (u - DERRICK_MAST.0).abs() < 1.0 && (v - DERRICK_MAST.1).abs() < 1.0 {
            return Some(M_RIDGE);
        }
        if DERRICK_LEGS.iter().any(|&l| near(DERRICK_MAST, l)) {
            return Some(M_FRAME);
        }
        near(DERRICK_MAST, DERRICK_TIP).then_some(M_QUARRY + 7)
    }

    /// A stone quarry's derrick ground: worked stone, the mast and boom and
    /// legs, the windlass's drum beside the mast, two blocks lifted out.
    fn derrick(&self, u: f32, v: f32) -> u8 {
        if let Some(m) = self.boom(u, v) {
            return m;
        }
        if (13.0..16.0).contains(&u) && (5.0..6.0).contains(&v) {
            return if u < 14.0 || u >= 15.0 { M_FRAME } else { M_LOGS };
        }
        for (bu, bv) in [(16.5, 2.5), (9.5, 4.0)] {
            if (bu..bu + 2.0).contains(&u) && (bv..bv + 2.0).contains(&v) {
                return M_QUARRY + 5 + (u >= bu + 1.0 && v >= bv + 1.0) as u8;
            }
        }
        let grain = hash2((self.x + u * 7.0) as u32, (self.y + v * 7.0) as u32, 75) % 8;
        if grain == 0 { M_QUARRY + 3 } else { M_QUARRY + 4 }
    }

    /// Is (u, v) ash by the building's own plan - a fire's bed, an oven's
    /// mouth, a forge's soot - not where a fire has charred it?
    pub fn own_ash(&self, style: u8, slots: u8, u: f32, v: f32) -> bool {
        self.material(style, slots, u, v) == M_ASH
    }

    fn material(&self, style: u8, slots: u8, u: f32, v: f32) -> u8 {
        use std::f32::consts::FRAC_1_SQRT_2;
        const L: (f32, f32) = (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
        // How much the building's front and its right-hand side face the light.
        let front = self.dx * L.0 + self.dy * L.1;
        let right = -self.dy * L.0 + self.dx * L.1;
        let roof = |style: u8, facing: f32| M_ROOF + style * ROOF_SHADES + ((1.0 - facing) * 2.0).round().clamp(0.0, 4.0) as u8;
        let parts = self.parts();
        let mine = self.kind.quarries().is_some();
        // A bridge is not built up but walked on: planks, with a rail each
        // side - and grand (`bridge_material`).
        if self.kind == Kind::Bridge {
            return self.bridge_material(style, u, v);
        }

        // (A wall's and a moat's sections draw themselves from their lines.)
        if self.kind == Kind::Moat {
            return M_MOAT;
        }
        // A powder mine: its barrel's lid in the dug earth.
        if self.kind == Kind::PowderMine {
            return if u * u + v * v < 3.0 { M_LID } else { M_CHURNED };
        }
        if self.kind.wall_line() {
            return M_WALK;
        }
        // A gatehouse: a passage of trodden earth straight through, open on
        // both sides, between two stone piers, its leaves swung back against
        // them; either side a stone tower over the wall, battlements round
        // it, its walkway of flagstones going over the top. (Of stone as its
        // wall is since 2026-11-29 - the owner: "the wall gate needs to be
        // stone"; of timber till then, stakes and planks, though the dead
        // had not burnt it since 2026-11-25.) Since 2026-11-30 (the owner:
        // "make the gate house in stone and not wood, visually") dressed
        // stone, its joints staggered - lines straight across read as
        // planks - outlined dark, a pale corner stone standing out at each
        // corner. (All of it stone wall's materials: to the dead it is the
        // wall's, `is_stone_wall`.)
        if self.kind == Kind::Gate {
            let (along, across) = (u.round() as i32, v.abs());
            let opening = 4.0;
            // The way through, as wide end to end: its leaves swung back
            // into the piers, not into it (where a soldier's way through
            // grazed them, 2026-11-30).
            if u.abs() < opening {
                return M_GATE;
            }
            if !parts.iter().any(|p| p.holds(u, v, -1.0)) {
                return M_FLAGS + 1;
            }
            if u.abs() < opening + 2.0 {
                return if u.abs() < opening + 1.5 && across > WALL_WIDTH / 2.0 - 1.0 { M_MASONRY + 1 } else { M_MASONRY };
            }
            // A corner stone: one pale block.
            if parts[1..].iter().any(|p| p.holds(u, v, 0.0)) {
                return M_MASONRY + 1;
            }
            if across > WALL_WIDTH / 2.0 + 1.0 || u.abs() > GATEHOUSE_LEN / 2.0 - 2.5 {
                // (Merlons and slits, as along the wall.)
                return if along.rem_euclid(2) == 0 { M_MASONRY + 1 } else { M_MASONRY };
            }
            // Courses 3 px deep, each block 5 long, every other course
            // set over by half a block.
            let (cu, cv) = (u + GATE_U, v + GATE_V);
            let course = (cv / 3.0).floor() as i32;
            let joint = cv.rem_euclid(3.0) < 1.0 || (cu + 2.5 * course.rem_euclid(2) as f32).rem_euclid(5.0) < 1.0;
            return if joint { M_FLAGS + 1 } else { M_FLAGS };
        }
        // A sulphur quarry's pit, rim and all, under its hoist.
        if self.kind.pit_quarry() && parts[0].holds(u, v, 0.0) {
            return self.pit(u, v);
        }
        // A stone quarry's pit and its derrick, no outline.
        if self.kind == Kind::Mine && parts[0].holds(u, v, 0.0) {
            return self.quarry(u, v);
        }
        if self.kind == Kind::Mine && parts[2].holds(u, v, 0.0) {
            return self.derrick(u, v);
        }
        // A stone circle, rim and all: no outline.
        if self.kind == Kind::StoneCircle {
            return self.circle(u, v);
        }
        // The outline runs around the whole shape, and between its parts.
        if !parts.iter().any(|p| p.holds(u, v, -1.0)) {
            let in_body = parts[0].holds(u, v, 0.0);
            let at_door = in_body && v > self.front() - 1.0 && u.abs() < 2.0;
            return if matches!(self.kind, Kind::FirePit) {
                M_STONE
            } else if self.kind.is_yard() {
                self.yard_plank(u, v)
            } else if self.kind == Kind::TrainingGround {
                // A low rail on posts all round, open at the gate in front.
                if v > 0.0 && u.abs() < 3.0 {
                    M_YARD
                } else if (u.round() as i32).rem_euclid(6) == 0 || (v.round() as i32).rem_euclid(6) == 0 {
                    M_FRAME
                } else {
                    M_RAIL
                }
            } else if let Some(f) = (0..parts.len()).find(|&k| self.walked_part(k) && parts[k].holds(u, v, 0.0) && !parts.iter().enumerate().any(|(j, p)| j != k && !self.walked_part(j) && p.holds(u, v, 0.0))) {
                // The work yard: a low rail on its outer sides, open toward
                // the door and toward the part it is before; a post at each
                // far corner. (The later floors, open all round.)
                let (yu, yv) = (u - parts[f].u, v - parts[f].v);
                let (yu, yv) = if self.yard_turned() { (-yv, yu) } else { (yu, yv) };
                let toward_door = if self.yard_turned() { yu } else { yu * parts[f].u.signum() };
                let railed = matches!(self.kind, Kind::Smithy | Kind::Weaponsmith | Kind::Smelter | Kind::Carpenter | Kind::Woodwright | Kind::Leatherworker);
                // (A carpenter's and a woodwright's rail stands on a post
                // every fourth pixel from the far corner, raised off the
                // ground - the owner, 2026-12-06.)
                let along = if toward_door > 5.5 { 5.5 - yv } else { 6.5 - toward_door };
                let posted = matches!(self.kind, Kind::Carpenter | Kind::Woodwright) && (along.round() as i32).rem_euclid(4) == 0;
                if !railed || toward_door < -5.5 || yv < -4.5 {
                    M_YARD
                } else if posted {
                    M_STAKE
                } else if toward_door > 5.5 && yv > 4.5 {
                    M_LOGS
                } else {
                    M_FRAME
                }
            } else if let Some(yard) = parts.last().filter(|y| matches!(self.kind, Kind::CannonMaker | Kind::ExplosiveStorage) && y.holds(u, v, 0.0) && !parts[..parts.len() - 1].iter().any(|p| p.holds(u, v, 0.0))) {
                // A cannon maker's and an explosive storage's yard: a low
                // rail on posts, open at the front.
                if v > 0.0 && (u - yard.u).abs() < 2.5 {
                    M_YARD
                } else if ((u - yard.u).round() as i32).rem_euclid(6) == 0 && ((v - yard.v).round() as i32).rem_euclid(6) == 0 {
                    M_FRAME
                } else {
                    M_RAIL
                }
            } else if self.kind == Kind::PavingYard && !in_body {
                // The setts' yard: a low rail on posts, open toward the shed.
                if v > -8.0 && u.abs() < 3.0 {
                    M_YARD
                } else if (u.round() as i32).rem_euclid(5) == 0 || (v.round() as i32).rem_euclid(5) == 0 {
                    M_FRAME
                } else {
                    M_RAIL
                }
            } else if self.kind == Kind::Mason && !in_body {
                // The mason's yard: open, a post at its far corners.
                if u > 33.0 && v.abs() > 11.0 { M_FRAME } else { M_YARD }
            } else if self.kind == Kind::Logistics && parts[2].holds(u, v, 0.0) && !parts[0].holds(u, v, 0.0) {
                // The cart yard: open, a post at its far corners.
                if u > 43.0 && v.abs() > 11.0 { M_FRAME } else { M_YARD }
            } else if at_door {
                M_DOOR
            } else if self.wall_window(u, v) {
                M_WINDOW
            } else if self.kind == Kind::Dock && !in_body {
                // The deck and the pier are walked on: planks railed at the sides.
                C_RAIL
            } else if (mine || self.kind == Kind::Stable) && !in_body {
                // A mine's storage yard is fenced with timber.
                M_FRAME
            } else {
                M_EDGE
            };
        }
        // A cottage's wall along the garden within its square.
        if [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|&(du, dv)| self.in_garden(u + du, v + dv)) {
            return M_EDGE;
        }
        // Which part this pixel belongs to, and where in it.
        let part = parts.iter().position(|p| p.holds(u, v, -1.0)).unwrap_or(0);
        let (pu, pv) = (u - parts[part].u, v - parts[part].v);
        // A roof is textured by nudging each pixel's shade: thatch in streaks
        // down the slope, wood shingles in staggered rows, tiles in ribs with
        // a line at each course, planks down the slope with the odd paler
        // board. `down` is the distance down the slope from the ridge or
        // peak, `along` the position across it, and `extra` any further
        // darkening. No two buildings are quite alike: the faces turned from
        // the light weather in patches.
        let seed = hash2(self.x as u32, self.y as u32, 61);
        let texture = |m: u8, style: u8, down: f32, along: f32, extra: i32| {
            let (d, a) = (down.round() as i32, along.round() as i32);
            let shade = ((m - M_ROOF) % ROOF_SHADES) as i32;
            let mut by = extra
                + match style {
                    0 => (hash2(a as u32, seed, 62) % 3 == 0 && hash2(a as u32, d as u32 / 3, seed) % 4 != 0) as i32,
                    1 => (d % 2 == 1 || (a + d / 2 * 2).rem_euclid(4) == 0) as i32,
                    2 if d % 3 == 2 => 1,
                    2 => -((a.rem_euclid(2) == 0) as i32),
                    _ if a.rem_euclid(3) == 0 => 1,
                    _ => -((hash2(a.div_euclid(3) as u32, seed, 65) % 4 == 0) as i32),
                };
            if shade >= 3 && hash2((a >> 1) as u32, (d >> 1) as u32, seed) % 6 == 0 {
                by += 1;
            }
            m - shade as u8 + (shade + by).clamp(0, ROOF_SHADES as i32 - 1) as u8
        };
        // A house's roof: four faces meeting at a peak, with the hips between them.
        let pyramid = |style: u8, extra: i32| {
            let (au, av) = (pu.abs(), pv.abs());
            if (au - av).abs() < 0.5 {
                M_RIDGE
            } else if au > av {
                texture(roof(style, right * pu.signum()), style, au, pv, extra)
            } else {
                texture(roof(style, front * pv.signum()), style, av, pu, extra)
            }
        };
        // Gabled roofs with the texture of their material.
        let gable_u = |style: u8| if pv.abs() < 0.5 { M_RIDGE } else { texture(roof(style, front * pv.signum()), style, pv.abs(), pu, 0) };
        let gable_v = |style: u8| if pu.abs() < 0.5 { M_RIDGE } else { texture(roof(style, right * pu.signum()), style, pu.abs(), pv, 0) };
        // Stone laid in blocks, with a line of mortar every third pixel.
        let masonry = if ((pu.round() + pv.round()) as i32).rem_euclid(3) == 0 { M_MORTAR } else { M_STONE };
        // A round thing: bright on the side toward the light, dark on the other.
        let lit = (pu * right + pv * front) > 0.0;
        match (self.kind, part) {
            // Embers in a bed of ash, ringed with coursed stone.
            (Kind::FirePit, _) => {
                let r2 = pu * pu + pv * pv;
                if r2 < 6.5 {
                    M_EMBER
                } else if r2 < 20.0 {
                    M_ASH
                } else {
                    masonry
                }
            }
            (Kind::Bridge, _) => C_BRIDGE,
            // Tiles over stone, two chimneys behind.
            (Kind::TownHouse, _) => {
                // Pixel centres fall on whole local coordinates, so every bound
                // here lies half a pixel between them.
                if ((-16.5..-13.5).contains(&pu) || (12.5..15.5).contains(&pu)) && (-8.5..-5.5).contains(&pv) {
                    M_CHIMNEY
                } else if pv.abs() < 0.5 {
                    M_RIDGE
                } else {
                    texture(roof(style, front * pv.signum()), style, pv.abs(), pu, 0)
                }
            }
            // A cottage, in one of four shapes on the same plot (`Pose::house_shape`):
            // under a hipped roof (twice); an L, a gabled house across the back
            // and a gabled wing down to the door, a woodshed in the corner
            // between; or a gabled house with a woodshed lean-to along a side.
            // Soot round the chimney.
            (Kind::House, _) => {
                let (shape, flip) = self.house_shape();
                // Across the house, mirrored for some: the door stays in the middle.
                let qu = if flip { -pu } else { pu };
                // The chimney at the back, on the house's own side of a narrow one.
                let stack = if shape == 2 { -6.0 } else { 5.0 };
                let chimney = (qu - stack).abs() < 1.5 && (-8.5..-5.5).contains(&pv);
                let soot = (qu - stack).abs() < 2.5 && (pv + 7.0).abs() < 2.5;
                let across = |centre: f32| {
                    let d = pv - centre;
                    if d.abs() < 0.5 { M_RIDGE } else { texture(roof(style, front * d.signum()), style, d.abs(), pu, soot as i32) }
                };
                let along = |centre: f32| {
                    let d = qu - centre;
                    let facing = right * d.signum() * if flip { -1.0 } else { 1.0 };
                    if d.abs() < 0.5 { M_RIDGE } else { texture(roof(style, facing), style, d.abs(), pv, 0) }
                };
                if chimney {
                    M_CHIMNEY
                } else {
                    match shape {
                        1 if pv > 0.5 => along(-3.5),
                        1 => across(-4.5),
                        2 => along(-3.5),
                        4 if pv > 0.5 => along(0.0),
                        4 => across(-4.5),
                        _ => pyramid(style, soot as i32),
                    }
                }
            }
            // The barn under planks, and beside it the silo: its golden cap
            // within a dark rim, the wall lit on one side.
            (Kind::Farm, 0) => gable_u(3),
            // The shed, under shingles, its ridge along its length.
            (Kind::Farm, 2) => {
                let Shape::Rect(hw, hd) = parts[2].shape else { return M_FRAME };
                if hw >= hd { gable_u(1) } else { gable_v(1) }
            }
            (Kind::Farm, _) => {
                let r = (pu * pu + pv * pv).sqrt();
                if r < 2.5 {
                    M_HAY
                } else if r < 3.5 {
                    M_SILO + 1
                } else {
                    M_SILO + !lit as u8
                }
            }
            // The cabin under shingles, and the cutting line under a long
            // shingled roof, its ridge along it (the owner, 2026-12-06; logs
            // end to end between poles till then).
            (Kind::Woodcutter, 0) => gable_u(1),
            (Kind::Woodcutter, _) => gable_v(1),
            // The round hut under a cone of thatch, and the tent of hides sewn in strips.
            (Kind::Forager, 0) => {
                let d = (pu * pu + pv * pv).sqrt();
                if d < 1.5 { M_RIDGE } else { texture(roof(0, (pu * right + pv * front) / d), 0, d, pv.atan2(pu) * d, 0) }
            }
            (Kind::Forager, _) => {
                if pu.abs() < 0.5 {
                    M_RIDGE
                } else if (pv.round() as i32).rem_euclid(4) == 0 {
                    M_SILO + 1
                } else {
                    M_HIDE
                }
            }
            // The hunter's lodge: a log cabin under shingles, and a frame of
            // poles with the hides of the last kills stretched on it.
            // The hay cutter's shed, and its stack: rings of hay round a
            // darker crown.
            (Kind::HayCutter, 0) => gable_u(1),
            (Kind::HayCutter, _) => {
                let d = (pu * pu + pv * pv).sqrt();
                if d < 1.2 || (d.round() as i32).rem_euclid(3) == 0 { M_SILO + 1 } else { M_HAY }
            }
            (Kind::Hunter, 0) => gable_u(1),
            (Kind::Hunter, _) => {
                if pu.abs() > 3.5 || (pv.round() as i32).rem_euclid(4) == 0 { M_FRAME } else { M_HIDE }
            }
            // Stone walls around a black shaft.
            // The shaft house: walls of coursed stone round a timber collar and
            // the black shaft.
            // A sulphur quarry's hut and sheds.
            (Kind::SulphurMine | Kind::CrystalMine, 2..) => gable_v(1),
            (Kind::Mine | Kind::CoalMine | Kind::IronMine, 0) => {
                let ring = pu.abs().max(pv.abs());
                if ring < 2.5 {
                    M_ASH
                } else if ring < 3.5 {
                    M_FRAME
                } else {
                    masonry
                }
            }
            // The headframe: the winding wheel, a timber ring and eight pale
            // spokes over the dark of the shaft, a dark hub.
            (Kind::Mine | Kind::CoalMine | Kind::IronMine, 2) => {
                let r2 = pu * pu + pv * pv;
                if r2 < 1.0 {
                    M_RIDGE
                } else if r2 > 16.0 || pu.abs() < 0.5 || pv.abs() < 0.5 || (pu.abs() - pv.abs()).abs() < 0.5 {
                    M_FRAME
                } else {
                    M_ASH
                }
            }
            (Kind::Mine | Kind::CoalMine | Kind::IronMine, 3 | 4 | 5) => gable_v(1),
            // The yard: MINE_YARD_SLOTS slots, two by two, each a block of
            // what was dug once it is full (three in a row before 2026-11-24).
            (Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine, _) => {
                let slot = (pu >= 0.0) as u8 + 2 * (pv >= 0.0) as u8;
                let middle = (pu.abs() - 3.25).abs() < 1.5 && (pv.abs() - 2.25).abs() < 1.0;
                if slot >= slots {
                    M_SITE
                } else {
                    match self.kind {
                        Kind::Mine => M_CUT_STONE + !middle as u8,
                        Kind::IronMine => M_RUST + !middle as u8,
                        Kind::SulphurMine => M_SULPHUR + !middle as u8,
                        Kind::CrystalMine => M_CRYSTAL + !middle as u8,
                        _ if middle => M_ORE,
                        _ => M_ASH,
                    }
                }
            }
            // An alehouse's hall: its own roof, a chimney at the back.
            (Kind::Alehouse, 0) => {
                if (-8.5..-5.5).contains(&pu) && (-6.5..-3.5).contains(&pv) {
                    M_CHIMNEY
                } else {
                    gable_u(style)
                }
            }
            // Its tower under a red cap tiled in rings; its wing gabled front
            // to back; its lean-to of planks sloping away from the hall.
            (Kind::Alehouse, 1) => match self.layout() {
                0 => {
                    // (The stone wall shows round the eaves of its cap.)
                    let d = (pu * pu + pv * pv).sqrt();
                    if d >= 6.0 {
                        masonry
                    } else if d < 1.5 {
                        M_RIDGE
                    } else {
                        texture(roof(2, (pu * right + pv * front) / d), 2, d, pv.atan2(pu) * d, 0)
                    }
                }
                1 => gable_v(style),
                _ => texture(roof(3, -right), 3, 4.5 - pu, pv, 0),
            },
            // The kitchen behind: shingles, and the oven's chimney.
            (Kind::Alehouse, _) => {
                if (2.5..5.5).contains(&pu) && (-3.5..-0.5).contains(&pv) {
                    M_CHIMNEY
                } else {
                    gable_u(1)
                }
            }
            // A round tower under a red cap tiled in rings, and the shed beside it.
            (Kind::Mill, 0) => {
                let d = (pu * pu + pv * pv).sqrt();
                if d < 1.5 { M_RIDGE } else { texture(roof(2, (pu * right + pv * front) / d), 2, d, pv.atan2(pu) * d, 0) }
            }
            // The mill's sack bay.
            (Kind::Mill, 2) => M_YARD,
            (Kind::Mill, _) => gable_v(1),
            // The bakehouse, and behind it the oven of coursed stone with its fire showing.
            (Kind::Bakery, 0) => gable_u(1),
            // The floor before the oven: the table on its far side, the
            // firewood stacked by the oven, the cooling rack along the front.
            (Kind::Bakery, 2) => match (pu.round() as i32, pv.round() as i32) {
                (5..=6, -2..=1) => M_FRAME,
                (5..=6, -5..=-3) => M_LOGS,
                (-2..=3, 4..=5) => M_FRAME,
                _ => M_YARD,
            },
            (Kind::Bakery, _) => {
                if pu * pu + pv * pv < 6.5 {
                    M_EMBER
                } else {
                    masonry
                }
            }
            // A striped awning, the stall's own colour, the stripes two pixels wide.
            (Kind::Market, _) => {
                if ((pu / 2.0).floor() as i32).rem_euclid(2) == 0 {
                    M_HIDE
                } else {
                    [M_BANNER, M_HAY, M_RUST][(hash2(self.x as u32, self.y as u32, 0x6D) % 3) as usize]
                }
            }
            // A dark-roofed workshop, its planks sooted in bands, and the forge
            // of coursed stone with its fire showing.
            // The work yard before the forge: trodden earth, the anvil in the
            // middle, the quenching trough at the far side, coal by the
            // forge's mouth, the rack for bars and tools along the front -
            // and at a weaponsmith's a grindstone and a stand for mail.
            (Kind::Smithy | Kind::Weaponsmith, 2) => {
                let (pu, pv) = if self.yard_turned() { (-pv, pu) } else { (pu, pv) };
                let (au, av) = (pu.round() as i32, pv.round() as i32);
                match (au, av) {
                    (-1 | 0, 0) => M_ORE,
                    (5, 1..=2) => M_WELL,
                    (4..=5, 0..=3) => M_FRAME,
                    (4..=5, -4..=-3) => M_ASH,
                    (-5..=-1, 4) => M_FRAME,
                    (-4, -4) if self.kind == Kind::Weaponsmith => M_STONE,
                    (-5 | -3, -4) if self.kind == Kind::Weaponsmith => M_FRAME,
                    (1, 4) if self.kind == Kind::Weaponsmith => M_ORE,
                    _ => M_YARD,
                }
            }
            // The smelter's floor before the furnace: a heap of ore, one of
            // coal, the slag thrown aside.
            (Kind::Smelter, 2) => match (pu.round() as i32, pv.round() as i32) {
                (-5..=-4, 3..=4) => M_ORE,
                (4..=5, -3..=-2) => M_ASH,
                (4..=5, 2..=3) => M_SPOIL,
                _ => M_YARD,
            },
            // The carpenter's and the woodwright's: at the back a log on the
            // sawhorse (the owner, 2026-12-06: a "såg bock"), its cut ends
            // pale, each trestle's legs a bar across under it; a box in the
            // corner between the workshop and the store, its lid in two
            // boards; the bench; and a cart's frame being built, open.
            // (Square to the world, set on a pixel's corner its pixels lie
            // half way between whole `pu` and `pv`, which round past 0; on
            // a pixel's middle, on them. The box, three by three either
            // way, is by where they lie.)
            (Kind::Carpenter | Kind::Woodwright, 2) => match (pu.round() as i32, pv.round() as i32) {
                _ if pu > 2.5 && pv < -1.5 => if (pv + 3.25).abs() < 0.5 { M_BARREL } else { M_BARREL + 1 },
                (-5 | 2, -3) => M_BARREL + 1,
                (-4..=1, -3) => M_LOGS,
                (-4 | 1, -4 | -2) => M_STAKE,
                (-5..=-3, 3..=4) => M_FRAME,
                (3..=4, 3) => M_YARD,
                (2..=5, 2..=4) => M_FRAME,
                _ => M_YARD,
            },
            // The leatherworker's: a cutting table with leather laid out on
            // it, and the bench where the pieces are sewn.
            (Kind::Leatherworker, 2) => match (pu.round() as i32, pv.round() as i32) {
                (3, -2) => M_RUST,
                (2..=4, -3..=-1) => M_FRAME,
                (-4..=-2, 2) => M_LOGS,
                _ => M_YARD,
            },
            (Kind::Smithy, 0) => {
                if (pu.round() as i32).rem_euclid(6) < 2 {
                    M_ASH
                } else {
                    gable_u(3)
                }
            }
            // The smelter: a sooted plank workshop, and the round furnace of
            // coursed stone with the glow at its mouth.
            (Kind::Smelter, 0) => {
                if (pu.round() as i32).rem_euclid(5) < 2 {
                    M_ASH
                } else {
                    gable_u(3)
                }
            }
            (Kind::Smelter, _) => {
                let r2 = pu * pu + pv * pv;
                if r2 < 3.0 {
                    M_EMBER
                } else if r2 < 8.0 {
                    M_ASH
                } else {
                    masonry
                }
            }
            // The burner's tent: canvas over a ridge pole; and the kiln's
            // bare, blackened earth (what is stacked on it is drawn over).
            (Kind::CharcoalBurner, 0) => {
                if pu.abs() < 0.5 {
                    M_RIDGE
                } else if pu * right > 0.0 {
                    M_HIDE
                } else {
                    M_LOGS
                }
            }
            (Kind::CharcoalBurner, _) => {
                if pu * pu + pv * pv > 81.0 {
                    M_SPOIL
                } else {
                    M_ASH
                }
            }
            // The stable; and the barn, a plank roof with its ridge front to
            // back and the hay showing at its loft door.
            // The shearing shed under thatch, and the fold, a plank roof
            // with hay at its loft door.
            // The sty under planks, and its feed shed with the grain sacks
            // showing at the door.
            // The coop under thatch.
            (Kind::PigFarm, 0) => gable_u(1),
            (Kind::PigFarm, _) => {
                if pu.abs() < 2.0 && pv > 5.5 {
                    M_SILO + 1
                } else {
                    gable_v(1)
                }
            }
            (Kind::SheepFarm, 0) => gable_u(0),
            (Kind::SheepFarm, _) => {
                if pu.abs() < 2.0 && pv > 5.5 {
                    M_HAY
                } else {
                    gable_v(3)
                }
            }
            (Kind::Stable, 0) => gable_u(1),
            (Kind::Stable, _) => {
                if pu.abs() < 2.5 && pv > 7.5 {
                    M_HAY
                } else {
                    gable_v(3)
                }
            }
            // The brewhouse under planks with its chimney, and the copper vats:
            // bright on the side toward the light, the mash dark within.
            (Kind::Brewery, 0) => {
                if (-7.5..-4.5).contains(&pu) && (-5.5..-2.5).contains(&pv) {
                    M_CHIMNEY
                } else {
                    gable_u(3)
                }
            }
            // The vats' floor.
            (Kind::Brewery, k) if self.floor_part() == Some(k) => M_YARD,
            (Kind::Brewery, _) => {
                if pu * pu + pv * pv < 2.5 {
                    M_ASH
                } else if lit {
                    M_VAT
                } else {
                    M_RUST + 1
                }
            }
            (Kind::Smithy, _) => {
                if pu.abs() < 1.5 && pv.abs() < 1.5 {
                    M_EMBER
                } else {
                    masonry
                }
            }
            // Trodden earth inside its planks; what is stored there is
            // drawn over it.
            (Kind::StorageYard | Kind::Yard, _) => {
                if parts[0].holds(u, v, -2.0) { M_YARD } else { self.yard_plank(u, v) }
            }
            // The training ground: trodden earth; a row of pells across its
            // back, bound in straw, a rack of spears behind them and a butt
            // of straw in each back corner; a banner by the gate.
            (Kind::TrainingGround, _) => {
                let file = ((pu + 17.5) / 5.0).round() * 5.0 - 17.5;
                if (pv - PELLS_V).abs() < 1.0 && (pu - file).abs() < 1.0 && pu.abs() < 19.0 {
                    if (pu - file).abs() < 0.5 && pv < PELLS_V { M_FRAME } else { M_HAY }
                } else if pv < -19.0 && pu.abs() < 15.0 && (pu.round() as i32).rem_euclid(2) == 0 {
                    M_FRAME
                } else if (pu.abs() - 18.5).powi(2) + (pv + 19.0).powi(2) < 3.0 {
                    M_HAY
                } else if (pu + 19.5).abs() < 1.0 && (pv - 19.0).abs() < 1.5 {
                    M_BANNER
                } else {
                    M_YARD
                }
            }
            // (Drawn above, before the outline.)
            (Kind::StoneWall | Kind::Gate | Kind::Rampart, _) => M_WALK,
            (Kind::Moat, _) => M_MOAT,
            (Kind::Stakes | Kind::PowderMine, _) => M_CHURNED,
            // (Drawn above, before the outline: `circle`.)
            (Kind::StoneCircle, _) => self.circle(pu, pv),
            // (Never stamped: `Kind::Stack`.)
            (Kind::Stack, _) => M_YARD,
            // The tower's platform, of stone since 2026-11-30 (the owner;
            // of planks within a parapet of stakes, on log bastions, till
            // then): flagstones within battlements, a merlon at each corner,
            // the ladder's hatch in the middle. (A ballista's is the same;
            // the bolt-thrower on it is drawn turning to its aim.)
            // The bastions and the boxes: stone in courses, every other one
            // catching the light.
            // A ballista's tower: an octagon of stone, battlements round
            // flagstones, the ladder's hatch by the door. (Its bolt-thrower
            // is drawn turning to its aim.)
            (Kind::Ballista, _) => {
                let d = pu.abs().max(pv.abs()).max((pu.abs() + pv.abs()) * std::f32::consts::FRAC_1_SQRT_2);
                if d > 10.5 {
                    if ((pu.round() + pv.round()) as i32).rem_euclid(2) == 0 { M_MASONRY + 1 } else { M_MASONRY }
                } else if d > 9.0 {
                    M_MASONRY
                } else if pu.abs() < 1.5 && (pv - 6.5).abs() < 1.5 {
                    M_GATE
                } else if (pv.round() as i32).rem_euclid(3) == 0 {
                    M_FLAGS + 1
                } else {
                    M_FLAGS
                }
            }
            (Kind::Tower, 1..) => {
                if (pv.round() as i32).rem_euclid(2) == 0 { M_MASONRY + 1 } else { M_MASONRY }
            }
            // A mage tower: the cannon tower's round of stone, a red rune
            // cut in every sixth stone of its battlements, the red crystal
            // in its middle; round it its five rune stones, each a red rune
            // in grey stone (the owner, 2026-12-01).
            (Kind::MageTower, 0) => {
                let r2 = pu * pu + pv * pv;
                if r2 > 90.0 {
                    let k = (pu.round() as i32 * 3 + pv.round() as i32 * 7).rem_euclid(11);
                    if k == 0 { M_RUNE } else if ((pu.round() + pv.round()) as i32).rem_euclid(2) == 0 { M_MASONRY + 1 } else { M_MASONRY }
                } else if r2 > 64.0 {
                    M_MASONRY
                } else if r2 < 2.5 {
                    M_RUNE
                } else if pu.abs() < 1.5 && (pv - 5.5).abs() < 1.5 {
                    M_GATE
                } else if (pv.round() as i32).rem_euclid(3) == 0 {
                    M_FLAGS + 1
                } else {
                    M_FLAGS
                }
            }
            (Kind::MageTower, _) => {
                if pu.abs() < 0.6 && pv.abs() < 1.1 { M_RUNE } else { M_STONE }
            }
            // A thunder mortar: a low round wall of stone with a red rune
            // in every few stones, flagstones within, and in the middle the
            // squat iron mortar, its black bore up (its flash: `cannons_pass`).
            (Kind::ThunderMortar, _) => {
                let r2 = pu * pu + pv * pv;
                if r2 > 110.0 {
                    let k = (pu.round() as i32 * 5 + pv.round() as i32 * 3).rem_euclid(9);
                    if k == 0 { M_RUNE } else { M_MASONRY }
                } else if r2 < 2.5 {
                    M_CRYSTAL_PIT
                } else if r2 < 20.0 {
                    M_ORE
                } else if (pv.round() as i32).rem_euclid(3) == 0 {
                    M_FLAGS + 1
                } else {
                    M_FLAGS
                }
            }
            // A cannon tower: a round tower of stone - battlements round a
            // floor of flagstones, the ladder's hatch by the door. (The
            // cannon on it is drawn turning to its aim.)
            (Kind::CannonTower, _) => {
                let r2 = pu * pu + pv * pv;
                if r2 > 110.0 {
                    if ((pu.round() + pv.round()) as i32).rem_euclid(2) == 0 { M_MASONRY + 1 } else { M_MASONRY }
                } else if r2 > 82.0 {
                    M_MASONRY
                } else if pu.abs() < 1.5 && (pv - 6.5).abs() < 1.5 {
                    M_GATE
                } else if (pv.round() as i32).rem_euclid(3) == 0 {
                    M_FLAGS + 1
                } else {
                    M_FLAGS
                }
            }
            (Kind::Tower, _) => {
                let (au, av) = (pu.abs(), pv.abs());
                if au > 9.0 && av > 9.0 {
                    M_MASONRY + 1
                } else if au > 9.0 || av > 9.0 {
                    if ((pu + pv).round() as i32).rem_euclid(2) == 0 { M_MASONRY + 1 } else { M_MASONRY }
                } else if au < 1.5 && av < 1.5 {
                    M_GATE
                } else if (pv.round() as i32).rem_euclid(3) == 0 {
                    M_FLAGS + 1
                } else {
                    M_FLAGS
                }
            }
            // The weaponsmith's under shingles, its forge of coursed stone.
            (Kind::Weaponsmith, 0) => gable_u(1),
            (Kind::Weaponsmith, _) => {
                if pu.abs() < 1.5 && pv.abs() < 1.5 { M_EMBER } else { masonry }
            }
            // The arrowsmith's under thatch; in the lean-to, shafts drying in racks.
            (Kind::Arrowsmith, 0) => gable_u(0),
            // The lean-to: drying racks of shafts along its back, the
            // fletching bench along its far side, trodden earth between.
            (Kind::Arrowsmith, _) => {
                let far = pu * parts[1].u.signum();
                if pv < -4.5 {
                    if (pu.round() as i32).rem_euclid(3) == 0 { M_FRAME } else if (pv.round() as i32).rem_euclid(2) == 0 { M_LOGS } else { M_BARREL }
                } else if far > 2.5 && pv > -2.5 && pv < 5.5 {
                    M_FRAME
                } else {
                    M_YARD
                }
            }
            // The armory: tiles within thick walls of coursed stone.
            (Kind::Armory, _) => {
                if pu.abs() > 11.5 || pv.abs() > 7.5 { masonry } else { gable_u(2) }
            }
            // The kitchen tent: a long tent of canvas on its ridge pole, lit
            // on one side; at its open end the pot over a fire in stones.
            (Kind::FieldCamp, _) => {
                let r2 = (pu - 4.5).powi(2) + pv * pv;
                if r2 < 1.0 {
                    M_EMBER
                } else if r2 < 3.5 {
                    M_STONE
                } else if pu > 2.5 {
                    M_ASH
                } else if pv.abs() < 0.5 {
                    M_FRAME
                } else if pu < -5.5 || pv.abs() > 3.5 {
                    M_EDGE
                } else if (pv > 0.0) == lit {
                    M_HIDE
                } else {
                    M_SPOIL
                }
            }
            // A tent for four: canvas over a ridge pole running to its door,
            // which is a dark slit at the front.
            (Kind::Tent, _) => {
                if pv > 2.5 && pu.abs() < 1.0 {
                    M_EDGE
                } else if pu.abs() < 0.5 {
                    M_FRAME
                } else if (pu > 0.0) == lit {
                    M_HIDE
                } else {
                    M_SPOIL
                }
            }
            // A camp fire: embers on ash in a ring of loose stones.
            (Kind::CampFire, _) => {
                let r2 = pu * pu + pv * pv;
                if r2 < 1.0 {
                    M_EMBER
                } else if r2 < 2.5 || (pu.round() + pv.round()) as i32 % 2 != 0 {
                    M_ASH
                } else {
                    M_STONE
                }
            }
            // A wood pile: split logs stacked, their ends showing.
            (Kind::WoodPile, _) => {
                if (pv.round() as i32).rem_euclid(3) == 0 { M_BARREL + 1 } else { M_LOGS }
            }
            // A black powder maker's: tiles within walls of coursed stone;
            // at its side the mill's round trough, black with powder, the
            // runner's beam across it.
            (Kind::PowderMaker, 0) => {
                if pu.abs() > 7.5 || pv.abs() > 5.5 { masonry } else { gable_u(2) }
            }
            (Kind::PowderMaker, _) => {
                let r2 = pu * pu + pv * pv;
                if r2 > 13.0 {
                    masonry
                } else if r2 < 1.5 || pu.abs() < 0.6 {
                    M_FRAME
                } else {
                    M_ORE
                }
            }
            // A cannon maker's: the foundry under tiles within stone walls;
            // its furnace, embers in ash in a ring of stone; and the yard, a
            // cannon on its trestles at the back.
            (Kind::CannonMaker, 0) => {
                if pu.abs() > 10.5 || pv.abs() > 6.5 { masonry } else { gable_u(2) }
            }
            (Kind::CannonMaker, 1) => {
                let r2 = pu * pu + pv * pv;
                if r2 < 4.0 {
                    M_EMBER
                } else if r2 < 11.0 {
                    M_ASH
                } else {
                    masonry
                }
            }
            (Kind::CannonMaker, _) => {
                if (pv + 4.5).abs() < 2.0 && (pu.abs() - 2.5).abs() < 0.6 {
                    M_FRAME
                } else if (pv + 4.5).abs() < 1.0 && pu.abs() < 4.0 {
                    M_ORE
                } else {
                    M_YARD
                }
            }
            // A bomb forge under shingles; its hearth at the side, embers
            // in coursed stone.
            (Kind::BombForge, 0) => gable_u(1),
            (Kind::BombForge, _) => {
                if pu.abs() < 1.5 && pv.abs() < 1.5 { M_EMBER } else { masonry }
            }
            // An explosive storage: a shed of stone under tiles, and its
            // yard of trodden earth (the barrels and shells: `piles`).
            (Kind::ExplosiveStorage, 0) => {
                if pu.abs() > 4.0 || pv.abs() > 7.0 { masonry } else { gable_v(2) }
            }
            (Kind::ExplosiveStorage, _) => M_YARD,
            // An arrow supply: a box of planks, a lid of shingles.
            (Kind::ArrowSupply, _) => {
                if pu.abs() > 4.5 || pv.abs() > 3.0 { M_FRAME } else { gable_u(1) }
            }
            // A garrison's hall under shingles, its gable ends of stone.
            (Kind::Garrison, 0) => {
                if pu.abs() > 15.5 { masonry } else { gable_u(1) }
            }
            // The weaver's cottage under thatch; in the lean-to the loom, its
            // frame round the warp and the cloth woven so far.
            // The spinner's cottage under thatch; in the lean-to the wheel,
            // its rim and spokes, and the raw wool heaped before it.
            // The mushroom farm's shed under thatch; its yard of trodden
            // earth, and on it two racks: a pole, and the logs leaned on it
            // a pixel apart, white and brown caps growing out of them.
            (Kind::MushroomFarm, 0) => gable_u(0),
            (Kind::MushroomFarm, _) => {
                let (au, av) = (pu.round() as i32, pv.round() as i32);
                let rack = match av {
                    -6 | -2 => Some(true),
                    -5 | -4 | -1 | 0 => Some(false),
                    _ => None,
                };
                match rack {
                    Some(_) if au.abs() > 6 => M_YARD,
                    Some(true) => M_FRAME,
                    Some(false) if au.rem_euclid(2) == 1 => M_YARD,
                    Some(false) => match hash2((self.x as i32 * 64 + au) as u32, (self.y as i32 * 64 + av) as u32, 0x3B) % 5 {
                        0 => M_LIME,
                        1 => M_RUST,
                        _ => M_LOGS,
                    },
                    None => M_YARD,
                }
            }
            (Kind::Spinner, 0) => gable_u(0),
            (Kind::Spinner, _) => {
                let (wu, wv) = (pu, pv + 1.5);
                let r2 = wu * wu + wv * wv;
                if pu.abs() > 4.0 || pv.abs() > 4.5 {
                    M_FRAME
                } else if (3.2..=7.8).contains(&r2) || (r2 < 7.8 && (wu.abs() < 0.5 || wv.abs() < 0.5)) {
                    M_FRAME
                } else if pv > 2.0 {
                    M_LIME
                } else {
                    M_HIDE
                }
            }
            (Kind::Weaver, 0) => gable_u(0),
            (Kind::Weaver, _) => {
                if pu.abs() > 4.5 || pv.abs() > 5.0 || (pv.round() as i32).rem_euclid(5) == 0 {
                    M_FRAME
                } else if (pu.round() as i32).rem_euclid(2) == 0 {
                    M_LIME
                } else {
                    M_HIDE
                }
            }
            // The clay pit's tool shed under thatch; the pit, the dug earth
            // round its rim and the wet clay cut in streaks.
            (Kind::ClayPit, 0 | 1) => gable_u(0),
            (Kind::ClayPit, _) => {
                // (Its corners rounded, the dug earth filling them: since 2026-11-20.)
                let (cu, cv) = (pu.abs() - 9.0 + 4.0, pv.abs() - 8.0 + 4.0);
                let corner = cu > 0.0 && cv > 0.0 && cu * cu + cv * cv > 16.0;
                if pu.abs() > 9.0 || pv.abs() > 8.0 || corner {
                    M_TRENCH
                } else if ((pu + pv).round() as i32).rem_euclid(4) == 0 {
                    M_RUST
                } else {
                    M_RUST + 1
                }
            }
            // The tile kiln's workshop under its own tiles; the round brick
            // kiln, its rim of stone, a ring of mortar, the smoke hole at
            // the top and the fire mouth glowing in front; racks of tiles
            // drying.
            (Kind::TileKiln, 0) => gable_u(2),
            (Kind::TileKiln, 1) => {
                let r2 = pu * pu + pv * pv;
                if pv > 3.5 && pu.abs() < 1.5 {
                    M_EMBER
                } else if r2 > 30.0 {
                    M_STONE
                } else if r2 < 2.5 {
                    M_ASH
                } else if (7.0..12.0).contains(&r2) {
                    M_MORTAR
                } else {
                    M_RUST
                }
            }
            (Kind::TileKiln, _) => {
                if (pv.round() as i32).rem_euclid(3) == 0 {
                    M_FRAME
                } else {
                    roof(2, 0.5)
                }
            }
            // The leatherworker's under shingles; a rack of poles with cut leather hung on it.
            (Kind::Leatherworker, 0) => gable_u(1),
            (Kind::Leatherworker, _) => {
                if pu.abs() > 3.5 || (pv.round() as i32).rem_euclid(4) == 0 { M_FRAME } else { M_RUST }
            }
            // The tannery: a plank shed; a frame of hides drying; the floor,
            // with the scraping beam and the six barrels - staves lit on the
            // side toward the light, open at the top on what each holds.
            (Kind::Tannery, 0) => gable_u(3),
            (Kind::Tannery, 1) => {
                if pu.abs() > 3.5 || (pv.round() as i32).rem_euclid(4) == 0 { M_FRAME } else { M_HIDE }
            }
            (Kind::Tannery, _) => {
                let barrel = TANNERY_BARRELS.iter().find(|((bu, bv), _)| (pu - bu).powi(2) + (pv - bv).powi(2) < 6.25);
                match barrel {
                    Some(&((bu, bv), _)) if (pu - bu).powi(2) + (pv - bv).powi(2) >= 2.5 => {
                        if ((pu - bu) * right + (pv - bv) * front) > 0.0 { M_BARREL + 1 } else { M_BARREL }
                    }
                    Some(&(_, inside)) => inside,
                    None => match (pu.round() as i32, pv.round() as i32) {
                        (5..=8, -5) => M_LOGS,
                        _ => M_YARD,
                    },
                }
            }
            // The paving yard: a tool shed under shingles; behind it trodden
            // earth, three stacks of setts in coursed rows, and a heap of
            // sand to bed them in.
            (Kind::PavingYard, 0) => gable_u(1),
            (Kind::PavingYard, _) => {
                let stack = ((pu / 7.0).round() * 7.0 - pu).abs() < 2.5 && pu.abs() < 10.0 && (pv - 1.5).abs() < 3.0;
                if stack {
                    if ((pu + 0.5).floor() as i32 + (pv + 0.5).floor() as i32).rem_euclid(2) == 0 { M_STONE } else { M_MASONRY }
                } else if (pu - 6.0).powi(2) + (pv + 5.0).powi(2) < 5.0 {
                    M_SPOIL
                } else {
                    M_YARD
                }
            }
            // The garrison's drill yard (the swordsmen's until 2026-11-26):
            // trodden earth, a row of pells - posts to cut at.
            (Kind::Garrison, _) => {
                if ((pu / 6.0).round() * 6.0 - pu).abs() < 1.0 && (pv + 3.0).abs() < 1.0 { M_FRAME } else { M_PADDOCK }
            }
            // The workshop, and its open lean-to: a plank floor, a sawhorse
            // with a log across it.
            // The cart shed under planks, and the stable behind it.
            // The cart house under clay tiles, a wide door for the cart; the
            // cistern a ring of coursed stone round the water.
            (Kind::FireBrigade, 0) => gable_u(2),
            (Kind::FireBrigade, _) => {
                if pu * pu + pv * pv >= 7.0 { masonry } else { M_WELL }
            }
            (Kind::Logistics, 2) => M_YARD,
            // The mason's lodge under shingles, and its yard.
            (Kind::Mason, 0) => gable_u(1),
            (Kind::Mason, _) => M_YARD,
            (Kind::Logistics, _) => gable_u(3),
            (Kind::Carpenter | Kind::Woodwright, 0) => gable_u(3),
            (Kind::Carpenter | Kind::Woodwright, _) => {
                if pu.abs() < 0.6 && (-4.5..4.5).contains(&pv) {
                    M_LOGS
                } else if (pv.abs() - 2.0).abs() < 0.6 && pu.abs() < 2.5 {
                    M_FRAME
                } else if (pu.round() as i32).rem_euclid(3) == 0 {
                    M_BARREL + 1
                } else {
                    M_BARREL
                }
            }
            // The fishers' hut; the deck, its planks laid along the shore;
            // and the pier, planks laid across it.
            (Kind::Dock, 0) => gable_u(1),
            // The smokehouse: a little shed of dark planks, its smoke hole in
            // the middle of the roof.
            (Kind::Dock, 3) => {
                if pu.abs() < 1.0 && pv.abs() < 1.0 { M_CHIMNEY } else { gable_u(3) }
            }
            // The deck and the pier: planks, walked on like a bridge's, so the
            // fishers go out along them to their boats.
            (Kind::Dock, _) => C_BRIDGE,
            // A long shed: a plank roof crossed by beams.
            // The barn: one gable of shingles along its length, as the
            // forester's cabin (the owner, 2026-12-06: its plank roof's
            // cross beams read as an indoor floor seen from above).
            (Kind::Warehouse, _) => gable_u(1),
            // A cross: the wing with the entrance, and the long hall across it,
            // tiled within walls of coursed stone; a chimney on the hall and
            // its windows along the front.
            (Kind::TownHall, 0) => {
                if pu.abs() > 7.5 || pv.abs() > 17.5 {
                    masonry
                } else {
                    gable_v(2)
                }
            }
            (Kind::TownHall, _) => {
                if pu.abs() > 25.5 || pv.abs() > 9.5 {
                    masonry
                } else if (-19.5..-16.5).contains(&pu) && (-7.5..-4.5).contains(&pv) {
                    M_CHIMNEY
                } else {
                    gable_u(2)
                }
            }
            // The town planner: a tiled office within stone walls, its roof
            // hipped to a peak; the round room out of the back under a cap
            // tiled in rings, within its own ring of stone, a banner at its top.
            (Kind::TownPlanner, _) => {
                let (bu, bv) = (u, v - PLANNER_BAY.0);
                let d = (bu * bu + bv * bv).sqrt();
                if d < 1.5 {
                    M_BANNER
                } else if d < PLANNER_BAY.1 - 2.0 {
                    texture(roof(2, (bu * right + bv * front) / d), 2, d, bv.atan2(bu) * d, 0)
                } else if d < PLANNER_BAY.1 - 0.5 || u.abs() > 7.5 || v.abs() > 7.5 {
                    masonry
                } else {
                    pyramid(2, 0)
                }
            }
        }
    }

    /// The centre of the first navigation cell in front of the door that is
    /// entirely free of this building, other buildings and water.
    pub fn find_door(&self, world: &World) -> Option<(u16, u16)> {
        let front = self.front();
        let c = CELL as i32;
        let mut t = front + 2.5;
        while t < front + 16.0 {
            let (px, py) = (self.x + self.dx * t, self.y + self.dy * t);
            let (cx, cy) = ((px / c as f32).floor() as i32, (py / c as f32).floor() as i32);
            let mut free = true;
            for yy in cy * c..cy * c + c {
                for xx in cx * c..cx * c + c {
                    if !world.inside(xx, yy) || self.contains(xx as f32 + 0.5, yy as f32 + 0.5, 0.0) {
                        free = false;
                    } else {
                        let i = world.idx(xx as usize, yy as usize);
                        // (A fence before the door - a neighbour's pen, a
                        // pasture - and there is no door: the cell past it
                        // is on its far side. 2026-11-24: a house was
                        // founded with its door on a stone quarry's horse
                        // pen, a fence being no building.)
                        if world.cover[i] == C_FENCE {
                            return None;
                        }
                        // (Nor on a mountain's rock, which nobody walks.)
                        free &= world.cover[i] < C_BUILDING && passable(world.ground[i]);
                    }
                }
            }
            if free {
                return Some(((cx * c + c / 2) as u16, (cy * c + c / 2) as u16));
            }
            t += 1.0;
        }
        None
    }

    /// Checks that the building fits here; returns its door point.
    pub fn can_place(&self, world: &World, buildings: &[Option<Building>]) -> Result<(u16, u16), &'static str> {
        self.can_place_by(world, buildings, false)
    }

    /// `can_place`; with `plain` the way it was done before (the speed
    /// tests'): every building asked, for every pixel of the footprint,
    /// whether it keeps that ground - not only the few that keep any,
    /// picked out once.
    pub fn can_place_by(&self, world: &World, buildings: &[Option<Building>], plain: bool) -> Result<(u16, u16), &'static str> {
        self.can_place_over(world, buildings, plain, &[])
    }

    /// `can_place_by`, the sites in `over` taken as gone: their ground free
    /// (`Game::give_way`).
    pub fn can_place_over(&self, world: &World, buildings: &[Option<Building>], plain: bool, over: &[Pose]) -> Result<(u16, u16), &'static str> {
        let edge = 32.0;
        let s = world.size as f32;
        if self.x < edge || self.y < edge || self.x > s - edge || self.y > s - edge {
            return Err("TOO CLOSE TO THE EDGE");
        }
        let mut reason = None;
        let dock = self.kind == Kind::Dock;
        let bridge = self.kind == Kind::Bridge;
        let mut wet = false;
        // (Walls, moats and gatehouses are checked along their lines, `wall.rs`.)
        let fort = self.kind.laid();
        // Whoever else keeps ground clear (`owns`): a tavern, an alehouse, a
        // trading post, an animal farm - those near enough,
        // picked out once. (The trader's own tents and fire go up in a
        // post's ring.)
        let same = |p: &Pose, q: &Pose| p.x == q.x && p.y == q.y && p.kind == q.kind;
        let other = |p: &Pose| !same(p, self) && !over.iter().any(|o| same(o, p));
        let gone = |x: i32, y: i32| over.iter().any(|o| o.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0));
        let near = |p: &Pose| {
            let d = p.reach_all() + self.reach_all() + 2.0;
            (p.x - self.x).abs() <= d && (p.y - self.y).abs() <= d
        };
        let keepers: Vec<&Pose> = buildings.iter().flatten().map(|b| &b.pose).filter(|p| p.kind.keeps_ground() && other(p) && near(p)).collect();
        // A bridge may lie over another (a chain of them, or one beside
        // another): its posts, piers and stone are no building in the way.
        let spans: Vec<&Pose> = if bridge { buildings.iter().flatten().map(|b| &b.pose).filter(|p| p.kind == Kind::Bridge && near(p)).collect() } else { Vec::new() };
        let spanned = |x: i32, y: i32| spans.iter().any(|p| p.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0));
        // A neighbour's loose things - its barrels, crates and stacks, its
        // box of firewood - are built over, not in the way (the owner,
        // 2026-12-10: "boxes should be buildable areas still"); never its
        // walls, roof, work floor or garden. (Looked for only once a pixel
        // is found built on.)
        let clutter = std::cell::OnceCell::new();
        let loose = |x: i32, y: i32| clutter.get_or_init(|| self.clutter_round(world, buildings)).contains(&(x, y));
        self.pixels(0.0, |x, y, u, v| {
            // (A footprint reaching off the map, however near its middle is.)
            if !world.inside(x, y) {
                reason = Some("TOO CLOSE TO THE EDGE");
                return;
            }
            let i = world.idx(x as usize, y as usize);
            // (A stream's thin water too: a bridge may cross one, the
            // owner's, 2026-12-06.)
            wet |= is_water(world.ground[i]) || (bridge && world.ground[i] == G_DITCH);
            // A dock's pier stands in the water, and a bridge over it;
            // everything else on dry land.
            // (Its deck and pier, not its hut nor its smokehouse.)
            let pier = dock && self.parts()[1..3].iter().any(|p| p.holds(u, v, 0.0)) && !self.parts()[0].holds(u, v, 0.0);
            // (A tower may be set on a wall: the wall under it is cut away -
            // a wall still to be built too, its trench.)
            let wall_site = || world.cover[i] == M_TRENCH && buildings.iter().flatten().any(|b| b.kind().wall_line() && b.line.as_ref().is_some_and(|p| p.holds(x, y)));
            let ours = fort && (is_wall(world.cover[i]) || world.cover[i] == M_MOAT) || self.kind.sits_on_wall() && (is_wall(world.cover[i]) && world.cover[i] != M_GATE || wall_site());
            // (Not on ground another keeps, `owns`.)
            let kept = if plain {
                buildings.iter().flatten().any(|b| b.pose.owns(x as f32 + 0.5, y as f32 + 0.5) && other(&b.pose))
            } else {
                keepers.iter().any(|p| p.owns(x as f32 + 0.5, y as f32 + 0.5))
            };
            if (world.cover[i] >= C_BUILDING && !ours && !gone(x, y) && !spanned(x, y) && (fort || !loose(x, y))) || (is_bridge(world.cover[i]) && !bridge) || kept {
                reason = Some(if kept { "THAT GROUND IS KEPT CLEAR" } else { "SOMETHING IS IN THE WAY" });
            } else if pier || bridge {
            } else if is_water(world.ground[i]) {
                reason = Some("CANNOT BUILD ON WATER");
            } else if world.ground[i] == G_MOUNTAIN {
                reason = Some("CANNOT BUILD ON MOUNTAINS");
            } else if !can_build(world.ground[i]) {
                reason = Some("TOO WET TO BUILD HERE");
            }
        });
        // A tavern's yard, a trading post's ring, an animal farm's pen and
        // lane: clear of anything built, and of the
        // ground any other keeps (no pen on another, the owner's, 2026-11-22).
        if reason.is_none() && self.kind.keeps_ground() {
            let r = self.reach_all().max(40.0) as i32 + 2;
            'look: for dy in (-r..=r).step_by(2) {
                for dx in (-r..=r).step_by(2) {
                    let (x, y) = (self.x as i32 + dx, self.y as i32 + dy);
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    if !world.inside(x, y) || !self.owns(px, py) || self.contains(px, py, 0.0) {
                        continue;
                    }
                    let c = world.cover[world.idx(x as usize, y as usize)];
                    if (c >= C_BUILDING && !gone(x, y)) || is_bridge(c) {
                        reason = Some("ITS GROUND IS NOT CLEAR");
                        break 'look;
                    }
                    if keepers.iter().any(|p| p.owns(px, py)) {
                        reason = Some("THAT GROUND IS KEPT CLEAR");
                        break 'look;
                    }
                }
            }
        }
        // A clay pit by the water: some of it within CLAY_WATER (the owner,
        // 2026-11-30; it stood anywhere from 2026-11-26).
        if self.kind == Kind::ClayPit && reason.is_none() {
            let mut water = false;
            self.pixels(CLAY_WATER, |x, y, _, _| water = water || (world.inside(x, y) && is_water(world.ground[world.idx(x as usize, y as usize)])));
            if !water {
                reason = Some("A CLAY PIT MUST STAND BY WATER");
            }
        }
        let (tx, ty) = self.world(PIER_TIP.0, PIER_TIP.1);
        if dock && !is_water(world.ground[world.idx(tx as usize, ty as usize)]) {
            reason = Some("THE PIER MUST REACH OPEN WATER");
        } else if dock {
            // Water DECK_FAR_CLEAR on past its end, all across it: a pier
            // nearly over a narrow river was a way across (the owner,
            // 2026-11-24).
            let end = 20.5 + DECK_FAR_CLEAR as f32;
            let open = (19..=end as i32).all(|v| [-2.5f32, 0.0, 2.5].iter().all(|&u| {
                let (x, y) = self.world(u, -(v as f32));
                world.inside(x as i32, y as i32) && is_water(world.ground[world.idx(x as usize, y as usize)])
            }));
            if !open {
                reason = Some("THE WATER IS TOO NARROW FOR A PIER");
            }
        }
        if bridge {
            let front = self.front() - 1.5;
            // Each end rests on land, its corners too - or on another
            // bridge, so wide water is crossed by a chain of them.
            let side = BRIDGE_HALF_WIDE - 1.5;
            let ends = [-side, 0.0, side].map(|u| [self.world(u, front), self.world(u, -front)]).concat();
            let rests = |&(x, y): &(f32, f32)| {
                world.inside(x as i32, y as i32) && {
                    let i = world.idx(x as usize, y as usize);
                    can_build(world.ground[i]) || is_bridge(world.cover[i])
                }
            };
            if !ends.iter().all(rests) {
                reason = Some("A BRIDGE MUST REACH LAND OR A BRIDGE AT BOTH ENDS");
            } else if !wet {
                reason = Some("A BRIDGE MUST CROSS WATER");
            }
        }
        if let Some(r) = reason {
            return Err(r);
        }
        // A wall has no front: its builders may come from either side.
        let flipped = Pose { dx: -self.dx, dy: -self.dy, ..*self };
        // A yard is open all round, and so is a powder mine: its people go to
        // the middle of it. A logistics center's door is in its cart yard,
        // where the horse carts stand: its haulers take one up and set it
        // down there.
        let door = if self.kind.is_yard() || self.kind == Kind::PowderMine {
            Some((self.x as u16, self.y as u16))
        } else if self.kind == Kind::Logistics {
            let (x, y) = self.world(CART_YARD_U, 0.0);
            Some((x as u16, y as u16))
        } else if self.kind == Kind::Mason {
            // (So is a mason's, in its yard by the carts.)
            let (x, y) = self.world(MASON_YARD_U, -2.0);
            Some((x as u16, y as u16))
        } else {
            None
        };
        let door = door
            .or_else(|| self.find_door(world))
            .or_else(|| if self.kind.laid() { flipped.find_door(world) } else { None })
            .ok_or("NO ROOM FOR THE DOOR")?;
        // Do not wall in a neighbour's door.
        for b in buildings.iter().flatten() {
            // (A wall's "door" is only where its builders stand; a stack's
            // is where it lies, and may be built over: `Kind::Stack`.)
            if (b.pose.x - self.x).abs() > 80.0 || (b.pose.y - self.y).abs() > 80.0 || (fort && b.kind().laid()) || (self.kind.sits_on_wall() && b.kind().wall_line()) || b.kind() == Kind::Stack || (self.kind == Kind::PowderMine && b.kind() == Kind::PowderMine) {
                continue;
            }
            if self.shuts_door(world, b.door) {
                return Err("BLOCKS A DOOR");
            }
        }
        Ok(door)
    }

    /// Wears the way in to a new site. (Its trees stand till they are
    /// felled: `Game::to_clear`; any left when it is finished are felled
    /// then, `Game::clear_rest`.)
    pub fn clear_ground(&self, world: &mut World, door: (u16, u16)) {
        // (A stack lies on the ground, stamped on nothing: `Kind::Stack`.)
        if self.kind == Kind::Stack {
            return;
        }
        // A gate's way is worn in on both sides.
        if self.kind == Kind::Gate {
            for side in [-1.0f32, 1.0] {
                for k in -3..=3 {
                    for d in 0..6 {
                        let (x, y) = self.world(k as f32, side * (WALL_WIDTH / 2.0 + 5.0 + d as f32));
                        if world.inside(x as i32, y as i32) && world.cover[world.idx(x as usize, y as usize)] < C_BUILDING && world.canopy[world.idx(x as usize, y as usize)] == 0 {
                            world.add_wear(x as usize, y as usize, 150);
                        }
                    }
                }
            }
        }
        let patch = if self.kind.is_home() || self.kind.laid() { -1 } else { 4 };
        for dy in -patch..=patch {
            for dx in -patch..=patch {
                let (x, y) = (door.0 as i32 + dx, door.1 as i32 + dy);
                // (Not under a tree: worn, its crown would be gone with no axe
                // to it.)
                if dx * dx + dy * dy <= 24 && world.inside(x, y) && world.cover[world.idx(x as usize, y as usize)] < C_BUILDING && world.canopy[world.idx(x as usize, y as usize)] == 0 {
                    world.add_wear(x as usize, y as usize, 150);
                }
            }
        }
    }

    /// Writes the building into the world. `progress` (0..=1) is how much of it
    /// stands: the rest shows as bare earth inside a timber frame. `slots` is
    /// how many of a mine's storage slots are full.
    pub fn stamp(&self, world: &mut World, style: u8, progress: f32, slots: u8) {
        // (A stack lies on the ground, stamped on nothing: `Kind::Stack`.)
        if self.kind == Kind::Stack {
            return;
        }
        let parts = self.parts();
        self.pixels(0.0, |x, y, u, v| {
            let i = world.idx(x as usize, y as usize);
            // (Loose stones on a site lie till they are mined: `Game::to_clear`.)
            if world.cover[i] == C_STONES && progress < 1.0 {
                return;
            }
            let rim = !parts.iter().any(|p| p.holds(u, v, -1.0));
            world.cover[i] = if self.in_garden(u, v) {
                if progress >= 1.0 { M_GARDEN } else { M_SITE }
            } else if hash01(x as u32, y as u32, 57) < progress {
                // (A bridge's piers stand in the water only.)
                let m = self.material(style, slots, u, v);
                let dry = |g: u8| !is_water(g) && g != G_DITCH;
                let pier = matches!(m, M_STAKE | M_STONE) && u.abs() > BRIDGE_HALF_WIDE && v.abs() <= self.front() - 3.0;
                if self.kind == Kind::Bridge && pier && dry(world.ground[i]) { C_NONE } else { m }
            } else if self.kind.laid() {
                // A wall going up: a trench dug along its line, the stakes
                // set in it one by one - no frame round it. A gatehouse's
                // passage is open ground meanwhile, for the living to go
                // through (the owner, 2026-11-23); what of it is raised
                // stops the dead.
                if self.kind == Kind::Gate && self.material(style, slots, u, v) == M_GATE { C_PORCH } else { M_TRENCH }
            } else if self.kind == Kind::PowderMine {
                // (Dug earth from the first, walked over as when it is done.)
                M_CHURNED
            } else if rim {
                M_FRAME
            } else {
                M_SITE
            };
            world.wear[i] = 0;
        });
        if progress >= 1.0 {
            self.stamp_dressing(world);
        }
    }

    /// What stands about a building finished, on the ground still free
    /// round it: its porch, its box of firewood, its yard's things (the
    /// barrels, crates, stacks: `yard`) and a cottage's kitchen garden.
    /// (Stamped again when a neighbour that stood over some of it is pulled
    /// down: `Game::pull_down`.)
    pub fn stamp_dressing(&self, world: &mut World) {
        {
            self.porch(|x, y| {
                let i = world.idx(x as usize, y as usize);
                if world.cover[i] < C_BUILDING {
                    world.cover[i] = C_PORCH;
                }
            });
            self.woodbox(|x, y| {
                let i = world.idx(x as usize, y as usize);
                if world.inside(x, y) && world.cover[i] < C_BUILDING {
                    world.cover[i] = M_LOGS;
                    world.canopy[i] = 0;
                }
            });
            // (Nothing of its yard on the cell its door opens onto: an
            // alehouse's tables and a forager's racks shut their own doors
            // at some headings, and nobody could walk in - 2026-11-24.)
            let door = self.find_door(world).map(|(x, y)| (x as i32, y as i32));
            let half = CELL as i32 / 2;
            self.yard(|x, y, m| {
                if door.is_some_and(|(dx, dy)| (dx - half..dx + half).contains(&x) && (dy - half..dy + half).contains(&y)) {
                    return;
                }
                let i = world.idx(x as usize, y as usize);
                if world.inside(x, y) && world.cover[i] < C_BUILDING {
                    world.cover[i] = m;
                    world.canopy[i] = 0;
                }
            });
            // The kitchen garden, fenced where it meets a road or a path.
            self.garden(|x, y| {
                let i = world.idx(x as usize, y as usize);
                if world.inside(x, y) && world.cover[i] == C_NONE && fertility(world.ground[i]) > 0 {
                    let by_road = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                        world.inside(x + dx, y + dy) && {
                            let j = world.idx((x + dx) as usize, (y + dy) as usize);
                            is_road(world.ground[j], world.wear[j])
                        }
                    });
                    world.cover[i] = if by_road { C_FIELD_FENCE } else { C_GARDEN };
                    world.canopy[i] = 0;
                }
            });
        }
    }

    /// Calls `f(x, y)` for every pixel of the kitchen garden behind a house.
    pub fn garden(&self, mut f: impl FnMut(i32, i32)) {
        if self.kind != Kind::House {
            return;
        }
        let back = -self.front();
        // Behind the house, or beside it on the side it was given.
        let side = self.span;
        self.pixels(14.0, |x, y, u, v| {
            let here = match side {
                1 => u < -11.5 && u > -21.5 && v.abs() < 9.0,
                2 => u > 11.5 && u < 21.5 && v.abs() < 9.0,
                _ => u.abs() < 9.0 && v < back - 2.0 && v > back - 12.0,
            };
            if here {
                f(x, y);
            }
        });
    }

    /// Calls `f(x, y)` for every pixel of the firewood box behind a house.
    pub fn woodbox(&self, mut f: impl FnMut(i32, i32)) {
        if !self.kind.is_home() {
            return;
        }
        // Behind the house, at the corner of the garden: the sides are left
        // clear so the next house in the row can stand close.
        for k in 0..24 {
            let (x, y) = self.world(7.0 + (k % 4) as f32, -13.0 - (k / 4) as f32);
            f(x.floor() as i32, y.floor() as i32);
        }
    }

    /// Calls `f(x, y, material)` for the things about a building, set out in
    /// front of it unless said otherwise: a bench by a home's door and, at
    /// some homes, a rain barrel at the front corner and a washing line across
    /// the far end of a house's garden; benches either side of the town hall
    /// door; hay bales before a barn; crates and barrels by a warehouse door;
    /// tables with benches before the tavern; sacks by a mill; firewood by a
    /// bakery's oven (behind); an anvil and a trough at a smithy; barrels at a
    /// brewery; an ore cart and pit props at a mine; logs and a chopping
    /// block at a woodcutter's; baskets at a forager's; a smoking rack at a
    /// hunter's lodge; stock behind
    /// the market stalls; barrels at a dock; a trough and hay at a stable;
    /// logs to sit on round a fire pit. A home's things
    /// stay within its width, so the next house in the row can stand close.
    pub fn yard(&self, mut f: impl FnMut(i32, i32, u8)) {
        self.yard_things(|x, y, m, _| f(x, y, m));
    }

    /// `yard`, each pixel with the thing it is part of if the painted window
    /// draws that thing as a picture at the nearest view (`Piece`): the
    /// barrels, crates and baskets, the benches, a washing line, hay bales,
    /// troughs, a woodpile and its chopping block, a fire pit's log seats, a
    /// hunter's smoking rack (not its embers), an alehouse's tables. The rest
    /// - fences, rails, a pig's or a horse gin's trough, pit props, spoil,
    /// boards - is the frame's.
    pub fn yard_things(&self, mut f: impl FnMut(i32, i32, u8, Option<Piece>)) {
        // A barrel from above, its rim lit on the side toward the light; a
        // crate of pale boards round a dark middle.
        const BARREL: [(f32, f32, u8); 4] = [(0.0, 0.0, M_BARREL + 1), (1.0, 0.0, M_BARREL), (0.0, 1.0, M_BARREL), (1.0, 1.0, M_BARREL)];
        const CRATE: [(f32, f32, u8); 9] = [
            (0.0, 0.0, M_FRAME), (1.0, 0.0, M_FRAME), (2.0, 0.0, M_FRAME),
            (0.0, 1.0, M_FRAME), (1.0, 1.0, M_BARREL), (2.0, 1.0, M_FRAME),
            (0.0, 2.0, M_FRAME), (1.0, 2.0, M_FRAME), (2.0, 2.0, M_FRAME),
        ];
        let h = hash2(self.x as u32, self.y as u32, 64);
        let front = (self.front() + 1.0).floor();
        // (What is stamped between `thing(Some(..))` and `thing(None)` is
        // one thing: `Piece`.)
        let (piece, count) = (std::cell::Cell::new(None::<Piece>), std::cell::Cell::new(0u16));
        let thing = |t: Option<(Thing, bool)>| {
            count.set(count.get() + 1);
            piece.set(t.map(|(thing, across)| Piece { n: count.get(), thing, across }));
        };
        let mut put = |u: f32, v: f32, m: u8| {
            let (x, y) = self.world(u, v);
            f(x.floor() as i32, y.floor() as i32, m, piece.get());
        };
        // A bench outside, for the workers' breaks.
        if let Some(u) = self.kind.bench() {
            thing(Some((Thing::Bench, false)));
            for du in 0..4 {
                put(u + du as f32, front, M_FRAME);
            }
            thing(None);
        }
        match self.kind {
            Kind::House | Kind::TownHouse => {
                // The bench is dark wood, to stand out on the planks of the porch.
                thing(Some((Thing::DarkBench, false)));
                for u in [-7.0, -6.0, -5.0] {
                    put(u, front, M_BARREL);
                }
                thing(None);
                if h % 2 == 0 {
                    thing(Some((Thing::Barrel, false)));
                    for (du, dv, m) in BARREL {
                        put(8.0 + du, front + dv, m);
                    }
                    thing(None);
                }
                // Crates stacked behind some cottages, by the woodbox.
                if self.kind == Kind::House && h % 4 == 3 {
                    for (u, v) in [(-9.0, -12.0), (-5.0, -12.0), (-9.0, -16.0)] {
                        thing(Some((Thing::Crate, false)));
                        for (du, dv, m) in CRATE {
                            put(u + du, v + dv, m);
                        }
                        thing(None);
                    }
                }
                if self.kind == Kind::House && h % 3 != 0 {
                    let v = (-self.front() - 11.0).floor();
                    thing(Some((Thing::WashingLine, false)));
                    for k in 0..9u32 {
                        let m = if k == 0 || k == 8 {
                            M_FRAME
                        } else if (h >> (k + 4)) & 1 == 1 {
                            M_CLOTH + ((h >> (k * 2)) % 3) as u8
                        } else {
                            M_LINE
                        };
                        put(-8.0 + k as f32, v, m);
                    }
                    thing(None);
                }
            }
            Kind::TownHall => {
                for u in [-8.0, 5.0] {
                    thing(Some((Thing::DarkBench, false)));
                    for du in 0..4 {
                        put(u + du as f32, front, M_BARREL);
                    }
                    thing(None);
                }
            }
            Kind::Farm => {
                // Each bale lies end on to the barn, its far end in its own shadow.
                for u in [-12.0, -8.0, -4.0] {
                    thing(Some((Thing::HayBale, false)));
                    for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.0, 2.0), (1.0, 2.0)] {
                        put(u + du, front + dv, if dv == 2.0 { M_SILO + 1 } else { M_HAY });
                    }
                    thing(None);
                }
                // By the shed, what a farm keeps about it: a water barrel
                // always, and crates and barrels, a few or more, in an order
                // of their own - before a shed at the side, beside one behind.
                let shed = self.parts()[2];
                let Shape::Rect(hw, hd) = shed.shape else { return };
                let behind = shed.v < -hd;
                let side = if hash2(self.x as u32, self.y as u32, 0x46) % 2 == 0 { 1.0 } else { -1.0 };
                let spots: [(f32, f32); 4] = if behind {
                    [(side * (hw + 2.0), -3.0), (side * (hw + 2.0), 1.0), (side * (hw + 5.0), -3.0), (side * (hw + 5.0), 1.0)]
                } else {
                    [(-4.0, hd + 2.0), (0.0, hd + 2.0), (3.0, hd + 2.0), (-4.0, hd + 5.0)]
                };
                let things = 2 + (h % 3) as usize;
                let water = (h / 3 % things as u32) as usize;
                for (k, &(du, dv)) in spots.iter().take(things).enumerate() {
                    let (u, v) = (shed.u + du, shed.v + dv);
                    if k == water {
                        // A water barrel: a ring of staves round dark water.
                        thing(Some((Thing::WaterBarrel, false)));
                        for (a, b) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
                            put(u + a + 1.0, v + b + 1.0, M_BARREL);
                        }
                        put(u + 1.0, v + 1.0, M_WELL);
                        thing(None);
                    } else if (h >> (4 + k)) & 1 == 0 {
                        thing(Some((Thing::Crate, false)));
                        for (du, dv, m) in CRATE {
                            put(u + du, v + dv, m);
                        }
                        thing(None);
                    } else {
                        thing(Some((Thing::Barrel, false)));
                        for (du, dv, m) in BARREL {
                            put(u + du, v + dv, m);
                        }
                        thing(None);
                    }
                }
            }
            Kind::Warehouse => {
                for u in [6.0, 10.0] {
                    thing(Some((Thing::Crate, false)));
                    for (du, dv, m) in CRATE {
                        put(u + du, front + dv, m);
                    }
                    thing(None);
                }
                for u in [-9.0, -12.0] {
                    thing(Some((Thing::Barrel, false)));
                    for (du, dv, m) in BARREL {
                        put(u + du, front + dv, m);
                    }
                    thing(None);
                }
            }
            Kind::Woodcutter => {
                // The woodpile behind the cabin, split logs stacked along it.
                let back = -(self.front() + 4.0).floor();
                thing(Some((Thing::Woodpile, false)));
                for k in 0..36 {
                    put(-7.0 + (k % 12) as f32 + 1.0, back + (k / 12) as f32, if k % 12 == 0 || k % 12 == 11 { M_FRAME } else { M_LOGS });
                }
                thing(None);
                // And before it, the round chopping block, its cut top pale.
                thing(Some((Thing::ChoppingBlock, false)));
                for (du, dv) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    put(4.0 + du, front + 2.0 + dv, if du == 0.0 && dv == 0.0 { M_BARREL + 1 } else { M_BARREL });
                }
                thing(None);
            }
            Kind::Forager => {
                // Two baskets of wicker by the door: berries, and mushrooms.
                for (u, inside) in [(-7.0, M_BANNER), (-3.0, M_SPOIL)] {
                    thing(Some((Thing::Basket, false)));
                    for du in 0..3 {
                        for dv in 0..3 {
                            put(u + du as f32, front + dv as f32, if du == 1 && dv == 1 { inside } else { M_HAY });
                        }
                    }
                    thing(None);
                }
            }
            Kind::Hunter => {
                // A rack of meat smoking over a low fire, beside the door:
                // strips hung on a pole between two posts, the embers below.
                thing(Some((Thing::SmokingRack, false)));
                for u in 3..=9 {
                    let post = u == 3 || u == 9;
                    put(u as f32, front + 1.0, if post { M_FRAME } else if u % 2 == 0 { M_BANNER } else { M_CLOTH + 2 });
                    if !post {
                        put(u as f32, front + 2.0, if u % 2 == 0 { M_CLOTH + 2 } else { M_BANNER });
                    }
                }
                thing(None);
                for u in 5..=7 {
                    put(u as f32, front + 3.0, if u == 6 { M_EMBER } else { M_ASH });
                }
            }
            Kind::Market => {
                // Stock behind the stall, a row no wider than it (so two
                // stand side by side): two crates between two barrels, one
                // of them pushed back a little at some.
                let back = -(self.front() + 4.0).floor();
                for u in [-4.0, 1.0] {
                    thing(Some((Thing::Crate, false)));
                    for (du, dv, m) in CRATE {
                        put(u + du, back + dv, m);
                    }
                    thing(None);
                }
                for (u, dv) in [(-7.0, if h % 2 == 0 { 0.0 } else { -1.0 }), (5.0, if h % 3 == 0 { -1.0 } else { 1.0 })] {
                    thing(Some((Thing::Barrel, false)));
                    for (du, ddv, m) in BARREL {
                        put(u + du, back + dv + ddv, m);
                    }
                    thing(None);
                }
            }
            Kind::Dock => {
                // Barrels for the catch along the hut's side, and crates of
                // nets and gear by its door.
                for v in [-4.0, -1.0, 2.0] {
                    thing(Some((Thing::Barrel, false)));
                    for (du, dv, m) in BARREL {
                        put(10.0 + du, v + dv, m);
                    }
                    thing(None);
                }
                for u in [-9.0, -5.0] {
                    thing(Some((Thing::Crate, false)));
                    for (du, dv, m) in CRATE {
                        put(u + du, front + dv, m);
                    }
                    thing(None);
                }
            }
            Kind::PigFarm => {
                // The pen behind the sty, fenced, its ground trodden to mud,
                // a trough inside the gate.
                let (pu, pv) = SHEEP_PEN;
                SHEEP_PEN_BOX.fence(&mut put);
                for du in 0..6 {
                    put(pu - 3.0 + du as f32, pv + 13.0, M_FRAME);
                    put(pu - 3.0 + du as f32, pv + 14.0, if (1..5).contains(&du) { M_SILO + 1 } else { M_FRAME });
                }
            }
            Kind::SheepFarm => {
                // The pen behind the shed, fenced, a hay rack inside the gate;
                // a trough before the shed.
                let (pu, pv) = SHEEP_PEN;
                SHEEP_PEN_BOX.fence(&mut put);
                for du in 0..4 {
                    put(pu - 6.0 + du as f32, pv + 13.0, M_HAY);
                    put(pu - 6.0 + du as f32, pv + 14.0, M_FRAME);
                }
                thing(Some((Thing::Trough, false)));
                for du in 0..6 {
                    for dv in 0..3 {
                        let inside = (1..5).contains(&du) && dv == 1;
                        put(-10.0 + du as f32, front + dv as f32, if inside { M_WELL } else { M_FRAME });
                    }
                }
                thing(None);
            }
            Kind::Stable => {
                // The pen behind the stable, fenced, with hay set out in it.
                // (A gate in its side by the stable.)
                let (pu, pv) = STABLE_PEN;
                STABLE_PEN_BOX.fence(&mut put);
                for &(bu, bv) in &BALES {
                    thing(Some((Thing::HayBale, false)));
                    for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        put(pu + bu + du, pv + bv + dv, M_HAY);
                    }
                    thing(None);
                }
                // A water trough and hay before the stable.
                thing(Some((Thing::Trough, false)));
                for du in 0..6 {
                    for dv in 0..3 {
                        let inside = (1..5).contains(&du) && dv == 1;
                        put(-10.0 + du as f32, front + dv as f32, if inside { M_WELL } else { M_FRAME });
                    }
                }
                thing(None);
                thing(Some((Thing::HayBale, false)));
                for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.0, 2.0), (1.0, 2.0)] {
                    put(5.0 + du, front + dv, if dv == 2.0 { M_SILO + 1 } else { M_HAY });
                }
                thing(None);
            }
            Kind::FirePit => {
                // Four benches round the fire.
                for side in 0..4 {
                    thing(Some((Thing::LogSeat, side >= 2)));
                    for k in -3..=3 {
                        let k = k as f32;
                        let (u, v) = [(k, 11.0), (k, -11.0), (11.0, k), (-11.0, k)][side];
                        put(u, v, M_FRAME);
                    }
                    thing(None);
                }
            }
            Kind::Logistics => {
                // The hitching rail, on posts, with a gap at the door; and hay
                // set out under it for the horses tied there.
                for u in -16i32..=16 {
                    if (-2..=2).contains(&u) {
                        continue;
                    }
                    let post = u % 4 == 0 || u.abs() == 16 || u.abs() == 3;
                    put(u as f32, front + RAIL_OUT - 3.0, if post { M_LOGS } else { M_FRAME });
                }
                for &u in &RAIL_SPOTS {
                    put(u, front + RAIL_OUT - 4.0, M_HAY);
                    put(u + 1.0, front + RAIL_OUT - 4.0, M_HAY);
                }
            }
            Kind::Carpenter | Kind::Woodwright => {
                // Barrels made, a cart's frame and wheel before the door, and boards.
                for u in [3.0, 6.0] {
                    thing(Some((Thing::Barrel, false)));
                    for (du, dv, m) in BARREL {
                        put(u + du, front + dv, m);
                    }
                    thing(None);
                }
                for k in 0..10 {
                    put(-26.0 + (k % 2) as f32, -6.0 + (k / 2) as f32 * 2.0, M_BARREL + 1);
                }
            }
            Kind::Brewery => {
                for u in [-9.0, -6.0, -3.0] {
                    thing(Some((Thing::Barrel, false)));
                    for (du, dv, m) in BARREL {
                        put(u + du, front + dv, m);
                    }
                    thing(None);
                }
            }
            Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine => {
                // The spoil heap before the shaft house (the pit), broken up
                // with picks - a stone quarry's out past its derrick, clear of
                // the way to the windlass; pit props behind the shed (the pit).
                let spoil = if self.kind == Kind::Mine { (16.0, front + 3.0) } else { (6.0, front + 2.0) };
                for du in 0..4 {
                    for dv in 0..2 {
                        put(spoil.0 + du as f32, spoil.1 + dv as f32, M_SPOIL);
                    }
                }
                let props = if self.kind.pit_quarry() { (-1.0, -19.0) } else { (-18.0, -11.0) };
                for k in 0..12 {
                    put(props.0 + (k % 3) as f32, props.1 + (k / 3) as f32, M_LOGS);
                }
                // A stone quarry's banker stones, where its dressers work.
                for (bu, bv) in BANKERS.into_iter().filter(|_| self.kind == Kind::Mine) {
                    for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        put(bu + du, bv + dv, M_CUT_STONE + (du + dv > 1.0) as u8);
                    }
                }
                // Crates of stone by the shaft house.
                for v in [-6.0, -2.0].into_iter().filter(|_| !self.kind.pit_quarry() && self.kind != Kind::Mine) {
                    thing(Some((Thing::StoneCrate, false)));
                    for (du, dv, m) in CRATE {
                        put(19.0 + du, v + dv, if m == M_BARREL { M_STONE } else { m });
                    }
                    thing(None);
                }
                // The horse gin past the shed: a fenced ring round the
                // capstan's pole, which a pair of horses walks.
                let (gu, gv) = self.kind.gin();
                for k in 0..56 {
                    let a = k as f32 / 56.0 * std::f32::consts::TAU;
                    put(gu + a.cos() * 7.5, gv + a.sin() * 7.5, C_FENCE);
                }
                put(gu, gv, M_RIDGE);
                // And before it, the pen where the horses rest and eat: hay and a trough.
                for k in 0..13 {
                    put(gu - 6.0 + k as f32, gv + 12.0, C_FENCE);
                    put(gu - 6.0 + k as f32, gv + 20.0, C_FENCE);
                }
                for k in 1..8 {
                    put(gu - 6.0, gv + 12.0 + k as f32, C_FENCE);
                    put(gu + 6.0, gv + 12.0 + k as f32, C_FENCE);
                }
                for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    put(gu - 4.0 + du, gv + 14.0 + dv, M_HAY);
                    put(gu + 3.0 + du, gv + 14.0 + dv, if dv == 0.0 { M_FRAME } else { M_WELL });
                }
            }
            Kind::Alehouse => {
                // Lanterns on posts, and the tables, a bench along each
                // side: a row before it and two along its free side.
                let (tables, lanterns) = self.alehouse_yard();
                for (u, v) in lanterns {
                    put(u, v, M_LANTERN);
                }
                for (u, v) in tables {
                    thing(Some((Thing::AleTable, false)));
                    for du in 0..4 {
                        let u = u + du as f32;
                        put(u, v, M_BARREL);
                        put(u, v + 1.0, M_BARREL + 1);
                        put(u, v + 2.0, M_BARREL + 1);
                        put(u, v + 3.0, M_BARREL);
                    }
                    thing(None);
                }
            }
            _ => {}
        }
    }

    /// Calls `f(x, y)` for the two pixels of a smithy's (or a weaponsmith's)
    /// anvil, in the middle of its work floor (`material`).
    pub fn anvil(&self, mut f: impl FnMut(i32, i32)) {
        if !matches!(self.kind, Kind::Smithy | Kind::Weaponsmith) {
            return;
        }
        let floor = self.parts()[2];
        self.pixels(0.0, |x, y, u, v| {
            let (pu, pv) = (u - floor.u, v - floor.v);
            let (pu, pv) = if self.yard_turned() { (-pv, pu) } else { (pu, pv) };
            if floor.holds(u, v, -1.0) && matches!((pu.round() as i32, pv.round() as i32), (-1 | 0, 0)) {
                f(x, y);
            }
        });
    }

    /// Calls `f(x, y, n, thing, across, materials)` for every pixel of what
    /// stands on a smithy's, a weaponsmith's or a smelter's work floor
    /// (`material`), thing by thing (`n` the same for all of a thing's
    /// pixels, which come one after another): `across` if its long side lies
    /// along the building's v, `materials` what the frame stamps it in.
    pub fn floor_things(&self, mut f: impl FnMut(i32, i32, u16, Thing, bool, &'static [u8])) {
        let smith = matches!(self.kind, Kind::Smithy | Kind::Weaponsmith);
        if !smith && self.kind != Kind::Smelter {
            return;
        }
        let floor = self.parts()[2];
        let turned = self.yard_turned();
        // (Each thing: its cells on the floor, in the floor's own terms.)
        type Cells = fn(i32, i32) -> bool;
        let mut things: Vec<(Thing, bool, &'static [u8], Cells)> = Vec::new();
        if smith {
            things.push((Thing::Quench, !turned, &[M_WELL, M_FRAME], |u, v| (4..=5).contains(&u) && (0..=3).contains(&v)));
            things.push((Thing::Coal, false, &[M_ASH], |u, v| (4..=5).contains(&u) && (-4..=-3).contains(&v)));
            things.push((Thing::ToolRack, turned, &[M_FRAME], |u, v| (-5..=-1).contains(&u) && v == 4));
        }
        if self.kind == Kind::Weaponsmith {
            things.push((Thing::Grindstone, turned, &[M_STONE, M_FRAME], |u, v| (-5..=-3).contains(&u) && v == -4));
            things.push((Thing::MailStand, false, &[M_ORE], |u, v| u == 1 && v == 4));
        }
        if self.kind == Kind::Smelter {
            things.push((Thing::OreHeap, false, &[M_ORE], |u, v| (-5..=-4).contains(&u) && (3..=4).contains(&v)));
            things.push((Thing::Coal, false, &[M_ASH], |u, v| (4..=5).contains(&u) && (-3..=-2).contains(&v)));
            things.push((Thing::Slag, false, &[M_SPOIL], |u, v| (4..=5).contains(&u) && (2..=3).contains(&v)));
        }
        for (n, &(thing, across, materials, cells)) in things.iter().enumerate() {
            self.pixels(0.0, |x, y, u, v| {
                let (pu, pv) = (u - floor.u, v - floor.v);
                let (pu, pv) = if turned { (-pv, pu) } else { (pu, pv) };
                if floor.holds(u, v, -1.0) && cells(pu.round() as i32, pv.round() as i32) {
                    f(x, y, n as u16, thing, across, materials);
                }
            });
        }
    }

    /// Calls `f(x, y, u, v, side, split)` for every pixel of the rail round a
    /// yard (planks, `yard_plank`) or along a work floor's outer sides (a
    /// split rail on posts: a smithy's, a weaponsmith's, a smelter's, a
    /// carpenter's, a woodwright's, a leatherworker's), as `material` lays
    /// them: `side` which of its straight sides it is on, `split` which rail.
    pub fn rails(&self, mut f: impl FnMut(i32, i32, f32, f32, u8, bool)) {
        let parts = self.parts();
        if self.kind.is_yard() {
            let Shape::Rect(_, hd) = parts[0].shape else { return };
            self.pixels(0.0, |x, y, u, v| {
                if !parts[0].holds(u, v, -2.0) {
                    let side = if v.abs() > hd - 2.0 { 1 + (v > 0.0) as u8 } else { 3 + (u > 0.0) as u8 };
                    f(x, y, u, v, side, false);
                }
            });
            return;
        }
        if !matches!(self.kind, Kind::Smithy | Kind::Weaponsmith | Kind::Smelter | Kind::Carpenter | Kind::Woodwright | Kind::Leatherworker) {
            return;
        }
        let Some(k) = self.floor_part() else { return };
        self.pixels(0.0, |x, y, u, v| {
            // (The floor's rim, as `material` finds it.)
            if parts.iter().any(|p| p.holds(u, v, -1.0)) || !parts[k].holds(u, v, 0.0) || parts.iter().enumerate().any(|(j, p)| j != k && !self.walked_part(j) && p.holds(u, v, 0.0)) {
                return;
            }
            let (yu, yv) = (u - parts[k].u, v - parts[k].v);
            let (yu, yv) = if self.yard_turned() { (-yv, yu) } else { (yu, yv) };
            let toward_door = if self.yard_turned() { yu } else { yu * parts[k].u.signum() };
            if toward_door < -5.5 || yv < -4.5 {
                return;
            }
            f(x, y, u, v, (toward_door <= 5.5) as u8, true);
        });
    }

    /// Calls `f(x, y)` for every pixel of a mushroom farm's two racks of logs,
    /// side by side on its yard (`material`): each a pole and the logs
    /// leaned on it, a pixel of the yard between the racks.
    pub fn mushroom_racks(&self, mut f: impl FnMut(i32, i32)) {
        if self.kind != Kind::MushroomFarm {
            return;
        }
        let yard = self.parts()[1];
        self.pixels(0.0, |x, y, u, v| {
            let (au, av) = ((u - yard.u).round() as i32, (v - yard.v).round() as i32);
            if yard.holds(u, v, -1.0) && au.abs() <= 6 && (-6..=0).contains(&av) {
                f(x, y);
            }
        });
    }

    /// Calls `f(x, y)` for every pixel of the porch: the planks before a
    /// house door, where people sit out the evening. Other kinds have none.
    pub fn porch(&self, mut f: impl FnMut(i32, i32)) {
        if !self.kind.is_home() {
            return;
        }
        let front = self.front();
        let (mid, half) = self.frontage();
        self.pixels(4.0, |x, y, u, v| {
            if (u - mid).abs() < half - 1.0 && v > front && v < front + 4.0 {
                f(x, y);
            }
        });
    }

    /// Calls `f(x, y, lid)` for every pixel of a farm's three bee hives, which
    /// stand in a row behind the barn: pale boxes with dark lids.
    pub fn hives(&self, mut f: impl FnMut(i32, i32, bool)) {
        let back = -(self.front() + 7.0);
        for box_u in [-10.0f32, 0.0, 10.0] {
            for dv in -1..=1 {
                for du in -1..=1 {
                    let (u, v) = (box_u + du as f32, back + dv as f32);
                    let (x, y) = (self.x - u * self.dy + v * self.dx, self.y + u * self.dx + v * self.dy);
                    f(x.floor() as i32, y.floor() as i32, du == 0 && dv == 0);
                }
            }
        }
    }

    /// Sets a farm's hives out (or, with `out` false, takes them away).
    pub fn set_hives(&self, world: &mut World, out: bool) {
        self.hives(|x, y, lid| {
            if world.inside(x, y) {
                let i = world.idx(x as usize, y as usize);
                if out && world.cover[i] < C_BUILDING {
                    world.cover[i] = M_HIVE + lid as u8;
                    world.canopy[i] = 0;
                } else if !out && (world.cover[i] == M_HIVE || world.cover[i] == M_HIVE + 1) {
                    world.cover[i] = C_NONE;
                }
            }
        });
    }

    /// An animal farm's fenced pen - a horse farm's, a sheep farm's, a pig
    /// farm's - in its own terms.
    pub fn pen_box(&self) -> Option<&'static PenBox> {
        match self.kind {
            Kind::Stable => Some(&STABLE_PEN_BOX),
            Kind::SheepFarm | Kind::PigFarm => Some(&SHEEP_PEN_BOX),
            _ => None,
        }
    }

    /// How far (px, py) is from an animal farm's ground - its pen, the lane
    /// to the gate and the farm itself, taken as one box: 0 within it. None
    /// for any other building.
    pub fn pen_gap(&self, px: f32, py: f32) -> Option<f32> {
        let p = self.pen_box()?;
        let (u, v) = self.local(px, py);
        let du = (p.u.0 - PEN_LANE - u).max(u - p.u.1).max(0.0);
        let dv = (p.v.0 - v).max(v - p.lane_to).max(0.0);
        Some((du * du + dv * dv).sqrt())
    }

    /// A spot in an animal farm's pen, in its own terms, picked by `h`: `m`
    /// clear of its fence and of the buildings' backs (as deep into it as a
    /// horse farm's barn). For the animals to stand at.
    pub fn pen_spot(&self, h: u32, m: f32) -> (f32, f32) {
        let p = self.pen_box().unwrap_or(&SHEEP_PEN_BOX);
        let (fu, fv) = ((h & 1023) as f32 / 1023.0, ((h >> 10) & 1023) as f32 / 1023.0);
        let (near, far) = (p.v.1 - 6.0 - m, p.v.0 + m);
        let u = p.u.0 + m + fu * (p.u.1 - p.u.0 - 2.0 * m);
        let v = far + fv * (near - far);
        // (In a rounded corner: the same way along from the near side.)
        if p.holds(u, v, -m) { (u, v) } else { (u, near - fv * (near - far)) }
    }

    /// Is the pen its horses stand in - a horse farm's, or a mine's beside the
    /// horse gin - at least PEN_GRASS grass, for them to graze in spring and
    /// summer? None if the building has no pen.
    pub fn pen_grass(&self, world: &World) -> Option<bool> {
        let pen = self.pen_box();
        let ((u0, u1), (v0, v1)) = match (pen, self.kind.quarries()) {
            (Some(p), _) => (p.u, p.v),
            (None, Some(_)) => {
                let (gu, gv) = self.kind.gin();
                ((gu - 5.0, gu + 5.0), (gv + 13.0, gv + 19.0))
            }
            _ => return None,
        };
        let (mut grass, mut all) = (0, 0);
        for v in (v0 as i32..=v1 as i32).step_by(2) {
            for u in (u0 as i32..=u1 as i32).step_by(2) {
                // (Inside the fence, not under the farm's buildings.)
                if pen.is_some_and(|p| !p.holds(u as f32, v as f32, -1.0) || self.parts().iter().any(|q| q.holds(u as f32, v as f32, 0.0))) {
                    continue;
                }
                let (x, y) = self.world(u as f32, v as f32);
                all += 1;
                grass += is_grass(world, x as i32, y as i32) as u32;
            }
        }
        Some(grass as f32 >= all as f32 * PEN_GRASS)
    }

    /// The ground of its yard beyond its own parts, as world pixels: a
    /// mine's horse gin and pen, an animal farm's pen.
    /// Nothing for a building without one. Cleared of trees and
    /// loose stones with the rest of the site (`Game::to_clear`; the
    /// owner's, 2026-11-29).
    pub fn yard_ground(&self, mut f: impl FnMut(i32, i32) -> bool) -> Option<(i32, i32)> {
        let pen = self.pen_box();
        let ((u0, u1), (v0, v1)) = match (pen, self.kind) {
            (Some(p), _) => (p.u, p.v),
            // (A crystal mine's too: its gin and pen stand, empty.)
            (None, k) if k.vein().is_some() => {
                let (gu, gv) = k.gin();
                ((gu - 9.0, gu + 9.0), (gv - 9.0, gv + 21.0))
            }
            _ => return None,
        };
        for v in v0 as i32..=v1 as i32 {
            for u in u0 as i32..=u1 as i32 {
                if pen.is_some_and(|p| !p.holds(u as f32, v as f32, 0.0)) {
                    continue;
                }
                let (x, y) = self.world(u as f32, v as f32);
                let (x, y) = (x.floor() as i32, y.floor() as i32);
                if f(x, y) {
                    return Some((x, y));
                }
            }
        }
        None
    }

    /// A tree standing where a mine's horse gin and pen, or a horse farm's
    /// pen, are to be: the ground its people clear before anything else.
    pub fn tree_in_gin(&self, world: &World) -> Option<(i32, i32)> {
        self.yard_ground(|x, y| world.inside(x, y) && world.canopy[world.idx(x as usize, y as usize)] != 0)
    }

    /// Where a dock's fisher stands on the pier, by their boat (`k`: which of
    /// the dock's boats is theirs).
    pub fn pier_spot(&self, k: usize) -> (f32, f32) {
        self.world(0.0, -14.0 - (k % 2) as f32 * 4.0)
    }

    /// The side of an alehouse its tower, wing or lean-to is not on, as a
    /// sign along u: its wing stands on +u in the second shape, its tower
    /// and lean-to on -u in the others.
    pub fn alehouse_side(&self) -> f32 {
        if self.layout() == 1 { -1.0 } else { 1.0 }
    }

    /// An alehouse's tables - the pixel each one's four by four start at,
    /// along u and v - and its lanterns' pixels, in its own terms (as
    /// `yard` puts them): a row of tables before it, a lantern at each
    /// front corner, and two of each along its free side
    /// (`alehouse_side`), mirrored there.
    pub fn alehouse_yard(&self) -> (Vec<(f32, f32)>, Vec<(f32, f32)>) {
        let (front, side) = ((self.front() + 1.0).floor(), self.alehouse_side());
        let tables = ALEHOUSE_TABLES.iter().map(|&u| (u, front + ALEHOUSE_ROW)).chain(ALEHOUSE_SIDE_TABLES.iter().map(|&(u, v)| if side > 0.0 { (u, v) } else { (-u - 3.0, v) })).collect();
        let lanterns = ALEHOUSE_LANTERNS.iter().map(|&(u, v)| (u, front + v)).chain(ALEHOUSE_SIDE_LANTERNS.iter().map(|&(u, v)| (side * u, v))).collect();
        (tables, lanterns)
    }

    /// The places to sit at it, in its own coordinates: where one sits, and
    /// what one is turned toward there - round an alehouse's tables, four
    /// to a table (24 since 2026-12-02, 16 before); else its kind's
    /// (`Kind::seats`).
    pub fn seats(&self) -> Vec<((f32, f32), (f32, f32))> {
        if self.kind != Kind::Alehouse {
            return self.kind.seats();
        }
        // (Half a pixel nearer the door than the pixels `yard` puts.)
        self.alehouse_yard()
            .0
            .into_iter()
            .flat_map(|(u, v)| {
                let v = v - 0.5;
                let table = (u + 1.5, v + 1.5);
                [(u + 0.5, v + 4.5), (u + 2.5, v + 4.5), (u - 1.5, v + 1.5), (u + 4.5, v + 1.5)].map(|at| (at, table))
            })
            .collect()
    }

    /// Where a dock's boats lie moored: alongside the pier, one either side.
    pub fn mooring(&self, k: usize) -> (f32, f32) {
        self.world(if k % 2 == 0 { 6.0 } else { -6.0 }, -17.0)
    }

    /// The end of a dock's pier, out over the water.
    pub fn pier_tip(&self) -> (f32, f32) {
        self.world(PIER_TIP.0, PIER_TIP.1)
    }

    /// A fishery's deck: planks over the water along its edge, DECK_REACH
    /// each way (along the bank, following its bends) from where the pier
    /// meets the water - two planks wide, railed on the water side, never
    /// onto the far bank. Each pixel with its cover.
    pub fn shore_deck(&self, world: &World) -> Vec<(u16, u16, u8)> {
        // Where the pier meets the water, and the water's edge nearest it.
        let Some(root) = (7..30).map(|v| self.world(0.0, -(v as f32))).find(|&(x, y)| world.inside(x as i32, y as i32) && is_water(world.ground[world.idx(x as usize, y as usize)])) else {
            return Vec::new();
        };
        // Never near the far bank: where the water narrows the deck would
        // reach across it, a way over the river (the owner, 2026-11-24).
        let far = self.far_bank(world, root);
        let near_far = |x: i32, y: i32| (-DECK_FAR_CLEAR..=DECK_FAR_CLEAR).any(|dy| (-DECK_FAR_CLEAR..=DECK_FAR_CLEAR).any(|dx| far.contains(&(x + dx, y + dy))));
        let open_water = |x: i32, y: i32| world.inside(x, y) && is_water(world.ground[world.idx(x as usize, y as usize)]) && world.cover[world.idx(x as usize, y as usize)] == C_NONE && !near_far(x, y);
        let bank = |x: i32, y: i32| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| world.inside(x + dx, y + dy) && !is_water(world.ground[world.idx((x + dx) as usize, (y + dy) as usize)]));
        // (From both sides of the pier, which parts the edge.)
        let (rx, ry) = (root.0 as i32, root.1 as i32);
        let starts: Vec<(i32, i32)> = (-6..=6).flat_map(|dy| (-6..=6).map(move |dx| (rx + dx, ry + dy))).filter(|&(x, y)| open_water(x, y) && bank(x, y)).collect();
        // Along the edge, step by step (diagonals too), as far as it reaches.
        let mut planks: std::collections::HashMap<(i32, i32), u32> = starts.iter().map(|&p| (p, 0)).collect();
        let mut queue: std::collections::VecDeque<(i32, i32)> = starts.into_iter().collect();
        while let Some((x, y)) = queue.pop_front() {
            let d = planks[&(x, y)];
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let p = (x + dx, y + dy);
                if d < DECK_REACH && !planks.contains_key(&p) && open_water(p.0, p.1) && bank(p.0, p.1) {
                    planks.insert(p, d + 1);
                    queue.push_back(p);
                }
            }
        }
        // A second plank beside each, then the rail - out over the water, not
        // onto the edge of the far bank.
        let mut deck: Vec<(u16, u16, u8)> = planks.keys().map(|&(x, y)| (x as u16, y as u16, C_BRIDGE)).collect();
        let mut taken: std::collections::HashSet<(i32, i32)> = planks.keys().copied().collect();
        let mut layer: Vec<(i32, i32)> = planks.keys().copied().collect();
        for cover in [C_BRIDGE, C_RAIL] {
            let mut next = Vec::new();
            for &(x, y) in &layer {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let p = (x + dx, y + dy);
                    if open_water(p.0, p.1) && !bank(p.0, p.1) && taken.insert(p) {
                        next.push(p);
                        deck.push((p.0 as u16, p.1 as u16, cover));
                    }
                }
            }
            layer = next;
        }
        deck.sort_unstable();
        deck
    }

    /// The land about a dock's water (`root`, where its pier meets it) that
    /// is not its own bank: what is not joined to where the dock stands by
    /// land within the square the deck can reach.
    pub fn far_bank(&self, world: &World, root: (f32, f32)) -> std::collections::HashSet<(i32, i32)> {
        let r = DECK_REACH as i32 + 2 * DECK_FAR_CLEAR + 4;
        let (rx, ry) = (root.0 as i32, root.1 as i32);
        let within = |x: i32, y: i32| (x - rx).abs() <= r && (y - ry).abs() <= r && world.inside(x, y);
        let land = |x: i32, y: i32| within(x, y) && !is_water(world.ground[world.idx(x as usize, y as usize)]);
        let mut near = std::collections::HashSet::new();
        let start = (self.x as i32, self.y as i32);
        let mut queue = std::collections::VecDeque::new();
        if land(start.0, start.1) {
            near.insert(start);
            queue.push_back(start);
        }
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = (x + dx, y + dy);
                if land(p.0, p.1) && near.insert(p) {
                    queue.push_back(p);
                }
            }
        }
        (ry - r..=ry + r).flat_map(|y| (rx - r..=rx + r).map(move |x| (x, y))).filter(|&(x, y)| land(x, y) && !near.contains(&(x, y))).collect()
    }

    /// A cottage's shape, from where it stands: 1 an L with a garden bed in
    /// its front corner, 2 a narrow gabled house with a bed all down one side,
    /// 4 a T - a gabled house across the back and a wing down to the door -
    /// with beds in both front corners; and whether it is mirrored. The plot
    /// is the same square for all.
    pub fn house_shape(&self) -> (u8, bool) {
        let h = hash2(self.x as u32, self.y as u32, 66);
        ([1, 2, 4][(h % 3) as usize], (h >> 8) & 1 == 1)
    }

    /// Is this pixel of a cottage's square (walls included) its garden?
    pub fn in_garden(&self, u: f32, v: f32) -> bool {
        if self.kind != Kind::House {
            return false;
        }
        let (shape, flip) = self.house_shape();
        let qu = if flip { -u } else { u };
        (qu > 2.5 && (shape == 2 || (shape == 1 && v > 0.5))) || (shape == 4 && v > 0.5 && qu.abs() > 3.5)
    }

    /// The front of a home that is house, not garden: its middle across, and half its width.
    fn frontage(&self) -> (f32, f32) {
        let (shape, flip) = self.house_shape();
        if self.kind == Kind::House && (shape == 1 || shape == 2) {
            (if flip { 3.5 } else { -3.5 }, 6.0)
        } else if self.kind == Kind::House && shape == 4 {
            (0.0, 3.5)
        } else {
            (0.0, 9.0)
        }
    }

    /// A unit of food from the kitchen gardens, in the `harvest`th harvest:
    /// a narrow cottage's bed down its side gives twice as much, an L's
    /// corner a third more, a T's two corners half again.
    pub fn garden_food(&self, harvest: u32) -> u32 {
        match self.house_shape().0 {
            2 => 2,
            1 => 1 + harvest.is_multiple_of(3) as u32,
            4 => 1 + harvest.is_multiple_of(2) as u32,
            _ => 1,
        }
    }

    /// A point on the porch, `along` (-1..=1) from one end to the other.
    pub fn porch_spot(&self, along: f32) -> (f32, f32) {
        let (mid, half) = self.frontage();
        let (u, v) = (mid + along * (half - 3.0), self.front() + 2.0);
        (self.x - u * self.dy + v * self.dx, self.y + u * self.dx + v * self.dy)
    }

    /// Records how warm the building is (0 = cold) in the wear layer beneath
    /// it, where the renderer reads it: a warm roof sheds snow, and a fire
    /// without fuel shows dead embers.
    pub fn set_heat(&self, world: &mut World, heat: u8) {
        self.pixels(0.0, |x, y, _, _| {
            let i = world.idx(x as usize, y as usize);
            if world.cover[i] >= C_BUILDING {
                world.wear[i] = heat;
            }
        });
    }

    /// Removes the building, leaving bare earth that grows over as its wear decays.
    pub fn unstamp(&self, world: &mut World) {
        self.unstamp_as(world, true);
    }

    /// As `unstamp`; `trodden` false for a site nobody worked on: the ground
    /// goes back as it was, no bare footprint left.
    pub fn unstamp_as(&self, world: &mut World, trodden: bool) {
        // (A stack lies on the ground, stamped on nothing: `Kind::Stack`.)
        if self.kind == Kind::Stack {
            return;
        }
        self.pixels(0.0, |x, y, _, _| {
            let i = world.idx(x as usize, y as usize);
            if world.cover[i] >= C_BUILDING || is_bridge(world.cover[i]) {
                world.cover[i] = C_NONE;
                world.wear[i] = 0;
                if trodden {
                    world.add_wear(x as usize, y as usize, 150);
                } else {
                    world.touch(x as usize, y as usize);
                }
            }
        });
        self.porch(|x, y| {
            let i = world.idx(x as usize, y as usize);
            if world.cover[i] == C_PORCH {
                world.cover[i] = C_NONE;
            }
        });
        self.woodbox(|x, y| {
            let i = world.idx(x as usize, y as usize);
            if world.inside(x, y) && world.cover[i] == M_LOGS {
                world.cover[i] = C_NONE;
            }
        });
        self.yard(|x, y, m| {
            let i = world.idx(x as usize, y as usize);
            if world.inside(x, y) && world.cover[i] == m {
                world.cover[i] = C_NONE;
            }
        });
        self.garden(|x, y| {
            let i = world.idx(x as usize, y as usize);
            if world.inside(x, y) && world.cover[i] == C_GARDEN {
                world.cover[i] = C_NONE;
            }
        });
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Building {
    pub pose: Pose,
    pub door: (u16, u16),
    /// Villagers living here (houses) or working here.
    pub residents: u8,
    pub workers: u8,
    /// How many of its places the town plan wants filled just now
    /// (`Game::plan_places`); u8::MAX while nothing says otherwise. And since
    /// when it has had nothing to do (u64::MAX: it has work).
    pub wanted: u8,
    pub idle_from: u64,
    /// The most the player lets work here (`Command::Staff`, the + and -
    /// on its card); None: as many as the town plan wants.
    #[serde(default)]
    pub staff: Option<u8>,
    /// A town hall's or a town planner's build area (`Game::planner_at`):
    /// its size in percent of PLAN_REACH, then each zone's weight in
    /// percent (`Zone`; `Command::Zone`, the sliders by its card).
    #[serde(default = "full_zone")]
    pub zone: [u8; 1 + ZONES],
    /// A paving yard's stone a day for the stone roads, 0 to
    /// ROAD_BUDGET_MAX (`Command::Roads`, the slider on its panel).
    #[serde(default = "road_stone")]
    pub road_stone: u8,
    /// Put first by the player (`Command::Prioritise`): its places filled
    /// before every trade's, drawing hands from any other work however far,
    /// and all of them wanted whatever the town plan says.
    #[serde(default)]
    pub first: bool,
    /// Switched off by the player (`Command::Disable`, the owner,
    /// 2026-11-30): no places at it (`places`), so its people are let go to
    /// other work; nothing wanted of it (`work_wanted`); nothing carried to
    /// it but its horses' hay (`haul::supplies`). What it made is still
    /// fetched. Never with `first`.
    #[serde(default)]
    pub disabled: bool,
    /// Marked by the villagers themselves (`Game::settle`), not the
    /// player: while nothing is built of it yet, a building the player
    /// places over it takes its ground (`Game::give_way`; the owner,
    /// 2026-11-30: "we dont want auto geneated things to block buildings").
    #[serde(default)]
    pub founded: bool,
    /// A mine upgraded on its card: twice the places (`Building::jobs`).
    #[serde(default)]
    pub upgraded: bool,
    /// Its upgrade ordered and not yet done (`Game::upgrade`): its materials
    /// brought to it, and the builders' ticks of work on it so far.
    #[serde(default)]
    pub upgrading: bool,
    #[serde(default)]
    pub up_work: u32,
    /// Its upgrade's materials brought so far, by `Kind::upgrade_cost`.
    #[serde(default)]
    pub up_goods: [u16; 4],
    /// A cottage being joined with the one beside it (its index) into a
    /// town house (`Game::plan_joins`): the work done as a new roof's.
    #[serde(default)]
    pub joining: Option<u16>,
    /// Unique per building ever placed; slots in the building list are reused.
    pub serial: u32,
    pub style: u8,
    /// A site until the villagers have put in `Kind::build_work` ticks of labour.
    pub built: bool,
    pub progress: u32,
    /// Villagers building it, or - once built - on their way to fetch from it.
    pub builders: u8,
    /// Warmth: a house with fuel in winter, a fire pit with wood. 0 = cold.
    pub heat: u8,
    /// What a mine has dug, a mill ground or a bakery baked and nobody has
    /// carried away yet; and what a mill or bakery has been brought to work on.
    pub stored: u8,
    /// A mine's units dug toward its next batch (MINE_BATCH), not yet up
    /// in its yard; and the work toward the next unit (0 to 1), which every
    /// miner at work adds to at their own pace - the batch's ring, so it
    /// fills steadily and holds its place overnight (the owner, 2026-11-24).
    /// At a workshop `dig` is its batch (0 to 1), which all at work there
    /// add to (since 2026-11-25).
    pub dug: u8,
    #[serde(default)]
    pub dig: f32,
    pub input: u8,
    /// How far it is to open water, up to WATER_SEARCH: what a farm's
    /// fields depend on.
    pub water: f32,
    /// The day it was finished: a mine digs less as it ages. A site: the
    /// day it was marked out (since 2026-11-26).
    pub since: u32,
    /// What it has made: so far this year, and all of last year.
    pub made: [u32; 2],
    /// What it made each of the last YEAR_DAYS days, the latest at
    /// `day % YEAR_DAYS` (for its card: yesterday, and the past year); and
    /// `made[0]` as it stood at the start of today.
    pub made_days: [u32; crate::config::YEAR_DAYS as usize],
    pub made_at_dawn: u32,
    /// What it made of each good, a day to a slot: today first, then the
    /// seven days before (`count_made`, turned on at dawn) - for its
    /// card's production list (owner, 2026-11-21).
    #[serde(default)]
    pub made_week: Vec<(Cargo, [u32; 8])>,
    /// A farm's wood from clearing its land - the trees felled sowing,
    /// clearing for next year or closing a pen - each of the last YEAR_DAYS
    /// days as `made_days` (for its card), and so far today.
    pub cleared_days: [u32; crate::config::YEAR_DAYS as usize],
    pub cleared_today: u32,
    /// A tower's kills - the dead felled by what was shot from it - each
    /// of the last YEAR_DAYS days as `made_days`, and so far today (the
    /// owner, 2026-11-30).
    #[serde(default)]
    pub kills_days: [u32; crate::config::YEAR_DAYS as usize],
    #[serde(default)]
    pub kills_today: u32,
    /// A paving yard's road stone used, each of the last YEAR_DAYS days as
    /// `made_days` (the owner, 2026-12-01); today's is
    /// `Game::paved_by_yard`.
    #[serde(default)]
    pub paved_days: [u32; crate::config::YEAR_DAYS as usize],
    /// Ticks it has been on fire (0: not burning), and what the bucket line
    /// has thrown on the fire so far.
    pub burning: u32,
    /// Ticks of mending the materials set down at it pay for (`sim::mason`).
    #[serde(default)]
    pub mend: u32,
    /// A mason's horse carts out with its masons.
    #[serde(default)]
    pub carts_out: u8,
    /// A wall's section or a gatehouse a giant knocked down: a site again,
    /// raised before any other (`Game::batter`).
    pub broken: bool,
    /// A site with trees standing or loose stones lying on it: they are
    /// felled and mined first - clearance - and are its first timber and
    /// stone (`Game::to_clear`).
    pub trees: bool,
    /// A town hall's or a town planner's "auto build" box unticked: the
    /// villagers found nothing of their own in its build area (the owner,
    /// 2026-11-26: a new game's town hall starts with it unticked, a town
    /// planner ticked). (Missing in an older save: ticked - a town loaded
    /// plays on as it did.)
    #[serde(default)]
    pub auto_off: bool,
    /// A ballista's windlass: crew-ticks of winding till it can loose again
    /// (a cannon tower's: of loading). And where a cannon tower last shot,
    /// for its cannon and its crew to be turned to; (0, 0) before it has.
    pub winding: u16,
    #[serde(default)]
    pub aim: (f32, f32),
    /// A tower's training (`Game::tower_drill`), in ticks of a full crew:
    /// up to TOWER_TRAIN_TICKS, and to a tenth of that for each of its own
    /// crew; and how many of them there were last tick, so that those let
    /// go take their share (`Game::drill_tower`).
    #[serde(default)]
    pub drilled: u32,
    #[serde(default)]
    pub crew_was: u8,
    /// A tower's last tick with one of the dead in its bowmen's reach, and
    /// the tick that fight began (`Game::tower_turn`).
    #[serde(default)]
    pub aimed: (u64, u64),
    pub quench: u32,
    /// What a store or a market holds, by `Cargo`. A store's goods add up,
    /// over all stores, to the village's stock (`Game::stock`).
    #[serde(with = "crate::save::by_good")]
    pub goods: [u32; GOODS],
    /// The middle of the water a dock last fished, where its boats go out to.
    pub fishing_at: (f32, f32),
    /// A mine whose pair of horses walks its capstan today, fed; a horse
    /// farm whose spare horses were fed today.
    pub horsed: bool,
    /// A mine whose horse gin and pen, or a horse farm's or sheep farm's
    /// pen, has been cleared of trees.
    pub yard_clear: bool,
    /// A sheep farm's flock (`Game::tend_flocks`).
    pub flock: u8,
    /// A house's tier (1 thatch, 2 wood shingles, 3 clay tiles), whether its
    /// next roof is coming (`Game::plan_roofs`), and how far its roofer has
    /// come (`Game::roof`).
    pub tier: u8,
    pub roofing: bool,
    pub roof_work: u32,
    /// A mine's own horse cart is out on the road with one of its miners.
    pub cart_away: bool,
    /// The horses kept here: a mine's pair at its gin, a horse farm's herd,
    /// or horses that came with a wagon, at a logistics center or the hall.
    pub horses: u8,
    /// The tick at which villagers finished building it (0: it was not
    /// built by them): its first tenant carries a bundle in for a while after.
    pub raised: u64,
    /// A garrison: where its new companies meet (else the spawn point, or
    /// out before its door).
    pub rally: Option<(f32, f32)>,
    /// Which of its seats is offered next to someone looking for one.
    pub seat_next: u8,
    /// A store's setting for each good, as the player left it, and what it
    /// comes to (never `Auto`).
    #[serde(with = "crate::save::by_good")]
    pub policy: [Flow; GOODS],
    #[serde(with = "crate::save::by_good")]
    pub flow: [Flow; GOODS],
    /// The goods a yard or barn is barred from taking in (the owner,
    /// 2026-12-02: "a way to disable input of resources"): none of them is
    /// brought or handed in there - it has no room for them (`room`) - and
    /// what it holds of them is sent away (`Game::plan_flows`). Taken out
    /// as ever. All false: it takes everything it keeps.
    #[serde(with = "crate::save::by_good")]
    pub barred: [bool; GOODS],
    /// How much of each good the player wants a store to hold
    /// (`Kind::has_targets`; the owner, 2026-12-03); 0: no target. Haulers
    /// fill it up to that from other stores' spare goods (`gives`).
    #[serde(default = "super::no_targets", with = "crate::save::by_good")]
    pub targets: [u32; GOODS],
    /// A wall's or moat's section: its own pixels along the line (`wall.rs`).
    pub line: Option<Box<super::wall::Piece>>,
    /// A fishery's deck along the water's edge, laid when it is finished:
    /// each pixel and its cover (`Pose::shore_deck`).
    pub deck: Vec<(u16, u16, u8)>,
    /// Work done with its tools toward the next one worn out (`npc::wear_tools`).
    #[serde(default)]
    pub tool_wear: u32,
    /// What a carpenter's has on its benches: barrels, carts or horse carts.
    pub making: super::npc::Cargo,
    /// Food on its way home to this house's pantry, carried by its people.
    pub pantry_due: u32,
    /// A house's inn (`Game::tend_inns`): the nearest alehouse within
    /// TAVERN_WALK_SECS of it with seats left for its drinkers, where they
    /// go of an evening; a garrison's, the nearest; NONE for none.
    #[serde(default = "no_building")]
    pub inn: u16,
    /// The goods a workshop that makes several is not to make (a bit for
    /// each `Cargo`), switched off by the player on its card.
    #[serde(with = "crate::save::good_bits")]
    pub off: u64,
    /// A carpenter's, weaponsmith's, arrowsmith's or leatherworker's order (`order_goods`,
    /// in that order): how many more of each the player has asked for, made
    /// one of each in turn before it goes back to making what the town
    /// wants (`Game::ordered_next`).
    #[serde(default)]
    pub orders: [u16; 4],
    /// A charcoal kiln: ticks left to burn (0: not burning).
    pub kiln: u32,
    /// Where a woodcutter's or forager's people have worked lately (for a
    /// forester's hut, the spots felled and not yet planted again).
    pub trail: Vec<(u16, u16)>,
    /// A forester's hut plants today rather than fells (`Game::plan_forestry`).
    pub planting: bool,
    /// A forester's hut set to CLEAR CUT by the player (`Command::ClearCut`,
    /// the owner, 2026-11-30): it fells and never plants. False, CUT &
    /// PLANT, for every new hut and every hut of an older save.
    #[serde(default)]
    pub clear_cut: bool,
    /// Its people found nothing within reach to work on, and are free hands
    /// until this tick (`Game::bare`).
    #[serde(skip)]
    pub bare_till: u64,
    /// The tick a crystal mine last blasted (`npc::dig`), for its cloud of
    /// dust; 0 for never. Seen only.
    #[serde(skip)]
    pub blasted: u64,
    /// A mage tower's bolts left in the rune stone in hand (`Game::cast`):
    /// MAGE_BOLTS once one is taken from its store, 0 when it is spent.
    #[serde(default)]
    pub charge: u8,
    /// What a farm's animals, bees and winter spinning have given and nobody
    /// has fetched yet: meat, hides, honey, yarn, hay.
    #[serde(with = "crate::save::by_yard")]
    pub yard: [u8; 5],
    /// Wood lying at the building to be fetched: trees felled clearing its
    /// site, its yard or its land. A site's builders use it first.
    pub felled: u8,
    /// A forester's hut: trees its foresters have felled since one of them
    /// last went for a loose stone (FORESTER_STONE_EVERY).
    pub since_stone: u8,
    /// Stone lying at a forester's hut to be fetched: mined round it while
    /// no store had room for it.
    pub stone_pile: u8,
    /// Fields of a farm, or the rock face of a mine.
    pub sweep: Option<Sweep>,
}

impl Building {
    /// Takes over what the player has set `of` to (`Command::CopySettings`).
    pub fn set_as(&mut self, of: &Building) {
        (self.staff, self.first, self.disabled) = (of.staff, of.first, of.disabled);
        (self.zone, self.auto_off, self.road_stone) = (of.zone, of.auto_off, of.road_stone);
        (self.policy, self.barred, self.targets) = (of.policy, of.barred, of.targets);
        (self.off, self.clear_cut, self.rally) = (of.off, of.clear_cut, of.rally);
    }

    /// How much of `from` a workshop has at hand to work on: a brewery keeps
    /// a stack of each thing it brews from.
    pub fn to_work_on(&self, from: super::npc::Cargo) -> u32 {
        if self.kind() == Kind::Brewery { self.goods[from as usize] } else { self.input as u32 }
    }

    /// How many cells of a pile its stock fills.
    pub fn pile_cells(&self, p: &Pile) -> usize {
        let n = match p.count {
            Count::Input => self.input as u32,
            Count::Stored => self.stored as u32,
            Count::Goods(c) => self.goods[c as usize],
            Count::Made => self.made[0],
            // (Counted from the town's stock: `render::piles_pass`.)
            Count::Wares => 0,
            Count::Fill => {
                let room: u32 = self.kind().holds().unwrap_or_else(|| (0..GOODS).map(|g| self.kind().store_room(g)).sum::<u32>()).max(1);
                let held: u32 = self.goods.iter().sum();
                return ((held as u64 * (p.cols as u64 * p.rows as u64)).div_ceil(room as u64)) as usize;
            }
        };
        (n.div_ceil(p.per.max(1)) as usize).min(p.cols as usize * p.rows as usize)
    }

    /// How long a dock's boats take to row from the pier to the water it last
    /// fished (or a little way off the pier, before it has fished any).
    pub fn sail_ticks(&self) -> u32 {
        let tip = self.pose.pier_tip();
        let to = if self.fishing_at != (0.0, 0.0) { self.fishing_at } else { self.pose.world(0.0, -40.0) };
        ((to.0 - tip.0).hypot(to.1 - tip.1) / BOAT_PACE) as u32
    }

    pub fn kind(&self) -> Kind {
        self.pose.kind
    }

    /// How much of a good this store has room for: its kind's room and, for
    /// food, meat, fish and ale, BARREL_ROOM more for each of the first
    /// BARRELS_COUNTED barrels it holds.
    pub fn room(&self, cargo: usize) -> u32 {
        self.room_given(cargo, None)
    }

    /// Its room for every good at once, what it holds added up once for
    /// them all (the stocktake asks every store after every good each tick:
    /// good by good, a yard or barn added up its goods once for each).
    pub fn rooms(&self) -> [u32; GOODS] {
        let held = self.kind().holds().map(|_| self.held());
        std::array::from_fn(|c| self.room_given(c, held))
    }

    /// `room`, with what it holds against its total (`held`) if that is
    /// already added up.
    // (Always inline: left to itself the compiler stopped at 40 goods, and
    // `rooms` was no faster than asking good by good - `tests/npc_speed.rs`.)
    #[inline(always)]
    fn room_given(&self, cargo: usize, held: Option<u32>) -> u32 {
        use super::npc::Cargo;
        // (Barred by the player: no room for it at all.)
        if self.barred[cargo] {
            return 0;
        }
        let mut base = self.kind().store_room(cargo);
        // A yard or a barn: its whole room, less what the other goods in it
        // take up.
        if base > 0 && self.kind().holds().is_some() && !is_cart(cargo) {
            base = base.saturating_sub(held.unwrap_or_else(|| self.held()) - self.goods[cargo]);
        }
        // An arrow supply: one box of ARROW_SUPPLY_STORE sheaves, iron-headed
        // and wooden arrows sharing it (the owner, 2026-11-26: 600 arrows in
        // all; 600 of each before).
        if base > 0 && self.kind() == Kind::ArrowSupply {
            let quiver: u32 = Cargo::QUIVER.iter().map(|&c| self.goods[c as usize]).sum();
            base = base.saturating_sub(quiver - self.goods[cargo]);
        }
        let barrelled = [Cargo::Food, Cargo::Meat, Cargo::Fish, Cargo::Ale].iter().any(|&c| c as usize == cargo);
        if base > 0 && barrelled { base + self.goods[Cargo::Barrels as usize].min(BARRELS_COUNTED) * BARREL_ROOM } else { base }
    }

    /// How much of a good it may give up to a building of kind `to`: all it
    /// holds - but only what is over its own target to a yard or barn, and a
    /// soldiers' store's to another (of a barred good, all of it).
    pub fn gives(&self, to: Kind, cargo: usize) -> u32 {
        let stores = to.holds().is_some() || (to.has_targets() && self.kind().holds().is_none());
        let kept = if stores && !self.barred[cargo] { self.targets[cargo] } else { 0 };
        self.goods[cargo].saturating_sub(kept)
    }

    /// What a yard or barn holds against its total: everything but carts.
    pub fn held(&self) -> u32 {
        use super::npc::Cargo;
        self.goods.iter().sum::<u32>() - self.goods[Cargo::Carts as usize] - self.goods[Cargo::HorseCarts as usize]
    }

    /// How far a planner's build area reaches from it (`Game::planner_at`).
    pub fn plan_reach(&self) -> f32 {
        self.zone[0] as f32 / 100.0 * PLAN_REACH
    }

    pub fn door_px(&self) -> (f32, f32) {
        (self.door.0 as f32, self.door.1 as f32)
    }

    /// What a workshop has made and not yet had carried away: for a farm,
    /// the yarn spun in winter; for a horse farm nothing (its `stored` counts
    /// toward the next foal, who walks: until 2026-11-24 it read as a full
    /// yard); for anything else its storage slots.
    pub fn made(&self) -> u8 {
        match self.kind() {
            Kind::Farm => self.yard[3],
            Kind::Stable => 0,
            _ => self.stored,
        }
    }

    /// Made `n` of `c`: counted in `made` and in the good's own week.
    pub fn count_made(&mut self, c: Cargo, n: u32) {
        self.made[0] += n;
        self.note_made(c, n);
    }

    /// Made `n` of `c` besides what `made` counts (hides, straw): only in
    /// the good's own week.
    pub fn note_made(&mut self, c: Cargo, n: u32) {
        if n == 0 {
            return;
        }
        match self.made_week.iter_mut().find(|(g, _)| *g == c) {
            Some((_, days)) => days[0] += n,
            None => {
                let mut days = [0; 8];
                days[0] = n;
                self.made_week.push((c, days));
            }
        }
    }

    pub fn made_mut(&mut self) -> &mut u8 {
        if self.kind() == Kind::Farm { &mut self.yard[3] } else { &mut self.stored }
    }

    /// Notes a place its people worked, keeping the last TRAIL_LENGTH.
    pub fn note_work(&mut self, x: f32, y: f32) {
        if self.trail.len() >= TRAIL_LENGTH {
            self.trail.remove(0);
        }
        self.trail.push((x as u16, y as u16));
    }

    /// How many of a mine's storage slots are full.
    pub fn slots(&self) -> u8 {
        self.stored / SLOT_UNITS
    }

    /// A stone quarry being upgraded, short of stone for it: where stone
    /// stands in its upgrade's cost (`Building::up_goods`), and how much is
    /// still wanting. Its own stone goes into it, all it digs till then, and
    /// none is hauled to it (the owner, 2026-12-16: "Stone Quarters will
    /// dedicate all their stone output until their upgrade is completed").
    pub fn stone_for_upgrade(&self) -> Option<(usize, u32)> {
        if self.kind() != Kind::Mine || !self.upgrading {
            return None;
        }
        let cost = self.pose.upgrade_cost();
        let k = cost.iter().position(|&(c, _)| c == Cargo::Stone)?;
        Some((k, cost[k].1.saturating_sub(self.up_goods[k] as u32))).filter(|&(_, want)| want > 0)
    }

    /// How much its yard holds before its workers stop and wait for
    /// carriers: a mine's MINE_YARD_SLOTS slots, anything else's MINE_SLOTS.
    pub fn yard_room(&self) -> u8 {
        SLOT_UNITS * if self.kind().quarries().is_some() { MINE_YARD_SLOTS } else { MINE_SLOTS }
    }

    /// How much of a good waits here at most (`Game::held`): `yard_room`, but
    /// more of a lodge's and an animal farm's meat, and of a farm's crop and
    /// straw whatever is reaped.
    pub fn waits_most(&self, c: super::npc::Cargo) -> u32 {
        use super::npc::Cargo;
        match (self.kind(), c) {
            (Kind::Hunter, Cargo::Meat) => LODGE_YARD as u32,
            (Kind::PigFarm | Kind::SheepFarm, Cargo::Meat) => HERD_YARD as u32,
            (Kind::Farm, Cargo::Grain | Cargo::Potatoes | Cargo::Hemp | Cargo::Hay) => u8::MAX as u32,
            _ => self.yard_room() as u32,
        }
    }

    /// How many work here at most: its kind's places, twice as many once
    /// upgraded (`Command::Upgrade`).
    pub fn jobs(&self) -> u8 {
        self.kind().jobs() * if self.upgraded { 2 } else { 1 }
    }

    /// How much faster its workers go for the tools kept there: its kind's
    /// `tool_boost` with one for every place, less in proportion with
    /// fewer; 1.0 where tools are not used.
    pub fn tool_pace(&self) -> f32 {
        let Some(boost) = self.kind().tool_boost() else { return 1.0 };
        let share = self.goods[Cargo::Tools as usize] as f32 / self.jobs().max(1) as f32;
        1.0 + boost * share.min(1.0)
    }

    /// How many ticks of its full crew's work wear out one of its tools:
    /// each tool lasts TOOL_LIFE days of work (WORK_SHARE of a day) at a
    /// boost of TOOL_LIFE_BOOST, less in proportion to a bigger boost.
    pub fn tool_life(&self) -> u32 {
        let wear = self.kind().tool_boost().map_or(1.0, |b| b / TOOL_LIFE_BOOST);
        (((TOOL_LIFE as f32 * WORK_SHARE * DAY_TICKS as f32) as u32 * self.jobs().max(1) as u32) as f32 / wear) as u32
    }

    /// How far the tool wearing out next has gone, 0..1.
    pub fn tool_worn(&self) -> f32 {
        (self.tool_wear as f32 / self.tool_life().max(1) as f32).min(1.0)
    }

    /// How many units of something used `per_batch` a batch of `ticks` its
    /// full crew gets through in a day's work (WORK_SHARE of a day each):
    /// what a workshop keeps on hand (the owner, 2026-11-23).
    pub fn day_units(&self, per_batch: u32, ticks: u32) -> u32 {
        (self.jobs().max(1) as u32 * per_batch * (WORK_SHARE * DAY_TICKS as f32) as u32).div_ceil(ticks.max(1))
    }

    /// A logistics center's own haulers' places: LOGISTICS_STAFF, twice that
    /// upgraded, no more than the player allows (`staff`). Its temps' places
    /// come on top (`Game::plan_logistics`).
    pub fn hauler_places(&self) -> u8 {
        (LOGISTICS_STAFF * if self.upgraded { 2 } else { 1 }).min(self.staff.unwrap_or(u8::MAX))
    }

    /// Calls `f` for the ground its trees and loose stones are cleared off
    /// (`Game::to_clear`): under it and SITE_MARGIN round it, where its wood
    /// box, garden, hives and the things of its yard are set out, an
    /// alehouse's drinking yard, the lane to a pen's gate, the doorway - and
    /// with `pens` a pen or a mine's horse gin. A wall's: its own pixels.
    pub fn ground(&self, pens: bool, mut f: impl FnMut(i32, i32)) {
        let p = &self.pose;
        if let Some(line) = self.line.as_deref() {
            return line.px.iter().for_each(|&(x, y, ..)| f(x as i32, y as i32));
        }
        // (A stack lies on the ground, whatever grows there.)
        if p.kind == Kind::Stack {
            return;
        }
        p.pixels(SITE_MARGIN, |x, y, _, _| f(x, y));
        p.woodbox(&mut f);
        p.garden(&mut f);
        p.yard(|x, y, _| f(x, y));
        if p.kind == Kind::Farm {
            p.hives(|x, y, _| f(x, y));
        }
        if p.kind.keeps_ground() && (pens || p.kind == Kind::Alehouse) {
            let r = p.reach_all() as i32 + 1;
            for (x, y) in (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (p.x as i32 + dx, p.y as i32 + dy))) {
                if p.owns(x as f32 + 0.5, y as f32 + 0.5) {
                    f(x, y);
                }
            }
        }
        if pens {
            p.yard_ground(|x, y| {
                f(x, y);
                false
            });
        }
        for (dx, dy) in (-DOORWAY..=DOORWAY).flat_map(|dy| (-DOORWAY..=DOORWAY).map(move |dx| (dx, dy))) {
            f(self.door.0 as i32 + dx, self.door.1 as i32 + dy);
        }
    }

    /// Redraws the building as it stands (after its storage slots changed).
    pub fn restamp(&self, world: &mut World) {
        match self.line.as_deref() {
            Some(p) => p.stamp(world, 1.0),
            None => self.pose.stamp(world, self.style, 1.0, self.slots()),
        }
    }
}

impl Pose {
    /// A stone circle's pixel (`Kind::StoneCircle`): each standing stone a
    /// hewn slab (`CIRCLE_STONES`), its edge toward the light (the
    /// north-west, as the roofs') pale and the far one dark, its own rune
    /// (`RUNES`) cut in its middle and painted red; the altar a flat slab
    /// with a red crystal on it; the trodden ring between - walked on, as a
    /// yard. The light and the runes go by the map, not by the circle's
    /// turn: a rune turned on a 3 px grid is no rune.
    fn circle(&self, u: f32, v: f32) -> u8 {
        // A pixel's step on the map, in the circle's own terms, and back.
        let local = |x: f32, y: f32| {
            let u = -x * self.dy + y * self.dx;
            (if self.mirror { -u } else { u }, x * self.dx + y * self.dy)
        };
        let map = |u: f32, v: f32| {
            let u = if self.mirror { -u } else { u };
            (-u * self.dy + v * self.dx, u * self.dx + v * self.dy)
        };
        let (lit, far) = (local(-1.0, -1.0), local(1.0, 1.0));
        let face = |s: &Slab| {
            if !s.holds(u + lit.0, v + lit.1) {
                M_SPOIL
            } else if !s.holds(u + far.0, v + far.1) {
                M_MORTAR
            } else {
                M_STONE
            }
        };
        // A shape of 3 px across on the map, rows of it from the top, at
        // (x, y) from its middle.
        let cut = |rows: &[u8], x: f32, y: f32| {
            let (col, row) = ((x + 1.5).floor(), (y + rows.len() as f32 / 2.0).floor());
            (0.0..3.0).contains(&col) && row >= 0.0 && rows.get(row as usize).is_some_and(|r| r & (0b100 >> col as u8) != 0)
        };
        for s in &CIRCLE_STONES {
            if s.holds(u, v) {
                let (x, y) = map(u - s.at.0, v - s.at.1);
                return if cut(&RUNES[s.rune], x, y) { M_RUNE } else { face(s) };
            }
        }
        if ALTAR.holds(u, v) {
            // (The crystal stood up on it, a gem 3 px by 4.)
            let (x, y) = map(u, v);
            return if cut(&[0b010, 0b111, 0b111, 0b010], x, y) { M_RUNE } else { face(&ALTAR) };
        }
        M_YARD
    }
}

impl Kind {
    /// Of what `requires` asks, what must be built, not only marked out: a
    /// horse farm's hay cutter (the owner, 2026-11-26).
    pub fn built_first(self) -> &'static [Kind] {
        match self {
            Kind::Stable => &[Kind::HayCutter],
            // (Iron step by step: the owner, 2026-11-27 - all three could
            // be marked at once till then.)
            Kind::Smelter => &[Kind::IronMine],
            Kind::SulphurMine => &[Kind::TileKiln, Kind::Smelter],
            Kind::PowderMaker => &[Kind::SulphurMine],
            Kind::CannonMaker => &[Kind::Smelter, Kind::PowderMaker],
            Kind::BombForge | Kind::PowderMine => &[Kind::PowderMaker],
            // (Magic stands on black powder: magic-plan.md.)
            Kind::CrystalMine => &[Kind::PowderMaker],
            Kind::StoneCircle => &[Kind::CrystalMine],
            Kind::MageTower => &[Kind::StoneCircle],
            Kind::ThunderMortar => &[Kind::MageTower, Kind::CannonMaker],
            Kind::Smithy => &[Kind::Smelter],
            Kind::Garrison => &[Kind::Weaponsmith, Kind::Arrowsmith],
            // (And from the coal mine to the weaponsmith, each the moment the
            // one before stands, no day to wait for: the owner, 2026-11-29.
            // Till then the iron mine wanted a coal mine only marked, and
            // waited till half a season before the first wave; the
            // weaponsmith waited for that wave's day.)
            Kind::IronMine => &[Kind::CoalMine],
            Kind::Weaponsmith => &[Kind::Smelter],
            _ => &[],
        }
    }

    /// What must stand (finished, where `built_first` says, else only
    /// marked) before this can be marked, by the player or the villagers
    /// (owner, 2026-11-20): each group one of its kinds. What the player is
    /// told while one is missing is made from the names (`missing`).
    pub fn requires(self) -> &'static [&'static [Kind]] {
        use Kind::*;
        match self {
            // The industry starts with a forester (owner, 2026-11-21).
            // (And a mushroom farm, grown on wood: 2026-12-02.)
            Mine | CharcoalBurner | ClayPit | MushroomFarm => &[&[Woodcutter]],
            // A stone quarry before coal and iron (the owner, 2026-11-26).
            CoalMine => &[&[Woodcutter], &[Mine]],
            // (A coal mine placed before it - a site will do: the owner,
            // 2026-11-27.)
            IronMine => &[&[Woodcutter], &[Mine], &[CoalMine]],
            // (Black powder: the owner, 2026-11-30 - a brick kiln and an iron
            // smelter built before a sulphur mine can be placed.)
            SulphurMine => &[&[TileKiln], &[Smelter]],
            PowderMaker => &[&[SulphurMine]],
            CannonMaker => &[&[Smelter], &[PowderMaker]],
            BombForge | ExplosiveStorage | PowderMine => &[&[PowderMaker]],
            CannonTower => &[&[CannonMaker]],
            CrystalMine => &[&[PowderMaker]],
            StoneCircle => &[&[CrystalMine]],
            MageTower => &[&[StoneCircle]],
            ThunderMortar => &[&[MageTower], &[CannonMaker]],
            Stable => &[&[Woodcutter], &[HayCutter]],
            Mill => &[&[Farm]],
            Bakery => &[&[Mill]],
            Brewery => &[&[Farm]],
            Alehouse => &[&[Brewery]],
            PigFarm => &[&[Farm]],
            // (A brick kiln for the bricks they are built of: 2026-11-25.)
            Smelter => &[&[Woodcutter], &[IronMine], &[CoalMine, CharcoalBurner], &[TileKiln]],
            Smithy => &[&[Woodcutter], &[Smelter], &[TileKiln]],
            // (Open with a forester since 2026-11-26, the owner's: wooden arms
            // for the militia from the start; a smelter and a brick kiln before.)
            // (A woodwright first, and bricks for its walls: the owner,
            // 2026-11-26 - iron arms only, the wooden ones the woodwright's.)
            Weaponsmith => &[&[Woodcutter], &[Woodwright], &[TileKiln], &[Smelter]],
            Woodwright => &[&[Woodcutter]],
            Arrowsmith => &[&[Woodcutter]],
            // (Archery and Swordsmen waited for a war stable 2026-11-24 to
            // 26, open from the start till 2026-12-01; since, the owner's: a
            // weaponsmith or a fletcher built first, `built_first`.)
            Garrison => &[&[Weaponsmith, Arrowsmith]],
            Armory => &[&[Weaponsmith, Woodwright]],
            ArrowSupply => &[&[Arrowsmith]],
            Tannery => &[&[Woodcutter], &[Hunter, SheepFarm, PigFarm]],
            Leatherworker => &[&[Tannery]],
            // (A sheep farm, not a farm's hemp too: the owner, 2026-11-27.)
            // (The spinner its yarn: the owner, 2026-11-29.)
            Spinner => &[&[Woodcutter], &[SheepFarm]],
            Weaver => &[&[Woodcutter], &[Spinner]],
            TileKiln => &[&[Woodcutter], &[ClayPit]],
            Carpenter | Mason => &[&[Woodcutter]],
            _ => &[],
        }
    }

    /// What the player is told while the `group`th of `requires` stands
    /// nowhere: "BUILD A FARM OR A SHEEP FARM BEFORE A WEAVER", from the
    /// buildings' names (made once, then kept).
    /// (`marked`: one stands marked out, where it must be built first -
    /// "FINISH THE IRON MINE BEFORE A SMELTER".)
    pub fn missing(self, group: usize, marked: bool) -> &'static str {
        static MADE: std::sync::Mutex<Vec<((Kind, usize, bool), &'static str)>> = std::sync::Mutex::new(Vec::new());
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&(_, why)) = made.iter().find(|(k, _)| *k == (self, group, marked)) {
            return why;
        }
        let a = |k: Kind| format!("{} {}", if k.name().starts_with(['A', 'E', 'I', 'O', 'U']) { "AN" } else { "A" }, k.name());
        let any: Vec<String> = self.requires()[group].iter().map(|&k| a(k)).collect();
        let any = match any.split_last() {
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{} OR {last}", rest.join(", ")),
            None => String::new(),
        };
        let why: &'static str = Box::leak(if marked { format!("FINISH THE {} BEFORE {}", self.requires()[group].iter().map(|k| k.name()).collect::<Vec<_>>().join(" OR "), a(self)) } else { format!("BUILD {any} BEFORE {}", a(self)) }.into_boxed_str());
        made.push(((self, group, marked), why));
        why
    }
}
