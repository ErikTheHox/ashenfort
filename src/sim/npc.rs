//! Villagers: a daily routine expressed as a small state machine.
//!
//! Day: do the job (farm, mine, fell trees, forage), or failing that build on a
//! site or carry goods to a store, or failing that sit by a fire. Evening:
//! bring in what was gathered and eat at the town hall, then gather at the fire
//! pit. Night: home. The day is as long as the daylight, so there is far more
//! of it in summer than in winter.

use super::building::*;
use super::haul::Haul;
use super::sweep::{Step, Task};
use super::{plan, Camp, Game};
use crate::config::*;
use crate::rng::hash2;
use crate::time::{AUTUMN, SUMMER, WINTER};
use crate::world::*;
use rayon::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// Indoors, not drawn.
    Home,
    /// Sitting out the evening on the porch of the house.
    Porch,
    /// A child at play around the house.
    Play,
    ToWork,
    /// Working a farm's fields or a mine's rock face.
    Work,
    /// On the way to a tree to fell, or into the woods to forage.
    ToSpot,
    ToForage,
    Chop,
    /// Chopping up a felled tree where it lies (its stump at `Npc::tx`,
    /// `Npc::ty`), for its wood.
    Buck,
    /// Roaming the woods: hunting and foraging.
    Forage,
    /// On the way to loose stones lying on the ground, and picking them up.
    ToStones,
    Stones,
    /// On the way to a busy path with stone, and paving it (`roads.rs`).
    ToPave,
    Pave,
    /// On the way to grass near the town to mow for hay, and mowing it.
    ToMow,
    Mow,
    /// On the way to the town hall or a warehouse.
    ToStore,
    /// On the way to pick up goods waiting at a mine or an apiary.
    ToFetch,
    /// In camp for the night, on the road (`Npc::back` is what comes after).
    Camp,
    /// On the way to their tent in a tent city (`Npc::tent`), and asleep in
    /// it, not drawn.
    ToTent,
    Tent,
    /// Walking out along a dock's pier to the boat.
    ToPier,
    /// Stopped to talk with someone met on the way (till `Npc::chat_until`,
    /// then `Npc::back`).
    Chat,
    /// Sitting out a break on the bench outside the workplace (till `Npc::chat_until`).
    Rest,
    /// Stopped to look at a building just finished (till `Npc::chat_until`,
    /// then `Npc::back`).
    Cheer,
    /// Carrying food or water from a store to a market.
    ToLoiter,
    /// Standing around a fire pit or the town hall.
    Loiter,
    ToHome,
    ToBuild,
    /// Working on a building site.
    Build,
    /// Someone on the way in from the edge of the map: an immigrant, or a traveller.
    Arrive,
    /// A traveller walking on, out of the map.
    Leave,
    /// Left the map: to be taken off the roll.
    Gone,
    /// Could not find a way; tries again when the timer runs out.
    Wait,
    /// Running from the dead to the shelter of a building (`Npc::dest`),
    /// and hiding in it till they have gone by.
    Flee,
    /// Standing to shoot at the dead with their bow (`archers.rs`).
    Shoot,
    Hide,
    /// A hauler carting the dead: out to them, and on to a graveyard's gate.
    Cart,
    /// In the bucket line at a burning building (`Npc::dest`), at place
    /// `Npc::work` along it.
    Fire,
    /// Felling the trees on the ground of their tent in a tent city in the
    /// forest, quickly, before pitching it (`Game::clear_tent`).
    ClearTent,
}

/// What a gang of children is up to: a game, or a chore that brings in a
/// little. Each lasts PLAY_SPELL of the gang's moves (`Game::playing`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Play {
    /// Running about together, like a flock of birds.
    Flock,
    /// Hand in hand in a ring, going round.
    Ring,
    /// One chases, the rest run from it.
    Tag,
    /// Single file behind a leader.
    Leader,
    /// Two lines throwing a ball between them.
    Ball,
    /// Kites, on a windy autumn day.
    Kites,
    /// A snowball fight, two sides with a snowman between them.
    Snowballs,
    /// Splashing through the puddles after rain.
    Puddles,
    /// Sticks gathered at the forest's edge for the hearth at home.
    Kindling,
    /// A bucket carried from the well.
    Water,
    /// Ears of grain picked from the stubble.
    Gleaning,
}

impl Play {
    /// A chore, which brings something in.
    pub fn chore(self) -> bool {
        matches!(self, Play::Kindling | Play::Water | Play::Gleaning)
    }
}

/// What a villager going to a store needs of it.
#[derive(Clone, Copy)]
enum Need {
    /// Room for a load of this.
    Room(Cargo),
    /// Something to eat.
    Food,
    /// Coal or wood for the house.
    Fuel,
    /// A set of clothes, or a coat, to wear.
    Clothes,
    /// Pottery for the house.
    Pottery,
}

/// The goods of the village. The discriminant indexes the store capacities.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Cargo {
    Food,
    Wood,
    Stone,
    Coal,
    Iron,
    Hemp,
    Hops,
    Honey,
    Meat,
    Hides,
    Grain,
    Flour,
    Bread,
    Tools,
    Yarn,
    Water,
    Fish,
    Potatoes,
    Barley,
    Ale,
    /// Feed for the horses: mown grass and straw.
    Hay,
    /// A carpenter's work: barrels, and carts for carrying.
    Barrels,
    Carts,
    HorseCarts,
    /// Arms and armour: bows, sheaves of arrows, shields, leather
    /// armour and iron armour.
    Bows,
    Arrows,
    Shields,
    LeatherArmour,
    Mail,
    Swords,
    /// Arrows of wood alone, fire-hardened: made with no iron, and poorer.
    WoodArrows,
    /// What an iron mine brings up, for the smelter to make into iron ingots
    /// (`Iron`), which is what everything else uses.
    IronOre,
    /// Hides tanned at a tannery, for the leatherworker.
    Leather,
    /// Ballista bolts: heavy iron-headed shafts, made by the arrowsmith.
    Bolts,
    /// Shorn from the sheep farm's flock (`dokumentation/clothing-plan.md`).
    Wool,
    /// A set of everyday clothes, woven from yarn: worn against the winter.
    Clothes,
    /// A leather coat lined with wool: warmer than clothes, and lasts longer.
    Coats,
    /// Dug at a clay pit by the water, for the tile kiln.
    Clay,
    /// Fired at the tile kiln: what a tier 3 house's roof is laid with.
    RoofTiles,
    /// Pots, jugs and bowls from the potter: a tier 2 household's need.
    Pottery,
    /// Of wood alone, from the weaponsmith (the owner, 2026-11-26): a
    /// spear with a fire-hardened point, the militia's weapon, and a shield
    /// of planks, the militia's if there is one.
    WoodSpears,
    WoodShields,
    /// Laid at the henhouse (the owner, 2026-11-28): food, eaten as any.
    Eggs,
    /// The black powder goods (the owner, 2026-11-30; `config::BLACK_POWDER`):
    /// sulphur dug at a sulphur mine; black powder, by the barrel, made of
    /// it with coal at the black powder maker; cannons cast at the cannon
    /// maker, one to a cannon tower; fire shells filled at the bomb forge,
    /// what a cannon tower shoots.
    Sulphur,
    Powder,
    Cannons,
    FireShells,
    /// The magic goods (the owner, 2026-12-01; `config::MAGIC`,
    /// magic-plan.md): crystals, blue, blasted out of a crystal vein at the
    /// crystal mine; rune stones, the crystals infused at a stone circle, red.
    Crystals,
    RuneStones,
    /// A thunder shell: a fire shell with a rune stone in its heart, what a
    /// thunder mortar shoots (magic-plan.md).
    ThunderShells,
}

impl Cargo {
    pub const ALL: [Cargo; GOODS] = [
        Cargo::Food,
        Cargo::Wood,
        Cargo::Stone,
        Cargo::Coal,
        Cargo::Iron,
        Cargo::Hemp,
        Cargo::Hops,
        Cargo::Honey,
        Cargo::Meat,
        Cargo::Hides,
        Cargo::Grain,
        Cargo::Flour,
        Cargo::Bread,
        Cargo::Tools,
        Cargo::Yarn,
        Cargo::Water,
        Cargo::Fish,
        Cargo::Potatoes,
        Cargo::Barley,
        Cargo::Ale,
        Cargo::Hay,
        Cargo::Barrels,
        Cargo::Carts,
        Cargo::HorseCarts,
        Cargo::Bows,
        Cargo::Arrows,
        Cargo::Shields,
        Cargo::LeatherArmour,
        Cargo::Mail,
        Cargo::Swords,
        Cargo::WoodArrows,
        Cargo::IronOre,
        Cargo::Leather,
        Cargo::Bolts,
        Cargo::Wool,
        Cargo::Clothes,
        Cargo::Coats,
        Cargo::Clay,
        Cargo::RoofTiles,
        Cargo::Pottery,
        Cargo::WoodSpears,
        Cargo::WoodShields,
        Cargo::Eggs,
        Cargo::Sulphur,
        Cargo::Powder,
        Cargo::Cannons,
        Cargo::FireShells,
        Cargo::Crystals,
        Cargo::RuneStones,
        Cargo::ThunderShells,
    ];

    /// Arms and armour, kept in the armory.
    pub const ARMS: [Cargo; 10] = [Cargo::Bows, Cargo::Arrows, Cargo::Shields, Cargo::LeatherArmour, Cargo::Mail, Cargo::Swords, Cargo::WoodArrows, Cargo::Bolts, Cargo::WoodSpears, Cargo::WoodShields];

    /// One of the black powder feature's goods (`config::BLACK_POWDER`):
    /// not shown while it is off.
    pub fn black_powder(self) -> bool {
        matches!(self, Cargo::Sulphur | Cargo::Powder | Cargo::Cannons | Cargo::FireShells)
    }

    /// One of the magic goods (`config::MAGIC`): not shown while it is off.
    pub fn magic(self) -> bool {
        matches!(self, Cargo::Crystals | Cargo::RuneStones | Cargo::ThunderShells)
    }

    /// Whether this game has it: neither a black powder good with that
    /// switch off, nor a magic one with magic off.
    pub fn in_game(self) -> bool {
        (crate::config::BLACK_POWDER || !self.black_powder()) && (crate::config::MAGIC || !self.magic())
    }

    /// Arrows of either kind, iron-headed first.
    pub const QUIVER: [Cargo; 2] = [Cargo::Arrows, Cargo::WoodArrows];

    /// Everything that can be eaten.
    pub const EDIBLE: [Cargo; 8] = [Cargo::Food, Cargo::Fish, Cargo::Potatoes, Cargo::Grain, Cargo::Flour, Cargo::Bread, Cargo::Meat, Cargo::Eggs];

    /// The figure the player is shown for `n` of this good: arrows by the
    /// arrow, a unit being a sheaf of ARROW_SHEAF (the owner, 2026-11-24:
    /// "1 arrow" made from a unit of wood and one of iron read as a waste).
    pub fn shown(self, n: u32) -> u32 {
        if Cargo::QUIVER.contains(&self) { n * crate::config::ARROW_SHEAF } else { n }
    }

    /// The units a figure typed by the player stands for (`shown` back):
    /// arrows rounded up to whole sheaves.
    pub fn unshown(self, n: u32) -> u32 {
        n.div_ceil(self.shown(1))
    }

    pub fn name(self) -> &'static str {
        [
            "FORAGE", "WOOD", "STONE", "COAL", "IRON INGOTS", "HEMP", "HOPS", "HONEY", "MEAT", "HIDES", "WHEAT", "FLOUR", "BREAD", "TOOLS", "YARN", "WATER", "FISH", "POTATOES", "BARLEY",
            "ALE", "HAY", "BARRELS", "CARTS", "HORSE CARTS", "BOWS", "ARROWS", "SHIELDS", "LEATHER ARMOUR", "IRON ARMOUR", "SWORDS", "WOODEN ARROWS", "IRON ORE", "LEATHER",
            "BOLTS", "WOOL", "CLOTHES", "COATS", "CLAY", "BRICKS", "POTTERY", "WOODEN SPEARS", "WOODEN SHIELDS", "EGGS",
            "SULPHUR", "BLACK POWDER", "CANNONS", "FIRE SHELLS", "CRYSTALS", "RUNE STONES", "THUNDER SHELLS",
        ][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Day,
    Evening,
    Night,
}

/// The facts about this tick that every villager needs.
pub(super) struct Now {
    t: f32,
    day: u32,
    tick: u64,
    wake: f32,
    evening: f32,
    sleep: f32,
    /// When people leave their porches and go in for the night.
    bed: f32,
    deep_snow: bool,
    /// Those of groups on the road far enough from the town to camp: their
    /// group, and where they are (`group_ahead`; the villagers are out of
    /// `Game::npcs` while they step).
    road: Vec<(u32, f32, f32)>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Npc {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub state: State,
    pub home: u16,
    pub job: u16,
    pub pit: u16,
    /// The errand this villager has taken on: a site to build on, or a
    /// building with goods waiting to be fetched.
    pub site: u16,
    /// The hub (store, pit, workplace) the villager is standing at, if any.
    pub at: u16,
    /// The hub being walked to.
    pub dest: u16,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
    /// A farmer's way round something in the way out in the field, corner
    /// by corner, its last the spot they are making for (`Game::drift_round`).
    /// Not saved: looked for again.
    #[serde(skip)]
    pub round: Vec<(f32, f32)>,
    /// What is being carried, and how much of it.
    pub cargo: Cargo,
    pub carry: u8,
    /// Days gone hungry, cold built up over winter nights, last day a meal was sought.
    pub hunger: u8,
    pub cold: u8,
    pub fed_day: u32,
    /// Day of birth and day of death from old age.
    pub born: i32,
    pub dies: i32,
    pub timer: u32,
    /// Work counters: ticks at work, and progress toward the next unit.
    pub work: u32,
    pub reaped: u32,
    /// Where the villager is heading while working, foraging or loitering.
    pub tx: f32,
    pub ty: f32,
    /// A traveller passing through: not one of the village. They rest a night
    /// and on `leave_day` walk on toward `exit` - unless they choose to stay.
    /// Once they have made up their mind to go, `leave_day` is 0.
    pub guest: bool,
    /// Hauling at a logistics center for want of other work: a temp, who
    /// takes any other place that opens, and is let go first.
    pub temp: bool,
    /// The day what they wear against the cold wears out (0: nothing warm),
    /// and whether it is a coat (warmer at night) rather than clothes.
    pub worn_out: i32,
    pub coat: bool,
    pub leave_day: u32,
    /// The group this one came with (0: none), whether they drive its wagon,
    /// and what they were doing before they made camp for the night.
    pub party: u32,
    pub wagon: bool,
    pub back: State,
    /// When the talk they stopped for ends (or ended), and whom or what they
    /// are turned toward meanwhile.
    pub chat_until: u64,
    pub look: (f32, f32),
    /// Asleep, chatting, waiting: nothing to do until this tick, while still
    /// in this state - the tick passes them by (`step_npc`). Anything that
    /// changes their state wakes them.
    #[serde(skip)]
    pub doze: Option<(u64, State)>,
    /// How many ticks this step stands for (`lod_of`): off screen,
    /// or too small to see zoomed out, a villager only walking, playing or
    /// idling is stepped every few ticks, that many ticks' worth at once.
    /// (0: this tick is not their turn.)
    #[serde(skip)]
    pub lod: u8,
    /// Moved ahead of their turn this tick (`Game::walk_ahead`): 1 walked,
    /// 2 walked and there; 0 once their turn has taken it (`Game::walk`).
    #[serde(skip)]
    pub walked: u8,
    /// Moving into a house just built, with a bundle of belongings.
    pub bundle: bool,
    /// What a hauler pulls: 0 nothing, 1 a cart, 2 a horse cart.
    pub cart: u8,
    /// The mine whose own horse cart this is, if it is (NONE: a store's).
    pub mine_cart: u16,
    /// The homeless's place in a tent city: city * CAMP_RING + place
    /// (`tents.rs`), NONE if none.
    pub tent: u16,
    /// Their place among those who work at the same place, by who came
    /// first (0 the first): set at the start of each tick.
    pub rank: u8,
    /// A traveller's horse: 0 none, 1 led along, 2 tied at the inn's rail.
    pub horse: u8,
    pub exit: (f32, f32),
    /// The neighbouring fire, tavern or market this villager has wandered
    /// over to this evening, if any.
    pub stroll: u16,
    /// The last day this villager had ale.
    pub ale_day: u32,
    /// The store a load fetched from another store is being carried to.
    pub drop: u16,
    /// The building this villager last set out from (for the card when one
    /// with a cart is clicked).
    pub from: u16,
    /// What is being carried goes home: fuel, or food for the pantry.
    pub home_load: bool,
    /// The last day this child did a chore.
    pub chore_day: u32,
    /// The dead being carried to a graveyard: by a gravedigger, one at a
    /// time; on a hauler's cart, as many as it holds.
    pub corpses: u8,
    /// Why they do what they do: the last choice made, and the errand taken
    /// on (`explain.rs`). Not saved: made again at the next choice.
    #[serde(skip)]
    pub reason: super::explain::Reason,
    #[serde(skip)]
    pub errand: super::explain::Errand,
    /// A bow of their own, and the arrows for it: how many, and of them
    /// iron-headed (`archers.rs`).
    #[serde(default)]
    pub bow: bool,
    #[serde(default)]
    pub arrows: u8,
    #[serde(default)]
    pub iron_arrows: u8,
    /// Called up the tower this is, flyers being near (`Game::call_up`).
    #[serde(default)]
    pub up: Option<u16>,
    /// Loads set aside when something else was taken up (`take_up`,
    /// `take_load`): each a good, how much, and whether it is still to be
    /// counted as come in. Put into the stores when the villager's turn
    /// is over (`Game::step_npcs`): never just gone.
    #[serde(skip)]
    pub spill: Vec<(Cargo, u8, bool)>,
}

impl Npc {
    pub fn new(id: u32, x: f32, y: f32, born: i32, dies: i32) -> Npc {
        Npc {
            id,
            x,
            y,
            state: State::Wait,
            home: NONE,
            job: NONE,
            pit: NONE,
            site: NONE,
            at: NONE,
            dest: NONE,
            path: Vec::new(),
            next: 0,
            round: Vec::new(),
            cargo: Cargo::Food,
            carry: 0,
            spill: Vec::new(),
            hunger: 0,
            cold: 0,
            fed_day: u32::MAX,
            born,
            dies,
            timer: 0,
            work: 0,
            reaped: 0,
            tx: x,
            ty: y,
            guest: false,
            temp: false,
            worn_out: 0,
            coat: false,
            leave_day: 0,
            party: 0,
            wagon: false,
            back: State::Wait,
            chat_until: 0,
            look: (x, y),
            doze: None,
            lod: 1,
            walked: 0,
            bundle: false,
            cart: 0,
            mine_cart: NONE,
            tent: NONE,
            rank: 0,
            horse: 0,
            exit: (x, y),
            stroll: NONE,
            drop: NONE,
            from: NONE,
            ale_day: u32::MAX,
            home_load: false,
            chore_day: u32::MAX,
            corpses: 0,
            bow: false,
            arrows: 0,
            iron_arrows: 0,
            up: None,
            reason: Default::default(),
            errand: Default::default(),
        }
    }

    pub fn visible(&self) -> bool {
        !matches!(self.state, State::Home | State::Hide | State::Tent)
    }

    /// Children do not work; they grow up after CHILD_DAYS.
    pub fn adult(&self, day: u32) -> bool {
        day as i32 - self.born >= CHILD_DAYS
    }

    /// Sets aside whatever is in hand (`spill`): it is not theirs to carry
    /// any more, and goes into the stores.
    fn set_aside(&mut self) {
        if self.carry > 0 {
            self.spill.push((self.cargo, self.carry, self.drop == NONE && !self.home_load));
            (self.carry, self.drop, self.home_load) = (0, NONE, false);
        }
    }

    /// Takes up `more` of a good, on top of what they hold of it. What
    /// they held of another is set aside, not turned into this one (the
    /// owner, 2026-11-24: a hunter put to foraging with six of meat in
    /// hand had six of forage; the count of both was wrong).
    pub fn take_up(&mut self, cargo: Cargo, more: u8) {
        if self.cargo != cargo {
            self.set_aside();
        }
        (self.cargo, self.carry) = (cargo, self.carry.saturating_add(more));
    }

    /// Takes a new load in hand. Whatever they held is set aside.
    pub fn take_load(&mut self, cargo: Cargo, load: u8) {
        self.set_aside();
        (self.cargo, self.carry) = (cargo, load);
    }

    /// How much they can carry at once: more with a cart.
    pub fn capacity(&self) -> u32 {
        CARRY_MAX as u32 * [1, CART_LOADS, HORSE_CART_LOADS][self.cart as usize]
    }

    /// When their evening ends, against the common hour. Those of one fire
    /// go home in three bands, so the dark ways are walked in company.
    fn bedtime(&self) -> f32 {
        if self.pit == NONE {
            return self.stagger();
        }
        ((hash2(self.pit as u32, self.id % 3, 91) & 255) as f32 / 256.0 - T_EARLY) * T_STAGGER
    }

    /// On the road to the village: walking in, or camped on the way.
    /// Wearing something warm on `day`.
    pub fn dressed(&self, day: u32) -> bool {
        self.worn_out > day as i32
    }

    pub fn on_the_way(&self) -> bool {
        self.state == State::Arrive || (self.state == State::Camp && self.back == State::Arrive)
    }

    /// Their own hours: earlier or later than the common ones.
    fn stagger(&self) -> f32 {
        ((self.id.wrapping_mul(2_654_435_761) >> 24) as f32 / 256.0 - T_EARLY) * T_STAGGER
    }
}

/// What a workshop has made and not yet sent off.
fn b_stored(game: &Game, job: u16) -> u8 {
    game.buildings.get(job as usize).and_then(|b| b.as_ref()).map_or(0, |b| b.stored)
}

/// What a crop gives when it is reaped.
pub fn crop_cargo(crop: u8) -> Cargo {
    [Cargo::Grain, Cargo::Potatoes, Cargo::Hemp, Cargo::Hops, Cargo::Barley][crop as usize]
}

/// What a building keeps in its storage slots for someone to fetch: what a
/// mine digs, a workshop makes, or a farm's second crop.
pub fn output_of(b: &Building) -> Option<Cargo> {
    match b.kind() {
        Kind::Farm => b.sweep.as_ref().and_then(|s| s.second).map(|(crop, ..)| crop_cargo(crop)),
        Kind::Mine => Some(Cargo::Stone),
        // (The logs stacked at a hut for its timber wagon.)
        Kind::Woodcutter => Some(Cargo::Wood),
        Kind::CoalMine => Some(Cargo::Coal),
        Kind::IronMine => Some(Cargo::IronOre),
        Kind::SulphurMine => Some(Cargo::Sulphur),
        Kind::CrystalMine => Some(Cargo::Crystals),
        Kind::PowderMaker => Some(Cargo::Powder),
        Kind::CannonMaker => Some(Cargo::Cannons),
        // (Thunder shells or fire shells, whichever it made last.)
        Kind::BombForge => Some(if b.making == Cargo::ThunderShells { Cargo::ThunderShells } else { Cargo::FireShells }),
        Kind::StoneCircle => Some(Cargo::RuneStones),
        Kind::Mill => Some(Cargo::Flour),
        Kind::Bakery => Some(Cargo::Bread),
        Kind::MushroomFarm => Some(Cargo::Food),
        Kind::Smithy => Some(Cargo::Tools),
        Kind::Well => Some(Cargo::Water),
        Kind::Brewery => Some(Cargo::Ale),
        // (Coats or clothes, whichever it wove last.)
        Kind::Weaver => Some(if b.making == Cargo::Coats { Cargo::Coats } else { Cargo::Clothes }),
        Kind::Spinner => Some(Cargo::Yarn),
        Kind::ClayPit => Some(Cargo::Clay),
        Kind::TileKiln => Some(Cargo::RoofTiles),
        Kind::Potter => Some(Cargo::Pottery),
        Kind::HayCutter => Some(Cargo::Hay),
        // (The wool shorn, waiting in the shed.)
        Kind::SheepFarm => Some(Cargo::Wool),
        Kind::PigFarm => Some(Cargo::Meat),
        Kind::Henhouse => Some(Cargo::Eggs),
        Kind::Carpenter => Some(b.making),
        // (Only ever arms: a smith that has made nothing yet holds the
        // default - barrels - which is never its.)
        Kind::Weaponsmith => Some(b.making).filter(|c| matches!(c, Cargo::Shields | Cargo::Swords | Cargo::Mail)),
        Kind::Woodwright => Some(b.making).filter(|c| matches!(c, Cargo::WoodSpears | Cargo::WoodShields)),
        Kind::Arrowsmith => Some(b.making).filter(|c| matches!(c, Cargo::Bows | Cargo::Arrows | Cargo::WoodArrows | Cargo::Bolts)),
        Kind::Leatherworker => Some(b.making),
        Kind::Tannery => Some(Cargo::Leather),
        Kind::Smelter => Some(Cargo::Iron),
        Kind::CharcoalBurner => Some(Cargo::Coal),
        _ => None,
    }
}

/// Is this guard on the night shift today? Half are, changing over daily.
/// The night shift sleeps by day and keeps the night that follows, until
/// morning.
pub fn night_shift(n: &Npc, day: u32) -> bool {
    (n.id + day).is_multiple_of(2)
}

/// The day whose night it is: in the small hours, still yesterday's.
pub fn night_of(clock: &crate::time::Clock) -> u32 {
    let day = clock.day();
    if clock.day_frac() < 0.5 { day.saturating_sub(1) } else { day }
}

/// A batch of `to` at a carpenter's (`Kind::Carpenter`), else at a
/// weaponsmith's or an arrowsmith's: wood is what is brought to it.
fn ordered(kind: Kind, to: Cargo) -> Recipe {
    match to {
        Cargo::Carts => (Cargo::Wood, Cargo::Carts, 3, 1, CART_TICKS),
        Cargo::HorseCarts => (Cargo::Wood, Cargo::HorseCarts, 5, 1, HORSE_CART_TICKS),
        _ if kind == Kind::Carpenter => (Cargo::Wood, Cargo::Barrels, 1, 2, BARREL_TICKS),
        Cargo::Shields => (Cargo::Wood, Cargo::Shields, 2, 1, SHIELD_TICKS),
        Cargo::Bows => (Cargo::Wood, Cargo::Bows, 2, 1, BOW_TICKS),
        // Nothing is brought for armour: the iron and coal come from the stores.
        Cargo::Mail => (Cargo::Wood, Cargo::Mail, 0, 1, MAIL_TICKS),
        Cargo::Swords => (Cargo::Wood, Cargo::Swords, 0, 1, SWORD_TICKS),
        Cargo::WoodArrows => (Cargo::Wood, Cargo::WoodArrows, 1, 1, WOOD_ARROW_TICKS),
        Cargo::WoodSpears => (Cargo::Wood, Cargo::WoodSpears, 1, 1, WOOD_SPEAR_TICKS),
        Cargo::WoodShields => (Cargo::Wood, Cargo::WoodShields, 2, 1, WOOD_SHIELD_TICKS),
        Cargo::Bolts => (Cargo::Wood, Cargo::Bolts, 1, 1, BOLT_TICKS),
        _ => (Cargo::Wood, Cargo::Arrows, 1, 1, ARROW_TICKS),
    }
}

/// Every batch a kind of building can make, as its card's recipe band
/// shows it - for the build menu's tip: a workshop's recipe, or each it
/// may brew or make on order; a mine's batch (nothing brought); the
/// charcoal kiln's burn.
/// The bomb forge's second recipe (magic-plan.md): THUNDER_IRON iron ingots
/// into THUNDER_BATCH thunder shells, with a barrel of powder and a rune stone
/// (`extras`).
const THUNDER_RECIPE: Recipe = (Cargo::Iron, Cargo::ThunderShells, THUNDER_IRON, THUNDER_BATCH, SHELL_TICKS);

pub fn recipes(kind: Kind) -> Vec<Recipe> {
    match kind {
        // (Its thunder shells too, with magic: `config::MAGIC`.)
        Kind::BombForge if MAGIC => vec![recipe(kind).unwrap_or(THUNDER_RECIPE), THUNDER_RECIPE],
        Kind::Brewery => [Cargo::Honey, Cargo::Potatoes].map(|from| (from, Cargo::Ale, 2, 2, BREW_TICKS)).to_vec(),
        Kind::Carpenter | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright => super::order_goods(kind).iter().map(|&to| ordered(kind, to)).collect(),
        Kind::Weaver => vec![weave(Cargo::Coats), weave(Cargo::Clothes)],
        Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine => {
            let c = match kind {
                Kind::Mine => Cargo::Stone,
                Kind::CoalMine => Cargo::Coal,
                Kind::SulphurMine => Cargo::Sulphur,
                Kind::CrystalMine => Cargo::Crystals,
                _ => Cargo::IronOre,
            };
            vec![(c, c, 0, MINE_BATCH, MINE_TICKS * MINE_BATCH as u32)]
        }
        Kind::CharcoalBurner => vec![(Cargo::Wood, Cargo::Coal, KILN_WOOD as u8, KILN_COAL as u8, KILN_DAYS * DAY_TICKS)],
        _ => recipe(kind).into_iter().collect(),
    }
}

/// What a workshop makes of what: (goods in, goods out, units in, units out,
/// ticks of work per batch).
pub fn recipe(kind: Kind) -> Option<Recipe> {
    match kind {
        Kind::Mill => Some((Cargo::Grain, Cargo::Flour, MILL_BATCH, MILL_BATCH, MILL_TICKS * MILL_BATCH as u32)),
        // (Wool, or hemp when there is no wool: `Game::recipe_of`.)
        Kind::Spinner => Some((Cargo::Wool, Cargo::Yarn, 1, 1, SPIN_TICKS)),
        // (Coats first: `Game::recipe_of`.)
        Kind::Weaver => Some(weave(Cargo::Clothes)),
        // A clay pit needs nothing brought to it; a tile kiln a unit of wood
        // a batch besides (`extras`).
        Kind::ClayPit => Some((Cargo::Clay, Cargo::Clay, 0, CLAY_BATCH, CLAY_TICKS * CLAY_BATCH as u32)),
        Kind::TileKiln => Some((Cargo::Clay, Cargo::RoofTiles, 2, 2, TILE_TICKS)),
        Kind::Potter => Some((Cargo::Clay, Cargo::Pottery, 2, 2, POT_TICKS)),
        Kind::Bakery => Some((Cargo::Flour, Cargo::Bread, 2, 3, BAKE_TICKS)),
        Kind::MushroomFarm => Some((Cargo::Wood, Cargo::Food, MUSHROOM_WOOD, MUSHROOM_FOOD, MUSHROOM_TICKS)),
        Kind::Smithy => Some((Cargo::Iron, Cargo::Tools, 1, 2, TOOL_TICKS)),
        // (And a unit of coal for each, brought to it.)
        Kind::Smelter => Some((Cargo::IronOre, Cargo::Iron, SMELT_BATCH, SMELT_BATCH, SMELT_TICKS * SMELT_BATCH as u32)),
        Kind::Leatherworker => Some((Cargo::Leather, Cargo::LeatherArmour, 2, 1, LEATHER_TICKS)),
        // (And a unit of wood for each batch, brought to it: the bark.)
        Kind::Tannery => Some((Cargo::Hides, Cargo::Leather, 3, 3, TAN_TICKS)),
        // A well needs nothing brought to it.
        Kind::Well => Some((Cargo::Water, Cargo::Water, 0, 1, WELL_TICKS)),
        // Black powder (`extras` for the rest of each): sulphur into a
        // barrel of powder; iron ingots into fire shells, and into a cannon.
        Kind::PowderMaker => Some((Cargo::Sulphur, Cargo::Powder, POWDER_SULPHUR, 1, POWDER_TICKS)),
        Kind::BombForge => Some((Cargo::Iron, Cargo::FireShells, SHELL_BATCH, SHELL_BATCH, SHELL_TICKS)),
        // (A crystal infused with a unit of ale: `extras`.)
        Kind::StoneCircle => Some((Cargo::Crystals, Cargo::RuneStones, 1, 1, INFUSE_TICKS)),
        Kind::CannonMaker => Some((Cargo::Iron, Cargo::Cannons, CANNON_IRON, 1, CANNON_TICKS)),
        _ => None,
    }
}

/// A weaver's batch: 2 yarn into a coat (a unit of leather besides,
/// `extras`) or a set of clothes.
fn weave(to: Cargo) -> Recipe {
    (Cargo::Yarn, to, 2, 1, if to == Cargo::Coats { COAT_TICKS } else { WEAVE_TICKS })
}

/// A workshop's recipe: (goods in, goods out, units in, units out, ticks per batch).
pub type Recipe = (Cargo, Cargo, u8, u8, u32);

/// The ticks a batch takes at this workshop at a plain pace: a mill on the
/// water is driven by its wheel, steady and fast; a windmill turns as fast
/// as the wind lets it; a well on a spring fills faster.
fn shop_ticks(b: &Building, ticks: u32, clock: &crate::time::Clock) -> u32 {
    match b.kind() {
        Kind::Mill if b.water <= MILL_WATER => ticks / 2,
        Kind::Well if b.water <= WELL_SOURCE => ticks / SOURCE_FACTOR,
        Kind::Mill => {
            let (strength, _) = clock.wind();
            (ticks as f32 / (WIND_MILL.0 + (WIND_MILL.1 - WIND_MILL.0) * strength)) as u32
        }
        _ => ticks,
    }
}

/// As much as a building's storage slots hold.
const SLOTS_FULL: u8 = MINE_SLOTS * SLOT_UNITS;
/// What is eaten, in the order it is eaten: what keeps least first - meat
/// and fish, then bread, then whatever else is in store - wheat and flour as
/// porridge. (Honey is for the brewery, no longer eaten.)
pub const MEALS: [Cargo; 8] = [Cargo::Meat, Cargo::Fish, Cargo::Eggs, Cargo::Bread, Cargo::Food, Cargo::Potatoes, Cargo::Grain, Cargo::Flour];

/// What pigs eat: any food but meat (owner, 2026-11-20), in the order it is
/// fed to them - the plainest first.
pub const PIG_FEED: [Cargo; 6] = [Cargo::Grain, Cargo::Potatoes, Cargo::Food, Cargo::Flour, Cargo::Fish, Cargo::Bread];

impl Game {
    pub(super) fn step_npcs(&mut self) {
        let (wake, evening, sleep) = self.clock.schedule();
        let mut now = Now {
            t: self.clock.day_frac(),
            day: self.clock.day(),
            tick: self.clock.tick,
            wake,
            evening,
            sleep,
            bed: (sleep + PORCH_TIME).min(0.97),
            deep_snow: self.clock.snow() > 0.5,
            road: Vec::new(),
        };
        // (The soldiers count too: they eat from the stores, and before
        // households - 2026-11-21.)
        // (Food in the stores: what is on the markets' stalls is not to be
        // carried home, and with all of it there households walked to the
        // hall at midnight for none - the audit, 2026-11-24.)
        self.pantry_spare = Cargo::EDIBLE.iter().map(|&c| self.stock(c)).sum::<u32>() > (self.npcs.len() + self.soldiers.len()) as u32 * PANTRY_DAYS;
        // By day, a spot chosen for a camp nobody came to is forgotten.
        if now.t >= now.wake && now.t < now.sleep - CAMP_LOOK {
            self.camps.retain(|c| c.people > 0);
        }
        // (Each one's place among their workmates, while they can all be seen
        // - counted every 20 ticks: a sort of everyone is not worth doing every tick.)
        if now.tick.is_multiple_of(20) {
            let mut staff: Vec<(u16, u32, usize)> = self.npcs.iter().enumerate().filter(|(_, n)| n.job != NONE).map(|(i, n)| (n.job, n.id, i)).collect();
            staff.sort_unstable();
            for k in 0..staff.len() {
                let rank = if k > 0 && staff[k - 1].0 == staff[k].0 { self.npcs[staff[k - 1].2].rank.saturating_add(1) } else { 0 };
                self.npcs[staff[k].2].rank = rank;
            }
        }
        self.carting = self.npcs.iter().filter(|n| n.state == State::Cart).count() as u32;
        // (A forester at the stones round the hut is at its own work.)
        self.stone_hands = self.npcs.iter().filter(|n| matches!(n.state, State::ToStones | State::Stones) && n.site == NONE && self.kind_of(n.job) != Some(Kind::Woodcutter)).count() as u32;
        let mut npcs = std::mem::take(&mut self.npcs);
        // Who is on the road far from the town (`Now::road`) - looked for in
        // the same pass over everyone that moves the walkers ahead.
        let (centre, mut road) = (self.centre(), Vec::new());
        let on_road = |m: &Npc| {
            if m.party > 0 && matches!(m.state, State::Arrive | State::Leave) && (m.x - centre.0).hypot(m.y - centre.1) > CAMP_FAR {
                road.push((m.party, m.x, m.y));
            }
        };
        let plain = self.plain & super::PLAIN_CORES != 0;
        if plain {
            npcs.iter().for_each(on_road);
        } else {
            self.walk_ahead_and(&mut npcs, now.tick, now.deep_snow, on_road);
        }
        now.road = road;
        let view = self.view.filter(|_| self.lod);
        let mut i = 0;
        while i < npcs.len() {
            // Off screen, or too small to see: only on their turn, standing
            // for the ticks between (`turn_of`; moved ahead, the pass over
            // everyone has settled it).
            if plain {
                npcs[i].lod = turn_of(view.as_ref(), &npcs[i], now.tick);
            }
            if npcs[i].lod == 0 {
                i += 1;
                continue;
            }
            let alive = self.step_npc(&mut npcs[i], &now);
            // What they set aside to take up something else goes into the
            // stores (`Npc::take_up`).
            if !npcs[i].spill.is_empty() {
                let hall = self.hall.unwrap_or(NONE);
                for (cargo, load, fresh) in std::mem::take(&mut npcs[i].spill) {
                    let put = self.put_whole(hall, cargo, load as u32);
                    if fresh {
                        self.tally(cargo, put, 0);
                    }
                }
            }
            if alive {
                i += 1;
            } else {
                let gone = npcs.swap_remove(i);
                self.release(&gone);
                // A traveller who walked on is no loss.
                if gone.state != State::Gone {
                    self.starved += 1;
                    self.lay_out(gone.x, gone.y);
                    self.lose(super::remember::Loss::Starved, gone.x, gone.y);
                }
            }
        }
        self.npcs = npcs;
    }

