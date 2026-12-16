//! Game state and the fixed-tick simulation step.
//!
//! The simulation is single-threaded and deterministic: the same seed and the
//! same commands at the same ticks always give the same world. The only work
//! done on other threads is building flow fields, which are pure functions of a
//! snapshot and are installed at a fixed later tick.

pub mod building;
pub mod haul;
pub mod land;
pub mod nav;
pub mod npc;
mod settle;
pub mod sight;
pub mod sweep;
pub mod dead;
pub mod debug;
pub mod tide;
pub mod trap;
mod squares;
pub mod fire;
pub mod supply;
pub mod remember;
pub mod war;
pub mod wall;
pub mod walkway;
pub mod camp;
pub mod tents;
pub mod homes;
pub mod noise;
pub mod plan;
pub mod score;
mod wild;
pub mod why;
pub mod explain;
mod roads;
mod archers;
pub mod herd;
pub mod lair;
mod mason;

use crate::config::*;
use crate::rng::{hash2, Rng};
use crate::time::{Clock, AUTUMN, SPRING, SUMMER, WINTER};
use crate::world::*;
use building::*;
use nav::{build_field, Field, Nav};
use npc::{output_of, Cargo, Npc, State};
use std::ops::Range;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use sweep::{Sweep, Task};

/// A head count by occupation.
pub struct Census {
    pub by_job: [usize; KINDS],
    /// How many places each kind of workplace has in all.
    pub places: [usize; KINDS],
    /// Grown villagers in the town (not those still on their way to it), and
    /// those of them with no place of their own to work at: the free hands,
    /// a hauler's temporary ones among them.
    pub adults: usize,
    pub free: usize,
    pub building: usize,
    pub carrying: usize,
    pub children: usize,
}

impl Default for Census {
    fn default() -> Census {
        Census { by_job: [0; KINDS], places: [0; KINDS], adults: 0, free: 0, building: 0, carrying: 0, children: 0 }
    }
}

/// A horse on its way from one building to another - to a mine short of its
/// pair, a logistics center with a horse cart, a horse farm - walking, and
/// kept there once it arrives.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LedHorse {
    pub x: f32,
    pub y: f32,
    pub to: u16,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
}

/// How the town fared yesterday, for the top bar: the change in people, and
/// in grown-ups, from midnight to midnight.
#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Daily {
    pub people_change: i32,
    people_at: u32,
    #[serde(default)]
    pub adults_change: i32,
    #[serde(default)]
    adults_at: u32,
}

/// A camp on the road: where a group stopped for the night.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Camp {
    pub x: f32,
    pub y: f32,
    pub party: u32,
    pub people: u8,
    /// Crown pixels still on its ground (counted every other pixel), and the
    /// wood felled there.
    pub trees: u32,
    pub logs: u8,
    /// Other groups camped here with it (0: none), `CAMP_JOIN`.
    pub guests: [u32; 3],
}

/// What a carpenter's makes, in the order its card lists them.
pub const CARPENTRY: [Cargo; 3] = [Cargo::Barrels, Cargo::Carts, Cargo::HorseCarts];
/// What a weaponsmith's, a fletcher's (`Kind::Arrowsmith`) and a
/// woodwright's make, in that order (four at most, `Building::orders`).
/// The weaponsmith the iron arms (an iron-rimmed shield too) since
/// 2026-11-26 (the owner): the militia's wooden spears and shields are the
/// woodwright's.
pub const WEAPONRY: [Cargo; 4] = [Cargo::Shields, Cargo::Swords, Cargo::Mail, Cargo::HorseArmour];
pub const WOODWORK: [Cargo; 2] = [Cargo::WoodSpears, Cargo::WoodShields];
pub const FLETCHING: [Cargo; 4] = [Cargo::Bows, Cargo::Arrows, Cargo::WoodArrows, Cargo::Bolts];
/// A bomb forge's shells: thunder shells too with magic (`config::MAGIC`).
pub const SHELLS: &[Cargo] = if MAGIC { &[Cargo::FireShells, Cargo::ThunderShells] } else { &[Cargo::FireShells] };

/// What can be ordered at a building, in the order its card lists them
/// (`Building::orders` by the same places): a carpenter's, a weaponsmith's
/// and an arrowsmith's goods (owner, 2026-11-21); a black powder maker's, a
/// cannon maker's and a bomb forge's (the owner, 2026-12-01); a
/// leatherworker's armour (the owner, 2026-12-16).
pub fn order_goods(kind: Kind) -> &'static [Cargo] {
    match kind {
        Kind::Carpenter => &CARPENTRY,
        Kind::Weaponsmith => &WEAPONRY,
        Kind::Arrowsmith => &FLETCHING,
        Kind::Woodwright => &WOODWORK,
        Kind::Leatherworker => &[Cargo::LeatherArmour],
        Kind::PowderMaker => &[Cargo::Powder],
        Kind::CannonMaker => &[Cargo::Cannons],
        Kind::BombForge => SHELLS,
        _ => &[],
    }
}

pub enum Command {
    Place(Pose),
    Bulldoze(f32, f32),
    /// Moves a trade one place up the work order.
    Promote(Kind),
    /// Moves a trade one place down the work order.
    Demote(Kind),
    /// Raises a new company of so many in a garrison (`war::Company`), of
    /// swordsmen or of bowmen (a tower's or a ballista's crew bowmen,
    /// whatever is given).
    Hire(u16, u8, war::Arm),
    /// A company's order (by its id); one at home is called out to its
    /// garrison's rally point first.
    Order(u32, war::Order),
    /// A company to a point on the map, to stand there under its order.
    Move(u32, (f32, f32)),
    /// A company falls back to a point (Alt with the right click): breaks
    /// off, runs, and stands there facing the way it came (`Game::fall_back`).
    FallBack(u32, (f32, f32)),
    /// A company to a point, drawn out in a line: so many across, facing
    /// the way given once there.
    Form(u32, (f32, f32), (f32, f32), u8),
    /// A company against the enemy army a dead one stands in (by its id):
    /// a right click on it (`Game::target_company`).
    Target(u32, u32),
    /// On from where a company is being sent, to this point too (the owner,
    /// 2026-12-04: "multiple check points"); one not on its way, there.
    Then(u32, (f32, f32)),
    /// A company on its way goes round it again and again (`Game::patrol_company`).
    Patrol(u32),
    /// A company just sent somewhere (`Move`, `Form`) fights what of the
    /// dead it meets on the way.
    Sweep(u32),
    /// A company kept in one of the player's groups (1 to 5), or none (0).
    Group(u32, u8),
    /// A company back into its garrisons.
    Home(u32),
    /// The second company's soldiers join the first.
    Join(u32, u32),
    /// A company takes recruits again, up to the size it was raised to.
    Rehire(u32),
    /// A company is disbanded: its soldiers go home and are villagers again.
    Disband(u32),
    /// A tower's own crew set to so many bowmen, 0 to TOWER_ARCHERS: raised,
    /// grown, cut (the last to join let go) or let go (the owner, 2026-11-26).
    Crew(u16, u8),
    /// Where a garrison's new companies meet (None: the spawn point).
    Rally(u16, Option<(f32, f32)>),
    /// Where new garrisons' companies meet, by default.
    SpawnPoint(Option<(f32, f32)>),
    /// Sets what a store does with a good.
    Flow(u16, Cargo, Flow),
    /// Bars a yard or barn from taking a good in, or lets it again (true:
    /// barred); None, every good it keeps at once (`Game::bar_good`).
    Bar(u16, Option<Cargo>, bool),
    /// Sets how much of a good a yard or barn is to hold
    /// (`Building::targets`); 0 takes the target off.
    StoreTarget(u16, Cargo, u32),
    /// A wall or a moat from one point to another, bent through a third
    /// (else straight), its outside flipped to face the middle of the
    /// village if asked (`wall.rs`).
    PlaceLine(Kind, (f32, f32), Option<(f32, f32)>, (f32, f32), bool),
    /// A wall, a moat or stakes drawn through several points, as one line
    /// (`wall::path`), the side given facing the dead (+1: the left of the
    /// way it was drawn).
    PlaceWall(Kind, Vec<(f32, f32)>, f32),
    /// A moat or stakes along the whole of a wall (a line's index), outside it.
    Along(Kind, u16),
    /// A gatehouse cut into a wall where the point is on it.
    CutGate(f32, f32),
    /// Wall stairs set onto the wall at a point, rising along it toward its
    /// end or (true) its start (`Game::add_rampart`).
    Rampart(f32, f32, bool),
    /// Switches a good a workshop makes off, or on again (`Building::off`).
    Product(u16, Cargo, bool),
    /// Sets how many of a good a carpenter's is to make on order (`Building::orders`).
    MakeOrder(u16, Cargo, u16),
    /// The most that may work at a workplace, or None: as the town plan
    /// wants (`Building::staff`).
    Staff(u16, Option<u8>),
    /// The town plan's shares, one per group, adding up to 100.
    Plan([u8; plan::GROUPS]),
    /// A paving yard's stone a day for stone roads (`Building::road_stone`).
    Roads(u16, u8),
    /// A planner's slider set (the town hall's or a town planner's): the
    /// building, which slider (0 the size of its build area, then its
    /// zones, `building::Zone`), and the percent.
    Zone(u16, u8, u8),
    /// A planner's "auto build" box ticked (true) or not.
    AutoBuild(u16, bool),
    /// Stars a building site - free hands build it, and bring it what it
    /// lacks, before anything else - or takes its star away.
    Star(u16),
    /// Stars every site of this site's kind still going up - or, all of
    /// them starred already, takes their stars away (ctrl+click on the
    /// star; the owner, 2026-11-30).
    StarKind(u16),
    /// Upgrades a mine for MINE_UPGRADE: twice the miners, and two
    /// more sheds where there is room (`Game::upgrade`).
    Upgrade(u16),
    /// Puts a workplace first, or back in the work order: its places are
    /// filled before every trade's, all of them, whatever the town plan
    /// wants (`Building::first`).
    Prioritise(u16, bool),
    /// Switches a workplace off, or on again (`Building::disabled`): off, its
    /// people go to other work and nothing is made or brought there.
    Disable(u16, bool),
    /// Sets a forester's hut to CLEAR CUT (true: fells, never plants) or
    /// back to CUT & PLANT (`Building::clear_cut`).
    ClearCut(u16, bool),
    /// Sets the second building as the player has set the first, of its
    /// kind (`Building::set_as`).
    CopySettings(u16, u16),
    /// Locks the population (newcomers grown only, into free beds, under
    /// the cap) or unlocks it; locked the first time, the cap is the
    /// villagers rounded up to the next POP_CAP_STEP.
    LockPopulation(bool),
    /// Sets the population lock's cap.
    PopulationCap(u32),
    /// Sets the player's minimum target of a good (`Game::min_target`); 0
    /// takes it off.
    MinTarget(Cargo, u32),
}

/// The trades the player can rank, in the order villagers fill them to begin
/// with: what keeps people alive first - food, then warmth - and the rest after.
pub const TRADES: [Kind; 38] = [
    // The haulers first (owner, 2026-11-20): every other trade waits on what
    // they carry.
    Kind::Logistics,
    Kind::Farm,
    Kind::Forager,
    Kind::Hunter,
    Kind::HayCutter,
    Kind::SheepFarm,
    Kind::PigFarm,
    Kind::MushroomFarm,
    Kind::Dock,
    // The mines before the foresters (owner, 2026-11-21).
    Kind::CoalMine,
    Kind::IronMine,
    Kind::SulphurMine,
    Kind::CrystalMine,
    Kind::Woodcutter,
    Kind::Mill,
    Kind::Bakery,
    Kind::Smelter,
    Kind::CharcoalBurner,
    // The garrisons' smiths and the horse farm: they want hands only while
    // there are soldiers to arm or horses to raise, and then come first.
    Kind::Woodwright,
    Kind::Weaponsmith,
    Kind::Arrowsmith,
    // (And the black powder workshops, as the smiths.)
    Kind::PowderMaker,
    Kind::BombForge,
    Kind::CannonMaker,
    // (And the stone circle, magic's.)
    Kind::StoneCircle,
    Kind::Stable,
    Kind::Smithy,
    Kind::Carpenter,
    Kind::Mason,
    Kind::Mine,
    Kind::Brewery,
    Kind::Tannery,
    Kind::Leatherworker,
    Kind::Spinner,
    Kind::Weaver,
    Kind::ClayPit,
    Kind::TileKiln,
    // The planner's clerk last: nothing waits on it.
    Kind::TownPlanner,
];


/// Marks the town hall's map-wide field among the results of a refresh.
const FAR: usize = usize::MAX;
/// And the dead's way to it.
const DEAD_FAR: usize = usize::MAX - 1;
/// And the way to it of those who wade a stream.
const WADE_FAR: usize = usize::MAX - 2;

/// A round of flow fields being rebuilt on other threads.
struct Refresh {
    install_at: u64,
    rx: Receiver<(usize, u32, Field)>,
    jobs: usize,
    /// How many have been installed so far (`Game::never_wait`).
    got: usize,
}

/// The whole game, as a save keeps it (`save.rs`): the navigation grid and
/// the flow fields being worked out are made again on loading.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub world: World,
    pub clock: Clock,
    pub rng: Rng,
    #[serde(skip)]
    pub nav: Nav,
    /// Slots are reused after a building is removed; villagers refer to them by index.
    pub buildings: Vec<Option<Building>>,
    /// Flow field toward each hub, by building index.
    pub fields: Vec<Option<Field>>,
    /// The town hall's second field, covering the whole map: for newcomers
    /// walking in and for anyone beyond the reach of its everyday one.
    pub far: Option<Field>,
    /// The way the dead go to the hall: over walls and through moats, slowly (`Nav::dead_costs`).
    pub dead_far: Option<Field>,
    /// The hall's map-wide field to those who wade a stream (`Nav::wade`):
    /// where it does not reach, a wall shuts the way in - not a stream the
    /// living do not wade (`Game::step_skeleton`, shut out).
    #[serde(default)]
    pub wade_far: Option<Field>,
    /// For each kind of building: the tick of the villagers' last search for
    /// somewhere to found one, and how many in a row have found nowhere
    /// (`Game::seek`: such a kind is left alone a while).
    pub sought: Vec<(u64, u8)>,
    pub npcs: Vec<Npc>,
    /// Soldiers: villagers no longer, kept by their garrisons.
    pub soldiers: Vec<war::Soldier>,
    /// How many have enlisted since the start.
    pub enlisted: u32,
    /// The companies, in the order they were raised; the last id given,
    /// and how many of each arm there have been (for their names). And the
    /// arrows in the air.
    pub companies: Vec<war::Company>,
    pub next_company: u32,
    pub numbers: [u16; 6],
    pub arrows_flying: Vec<war::Arrow>,
    /// Half sheaves of arrows left at a store when a villager took ten of
    /// a sheaf (`archers.rs`): the store, and whether they are iron-headed.
    #[serde(default)]
    pub half_sheaves: Vec<(u16, bool)>,
    /// The grown villagers who take up a bow: those without one yet, and
    /// those with one (`Game::count_bowmen`, every 60 ticks: the smiths ask
    /// while the villagers are out of `npcs`, stepping).
    #[serde(skip)]
    pub bowmen: (u32, u32),
    /// The villagers hiding in a tower who are up on it, at the places its
    /// crew leaves open (`man_towers`, every tick).
    #[serde(skip)]
    pub tower_up: Vec<u32>,
    /// The dead put down.
    pub slain: u32,
    /// The tick of the last blow between the dead and the town - one of
    /// them striking, or struck (`Game::battle`, the music's). Not saved.
    #[serde(skip)]
    pub last_blow: u64,
    /// The dead walking, where they come from, how many groups have set out,
    /// and the next one's number.
    pub skeletons: Vec<dead::Skeleton>,
    /// The dead asleep on the map (`lair`); those awake are in `skeletons`.
    #[serde(default)]
    pub lairs: Vec<lair::Lair>,
    /// What the player sees.
    #[serde(skip)]
    pub sight: sight::Sight,
    /// The land explored, by the same squares, 0 to 255 (`Game::known`);
    /// empty: all of it.
    #[serde(default)]
    pub explored: Vec<u8>,
    pub raid_from: Option<(f32, f32)>,
    /// How many of the dead are on each building, tearing at it or turned
    /// to it (`dead::Skeleton::lured`): counted as each tick begins.
    #[serde(skip)]
    pub(super) swarm: Vec<u8>,
    /// The blows on the town hall: when the last fell, and how much of it
    /// they may still take by now (`Game::batter`: no faster than
    /// HALL_FALL_TICKS from the first). Not saved: it begins anew.
    #[serde(skip)]
    pub(super) hall_siege: Option<(u64, f32)>,
    /// The town fell with its hall (`Game::over`): torn down by the dead.
    #[serde(default)]
    pub hall_fell: bool,
    /// Every spot the raid about now rose at - one for each way it came by
    /// (`dead::Body`), `raid_from` the largest body's.
    #[serde(default)]
    pub raid_spots: Vec<(f32, f32)>,
    /// How many of `skeletons` are the lairs' awake, wanderers and all
    /// (`keep_lairs`): no war (`Game::raiders`).
    #[serde(skip)]
    pub lairs_out: usize,
    /// Where shots were heard since the lairs last listened (`noise`,
    /// `Game::keep_lairs`): noise that riles them.
    #[serde(skip)]
    pub shots: Vec<(f32, f32)>,
    /// How many waves have risen, the raids' and those spawned by hand: a
    /// wave's bodies carry its number (`dead::Muster::wave`).
    #[serde(default)]
    pub waves_risen: u32,
    /// The small ways resting (`Game::wave_bodies`): where each rises on
    /// the map's edge, and the first raid that may come by it again.
    #[serde(default)]
    pub path_rests: Vec<(f32, f32, u32)>,
    pub raids_sent: u32,
    /// How many the last raid brought, all kinds: the next brings no fewer
    /// (the owner, 2026-11-26).
    #[serde(default)]
    pub last_wave: u32,
    /// The raiding parties risen: each its skeletons' ids, first to last
    /// (`dead::raise_party`) - those with none left dropped when the next
    /// rises; and the day the last rose, one more (0: none yet).
    #[serde(default)]
    pub parties: Vec<(u32, u32)>,
    #[serde(default)]
    pub party_day: u32,
    /// The raids on the map that came arrayed (`dead::Muster`): gathering
    /// before the town, or storming it.
    pub musters: Vec<dead::Muster>,
    /// The day the town fell - no one left alive in it (`score.rs`) - if it
    /// has; and the most who have lived in it at once.
    #[serde(default)]
    pub over: Option<u32>,
    #[serde(default)]
    pub peak: u32,
    /// Walls and moats as lines (`wall.rs`): each its sections and gatehouses.
    pub lines: Vec<Option<wall::Line>>,
    /// The companies' camps, and those left behind still standing.
    pub war_camps: Vec<camp::Camp>,
    /// The homeless's tent cities (`tents.rs`), and the night no ground was
    /// found for a new one (none is sought again that night).
    pub tent_cities: Vec<tents::TentCity>,
    /// Yesterday's changes, for the top bar.
    #[serde(default)]
    pub daily: Daily,
    pub no_tent_ground: u32,
    pub next_skeleton: u32,
    /// Whether the dead come at all (not in tests that do not want them).
    pub raids: bool,
    /// The days the dead come later than in a default game: the new game
    /// page's FIRST WAVE (`config::WAVE_LATER`, `Game::first_raid`,
    /// `Game::years_in`).
    #[serde(default)]
    pub wave_later: u32,
    /// Villagers and soldiers the dead have killed, buildings burnt down,
    /// and buildings and wall sections giants have smashed.
    pub killed: u32,
    pub fallen: u32,
    pub burnt: u32,
    pub smashed: u32,
    pub hall: Option<u16>,
    /// Buildings still under construction.
    pub sites: Vec<u16>,
    /// Sites the player starred, in the order starred: built before any
    /// other, the first of them first (`Command::Star`).
    pub starred: Vec<u16>,
    /// Houses earning their next roof (`Building::roofing`), for the roofers.
    pub roofs: Vec<u16>,
    /// Buildings whose upgrade is ordered and not done (`Game::upgrade`).
    #[serde(default)]
    pub upgrades: Vec<u16>,
    /// Whether villagers found buildings on their own when they lack something.
    pub autonomy: bool,
    /// No kind is locked (`Game::locked`): for tests of other things.
    #[serde(skip)]
    pub locks_off: bool,
    /// Whether companies out make camp at night (`sim::camp`; off in tests of
    /// other things).
    pub camping: bool,
    /// The hall has just been marked out and the first settlers have yet to
    /// mark out a start of their own beside it (`Game::found_start`).
    pub start: bool,
    /// Villagers without a woodcutter's job out felling trees, recounted
    /// every 20 ticks: at most a quarter of the village fells at once.
    pub fellers: usize,
    /// Villagers who will have nothing warm to wear by spring, recounted
    /// every 20 ticks (`Npc::worn_out`).
    #[serde(skip)]
    pub undressed: usize,
    /// Those with no warm coat by then, the plain coats' wearers among them.
    #[serde(skip)]
    pub uncoated: usize,
    /// Bricks the houses earning tiled roofs and the sites built of bricks
    /// still want, recounted every 20 ticks: the brick kiln fires while the
    /// stores hold fewer.
    #[serde(skip)]
    pub tiles_wanted: u32,
    /// A site with what it is built of there and nobody building it,
    /// recounted every 20 ticks: those felling for the stores (not a
    /// forester's, burner's or farmer's own work) leave off for it - builders
    /// first (the owner, 2026-11-26: on the steppe the trees are far, and
    /// such sites waited days while every free hand was off felling).
    #[serde(skip)]
    pub builders_wanted: bool,
    /// Logistics haulers waiting for a load, recounted every 20 ticks: while
    /// any wait, the jobless leave the loads to them (`claim_errand`).
    #[serde(skip)]
    pub haulers_free: usize,
    /// Errands taken on since the last load by the stores' targets and ticks
    /// (`Haul::asked`, TARGET_TRIPS).
    #[serde(default)]
    pub since_asked: u32,
    /// The villager sent to mine loose stone while the stores hold under
    /// STONE_KEEP and nobody else is at it (`cut_stone`).
    #[serde(skip)]
    pub stone_cutter: Option<u32>,
    /// Cottages whose joining was finished in this tick's pass over the
    /// villagers (`homes::finish_joins`).
    #[serde(skip)]
    pub(crate) joins_done: Vec<u16>,
    /// The way planned for one of the dead to the building it aims at
    /// (`dead::by_a_way_round`): its aim, and the way's points last first.
    #[serde(skip)]
    pub(crate) dead_ways: std::collections::HashMap<u32, (u16, Vec<(f32, f32)>)>,
    /// Villagers paving or on their way for road stone (`roads.rs`).
    #[serde(skip)]
    pub(crate) pavers: usize,
    /// More sites want hands than there are free hands: workmates beyond
    /// the first of each workplace (not food, not haulers) help build.
    #[serde(skip)]
    pub builders_short: bool,
    /// What the village has in store. The town hall and the warehouses set how
    /// much of each can be kept (`capacity`).
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub coal: u32,
    pub iron: u32,
    pub hemp: u32,
    pub honey: u32,
    pub meat: u32,
    pub hides: u32,
    pub grain: u32,
    pub flour: u32,
    pub bread: u32,
    pub tools: u32,
    pub yarn: u32,
    pub fish: u32,
    pub potatoes: u32,
    pub ale: u32,
    pub hay: u32,
    pub barrels: u32,
    pub carts: u32,
    pub horse_carts: u32,
    pub bows: u32,
    /// In sheaves of ARROW_SHEAF.
    pub arrows: u32,
    pub shields: u32,
    pub leather_armour: u32,
    pub mail: u32,
    pub swords: u32,
    pub wood_arrows: u32,
    pub bolts: u32,
    pub iron_ore: u32,
    pub leather: u32,
    pub wool: u32,
    pub clothes: u32,
    pub coats: u32,
    pub clay: u32,
    pub roof_tiles: u32,
    #[serde(default)]
    pub wood_spears: u32,
    #[serde(default)]
    pub wood_shields: u32,
    #[serde(default)]
    pub sulphur: u32,
    #[serde(default)]
    pub powder: u32,
    #[serde(default)]
    pub cannons: u32,
    #[serde(default)]
    pub fire_shells: u32,
    #[serde(default)]
    pub crystals: u32,
    #[serde(default)]
    pub rune_stones: u32,
    #[serde(default)]
    pub thunder_shells: u32,
    #[serde(default)]
    pub horse_armour: u32,
    /// Carts and horse carts out with haulers, and the spare horses fed
    /// today (those not at a mine's gin).
    pub carts_out: [u32; 2],
    /// The supply carts standing by their companies this tick (company,
    /// hauler's id, where): `Game::parked_carts`, made before the soldiers' turn.
    #[serde(skip)]
    pub carts_parked: Vec<(u32, u32, (f32, f32))>,
    /// By building index, the training ground a garrison's soldiers drill
    /// at - the nearest within TRAIN_WALK_SECS' walk of its door - or NONE
    /// (`Game::find_grounds`, every TRAIN_LOOK_TICKS).
    #[serde(skip)]
    pub(crate) ground_of: Vec<u16>,
    /// Those out for loose stones as an odd job (`State::ToStones` or
    /// `Stones`, at no site), counted the same way: no more than STONE_HANDS
    /// go at once.
    #[serde(skip)]
    pub(crate) stone_hands: u32,
    pub spare_horses: u32,
    /// Horses raised: each one powers a mine.
    pub horses: u32,
    /// The hay all the horses eat a day when none grazes, as of this
    /// morning's feeding (`feed_horses`): a mine's eat MINE_HAY_PER_HORSE.
    #[serde(skip)]
    pub hay_daily: u32,
    /// The work order: trades from the one filled first to the one filled
    /// last. People move to a trade higher up when it has room.
    pub order: Vec<Kind>,
    /// The town plan: each group of goods' share, in percent, adding up to
    /// 100 (`plan::Group`); its focus (`Game::focus`) follows from it.
    pub plan: [u8; plan::GROUPS],
    /// How much of the day's road stone (`Game::road_budget`) was taken
    /// today, and the tick a look for a path to pave last found none
    /// (`roads.rs`).
    pub paved_today: u32,
    pub pave_miss: u64,
    /// More to aim for of each planned good (`plan::AIMS`): what the arms
    /// the garrisons still want would take. Worked out by `plan_places`.
    pub(crate) plan_extra: [u32; plan::AIMS.len()],
    /// How many tools the farms, foresters and mines are short of what they
    /// keep (TOOLS_PER_JOB a place): what the smithies make for.
    pub(crate) tool_demand: u32,
    /// Animals, and things to gather, in each GAME_REGION square of the map.
    pub game: Vec<f32>,
    pub forage: Vec<f32>,
    /// Fish in the water of each GAME_REGION square.
    pub shoals: Vec<f32>,
    /// What came into the stores and what was used, per kind of goods: so far
    /// today, and over the whole of yesterday. Each is [in, out].
    #[serde(with = "crate::save::by_good")]
    pub flow: [[u32; 2]; GOODS],
    #[serde(with = "crate::save::by_good")]
    pub flow_yesterday: [[u32; 2]; GOODS],
    /// What of each good waits where it was made, and what is in
    /// someone's hands or cart: with the stores' stock, the town's count
    /// of it (`Game::count`). Counted once a tick (`take_stock`), not saved.
    #[serde(skip)]
    pub waiting: Vec<u32>,
    #[serde(skip)]
    pub carried: Vec<u32>,
    /// Meat and fish spoiled for want of barrels: today so far, and all of
    /// yesterday (`npc::unload`). Counted as used, and shown.
    #[serde(default)]
    pub spoiled: [u32; 2],
    /// The count of each good at the last midnight, and how it had
    /// changed over the day before: what the player sees of a good and
    /// how it moved are one figure's (`changed_yesterday`).
    #[serde(default)]
    pub count_at_dawn: Vec<u32>,
    #[serde(default)]
    pub count_change: Vec<i32>,
    /// The last FLOW_DAYS whole days' flow, the latest first (each a
    /// [in, out] per good): for the goods table's production and
    /// consumption a day (`flow_per_day`).
    #[serde(with = "crate::save::days_by_good")]
    pub flow_days: Vec<Vec<[u32; 2]>>,
    /// Young trees on their way up: position and the day they were planted.
    pub saplings: Vec<(u16, u16, i32)>,
    /// Totals since the start.
    pub arrived: u32,
    pub born: u32,
    pub starved: u32,
    /// Of those starved, the soldiers.
    #[serde(default)]
    pub soldiers_starved: u32,
    pub frozen: u32,
    pub died_old: u32,
    /// The day the town hall was marked.
    pub founded: u32,
    /// Villagers who left with their unhappy households.
    pub moved_away: u32,
    /// The same totals as they stood when this year began: [came, died].
    pub year_start: [u32; 2],
    /// Refreshed each tick for the villagers: head count, houses plus fire
    /// pits, the stores, and the buildings with a load waiting to be fetched.
    pub(crate) pop: usize,
    pub(crate) hearths: usize,
    pub(crate) stores: Vec<u16>,
    /// People who have made up their minds to come, the size of the next
    /// group of them, how many groups have set out today, the number the
    /// next group goes by, and the camps on the roads tonight.
    pub settlers_due: f32,
    /// The player's population lock (the owner, 2026-11-24): while on,
    /// newcomers - groups, a caravan's settlers, travellers who stay - come
    /// grown only, and only into free beds while the villagers are under
    /// `pop_cap` (`Game::room_to_come`). Births go on.
    #[serde(default)]
    pub pop_locked: bool,
    #[serde(default)]
    pub pop_cap: u32,
    /// The player's minimum target of each good, set on the statistics
    /// (the owner, 2026-12-01): while the town holds less, its makers work
    /// as if the town were short of it (`Game::kept`). 0: none.
    #[serde(default = "no_targets", with = "crate::save::by_good")]
    pub min_target: [u32; GOODS],
    /// `room_to_come` as it stood at the start of this tick, less those
    /// who have stayed since: for the villagers' step, when they are out
    /// of `npcs` and cannot be counted.
    #[serde(skip)]
    pub(super) come_room: Option<u32>,
    groups_today: u8,
    /// The stores hold food enough to fill the pantries (set each tick,
    /// before the villagers are stepped).
    pantry_spare: bool,
    next_party: u32,
    pub camps: Vec<Camp>,
    /// Where new garrisons' companies meet, by default.
    pub spawn_point: Option<(f32, f32)>,
    /// The points walls and moats were laid from and to, as clicked: the
    /// wall tool snaps to them (`Game::wall_node_near`).
    pub wall_nodes: Vec<(f32, f32)>,
    /// For tests and headless scenarios with nobody playing: a stand-in for
    /// the player raises garrisons and hires companies (`stand_in_defence`).
    pub stand_in: bool,
    /// What the debug tools have switched on in this game, and whether any
    /// of them has been used in it (`debug.rs`; the F8 window).
    #[serde(default)]
    pub debug: debug::Debug,
    /// Horses walking to where they are to be kept.
    pub led: Vec<LedHorse>,
    /// Snowmen the children have built, standing till the thaw.
    pub snowmen: Vec<(f32, f32)>,
    /// Forest fires, burning or burned out (`fire.rs`), and where and when
    /// lightning last struck.
    pub wildfires: Vec<fire::Wildfire>,
    pub strikes: Vec<(f32, f32, u64)>,
    /// Where fire shells came down, their waves of fire still growing or
    /// their smoke still rising (`war::Blast`).
    #[serde(default)]
    pub blasts: Vec<war::Blast>,
    /// The mage towers' bolts of lightning of the last ZAP_TICKS, for the
    /// picture (`Game::cast`): seen only, not saved.
    #[serde(skip)]
    pub zaps: Vec<war::Zap>,
    /// What the village remembers (`remember.rs`): the town's dead lying a
    /// day where they died (`remember::fade_bones`) - or till a necromancer
    /// raises them; remains where someone fell; buildings burned down, and
    /// when.
    pub bodies: Vec<remember::Body>,
    /// The last LOSSES_KEPT lost to the town, why, when and where (`lose`).
    pub losses: Vec<remember::Lost>,
    /// The fallen dead (the enemy) lying where they were cut down, a day
    /// (`remember::fade_bones`) - or till a necromancer raises them.
    #[serde(default)]
    pub foes: Vec<remember::Fallen>,
    /// The ground stained dark where they fell: the square (of
    /// STAIN_SQUARE px) and the day of the last to fall there.
    #[serde(default)]
    pub stains: Vec<(i16, i16, u32)>,
    pub remains: Vec<remember::Remains>,
    /// Logs left lying where a group felled the trees to camp.
    pub logs_lying: Vec<remember::Logs>,
    pub ruins: Vec<(Pose, u32)>,
    /// Buildings burnt down, to be marked out again as they stood - first of
    /// all, once the dead have gone from the town (`settle`; the owner,
    /// 2026-11-26).
    #[serde(default)]
    pub rebuilds: Vec<Pose>,
    /// Buildings finished this tick, for the cheer.
    pub(crate) cheers: Vec<u16>,
    /// Loads for the haulers to move (`Game::plan_hauls`).
    pub hauls: Vec<haul::Haul>,
    /// How many buildings and sites there were when the stores last worked
    /// out what to pull and what to empty; `usize::MAX` to do it again.
    layout: (usize, usize),
    pub(crate) pickups: Vec<u16>,
    /// The stacks on the ground with anything in them (`Kind::Stack`), made
    /// anew each tick by `take_stock`.
    #[serde(skip)]
    pub(crate) stacks: Vec<u16>,
    /// The stacks left on the ground till the player has cleared the dead
    /// from round them and their way (`stack_safe`), and the stacks as they
    /// were when last looked at: looked at again every STACK_LOOK ticks, and
    /// at once when one is new.
    #[serde(skip)]
    pub(crate) stacks_unsafe: Vec<u16>,
    #[serde(skip)]
    stacks_looked: Vec<u16>,
    /// The damaged buildings (`Building::hurt`), as of the last stocktake.
    #[serde(skip)]
    pub(crate) hurt: Vec<u16>,
    /// The stores' room for each good, as worked out by `take_stock` this
    /// tick: `capacity` adds up every building, too slow for the hot paths.
    #[serde(with = "crate::save::by_good")]
    rooms: [u32; GOODS],
    /// The food the markets hold, counted once a tick.
    #[serde(skip)]
    market_food: u32,
    /// The land's height to the dead (`tide`), while they are about; the
    /// next being made; and the tick before which no other is begun.
    #[serde(skip)]
    pub tide: Option<tide::Tide>,
    /// Where the soldiers stand, for the dead's pull toward them.
    #[serde(skip)]
    pub might: Option<tide::Might>,
    /// The buildings by square, for the dead (`dead::Built`).
    #[serde(skip)]
    built: dead::Built,
    /// The dead by square, as the tick began (`dead::DeadBy`).
    #[serde(skip)]
    dead_by: Option<dead::DeadBy>,
    #[serde(skip)]
    tide_job: Option<tide::TideJob>,
    #[serde(skip)]
    tide_next: u64,
    /// The buildings' mark the town's reach (`muster_reach`, `town_near`)
    /// was last worked out for (`Game::keep_town_reach`).
    #[serde(skip)]
    pub(crate) town_reach: Option<u64>,
    /// The same squares within RAID_MUSTER of a building: where a raid
    /// gathers no nearer (`Game::mustered`), worked out with `town_reach`.
    #[serde(skip)]
    pub(crate) muster_reach: Vec<bool>,
    /// And those within RAID_DISTANCE of a building: where the dead no
    /// longer hurry, out of sight (`dead::far_off`).
    #[serde(skip)]
    pub(crate) town_near: Vec<bool>,
    /// The town under attack: one of the dead within ALARM_REACH of a
    /// building or a soldier (`war`'s battle), looked at every 50 ticks.
    /// Every guard mans the towers while it is.
    #[serde(skip)]
    pub alarm: bool,
    /// In the game: never let a tick wait for the background fields - install
    /// them as they finish. Off in tests and headless runs, which wait, so
    /// they come out the same every time.
    #[serde(skip)]
    pub never_wait: bool,
    /// The built buildings of each kind (by `Kind`), listed once a tick
    /// (`take_stock`) and added to as one is finished: what asks after every
    /// garrison or brewery reads its list, not every building (`built_of`).
    /// Not yet listed after loading, till the first tick.
    #[serde(skip)]
    kinds: Vec<Vec<u16>>,
    /// The built stores, listed as `kinds` is: what the stores have room
    /// for is added up over these (`capacity`).
    #[serde(skip)]
    roomy: Vec<u16>,
    /// The marks of the walker being moved (`walk`): kept between walkers.
    #[serde(skip)]
    marks: Vec<crate::world::Mark>,
    /// How many marks the walkers moved ahead left last tick (`walk_ahead`).
    #[serde(skip)]
    walkers: usize,
    #[serde(skip)]
    kinds_ready: bool,
    /// The speed tests' switches (`PLAIN_*`): each set bit works something
    /// out the plain way it was before it was made faster, so a test can run
    /// the same town both ways - the same game, and the faster way faster.
    #[serde(skip)]
    pub plain: u32,
    /// In the window: the part of the map on screen, and whether villagers
    /// out of it are stepped less often (`npc::lod_of`). Off in tests.
    #[serde(skip)]
    pub view: Option<View>,
    #[serde(skip)]
    pub lod: bool,
    /// The markets, listed once a tick.
    #[serde(skip)]
    pub(crate) markets: Vec<u16>,
    /// Each children's gang's meeting point for its spell (`pick_play_spot`).
    #[serde(skip)]
    pub(crate) gang_spots: std::collections::HashMap<(u32, u64), (f32, f32)>,
    pub(crate) taverns: Vec<u16>,
    /// Where people gather and the night watch passes: fires, alehouses,
    /// markets, bakeries, stores.
    pub(crate) haunts: Vec<u16>,
    /// The towers, which the guards on duty man.
    pub towers: Vec<u16>,
    /// What there was to hear since the window last listened (`noise`).
    #[serde(skip)]
    pub sounds: Vec<noise::Heard>,
    pub(crate) night_beat: Vec<u16>,
    /// A market with someone minding a stall.
    pub(crate) market: Option<u16>,
    next_id: u32,
    next_serial: u32,
    #[serde(skip)]
    refresh: Option<Refresh>,
    #[serde(skip)]
    far_refresh: Option<Refresh>,
    nav_dirty: bool,
    next_refresh: u64,
    next_far: u64,
    round_robin: usize,
    hub_dirty: Vec<bool>,
}