    /// Goes to stand by a site near by where people are building, turned to
    /// it: a little way off, on the side they come from.
    fn watch_site(&mut self, n: &mut Npc) -> bool {
        let Some(b) = self.site_at_work(n.x, n.y, WATCH_REACH) else { return false };
        let (cx, cy, r) = (b.pose.x, b.pose.y, b.kind().radius() + 7.0);
        let d = (n.x - cx).hypot(n.y - cy).max(1.0);
        let (ux, uy) = self.unit();
        let (tx, ty) = (cx + (n.x - cx) / d * r + ux * 4.0, cy + (n.y - cy) / d * r + uy * 4.0);
        if !self.open_px(tx, ty) {
            return false;
        }
        (n.tx, n.ty, n.look) = (tx, ty, (cx, cy));
        true
    }

    /// At work by a bench: now and then, down on it for a while - unless the
    /// village is short of food or of wood.
    fn takes_break(&mut self, n: &mut Npc, tick: u64) -> bool {
        if !hash2(n.id, (tick / 20) as u32, 81).is_multiple_of(BREAK_ODDS) {
            return false;
        }
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return false };
        let seats = b.kind().seats();
        let short = self.edible() < self.pop as u32 * FOOD_SHORT_DAYS || self.wood < self.hearths as u32 * 2;
        if b.kind().bench().is_none() || seats.is_empty() || short {
            return false;
        }
        let ((u, v), (lu, lv)) = seats[n.id as usize % seats.len()];
        let (seat, look) = (b.pose.world(u, v), b.pose.world(lu, lv));
        if !self.open_px(seat.0, seat.1) {
            return false;
        }
        (n.tx, n.ty, n.look) = (seat.0, seat.1, look);
        (n.state, n.chat_until) = (State::Rest, tick + BREAK_TICKS);
        true
    }

    /// A traveller's horse tied at the inn is untied, to be led on.
    fn untie(&mut self, n: &mut Npc) {
        if n.horse == 2 {
            n.horse = 1;
            if let Some(Some(b)) = self.buildings.get_mut(n.at as usize) {
                b.tied = b.tied.saturating_sub(1);
            }
        }
    }

    /// Which of its dock's boats is a fisher's: by their order among the
    /// dock's fishers, so each keeps their own.
    pub(super) fn boat_of(&self, n: &Npc) -> usize {
        n.rank as usize
    }

    /// Takes a cart from a store for the hauler: a horse cart, if `horses`,
    /// while one of the spare horses fed today is free to draw it, else a
    /// hand cart.
    fn take_cart(&mut self, n: &mut Npc, store: u16, horses: bool) {
        if n.cart > 0 {
            return;
        }
        let horse = horses && self.horse_free(store);
        let (cargo, kind) = if horse { (Cargo::HorseCarts, 2) } else { (Cargo::Carts, 1) };
        if self.take(store, cargo, 1) == 1 {
            n.cart = kind;
            self.carts_out[kind as usize - 1] += 1;
            if let Some(Some(b)) = self.buildings.get_mut(store as usize).filter(|_| kind == 2) {
                b.horses -= 1;
            }
        }
    }

    /// Can a horse cart go out from this store: one standing there with a
    /// horse kept there to draw it, fed today - and no more out than the fed
    /// spare horses (2026-11-24: a horse come to a center already fed that
    /// morning once drew one unfed).
    fn horse_free(&self, store: u16) -> bool {
        self.carts_out[1] < self.spare_horses && self.buildings.get(store as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.horses > 0 && b.horsed && b.goods[Cargo::HorseCarts as usize] > 0)
    }

    /// Puts the hauler's cart into a store, if it has room for one.
    pub(super) fn return_cart(&mut self, n: &mut Npc, store: u16) {
        let cargo = if n.cart == 2 { Cargo::HorseCarts } else { Cargo::Carts };
        // A horse cart goes back only where its horse can be kept.
        let keeps = self.kind_of(store).is_some_and(|k| matches!(k, Kind::Logistics | Kind::TownHall));
        if n.cart == 0 || n.mine_cart != NONE || (n.cart == 2 && !keeps) || self.put(store, cargo, 1) != 1 {
            return;
        }
        self.carts_out[n.cart as usize - 1] -= 1;
        if n.cart == 2
            && let Some(Some(b)) = self.buildings.get_mut(store as usize)
        {
            b.horses = b.horses.saturating_add(1);
        }
        n.cart = 0;
    }