/// What a new game is made as: the new game page's choices, and the map's seed.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub layout: Layout,
    pub size: usize,
    pub seed: u64,
    /// The days the first wave comes late (`config::WAVE_LATER`).
    pub wave_later: u32,
}

impl Setup {
    /// Open land and easy raids: the game as it was before there was a choice.
    pub fn plain(size: usize, seed: u64) -> Setup {
        Setup { layout: Layout::Open, size, seed, wave_later: 0 }
    }
}

/// No minimum targets: a save from before them (`Game::min_target`).
fn no_targets() -> [u32; GOODS] {
    [0; GOODS]
}

/// The heat a lived-in house of `tier` burns on `day` in `season`:
/// HEAT_BY_SEASON, HOUSE_HEAT_PERCENT of it and ROOF_FUEL of that, the parts
/// of a log made up over the days (under thatch in autumn 1, 1, 1, 2; in
/// winter 2, 3).
fn house_heat(season: usize, day: u32, tier: u8) -> u32 {
    let per = HEAT_BY_SEASON[season] * HOUSE_HEAT_PERCENT * ROOF_FUEL[tier.clamp(1, 3) as usize - 1];
    per * (day + 1) / 10_000 - per * day / 10_000
}

impl Game {
    /// A game on open land (the map as it was before there was a choice).
    pub fn new(size: usize, seed: u64) -> Game {
        Game::start(&Setup::plain(size, seed))
    }

    pub fn start(setup: &Setup) -> Game {
        let seed = setup.seed;
        let mut game = Game::with_world(World::generate_laid(setup.size, seed, MapKind::of(seed), setup.layout), seed);
        // (After `find_nodes`, which loading a save does again: `save::decode`.)
        game.world.made = game.world.chunk_hashes();
        game.raids = true;
        game.wave_later = setup.wave_later;
        game.place_lairs();
        game
    }

    pub fn with_world(world: World, seed: u64) -> Game {
        let mut world = world;
        crate::world::progress(0.95, "FINDING THE ORE");
        world.find_nodes();
        crate::world::progress(0.96, "MAPPING THE WAYS");
        let nav = Nav::new(&world);
        let mut game = Game {
            world,
            clock: Clock::new(),
            rng: Rng::new(seed),
            nav,
            buildings: Vec::new(),
            fields: Vec::new(),
            sought: vec![(0, 0); building::KINDS],
            far: None,
            dead_far: None,
            wade_far: None,
            npcs: Vec::new(),
            soldiers: Vec::new(),
            enlisted: 0,
            companies: Vec::new(),
            next_company: 0,
            numbers: [0; 6],
            arrows_flying: Vec::new(),
            half_sheaves: Vec::new(),
            bowmen: (0, 0),
            tower_up: Vec::new(),
            slain: 0,
            last_blow: 0,
            skeletons: Vec::new(),
            lairs: Vec::new(),
            sight: Default::default(),
            explored: Vec::new(),
            raid_from: None,
            swarm: Vec::new(),
            hall_siege: None,
            hall_fell: false,
            raid_spots: Vec::new(),
            lairs_out: 0,
            shots: Vec::new(),
            waves_risen: 0,
            path_rests: Vec::new(),
            musters: Vec::new(),
            over: None,
            peak: 0,
            raids_sent: 0,
            last_wave: 0,
            parties: Vec::new(),
            party_day: 0,
            lines: Vec::new(),
            war_camps: Vec::new(),
            tent_cities: Vec::new(),
            daily: Daily::default(),
            no_tent_ground: u32::MAX,
            next_skeleton: 0,
            raids: false,
            wave_later: 0,
            killed: 0,
            fallen: 0,
            burnt: 0,
            smashed: 0,
            hall: None,
            sites: Vec::new(),
            starred: Vec::new(),
            roofs: Vec::new(),
            upgrades: Vec::new(),
            autonomy: true,
            locks_off: false,
            camping: true,
            start: false,
            fellers: 0,
            haulers_free: 0,
            since_asked: 0,
            stone_cutter: None,
            joins_done: Vec::new(),
            dead_ways: Default::default(),
            pavers: 0,
            builders_short: false,
            undressed: 0,
            uncoated: 0,
            tiles_wanted: 0,
            builders_wanted: false,
            food: 0,
            wood: 0,
            stone: 0,
            coal: 0,
            iron: 0,
            hemp: 0,
            honey: 0,
            meat: 0,
            hides: 0,
            grain: 0,
            flour: 0,
            bread: 0,
            tools: 0,
            yarn: 0,
            fish: 0,
            potatoes: 0,
            ale: 0,
            hay: 0,
            barrels: 0,
            carts: 0,
            horse_carts: 0,
            bows: 0,
            arrows: 0,
            shields: 0,
            leather_armour: 0,
            mail: 0,
            swords: 0,
            wood_arrows: 0,
            bolts: 0,
            iron_ore: 0,
            leather: 0,
            wool: 0,
            clothes: 0,
            coats: 0,
            clay: 0,
            roof_tiles: 0,
            wood_spears: 0,
            wood_shields: 0,
            sulphur: 0,
            powder: 0,
            cannons: 0,
            fire_shells: 0,
            crystals: 0,
            rune_stones: 0,
            thunder_shells: 0,
            horse_armour: 0,
            carts_out: [0, 0],
            carts_parked: Vec::new(),
            ground_of: Vec::new(),
            stone_hands: 0,
            spare_horses: 0,
            horses: 0,
            hay_daily: 0,
            order: TRADES.to_vec(),
            plan: plan::GROWTH,
            paved_today: 0,
            pave_miss: 0,
            plan_extra: [0; plan::AIMS.len()],
            tool_demand: 0,
            game: Vec::new(),
            forage: Vec::new(),
            shoals: Vec::new(),
            flow: [[0; 2]; GOODS],
            flow_yesterday: [[0; 2]; GOODS],
            waiting: Vec::new(),
            carried: Vec::new(),
            spoiled: [0; 2],
            count_at_dawn: Vec::new(),
            count_change: Vec::new(),
            flow_days: Vec::new(),
            saplings: Vec::new(),
            arrived: 0,
            born: 0,
            starved: 0,
            soldiers_starved: 0,
            frozen: 0,
            died_old: 0,
            founded: 0,
            moved_away: 0,
            year_start: [0; 2],
            pop: 0,
            hearths: 0,
            stores: Vec::new(),
            settlers_due: 0.0,
            pop_locked: false,
            pop_cap: 0,
            min_target: no_targets(),
            come_room: None,
            groups_today: 0,
            pantry_spare: false,
            next_party: 1,
            camps: Vec::new(),
            spawn_point: None,
            wall_nodes: Vec::new(),
            stand_in: false,
            debug: debug::Debug::default(),
            led: Vec::new(),
            snowmen: Vec::new(),
            wildfires: Vec::new(),
            strikes: Vec::new(),
            blasts: Vec::new(),
            zaps: Vec::new(),
            bodies: Vec::new(),
            losses: Vec::new(),
            foes: Vec::new(),
            stains: Vec::new(),
            remains: Vec::new(),
            logs_lying: Vec::new(),
            ruins: Vec::new(),
            rebuilds: Vec::new(),
            cheers: Vec::new(),
            hauls: Vec::new(),
            layout: (usize::MAX, 0),
            pickups: Vec::new(),
            stacks_unsafe: Vec::new(),
            stacks_looked: Vec::new(),
            stacks: Vec::new(),
            hurt: Vec::new(),
            rooms: [0; GOODS],
            market_food: 0,
            town_reach: None,
            tide: None,
            might: None,
            built: Default::default(),
            dead_by: None,
            tide_job: None,
            tide_next: 0,
            muster_reach: Vec::new(),
            town_near: Vec::new(),
            alarm: false,
            gang_spots: Default::default(),
            never_wait: false,
            kinds: vec![Vec::new(); KINDS],
            roomy: Vec::new(),
            marks: Vec::new(),
            walkers: 0,
            kinds_ready: true,
            plain: 0,
            view: None,
            lod: false,
            markets: Vec::new(),
            taverns: Vec::new(),
            haunts: Vec::new(),
            towers: Vec::new(),
            sounds: Vec::new(),
            night_beat: Vec::new(),
            market: None,
            next_id: 0,
            next_serial: 1,
            refresh: None,
            far_refresh: None,
            nav_dirty: false,
            next_refresh: 0,
            next_far: 0,
            round_robin: 0,
            hub_dirty: Vec::new(),
        };
        game.stock_wild();
        game
    }

    /// Advances the simulation by one tick (1/20 s of game time).
    pub fn tick(&mut self) {
        let tick = self.clock.tick;
        // (In a browser the flow fields are worked out here, a little a tick.)
        #[cfg(target_arch = "wasm32")]
        work_fields(!self.never_wait);
        self.nav.plain = self.plain & PLAIN_ROUTE != 0;
        self.keep_dead_by();
        self.take_stock();
        if tick.is_multiple_of(EXPLORE_TICKS) && !self.explored.is_empty() {
            self.explore();
        }
        if tick.is_multiple_of(LATE_FEED_TICKS) {
            self.feed_late();
        }
        // A site marked as under the trees whose trees are gone (felled by a
        // forester, or the builders already at work) is marked no longer.
        if tick.is_multiple_of(SITE_TREES_CHECK) {
            for i in 0..self.buildings.len() {
                if self.buildings[i].as_ref().is_some_and(|b| !b.built && b.trees) && self.to_clear(i as u16, (0.0, 0.0)).is_none() {
                    self.buildings[i].as_mut().unwrap().trees = false;
                }
            }
        }

        if self.refresh.as_ref().is_some_and(|r| tick >= r.install_at) {
            let mut r = self.refresh.take();
            if !self.install(&mut r) {
                self.refresh = r;
            }
        }
        if self.far_refresh.as_ref().is_some_and(|r| tick >= r.install_at) {
            let mut r = self.far_refresh.take();
            if !self.install(&mut r) {
                self.far_refresh = r;
            }
        }
        if self.refresh.is_none() && (self.nav_dirty || tick >= self.next_refresh) {
            self.start_refresh();
        }
        if self.far_refresh.is_none() && self.hall.is_some() && tick >= self.next_far {
            self.start_far_refresh();
        }
        if tick.is_multiple_of(20) {
            self.tend_kilns();
            self.update_farms();
            // (Not builders clearing a site: that is building.)
            self.fellers = self.npcs.iter().filter(|n| matches!(n.state, State::ToSpot | State::Chop | State::Buck) && n.site == NONE && self.kind_of(n.job) != Some(Kind::Woodcutter)).count();
            let spring = self.clock.next_spring();
            self.undressed = self.npcs.iter().filter(|n| !n.guest && n.worn_out < spring).count();
            self.uncoated = self.npcs.iter().filter(|n| !n.guest && (n.worn_out < spring || !n.coat)).count();
            self.builders_wanted = self.sites.iter().any(|&s| self.buildings[s as usize].as_ref().is_some_and(|b| !b.built && b.builders == 0) && self.can_build(s) && self.safe_to_build(s));
            self.tiles_wanted = self.still_wanted(Cargo::RoofTiles);
            self.pavers = self.npcs.iter().filter(|n| n.state == State::Pave || (n.state == State::ToStore && n.reason == explain::Reason::Pave)).count();
            self.cut_stone();
            self.haulers_free = self.npcs.iter().filter(|n| n.carry == 0 && n.site == NONE && matches!(n.state, State::Loiter | State::ToLoiter | State::Wait) && self.kind_of(n.job) == Some(Kind::Logistics)).count();
            self.plan_flows();
            self.plan_hauls();
            let day = self.clock.day();
            let wanting = self.sites.iter().filter(|&&s| self.buildings[s as usize].as_ref().is_some_and(|b| !b.built && b.builders < b.kind().max_builders()) && (self.can_build(s) || self.hauls.iter().any(|h| h.to == s && h.loads > 0))).count();
            let free = self.npcs.iter().filter(|n| n.adult(day) && !n.guest && n.job == NONE && n.state != State::Arrive).count();
            self.builders_short = wanting > free;
        }
        if tick % 40 == 7 {
            self.assign();
        }
        if tick % 20 == 13 {
            self.socialize();
        }
        if tick % 20 == 17 {
            self.call_fire_crews();
        }
        if tick % SUPPLY_CHECK == 23 {
            self.send_supply_carts();
        }
        if tick.is_multiple_of(WILDFIRE_STEP) {
            self.spread_wildfires();
        }
        self.lightning();
        if tick % IMMIGRATION_TICKS == 11 {
            self.immigrate();
        }
        // (Not while the dead are about: nobody is sent out of hiding.)
        if tick % HOME_TICKS == 9 && self.skeletons.is_empty() && self.daytime(0.0..1.0) {
            self.nearer_homes();
        }
        if tick % 100 == 53 && self.autonomy {
            self.settle();
        }
        // (Every twenty ticks: a mine redrawn lays its pen's fence on a
        // neighbour's door again, and at a hundred the door was shut that long.)
        if tick % 20 == 11 {
            self.clear_doors();
        }
        // The day turns at midnight, and with it everyone's age.
        if tick.is_multiple_of(DAY_TICKS as u64) {
            self.new_day();
            self.nearer_hands();
        }
        if tick % ENLIST_TICKS == 9 {
            self.recruit();
        }
        if tick % 50 == 23 {
            self.alarm = self.war(ALARM_REACH) == dead::War::Battle;
        }
        if self.stand_in && tick % 100 == 61 {
            self.stand_in_defence();
        }
        if tick % DAY_TICKS as u64 == (DAY_TICKS as f32 * RAID_RISES) as u64 {
            self.raise_dead();
        }
        if tick % 20 == 11 {
            self.raise_party();
        }
        if tick % 20 == 7 {
            self.keep_lairs();
        }
        if tick % 60 == 37 {
            self.keep_score();
            self.turn_bitten();
            self.fade_bones();
        }
        // (A damaged building mends by the hour: `dead::mend`.)
        if tick % (DAY_TICKS as u64 / 24) == 53 {
            self.mend();
        }
        if tick % 60 == 41 {
            self.count_bowmen();
        }
        if tick % DAY_TICKS as u64 == DAY_TICKS as u64 / 2 {
            self.keep_tent_cities();
        }
        self.celebrate();
        self.walk_horses();
        self.step_npcs();
        self.finish_joins();
        self.step_soldiers();
        self.step_dead();
        self.world.decay_wear(tick);
        self.world.grow_crops(tick, self.clock.season());
        self.clock.tick += 1;
    }