    /// Where a logistics hauler with no cart gets one: its center while that
    /// has one to take - a hand cart, or a horse cart with a horse fed today
    /// to draw it (a horse cart with no horse would bring the hauler back for
    /// it again and again) - else the nearest store with a hand cart (one
    /// taken off by a hauler gone to other work and left where its load was
    /// delivered).
    fn cart_for(&self, n: &Npc) -> Option<u16> {
        let has = |i: u16, c: Cargo| self.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && b.goods[c as usize] > 0);
        let drawn = self.carts_out[1] < self.spare_horses && self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.horses > 0 && b.horsed);
        if has(n.job, Cargo::Carts) || (drawn && has(n.job, Cargo::HorseCarts)) {
            return Some(n.job);
        }
        let d = |i: u16| self.buildings[i as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - n.x).hypot(b.pose.y - n.y));
        self.stores.iter().copied().filter(|&s| has(s, Cargo::Carts)).min_by(|&a, &b| d(a).total_cmp(&d(b)))
    }

    /// Whether a store has room for a cart of this kind (1 hand, 2 horse).
    fn shed_room(&self, store: u16, cart: u8) -> bool {
        let c = if cart == 2 { Cargo::HorseCarts } else { Cargo::Carts } as usize;
        self.buildings.get(store as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.goods[c] < b.room(c))
    }

    /// The nearest logistics center with room for another horse cart.
    fn cart_shed(&self, n: &Npc) -> Option<u16> {
        let room = |b: &Building| b.built && b.kind() == Kind::Logistics && b.goods[Cargo::HorseCarts as usize] < b.room(Cargo::HorseCarts as usize);
        (0..self.buildings.len())
            .filter(|&i| self.buildings[i].as_ref().is_some_and(room))
            .min_by(|&a, &b| {
                let d = |i: usize| self.buildings[i].as_ref().map_or(f32::MAX, |b| (b.pose.x - n.x).hypot(b.pose.y - n.y));
                d(a).total_cmp(&d(b))
            })
            .map(|i| i as u16)
    }

    fn far_from_town(&self, n: &Npc) -> bool {
        let (x, y) = self.centre();
        (n.x - x).hypot(n.y - y) > CAMP_FAR
    }

    /// The group's camp, or the clearing it has found for one, if within
    /// CAMP_STOP: nobody walks far to it - those further on at dark camp
    /// where they are.
    fn party_camp(&self, n: &Npc) -> Option<usize> {
        // (The nearest of them: a group strung out along the road may have
        // more than one, and one felling at the edge of its own must not
        // drift into the next.)
        let away = |c: &super::Camp| (c.x - n.x).hypot(c.y - n.y);
        (0..self.camps.len()).filter(|&k| (self.camps[k].party == n.party || (n.party > 0 && self.camps[k].guests.contains(&n.party))) && away(&self.camps[k]) < CAMP_STOP).min_by(|&a, &b| away(&self.camps[a]).total_cmp(&away(&self.camps[b])))
    }

    /// How far a point is from the map's nearest edge.
    fn edge_room(&self, x: f32, y: f32) -> f32 {
        let size = self.world.size as f32;
        x.min(y).min(size - x).min(size - y)
    }

    /// Another group's camp within CAMP_JOIN that is further from the map's
    /// edge than this one of a group is, and that they can walk straight to
    /// (the nearest such): they join it, as its guests - unless their own
    /// group has camped already.
    fn join_camp(&mut self, n: &Npc) -> Option<usize> {
        if n.party == 0 || self.camps.iter().any(|c| c.party == n.party && c.people > 0) {
            return None;
        }
        let edge = self.edge_room(n.x, n.y);
        let away = |c: &Camp| (c.x - n.x).hypot(c.y - n.y);
        let k = (0..self.camps.len())
            .filter(|&k| {
                let c = &self.camps[k];
                c.party != n.party && away(c) < CAMP_JOIN && self.edge_room(c.x, c.y) > edge && (c.guests.contains(&n.party) || c.guests.contains(&0)) && self.clear_walk((n.x, n.y), (c.x, c.y))
            })
            .min_by(|&a, &b| away(&self.camps[a]).total_cmp(&away(&self.camps[b])))?;
        let c = &mut self.camps[k];
        if !c.guests.contains(&n.party) {
            let free = c.guests.iter().position(|&g| g == 0)?;
            c.guests[free] = n.party;
        }
        Some(k)
    }

    /// Another group on the road (`Now::road`) within CAMP_JOIN, further
    /// from the map's edge: this one's will join its camp rather than look
    /// for a clearing of its own.
    fn group_ahead(&self, n: &Npc, road: &[(u32, f32, f32)]) -> bool {
        let edge = self.edge_room(n.x, n.y);
        n.party > 0 && road.iter().any(|&(party, x, y)| party != n.party && (x - n.x).hypot(y - n.y) < CAMP_JOIN && self.edge_room(x, y) > edge)
    }

    /// Crown pixels on the ground a camp at (x, y) would take, counted every
    /// other pixel.
    pub fn trees_on(&self, x: f32, y: f32) -> u32 {
        let r = CAMP_ROOM as i32;
        let mut trees = 0;
        for dy in (-r..=r).step_by(2) {
            for dx in (-r..=r).step_by(2) {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if dx * dx + dy * dy <= r * r && self.world.inside(px, py) && self.world.canopy[self.world.idx(px as usize, py as usize)] != 0 {
                    trees += 1;
                }
            }
        }
        trees
    }

    /// In the hour before dark, a group looks for a clearing to camp in:
    /// along its own road ahead, out to CAMP_LOOK_REACH, and up to CAMP_ASIDE
    /// either side of it, where it can walk straight to from the road. The
    /// first found is the group's camp. True once this one of it is within
    /// CAMP_STOP of it: they stop there, the others as they come by.
    fn look_for_camp(&mut self, n: &Npc, road: &[(u32, f32, f32)]) -> bool {
        // Another group's camp near, further from the edge: they go to it;
        // another group near, further from the edge, not camped yet: they
        // wait for it to.
        if self.join_camp(n).is_some() {
            return true;
        }
        if self.group_ahead(n, road) {
            return false;
        }
        if let Some(c) = self.camps.iter().find(|c| c.party == n.party && c.trees == 0) {
            return (c.x - n.x).hypot(c.y - n.y) < CAMP_STOP;
        }
        let (mut along, mut prev) = (0.0, (n.x, n.y));
        for i in n.next..n.path.len() {
            let p = n.path[i];
            along += (p.0 - prev.0).hypot(p.1 - prev.1);
            prev = p;
            if along > CAMP_LOOK_REACH {
                break;
            }
            if (i - n.next) % 3 != 0 {
                continue;
            }
            let q = n.path.get(i + 1).copied().unwrap_or((p.0 + 1.0, p.1));
            let d = (q.0 - p.0).hypot(q.1 - p.1).max(0.001);
            let side = (-(q.1 - p.1) / d, (q.0 - p.0) / d);
            for off in [0.0, 20.0, -20.0, CAMP_ASIDE, -CAMP_ASIDE] {
                let spot = (p.0 + side.0 * off, p.1 + side.1 * off);
                if self.open_px(spot.0, spot.1) && self.clear_walk(p, spot) && self.trees_on(spot.0, spot.1) == 0 {
                    self.camps.push(Camp { x: spot.0, y: spot.1, party: n.party, people: 0, trees: 0, logs: 0, guests: [0; 3] });
                    return (spot.0 - n.x).hypot(spot.1 - n.y) < CAMP_STOP;
                }
            }
        }
        false
    }

    /// One tick chopping up a felled tree where it lies, its stump at (tx,
    /// ty): as long again as felling it, then its wood - by its crown's size
    /// - is the chopper's to carry, it is gone from the map, and a forester's
    /// hut notes the spot to plant. Evening, or the wood no longer wanted,
    /// leaves it lying, to be found again (`find_tree`).
    fn buck(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let cutter = self.kind_of(n.job) == Some(Kind::Woodcutter);
        let burner = self.kind_of(n.job) == Some(Kind::CharcoalBurner) && self.has_work(n.job);
        let farmer = self.kind_of(n.job) == Some(Kind::Farm) && self.has_work(n.job);
        // (Felling for the stores, left off for a site waiting for builders.)
        let wanted = if farmer { true } else if cutter || burner { self.has_work(n.job) } else { self.wood_wanted() && !self.builders_wanted };
        let Some(cell) = self.world.trunk_at(n.tx, n.ty) else { return self.rethink(n, phase, day) };
        if phase != Phase::Day || !wanted {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 1.0) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        let Some(t) = self.world.tree(cell) else { return self.rethink(n, phase, day) };
        self.world.set_tree(cell, None);
        let wood = t.wood();
        n.take_up(Cargo::Wood, wood);
        // (Nothing is planted again on the land of a farm short of room.)
        let farm_land = self.farm_wanting_room(t.cx(), t.cy()).is_some();
        if cutter && let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.count_made(Cargo::Wood, wood as u32);
            if !farm_land {
                b.note_work(t.cx(), t.cy());
            }
            b.since_stone = b.since_stone.saturating_add(1);
        }
        // (A farm's land cleared: logged as the farm's wood, for its card.)
        if farmer && let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.cleared_today += wood as u32;
            b.note_made(Cargo::Wood, wood as u32);
            self.tally(Cargo::Wood, wood as u32, 0);
        }
        self.note_cleared(t.cx(), t.cy(), t.r());
        // A farmer carries it to the barn, and on to the next.
        if farmer && self.route_hub(n, n.job) {
            n.state = State::ToWork;
            return;
        }
        // On to another lying close by, or the next tree to fell.
        let ticks = self.fell_ticks(n);
        if n.carry >= WOOD_CARRY || farmer {
            return self.rethink(n, phase, day);
        }
        if let Some(next) = self.world.trunk_near(n.x, n.y, 26.0).and_then(|c| self.world.tree(c)) {
            (n.tx, n.ty, n.timer) = (next.cx(), next.cy(), ticks);
        } else if let Some(spot) = self.tree_near(n.x, n.y, !cutter) {
            (n.tx, n.ty, n.state, n.timer) = (spot.0, spot.1, State::Chop, ticks);
        } else {
            self.rethink(n, phase, day);
        }
    }

    /// A grown-up at a camp with more than CAMP_TREES_LEFT of its ground under
    /// trees fells the nearest: walks to it, and after CHOP_TICKS brings it
    /// down. True while at it.
    fn fell_for_camp(&mut self, n: &mut Npc) -> bool {
        // (A rider stays with the horse.)
        if n.horse == 1 {
            return false;
        }
        let Some(k) = self.party_camp(n).filter(|&k| self.camps[k].trees > CAMP_TREES_LEFT || (n.timer > 0 && self.camps[k].trees > 0)) else { return false };
        let (cx, cy) = (self.camps[k].x, self.camps[k].y);
        if n.timer == 0 {
            // The nearest crown on the camp's ground.
            let r = CAMP_ROOM as i32;
            let w = &self.world;
            let tree = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).filter(|&(dx, dy)| dx * dx + dy * dy <= r * r).map(|(dx, dy)| (cx as i32 + dx, cy as i32 + dy)).filter(|&(x, y)| w.inside(x, y) && w.canopy[w.idx(x as usize, y as usize)] != 0).min_by_key(|&(x, y)| (x as f32 - n.x).hypot(y as f32 - n.y) as i32);
            let Some((x, y)) = tree else {
                self.camps[k].trees = 0;
                return false;
            };
            (n.tx, n.ty, n.timer) = (x as f32 + 0.5, y as f32 + 0.5, CHOP_TICKS);
            return true;
        }
        if !self.drift(n, 1.0) {
            return true;
        }
        n.timer -= 1;
        if n.timer == 0 {
            let wood = self.fell(n.tx, n.ty);
            let trees = self.trees_on(cx, cy);
            let c = &mut self.camps[k];
            (c.logs, c.trees) = (c.logs.saturating_add(wood), trees);
        }
        true
    }

    /// Stops for the night: at the group's camp - or the clearing found for
    /// it - if there is one near, else at another group's to join
    /// (`join_camp`), else a new one where they are: the spot with fewest
    /// trees within CAMP_ASIDE that they can walk straight to. With a group
    /// ahead not camped yet (`group_ahead`), they walk on until it has.
    fn make_camp(&mut self, n: &mut Npc, road: &[(u32, f32, f32)]) {
        let joined = self.party_camp(n).or_else(|| self.join_camp(n));
        if joined.is_none() && self.group_ahead(n, road) {
            return;
        }
        let k = joined.unwrap_or_else(|| {
            let mut best = (self.trees_on(n.x, n.y), n.x, n.y);
            for r in [CAMP_ASIDE / 2.0, CAMP_ASIDE] {
                for &(ux, uy) in super::camp::ROUND.iter().step_by(2) {
                    let (x, y) = (n.x + ux * r, n.y + uy * r);
                    if self.open_px(x, y) && self.clear_walk((n.x, n.y), (x, y)) {
                        let trees = self.trees_on(x, y);
                        if trees < best.0 {
                            best = (trees, x, y);
                        }
                    }
                }
            }
            self.camps.push(Camp { x: best.1, y: best.2, party: n.party, people: 0, trees: best.0, logs: 0, guests: [0; 3] });
            self.camps.len() - 1
        });
        let camp = &mut self.camps[k];
        // Round the fire, each a little further along.
        let a = camp.people as f32 * 2.4;
        (n.tx, n.ty) = (camp.x + a.cos() * 7.0, camp.y + a.sin() * 7.0);
        camp.people += 1;
        (n.back, n.state, n.timer) = (n.state, State::Camp, 0);
    }

    /// Morning: on along the road. The camp is struck when the last has
    /// left it; the logs felled for it that the fire did not take are left
    /// lying there.
    fn break_camp(&mut self, n: &mut Npc) {
        if let Some(k) = self.party_camp(n) {
            self.camps[k].people = self.camps[k].people.saturating_sub(1);
            if self.camps[k].people == 0 {
                let c = self.camps.swap_remove(k);
                if c.logs > CAMP_FIRE_LOGS {
                    let day = self.clock.day();
                    self.logs_lying.push(super::remember::Logs { x: c.x, y: c.y, day, count: c.logs - CAMP_FIRE_LOGS });
                }
            }
        }
        n.state = n.back;
    }

    /// Frees the villager's bed, job and errand.
    pub(super) fn release(&mut self, n: &Npc) {
        // What they carried, and a store's cart they pulled, go into the
        // stores: nothing made is gone with the one who had it in hand
        // (the owner, 2026-11-24; till then a hauler let go to be a soldier
        // took cart and load out of the world). A horse cart's horse goes
        // home. (A household's own load, a traveller's, are theirs.)
        let hall = self.hall.unwrap_or(NONE);
        if n.carry > 0 && !n.home_load && !n.guest {
            let put = self.put_whole(hall, n.cargo, n.carry as u32);
            if n.drop == NONE {
                self.tally(n.cargo, put, 0);
            }
        }
        if n.cart > 0 {
            self.carts_out[n.cart as usize - 1] -= 1;
            if n.mine_cart == NONE {
                self.put_whole(hall, if n.cart == 2 { Cargo::HorseCarts } else { Cargo::Carts }, 1);
            }
        }
        if n.cart == 2 {
            self.horses -= 1;
            self.stable_horse((n.x, n.y));
        }
        // (A mine's own cart is lost with them; the mine is sent another horse.)
        if let Some(Some(b)) = self.buildings.get_mut(n.mine_cart as usize) {
            b.cart_away = false;
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
            b.builders = b.builders.saturating_sub(1);
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.home as usize) {
            b.residents = b.residents.saturating_sub(1);
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.workers = b.workers.saturating_sub(1);
        }
    }

    /// Returns false when the villager has starved.
    fn step_npc(&mut self, n: &mut Npc, now: &Now) -> bool {
        // Cut down by the dead, or walked on out of the world.
        if n.state == State::Gone {
            return false;
        }
        // The days gone by without a supper count as hunger wherever they
        // are: one who cannot reach food - stuck on a mountainside - starves
        // like the rest (owner, 2026-11-21). (A newcomer counts from the day
        // after they came; a guest, who is not sent to suppers, is not
        // counted.)
        // (Nor are the days on the road in: they eat what they brought,
        // and count from the day they arrive - the audit, 2026-11-24:
        // groups two nights out in the snow stood two days without food in
        // their camp, and walked in half starved.)
        if n.fed_day == u32::MAX || n.on_the_way() {
            if now.day > 0 {
                n.fed_day = now.day - 1;
            }
        } else if !n.guest {
            let missed = now.day.saturating_sub(n.fed_day + 1).min(u8::MAX as u32) as u8;
            n.hunger = n.hunger.max(missed);
        }
        // Dozing: nothing to do yet, so nothing is worked out.
        if let Some((until, state)) = n.doze {
            // (A guard is woken when the town is attacked.)
            if now.tick < until && n.state == state && !(self.alarm && self.hall == Some(n.job) && n.adult(now.day)) {
                return n.hunger < STARVE_DAYS;
            }
            n.doze = None;
        }
        let o = n.stagger();
        let bed = now.sleep + n.bedtime();
        // An inn-goer's evening runs on INN_LATE past their bedtime - on past
        // midnight, if it falls so (`Game::evening_end`). (Asked only then.)
        let late = (now.t >= bed || now.t < now.wake + o) && {
            let end = bed + INN_LATE;
            ((now.t >= bed && now.t < end) || (end > 1.0 && now.t < end - 1.0)) && self.inn_goer(n, now.day)
        };
        // (A builder on a wall's site works on WALL_OVERTIME past the evening.)
        let overtime = if self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.built && b.kind().laid()) { WALL_OVERTIME } else { 0.0 };
        let phase = if late {
            Phase::Evening
        } else if now.t < now.wake + o || now.t >= bed {
            Phase::Night
        } else if now.t < now.evening + o + overtime {
            Phase::Day
        } else {
            Phase::Evening
        };
        // (A step standing for several ticks counts as a turn if one fell among them.)
        let k = n.lod.max(1) as u64;
        let at = now.tick + n.id as u64;
        let crossed = move |every: u64| if k == 1 { at.is_multiple_of(every) } else { at / every != at.saturating_sub(k) / every };
        let my_turn = if k == 1 { (now.tick + n.id as u64).is_multiple_of(20) } else { crossed(20) };
        // The guards on the night shift are up when everyone else is abed.
        // (And all of them while the town is attacked: `Game::alarm`.)
        let watch = self.hall == Some(n.job) && (night_shift(n, night_of(&self.clock)) || self.alarm);
        // Nobody walks the roads by night: far from the village, they camp.
        // (By the sun, not their own hours, so a group stops as one.)
        let dark = now.t >= now.sleep || now.t < now.wake;
        // In the hour before dark they look for a clearing, and stop at the
        // first found; at dark, they camp at the clearest spot they saw.
        let dusk = !dark && now.t >= now.sleep - CAMP_LOOK;
        if matches!(n.state, State::Arrive | State::Leave) && self.far_from_town(n) && (dark || (dusk && my_turn && self.look_for_camp(n, &now.road))) {
            self.make_camp(n, &now.road);
        }
        // A farmer, forester or miner at work wears down a tool.
        if matches!(n.state, State::Work | State::Chop | State::Buck) && !(self.clock.season() == WINTER && self.kind_of(n.job) == Some(Kind::Farm)) {
            self.wear_tools(n.job, k as u32);
        }
        match n.state {
            State::Camp => {
                // Trees on the camp's ground are felled by the grown-ups first.
                // (Those joining another group's camp walk to it at a walk.)
                if !(n.adult(now.day) && self.fell_for_camp(n)) {
                    let pace = if (n.tx - n.x).hypot(n.ty - n.y) > CAMP_ROOM { NPC_SPEED } else { 0.6 };
                    self.drift(n, pace);
                }
                if !(dark || dusk) {
                    self.break_camp(n);
                }
            }
            State::Chat | State::Cheer => {
                if now.tick >= n.chat_until {
                    n.state = n.back;
                } else {
                    n.doze = Some((n.chat_until, n.state));
                }
            }
            State::Rest => {
                self.drift(n, 0.8);
                if now.tick >= n.chat_until {
                    // Back to it.
                    n.state = State::Wait;
                    n.timer = 0;
                }
            }
            State::Home => {
                if (phase != Phase::Night || watch) && my_turn {
                    self.decide(n, phase, now.day);
                } else if phase == Phase::Night && !watch {
                    n.doze = Some((now.tick + ticks_to(now.t, now.wake + o), State::Home));
                }
            }
            State::Tent => {
                if (phase != Phase::Night || watch) && my_turn {
                    self.decide(n, phase, now.day);
                } else if phase == Phase::Night && !watch {
                    n.doze = Some((now.tick + ticks_to(now.t, now.wake + o), State::Tent));
                }
            }
            State::Porch => {
                // Late: in for the night - stepping over to the door first.
                let late = phase == Phase::Night && !watch && (now.t >= now.bed + o || now.t < now.wake + o);
                if late && let Some(Some(home)) = self.buildings.get(n.home as usize) {
                    (n.tx, n.ty) = home.door_px();
                }
                let at_door = self.drift(n, 0.4);
                if my_turn {
                    if phase != Phase::Night || watch {
                        self.decide(n, phase, now.day);
                    } else if late && at_door {
                        n.state = State::Home;
                    }
                }
            }
            State::Play => {
                // Children run about, never still for long, from first light
                // until they are called in - and then run home to the door.
                let called = now.t >= now.bed + o || now.t < now.wake + o;
                if called && let Some(Some(home)) = self.buildings.get(n.home as usize) {
                    (n.tx, n.ty) = home.door_px();
                    if self.drift(n, 1.6) {
                        n.state = State::Home;
                    }
                    return n.hunger < STARVE_DAYS && n.state != State::Gone;
                }
                // Re-aimed on arrival (after a breath), and every so often on
                // the way, so the gang moves as one as its meeting point wanders.
                let arrived = self.drift(n, 1.6);
                // (Unseen, a gang's children stand where they last ran to and
                // re-aim only now and then: nobody watches them play.)
                if if k == 1 { (arrived && crossed(8)) || crossed(30) } else { crossed(120) } {
                    self.pick_play_spot(n);
                }
                if my_turn && ((phase == Phase::Evening && n.fed_day != now.day) || (phase == Phase::Day && n.job != NONE)) {
                    // Supper - or a market stall to mind.
                    self.decide(n, phase, now.day);
                }
            }
            State::Wait => {
                if n.timer > 1 {
                    // (The wait slept through: woken on its last tick, as counted down.)
                    n.doze = Some((now.tick + n.timer as u64 - 1, State::Wait));
                    n.timer = 1;
                } else if n.timer > 0 {
                    n.timer -= 1;
                } else {
                    self.decide(n, phase, now.day);
                }
            }
            // Out again once the dead have gone by.
            // (Or sooner, for one gone a day without food, at supper time:
            // `Game::fear_of`.)
            State::Hide => {
                if my_turn && now.tick >= n.chat_until && !self.dead_near(n.x, n.y, self.fear_of(n)) {
                    (n.state, n.timer) = (State::Wait, 0);
                }
            }
            State::Work => {
                if !(my_turn && self.takes_break(n, now.tick)) {
                    self.work(n, phase, now.day);
                }
            }
            State::Chop => self.chop(n, phase, now.day),
            State::Buck => self.buck(n, phase, now.day),
            State::Cart => self.cart_dead(n, phase, now.day),
            State::Shoot => {
                if !self.shoot(n) {
                    self.rethink(n, phase, now.day);
                }
            }
            State::Fire => {
                if !self.fight_fire(n) {
                    n.dest = NONE;
                    self.rethink(n, phase, now.day);
                }
            }
            State::ClearTent => self.clear_tent(n),
            State::Forage => self.forage(n, phase, now.day),
            State::Stones => self.pick_stones(n, phase, now.day),
            State::Pave => self.pave(n, phase, now.day),
            State::Mow => self.mow(n, phase, now.day),
            State::Build => self.build(n, phase, now.day, my_turn),
            State::Loiter => {
                // A pause before setting off for a new spot.
                if n.timer > 0 {
                    n.timer = n.timer.saturating_sub(k as u32);
                } else {
                    self.drift(n, 0.5);
                }
                if my_turn {
                    if self.rng.below(24) == 0 {
                        // One time in three, over to watch people building near by.
                        if self.rng.below(3) > 0 || !self.watch_site(n) {
                            self.pick_loiter_spot(n);
                        }
                        n.timer = IDLE_PAUSE.0 + self.rng.below(IDLE_PAUSE.1 - IDLE_PAUSE.0);
                    }
                    self.decide(n, phase, now.day);
                }
            }
            _ => {
                if self.walk(n, now.deep_snow) {
                    self.arrive(n, phase, now.day);
                }
            }
        }
        // (Nobody steps off the map: one stood at y 2048.015 on a map of
        // 2048, a child at play at x -0.5 - the audit, 2026-11-24.)
        let edge = self.world.size as f32 - 0.01;
        (n.x, n.y) = (n.x.clamp(0.0, edge), n.y.clamp(0.0, edge));
        n.hunger < STARVE_DAYS && n.state != State::Gone
    }

    /// What a traveller does: rest at the tavern (or the town hall if there is
    /// none), and the morning after either stay for good or walk on.
    fn decide_guest(&mut self, n: &mut Npc, phase: Phase, day: u32, hall: u16) {
        // A night in a tavern bed: up in the morning, the bed given back.
        if n.state == State::Home {
            if phase == Phase::Night {
                return;
            }
            if let Some(Some(inn)) = self.buildings.get_mut(n.at as usize) {
                inn.residents = inn.residents.saturating_sub(1);
                (n.x, n.y) = inn.door_px();
            }
            n.state = State::Wait;
        }
        if day >= n.leave_day && phase == Phase::Day {
            // Most pass through. A few like what they see - more if people
            // here are fed, more again if there is a tavern.
            let fed = self.edible() > self.pop as u32 * self.lean_days() / 2;
            // (More if the town is content, fewer if not.)
            let chance = (if fed { STAY_CHANCE[1] } else { STAY_CHANCE[0] } + if self.taverns.is_empty() { 0.0 } else { STAY_CHANCE[2] }) * self.draw();
            // (Not while the population is locked and there is no room.)
            if n.leave_day != 0 && self.rng.f32() < chance && self.come_room != Some(0) {
                n.guest = false;
                if let Some(room) = self.come_room.as_mut() {
                    *room -= 1;
                }
                // (Their hunger counts from today, as a newcomer's: a
                // guest's days were not counted, and all of the visit came
                // at once - four days with a caravan, and they starved the
                // tick after settling. The audit, 2026-11-24.)
                n.fed_day = u32::MAX;
                n.worn_out = day as i32 + CLOTHES_DAYS;
                // Staying, they give their horse to the village's.
                if n.horse > 0 {
                    self.untie(n);
                    n.horse = 0;
                    self.stable_horse((n.x, n.y));
                }
                self.arrived += 1;
                self.stayed += 1;
                return self.decide(n, phase, day);
            }
            // Decided: on the road again - the horse untied - by the market
            // for provisions, if someone is minding a stall, and then the
            // hall, which knows the way out.
            self.untie(n);
            n.leave_day = 0;
            let seed = hash2(n.id, self.clock.tick as u32, 8);
            if n.at == hall && self.far.as_ref().is_some_and(|f| self.nav.route(f, n.exit, n.exit, true, seed, STRAY, &mut n.path)) {
                n.state = State::Leave;
                n.at = NONE;
                n.next = 0;
            } else if n.at != hall && self.route_hub(n, hall) {
                n.state = State::ToStore;
            } else {
                self.wait(n);
            }
            return;
        }
        // The inn they make for: where they stand, while it has a bed free;
        // else the first with one; else the first.
        let free = |g: &Self, t: u16| g.buildings[t as usize].as_ref().is_some_and(|b| b.built && b.residents < b.kind().inn_beds());
        let inn = if self.taverns.contains(&n.at) && free(self, n.at) {
            n.at
        } else {
            self.taverns.iter().copied().find(|&t| free(self, t)).or(self.taverns.first().copied()).unwrap_or(hall)
        };
        // (To its door first: one at a table 9 px off was gone from it as
        // night fell, and stood at the door in the morning - the audit,
        // 2026-11-24, 60 to 80 such jumps a game. They walk the way there
        // as anyone coming does, and take the bed as they arrive: `arrive`.)
        if n.at == inn && phase == Phase::Night && free(self, inn) && self.kind_of(inn).is_some_and(Kind::is_inn) {
            let door = self.buildings[inn as usize].as_ref().map_or((n.x, n.y), |b| b.door_px());
            if (door.0 - n.x).hypot(door.1 - n.y) > BED_DOOR && self.route_hub(n, inn) {
                n.state = State::ToLoiter;
                return;
            }
        }
        // At an inn after dark: a bed for the night, if there is one free.
        if n.at == inn
            && phase == Phase::Night
            && let Some(Some(b)) = self.buildings.get_mut(inn as usize)
            && b.kind().is_inn()
            && b.residents < b.kind().inn_beds()
        {
            b.residents += 1;
            n.state = State::Home;
            // The horse is tied at the rail behind the inn for the night, if
            // there is room there - with hay set out from the inn's own, if
            // there is any.
            // (An alehouse has no rail: the horse stands by.)
            let room = b.kind() == Kind::Tavern && (b.tied as usize) < crate::sim::building::TAVERN_HORSES.len();
            if n.horse == 1 && room {
                let hay = self.take_here(inn, Cargo::Hay, 1);
                self.tally(Cargo::Hay, 0, hay);
                n.horse = 2;
                if let Some(Some(b)) = self.buildings.get_mut(inn as usize) {
                    b.tied += 1;
                }
            }
            return;
        }
        if n.at == inn {
            if n.state != State::Loiter {
                n.state = State::Loiter;
                self.pick_loiter_spot(n);
            }
        } else if self.route_hub(n, inn) || (inn != hall && self.route_hub(n, hall)) {
            n.state = State::ToLoiter;
        } else {
            self.wait(n);
        }
    }

    /// The gate of an old road that can be walked to, for those leaving.
    fn way_out(&mut self) -> Option<(f32, f32)> {
        let roads = self.world.roads();
        let first = self.rng.below(roads.max(1));
        (0..roads).map(|k| self.world.gate((first + k) % roads)).find(|g| self.far.as_ref().is_some_and(|f| f.reaches(g.0, g.1)))
    }

    /// What the workplace makes of what right now, if it is a workshop: the
    /// mill, the bakery, the smithy - and a farm in winter, spinning.
    pub fn recipe_of(&self, job: u16) -> Option<Recipe> {
        match self.kind_of(job)? {
            // A spinner spins wool first, then hemp.
            Kind::Spinner => {
                let from = if self.wool > 0 { Cargo::Wool } else { Cargo::Hemp };
                Some((from, Cargo::Yarn, 1, 1, SPIN_TICKS))
            }
            // A brewery brews from barley if there is any, else from honey or
            // potatoes, whichever the stores hold more of.
            Kind::Brewery => {
                // (Of honey or potatoes, whichever there is more of: barley
                // gone with the trader, the owner, 2026-11-26.)
                let from = [Cargo::Honey, Cargo::Potatoes].into_iter().max_by_key(|&c| self.stock(c))?;
                Some((from, Cargo::Ale, 2, 2, BREW_TICKS))
            }
            // A carpenter's finishes what is on its benches before it starts
            // on whatever is wanted most.
            Kind::Carpenter => {
                let b = self.buildings[job as usize].as_ref()?;
                let to = if b.stored > 0 { b.making } else { self.carpentry_at(b)? };
                Some(ordered(Kind::Carpenter, to))
            }
            // So does a weaponsmith's or an arrowsmith's: wood is what is
            // brought to it, and the iron for heads is drawn from the stores
            // when a batch is done.
            Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright => {
                let b = self.buildings[job as usize].as_ref()?;
                let to = if b.stored > 0 { b.making } else { self.smithing_at(b)? };
                Some(ordered(Kind::Weaponsmith, to))
            }
            // A leatherworker's: armour, while a garrison wants it - nothing
            // else (the owner, 2026-11-30: coats are the weaver's).
            Kind::Leatherworker => {
                let b = self.buildings[job as usize].as_ref()?;
                let to = if b.stored > 0 { b.making } else { self.armament_but(Kind::Leatherworker, b.off)? };
                // (Coats or clothes on its shelf from an older game are
                // only carried off.)
                if to == Cargo::LeatherArmour { recipe(Kind::Leatherworker) } else { None }
            }
            // A weaver's: a coat - 2 yarn and a unit of leather - while there
            // is leather the armour does not want, else clothes (the owner,
            // 2026-11-30: "warm coat should always be produced first"). What
            // is on its shelf is finished first.
            Kind::Weaver => {
                let b = self.buildings[job as usize].as_ref()?;
                let leather = self.leather > 0 || b.goods[Cargo::Leather as usize] > 0;
                let armour = || self.built_of(Kind::Leatherworker).next().is_some() && self.armament(Kind::Leatherworker).is_some();
                let to = if b.stored > 0 {
                    output_of(b)?
                } else if leather && !armour() {
                    Cargo::Coats
                } else {
                    Cargo::Clothes
                };
                Some(weave(to))
            }
            // A bomb forge's: what is on its shelf first, then what is
            // ordered or wanted (`powder_next`).
            Kind::BombForge => {
                let b = self.buildings[job as usize].as_ref()?;
                let to = if b.stored > 0 { output_of(b)? } else { self.powder_next(b)? };
                if to == Cargo::ThunderShells { Some(THUNDER_RECIPE) } else { recipe(Kind::BombForge) }
            }
            kind => recipe(kind),
        }
    }

    /// What a black powder maker, cannon maker or bomb forge `b` makes next:
    /// what the player ordered (`ordered_next`, the owner, 2026-12-01), else
    /// what the town wants of what is not switched off on its card
    /// (`Building::off`) - at a bomb forge thunder shells while a thunder
    /// mortar wants them and a rune stone is to be had, else fire shells
    /// while wanted, else thunder shells still (waiting for the stone).
    pub(super) fn powder_next(&self, b: &Building) -> Option<Cargo> {
        let on = |c: Cargo| b.off & (1 << c as u64) == 0;
        self.ordered_next(b).or_else(|| match b.kind() {
            Kind::BombForge => {
                let thunder = on(Cargo::ThunderShells) && self.thunder_wanted();
                let stone = self.count(Cargo::RuneStones) > 0 || b.goods[Cargo::RuneStones as usize] > 0;
                if thunder && stone {
                    Some(Cargo::ThunderShells)
                } else if on(Cargo::FireShells) && self.fire_shells_wanted() {
                    Some(Cargo::FireShells)
                } else {
                    thunder.then_some(Cargo::ThunderShells)
                }
            }
            kind => output_of(b).filter(|&c| on(c) && !self.stocked_up(kind)),
        })
    }

    /// Fire shells wanted: fewer than SHELL_KEEP, and every cannon tower's
    /// store besides.
    pub(super) fn fire_shells_wanted(&self) -> bool {
        self.count(Cargo::FireShells) < SHELL_KEEP + CANNON_SHELLS * self.built_of(Kind::CannonTower).count() as u32
    }

    /// Thunder shells wanted: a thunder mortar marked, and fewer than
    /// THUNDER_KEEP and every built one's store besides.
    pub(super) fn thunder_wanted(&self) -> bool {
        let mortars = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::ThunderMortar).count() as u32;
        mortars > 0 && self.count(Cargo::ThunderShells) < THUNDER_KEEP + MORTAR_SHELLS * self.built_of(Kind::ThunderMortar).count() as u32
    }

    /// The ticks this miner takes to dig a unit at this mine.
    fn dig_ticks(&self, b: &Building, n: &Npc) -> f32 {
        (MINE_TICKS as f32 / (self.mine_pace(b) * self.pace_of(n))).max(1.0)
    }

    /// What a producer's card shows of its work (the band and its ring):
    /// the recipe, its ticks a batch at the place's plain pace, and how far
    /// along the batch at hand is - the furthest worker's, each at their
    /// own pace (None: nobody at it). A workshop's batch, a miner's unit, a
    /// charcoal kiln's burn. Those who gather out in the open - foresters,
    /// foragers, hunters, fishers, farms - have none.
    pub fn batch(&self, i: u16) -> Option<(Recipe, Option<f32>)> {
        let b = self.buildings.get(i as usize)?.as_ref()?;
        match b.kind() {
            Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine => {
                // The batch: the units dug toward it and the work toward
                // the next - the mine's own, so steady and kept overnight.
                let c = output_of(b)?;
                let ticks = (MINE_TICKS as f32 / self.mine_pace(b)) as u32 * MINE_BATCH as u32;
                Some(((c, c, 0, MINE_BATCH, ticks), Some(((b.dug as f32 + b.dig) / MINE_BATCH as f32).min(1.0))))
            }
            Kind::CharcoalBurner => {
                let burn = KILN_DAYS * DAY_TICKS;
                Some(((Cargo::Wood, Cargo::Coal, KILN_WOOD as u8, KILN_COAL as u8, burn), (b.kiln > 0).then(|| 1.0 - b.kiln as f32 / burn as f32)))
            }
            _ => {
                // (The workshop's one batch, while it is begun or worked at.
                // One with nothing wanted of it - one that makes to order,
                // a leatherworker - shows what it made last, or its first
                // good, the ring empty: its card keeps the band, and an
                // order does not push the rest down - the owner, 2026-11-29.)
                let idle = || {
                    let all = recipes(b.kind());
                    all.iter().find(|r| Some(r.1) == output_of(b)).or(all.first()).copied()
                };
                let (from, to, need, gives, ticks) = self.recipe_of(i).or_else(idle)?;
                let working = b.dig > 0.0 || self.npcs.iter().any(|n| n.job == i && n.state == State::Work);
                Some(((from, to, need, gives, shop_ticks(b, ticks, &self.clock)), working.then(|| b.dig.min(1.0))))
            }
        }
    }

    /// Can a workshop work: something to work on, and room for what it makes?
    /// (Room by the count - what is on shelves and on its way to a store
    /// takes up room there too: by the stores' stock alone a carpenter
    /// made ten carts for four places, 2026-11-24.)
    fn can_process(&self, b: &Building, recipe: Option<Recipe>) -> bool {
        recipe.is_some_and(|(from, to, need, gives, _)| {
            // (Room for what it makes counts what taking what it works on
            // out of the stores frees, where the two share a barn's or a
            // yard's room: grinding a barn's grain makes room for its flour.
            // The owner, 2026-12-01: with every barn full of food, the room
            // for flour was 0, the mill had no work and lost its millers
            // beside 300 grain.)
            let shared = need > 0 && barn_takes(from as usize) == barn_takes(to as usize);
            let room = self.capacity(to) + if shared { self.stock(from) } else { 0 };
            b.made() + gives <= SLOTS_FULL && self.count(to) < room && (b.input >= need || self.stock(from) > 0 || self.producer_with(from).is_some()) && self.batch_waits_for(b, to).is_none()
        })
    }

    /// What a workshop's finished batch of `to` waits for, with none of it
    /// there and none to be had: the iron for a sword's blade, the coal.
    /// Its people have no work till some turns up. (Till 2026-11-28
    /// they thought again every tick, in and out of the door.)
    pub fn batch_waits_for(&self, b: &Building, to: Cargo) -> Option<Cargo> {
        if b.dig < 1.0 {
            return None;
        }
        extras(to).iter().find(|&&(c, k)| {
            // (A weaponsmith or arrowsmith only the iron not kept for tools.)
            let spare = if c == Cargo::Iron && arms_smith(b.kind()) { self.iron_spare() } else { self.stock(c) };
            b.goods[c as usize] < k && spare == 0 && self.producer_with(c).is_none()
        }).map(|&(c, _)| c)
    }

    /// What a workshop uses besides its input, for what it makes now.
    /// How much of what it works on a workshop keeps on hand: a day's work
    /// for its full crew (the owner, 2026-11-23), never less than a load,
    /// nor more than its stack holds. 0 where nothing is brought.
    pub fn input_target(&self, job: u16) -> u32 {
        let Some(Some(b)) = self.buildings.get(job as usize) else { return 0 };
        match self.recipe_of(job) {
            // (A cannon maker: the iron of CANNON_HELD cannons - the owner,
            // 2026-11-30: "can hold material for 2 cannons at a time".)
            Some(_) if b.kind() == Kind::CannonMaker => CANNON_HELD * CANNON_IRON as u32,
            Some((_, _, need, _, ticks)) if need > 0 => b.day_units(need as u32, shop_ticks(b, ticks, &self.clock)).clamp(CARRY_MAX as u32, u8::MAX as u32),
            _ => 0,
        }
    }

    /// How much more of `c` building `i` takes, as a workplace: up to its
    /// supply's keep (`haul::supplies`), or of what it works on up to
    /// `input_target`. No limit at a store, a site or a market.
    pub(super) fn room_at(&self, i: u16, c: Cargo) -> u32 {
        let Some(Some(b)) = self.buildings.get(i as usize) else { return u32::MAX };
        if b.built && b.kind().is_store() {
            return u32::MAX;
        }
        // (A site too: no more than its building still takes - a carrier
        // brought a full ten stone to a fire pit wanting five, and the five
        // over lay on it, out of the count: 2026-11-27.)
        if let Some(&(_, keep)) = super::haul::supplies(b).iter().find(|&&(s, _)| s == c) {
            return keep.saturating_sub(b.goods[c as usize]);
        }
        if !b.built {
            return u32::MAX;
        }
        match self.recipe_of(i) {
            Some((from, _, need, ..)) if need > 0 && from == c => self.input_target(i).saturating_sub(b.input as u32),
            _ => u32::MAX,
        }
    }

    pub fn extras_of(&self, job: u16) -> &'static [(Cargo, u32)] {
        self.recipe_of(job).map_or(&[], |(_, to, ..)| extras(to))
    }

    /// The first of a workshop's supplies it has too little of for a batch,
    /// if any can be had: in a store, or where it is made.
    pub(super) fn supply_short(&self, job: u16) -> Option<Cargo> {
        let b = self.buildings.get(job as usize)?.as_ref()?;
        let supplied = super::haul::supplies(b);
        self.extras_of(job)
            .iter()
            .find(|&&(c, k)| {
                // (Out of it for a batch, or down to half a day's worth.)
                // (A cannon maker between casts: short of anything below its
                // keep, `fills_up`.)
                let low = supplied.iter().any(|&(s, keep)| {
                    let have = b.goods[c as usize];
                    s == c && (have < k || if fills_up(b) { have < keep } else { have * 2 < keep })
                });
                // (A weaponsmith or arrowsmith only the iron not kept for
                // tools: `iron_spare`.)
                let spare = if c == Cargo::Iron && arms_smith(b.kind()) { self.iron_spare() } else { self.stock(c) };
                low && (spare > 0 || self.producer_with(c).is_some())
            })
            .map(|&(c, _)| c)
    }

    /// What a workplace is brought (`haul::supplies`) - a weaponsmith's and
    /// an arrowsmith's less the iron and coal that what it makes next does
    /// not take: none for shields, bows or wooden arrows, none with nothing
    /// wanted of it (2026-11-23; before, a day's iron lay at every
    /// arrowsmith making wooden arrows while the smithy had none).
    pub fn supplies_at(&self, i: u16, b: &Building) -> Vec<(Cargo, u32)> {
        let mut v = super::haul::supplies(b);
        if b.built && arms_smith(b.kind()) {
            let uses = self.extras_of(i);
            v.retain(|&(c, _)| !matches!(c, Cargo::Iron | Cargo::Coal | Cargo::Leather) || uses.iter().any(|&(u, _)| u == c));
        }
        v
    }

    /// A workplace (mine, kiln, forester) with some of a good it made
    /// waiting at it, which can be taken from there as from a store.
    pub fn producer_with(&self, cargo: Cargo) -> Option<u16> {
        if self.plain & super::PLAIN_MADE != 0 {
            return self.buildings.iter().position(|b| b.as_ref().is_some_and(|b| producer(b) && output_of(b) == Some(cargo) && b.stored > 0)).map(|i| i as u16);
        }
        // (The first of them as the buildings stand, as looking through them all finds.)
        self.made(cargo).map(|(i, _)| i).min()
    }

    /// The workplaces with some of a good they made waiting at them, from
    /// the lists of their kinds (`built_of`): in no order.
    fn made(&self, cargo: Cargo) -> impl Iterator<Item = (u16, &Building)> + '_ {
        PRODUCERS.iter().flat_map(|&k| self.built_of(k)).filter(move |(_, b)| output_of(b) == Some(cargo) && b.stored > 0)
    }

    /// The nearest place holding a good: a store, or a workplace it waits at.
    pub fn nearest_source(&self, n: &Npc, cargo: Cargo) -> Option<u16> {
        let d = |b: &Building| (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2);
        let stores = self.stores.iter().filter_map(|&s| self.buildings[s as usize].as_ref().filter(|b| b.goods[cargo as usize] > 0).map(|b| (s, d(b))));
        if self.plain & super::PLAIN_MADE != 0 {
            let made = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| producer(b) && output_of(b) == Some(cargo) && b.stored > 0).map(|b| (i as u16, d(b))));
            return stores.chain(made).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
        }
        // (Of two as near, a store before a workplace, and the workplace
        // standing first in the buildings: as looking through them all finds.)
        let made = self.made(cargo).map(|(i, b)| (i, d(b))).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        stores.chain(made).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }

    /// When a villager's evening ends, as a fraction of the day (past 1 if
    /// it runs on past midnight): the common hour, their own band, and
    /// INN_LATE more for an inn-goer (`inn_goer`).
    pub fn evening_end(&self, n: &Npc) -> f32 {
        self.clock.schedule().2 + n.bedtime() + if self.inn_goer(n, self.clock.day()) { INN_LATE } else { 0.0 }
    }

    /// Whether a villager spends the evening at their house's inn: a third
    /// of the grown-ups, those whose house has one (`Building::inn`).
    pub fn inn_goer(&self, n: &Npc, day: u32) -> bool {
        n.id.is_multiple_of(3)
            && n.adult(day)
            && self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).is_some_and(|b| self.buildings.get(b.inn as usize).and_then(|t| t.as_ref()).is_some_and(|t| t.kind().is_inn()))
    }

    /// Takes up to `n` of a good waiting where it was made (`producer_with`).
    pub(super) fn take_made(&mut self, i: u16, cargo: Cargo, n: u32) -> u32 {
        let Some(b) = self.buildings.get_mut(i as usize).and_then(|b| b.as_mut()).filter(|b| producer(b) && output_of(b) == Some(cargo)) else { return 0 };
        let n = n.min(b.stored as u32);
        b.stored -= n as u8;
        if b.kind().quarries().is_some() {
            let b = &*b;
            b.restamp(&mut self.world);
        }
        n
    }

    pub(super) fn kind_of(&self, building: u16) -> Option<Kind> {
        self.buildings.get(building as usize)?.as_ref().map(|b| b.kind())
    }

    /// Is there anything to do at this workplace right now? Farms follow the
    /// seasons; mines stop when their slots are full or the rock is gone;
    /// woodcutters, foragers and fishers rest when the village has plenty, so
    /// the land is not emptied for nothing; a mill or bakery needs something
    /// to work on and room for what it makes.
    /// Is this farm clearing forest, or tidying its field (`Task::Tidy`)?
    fn clearing(&self, job: u16) -> bool {
        self.buildings.get(job as usize).and_then(|b| b.as_ref()).and_then(|b| b.sweep.as_ref()).is_some_and(|s| matches!(s.task, Task::Clear | Task::Tidy))
    }

    pub fn has_work(&self, job: u16) -> bool {
        self.work_wanted(job) && !self.bare(job)
    }

    /// Did its people find nothing within reach when they last looked - no
    /// game, grass, trees or wild food (`start_work`)? For BARE_TICKS they
    /// do what free hands do.
    pub fn bare(&self, job: u16) -> bool {
        self.buildings.get(job as usize).and_then(|b| b.as_ref()).is_some_and(|b| self.clock.tick < b.bare_till)
    }

    /// Is it the hen keeper's round at the coop: the first HEN_ROUNDS.0 of
    /// the working day, or the last HEN_ROUNDS.1 before the evening? Free
    /// hands the rest of the day.
    pub fn hen_round(&self) -> bool {
        let (wake, evening, _) = self.clock.schedule();
        let t = self.clock.day_frac();
        (t >= wake && t < wake + HEN_ROUNDS.0) || (t >= evening - HEN_ROUNDS.1 && t < evening)
    }

    /// `has_work`, whether or not anything is within reach to work on: what
    /// the plan goes by.
    pub fn work_wanted(&self, job: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(job as usize) else { return false };
        // (Nobody works in a burning building: the owner, 2026-11-22; nor
        // in one the player switched off, 2026-11-30.)
        if !b.built || b.burning > 0 || b.disabled {
            return false;
        }
        let digging = b.sweep.as_ref().is_some_and(|s| s.task != Task::Idle);
        match b.kind() {
            // Fencing needs wood.
            // Under the winter snow the farmers clear forest for next year's
            // fields, if there is any to clear (they spun yarn too until
            // 2026-11-29, now the spinner's).
            Kind::Farm if self.clock.season() == WINTER => self.clearing(job),
            // (A fence needs the wood lying at the farm, felled or carried there.)
            Kind::Farm => digging && (b.sweep.as_ref().is_none_or(|s| s.task != Task::Fence) || b.felled > 0 || b.goods[Cargo::Wood as usize] > 0),
            // The planned industries work while the town is short of what they
            // make (`plan`): a mine never runs out, but stops while its yard is full.
            // (A sulphur mine: no aim of the plan's - while the town holds
            // less sulphur than SULPHUR_KEEP.)
            Kind::SulphurMine => b.stored + b.dug < b.yard_room() && self.count(Cargo::Sulphur) < self.kept(Cargo::Sulphur, SULPHUR_KEEP),
            // (A crystal mine: the same, CRYSTAL_KEEP - and only with a
            // barrel of powder in hand for the blast.)
            Kind::CrystalMine => b.stored + b.dug < b.yard_room() && self.count(Cargo::Crystals) < self.kept(Cargo::Crystals, CRYSTAL_KEEP) && b.goods[Cargo::Powder as usize] > 0,
            Kind::Mine | Kind::CoalMine | Kind::IronMine => b.stored + b.dug < b.yard_room() && plan::aim(b.kind()).is_some_and(|a| self.short_of(a)),
            Kind::Woodcutter => (b.planting && !b.trail.is_empty()) || (self.count(Cargo::Wood) < self.capacity(Cargo::Wood) && self.short_of(plan::Aim::Good(Cargo::Wood))),
            // (In winter there is nothing to gather.)
            // (A forager, hunter or dock, too, while the player's minimum
            // target of its own food is not met: `plan::food_of`.)
            Kind::Forager => self.clock.season() != WINTER && self.count(Cargo::Food) < self.capacity(Cargo::Food) && (self.short_of(plan::Aim::Food) || self.under_target(Cargo::Food)),
            // Mows while the horses want more hay than the stores hold (not in winter).
            Kind::HayCutter => self.cutting_hay(),
            // Hunters hunt all year - and stop while the lodge has more meat
            // waiting than the haulers have taken.
            Kind::Hunter => b.yard[0] < LODGE_YARD && self.count(Cargo::Meat) < self.capacity(Cargo::Meat) && (self.short_of(plan::Aim::Food) || self.under_target(Cargo::Meat)),
            // The river always gives, but not in winter, when it is frozen.
            Kind::Dock => self.count(Cargo::Fish) < self.capacity(Cargo::Fish) && (self.short_of(plan::Aim::Food) || self.under_target(Cargo::Fish)),
            // The smithy forges as many tools as there are hands to use them, and
            // a few spare (`stock_aim`).
            Kind::Smithy => self.tools < self.stock_aim(Cargo::Tools) && self.can_process(b, recipe(b.kind())),
            Kind::Smelter => self.can_process(b, recipe(b.kind())) && self.short_of(plan::Aim::Good(Cargo::Iron)),
            Kind::Mill | Kind::Bakery | Kind::Well => self.can_process(b, recipe(b.kind())),
            // A tannery tans every hide there is while there is room for the
            // leather (the owner, 2026-11-20: it stopped at 20 leather before).
            Kind::Tannery => self.count(Cargo::Leather) < self.capacity(Cargo::Leather) && self.can_process(b, recipe(b.kind())),
            // A weaver weaves while people will go without by spring.
            Kind::Weaver => !self.stocked_up(Kind::Weaver) && self.can_process(b, self.recipe_of(job)),
            // A spinner spins while the weaver will want the yarn.
            Kind::Spinner => !self.stocked_up(Kind::Spinner) && self.can_process(b, self.recipe_of(job)),
            // A clay pit digs while the stores are short of clay; a tile kiln
            // fires while the houses roofing in tiles want more.
            Kind::ClayPit => !self.stocked_up(Kind::ClayPit) && self.can_process(b, recipe(b.kind())),
            Kind::TileKiln => self.roof_tiles < self.stock_aim(Cargo::RoofTiles) && self.can_process(b, recipe(b.kind())),
            Kind::Potter => self.pottery < self.stock_aim(Cargo::Pottery) && self.can_process(b, recipe(b.kind())),
            // A mushroom farm grows all year, winter too, while the town is
            // short of food - as a forager gathers.
            Kind::MushroomFarm => !self.stocked_up(Kind::MushroomFarm) && self.can_process(b, recipe(b.kind())),
            // The black powder workshops, each while it has an order or the
            // town holds less than is kept of what it makes (`powder_next`).
            Kind::PowderMaker | Kind::BombForge | Kind::CannonMaker => self.powder_next(b).is_some() && self.can_process(b, recipe(b.kind())),
            Kind::StoneCircle => !self.stocked_up(b.kind()) && self.can_process(b, recipe(b.kind())),
            // A kiln wants wood only while it is neither burning nor full of coal.
            Kind::CharcoalBurner => b.kiln == 0 && b.stored == 0 && (b.input as u32) < KILN_WOOD,
            // A brewery needs a barrel, brought to it, for every batch.
            Kind::Brewery => b.goods[Cargo::Barrels as usize] > 0 && self.can_process(b, self.recipe_of(job)),
            // A carpenter's with nothing wanted still sends what it made to the stores.
            Kind::Carpenter => b.stored > 0 || (self.carpentry_at(b).is_some() && self.can_process(b, self.recipe_of(job))),
            Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright => b.stored > 0 || (self.smithing_at(b).is_some() && self.can_process(b, self.recipe_of(job))),
            // (Armour, if it is wanted: `recipe_of`.)
            Kind::Leatherworker => b.stored > 0 || self.can_process(b, self.recipe_of(job)),
            // More horses while mines want their pairs or horse carts their
            // horses - and while the herd is fed.
            // (First, its pen is to be cleared.)
            Kind::Stable => !b.yard_clear || (self.horses_wanted() > 0 && b.horsed),
            // Shepherds tend the flock all year, once the pen is cleared.
            Kind::SheepFarm => !b.yard_clear || b.flock > 0,
            // Pigs are tended while there are pigs - fed or not.
            Kind::PigFarm => !b.yard_clear || b.flock > 0,
            // Hens are kept all year, on the keeper's rounds (`hen_round`).
            Kind::Henhouse => b.flock > 0 && self.hen_round(),
            // The dead to bury, and room to bury them - once the ground is cleared.
            Kind::Graveyard => !b.yard_clear || (!self.bodies.is_empty() && self.free_plot(b).is_some()),
            // (A stall is minded all day; so is the planner's desk.)
            Kind::Market | Kind::TownPlanner => true,
            _ => false,
        }
    }

    /// Chooses what to do next and sets off. Safe to call at any time: if the
    /// villager is already doing the right thing, nothing changes.
    pub(super) fn decide(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let Some(hall) = self.hall else {
            self.wait(n);
            return;
        };
        if n.guest {
            return self.decide_guest(n, phase, day, hall);
        }
        // Called up a tower: there, or on the way (`Game::call_up`).
        if let Some(t) = n.up {
            if n.at == t && n.state == State::Loiter {
                return;
            }
            if self.route_hub(n, t) {
                n.state = State::ToLoiter;
                return;
            }
            n.up = None;
        }
        // A household leaving: by day, with nothing in hand and the dead
        // gone from the map, each of them gives up work and home and takes
        // the road out as a traveller does (by the market and the hall).
        if phase == Phase::Day
            && n.carry == 0
            && n.cart == 0
            && n.mine_cart == NONE
            && n.corpses == 0
            && self.skeletons.is_empty()
            && self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.leaving)
            && let Some(exit) = self.way_out()
        {
            self.release(n);
            // The last of them gone, the house stands empty for the next,
            // who start afresh.
            if let Some(Some(b)) = self.buildings.get_mut(n.home as usize).filter(|b| b.as_ref().is_some_and(|b| b.residents == 0)) {
                (b.leaving, b.unhappy_since, b.content) = (false, -1, CONTENT_START);
            }
            (n.home, n.job, n.site, n.temp) = (NONE, NONE, NONE, false);
            (n.guest, n.leave_day, n.exit) = (true, 0, exit);
            self.moved_away += 1;
            self.lose(super::remember::Loss::MovedAway, n.x, n.y);
            return self.decide_guest(n, phase, day, hall);
        }
        // The one sent for stone (`cut_stone`): to the nearest loose stone in
        // reach of where they are, or of the hall - whatever their work.
        if self.stone_cutter == Some(n.id) && phase == Phase::Day && n.carry == 0 && n.site == NONE && self.stone < STONE_KEEP && self.go_for_stone(n, hall) {
            return;
        }
        // Sent for a fire brigade's water cart and called off before taking it.
        if n.cart == 0 && n.mine_cart != NONE {
            n.mine_cart = NONE;
        }
        // A cart whose workplace is gone is nobody's own any more: it goes
        // to a store as any cart does. (Its baker stood with it for most of
        // a day when the bakery was pulled down - the audit, 2026-11-24.)
        if n.cart > 0 && n.mine_cart != NONE && self.buildings.get(n.mine_cart as usize).and_then(|b| b.as_ref()).is_none() {
            n.mine_cart = NONE;
        }
        // Whoever was carrying the dead and was called away lays them down.
        if n.corpses > 0 && !matches!(n.state, State::Work | State::Cart) {
            for _ in 0..std::mem::take(&mut n.corpses) {
                self.lay_out(n.x, n.y);
            }
        }
        // At a store - the hall or a warehouse, whichever was nearest: hand in
        // what was gathered, and eat.
        let at_store = n.state != State::Home && self.keeps_stock(n.at);
        // A load for a building's upgrade, set down for its builders (in
        // its own count, store or not: `Building::up_goods`); any over goes
        // back.
        if n.drop == n.at
            && n.carry > 0
            && let Some(Some(b)) = self.buildings.get_mut(n.at as usize)
            && b.upgrading
            && let Some(k) = b.kind().upgrade_cost().iter().position(|&(c, _)| c == n.cargo)
        {
            let put = (n.carry as u32).min(b.kind().upgrade_cost()[k].1.saturating_sub(b.up_goods[k] as u32));
            b.up_goods[k] += put as u16;
            n.carry -= put as u8;
            n.drop = NONE;
            self.tally(n.cargo, 0, put);
        }
        // Of an evening at the tavern, a mug of ale while there is any.
        if n.adult(day) && phase == Phase::Evening && n.ale_day != day && self.kind_of(n.at).is_some_and(Kind::is_inn) {
            // (From the tavern's own barrels.)
            if self.take_here(n.at, Cargo::Ale, 1) == 1 {
                self.tally(Cargo::Ale, 0, 1);
                n.ale_day = day;
            }
        }
        // Where a bow and arrows are kept: theirs, if they are due them.
        if n.state != State::Home {
            self.arm_villager(n, day);
        }
        // At a market: supper from its stalls.
        if n.state != State::Home && self.kind_of(n.at) == Some(Kind::Market) {
            self.eat(n, phase, day);
        }
        if at_store {
            // Whoever brings in food eats of it first; the rest is for the others.
            let edible = Cargo::EDIBLE.contains(&n.cargo);
            if n.carry > 0 && edible && phase != Phase::Day && n.fed_day != day {
                n.carry -= 1;
                // (Come in and eaten, both.)
                self.tally(n.cargo, 1, 1);
                n.fed_day = day;
                n.hunger = 0;
            }
            // A load being carried on to another store is not handed in here.
            if !n.home_load && (n.drop == NONE || n.drop == n.at) {
                self.unload(n);
            }
            // The one sent for stone, their stone handed in: back out for
            // the next (`cut_stone`).
            if self.stone_cutter == Some(n.id) && phase == Phase::Day && n.carry == 0 && n.site == NONE && self.stone < STONE_KEEP && self.go_for_stone(n, hall) {
                return;
            }
            // A cart goes back into store once its load is delivered - a
            // logistics hauler's only at the end of the day, into its own
            // center while that has room (at night, wherever it is); and a
            // logistics hauler sets out with one from the center.
            let dedicated = self.kind_of(n.job) == Some(Kind::Logistics);
            let back = !dedicated || (phase != Phase::Day && (n.at == n.job || phase == Phase::Night || !self.shed_room(n.job, n.cart)));
            if n.cart > 0 && n.carry == 0 && back {
                self.return_cart(n, n.at);
            } else if dedicated && n.cart == 0 && phase == Phase::Day && self.cart_for(n) == Some(n.at) {
                // (Away from its center, only a hand cart.)
                self.take_cart(n, n.at, n.at == n.job);
            } else if dedicated && n.cart == 1 && n.carry == 0 && phase == Phase::Day && n.at == n.job && self.horse_free(n.at) {
                // At its center with an empty hand cart, it trades it for a
                // horse cart once a horse fed today is free to draw one (the
                // owner, 2026-11-29: hay carried in after the haulers had set
                // out left them with hand carts all day).
                self.return_cart(n, n.at);
                self.take_cart(n, n.at, true);
            }
            self.eat(n, phase, day);
            // Of an evening, clothes for the winter, put on where they are
            // kept.
            // A coat if there is one, else clothes.
            let coat = self.held_at(n.at, Cargo::Coats) > 0;
            if phase == Phase::Evening && self.needs_clothes(n, day) && (coat || self.held_at(n.at, Cargo::Clothes) > 0) {
                let (cargo, days) = if coat { (Cargo::Coats, COAT_DAYS) } else { (Cargo::Clothes, CLOTHES_DAYS) };
                let got = self.take(n.at, cargo, 1);
                self.tally(cargo, 0, got);
                if got > 0 {
                    (n.worn_out, n.coat) = (day as i32 + days, coat);
                }
            }
            // Of an evening, a load of fuel to carry home - or of food for
            // the pantry, of what is eaten first.
            if phase == Phase::Evening && self.needs_fuel(n, day) {
                // Wood while there is any: the coal is for the furnaces and forges.
                let cargo = if self.held_at(n.at, Cargo::Wood) > 0 { Cargo::Wood } else { Cargo::Coal };
                let load = self.take(n.at, cargo, CARRY_MAX as u32);
                self.tally(cargo, 0, load);
                n.take_load(cargo, load as u8);
                n.home_load = true;
            } else if phase == Phase::Evening
                && let Some(room) = self.pantry_room(n, day)
                && let Some(cargo) = MEALS.into_iter().find(|&c| self.held_at(n.at, c) > 0)
            {
                let load = self.take(n.at, cargo, room.min(CARRY_MAX as u32));
                n.take_load(cargo, load as u8);
                n.home_load = true;
                if let Some(Some(home)) = self.buildings.get_mut(n.home as usize) {
                    home.pantry_due += load;
                }
            }
            // And of an evening, pottery for a house with none, carried home
            // (the house's from when it is taken).
            if phase == Phase::Evening && self.needs_pottery(n, day) && self.held_at(n.at, Cargo::Pottery) > 0 {
                let got = self.take(n.at, Cargo::Pottery, 1);
                self.tally(Cargo::Pottery, 0, got);
                if got > 0 {
                    if let Some(Some(home)) = self.buildings.get_mut(n.home as usize) {
                        home.pots_until = day as i32 + POTTERY_DAYS;
                    }
                    n.take_load(Cargo::Pottery, 1);
                    n.home_load = true;
                }
            }
        }
        // A load hauled to a workshop is set down inside, for its people to
        // work on; one for a market goes on its stalls. One whose workshop is
        // gone goes back to a store.
        if n.drop != NONE && !self.buildings.get(n.drop as usize).is_some_and(|b| b.as_ref().is_some_and(|b| b.built || !super::haul::supplies(b).is_empty())) {
            n.drop = NONE;
        }
        if n.drop == n.at
            && n.carry > 0
            && !at_store
            && n.state != State::Home
            && let Some(Some(b)) = self.buildings.get_mut(n.at as usize)
        {
            // So does a building's supply (`haul::supplies`), a site's wood and stone.
            if b.kind() == Kind::Market || super::haul::supplies(b).iter().any(|&(c, _)| c == n.cargo) || (super::haul::pig_feed(b) > 0 && PIG_FEED.contains(&n.cargo)) {
                // (No more of a supply than a built workplace keeps: two
                // loads on their way at once left a mine with ten tools for
                // its eight - the audit, 2026-11-24. The rest goes back to a
                // store, in hand.)
                let keep = super::haul::supplies(b).iter().find(|&&(c, _)| c == n.cargo).map(|&(_, keep)| keep).filter(|_| b.built);
                let put = keep.map_or(n.carry as u32, |keep| (n.carry as u32).min(keep.saturating_sub(b.goods[n.cargo as usize])));
                b.goods[n.cargo as usize] += put;
                n.carry -= put as u8;
            } else {
                let set_down = n.carry.min(u8::MAX - b.input);
                b.input += set_down;
                n.carry -= set_down;
                self.tally(n.cargo, 0, set_down as u32);
            }
            n.drop = NONE;
        }
        enum Want {
            Hub(u16, State),
            Loiter(u16),
            Home,
            Tent(u16),
        }
        let adult = n.adult(day);
        let trade = self.kind_of(n.job);
        // Guards keep their shift - those on by night sleep by day; a market
        // stall is minded by day, by a child if may be.
        let guard = adult && n.job == hall;
        // (While the town is attacked every guard is on, the towers manned
        // at any hour: the owner, 2026-11-26.)
        let night_duty = guard && (night_shift(n, if phase == Phase::Night { night_of(&self.clock) } else { day }) || self.alarm);
        let keeper = trade == Some(Kind::Market);
        if phase == Phase::Day {
            n.stroll = NONE;
        }
        // Of an evening a third of the grown villagers go to their house's
        // inn (`Building::inn`: the nearest within a walk with a seat for
        // them), if it has one; the rest to their fire. From there they may
        // wander over to a neighbouring one - which is what wears the cross streets.
        let tavern = self.inn_goer(n, day).then(|| self.buildings[n.home as usize].as_ref().map_or(NONE, |b| b.inn)).filter(|_| phase == Phase::Evening);
        let own_fire = tavern.unwrap_or(if n.pit != NONE { n.pit } else { hall });
        if phase == Phase::Evening && adult && n.state == State::Loiter && hash2(n.id, self.clock.tick as u32, 12).is_multiple_of(STROLL_ODDS) {
            n.stroll = self.neighbour(n).unwrap_or(n.stroll);
        }
        let fire = if n.stroll != NONE { n.stroll } else { own_fire };
        // A child's day is spent at play around the house, coming away only to
        // eat - or to mind a stall.
        // Whoever is at their door of an evening has supper there, if the pantry has food.
        let at_door = self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).is_some_and(|b| (b.door.0 as f32 - n.x).hypot(b.door.1 as f32 - n.y) < 12.0);
        // (And whoever comes home late, after their evening - or has gone a
        // day without - at any hour: the audit, 2026-11-24. Supper was had
        // in the evening hours only, and one kept out past them - a hauler,
        // a hunter far off - went to bed unfed beside a full pantry: a
        // third of a town of 300 had missed a day, and they starved.)
        let late = n.fed_day != day && (n.hunger >= 1 || (phase == Phase::Night && self.clock.day_frac() >= self.clock.schedule().1));
        if (phase == Phase::Evening && n.fed_day != day || late) && at_door && matches!(n.state, State::Home | State::Porch) {
            self.eat_at_home(n, day);
        }
        // (One a day without food goes for it first thing, whatever the hour.)
        let famished = n.hunger >= 1 && n.fed_day != day;
        let hungry = (phase == Phase::Evening && n.fed_day != day) || famished;
        let chore = phase == Phase::Evening && (self.needs_fuel(n, day) || self.pantry_room(n, day).is_some() || n.home_load);
        if !adult && !hungry && !chore && !(keeper && phase == Phase::Day) && n.home != NONE && matches!(n.state, State::Home | State::Porch | State::Play) {
            if n.state != State::Play {
                n.state = State::Play;
                n.at = NONE;
                self.pick_play_spot(n);
            }
            return;
        }
        // While more sites want hands than there are free hands, workmates
        // beyond the first of each workplace help build and carry for them -
        // all but those who make food, and the haulers.
        let helping = self.builders_short
            && phase == Phase::Day
            && n.rank >= 1
            && !keeper
            && !matches!(trade, Some(Kind::Farm | Kind::Forager | Kind::Hunter | Kind::Dock | Kind::Mill | Kind::Bakery | Kind::Logistics | Kind::Well | Kind::Graveyard | Kind::HayCutter | Kind::Market | Kind::TownHall));
        let working = (adult || keeper) && !guard && !helping && self.has_work(n.job) && self.farm_hand(n);
        // A miller or baker at a store takes a sack of what the workshop
        // needs, and goes for one whenever the workshop has run out.
        // (A well needs nothing brought: its keeper only carries water away.)
        let input = self.recipe_of(n.job).filter(|r| working && r.2 > 0);
        // What the workshop is out of besides: coal for the furnace, iron for
        // the smiths, wood for the tannery's liquor.
        let supply = if working { self.supply_short(n.job) } else { None };
        // (Out of it for a batch - or down to half a day's worth, while
        // there is some to be had: the owner, 2026-11-23.)
        let input_short = input.is_some_and(|(from, _, need, _, _)| {
            self.buildings[n.job as usize].as_ref().is_some_and(|b| b.input < need || (self.input_low(n.job, b) && (self.stock(from) > 0 || self.producer_with(from).is_some())))
        });
        let fetch = if input_short { input.map(|(from, ..)| from) } else { supply };
        if let Some(from) = fetch
            && n.state != State::Home
            && n.at != n.job
            && n.carry == 0
        {
            // From a store, or straight from where it is made: as much as
            // they carry (a cart's worth with the workshop's own), up to
            // what the workshop keeps.
            let most = n.capacity().min(self.room_at(n.job, from)).max(1);
            // (Of iron, a weaponsmith's or arrowsmith's no more than is not
            // kept for tools.)
            let most = if from == Cargo::Iron && at_store && trade.is_some_and(arms_smith) { most.min(self.iron_spare()) } else { most };
            let sack = if at_store { self.take(n.at, from, most) } else { self.take_made(n.at, from, most) };
            self.tally(from, 0, if at_store { sack } else { 0 });
            if sack > 0 {
                n.take_load(from, sack as u8);
                // A supply goes in with the workshop's supplies, as a hauler's load would.
                if !input_short {
                    n.drop = n.job;
                }
            }
        }
        // (A charcoal burner carries the wood felled for the kiln to the kiln.)
        let kiln_wood = trade == Some(Kind::CharcoalBurner) && n.cargo == Cargo::Wood && n.carry > 0 && working;
        let hauling = (n.carry > 0 && input.is_some_and(|(from, ..)| from == n.cargo)) || kiln_wood;
        // (A cannon maker's founder waits at it for its cart, out with
        // another, rather than go by hand: `process` - the owner,
        // 2026-11-30.)
        let cart_out = n.cart == 0 && trade == Some(Kind::CannonMaker) && self.buildings[n.job as usize].as_ref().is_some_and(|b| b.cart_away);
        let short = !hauling && !cart_out && (input_short || supply.is_some());
        // (Off to fetch it: with the workshop's own cart.)
        if working && short && n.carry == 0 && phase == Phase::Day {
            self.take_own_cart(n);
        }
        // Building and carrying are daytime work for whoever has no job to do.
        let resting = night_duty && n.home != NONE && !self.alarm;
        let free = phase == Phase::Day && adult && n.carry == 0 && !working && !guard;
        // The dead lying out come before any load: a hauler with a cart
        // carts them to the graveyard first.
        if free && n.cart > 0 && self.cart_the_dead(n) {
            self.leave_errand(n);
            return;
        }
        // A few free hands lay the day's road stone before any other errand
        // (the owner, 2026-11-24: in a growing town every free hand had a
        // site or a load, and nothing was paved after the first days).
        if free
            && self.pavers < ROAD_PAVERS + self.pop / PEOPLE_PER_PAVER
            && let Some(from) = self.buildings.get(n.at as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y))
            && self.go_pave(n, at_store, from)
        {
            self.leave_errand(n);
            self.pavers += 1;
            return;
        }
        let errand = if free { self.claim_errand(n) } else { self.leave_errand(n) };
        // A load given up before it was fetched is nobody's any more.
        if !free && n.carry == 0 {
            n.drop = NONE;
        }
        // With nothing else to do, idle hands help out when supplies are low:
        // felling the nearest trees - which near a town is how the ground gets
        // cleared - or foraging in the woods.
        let dedicated = trade == Some(Kind::Logistics);
        if free
            && errand == NONE
            && !dedicated
            && let Some(from) = self.buildings.get(n.at as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y))
        {
            // Trees first, then food if it is short, then loose stones lying
            // about: wood and stone while the stores have room for them, up
            // to twice what the plan wants (`odd_job_aim`). No cap on how
            // many fell (owner, 2026-11-20): sites and loads came first.
            // Stone roads first, while today's road stone lasts: a load
            // taken at a store with stone, or else to the nearest such.
            if self.go_pave(n, at_store, from) {
                return;
            }
            let wood_wanted = self.wood < self.odd_job_aim(Cargo::Wood);
            // Under STONE_KEEP in store, a stone before anything else (the
            // owner, 2026-11-26: "always try to keep 20") - for a few: no
            // more than STONE_HANDS out for stones at once go before
            // the trees and the food; nor, as any other odd job, more than
            // that (the owner, 2026-11-27: "make sure that not everyone runs
            // for the stones in the beginning of the game" - a new town has
            // none, and with the settlers' wood no trees wanted, a dozen went).
            let stone_low = self.stone < STONE_KEEP;
            let stone_wanted = stone_low || self.stone < self.odd_job_aim(Cargo::Stone);
            let mut pick = None;
            let stone_hands = self.stone_hands < STONE_HANDS;
            if stone_low && stone_hands {
                pick = self.find_stones(from, n.at).map(|spot| (spot, State::ToStones));
            }
            if pick.is_none() && wood_wanted {
                pick = self.find_tree(from, n.at, true).map(|spot| (spot, State::ToSpot));
            }
            if pick.is_none() && self.edible() < self.pop as u32 * FOOD_SHORT_DAYS {
                pick = self.find_forage(from, n.at, false).map(|spot| (spot, State::ToForage));
            }
            if pick.is_none() && self.hay_short() {
                pick = self.find_grass(from).map(|spot| (spot, State::ToMow));
            }
            if pick.is_none() && stone_wanted && stone_hands {
                pick = self.find_stones(from, n.at).map(|spot| (spot, State::ToStones));
            }
            if let Some((spot, state)) = pick
                && self.route_spot(n, n.at, spot)
            {
                n.state = state;
                self.stone_hands += (state == State::ToStones) as u32;
                n.reason = match state {
                    State::ToSpot => super::explain::Reason::Fell,
                    State::ToForage => super::explain::Reason::Forage,
                    State::ToMow => super::explain::Reason::Mow,
                    _ => super::explain::Reason::Stones,
                };
                self.fellers += (state == State::ToSpot) as usize;
                return;
            }
            // Nothing in reach of the hub they stand at (the middle of a
            // grown town is cleared): to the hall, or a forester's hut, with
            // trees or stones in reach of it - walked to first, nothing jumps.
            let hub = if pick.is_some() || !(wood_wanted || stone_wanted) {
                None
            } else if stone_low {
                self.odd_job_hub(n.at, false, true).or_else(|| self.odd_job_hub(n.at, wood_wanted, false))
            } else {
                self.odd_job_hub(n.at, wood_wanted, stone_wanted)
            };
            if let Some((hub, reason)) = hub
                && self.route_hub(n, hub)
            {
                n.state = State::ToStore;
                n.reason = reason;
                return;
            }
        }
        // An empty horse cart goes back to a logistics center with room for
        // it, its horse to the stable there: a logistics hauler's at the end
        // of the day, anyone else's as soon as its load is delivered.
        // A mine's own cart goes back to the mine, and a forester's hand cart
        // to the hut.
        // (A fire brigade's wagon, its fire out, home at once whatever the hour,
        // whoever drove it - never kept for a hauler's round.)
        let brigade_cart = n.cart > 0 && n.carry == 0 && n.mine_cart != NONE && self.kind_of(n.mine_cart) == Some(Kind::FireBrigade);
        let cart_back = if brigade_cart {
            Some(n.mine_cart)
        } else if dedicated && n.cart > 0 && n.carry == 0 && n.drop == NONE && phase == Phase::Evening && self.shed_room(n.job, n.cart) {
            // A logistics hauler's cart, at the end of the day, to its own center.
            Some(n.job)
        } else if n.cart == 2 && n.carry == 0 && n.drop == NONE && phase != Phase::Night && (!dedicated || phase != Phase::Day) {
            if n.mine_cart != NONE { Some(n.mine_cart) } else { self.cart_shed(n) }
        } else if n.cart == 1 && n.mine_cart != NONE && n.carry == 0 && n.drop == NONE && !(working && short && n.mine_cart == n.job) {
            // (A workshop's cart, not while it is taken off to fetch with.)
            Some(n.mine_cart)
        } else if n.cart == 1 && free && errand == NONE && !dedicated {
            // A free hand with a hand cart and nothing to do with it puts it
            // in the nearest store with room for one (where they stand, the
            // hall say, there may be none: the audit, 2026-11-24).
            let d = |s: u16| self.buildings[s as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - n.x).hypot(b.pose.y - n.y));
            self.stores.iter().copied().filter(|&s| s != n.at && self.shed_room(s, 1)).min_by(|&a, &b| d(a).total_cmp(&d(b)))
        } else {
            None
        };
        // A hunter brings the kills home to the lodge, where they are dressed:
        // the meat and the hides wait there for the haulers.
        let game_home = trade == Some(Kind::Hunter) && n.cargo == Cargo::Meat && n.carry > 0 && n.drop == NONE && !n.home_load && n.at != n.job;
        // A forester stacks the logs at the hut for its hand cart, while
        // there is room in the stack.
        let logs_home = trade == Some(Kind::Woodcutter)
            && n.cargo == Cargo::Wood
            && n.carry > 0
            && n.drop == NONE
            && n.at != n.job
            && self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.stored < SLOTS_FULL);
        // A forester's stone with no store to take it goes on the hut's pile.
        let stone_home = trade == Some(Kind::Woodcutter) && n.cargo == Cargo::Stone && n.carry > 0 && n.drop == NONE && !self.room_somewhere(Cargo::Stone);
        let want = if let Some(shed) = cart_back {
            n.reason = super::explain::Reason::CartBack;
            Want::Hub(shed, if n.mine_cart != NONE { State::ToWork } else { State::ToStore })
        } else if stone_home {
            n.reason = super::explain::Reason::Deliver;
            Want::Hub(n.job, State::ToWork)
        } else if game_home || logs_home {
            n.reason = if game_home { super::explain::Reason::GameHome } else { super::explain::Reason::LogsHome };
            Want::Hub(n.job, State::ToWork)
        } else { match phase {
            Phase::Day => {
                // One who went a day without food eats before anything
                // else: at home if the pantry has food, else the market
                // near by, else a store that has some (`breakfast`).
                if let Some(want) = Some(()).filter(|_| famished && n.carry == 0 && n.cart == 0).and_then(|_| self.breakfast(n, hall)) {
                    match want {
                        Some(place) => {
                            n.reason = super::explain::Reason::SupperOut;
                            Want::Hub(place, State::ToStore)
                        }
                        None => {
                            n.reason = super::explain::Reason::SupperHome;
                            Want::Home
                        }
                    }
                } else
                // A hauler carries a load on to where it is wanted. Else, to a
                // store: with a load, or for a sack the workshop is out of.
                if n.carry > 0 && n.drop != NONE {
                    n.reason = super::explain::Reason::CarryOn;
                    Want::Hub(n.drop, State::ToStore)
                } else if (n.carry > 0 && !hauling) || (working && short) {
                    // To a store with room for what is carried, or holding what is wanted.
                    match fetch.filter(|_| n.carry == 0 && working && short) {
                        // Where it is: a store, or the kiln or mine yard it waits at.
                        Some(from) => {
                            n.reason = super::explain::Reason::FetchInput;
                            Want::Hub(self.nearest_source(n, from).unwrap_or(hall), State::ToStore)
                        }
                        None => {
                            n.reason = super::explain::Reason::Deliver;
                            Want::Hub(self.nearest_store(n, hall, Need::Room(n.cargo)), State::ToStore)
                        }
                    }
                } else if working {
                    n.reason = super::explain::Reason::ToWork;
                    Want::Hub(n.job, State::ToWork)
                } else if guard && (!night_duty || self.alarm) {
                    n.reason = super::explain::Reason::Rounds;
                    Want::Loiter(self.rounds(n, hall, false))
                } else if resting {
                    n.reason = super::explain::Reason::NightRest;
                    Want::Home
                } else if let Some(shed) = (dedicated && n.cart == 0 && n.at != n.job).then(|| self.cart_for(n)).flatten() {
                    // A logistics hauler sets out with a cart from the center
                    // - or, with none there, a hand cart left at another store.
                    n.reason = super::explain::Reason::GetCart;
                    Want::Hub(shed, State::ToStore)
                } else if errand != NONE {
                    let built = self.buildings[errand as usize].as_ref().is_some_and(|b| b.built);
                    // (A roof to put on is building too.)
                    let roofing = self.buildings[errand as usize].as_ref().is_some_and(|b| b.roofing && b.kind().is_home());
                    // (So is an upgrade to work in.)
                    let roofing = roofing || n.errand == super::explain::Errand::Upgrade;
                    n.reason = super::explain::Reason::Errand;
                    Want::Hub(errand, if built && !roofing { State::ToFetch } else { State::ToBuild })
                } else if dedicated {
                    // Nothing to haul: waiting at the center.
                    n.reason = super::explain::Reason::HaulerWaits;
                    Want::Loiter(n.job)
                } else {
                    // Nothing to do: to the fire - or, for some, the market near by.
                    n.reason = super::explain::Reason::NothingToDo;
                    Want::Loiter(self.nearest_market(n).filter(|_| n.id % 3 == 1).unwrap_or(own_fire))
                }
            }
            Phase::Evening => {
                // Fuel or food for the house goes home - and from a workplace
                // that makes food, a load of it, or what was gathered, while
                // the pantry has room (`food_home`). Else to a store with
                // what was gathered; for supper, home if the pantry has food,
                // else to the market near by if it has, else to a store; and
                // then, if the house wants fuel or food, to a store for it.
                if n.home_load && n.carry > 0 {
                    n.reason = super::explain::Reason::HomeLoad;
                    Want::Home
                } else if self.food_home(n, day) {
                    n.reason = super::explain::Reason::FoodHome;
                    Want::Home
                } else if n.carry > 0 && n.drop != NONE {
                    n.reason = super::explain::Reason::CarryOn;
                    Want::Hub(n.drop, State::ToStore)
                } else if n.carry > 0 {
                    n.reason = super::explain::Reason::Deliver;
                    Want::Hub(self.nearest_store(n, hall, Need::Room(n.cargo)), State::ToStore)
                } else if n.fed_day != day && self.pantry(n.home) > 0 && n.state != State::Play {
                    // (A child out at play has no way home but by the hall,
                    // and goes to the market for supper, as ever.)
                    n.reason = super::explain::Reason::SupperHome;
                    Want::Home
                } else if n.fed_day != day {
                    n.reason = super::explain::Reason::SupperOut;
                    Want::Hub(self.supper_place(n, hall), State::ToStore)
                } else if self.needs_fuel(n, day) {
                    n.reason = super::explain::Reason::Fuel;
                    Want::Hub(self.nearest_store(n, hall, Need::Fuel), State::ToStore)
                } else if self.needs_clothes(n, day) {
                    n.reason = super::explain::Reason::Clothes;
                    Want::Hub(self.nearest_store(n, hall, Need::Clothes), State::ToStore)
                } else if let Some((at, bow)) = self.bow_errand(n, day) {
                    n.reason = if bow { super::explain::Reason::Bow } else { super::explain::Reason::Arrows };
                    Want::Hub(at, State::ToStore)
                } else if self.needs_pottery(n, day) {
                    n.reason = super::explain::Reason::Pottery;
                    Want::Hub(self.nearest_store(n, hall, Need::Pottery), State::ToStore)
                } else if self.pantry_room(n, day).is_some() {
                    n.reason = super::explain::Reason::Pantry;
                    Want::Hub(self.nearest_store(n, hall, Need::Food), State::ToStore)
                } else if ((n.pit != NONE || tavern.is_some()) && adult) || n.home == NONE {
                    n.reason = super::explain::Reason::EveningFire;
                    Want::Loiter(fire)
                } else {
                    // Children go straight back to their play.
                    n.reason = super::explain::Reason::ChildHome;
                    Want::Home
                }
            }
            Phase::Night => {
                if night_duty {
                    n.reason = super::explain::Reason::NightDuty;
                    Want::Loiter(self.rounds(n, hall, true))
                } else if n.home != NONE {
                    n.reason = super::explain::Reason::Bed;
                    Want::Home
                } else if let Some(t) = self.tent_for(n) {
                    // No roof of their own: their tent, in a tent city.
                    n.reason = super::explain::Reason::Tent;
                    Want::Tent(t)
                } else if self.clock.season() == WINTER {
                    // No roof of their own: on a winter night, in out of the
                    // cold - the tavern, or else the town hall.
                    n.reason = super::explain::Reason::WinterShelter;
                    Want::Loiter(self.taverns.first().copied().unwrap_or(hall))
                } else {
                    n.reason = super::explain::Reason::NightFire;
                    Want::Loiter(fire)
                }
            }
        } };
        match want {
            Want::Home => {
                if matches!(n.state, State::Home | State::Porch) {
                    return;
                }
                if n.at != NONE && self.route_home(n) {
                    n.state = State::ToHome;
                } else if n.at != hall && self.route_hub(n, hall) {
                    // Out in the open, or home is beyond this hub's reach: go by the hall.
                    n.state = State::ToStore;
                } else {
                    self.wait(n);
                }
            }
            Want::Tent(t) => {
                if n.state == State::Tent {
                    return;
                }
                let door = self.tent_door(t);
                if n.at != NONE && door.is_some_and(|d| self.route_door(n, d)) {
                    (n.state, n.dest) = (State::ToTent, NONE);
                } else if n.at != hall && self.route_hub(n, hall) {
                    // Out in the open, or the tent is beyond this hub's reach: go by the hall.
                    n.state = State::ToStore;
                } else {
                    self.wait(n);
                }
            }
            Want::Loiter(hub) => {
                if n.at == hub && n.state != State::Home {
                    if n.state != State::Loiter {
                        n.state = State::Loiter;
                        self.pick_loiter_spot(n);
                    }
                } else if self.route_hub(n, hub) || (hub != hall && self.route_hub(n, hall)) {
                    n.state = State::ToLoiter;
                } else {
                    self.wait(n);
                }
            }
            Want::Hub(hub, state) => {
                if state == State::ToWork && n.at == hub && n.state != State::Home {
                    self.start_work(n);
                } else if state == State::ToBuild && n.state == State::Build {
                    // Already at it.
                } else if self.route_hub(n, hub) {
                    n.state = state;
                } else if hub != hall && n.at != hall && self.route_hub(n, hall) {
                    // No direct way known from here: the hall knows the way to everything.
                    n.state = State::ToStore;
                } else {
                    self.wait(n);
                }
            }
        }
    }

    /// A fire, tavern or market near the one the villager stands at, to
    /// wander over to.
    fn neighbour(&self, n: &Npc) -> Option<u16> {
        let k = self.haunts.len();
        let start = hash2(n.id, self.clock.tick as u32, 13) as usize;
        (0..k).map(|j| self.haunts[(start + j) % k]).find(|&h| {
            let Some(Some(b)) = self.buildings.get(h as usize) else { return false };
            h != n.at && !b.kind().is_store() && (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2) < STROLL_REACH * STROLL_REACH
        })
    }

    /// The night watch's beat: from one of the village's gathering places to
    /// another, standing a while at each.
    /// By day: a walk between the gathering places. By night: between the
    /// taverns and the fire pits.
    fn rounds(&self, n: &Npc, hall: u16, night: bool) -> u16 {
        // With towers to man, the guards on duty man them, day and night
        // (those soldiers do not; and a ballista only soldiers work).
        let towers: Vec<u16> = self.towers.iter().copied().filter(|&t| self.buildings[t as usize].as_ref().is_some_and(|b| b.kind() == Kind::Tower) && !self.manned_by_soldiers(t)).collect();
        if !towers.is_empty() {
            return towers[n.id as usize % towers.len()];
        }
        let roll = hash2(n.id, self.clock.tick as u32 / 20, 9);
        let linger = if night { 5 } else { 9 };
        if n.state == State::Loiter && n.at != NONE && !roll.is_multiple_of(linger) {
            return n.at;
        }
        let list = if night && !self.night_beat.is_empty() {
            &self.night_beat
        } else {
            &self.haunts
        };
        list.get((roll >> 8) as usize % list.len().max(1)).copied().unwrap_or(hall)
    }

    /// At sowing time a farm wants only its sowers - and the other hands
    /// while there are trees in the way to fell.
    fn farm_hand(&self, n: &Npc) -> bool {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return true };
        let Some(s) = b.sweep.as_ref().filter(|s| s.task == Task::Sow) else { return true };
        s.sowers.contains(&n.id) || s.sowers_seen.iter().any(|&t| self.clock.tick > t + SOWER_STALE) || s.forest_ahead
    }

    /// Is there room for wood in the stores? Then anyone with nothing else to
    /// do fells trees.
    fn wood_wanted(&self) -> bool {
        self.wood < self.target(plan::Aim::Good(Cargo::Wood))
    }

    /// How much of wood or stone the free hands gather up to: twice what the
    /// plan wants, while the stores have room (owner, 2026-11-20).
    pub(super) fn odd_job_aim(&self, c: Cargo) -> u32 {
        (2 * self.target(plan::Aim::Good(c))).min(self.capacity(c))
    }

    /// A hub other than `at` from which a free hand can find a tree (or
    /// loose stones) to gather: the hall, else the nearest forester's hut
    /// with one in reach - and why they go there.
    fn odd_job_hub(&mut self, at: u16, wood: bool, stone: bool) -> Option<(u16, super::explain::Reason)> {
        let pos = |g: &Game, i: u16| g.buildings.get(i as usize).and_then(|b| b.as_ref()).filter(|b| b.built).map(|b| (b.pose.x, b.pose.y));
        let here = pos(self, at)?;
        let mut hubs: Vec<u16> = self.hall.into_iter().collect();
        let mut huts: Vec<u16> = (0..self.buildings.len() as u16).filter(|&i| self.kind_of(i) == Some(Kind::Woodcutter)).collect();
        huts.sort_by(|&a, &b| {
            let d = |i: u16| pos(self, i).map_or(f32::MAX, |p| (p.0 - here.0).hypot(p.1 - here.1));
            d(a).total_cmp(&d(b))
        });
        hubs.extend(huts.into_iter().take(2));
        for hub in hubs.into_iter().filter(|&h| h != at) {
            let Some(from) = pos(self, hub) else { continue };
            if wood && self.find_tree(from, hub, true).is_some() {
                return Some((hub, super::explain::Reason::Fell));
            }
            if stone && self.find_stones(from, hub).is_some() {
                return Some((hub, super::explain::Reason::Stones));
            }
        }
        None
    }

    /// The errand this villager should run: the one already taken on, or else
    /// the nearest site that needs hands, or else the nearest building with a
    /// load waiting that a store has room for. NONE if there is nothing to do.
    /// What a starred site (`Game::starred`, the first starred first) asks
    /// of a free hand: to build it, while it has room for another builder
    /// and something to build with - else to bring it what it waits for,
    /// the nearest load on its way there. The site, or the store to fetch
    /// from and the haul.
    fn star_errand(&self, n: &Npc) -> Option<(u16, Option<usize>)> {
        let dist2 = |i: u16| self.buildings[i as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2));
        for &s in &self.starred {
            let Some(b) = self.buildings[s as usize].as_ref() else { continue };
            if b.builders < b.kind().max_builders() && (b.trees || b.stones || self.can_build(s)) && self.safe_to_build(s) {
                return Some((s, None));
            }
            if let Some((k, h)) = self.hauls.iter().enumerate().filter(|(_, h)| h.to == s && h.loads > 0).min_by(|a, b| dist2(a.1.from).total_cmp(&dist2(b.1.from))) {
                return Some((h.from, Some(k)));
            }
        }
        None
    }

    fn claim_errand(&mut self, n: &mut Npc) -> u16 {
        // A logistics hauler only carries; while one waits for a load, the
        // jobless leave the loads to it and build, fell or forage instead.
        let dedicated = self.kind_of(n.job) == Some(Kind::Logistics);
        let loads = dedicated || self.haulers_free == 0;
        // A starred site calls before anything - even away from another
        // errand, unless that is a starred site already.
        let star = self.star_errand(n).filter(|&(_, load)| if dedicated { load.is_some() } else { loads || load.is_none() });
        // (A hauler hired from building leaves the site.)
        if (star.is_none_or(|(s, _)| s == n.site) || self.starred.contains(&n.site))
            && let Some(Some(b)) = self.buildings.get(n.site as usize)
            && ((!b.built && !dedicated && self.can_build(n.site)) || (b.built && self.waiting(b).is_some()) || (n.drop != NONE && b.kind().is_store()))
        {
            return n.site;
        }
        self.leave_errand(n);
        // An errand given up before anything was fetched leaves nothing to carry on.
        if n.carry == 0 {
            n.drop = NONE;
        }
        let (mut best, mut best_d) = (NONE, f32::MAX);
        let mut haul = None;
        let mut why = super::explain::Errand::None;
        // (Nothing nearer can beat a starred site's call.)
        if let Some((to, load)) = star {
            (best, best_d, haul, why) = (to, -1.0, load, super::explain::Errand::Star);
        }
        // A load into a soldiers' store goes before any civil work - the
        // ones out of it first - and in war before a starred site too (the
        // owner, 2026-11-21).
        let worth = |h: &Haul| self.haul_worth(h, (n.x, n.y), n.capacity());
        if loads && (best == NONE || self.at_war()) {
            let military = |h: &&Haul| h.loads > 0 && self.kind_of(h.to).is_some_and(|k| k.is_military());
            if let Some((k, h)) = self.hauls.iter().enumerate().filter(|(_, h)| military(h)).max_by(|a, b| a.1.urgent.cmp(&b.1.urgent).then(worth(a.1).total_cmp(&worth(b.1)))) {
                (best, best_d, haul, why) = (h.from, -2.0, Some(k), super::explain::Errand::Military);
            }
        }
        // So do arms waiting at a smith, from the first one made, one
        // carrier a load - the nearest smith (the owner, 2026-11-24).
        if loads && (best == NONE || self.at_war()) && best_d > -2.0 {
            let away = |b: &Building| (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2);
            let waits = |b: &&Building| arms_smith(b.kind()) && self.waiting(b).is_some_and(|(_, amount)| amount.div_ceil(SLOT_UNITS) > b.builders);
            if let Some((p, _)) = self.pickups.iter().filter_map(|&p| self.buildings[p as usize].as_ref().filter(waits).map(|b| (p, away(b)))).min_by(|a, b| a.1.total_cmp(&b.1)) {
                (best, best_d, haul, why) = (p, -2.0, None, super::explain::Errand::Arms);
            }
        }
        // Then an upgrade's materials, before any other load or work - the
        // best worth the walk first (the owner, 2026-11-30: upgrades went
        // last of all). (A load of what the upgrade takes into the building
        // being upgraded: the haulers' list is made anew each round.)
        if loads && best == NONE {
            let for_upgrade = |h: &Haul| {
                h.loads > 0 && self.buildings[h.to as usize].as_ref().is_some_and(|b| b.upgrading && b.kind().upgrade_cost().iter().any(|&(c, _)| c == h.cargo))
            };
            if let Some((k, h)) = self.hauls.iter().enumerate().filter(|(_, h)| for_upgrade(h)).max_by(|a, b| worth(a.1).total_cmp(&worth(b.1))) {
                (best, best_d, haul, why) = (h.from, -2.0, Some(k), super::explain::Errand::UpgradeLoad);
            }
        }
        let dist2 = |b: &Building| (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2);
        // A crew with nothing to do carries out what its own workplace has
        // made before it looks for other work.
        let own = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).filter(|b| b.built);
        if best == NONE && own.is_some_and(|b| self.waiting(b).map_or(0, |(_, amount)| amount / SLOT_UNITS) > b.builders) {
            (best, best_d, why) = (n.job, 0.0, super::explain::Errand::OwnOutput);
        }
        // A workplace or a site that has run out of what it works with comes
        // before any building: the nearest urgent load into one.
        // A load is weighed by the most wanted for the walk (owner,
        // 2026-11-20): what this hauler can carry of it, over the way to the
        // store and on to where it goes - ten wood a little further beats
        // one wood near.
        if best == NONE && loads {
            // (A house's site counts as any other: a far one waited a whole
            // day for its wood while nearer loads went first, 2026-11-20.)
            // (A store's site too: a barn going up waited all day for its
            // wood while its builders went to other sites - 2026-11-26.)
            // (A market's site too: only a built market's stalls are filled
            // otherwise - its site waited days for its wood, 2026-11-30.)
            let into_work = |h: &Haul| h.urgent && h.loads > 0 && self.buildings[h.to as usize].as_ref().is_some_and(|b| (!b.kind().is_store() || !b.built) && (!b.kind().is_home() || !b.built) && (b.kind() != Kind::Market || !b.built));
            let from = |(k, h): (usize, &Haul)| self.buildings[h.from as usize].as_ref().map(|b| (k, h.from, dist2(b), worth(h)));
            if let Some((k, from, d, _)) = self.hauls.iter().enumerate().filter(|(_, h)| into_work(h)).filter_map(from).max_by(|a, b| a.3.total_cmp(&b.3)) {
                (best, best_d, haul, why) = (from, d, Some(k), super::explain::Errand::UrgentInto);
            }
        }
        // Then a stack on the ground where a building was pulled down, at a
        // medium call (the owner, 2026-12-01): after the starred sites, the
        // soldiers' loads, an upgrade's, a crew's own and the urgent loads
        // into workplaces, before any building and any other load - the
        // nearest, one carrier a load. (Only the forester's hut, below, is
        // built before it.)
        if best == NONE && loads {
            let away = |b: &Building| (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2);
            let waits = |b: &&Building| self.waiting(b).is_some_and(|(_, amount)| amount.div_ceil(SLOT_UNITS) > b.builders);
            if let Some((p, _)) = self.stacks.iter().filter(|p| self.pickups.contains(p)).filter_map(|&p| self.buildings[p as usize].as_ref().filter(waits).map(|b| (p, away(b)))).min_by(|a, b| a.1.total_cmp(&b.1)) {
                (best, best_d, why) = (p, -0.25, super::explain::Errand::Stack);
            }
        }
        for &s in self.sites.iter().filter(|_| haul.is_none() && !dedicated) {
            let Some(b) = self.buildings[s as usize].as_ref() else { continue };
            // A forester's hut is built before any other site (the owner,
            // 2026-11-20) - the nearest first, but after a starred one (-1);
            // then a wall a giant broke counts as 32 times as near, any other
            // wall, gate or moat eight times (the owner, 2026-11-26) - and so
            // does a site nobody has begun SITE_WAIT_DAYS after it was marked
            // (else, with many near, a far house waited all day: the season
            // test, 2026-11-26) - a well four times; the rest by how near
            // they are.
            let d = if b.kind() == Kind::Woodcutter {
                dist2(b) / 1e9 - 0.5
            } else if b.broken {
                dist2(b) / 1024.0
            } else if b.kind().laid() || (b.progress == 0 && b.builders == 0 && self.clock.day() >= b.since + SITE_WAIT_DAYS) {
                dist2(b) / 64.0
            } else if b.kind() == Kind::Well {
                dist2(b) / 16.0
            } else {
                dist2(b)
            };
            // (A site nobody is building counts as four times as near: each
            // has a builder before a near one has its third - the owner's
            // builders first, 2026-11-26: a barn 700 px out waited a day.)
            let d = if b.builders == 0 { d / 16.0 } else { d };
            if b.builders < b.kind().max_builders() && d < best_d && (b.trees || b.stones || self.can_build(s)) && self.safe_to_build(s) {
                (best, best_d, why) = (s, d, super::explain::Errand::Build);
            }
        }
        // A building's upgrade ordered, its materials all there: up to
        // UPGRADE_BUILDERS at it (since 2026-11-26).
        for &u in self.upgrades.iter().filter(|_| haul.is_none() && !dedicated) {
            let Some(b) = self.buildings.get(u as usize).and_then(|b| b.as_ref()) else { continue };
            let there = b.kind().upgrade_cost().iter().zip(b.up_goods).all(|(&(_, k), have)| have as u32 >= k);
            if b.upgrading && b.builders < UPGRADE_BUILDERS && there && dist2(b) < best_d {
                (best, best_d, why) = (u, dist2(b), super::explain::Errand::Upgrade);
            }
        }
        // A house earning its new roof, the wood for it there: a roofer, one
        // to a house.
        for &h in self.roofs.iter().filter(|_| haul.is_none() && !dedicated) {
            let Some(b) = self.buildings.get(h as usize).and_then(|b| b.as_ref()) else { continue };
            let needs = super::content::roof_needs(b);
            if b.roofing && b.builders == 0 && !needs.is_empty() && needs.iter().all(|&(c, k)| b.goods[c as usize] >= k) && dist2(b) < best_d {
                (best, best_d, why) = (h, dist2(b), super::explain::Errand::Roof);
            }
        }
        // Else the nearest load to carry: from a workplace to a store, or an
        // urgent one of the haulers' (`Game::plan_hauls`), which counts as
        // four times as near.
        let nearest_haul = |urgent: bool, within: f32| {
            let from = |(k, h): (usize, &Haul)| self.buildings[h.from as usize].as_ref().map(|b| (k, h.from, dist2(b), worth(h)));
            self.hauls.iter().enumerate().filter(|(_, h)| h.loads > 0 && h.urgent == urgent).filter_map(from).filter(|&(_, _, d, _)| d < within).max_by(|a, b| a.3.total_cmp(&b.3)).map(|(k, f, d, _)| (k, f, d))
        };
        if best == NONE && loads {
            for &p in &self.pickups {
                let Some(b) = self.buildings[p as usize].as_ref() else { continue };
                // One carrier per load waiting.
                let loads = self.waiting(b).map_or(0, |(_, amount)| amount / SLOT_UNITS);
                if loads > b.builders && dist2(b) < best_d {
                    (best, best_d, why) = (p, dist2(b), super::explain::Errand::Pickup);
                }
            }
            if let Some((k, from, _)) = nearest_haul(true, best_d * 16.0) {
                (best, haul, why) = (from, Some(k), super::explain::Errand::UrgentHaul);
            }
        }
        // Else any other load of the haulers'.
        if best == NONE
            && loads
            && let Some((k, from, _)) = nearest_haul(false, f32::MAX)
        {
            (best, haul, why) = (from, Some(k), super::explain::Errand::Haul);
        }
        n.errand = why;
        if let Some(h) = haul.map(|k| &mut self.hauls[k]) {
            // A cart takes several loads at once.
            h.loads -= (n.capacity() / CARRY_MAX as u32).min(h.loads as u32) as u8;
            h.amount = h.amount.saturating_sub(n.capacity());
            (n.drop, n.cargo) = (h.to, h.cargo);
        }
        if let Some(Some(b)) = self.buildings.get_mut(best as usize) {
            b.builders += 1;
            n.site = best;
            self.haulers_free -= (dedicated && self.haulers_free > 0) as usize;
        }
        best
    }

    /// Should this villager go for clothes? Anyone, children too, from
    /// autumn, with nothing warm to wear by spring - while the stores have
    /// clothes.
    fn needs_clothes(&self, n: &Npc, _day: u32) -> bool {
        !n.guest && self.clothes + self.coats > 0 && matches!(self.clock.season(), AUTUMN | WINTER) && n.worn_out < self.clock.next_spring()
    }

    /// A grown-up of a house of tier 2 or more whose pottery is gone, while
    /// the stores hold some, with nothing in hand.
    fn needs_pottery(&self, n: &Npc, day: u32) -> bool {
        let Some(Some(home)) = self.buildings.get(n.home as usize) else { return false };
        !n.guest && n.adult(day) && n.carry == 0 && self.pottery > 0 && home.kind().is_home() && home.tier >= 2 && home.pots_until <= day as i32
    }

    /// Should this villager fetch fuel for the house? A grown-up, or a child
    /// past half its childhood, with nothing in hand, from summer on, while
    /// the house has room for a load and the stores have fuel.
    fn needs_fuel(&self, n: &Npc, day: u32) -> bool {
        let old_enough = day as i32 - n.born >= CHILD_DAYS / 2;
        let Some(Some(home)) = self.buildings.get(n.home as usize) else { return false };
        old_enough
            && n.carry == 0
            && !n.guest
            && home.kind().is_home()
            && home.input + CARRY_MAX <= HOUSE_FUEL
            && self.clock.season() != crate::time::SPRING
            && (self.wood > 0 || self.coal > 0)
    }

    /// Supper at home, from the pantry, if it has food.
    fn eat_at_home(&mut self, n: &mut Npc, day: u32) -> bool {
        // (A home: never a store's goods taken past the town's count.)
        let Some(home) = self.buildings.get_mut(n.home as usize).and_then(|b| b.as_mut()).filter(|b| b.kind().is_home()) else { return false };
        let Some(c) = MEALS.into_iter().find(|&c| home.goods[c as usize] > 0) else { return false };
        home.goods[c as usize] -= 1;
        self.tally(c, 0, 1);
        (n.fed_day, n.hunger) = (day, 0);
        true
    }

    /// Food in a home's pantry.
    pub(super) fn pantry(&self, home: u16) -> u32 {
        self.buildings.get(home as usize).and_then(|b| b.as_ref()).filter(|b| b.kind().is_home()).map_or(0, |b| MEALS.iter().map(|&c| b.goods[c as usize]).sum())
    }

    /// Should this villager fetch food for the pantry, and how much has it
    /// room for? A grown-up, fed, with nothing in hand, while the pantry has
    /// room for half its fill and the stores have food to spare.
    fn pantry_room(&self, n: &Npc, day: u32) -> Option<u32> {
        let (room, fill) = self.pantry_space(n, day)?;
        (n.carry == 0 && n.fed_day == day && room * 2 >= fill).then_some(room)
    }

    /// The room in a grown-up's home pantry, and its fill, while the stores
    /// have food to spare (in a lean time nobody takes food home).
    fn pantry_space(&self, n: &Npc, day: u32) -> Option<(u32, u32)> {
        let Some(Some(home)) = self.buildings.get(n.home as usize) else { return None };
        let fill = PANTRY_DAYS * home.kind().beds().0 as u32;
        let room = fill.saturating_sub(self.pantry(n.home) + home.pantry_due);
        (n.adult(day) && !n.guest && home.kind().is_home() && room > 0 && self.pantry_spare).then_some((room, fill))
    }

    /// Of an evening, food from where it is made goes home: a gatherer's
    /// catch (a forager's, a fisher's) instead of to a store; or, leaving a
    /// workplace that keeps food it made - a bakery's bread, a mill's flour,
    /// a lodge's meat, a farm's meat - a load of it, taken from
    /// there. Only while the pantry has room; carried home like any load.
    fn food_home(&mut self, n: &mut Npc, day: u32) -> bool {
        if n.home_load || n.drop != NONE {
            return false;
        }
        let Some((room, _)) = self.pantry_space(n, day) else { return false };
        let gathered = n.carry > 0 && MEALS.contains(&n.cargo) && matches!(self.kind_of(n.job), Some(Kind::Forager | Kind::Dock));
        if !gathered {
            if n.carry > 0 || n.at != n.job || n.job == NONE {
                return false;
            }
            let Some(Some(b)) = self.buildings.get_mut(n.job as usize) else { return false };
            // (What it made is where `made` keeps it - a farm's crop in its yard.)
            let own = output_of(b).filter(|c| MEALS.contains(c) && b.made() > 0).map(|c| (c, None));
            let yard = super::YARD_GOODS.iter().enumerate().find(|&(k, c)| MEALS.contains(c) && b.yard[k] > 0).map(|(k, &c)| (c, Some(k)));
            let Some((cargo, slot)) = own.or(yard) else { return false };
            let have = slot.map_or(b.made(), |k| b.yard[k]) as u32;
            let load = have.min(room).min(CARRY_MAX as u32);
            match slot {
                Some(k) => b.yard[k] -= load as u8,
                None => *b.made_mut() -= load as u8,
            }
            n.take_load(cargo, load as u8);
        }
        n.home_load = true;
        if let Some(Some(home)) = self.buildings.get_mut(n.home as usize) {
            home.pantry_due += n.carry as u32;
        }
        true
    }

    /// The nearest market within MARKET_REACH of the villager's home (or of
    /// the villager, for the homeless).
    pub(super) fn nearest_market(&self, n: &Npc) -> Option<u16> {
        let from = self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).map_or((n.x, n.y), |b| (b.pose.x, b.pose.y));
        let mut best: Option<(f32, u16)> = None;
        // (The markets, listed once a tick in `take_stock`.)
        for &i in &self.markets {
            // (A market with nobody minding a stall hands nothing out.)
            let Some(b) = self.buildings[i as usize].as_ref().filter(|b| b.built && b.kind() == Kind::Market && b.workers > 0) else { continue };
            let d = (b.pose.x - from.0).powi(2) + (b.pose.y - from.1).powi(2);
            if d < MARKET_REACH * MARKET_REACH && best.is_none_or(|(most, _)| d < most) {
                best = Some((d, i as u16));
            }
        }
        best.map(|(_, i)| i)
    }

    /// Gives up the villager's errand, if any. Returns NONE.
    pub(super) fn leave_errand(&mut self, n: &mut Npc) -> u16 {
        if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
            b.builders = b.builders.saturating_sub(1);
        }
        n.site = NONE;
        NONE
    }

    /// The nearest store that serves a need: with room for a load, holding a
    /// good, any food, or fuel. The hall if there is none - but for a load
    /// with no room anywhere, the store keeping it nearest, to be set down
    /// over its room (`over_store`; not the hall, which keeps nothing).
    fn nearest_store(&self, n: &Npc, hall: u16, need: Need) -> u16 {
        // Arms and armour go first to the garrisons that use them: the
        // nearest one gathering it with room for it; else to the nearest
        // armory or arrow supply gathering it (2026-11-24: not to the hall,
        // to be carried on from there).
        if let Need::Room(c) = need
            && Cargo::ARMS.contains(&c)
        {
            let near = |gathers: fn(Kind) -> bool| {
                let takes = |b: &Building| gathers(b.kind()) && b.built && b.flow[c as usize] == super::building::Flow::Pull && b.goods[c as usize] < b.room(c as usize);
                self.stores.iter().filter_map(|&s| self.buildings[s as usize].as_ref().filter(|b| takes(b)).map(|b| (s, (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2)))).min_by(|a, b| a.1.total_cmp(&b.1))
            };
            if let Some((s, _)) = near(super::war::is_garrison).or_else(|| near(|k| matches!(k, Kind::Armory | Kind::ArrowSupply))) {
                return s;
            }
        }
        let serves = |b: &Building| match need {
            // (Not one told to give it up - a camp left behind, a store the
            // player empties, `Building::policy`: a load carried on from a
            // full store went back into the camp it had come out of.)
            Need::Room(c) => b.goods[c as usize] < b.room(c as usize) && b.policy[c as usize] != super::building::Flow::Empty,
            Need::Food => Cargo::EDIBLE.iter().any(|&c| b.goods[c as usize] > 0),
            Need::Fuel => b.goods[Cargo::Coal as usize] + b.goods[Cargo::Wood as usize] > 0,
            Need::Clothes => b.goods[Cargo::Clothes as usize] + b.goods[Cargo::Coats as usize] > 0,
            Need::Pottery => b.goods[Cargo::Pottery as usize] > 0,
        };
        let mut best = (hall, f32::MAX);
        for &s in &self.stores {
            if let Some(b) = self.buildings[s as usize].as_ref().filter(|b| serves(b)) {
                let d = (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2);
                if d < best.1 {
                    best = (s, d);
                }
            }
        }
        if let (Need::Room(c), f32::MAX) = (need, best.1) {
            let over = self.over_store(n.at, (n.x, n.y), c);
            return if over == NONE { hall } else { over };
        }
        best.0
    }

    /// At a store: hand in what is carried. What this store has no room
    /// for is carried on to the nearest that has; what none has room for
    /// is set down here, over its room (`Game::put_over`). Nothing is lost
    /// (the owner, 2026-11-24: till then what did not fit was gone - 116
    /// carts in 25 days of one game, a sheaf of arrows carried to a hall
    /// that keeps none - and the player saw things made and then nowhere).
    fn unload(&mut self, n: &mut Npc) {
        // A load moved from another store, or carried on from one that was
        // full, was counted as come in when it first came.
        let fresh = n.drop == NONE;
        n.drop = NONE;
        let mut carry = n.carry as u32;
        // Fish and meat keep in barrels: what the store's barrels have no room
        // for, a third of it spoils - come in and used, both (`Game::spoiled`).
        if fresh && matches!(n.cargo, Cargo::Fish | Cargo::Meat) {
            let kept = self.held_at(n.at, Cargo::Barrels) * BARREL_KEEPS;
            let held = self.held_at(n.at, Cargo::Fish) + self.held_at(n.at, Cargo::Meat);
            let open = carry.saturating_sub(kept.saturating_sub(held));
            let spoilt = (open + 1) / 3;
            carry -= spoilt;
            self.tally(n.cargo, spoilt, spoilt);
            self.spoiled[0] += spoilt;
        }
        if fresh {
            self.tally(n.cargo, carry, 0);
        }
        let left = carry - self.put(n.at, n.cargo, carry);
        n.carry = 0;
        if left == 0 {
            return;
        }
        let hall = self.hall.unwrap_or(NONE);
        let on = self.nearest_store(n, hall, Need::Room(n.cargo));
        let room = on != n.at && self.buildings.get(on as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.goods[n.cargo as usize] < b.room(n.cargo as usize) && b.policy[n.cargo as usize] != super::building::Flow::Empty);
        // (None has room: over its room where it is kept - here, or on at
        // the store nearest that keeps it, never the hall: `over_store`.)
        let over = if room { on } else { self.over_store(n.at, (n.x, n.y), n.cargo) };
        if over == NONE {
            // (No store but the hall: lost, counted as used.)
            self.tally(n.cargo, 0, left);
        } else if over != n.at {
            (n.carry, n.drop) = (left as u8, over);
        } else {
            self.put_over(n.at, n.cargo, left);
        }
    }

    /// Where one a day without food goes to eat, by day: home (`Some(None)`)
    /// if its pantry has food, else the market near by with food on its
    /// stalls, else the nearest store holding some - but not the place they
    /// stand at, where there was none for them. `None` with no food
    /// anywhere: they go about their day.
    fn breakfast(&self, n: &Npc, hall: u16) -> Option<Option<u16>> {
        if self.pantry(n.home) > 0 {
            return Some(None);
        }
        let place = self.supper_place(n, hall);
        let has = self.buildings.get(place as usize).and_then(|b| b.as_ref()).is_some_and(|b| MEALS.iter().any(|&c| b.goods[c as usize] > 0));
        (place != n.at && has).then_some(Some(place))
    }

    /// Where a villager goes for a meal out: the market near home
    /// (`MARKET_REACH`) with food on its stalls; else the nearest store
    /// holding food; else, with none in any store, the nearest market with
    /// food however far (the audit, 2026-11-24: with the stores empty and
    /// 800 meals on the stalls, whoever lived out of a market's reach went
    /// to the hall for supper and found none); the hall if there is none
    /// anywhere.
    fn supper_place(&self, n: &Npc, hall: u16) -> u16 {
        let home = self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).map_or((n.x, n.y), |b| (b.pose.x, b.pose.y));
        // (Minded, with food on a stall.)
        let stocked = |from: (f32, f32), within: f32| {
            self.markets
                .iter()
                .filter_map(|&i| {
                    let b = self.buildings[i as usize].as_ref().filter(|b| b.built && b.kind() == Kind::Market && b.workers > 0 && Game::market_food(b) > 0)?;
                    let d = (b.pose.x - from.0).powi(2) + (b.pose.y - from.1).powi(2);
                    (d < within * within).then_some((d, i))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, i)| i)
        };
        if let Some(m) = stocked(home, MARKET_REACH) {
            return m;
        }
        if Cargo::EDIBLE.iter().any(|&c| self.stock(c) > 0) {
            return self.nearest_store(n, hall, Need::Food);
        }
        stocked((n.x, n.y), f32::MAX).unwrap_or(hall)
    }

    /// At a store in the evening: eat.
    fn eat(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        // (By day only one arriving - or one a day without food.)
        if (phase == Phase::Day && n.state != State::Arrive && n.hunger == 0) || n.fed_day == day {
            return;
        }
        let last_fed = std::mem::replace(&mut n.fed_day, day);
        let order = MEALS;
        // At a market, from its stalls first.
        if let Some(Some(m)) = self.buildings.get_mut(n.at as usize).filter(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Market && b.workers > 0))
            && let Some(c) = order.into_iter().find(|&c| m.goods[c as usize] > 0)
        {
            m.goods[c as usize] -= 1;
            self.tally(c, 0, 1);
            n.hunger = 0;
            return;
        }
        match order.into_iter().find(|&c| self.held_at(n.at, c) > 0) {
            Some(c) => {
                self.take(n.at, c, 1);
                self.tally(c, 0, 1);
                n.hunger = 0;
                // Ale with supper, while more than the tavern's share is left.
                if n.adult(day) && n.ale_day != day && self.ale > ALE_RESERVE && self.take(n.at, Cargo::Ale, 1) == 1 {
                    self.tally(Cargo::Ale, 0, 1);
                    n.ale_day = day;
                }
            }
            // Nothing here: on to a store that has food, if any has - or a
            // market's stalls (the audit, 2026-11-24: they were not asked,
            // and with the stores empty a villager was marked fed, a day
            // hungrier, beside 800 meals on the stalls) - and only if none
            // has does the day go by hungry.
            // (Nor with food in their own pantry: one standing at the hall
            // as evening came lost supper there, ten meals at home.)
            None if Cargo::EDIBLE.iter().any(|&c| self.stock(c) > 0) || self.market_food > 0 || self.pantry(n.home) > 0 => n.fed_day = last_fed,
            None => n.hunger += 1,
        }
    }

    fn wait(&mut self, n: &mut Npc) {
        n.state = State::Wait;
        n.timer = 50 + self.rng.below(60);
        n.path.clear();
    }

    /// Plans a walk to a hub's door: by the hub's own field, or (for the hall,
    /// from far away) the map-wide one, or failing that backwards along the
    /// field of the hub the villager stands at.
    pub(super) fn route_hub(&mut self, n: &mut Npc, hub: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(hub as usize) else { return false };
        if n.at != NONE && n.at != hub {
            n.from = n.at;
        }
        let door = b.door_px();
        let seed = hash2(n.id, self.clock.tick as u32, 5);
        // Everyone ends on a slightly different pixel, so doorsteps do not wear to a point.
        let end = (door.0 + (seed & 3) as f32 - 1.5, door.1 + ((seed >> 2) & 3) as f32 - 1.5);
        let here = (n.x, n.y);
        let hall = self.hall == Some(hub);
        let at_hall = self.hall == Some(n.at);
        let own = self.fields.get(hub as usize).and_then(|f| f.as_ref());
        let stood_at = if n.at != hub { self.fields.get(n.at as usize).and_then(|f| f.as_ref()) } else { None };
        let far = self.far.as_ref();
        let stray = if n.cart > 0 || n.wagon { CART_STRAY } else { STRAY };
        let ok = own.is_some_and(|f| self.nav.route(f, here, end, false, seed, stray, &mut n.path))
            || (hall && far.is_some_and(|f| self.nav.route(f, here, end, false, seed, stray, &mut n.path)))
            || stood_at.is_some_and(|f| self.nav.route(f, door, end, true, seed, stray, &mut n.path))
            || (at_hall && !hall && far.is_some_and(|f| self.nav.route(f, door, end, true, seed, stray, &mut n.path)));
        if ok {
            n.dest = hub;
            n.at = NONE;
            n.next = 0;
        }
        ok
    }

    /// Plans the walk home from the hub the villager stands at: the way from
    /// home to that hub, walked backwards.
    /// A child out at play goes home by way of its fire pit (or the hall):
    /// houses have no way-field of their own.
    fn route_child_home(&mut self, n: &mut Npc, door: (f32, f32)) -> bool {
        let hub = if n.pit != NONE { n.pit } else { self.hall.unwrap_or(NONE) };
        let (Some(Some(f)), Some(Some(b))) = (self.fields.get(hub as usize), self.buildings.get(hub as usize)) else { return false };
        let seed = hash2(n.id, self.clock.tick as u32, 9);
        let mut back = Vec::new();
        if !self.nav.route(f, (n.x, n.y), b.door_px(), false, seed, STRAY, &mut n.path) || !self.nav.route(f, door, door, true, seed, STRAY, &mut back) {
            return false;
        }
        n.path.extend(back);
        (n.dest, n.at, n.next) = (n.home, NONE, 0);
        true
    }

    fn route_home(&mut self, n: &mut Npc) -> bool {
        let Some(Some(home)) = self.buildings.get(n.home as usize) else { return false };
        let door = home.door_px();
        let ok = self.route_door(n, door);
        if ok {
            n.dest = n.home;
        }
        ok
    }

    /// Plans the walk from the hub the villager stands at (or the hall, by
    /// the map-wide field) to a door: the way from it to the hub, walked
    /// backwards.
    fn route_door(&mut self, n: &mut Npc, door: (f32, f32)) -> bool {
        let seed = hash2(n.id, self.clock.tick as u32, 6);
        let stood_at = self.fields.get(n.at as usize).and_then(|f| f.as_ref());
        let far = if self.hall == Some(n.at) { self.far.as_ref() } else { None };
        let ok = stood_at.is_some_and(|f| self.nav.route(f, door, door, true, seed, STRAY, &mut n.path))
            || far.is_some_and(|f| self.nav.route(f, door, door, true, seed, STRAY, &mut n.path));
        if ok {
            n.at = NONE;
            n.next = 0;
        }
        ok
    }

    /// Plans the walk from a hub out to a spot in the wild: the way from that
    /// spot to the hub, walked backwards.
    pub(super) fn route_spot(&mut self, n: &mut Npc, hub: u16, spot: (f32, f32)) -> bool {
        let Some(Some(f)) = self.fields.get(hub as usize) else { return false };
        let seed = hash2(n.id, self.clock.tick as u32, 7);
        if !self.nav.route(f, spot, spot, true, seed, STRAY, &mut n.path) {
            return false;
        }
        (n.tx, n.ty) = spot;
        // The hub set out from: a forager keeps within reach of it.
        n.dest = hub;
        n.at = NONE;
        n.next = 0;
        true
    }

    /// How quick walking is on the world pixel `i`, against plain ground (no snow).
    pub(super) fn pace_at(&self, i: usize) -> f32 {
        self.world.pace_at(i)
    }

    /// Seconds' walk from `from` to building `to`'s door, the way its flow
    /// field leads, at each pixel's pace (`pace_at`); None if its field does
    /// not reach there.
    pub fn walk_secs(&self, from: (f32, f32), to: u16) -> Option<f32> {
        use super::nav::{DIRS, DIR_GOAL};
        let f = self.fields.get(to as usize)?.as_ref()?;
        let (mut cx, mut cy) = ((from.0 / CELL as f32).floor() as i32, (from.1 / CELL as f32).floor() as i32);
        let edge = self.world.size as i32 - 1;
        let mut ticks = 0.0;
        for _ in 0..f.w * f.h {
            let d = f.dir_at(cx, cy);
            if d == DIR_GOAL {
                return Some(ticks / TICKS_PER_SEC as f32);
            }
            let (dx, dy) = *DIRS.get(d as usize)?;
            let i = self.world.idx((cx * CELL as i32 + CELL as i32 / 2).clamp(0, edge) as usize, (cy * CELL as i32 + CELL as i32 / 2).clamp(0, edge) as usize);
            let step = if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1.0 } * CELL as f32;
            ticks += step / (NPC_SPEED * self.pace_at(i));
            (cx, cy) = (cx + dx, cy + dy);
        }
        None
    }

    /// Advances along the path, wearing the ground. Roads are quick, rough
    /// ground and forest slow, and deep snow slower still. Returns true on arrival.
    /// (One moved ahead of their turn this tick, `walk_ahead`, has walked.)
    pub fn walk(&mut self, n: &mut Npc, deep_snow: bool) -> bool {
        if n.walked != 0 {
            let there = n.walked == 2;
            n.walked = 0;
            return there;
        }
        let mut marks = std::mem::take(&mut self.marks);
        let there = walk_on(&self.footing(), n, deep_snow, &mut marks);
        marks.drain(..).for_each(|m| self.world.mark(m));
        self.marks = marks;
        there
    }

    fn footing(&self) -> Footing<'_> {
        Footing { world: &self.world, winter: self.clock.season() == WINTER, day: self.clock.day(), one_by_one: self.plain & super::PLAIN_STEPS != 0 }
    }

    /// The walkers moved ahead of everyone's turn this tick, on all cores
    /// at once: whoever is only walking a way (`walks_ahead`) and due a step
    /// takes it now, from the ground as it stands - each by itself, reading
    /// only the ground and writing only itself - and the marks they leave
    /// are gathered in their order and put on the ground together
    /// (`World::mark_all`). Their turn, when it comes, finds them walked
    /// (`Npc::walked`). The same game whatever the number of cores; another
    /// than walking each in turn (`PLAIN_CORES`), where a walker's pace
    /// was that of ground the walkers before it had already trodden this
    /// tick.
    pub fn walk_ahead(&mut self, npcs: &mut [Npc], tick: u64, deep_snow: bool) {
        self.walk_ahead_and(npcs, tick, deep_snow, |_| ());
    }

    /// `walk_ahead`, and `each` villager looked at before they are moved:
    /// in the same pass, while the walkers are few.
    fn walk_ahead_and(&mut self, npcs: &mut [Npc], tick: u64, deep_snow: bool, mut each: impl FnMut(&Npc)) {
        let g = self.footing();
        let view = self.view.filter(|_| self.lod);
        let ahead = |n: &mut Npc, marks: &mut Vec<Mark>| {
            // (Whose turn it is this tick is settled here for everyone, once.)
            n.lod = turn_of(view.as_ref(), n, tick);
            if n.lod > 0 && walks_ahead(n) {
                n.walked = 1 + walk_on(&g, n, deep_snow, marks) as u8;
            }
        };
        // (A few walkers are not worth waking the threads for: as many as
        // walked last tick say whether there are enough. Either way the same.)
        let marks: Vec<Vec<Mark>> = if self.walkers < AHEAD_FROM {
            let mut marks = Vec::new();
            for n in npcs.iter_mut() {
                each(n);
                ahead(n, &mut marks);
            }
            vec![marks]
        } else {
            npcs.iter().for_each(each);
            let all = |some: &mut [Npc]| {
                let mut marks = Vec::new();
                some.iter_mut().for_each(|n| ahead(n, &mut marks));
                marks
            };
            npcs.par_chunks_mut(AHEAD_SHARE).map(all).collect()
        };
        self.walkers = marks.iter().map(Vec::len).sum();
        self.world.mark_all(&marks);
    }

    fn arrive(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        match n.state {
            State::ToHome => {
                // Fuel carried home goes in the house's store, food in its pantry.
                if n.home_load
                    && let Some(Some(home)) = self.buildings.get_mut(n.home as usize)
                {
                    if Cargo::EDIBLE.contains(&n.cargo) {
                        home.goods[n.cargo as usize] += n.carry as u32;
                        home.pantry_due = home.pantry_due.saturating_sub(n.carry as u32);
                    } else if n.cargo == Cargo::Pottery {
                        // (On the shelf: the house's since it was taken.)
                    } else {
                        let heat = n.carry * if n.cargo == Cargo::Coal { COAL_HEAT as u8 } else { 1 };
                        home.input = (home.input + heat).min(HOUSE_FUEL);
                    }
                    (n.carry, n.home_load) = (0, false);
                }
                if n.fed_day != day && phase != Phase::Day {
                    self.eat_at_home(n, day);
                }
                // Nobody goes straight indoors: the house is dark, and the
                // porch is where the evening is.
                n.bundle = false;
                n.state = State::Porch;
                n.at = NONE;
                if let Some(Some(home)) = self.buildings.get(n.home as usize) {
                    (n.tx, n.ty) = home.pose.porch_spot((n.id % 7) as f32 / 3.0 - 1.0);
                }
                if !n.adult(day) {
                    n.state = State::Play;
                }
            }
            State::ToLoiter => {
                n.at = n.dest;
                n.state = State::Loiter;
                self.pick_loiter_spot(n);
                // (A traveller come to the inn's door at night goes in at
                // once, before a seat draws them off again.)
                if n.guest && phase == Phase::Night {
                    self.decide(n, phase, day);
                }
            }
            State::ToTent => {
                n.at = NONE;
                // (Trees on its ground: felled first, `clear_tent`.)
                if self.tent_tree(n).is_some() {
                    (n.state, n.timer) = (State::ClearTent, TENT_CHOP_TICKS);
                } else if self.turn_in_tent(n) {
                    n.state = State::Tent;
                } else {
                    (n.state, n.timer) = (State::Wait, 0);
                }
            }
            State::ToBuild => {
                // A house site is no hub; the others are.
                n.at = if self.fields.get(n.dest as usize).is_some_and(|f| f.is_some()) { n.dest } else { NONE };
                if n.dest == n.site {
                    n.state = State::Build;
                    self.pick_site_spot(n);
                } else {
                    n.state = State::Wait;
                    n.timer = 0;
                }
            }
            State::ToFetch => {
                // Take one slot's worth, and carry it to a store.
                n.at = n.dest;
                let load = self.buildings.get(n.dest as usize).and_then(|b| b.as_ref()).and_then(|b| self.waiting(b));
                if n.dest == n.site
                    && let Some((cargo, amount)) = load
                    && let Some(Some(b)) = self.buildings.get_mut(n.dest as usize)
                {
                    let take = amount.min(SLOT_UNITS);
                    match cargo {
                        // (A stack's goods lie in it: `Kind::Stack`.)
                        _ if b.kind() == Kind::Stack => b.goods[cargo as usize] -= take as u32,
                        Cargo::Meat => b.yard[0] -= take,
                        Cargo::Hides => b.yard[1] -= take,
                        Cargo::Honey => b.yard[2] -= take,
                        Cargo::Yarn => b.yard[3] -= take,
                        Cargo::Hay => b.yard[4] -= take,
                        // Felled wood lying there first (a woodcutter's own is `stored`).
                        Cargo::Wood if b.felled >= take => b.felled -= take,
                        // (Stone a forester piled at the hut.)
                        Cargo::Stone if b.stone_pile >= take => b.stone_pile -= take,
                        _ => {
                            b.stored -= take;
                            // A mine's yard shows how many blocks are left.
                            if b.kind().quarries().is_some() {
                                let b = &*b;
                                b.restamp(&mut self.world);
                            }
                        }
                    }
                    n.take_load(cargo, take);
                } else if n.dest == n.site && n.drop != NONE {
                    // A load to carry on: with a cart from here, if there is
                    // one - a horse cart only for a logistics hauler (owner,
                    // 2026-11-22: until then anyone helping out took one).
                    self.take_cart(n, n.dest, self.kind_of(n.job) == Some(Kind::Logistics));
                    // (No more than the workplace keeps: of a supply, its
                    // keep; of what a workshop works on, a day's worth.)
                    let room = self.room_at(n.drop, n.cargo);
                    n.carry = self.take(n.dest, n.cargo, n.capacity().min(room)) as u8;
                    if n.carry == 0 {
                        n.drop = NONE;
                    }
                }
                self.leave_errand(n);
                n.state = State::Wait;
                n.timer = 0;
                self.decide(n, phase, day);
            }
            State::ToWork => {
                n.at = n.dest;
                // Back at a mine with its own cart: parked.
                self.park_mine_cart(n);
                // A farmer back at the barn with the wood of a tree felled on
                // the land: on the farm's pile, for its fences and the haulers.
                if n.dest == n.job
                    && n.cargo == Cargo::Wood
                    && n.carry > 0
                    && self.kind_of(n.job) == Some(Kind::Farm)
                    && let Some(Some(b)) = self.buildings.get_mut(n.job as usize)
                {
                    b.felled = b.felled.saturating_add(n.carry);
                    n.carry = 0;
                }
                // A forester back at the hut with a stone no store had room
                // for: on the hut's pile, for the haulers.
                if n.dest == n.job
                    && n.cargo == Cargo::Stone
                    && n.carry > 0
                    && self.kind_of(n.job) == Some(Kind::Woodcutter)
                    && let Some(Some(b)) = self.buildings.get_mut(n.job as usize)
                {
                    b.stone_pile = b.stone_pile.saturating_add(n.carry);
                    n.carry = 0;
                }
                // A sack brought for the workshop is set down inside.
                if n.dest == n.job
                    && n.carry > 0
                    && self.recipe_of(n.job).is_some_and(|(from, _, need, ..)| need > 0 && from == n.cargo)
                    && let Some(Some(b)) = self.buildings.get_mut(n.job as usize)
                {
                    b.input = b.input.saturating_add(n.carry);
                    n.carry = 0;
                    self.park_mine_cart(n);
                }
                // Game brought home to the lodge: its meat and hides wait in
                // the yard to be fetched. Of an evening, that is the day done.
                if n.dest == n.job
                    && n.carry > 0
                    && n.cargo == Cargo::Meat
                    && let Some(Some(b)) = self.buildings.get_mut(n.job as usize).filter(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Hunter))
                {
                    b.yard[0] = b.yard[0].saturating_add(n.carry);
                    b.yard[1] = b.yard[1].saturating_add(n.reaped as u8);
                    b.note_made(Cargo::Hides, n.reaped);
                    (n.carry, n.reaped) = (0, 0);
                    if phase != Phase::Day {
                        n.state = State::Wait;
                        n.timer = 0;
                        return self.decide(n, phase, day);
                    }
                }
                // Logs stacked at a forester's hut for its hand cart; once the
                // cart's load is there, the one who brought the last of it
                // pushes it off.
                if n.dest == n.job
                    && n.carry > 0
                    && n.cargo == Cargo::Wood
                    && let Some(Some(b)) = self.buildings.get_mut(n.job as usize).filter(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Woodcutter))
                {
                    b.stored = b.stored.saturating_add(n.carry);
                    n.carry = 0;
                    if self.drive_mine_cart(n, phase) {
                        return self.rethink(n, phase, day);
                    }
                }
                // Wood for the kiln is stacked in it.
                if n.dest == n.job
                    && n.carry > 0
                    && n.cargo == Cargo::Wood
                    && let Some(Some(b)) = self.buildings.get_mut(n.job as usize).filter(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::CharcoalBurner))
                {
                    // (What the kiln has no room for stays in hand, for a store.)
                    let stacked = (n.carry as u32).min(KILN_WOOD.saturating_sub(b.input as u32)) as u8;
                    b.input += stacked;
                    n.carry -= stacked;
                }
                if n.dest == n.job && self.has_work(n.job) && self.farm_hand(n) {
                    self.start_work(n);
                } else {
                    n.state = State::Wait;
                    n.timer = 0;
                }
            }
            State::ToSpot => {
                n.state = State::Chop;
                n.timer = self.fell_ticks(n);
            }
            // At the boat: out on the water.
            State::ToPier => {
                (n.state, n.work, n.timer) = (State::Work, 0, 0);
            }
            State::ToForage => {
                n.state = State::Forage;
                n.timer = FORAGE_TICKS;
                // A trip's hides are counted afresh (`reaped` also counts
                // pixels mown or picked over).
                n.reaped = 0;
            }
            State::ToStones => {
                // (A while for each unit the stone gives: `pick_stones`.)
                let size = self.world.stone_at(n.tx as i32, n.ty as i32).and_then(|c| self.world.stone(c)).map_or(1, |s| s.size as u32);
                n.state = State::Stones;
                n.timer = size * STONE_UNIT_TICKS;
            }
            State::ToPave => {
                n.state = State::Pave;
                n.timer = PAVE_TICKS;
            }
            State::ToMow => {
                n.state = State::Mow;
                n.timer = SOW_TICKS;
            }
            State::Leave => n.state = State::Gone,
            // In, and the door barred.
            State::Flee => {
                (n.state, n.at) = (State::Hide, n.dest);
                n.chat_until = self.clock.tick + HIDE_TICKS;
            }
            State::ToStore | State::Arrive => {
                n.at = n.dest;
                if n.state == State::Arrive && n.guest {
                    // A night's rest, then on.
                    n.leave_day = day + 1;
                    self.visitors += 1;
                } else if n.state == State::Arrive {
                    self.arrived += 1;
                    // The group's wagon is unloaded; its horse and the wagon stay.
                    if std::mem::take(&mut n.wagon) {
                        let food = self.put_whole(n.at, Cargo::Food, WAGON_FOOD);
                        self.tally(Cargo::Food, food, 0);
                        self.put_whole(n.at, Cargo::HorseCarts, 1);
                        self.stable_horse((n.x, n.y));
                    }
                    // A horse led in goes to be kept.
                    if std::mem::take(&mut n.horse) > 0 {
                        self.stable_horse((n.x, n.y));
                    }
                    self.eat(n, phase, day);
                }
                n.state = State::Wait;
                n.timer = 0;
                self.decide(n, phase, day);
            }
            _ => {}
        }
    }

    /// At the workplace: get to it. Farmers and miners work the ground around
    /// the building; woodcutters and foragers head out into the wild.
    fn start_work(&mut self, n: &mut Npc) {
        n.work = 0;
        n.reaped = 0;
        n.timer = 0;
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return self.wait(n) };
        let (kind, from, pose) = (b.kind(), (b.pose.x, b.pose.y), b.pose);
        let (planting, stone_turn) = (b.planting, b.since_stone >= FORESTER_STONE_EVERY && b.stone_pile < STONE_PILE_MAX);
        // A forester's turn at the loose stones round the hut, once in
        // FORESTER_STONE_EVERY trees, while any lie there (and the pile at
        // the hut has room).
        if kind == Kind::Woodcutter
            && !planting
            && stone_turn
            && n.carry == 0
            && !self.npcs.iter().any(|o| o.job == n.job && matches!(o.state, State::ToStones | State::Stones))
            && let Some(spot) = self.stone_near(from, FORESTER_STONE_REACH)
            && self.route_spot(n, n.job, spot)
        {
            // (The count starts again once the stone is mined: a turn cut
            // short by the evening is taken the next day.)
            n.state = State::ToStones;
            return;
        }
        let spot = match kind {
            Kind::Woodcutter if planting => self.plant_spot(n.job, (n.x, n.y)),
            Kind::Woodcutter => self.farm_tree(from, n.job).or_else(|| self.find_tree(from, n.job, false)),
            Kind::CharcoalBurner => self.find_tree(from, n.job, false),
            Kind::Forager => self.find_forage(from, n.job, false),
            Kind::Hunter => self.find_forage(from, n.job, true),
            Kind::HayCutter => self.find_grass(from),
            _ => {
                n.state = State::Work;
                match kind {
                    // Out along the pier to the boat.
                    Kind::Dock => {
                        let spot = pose.pier_spot(self.boat_of(n));
                        if self.route_spot(n, n.job, spot) {
                            n.state = State::ToPier;
                        }
                        return;
                    }
                    Kind::Mill | Kind::Bakery | Kind::Smithy | Kind::Smelter | Kind::Market | Kind::TownPlanner | Kind::Henhouse | Kind::Well | Kind::Brewery | Kind::Spinner | Kind::Stable | Kind::Carpenter | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright | Kind::Leatherworker | Kind::Tannery | Kind::Weaver | Kind::ClayPit | Kind::TileKiln | Kind::Potter | Kind::MushroomFarm | Kind::SheepFarm | Kind::PigFarm => {}
                    // The gravedigger plans each walk as it comes.
                    Kind::Graveyard => {
                        n.path.clear();
                        n.next = 0;
                    }
                    // In winter, in the barn.
                    Kind::Farm if self.clock.season() == WINTER => {}
                    _ => return self.pick_field_spot(n),
                }
                (n.tx, n.ty) = (n.x, n.y);
                return;
            }
        };
        match spot {
            Some(spot) if self.route_spot(n, n.job, spot) => {
                n.state = match kind {
                    Kind::Forager | Kind::Hunter => State::ToForage,
                    Kind::HayCutter => State::ToMow,
                    _ => State::ToSpot,
                };
                if kind == Kind::Hunter {
                    self.claim_hunt(n.job, spot);
                }
            }
            // Nothing within reach just now: its people are free hands for
            // a while (`has_work`), not left standing at the door.
            _ => {
                if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                    b.bare_till = self.clock.tick + BARE_TICKS;
                }
                self.wait(n)
            }
        }
    }

    /// Puts a spot a hunter is making for on its lodge's list, so that
    /// neither it nor the other hunter of the lodge picks one near it soon.
    fn claim_hunt(&mut self, lodge: u16, spot: (f32, f32)) {
        if let Some(Some(b)) = self.buildings.get_mut(lodge as usize) {
            b.note_work(spot.0, spot.1);
        }
    }

    /// Stops what the villager was doing out in the open and thinks again.
    pub(super) fn rethink(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        n.at = NONE;
        n.state = State::Wait;
        n.timer = 0;
        self.decide(n, phase, day);
    }

    /// One tick at a mill, a bakery, a smithy or a spinner's wheel: a batch is done every so often while
    /// there is something to work on and room for what is made. When there is
    /// not, the worker takes what is ready to a store - and comes back with
    /// another sack.
    fn process(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        // (The workshop's cart, if still in hand, stands in its place.)
        self.park_mine_cart(n);
        // (A happy household works faster, an unhappy one slower.)
        let mood = self.mood_pace(n);
        let made = self.recipe_of(n.job);
        // A carpenter's, a weaponsmith's or an arrowsmith's stops once nothing more is wanted.
        let unwanted = match self.kind_of(n.job) {
            // (On order, what is on the benches is carried off before the
            // next good is started: one of each in turn, none too many.)
            Some(Kind::Carpenter) => self.buildings[n.job as usize].as_ref().is_none_or(|b| match self.carpentry_at(b) {
                None => true,
                Some(next) => b.stored > 0 && b.orders != [0; 4] && next != b.making,
            }),
            // (So at a smith's.)
            Some(Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright) => self.buildings[n.job as usize].as_ref().is_none_or(|b| match self.smithing_at(b) {
                None => b.stored == 0,
                Some(next) => b.stored > 0 && b.orders != [0; 4] && next != b.making,
            }),
            // (And at the black powder workshops, which take orders too.)
            Some(Kind::PowderMaker | Kind::BombForge | Kind::CannonMaker) => self.buildings[n.job as usize].as_ref().is_none_or(|b| match self.powder_next(b) {
                None => true,
                Some(next) => b.stored > 0 && b.orders != [0; 4] && next != b.making,
            }),
            Some(kind @ (Kind::Weaver | Kind::Spinner | Kind::Tannery | Kind::ClayPit | Kind::TileKiln | Kind::Potter | Kind::StoneCircle | Kind::MushroomFarm)) => self.stocked_up(kind),
            Some(Kind::Leatherworker) => b_stored(self, n.job) == 0 && self.recipe_of(n.job).is_none(),
            _ => false,
        };
        // A cannon maker between casts is filled before the next is begun
        // (`fills_up`), while more is to be had.
        let filling = self.buildings[n.job as usize].as_ref().is_some_and(fills_up) && self.running_low(n.job);
        let (Some((_, to, need, gives, ticks)), Some(Some(b))) = (made, self.buildings.get_mut(n.job as usize)) else {
            return self.rethink(n, phase, day);
        };
        // (And its tools, at a workshop that uses them: `Building::tool_pace`.)
        let ticks = ((shop_ticks(b, ticks, &self.clock) as f32 / (mood * b.tool_pace())).round() as u32).max(1);
        if phase != Phase::Day || b.input < need || b.made() + gives > SLOTS_FULL || unwanted || filling {
            let (made_here, full, cart_out) = (b.made(), b.made() + gives > SLOTS_FULL, b.cart_away);
            // What it made goes to a store only while one has room for it
            // (none is thrown away at the hall); else it waits on the shelf
            // and the work with it (the owner, 2026-11-23).
            if n.carry == 0 && made_here > 0 {
                if !self.room_somewhere(to) {
                    if full && phase == Phase::Day {
                        return self.wait(n);
                    }
                    return self.rethink(n, phase, day);
                }
                // (By day, with the workshop's own cart.)
                if phase == Phase::Day {
                    self.take_own_cart(n);
                }
                let Some(Some(b)) = self.buildings.get_mut(n.job as usize) else { return };
                n.take_load(to, (b.made() as u32).min(n.capacity()) as u8);
                *b.made_mut() -= n.carry;
            }
            // (Its cart out with another founder: waited for, not gone by
            // hand - the owner, 2026-11-30.)
            if filling && cart_out && n.carry == 0 && n.cart == 0 && phase == Phase::Day {
                return self.wait(n);
            }
            return self.rethink(n, phase, day);
        }
        n.work += 1;
        // The workshop's batch, which every worker at it adds to at their
        // own pace: it fills from 0 to 1 and is done (the owner, 2026-11-25:
        // "all workers should work to the same goal" - each had a batch of
        // their own before, and its ring jumped from one's to another's).
        // (A bomb forge notes which shell it is at as it begins, so the
        // haulers bring it a rune stone for a thunder shell: `supplies`.)
        if b.kind() == Kind::BombForge && b.stored == 0 && b.making != to {
            b.making = to;
        }
        if b.dig < 1.0 {
            b.dig += 1.0 / ticks as f32;
        }
        if b.dig >= 1.0 {
            // A brewery fills a barrel with every batch, and waits for one
            // to be brought.
            let (kind, shop) = (b.kind(), n.job);
            if kind == Kind::Brewery {
                if self.take_here(shop, Cargo::Barrels, 1) == 0 {
                    return self.rethink(n, phase, day);
                }
                self.tally(Cargo::Barrels, 0, 1);
            }
            // A sheaf of arrows takes a unit of iron for its
            // heads; iron armour two of iron and one of coal.
            let metal = extras(to);
            // (Iron and coal carried to the smithy: on its way, a moment's
            // wait - not thought over again every tick, at the door.)
            if metal.iter().any(|&(c, k)| self.buildings[shop as usize].as_ref().is_none_or(|b| b.goods[c as usize] < k)) {
                return self.wait(n);
            }
            for &(c, k) in metal {
                let got = self.take_here(shop, c, k);
                self.tally(c, 0, got);
            }
            let Some(Some(b)) = self.buildings.get_mut(n.job as usize) else { return };
            b.dig = 0.0;
            b.input -= need;
            // A carpenter's first cart, while it has none of its own, is
            // its own hand cart: it stays there, not carried to a store and
            // brought back (the owner, 2026-11-27).
            let keep = (kind == Kind::Carpenter && to == Cargo::Carts && !b.cart_away && b.goods[Cargo::Carts as usize] == 0) as u8;
            b.goods[Cargo::Carts as usize] += keep as u32;
            *b.made_mut() += gives - keep;
            b.count_made(to, gives as u32);
            b.making = to;
            // (Made on order: that much less still ordered.)
            if let Some(k) = super::order_goods(kind).iter().position(|&c| c == to) {
                b.orders[k] = b.orders[k].saturating_sub(gives as u16);
            }
            // A batch done with the stock down to half a day's: one of the
            // crew (while nobody is out with the cart) goes for more.
            if phase == Phase::Day && kind.fetches() && !b.cart_away && self.running_low(shop) {
                n.at = shop;
                self.take_own_cart(n);
                return self.rethink(n, phase, day);
            }
        }
        // (A mushroom farm's batch is most of a day's work: its growers go
        // round its spots every MUSHROOM_ROUND ticks, not once a batch -
        // they stood hours on each, 2026-12-02.)
        let round = if self.kind_of(n.job) == Some(Kind::MushroomFarm) { MUSHROOM_ROUND } else { ticks };
        self.walk_spots(n, round);
    }

    /// A workshop that stops while the town holds enough of what it makes:
    /// a weaver's, a tannery, a clay pit, a tile kiln, a potter's (`process`;
    /// `why` says it is not wanted).
    pub(super) fn stocked_up(&self, kind: Kind) -> bool {
        match kind {
            // (Coats and clothes toward the one aim.)
            Kind::Weaver => self.clothes + self.coats >= self.stock_aim(Cargo::Clothes),
            Kind::Spinner => self.count(Cargo::Yarn) >= self.stock_aim(Cargo::Yarn),
            Kind::Tannery => self.stock(Cargo::Leather) >= self.capacity(Cargo::Leather),
            Kind::ClayPit => self.clay >= self.kept(Cargo::Clay, CLAY_KEEP),
            Kind::TileKiln => self.roof_tiles >= self.stock_aim(Cargo::RoofTiles),
            Kind::Potter => self.pottery >= self.stock_aim(Cargo::Pottery),
            Kind::MushroomFarm => !self.short_of(plan::Aim::Food) && !self.under_target(Cargo::Food),
            Kind::PowderMaker => self.count(Cargo::Powder) >= self.kept(Cargo::Powder, POWDER_KEEP),
            // (Fire shells for every cannon tower's store besides, and a
            // cannon for every cannon tower still to be built.)
            // (And thunder shells, while a thunder mortar wants them.)
            Kind::BombForge => !self.fire_shells_wanted() && !self.thunder_wanted(),
            Kind::CannonMaker => self.count(Cargo::Cannons) >= self.kept(Cargo::Cannons, CANNON_KEEP + self.buildings.iter().flatten().filter(|b| !b.built && b.kind() == Kind::CannonTower).count() as u32),
            // (And a mage tower's store for every one built, its five for
            // every one still to be built.)
            Kind::StoneCircle => {
                let (built, sites) = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::MageTower).fold((0, 0), |(b, s), t| if t.built { (b + 1, s) } else { (b, s + 1) });
                self.count(Cargo::RuneStones) >= self.kept(Cargo::RuneStones, RUNE_KEEP + MAGE_STONES * built + MAGE_TOWER_RUNES * sites)
            }
            _ => false,
        }
    }

    /// Whether a workshop is down to half a day's worth of what it works on
    /// (`input_target`) or of a supply, with some of it to be had.
    fn running_low(&self, job: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(job as usize) else { return false };
        let input = self.recipe_of(job).is_some_and(|(from, _, need, ..)| need > 0 && self.input_low(job, b) && (self.stock(from) > 0 || self.producer_with(from).is_some()));
        input || self.supply_short(job).is_some()
    }

    /// Is a workshop's input down to half its `input_target` - a cannon
    /// maker's between casts below all of it (`fills_up`)?
    fn input_low(&self, job: u16, b: &Building) -> bool {
        let (have, target) = (b.input as u32, self.input_target(job));
        if fills_up(b) { have < target } else { have * 2 < target }
    }

    /// A worker's round of a work yard: each spot in turn, a share of the
    /// batch at each, drifting between them (a second worker half a round
    /// behind, and at the anvil on the other side).
    fn walk_spots(&mut self, n: &mut Npc, ticks: u32) {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return };
        let pose = b.pose;
        let spots = pose.work_spots();
        if spots.is_empty() {
            return;
        }
        let round = ticks.max(WORK_ROUND_MIN);
        let second = self.boat_of(n) % 2 == 1;
        let t = (n.work + if second { round / 2 } else { 0 }) % round;
        let si = (t as usize * spots.len()) / round as usize;
        let s = spots[si];
        let place = |s: &Spot| if second { s.striker.unwrap_or(s.stand) } else { s.stand };
        let stand = place(&s);
        let (x, y) = pose.yard_point(stand);
        // (Turned at an odd angle, a spot may fall on the anvil's edge: the
        // open pixel beside it, then.)
        let (x, y) = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)]
            .into_iter()
            .map(|(dx, dy)| (x + dx, y + dy))
            .find(|&(x, y)| self.open_px(x, y))
            .unwrap_or((x, y));
        // With the straight walk there blocked: by the round's earlier
        // spots (each leg of it is open), the latest in sight; else by the
        // route points round the building to its floor.
        let (x, y) = if self.clear_walk((n.x, n.y), (x, y)) {
            (x, y)
        } else {
            let earlier: Vec<(f32, f32)> = spots[..si].iter().map(|s| pose.yard_point(place(s))).collect();
            pose.way_to((n.x, n.y), (x, y), &earlier, &|a, b| self.clear_walk(a, b))
        };
        (n.tx, n.ty) = (x, y);
        n.look = pose.yard_point(s.look);
        self.drift(n, 0.6);
    }

    /// `ticks` of one worker's work at `job` with the tools kept there: of a
    /// crew of as many as it has places, as many as there are tools have
    /// one, and each wears its own out after TOOL_LIFE days of work
    /// (WORK_SHARE of a day). Nothing where tools are not used.
    fn wear_tools(&mut self, job: u16, ticks: u32) {
        let Some(Some(b)) = self.buildings.get_mut(job as usize) else { return };
        let tools = b.goods[Cargo::Tools as usize];
        if !b.kind().uses_tools() || tools == 0 {
            return;
        }
        let jobs = b.jobs().max(1) as u32;
        b.tool_wear += ticks * tools.min(jobs);
        let life = b.tool_life();
        if b.tool_wear >= life {
            b.tool_wear -= life;
            b.goods[Cargo::Tools as usize] -= 1;
            self.tally(Cargo::Tools, 0, 1);
        }
    }

    /// Can one walk straight from `a` to `b` (`World::clear_line`)?
    pub(super) fn clear_walk(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        self.world.clear_line(a, b)
    }

    /// One tick down a mine: a unit brought up every so often - less often as
    /// the mine ages, more often with good tools - into the yard's slots.
    fn dig(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        self.park_mine_cart(n);
        if self.drive_mine_cart(n, phase) {
            return self.rethink(n, phase, day);
        }
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return self.rethink(n, phase, day) };
        // (A crystal mine digs only with a barrel of powder in hand for the
        // blast its batch comes up with.)
        let no_powder = b.kind() == Kind::CrystalMine && b.goods[Cargo::Powder as usize] == 0;
        if phase != Phase::Day || b.stored + b.dug >= b.yard_room() || no_powder {
            return self.rethink(n, phase, day);
        }
        // The first work at a new mine: felling the trees where the horse gin
        // and its pen are to stand.
        if self.clearing_yard(n) {
            return;
        }
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return };
        let every = self.dig_ticks(b, n);
        // The miners go round: down the shaft, the ore cart to the yard, the pick.
        self.walk_spots(n, MINE_ROUND);
        n.work += 1;
        // The mine's work toward its next unit, a tick of this miner's at
        // their pace; a unit dug toward the mine's batch; a whole batch
        // comes up into the yard at once.
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.dig += 1.0 / every;
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize)
            && b.dig >= 1.0
        {
            b.dig -= 1.0;
            b.dug += 1;
            if b.dug >= MINE_BATCH {
                // (A crystal mine's batch is broken out by a blast: a barrel
                // of black powder spent, a cloud of dust, the bang.)
                let blast = b.kind() == Kind::CrystalMine;
                if blast {
                    b.goods[Cargo::Powder as usize] = b.goods[Cargo::Powder as usize].saturating_sub(1);
                    b.blasted = self.clock.tick;
                }
                b.stored += b.dug;
                let ore = output_of(b).unwrap_or(Cargo::Stone);
                b.count_made(ore, b.dug as u32);
                b.dug = 0;
                let (x, y) = (b.pose.x, b.pose.y);
                let b = &*b;
                b.restamp(&mut self.world);
                if blast {
                    self.tally(Cargo::Powder, 0, 1);
                    self.hear(super::noise::Noise::MineBlast, x, y);
                }
            }
        }
    }

    /// A mine's own horse cart, or a forester's hand cart: by day, once
    /// MINE_CART_LOAD waits (and a mine's cart horse is home and fed), the
    /// first of its crew loads the cart and sets off with it (to the nearest
    /// store with room, `rethink`).
    fn drive_mine_cart(&mut self, n: &mut Npc, phase: Phase) -> bool {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return false };
        let Some(cargo) = output_of(b) else { return false };
        let hand = b.kind().own_hand_cart();
        let horse = b.kind().own_cart().is_some_and(|gin| b.horsed && b.horses as u32 > gin);
        let ready = (hand || horse) && !b.cart_away && b.stored >= MINE_CART_LOAD;
        if phase != Phase::Day || !ready || n.cart != 0 || n.carry > 0 || self.boat_of(n) != 0 {
            return false;
        }
        let (cart, loads) = if hand { (1, CART_LOADS) } else { (2, HORSE_CART_LOADS) };
        let load = b.stored.min((CARRY_MAX as u32 * loads).min(255) as u8);
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.stored -= load;
            b.horses -= (cart == 2) as u8;
            b.cart_away = true;
            let b = &*b;
            b.restamp(&mut self.world);
        }
        self.carts_out[cart as usize - 1] += 1;
        n.take_load(cargo, load);
        (n.cart, n.mine_cart, n.drop) = (cart, n.job, NONE);
        true
    }

    /// Whether any store - a garrison's among them - has room for some of `c`.
    fn room_somewhere(&self, c: Cargo) -> bool {
        self.stores.iter().any(|&s| self.buildings[s as usize].as_ref().is_some_and(|b| b.built && b.goods[c as usize] < b.room(c as usize)))
    }

    /// A workshop's worker setting off to fetch or deliver takes its hand
    /// cart, if it stands there (`Kind::fetches`): taken back there empty
    /// (`park_mine_cart`), as a forester's is.
    fn take_own_cart(&mut self, n: &mut Npc) {
        if n.cart != 0 || n.at != n.job {
            return;
        }
        let Some(Some(b)) = self.buildings.get_mut(n.job as usize) else { return };
        if !b.kind().fetches() || b.goods[Cargo::Carts as usize] == 0 {
            return;
        }
        b.goods[Cargo::Carts as usize] -= 1;
        b.cart_away = true;
        self.carts_out[0] += 1;
        (n.cart, n.mine_cart) = (1, n.job);
    }

    /// Back at the mine with its own cart: the horse to the pen, the cart
    /// in its place.
    fn park_mine_cart(&mut self, n: &mut Npc) {
        if n.mine_cart == NONE || n.at != n.mine_cart || n.carry > 0 {
            return;
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.mine_cart as usize) {
            b.horses = b.horses.saturating_add((n.cart == 2) as u8);
            b.cart_away = false;
            // (A workshop's hand cart stands there again.)
            if b.kind().fetches() {
                b.goods[Cargo::Carts as usize] += 1;
            }
        }
        self.carts_out[n.cart.max(1) as usize - 1] -= 1;
        (n.cart, n.mine_cart) = (0, NONE);
    }

    /// Until the ground for a mine's horse gin and pen, or a horse farm's
    /// pen, is clear: a tick of felling the trees there, a patch at a time,
    /// standing at the tree, then of mining its loose stones. The trees are
    /// wood for the village. False once it is clear. (Its builders clear it
    /// before the building goes up, `Game::site_tree`/`site_stone`; this is
    /// for what they left, a building put up whole, and old saves.)
    fn clearing_yard(&mut self, n: &mut Npc) -> bool {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return false };
        if b.yard_clear {
            return false;
        }
        if n.timer > 0 {
            n.timer -= 1;
            self.drift(n, 0.8);
            return true;
        }
        let pose = b.pose;
        let tree = pose.tree_in_gin(&self.world);
        let Some((x, y)) = tree else {
            // Then the loose stones lying there - left by its builders, or
            // from before sites were cleared of them (2026-11-29): each one
            // mined and carried to a store. One that cannot be got to stays.
            if let Some(cell) = pose.stone_in_gin(&self.world) {
                if n.carry > 0 {
                    return false;
                }
                let Some(stone) = self.world.stone(cell) else { return false };
                if self.world.stone_at(n.tx as i32, n.ty as i32) != Some(cell) {
                    (n.tx, n.ty, n.timer) = (stone.cx(), stone.cy(), stone.size as u32 * STONE_UNIT_TICKS);
                    return true;
                }
                if (n.tx - n.x).hypot(n.ty - n.y) <= CLEAR_REACH {
                    let got = self.world.mine_stone(cell, false);
                    n.take_up(Cargo::Stone, got);
                    (n.state, n.timer, n.at) = (State::Wait, 0, NONE);
                    return true;
                }
                if !self.drift(n, 0.8) {
                    return true;
                }
            }
            if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                b.yard_clear = true;
            }
            return false;
        };
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            if self.world.inside(x + dx, y + dy) {
                let j = self.world.idx((x + dx) as usize, (y + dy) as usize);
                n.reaped += (self.world.canopy[j] != 0) as u32;
                self.world.canopy[j] = 0;
            }
        }
        self.world.touch(x as usize, y as usize);
        // The wood lies at the workplace, to be fetched.
        if n.reaped >= CANOPY_PER_WOOD {
            n.reaped -= CANOPY_PER_WOOD;
            if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                b.felled = b.felled.saturating_add(1);
                self.tally(Cargo::Wood, 1, 0);
            }
        }
        (n.tx, n.ty, n.timer) = (x as f32 + 1.5, y as f32 + 0.5, CLEARING_WORK * SOW_TICKS);
        true
    }

    /// One tick of a shepherd's day, once the pen is cleared: round the pen
    /// - hay to the rack, a sheep tended, water. (What the flock gives comes
    /// with the seasons: `Game::tend_flocks`.)
    fn shepherd(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let clearing = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.yard_clear);
        if phase != Phase::Day || (!clearing && !self.has_work(n.job)) {
            return self.rethink(n, phase, day);
        }
        if self.clearing_yard(n) {
            return;
        }
        // (The round goes on by the work counter, as at a workshop.)
        n.work += 1;
        self.walk_spots(n, SHEEP_ROUND);
    }

    /// One tick of a roofer at a house earning its new roof: by day, till
    /// ROOF_WORK is done; then the house is a tier up (`Game::roofed`).
    fn roof(&mut self, n: &mut Npc, phase: Phase, day: u32, my_turn: bool) {
        if my_turn && (phase != Phase::Day || self.has_work(n.job)) {
            return self.decide(n, phase, day);
        }
        if my_turn && self.rng.below(6) == 0 {
            self.pick_site_spot(n);
        }
        self.drift(n, 0.6);
        let site = n.site;
        let Some(Some(b)) = self.buildings.get_mut(site as usize) else { return };
        if !b.roofing {
            self.leave_errand(n);
            (n.state, n.timer) = (State::Wait, 0);
            return;
        }
        b.roof_work += 1;
        if b.roof_work >= ROOF_WORK {
            self.roofed(site, day);
            self.leave_errand(n);
            (n.state, n.timer) = (State::Wait, 0);
        }
    }

    /// One tick of a builder working in a building's upgrade (as a roofer
    /// works a roof): UPGRADE_WORK ticks of work in all, by however many are
    /// at it; done, the building is upgraded (`Game::upgraded`).
    fn upgrade_work(&mut self, n: &mut Npc, phase: Phase, day: u32, my_turn: bool) {
        if my_turn && (phase != Phase::Day || self.has_work(n.job)) {
            return self.decide(n, phase, day);
        }
        if my_turn && self.rng.below(6) == 0 {
            self.pick_site_spot(n);
        }
        self.drift(n, 0.6);
        let site = n.site;
        let Some(Some(b)) = self.buildings.get_mut(site as usize) else { return };
        if !b.upgrading {
            self.leave_errand(n);
            (n.state, n.timer) = (State::Wait, 0);
            return;
        }
        b.up_work += 1;
        if b.up_work >= UPGRADE_WORK {
            let _ = self.upgraded(site);
            self.leave_errand(n);
            (n.state, n.timer) = (State::Wait, 0);
        }
    }

    /// One tick of tending horses, until one more is raised - once the pen
    /// is cleared.
    fn breed(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let clearing = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.yard_clear);
        if phase != Phase::Day || (!clearing && !self.has_work(n.job)) {
            return self.rethink(n, phase, day);
        }
        if self.clearing_yard(n) {
            return;
        }
        // The breeders go round: hay to the pen, a horse groomed, water.
        self.walk_spots(n, STABLE_ROUND);
        // The farm keeps count of the care given (in `stored`, by the 60
        // ticks), since nobody's day is long enough to raise a horse alone.
        n.work += 1;
        if n.work.is_multiple_of(60)
            && let Some(Some(b)) = self.buildings.get_mut(n.job as usize)
        {
            b.stored += 1;
            if b.stored as u32 >= HORSE_TICKS / 60 {
                b.stored = 0;
                b.made[0] += 1;
                b.horses = b.horses.saturating_add(1);
                self.horses += 1;
            }
        }
    }

    /// One tick of the gravedigger's work, once the graveyard's ground is
    /// cleared of trees: out to the nearest of the dead, back with them to
    /// the foot of the next free plot (`Npc::tx`, `Npc::ty`), and their grave
    /// dug there. Whoever is being carried is buried before the day's work ends.
    fn bury(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let Some(pose) = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map(|b| b.pose) else { return self.rethink(n, phase, day) };
        if n.next < n.path.len() {
            self.walk(n, self.clock.snow() > 0.5);
            return;
        }
        if n.corpses == 0 && (phase != Phase::Day || !self.has_work(n.job)) {
            return self.rethink(n, phase, day);
        }
        if n.corpses == 0 && self.clearing_yard(n) {
            return;
        }
        let digging = n.corpses > 0 && (n.tx - n.x).hypot(n.ty - n.y) < 2.0;
        if digging && n.work + 1 < DIG_TICKS {
            n.work += 1;
            return;
        }
        let plot = self.buildings[n.job as usize].as_ref().and_then(|b| self.free_plot(b));
        let Some((pu, pv)) = plot else {
            // No room left: whoever is carried is laid down again for another graveyard.
            for _ in 0..std::mem::take(&mut n.corpses) {
                self.lay_out(n.x, n.y);
            }
            return self.rethink(n, phase, day);
        };
        if digging {
            (n.work, n.corpses) = (0, 0);
            self.dig_grave(&pose, (pu, pv));
            if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                b.made[0] += 1;
            }
            return;
        }
        // Lifted, if one of the dead lies here, and off to the foot of the
        // grave, on the gate side; else off to the nearest one within the
        // graveyard's reach.
        if n.corpses == 0
            && let Some(k) = self.bodies.iter().position(|d| (d.x - n.x).hypot(d.y - n.y) < 4.0)
        {
            self.bodies.swap_remove(k);
            (n.corpses, n.work) = (1, 0);
        }
        if n.corpses > 0 {
            let spot = pose.world(pu + GRAVE.0 / 2.0, pv + GRAVE.1 + 2.0);
            (n.tx, n.ty, n.look) = (spot.0, spot.1, pose.world(pu + GRAVE.0 / 2.0, pv + GRAVE.1 / 2.0));
            if !self.plan_via_door(n, spot) {
                n.corpses = 0;
                self.lay_out(n.x, n.y);
                return self.rethink(n, phase, day);
            }
            return;
        }
        let Some(Some(field)) = self.fields.get(n.job as usize) else { return self.rethink(n, phase, day) };
        let nearest = self.bodies.iter().filter(|d| field.reaches(d.x, d.y)).min_by(|a, b| (a.x - n.x).hypot(a.y - n.y).total_cmp(&(b.x - n.x).hypot(b.y - n.y))).map(|d| (d.x, d.y));
        if !nearest.is_some_and(|to| self.plan_via_door(n, to)) {
            self.rethink(n, phase, day);
        }
    }

    /// The nearest graveyard with room, and its gate.
    fn graveyard_gate(&self, (x, y): (f32, f32)) -> Option<(u16, (f32, f32))> {
        self.graveyards.iter().copied().filter(|&(g, _)| self.buildings[g as usize].as_ref().is_some_and(|b| self.free_plot(b).is_some())).min_by(|a, b| (a.1.0 - x).hypot(a.1.1 - y).total_cmp(&(b.1.0 - x).hypot(b.1.1 - y)))
    }

    /// One of the dead already brought to a graveyard's gate.
    pub(super) fn brought(&self, (x, y): (f32, f32)) -> bool {
        self.graveyards.iter().any(|&(_, gate)| (gate.0 - x).hypot(gate.1 - y) < 18.0)
    }

    /// The nearest of the dead lying out, not yet at a graveyard's gate.
    fn nearest_body(&self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        self.bodies.iter().map(|d| (d.x, d.y)).filter(|&d| !self.brought(d)).min_by(|a, b| (a.0 - x).hypot(a.1 - y).total_cmp(&(b.0 - x).hypot(b.1 - y)))
    }

    /// A way for a cart from `from` to graveyard `g`'s gate, into `out`: by
    /// the graveyard's own field where that reaches, else by the town
    /// hall's, which covers the whole map - in to the hall and out again to
    /// the gate. (A hub's field is a window about the hub: the dead may lie
    /// well outside every graveyard's.)
    fn way_to_gate(&self, from: (f32, f32), (g, gate): (u16, (f32, f32)), seed: u32, out: &mut Vec<(f32, f32)>) -> bool {
        if let Some(Some(f)) = self.fields.get(g as usize)
            && self.nav.route(f, from, gate, false, seed, CART_STRAY, out)
        {
            return true;
        }
        self.way_by_hall(from, gate, seed, CART_STRAY, out)
    }

    /// A way from `from` to `to` by the town hall's field over
    /// the whole map (`Game::far`): in to the hall's door, and out again.
    pub(super) fn way_by_hall(&self, from: (f32, f32), to: (f32, f32), seed: u32, stray: f32, out: &mut Vec<(f32, f32)>) -> bool {
        let hall = self.hall.and_then(|h| self.buildings.get(h as usize)).and_then(|b| b.as_ref()).map(|b| b.door_px());
        let (Some(far), Some(hall)) = (self.far.as_ref(), hall) else { return false };
        let mut on = Vec::new();
        let ok = self.nav.route(far, from, hall, false, seed, stray, out) && self.nav.route(far, to, to, true, seed, stray, &mut on);
        out.extend(on);
        ok
    }

    /// A hauler with a cart and nothing to haul sets out for the nearest of
    /// the dead lying out, if there is a graveyard with room to take them
    /// to and a way there from where they lie (`way_to_gate`): by the
    /// way-field of the hub where the hauler stands, else a graveyard's,
    /// else the hall's. No more carts go than there are dead lying out:
    /// the rest have loads to haul. (Until 2026-11-24 every free cart went
    /// for the same nearest of the dead, and where no graveyard's field
    /// reached them each lifted them, found no way to a gate, laid them
    /// down again and left them to the next - 29 carts at a time after two
    /// of the dead, all day, in the owner's town.)
    fn cart_the_dead(&mut self, n: &mut Npc) -> bool {
        if self.bodies.is_empty() {
            return false;
        }
        let lying = self.bodies.iter().filter(|d| !self.brought((d.x, d.y))).count();
        if self.carting as usize >= lying {
            return false;
        }
        let (Some(body), Some((g, gate))) = (self.nearest_body((n.x, n.y)), self.graveyard_gate((n.x, n.y))) else { return false };
        let seed = hash2(n.id, self.clock.tick as u32, 11);
        // (Only the dead who can be brought on from where they lie.)
        if !self.way_to_gate(body, (g, gate), seed, &mut n.path) {
            n.path.clear();
            return false;
        }
        let here = self.fields.get(n.at as usize).and_then(|f| f.as_ref()).is_some_and(|f| f.reaches(body.0, body.1) && self.nav.route(f, body, body, true, seed, CART_STRAY, &mut n.path));
        let ok = here
            || {
                let mut there = Vec::new();
                let ok = self.fields.get(g as usize).and_then(|f| f.as_ref()).is_some_and(|f| self.nav.route(f, (n.x, n.y), gate, false, seed, CART_STRAY, &mut n.path) && self.nav.route(f, body, body, true, seed, CART_STRAY, &mut there));
                n.path.extend(there);
                ok
            }
            || self.way_by_hall((n.x, n.y), body, seed, CART_STRAY, &mut n.path);
        if ok {
            (n.state, n.at, n.next) = (State::Cart, NONE, 0);
            self.carting += 1;
        } else {
            n.path.clear();
        }
        ok
    }

    /// One tick of carting the dead: walking; at one of them, lifting them
    /// onto the cart and going on to the next close by while there is room;
    /// then to the gate of a graveyard with room, where they are laid down
    /// for the gravedigger. Whoever is on the cart is brought in before the
    /// day's work ends.
    fn cart_dead(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if n.next < n.path.len() {
            self.walk(n, self.clock.snow() > 0.5);
            return;
        }
        let here = (n.x, n.y);
        let gate = self.graveyard_gate(here);
        if n.corpses > 0
            && let Some((g, _)) = gate.filter(|(_, at)| (at.0 - n.x).hypot(at.1 - n.y) < 6.0)
        {
            if let Some(pose) = self.buildings[g as usize].as_ref().map(|b| b.pose) {
                for k in 0..std::mem::take(&mut n.corpses) as u32 {
                    let (x, y) = pose.world(-8.0 - (k % 3) as f32 * 4.0, 2.5 + (k / 3) as f32 * 4.0);
                    self.lay_out(x, y);
                }
            }
            return self.rethink(n, phase, day);
        }
        if let Some(k) = self.bodies.iter().position(|d| (d.x - n.x).hypot(d.y - n.y) < 4.0 && !self.brought((d.x, d.y))) {
            self.bodies.swap_remove(k);
            n.corpses += 1;
        }
        // Another close by, while the cart has room - if the way to them is clear.
        let room = [1, CART_LOADS, HORSE_CART_LOADS][n.cart as usize] as u8;
        if n.corpses < room
            && phase == Phase::Day
            && let Some(next) = self.nearest_body(here).filter(|d| (d.0 - n.x).hypot(d.1 - n.y) < CART_GATHER)
            && self.line_open(here, next)
        {
            (n.path, n.next) = (vec![next], 0);
            return;
        }
        if n.corpses > 0 {
            let seed = hash2(n.id, self.clock.tick as u32, 12);
            if let Some(gate) = gate
                && self.way_to_gate(here, gate, seed, &mut n.path)
            {
                n.next = 0;
                return;
            }
            // Nowhere to take them: laid down again.
            for _ in 0..std::mem::take(&mut n.corpses) {
                self.lay_out(n.x, n.y);
            }
        }
        self.rethink(n, phase, day);
    }

    /// Can one walk straight from one point to the other?
    pub(super) fn line_open(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let steps = (b.0 - a.0).hypot(b.1 - a.1) as i32 + 1;
        (0..=steps).all(|k| {
            let f = k as f32 / steps as f32;
            self.open_px(a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
        })
    }

    /// Plans a walk by the graveyard's way-field: from here to its gate, and
    /// from the gate to `to`.
    fn plan_via_door(&mut self, n: &mut Npc, to: (f32, f32)) -> bool {
        let (Some(Some(f)), Some(Some(b))) = (self.fields.get(n.job as usize), self.buildings.get(n.job as usize)) else { return false };
        let seed = hash2(n.id, self.clock.tick as u32, 10);
        let mut there = Vec::new();
        if !self.nav.route(f, (n.x, n.y), b.door_px(), false, seed, STRAY, &mut n.path) || !self.nav.route(f, to, to, true, seed, STRAY, &mut there) {
            n.path.clear();
            return false;
        }
        n.path.extend(there);
        n.next = 0;
        true
    }

    /// One tick of fishing from the pier.
    fn fish(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return self.rethink(n, phase, day) };
        // Setting out, the boat is aimed at the water the dock last fished (or
        // off the pier's tip), and keeps to it till it is back.
        if n.work == 0 && n.timer == 0 {
            (n.tx, n.ty) = if b.fishing_at != (0.0, 0.0) { b.fishing_at } else { b.pose.world(0.0, -40.0) };
        }
        // The row out there, and back, takes this long - in winter no time
        // at all: the water is frozen, and they fish through the ice where
        // they stand at the pier's end.
        let tip = b.pose.pier_tip();
        let winter = self.clock.season() == WINTER;
        let sail = if winter { 0 } else { ((n.tx - tip.0).hypot(n.ty - tip.1) / BOAT_PACE) as u32 };
        if n.timer > 0 || phase != Phase::Day || n.carry >= CARRY_MAX || !self.has_work(n.job) {
            // Rowing back - then ashore, along the pier to the door.
            if n.timer == 0 && n.work > 0 {
                n.timer = n.work.min(sail).max(1);
            }
            n.timer = n.timer.saturating_sub(1);
            if n.timer > 0 {
                return;
            }
            n.work = 0;
            let dock = n.job;
            if self.route_hub(n, dock) {
                n.state = State::ToStore;
                return;
            }
            return self.rethink(n, phase, day);
        }
        n.work += 1;
        // Rowing out: no catch until the boat is there.
        if n.work <= sail {
            return;
        }
        // (A catch every FISH_TICKS, by the fisher's pace.)
        let every = ((FISH_TICKS as f32 / self.mood_pace(n)).round() as u32).max(1) * if winter { WINTER_FISH_SLOWER } else { 1 };
        if (n.work - sail).is_multiple_of(every) {
            // While the salmon run there is plenty for every dock; the rest
            // of the year a catch comes out of the water near by, which docks
            // close together empty between them.
            let tip = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map_or((n.x, n.y), |b| b.pose.pier_tip());
            let (catch, water) = if self.salmon_run() {
                (SALMON_CATCH, None)
            } else {
                match self.take_fish(tip.0, tip.1) {
                    Some(water) => (FISH_CATCH, Some(water)),
                    None => (0, None),
                }
            };
            if let Some(water) = water
                && let Some(Some(b)) = self.buildings.get_mut(n.job as usize)
            {
                b.fishing_at = water;
            }
            n.take_up(Cargo::Fish, 0);
            n.carry = (n.carry + catch).min(CARRY_MAX);
            if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                b.count_made(Cargo::Fish, catch as u32);
            }
        }
    }

    /// Are the salmon running?
    pub fn salmon_run(&self) -> bool {
        (SALMON_RUN.0..SALMON_RUN.1).contains(&self.clock.year_frac())
    }

    /// One tick of work on a farm or in a mine - or at a workshop, a dock or
    /// a market stall, each of which goes its own way.
    fn work(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        // Out of a burning building, till the fire is out.
        if self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.burning > 0) {
            return self.rethink(n, phase, day);
        }
        match self.kind_of(n.job) {
            Some(Kind::Mill | Kind::Bakery | Kind::Smithy | Kind::Smelter | Kind::Well | Kind::Brewery | Kind::Carpenter | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright | Kind::Leatherworker | Kind::Tannery | Kind::Weaver | Kind::Spinner | Kind::ClayPit | Kind::TileKiln | Kind::Potter | Kind::MushroomFarm | Kind::PowderMaker | Kind::BombForge | Kind::CannonMaker | Kind::StoneCircle) => return self.process(n, phase, day),
            Some(Kind::Dock) => return self.fish(n, phase, day),
            Some(Kind::Stable) => return self.breed(n, phase, day),
            Some(Kind::SheepFarm | Kind::PigFarm) => return self.shepherd(n, phase, day),
            Some(Kind::Graveyard) => return self.bury(n, phase, day),
            Some(Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine) => return self.dig(n, phase, day),
            // A stall is minded until evening.
            // (And a town planner's clerk sits at the desk.)
            // A hen keeper tends the hens at the coop on the rounds, and
            // carries the eggs laid to a store with room for them.
            Some(Kind::Henhouse) => {
                let laid = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map_or(0, |b| b.stored);
                if n.carry == 0 && laid > 0 && self.room_somewhere(Cargo::Eggs) {
                    let Some(Some(b)) = self.buildings.get_mut(n.job as usize) else { return };
                    n.take_load(Cargo::Eggs, (b.stored as u32).min(n.capacity()) as u8);
                    b.stored -= n.carry;
                    return self.rethink(n, phase, day);
                }
                // (Off between the rounds, `hen_round`: free hands.)
                if phase == Phase::Day && self.has_work(n.job) {
                    return;
                }
            }
            Some(Kind::Market | Kind::TownPlanner) if phase == Phase::Day => return,
            _ => {}
        }
        if phase != Phase::Day || n.carry >= CARRY_MAX || !self.has_work(n.job) || !self.farm_hand(n) {
            return self.rethink(n, phase, day);
        }
        let sowing = self.buildings[n.job as usize].as_ref().and_then(|b| b.sweep.as_ref()).is_some_and(|s| s.task == Task::Sow);
        // The first two farmers out at sowing time are the sowers; while
        // they keep at it, nobody else.
        let tick = self.clock.tick;
        let sower = sowing
            && self.buildings[n.job as usize].as_mut().and_then(|b| b.sweep.as_mut()).is_some_and(|s| {
                s.sower(n.id, tick, true)
            });
        if sowing {
            // Sowing: first walk to where the seed goes, or the tree to fell.
            if !self.drift_round(n, 0.8) {
                return;
            }
        } else if self.drift_round(n, 0.8) && n.work.is_multiple_of(40) {
            self.pick_field_spot(n);
        }
        n.work += 1;
        if n.timer > 0 {
            // Still busy clearing trees.
            n.timer -= 1;
            return;
        }
        // Good tools make light work, and so does a happy home.
        let pace = self.pace_of(n);
        let Some(b) = self.buildings[n.job as usize].as_mut() else { return };
        let (cx, cy) = (b.pose.x, b.pose.y);
        let Some(sweep) = b.sweep.as_mut() else { return };
        let every = match sweep.task {
            Task::Sow | Task::Mow => SOW_TICKS,
            Task::Harvest => HARVEST_TICKS,
            _ => FENCE_TICKS,
        };
        let every = ((every as f32 / pace).round() as u32).max(1);
        if !n.work.is_multiple_of(every) {
            return;
        }
        let (main, bonus, second) = (sweep.crop, sweep.bonus, sweep.second.map(|(crop, ..)| crop));
        // Wood the work gives or uses: felled, it lies at the barn.
        let (mut wood_in, mut wood_out) = (0, 0);
        let step = sweep.work(cx, cy, &mut self.world, sower);
        // The sower steps on along the row; the others go to the next tree.
        if sowing && matches!(step, Step::Sown) {
            (n.tx, n.ty) = sweep.at;
        }
        match step {
            // A tree on the land: felled as a forester fells one - down, cut
            // up where it lies, its wood carried to a store (`chop`, `buck`;
            // the owner, 2026-11-26) - unless another is at it already. A
            // wisp of canopy no tree is found for goes at once.
            Step::Tree(x, y) => {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                match self.world.tree_at_point(px, py).and_then(|c| self.world.standing(c)) {
                    Some(t) if !self.npcs.iter().any(|o| matches!(o.state, State::Chop | State::Buck) && (o.tx - t.cx()).abs() < 0.1 && (o.ty - t.cy()).abs() < 0.1) => {
                        // (Counted toward the land cleared when it is cut
                        // up: `buck`.)
                        let spot = (t.cx(), t.cy());
                        (n.tx, n.ty, n.state, n.timer) = (spot.0, spot.1, State::Chop, self.fell_ticks(n));
                        // Just out of the barn's door, by a planned way, as
                        // a forester from the hut: a straight line to a
                        // tree behind the barn ends at its wall, and the
                        // hand came back to try again (3,700 times a year
                        // on a farm in thick forest, measured 2026-11-28).
                        let door = self.buildings[n.job as usize].as_ref().map(|b| b.door_px());
                        if door.is_some_and(|d| (n.x - d.0).hypot(n.y - d.1) < BARN_DOOR_NEAR) && self.route_spot(n, n.job, spot) {
                            n.state = State::ToSpot;
                        }
                    }
                    Some(_) => {}
                    None => {
                        let i = self.world.idx(x as usize, y as usize);
                        self.world.canopy[i] = 0;
                        self.world.touch(x as usize, y as usize);
                    }
                }
            }
            // A loose stone on the land: mined, and carried in (`pick_stones`).
            Step::Stone(x, y) => {
                if let Some(s) = self.world.stone_at(x, y).and_then(|c| self.world.stone(c))
                    && !self.npcs.iter().any(|o| matches!(o.state, State::ToStones | State::Stones) && (o.tx - s.cx()).abs() < 0.1 && (o.ty - s.cy()).abs() < 0.1)
                {
                    sweep.cleared += (std::f32::consts::PI * s.r() * s.r()) as u32;
                    (n.tx, n.ty, n.state, n.timer) = (s.cx(), s.cy(), State::Stones, s.size as u32 * STONE_UNIT_TICKS);
                }
            }
            Step::Reaped(fertility, crop) => {
                // Poor soil gives a thinner crop - except potatoes, which grow
                // anywhere - and bees and water nearby a richer one.
                let soil = if crop == POTATO { fertility.max(85) } else { fertility };
                n.reaped += (soil as i32 * (100 + bonus) / 100).max(0) as u32;
                if n.reaped >= HARVEST_PER_FOOD {
                    n.reaped -= HARVEST_PER_FOOD;
                    // The farm's own crop is carried in; its second crop is
                    // set down in the barn for others to fetch.
                    b.count_made(crop_cargo(crop), 1);
                    // Every second unit of wheat leaves a unit of straw for the horses.
                    if crop == WHEAT && b.made[0].is_multiple_of(2) {
                        b.yard[4] = (b.yard[4] + 1).min(SLOTS_FULL);
                        b.note_made(Cargo::Hay, 1);
                    }
                    if Some(crop) == second && crop != main {
                        b.stored = (b.stored + 1).min(SLOTS_FULL);
                    } else {
                        // (With something else in hand too: that is set
                        // aside, the crop not left lying.)
                        n.take_up(crop_cargo(crop), 1);
                    }
                }
            }
            Step::Fenced => {
                n.reaped += 1;
                if n.reaped >= FENCE_PX_PER_WOOD {
                    n.reaped = 0;
                    wood_out = 1;
                }
            }
            Step::Grazed(felled) => {
                // The felled trees are wood for the village.
                wood_in = felled / CANOPY_PER_WOOD;
            }
            Step::Mown(hay) => {
                if hay {
                    b.yard[4] = (b.yard[4] + 1).min(SLOTS_FULL);
                }
            }
            Step::Sown | Step::Done => {}
        }
        // Felled trees lie at the barn to be fetched; a fence's wood comes
        // from them, else from what has been carried there.
        let Some(Some(b)) = self.buildings.get_mut(n.job as usize) else { return };
        b.felled = b.felled.saturating_add(wood_in.min(u8::MAX as u32) as u8);
        // (Logged as the farm's wood made: its card shows it.)
        b.cleared_today += wood_in;
        b.note_made(Cargo::Wood, wood_in);
        let from_pile = wood_out.min(b.felled as u32);
        b.felled -= from_pile as u8;
        let wood_out = from_pile + self.take_here(n.job, Cargo::Wood, wood_out - from_pile);
        self.tally(Cargo::Wood, wood_in, wood_out);
    }

    /// One tick of a woodcutter at a tree: walk up to it, chop, and when it
    /// falls move on to the next until the load is full.
    fn chop(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        // Clearing a site (`build`): its trees are felled whether wood is wanted or not.
        let clearing = n.site != NONE && self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.built);
        if clearing {
            return self.clear_site(n, phase, day);
        }
        // A woodcutter cuts while the village wants wood; anyone else only while it is short.
        let cutter = self.kind_of(n.job) == Some(Kind::Woodcutter);
        if cutter && self.buildings[n.job as usize].as_ref().is_some_and(|b| b.planting) {
            return self.plant(n, phase, day);
        }
        let burner = self.kind_of(n.job) == Some(Kind::CharcoalBurner) && n.state == State::Chop && self.has_work(n.job);
        // (A farmer fells the trees on the farm's land: `work`.)
        let farmer = self.kind_of(n.job) == Some(Kind::Farm) && self.has_work(n.job);
        // (Felling for the stores, left off for a site waiting for builders.)
        let wanted = if farmer { true } else if cutter || burner { self.has_work(n.job) } else { self.wood_wanted() && !self.builders_wanted };
        if phase != Phase::Day || !wanted {
            return self.rethink(n, phase, day);
        }
        // A forester at the hut with a cart's load stacked there pushes it off.
        if cutter && n.at == n.job && n.carry == 0 && self.drive_mine_cart(n, phase) {
            return self.rethink(n, phase, day);
        }
        // (A farmer comes straight from the fields, with no way planned:
        // round the barn, not into it.)
        let tree = (n.tx, n.ty);
        if !(if farmer { self.drift_round(n, 1.0) } else { self.drift(n, 1.0) }) {
            return;
        }
        // Stopped short of the tree, something in the way: felled from
        // there within an axe's reach, else left for now. (Till 2026-11-28
        // the axe swung where they stood, at nothing, a whole felling long:
        // a farm in the forest sent its hands at the trees behind its barn
        // all spring and sowed nothing.)
        if (n.tx, n.ty) != tree {
            if (n.x - tree.0).hypot(n.y - tree.1) > AXE_REACH {
                return self.rethink(n, phase, day);
            }
            (n.tx, n.ty) = tree;
        }
        // Come to a felled tree left lying: chop it up.
        if self.world.trunk_at(n.tx, n.ty).is_some() {
            n.state = State::Buck;
            return;
        }
        // (Nothing stands there any more - another's axe was quicker.)
        if !self.world.inside(n.tx as i32, n.ty as i32) || self.world.canopy[self.world.idx(n.tx as usize, n.ty as usize)] == 0 {
            return self.rethink(n, phase, day);
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        // A tree of the tree map falls to the ground, away from the feller,
        // and is chopped up where it lies before there is any wood.
        if let Some(stump) = self.fell_to_ground(n.tx, n.ty, (n.x, n.y)) {
            (n.tx, n.ty, n.state, n.timer) = (stump.0, stump.1, State::Buck, self.fell_ticks(n));
            return;
        }
        // (A forester's felling days leave the ground bare; its hut notes
        // each spot - the felled tree's middle - and they are planted again
        // on its planting day.)
        let spot = self.felled_spot(n.tx, n.ty);
        let wood = self.fell(n.tx, n.ty);
        if wood > 0 {
            n.take_up(Cargo::Wood, wood);
            let farm_land = self.farm_wanting_room(spot.0, spot.1).is_some();
            if cutter && let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                b.count_made(Cargo::Wood, wood as u32);
                if !farm_land {
                    b.note_work(spot.0, spot.1);
                }
            }
        }
        // (A farmer takes it in, and back to the farm for the next.)
        if farmer {
            return self.rethink(n, phase, day);
        }
        match self.tree_near(n.x, n.y, !cutter) {
            Some(spot) if n.carry < WOOD_CARRY => {
                (n.tx, n.ty) = spot;
                n.timer = self.fell_ticks(n);
            }
            // A full load goes to a store; with no tree close by, back to the hut to look again.
            _ => self.rethink(n, phase, day),
        }
    }

    /// One tick of a forester on its hut's planting day: at each spot felled
    /// lately, PLANT_CLUSTER saplings round the stump, the spot then off the
    /// hut's list; on to the nearest other spot, or back to the hut when the
    /// nearest is far or there is none.
    fn plant(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 1.0) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        let (sx, sy) = (n.tx, n.ty);
        // Where the felled tree stood first (in thick forest the gap it left
        // is little more than that), then round it.
        let mut set = self.plant_sapling(sx as i32, sy as i32) as u32;
        for _ in 0..4 * PLANT_CLUSTER {
            let (ux, uy) = self.unit();
            let r = self.rng.range(1.0, 7.0);
            set += self.plant_sapling((sx + ux * r) as i32, (sy + uy * r) as i32) as u32;
            if set >= PLANT_CLUSTER {
                break;
            }
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.trail.retain(|&(x, y)| (x as f32 - sx).hypot(y as f32 - sy) > 4.0);
            // (Nothing left to plant: felling again, as on any day with
            // nothing to plant - `plan_forestry`.)
            b.planting = !b.trail.is_empty();
        }
        match self.plant_spot(n.job, (n.x, n.y)) {
            Some(spot) if (spot.0 - n.x).hypot(spot.1 - n.y) < PLANT_HOP => {
                (n.tx, n.ty) = spot;
                n.timer = PLANT_TICKS;
            }
            _ => self.rethink(n, phase, day),
        }
    }

    /// One tick of a forager in the woods. They do not go back and forth to
    /// the village: they roam from spot to spot, hunting what game there is
    /// and gathering mushrooms, berries and roots, and come in only when the
    /// pack is full or the day is over.
    /// While the stores hold under STONE_KEEP and nobody is mining loose
    /// stone, one villager is sent to, and kept at it till they hold
    /// STONE_KEEP (the owner, 2026-11-26: "someone should always cut stone
    /// until the 20 mark, at least 1"): the jobless first, then those in the
    /// trades last in the work order (as for a company, `recruit_from`) -
    /// whatever they were at is dropped. Only with a stone in reach of the
    /// hall or a forester's hut.
    pub(super) fn cut_stone(&mut self) {
        let Some(hall) = self.hall.filter(|_| self.stone < STONE_KEEP) else {
            self.stone_cutter = None;
            return;
        };
        if self.stone_cutter.is_some_and(|id| self.npcs.iter().any(|n| n.id == id && !n.guest)) {
            return;
        }
        self.stone_cutter = None;
        let mining = self.npcs.iter().any(|n| matches!(n.state, State::ToStones | State::Stones) && n.site == NONE);
        let Some(at) = self.buildings.get(hall as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)) else { return };
        if mining || (self.find_stones(at, hall).is_none() && self.odd_job_hub(hall, false, true).is_none()) {
            return;
        }
        let day = self.clock.day();
        // (Not a builder at a site, nor one with a load or a cart in hand.)
        let can = |n: &Npc| !n.guest && n.adult(day) && !n.on_the_way() && n.site == NONE && n.carry == 0 && n.cart == 0 && n.mine_cart == NONE && Some(n.job) != self.hall;
        let spare = |n: &Npc| match self.kind_of(n.job) {
            _ if n.temp => usize::MAX,
            None => usize::MAX,
            Some(_) if self.buildings[n.job as usize].as_ref().is_some_and(|b| b.first) => 0,
            Some(kind) => self.order.iter().position(|&k| k == kind).unwrap_or(0),
        };
        let Some((.., i)) = (0..self.npcs.len()).filter(|&i| can(&self.npcs[i])).map(|i| (spare(&self.npcs[i]), self.npcs[i].id, i)).max() else { return };
        let n = &mut self.npcs[i];
        self.stone_cutter = Some(n.id);
        // (At work or about: they think again now.)
        if matches!(n.state, State::Work | State::Rest | State::Loiter | State::ToLoiter | State::ToWork | State::Wait) {
            (n.state, n.timer, n.doze) = (State::Wait, 0, None);
        }
    }

    /// The one sent for stone sets off: to the nearest loose stone in reach
    /// of the building they are at, or else to the hall - or a forester's
    /// hut - with one in reach, to set out from there.
    fn go_for_stone(&mut self, n: &mut Npc, hall: u16) -> bool {
        let pos = |g: &Game, i: u16| g.buildings.get(i as usize).and_then(|b| b.as_ref()).filter(|b| b.built).map(|b| (b.pose.x, b.pose.y));
        if let Some(from) = pos(self, n.at)
            && let Some(spot) = self.find_stones(from, n.at)
            && self.route_spot(n, n.at, spot)
        {
            (n.state, n.reason) = (State::ToStones, super::explain::Reason::Stones);
            self.stone_hands += 1;
            return true;
        }
        let hub = match pos(self, hall).and_then(|from| self.find_stones(from, hall)) {
            Some(_) => Some(hall),
            None => self.odd_job_hub(hall, false, true).map(|(h, _)| h),
        };
        if let Some(hub) = hub.filter(|&h| h != n.at)
            && self.route_hub(n, hub)
        {
            (n.state, n.reason) = (State::ToStore, super::explain::Reason::Stones);
            return true;
        }
        false
    }

    /// One tick of mining a loose stone (the stone map, since 2026-11-26):
    /// a while at it, STONE_UNIT_TICKS for each unit it gives (`n.timer`,
    /// set on getting there), then the whole of it taken up and carried in.
    /// A builder clearing a site of its stones mines them the same way, the
    /// stone going toward the building, and what it has no need of carried
    /// to a store (`clear_stone`).
    fn pick_stones(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let clearing = n.site != NONE && self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.built && b.stones);
        if clearing {
            return self.clear_stone(n, phase, day);
        }
        if phase != Phase::Day || n.carry > 0 {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 0.8) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        if let Some(cell) = self.world.stone_at(n.tx as i32, n.ty as i32) {
            let got = self.world.mine_stone(cell, false);
            if got > 0 {
                n.take_up(Cargo::Stone, got);
            }
        }
        // (A forester's turn at the stones round the hut is taken.)
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize).filter(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Woodcutter)) {
            b.since_stone = 0;
        }
        self.rethink(n, phase, day)
    }

    /// A builder at a stone on its site (`build`, `site_stone`): across the
    /// site's own ground to it, a while at it, and mined - the stone into
    /// the site's stock as far as the building still wants it (the town
    /// hall's into its store), the rest taken up and carried to a store;
    /// then back to the building. What cannot be got to is left (it goes
    /// when the building is finished) and the building is got on with.
    fn clear_stone(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let site = n.site;
        if phase != Phase::Day || !self.safe_to_build(site) {
            return self.rethink(n, phase, day);
        }
        let (dx, dy) = (n.tx - n.x, n.ty - n.y);
        let d = dx.hypot(dy);
        if d > CLEAR_REACH {
            let step = d.min(1.0);
            let (nx, ny) = (n.x + dx / d * step, n.y + dy / d * step);
            if self.open_px(nx, ny) || self.building_at(nx, ny) == Some(site) {
                (n.x, n.y) = (nx, ny);
            } else {
                if let Some(Some(b)) = self.buildings.get_mut(site as usize) {
                    b.stones = false;
                }
                (n.state, n.timer) = (State::Build, 0);
            }
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        let got = self.world.stone_at(n.tx as i32, n.ty as i32).map_or(0, |cell| self.world.mine_stone(cell, true)) as u32;
        let kept = if self.keeps_stock(site) {
            let put = self.put_whole(site, Cargo::Stone, got);
            self.tally(Cargo::Stone, put, 0);
            put
        } else if let Some(Some(b)) = self.buildings.get_mut(site as usize) {
            // (As much as the rest of its building wants, less what is there.)
            let work = b.kind().build_work().max(1);
            let cost = b.kind().build_costs().iter().find(|(c, _)| *c == Cargo::Stone).map_or(0, |&(_, c)| c);
            let wanted = (cost - b.progress.min(work) * cost / work).saturating_sub(b.goods[Cargo::Stone as usize]);
            let put = got.min(wanted);
            b.goods[Cargo::Stone as usize] += put;
            self.tally(Cargo::Stone, put, 0);
            put
        } else {
            0
        };
        if got > kept {
            // (Taken to a store; the building is come back to after.)
            n.take_up(Cargo::Stone, (got - kept) as u8);
            return self.rethink(n, phase, day);
        }
        (n.state, n.timer) = (State::Build, 0);
    }

    /// While there is no farm to mow and the horses are short of hay: one
    /// tick of mowing the grass near the town, a pixel every SOW_TICKS (a hay
    /// cutter's mower CUTTER_MOW_TICKS) and on to the next close by,
    /// MOW_PX_PER_HAY of them making a unit, until the load is full - then
    /// it goes to a store.
    fn mow(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let cutter = self.kind_of(n.job) == Some(Kind::HayCutter) && n.state == State::Mow && n.dest == n.job;
        if phase != Phase::Day || n.carry >= HAY_CARRY || (n.carry > 0 && n.cargo != Cargo::Hay) || !(if cutter { self.cutting_hay() } else { self.hay_short() }) {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 0.8) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        let (x, y) = (n.tx as i32, n.ty as i32);
        if self.grass_at(x, y) {
            self.world.set_field(x as usize, y as usize, C_STUBBLE);
            n.reaped += 1;
            if n.reaped >= MOW_PX_PER_HAY {
                n.reaped = 0;
                n.take_up(Cargo::Hay, 1);
                if cutter && let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                    b.count_made(Cargo::Hay, 1);
                }
            }
        }
        match self.grass_near(n.x, n.y) {
            Some(spot) => {
                (n.tx, n.ty) = spot;
                n.timer = ((if cutter { CUTTER_MOW_TICKS } else { SOW_TICKS }) as f32 / self.mood_pace(n)) as u32;
            }
            None => self.rethink(n, phase, day),
        }
    }

    fn forage(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day || n.carry >= PACK {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 1.1) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        // What this spot gave: a hunter out from the lodge takes small game
        // - its meat, and now and then a hide - anyone else gathers.
        let hunting = n.dest == n.job && self.kind_of(n.job) == Some(Kind::Hunter);
        let found = if hunting {
            if self.take_game(n.x, n.y) {
                n.reaped += hash2(n.id, self.clock.tick as u32, 31).is_multiple_of(HIDE_ODDS) as u32;
                // (1 or 2 by turns, 1.5 a kill: half the 3 of before 2026-11-27.)
                GAME_MEAT - hash2(n.id, self.clock.tick as u32, 33) as u8 % 2
            } else {
                0
            }
        } else {
            self.gather(n.x, n.y)
        };
        if found > 0 {
            n.take_up(if hunting { Cargo::Meat } else { Cargo::Food }, found);
            if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
                b.count_made(n.cargo, found as u32);
                // (A hunter's spots go on the list as they are picked; a
                // forager's as it gathers - but only gathering for its own
                // hut: a hunter foraging as a free hand, for a store, put
                // its open-ground spots on its lodge's hunting list.)
                if !hunting && n.dest == n.job {
                    b.note_work(n.x, n.y);
                }
            }
        }
        // On to wherever there is more to find.
        match self.roam(n.x, n.y, n.dest, n.id, hunting) {
            Some(spot) => {
                (n.tx, n.ty) = spot;
                n.timer = (FORAGE_TICKS as f32 / self.mood_pace(n)) as u32;
                if hunting {
                    self.claim_hunt(n.job, spot);
                }
            }
            None => self.rethink(n, phase, day),
        }
    }

    /// One tick of building. Every builder adds a tick of labour; the building
    /// rises in stages and is finished when the work is done.
    fn build(&mut self, n: &mut Npc, phase: Phase, day: u32, my_turn: bool) {
        // A house's new roof, rather than a site.
        if self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && b.roofing) {
            return self.roof(n, phase, day, my_turn);
        }
        // Or a building's upgrade.
        if self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && b.upgrading) {
            return self.upgrade_work(n, phase, day, my_turn);
        }
        // Clearance first: a tree still standing on the site is felled
        // before anything goes up (`clear_site`, the logs left on the site);
        // of an evening the site waits.
        if self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.trees) {
            match self.site_tree(n.site, (n.x, n.y)) {
                Some(_) if phase != Phase::Day => return self.decide(n, phase, day),
                Some(spot) => {
                    (n.tx, n.ty, n.state, n.timer) = (spot.0, spot.1, State::Chop, self.fell_ticks(n));
                    return;
                }
                None => {
                    if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
                        b.trees = false;
                    }
                }
            }
        }
        // Then the loose stones on its ground, mined (`clear_stone`).
        if self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.stones) {
            match self.site_stone(n.site, (n.x, n.y)) {
                Some(_) if phase != Phase::Day => return self.decide(n, phase, day),
                Some((spot, size)) => {
                    (n.tx, n.ty, n.state, n.timer) = (spot.0, spot.1, State::Stones, size as u32 * STONE_UNIT_TICKS);
                    return;
                }
                None => {
                    if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
                        b.stones = false;
                    }
                }
            }
        }
        if my_turn {
            if self.rng.below(6) == 0 {
                self.pick_site_spot(n);
            }
            // Evening, the job calls, the site is out of wood or stone, the
            // dead are near it, or a starred site calls (this one not
            // starred): `decide` gives up the site.
            let called = !self.starred.contains(&n.site) && self.star_errand(n).is_some();
            if phase != Phase::Day || self.has_work(n.job) || !self.can_build(n.site) || !self.safe_to_build(n.site) || called {
                self.decide(n, phase, day);
                return;
            }
        }
        self.drift(n, 0.6);
        let Some(Some(b)) = self.buildings.get(n.site as usize) else { return };
        // Building uses up wood and stone as it goes: the trees felled on the
        // site first, then what has been carried to it (`haul::supplies`) -
        // or, for the town hall, what it holds. With none there the work waits.
        let work = b.kind().build_work();
        let due = due_next(b);
        let costs = b.kind().build_costs();
        let site = n.site;
        if !self.can_build(site) {
            return;
        }
        for ((c, _), due) in costs.into_iter().zip(due) {
            if !due {
                continue;
            }
            // (Wood felled on the site first.)
            if c == Cargo::Wood && let Some(Some(b)) = self.buildings.get_mut(site as usize).filter(|b| b.as_ref().is_some_and(|b| b.felled > 0)) {
                b.felled -= 1;
            } else {
                self.flow[c as usize][1] += self.take_here(site, c, 1);
            }
        }
        let Some(Some(b)) = self.buildings.get_mut(n.site as usize) else { return };
        // (Finished this tick by another builder: nothing more to do here.)
        if b.built {
            n.site = NONE;
            n.state = State::Wait;
            n.timer = 0;
            return;
        }
        b.progress += 1;
        let stage = work / 8;
        if b.progress >= work {
            // (Seen gathering round it - `cheers` - but no longer heard
            // cheering: the owner, 2026-11-20.)
            self.finish(n.site);
            self.cheers.push(n.site);
            n.site = NONE;
            n.state = State::Wait;
            n.timer = 0;
        } else if b.progress.is_multiple_of(stage) {
            let (pose, style, progress) = (b.pose, b.style, b.progress as f32 / work as f32);
            match b.line.as_deref() {
                // (A wall goes up along its line, from one end of the section to the other.)
                Some(p) => p.stamp(&mut self.world, progress),
                None => pose.stamp(&mut self.world, style, progress, 0),
            }
        }
    }

    /// A builder clearing a site: to the nearest tree on it - across the
    /// site's own ground, which nobody else walks on - a while with the axe,
    /// the crown down - its logs left on the site as its first timber (a town
    /// hall's put in its store) - then the next, till none is left and the
    /// building goes up. The evening, or the dead near, ends the day's work
    /// as for any building.
    fn clear_site(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let site = n.site;
        if phase != Phase::Day || !self.safe_to_build(site) {
            return self.rethink(n, phase, day);
        }
        // A tree brought down lies where it fell: cut up there, as a
        // forester does (the owner, 2026-11-26), and its wood is the site's.
        if let Some(cell) = self.world.felled_at(n.tx, n.ty).filter(|_| (n.tx - n.x).hypot(n.ty - n.y) <= CLEAR_REACH + 12.0) {
            // (Over to it, as far as the ground lets them.)
            let (dx, dy) = (n.tx - n.x, n.ty - n.y);
            let d = dx.hypot(dy);
            if d > CLEAR_REACH {
                let (nx, ny) = (n.x + dx / d, n.y + dy / d);
                if self.open_px(nx, ny) || self.building_at(nx, ny) == Some(site) {
                    (n.x, n.y) = (nx, ny);
                    return;
                }
            }
            if n.timer > 0 {
                n.timer -= 1;
                return;
            }
            let wood = self.world.tree(cell).map_or(0, |t| t.wood() as u32);
            self.world.set_tree(cell, None);
            self.site_wood(site, wood);
            n.timer = self.fell_ticks(n);
            return;
        }
        let Some(tree) = self.site_tree(site, (n.x, n.y)) else {
            if let Some(Some(b)) = self.buildings.get_mut(site as usize) {
                b.trees = false;
            }
            (n.state, n.timer) = (State::Build, 0);
            return;
        };
        (n.tx, n.ty) = tree;
        let (dx, dy) = (tree.0 - n.x, tree.1 - n.y);
        let d = dx.hypot(dy);
        if d > CLEAR_REACH {
            let step = d.min(1.0);
            let (nx, ny) = (n.x + dx / d * step, n.y + dy / d * step);
            if self.open_px(nx, ny) || self.building_at(nx, ny) == Some(site) {
                (n.x, n.y) = (nx, ny);
            } else {
                // Something else in the way - water, another building's
                // ground: the tree is left (it goes when the building is
                // finished, `clear_canopy`) and the building is got on
                // with. (Till 2026-11-24 the site "waited for another
                // day": what is in the way today is in the way tomorrow,
                // and a bridge's four builders walked to it and back to
                // the hall, 800 px each way, for as long as the game ran.)
                if let Some(Some(b)) = self.buildings.get_mut(site as usize) {
                    b.trees = false;
                }
                (n.state, n.timer) = (State::Build, 0);
                return;
            }
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        // A tree of the tree map falls to the ground, away from the
        // feller, and is cut up where it lies (above) - a forester's way,
        // since 2026-11-26 (till then it went at a stroke).
        if let Some(stump) = self.fell_to_ground(tree.0, tree.1, (n.x, n.y)) {
            (n.tx, n.ty, n.timer) = (stump.0, stump.1, self.fell_ticks(n));
            return;
        }
        let wood = self.fell(tree.0, tree.1) as u32;
        // (A wisp of canopy no crown was found for goes all the same.)
        let i = self.world.idx(tree.0 as usize, tree.1 as usize);
        self.world.canopy[i] = 0;
        self.site_wood(site, wood);
        n.timer = self.fell_ticks(n);
    }

    /// Wood from a site's trees: into it if it keeps stock, else counted
    /// toward its own building (`Building::felled`).
    fn site_wood(&mut self, site: u16, wood: u32) {
        if wood == 0 {
            return;
        }
        if self.keeps_stock(site) {
            let put = self.put_whole(site, Cargo::Wood, wood);
            self.tally(Cargo::Wood, put, 0);
        } else if let Some(Some(b)) = self.buildings.get_mut(site as usize) {
            b.felled = (b.felled as u32 + wood).min(u8::MAX as u32) as u8;
        }
    }

    /// Is a site clear of the dead: none within REPAIR_SAFE of it? (No one
    /// works on one with the dead near.)
    pub(super) fn safe_to_build(&self, site: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(site as usize) else { return false };
        let at = match b.line.as_deref() {
            Some(p) => p.px.get(p.px.len() / 2).map_or((b.pose.x, b.pose.y), |&(x, y, ..)| (x as f32, y as f32)),
            None => (b.pose.x, b.pose.y),
        };
        // (A breach in a wall is raised again with the dead near: behind
        // it they are safe till one is at its very gap - the owner,
        // 2026-11-26. At REPAIR_SAFE, nobody mended a gap the dead stood
        // at, and the towns fell through it.)
        let safe = if b.broken && b.kind().laid() { BREACH_SAFE } else { REPAIR_SAFE };
        !self.dead_near(at.0, at.1, safe)
    }

    /// Can the next step of work on this site go ahead: is the wood, stone
    /// or bricks it uses there - felled on the site, carried to it, or, for
    /// the town hall, held in store?
    pub(super) fn can_build(&self, site: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(site as usize) else { return false };
        // (Not while a stack lies on it: the haulers carry it off first -
        // the owner, 2026-12-01.)
        if self.stacked(site) {
            return false;
        }
        let here = |c: Cargo| if self.keeps_stock(site) { self.held_at(site, c) } else { b.goods[c as usize] };
        b.kind().build_costs().into_iter().zip(due_next(b)).all(|((c, _), due)| !due || here(c) > 0 || (c == Cargo::Wood && b.felled > 0))
    }

    /// Like `drift`, but round the workplace rather than into it: when the
    /// straight step is blocked, the walker steps toward a point a little
    /// outside the building, a twelfth of the way round toward the target -
    /// the shorter way - and so walks round it. Blocked that way too, it
    /// stops where it is, as `drift` does.
    ///
    /// Blocked by anything else - a house, a market, a stable by the field -
    /// a way round it is looked for (`Nav::search`) and drifted along,
    /// corner by corner (`Npc::round`); with none, or blocked on it, they
    /// stop where they are. (Till 2026-11-30 the step round the barn was
    /// taken there too: open, then the straight one blocked again, and they
    /// stepped to and fro a pixel all day - the owner's town simulations,
    /// a farm's hands stood so all its second spring and sowed nothing.)
    fn drift_round(&mut self, n: &mut Npc, speed: f32) -> bool {
        let target = (n.tx, n.ty);
        // On a way round: to its next corner.
        if n.round.last() == Some(&target) {
            let corner = n.round[0];
            (n.tx, n.ty) = corner;
            let blocked = self.drift(n, speed) && (n.tx, n.ty) != corner;
            (n.tx, n.ty) = target;
            if blocked {
                n.round.clear();
                (n.tx, n.ty) = (n.x, n.y);
                return true;
            }
            if (n.x - corner.0).hypot(n.y - corner.1) < 0.6 {
                n.round.remove(0);
            }
            return false;
        }
        n.round.clear();
        let (x0, y0) = (n.x, n.y);
        if !self.drift(n, speed) {
            return false;
        }
        if (n.tx, n.ty) == target {
            return true;
        }
        let Some(pose) = self.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map(|b| b.pose) else { return true };
        // What blocked the step: the barn (round it, below), or something else.
        let d = (target.0 - x0).hypot(target.1 - y0);
        let step = (speed * n.lod.max(1) as f32).min(d);
        let hit = (x0 + (target.0 - x0) / d * step, y0 + (target.1 - y0) / d * step);
        if (hit.0 - pose.x).hypot(hit.1 - pose.y) > pose.radius() + 3.0 {
            (n.tx, n.ty) = target;
            if !self.way_round(n) {
                (n.tx, n.ty) = (n.x, n.y);
                return true;
            }
            return false;
        }
        let unit = |x: f32, y: f32| {
            let d = x.hypot(y).max(0.01);
            (x / d, y / d)
        };
        let (ax, ay) = unit(n.x - pose.x, n.y - pose.y);
        let (bx, by) = unit(target.0 - pose.x, target.1 - pose.y);
        // 30 degrees, turned the way the target lies.
        let (c, s) = (0.866, if ax * by - ay * bx >= 0.0 { 0.5 } else { -0.5 });
        let r = pose.radius() + 3.0;
        (n.tx, n.ty) = (pose.x + (ax * c - ay * s) * r, pose.y + (ax * s + ay * c) * r);
        let (x, y) = (n.x, n.y);
        self.drift(n, speed);
        if (n.x, n.y) == (x, y) {
            return true;
        }
        (n.tx, n.ty) = target;
        false
    }

    /// A way from where `n` stands to their target round what is in the
    /// way (`Nav::search`, over FARM_ROUND_CELLS cells at most) into
    /// `Npc::round`: the cells' middles, the target last. False if none.
    fn way_round(&self, n: &mut Npc) -> bool {
        use super::nav::Search;
        let c = CELL as f32;
        let cell = |x: f32, y: f32| ((x / c).floor() as i32, (y / c).floor() as i32);
        let middle = |(x, y): (i32, i32)| (x as f32 * c + c / 2.0, y as f32 * c + c / 2.0);
        // (Pressed up against a wall, the cell stood in may count as shut:
        // set out from the nearest open one beside it.)
        let (sx, sy) = cell(n.x, n.y);
        let Some(from) = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)].map(|(dx, dy)| (sx + dx, sy + dy)).into_iter().find(|&(x, y)| self.nav.wade_at(x, y) != 0) else { return false };
        let mut cells = Vec::new();
        if self.nav.search(from, cell(n.tx, n.ty), FARM_ROUND_CELLS, &mut cells) != Search::Found {
            return false;
        }
        cells.pop();
        n.round = (from != (sx, sy)).then(|| middle(from)).into_iter().chain(cells.into_iter().map(middle)).chain([(n.tx, n.ty)]).collect();
        true
    }

    /// Moves straight toward the target without wearing the ground. Returns
    /// true once there (or if the way is blocked).
    pub(super) fn drift(&mut self, n: &mut Npc, speed: f32) -> bool {
        // (A step standing for several ticks goes that much further.)
        let speed = speed * n.lod.max(1) as f32;
        let (dx, dy) = (n.tx - n.x, n.ty - n.y);
        let d = (dx * dx + dy * dy).sqrt();
        if d < 0.6 {
            return true;
        }
        // Never past the spot: at a walking pace a step can be longer than what is left.
        let step = speed.min(d);
        let (nx, ny) = (n.x + dx / d * step, n.y + dy / d * step);
        if !self.open_px(nx, ny) {
            n.tx = n.x;
            n.ty = n.y;
            return true;
        }
        n.x = nx;
        n.y = ny;
        false
    }

    /// True if a pixel can be stood on.
    pub(super) fn open_px(&self, x: f32, y: f32) -> bool {
        if !self.world.inside(x as i32, y as i32) {
            return false;
        }
        let i = self.world.idx(x as usize, y as usize);
        (self.world.cover[i] < C_BUILDING || floor(self.world.cover[i])) && passable(self.world.ground[i])
    }

    /// A random unit vector, without trigonometry (keeps the simulation portable).
    pub(super) fn unit(&mut self) -> (f32, f32) {
        loop {
            let (x, y) = (self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
            let d2 = x * x + y * y;
            if d2 > 0.01 && d2 <= 1.0 {
                let d = d2.sqrt();
                return (x / d, y / d);
            }
        }
    }

    /// Somewhere near the edge of the worked ground, where the work is.
    fn pick_field_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return };
        let (cx, cy) = (b.pose.x, b.pose.y);
        let front = b.sweep.as_ref().map_or(10.0, |s| s.front);
        let (ux, uy) = self.unit();
        let r = (front + self.rng.range(-5.0, 3.0)).clamp(9.0, FIELD_RADIUS as f32);
        let (tx, ty) = (cx + ux * r, cy + uy * r);
        // (Nowhere to stand there: where they are, not wherever they last
        // made for - till 2026-11-30 a farmer come out to the field walked
        // back to their own door, at work.)
        (n.tx, n.ty) = if self.open_px(tx, ty) { (tx, ty) } else { (n.x, n.y) };
    }

    /// The gang a child at play belongs to, and how many moves it has made:
    /// those living in the same patch of the village make up to GANGS gangs.
    fn gang(&self, n: &Npc) -> Option<(u32, u64, (f32, f32))> {
        let door = self.buildings.get(n.home as usize)?.as_ref()?.door_px();
        let (gx, gy) = ((door.0 / GANG_PATCH) as u32, (door.1 / GANG_PATCH) as u32);
        let gang = hash2(gx, gy, n.id % GANGS);
        Some((gang, (self.clock.tick + (gang % GANG_TICKS as u32) as u64) / GANG_TICKS, door))
    }

    /// What a child at play is up to, the gang's number, and the child's
    /// place in it (0 to 5).
    pub fn playing(&self, n: &Npc) -> Option<(Play, u32, u32)> {
        if n.state != State::Play {
            return None;
        }
        let (gang, epoch, _) = self.gang(n)?;
        // (Kites only once out in the meadow; on the way, they run.)
        let play = match self.play_of(gang, epoch / PLAY_SPELL) {
            Play::Kites if !self.meadow_at(n.x, n.y, KITE_CLEAR) => Play::Flock,
            play => play,
        };
        Some((play, gang, (n.id / GANGS) % 6))
    }

    /// Open ground all round a point out to `r`: grass or stubble, with no
    /// trees, buildings, fences, crops, roads, water or burnt ruins - a meadow.
    /// Looked at on the world's own 4 px grid, so a smaller disc inside a
    /// meadow is always found open too.
    pub fn meadow_at(&self, x: f32, y: f32, r: f32) -> bool {
        let w = &self.world;
        if self.ruins.iter().any(|(p, _)| (p.x - x).hypot(p.y - y) < r + p.radius()) {
            return false;
        }
        // A grid point (in fours) within the disc, and whether it is open.
        let within = |gx: i32, gy: i32| ((gx * 4) as f32 - x).powi(2) + ((gy * 4) as f32 - y).powi(2) <= r * r;
        let open = |gx: i32, gy: i32| {
            let (px, py) = (gx * 4, gy * 4);
            w.inside(px, py) && {
                let k = w.idx(px as usize, py as usize);
                w.canopy[k] == 0 && matches!(w.cover[k], C_NONE | C_STUBBLE) && !is_road(w.ground[k], w.wear[k]) && passable(w.ground[k]) && !is_water(w.ground[k])
            }
        };
        let near = |dx: f32, dy: f32| (((x + dx) / 4.0).round() as i32, ((y + dy) / 4.0).round() as i32);
        // (The grid points by the middle and part way out first: most places fail there.)
        let d = r * 0.7;
        if ![near(0.0, 0.0), near(d, 0.0), near(-d, 0.0), near(0.0, d), near(0.0, -d)].iter().all(|&(gx, gy)| !within(gx, gy) || open(gx, gy)) {
            return false;
        }
        let (gx0, gx1) = (((x - r) / 4.0).ceil() as i32, ((x + r) / 4.0).floor() as i32);
        let (gy0, gy1) = (((y - r) / 4.0).ceil() as i32, ((y + r) / 4.0).floor() as i32);
        (gy0..=gy1).all(|gy| (gx0..=gx1).all(|gx| !within(gx, gy) || open(gx, gy)))
    }

    /// What a gang takes up for a spell: now and then a chore for the
    /// season - sticks for the hearth in autumn and winter, gleaning in
    /// summer and autumn, else water - or a game for the day: snowballs while the
    /// snow lies, puddles after rain, kites on a windy autumn day, or one of
    /// the games for any day.
    fn play_of(&self, gang: u32, spell: u64) -> Play {
        let roll = hash2(gang, spell as u32, 0x91) % 100;
        let season = self.clock.season();
        if roll < 25 {
            return match season {
                WINTER if roll < 16 => Play::Kindling,
                AUTUMN if roll < 8 => Play::Kindling,
                SUMMER | AUTUMN if roll < 16 => Play::Gleaning,
                _ => Play::Water,
            };
        }
        if self.clock.snow() > 0.3 {
            return if roll < 70 { Play::Snowballs } else { [Play::Flock, Play::Ring, Play::Tag][roll as usize % 3] };
        }
        if self.clock.weather().wet > 0.3 && roll < 70 {
            return Play::Puddles;
        }
        if season == AUTUMN && self.clock.wind().0 > 0.4 && roll < 25 + KITE_GANGS {
            return Play::Kites;
        }
        [Play::Flock, Play::Ring, Play::Tag, Play::Leader, Play::Ball][roll as usize % 5]
    }

    /// Where a chore takes a gang from its meeting point: the nearest forest
    /// edge for sticks, stubble for gleaning, a well for water - and kites
    /// the middle of the nearest meadow.
    fn chore_spot(&self, play: Play, (cx, cy): (f32, f32)) -> Option<(f32, f32)> {
        let w = &self.world;
        if play == Play::Water {
            return self.wells.iter().copied().filter(|d| (d.0 - cx).hypot(d.1 - cy) < CHORE_REACH).min_by(|a, b| (a.0 - cx).hypot(a.1 - cy).total_cmp(&(b.0 - cx).hypot(b.1 - cy)));
        }
        let mut best: Option<(f32, f32, f32)> = None;
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            let (ux, uy) = (a.cos(), a.sin());
            let mut last = (cx, cy);
            for step in 1..(CHORE_REACH / 4.0) as i32 {
                let r = step as f32 * 4.0;
                if best.is_some_and(|b| b.2 <= r) {
                    break;
                }
                let (x, y) = (cx + ux * r, cy + uy * r);
                if !w.inside(x as i32, y as i32) {
                    break;
                }
                let i = w.idx(x as usize, y as usize);
                let found = match play {
                    Play::Kindling => w.canopy[i] != 0,
                    Play::Kites => self.meadow_at(x, y, KITE_MEADOW / 2.0),
                    _ => w.cover[i] == C_STUBBLE,
                };
                // (A meadow only with the whole way to it clear, every pixel.)
                if found && play == Play::Kites && !self.line_open((cx, cy), (x, y)) {
                    break;
                }
                if found {
                    let at = if play == Play::Kindling { last } else { (x, y) };
                    best = Some((at.0, at.1, r));
                    break;
                }
                if !self.open_px(x, y) {
                    break;
                }
                last = (x, y);
            }
        }
        best.map(|b| (b.0, b.1))
    }

    /// Somewhere to run to, not far from home.
    /// Children play in gangs: those living in the same patch of the village
    /// share one meeting point that wanders along the streets and round the
    /// houses, and the gang's game for the spell says where each runs to
    /// about it - a place in a ring or a line, after the leader, away from
    /// whoever is it. A chore takes the gang further off, and home again with
    /// what it fetched.
    fn pick_play_spot(&mut self, n: &mut Npc) {
        let Some((gang, epoch, door)) = self.gang(n) else { return };
        // After dark, and in a downpour, children keep to their own porch -
        // and one far from it walks home by the way, not straight at it (a
        // house may be in between).
        let (rise, set) = self.clock.sun();
        if !(rise..set).contains(&self.clock.day_frac()) || self.clock.weather().rain > 0.6 {
            if (door.0 - n.x).hypot(door.1 - n.y) > 20.0 && self.route_child_home(n, door) {
                n.state = State::ToHome;
                return;
            }
            let own = hash2(n.id, (self.clock.tick / 60) as u32, 21);
            let (tx, ty) = (door.0 + (own & 7) as f32 - 3.5, door.1 + ((own >> 3) & 7) as f32 - 3.5);
            if self.open_px(tx, ty) {
                (n.tx, n.ty) = (tx, ty);
            }
            return;
        }
        let (gx, gy) = ((door.0 / GANG_PATCH) as u32, (door.1 / GANG_PATCH) as u32);
        // Where the gang is headed: a new spot every GANG_TICKS, on the
        // most trodden ground among a few tried around the patch - worked
        // out once for the gang, not by each of its children.
        let centre = ((gx as f32 + 0.5) * GANG_PATCH, (gy as f32 + 0.5) * GANG_PATCH);
        let mid = match self.gang_spots.get(&(gang, epoch)) {
            Some(&m) => m,
            None => {
                let m = self.gang_spot(gang, epoch, centre);
                if self.gang_spots.len() > 4096 {
                    self.gang_spots.clear();
                }
                self.gang_spots.insert((gang, epoch), m);
                m
            }
        };
        self.play_about(n, gang, epoch, mid, door);
    }

    /// A gang's meeting point for its spell: the most trodden open ground of
    /// a few tried about its patch - or, every other time, by a site where
    /// people are building, to watch.
    fn gang_spot(&self, gang: u32, epoch: u64, centre: (f32, f32)) -> (f32, f32) {
        let mut best = (centre, 0u8);
        for k in 0..6 {
            let h = hash2(gang, epoch as u32, k);
            let a = (h & 1023) as f32 / 1023.0 * std::f32::consts::TAU;
            let r = ((h >> 10) & 63) as f32;
            let (x, y) = (centre.0 + a.cos() * r, centre.1 + a.sin() * r);
            if !self.open_px(x, y) {
                continue;
            }
            let wear = self.world.wear[self.world.idx(x as usize, y as usize)];
            if wear >= best.1 {
                best = ((x, y), wear);
            }
        }
        // Every other time, where people are building in the patch, the gang
        // gathers by the site to watch.
        if epoch.is_multiple_of(2)
            && let Some(b) = self.site_at_work(centre.0, centre.1, GANG_PATCH)
        {
            let (a, r) = ((gang & 1023) as f32 / 1023.0 * std::f32::consts::TAU, b.kind().radius() + 9.0);
            let by = (b.pose.x + a.cos() * r, b.pose.y + a.sin() * r);
            if self.open_px(by.0, by.1) {
                best = (by, u8::MAX);
            }
        }
        best.0
    }

    /// A child's own place about its gang's meeting point, by the game played.
    fn play_about(&mut self, n: &mut Npc, gang: u32, epoch: u64, mid: (f32, f32), door: (f32, f32)) {
        let slot = (n.id / GANGS) % 6;
        let play = self.play_of(gang, epoch / PLAY_SPELL);
        // Each child's own place about the meeting point, shifting a little as they run.
        let own = hash2(n.id, (self.clock.tick / 60) as u32, 21);
        let (ox, oy) = ((own & 15) as f32 / 2.0 - 4.0, ((own >> 4) & 15) as f32 / 2.0 - 4.0);
        let t = self.clock.tick as f32;
        // The line two sides face each other across, the gang's own.
        let (lc, ls) = (((gang >> 3) & 1023) as f32 / 1023.0 * std::f32::consts::TAU).sin_cos();
        let (tx, ty) = match play {
            Play::Ring => {
                let a = slot as f32 / 6.0 * std::f32::consts::TAU + t * 0.02 + 0.4;
                (mid.0 + a.cos() * 5.0, mid.1 + a.sin() * 5.0)
            }
            Play::Tag => {
                // Whoever is it dashes to a new spot now and then; the others
                // keep to the far side from it.
                let h = hash2(gang, (self.clock.tick / 25) as u32, 0x93);
                let a = (h & 1023) as f32 / 1023.0 * std::f32::consts::TAU;
                let it = (mid.0 + a.cos() * 9.0, mid.1 + a.sin() * 9.0);
                if slot == 0 { it } else { (2.0 * mid.0 - it.0 + ox, 2.0 * mid.1 - it.1 + oy) }
            }
            Play::Leader => {
                // The leader winds about; the rest follow where it went.
                let s = t - slot as f32 * 10.0 + 8.0;
                (mid.0 + (s * 0.013).sin() * 11.0, mid.1 + (s * 0.021).sin() * 7.0)
            }
            Play::Ball | Play::Snowballs => {
                let side = if slot % 2 == 0 { 7.0 } else { -7.0 };
                let along = (slot / 2) as f32 * 4.0 - 4.0 + ox * 0.25;
                if play == Play::Snowballs && slot == 0 && self.snowmen.len() < SNOWMEN && !self.snowmen.iter().any(|s| (s.0 - mid.0).hypot(s.1 - mid.1) < 24.0) && self.open_px(mid.0, mid.1) {
                    // A snowman between the two sides, left standing till the thaw.
                    self.snowmen.push(mid);
                }
                (mid.0 + lc * side - ls * along, mid.1 + ls * side + lc * along)
            }
            // Out to the meadow, spread a little over it - and once there,
            // kept there; with none near, they run about.
            Play::Kites if self.meadow_at(n.x, n.y, KITE_CLEAR) => (n.x + ox / 8.0, n.y + oy / 8.0),
            Play::Kites => match self.chore_spot(play, mid) {
                Some(spot) => (spot.0 + ox * KITE_SPREAD / 4.0, spot.1 + oy * KITE_SPREAD / 4.0),
                None => (mid.0 + ox, mid.1 + oy),
            },
            Play::Kindling | Play::Water | Play::Gleaning => {
                let day = self.clock.day();
                let due = day.wrapping_sub(n.chore_day) >= CHORE_DAYS;
                match if due { self.chore_spot(play, mid) } else { None } {
                    // Done today: home with it.
                    _ if n.chore_day == day => (door.0 + ox * 0.5, door.1 + oy * 0.5),
                    Some(spot) if (spot.0 - n.x).hypot(spot.1 - n.y) < 4.0 => {
                        n.chore_day = day;
                        self.do_chore(n, play);
                        (door.0 + ox * 0.5, door.1 + oy * 0.5)
                    }
                    Some(spot) => (spot.0 + ox * 0.5, spot.1 + oy * 0.5),
                    _ => (mid.0 + ox, mid.1 + oy),
                }
            }
            Play::Flock | Play::Puddles => (mid.0 + ox, mid.1 + oy),
        };
        // Only where the way is clear: children walk in a straight line, and
        // home again after dark the same way unless they are far out, so a
        // house in the way would leave them out. Else they stay by their own door.
        // (Kites: blocked on the way to the meadow, by the meeting point,
        // which has a clear way to it.)
        let from = if play.chore() || play == Play::Kites { (n.x, n.y) } else { door };
        let (tx, ty) = if self.line_open(from, (tx, ty)) {
            (tx, ty)
        } else if play == Play::Kites && self.line_open(from, mid) {
            mid
        } else {
            (door.0 + ox, door.1 + oy)
        };
        if self.open_px(tx, ty) {
            n.tx = tx;
            n.ty = ty;
        }
    }

    /// What a child's chore brings in: a stick of firewood for the hearth
    /// at home, a bucket of water for the house, or a handful of grain for
    /// the pot - all carried home, nothing put into a store from afar.
    fn do_chore(&mut self, n: &Npc, play: Play) {
        match play {
            Play::Kindling => {
                if let Some(Some(home)) = self.buildings.get_mut(n.home as usize) {
                    home.input = (home.input + 1).min(HOUSE_FUEL);
                }
            }
            Play::Water | Play::Gleaning => {
                let cargo = if play == Play::Water { Cargo::Water } else { Cargo::Food };
                if let Some(Some(home)) = self.buildings.get_mut(n.home as usize).filter(|h| h.as_ref().is_some_and(|h| h.kind().is_home())) {
                    home.goods[cargo as usize] += 1;
                    self.tally(cargo, 1, 0);
                }
            }
            _ => {}
        }
    }

    /// A place to stand while building: somewhere by the door of the site.
    fn pick_site_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.site as usize) else { return };
        let door = b.door_px();
        let (ux, uy) = self.unit();
        let r = self.rng.range(0.5, 6.0);
        let (tx, ty) = (door.0 + ux * r, door.1 + uy * r);
        if self.open_px(tx, ty) {
            n.tx = tx;
            n.ty = ty;
        }
    }

    /// A place to stand around the hub: a ring around a fire, or in front of the hall.
    fn pick_loiter_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.at as usize) else { return };
        let (pose, is_pit, centre, door) = (b.pose, b.kind() == Kind::FirePit, (b.pose.x, b.pose.y), b.door_px());
        // Two times in three a seat, if the place has any: each is offered in turn.
        let seats = b.kind().seats();
        if !seats.is_empty() && self.rng.below(3) > 0 {
            let k = b.seat_next as usize % seats.len();
            let ((u, v), (lu, lv)) = seats[k];
            let (tx, ty) = pose.world(u, v);
            if let Some(Some(b)) = self.buildings.get_mut(n.at as usize) {
                b.seat_next = b.seat_next.wrapping_add(1);
            }
            if self.open_px(tx, ty) {
                (n.tx, n.ty, n.look) = (tx, ty, pose.world(lu, lv));
                return;
            }
        }
        let (ux, uy) = self.unit();
        let (tx, ty) = if is_pit {
            // Beyond the benches set round the fire.
            let r = self.rng.range(14.0, 21.0);
            (centre.0 + ux * r, centre.1 + uy * r)
        } else {
            let r = self.rng.range(2.0, 18.0);
            (door.0 + ux * r, door.1 + uy * r)
        };
        if self.open_px(tx, ty) {
            // Standing about, turned to the fire or the door.
            (n.tx, n.ty, n.look) = (tx, ty, if is_pit { centre } else { door });
        }
    }
}