    /// Counts what the villagers need to know this tick.
    fn take_stock(&mut self) {
        self.pop = self.npcs.len() + self.soldiers.len();
        self.come_room = self.room_to_come();
        self.hearths = 0;
        self.stores.clear();
        self.pickups.clear();
        self.stacks.clear();
        self.hurt.clear();
        self.taverns.clear();
        self.haunts.clear();
        self.towers.clear();
        self.night_beat.clear();
        self.kinds.resize(KINDS, Vec::new());
        self.kinds.iter_mut().for_each(Vec::clear);
        self.roomy.clear();
        self.kinds_ready = true;
        self.market = None;
        self.markets.clear();
        let mut tools_short = 0;
        // The stores' room, once a tick, and what of each good there is.
        // (In one pass over the buildings, not one per good.)
        self.rooms = [0; GOODS];
        self.market_food = 0;
        for b in self.buildings.iter() {
            let Some(b) = b.as_ref() else { continue };
            // (Only a store has room: the rest are passed over at once.)
            if b.kind().is_store() && b.built {
                if self.plain & PLAIN_STOCK == 0 {
                    let rooms = b.rooms();
                    for c in 0..GOODS {
                        self.rooms[c] += rooms[c];
                    }
                } else {
                    for c in 0..GOODS {
                        self.rooms[c] += b.room(c);
                    }
                }
            }
            if b.kind() == Kind::Market {
                self.market_food += Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum::<u32>();
            }
        }
        self.count_the_rest();
        let have: Vec<u32> = Cargo::ALL.iter().map(|&c| self.stock(c)).collect();
        // A full load to fetch (at an arms smith, any: `npc::fetch_least`),
        // with room for it in the stores.
        let fetch = |c: Cargo, amount: u8, least: u8| amount >= least && have[c as usize] < self.rooms[c as usize];
        for (i, b) in self.buildings.iter_mut().enumerate() {
            let Some(b) = b.as_mut().filter(|b| b.built) else { continue };
            self.kinds[b.kind() as usize].push(i as u16);
            if b.hurt() {
                self.hurt.push(i as u16);
                // (Mended before its next roof, which `plan_roofs` takes up again.)
                if b.roofing && b.joining.is_none() {
                    b.roofing = false;
                    self.roofs.retain(|&r| r != i as u16);
                }
            }
            if b.kind().is_store() {
                self.roomy.push(i as u16);
            }
            if b.kind().uses_tools() {
                tools_short += (TOOLS_PER_JOB * b.jobs() as u32).saturating_sub(b.goods[Cargo::Tools as usize]);
            }
            self.hearths += (b.kind().is_home() || b.kind() == Kind::FirePit) as usize;
            if b.kind().is_store() {
                self.stores.push(i as u16);
            }
            if b.kind().is_inn() {
                self.taverns.push(i as u16);
            }
            let armoury = matches!(b.kind(), Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar);
            if (b.kind().is_store() && !armoury) || matches!(b.kind(), Kind::FirePit | Kind::Alehouse | Kind::Market | Kind::Bakery) {
                self.haunts.push(i as u16);
            }
            // (The guards man the ballistas as they do the towers.)
            if matches!(b.kind(), Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar) {
                self.towers.push(i as u16);
            }
            // (Taverns twice over till they went on 2026-12-02: that was
            // where the trouble was.)
            if matches!(b.kind(), Kind::FirePit | Kind::Alehouse) {
                self.night_beat.push(i as u16);
            }
            if b.kind() == Kind::Market {
                self.markets.push(i as u16);
            }
            if b.kind() == Kind::Market && b.workers > 0 && self.market.is_none() {
                self.market = Some(i as u16);
            }
            // (A mine with its own horse cart carries its own - till its yard
            // is full: then the haulers fetch from it too (2026-11-24: stone
            // mines stood full a quarter of the working day, the haulers idle,
            // while their cart was out or unhorsed). A forester's stack is
            // fetched too, besides its hand cart.)
            let own_cart = b.kind().own_cart().is_some_and(|gin| b.horses as u32 > gin || b.cart_away) && b.stored + b.dug < b.yard_room();
            // (Only a load a store has room for: one that cannot be taken
            // anywhere waits off the list, or every errand would look at it.)
            if (output_of(b).is_some_and(|c| fetch(c, b.stored, npc::fetch_least(b.kind()))) && !own_cart) || fetch(Cargo::Wood, b.felled, SLOT_UNITS) || fetch(Cargo::Stone, b.stone_pile, SLOT_UNITS) || YARD_GOODS.iter().zip(b.yard).any(|(&c, y)| fetch(c, y, SLOT_UNITS)) {
                self.pickups.push(i as u16);
            }
            // (A stack on the ground: any of it, while a store has room.)
            if b.kind() == Kind::Stack && Cargo::ALL.iter().any(|&c| b.goods[c as usize] > 0) {
                self.stacks.push(i as u16);
                if Cargo::ALL.iter().any(|&c| fetch(c, b.goods[c as usize].min(255) as u8, 1)) {
                    self.pickups.push(i as u16);
                }
            }
        }
        self.tool_demand = tools_short;
        // A stack with the dead near it, or near its way from the hall,
        // waits till the player has cleared them (the owner, 2026-12-08:
        // "let the player clear before looting, always").
        if self.stacks_looked != self.stacks || self.clock.tick.is_multiple_of(STACK_LOOK) {
            self.stacks_looked.clone_from(&self.stacks);
            self.stacks_unsafe = self.stacks.iter().copied().filter(|&s| !self.stack_safe(s)).collect();
        }
        if !self.stacks_unsafe.is_empty() {
            let away = std::mem::take(&mut self.stacks_unsafe);
            self.pickups.retain(|p| !away.contains(p));
            self.stacks_unsafe = away;
        }
        // A stack carried off to the last is gone - once nobody is on the
        // way to it, or at it.
        if self.clock.tick.is_multiple_of(20) {
            let empty: Vec<u16> = (0..self.buildings.len() as u16)
                .filter(|&i| self.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == Kind::Stack && b.goods.iter().all(|&n| n == 0) && b.builders == 0))
                .filter(|&i| !self.npcs.iter().any(|n| n.site == i || n.dest == i || n.at == i))
                .collect();
            for i in empty {
                let _ = self.pull_down(i, false);
            }
        }
    }

    /// How much of something is in store.
    pub fn stock(&self, cargo: Cargo) -> u32 {
        match cargo {
            Cargo::Food => self.food,
            Cargo::Wood => self.wood,
            Cargo::Stone => self.stone,
            Cargo::Coal => self.coal,
            Cargo::Iron => self.iron,
            Cargo::Hemp => self.hemp,
            Cargo::Honey => self.honey,
            Cargo::Meat => self.meat,
            Cargo::Hides => self.hides,
            Cargo::Grain => self.grain,
            Cargo::Flour => self.flour,
            Cargo::Bread => self.bread,
            Cargo::Tools => self.tools,
            Cargo::Yarn => self.yarn,
            Cargo::Fish => self.fish,
            Cargo::Potatoes => self.potatoes,
            Cargo::Ale => self.ale,
            Cargo::Hay => self.hay,
            Cargo::Barrels => self.barrels,
            Cargo::Carts => self.carts,
            Cargo::HorseCarts => self.horse_carts,
            Cargo::Bows => self.bows,
            Cargo::Arrows => self.arrows,
            Cargo::Shields => self.shields,
            Cargo::LeatherArmour => self.leather_armour,
            Cargo::Mail => self.mail,
            Cargo::Swords => self.swords,
            Cargo::WoodArrows => self.wood_arrows,
            Cargo::Bolts => self.bolts,
            Cargo::Wool => self.wool,
            Cargo::Clothes => self.clothes,
            Cargo::Coats => self.coats,
            Cargo::Clay => self.clay,
            Cargo::RoofTiles => self.roof_tiles,
            Cargo::WoodSpears => self.wood_spears,
            Cargo::WoodShields => self.wood_shields,
            Cargo::Sulphur => self.sulphur,
            Cargo::Powder => self.powder,
            Cargo::Cannons => self.cannons,
            Cargo::FireShells => self.fire_shells,
            Cargo::Crystals => self.crystals,
            Cargo::RuneStones => self.rune_stones,
            Cargo::ThunderShells => self.thunder_shells,
            Cargo::HorseArmour => self.horse_armour,
            Cargo::IronOre => self.iron_ore,
            Cargo::Leather => self.leather,
        }
    }

    fn stock_mut(&mut self, cargo: Cargo) -> &mut u32 {
        match cargo {
            Cargo::Food => &mut self.food,
            Cargo::Wood => &mut self.wood,
            Cargo::Stone => &mut self.stone,
            Cargo::Coal => &mut self.coal,
            Cargo::Iron => &mut self.iron,
            Cargo::Hemp => &mut self.hemp,
            Cargo::Honey => &mut self.honey,
            Cargo::Meat => &mut self.meat,
            Cargo::Hides => &mut self.hides,
            Cargo::Grain => &mut self.grain,
            Cargo::Flour => &mut self.flour,
            Cargo::Bread => &mut self.bread,
            Cargo::Tools => &mut self.tools,
            Cargo::Yarn => &mut self.yarn,
            Cargo::Fish => &mut self.fish,
            Cargo::Potatoes => &mut self.potatoes,
            Cargo::Ale => &mut self.ale,
            Cargo::Hay => &mut self.hay,
            Cargo::Barrels => &mut self.barrels,
            Cargo::Carts => &mut self.carts,
            Cargo::HorseCarts => &mut self.horse_carts,
            Cargo::Bows => &mut self.bows,
            Cargo::Arrows => &mut self.arrows,
            Cargo::Shields => &mut self.shields,
            Cargo::LeatherArmour => &mut self.leather_armour,
            Cargo::Mail => &mut self.mail,
            Cargo::Swords => &mut self.swords,
            Cargo::WoodArrows => &mut self.wood_arrows,
            Cargo::Bolts => &mut self.bolts,
            Cargo::Wool => &mut self.wool,
            Cargo::Clothes => &mut self.clothes,
            Cargo::Coats => &mut self.coats,
            Cargo::Clay => &mut self.clay,
            Cargo::RoofTiles => &mut self.roof_tiles,
            Cargo::WoodSpears => &mut self.wood_spears,
            Cargo::WoodShields => &mut self.wood_shields,
            Cargo::Sulphur => &mut self.sulphur,
            Cargo::Powder => &mut self.powder,
            Cargo::Cannons => &mut self.cannons,
            Cargo::FireShells => &mut self.fire_shells,
            Cargo::Crystals => &mut self.crystals,
            Cargo::RuneStones => &mut self.rune_stones,
            Cargo::ThunderShells => &mut self.thunder_shells,
            Cargo::HorseArmour => &mut self.horse_armour,
            Cargo::IronOre => &mut self.iron_ore,
            Cargo::Leather => &mut self.leather,
        }
    }

    /// The stores, the town hall first: it holds the village's first goods
    /// even before it is built.
    fn store_list(&self) -> Vec<u16> {
        let mut list: Vec<u16> = self.hall.into_iter().collect();
        list.extend(self.stores.iter().copied().filter(|&s| Some(s) != self.hall));
        list
    }

    /// Puts up to `n` of a good into a store, as much as it has room for, and
    /// says how much went in. The village's total follows.
    pub fn put(&mut self, store: u16, cargo: Cargo, n: u32) -> u32 {
        let c = cargo as usize;
        let Some(b) = self.buildings.get_mut(store as usize).and_then(|b| b.as_mut()).filter(|b| b.kind().is_store()) else { return 0 };
        let n = n.min(b.room(c).saturating_sub(b.goods[c]));
        b.goods[c] += n;
        *self.stock_mut(cargo) += n;
        n
    }

    /// Takes up to `n` of a good from a store, and says how much it gave.
    pub(crate) fn take(&mut self, store: u16, cargo: Cargo, n: u32) -> u32 {
        let c = cargo as usize;
        let Some(b) = self.buildings.get_mut(store as usize).and_then(|b| b.as_mut()).filter(|b| b.kind().is_store()) else { return 0 };
        let n = n.min(b.goods[c]);
        b.goods[c] -= n;
        *self.stock_mut(cargo) -= n;
        n
    }

    /// Does this building keep its goods in the village's stock? A store
    /// once built - and the town hall even before.
    pub(crate) fn keeps_stock(&self, i: u16) -> bool {
        self.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind().is_store() && (b.built || self.hall == Some(i)))
    }

    /// Takes up to `n` of a good kept at building `i` itself: a store's from
    /// its stock, any other's from the supply haulers set down there
    /// (`haul::supplies`). Nothing comes from anywhere else.
    pub(crate) fn take_here(&mut self, i: u16, cargo: Cargo, n: u32) -> u32 {
        if self.keeps_stock(i) {
            return self.take(i, cargo, n);
        }
        let Some(b) = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()) else { return 0 };
        let n = n.min(b.goods[cargo as usize]);
        b.goods[cargo as usize] -= n;
        n
    }

    /// Sets the village's stock of a good, all of it in the town hall if it
    /// keeps that good, else in the yard or warehouse nearest it (beyond its
    /// room if need be): for tests and scenarios.
    /// What came in (`k` 0) or was used (1) of a good a day, on average
    /// over the last FLOW_DAYS whole days (fewer in a new town), and which
    /// way it goes: the latest half of those days against the half before
    /// (1 up, -1 down, 0 level or too few days to tell).
    pub fn flow_per_day(&self, c: Cargo, k: usize) -> (f32, i8) {
        let day = |d: &Vec<[u32; 2]>| d.get(c as usize).map_or(0, |f| f[k]);
        let days = &self.flow_days;
        if days.is_empty() {
            return (0.0, 0);
        }
        let avg = days.iter().map(day).sum::<u32>() as f32 / days.len() as f32;
        let half = FLOW_DAYS / 2;
        let trend = if days.len() < FLOW_DAYS {
            0
        } else {
            let (new, old): (u32, u32) = (days[..half].iter().map(day).sum(), days[half..].iter().map(day).sum());
            (new as i64 - old as i64).signum() as i8
        };
        (avg, trend)
    }

    pub fn set_stock(&mut self, cargo: Cargo, n: u32) {
        for b in self.buildings.iter_mut().flatten().filter(|b| b.kind().is_store()) {
            b.goods[cargo as usize] = 0;
        }
        // A barn's good in the hall, over its room, as when the hall kept
        // them - barrels aside, in the barn, where they add room for food;
        // anything else in the store nearest it that keeps it. (In one barn,
        // a scripted set-up's thousands of food would fill the room it shares
        // with what is made there. In play the hall holds nothing since
        // 2026-11-29.)
        let c = cargo as usize;
        let at = self.hall.and_then(|h| self.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y));
        let keeper = self.hall.filter(|_| barn_takes(c) && cargo != Cargo::Barrels).or_else(|| {
            let (x, y) = at?;
            (0..self.buildings.len())
                .filter(|&i| self.buildings[i].as_ref().is_some_and(|b| b.built && b.kind().store_room(c) > 0 && b.kind().holds().is_some()))
                .min_by(|&a, &b| {
                    let d = |i: usize| self.buildings[i].as_ref().map_or(f32::MAX, |b| (b.pose.x - x).hypot(b.pose.y - y));
                    d(a).total_cmp(&d(b))
                })
                .map(|i| i as u16)
                .or(self.hall)
        });
        if let Some(h) = keeper.and_then(|h| self.buildings[h as usize].as_mut()) {
            h.goods[c] = n;
        }
        *self.stock_mut(cargo) = n;
    }

    /// How much of a good one store holds (none, if it is no store).
    pub(crate) fn held_at(&self, store: u16, cargo: Cargo) -> u32 {
        self.buildings.get(store as usize).and_then(|b| b.as_ref()).filter(|b| b.kind().is_store()).map_or(0, |b| b.goods[cargo as usize])
    }

    /// The horses at a logistics center or the hall not fed this morning
    /// (no hay there yet, or none there then) are fed once enough has been
    /// carried in - their horse carts can go out the same day, and they count
    /// among the spare horses from then on (2026-11-24: before, only from the
    /// next morning, so a horse cart could be out with no spare horse counted).
    /// So is a mine's pair, come after the morning's feeding or its hay
    /// after it - or grazing its pen - and walks the capstan the same day
    /// (since 2026-12-05: idle till the next morning, "HORSES NOT FED" on
    /// the day it came).
    fn feed_late(&mut self) {
        let grass = matches!(self.clock.season(), SPRING | SUMMER);
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(|b| b.built && !b.horsed && b.horses > 0) else { continue };
            let (horses, mine) = (b.horses as u32, b.kind().quarries().is_some());
            if !(matches!(b.kind(), Kind::Logistics | Kind::TownHall) || mine && horses >= HORSES_PER_MINE) {
                continue;
            }
            let need = horses * if mine { MINE_HAY_PER_HORSE } else { 1 };
            let grazing = mine && grass && self.grazes(b);
            if !grazing && b.goods[Cargo::Hay as usize] < need {
                continue;
            }
            let hay = if grazing { 0 } else { self.take_here(i as u16, Cargo::Hay, need) };
            self.tally(Cargo::Hay, 0, hay);
            if let Some(b) = self.buildings[i].as_mut() {
                b.horsed = grazing || hay == need;
            }
            if !mine && hay == need {
                self.spare_horses += horses;
            }
        }
    }

    /// Horses sent where they are wanted - a pair at every mine whose gin is
    /// cleared and one for its horse cart, one for each horse cart a
    /// logistics center keeps - each from the nearest horse farm with more
    /// than its breeding pair, or one kept at a logistics center, a farm or
    /// the hall. Every morning (`feed_horses`).
    fn lead_horses(&mut self) {
        // (A crystal mine's, from a save made while it was a mine - before
        // 2026-12-02 - and the one its cart brings back: led to the hall.)
        if let Some(hall) = self.hall {
            for i in 0..self.buildings.len() {
                let Some(b) = self.buildings[i].as_mut().filter(|b| b.kind() == Kind::CrystalMine && b.horses > 0) else { continue };
                let (door, horses) = (b.door_px(), std::mem::take(&mut b.horses));
                for _ in 0..horses {
                    self.send_horse(door, hall);
                }
            }
        }
        // Where horses are wanted: a pair at every mine whose gin is cleared
        // and one for its horse cart, and at a logistics center one for each
        // horse cart it keeps; and last, at a garrison one for each raider
        // its companies still wait for (`raider_horses`).
        let mut wanted: Vec<(usize, u32)> = (0..self.buildings.len())
            .filter_map(|i| {
                let b = self.buildings[i].as_ref().filter(|b| b.built)?;
                let want = match b.kind() {
                    k if k.quarries().is_some() && b.yard_clear => HORSES_PER_MINE + MINE_CART_HORSES,
                    Kind::FireBrigade => BRIGADE_HORSES,
                    Kind::Mason => MASON_HORSES,
                    Kind::Logistics => b.goods[Cargo::HorseCarts as usize],
                    Kind::Garrison => self.raider_horses(i as u16),
                    _ => return None,
                };
                let have = b.horses as u32 + b.cart_away as u32 + b.carts_out as u32 + self.led.iter().filter(|h| h.to == i as u16).count() as u32;
                (have < want).then_some((i, want - have))
            })
            .collect();
        wanted.sort_by_key(|&(i, _)| self.kind_of(i as u16) == Some(Kind::Garrison));
        for (to, short) in wanted {
            for _ in 0..short {
                let Some(at) = self.buildings[to].as_ref().map(|b| (b.pose.x, b.pose.y)) else { break };
                // From the nearest horse farm with more than its pair, or a
                // horse kept at a logistics center or the hall (not the one
                // that wants it).
                let spare = |i: usize, b: &Building| b.built && i != to && (if b.kind() == Kind::Stable { b.horses > STABLE_KEEPS } else { b.horses > 0 && matches!(b.kind(), Kind::TownHall | Kind::Logistics | Kind::Farm) });
                let from = (0..self.buildings.len()).filter(|&i| self.buildings[i].as_ref().is_some_and(|b| spare(i, b))).min_by(|&a, &b| {
                    let d = |i: usize| self.buildings[i].as_ref().map_or(f32::MAX, |b| (b.pose.x - at.0).hypot(b.pose.y - at.1));
                    d(a).total_cmp(&d(b))
                });
                let Some(f) = from else { break };
                let Some(door) = self.buildings[f].as_mut().map(|b| {
                    b.horses -= 1;
                    b.door_px()
                }) else {
                    break;
                };
                self.send_horse(door, to as u16);
            }
        }
    }

    /// Each morning, first the horses are sent where they are wanted: a mine
    /// short of its pair is given one from the nearest horse farm with more
    /// than its breeding pair, or one that came with a wagon - and keeps it
    /// for good. Then every horse is fed where it stands: a unit of hay
    /// (MINE_HAY_PER_HORSE at a mine), of what is kept there - all of them
    /// or none: short of enough for every horse there, none is eaten. A mine's pair
    /// walks its capstan today only if both were fed; a horse farm breeds
    /// only while its herd is fed; fed horses beyond the pairs may draw the
    /// horse carts.
    fn feed_horses(&mut self) {
        self.lead_horses();
        // (Counting the horses on their way, those drawing horse carts and
        // the raiders' - fed with their riders: `keep_soldiers`.)
        let ridden = self.soldiers.iter().filter(|s| s.arm.mounted()).count() as u32;
        let (mut total, mut spare) = (self.led.len() as u32 + self.carts_out[1] + ridden, 0);
        let mut daily = total;
        for i in 0..self.buildings.len() {
            let Some((kind, horses)) = self.buildings[i].as_ref().filter(|b| b.built && b.horses > 0).map(|b| (b.kind(), b.horses as u32)) else { continue };
            // In spring and summer they graze their pen while it is grass
            // (a horse farm's or a mine's, or a farm's pasture); else hay -
            // their only feed - kept where they stand, carried there.
            let grazing = matches!(self.clock.season(), SPRING | SUMMER) && self.buildings[i].as_ref().is_some_and(|b| self.grazes(b));
            let need = horses * if kind.quarries().is_some() { MINE_HAY_PER_HORSE } else { 1 };
            let enough = self.buildings[i].as_ref().is_some_and(|b| b.goods[Cargo::Hay as usize] >= need);
            let hay = if grazing || !enough { 0 } else { self.take_here(i as u16, Cargo::Hay, need) };
            self.tally(Cargo::Hay, 0, hay);
            let fed = grazing || hay == need;
            total += horses;
            daily += need;
            // (A garrison's wait for their raiders.)
            if fed && kind.own_cart().is_none() && kind != Kind::Garrison {
                spare += horses.saturating_sub(if kind == Kind::Stable { STABLE_KEEPS as u32 } else { 0 });
            }
            if let Some(b) = self.buildings[i].as_mut() {
                b.horsed = fed && (kind.quarries().is_none() || horses >= HORSES_PER_MINE);
            }
        }
        // (A new horse farm has its pair from the day it stands.)
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.kind() == Kind::Stable && b.horses == 0) {
            b.horsed = true;
        }
        (self.horses, self.spare_horses, self.hay_daily) = (total, spare, daily);
    }


    /// Does this building's pen have grass for its horses: a horse farm's or
    /// a mine's, or a farm's fenced pasture?
    pub fn grazes(&self, b: &building::Building) -> bool {
        if let Some(grass) = b.pose.pen_grass(&self.world) {
            return grass;
        }
        let Some(s) = b.sweep.as_ref().filter(|s| s.fenced) else { return false };
        let (cx, cy, r) = s.ring_at;
        let (mut grass, mut all) = (0, 0);
        for dy in (-r as i32..=r as i32).step_by(2) {
            for dx in (-r as i32..=r as i32).step_by(2) {
                if dx * dx + dy * dy <= (r * r) as i32 {
                    all += 1;
                    grass += is_grass(&self.world, cx as i32 + dx, cy as i32 + dy) as u32;
                }
            }
        }
        grass as f32 >= all as f32 * PEN_GRASS
    }

    /// Horses wanted that are not yet there: a pair at every mine and one
    /// for its cart, and one for every horse cart, less the spare ones.
    pub fn horses_wanted(&self) -> u32 {
        let coming = |i: usize| self.led.iter().filter(|h| h.to == i as u16).count() as u32;
        let at_mines: u32 = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i, b))).filter_map(|(i, b)| b.kind().own_cart().filter(|_| b.built).map(|gin| (gin + MINE_CART_HORSES).saturating_sub(b.horses as u32 + b.cart_away as u32 + b.carts_out as u32 + coming(i)))).sum();
        let carts = (self.horse_carts + self.horse_carts_out()).saturating_sub(self.spare_horses);
        let raiders: u32 = (0..self.buildings.len() as u16).filter(|&g| self.kind_of(g) == Some(Kind::Garrison)).map(|g| self.raider_horses(g).saturating_sub(self.buildings[g as usize].as_ref().map_or(0, |b| b.horses as u32) + coming(g as usize))).sum();
        at_mines + carts + raiders
    }

    /// The horses garrison `g` wants: one for each raider its companies
    /// still wait for.
    pub fn raider_horses(&self, g: u16) -> u32 {
        self.companies.iter().filter(|c| c.home == g && c.arm.mounted() && c.short()).map(|c| (c.size as usize).saturating_sub(c.members.len()) as u32).sum()
    }

    /// Where a horse that came with a wagon is kept: at the nearest horse
    /// farm, else a farm with room in its pen (FARM_HORSES), else a
    /// logistics center, else the town hall.
    pub fn stable_horse(&mut self, at: (f32, f32)) {
        let d = |b: &Building| (b.pose.x - at.0).hypot(b.pose.y - at.1);
        let coming = |i: usize| self.led.iter().filter(|h| h.to == i as u16).count() as u8;
        let room = |i: usize, b: &Building| b.kind() != Kind::Farm || b.horses + coming(i) < FARM_HORSES;
        let pick = [Kind::Stable, Kind::Farm, Kind::Logistics, Kind::TownHall].into_iter().find_map(|kind| {
            (0..self.buildings.len()).filter(|&i| self.buildings[i].as_ref().is_some_and(|b| b.built && b.kind() == kind && room(i, b))).min_by(|&a, &b| {
                d(self.buildings[a].as_ref().unwrap()).total_cmp(&d(self.buildings[b].as_ref().unwrap()))
            })
        });
        if let Some(to) = pick {
            self.send_horse(at, to as u16);
            self.horses += 1;
        }
    }

    /// Sets a horse walking from a point to a building, by the building's
    /// way-field; beyond its reach, by way of the town hall on the hall's
    /// map-wide field. With no way at all it is there at once - never across
    /// mountains or water.
    pub(crate) fn send_horse(&mut self, from: (f32, f32), to: u16) {
        let Some(door) = self.buildings.get(to as usize).and_then(|b| b.as_ref()).map(|b| b.door_px()) else { return };
        let mut path = Vec::new();
        let seed = hash2(to as u32, self.clock.tick as u32, 0x48);
        self.route_to(to, from, door, seed, &mut path);
        self.led.push(LedHorse { x: from.0, y: from.1, to, path, next: 0 });
    }

    /// A way into `path` from a point to building `to`'s `door`: by the
    /// building's own field; beyond its reach, by way of the town hall on
    /// the hall's map-wide field (`far`) - never across mountains or water.
    /// False, `path` empty, with no way at all.
    pub(crate) fn route_to(&self, to: u16, from: (f32, f32), door: (f32, f32), seed: u32, path: &mut Vec<(f32, f32)>) -> bool {
        if self.fields.get(to as usize).and_then(|f| f.as_ref()).is_some_and(|f| self.nav.route(f, from, door, false, seed, STRAY, path)) {
            return true;
        }
        path.clear();
        let hall = self.hall.and_then(|h| self.buildings.get(h as usize)).and_then(|b| b.as_ref()).map(|b| b.door_px());
        let (mut there, mut back) = (Vec::new(), Vec::new());
        let by_hall = hall.zip(self.far.as_ref()).is_some_and(|(hall, far)| self.nav.route(far, from, hall, false, seed, STRAY, &mut there) && self.nav.route(far, door, door, true, seed, STRAY, &mut back));
        if by_hall {
            path.extend(there);
            path.extend(back);
        }
        by_hall
    }

    /// The horses on their way walk on; one that arrives is kept there (or,
    /// its building gone, sent on to another).
    fn walk_horses(&mut self) {
        let mut led = std::mem::take(&mut self.led);
        let mut arrived = Vec::new();
        led.retain_mut(|h| {
            let Some(&(tx, ty)) = h.path.get(h.next) else {
                arrived.push((h.to, (h.x, h.y)));
                return false;
            };
            let (dx, dy) = (tx - h.x, ty - h.y);
            let d = dx.hypot(dy);
            if d <= NPC_SPEED {
                (h.x, h.y) = (tx, ty);
                h.next += 1;
            } else {
                (h.x, h.y) = (h.x + dx / d * NPC_SPEED, h.y + dy / d * NPC_SPEED);
            }
            true
        });
        self.led = led;
        for (to, at) in arrived {
            match self.buildings.get_mut(to as usize).and_then(|b| b.as_mut()) {
                Some(b) => b.horses = b.horses.saturating_add(1),
                None => {
                    self.horses -= 1;
                    self.stable_horse(at);
                }
            }
        }
    }

/// What a carpenter's should make next, if anything: of barrels, carts and
    /// horse carts, whichever falls furthest short. Each grows with the people,
    /// but no further than they are used: barrels the first BARRELS_COUNTED in
    /// each main store - the hall and the barns, not a
    /// garrison or a kitchen tent - and four for each brewery; carts one for
    /// each logistics hauler and CARTS_LOOSE more; horse carts as many as the
    /// logistics centers' rails hold horses.
    pub fn carpentry(&self) -> Option<Cargo> {
        self.carpentry_but(0)
    }

    /// What carpenter's `b` makes next: what the player ordered, one of each
    /// in turn (after what it made last) while the stores have room for it;
    /// with nothing ordered, what the town wants (`carpentry_but`).
    /// How much of a good made as it is wanted the stores are to hold, its
    /// makers working while they hold less: what is wanted now and a few
    /// more, or MIN_STOCK (MIN_TOOLS) by the people, whichever is more.
    pub fn stock_aim(&self, cargo: Cargo) -> u32 {
        let least = |(floor, per_head): (u32, f32)| floor.max((per_head * self.pop as f32) as u32);
        let aim = match cargo {
            Cargo::RoofTiles => (self.tiles_wanted + TILES_KEEP).max(least(MIN_STOCK)).max(BRICKS_LEAST),
            // (Coats and clothes together: one aim, the weaver's - the
            // owner, 2026-11-30: "dont produce cloth because there is
            // enough warm coats".)
            Cargo::Clothes => (self.undressed as u32 + CLOTHES_KEEP).max(least(MIN_STOCK)),
            // Yarn for what is still to be woven, 2 a coat or set, and
            // WEAVER_YARN more: what the villagers found a weaver on.
            Cargo::Yarn => 2 * self.stock_aim(Cargo::Clothes).saturating_sub(self.clothes + self.coats).max(self.warm_coats_wanted()) + WEAVER_YARN,
            Cargo::Tools => self.tool_demand.max(least(MIN_TOOLS)),
            _ => 0,
        };
        self.kept(cargo, aim)
    }

    /// What the town keeps of a good: `keep`, or the player's minimum
    /// target of it if that is more (`min_target`).
    pub fn kept(&self, cargo: Cargo, keep: u32) -> u32 {
        keep.max(self.min_target[cargo as usize])
    }

    /// Does the town hold less of a good than the player's minimum target?
    pub fn under_target(&self, cargo: Cargo) -> bool {
        self.count(cargo) < self.min_target[cargo as usize]
    }

    pub fn carpentry_at(&self, b: &building::Building) -> Option<Cargo> {
        self.ordered_next(b).or_else(|| self.carpentry_but(b.off))
    }

    /// What a weaponsmith's or arrowsmith's `b` makes next: as a carpenter's,
    /// what the player ordered first (`ordered_next`), else what the
    /// garrisons want (`armament_but`).
    pub fn smithing_at(&self, b: &building::Building) -> Option<Cargo> {
        self.ordered_next(b).or_else(|| self.armament_of(b.kind(), Some(b), b.off))
    }

    /// The iron in the stores kept back for tools (the owner, 2026-11-23:
    /// tools before arms, as they speed the mines that dig the ore): what
    /// the tools the farms, foresters and mines are short of take - two
    /// from an ingot - less what the smithies hold already; and, till a
    /// smithy is marked out, what its founding waits for (SMITHY_MIN_IRON).
    /// None with nowhere that uses tools.
    pub fn tools_iron(&self) -> u32 {
        if !self.buildings.iter().flatten().any(|b| b.built && b.kind().uses_tools()) {
            return 0;
        }
        let mut smithies = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Smithy).peekable();
        if smithies.peek().is_none() {
            return SMITHY_MIN_IRON;
        }
        self.tool_demand.saturating_sub(self.tools).div_ceil(2).saturating_sub(smithies.map(|b| b.input as u32).sum())
    }

    /// The iron in the stores the weaponsmiths and arrowsmiths may draw on:
    /// all but what is kept back for tools (`tools_iron`).
    pub fn iron_spare(&self) -> u32 {
        self.iron.saturating_sub(self.tools_iron())
    }

    /// Of what the player ordered at `b` (`Building::orders`), the one made
    /// next: one of each in turn, after what it made last, while the stores
    /// have room for it - and, at a smith's, the metal is there for it.
    pub fn ordered_next(&self, b: &building::Building) -> Option<Cargo> {
        let goods = order_goods(b.kind());
        let after = goods.iter().position(|&c| c == b.making).map_or(0, |k| k + 1);
        (0..goods.len())
            .map(|k| (after + k) % goods.len())
            .find(|&k| b.orders[k] > 0 && self.stock(goods[k]) < self.capacity(goods[k]) && self.metal_for(b, goods[k]))
            .map(|k| goods[k])
    }

    /// Whether the metal - and mail's leather, a thunder shell's rune stone -
    /// for one of `c` can be had at workshop `b`: carried there, or in the stores.
    fn metal_for(&self, b: &building::Building, c: Cargo) -> bool {
        // (Not the iron kept for tools, nor a mage tower's own rune stones.)
        let in_stores = |m: Cargo| match m {
            Cargo::Iron => self.iron_spare(),
            Cargo::RuneStones => self.stock(m).saturating_sub(self.built_of(Kind::MageTower).map(|(_, t)| t.goods[m as usize]).sum()),
            _ => self.stock(m),
        };
        let has = |m: Cargo, k: u32| b.goods[m as usize] + in_stores(m) >= k;
        match c {
            Cargo::Arrows | Cargo::Bolts | Cargo::Shields => has(Cargo::Iron, 1),
            Cargo::Swords => has(Cargo::Iron, 2) && has(Cargo::Coal, 1),
            Cargo::Mail => has(Cargo::Iron, 2) && has(Cargo::Coal, 1) && has(Cargo::Leather, MAIL_LEATHER),
            Cargo::HorseArmour => has(Cargo::Iron, HORSE_ARMOUR_IRON) && has(Cargo::Coal, HORSE_ARMOUR_COAL) && has(Cargo::Leather, HORSE_ARMOUR_LEATHER),
            Cargo::ThunderShells => has(Cargo::RuneStones, 1),
            _ => true,
        }
    }

    /// Whether a workplace out of a supply says so: tools only once there
    /// is a smithy to make them, a workshop's hand cart once there is a
    /// carpenter's (the owner, 2026-11-23); what a brewery brews from never,
    /// as any of them will do; the rest always.
    pub fn warns_out_of(&self, c: Cargo) -> bool {
        match c {
            Cargo::Tools => self.built_of(Kind::Smithy).next().is_some(),
            Cargo::Carts => self.built_of(Kind::Carpenter).next().is_some(),
            // (Only there to be given iron heads.)
            Cargo::WoodArrows => false,
            c => npc::BREWS.iter().all(|b| b.0 != c),
        }
    }

    /// The supplies workplace `i` has none of, for its sign and its card: only
    /// what it uses now (`supplies_at`) - no hay where no horse stands, nor
    /// a mason's materials, which its yard is brought only of plenty.
    pub fn out_of(&self, i: u16, b: &building::Building) -> Vec<Cargo> {
        let spared = |c: Cargo| (c == Cargo::Hay && b.horses == 0) || (b.kind() == Kind::Mason && MASON_STORE.iter().any(|&(k, _)| k == c));
        self.supplies_at(i, b).into_iter().filter(|&(c, keep)| keep > 0 && b.goods[c as usize] == 0 && !spared(c) && self.warns_out_of(c)).map(|(c, _)| c).collect()
    }

    /// The built buildings of a kind, each with its index: from the kind's
    /// list (`Game::kinds`), every one checked still to stand - so one taken
    /// down since the list was made is passed over. In no set order.
    /// (The plain way, and before the lists are made: every building looked at.)
    pub fn built_of(&self, kind: Kind) -> impl Iterator<Item = (u16, &Building)> + '_ {
        let listed = self.kinds_ready && self.plain & PLAIN_KINDS == 0 && self.kinds.len() == KINDS;
        let list: &[u16] = if listed { &self.kinds[kind as usize] } else { &[] };
        let scan = if listed { 0 } else { self.buildings.len() };
        list.iter().map(|&i| i as usize).chain(0..scan).filter_map(move |i| self.buildings[i].as_ref().filter(|b| b.built && b.kind() == kind).map(|b| (i as u16, b)))
    }

    /// As `carpentry`, leaving out the goods switched off (`Building::off`).
    pub fn carpentry_but(&self, off: u64) -> Option<Cargo> {
        let breweries = self.built_of(Kind::Brewery).count() as u32;
        let built = |kinds: &[Kind]| kinds.iter().map(|&k| self.built_of(k).count() as u32).sum::<u32>();
        let (stores, centers) = (built(&[Kind::TownHall, Kind::Warehouse]), built(&[Kind::Logistics]));
        let pop = self.pop as u32;
        // A hand cart for every workshop that fetches its own (`Kind::fetches`),
        // besides: those standing at them counted with the rest.
        let (shops, parked) = building::FETCHERS.into_iter().flat_map(|k| self.built_of(k)).fold((0, 0), |(n, p), (_, b)| (n + 1, p + b.goods[Cargo::Carts as usize]));
        [
            (Cargo::Barrels, self.barrels, (pop / BARREL_PEOPLE).min(stores * BARRELS_COUNTED) + breweries * 4),
            (Cargo::Carts, self.carts + self.carts_out[0] + parked, (pop / CART_PEOPLE).min(CARTS_LOOSE + centers * Kind::Logistics.jobs() as u32) + shops),
            (Cargo::HorseCarts, self.horse_carts + self.horse_carts_out(), (pop / HORSE_CART_PEOPLE).min(centers * RAIL_SPOTS.len() as u32)),
        ]
        .into_iter()
        // (Backwards, so that barrels win a tie: `max_by` keeps the last.)
        .rev()
        .map(|(c, have, want)| (c, have, self.kept(c, want)))
        .filter(|&(c, have, want)| have < want && self.stock(c) < self.capacity(c) && off & (1 << c as u64) == 0)
        .max_by(|a, b| (1.0 - a.1 as f32 / a.2 as f32).total_cmp(&(1.0 - b.1 as f32 / b.2 as f32)))
        .map(|(c, ..)| c)
    }

    /// What a weaponsmith's, an arrowsmith's or a leatherworker's should make
    /// next, if anything: whichever the garrisons are furthest short of - a
    /// kit for the places free in them, a reserve by the people (`arm_wants`), the
    /// arrows to fill every bowman's quiver, and armour for every soldier
    /// without (iron for the front line, leather for bowmen) - but nothing with
    /// iron in it while there is not the iron, or the coal, for it. Weapons
    /// come before armour: on a tie a weapon before a shield, a shield before
    /// armour; and no armour at all till the stores hold ARMOUR_AFTER_WEAPONS
    /// weapons, unless there are soldiers already and more than one workshop
    /// making weapons.
    pub fn armament(&self, smith: Kind) -> Option<Cargo> {
        self.armament_but(smith, 0)
    }

    /// As `armament`, leaving out the goods switched off (`Building::off`).
    pub fn armament_but(&self, smith: Kind, off: u64) -> Option<Cargo> {
        self.armament_of(smith, None, off)
    }

    /// As `armament_but`, for one smith's (`shelf`): with the metal on its
    /// own shelf and in the stores alone - not what lies at the other
    /// smiths', which it cannot have (2026-11-23; before, an ingot at any
    /// smith's kept every smith's crew standing by). For the kind as a whole
    /// (None), with the metal at all of them.
    fn armament_of(&self, smith: Kind, shelf: Option<&Building>, off: u64) -> Option<Cargo> {
        // What the garrisons want first; then bows and arrows for the
        // villagers (`archers.rs`); with nothing wanted, the town still
        // keeps ARMS_FLOOR of each of the smith's weapons - a smith with the
        // metal is never idle while there are none.
        let first = self.arming(smith, shelf, off, self.arm_wants(smith));
        // (The garrisons' arrows - a large aim, seldom met - share an
        // arrowsmith's with the villagers' bows once the garrisons' bows are
        // all there: every other batch.)
        if let (Some(c), Some(b)) = (first, shelf)
            && Cargo::QUIVER.contains(&c)
            && Cargo::QUIVER.contains(&b.making)
            && off & (1 << Cargo::Bows as u64) == 0
            && self.villager_bow_due()
        {
            return Some(Cargo::Bows);
        }
        first.or_else(|| self.arming(smith, shelf, off, self.villager_arms(smith))).or_else(|| {
            let floor = |c: Cargo| matches!(c, Cargo::Shields | Cargo::Swords | Cargo::Bows);
            self.arming(smith, shelf, off, self.arm_wants(smith).into_iter().filter(|&(c, _)| floor(c)).map(|(c, _)| (c, ARMS_FLOOR)).collect())
        })
        // Nothing more wanted: the wooden arrows brought here given iron heads.
        .or_else(|| shelf.filter(|b| b.goods[Cargo::WoodArrows as usize] > 0 && self.heads_arrows(b)).map(|_| Cargo::Arrows))
    }

    /// Whether arrowsmith's `b` can make iron-headed arrows: the iron there
    /// or to spare in the stores, room for them, and not switched off.
    pub(super) fn heads_arrows(&self, b: &Building) -> bool {
        let c = Cargo::Arrows;
        b.kind() == Kind::Arrowsmith && b.goods[Cargo::Iron as usize] + self.iron_spare() > 0 && b.off & (1 << c as u64) == 0 && self.stock(c) < self.capacity(c)
    }

    /// Of `wants`, the one a smith makes next: the furthest short, that it
    /// has the metal for and the stores have room for. Swords before mail:
    /// no mail while a sword can be made (the owner, 2026-11-23).
    fn arming(&self, smith: Kind, shelf: Option<&Building>, off: u64, wants: Vec<(Cargo, u32)>) -> Option<Cargo> {
        // The metal in the stores - the iron less what is kept for tools
        // (`iron_spare`) - and what has been carried to the smith's.
        let at_smiths = |c: Cargo| shelf.map_or_else(|| self.built_of(smith).map(|(_, b)| b.goods[c as usize]).sum::<u32>(), |b| b.goods[c as usize]);
        let (iron, coal, leather) = (self.iron_spare() + at_smiths(Cargo::Iron), self.coal + at_smiths(Cargo::Coal), self.stock(Cargo::Leather) + at_smiths(Cargo::Leather));
        // (Arrows wanted are iron-headed while this smith has the iron.)
        let quiver = if iron > 0 && off & (1 << Cargo::Arrows as u64) == 0 { Cargo::Arrows } else { Cargo::WoodArrows };
        let short = |&(c, want): &(Cargo, u32)| 1.0 - self.arm_held(c) as f32 / want.max(1) as f32;
        let armour = |c: Cargo| matches!(c, Cargo::Mail | Cargo::LeatherArmour | Cargo::HorseArmour);
        let rank = |c: Cargo| if armour(c) { 0 } else if matches!(c, Cargo::Shields | Cargo::WoodShields) { 1 } else { 2 };
        let weapons: u32 = [Cargo::Swords, Cargo::Bows].iter().map(|&c| self.stock(c)).sum();
        let makers = self.built_of(Kind::Weaponsmith).count() + self.built_of(Kind::Arrowsmith).count() + self.built_of(Kind::Woodwright).count();
        let armour_now = weapons >= ARMOUR_AFTER_WEAPONS || (!self.soldiers.is_empty() && makers > 1);
        let can: Vec<(Cargo, u32)> = wants
            .into_iter()
            .map(|(c, want)| (if Cargo::QUIVER.contains(&c) { quiver } else { c }, want))
            .filter(|&(c, want)| {
                let metal = match c {
                    // (A shield's rim too: `extras`. Left out till 2026-11-28,
                    // a batch of shields was begun with no iron anywhere.)
                    Cargo::Arrows | Cargo::Bolts | Cargo::Shields => iron > 0,
                    // (And mail's leather: since 2026-12-02.)
                    Cargo::Mail => iron >= 2 && coal > 0 && leather >= MAIL_LEATHER,
                    Cargo::HorseArmour => iron >= HORSE_ARMOUR_IRON && coal >= HORSE_ARMOUR_COAL && leather >= HORSE_ARMOUR_LEATHER,
                    Cargo::Swords => iron >= 2 && coal > 0,
                    _ => true,
                };
                self.arm_held(c) < want && self.stock(c) < self.rooms[c as usize] && metal && off & (1 << c as u64) == 0 && (armour_now || !armour(c))
            })
            .collect();
        let swords = can.iter().any(|&(c, _)| c == Cargo::Swords);
        can.into_iter()
            .filter(|&(c, _)| !(swords && c == Cargo::Mail))
            .max_by(|a, b| short(a).total_cmp(&short(b)).then(rank(a.0).cmp(&rank(b.0))))
            .map(|(c, _)| c)
    }

    /// What a smith's garrisons want of each of its goods, times the town
    /// plan's focus on war: a reserve of kit for the free places - of each
    /// weapon one for every tenth villager (ARMS_SHARE), ARMS_FLOOR at
    /// least, and never more than the places it could be handed out in (the
    /// owner, 2026-11-23: by the people, and no more than can be given out;
    /// before, 20 a garrison however small the town) - arrows for every
    /// bowman's quiver, armour for every soldier without.
    pub fn arm_wants(&self, smith: Kind) -> Vec<(Cargo, u32)> {
        let room = |kind: Kind| self.built_of(kind).map(|(_, b)| GARRISON_SIZE.saturating_sub(b.residents as u32)).sum::<u32>();
        let reserve = ((self.pop as f32 * ARMS_SHARE) as u32).max(ARMS_FLOOR);
        let kit = |places: u32| places.min(reserve);
        let bare = |arm: war::Arm| self.soldiers.iter().filter(|s| s.arm == arm && s.armour == 0).count() as u32;
        let focus = self.focus(plan::Group::War);
        let wants: Vec<(Cargo, u32)> = match smith {
            Kind::Weaponsmith => {
                let places = room(Kind::Garrison);
                let swords = kit(places);
                let front = bare(war::Arm::Sword) + bare(war::Arm::Raider) + swords;
                // (And a sword for every bowman without one, no shield: since
                // 2026-11-26.)
                let bowmen = self.soldiers.iter().filter(|s| s.arm == war::Arm::Bow && !s.sword).count() as u32;
                // Horse armour for every raider's horse without, and no more
                // (the owner, 2026-12-16: three times mail's metal - none kept
                // in reserve for places not yet filled).
                let horses = self.soldiers.iter().filter(|s| s.arm.mounted() && !s.barding).count() as u32;
                // (Mail from the start since 2026-12-01, the owner: "i dont
                // like artificial locks"; from the third wave before.)
                vec![(Cargo::Shields, kit(places)), (Cargo::Swords, swords + bowmen), (Cargo::Mail, front), (Cargo::HorseArmour, horses)]
            }
            // The militia's wooden arms, the woodwright's since 2026-11-26:
            // a wooden spear and a wooden shield for each of the militia
            // hired and waiting for them, and kept over for one company
            // more (HIRE_SIZE) while the town hall has places free (the owner,
            // 2026-11-30: a smaller reserve - kept for every free place,
            // every garrison drained a young town's wood).
            Kind::Woodwright => {
                let spare = kit(room(Kind::TownHall)).min(HIRE_SIZE as u32);
                let due = |c: Cargo| self.soldiers.iter().filter(|s| s.kit_due.contains(&c)).count() as u32;
                vec![(Cargo::WoodSpears, spare + due(Cargo::WoodSpears)), (Cargo::WoodShields, spare + due(Cargo::WoodShields))]
            }
            Kind::Arrowsmith => {
                // (And bows kept over for one company of bowmen at the town
                // hall while it has places free, as the woodwright's for its
                // militia, so the villagers leave them be: the owner,
                // 2026-12-07. Not their arrows: three quivers each in the
                // plan's wood put 110 wood on every young town's.)
                let hall = kit(room(Kind::TownHall)).min(HIRE_SIZE as u32);
                let (free, bowmen) = (kit(room(Kind::Garrison)), self.soldiers.iter().filter(|s| s.arm.bow()).count() as u32);
                // Iron-headed arrows while there is iron the tools do not
                // want, else wooden ones (the owner, 2026-12-03: never wooden
                // while iron-headed can be made; after swords and mail before).
                let arrows = if self.iron_spare() > 0 { Cargo::Arrows } else { Cargo::WoodArrows };
                // Bolts: a ballista's store full, and as many again in reserve.
                let ballistas = self.built_of(Kind::Ballista).count() as u32;
                vec![(Cargo::Bows, free + hall), (arrows, (free + bowmen) * QUIVERS_IN_STORE * ARROWS_CARRIED / ARROW_SHEAF), (Cargo::Bolts, 2 * BALLISTA_BOLTS * ballistas)]
            }
            Kind::Leatherworker => vec![(Cargo::LeatherArmour, bare(war::Arm::Bow) + bare(war::Arm::Militia) + kit(room(Kind::Garrison)))],
            _ => Vec::new(),
        };
        wants.into_iter().map(|(c, want)| (c, self.kept(c, (want as f32 * focus).round() as u32))).collect()
    }

    /// The middle of the village: the town hall.
    pub(crate) fn centre(&self) -> (f32, f32) {
        self.hall.and_then(|h| self.buildings[h as usize].as_ref()).map_or((0.0, 0.0), |b| (b.pose.x, b.pose.y))
    }

    /// How the year is going: people gained (born and arrived) and lost
    /// (starved, frozen, old age) since it began.
    pub fn this_year(&self) -> (u32, u32) {
        (self.born + self.arrived - self.year_start[0], self.deaths() - self.year_start[1])
    }

    /// Everyone who has died, of whatever cause.
    pub fn deaths(&self) -> u32 {
        self.starved + self.frozen + self.died_old + self.killed + self.fallen
    }

    /// Days until the harvest starts coming in (0 while it is).
    pub fn days_to_harvest(&self) -> u32 {
        let yf = self.clock.year_frac();
        let until = if yf < 0.40 {
            0.40 - yf
        } else if yf < 0.72 {
            0.0
        } else {
            1.40 - yf
        };
        (until * YEAR_DAYS as f32).ceil() as u32
    }

    /// Whether the food will see the town through winter (the owner,
    /// 2026-11-21): what there is to eat - the stores, the markets and the
    /// houses' pantries - against what is eaten a day - a meal for everyone,
    /// for every soldier,
    /// and the pigs' feed - less what the hunters, fishers, foragers and pig
    /// farms made a day on the winter days already gone by (`made_days`;
    /// none before the first winter, so then the worst case).
    pub fn food_outlook(&self) -> FoodOutlook {
        let day = self.clock.day();
        let pantries: u32 = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum::<u32>()).sum();
        let held = self.edible_count() + pantries;
        let soldiers = self.soldiers.len() as u32;
        let pigs: u32 = self.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::PigFarm && b.workers > 0).map(|b| (b.flock as u32).div_ceil(2)).sum();
        let eaten = self.npcs.len() as u32 + soldiers + pigs;
        // The winter days in the year's record that have been lived.
        let first = WINTER as u32 * SEASON_DAYS;
        let gone: Vec<usize> = (first..first + SEASON_DAYS).filter(|&k| day > k || day >= YEAR_DAYS).map(|k| k as usize).collect();
        let mut made = 0;
        for b in self.buildings.iter().flatten().filter(|b| b.built) {
            let share = match b.kind() {
                Kind::Hunter | Kind::Dock | Kind::Forager | Kind::MushroomFarm => (1, 1),
                // (A slaughtered pig gives MEAT_PER_PIG meat and a hide.)
                Kind::PigFarm => (MEAT_PER_PIG as u32, MEAT_PER_PIG as u32 + 1),
                _ => continue,
            };
            made += gone.iter().map(|&k| b.made_days[k]).sum::<u32>() * share.0 / share.1;
        }
        let made = if gone.is_empty() { 0 } else { made / gone.len() as u32 };
        let days = (made < eaten).then(|| held / (eaten - made));
        FoodOutlook { held, eaten, made, days, spring_in: YEAR_DAYS - day % YEAR_DAYS }
    }

    /// Notes goods coming into the stores, or being used up, for the daily tally.
    pub(crate) fn tally(&mut self, cargo: Cargo, gained: u32, used: u32) {
        self.flow[cargo as usize][0] += gained;
        self.flow[cargo as usize][1] += used;
    }

    /// THE COUNT (the owner, 2026-11-24, a corner stone of the game): what
    /// the town has of a good is all of it that nobody has taken to use -
    /// in the stores (`stock`), waiting where it was made (a workshop's
    /// shelf, a mine's yard, a farm's, a lodge's, logs felled on a site),
    /// and in a villager's hands or cart on its way. A thing made is in
    /// the count from the moment it is made, and stays in it until its
    /// user has it: a soldier their sword, a site its timber, a workshop
    /// what it works on, a household its supper and its fuel, a market its
    /// stock. Nothing leaves the count any other way: a load a store has
    /// no room for is carried on to one that has, or set down over the
    /// room (`npc::unload`, `put_whole`); only meat and fish with no
    /// barrels to keep them spoil, and that is counted as used
    /// (`Game::spoiled`). This is the figure the player is shown.
    pub fn count(&self, cargo: Cargo) -> u32 {
        let [stores, waiting, carried] = self.count_parts(cargo);
        stores + waiting + carried
    }

    /// By how much the count of a good changed over yesterday: all that
    /// was made, less all that its users took, whoever they were.
    pub fn changed_yesterday(&self, cargo: Cargo) -> i32 {
        self.count_change.get(cargo as usize).copied().unwrap_or(0)
    }

    /// Everything to eat in the count, and on the markets' stalls: the
    /// food figure the player is shown (`edible` is the stores' and the
    /// stalls' alone, which the villagers' own reckoning goes by).
    pub fn edible_count(&self) -> u32 {
        Cargo::EDIBLE.iter().map(|&c| self.count(c)).sum::<u32>() + self.market_food
    }

    /// The count's three parts: in the stores, waiting where it was made,
    /// being carried.
    pub fn count_parts(&self, cargo: Cargo) -> [u32; 3] {
        let k = cargo as usize;
        [self.stock(cargo), self.waiting.get(k).copied().unwrap_or(0), self.carried.get(k).copied().unwrap_or(0)]
    }

    /// Counts, once a tick, what waits where it was made and what is being
    /// carried (`count`). A household's own load - supper, fuel - and a
    /// traveller's provisions are theirs already.
    pub(crate) fn count_the_rest(&mut self) {
        let (mut waiting, mut carried) = (vec![0u32; GOODS], vec![0u32; GOODS]);
        for b in self.buildings.iter().flatten() {
            if b.stored > 0
                && let Some(c) = output_of(b)
            {
                waiting[c as usize] += b.stored as u32;
            }
            for (c, n) in YARD_GOODS.into_iter().zip(b.yard) {
                waiting[c as usize] += n as u32;
            }
            waiting[Cargo::Wood as usize] += b.felled as u32;
            waiting[Cargo::Stone as usize] += b.stone_pile as u32;
            // (A mason's yard: there for any site, till it is built with.)
            if b.built && b.kind() == Kind::Mason {
                for (c, _) in MASON_STORE {
                    waiting[c as usize] += b.goods[c as usize];
                }
            }
            // (A stack on the ground: all of it, waiting to be fetched.)
            if b.kind() == Kind::Stack {
                for c in 0..GOODS {
                    waiting[c] += b.goods[c];
                }
            }
        }
        for n in self.npcs.iter().filter(|n| n.carry > 0 && !n.home_load && !n.guest) {
            carried[n.cargo as usize] += n.carry as u32;
        }
        (self.waiting, self.carried) = (waiting, carried);
    }

    /// Sets `n` of a good down at a store over its room: what no store has
    /// room for is not lost (the owner, 2026-11-24; a disbanded soldier's
    /// gear since 2026-11-21, `war::hand_in`). 0 if it is no store.
    pub(crate) fn put_over(&mut self, store: u16, cargo: Cargo, n: u32) -> u32 {
        if !self.keeps_stock(store) {
            return 0;
        }
        let Some(b) = self.buildings[store as usize].as_mut() else { return 0 };
        b.goods[cargo as usize] += n;
        *self.stock_mut(cargo) += n;
        n
    }

    /// Puts all `n` of a good into the stores: those nearest `from` with
    /// room for it (`put_near`), and what none has room for over its room
    /// (`over_store`). Returns what went in: all of it, while there is a hall.
    pub(crate) fn put_whole(&mut self, from: u16, cargo: Cargo, n: u32) -> u32 {
        let put = self.put_near(from, cargo, n);
        let at = self.buildings.get(from as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)).unwrap_or_default();
        let over = self.over_store(from, at, cargo);
        put + self.put_over(over, cargo, n - put)
    }

    /// Where what no store has room for is set down, over its room: `at`
    /// itself if it keeps that good (its kind does: `store_room`), else the
    /// store keeping it nearest `pos`, full or not; with none keeping it,
    /// `at` if a store, else the nearest store at all (not carried on from
    /// one to another and back).
    /// Never the town hall, which keeps nothing since 2026-11-29 (the
    /// owner, 2026-11-30: what a store pulled down held went into the hall
    /// when the others were full, and stayed there). NONE with no store but
    /// the hall: the load is lost.
    pub(crate) fn over_store(&self, at: u16, pos: (f32, f32), cargo: Cargo) -> u16 {
        let store = |i: u16| self.hall != Some(i) && self.keeps_stock(i);
        let keeps = |i: u16| store(i) && self.buildings[i as usize].as_ref().is_some_and(|b| b.kind().store_room(cargo as usize) > 0 && !b.barred[cargo as usize]);
        if keeps(at) {
            return at;
        }
        let far = |i: &u16| self.buildings[*i as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - pos.0).powi(2) + (b.pose.y - pos.1).powi(2));
        // (Every building looked at, as `put_near` does: `stores` is the
        // last stocktake's, and a store pulled down this tick is in it.)
        let nearest = |ok: &dyn Fn(u16) -> bool| (0..self.buildings.len() as u16).filter(|&s| ok(s)).min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest(&keeps).or_else(|| store(at).then_some(at)).or_else(|| nearest(&store)).unwrap_or(NONE)
    }

    /// Everything in store that can be eaten. Wheat and flour will do as
    /// porridge, but a bakery makes three loaves of two measures of flour.
    /// (What the markets hold is counted once a tick, in `take_stock`.)
    pub fn edible(&self) -> u32 {
        Cargo::EDIBLE.iter().map(|&c| self.stock(c)).sum::<u32>() + self.market_food
    }

    /// The food a market holds, of every kind.
    pub fn market_food(b: &Building) -> u32 {
        Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum()
    }

    /// What a market most wants brought from the stores, if anything: food,
    /// the kind the stores hold most of.
    pub fn market_needs(&self, b: &Building) -> Option<Cargo> {
        if b.kind() != Kind::Market || !b.built {
            return None;
        }
        if Self::market_food(b) >= MARKET_FOOD {
            return None;
        }
        Cargo::EDIBLE.iter().copied().filter(|&c| self.stock(c) > 0).max_by_key(|&c| self.stock(c))
    }

    /// The load waiting at a building for someone to fetch: what a mine has
    /// dug, a mill ground or a bakery baked, or whichever of a farm's meat and hides
    /// there is most of - if there is a full load and a store has room for it.
    pub(crate) fn waiting(&self, b: &Building) -> Option<(Cargo, u8)> {
        let own = output_of(b).map(|cargo| (cargo, b.stored));
        // (A stack's goods, a load at most at a time.)
        let stack = Cargo::ALL.into_iter().filter(|_| b.kind() == Kind::Stack).map(|c| (c, b.goods[c as usize].min(255) as u8));
        own.into_iter()
            .chain(YARD_GOODS.into_iter().zip(b.yard))
            .chain([(Cargo::Wood, b.felled), (Cargo::Stone, b.stone_pile)])
            .chain(stack)
            .filter(|&(cargo, amount)| amount >= npc::fetch_least(b.kind()) && self.stock(cargo) < self.rooms[cargo as usize])
            .max_by_key(|&(_, amount)| amount)
    }

    /// How much of something the stores can hold, each once it is built.
    /// (The town hall holds nothing since 2026-11-29, the owner's: the barn
    /// and the yard beside it do. It takes only what no store has room for,
    /// `put_whole`.)
    pub fn capacity(&self, cargo: Cargo) -> u32 {
        let c = cargo as usize;
        // (Only a store has room: over the list of them, each checked still
        // to stand - or, the plain way, over every building.)
        if self.kinds_ready && self.plain & PLAIN_ROOM == 0 {
            return self.roomy.iter().filter_map(|&i| self.buildings[i as usize].as_ref()).filter(|b| b.built && b.kind().is_store()).map(|b| b.room(c)).sum::<u32>();
        }
        self.buildings.iter().flatten().filter(|b| b.built).map(|b| b.room(c)).sum::<u32>()
    }

    /// Days of food per head the village wants in store: enough to reach the
    /// time when the next harvest starts coming in. Only while this year's
    /// harvest is in its first flush is little needed; from mid-harvest on the
    /// stores must already carry everyone through winter and spring.
    pub fn lean_days(&self) -> u32 {
        let yf = self.clock.year_frac();
        let until_harvest = if yf < 0.40 {
            0.40 - yf
        } else if yf < 0.52 {
            0.0
        } else {
            1.40 - yf
        };
        (until_harvest * YEAR_DAYS as f32) as u32 + 4
    }

    /// Ticks left before the villagers start founding buildings on their
    /// own; 0 once they have.
    pub fn grace_left(&self) -> u64 {
        let ends = (self.founded + GRACE_DAYS) as u64 * DAY_TICKS as u64;
        if self.hall.is_none() || !self.autonomy { 0 } else { ends.saturating_sub(self.clock.tick) }
    }

    /// Stars all these sites, in this order after those starred already -
    /// or, all of them starred, takes their stars away.
    fn star_all(&mut self, parts: &[u16]) {
        if parts.iter().all(|j| self.starred.contains(j)) {
            self.starred.retain(|j| !parts.contains(j));
        } else {
            for &j in parts {
                if !self.starred.contains(&j) {
                    self.starred.push(j);
                }
            }
        }
    }

    /// Applies a player action. Works while paused: it happens between ticks.
    /// With instant build switched on (`debug.rs`), what it marks stands at
    /// once, and an upgrade it orders is done.
    pub fn apply(&mut self, cmd: Command) -> Result<(), &'static str> {
        if !self.debug.instant_build || !matches!(cmd, Command::Place(_) | Command::PlaceLine(..) | Command::PlaceWall(..) | Command::Along(..) | Command::CutGate(..) | Command::Rampart(..) | Command::Upgrade(_)) {
            return self.act(cmd);
        }
        let before = self.sites.clone();
        let upgrade = if let Command::Upgrade(i) = &cmd { Some(*i) } else { None };
        let done = self.act(cmd);
        self.build_at_once(&before);
        if let (Ok(()), Some(i)) = (done, upgrade) {
            let _ = self.upgraded(i);
            self.debug.used = true;
        }
        done
    }

    /// `apply`, as the game itself does it.
    fn act(&mut self, cmd: Command) -> Result<(), &'static str> {
        match cmd {
            Command::PlaceLine(kind, a, bend, b, flip) => {
                let plan = self.plan_line(kind, a, bend, b, flip);
                self.place_line(plan, false)?;
                // Its ends, as clicked, remembered for the wall tool to snap to.
                for p in [a, b] {
                    if self.wall_node_near(p, 1.0).is_none() {
                        self.wall_nodes.push(p);
                    }
                }
                Ok(())
            }
            Command::PlaceWall(kind, pts, side) => {
                let plan = self.plan_path(kind, &pts, Some(side));
                let corners = plan.corners.clone();
                self.place_line(plan, false)?;
                // Its ends, as clicked, and its corners, remembered for the
                // wall tool to snap to.
                let ends = pts.first().into_iter().chain(pts.last()).copied();
                for p in ends.chain(corners.iter().map(|c| (c.x, c.y))) {
                    if self.wall_node_near(p, 1.0).is_none() {
                        self.wall_nodes.push(p);
                    }
                }
                Ok(())
            }
            Command::Along(kind, line) => {
                let plan = self.plan_along(kind, line).ok_or("CLICK A WALL")?;
                self.place_line(plan, false).map(|_| ())
            }
            Command::CutGate(x, y) => self.cut_gate(x, y).map(|_| ()),
            Command::Rampart(x, y, back) => self.add_rampart(x, y, if back { -1.0 } else { 1.0 }).map(|_| ()),
            Command::Plan(shares) => {
                if shares.iter().map(|&s| s as u32).sum::<u32>() != 100 {
                    return Err("THE PLAN'S SHARES MUST ADD UP TO 100");
                }
                self.plan = shares;
                Ok(())
            }
            Command::Roads(yard, stone) => {
                let b = self.buildings.get_mut(yard as usize).and_then(|b| b.as_mut()).filter(|b| b.kind() == Kind::PavingYard).ok_or("NOT A PAVING YARD")?;
                b.road_stone = stone.min(ROAD_BUDGET_MAX);
                Ok(())
            }
            Command::Zone(planner, slider, percent) => {
                let b = self.buildings.get_mut(planner as usize).and_then(|b| b.as_mut()).filter(|b| b.kind() == Kind::TownPlanner).ok_or("NOT A PLANNER")?;
                *b.zone.get_mut(slider as usize).ok_or("NO SUCH SLIDER")? = percent.min(100);
                Ok(())
            }
            Command::AutoBuild(planner, on) => {
                let b = self.buildings.get_mut(planner as usize).and_then(|b| b.as_mut()).filter(|b| b.kind() == Kind::TownPlanner).ok_or("NOT A PLANNER")?;
                b.auto_off = !on;
                Ok(())
            }
            Command::Star(site) => {
                // (A wall's or a moat's piece: its whole line, every part of
                // it still going up - all starred, or all not - the owner,
                // 2026-11-27.)
                if let Some(l) = self.line_with(site) {
                    let line = self.lines[l].as_ref().ok_or("NO SUCH WALL")?;
                    let parts: Vec<u16> = line.sections.iter().chain(&line.gates).copied().filter(|j| self.sites.contains(j)).collect();
                    if parts.is_empty() {
                        return Err("THE WALL IS BUILT");
                    }
                    self.star_all(&parts);
                } else if let Some(k) = self.starred.iter().position(|&s| s == site) {
                    self.starred.remove(k);
                } else if self.sites.contains(&site) {
                    self.starred.push(site);
                } else {
                    return Err("ONLY A BUILDING SITE CAN BE STARRED");
                }
                Ok(())
            }
            Command::StarKind(site) => {
                if !self.sites.contains(&site) {
                    return Err("ONLY A BUILDING SITE CAN BE STARRED");
                }
                let kind = self.kind_of(site);
                let all: Vec<u16> = self.sites.iter().copied().filter(|&j| self.kind_of(j) == kind).collect();
                self.star_all(&all);
                Ok(())
            }
            Command::Staff(i, most) => {
                let b = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).ok_or("NO SUCH BUILDING")?;
                let jobs = b.jobs();
                if jobs == 0 {
                    return Err("NOBODY WORKS HERE");
                }
                b.staff = most.filter(|&m| m < jobs);
                Ok(())
            }
            Command::Upgrade(i) => self.upgrade(i),
            Command::LockPopulation(on) => {
                if on && self.pop_cap == 0 {
                    self.pop_cap = (self.villagers() as u32 + 1).next_multiple_of(POP_CAP_STEP);
                }
                self.pop_locked = on;
                Ok(())
            }
            Command::PopulationCap(cap) => {
                self.pop_cap = cap.min(POP_CAP_MOST);
                Ok(())
            }
            Command::MinTarget(c, n) => {
                self.min_target[c as usize] = n;
                Ok(())
            }
            Command::Prioritise(i, on) => {
                let b = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).ok_or("NO SUCH BUILDING")?;
                if b.jobs() == 0 || matches!(b.kind(), Kind::Logistics | Kind::TownHall | Kind::Market) {
                    return Err("NOT A WORKPLACE");
                }
                b.first = on;
                // (Put first, it is on again.)
                b.disabled &= !on;
                Ok(())
            }
            Command::Disable(i, off) => {
                let b = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).ok_or("NO SUCH BUILDING")?;
                if !b.built || b.jobs() == 0 || matches!(b.kind(), Kind::Logistics | Kind::TownHall | Kind::Market) {
                    return Err("NOT A WORKPLACE");
                }
                b.disabled = off;
                b.first &= !off;
                Ok(())
            }
            Command::ClearCut(i, on) => {
                let b = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).ok_or("NO SUCH BUILDING")?;
                if b.kind() != Kind::Woodcutter {
                    return Err("NOT A FORESTER");
                }
                b.clear_cut = on;
                // (Cleared: no planting from now on. Back to cut and plant:
                // the hut plans its day again tomorrow morning.)
                b.planting &= !on;
                Ok(())
            }
            Command::CopySettings(of, to) => {
                let Ok([Some(of), Some(b)]) = self.buildings.get_disjoint_mut([of as usize, to as usize]) else { return Err("NO SUCH BUILDING") };
                if b.kind() != of.kind() {
                    return Err("NOT OF ITS KIND");
                }
                b.set_as(of);
                Ok(())
            }
            Command::MakeOrder(i, cargo, n) => {
                let b = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).ok_or("NO SUCH BUILDING")?;
                let k = order_goods(b.kind()).iter().position(|&c| c == cargo).ok_or("NOT MADE HERE")?;
                b.orders[k] = n;
                Ok(())
            }
            Command::Product(i, cargo, on) => {
                let b = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).ok_or("NO SUCH BUILDING")?;
                let bit = 1u64 << cargo as u64;
                b.off = if on { b.off & !bit } else { b.off | bit };
                Ok(())
            }
            Command::Place(pose) => {
                // The villagers' sites not yet begun under it give way
                // (`give_way`): cleared as CLEAR clears a site, then it is placed.
                let fitted = if pose.kind == Kind::Farm { self.fit_layout(pose) } else { pose };
                let over = self.give_way(&fitted);
                if !over.is_empty() {
                    if let Some(why) = self.locked(pose.kind) {
                        return Err(why);
                    }
                    self.check_place_player(&fitted)?;
                    for i in over {
                        self.salvage(i)?;
                    }
                }
                // The player's building is built as its blueprint showed it
                // - one layout, never fitted to the ground (the owner,
                // 2026-11-21) - but a farm, whose silo and shed are set
                // where there is room once it is placed.
                let idx = if pose.kind == Kind::Farm { self.place(pose)? } else { self.place_as_shown(pose)? };
                if pose.kind == Kind::TownHall {
                    // The hall stands at once: nobody waits to build it.
                    self.finish(idx);
                    // A game's start: a third more wood to begin with.
                    let wood = self.put_near(idx, Cargo::Wood, START_WOOD_EXTRA);
                    self.tally(Cargo::Wood, wood, 0);
                }
                Ok(())
            }
            Command::Bulldoze(x, y) => {
                // Stairs onto a wall go alone, the wall's own or ramparts,
                // built or going up (the owner, 2026-11-30): the wall stays.
                if let Some((line, st, _)) = self.stairs_at(x, y) {
                    self.pull_down_stairs(line, st);
                    return Ok(());
                }
                // (A wall's piece pulled down: what is left of its line, `trim_line`.)
                let line = self.building_at(x, y).and_then(|i| self.lines.iter().position(|l| l.as_ref().is_some_and(|l| l.sections.iter().chain(&l.gates).chain(&l.towers).any(|&j| j == i))));
                // (What it was built of and what it held left in a stack: `salvage`.)
                let idx = self.building_at(x, y).ok_or("NOTHING TO REMOVE HERE")?;
                self.salvage(idx)?;
                if let Some(id) = line {
                    self.trim_line(id as u16);
                }
                Ok(())
            }
            Command::Promote(kind) => {
                if let Some(i) = self.order.iter().position(|&k| k == kind).filter(|&i| i > 0) {
                    self.order.swap(i, i - 1);
                }
                Ok(())
            }
            Command::Demote(kind) => {
                if let Some(i) = self.order.iter().position(|&k| k == kind).filter(|&i| i + 1 < self.order.len()) {
                    self.order.swap(i, i + 1);
                }
                Ok(())
            }
            Command::Flow(store, cargo, flow) => self.set_flow(store, cargo, flow),
            Command::Bar(store, cargo, barred) => self.bar_good(store, cargo, barred),
            Command::StoreTarget(store, cargo, n) => self.set_store_target(store, cargo, n),
            Command::Hire(garrison, size, arm) => self.hire(garrison, size, arm).map(|_| ()),
            Command::Order(company, order) => self.order_company(company, order),
            Command::Move(company, at) => self.move_company(company, at),
            Command::FallBack(company, at) => self.fall_back(company, at),
            Command::Form(company, at, facing, rank) => self.form_company(company, at, facing, rank),
            Command::Target(company, dead) => self.target_company(company, dead),
            Command::Then(company, at) => self.then_company(company, at),
            Command::Sweep(company) => self.sweep_company(company),
            Command::Patrol(company) => self.patrol_company(company),
            Command::Group(company, group) => {
                let c = self.companies.iter_mut().find(|c| c.id == company).ok_or("NO SUCH COMPANY")?;
                c.group = group;
                Ok(())
            }
            Command::Home(company) => self.call_home(company),
            Command::Join(into, from) => self.join_companies(into, from),
            Command::Rehire(company) => self.rehire(company),
            Command::Disband(company) => self.disband_company(company),
            Command::Crew(tower, size) => self.set_crew(tower, size),
            Command::Rally(garrison, at) => self.set_rally(garrison, at),
            Command::SpawnPoint(at) => {
                self.spawn_point = at;
                Ok(())
            }
        }
    }

    /// Why this kind cannot be marked yet, if it cannot: a building it
    /// requires (`Kind::requires`) stands nowhere, not even as a site.
    pub fn locked(&self, kind: Kind) -> Option<&'static str> {
        // (The black powder buildings, with that feature off: never.)
        if kind.black_powder() && !BLACK_POWDER {
            return Some("BLACK POWDER IS NOT IN THIS GAME");
        }
        if kind.magic() && !MAGIC {
            return Some("MAGIC IS NOT IN THIS GAME");
        }
        if self.locks_off {
            return None;
        }
        // (Built, where it must be: `Kind::built_first`.)
        let stands = |k: &Kind| self.buildings.iter().flatten().any(|b| b.kind() == *k && (b.built || !kind.built_first().contains(k)));
        let marked = |k: &Kind| self.buildings.iter().flatten().any(|b| b.kind() == *k);
        kind.requires().iter().position(|any| !any.iter().any(stands)).map(|g| kind.missing(g, kind.requires()[g].iter().any(marked)))
    }

    /// Why this building cannot go here, if it cannot.
    /// Orders a built mine's, logistics center's, mason's or bridge's upgrade (`Command::Upgrade`):
    /// its materials (`Kind::upgrade_cost`) are brought to it and builders
    /// work it in (`npc::upgrade_work`); done, `upgraded` (since 2026-11-26,
    /// the owner; for gold, at once, before).
    pub fn upgrade(&mut self, i: u16) -> Result<(), &'static str> {
        let b = self.buildings.get(i as usize).and_then(|b| b.as_ref()).ok_or("NO SUCH BUILDING")?;
        if !b.kind().upgradable() {
            return Err("ONLY A MINE, A HAULER, A MASON OR A BRIDGE CAN BE UPGRADED");
        }
        if !b.built {
            return Err("BUILD IT FIRST");
        }
        if b.upgraded || b.upgrading {
            return Err("UPGRADED ALREADY");
        }
        let b = self.buildings[i as usize].as_mut().unwrap();
        (b.upgrading, b.up_work) = (true, 0);
        // A stone quarry's own stone in its yard goes into it at once (the
        // owner, 2026-12-16: "filled automatically from the mine instantly"):
        // the pile in its yard shrinks, nothing carried.
        if let Some((k, want)) = b.stone_for_upgrade() {
            let put = want.min(b.stored as u32);
            b.stored -= put as u8;
            b.up_goods[k] += put as u16;
            let b = &*b;
            b.restamp(&mut self.world);
            self.tally(Cargo::Stone, 0, put);
        }
        self.upgrades.push(i);
        Ok(())
    }

    /// An upgrade worked in (`npc::upgrade_work`): its materials used, and
    /// the building upgraded - twice the places, and for a mine, where the
    /// ground round it is free, two more sheds behind it, its trees cleared.
    pub fn upgraded(&mut self, i: u16) -> Result<(), &'static str> {
        self.upgrades.retain(|&u| u != i);
        if let Some(Some(b)) = self.buildings.get_mut(i as usize) {
            (b.upgrading, b.up_work, b.up_goods) = (false, 0, [0; 4]);
        }
        self.apply_upgrade(i)
    }

    fn apply_upgrade(&mut self, i: u16) -> Result<(), &'static str> {
        let b = self.buildings.get(i as usize).and_then(|b| b.as_ref()).ok_or("NO SUCH BUILDING")?;
        if !b.kind().upgradable() {
            return Err("ONLY A MINE, A HAULER, A MASON OR A BRIDGE CAN BE UPGRADED");
        }
        if !b.built {
            return Err("BUILD IT FIRST");
        }
        if b.upgraded {
            return Err("UPGRADED ALREADY");
        }
        // A logistics center or a mason's: its places doubled, nothing built.
        if matches!(b.kind(), Kind::Logistics | Kind::Mason) {
            self.buildings[i as usize].as_mut().unwrap().upgraded = true;
            return Ok(());
        }
        // A bridge: of stone, laid anew (the owner, 2026-12-06), walked at a
        // stone road's pace (`World::pace_at`).
        if b.kind() == Kind::Bridge {
            let b = self.buildings[i as usize].as_mut().unwrap();
            (b.upgraded, b.style) = (true, building::STONE_BRIDGE);
            let pose = b.pose;
            self.buildings[i as usize].as_ref().unwrap().restamp(&mut self.world);
            self.rebuild_nav_around(&pose);
            return Ok(());
        }
        let mut b = self.buildings[i as usize].take().unwrap();
        b.upgraded = true;
        // The sheds: tried with the mine itself lifted off the map.
        let sheds = Pose { span: building::MINE_SHEDS, ..b.pose };
        b.pose.unstamp_as(&mut self.world, false);
        let room = sheds.can_place(&self.world, &self.buildings).is_ok();
        if room {
            sheds.clear_ground(&mut self.world, b.door);
            b.pose = sheds;
        }
        self.buildings[i as usize] = Some(b);
        self.clear_rest(i);
        if let Some(b) = self.buildings[i as usize].as_ref() {
            b.restamp(&mut self.world);
        }
        self.rebuild_nav_around(&sheds);
        Ok(())
    }

    pub fn check_place(&self, pose: &Pose) -> Result<(u16, u16), &'static str> {
        self.check_place_over(pose, &[])
    }

    /// `check_place` for the player: the villagers' sites that give way to
    /// the building (`give_way`) taken as gone.
    pub fn check_place_player(&self, pose: &Pose) -> Result<(u16, u16), &'static str> {
        let over: Vec<Pose> = self.give_way(pose).iter().filter_map(|&i| self.buildings[i as usize].as_ref().map(|b| b.pose)).collect();
        self.check_place_over(pose, &over)
    }

    /// What stops `pose` being placed, as pixels for its ghost to mark
    /// (`Pose::blockers`), the villagers' sites that give way left out.
    pub fn place_blockers(&self, pose: &Pose) -> Vec<(i32, i32)> {
        let over: Vec<Pose> = self.give_way(pose).iter().filter_map(|&i| self.buildings[i as usize].as_ref().map(|b| b.pose)).collect();
        pose.blockers(&self.world, &self.buildings, &over)
    }

    /// The sites the villagers marked themselves (`Building::founded`), not
    /// yet begun, that a building placed as `pose` would stand on (or keep
    /// clear, or that keep its ground clear): they give way to the
    /// player's (the owner, 2026-11-30: "we dont want auto geneated things
    /// to block buildings"). Walls and moats never.
    pub fn give_way(&self, pose: &Pose) -> Vec<u16> {
        let keeps = pose.kind.keeps_ground();
        self.buildings.iter().enumerate().filter_map(|(i, b)| {
            let b = b.as_ref().filter(|b| b.founded && !b.built && b.progress == 0 && b.line.is_none() && !b.kind().laid())?;
            let p = &b.pose;
            let d = p.reach_all() + pose.reach_all() + 2.0;
            if (p.x - pose.x).abs() > d || (p.y - pose.y).abs() > d {
                return None;
            }
            let mut hit = false;
            p.pixels(0.0, |x, y, _, _| {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                hit |= pose.contains(cx, cy, 0.0) || (keeps && pose.owns(cx, cy));
            });
            if !hit && p.kind.keeps_ground() {
                pose.pixels(0.0, |x, y, _, _| hit |= p.owns(x as f32 + 0.5, y as f32 + 0.5));
            }
            hit.then_some(i as u16)
        }).collect()
    }

    /// `check_place`, the sites in `over` taken as gone.
    fn check_place_over(&self, pose: &Pose, over: &[Pose]) -> Result<(u16, u16), &'static str> {
        match (pose.kind, self.hall) {
            (Kind::TownHall, Some(_)) => return Err("THERE IS ALREADY A TOWN HALL"),
            (Kind::TownHall, None) => {}
            (_, None) => return Err("BUILD A TOWN HALL FIRST"),
            _ => {}
        }
        if !self.known(pose.x, pose.y) {
            return Err("NOT EXPLORED YET");
        }
        if self.held_by_lair(pose.x, pose.y) {
            return Err("THE DEAD HOLD THIS GROUND");
        }
        let door = pose.can_place_over(&self.world, &self.buildings, false, over)?;
        // A mine stands on a node of what it digs, one mine to a node - a
        // sulphur quarry on its pit's very middle (`fit_pit`).
        if pose.kind.vein().is_some() {
            match self.node_at(pose.kind, pose.x, pose.y) {
                Some(((nx, ny), _)) if pose.kind == Kind::SulphurMine && (nx - pose.x).hypot(ny - pose.y) > 0.5 => return Err("A SULPHUR QUARRY MUST STAND ON A SULPHUR PIT"),
                Some(((nx, ny), _)) if pose.kind == Kind::CrystalMine && (nx - pose.x).hypot(ny - pose.y) > 0.5 => return Err("A CRYSTAL MINE MUST STAND ON A CRYSTAL VEIN"),
                None => {
                    return Err(match pose.kind {
                        Kind::CoalMine => "A COAL MINE MUST STAND ON A COAL NODE",
                        Kind::IronMine => "AN IRON MINE MUST STAND ON AN IRON NODE",
                        Kind::SulphurMine => "A SULPHUR QUARRY MUST STAND ON A SULPHUR PIT",
                        Kind::CrystalMine => "A CRYSTAL MINE MUST STAND ON A CRYSTAL VEIN",
                        _ => "A STONE QUARRY MUST STAND ON A STONE NODE",
                    });
                }
                Some((_, true)) => {
                    return Err(match pose.kind {
                        Kind::Mine => "THIS NODE ALREADY HAS A QUARRY",
                        Kind::SulphurMine => "THIS PIT ALREADY HAS A QUARRY",
                        Kind::CrystalMine => "THIS VEIN ALREADY HAS A MINE",
                        _ => "THIS NODE ALREADY HAS A MINE",
                    });
                }
                Some(_) => {}
            }
        }
        Ok(door)
    }

    /// Marks out a building site. It becomes a building once villagers have
    /// built it; until then it only occupies the ground. (Walls, moats and
    /// gatehouses are laid along their lines: `wall.rs`.)
    /// A kind still locked (`locked`) is refused.
    /// Its layout, where it has several, is the one that fits the ground
    /// best (a layout already chosen - a span set - is kept).
    pub fn place(&mut self, pose: Pose) -> Result<u16, &'static str> {
        let pose = if pose.span == 0 { self.fit_layout(pose) } else { pose };
        self.place_as_shown(pose)
    }

    /// Places a building as `place` does, but in the layout given.
    pub fn place_as_shown(&mut self, pose: Pose) -> Result<u16, &'static str> {
        if let Some(why) = self.locked(pose.kind) {
            return Err(why);
        }
        self.place_with(pose, None, None)
    }

    /// Places a building as `place` does - or, with `door` given, one already
    /// checked (a wall's section or gatehouse, `wall.rs`); a wall's or moat's
    /// section with its own pixels (`piece`).
    pub(crate) fn place_with(&mut self, pose: Pose, door: Option<(u16, u16)>, piece: Option<Box<wall::Piece>>) -> Result<u16, &'static str> {
        let door = match door {
            Some(d) => d,
            None => self.check_place(&pose)?,
        };
        // A cottage's kitchen garden goes on the side with the most free
        // ground that grows: behind it, or beside it.
        let pose = if pose.kind == Kind::House { self.garden_side(pose) } else { pose };
        // A tower set on a wall: the wall under it is cut away first.
        let on_wall = if pose.kind.sits_on_wall() { self.wall_under(&pose) } else { None };
        if let Some(line) = on_wall {
            self.cut_wall(line, &pose);
        }
        // (A house's roof is its tier's: thatch to begin with.)
        let style = if pose.kind.is_home() { 0 } else { (hash2(pose.x as u32, pose.y as u32, 5) % 2) as u8 };
        // Its trees stand: felled first, by its builders (`to_clear`).
        if piece.is_none() {
            pose.clear_ground(&mut self.world, door);
        }
        let water = self.water_distance(pose.x, pose.y, WATER_SEARCH);
        match &piece {
            Some(p) => p.stamp(&mut self.world, 0.0),
            None => pose.stamp(&mut self.world, style, 0.0, 0),
        }
        let building = Building {
            pose,
            door,
            residents: 0,
            workers: 0,
            wanted: u8::MAX,
            idle_from: u64::MAX,
            serial: self.next_serial,
            upgraded: false,
            upgrading: false,
            up_work: 0,
            up_goods: [0; 4],
            joining: None,
            style,
            built: false,
            broken: false,
            mend: 0,
            carts_out: 0,
            trees: false,
            auto_off: false,
            winding: 0,
            aim: (0.0, 0.0),
            drilled: 0,
            crew_was: 0,
            aimed: (0, 0),
            progress: 0,
            builders: 0,
            heat: 0,
            stored: 0,
            dug: 0, dig: 0.0,
            input: 0,
            water,
            since: 0,
            made: [0; 2],
            made_days: [0; YEAR_DAYS as usize],
            made_at_dawn: 0,
            made_week: Vec::new(),
            cleared_days: [0; YEAR_DAYS as usize],
            cleared_today: 0,
            kills_days: [0; YEAR_DAYS as usize],
            paved_days: [0; YEAR_DAYS as usize],
            kills_today: 0,
            burning: 0,
            quench: 0,
            fishing_at: (0.0, 0.0),
            // A new horse farm has no horses yet to go hungry.
            horsed: pose.kind == Kind::Stable,
            yard_clear: false,
            flock: match pose.kind {
                Kind::SheepFarm => FLOCK_START,
                Kind::PigFarm => PIGS_START,
                _ => 0,
            },
            tier: 1,
            roofing: false,
            roof_work: 0,
            cart_away: false,
            // A horse farm starts with its breeding pair.
            horses: if pose.kind == Kind::Stable { STABLE_KEEPS } else { 0 },
            making: if pose.kind == Kind::Leatherworker { Cargo::LeatherArmour } else { Cargo::Barrels },
            pantry_due: 0,
            inn: NONE,
            off: 0,
            orders: [0; 4],
            staff: None,
            first: false,
            disabled: false,
            founded: false,
            zone: building::full_zone(),
            road_stone: ROAD_BUDGET,
            kiln: 0,
            line: piece,
            deck: Vec::new(),
            tool_wear: 0,
            seat_next: 0,
            rally: None,
            raised: 0,
            // An armory gathers arms and armour, an arrow supply arrows.
            policy: std::array::from_fn(|c| match pose.kind {
                Kind::Armory if Cargo::ARMS.iter().any(|&a| a as usize == c) => Flow::Pull,
                Kind::ArrowSupply | Kind::Tower if Cargo::QUIVER.iter().any(|&a| a as usize == c) => Flow::Pull,
                Kind::Ballista if c == Cargo::Bolts as usize => Flow::Pull,
                Kind::CannonTower if c == Cargo::FireShells as usize => Flow::Pull,
                Kind::MageTower if c == Cargo::RuneStones as usize => Flow::Pull,
                Kind::ThunderMortar if c == Cargo::ThunderShells as usize => Flow::Pull,
                // (An explosive storage gathers fire shells and powder.)
                Kind::ExplosiveStorage if c == Cargo::FireShells as usize || c == Cargo::Powder as usize || c == Cargo::ThunderShells as usize => Flow::Pull,
                _ => Flow::Auto,
            }),
            flow: [Flow::Keep; GOODS],
            barred: [false; GOODS],
            targets: [0; GOODS],
            goods: [0; GOODS],
            trail: Vec::new(),
            planting: false,
            clear_cut: false,
            bare_till: 0,
            blasted: 0,
            charge: 0,
            yard: [0; 5],
            felled: 0,
            since_stone: 0,
            stone_pile: 0,
            sweep: match pose.kind {
                Kind::Farm => Some(Sweep::new(FIELD_RADIUS)),
                _ => None,
            },
        };
        self.next_serial += 1;
        let idx = match self.buildings.iter().position(|b| b.is_none()) {
            Some(i) => {
                self.buildings[i] = Some(building);
                i
            }
            None => {
                self.buildings.push(Some(building));
                self.fields.push(None);
                self.hub_dirty.push(false);
                self.buildings.len() - 1
            }
        };
        if let Some(l) = on_wall.and_then(|l| self.lines[l as usize].as_mut()) {
            l.towers.push(idx as u16);
        }
        self.rebuild_nav_around(&pose);
        if pose.kind.is_hub() {
            self.fields[idx] = Some(self.hub_field(idx));
        }

        // Nobody stays underneath a new building, and anyone whose way led
        // through it stops until the flow fields have been rebuilt around it.
        let door_px = (door.0 as f32, door.1 as f32);
        for n in self.npcs.iter_mut() {
            if n.state == State::Home {
                continue;
            }
            // Anyone standing where it goes walks off it, to the nearest clear spot.
            let under = pose.contains(n.x, n.y, 1.5);
            if under {
                let off = (1..48).flat_map(|r| (0..16).map(move |k| (r, k))).map(|(r, k)| {
                    let a = k as f32 / 16.0 * std::f32::consts::TAU;
                    (n.x + a.cos() * r as f32, n.y + a.sin() * r as f32)
                });
                let world = &self.world;
                let clear = |&(x, y): &(f32, f32)| {
                    world.inside(x as i32, y as i32) && {
                        let i = world.idx(x as usize, y as usize);
                        world.cover[i] < C_BUILDING && !is_water(world.ground[i]) && !pose.contains(x, y, 2.0)
                    }
                };
                let exit = off.into_iter().find(clear).unwrap_or(door_px);
                // (One in camp drifts off it and stays in camp: a tent pitched
                // in the trader's ring sent its people off before their
                // ground was cleared.)
                if n.state == State::Camp {
                    (n.tx, n.ty) = exit;
                    continue;
                }
                (n.path, n.next, n.dest, n.at, n.state) = (vec![exit], 0, NONE, NONE, State::ToStore);
                continue;
            }
            // (One in camp walks nowhere: no way of theirs is blocked.)
            if n.state == State::Camp {
                continue;
            }
            let mut from = (n.x, n.y);
            let blocked = n.path.iter().skip(n.next).any(|&to| {
                let hit = pose.crosses(from, to);
                from = to;
                hit
            });
            if under || blocked {
                n.state = State::Wait;
                n.timer = NAV_INSTALL_DELAY as u32 + 5;
                n.at = NONE;
                n.path.clear();
            }
        }

        self.sites.push(idx as u16);
        let day = self.clock.day();
        if let Some(Some(b)) = self.buildings.get_mut(idx) {
            b.since = day;
        }
        if pose.kind == Kind::TownHall {
            // The first settlers arrive with what they carry, and start building.
            self.hall = Some(idx as u16);
            self.start = true;
            self.founded = self.clock.day();
            // Their wagons are unloaded into a barn and a storage yard in
            // the back corners of the hall, which keeps nothing itself. (The
            // barrels first: they make the barn's room for the food.)
            self.found_hall_stores(idx as u16);
            self.put_near(idx as u16, Cargo::Barrels, START_BARRELS);
            self.put_near(idx as u16, Cargo::Hay, START_HAY);
            self.put_near(idx as u16, Cargo::Food, START_FOOD);
            self.put_near(idx as u16, Cargo::Wood, START_WOOD + if self.world.natural_forest { STEPPE_WOOD } else { 0 });
            self.next_far = self.clock.tick;
            self.add_settlers(START_SETTLERS);
            // And their children, of every age short of grown.
            let first = self.npcs.len();
            self.add_settlers(START_CHILDREN);
            let day = self.clock.day() as i32;
            for k in first..self.npcs.len() {
                self.npcs[k].born = day - self.rng.below(CHILD_DAYS as u32 - 4) as i32;
                self.npcs[k].dies = self.npcs[k].born + LIFE_DAYS.1 as i32;
            }
        }
        let trees = self.to_clear(idx as u16, (pose.x, pose.y)).is_some();
        if let Some(b) = self.buildings[idx].as_mut() {
            b.trees = trees;
        }
        Ok(idx as u16)
    }

    /// The nearest point to `from` on building `i`'s ground
    /// (`Building::ground`) of a tree still standing there - or, with none,
    /// of a loose stone lying there: the stones are cleared as the trees are
    /// (the owner, 2026-12-04).
    pub(crate) fn to_clear(&self, i: u16, from: (f32, f32)) -> Option<(f32, f32)> {
        let w = &self.world;
        let mut best: Option<((bool, f32), (f32, f32))> = None;
        self.buildings.get(i as usize)?.as_ref()?.ground(true, |x, y| {
            if !w.inside(x, y) {
                return;
            }
            let j = w.idx(x as usize, y as usize);
            let stone = w.canopy[j] == 0;
            if stone && (w.cover[j] != C_STONES || w.stone_at(x, y).is_none()) {
                return;
            }
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let far = (stone, (p.0 - from.0).powi(2) + (p.1 - from.1).powi(2));
            if best.is_none_or(|(b, _)| far < b) {
                best = Some((far, p));
            }
        });
        best.map(|(_, p)| p)
    }

    /// Mines the loose stone at a point of building `i`'s ground: toward the
    /// building as far as it wants it, the rest piled there for the haulers
    /// (a store's, into the stores).
    pub(crate) fn mine_at(&mut self, i: u16, (x, y): (f32, f32)) {
        let Some(cell) = self.world.stone_at(x as i32, y as i32) else { return };
        let got = self.world.mine_stone(cell) as u32;
        if self.keeps_stock(i) {
            let put = self.put_whole(i, Cargo::Stone, got);
            return self.tally(Cargo::Stone, put, 0);
        }
        let Some(Some(b)) = self.buildings.get_mut(i as usize) else { return };
        let work = b.pose.build_work().max(1);
        let done = b.progress.min(work);
        // (The site's own ground again where it lay.)
        if !b.built {
            match b.line.as_deref() {
                Some(p) => p.stamp(&mut self.world, done as f32 / work as f32),
                None => b.pose.stamp(&mut self.world, b.style, done as f32 / work as f32, 0),
            }
        }
        let cost = b.pose.build_costs().iter().find(|(c, _)| *c == Cargo::Stone).map_or(0, |&(_, c)| c);
        let put = got.min((cost - done * cost / work).saturating_sub(b.goods[Cargo::Stone as usize]));
        b.goods[Cargo::Stone as usize] += put;
        b.stone_pile = b.stone_pile.saturating_add((got - put) as u8);
        self.tally(Cargo::Stone, put, 0);
    }

    /// Fells the trees and mines the stones still at building `i` as it is
    /// finished, upgraded or joined to another: those its builders could not
    /// get to, or of one put up whole - each whole, its wood and stone kept.
    /// (The trees of a pen or a mine's horse gin are left to its own people:
    /// `clearing_yard`.)
    pub(crate) fn clear_rest(&mut self, i: u16) {
        let Some(b) = self.buildings.get(i as usize).and_then(|b| b.as_ref()) else { return };
        let mut ground = Vec::new();
        b.ground(false, |x, y| ground.push((x, y)));
        let mut wood = 0;
        for (x, y) in ground {
            if self.world.inside(x, y) && self.world.canopy[self.world.idx(x as usize, y as usize)] != 0 {
                wood += self.fell(x as f32 + 0.5, y as f32 + 0.5) as u32;
                // (A wisp of canopy no crown was found for goes all the same.)
                let j = self.world.idx(x as usize, y as usize);
                self.world.canopy[j] = 0;
            }
        }
        // (Nothing is left at a tent: no hauler goes out to a camp for it.)
        if !self.buildings[i as usize].as_ref().is_some_and(|b| matches!(b.kind(), Kind::Tent | Kind::CampFire)) {
            self.site_wood(i, wood);
            self.clear_stones(i);
        }
    }

    /// Mines every loose stone on building `i`'s ground.
    fn clear_stones(&mut self, i: u16) {
        let Some(b) = self.buildings.get(i as usize).and_then(|b| b.as_ref()) else { return };
        let w = &self.world;
        let mut stones = Vec::new();
        b.ground(true, |x, y| {
            if w.inside(x, y) && w.cover[w.idx(x as usize, y as usize)] == C_STONES {
                stones.push((x as f32 + 0.5, y as f32 + 0.5));
            }
        });
        for at in stones {
            self.mine_at(i, at);
        }
    }

    /// A cottage with its garden on whichever side - behind it, or to its
    /// left or right - has most free ground that grows (a little chance
    /// mixed in, so a row does not all match; behind, on a tie).
    /// (Behind it whenever most of the ground there grows, or a home stands
    /// within a block's depth: a side garden takes the next plot of the row
    /// - the owner's blocks, 2026-11-23.)
    fn garden_side(&self, pose: Pose) -> Pose {
        let near = self.buildings.iter().flatten().any(|b| b.kind().is_home() && (b.pose.x - pose.x).powi(2) + (b.pose.y - pose.y).powi(2) < 46.0 * 46.0);
        let w = &self.world;
        let (mut all, mut grows) = (0u32, 0u32);
        Pose { span: 0, ..pose }.garden(|x, y| {
            all += 1;
            if w.inside(x, y) {
                let i = w.idx(x as usize, y as usize);
                grows += (w.cover[i] == C_NONE && fertility(w.ground[i]) > 0 && !is_road(w.ground[i], w.wear[i])) as u32;
            }
        });
        if near || grows * 2 >= all {
            return Pose { span: 0, ..pose };
        }
        let free = |side: u8| {
            let mut n = 0u32;
            Pose { span: side, ..pose }.garden(|x, y| {
                if w.inside(x, y) {
                    let i = w.idx(x as usize, y as usize);
                    n += (w.cover[i] == C_NONE && fertility(w.ground[i]) > 0 && !is_road(w.ground[i], w.wear[i])) as u32;
                }
            });
            n + hash2(pose.x as u32, pose.y as u32, 67 + side as u32) % 20
        };
        let side = [0u8, 1, 2].into_iter().max_by_key(|&s| (free(s), s == 0)).unwrap_or(0);
        Pose { span: side, ..pose }
    }

    /// The layout a building is to have, for those that have several (a
    /// brewery's vats, a dock's smokehouse): the one that fits, with the
    /// least in the way under and about its parts beyond the main one (trees,
    /// roads, water, other buildings' yards) - and among those as good, one
    /// by chance. A farm has one since 2026-11-25 (`FARM_LAYOUT`).
    pub fn fit_layout(&self, pose: Pose) -> Pose {
        // (A farm stands one way only: `FARM_LAYOUT`.)
        if pose.kind == Kind::Farm {
            return Pose { span: building::FARM_LAYOUT, ..pose };
        }
        let n = pose.kind.layouts();
        if n <= 1 {
            return pose;
        }
        let w = &self.world;
        (0..n)
            .map(|k| Pose { span: k, ..pose })
            .max_by_key(|p| {
                let main = p.parts()[0];
                let mut blocked = 0i64;
                p.pixels(3.0, |x, y, u, v| {
                    if main.holds(u, v, 3.0) {
                        return;
                    }
                    let open = w.inside(x, y) && {
                        let i = w.idx(x as usize, y as usize);
                        w.cover[i] == C_NONE && can_build(w.ground[i]) && !is_road(w.ground[i], w.wear[i])
                    };
                    blocked += !open as i64;
                });
                let fits = self.check_place(p).is_ok();
                (fits, -blocked * 16 + (hash2(pose.x as u32, pose.y as u32, 0x4C + p.span as u32) % 64) as i64)
            })
            .unwrap_or(pose)
    }

    /// A barn and a storage yard, standing at once, in the back corners of
    /// the town hall's cross, against its wings - or as near there as there
    /// is room (two yards until 2026-11-29, when the hall kept the food).
    fn found_hall_stores(&mut self, hall: u16) {
        let Some(pose) = self.buildings[hall as usize].as_ref().map(|b| b.pose) else { return };
        // (The barn, longer than the yard, as tight against the wing as it
        // goes: it reaches 48 px out to the side and 34 back. It faces away
        // from the hall, its door and crates on the open ground behind.)
        const BARN_SPOTS: [(f32, f32); 7] = [(29.5, -23.5), (29.5, -24.5), (29.5, -26.5), (30.5, -24.5), (30.5, -28.5), (33.5, -24.5), (33.5, -28.5)];
        const YARD_SPOTS: [(f32, f32); 9] = [(23.5, -21.5), (23.5, -24.5), (23.5, -28.5), (26.5, -21.5), (26.5, -24.5), (26.5, -28.5), (30.5, -21.5), (30.5, -24.5), (30.5, -28.5)];
        for (side, kind, spots, (dx, dy)) in [(-1.0, Kind::Warehouse, &BARN_SPOTS[..], (-pose.dx, -pose.dy)), (1.0, Kind::StorageYard, &YARD_SPOTS[..], (pose.dx, pose.dy))] {
            for &(out, v) in spots {
                let (x, y) = pose.world(side * out, v);
                let store = Pose { mirror: false, span: 0, kind, x: x.floor() + 0.5, y: y.floor() + 0.5, dx, dy };
                if self.place_built(store).is_ok() {
                    break;
                }
            }
        }
    }

    /// Puts up to `n` of a good into the stores nearest `from` that take it,
    /// and says how much went in.
    pub fn put_near(&mut self, from: u16, cargo: Cargo, n: u32) -> u32 {
        let Some(at) = self.buildings[from as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return 0 };
        let mut stores: Vec<(f32, u16)> = (0..self.buildings.len())
            .filter(|&i| self.buildings[i].as_ref().is_some_and(|b| b.kind().is_store() && (b.built || i == from as usize) && b.kind().store_room(cargo as usize) > 0))
            .map(|i| {
                let b = self.buildings[i].as_ref().unwrap();
                ((b.pose.x - at.0).hypot(b.pose.y - at.1), i as u16)
            })
            .collect();
        stores.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut put = 0;
        for (_, s) in stores {
            put += self.put(s, cargo, n - put);
            if put == n {
                break;
            }
        }
        put
    }

    /// Places a building already standing (for scripted set-ups and tests).
    /// (Locks do not hold here: a set-up builds what it likes.)
    pub fn place_built(&mut self, pose: Pose) -> Result<u16, &'static str> {
        let pose = if pose.span == 0 { self.fit_layout(pose) } else { pose };
        let idx = self.place_with(pose, None, None)?;
        self.finish(idx);
        // A hall put up whole is not a new start: nobody marks out a first village.
        if pose.kind == Kind::TownHall {
            self.start = false;
        }
        Ok(idx)
    }

    /// A new game's town (the owner, 2026-12-04): the hall stands from the
    /// start, as near the map's start as there is room, with the first
    /// settlers, START_MILITIA of militia and START_BOWMEN bowmen (since
    /// 2026-12-07), and arms for START_KIT more of each in its stores; the
    /// rest is to be explored.
    pub fn found_town(&mut self) -> Option<(f32, f32)> {
        let (sx, sy) = self.world.start();
        let ring = |r: i32| (-r..=r).flat_map(move |j| (-r..=r).map(move |i| (i, j))).filter(move |(i, j)| i.abs().max(j.abs()) == r);
        let hall = (0..40).flat_map(ring).find_map(|(i, j)| {
            let (x, y) = ((sx + i as f32 * 16.0).floor() + 0.5, (sy + j as f32 * 16.0).floor() + 0.5);
            self.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x, y, dx: 0.0, dy: 1.0 }).ok()
        })?;
        self.finish(hall);
        for (arm, n) in [(war::Arm::Militia, START_MILITIA), (war::Arm::Bow, START_BOWMEN)] {
            let Ok(id) = self.hire(hall, n, arm) else { continue };
            self.raise_now(self.companies.len() - 1, false);
            // (The bowmen with a full quiver of wooden arrows.)
            for s in self.soldiers.iter_mut().filter(|s| s.company == id && s.arm.bow()) {
                s.arrows = ARROWS_CARRIED as u8;
            }
        }
        let sheaves = START_KIT * ARROWS_CARRIED / ARROW_SHEAF;
        for (c, n) in [(Cargo::WoodSpears, START_KIT), (Cargo::WoodShields, START_KIT), (Cargo::Bows, START_KIT), (Cargo::WoodArrows, sheaves)] {
            self.put_whole(hall, c, n);
        }
        self.explored = vec![0; self.world.size.div_ceil(SIGHT_CELL).pow(2)];
        self.explore();
        self.buildings[hall as usize].as_ref().map(|b| (b.pose.x, b.pose.y))
    }

    /// Turns a site into a working building and sends its builders on their way.
    pub fn finish(&mut self, idx: u16) {
        // A store's site becomes a store: the wood and stone left over from
        // its building are counted in the stock from now on.
        if self.hall != Some(idx)
            && let Some(b) = self.buildings[idx as usize].as_ref().filter(|b| !b.built && b.kind().is_store())
        {
            let left = b.goods;
            for c in Cargo::ALL {
                *self.stock_mut(c) += left[c as usize];
            }
        }
        let Some(b) = self.buildings[idx as usize].as_mut() else { return };
        b.built = true;
        b.broken = false;
        // (Listed with its kind from now on: `built_of`.)
        if let Some(list) = self.kinds.get_mut(b.kind() as usize).filter(|l| !l.contains(&idx)) {
            list.push(idx);
        }
        if b.kind().is_store() && !self.roomy.contains(&idx) {
            self.roomy.push(idx);
        }
        b.trees = false;
        self.clear_rest(idx);
        let Some(b) = self.buildings[idx as usize].as_mut() else { return };
        b.progress = b.pose.build_work();
        b.builders = 0;
        b.since = self.clock.day();
        let (pose, style, kind) = (b.pose, b.style, b.kind());
        match b.line.as_deref() {
            Some(p) => p.stamp(&mut self.world, 1.0),
            None => pose.stamp(&mut self.world, style, 1.0, 0),
        }
        // A new fire is lit at once if there is wood for it, and a baker's
        // oven, a smith's forge or a camp's cooking fire is never let go cold.
        if (kind == Kind::FirePit && self.wood > 0) || matches!(kind, Kind::Bakery | Kind::Smithy | Kind::FieldCamp) {
            b.heat = 255;
            pose.set_heat(&mut self.world, 255);
        }
        // A new garrison's companies meet at the spawn point, if one is set
        // (one copied where the other's do: `Building::set_as`).
        if war::is_garrison(kind)
            && let Some(b) = self.buildings[idx as usize].as_mut()
        {
            b.rally = b.rally.or(self.spawn_point);
        }
        // A finished bridge opens the way across.
        if kind == Kind::Bridge {
            self.rebuild_nav_around(&pose);
        }
        // A fishery's deck is laid along the water's edge.
        if kind == Kind::Dock {
            let deck = pose.shore_deck(&self.world);
            self.stamp_deck(&deck, true);
            if let Some(b) = self.buildings[idx as usize].as_mut() {
                b.deck = deck;
            }
        }
        self.sites.retain(|&s| s != idx);
        self.starred.retain(|&s| s != idx);
        for n in self.npcs.iter_mut() {
            if n.site == idx {
                n.site = NONE;
                if matches!(n.state, State::Build | State::ToBuild) {
                    n.state = State::Wait;
                    n.timer = 0;
                    n.path.clear();
                }
            }
            // A new fire may be closer: let everyone choose again.
            if kind == Kind::FirePit {
                n.pit = NONE;
            }
        }
    }

    /// The age a grown newcomer or settler arrives at, and how long they will live.
    fn grown(&mut self) -> (i32, i32) {
        let born = self.clock.day() as i32 - (CHILD_DAYS + 2 + self.rng.below(2 * YEAR_DAYS) as i32);
        (born, born + (LIFE_DAYS.0 + self.rng.below(LIFE_DAYS.1 - LIFE_DAYS.0)) as i32)
    }

    /// Adds grown villagers standing at the town hall door.
    pub fn add_settlers(&mut self, count: u32) {
        let Some(Some(hall)) = self.hall.map(|h| self.buildings[h as usize].as_ref()) else { return };
        let (door, at) = (hall.door_px(), self.hall.unwrap_or(NONE));
        for k in 0..count {
            let (born, dies) = self.grown();
            let mut n = Npc::new(self.next_id, door.0 + (k % 3) as f32 - 1.0, door.1 + (k / 3 % 3) as f32 - 1.0, born, dies);
            n.at = at;
            // (Newcomers come in clothes good for a while yet.)
            n.worn_out = self.clock.day() as i32 + CLOTHES_DAYS;
            self.next_id += 1;
            self.npcs.push(n);
        }
    }

    pub fn bulldoze(&mut self, x: f32, y: f32) -> Result<(), &'static str> {
        let idx = self.building_at(x, y).ok_or("NOTHING TO REMOVE HERE")?;
        self.demolish(idx)
    }

    /// Removes a building by its index, and everything that leans on it.
    pub(super) fn demolish(&mut self, idx: u16) -> Result<(), &'static str> {
        self.pull_down(idx, true)
    }

    /// The player pulls a building down (the owner, 2026-12-01): what it was
    /// built of comes back - SALVAGE_QUARTERS quarters of each good, rounded;
    /// of a site, of what was built in so far - and every good it held whole:
    /// a store's, what it made and what it works with, a site's materials
    /// not yet built in, logs felled on it. All of it is set down in a stack
    /// at its middle (`Kind::Stack`, `stack_at`), for the haulers to carry
    /// off; nothing goes into a store by itself.
    pub fn salvage(&mut self, idx: u16) -> Result<(), &'static str> {
        if Some(idx) == self.hall {
            return Err("THE TOWN HALL STAYS");
        }
        let Some(b) = self.buildings.get(idx as usize).and_then(|b| b.as_ref()) else { return Err("NOTHING TO REMOVE HERE") };
        if b.kind() == Kind::Stack {
            return Err("NOTHING TO REMOVE HERE");
        }
        let mut goods = [0u32; GOODS];
        // What it was built of: three quarters, rounded.
        let work = b.pose.build_work().max(1);
        let done = if b.built { work } else { b.progress.min(work) };
        for (c, cost) in b.pose.build_costs() {
            goods[c as usize] += (cost * done / work * SALVAGE_QUARTERS + 2) / 4;
        }
        // What it held, whole.
        for c in Cargo::ALL {
            goods[c as usize] += b.goods[c as usize];
        }
        // What is on its bench: its batch's goods - or, with nothing to make
        // just now, what is brought to it all the same (a house's firewood, a
        // charcoal kiln's wood before it is lit, a workshop's between orders:
        // lost till 2026-12-05).
        let bench = match b.kind() {
            _ if !b.built => None,
            k if k.is_home() => Some(Cargo::Wood),
            Kind::CharcoalBurner => (b.kiln == 0).then_some(Cargo::Wood),
            Kind::Carpenter | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright => Some(Cargo::Wood),
            k => self.recipe_of(idx).or(npc::recipe(k)).map(|r| r.0),
        };
        if let Some(from) = bench {
            goods[from as usize] += b.input as u32;
        }
        if let Some(c) = output_of(b).filter(|_| b.stored > 0) {
            goods[c as usize] += b.stored as u32;
        }
        for (c, n) in YARD_GOODS.into_iter().zip(b.yard) {
            goods[c as usize] += n as u32;
        }
        goods[Cargo::Wood as usize] += b.felled as u32;
        goods[Cargo::Stone as usize] += b.stone_pile as u32;
        for (&(c, _), &n) in b.pose.upgrade_cost().iter().zip(b.up_goods.iter()).filter(|_| b.kind().upgradable()) {
            goods[c as usize] += n as u32;
        }
        // (Where it lay: its middle, on dry ground - else by its door.)
        let at = (b.pose.x, b.pose.y);
        let i = self.world.idx((at.0 as usize).min(self.world.size - 1), (at.1 as usize).min(self.world.size - 1));
        let at = if is_water(self.world.ground[i]) { let d = b.door_px(); (d.0, d.1) } else { at };
        // A store's goods leave the stock for the stack (`pull_down` would
        // put them into the other stores); nothing else it held was counted.
        let store = b.kind().is_store() && b.built;
        let held = match self.buildings.get_mut(idx as usize) {
            Some(Some(b)) => {
                (b.input, b.stored, b.yard, b.felled, b.stone_pile) = (0, 0, [0; 5], 0, 0);
                std::mem::replace(&mut b.goods, [0; GOODS])
            }
            _ => [0; GOODS],
        };
        if store {
            for c in Cargo::ALL {
                *self.stock_mut(c) -= held[c as usize];
            }
        }
        self.pull_down(idx, true)?;
        self.stack_at(at, &goods);
        Ok(())
    }

    /// Sets `goods` down in a stack at `at`: into one already lying within
    /// STACK_MERGE, else a new one.
    pub(crate) fn stack_at(&mut self, at: (f32, f32), goods: &[u32; GOODS]) {
        if goods.iter().all(|&n| n == 0) {
            return;
        }
        let near = (0..self.buildings.len()).find(|&i| self.buildings[i].as_ref().is_some_and(|b| b.kind() == Kind::Stack && (b.pose.x - at.0).hypot(b.pose.y - at.1) < STACK_MERGE));
        let idx = match near {
            Some(i) => i as u16,
            None => {
                let pose = Pose { mirror: false, span: 0, kind: Kind::Stack, x: at.0, y: at.1, dx: 0.0, dy: 1.0 };
                let Ok(i) = self.place_with(pose, Some((at.0 as u16, at.1 as u16)), None) else { return };
                self.finish(i);
                i
            }
        };
        if let Some(Some(b)) = self.buildings.get_mut(idx as usize) {
            for c in 0..GOODS {
                b.goods[c] += goods[c];
            }
        }
    }

    /// After a building at `gone` is lifted off the map: each building near
    /// it stamped again - a site at its progress - where it has lost any of
    /// its own pixels (the old one's yard cleared from under it), and each
    /// finished one's loose things laid again on what ground is free.
    fn restamp_round(&mut self, gone: &Pose) {
        let d = gone.reach_all() + 48.0;
        let near: Vec<usize> = (0..self.buildings.len()).filter(|&i| self.buildings[i].as_ref().is_some_and(|b| b.line.is_none() && b.kind() != Kind::Stack && (b.pose.x - gone.x).abs() <= d + b.pose.reach_all() && (b.pose.y - gone.y).abs() <= d + b.pose.reach_all())).collect();
        for i in near {
            let Some(b) = self.buildings[i].as_ref() else { continue };
            let mut holed = false;
            b.pose.pixels(0.0, |x, y, _, _| holed |= self.world.inside(x, y) && self.world.cover[self.world.idx(x as usize, y as usize)] < C_BUILDING && gone.contains(x as f32 + 0.5, y as f32 + 0.5, 4.0));
            let (pose, style, slots, built) = (b.pose, b.style, b.slots(), b.built);
            let work = pose.build_work().max(1);
            let progress = if built { 1.0 } else { b.progress.min(work) as f32 / work as f32 };
            if holed {
                pose.stamp(&mut self.world, style, progress, slots);
            } else if built {
                pose.stamp_dressing(&mut self.world);
            }
        }
    }

    /// Is a stack of goods still lying on site `site` (`Kind::Stack`)? Its
    /// builders wait till the haulers have carried it off.
    pub(crate) fn stacked(&self, site: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(site as usize) else { return false };
        self.stacks.iter().any(|&s| self.buildings[s as usize].as_ref().is_some_and(|k| b.pose.contains(k.pose.x, k.pose.y, STACK_R)))
    }

    /// `demolish`; not `whole`, a building of a kind the game has no more
    /// (`after_load`) is only taken away: its ground left as it is, nothing
    /// it held taken from the stock - its kind, read as the first, is not
    /// what it was.
    fn pull_down(&mut self, idx: u16, whole: bool) -> Result<(), &'static str> {
        if Some(idx) == self.hall && whole {
            return Err("THE TOWN HALL STAYS");
        }
        let Some(mut b) = self.buildings[idx as usize].take() else { return Ok(()) };
        // A wall's section gone takes the ramparts set on it along (below).
        let mut orphans: Vec<u16> = Vec::new();
        for l in self.lines.iter_mut().flatten() {
            // (Ramparts: their stair is the wall's no more.)
            if let Some(k) = l.ramparts.iter().position(|r| r.0 == idx) {
                let (_, st) = l.ramparts.remove(k);
                l.stairs.retain(|&s| s != st);
                l.flights.retain(|f| f.0 != st);
            }
            if let Some(p) = b.line.as_deref().filter(|_| b.kind().wall_line() && l.sections.contains(&idx)) {
                // (Those whose middle or whose head is on it.)
                orphans.extend(l.ramparts.iter().filter(|r| {
                    [r.1, l.head(r.1)].into_iter().any(|s| {
                        let at = wall::at_s(&l.samples, s);
                        (-1..=1).any(|dy| (-1..=1).any(|dx| p.holds(at.x as i32 + dx, at.y as i32 + dy)))
                    })
                }).map(|r| r.0));
            }
            l.sections.retain(|&i| i != idx);
            l.towers.retain(|&i| i != idx);
            if let Some(k) = l.gates.iter().position(|&i| i == idx) {
                l.gates.remove(k);
                l.gate_s.remove(k);
            }
        }
        // What a store held goes to the other stores - over their room, if
        // need be (`put_whole`): pulled down by the player, or a camp
        // struck, nothing it held is gone (the owner, 2026-11-24; till
        // then it went with it). Burnt down or smashed by the dead it is
        // lost with the building, and counted as used. (A store's site holds only what it is built of,
        // never counted in the stock.)
        if whole && b.kind().is_store() && (b.built || self.hall == Some(idx)) {
            let lost = b.burning > 0 || b.progress == 0;
            let hall = self.hall.unwrap_or(NONE);
            for c in Cargo::ALL {
                let n = b.goods[c as usize];
                *self.stock_mut(c) -= n;
                if n > 0 && lost {
                    self.tally(c, 0, n);
                } else if n > 0 {
                    self.put_whole(hall, c, n);
                }
            }
        }
        if let Some(sweep) = b.sweep.as_mut().filter(|_| whole) {
            sweep.unfence(&mut self.world);
            b.pose.set_hives(&mut self.world, false);
        }
        self.fields[idx as usize] = None;
        self.sites.retain(|&s| s != idx);
        self.starred.retain(|&s| s != idx);
        self.garrison_gone(idx, b.kind().gun());
        // A camp's tent, fire or kitchen gone - torn down by the dead - is its
        // camp's no more, to be pitched again: its number goes to the next
        // building put up (till 2026-12-05 a house so put up was taken for
        // a company's kitchen tent).
        for p in self.war_camps.iter_mut().flat_map(|k| k.pieces.iter_mut()).filter(|p| p.built == Some(idx)) {
            p.built = None;
        }
        // Its horses are led off to wherever else they are kept.
        if whole && b.built {
            self.horses = self.horses.saturating_sub(b.horses as u32);
            for _ in 0..b.horses {
                self.stable_horse(b.door_px());
            }
        }
        // (A site nobody has worked on leaves the ground as it was.)
        let untouched = !b.built && b.progress == 0 && b.felled == 0;
        if whole {
            match b.line.as_deref() {
                Some(p) => p.unstamp(&mut self.world),
                None => b.pose.unstamp_as(&mut self.world, !untouched),
            }
            // Its loose things may have lain under a neighbour built over
            // them, and its own body over a neighbour's (`clutter_round`):
            // the neighbour stamped again where its pixels were cleared, and
            // a neighbour's things laid again on the ground let go.
            if b.line.is_none() {
                self.restamp_round(&b.pose);
            }
            // (A turret where the wall sat on another, its own stones gone.)
            if let Some(p) = b.line.as_deref().filter(|_| b.kind().wall_line()) {
                self.lower_turrets(p.line);
            }
            self.stamp_deck(&b.deck, false);
            self.rebuild_nav_around(&b.pose);
        }
        for n in self.npcs.iter_mut() {
            let walking_there = n.dest == idx && !matches!(n.state, State::Home | State::Work | State::Loiter | State::Wait);
            if n.home == idx {
                n.home = NONE;
            }
            if n.job == idx {
                (n.job, n.temp) = (NONE, false);
                // Nobody is left out on a pier that is gone: whoever stands
                // on water now is set ashore (the only way back there is).
                let i = self.world.idx((n.x as usize).min(self.world.size - 1), (n.y as usize).min(self.world.size - 1));
                if n.state == State::Work && is_water(self.world.ground[i]) {
                    (n.x, n.y) = b.door_px();
                }
            }
            if n.stroll == idx {
                n.stroll = NONE;
            }
            if n.pit == idx {
                n.pit = NONE;
            }
            if n.site == idx {
                n.site = NONE;
            }
            if n.at == idx || walking_there || (matches!(n.state, State::Home | State::Porch | State::Play) && n.home == NONE) {
                n.at = NONE;
                n.state = State::Wait;
                n.timer = 0;
                n.path.clear();
            }
        }
        for r in orphans {
            let _ = self.pull_down(r, whole);
        }
        Ok(())
    }

    /// A save loaded (`save::decode`), perhaps another build's: the
    /// buildings whose kind this build has no more taken away (`lost`: for
    /// each building read, in order, whether it was one); and, the map made
    /// anew from its seed by a newer map maker (`map_changed`), those that no
    /// longer fit it pulled down and the rest laid on it again. Then what
    /// this build keeps whole made whole: the work order holds every trade
    /// once, the searches one for each kind. How many buildings went.
    pub fn after_load(&mut self, lost: &[bool], map_changed: bool) -> usize {
        let gone = self.after_load_first(lost, map_changed);
        // (Once what was lost is down and the map's buildings are back.)
        self.raise_join_turrets();
        gone
    }

    fn after_load_first(&mut self, lost: &[bool], map_changed: bool) -> usize {
        let present: Vec<u16> = (0..self.buildings.len() as u16).filter(|&i| self.buildings[i as usize].is_some()).collect();
        let mut gone = 0;
        for (&i, _) in present.iter().zip(lost).filter(|&(_, &l)| l) {
            gone += self.pull_down(i, false).is_ok() as usize;
        }
        if map_changed {
            for &i in &present {
                let Some(b) = self.buildings[i as usize].as_ref() else { continue };
                let (pose, style, built) = (b.pose, b.style, b.built);
                let fits = b.line.is_some() || pose.can_place(&self.world, &[]).is_ok();
                if !fits && self.hall != Some(i) {
                    gone += self.demolish(i).is_ok() as usize;
                    continue;
                }
                let finished = if built { 1.0 } else { 0.0 };
                match b.line.as_deref() {
                    Some(p) => p.stamp(&mut self.world, finished),
                    None => pose.stamp(&mut self.world, style, finished, 0),
                }
                // (The map's trees are back where they were felled.)
                if built {
                    let w = &mut self.world;
                    b.ground(false, |x, y| {
                        if w.inside(x, y) {
                            let j = w.idx(x as usize, y as usize);
                            w.canopy[j] = 0;
                        }
                    });
                }
                let deck = b.deck.clone();
                self.stamp_deck(&deck, true);
            }
            self.nav = nav::Nav::new(&self.world);
        }
        // A crystal mine dug as a mine till 2026-12-02, and is a workshop
        // since: the barrels in its store are what it works on, the units
        // dug toward its batch the batch begun (its horses are led away:
        // `lead_horses`).
        let mut powder = 0;
        for b in self.buildings.iter_mut().flatten().filter(|b| b.kind() == Kind::CrystalMine && (b.dug > 0 || b.goods[Cargo::Powder as usize] > 0)) {
            let barrels = std::mem::take(&mut b.goods[Cargo::Powder as usize]);
            b.input = (b.input as u32 + barrels).min(u8::MAX as u32) as u8;
            powder += barrels;
            b.dig = ((b.dug as f32 + b.dig) / MINE_BATCH as f32).min(0.99);
            b.dug = 0;
        }
        self.tally(Cargo::Powder, 0, powder);
        // A brewery kept one heap till 2026-12-03: potatoes, say.
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.kind() == Kind::Brewery) {
            b.goods[Cargo::Potatoes as usize] += std::mem::take(&mut b.input) as u32;
        }
        // A farm of a crop gone (hops or barley, before 2026-12-02) sows
        // wheat.
        for b in self.buildings.iter_mut().flatten() {
            if let Some(s) = b.sweep.as_mut().filter(|s| (CROPS as u8..CATTLE).contains(&s.crop)) {
                s.crop = WHEAT;
            }
        }
        // A gatehouse a fire shut before 2026-11-24 (its passage charred:
        // `burn`) stands open again.
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(|b| b.built && b.burning == 0 && b.kind() == Kind::Gate) else { continue };
            let pose = b.pose;
            b.restamp(&mut self.world);
            self.rebuild_nav_around(&pose);
        }
        // Loose stones at a building, or on a site not marked as having any
        // (before 2026-12-04).
        for &i in &present {
            if self.buildings[i as usize].as_ref().is_some_and(|b| b.built && !matches!(b.kind(), Kind::Tent | Kind::CampFire)) {
                self.clear_stones(i);
            } else if self.to_clear(i, (0.0, 0.0)).is_some() && let Some(b) = self.buildings[i as usize].as_mut().filter(|b| !b.built && b.progress == 0) {
                b.trees = true;
            }
        }
        // Saplings not marked as growing (before 2026-12-04).
        for &(x, y, _) in &self.saplings {
            if let Some((cell, t)) = self.world.rooted(x, y) {
                self.world.set_tree(cell, Some(Tree { fall: 1, ..t }));
            }
        }
        let mut seen = [false; building::KINDS];
        self.order.retain(|&k| TRADES.contains(&k) && !std::mem::replace(&mut seen[k as usize], true));
        for (k, &trade) in TRADES.iter().enumerate() {
            if !self.order.contains(&trade) {
                self.order.insert(k.min(self.order.len()), trade);
            }
        }
        self.sought.resize(building::KINDS, (0, 0));
        self.kinds_ready = false;
        gone
    }

    /// The wall's or moat's line building `i` is a section or a gatehouse
    /// of, if any (`line_of` knows a section only).
    pub fn line_with(&self, i: u16) -> Option<usize> {
        self.lines.iter().position(|l| l.as_ref().is_some_and(|l| l.sections.iter().chain(&l.gates).any(|&j| j == i)))
    }

    pub fn building_at(&self, x: f32, y: f32) -> Option<u16> {
        // (A wall's or moat's section by its own pixels, near the point.)
        let hit = |b: &Building| match b.line.as_deref() {
            Some(p) => (-1..=1).any(|dy| (-1..=1).any(|dx| p.holds(x as i32 + dx, y as i32 + dy))),
            None => b.pose.contains(x, y, 1.0),
        };
        self.buildings.iter().position(|b| b.as_ref().is_some_and(hit)).map(|i| i as u16)
    }

    /// Villagers in the village with no home.
    pub fn homeless(&self) -> usize {
        self.npcs.iter().filter(|n| n.home == NONE && !n.on_the_way() && !n.guest).count()
    }

    /// Travellers resting in the village or on the road through it.
    pub fn guests(&self) -> usize {
        self.npcs.iter().filter(|n| n.guest).count()
    }

    /// Villagers: everyone but the travellers passing through.
    pub fn villagers(&self) -> usize {
        self.npcs.len() - self.guests()
    }

    /// The town's people, its soldiers among them: one who joins the army
    /// is not lost (the owner, 2026-11-26: "a 0 sum change in reality").
    pub fn people(&self) -> usize {
        self.villagers() + self.soldiers.len()
    }

    /// The grown-ups in the town, its soldiers among them.
    pub fn adults(&self) -> usize {
        self.census().adults + self.soldiers.len()
    }

    /// Those with a workplace that has nothing for them to do just now,
    /// whatever the hour (the owner, 2026-12-03). (Guards, haulers, masons
    /// and charcoal burners: never.)
    pub fn workless(&self) -> usize {
        let day = self.clock.day();
        let idle = |i: usize, b: &Building| b.workers > 0 && !matches!(b.kind(), Kind::TownHall | Kind::Logistics | Kind::Mason | Kind::CharcoalBurner) && !self.has_work(i as u16);
        let idle: Vec<bool> = self.buildings.iter().enumerate().map(|(i, b)| b.as_ref().is_some_and(|b| idle(i, b))).collect();
        self.npcs.iter().filter(|n| !n.guest && n.adult(day) && !n.on_the_way() && idle.get(n.job as usize) == Some(&true)).count()
    }

    /// Newcomers still on the road in.
    pub fn arriving(&self) -> usize {
        self.npcs.iter().filter(|n| n.on_the_way() && !n.guest).count()
    }

    pub fn children(&self) -> usize {
        let day = self.clock.day();
        self.npcs.iter().filter(|n| !n.adult(day)).count()
    }

    /// Who does what: grown villagers by the kind of place they work at (by
    /// `Kind as usize`), the free hands - and how many of those are building
    /// or carrying right now - and the children.
    pub fn census(&self) -> Census {
        let day = self.clock.day();
        let mut c = Census::default();
        for b in self.buildings.iter().flatten().filter(|b| b.built) {
            c.places[b.kind() as usize] += b.jobs() as usize;
        }
        for n in self.npcs.iter().filter(|n| !n.guest) {
            if !n.adult(day) {
                c.children += 1;
                continue;
            }
            let job = self.buildings.get(n.job as usize).and_then(|b| b.as_ref());
            if let Some(b) = job {
                c.by_job[b.kind() as usize] += 1;
            }
            if n.on_the_way() {
                continue;
            }
            c.adults += 1;
            if job.is_none() || n.temp {
                c.free += 1;
                c.building += matches!(n.state, State::Build | State::ToBuild) as usize;
                c.carrying += (n.state == State::ToFetch || (n.state == State::ToStore && n.carry > 0)) as usize;
            }
        }
        c
    }

    /// How many guards the town keeps: none since 2026-12-09 (the owner:
    /// "drop guards, they are not needed in the current game"; one for every
    /// 25 people, one to twelve, till then). Those of an older save go back
    /// to ordinary work (`pay_guards`).
    pub fn guards_wanted(&self) -> u8 {
        0
    }

    /// Guards cost nothing; but if the town keeps fewer now, the last hired
    /// go back to ordinary work.
    fn pay_guards(&mut self) {
        let Some(hall) = self.hall else { return };
        let Some(Some(b)) = self.buildings.get(hall as usize) else { return };
        let guards = b.workers as u32;
        let mut extra = guards.saturating_sub(self.guards_wanted() as u32);
        for n in self.npcs.iter_mut().rev().filter(|n| n.job == hall) {
            if extra == 0 {
                break;
            }
            n.job = NONE;
            extra -= 1;
            if let Some(Some(b)) = self.buildings.get_mut(hall as usize) {
                b.workers -= 1;
            }
        }
    }

    /// Finished houses, and the beds in them still free for grown villagers
    /// (two to a house; the other beds are for their children).
    pub fn housing(&self) -> (usize, usize) {
        let adults = self.adults_by_home();
        let homes = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| b.built && b.kind().is_home()).map(|b| (i, b.kind().beds().1)));
        homes.fold((0, 0), |(count, free), (i, grown)| (count + 1, free + grown.saturating_sub(adults[i]) as usize))
    }

    /// How many grown villagers live in each building (by building index).
    pub fn adults_by_home(&self) -> Vec<u8> {
        let day = self.clock.day();
        let mut adults = vec![0u8; self.buildings.len()];
        for n in self.npcs.iter().filter(|n| n.home != NONE && n.adult(day)) {
            adults[n.home as usize] += 1;
        }
        adults
    }

    fn hall_built(&self) -> bool {
        self.hall.is_some_and(|h| self.buildings[h as usize].as_ref().is_some_and(|b| b.built))
    }

    /// Digest of everything that matters, for the determinism test.
    pub fn checksum(&self) -> u64 {
        let mut h = self.world.checksum() ^ self.rng.state() ^ self.npcs.len() as u64;
        for cargo in Cargo::ALL {
            h = (h ^ self.stock(cargo) as u64).wrapping_mul(0x0100_0000_01B3);
        }
        for n in &self.npcs {
            h = (h ^ n.x.to_bits() as u64 ^ ((n.y.to_bits() as u64) << 32)).wrapping_mul(0x0100_0000_01B3);
        }
        h
    }

    /// Lays a fishery's deck on the water, or lifts it, and opens or closes
    /// the way along it.
    fn stamp_deck(&mut self, deck: &[(u16, u16, u8)], lay: bool) {
        if deck.is_empty() {
            return;
        }
        for &(x, y, cover) in deck {
            let i = self.world.idx(x as usize, y as usize);
            // (Lifted only where it still lies.)
            if lay || self.world.cover[i] == cover {
                self.world.cover[i] = if lay { cover } else { C_NONE };
                self.world.touch(x as usize, y as usize);
            }
        }
        let (x0, x1) = deck.iter().fold((u16::MAX, 0), |(a, b), p| (a.min(p.0), b.max(p.0)));
        let (y0, y1) = deck.iter().fold((u16::MAX, 0), |(a, b), p| (a.min(p.1), b.max(p.1)));
        self.nav.rebuild_rect(&self.world, x0 as i32 - 4, y0 as i32 - 4, x1 as i32 + 4, y1 as i32 + 4);
        self.nav_dirty = true;
    }

    fn rebuild_nav_around(&mut self, pose: &Pose) {
        let r = pose.reach_all() as i32 + 8;
        let (x, y) = (pose.x as i32, pose.y as i32);
        self.nav.rebuild_rect(&self.world, x - r, y - r, x + r, y + r);
        // Fields whose window covers this spot are now out of date.
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.kind().is_hub()) else { continue };
            let reach = ((b.kind().field_radius() + 8) * CELL) as f32;
            if (b.pose.x - pose.x).abs() < reach && (b.pose.y - pose.y).abs() < reach {
                self.hub_dirty[i] = true;
            }
        }
        self.nav_dirty = true;
    }

    fn hub_goal(&self, idx: usize) -> ((usize, usize), usize, u32) {
        let b = self.buildings[idx].as_ref().expect("hub exists");
        ((b.door.0 as usize / CELL, b.door.1 as usize / CELL), b.kind().field_radius(), b.serial)
    }

    fn hub_field(&self, idx: usize) -> Field {
        let (goal, radius, _) = self.hub_goal(idx);
        build_field(&self.nav.cost, self.nav.n, goal, Some(radius))
    }

    /// Refreshes costs from the world and starts rebuilding fields in the background.
    fn start_refresh(&mut self) {
        self.nav.refresh(&mut self.world);
        self.nav_dirty = false;
        self.next_refresh = self.clock.tick + NAV_REFRESH_TICKS;
        let hubs: Vec<usize> =
            self.buildings.iter().enumerate().filter(|(_, b)| b.as_ref().is_some_and(|b| b.kind().is_hub())).map(|(i, _)| i).collect();
        if hubs.is_empty() {
            return;
        }
        // The hall every round, then hubs known to be stale, then the rest in
        // turn. Wide fields are costly, so only a few of those per round.
        let mut chosen: Vec<usize> = Vec::new();
        let mut wide = 0;
        chosen.extend(self.hall.map(|h| h as usize));
        let stale = hubs.iter().filter(|&&i| self.hub_dirty[i]);
        let in_turn = (0..hubs.len()).map(|k| &hubs[(self.round_robin + k) % hubs.len()]);
        let mut taken_in_turn = 0;
        for (turn, &i) in stale.map(|i| (false, i)).chain(in_turn.map(|i| (true, i))) {
            // (Those only worn by feet since, a few a round: the roads pull
            // traffic a little later, which nobody sees.)
            if chosen.len() > HUB_FIELDS_PER_ROUND || (turn && taken_in_turn >= HUB_FIELDS_IN_TURN) {
                break;
            }
            taken_in_turn += turn as usize;
            let is_wide = self.buildings[i].as_ref().is_some_and(|b| b.kind().field_radius() > HUB_RADIUS);
            if chosen.contains(&i) || (is_wide && wide >= 4) {
                continue;
            }
            wide += is_wide as usize;
            chosen.push(i);
        }
        self.round_robin = (self.round_robin + taken_in_turn) % hubs.len();

        let snapshot = Arc::new(self.nav.cost.clone());
        let (tx, rx) = channel();
        for &i in &chosen {
            self.hub_dirty[i] = false;
            let (goal, radius, serial) = self.hub_goal(i);
            let (snapshot, tx, n) = (snapshot.clone(), tx.clone(), self.nav.n);
            field_in_background(snapshot, n, goal, Some(radius), move |field| {
                let _ = tx.send((i, serial, field));
            });
        }
        self.refresh = Some(Refresh { install_at: self.clock.tick + NAV_INSTALL_DELAY, rx, jobs: chosen.len(), got: 0 });
    }

    /// Starts rebuilding the town hall's map-wide field. It is large, so it
    /// runs on its own slow schedule.
    fn start_far_refresh(&mut self) {
        self.next_far = self.clock.tick + FAR_REFRESH_TICKS;
        let Some(hall) = self.hall else { return };
        let (goal, _, serial) = self.hub_goal(hall as usize);
        let (snapshot, n) = (self.nav.cost.clone(), self.nav.n);
        let (dead, wade) = (self.nav.dead_costs(), self.nav.wade.clone());
        let (tx, rx) = channel();
        let (tx2, tx3) = (tx.clone(), tx.clone());
        field_in_background(Arc::new(snapshot), n, goal, None, move |field| {
            let _ = tx.send((FAR, serial, field));
        });
        field_in_background(Arc::new(dead), n, goal, None, move |field| {
            let _ = tx2.send((DEAD_FAR, serial, field));
        });
        field_in_background(Arc::new(wade), n, goal, None, move |field| {
            let _ = tx3.send((WADE_FAR, serial, field));
        });
        self.far_refresh = Some(Refresh { install_at: self.clock.tick + FAR_INSTALL_DELAY, rx, jobs: 3, got: 0 });
    }

    /// Installs finished fields. Always at the same tick, in the same order,
    /// waiting for stragglers if need be, so timing never changes the outcome.
    /// In the game (`never_wait`) whatever has finished is installed and
    /// the rest waits for a later tick, so a tick never stalls on them: the
    /// villagers go by a field a moment older, which nobody can see. False
    /// while some are still to come.
    fn install(&mut self, refresh: &mut Option<Refresh>) -> bool {
        let Some(r) = refresh.as_mut() else { return true };
        let mut done: Vec<(usize, u32, Field)> = if self.never_wait {
            r.rx.try_iter().collect()
        } else {
            // (In a browser nobody else works them out: all of them now.)
            #[cfg(target_arch = "wasm32")]
            work_fields(true);
            (r.got..r.jobs).map(|_| r.rx.recv().expect("field job finished")).collect()
        };
        r.got += done.len();
        let finished = r.got >= r.jobs;
        done.sort_by_key(|d| d.0);
        for (i, serial, field) in done {
            if i == FAR {
                self.far = Some(field);
            } else if i == DEAD_FAR {
                self.dead_far = Some(field);
            } else if i == WADE_FAR {
                self.wade_far = Some(field);
            } else if self.buildings[i].as_ref().is_some_and(|b| b.serial == serial) {
                self.fields[i] = Some(field);
            }
        }
        finished
    }

    /// Lets farms follow the calendar: when to sow, when to reap. A farm about
    /// to start its year chooses what to grow or keep first - nobody tells it,
    /// and it chooses again every spring, so farms change as the village does.
    fn update_farms(&mut self) {
        let c = &self.clock;
        let (season, year, day, yf) = (c.season(), c.year(), c.day(), c.year_frac());
        let is_farm = |b: &&Building| b.built && b.kind() == Kind::Farm;

        // What the farms that have already chosen this year are doing.
        let mut chosen = [0usize; FARM_KINDS];
        for b in self.buildings.iter().flatten().filter(is_farm) {
            if let Some(s) = b.sweep.as_ref().filter(|s| !s.choosing(year)) {
                chosen[s.crop as usize] += 1;
            }
        }
        // (Worked out once, not once a farm: it adds up every store.)
        let hay_wanted = self.hay < self.hay_target();
        // The farms whose calendar is to be looked at, with their land: done
        // after, all at once on every core - each looks only at the map and
        // its own fields, and a harvest day starts hundreds of sweeps at once.
        let mut calendars: Vec<(usize, (Vec<(f32, f32)>, i32))> = Vec::new();
        // (The farms listed once, not once for each farm: the plain way
        // every farm looked through every building for its neighbours.)
        let farms = if self.plain & PLAIN_FARMS == 0 { self.all_farms() } else { Vec::new() };
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(is_farm) else { continue };
            let (x, y) = (b.pose.x, b.pose.y);
            // Once a year, not again while the fence goes up or sowing waits for spring.
            let choosing = b.sweep.as_ref().is_some_and(|s| s.choosing(year));
            // (A farm in the forest sows at once too: its people fell the
            // trees in the way as they sow.)
            let choice = choosing.then(|| self.pick_crop(x, y, i as u16, &mut chosen));
            let land = if self.plain & PLAIN_FARMS == 0 {
                land::farm_land_among(farms.iter().filter(|f| f.0 != i as u16).map(|f| (f.1, f.2)), x, y)
            } else {
                self.farm_land(x, y, Some(i as u16))
            };
            let no_wood = self.wood == 0;
            let Some(b) = self.buildings[i].as_mut() else { continue };
            let Some(sweep) = b.sweep.as_mut() else { continue };
            sweep.mow = hay_wanted;
            // A farm whose fields have grown large enough sets out bee hives
            // behind the barn; from then on its bees work the fields.
            if !sweep.hives && sweep.sown >= HIVES_AT_FIELD {
                sweep.hives = true;
                b.pose.set_hives(&mut self.world, true);
            }
            // Bees, and water near by, make the crop richer.
            sweep.bonus = (sweep.bee_reach() * 30.0) as i32 + land::water_bonus(b.water);
            if let Some(choice) = choice {
                // A farm that gives up its animals takes the fence down.
                if sweep.crop >= CATTLE && choice != sweep.crop {
                    sweep.unfence(&mut self.world);
                }
                sweep.crop = choice;
                sweep.years += 1;
                sweep.chosen(year);
                // A wheat farm grows potatoes too, on the side behind the barn.
                sweep.second = (choice == WHEAT).then_some((POTATO, -b.pose.dx, -b.pose.dy));
            }
            // A farm that grows a crop keeps no animals and no pen (since
            // 2026-11-20 - its side pen stood where it would, houses or
            // not); one that lives by its animals fences the whole pasture
            // around it.
            if sweep.crop < CATTLE {
                if sweep.has_fence() || sweep.fencing() {
                    sweep.unfence(&mut self.world);
                }
                calendars.push((i, land));
                continue;
            }
            let p = &b.pose;
            let pen = SIDE_PEN_RADIUS + (hash2(i as u32, 0, 91) % SIDE_PEN_SPREAD) as f32;
            let (px, py) = p.world(-(9.5 + pen), -1.0);
            let want = match sweep.crop {
                CATTLE | SHEEP => (p.x, p.y, PASTURE_RADIUS),
                PIGS => (p.x, p.y, PEN_RADIUS),
                _ => (px, py, pen),
            };
            // A pen around the barn has a gate toward its door.
            let gate = (sweep.crop >= CATTLE).then_some((p.dx, p.dy));
            // A crop farm's fields come before its pen: it sows first, while the
            // season lasts, and with no wood for posts the fence waits (half
            // built, if need be) while the fields are worked.
            if sweep.crop < CATTLE {
                let sowing = sweep.sowing_due(season, yf, year);
                if sweep.fencing() && (no_wood || sowing) {
                    sweep.task = Task::Idle;
                }
                if !sweep.fencing() && (no_wood || sowing) {
                    calendars.push((i, land));
                    continue;
                }
                // The fields idle and wood to hand: on with a fence left half built.
                if sweep.ring_at == want && !sweep.fenced && sweep.task == Task::Idle {
                    sweep.task = Task::Fence;
                }
            }
            if sweep.fencing() {
                continue;
            }
            if sweep.ring_at != want {
                sweep.unfence(&mut self.world);
                sweep.animals = if sweep.crop >= CATTLE { sweep.crop } else { CATTLE };
                sweep.begin_fence(want.0, want.1, want.2, gate, &self.world, &b.pose);
                continue;
            }
            // Every farm grows a crop, those that keep animals too.
            calendars.push((i, land));
        }
        // (Each farm looks at its calendar every FARM_CALENDAR_SPREAD calls, at
        // its own turn - so the sweeps a new day starts are spread out over
        // a minute or so, not all begun in one tick. Nobody can tell.)
        let turn = self.clock.tick / 20;
        calendars.retain(|(i, _)| (*i as u64 + turn).is_multiple_of(FARM_CALENDAR_SPREAD));
        use rayon::prelude::*;
        // (The ground others keep, sites too: no field sown on it.)
        let keepers: Vec<Pose> = if calendars.is_empty() { Vec::new() } else { self.buildings.iter().flatten().filter(|b| b.kind().keeps_ground()).map(|b| b.pose).collect() };
        let world = &self.world;
        let mut jobs: Vec<(&mut Building, (Vec<(f32, f32)>, i32))> = Vec::with_capacity(calendars.len());
        let mut lands = calendars.into_iter().peekable();
        for (i, b) in self.buildings.iter_mut().enumerate() {
            if lands.peek().is_some_and(|(k, _)| *k == i)
                && let (Some(b), Some((_, land))) = (b.as_mut(), lands.next())
            {
                jobs.push((b, land));
            }
        }
        jobs.into_par_iter().for_each(|(b, land)| {
            let pose = b.pose;
            if let Some(sweep) = b.sweep.as_mut() {
                let reach = land.1 as f32;
                sweep.kept = keepers.iter().filter(|k| (k.x - pose.x).hypot(k.y - pose.y) < reach + k.reach_all()).copied().collect();
                sweep.farm_calendar(&pose, world, land, season, year, day, yf);
            }
        });
    }

    /// What a farm should do this year. Food comes first, but not all of one
    /// kind: good soil grows wheat, with a farm of potatoes for every two of
    /// wheat; poor soil is shared between potatoes and grazing - cattle, or
    /// sheep where it is poorest. While the village is not short of food, up
    /// to a third of the farms turn to hemp and hops, whichever there is less
    /// of. (Pigs are kept at the pig farms.)
    fn pick_crop(&self, x: f32, y: f32, farm: u16, chosen: &mut [usize; FARM_KINDS]) -> u8 {
        let count = |kinds: &[u8]| kinds.iter().map(|&k| chosen[k as usize]).sum::<usize>();
        let (food_farms, cash_farms) = (count(&[WHEAT, POTATO, CATTLE, SHEEP]), count(&[HEMP]));
        let pop = self.npcs.len();
        let fed = self.edible() > pop as u32 * self.lean_days();
        let poor = self.farm_potential(x, y, Some(farm)).poor;
        // (Pigs are kept at the pig farms only, since 2026-11-20.)
        let choice = if fed && food_farms >= 2 && cash_farms * 2 < food_farms {
            // Hemp (hops and barley gone with the trader that brought their
            // seed: the owner, 2026-11-26; taken out for good 2026-12-02).
            HEMP
        } else if poor > 0.5 && count(&[CATTLE, SHEEP]) <= chosen[POTATO as usize] {
            // (Sheep are kept at the sheep farms only, since 2026-11-19.)
            CATTLE
        } else if poor > 0.5 || chosen[POTATO as usize] * 2 < chosen[WHEAT as usize] {
            POTATO
        } else {
            WHEAT
        };
        chosen[choice as usize] += 1;
        choice
    }

    /// Daily: herds grow behind their fences. Cattle and sheep give a little
    /// meat every day; once a herd is full, an animal is slaughtered every few days for
    /// its meat and its hide. Pigs are kept for meat alone, and fatten only
    /// when there is feed for them in the stores. It all waits at the farm to
    /// be carried in.
    /// Each day, at every sheep farm with its pen cleared and a shepherd:
    /// in spring a lamb for every three head, up to FLOCK_SIZE; every sheep
    /// whose day of its WOOL_ROUND round it is shorn of WOOL_PER_HEAD - each
    /// sheep's day its own (by the farm and its place in the flock), so the
    /// wool comes a little every day - as the shed has room, left there for
    /// the haulers; on the first day of autumn the flock thinned to FLOCK_KEEP,
    /// the meat and hides of those culled left in its yard.
    fn tend_flocks(&mut self, day: u32) {
        const FULL: u8 = MINE_SLOTS * SLOT_UNITS;
        let (season, first) = (self.clock.season(), day % SEASON_DAYS == 0);
        for (i, b) in self.buildings.iter_mut().enumerate() {
            let Some(b) = b.as_mut().filter(|b| b.built && b.kind() == Kind::SheepFarm && b.yard_clear && b.workers > 0) else { continue };
            let due = Self::wool_due(i, b.flock, day);
            let shorn = (due * WOOL_PER_HEAD as u32).min((FULL - b.stored) as u32) as u8;
            b.stored += shorn;
            b.count_made(Cargo::Wool, shorn as u32);
            match season {
                crate::time::SPRING if b.flock >= 2 => b.flock = (b.flock + (b.flock / 3).max(1)).min(FLOCK_SIZE),
                crate::time::AUTUMN if first && b.flock > FLOCK_KEEP => {
                    let culled = b.flock - FLOCK_KEEP;
                    b.flock = FLOCK_KEEP;
                    let (m, h) = ((culled * MEAT_PER_SHEEP).min(HERD_YARD.saturating_sub(b.yard[0])), culled.min(FULL - b.yard[1]));
                    b.yard[0] += m;
                    b.yard[1] += h;
                    b.note_made(Cargo::Meat, m as u32);
                    b.note_made(Cargo::Hides, h as u32);
                }
                _ => {}
            }
        }
        self.tend_pigs();
    }

    /// Pigs at building `i` eat up to `want` of the feed carried there, any
    /// food but meat (`npc::PIG_FEED`), the plainest first: how much they ate.
    fn feed_pigs(&mut self, i: u16, want: u32) -> u32 {
        let mut eaten = 0;
        for c in npc::PIG_FEED {
            if eaten == want {
                break;
            }
            let got = self.take_here(i, c, want - eaten);
            self.flow[c as usize][1] += got;
            eaten += got;
        }
        eaten
    }

    /// Each day, at every pig farm with its pen cleared and a swineherd: the
    /// pigs eat a unit of feed (`feed_pigs`) for every two head, from what
    /// was carried there; fed, a piglet for every three head up to PIG_HERD; at the
    /// most, PIGS_CULLED are slaughtered, MEAT_PER_PIG meat and a hide each,
    /// left in its yard for the haulers. Unfed, the herd does not grow.
    fn tend_pigs(&mut self) {
        const FULL: u8 = MINE_SLOTS * SLOT_UNITS;
        for i in 0..self.buildings.len() {
            let Some(herd) = self.buildings[i].as_ref().filter(|b| b.built && b.kind() == Kind::PigFarm && b.yard_clear && b.workers > 0).map(|b| b.flock as u32) else { continue };
            let feed = herd.div_ceil(2);
            let eaten = self.feed_pigs(i as u16, feed);
            let Some(b) = self.buildings[i].as_mut() else { continue };
            if eaten < feed {
                continue;
            }
            if b.flock < PIG_HERD {
                b.flock = (b.flock + (b.flock / 3).max(1)).min(PIG_HERD);
            } else {
                // (The meat to HERD_YARD: five times a pig's since 2026-11-27.)
                let (m, h) = ((PIGS_CULLED * MEAT_PER_PIG).min(HERD_YARD.saturating_sub(b.yard[0])), PIGS_CULLED.min(FULL - b.yard[1]));
                if m > 0 {
                    b.flock -= PIGS_CULLED;
                    b.yard[0] += m;
                    b.yard[1] += h;
                    b.count_made(Cargo::Meat, m as u32);
                    b.note_made(Cargo::Hides, h as u32);
                }
            }
        }
    }

    fn tend_herds(&mut self, day: u32) {
        const FULL: u8 = MINE_SLOTS * SLOT_UNITS;
        for i in 0..self.buildings.len() {
            // Pigs eat the feed carried to the farm for them (`feed_pigs`).
            let pigs = self.buildings[i].as_ref().filter(|b| b.built && b.kind() == Kind::Farm).and_then(|b| {
                let s = b.sweep.as_ref().filter(|s| s.fenced && s.animals == PIGS)?;
                Some((s.herd as u32 * 3).div_ceil(5))
            });
            let fed = pigs.is_some_and(|feed| self.feed_pigs(i as u16, feed) == feed);
            let Some(b) = self.buildings[i].as_mut().filter(|b| b.built && b.kind() == Kind::Farm) else { continue };
            let Some(sweep) = b.sweep.as_mut().filter(|s| s.fenced) else { continue };
            let kind = (sweep.animals - CATTLE) as usize;
            let herd = sweep.herd as u32;
            let (mut meat, mut hides) = (0, 0);
            // A farm that lives by its animals has a full herd; a side pen a few head.
            let most = if sweep.crop >= CATTLE { HERD_MAX[kind] } else { SIDE_PEN_HERD };
            if day.is_multiple_of(4) {
                if sweep.herd < most {
                    sweep.herd += 1;
                } else {
                    meat = MEAT_PER_HEAD[kind];
                    hides = 1;
                }
            }
            // (Cattle and sheep give a little meat every day, as they gave
            // milk before 2026-11-19, so that a herd feeds as many.)
            match sweep.animals {
                CATTLE => meat += ((herd * 3 + day % 5) / 5) as u8,
                SHEEP => meat += ((herd + day % 3) / 3) as u8,
                _ => {
                    // Pigs: no meat without feed.
                    if fed {
                        meat += (herd / 2) as u8;
                    } else {
                        (meat, hides) = (0, 0);
                    }
                }
            }
            b.made[0] += (meat + hides) as u32;
            b.note_made(Cargo::Meat, meat as u32);
            b.note_made(Cargo::Hides, hides as u32);
            for (held, more) in b.yard.iter_mut().zip([meat, hides]) {
                *held = (*held + more).min(FULL);
            }
        }
    }

    /// Midnight: the slow things of life. The old die, the cold take their toll,
    /// children are born and grow up, fires are fed, bees make honey, and the
    /// forest creeps back.
    fn new_day(&mut self) {
        let day = self.clock.day();
        let season = self.clock.season();
        // The night that just ended belonged to yesterday's season.
        let winter_night = day > 0 && ((day - 1) / SEASON_DAYS % 4) as usize == WINTER;

        self.flow_yesterday = std::mem::replace(&mut self.flow, [[0; 2]; GOODS]);
        self.spoiled = [0, self.spoiled[0]];
        let now: Vec<u32> = Cargo::ALL.iter().map(|&c| self.count(c)).collect();
        self.count_change = now.iter().enumerate().map(|(k, &n)| self.count_at_dawn.get(k).map_or(0, |&d| n as i32 - d as i32)).collect();
        self.count_at_dawn = now;
        self.flow_days.insert(0, self.flow_yesterday.to_vec());
        self.flow_days.truncate(FLOW_DAYS);
        // Each paving yard's share of yesterday's road stone, into its record.
        let yesterday = ((day + YEAR_DAYS - 1) % YEAR_DAYS) as usize;
        for (i, used) in self.paved_by_yard() {
            if let Some(b) = self.buildings[i as usize].as_mut() {
                b.paved_days[yesterday] = used;
            }
        }
        self.paved_today = 0;
        // Yesterday's gain or loss in people.
        let (people, adults) = (self.people() as u32, self.adults() as u32);
        let d = &mut self.daily;
        // (None counted yet: a new game, or a save from before 2026-12-03.)
        d.adults_change = if d.adults_at == 0 { 0 } else { adults as i32 - d.adults_at as i32 };
        d.adults_at = adults;
        d.people_change = people as i32 - d.people_at as i32;
        d.people_at = people;
        // Felled trees built over or sown since are gone from the map.
        let gone: Vec<u32> = self.world.trunks.iter().copied().filter(|&c| self.world.trunk(c as usize).is_none()).collect();
        for c in gone {
            self.world.set_tree(c as usize, None);
        }
        // The guards the town wants kept, the rest let go; the soldiers fed.
        self.pay_guards();
        self.keep_soldiers();
        // What each building made yesterday, into its record of the year.
        let yesterday = (day + YEAR_DAYS - 1) % YEAR_DAYS;
        for b in self.buildings.iter_mut().flatten() {
            b.made_days[yesterday as usize] = b.made[0].saturating_sub(b.made_at_dawn);
            b.made_at_dawn = b.made[0];
            for (_, days) in &mut b.made_week {
                days.rotate_right(1);
                days[0] = 0;
            }
            b.cleared_days[yesterday as usize] = std::mem::take(&mut b.cleared_today);
            b.kills_days[yesterday as usize] = std::mem::take(&mut b.kills_today);
        }
        if day.is_multiple_of(YEAR_DAYS) {
            self.year_start = [self.born + self.arrived, self.deaths()];
            for b in self.buildings.iter_mut().flatten() {
                b.made = [0, b.made[0]];
                b.made_at_dawn = 0;
            }
        }

        let mut npcs = std::mem::take(&mut self.npcs);
        npcs.retain_mut(|n| {
            let home = self.buildings.get(n.home as usize).and_then(|b| b.as_ref());
            // The homeless who spent the night in the hall, an alehouse or a tent were warm.
            let sheltered = home.is_none() && (n.state == State::Tent || self.buildings.get(n.at as usize).and_then(|b| b.as_ref()).is_some_and(|b| matches!(b.kind(), Kind::TownHall | Kind::Alehouse)));
            if !winter_night || sheltered || home.is_some_and(|b| b.heat > 0) {
                n.cold = 0;
            } else if !n.on_the_way() && !n.guest {
                // (Faster with nothing warm to wear, slower in a coat.)
                let cold = if home.is_some() { COLD_UNHEATED } else { COLD_HOMELESS } + if n.dressed(day) { 0 } else { COLD_UNDRESSED };
                n.cold += cold.saturating_sub(if n.dressed(day) && n.coat { COAT_WARMTH } else { 0 });
            }
            let frail = !n.adult(day) || n.dies - day as i32 <= FRAIL_DAYS;
            let (old, frozen) = (day as i32 >= n.dies, n.cold >= if frail { COLD_LIMIT_FRAIL } else { COLD_LIMIT });
            if old || frozen {
                self.lay_out(n.x, n.y);
                self.lose(if old { remember::Loss::OldAge } else { remember::Loss::Froze }, n.x, n.y);
                self.died_old += old as u32;
                self.frozen += (frozen && !old) as u32;
                self.release(n);
                return false;
            }
            // Grown children leave to make a home of their own.
            if day as i32 - n.born == CHILD_DAYS && n.home != NONE {
                if let Some(Some(b)) = self.buildings.get_mut(n.home as usize) {
                    b.residents = b.residents.saturating_sub(1);
                }
                n.home = NONE;
                n.pit = NONE;
                if matches!(n.state, State::Home | State::Porch | State::Play) {
                    n.state = State::Wait;
                    n.timer = 0;
                }
            }
            true
        });
        self.npcs = npcs;

        self.births(season);
        self.fuel_houses(season);
        self.fuel_fires(season);
        self.make_honey(season);
        // Kitchen gardens: a little from behind every lived-in house, in the
        // warm half of the year.
        if (season == SUMMER || season == AUTUMN) && day.is_multiple_of(GARDEN_DAYS) {
            let harvest = day / GARDEN_DAYS;
            // What grows goes straight into the house's own pantry.
            let mut grown = 0;
            for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.kind() == Kind::House && b.residents > 0) {
                let food = b.pose.garden_food(harvest);
                b.goods[Cargo::Food as usize] += food;
                b.count_made(Cargo::Food, food);
                grown += food;
            }
            self.tally(Cargo::Food, grown, 0);
        }
        self.tend_herds(day);
        self.tend_flocks(day);
        self.tend_inns(day);
        self.plan_joins();
        self.plan_roofs();
        self.feed_horses();
        self.gather_settlers();
        self.plan_forestry();
        self.grow_saplings();
        self.world.fill_ruts();
        if self.clock.snow() < 0.2 {
            self.snowmen.clear();
        }
        self.remember();
        self.regrow_forest();
        self.renew_wild(season);
    }

    /// A house with two adults, a free bed and a fed village may have
    /// a child; most are born in spring.
    fn births(&mut self, season: usize) {
        if self.edible() <= self.npcs.len() as u32 * (self.lean_days() / 2) {
            return;
        }
        for (i, &grown) in self.adults_by_home().iter().enumerate() {
            let room = self.buildings[i].as_ref().is_some_and(|b| b.residents < b.kind().beds().0);
            if grown >= 2 && room && self.rng.f32() < BIRTH_CHANCE[season] {
                self.add_child(i as u16);
            }
        }
    }

    /// A child is born in the given house.
    pub fn add_child(&mut self, house: u16) {
        let Some(Some(b)) = self.buildings.get_mut(house as usize) else { return };
        let day = self.clock.day();
        b.residents += 1;
        let door = b.door_px();
        let dies = day + LIFE_DAYS.0 + self.rng.below(LIFE_DAYS.1 - LIFE_DAYS.0);
        let mut child = Npc::new(self.next_id, door.0, door.1, day as i32, dies as i32);
        child.home = house;
        child.state = State::Home;
        child.fed_day = day;
        self.next_id += 1;
        self.npcs.push(child);
        self.born += 1;
    }

    /// From autumn on every lived-in house must be heated (`house_heat`), with
    /// what its people have carried home. A house with a fire is warm; without
    /// one it cools, and so does a house nobody lives in.
    fn fuel_houses(&mut self, season: usize) {
        let day = self.clock.day();
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && (b.kind().is_home() || b.kind() == Kind::TownHall)) {
            let before = b.heat;
            // (A load for the pantry that never came home is forgotten by morning.)
            b.pantry_due = 0;
            let in_use = b.residents > 0 || b.kind() == Kind::TownHall;
            let wanted = match (in_use, b.kind().is_home()) {
                (false, _) => 0,
                (true, true) => house_heat(season, day, b.tier),
                (true, false) => HEAT_BY_SEASON[season],
            };
            let mut need = wanted;
            // A house burns what its people have carried home (kept in
            // `input`); the hall is warm and lit of itself (the owner,
            // 2026-12-04: it burned the stores' fuel, nobody carrying it).
            if b.kind().is_home() {
                let burnt = (need as u8).min(b.input);
                b.input -= burnt;
                need -= burnt as u32;
            } else {
                need = 0;
            }
            b.heat = if wanted > 0 && need == 0 { 230 } else { b.heat.saturating_sub(120) };
            if b.heat != before {
                b.pose.set_heat(&mut self.world, b.heat);
            }
        }
    }

    /// The charcoal kilns, every 20 ticks: one stacked full of wood is lit
    /// and burns for KILN_DAYS, then leaves KILN_COAL coal at the kiln.
    fn tend_kilns(&mut self) {
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.kind() == Kind::CharcoalBurner) {
            if b.kiln > 0 {
                b.kiln = b.kiln.saturating_sub(20);
                if b.kiln == 0 {
                    (b.input, b.stored) = (0, KILN_COAL as u8);
                    b.count_made(Cargo::Coal, KILN_COAL);
                    self.flow[Cargo::Coal as usize][0] += KILN_COAL;
                    self.flow[Cargo::Wood as usize][1] += KILN_WOOD;
                }
            } else if b.stored == 0 && b.input as u32 >= KILN_WOOD {
                b.kiln = KILN_DAYS * DAY_TICKS;
            }
        }
    }

    /// Every fire pit burns a log a day, two in autumn and winter. Without
    /// wood it goes dark.
    fn fuel_fires(&mut self, season: usize) {
        let pits: Vec<usize> = (0..self.buildings.len()).filter(|&i| self.buildings[i].as_ref().is_some_and(|b| b.built && b.kind() == Kind::FirePit)).collect();
        for i in pits {
            // Logs carried to the fire and stacked by it.
            let burnt = self.take_here(i as u16, Cargo::Wood, FIRE_LOGS[season]);
            self.flow[Cargo::Wood as usize][1] += burnt;
            if let Some(b) = self.buildings[i].as_mut() {
                b.heat = if burnt > 0 { 255 } else { 0 };
                b.pose.set_heat(&mut self.world, b.heat);
            }
        }
    }

    /// Outside winter the bees of every farm that keeps hives make honey, more
    /// the more open ground and crops lie around. It waits at the farm to be fetched.
    fn make_honey(&mut self, season: usize) {
        if season == WINTER {
            return;
        }
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(|b| b.sweep.as_ref().is_some_and(|s| s.hives)) else { continue };
            let reach = b.sweep.as_ref().map_or(0.0, |s| s.bee_reach());
            let flowers = 1.0 - self.forest_around(b.pose.x, b.pose.y, BEE_REACH as i32);
            let honey = (flowers * reach * HONEY_PER_DAY).round() as u8;
            if let Some(b) = self.buildings[i].as_mut() {
                b.count_made(Cargo::Honey, honey as u32);
                b.yard[2] = (b.yard[2] + honey).min(MINE_SLOTS * SLOT_UNITS);
            }
        }
    }

    /// Gives the homeless a house, the jobless work, and everyone a fire to
    /// sit by. Work is given out by the work order: a free place in a trade
    /// higher up is taken before one lower down, and also draws people away
    /// from the trades below it.
    fn assign(&mut self) {
        // A workplace with more people than it wants lets the rest go, those
        // living furthest away first: free to fetch and carry, or to take
        // other work. A farm done sowing or reaping lets its extra hands go,
        // a burning kiln its burner, and the town plan an industry's people
        // once the town holds enough of what it makes.
        self.plan_places();
        self.plan_logistics();
        let mut over: Vec<u8> = self.buildings.iter().map(|b| b.as_ref().filter(|b| b.built && !matches!(b.kind(), Kind::TownHall | Kind::Market)).map_or(0, |b| b.workers.saturating_sub(places(b)))).collect();
        if over.iter().any(|&o| o > 0) {
            let home_at = |n: &Npc| self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y));
            let mut leaving: Vec<(u16, bool, u32, usize)> = (0..self.npcs.len())
                .filter(|&k| over.get(self.npcs[k].job as usize).is_some_and(|&o| o > 0))
                .map(|k| {
                    let n = &self.npcs[k];
                    let far = match (home_at(n), self.buildings[n.job as usize].as_ref()) {
                        (Some(h), Some(b)) => (h.0 - b.pose.x).hypot(h.1 - b.pose.y) as u32,
                        _ => u32::MAX,
                    };
                    // (A logistics center's temps go before its staff.)
                    (n.job, !n.temp, u32::MAX - far, k)
                })
                .collect();
            leaving.sort_unstable();
            for (job, _, _, k) in leaving {
                let o = &mut over[job as usize];
                if *o == 0 {
                    continue;
                }
                *o -= 1;
                if let Some(Some(b)) = self.buildings.get_mut(job as usize) {
                    b.workers = b.workers.saturating_sub(1);
                }
                (self.npcs[k].job, self.npcs[k].temp) = (NONE, false);
            }
        }
        // Each logistics center's staff and temps.
        let (mut staff, mut temps) = (vec![0u8; self.buildings.len()], vec![0u8; self.buildings.len()]);
        for n in self.npcs.iter().filter(|n| self.kind_of(n.job) == Some(Kind::Logistics)) {
            *if n.temp { &mut temps } else { &mut staff }.get_mut(n.job as usize).unwrap() += 1;
        }
        // Centers with a temp's place free.
        let mut temp_room: Vec<u16> = Vec::new();
        let mut houses: Vec<u16> = Vec::new();
        // Workplaces with room, by rank in the work order.
        let mut jobs: Vec<Vec<u16>> = vec![Vec::new(); self.order.len() + 1];
        // Where each trade stands in it. The night watch and the workplaces
        // put first come before everything (0), and nobody is drawn away
        // from them or from a stall.
        let mut rank = [0usize; KINDS];
        for (i, &kind) in self.order.iter().enumerate() {
            rank[kind as usize] = i + 1;
        }
        let mut pits: Vec<u16> = Vec::new();
        // A market with a stall nobody minds, if there is one.
        let (mut stall, mut markets) = (NONE, 0);
        let watch = self.guards_wanted();
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built) else { continue };
            match b.kind() {
                // (Not one whose household is packing up to leave.)
                k if k.is_home() && b.residents < k.beds().0 => houses.push(i as u16),
                Kind::FirePit => pits.push(i as u16),
                Kind::Market => {
                    markets += 1;
                    if b.workers < Kind::Market.jobs() {
                        stall = i as u16;
                    }
                }
                Kind::TownHall if b.workers < watch => jobs[0].push(i as u16),
                // A logistics center's staff places are in the work order;
                // its temps' places only for the jobless.
                Kind::Logistics => {
                    if staff[i] < b.hauler_places() {
                        jobs[rank[Kind::Logistics as usize]].push(i as u16);
                    }
                    if temps[i] < b.wanted.saturating_sub(b.hauler_places()) {
                        temp_room.push(i as u16);
                    }
                }
                kind if b.workers < places(b) => jobs[if b.first { 0 } else { rank[kind as usize] }].push(i as u16),
                _ => {}
            }
        }
        if houses.is_empty() && jobs.iter().all(|j| j.is_empty()) && temp_room.is_empty() && pits.is_empty() && markets == 0 {
            return;
        }
        let dist2 = |b: &Building, p: (f32, f32)| (b.pose.x - p.0).powi(2) + (b.pose.y - p.1).powi(2);
        let kind_at = |buildings: &[Option<Building>], i: u16| buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| b.kind());
        let mut adults = self.adults_by_home();
        // Looking for work or a fire means checking every workplace or pit, and
        // in a big town most people find none: only an eighth look each time.
        let pass = self.clock.tick / 40;
        let day = self.clock.day();
        // A market's stalls are minded by the children of farming families.
        // If no farm has a child, a farmer must leave the field to sell - and
        // with no farm at all, someone without work.
        let mut farm_home = vec![false; self.buildings.len()];
        let mut farm_children = 0;
        if markets > 0 {
            for n in self.npcs.iter().filter(|n| n.home != NONE && kind_at(&self.buildings, n.job) == Some(Kind::Farm)) {
                farm_home[n.home as usize] = true;
            }
            farm_children = self.npcs.iter().filter(|n| n.home != NONE && farm_home[n.home as usize] && !n.adult(day)).count();
        }
        let no_farm = !farm_home.contains(&true);
        // A workplace whose own field does not reach a home is still within
        // reach by way of the hall.
        let hall_door = self.hall.and_then(|h| self.buildings[h as usize].as_ref()).map(|b| b.door_px());
        let via = self.far.as_ref().zip(hall_door);
        for n in self.npcs.iter_mut() {
            if n.on_the_way() || n.guest {
                continue;
            }
            let looking = (n.id as u64 + pass).is_multiple_of(8);
            let grown = n.adult(day);
            if n.home == NONE {
                // A house is one household: two adults at most, the other beds
                // are for their children (or an orphan).
                let (mut best, mut best_d) = (None, f32::MAX);
                for (k, &h) in houses.iter().enumerate() {
                    let d = dist2(self.buildings[h as usize].as_ref().unwrap(), (n.x, n.y));
                    let most = self.buildings[h as usize].as_ref().map_or(HOUSE_ADULTS, |b| b.kind().beds().1);
                    if d < best_d && !(grown && adults[h as usize] >= most) {
                        (best, best_d) = (Some(k), d);
                    }
                }
                if let Some(k) = best {
                    let h = houses[k];
                    let b = self.buildings[h as usize].as_mut().unwrap();
                    // The first into a house just built carries a bundle in.
                    n.bundle = b.residents == 0 && b.raised > 0 && self.clock.tick < b.raised + FLAG_TICKS;
                    b.residents += 1;
                    adults[h as usize] += grown as u8;
                    n.home = h;
                    n.pit = NONE;
                    if b.residents >= b.kind().beds().0 {
                        houses.swap_remove(k);
                    }
                }
            }
            // From the door of home - or, with no home yet, from where they
            // are: the homeless sit by the nearest fire, and (since
            // 2026-11-19, any work; from 2026-11-18 only a logistics hauler's)
            // take work from there - at a logistics center a temp's place,
            // not its staff's.
            let (door, homeless) = match self.buildings.get(n.home as usize) {
                Some(Some(home)) => (home.door_px(), false),
                _ => ((n.x, n.y), true),
            };
            let trade = kind_at(&self.buildings, n.job);
            if grown && trade == Some(Kind::Market) && farm_children > 0 {
                // A grown-up at the stall goes back to work once there is a child for it.
                let b = self.buildings[n.job as usize].as_mut().unwrap();
                b.workers = b.workers.saturating_sub(1);
                stall = n.job;
                n.job = NONE;
            } else if stall != NONE
                && (if grown { (trade == Some(Kind::Farm) || (n.job == NONE && no_farm)) && farm_children == 0 && self.market.is_none() } else { n.job == NONE && farm_home.get(n.home as usize) == Some(&true) })
            {
                if let Some(Some(farm)) = self.buildings.get_mut(n.job as usize) {
                    farm.workers = farm.workers.saturating_sub(1);
                }
                let b = self.buildings[stall as usize].as_mut().unwrap();
                b.workers += 1;
                n.job = stall;
                // One farmer is enough; children fill every stall.
                if grown || b.workers >= Kind::Market.jobs() {
                    stall = NONE;
                }
            }
            // The nearest free place in the highest trade that has one - if
            // that is higher than where this villager works now.
            let trade = kind_at(&self.buildings, n.job);
            // (A temp looks for work as the jobless do.)
            let first = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.first);
            let below = if n.job == NONE || n.temp { jobs.len() } else if first { 0 } else { trade.map_or(0, |k| rank[k as usize]) };
            // (A fisher out in the boat finishes the trip first.)
            let afloat = n.state == State::Work && trade == Some(Kind::Dock);
            // (A farm's extra hands at sowing and harvest are the jobless:
            // nobody leaves other work for a helper's place.)
            let employed = n.job != NONE && !n.temp;
            let helping = |buildings: &[Option<Building>], j: u16| buildings[j as usize].as_ref().is_some_and(|b| b.workers >= b.jobs());
            let found = if looking && grown && !afloat {
                jobs[..below].iter().enumerate().find_map(|(r, list)| {
                    // (One who has taken up a bow keeps off the hall's watch,
                    // as the watch keeps off the bows: `bowman`.)
                    let watch = |j: u16| n.bow && Some(j) == self.hall;
                    if employed || n.temp || homeless || n.bow {
                        // (Not back into staff at the center it temps at,
                        // nor a logistics staff place for the homeless.)
                        let staff_place = |j: u16| kind_at(&self.buildings, j) == Some(Kind::Logistics);
                        let open: Vec<u16> = list.iter().copied().filter(|&j| (!employed || !helping(&self.buildings, j)) && j != n.job && !(homeless && staff_place(j)) && !watch(j)).collect();
                        nearest(&open, &self.buildings, &self.fields, door, via).and_then(|(_, j)| list.iter().position(|&x| x == j).map(|k| (r, k, j)))
                    } else {
                        nearest(list, &self.buildings, &self.fields, door, via).map(|(k, j)| (r, k, j))
                    }
                })
            } else {
                None
            };
            // Failing that, the jobless (the homeless among them) a temp's
            // place at a logistics center.
            let temp_at = if found.is_none() && looking && grown && n.job == NONE {
                nearest(&temp_room, &self.buildings, &self.fields, door, via).map(|(k, j)| (k, j))
            } else {
                None
            };
            if let Some((k, j)) = temp_at {
                if matches!(n.state, State::Build | State::ToBuild | State::Chop | State::Buck) {
                    if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
                        b.builders = b.builders.saturating_sub(1);
                    }
                    n.site = NONE;
                    n.state = State::Wait;
                    n.timer = 0;
                    n.at = NONE;
                    n.path.clear();
                }
                self.buildings[j as usize].as_mut().unwrap().workers += 1;
                (n.job, n.temp) = (j, true);
                temps[j as usize] += 1;
                if temps[j as usize] >= self.buildings[j as usize].as_ref().map_or(0, |b| b.wanted.saturating_sub(b.hauler_places())) {
                    temp_room.swap_remove(k);
                }
            }
            if let Some((r, k, j)) = found {
                // (A temp let go from the hall's watch has no job left to count.)
                if n.temp {
                    if let Some(t) = temps.get_mut(n.job as usize) {
                        *t = t.saturating_sub(1);
                    }
                    n.temp = false;
                }
                if let Some(Some(old)) = self.buildings.get_mut(n.job as usize) {
                    old.workers = old.workers.saturating_sub(1);
                    // Whatever was being done there is dropped - where it was
                    // being done: they walk on from there.
                    if matches!(n.state, State::Work | State::ToWork | State::ToSpot | State::ToForage | State::Chop | State::Buck | State::Forage) {
                        n.state = State::Wait;
                        n.timer = 0;
                        n.at = NONE;
                        n.path.clear();
                    }
                } else if matches!(n.state, State::Build | State::ToBuild | State::Chop | State::Buck) {
                    // One of the jobless building or clearing a site leaves it
                    // for the work taken up.
                    if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
                        b.builders = b.builders.saturating_sub(1);
                    }
                    n.site = NONE;
                    n.state = State::Wait;
                    n.timer = 0;
                    n.at = NONE;
                    n.path.clear();
                }
                let b = self.buildings[j as usize].as_mut().unwrap();
                b.workers += 1;
                n.job = j;
                let full = match b.kind() {
                    Kind::TownHall => b.workers >= watch,
                    Kind::Logistics => {
                        staff[j as usize] += 1;
                        staff[j as usize] >= b.hauler_places()
                    }
                    _ => b.workers >= places(b),
                };
                if full {
                    jobs[r].swap_remove(k);
                }
            }
            if n.pit == NONE && looking {
                n.pit = nearest(&pits, &self.buildings, &self.fields, door, None).map_or(NONE, |(_, p)| p);
            }
        }
    }

    /// A building just finished: whoever built it or is
    /// standing near - children too - stops to look at it for a moment.
    fn celebrate(&mut self) {
        let tick = self.clock.tick;
        for idx in std::mem::take(&mut self.cheers) {
            let Some(b) = self.buildings[idx as usize].as_mut() else { continue };
            b.raised = tick;
            let (at, reach) = ((b.pose.x, b.pose.y), b.kind().radius() + CHEER_REACH);
            for n in self.npcs.iter_mut() {
                let near = (n.x - at.0).hypot(n.y - at.1) < reach;
                if near && !n.guest && matches!(n.state, State::Wait | State::Build | State::ToBuild | State::Loiter | State::ToLoiter | State::Play | State::Chat) {
                    // (A talk interrupted is over; a builder's work here is done.)
                    let back = match n.state {
                        State::Chat => n.back,
                        State::Build | State::ToBuild => State::Wait,
                        state => state,
                    };
                    (n.back, n.state, n.chat_until, n.look) = (back, State::Cheer, tick + CHEER_TICKS, at);
                }
            }
        }
    }

    /// The nearest site where people are building, within `reach` of a point.
    pub(crate) fn site_at_work(&self, x: f32, y: f32, reach: f32) -> Option<&Building> {
        let away = |b: &&Building| (b.pose.x - x).hypot(b.pose.y - y);
        self.sites.iter().filter_map(|&s| self.buildings[s as usize].as_ref()).filter(|b| b.builders > 0 && b.progress > 0 && away(b) < reach).min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Villagers who come close to one another by day sometimes stop to
    /// talk a while: those on their way somewhere, those standing about, and
    /// farmers at work side by side. Guards on their shift do not, nor children.
    fn socialize(&mut self) {
        if !self.daytime(0.0..1.4) {
            return;
        }
        let (tick, day) = (self.clock.tick, self.clock.day());
        let mut near: std::collections::HashMap<(i32, i32), usize> = std::collections::HashMap::new();
        for i in 0..self.npcs.len() {
            let n = &self.npcs[i];
            let farming = n.state == State::Work && self.kind_of(n.job) == Some(Kind::Farm);
            let about = matches!(n.state, State::ToWork | State::ToStore | State::ToLoiter | State::ToHome | State::Loiter);
            if !(about || farming) || tick < n.chat_until + CHAT_REST || !n.adult(day) || self.hall == Some(n.job) {
                continue;
            }
            let cell = ((n.x / CHAT_REACH) as i32, (n.y / CHAT_REACH) as i32);
            let Some(&j) = near.get(&cell) else {
                near.insert(cell, i);
                continue;
            };
            if !hash2(n.id, tick as u32, 51).is_multiple_of(CHAT_ODDS) {
                continue;
            }
            near.remove(&cell);
            let until = tick + (CHAT_TICKS.0 + hash2(n.id, tick as u32, 52) % (CHAT_TICKS.1 - CHAT_TICKS.0)) as u64;
            let (a, b) = ((self.npcs[i].x, self.npcs[i].y), (self.npcs[j].x, self.npcs[j].y));
            for (k, other) in [(i, b), (j, a)] {
                let n = &mut self.npcs[k];
                (n.back, n.state, n.chat_until, n.look) = (n.state, State::Chat, until, other);
            }
        }
    }

    /// Each morning more people make up their minds to come, winter or not,
    /// whatever the stores hold (the owner, 2026-11-26: "why is no
    /// immigrants joining during the winter?" - till then none came while
    /// the stores held less than food for everyone to the next harvest,
    /// and 205 waited out the winter).
    fn gather_settlers(&mut self) {
        self.groups_today = 0;
        // (No one comes to a town that has fallen; to one under attack all
        // the same - every day, whatever: the owner, 2026-11-26.)
        if self.over.is_some() {
            return;
        }
        // The day's newcomers, and no more: none kept from the day before
        // (the owner, 2026-11-26). (A figure below nought holds them off:
        // the tests' way of keeping a town to itself.)
        if self.settlers_due < 0.0 {
            return;
        }
        self.settlers_due = 0.0;
        if self.hall_built() {
            let daily = IMMIGRANTS_PER_DAY + self.pop as f32 * IMMIGRANT_SHARE;
            self.settlers_due = daily * IMMIGRATION_BY_SEASON[self.clock.season()] * immigration_growth(self.clock.day());
        }
    }

    /// How many newcomers may still come while the population is locked:
    /// the room under the cap, and the free grown-ups' beds not spoken for
    /// by the homeless and those on the road in. None: not locked.
    pub fn room_to_come(&self) -> Option<u32> {
        if !self.pop_locked {
            return None;
        }
        let under = self.pop_cap.saturating_sub(self.villagers() as u32);
        let beds = self.housing().1.saturating_sub(self.homeless() + self.arriving()) as u32;
        Some(under.min(beds))
    }

    /// Is it day, with the given part of it (0..1 of the working day) on?
    fn daytime(&self, part: Range<f32>) -> bool {
        let (wake, evening, _) = self.clock.schedule();
        part.contains(&((self.clock.day_frac() - wake) / (evening - wake)))
    }

    /// Immigrants come in groups, by the old roads, the day's groups one by
    /// one through the day, each at its hour - from morning to late
    /// afternoon. A group whose hour comes while too many are without a
    /// roof, the stores are short or the town is locked full does not come.
    /// They do not wait for beds: they will build their own.
    fn immigrate(&mut self) {
        // Well into the day no camp is left standing (one whose people did
        // not live to strike it would otherwise stay).
        if self.daytime(0.2..1.0) {
            self.camps.clear();
        }
        // Those waiting come in the day's groups - more of them the bigger
        // the town, each its share.
        // (One group a day, the whole day's: the owner, 2026-11-26 - till
        // then one more for every GROUP_PEOPLE people.)
        let groups = GROUPS_PER_DAY;
        // (Group k's hour: k / groups of the way from waking to an hour or
        // two before the evening.)
        let hour = self.groups_today as f32 / groups.max(1) as f32 * 0.8;
        if self.groups_today >= groups || !self.daytime(hour..0.9) || !self.hall_built() || self.settlers_due < 1.0 {
            return;
        }
        let left = groups.saturating_sub(self.groups_today).max(1) as u32;
        let mut size = (self.settlers_due as u32).div_ceil(left).max(GROUP_MIN.min(self.settlers_due as u32));
        // (Too small a group joins the next, the day's last of all.)
        if size < GROUP_MIN && left > 1 {
            self.groups_today += 1;
            return;
        }
        // Its hour come with too many without a roof or the town locked
        // full: it does not come - nor wait. (Whatever the stores hold:
        // the owner, 2026-11-26, "why is no immigrants joining during the
        // winter?" - from 2026-11-24 none came under the food bar.)
        // (Nor too many without a roof since 2026-11-26, the owner: "make
        // sure everyone streams in no matter what every day" - only the
        // player's lock holds them.)
        let room = self.room_to_come();
        if room == Some(0) {
            self.groups_today += 1;
            self.settlers_due -= size as f32;
            return;
        }
        // (Locked: no more than there is room and beds for - a group of
        // one if that is all.)
        if let Some(room) = room {
            size = size.min(room);
        }
        let edge = self.world.size as f32;
        for attempt in 0..12 {
            // Most come by the old roads; failing that, from anywhere.
            let along = self.rng.range(8.0, edge - 8.0);
            let side = self.rng.below(4);
            let (x, y) = match side {
                _ if attempt < 6 => self.world.gate(self.rng.below(self.world.roads())),
                0 => (along, 6.0),
                1 => (along, edge - 6.0),
                2 => (6.0, along),
                _ => (edge - 6.0, along),
            };
            if self.spawn_group(x, y, size) > 0 {
                self.settlers_due -= size as f32;
                self.groups_today += 1;
                return;
            }
        }
    }

    /// Sets a group down at a point on its way to the town hall, and returns
    /// how many of them found a way from there. About a third are children
    /// if that leaves more than two grown; and a group of WAGON_GROUP or
    /// more has a wagon, driven by its first. (Travellers, all grown, came
    /// so too till 2026-12-02.)
    pub fn spawn_group(&mut self, x: f32, y: f32, size: u32) -> u32 {
        if !self.far.as_ref().is_some_and(|f| f.reaches(x, y)) {
            return 0;
        }
        // (No children while the population is locked.)
        let children = if !self.pop_locked && size - size / 3 > 2 { size / 3 } else { 0 };
        let (party, day) = (self.next_party, self.clock.day() as i32);
        let first = self.npcs.len();
        // In a column toward the village, the first of them - who drives the
        // wagon, if there is one - at the back.
        let (cx, cy) = self.centre();
        let d = (cx - x).hypot(cy - y).max(1.0);
        let (ux, uy) = ((cx - x) / d, (cy - y) / d);
        for k in 0..size {
            let ahead = if k == 0 { 0.0 } else { 5.0 + k as f32 * 3.0 };
            let (ox, oy) = (self.rng.range(-2.0, 2.0), self.rng.range(-2.0, 2.0));
            let before = self.npcs.len();
            self.spawn_immigrant(x + ux * ahead + ox, y + uy * ahead + oy);
            let young = self.rng.below(CHILD_DAYS as u32 - 8) as i32;
            if let Some(n) = self.npcs.get_mut(before) {
                n.party = party;
                if k >= size - children {
                    n.born = day - young;
                }
            }
        }
        let came = (self.npcs.len() - first) as u32;
        if let Some(n) = self.npcs.get_mut(first).filter(|_| came >= WAGON_GROUP) {
            n.wagon = true;
        }
        // A large group leads a horse in besides the wagon's.
        if let Some(n) = self.npcs.get_mut(first + 1).filter(|_| came >= HORSE_GROUP) {
            n.horse = 1;
        }
        self.next_party += (came > 0) as u32;
        came
    }

    /// Adds a newcomer at a point and sends them to the town hall. Does nothing
    /// if there is no way from there.
    pub fn spawn_immigrant(&mut self, x: f32, y: f32) {
        let Some(hall) = self.hall else { return };
        let (born, dies) = self.grown();
        let mut n = Npc::new(self.next_id, x, y, born, dies);
        n.worn_out = self.clock.day() as i32 + CLOTHES_DAYS;
        if self.route_hub(&mut n, hall) {
            self.next_id += 1;
            n.state = State::Arrive;
            self.npcs.push(n);
        }
    }

    /// What is waiting at a building to be fetched, for the player's eye.
    pub fn held(&self, b: &Building) -> Vec<(Cargo, u8)> {
        output_of(b).map(|cargo| (cargo, b.stored)).into_iter().chain(YARD_GOODS.into_iter().zip(b.yard)).filter(|&(_, amount)| amount > 0).collect()
    }
}