/// Whether the next step of work on a site uses up a unit of each of its
/// building goods (`Kind::build_costs`).
pub(super) fn due_next(b: &Building) -> [bool; super::building::BUILD_GOODS] {
    let work = b.kind().build_work();
    b.kind().build_costs().map(|(_, cost)| (b.progress + 1) * cost / work > b.progress * cost / work)
}

/// A cannon maker between casts (none begun: `dig` 0): its founders fill
/// it with all it keeps - the iron, wood and coal of CANNON_HELD cannons -
/// before they begin the next, not only to half (the owner, 2026-11-30).
fn fills_up(b: &Building) -> bool {
    b.kind() == Kind::CannonMaker && b.dig == 0.0
}

/// A weaponsmith's or an arrowsmith's: the smiths that arm the soldiers.
pub(super) fn arms_smith(kind: Kind) -> bool {
    matches!(kind, Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright)
}

/// How many of what a workplace made wait there before they are fetched: a
/// slot's worth - but at an arms smith every one, as soon as it is made
/// (the owner, 2026-11-24: arms sat at the smiths as the first wave came).
pub(super) fn fetch_least(kind: Kind) -> u8 {
    // (And a stack on the ground: every last one of it.)
    if arms_smith(kind) || kind == Kind::Stack { 1 } else { SLOT_UNITS }
}