/// What a farm's yard holds, in the order of `Building::yard`.
pub(crate) const YARD_GOODS: [Cargo; 5] = [Cargo::Meat, Cargo::Hides, Cargo::Honey, Cargo::Yarn, Cargo::Hay];

/// How many can work at a building just now: its jobs, and on a farm that is
/// sowing or reaping, FARM_HELPERS more besides - no more than the town plan
/// wants filled, nor than the player allows (`Building::staff`).
pub(crate) fn places(b: &Building) -> u8 {
    // (Switched off: nobody - `Building::disabled`.)
    if b.disabled {
        return 0;
    }
    open_places(b).min(b.wanted).min(b.staff.unwrap_or(u8::MAX))
}

fn open_places(b: &Building) -> u8 {
    // A kiln burning, or full of coal, wants nobody: its burner is let go.
    if b.kind() == Kind::CharcoalBurner && (b.kiln > 0 || b.stored > 0 || b.input as u32 >= KILN_WOOD) {
        return 0;
    }
    // (Clearing too: the owner, 2026-11-26, "4 extra hands can be used to
    // chop down the trees" - and FARM_CLEARERS while there is forest to
    // fell for the field, clearing or sowing: 2026-11-28, "forest farms get
    // a few more hands to clear the forest".)
    let Some(sweep) = b.sweep.as_ref().filter(|_| b.kind() == Kind::Farm) else { return b.jobs() };
    let felling = sweep.task == Task::Clear || (sweep.task == Task::Sow && sweep.wants_room());
    let busy = matches!(sweep.task, Task::Sow | Task::Harvest | Task::Clear);
    b.jobs() + if felling { FARM_CLEARERS } else if busy { FARM_HELPERS } else { 0 }
}