/// What a workshop uses besides its input for each batch of `to`: an ingot
/// from the smelter's furnace takes a unit of coal; a sheaf of
/// arrows a unit of iron for its heads, and a shield one for its boss and
/// rim (the owner, 2026-11-25); iron armour two of iron and one of
/// coal; a tannery's batch a unit of wood, its bark for the liquor; a
/// brick kiln's or a potter's a unit of coal for the firing (the owner,
/// 2026-12-02: "use coal instead of weed to burn"; a unit of wood before).
pub fn extras(to: Cargo) -> &'static [(Cargo, u32)] {
    match to {
        Cargo::Arrows | Cargo::Bolts => &[(Cargo::Iron, 1)],
        // (A shield's leather facing, mail's leather backing: since
        // 2026-12-02, the owner's.)
        Cargo::Shields => &[(Cargo::Iron, 1), (Cargo::Leather, SHIELD_LEATHER)],
        Cargo::Mail => &[(Cargo::Iron, 2), (Cargo::Coal, 1), (Cargo::Leather, MAIL_LEATHER)],
        Cargo::Swords => &[(Cargo::Iron, 2), (Cargo::Coal, 1)],
        Cargo::Iron => &[(Cargo::Coal, SMELT_BATCH as u32)],
        Cargo::Leather => &[(Cargo::Wood, 1)],
        Cargo::RoofTiles | Cargo::Pottery => &[(Cargo::Coal, 1)],
        // The bakery's oven.
        Cargo::Bread => &[(Cargo::Coal, BAKE_COAL)],
        // A coat's leather, at the weaver's.
        Cargo::Coats => &[(Cargo::Leather, 1)],
        // Black powder: coal and the barrel it is kept in; a batch of fire
        // shells a barrel of powder; a cannon the wood of its carriage and
        // the coal of its casting.
        Cargo::Powder => &[(Cargo::Coal, POWDER_COAL), (Cargo::Barrels, 1)],
        Cargo::FireShells => &[(Cargo::Powder, 1)],
        Cargo::Cannons => &[(Cargo::Wood, CANNON_WOOD), (Cargo::Coal, CANNON_COAL)],
        // A rune stone: the ale poured on the stones as its crystal is
        // infused (magic-plan.md).
        Cargo::RuneStones => &[(Cargo::Ale, 1)],
        // A thunder shell: a fire shell's powder, and a rune stone at its heart.
        Cargo::ThunderShells => &[(Cargo::Powder, 1), (Cargo::RuneStones, 1)],
        _ => &[],
    }
}