/// The food against the winter (`Game::food_outlook`): what there is to
/// eat, what is eaten and made a day (made: at winter's rate), the days it
/// lasts (None: more is made than eaten) and the days till spring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoodOutlook {
    pub held: u32,
    pub eaten: u32,
    pub made: u32,
    pub days: Option<u32>,
    pub spring_in: u32,
}

/// The speed tests' switches (`Game::plain`): the built buildings of a kind
/// found by looking at every building, not from the kind's list.
pub const PLAIN_KINDS: u32 = 1;
/// The stores' room for a good added up over every building, not the stores.
pub const PLAIN_ROOM: u32 = 2;
/// Each farm's neighbours found by looking through every building.
pub const PLAIN_FARMS: u32 = 4;
/// The stocktake asks each store after its room good by good.
pub const PLAIN_STOCK: u32 = 8;
/// A step standing for several ticks lays its footsteps one by one, each
/// a visit to every pixel underfoot.
pub const PLAIN_STEPS: u32 = 16;
/// A way is traced into lists made anew for each (`Nav::plain`).
pub const PLAIN_ROUTE: u32 = 32;
/// A good waiting where it was made is looked for through every building.
pub const PLAIN_MADE: u32 = 64;
/// Every walker moved in their own turn, one after another, not ahead of
/// the turns on all cores (`Game::walk_ahead`): another game.
pub const PLAIN_CORES: u32 = 128;