/// What walking reads of the game: the ground, and the season and the day
/// for those with nothing warm to wear.
struct Footing<'a> {
    world: &'a World,
    winter: bool,
    day: u32,
    /// (The speed tests': a step's footsteps marked one by one, `PLAIN_STEPS`.)
    one_by_one: bool,
}

/// From this many walkers' marks a tick on, the walkers are moved on all
/// cores at once (`Game::walk_ahead`), this many of the villagers to a
/// share of the work.
const AHEAD_FROM: usize = 256;
const AHEAD_SHARE: usize = 512;

/// Only walking a way, with nothing to settle before the walk that the
/// others' turns could change (`step_npc`): moved ahead of their turn. (Not
/// those with a cart or wagon, whose ruts are dug in turn; nor those coming
/// in or leaving, who may make camp first.)
fn walks_ahead(n: &Npc) -> bool {
    matches!(n.state, State::ToWork | State::ToSpot | State::ToForage | State::ToStones | State::ToPave | State::ToMow | State::ToStore | State::ToFetch | State::ToTent | State::ToPier | State::ToLoiter | State::ToHome | State::ToBuild)
        && n.doze.is_none()
        && n.cart == 0
        && !n.wagon
}

/// `Game::walk`, by what it reads (`Footing`): the villager moved, the marks
/// left on the ground gathered in `marks`, not yet made.
fn walk_on(g: &Footing, n: &mut Npc, deep_snow: bool, marks: &mut Vec<Mark>) -> bool {
    let Some(&(tx, ty)) = n.path.get(n.next) else { return true };
    let i = g.world.idx((n.x as usize).min(g.world.size - 1), (n.y as usize).min(g.world.size - 1));
    let wear = g.world.wear[i];
    let mut speed = NPC_SPEED * g.world.pace_at(i);
    if deep_snow && wear < WEAR_TRAMPLED {
        speed *= SNOW_PACE;
    }
    // Cold, in winter with nothing warm to wear.
    if g.winter && !n.guest && !n.dressed(g.day) {
        speed *= COLD_PACE;
    }
    if n.cart == 2 {
        speed *= HORSE_CART_PACE;
    }
    // Answering a fire: on the run (a cart drawn as fast as it goes).
    if n.state == State::Fire && n.cart == 0 {
        speed *= FIRE_RUN;
    }
    // A step standing for several ticks (`Npc::lod`, off screen): that
    // many steps' worth at once along the way, past waypoints; the
    // footsteps every 2 px at twice the wear, which wears the same road.
    if n.lod > 1 && n.cart == 0 && !n.wagon {
        let mut left = speed * n.lod as f32;
        let mut since = 0.0f32;
        while left > 0.0 {
            let Some(&(tx, ty)) = n.path.get(n.next) else { break };
            let (dx, dy) = (tx - n.x, ty - n.y);
            let d = (dx * dx + dy * dy).sqrt();
            let go = d.min(left);
            if d <= left {
                n.next += 1;
                (n.x, n.y) = (tx, ty);
            } else {
                (n.x, n.y) = (n.x + dx / d * go, n.y + dy / d * go);
            }
            left -= go;
            since += go;
            if since >= 2.0 {
                // (The stretch's footsteps all fall where it ends: laid
                // as one, each pixel visited once - or, the plain way,
                // one by one.)
                let steps = (since / 2.0) as u32;
                since -= steps as f32 * 2.0;
                let (x, y) = (n.x as i32, n.y as i32);
                if g.one_by_one {
                    marks.extend((0..steps).map(|_| Mark::Steps { x, y, times: 2, count: 1 }));
                } else {
                    marks.push(Mark::Steps { x, y, times: 2, count: steps });
                }
            }
            if d <= 0.0 {
                break;
            }
        }
        return n.next >= n.path.len();
    }
    let (dx, dy) = (tx - n.x, ty - n.y);
    let d = (dx * dx + dy * dy).sqrt();
    let (nx, ny) = if d <= speed {
        n.next += 1;
        (tx, ty)
    } else {
        (n.x + dx / d * speed, n.y + dy / d * speed)
    };
    let before = (n.x as i32, n.y as i32);
    if n.cart > 0 || n.wagon {
        // The wheels run either side of the way walked, wearing ruts.
        let gauge = if n.cart == 1 && !n.wagon { HAND_CART_GAUGE } else { WAGON_GAUGE };
        let (mx, my) = (nx - n.x, ny - n.y);
        let d = mx.hypot(my);
        if d > 0.01 {
            let (px, py) = (-my / d * gauge, mx / d * gauge);
            let steps = d.ceil() as i32;
            for k in 1..=steps {
                let t = k as f32 / steps as f32;
                let (x, y) = (n.x + mx * t, n.y + my * t);
                marks.push(Mark::Rut { x: (x + px) as i32, y: (y + py) as i32 });
                marks.push(Mark::Rut { x: (x - px) as i32, y: (y - py) as i32 });
            }
        }
    }
    n.x = nx;
    n.y = ny;
    if (nx as i32, ny as i32) != before {
        marks.push(Mark::Steps { x: nx as i32, y: ny as i32, times: 1, count: 1 });
    }
    n.next >= n.path.len()
}