/// The nearest building in `list` whose flow field reaches `from`.
/// With `via` (the hall's map-wide field and the hall's door), a place
/// beyond its own field's reach is still within reach by way of the hall,
/// as the walk there goes (`route_hub`).
fn nearest(list: &[u16], buildings: &[Option<Building>], fields: &[Option<Field>], from: (f32, f32), via: Option<(&Field, (f32, f32))>) -> Option<(usize, u16)> {
    let mut best: Option<(usize, u16)> = None;
    let mut best_d = f32::MAX;
    let by_hall = via.filter(|(far, _)| far.reaches(from.0, from.1));
    for (k, &i) in list.iter().enumerate() {
        let (Some(b), Some(f)) = (&buildings[i as usize], &fields[i as usize]) else { continue };
        let d = (b.pose.x - from.0).powi(2) + (b.pose.y - from.1).powi(2);
        if d < best_d && (f.reaches(from.0, from.1) || by_hall.is_some_and(|(_, door)| f.reaches(door.0, door.1))) {
            best = Some((k, i));
            best_d = d;
        }
    }
    best
}

/// The part of the map the player sees, with a margin round it, and every
/// how many ticks villagers on it are stepped (more, zoomed far out).
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub period: u64,
}

impl View {
    /// The view of a camera at (cx, cy) showing `w` x `h` world pixels:
    /// with a margin of LOD_MARGIN, and stepped every tick up to 1:2, every
    /// other at 1:4, every 4th at 1:8, every 8th from 1:16 out.
    pub fn of(cx: f32, cy: f32, w: f32, h: f32, zoom: i32) -> View {
        let (hw, hh) = (w / 2.0 + LOD_MARGIN, h / 2.0 + LOD_MARGIN);
        View { x0: cx - hw, y0: cy - hh, x1: cx + hw, y1: cy + hh, period: (zoom.max(1) as u64 / 2).clamp(1, LOD_OFF_SCREEN) }
    }
}