/// A workplace whose own output can be fetched from it as from a store.
fn producer(b: &Building) -> bool {
    b.built && PRODUCERS.contains(&b.kind())
}

/// The kinds of workplace whose output is fetched from them (`producer`).
const PRODUCERS: [Kind; 7] = [Kind::Mine, Kind::CoalMine, Kind::IronMine, Kind::SulphurMine, Kind::CrystalMine, Kind::CharcoalBurner, Kind::Woodcutter];

/// Ticks from day fraction `t` to the next time the day reaches `at`.
fn ticks_to(t: f32, at: f32) -> u64 {
    (((at - t).rem_euclid(1.0)) * DAY_TICKS as f32).max(1.0) as u64
}

/// How many ticks a villager's step stands for this tick (`lod_of`), or 0
/// if this tick is not their turn.
fn turn_of(view: Option<&super::View>, n: &Npc, tick: u64) -> u8 {
    let k = lod_of(view, n);
    if k > 1 && !(tick + n.id as u64).is_multiple_of(k) { 0 } else { k as u8 }
}

/// Every how many ticks a villager is stepped: 1 on screen, or for
/// anyone at work of any kind (whose output counts every tick); more for
/// one only walking, playing, idling or at rest who cannot be seen - off
/// screen (`LOD_OFF_SCREEN`), or on screen but too small to see move,
/// zoomed out (`View::period`). 1 when there is no view (tests).
fn lod_of(view: Option<&super::View>, n: &Npc) -> u64 {
    let Some(v) = view else { return 1 };
    let idle = matches!(
        n.state,
        State::Play | State::Loiter | State::Porch | State::Rest | State::Home | State::Tent | State::Chat | State::Cheer | State::ToHome | State::ToLoiter | State::ToWork | State::ToStore | State::ToFetch | State::ToBuild | State::ToSpot | State::ToStones | State::ToPave | State::ToTent
    );
    if !idle || n.cart > 0 || n.wagon {
        return 1;
    }
    let on = n.x >= v.x0 && n.x < v.x1 && n.y >= v.y0 && n.y < v.y1;
    if on { v.period } else { LOD_OFF_SCREEN }
}