/// The threads the flow fields are worked out on, in the background: a pool
/// of their own, so a long job (the map-wide field takes seconds) never
/// holds up the work the tick and the frame do on the shared pool - which
/// would otherwise wait behind it.
#[cfg(not(target_arch = "wasm32"))]
fn background() -> &'static rayon::ThreadPool {
    static POOL: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        rayon::ThreadPoolBuilder::new().num_threads((cores / 2).max(1)).thread_name(|k| format!("fields-{k}")).build().expect("the fields' threads")
    })
}

/// A flow field to `goal` over `cost` (`nav::build_field`) worked out in the
/// background and handed to `done`: on the background's threads - or, in a
/// browser, where there is one thread, put in line to be worked out a
/// little each tick (`work_fields`).
fn field_in_background(cost: Arc<Vec<u8>>, n: usize, goal: (usize, usize), radius: Option<usize>, done: impl FnOnce(Field) + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    background().spawn(move || done(build_field(&cost, n, goal, radius)));
    #[cfg(target_arch = "wasm32")]
    FIELDS.with(|lanes| lanes.borrow_mut()[radius.is_none() as usize].push_back(FieldJob { set_up: Some(Box::new(move || nav::FieldWork::new(&cost, n, goal, radius))), work: None, done: Box::new(done) }));
}

/// In a browser: a field in line - how its work is set up (when its turn
/// comes: the work takes memory), the work once begun, and who gets the field.
#[cfg(target_arch = "wasm32")]
struct FieldJob {
    set_up: Option<Box<dyn FnOnce() -> nav::FieldWork>>,
    work: Option<nav::FieldWork>,
    done: Box<dyn FnOnce(Field)>,
}

// In a browser: the fields in line, the hubs' (each a window of the map,
// soon done) and the map-wide ones (long) each in a line of their own, so
// the long never hold up the short.
#[cfg(target_arch = "wasm32")]
thread_local! {
    static FIELDS: std::cell::RefCell<[std::collections::VecDeque<FieldJob>; 2]> = const { std::cell::RefCell::new([std::collections::VecDeque::new(), std::collections::VecDeque::new()]) };
}

/// In a browser, each tick: the fields in line worked on, through so many
/// cells of each line (FIELD_CELLS_NEAR, FIELD_CELLS_FAR) - or, with `all`,
/// till every one is whole (a game that waits for its fields).
#[cfg(target_arch = "wasm32")]
fn work_fields(all: bool) {
    for (lane, most) in [FIELD_CELLS_NEAR, FIELD_CELLS_FAR].into_iter().enumerate() {
        let mut left = if all { usize::MAX } else { most };
        while left > 0 {
            // (Taken out of the line while it is worked on.)
            let Some(mut job) = FIELDS.with(|lanes| lanes.borrow_mut()[lane].pop_front()) else { break };
            if let Some(set_up) = job.set_up.take() {
                job.work = Some(set_up());
            }
            let work = job.work.as_mut().expect("set up");
            left = left.saturating_sub(work.work(left).max(1));
            if work.done() {
                (job.done)(work.field());
            } else {
                FIELDS.with(|lanes| lanes.borrow_mut()[lane].push_front(job));
            }
        }
    }
}

