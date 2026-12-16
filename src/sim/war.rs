//! The military: soldiers raised in companies in their garrisons, kept and
//! drilled, and sent out by the player's orders against the dead.
//!
//! A soldier is no longer a villager: on enlisting they leave the villagers
//! (their job and their bed) and are kept here, with a simpler life of
//! their own.

use super::building::{Kind, Pose, NONE};
use super::nav::{DIR_GOAL, DIR_NONE, DIRS, Field, Search, build_field_floored};
use super::npc::{Cargo, MEALS};
use super::camp::Work;
use super::noise::Noise;
use super::walkway::{Up, WallPost};
use super::*;

/// What a soldier fights with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Arm {
    Bow,
    Sword,
    /// Villagers with a wooden spear and a wooden shield, a weaker front
    /// line (the owner, 2026-11-26; raised by a garrison since 2026-11-30,
    /// by a militia hall of their own till then).
    Militia,
    /// Heavy cavalry (the owner, 2026-12-16): sword, shield, bow, a sheaf of
    /// arrows and a horse; their blow is the charge (`config::RIDE_PACE`).
    Raider,
}

impl Arm {
    /// All but the bowmen stand in the front line.
    pub fn front(self) -> bool {
        !self.bow()
    }

    /// The bowmen: those who stand behind and shoot. (Raiders shoot a few
    /// arrows too, but ride in the front line: `mounted`.)
    pub fn bow(self) -> bool {
        self == Arm::Bow
    }

    /// Those who ride: the raiders.
    pub fn mounted(self) -> bool {
        self == Arm::Raider
    }

    /// How many arrows a quiver of theirs holds.
    pub fn quiver(self) -> u32 {
        match self {
            Arm::Bow => ARROWS_CARRIED,
            Arm::Raider => RAIDER_ARROWS,
            _ => 0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Arm::Bow => "BOWMEN",
            Arm::Sword => "SWORDSMEN",
            Arm::Militia => "MILITIA",
            Arm::Raider => "RAIDERS",
        }
    }
}

/// What a soldier is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Duty {
    /// On the way to their garrison.
    ToGarrison,
    /// At the garrison: inside, or drilling in its yard by day.
    Garrison,
    /// Out with their company, in their place in it.
    Line,
    /// Off to the store `Soldier::store`: out of arrows, for more; or for
    /// better kit (`Game::better_kits`).
    Refill,
    /// A recruit off to `Soldier::store`, a store or a smith's, for the
    /// first piece of kit still due (`Soldier::kit_due`).
    ToKit,
    /// In camp for the night, asleep in a tent (`sim::camp`).
    Asleep,
    /// By day, at the training ground `Soldier::store` or on the way there
    /// from their garrison (`Game::train`): drilling there is training.
    Train,
    /// Of an evening, at the alehouse `Soldier::store` or on the way there
    /// from their garrison.
    Ale,
    /// A bowman out with their company, off to its supply cart standing
    /// behind the line for arrows (`sim::supply`, `Game::carts_parked`).
    ToCart,
}

/// A company's order, the player's: how it meets the dead.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Order {
    /// Stay where it stands, whatever comes; fight what comes into reach.
    Hold,
    /// Keep the ground round its post: out against the dead within
    /// GUARD_REACH of it, then back.
    Guard,
    /// Out after the nearest of the dead anywhere on the map, then the next;
    /// while there are none, it stands where it is, still on attack.
    Attack,
}

impl Order {
    pub fn name(self) -> &'static str {
        match self {
            Order::Hold => "HOLD",
            Order::Guard => "GUARD",
            Order::Attack => "ATTACK",
        }
    }
}

/// How a company sent where the player wants is moving back (`Game::move_company`;
/// the owner, 2026-12-16): its ranks kept as they stand, facing the way it
/// faced, never wheeling about through itself; never halted to fight back
/// or for its bows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Back {
    /// Not moving back.
    #[default]
    No,
    /// A short way back: stepping back, still facing the dead, a little slower.
    Step,
    /// Further back: its soldiers turned and walking, the ranks as they were.
    Walk,
    /// FALL BACK (`Command::FallBack`): running, hurrying, harder to hit.
    Run,
}

impl Back {
    /// Of the company's marching pace.
    pub fn pace(self) -> f32 {
        match self {
            Back::No | Back::Walk => 1.0,
            Back::Step => STEP_BACK_PACE,
            Back::Run => FALL_BACK_PACE,
        }
    }
}

/// A company: soldiers raised together in one garrison, who go out and
/// fight together, formed up - the front line (swords, afoot and mounted) in
/// ranks of COMPANY_RANK across the front, the bowmen in rows of eight
/// behind. Its soldiers live in their garrisons; called out, they meet at
/// its post and stand there round `anchor`, and move as one.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Company {
    pub id: u32,
    /// Its number among the companies of its arm, for its name.
    pub number: u16,
    /// The garrison it was raised in: where its recruits come from.
    pub home: u16,
    pub arm: Arm,
    /// How many it was raised to, and whether it is still taking recruits
    /// (till it has them; again only when the player rehires).
    pub size: u8,
    pub filling: bool,
    /// Its soldiers, the front line first; each one's place is their order
    /// here. And how many of them stand in the front line.
    pub members: Vec<u32>,
    pub front: usize,
    pub order: Order,
    /// Out, standing at its post (else at home in its garrisons, turning out
    /// only against the dead that come near).
    pub out: bool,
    pub post: (f32, f32),
    /// Out of doors, formed up: the middle of its front line and the way it
    /// faces; forming up since this tick, before it sets out.
    pub formed: bool,
    pub anchor: (f32, f32),
    pub facing: (f32, f32),
    pub mustering: Option<u64>,
    /// The way to where it is going, and the cell it leads to.
    field: Option<Field>,
    goal: (i32, i32),
    /// Where its field does not reach it - the way round longer than the
    /// field goes, a river by a bridge far off - the cells of its way to
    /// `goal` (`Game::way_on`), and the goal and tick of that search, and
    /// whether it found there was no way at all. (Sought again after a
    /// load.)
    #[serde(skip)]
    way: Vec<(i32, i32)>,
    #[serde(skip)]
    way_sought: Option<((i32, i32), u64, bool)>,
    /// Raiders (`Game::ride_charge`): at the gallop to the open ground
    /// beyond the dead, since this tick, on their `pass`th charge; standing
    /// to wheel about and shoot till `rest_till`; and with no ground to
    /// charge to, hemmed in - in with the sword.
    #[serde(default)]
    pub charge: Option<(f32, f32)>,
    #[serde(default)]
    charge_from: u64,
    #[serde(default)]
    pub pass: u32,
    #[serde(default)]
    rest_till: u64,
    #[serde(default)]
    pub hemmed: bool,
    /// Its field made over land not yet explored (`Game::wade_known`): made
    /// again as more is.
    #[serde(default)]
    dark: bool,
    /// When one of its soldiers was last struck: on the march it fights
    /// back for FIGHT_BACK_TICKS after.
    #[serde(default)]
    pub struck: u64,
    /// On the march where the player sent it (`move_company`), till it is
    /// there: it turns aside for none of the dead, its blades keep their
    /// places, its bows shoot in passing; there, its order again (the
    /// owner, 2026-11-26: raiders rode on after flyers over a lake).
    #[serde(default)]
    pub marching: bool,
    /// On the way where the player sent it, fighting what of the dead it
    /// meets (Ctrl with the right click: the owner, 2026-12-04).
    #[serde(default)]
    pub sweeping: bool,
    /// Moving back, on the march where the player sent it (`Back`).
    #[serde(default)]
    pub back: Back,
    /// No supply cart sent it before this tick: one turned back on its
    /// way out (`sim::supply`, SUPPLY_REST).
    #[serde(default)]
    pub supply_after: u64,
    /// Where it goes on to once at its post, in turn (`Command::Then`).
    #[serde(default)]
    pub stops: Vec<(f32, f32)>,
    /// Round its stops again and again (`Command::Patrol`).
    #[serde(default)]
    pub patrol: bool,
    /// The player's group it is kept in, 1 to 5 (`Key::Group`); 0: none.
    #[serde(default)]
    pub group: u8,
    /// The enemy army it was sent against with a right click on one of them
    /// (`Command::Target`, the owner, 2026-12-02): the dead linked to that
    /// one by gaps of ARMY_LINK or less, by id, and the one its flag stands
    /// on (its `post` kept on it). It fights whatever it meets on the way,
    /// then goes on after them; with all of them down it holds where it
    /// stands. Empty: none.
    #[serde(default)]
    pub hunt: Vec<u32>,
    #[serde(default)]
    pub hunted: u32,
    /// Posted up on a wall (`sim::walkway`): there it holds, whatever its order.
    pub wall: Option<WallPost>,
    /// How many stand side by side in each rank (and row of bowmen), and
    /// the way it faces once at its post, as the player drew it out
    /// (`Command::Form`); None: the way it came.
    pub rank: u8,
    pub stand: Option<(f32, f32)>,
    /// The ground it keeps - on guard round its post, at home round its
    /// garrison's door - as soldiers walk (`Ground`), and where it waits
    /// for the dead on their way there (`Lie`) and the tick that was last
    /// worked out (`Game::guard_aim`). Made again after a load.
    #[serde(skip)]
    ground: Option<Ground>,
    #[serde(skip)]
    lie: Option<Lie>,
    #[serde(skip)]
    lie_at: Option<u64>,
    /// Bowmen stop to shoot (the owner, 2026-12-07: "run stop shot, run
    /// stop shoot and so on"): a company of them that would walk on with
    /// the dead within a bow's reach stands till `halts_till`
    /// (BOW_HALT_TICKS) for its bows to loose, then walks on till
    /// `walks_till` - the rest of SHOOT_TICKS, reloading - and stands
    /// again (`Game::halts_to_shoot`). A bowman who moved does not shoot
    /// (`fight`).
    #[serde(skip)]
    halts_till: u64,
    #[serde(skip)]
    walks_till: u64,
}

/// How far soldiers walk from a spot to every cell round it, out to
/// GUARD_REACH and a bow's reach more: the ground a company keeps. Over a river
/// - the dead wade it; soldiers do too since 2026-12-05, but not one on
/// guard: it keeps its own bank, the river shut here - a place is as far as
/// the way round by the bridge, out of the ground if that is further than
/// GUARD_REACH (the owner, 2026-11-29: a company at a ford went round by a
/// bridge far off after the dead on the far bank, and they crossed where it
/// had stood). In pixels as walked, every open cell of the soldiers' grid
/// alike (`Nav::wade`: a stream waded, a river - here - or a lake not) - a road
/// reaches no further than a meadow.
struct Ground {
    /// The spot's cell, and the tick it was made.
    from: (i32, i32),
    made: u64,
    /// Shut at the gatehouses: a company of bowmen's (`Game::bow_aim`).
    gated: bool,
    x0: i32,
    y0: i32,
    w: usize,
    h: usize,
    /// Per cell of the window, in tenths of a cell's side walked
    /// (`FieldWork::heights` over cells that all cost one); u32::MAX where
    /// soldiers cannot get to.
    walk: Vec<u32>,
}

impl Ground {
    fn new(nav: &super::nav::Nav, at: (f32, f32), tick: u64, gated: bool, gates: &[Pose]) -> Ground {
        let c = CELL as f32;
        let from = ((at.0 / c).floor() as i32, (at.1 / c).floor() as i32);
        // (A bow's reach past the ground: the dead close by a company at
        // its edge are walked to as well.)
        let r = ((GUARD_REACH + BOW_RANGE) / c) as i32 + 2;
        let n = nav.n as i32;
        let (x0, y0) = ((from.0 - r).max(0), (from.1 - r).max(0));
        let (x1, y1) = ((from.0 + r + 1).min(n), (from.1 + r + 1).min(n));
        let (w, h) = ((x1 - x0).max(0) as usize, (y1 - y0).max(0) as usize);
        // (A river not walked: soldiers ford one since 2026-12-05, but a
        // company on guard keeps its own bank and lets the dead come over
        // to it, slow in the water - the owner's, 2026-11-29.)
        let mut open: Vec<u8> = (0..h as i32).flat_map(|ly| (0..w as i32).map(move |lx| (x0 + lx, y0 + ly))).map(|(cx, cy)| (nav.wade_at(cx, cy) != 0 && !nav.river_at(cx, cy)) as u8).collect();
        // (Through no gatehouse: each cell whose middle it stands over shut.)
        for g in gates {
            let r = (g.radius() / c) as i32 + 1;
            let (gx, gy) = ((g.x / c).floor() as i32, (g.y / c).floor() as i32);
            for cy in (gy - r).max(y0)..(gy + r + 1).min(y1) {
                for cx in (gx - r).max(x0)..(gx + r + 1).min(x1) {
                    if g.contains(cx as f32 * c + c / 2.0, cy as f32 * c + c / 2.0, 0.0) {
                        open[(cy - y0) as usize * w + (cx - x0) as usize] = 0;
                    }
                }
            }
        }
        // (From the spot's cell, or the open cells nearest it: a post by a
        // house's corner, a garrison's door.)
        let local = |(cx, cy): (i32, i32)| (cx >= x0 && cy >= y0 && cx < x0 + w as i32 && cy < y0 + h as i32).then(|| (cy - y0) as usize * w + (cx - x0) as usize).filter(|&i| open[i] != 0);
        let seeds: Vec<usize> = (0..=2).find_map(|ring: i32| {
            let cells: Vec<usize> = (-ring..=ring).flat_map(|dy| (-ring..=ring).map(move |dx| (from.0 + dx, from.1 + dy))).filter_map(local).collect();
            (!cells.is_empty()).then_some(cells)
        }).unwrap_or_default();
        let mut work = super::nav::FieldWork::seeded(&open, (x0 as usize, y0 as usize, w, h), seeds.into_iter());
        work.work(usize::MAX);
        Ground { from, made: tick, gated, x0, y0, w, h, walk: work.heights() }
    }

    /// How far soldiers walk from the spot to this pixel (its cell), if
    /// they can get there at all within the window.
    fn walk(&self, x: f32, y: f32) -> Option<f32> {
        let c = CELL as f32;
        let (lx, ly) = ((x / c).floor() as i32 - self.x0, (y / c).floor() as i32 - self.y0);
        if lx < 0 || ly < 0 || lx >= self.w as i32 || ly >= self.h as i32 {
            return None;
        }
        // (A step of one cell's side is 10: `FieldWork`'s 5 times the two cells' cost.)
        let d = self.walk[ly as usize * self.w + lx as usize];
        (d != u32::MAX).then(|| d as f32 * c / 10.0)
    }
}

/// Where a company keeping its ground waits for the dead (`Game::lie_in_wait`):
/// the place, the way it faces there (toward the dead it waits for), and
/// the spot whose ground it was found in.
#[derive(Clone, Copy, Debug)]
struct Lie {
    at: (f32, f32),
    look: (f32, f32),
    base: (f32, f32),
}

/// What a company keeping its ground does about the dead (`Game::guard_aim`).
enum Aim {
    /// Fight the one there: close by, and walked to without a way round.
    Fight((f32, f32)),
    /// Wait for them there, on their way.
    Wait(Lie),
    None,
}

impl Company {
    /// Short of soldiers and taking recruits: any company below the size it
    /// was raised to - a new one, or one that lost some
    /// (since 2026-11-24, the owner's: a replacement joins when one dies;
    /// before, only till first full, and again when rehired).
    pub fn short(&self) -> bool {
        self.members.len() < self.size as usize
    }

    fn new(id: u32, number: u16, home: u16, arm: Arm, size: u8, post: (f32, f32)) -> Company {
        Company {
            id,
            number,
            home,
            arm,
            size,
            filling: size > 0,
            members: Vec::new(),
            front: 0,
            rank: COMPANY_RANK as u8,
            stand: None,
            order: Order::Guard,
            // A new company is called out to its post at once.
            out: true,
            post,
            formed: true,
            anchor: post,
            facing: (0.0, 1.0),
            mustering: None,
            sweeping: false,
            back: Back::No,
            supply_after: 0,
            stops: Vec::new(),
            patrol: false,
            group: 0,
            field: None,
            goal: (-1, -1),
            way: Vec::new(),
            way_sought: None,
            charge: None,
            charge_from: 0,
            pass: 0,
            rest_till: 0,
            hemmed: false,
            dark: false,
            struck: 0,
            marching: false,
            hunt: Vec::new(),
            hunted: 0,
            wall: None,
            ground: None,
            lie: None,
            lie_at: None,
            halts_till: 0,
            walks_till: 0,
        }
    }

    /// "3RD SWORDSMEN".
    pub fn name(&self) -> String {
        let n = self.number;
        let th = match (n % 100, n % 10) {
            (11..=13, _) => "TH",
            (_, 1) => "ST",
            (_, 2) => "ND",
            (_, 3) => "RD",
            _ => "TH",
        };
        format!("{n}{th} {}", self.arm.name())
    }
}

/// Why a tower's or a ballista's crew takes no orders but to be disbanded.
const CREW_STAYS: &str = "A CREW STAYS AT ITS POST";

/// No company: a soldier going home to be let go.
pub const NO_COMPANY: u32 = 0;

/// An arrow in flight.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Arrow {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Ticks until it comes down.
    pub left: u16,
    /// Iron-headed, or of wood alone (and less likely to do harm).
    pub iron: bool,
    /// A ballista's bolt: BOLT_HIT where it comes down within BOLT_REACH.
    pub bolt: bool,
    /// The soldier who loosed it (`Soldier::id`), whose training a kill
    /// adds to (KILL_TRAIN_TICKS); None from a tower's crew, a ballista or
    /// a villager.
    #[serde(default)]
    pub by: Option<u32>,
    /// How much harder it strikes than a plain arrow: loosed by soldiers
    /// with ale (`Soldier::had_ale`) or trained (`Soldier::drill`) - `Game::hit`.
    #[serde(default)]
    pub more: f32,
    /// A cannon tower's fire shell: where it comes down, a blast
    /// (`Game::blast`).
    #[serde(default)]
    pub shell: bool,
    /// A thunder mortar's thunder shell (with `shell`): a high, slow shell,
    /// and where it comes down `Game::thunder_blast`.
    #[serde(default)]
    pub thunder: bool,
    /// The tower, ballista or cannon tower it was shot from (NONE: none),
    /// whose kills it counts to (`Building::kills_days`).
    #[serde(default = "super::building::no_building")]
    pub from: u16,
}

/// A mage tower's bolt of lightning (`Game::cast`), for the picture: the
/// tower it came from, the points it struck, in turn, and when.
#[derive(Clone, Debug)]
pub struct Zap {
    pub from: (f32, f32),
    pub struck: Vec<(f32, f32)>,
    pub tick: u64,
}

/// Where a fire shell came down, and when: every one of the dead within
/// CANNON_BLAST took CANNON_HIT there, and from it a wave of fire grows to
/// CANNON_FIRE px in CANNON_FIRE_TICKS, burning each of the dead it passes
/// for CANNON_BURN (`Game::burn_blasts`). Kept BLAST_SMOKE_TICKS longer, for
/// the picture.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Blast {
    pub x: f32,
    pub y: f32,
    pub tick: u64,
    pub more: f32,
    /// How many of the dead its fire has burned, of CANNON_BURN_MOST.
    #[serde(default)]
    pub burned: u8,
    /// The cannon tower whose shell it was (`Arrow::from`).
    #[serde(default = "super::building::no_building")]
    pub from: u16,
    /// A thunder shell's: MORTAR_BLAST and MORTAR_FIRE, not the cannon's.
    #[serde(default)]
    pub big: bool,
}

impl Blast {
    /// Its blast's reach, and its fire's at the last.
    pub fn reach(&self) -> (f32, f32) {
        if self.big { (MORTAR_BLAST, MORTAR_FIRE) } else { (CANNON_BLAST, CANNON_FIRE) }
    }

    /// How far out its wave of fire is at `tick`, if it still burns.
    pub fn ring(&self, tick: u64) -> Option<f32> {
        let age = tick.saturating_sub(self.tick);
        let (blast, fire) = self.reach();
        (age <= CANNON_FIRE_TICKS).then(|| blast + (fire - blast) * age as f32 / CANNON_FIRE_TICKS as f32)
    }

    /// How many of the dead its fire burns at the most.
    pub fn burns(&self) -> u8 {
        if self.big { MORTAR_BURN_MOST } else { CANNON_BURN_MOST }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Soldier {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub garrison: u16,
    pub arm: Arm,
    /// Arrows in the quiver, and how many of them are iron-headed.
    pub arrows: u8,
    pub iron_arrows: u8,
    /// Days gone without a meal, and blows taken.
    pub hunger: u8,
    pub wounds: u8,
    pub duty: Duty,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
    /// Drilling in the yard (and so drawn), turned toward `look`.
    pub drilling: bool,
    pub look: (f32, f32),
    /// The company they are in (its id; NO_COMPANY when going home to be
    /// let go); ticks till they can strike or shoot again, and since they
    /// last did.
    pub company: u32,
    pub cool: u16,
    pub fought: u16,
    /// The store they are fetching arrows or better kit from; or the
    /// training ground they drill at (`Duty::Train`).
    pub store: u16,
    /// Armour worn: 0 none, 1 leather, 2 iron.
    pub armour: u8,
    /// Just enlisted: on the way to the garrison for their arrows and armour.
    pub recruit: bool,
    /// The kit a recruit has still to fetch, one piece each, from any store
    /// or the smith who made it, before going to the garrison (the owner,
    /// 2026-11-22). What a soldier holds is their kit less these.
    #[serde(default)]
    pub kit_due: Vec<Cargo>,
    /// A sword beside the bow: bowmen take one, no shield, as their
    /// garrison or a store has them (`issue_swords`; since 2026-11-26,
    /// the owner: to hold and fight the dead that climb up to them, or come
    /// within reach - `bow_sword`).
    pub sword: bool,
    /// One of the militia with a wooden shield (`WOOD_SHIELD_WOUNDS`).
    #[serde(default)]
    pub shield: bool,
    /// Up on a wall (`sim::walkway`): where on it.
    pub up: Option<Up>,
    /// This tick, back to their place in the line from more than STRAGGLE
    /// off it: CATCH_UP faster (`Soldier::pace`; set by `to_place`).
    #[serde(skip)]
    pub hurry: bool,
    /// This tick, a blade after one of the dead (`part_blades`); and in a
    /// line on HOLD, shield to shield (HOLD_GUARD). Both set by `fight`.
    #[serde(skip)]
    pub loose: bool,
    #[serde(skip)]
    pub braced: bool,
    /// Struck: shown till this tick (HURT_TICKS).
    #[serde(skip)]
    pub hurt: u64,
    /// What they are doing for their company's camp (`sim::camp`), ticks
    /// left at it, and the firewood they carry.
    pub work: Option<Work>,
    pub timer: u16,
    pub wood: u8,
    /// Till this tick no new way round is looked for (`go_to`): the last
    /// search found none.
    #[serde(skip)]
    pub lost: u64,
    /// The day they were born and the day they will die, kept for when
    /// they are dismissed and live as villagers again.
    pub born: i32,
    pub dies: i32,
    /// Days of drill at a training ground (`Game::train`), or its worth in
    /// fighting (`Soldier::train_for`, FIGHT_WITHIN), up to TRAIN_DAYS.
    #[serde(default)]
    pub trained: f32,
    /// The day they last had ale (`had_ale`).
    #[serde(default)]
    pub ale_day: Option<u32>,
    /// A raider's horse had its hay today (else it goes at a soldier's
    /// pace), and wears horse armour (BARDING_WOUNDS).
    #[serde(default = "fed")]
    pub horse_fed: bool,
    #[serde(default)]
    pub barding: bool,
    /// The dead this raider has struck on their company's charge under way
    /// (`Company::pass`): each once a pass.
    #[serde(default)]
    pub rode: Vec<u32>,
    #[serde(default)]
    pub pass: u32,
    /// This tick, at the gallop with their company's charge (`speed`).
    #[serde(skip)]
    pub gallop: bool,
}

fn fed() -> bool {
    true
}

impl Soldier {
    pub(super) fn fresh(id: u32, x: f32, y: f32, garrison: u16, arm: Arm, company: u32) -> Soldier {
        let arrows = 0;
        Soldier {
            id,
            x,
            y,
            garrison,
            arm,
            arrows,
            iron_arrows: 0,
            hunger: 0,
            wounds: 0,
            duty: Duty::ToGarrison,
            path: Vec::new(),
            next: 0,
            drilling: false,
            look: (x, y + 1.0),
            company,
            cool: 0,
            fought: u16::MAX,
            store: NONE,
            armour: 0,
            recruit: true,
            kit_due: Vec::new(),
            sword: false,
            shield: false,
            up: None,
            hurry: false,
            loose: false,
            braced: false,
            hurt: 0,
            work: None,
            timer: 0,
            wood: 0,
            lost: 0,
            born: 0,
            dies: i32::MAX,
            trained: 0.0,
            ale_day: None,
            horse_fed: true,
            barding: false,
            rode: Vec::new(),
            pass: 0,
            gallop: false,
        }
    }

    /// Ale in the past ALE_DAYS days.
    pub fn had_ale(&self, day: u32) -> bool {
        self.ale_day.is_some_and(|d| d <= day && day - d <= ALE_DAYS)
    }

    /// The blows it takes to fell this soldier: more in armour.
    pub fn toughness(&self) -> u8 {
        SOLDIER_WOUNDS
            + if self.shield { WOOD_SHIELD_WOUNDS } else { 0 }
            + if self.barding { BARDING_WOUNDS } else { 0 }
            + match self.armour {
                1 => LEATHER_WOUNDS,
                2 => IRON_WOUNDS,
                _ => 0,
            }
    }

    /// What their training adds to the harm they do and to the blows it
    /// takes to fell them: TRAIN_MOST after TRAIN_DAYS of drill, and in
    /// step before (the owner, 2026-11-27: "if 10% training then 5% more").
    pub fn drill(&self) -> f32 {
        TRAIN_MOST * (self.trained / TRAIN_DAYS).min(1.0)
    }

    /// Trained all there is to train.
    pub fn trained_up(&self) -> bool {
        self.trained >= TRAIN_DAYS
    }

    /// `ticks` of drill's worth of training (`Game::drill_tick` a tick):
    /// a fight's, or a kill's (FIGHT_WITHIN, KILL_TRAIN_TICKS).
    pub fn train_for(&mut self, ticks: f32, drill_tick: f32) {
        self.trained = (self.trained + ticks * drill_tick).min(TRAIN_DAYS);
    }

    /// How far they go in a tick: a raider on a fed horse faster, at the
    /// gallop on a charge faster still.
    pub fn speed(&self) -> f32 {
        match (self.arm.mounted() && self.horse_fed, self.gallop) {
            (true, true) => SOLDIER_SPEED * CHARGE_PACE,
            (true, false) => SOLDIER_SPEED * RIDE_PACE,
            _ => SOLDIER_SPEED,
        }
    }

    /// How far they step this tick: their speed, CATCH_UP of it while
    /// hurrying back to their place (the owner, 2026-11-26).
    pub fn pace(&self) -> f32 {
        if self.hurry { self.speed() * CATCH_UP } else { self.speed() }
    }

    /// Is the soldier out where they can be seen?
    pub fn visible(&self) -> bool {
        !matches!(self.duty, Duty::Garrison | Duty::Asleep) || self.drilling
    }
}

/// The kit each recruit is issued.
pub fn kit(arm: Arm) -> &'static [(Cargo, u32)] {
    match arm {
        // (And a quiver of arrows, of either kind: `Game::fill_quiver`.)
        Arm::Bow => &[(Cargo::Bows, 1)],
        Arm::Sword => &[(Cargo::Swords, 1), (Cargo::Shields, 1)],
        // (Leather armour too, if there is any: `kit_from`. The shield, needed
        // since 2026-11-30 - the owner's - is kept as `Soldier::shield`.)
        Arm::Militia => &[(Cargo::WoodSpears, 1), (Cargo::WoodShields, 1)],
        // (And a horse at the garrison, and a sheaf of arrows: `enlist`.)
        Arm::Raider => &[(Cargo::Swords, 1), (Cargo::Shields, 1), (Cargo::Bows, 1)],
    }
}

/// What of a store's goods would better this soldier's kit, `has` saying
/// how many of each it has to give: armour for one with none - a bowman
/// leather if there is any, the rest iron - and iron for the leather of a
/// swordsman; a bowman's sword; and iron-headed
/// arrows for the wooden ones in a quiver, by the sheaf.
fn kit_from(s: &Soldier, has: impl Fn(Cargo) -> u32) -> Vec<(Cargo, u32)> {
    let mut takes = Vec::new();
    let armour = if s.arm.bow() { [(Cargo::LeatherArmour, 1), (Cargo::Mail, 2)] } else { [(Cargo::Mail, 2), (Cargo::LeatherArmour, 1)] };
    // (The militia wear leather only.)
    let wears = |c: Cargo| s.arm != Arm::Militia || c == Cargo::LeatherArmour;
    if let Some((c, _)) = armour.into_iter().find(|&(c, worn)| wears(c) && has(c) > 0 && (s.armour == 0 || !s.arm.bow() && worn > s.armour)) {
        takes.push((c, 1));
    }
    if s.arm == Arm::Bow && !s.sword && has(Cargo::Swords) > 0 {
        takes.push((Cargo::Swords, 1));
    }
    // (Horse armour for a raider's horse, when there is some.)
    if s.arm.mounted() && !s.barding && has(Cargo::HorseArmour) > 0 {
        takes.push((Cargo::HorseArmour, 1));
    }
    let wooden = if s.arm.bow() { (s.arrows.saturating_sub(s.iron_arrows) as u32 / ARROW_SHEAF).min(has(Cargo::Arrows)) } else { 0 };
    if wooden > 0 {
        takes.push((Cargo::Arrows, wooden));
    }
    takes
}

/// Garrisons, of every kind.
pub fn is_garrison(kind: Kind) -> bool {
    matches!(kind, Kind::Garrison | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar)
}

/// Where companies and crews are raised: the garrisons, and the town hall
/// (the militia: the owner, 2026-12-04; and bowmen, 2026-12-07).
pub fn raises(kind: Kind) -> bool {
    is_garrison(kind) || kind == Kind::TownHall
}

/// What a building raises, each company of the arm it is hired as.
pub fn arms_of(b: &Building) -> &'static [Arm] {
    match b.kind() {
        Kind::Garrison => &[Arm::Sword, Arm::Bow, Arm::Raider],
        Kind::TownHall => &[Arm::Militia, Arm::Bow],
        _ => &[Arm::Bow],
    }
}

/// How many soldiers a garrison holds: a tower its own crew of TOWER_ARCHERS
/// bowmen, a ballista its crew of BALLISTA_CREW.
pub fn holds(b: &Building) -> u32 {
    match b.kind() {
        Kind::Tower => TOWER_ARCHERS as u32,
        Kind::Ballista => BALLISTA_CREW as u32,
        Kind::CannonTower => CANNON_CREW as u32,
        Kind::MageTower => MAGE_CREW as u32,
        Kind::ThunderMortar => MORTAR_CREW as u32,
        _ => GARRISON_SIZE,
    }
}

/// A tower or a ballista: a crew of its own, never called out, keeps to it.
pub(super) fn crew_post(kind: Kind) -> bool {
    matches!(kind, Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar)
}

/// Where the bowmen on a tower stand, the first first: the platform's four
/// inner corners (all there were until 2026-11-25, four to a tower), then
/// the log bastions at its back corners, the boxes at either side and at
/// the back, and the middle - none by the door, the way up.
const TOWER_PLACES: [(f32, f32); TOWER_ARCHERS] = [
    (-4.0, -4.0),
    (4.0, -4.0),
    (-4.0, 4.0),
    (4.0, 4.0),
    (-11.5, -11.5),
    (11.5, -11.5),
    (-12.5, 0.0),
    (12.5, 0.0),
    (0.0, -12.5),
    (0.0, 0.0),
];
/// When in every SHOOT_TICKS each place on a tower looses, in tenths of it:
/// ten up, an arrow every tenth - a stream, not a volley (the owner,
/// 2026-11-29) - and with fewer up, theirs still spread over the time.
const TOWER_BEAT: [u64; TOWER_ARCHERS] = [0, 5, 2, 7, 1, 6, 3, 8, 4, 9];
/// Where a ballista's crew stand: either side of the stock, behind the bow.
const BALLISTA_PLACES: [(f32, f32); BALLISTA_CREW] = [(-3.0, -2.5), (3.0, -2.5)];
/// A cannon's crew: two at its breech, two at its muzzle, either side.
const CANNON_PLACES: [(f32, f32); CANNON_CREW] = [(-3.5, -3.0), (3.5, -3.0), (-4.0, 3.5), (4.0, 3.5)];
/// A mage tower's mage: before the crystal, toward the door.
const MAGE_PLACES: [(f32, f32); MAGE_CREW] = [(0.0, 3.0)];
/// A thunder mortar's crew: round the mortar, three a side.
const MORTAR_PLACES: [(f32, f32); MORTAR_CREW] = [(-6.0, -4.0), (-7.0, 0.0), (-6.0, 4.0), (6.0, -4.0), (7.0, 0.0), (6.0, 4.0)];

/// Where the crew of a machine stands (`Kind::gun`), in its own terms.
fn gun_places(kind: Kind) -> &'static [(f32, f32)] {
    match kind {
        Kind::CannonTower => &CANNON_PLACES,
        Kind::MageTower => &MAGE_PLACES,
        Kind::ThunderMortar => &MORTAR_PLACES,
        _ => &BALLISTA_PLACES,
    }
}

impl Game {
    /// The company with this id.
    /// Is company `id` a tower's or a ballista's own crew?
    pub fn is_crew(&self, id: u32) -> bool {
        self.company(id).and_then(|c| self.buildings.get(c.home as usize)?.as_ref()).is_some_and(|b| crew_post(b.kind()))
    }

    /// Has tower `t` a crew of its own?
    pub fn crewed(&self, t: u16) -> bool {
        self.companies.iter().any(|c| c.home == t && !c.members.is_empty())
    }

    pub fn company(&self, id: u32) -> Option<&Company> {
        self.companies.iter().find(|c| c.id == id)
    }

    fn company_at(&self, id: u32) -> Option<usize> {
        self.companies.iter().position(|c| c.id == id)
    }

    /// Where a garrison's new companies meet: its rally point, else the
    /// spawn point, else out in front of its door.
    pub fn rally_of(&self, g: u16) -> Option<(f32, f32)> {
        let b = self.buildings.get(g as usize)?.as_ref()?;
        if let Some(at) = b.rally.or(self.spawn_point) {
            return Some(at);
        }
        let out = b.pose.world(0.0, b.kind().front() + 20.0);
        Some(if self.standable(out).is_ok() { out } else { b.door_px() })
    }

    /// Recruits a garrison's companies still wait for.
    pub fn to_raise(&self, g: u16) -> u32 {
        self.companies.iter().filter(|c| c.home == g && c.short()).map(|c| (c.size as usize).saturating_sub(c.members.len()) as u32).sum()
    }

    /// How many more a garrison has room to raise: as many as it houses,
    /// less its soldiers and the recruits its companies still wait for.
    pub fn room_in(&self, g: u16) -> u32 {
        let Some(b) = self.buildings.get(g as usize).and_then(|b| b.as_ref()).filter(|b| raises(b.kind())) else { return 0 };
        holds(b).saturating_sub(b.residents as u32 + self.to_raise(g))
    }

    /// Raises a company of `size` in garrison `g`. Its recruits come as the
    /// villagers can be spared (`recruit`) and meet at the garrison's rally
    /// point, to stand there on guard.
    pub(super) fn hire(&mut self, g: u16, size: u8, arm: Arm) -> Result<u32, &'static str> {
        let b = self.buildings.get(g as usize).and_then(|b| b.as_ref()).filter(|b| raises(b.kind())).ok_or("THAT IS NOT A GARRISON")?;
        if !b.built {
            return Err("THE GARRISON IS NOT BUILT YET");
        }
        // (Of an arm raised there, whatever is asked.)
        let tower = crew_post(b.kind());
        let arms = arms_of(b);
        let arm = if arms.contains(&arm) { arm } else { arms[0] };
        // (A company up to GARRISON_SIZE, however many the garrison has out
        // already - the owner, 2026-11-24; a tower's or a ballista's crew
        // no more than it holds.)
        let size = if tower { (size as u32).min(self.room_in(g)) } else { (size as u32).min(GARRISON_SIZE) };
        if size == 0 {
            return Err("THE GARRISON IS FULL");
        }
        let post = self.rally_of(g).ok_or("THAT IS NOT A GARRISON")?;
        self.numbers[arm as usize] += 1;
        self.next_company += 1;
        let (id, number) = (self.next_company, self.numbers[arm as usize]);
        self.companies.push(Company::new(id, number, g, arm, size as u8, post));
        let k = self.companies.len() - 1;
        if tower {
            // A tower's or a ballista's crew is never called out: it goes to its post.
            (self.companies[k].out, self.companies[k].formed) = (false, false);
        } else {
            self.call_out_to(k, post);
        }
        // (Instant garrison, a debug tool: it stands at once - `debug.rs`.)
        if self.debug.instant_garrison {
            self.fill_now(k);
        }
        Ok(id)
    }

    /// Is company `k` out, half of it at least within a fight's reach of their
    /// places (not still on their way from the garrison)?
    fn gathered(&self, k: usize) -> bool {
        let c = &self.companies[k];
        let near = c.members.iter().enumerate().filter(|&(place, id)| {
            let at = self.place_in(k, place);
            self.soldiers.iter().any(|s| s.id == *id && (s.x - at.0).hypot(s.y - at.1) < ENGAGE_RANGE)
        });
        c.formed && near.count() * 2 >= c.members.len()
    }

    /// Company `k`, at home, is called out to meet at `at`, facing away from
    /// its garrison.
    fn call_out_to(&mut self, k: usize, at: (f32, f32)) {
        let door = self.buildings.get(self.companies[k].home as usize).and_then(|b| b.as_ref()).map_or(at, |b| b.door_px());
        let (dx, dy) = (at.0 - door.0, at.1 - door.1);
        let d = dx.hypot(dy);
        let c = &mut self.companies[k];
        if d > 1.0 {
            c.facing = (dx / d, dy / d);
        }
        (c.formed, c.anchor, c.post, c.field) = (true, at, at, None);
    }

    /// Puts a soldier on company `k`'s roll: the front line first, then the
    /// bowmen, each in the order they joined.
    pub(super) fn enrol(&mut self, k: usize, id: u32) {
        self.companies[k].members.push(id);
        let front = |game: &Game, id: u32| game.soldiers.iter().find(|s| s.id == id).is_some_and(|s| s.arm.front());
        let mut members = std::mem::take(&mut self.companies[k].members);
        members.sort_by_key(|&m| !front(self, m));
        self.companies[k].members = members;
    }

    /// Every LEVY_TICKS each garrison with a company short of recruits - a
    /// new one, or one that has lost soldiers (the owner, 2026-11-24: a
    /// replacement joins when one dies) - enlists as many grown villagers
    /// as it is short, at once, while their kit lies somewhere in the town
    /// not already claimed by another recruit (`kit_sources`), and its own
    /// store has their arrows. Those who can be spared go first - the
    /// jobless - then those in the trades last in the work order; whatever
    /// they were doing is dropped. A recruit fetches the kit piece by piece
    /// (`fetch_kit`: the garrison's own first, then an armory's), then walks
    /// to the garrison for arrows and armour, and on to the company. (A
    /// tower's or a ballista's crew no more than it holds.)
    pub(super) fn recruit(&mut self) {
        for g in 0..self.buildings.len() {
            while self.enlist(g) {}
        }
    }

    /// One recruit for garrison `g`, if one is wanted and can come.
    fn enlist(&mut self, g: usize) -> bool {
        let day = self.clock.day();
        {
            let Some(b) = self.buildings[g].as_ref().filter(|b| b.built && raises(b.kind())) else { return false };
            if crew_post(b.kind()) && b.residents as u32 >= holds(b) {
                return false;
            }
            // The first of its companies short of soldiers whose kit is
            // there, of its arm. (One waiting for its kit holds no other
            // back - 2026-11-27: only the first short one was looked at,
            // and swordsmen with no sword kept the bowmen from being raised.)
            // (A ballista's crew works the machine: no kit, no quiver.)
            // (Nor a cannon tower's.)
            let ballista = b.kind().gun();
            let stocked = |arm: Arm| {
                let gear: &[(Cargo, u32)] = if ballista { &[] } else { kit(arm) };
                !gear.iter().any(|&(c, n)| self.kit_to_hand(c, g as u16) < n)
            };
            // (No bow in store: a villager with their own will do.)
            // (The hall keeps nothing: its bowmen's arrows are in the town's
            // stores, where they fill their quivers once out - `quiver_store`.)
            let hall = self.hall == Some(g as u16);
            let arrows = |c: Cargo| if hall { self.kit_sources(c, g as u16).filter(|&(i, _)| self.keeps_stock(i)).map(|(_, n)| n).sum() } else { b.goods[c as usize] };
            // (A raider needs a horse there, and a sheaf of arrows.)
            let kitted = |arm: Arm| {
                let quiver = ballista || Cargo::QUIVER.iter().map(|&c| arrows(c)).sum::<u32>() * ARROW_SHEAF >= arm.quiver();
                let horse = !arm.mounted() || b.horses > 0;
                quiver && horse && (stocked(arm) || arm.bow() && self.recruit_from(day, true, true).is_some())
            };
            let Some(k) = self.companies.iter().position(|c| c.home == g as u16 && c.short() && kitted(c.arm)) else { return false };
            let arm = self.companies[k].arm;
            let gear: &[(Cargo, u32)] = if ballista { &[] } else { kit(arm) };
            let bowman = arm.bow() && !ballista;
            let Some(i) = self.recruit_from(day, bowman, bowman && !stocked(arm)) else { return false };
            let n = self.npcs.swap_remove(i);
            self.release(&n);
            // Their own bow is a bowman's kit (the owner, 2026-12-03; gone
            // with them before); any other hands it in. Their few arrows go
            // to the garrison, where a bowman's quiver is filled.
            let own_bow = n.bow && bowman;
            if n.bow && !bowman {
                self.put_whole(g as u16, Cargo::Bows, 1);
            }
            self.put_arrows(g as u16, n.iron_arrows, n.arrows - n.iron_arrows);
            let company = self.companies[k].id;
            let mut s = Soldier::fresh(n.id, n.x, n.y, g as u16, arm, company);
            (s.born, s.dies) = (n.born, n.dies);
            s.kit_due = gear.iter().filter(|&&(c, _)| !(own_bow && c == Cargo::Bows)).flat_map(|&(c, n)| std::iter::repeat_n(c, n as usize)).collect();
            // (Found at the levy just now, so a source is there.)
            self.fetch_kit(&mut s);
            if let Some(b) = self.buildings[g].as_mut() {
                b.residents += 1;
                // (Their horse, waiting at the garrison: theirs now.)
                if arm.mounted() {
                    b.horses -= 1;
                }
            }
            self.soldiers.push(s);
            self.enlisted += 1;
            self.enrol(k, n.id);
            let c = &mut self.companies[k];
            c.filling = c.short();
        }
        true
    }

    /// The villager a garrison takes next, if any may go: one who can be
    /// spared - without work, or a logistics center's temp - first, then
    /// anyone grown, those in the trades last in the work order first (at a
    /// workplace put first, last of all). Never a guard of the hall. Of those
    /// alike, for a bowman (`bow`) one with a bow of their own, else one
    /// without; with `must`, only those with one.
    fn recruit_from(&self, day: u32, bow: bool, must: bool) -> Option<usize> {
        let grown = |n: &npc::Npc| !n.guest && n.adult(day) && !n.on_the_way() && self.hall != Some(n.job) && (n.bow || !must);
        let spare = |n: &npc::Npc| match self.kind_of(n.job) {
            _ if n.temp => usize::MAX,
            None => usize::MAX,
            // (A workplace put first is spared last.)
            Some(_) if self.buildings[n.job as usize].as_ref().is_some_and(|b| b.first) => 0,
            Some(kind) => self.order.iter().position(|&k| k == kind).unwrap_or(0),
        };
        (0..self.npcs.len()).filter(|&i| grown(&self.npcs[i])).map(|i| (spare(&self.npcs[i]), self.npcs[i].bow == bow, self.npcs[i].id, i)).max().map(|(.., i)| i)
    }

    /// Where a recruit of garrison `g` can take a piece of kit, and how
    /// much lies there: any store but another garrison's, or the shelf of
    /// the weaponsmith or arrowsmith that made it (the owner, 2026-11-22).
    pub(super) fn kit_sources(&self, c: Cargo, g: u16) -> impl Iterator<Item = (u16, u32)> + '_ {
        self.buildings.iter().enumerate().filter_map(move |(i, b)| {
            let (b, i) = (b.as_ref()?, i as u16);
            let have = if self.keeps_stock(i) && (!is_garrison(b.kind()) || i == g) {
                b.goods[c as usize]
            } else if b.built && matches!(b.kind(), Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright) && npc::output_of(b) == Some(c) {
                b.stored as u32
            } else {
                0
            };
            (have > 0).then_some((i, have))
        })
    }

    /// How much of a piece of kit garrison `g`'s recruits can still have:
    /// what lies anywhere they fetch it from (`kit_sources`), less what
    /// recruits on their way have claimed. (The hire panel and the war map
    /// counted only the garrison's own store till 2026-12-05, and showed
    /// red beside a full armory.)
    pub fn kit_to_hand(&self, c: Cargo, g: u16) -> u32 {
        self.kit_sources(c, g).map(|(_, have)| have).sum::<u32>().saturating_sub(self.kit_claimed(c))
    }

    /// How much of a good recruits on their way have yet to fetch.
    pub(super) fn kit_claimed(&self, c: Cargo) -> u32 {
        self.soldiers.iter().map(|s| s.kit_due.iter().filter(|&&k| k == c).count() as u32).sum()
    }

    /// Sends a recruit to the nearest place with the next piece of kit due;
    /// with none due, to the garrison. False when none is to be had: they
    /// give up (`give_up`).
    fn fetch_kit(&mut self, s: &mut Soldier) -> bool {
        let Some(&c) = s.kit_due.first() else {
            let g = s.garrison;
            self.route_soldier(s, g);
            return true;
        };
        let near = |b: u16| self.buildings[b as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - s.x).hypot(b.pose.y - s.y));
        // (The garrison's own store first, then an armory's - an arrow
        // supply's - then the nearest anywhere else: the owner, 2026-11-24.)
        let rank = |b: u16| match self.buildings[b as usize].as_ref().map(|b| b.kind()) {
            _ if b == s.garrison => 0,
            Some(Kind::Armory | Kind::ArrowSupply) => 1,
            _ => 2,
        };
        let Some(at) = self.kit_sources(c, s.garrison).map(|(i, _)| i).min_by(|&a, &b| rank(a).cmp(&rank(b)).then(near(a).total_cmp(&near(b)))) else { return false };
        let Some(door) = self.buildings[at as usize].as_ref().map(|b| b.door_px()) else { return false };
        let mut path = std::mem::take(&mut s.path);
        // (Beyond its field by way of the hall, never over a mountain; only
        // with no way at all straight there.)
        if !self.route_to(at, (s.x, s.y), door, s.id, &mut path) {
            path.push(door);
        }
        (s.path, s.next, s.duty, s.store) = (path, 0, Duty::ToKit, at);
        true
    }

    /// Takes one of a good for a recruit's kit at building `at`: from a
    /// store's stock, or a smith's shelf.
    pub(super) fn take_kit(&mut self, at: u16, c: Cargo) -> bool {
        let got = if self.keeps_stock(at) {
            self.take(at, c, 1) == 1
        } else {
            match self.buildings.get_mut(at as usize).and_then(|b| b.as_mut()).filter(|b| npc::output_of(b) == Some(c) && b.stored > 0) {
                Some(b) => {
                    b.stored -= 1;
                    true
                }
                None => false,
            }
        };
        if got {
            self.tally(c, 0, 1);
        }
        got
    }

    /// A recruit who can find no more of their kit gives up: out of the
    /// company, whose place opens again, and home to the garrison to hand
    /// in what they fetched and be a villager again (`dismiss`).
    fn give_up(&mut self, s: &mut Soldier) {
        if let Some(c) = self.companies.iter_mut().find(|c| c.id == s.company) {
            c.members.retain(|&m| m != s.id);
            c.filling = true;
        }
        s.company = NO_COMPANY;
        let g = s.garrison;
        self.route_soldier(s, g);
    }

    /// Grown villagers who could be spared for a company: those without work
    /// (a logistics center's temps among them).
    pub fn reserves(&self) -> usize {
        let day = self.clock.day();
        self.npcs.iter().filter(|n| !n.guest && n.adult(day) && !n.on_the_way() && (n.job == NONE || n.temp)).count()
    }

    /// A soldier at their garrison is let go: a villager again, at the age
    /// they were, coming out of its door; their kit goes back into its
    /// store - but a bowman keeps the bow and a villager's few arrows, the
    /// iron-headed first (the owner, 2026-12-03).
    fn dismiss(&mut self, i: usize) {
        let gun = self.kind_of(self.soldiers[i].garrison).is_some_and(|k| k.gun());
        self.let_go(i, gun);
    }

    /// `dismiss`, `gun` for a machine's crew. With their garrison gone: where
    /// they stand, their kit into the town's stores.
    fn let_go(&mut self, i: usize, gun: bool) {
        let s = self.soldiers.swap_remove(i);
        self.discharge(&s);
        let g = s.garrison;
        let door = self.buildings.get(g as usize).and_then(|b| b.as_ref()).map(|b| b.door_px());
        // All their gear is handed in (owner, 2026-11-21): the kit, a
        // bowman's sword if issued one, the armour worn, and the arrows left
        // in the quiver, by the sheaf.
        // (Less what a recruit had still to fetch.)
        // (A wooden shield by `shield`: a militiaman of a save from before
        // 2026-11-30 may have none.)
        // (A raider's bow is handed in too: only a bowman keeps theirs.)
        let mut gear: Vec<(Cargo, u32)> = kit(s.arm).iter().copied().filter(|&(c, _)| !s.kit_due.contains(&c) && c != Cargo::WoodShields && !(c == Cargo::Bows && s.arm.bow())).collect();
        if s.arm == Arm::Bow && s.sword {
            gear.push((Cargo::Swords, 1));
        }
        if s.barding {
            gear.push((Cargo::HorseArmour, 1));
        }
        if s.shield {
            gear.push((Cargo::WoodShields, 1));
        }
        match s.armour {
            1 => gear.push((Cargo::LeatherArmour, 1)),
            2 => gear.push((Cargo::Mail, 1)),
            _ => {}
        }
        // (A gun's crew has no bow.)
        let bow = s.arm.bow() && !s.kit_due.contains(&Cargo::Bows) && !gun;
        let wooden = s.arrows.saturating_sub(s.iron_arrows);
        let iron_kept = if bow { s.iron_arrows.min(VILLAGER_ARROWS) } else { 0 };
        let wood_kept = if bow { wooden.min(VILLAGER_ARROWS - iron_kept) } else { 0 };
        let (iron, wood) = (s.iron_arrows - iron_kept, wooden - wood_kept);
        let sheaf = ARROW_SHEAF as u8;
        gear.push((Cargo::Arrows, (iron / sheaf) as u32));
        gear.push((Cargo::WoodArrows, (wood / sheaf) as u32));
        for (c, n) in gear.into_iter().filter(|&(_, n)| n > 0) {
            if door.is_some() {
                self.hand_in(g, c, n);
            } else {
                self.put_whole(self.hall.unwrap_or(NONE), c, n);
            }
        }
        if door.is_some() {
            self.put_arrows(g, iron % sheaf, wood % sheaf);
        }
        // A raider's horse is kept at the garrison for the next; with the
        // garrison gone, at the nearest horse farm (`stable_horse`).
        if s.arm.mounted() {
            match self.buildings.get_mut(g as usize).and_then(|b| b.as_mut()) {
                Some(b) => b.horses = b.horses.saturating_add(1),
                None => self.stable_horse((s.x, s.y)),
            }
        }
        let (x, y) = door.unwrap_or((s.x, s.y));
        let mut n = npc::Npc::new(s.id, x, y, s.born, s.dies);
        (n.at, n.bow, n.arrows, n.iron_arrows) = (if door.is_some() { g } else { NONE }, bow, iron_kept + wood_kept, iron_kept);
        self.npcs.push(n);
    }

    /// A disbanded soldier's gear put away: into their garrison's store;
    /// what it has no room for into the nearest armory (arrows the nearest
    /// arrow supply) with room; and what none has room for into the
    /// garrison all the same, over its room - an accepted overflow (owner,
    /// 2026-11-21) rather than gear lost.
    fn hand_in(&mut self, g: u16, c: Cargo, n: u32) {
        let mut left = n - self.put(g, c, n);
        if left > 0 {
            let at = self.buildings[g as usize].as_ref().map_or((0.0, 0.0), |b| (b.pose.x, b.pose.y));
            let mut armories: Vec<(f32, u16)> = (0..self.buildings.len())
                .filter_map(|i| self.buildings[i].as_ref().filter(|b| b.built && matches!(b.kind(), Kind::Armory | Kind::ArrowSupply)).map(|b| ((b.pose.x - at.0).hypot(b.pose.y - at.1), i as u16)))
                .collect();
            armories.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, a) in armories {
                left -= self.put(a, c, left);
                if left == 0 {
                    break;
                }
            }
        }
        if left > 0
            && let Some(b) = self.buildings[g as usize].as_mut()
        {
            b.goods[c as usize] += left;
            *self.stock_mut(c) += left;
        }
    }

    /// Sets the soldier walking to their garrison's door.
    fn route_soldier(&mut self, s: &mut Soldier, g: u16) {
        let Some(Some(b)) = self.buildings.get(g as usize) else { return };
        let door = b.door_px();
        let mut path = std::mem::take(&mut s.path);
        // (Beyond its field - a company let go far out - by way of the hall:
        // straight home went over mountains, seen by the owner 2026-12-01.
        // Only with no way at all straight there.)
        if !self.route_to(g, (s.x, s.y), door, s.id, &mut path) {
            path.push(door);
        }
        (s.path, s.next, s.duty) = (path, 0, Duty::ToGarrison);
    }

    /// Out of their garrison's front door and on the way to `t`: a training
    /// ground (`Duty::Train`) or an alehouse (`Duty::Ale`) - false, staying
    /// in, with no way there.
    fn set_out(&mut self, s: &mut Soldier, t: u16, duty: Duty) -> bool {
        let door = |i: u16| self.buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| b.door_px());
        let (Some(from), Some(to)) = (door(s.garrison), door(t)) else { return false };
        let mut path = Vec::new();
        if !self.fields.get(t as usize).and_then(|f| f.as_ref()).is_some_and(|f| self.nav.route(f, from, to, false, s.id, STRAY, &mut path)) {
            return false;
        }
        (s.x, s.y, s.path, s.next, s.duty, s.store, s.drilling) = (from.0, from.1, path, 0, duty, t, false);
        true
    }

    /// Each garrison's training ground: the nearest built
    /// one within TRAIN_WALK_SECS' walk of its door, along the way there
    /// (`Game::walk_secs`, as an inn's walk), else NONE - by building index.
    /// (Towers' and ballistas' crews stay at their posts.)
    pub(super) fn find_grounds(&mut self) {
        let grounds: Vec<(u16, f32, f32)> = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| b.built && b.kind() == Kind::TrainingGround).map(|b| (i as u16, b.pose.x, b.pose.y))).collect();
        let furthest = TRAIN_WALK_SECS * TICKS_PER_SEC as f32 * NPC_SPEED * ROAD_PACE;
        let mut of = vec![NONE; self.buildings.len()];
        for (g, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| !grounds.is_empty() && b.built && b.kind() == Kind::Garrison) else { continue };
            let door = b.door_px();
            let near = grounds.iter().filter(|t| (t.1 - door.0).hypot(t.2 - door.1) <= furthest).filter_map(|t| self.walk_secs(door, t.0).filter(|&s| s <= TRAIN_WALK_SECS).map(|s| (s, t.0)));
            of[g] = near.min_by(|a, b| a.0.total_cmp(&b.0)).map_or(NONE, |(_, t)| t);
        }
        self.ground_of = of;
    }

    /// Midnight: every soldier eats a meal from the stores nearest their
    /// garrison. Those with nothing to eat for STARVE_DAYS die.
    pub(super) fn keep_soldiers(&mut self) {
        self.issue_swords();
        let day = self.clock.day();
        let mut soldiers = std::mem::take(&mut self.soldiers);
        soldiers.retain_mut(|s| {
            // Out with their company at its post, they live on its camp's
            // kitchen tent: a meal and water a day, or they go hungry.
            let out = (s.duty != Duty::Garrison && self.company(s.company).is_some_and(|c| c.formed && c.out)).then_some(s.company);
            // Ale too, every ALE_DAYS: from the camp's kitchen, or the post
            // whose crew they are.
            if s.ale_day.is_none_or(|d| day >= d + ALE_DAYS) {
                let from = if let Some(company) = out { self.kitchen_of(company) } else { Some(s.garrison).filter(|&g| self.kind_of(g).is_some_and(crew_post)) };
                if from.is_some_and(|g| self.take(g, Cargo::Ale, 1) == 1) {
                    self.tally(Cargo::Ale, 0, 1);
                    s.ale_day = Some(day);
                }
            }
            // A raider's horse: RIDER_HAY of hay a day, from their camp's
            // kitchen tent, else the nearest store that has some.
            if s.arm.mounted() {
                let camp = out.and_then(|c| self.kitchen_of(c));
                s.horse_fed = camp.is_some_and(|c| self.take(c, Cargo::Hay, RIDER_HAY) == RIDER_HAY) || self.from_town(s.x, s.y, &[Cargo::Hay]).is_some();
                if s.horse_fed {
                    self.tally(Cargo::Hay, 0, RIDER_HAY);
                }
            }
            let meal = if let Some(company) = out {
                // A meal from the camp's kitchen, else from their own
                // garrison's store, which haulers keep stocked, else from
                // the nearest store in town that has one. (Fed only from the
                // kitchen and the garrison, companies starved beside full
                // stores: ten whose tent and stable the haulers left without
                // food while the town had 1,800.) No drink: since 2026-11-20
                // nobody needs water, the owner's. (Needed by soldiers alone,
                // it starved whole companies beside full kitchen tents.)
                let camp = self.kitchen_of(company);
                camp.and_then(|c| MEALS.into_iter().find(|&m| self.take(c, m, 1) == 1)).or_else(|| MEALS.into_iter().find(|&m| self.take(s.garrison, m, 1) == 1)).or_else(|| self.from_town(s.x, s.y, &MEALS))
            } else {
                // From the garrison's own store, which haulers keep stocked,
                // else from the nearest store in town that has a meal.
                let g = s.garrison;
                MEALS.into_iter().find(|&c| self.take(g, c, 1) == 1).or_else(|| self.from_town(s.x, s.y, &MEALS))
            };
            if let Some(m) = meal {
                self.tally(m, 0, 1);
                s.hunger = 0;
                // Fed, and resting - in the garrison, or asleep in camp - a
                // wound heals (since 2026-12-05: they only added up, and one
                // hit twice in spring fell to the next blow in autumn).
                if matches!(s.duty, Duty::Garrison | Duty::Asleep) {
                    s.wounds = s.wounds.saturating_sub(1);
                }
                return true;
            }
            s.hunger += 1;
            if s.hunger < STARVE_DAYS {
                return true;
            }
            self.starved += 1;
            self.soldiers_starved += 1;
            self.lay_out(s.x, s.y);
            self.lose(super::remember::Loss::Starved, s.x, s.y);
            self.discharge(s);
            false
        });
        self.soldiers = soldiers;
    }

    /// One of `goods` for a soldier their camp and garrison cannot feed:
    /// from the nearest store that has any, the first of them it has. None
    /// if no store has any.
    fn from_town(&mut self, x: f32, y: f32, goods: &[Cargo]) -> Option<Cargo> {
        // A store first; with none holding any, a market, then a house's pantry - soldiers
        // eat before households (the owner, 2026-11-21: in a long game a
        // town's 25 soldiers starved while its houses held 300 meals).
        let holds = |b: &Building| b.built && goods.iter().any(|&c| b.goods[c as usize] > 0);
        let nearest = |pick: &dyn Fn(&Building) -> bool| self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| holds(b) && pick(b)).map(|b| (i as u16, (b.pose.x - x).hypot(b.pose.y - y)))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((store, _)) = nearest(&|b| b.kind().is_store()) {
            return goods.iter().copied().find(|&c| self.take(store, c, 1) == 1);
        }
        // (A market's and a pantry's food is not in the town's stock: taken
        // straight from the stall or the house.)
        let (home, _) = nearest(&|b| b.kind() == Kind::Market).or_else(|| nearest(&|b| b.kind().is_home()))?;
        let b = self.buildings[home as usize].as_mut()?;
        let c = goods.iter().copied().find(|&c| b.goods[c as usize] > 0)?;
        b.goods[c as usize] -= 1;
        Some(c)
    }

    /// Bowmen are issued a sword each, as their garrison has them: a day at
    /// a time.
    fn issue_swords(&mut self) {
        for i in 0..self.soldiers.len() {
            let (g, wants) = (self.soldiers[i].garrison, self.soldiers[i].arm == Arm::Bow && !self.soldiers[i].sword );
            if wants && self.take(g, Cargo::Swords, 1) == 1 {
                self.tally(Cargo::Swords, 0, 1);
                self.soldiers[i].sword = true;
            }
        }
    }


    /// Every so often soldiers better their kit from what is close by
    /// (`kit_from`; owner, 2026-11-22): those in their garrison from its own
    /// store, at once; and anyone - at home, out with their company, a
    /// tower's or a ballista's crew - walks to the nearest of their garrison,
    /// an armory, an arrow supply and their camp's kitchen tent within
    /// KIT_REACH that has something better for them, and back to their
    /// place. Nobody sets off with the dead within GUARD_REACH, nor more for
    /// a store than it has gear for. (Those at drill go when it is over, and
    /// those up on a wall stay there.)
    fn better_kits(&mut self) {
        let depots: Vec<u16> = (0..self.buildings.len() as u16).filter(|&i| matches!(self.kind_of(i), Some(Kind::Armory | Kind::ArrowSupply))).collect();
        // (The hall keeps nothing: its militia's leather is in the yards.)
        let yards: Vec<u16> = (0..self.buildings.len() as u16).filter(|&i| matches!(self.kind_of(i), Some(Kind::StorageYard | Kind::Yard))).collect();
        let mut claimed: Vec<(u16, Cargo, u32)> = Vec::new();
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for s in soldiers.iter_mut().filter(|s| s.work.is_none() && s.up.is_none() && matches!(s.duty, Duty::Garrison | Duty::Line)) {
            let home = s.duty == Duty::Garrison;
            if home {
                self.better_kit(s, s.garrison);
            }
            let crew = self.kind_of(s.garrison).is_some_and(crew_post);
            if home && s.drilling && !crew || self.dead_near(s.x, s.y, GUARD_REACH) {
                continue;
            }
            // What store `i` has of a good, less what others are on their way for.
            let left = |i: u16, c: Cargo| {
                let held = self.buildings.get(i as usize).and_then(|b| b.as_ref()).filter(|b| b.built).map_or(0, |b| b.goods[c as usize]);
                held.saturating_sub(claimed.iter().filter(|&&(j, d, _)| (j, d) == (i, c)).map(|&(.., n)| n).sum())
            };
            let hall = self.hall == Some(s.garrison);
            let near = depots.iter().chain(yards.iter().filter(|_| hall)).copied().chain([s.garrison]).chain(self.kitchen_of(s.company)).filter_map(|i| {
                let door = self.buildings.get(i as usize)?.as_ref()?.door_px();
                let takes = kit_from(s, |c| left(i, c));
                let d = (door.0 - s.x).hypot(door.1 - s.y);
                (d < KIT_REACH && !takes.is_empty()).then_some((d, i, takes))
            });
            let Some((_, store, takes)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
            claimed.extend(takes.into_iter().map(|(c, n)| (store, c, n)));
            // (From inside: out of the garrison's door.)
            if home && let Some(door) = self.buildings.get(s.garrison as usize).and_then(|b| b.as_ref()).map(|b| b.door_px()) {
                (s.x, s.y, s.drilling) = (door.0, door.1, false);
            }
            self.to_store(s, store);
        }
        self.soldiers = soldiers;
    }

    /// The soldier betters their kit from `store` (`kit_from`), handing in
    /// what they change it for.
    fn better_kit(&mut self, s: &mut Soldier, store: u16) {
        let Some(b) = self.buildings.get(store as usize).and_then(|b| b.as_ref()).filter(|b| b.built) else { return };
        for (c, n) in kit_from(s, |c| b.goods[c as usize]) {
            let got = self.take(store, c, n);
            self.tally(c, 0, got);
            match c {
                _ if got == 0 => {}
                Cargo::Swords => s.sword = true,
                Cargo::WoodShields => s.shield = true,
                Cargo::HorseArmour => s.barding = true,
                Cargo::Arrows => {
                    s.iron_arrows += (got * ARROW_SHEAF) as u8;
                    self.hand_in(store, Cargo::WoodArrows, got);
                }
                _ => {
                    if s.armour == 1 {
                        self.hand_in(store, Cargo::LeatherArmour, 1);
                    }
                    s.armour = if c == Cargo::Mail { 2 } else { 1 };
                }
            }
        }
    }

    /// The soldier's place at the garrison is free again.
    fn discharge(&mut self, s: &Soldier) {
        if let Some(Some(b)) = self.buildings.get_mut(s.garrison as usize) {
            b.residents = b.residents.saturating_sub(1);
        }
    }

    /// A soldier cut down by the dead.
    pub(super) fn discharge_fallen(&mut self, s: &Soldier) {
        self.fallen += 1;
        self.leave_remains(s.x, s.y, false);
        self.lay_out(s.x, s.y);
        self.lose(super::remember::Loss::Fell, s.x, s.y);
        self.discharge(s);
    }

    /// Soldiers whose garrison (or tower, `gun` if a machine) has been pulled
    /// down are villagers again (the owner, 2026-12-04; gone with it before). A
    /// company raised there that still has soldiers from other garrisons
    /// keeps going, from the first one's garrison; else it is gone.
    pub(super) fn garrison_gone(&mut self, garrison: u16, gun: bool) {
        while let Some(i) = self.soldiers.iter().position(|s| s.garrison == garrison) {
            self.let_go(i, gun);
        }
        let mut k = 0;
        while k < self.companies.len() {
            if self.companies[k].home != garrison {
                k += 1;
                continue;
            }
            let soldiers = &self.soldiers;
            let c = &mut self.companies[k];
            c.members.retain(|id| soldiers.iter().any(|s| s.id == *id));
            match c.members.first().and_then(|id| soldiers.iter().find(|s| s.id == *id)) {
                Some(s) => {
                    (c.home, c.filling) = (s.garrison, false);
                    k += 1;
                }
                None => {
                    self.companies.remove(k);
                }
            }
        }
    }

    /// One tick for the military: companies called out or turning out
    /// against the dead, soldiers walking, drilling, standing in line and
    /// fighting, and the arrows in the air.
    /// A tick of drill as training: a day's drill, from waking to the
    /// evening, is a day of it.
    pub fn drill_tick(&self) -> f32 {
        let (wake, evening, _) = self.clock.schedule();
        1.0 / ((evening - wake).max(0.01) * DAY_TICKS as f32)
    }

    pub(super) fn step_soldiers(&mut self) {
        if self.clock.tick % RECRUIT_TICKS == 37 {
            self.better_kits();
        }
        if self.clock.tick % 100 == 71 {
            self.plan_camps();
            self.keep_camps();
        }
        self.step_companies();
        // (The supply carts standing by their companies, for their bowmen.)
        self.carts_parked = self.parked_carts();
        let t = self.clock.day_frac();
        let (wake, evening, bed) = self.clock.schedule();
        // No drill while the dead are near: those at drill run back in, to
        // come out of the front door with the rest.
        let (cx, cy) = self.centre();
        let safe = t >= wake && t < bed && !self.dead_near(cx, cy, THREAT_RADIUS);
        let (daytime, outing, today) = (safe && t < evening, safe && t >= evening, self.evening_day());
        // Each soldier's place at drill: by their order in their garrison, so
        // it stays theirs while others come and go.
        let mut order: Vec<(u16, u32, usize)> = self.soldiers.iter().enumerate().map(|(i, s)| (s.garrison, s.id, i)).collect();
        order.sort_unstable();
        let mut place = vec![0usize; self.soldiers.len()];
        let mut first = 0;
        for (k, w) in order.iter().enumerate() {
            if order[first].0 != w.0 {
                first = k;
            }
            place[w.2] = k - first;
        }
        // Each garrison's training ground, looked for every TRAIN_LOOK_TICKS;
        // each soldier's place on theirs, by the same order, and how many
        // are on each, or on the way there.
        if self.ground_of.len() != self.buildings.len() || self.clock.tick.is_multiple_of(TRAIN_LOOK_TICKS) {
            self.find_grounds();
        }
        let mut drill_order: Vec<(u16, u32, usize)> = self.soldiers.iter().enumerate().filter(|(_, s)| s.duty == Duty::Train).map(|(i, s)| (s.store, s.id, i)).collect();
        drill_order.sort_unstable();
        let mut drill_place = vec![0usize; self.soldiers.len()];
        let mut on_ground = vec![0usize; self.buildings.len()];
        let mut first = 0;
        for (k, w) in drill_order.iter().enumerate() {
            if drill_order[first].0 != w.0 {
                first = k;
            }
            drill_place[w.2] = k - first;
            if let Some(n) = on_ground.get_mut(w.0 as usize) {
                *n += 1;
            }
        }
        let drill_tick = self.drill_tick();
        let mut leaving = Vec::new();
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for (i, s) in soldiers.iter_mut().enumerate() {
            s.cool = s.cool.saturating_sub(1);
            s.fought = s.fought.saturating_add(1);
            // In a fight, or near one, they learn (FIGHT_WITHIN, NEAR_FIGHT) -
            // out, not indoors or asleep in a tent.
            if !s.trained_up() && s.visible() && (self.clock.tick + s.id as u64).is_multiple_of(FIGHT_LOOK) {
                let share = if s.fought < FIGHT_WITHIN {
                    1.0
                } else if self.dead_near(s.x, s.y, NEAR_FIGHT) {
                    NEAR_TRAIN
                } else {
                    0.0
                };
                s.train_for(share * FIGHT_LOOK as f32, drill_tick);
            }
            // Up on a wall and wanted elsewhere: down the stairs first.
            if s.up.is_some() {
                self.fall_off(s);
                if s.up.is_some() && !self.wanted_up(s) {
                    if !self.come_down(s) {
                        continue;
                    }
                    if s.duty == Duty::ToGarrison {
                        let g = s.garrison;
                        self.route_soldier(s, g);
                    } else if s.duty == Duty::ToKit && !self.fetch_kit(s) {
                        self.give_up(s);
                    }
                }
            }
            (s.hurry, s.loose, s.braced) = (false, false, false);
            match s.duty {
                Duty::ToGarrison => {
                    if walk(s, s.speed()) {
                        (s.duty, s.recruit) = (Duty::Garrison, false);
                        // (One who gave up is only handing in.)
                        if s.company != NO_COMPANY {
                            self.fill_quiver(s, s.garrison);
                            self.better_kit(s, s.garrison);
                        }
                    }
                }
                Duty::Garrison => {
                    let Some(Some(b)) = self.buildings.get(s.garrison as usize) else { continue };
                    let k = place[i];
                    let (pose, kind, inn) = (b.pose, b.kind(), b.inn);
                    // The drill yard is behind: out by the back door, to one's
                    // place; and back in the same way when drill is over.
                    let back = pose.world(0.0, -b.kind().front() - 1.0);
                    // (Nor while their company is out, nor when they are to
                    // be let go: in first, then out of the front door.)
                    let company = self.company(s.company);
                    if company.is_none() && !s.drilling {
                        leaving.push(s.id);
                        continue;
                    }
                    if crew_post(kind) && company.is_some() {
                        if kind.gun() {
                            self.work_ballista(s, pose, k);
                        } else {
                            self.man_tower(s, pose, k);
                        }
                        continue;
                    }
                    let called = company.is_none_or(|c| c.formed);
                    // By day, out of the front door to their training
                    // ground, while it has room and there is more to learn
                    // (those at drill in the yard stay there till evening).
                    let ground = self.ground_of.get(s.garrison as usize).copied().unwrap_or(NONE);
                    if daytime && !called && !s.drilling && !s.trained_up() && on_ground.get(ground as usize).is_some_and(|&n| n < TRAIN_PLACES) && self.set_out(s, ground, Duty::Train) {
                        on_ground[ground as usize] += 1;
                        continue;
                    }
                    // Of an evening, a third of them to the alehouse near by.
                    let turn = (s.id + today).is_multiple_of(3) && s.ale_day != Some(today);
                    let ale = self.buildings.get(inn as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.goods[Cargo::Ale as usize] > 0);
                    if outing && turn && ale && !called && !s.drilling && self.set_out(s, inn, Duty::Ale) {
                        s.timer = 0;
                        continue;
                    }
                    if daytime && k < DRILL_PLACES && !called && kind == Kind::Garrison {
                        if !s.drilling {
                            (s.x, s.y, s.drilling) = (back.0, back.1, true);
                        }
                        let (u, v) = (-14.0 + (k % 8) as f32 * 4.0, -15.0 - (k / 8) as f32 * 5.0);
                        stride(s, pose.world(u, v));
                        s.look = pose.world(u, -40.0);
                    } else if s.drilling {
                        if (back.0 - s.x).hypot(back.1 - s.y) < 1.0 {
                            s.drilling = false;
                        } else {
                            stride(s, back);
                        }
                    }
                }
                Duty::Train => {
                    let t = s.store;
                    let company = self.company(s.company);
                    // Called out: from here to the company.
                    if company.is_some_and(|c| c.formed) {
                        (s.duty, s.next, s.drilling) = (Duty::Line, 0, false);
                        s.path.clear();
                        continue;
                    }
                    // Evening, the dead near, trained up, the ground gone or
                    // out of their garrison's reach, or no company: home.
                    let k = drill_place[i];
                    let pose = self.buildings.get(t as usize).and_then(|b| b.as_ref()).filter(|b| b.built && b.kind() == Kind::TrainingGround).map(|b| b.pose);
                    let stays = daytime && company.is_some() && !s.trained_up() && k < TRAIN_PLACES && self.ground_of.get(s.garrison as usize) == Some(&t);
                    let Some(pose) = pose.filter(|_| stays) else {
                        s.drilling = false;
                        let g = s.garrison;
                        self.route_soldier(s, g);
                        continue;
                    };
                    if s.next < s.path.len() {
                        walk(s, s.speed());
                        continue;
                    }
                    // In through the gate to their place in the rows, and
                    // drill there, facing the pells: training.
                    let (u, v) = super::building::train_slot(k);
                    let at = pose.world(u, v);
                    (s.drilling, s.look) = (true, pose.world(u, PELLS_V));
                    if (at.0 - s.x).hypot(at.1 - s.y) < 0.5 {
                        s.trained = (s.trained + drill_tick).min(TRAIN_DAYS);
                    } else {
                        stride(s, at);
                    }
                }
                Duty::Ale => {
                    let inn = s.store;
                    let company = self.company(s.company);
                    // Called out: from here to the company.
                    if company.is_some_and(|c| c.formed) {
                        (s.duty, s.next) = (Duty::Line, 0);
                        s.path.clear();
                        continue;
                    }
                    let pose = self.buildings.get(inn as usize).and_then(|b| b.as_ref()).filter(|b| b.built && b.kind().is_inn()).map(|b| b.pose);
                    let Some(pose) = pose.filter(|_| outing && company.is_some()) else {
                        let g = s.garrison;
                        self.route_soldier(s, g);
                        continue;
                    };
                    if s.next < s.path.len() {
                        walk(s, s.speed());
                        continue;
                    }
                    // A mug, drunk at a table; then home. None left: home.
                    if s.timer == 0 && s.ale_day != Some(today) && self.take_here(inn, Cargo::Ale, 1) == 1 {
                        self.tally(Cargo::Ale, 0, 1);
                        (s.ale_day, s.timer) = (Some(today), SOLDIER_MUG);
                    }
                    s.timer = s.timer.saturating_sub(1);
                    if s.timer == 0 {
                        let g = s.garrison;
                        self.route_soldier(s, g);
                        continue;
                    }
                    let seats = pose.seats();
                    let ((u, v), (lu, lv)) = seats[s.id as usize % seats.len()];
                    stride(s, pose.world(u, v));
                    s.look = pose.world(lu, lv);
                }
                Duty::Line => self.fight(s),
                Duty::Asleep => {
                    if self.wakes(s) {
                        s.duty = Duty::Line;
                    }
                }
                // A recruit fetching their kit: at the door, one piece taken,
                // then on to the next place or the garrison; nothing there
                // (or the company disbanded), another place or give up.
                Duty::ToKit => {
                    if self.company(s.company).is_none() {
                        let g = s.garrison;
                        self.route_soldier(s, g);
                        continue;
                    }
                    let door = self.buildings.get(s.store as usize).and_then(|b| b.as_ref()).map(|b| b.door_px());
                    if let Some(door) = door.filter(|d| (d.0 - s.x).hypot(d.1 - s.y) >= 4.0) {
                        self.go_to(s, door);
                        continue;
                    }
                    if door.is_some() && self.take_kit(s.store, s.kit_due[0]) {
                        s.shield |= s.kit_due.remove(0) == Cargo::WoodShields;
                    }
                    if !self.fetch_kit(s) {
                        self.give_up(s);
                    }
                }
                Duty::Refill => {
                    let Some(door) = self.buildings.get(s.store as usize).and_then(|b| b.as_ref()).map(|b| b.door_px()) else {
                        s.duty = Duty::Line;
                        continue;
                    };
                    // (A ballista's crew has no quiver.)
                    let quiver = s.arm.bow() && !self.kind_of(s.garrison).is_some_and(|k| k.gun());
                    // There - or, gone for better kit and not for want of
                    // arrows, the dead come near; or, gone for arrows, one
                    // of the dead come into the way (`way_clear`, looked at
                    // every tenth tick, as in `fight`): back to their place.
                    let there = (door.0 - s.x).hypot(door.1 - s.y) < 4.0;
                    let empty = quiver && s.arrows == 0;
                    let blocked = || empty && (self.clock.tick + s.id as u64).is_multiple_of(10) && !self.way_clear((s.x, s.y), door);
                    if there || !empty && self.dead_near(s.x, s.y, GUARD_REACH) || blocked() {
                        let store = s.store;
                        if there && quiver {
                            self.quiver_from(s, |game, c, n| game.take(store, c, n));
                        }
                        if there {
                            self.better_kit(s, store);
                        }
                        (s.duty, s.next) = (Duty::Line, 0);
                        s.path.clear();
                    } else {
                        self.go_to(s, door);
                    }
                }
                // To the company's supply cart: there, the quiver filled from
                // it (iron-headed or wooden, whichever it carries); the cart
                // gone, or one of the dead come into the way, back to their
                // place.
                Duty::ToCart => {
                    let Some(&(_, driver, at)) = self.carts_parked.iter().find(|c| c.0 == s.company) else {
                        (s.duty, s.next) = (Duty::Line, 0);
                        continue;
                    };
                    let there = (at.0 - s.x).hypot(at.1 - s.y) < 4.0;
                    let blocked = (self.clock.tick + s.id as u64).is_multiple_of(10) && !self.way_clear((s.x, s.y), at);
                    if there || blocked {
                        if there {
                            self.quiver_from(s, |game, c, want| {
                                let Some(n) = game.npcs.iter_mut().find(|n| n.id == driver && n.cargo == c) else { return 0 };
                                let got = want.min(n.carry as u32);
                                n.carry -= got as u8;
                                got
                            });
                        }
                        (s.duty, s.next) = (Duty::Line, 0);
                        s.path.clear();
                    } else {
                        self.go_to(s, at);
                    }
                }
            }
        }
        self.soldiers = soldiers;
        self.part_blades();
        // Those with no company, at their garrison, are let go.
        for id in leaving {
            if let Some(i) = self.soldiers.iter().position(|s| s.id == id) {
                self.dismiss(i);
            }
        }
        if self.clock.tick.is_multiple_of(20) && (!self.skeletons.is_empty() || self.npcs.iter().any(|n| n.up.is_some())) {
            self.call_up();
        }
        self.man_towers();
        self.fly_arrows();
    }

    /// The guards at a tower: the first TOWER_ARCHERS of them up on its
    /// platform, each at their place (`TOWER_PLACES`), shooting at the dead in reach with the
    /// tower's bows and arrows. (Turned toward the dead, for the picture.)
    fn man_towers(&mut self) {
        self.tower_up.clear();
        for t in 0..self.towers.len() {
            let tower = self.towers[t];
            let Some(b) = self.buildings[tower as usize].as_ref() else { continue };
            let pose = b.pose;
            // A ballista is worked by the soldiers at it - its own crew, or
            // those of a company posted by it - never by the guards.
            // (So is a cannon tower's cannon.)
            if b.kind().gun() {
                // (A mage tower by its own mage alone.)
                let own = b.kind() == Kind::MageTower;
                let crew = self.soldiers.iter().filter(|s| s.visible() && pose.contains(s.x, s.y, 1.0) && (!own || s.garrison == tower)).count();
                match b.kind() {
                    Kind::Ballista => self.loose_bolt(tower, crew.min(BALLISTA_CREW)),
                    Kind::MageTower => self.cast(tower, crew.min(MAGE_CREW)),
                    Kind::ThunderMortar => self.fire_mortar(tower, crew.min(MORTAR_CREW)),
                    _ => self.fire_cannon(tower, crew.min(CANNON_CREW)),
                }
                continue;
            }
            // Its own crew takes the first places; the places it leaves
            // open go to the grown villagers hiding in it, then the guards
            // on duty (the owner, 2026-11-26). A company posted by it, with
            // no crew of its own, takes them all.
            let crew = self.companies.iter().find(|c| c.home == tower).map_or(0, |c| c.members.len().min(TOWER_ARCHERS));
            // (Its training is its own crew's: `drill_tower`.)
            self.drill_tower(tower, crew);
            if crew == 0 && self.manned_by_soldiers(tower) {
                continue;
            }
            let day = self.clock.day();
            let mut hiding: Vec<usize> = (0..self.npcs.len()).filter(|&i| { let n = &self.npcs[i]; n.state == npc::State::Hide && n.at == tower && n.adult(day) && !n.guest }).collect();
            let mut guards: Vec<usize> = (0..self.npcs.len()).filter(|&i| self.guard_on_tower(&self.npcs[i]) == Some(tower)).collect();
            hiding.sort_by_key(|&i| self.npcs[i].id);
            guards.sort_by_key(|&i| self.npcs[i].id);
            let up: Vec<usize> = hiding.into_iter().chain(guards).take(TOWER_ARCHERS - crew).collect();
            let ids: Vec<u32> = up.iter().map(|&i| self.npcs[i].id).collect();
            self.tower_up.extend(ids);
            let more = self.tower_drill(tower);
            let marks = self.tower_marks(pose);
            for (place, &i) in up.iter().enumerate() {
                let corner = TOWER_PLACES[crew + place];
                let at = pose.world(corner.0, corner.1);
                // Over to the corner, a step at a time.
                let n = &mut self.npcs[i];
                let d = (at.0 - n.x).hypot(at.1 - n.y);
                let step = d.min(NPC_SPEED);
                if d > 0.01 {
                    (n.x, n.y) = (n.x + (at.0 - n.x) / d * step, n.y + (at.1 - n.y) / d * step);
                }
                (n.tx, n.ty) = at;
                let Some(k) = self.tower_mark(&marks, crew + place) else { continue };
                self.npcs[i].look = (self.skeletons[k].x, self.skeletons[k].y);
                // (From where they stand, not from a place not yet reached.)
                let at = (self.npcs[i].x, self.npcs[i].y);
                let target = self.lead(k, at, ARROW_SPEED);
                if !self.tower_turn(tower, crew + place) {
                    continue;
                }
                let Some(iron) = self.draw_arrow(tower) else { continue };
                let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * ARROW_SPREAD;
                let (ax, ay) = (target.0 + spread(&mut self.rng), target.1 + spread(&mut self.rng));
                let d = (ax - at.0).hypot(ay - at.1).max(0.01);
                let left = (d / ARROW_SPEED).ceil() as u16;
                // (The town guards are no soldiers: no ale of theirs; only the
                // tower's training.)
                self.arrows_flying.push(Arrow { x: at.0, y: at.1, vx: (ax - at.0) / left as f32, vy: (ay - at.1) / left as f32, left, iron, bolt: false, more, shell: false, thunder: false, from: tower, by: None });
                self.hear(Noise::Bow, at.0, at.1);
            }
        }
    }

    /// What a ballista aims at: the nearest giant within BALLISTA_RANGE,
    /// else the nearest of the dead.
    pub fn ballista_aim(&self, b: u16) -> Option<(f32, f32)> {
        let at = self.buildings.get(b as usize)?.as_ref().map(|b| (b.pose.x, b.pose.y))?;
        let near = |giant: bool| {
            self.skeletons
                .iter()
                .filter(|s| (s.giant() || !giant) && !s.kind.flies())
                .map(|s| ((s.x - at.0).powi(2) + (s.y - at.1).powi(2), (s.x, s.y)))
                .filter(|&(d, _)| d < BALLISTA_RANGE * BALLISTA_RANGE)
                .min_by(|a, c| a.0.total_cmp(&c.0))
                .map(|(_, p)| p)
        };
        near(true).or_else(|| near(false))
    }

    /// A ballista with `crew` at it: wound a step for each of them a tick;
    /// wound, it looses a bolt from its store at its aim, and is wound again
    /// in BOLT_RELOAD ticks with its whole crew.
    fn loose_bolt(&mut self, b: u16, crew: usize) {
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        bd.winding = bd.winding.saturating_sub(crew as u16);
        if crew == 0 || bd.winding > 0 {
            return;
        }
        let Some(target) = self.ballista_aim(b) else { return };
        if self.take(b, Cargo::Bolts, 1) == 0 {
            return;
        }
        if let Some(Some(bd)) = self.buildings.get_mut(b as usize) {
            bd.winding = BOLT_RELOAD * BALLISTA_CREW as u16;
        }
        self.tally(Cargo::Bolts, 0, 1);
        let Some(at) = self.buildings[b as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return };
        let target = self.skeletons.iter().position(|s| (s.x, s.y) == target).map_or(target, |k| self.lead(k, at, BOLT_SPEED));
        let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * BOLT_SPREAD;
        let (ax, ay) = (target.0 + spread(&mut self.rng), target.1 + spread(&mut self.rng));
        let left = ((ax - at.0).hypot(ay - at.1) / BOLT_SPEED).ceil().max(1.0) as u16;
        let more = self.crew_ale(b);
        self.arrows_flying.push(Arrow { x: at.0, y: at.1, vx: (ax - at.0) / left as f32, vy: (ay - at.1) / left as f32, left, iron: true, bolt: true, more, shell: false, thunder: false, from: b, by: None });
        self.hear(Noise::Ballista, at.0, at.1);
    }

    /// What a cannon tower aims at: the middle of the fullest blast among
    /// the dead on the ground within CANNON_RANGE - of those within
    /// CANNON_BLAST of one of them, the most - carried on by how they went
    /// last tick, for as long as the shell flies. None where no blast would
    /// hold CANNON_WORTH of them: a shell is not spent on stragglers, nor on
    /// a giant alone. (The dead in reach
    /// by squares of a blast's width, `Squares`, so each is weighed against
    /// its neighbours only.)
    pub fn cannon_aim(&self, b: u16) -> Option<(f32, f32)> {
        // (Each counts as one, a giant too: measured 2026-11-30, with a
        // giant worth three the towers spent seven shells on each giant left
        // standing alone - the ballistas' work.)
        self.blast_aim(b, CANNON_RANGE, CANNON_BLAST, CANNON_WORTH, 1, SHELL_SPEED)
    }

    /// What a thunder mortar aims at: as a cannon tower, out to
    /// MORTAR_RANGE, a blast of MORTAR_BLAST holding MORTAR_WORTH at the
    /// least, a giant worth MORTAR_GIANT_WORTH (it breaks giants too), led
    /// for its slower shell.
    pub fn mortar_aim(&self, b: u16) -> Option<(f32, f32)> {
        self.blast_aim(b, MORTAR_RANGE, MORTAR_BLAST, MORTAR_WORTH, MORTAR_GIANT_WORTH, MORTAR_SPEED)
    }

    /// The middle of the fullest blast of `blast` px among the dead on the
    /// ground within `range` of building `b`, each worth one and a giant
    /// `giant`, holding `least` at the least - led for a shell at `speed`.
    fn blast_aim(&self, b: u16, range: f32, blast: f32, least: u32, giant: u32, speed: f32) -> Option<(f32, f32)> {
        let at = self.buildings.get(b as usize)?.as_ref().map(|b| (b.pose.x, b.pose.y))?;
        let near: Vec<usize> = (0..self.skeletons.len()).filter(|&k| !self.skeletons[k].kind.flies() && (self.skeletons[k].x - at.0).powi(2) + (self.skeletons[k].y - at.1).powi(2) < range * range).collect();
        if near.is_empty() {
            return None;
        }
        let place = |i: u32| (self.skeletons[near[i as usize]].x, self.skeletons[near[i as usize]].y);
        let worth = |i: u32| if self.skeletons[near[i as usize]].giant() { giant } else { 1 };
        let squares = super::squares::Squares::of(blast, (0..near.len() as u32).map(place));
        let within = |(x, y): (f32, f32), i: u32| (place(i).0 - x).powi(2) + (place(i).1 - y).powi(2) < blast * blast;
        // (Of a great many, every few of them tried as a blast's heart.)
        let step = (near.len() / 400).max(1);
        let mut best: Option<(u32, u32)> = None;
        for i in (0..near.len() as u32).step_by(step) {
            let here = place(i);
            let all: u32 = squares.round(here.0, here.1, 1).filter(|&j| within(here, j)).map(worth).sum();
            if best.is_none_or(|(most, _)| all > most) {
                best = Some((all, i));
            }
        }
        let (all, heart) = best.filter(|&(all, _)| all >= least)?;
        let here = place(heart);
        // (Led by how they all went last tick, not by one of them: each
        // steps aside for its neighbours as it comes.)
        let (mut sx, mut sy, mut vx, mut vy) = (0.0, 0.0, 0.0, 0.0);
        for j in squares.round(here.0, here.1, 1).filter(|&j| within(here, j)) {
            let (w, step) = (worth(j) as f32, self.skeletons[near[j as usize]].step);
            (sx, sy, vx, vy) = (sx + place(j).0 * w, sy + place(j).1 * w, vx + step.0 * w, vy + step.1 * w);
        }
        let (middle, step) = ((sx / all as f32, sy / all as f32), (vx / all as f32, vy / all as f32));
        let mut aim = middle;
        for _ in 0..2 {
            let ticks = ((aim.0 - at.0).hypot(aim.1 - at.1) / speed).ceil();
            aim = (middle.0 + step.0 * ticks, middle.1 + step.1 * ticks);
        }
        Some(aim)
    }

    /// A cannon tower with `crew` at its cannon: loaded a step for each of
    /// them a tick; loaded, it shoots a fire shell from its store at its aim
    /// (`cannon_aim`, looked for once in CANNON_LOOK ticks), and is loaded
    /// again in CANNON_RELOAD ticks with its whole crew.
    fn fire_cannon(&mut self, b: u16, crew: usize) {
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        bd.winding = bd.winding.saturating_sub(crew as u16);
        if crew == 0 || bd.winding > 0 || bd.goods[Cargo::FireShells as usize] == 0 || !(self.clock.tick + b as u64).is_multiple_of(CANNON_LOOK) {
            return;
        }
        let at = (bd.pose.x, bd.pose.y);
        let Some(target) = self.cannon_aim(b) else { return };
        if self.take(b, Cargo::FireShells, 1) == 0 {
            return;
        }
        self.tally(Cargo::FireShells, 0, 1);
        let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * SHELL_SPREAD;
        let (ax, ay) = (target.0 + spread(&mut self.rng), target.1 + spread(&mut self.rng));
        if let Some(Some(bd)) = self.buildings.get_mut(b as usize) {
            (bd.winding, bd.aim) = (CANNON_RELOAD * CANNON_CREW as u16, (ax, ay));
        }
        let left = ((ax - at.0).hypot(ay - at.1) / SHELL_SPEED).ceil().max(1.0) as u16;
        let more = self.crew_ale(b);
        self.arrows_flying.push(Arrow { x: at.0, y: at.1, vx: (ax - at.0) / left as f32, vy: (ay - at.1) / left as f32, left, iron: true, bolt: false, more, shell: true, thunder: false, from: b, by: None });
        self.hear(Noise::Cannon, at.0, at.1);
    }

    /// A thunder mortar with `crew` at it: as a cannon tower (`fire_cannon`),
    /// a thunder shell at its aim (`mortar_aim`), loaded again in
    /// MORTAR_RELOAD ticks with its whole crew; the shell slow and high.
    fn fire_mortar(&mut self, b: u16, crew: usize) {
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        bd.winding = bd.winding.saturating_sub(crew as u16);
        if crew == 0 || bd.winding > 0 || bd.goods[Cargo::ThunderShells as usize] == 0 || !(self.clock.tick + b as u64).is_multiple_of(CANNON_LOOK) {
            return;
        }
        let at = (bd.pose.x, bd.pose.y);
        let Some(target) = self.mortar_aim(b) else { return };
        if self.take(b, Cargo::ThunderShells, 1) == 0 {
            return;
        }
        self.tally(Cargo::ThunderShells, 0, 1);
        let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * SHELL_SPREAD;
        let (ax, ay) = (target.0 + spread(&mut self.rng), target.1 + spread(&mut self.rng));
        if let Some(Some(bd)) = self.buildings.get_mut(b as usize) {
            (bd.winding, bd.aim) = (MORTAR_RELOAD * MORTAR_CREW as u16, (ax, ay));
        }
        let left = ((ax - at.0).hypot(ay - at.1) / MORTAR_SPEED).ceil().max(1.0) as u16;
        let more = self.crew_ale(b);
        self.arrows_flying.push(Arrow { x: at.0, y: at.1, vx: (ax - at.0) / left as f32, vy: (ay - at.1) / left as f32, left, iron: true, bolt: false, more, shell: true, thunder: true, from: b, by: None });
        self.hear(Noise::Mortar, at.0, at.1);
    }

    /// A thunder shell comes down at (x, y): the MORTAR_MOST nearest of the
    /// dead on the ground within MORTAR_BLAST take MORTAR_HIT, a giant too;
    /// its wave of fire sets out, as a fire shell's but wider
    /// (`Blast::big`); and MORTAR_FORKS forks of lightning go out from it,
    /// each to the nearest of the dead its quarter of the way round beyond
    /// the blast, within MORTAR_FIRE of its edge, and on as a mage's bolt
    /// (`chain`). Nothing of the town's is harmed.
    fn thunder_blast(&mut self, x: f32, y: f32, more: f32, from: u16) {
        let mut struck: Vec<(f32, usize)> = (0..self.skeletons.len())
            .filter(|&k| !self.skeletons[k].kind.flies() && self.skeletons[k].hp > 0)
            .map(|k| ((self.skeletons[k].x - x).powi(2) + (self.skeletons[k].y - y).powi(2), k))
            .filter(|&(far, _)| far < MORTAR_BLAST * MORTAR_BLAST)
            .collect();
        // (The giants within it first, whoever is nearer: MORTAR_GIANT_HIT.)
        struck.sort_by(|a, b| self.skeletons[b.1].giant().cmp(&self.skeletons[a.1].giant()).then(a.0.total_cmp(&b.0)).then(a.1.cmp(&b.1)));
        for &(_, k) in struck.iter().take(MORTAR_MOST) {
            let hit = self.hit(if self.skeletons[k].giant() { MORTAR_GIANT_HIT } else { MORTAR_HIT }, more);
            self.strike_dead(k, hit, from);
        }
        self.blasts.push(Blast { x, y, tick: self.clock.tick, more, burned: 0, from, big: true });
        // The forks: a quarter of the way round each, the nearest beyond the blast.
        let reach = MORTAR_BLAST + MORTAR_FIRE;
        for quarter in 0..MORTAR_FORKS {
            let way = |dx: f32, dy: f32| match quarter % 4 {
                0 => dx >= 0.0 && dy < 0.0,
                1 => dx > 0.0 && dy >= 0.0,
                2 => dx <= 0.0 && dy > 0.0,
                _ => dx < 0.0 && dy <= 0.0,
            };
            let first = (0..self.skeletons.len())
                .filter(|&k| self.skeletons[k].hp > 0 && way(self.skeletons[k].x - x, self.skeletons[k].y - y))
                .map(|k| ((self.skeletons[k].x - x).powi(2) + (self.skeletons[k].y - y).powi(2), k))
                .filter(|&(d, _)| d >= MORTAR_BLAST * MORTAR_BLAST && d < reach * reach)
                .min_by(|a, c| a.0.total_cmp(&c.0).then(a.1.cmp(&c.1)));
            if let Some((_, k)) = first {
                let points = self.chain(k, MAGE_JUMP_HIT, MORTAR_FORK_JUMPS, more, from);
                self.zaps.push(Zap { from: (x, y + 3.0), struck: points, tick: self.clock.tick });
            }
        }
        self.hear(Noise::Blast, x, y);
        self.hear(Noise::Zap, x, y);
    }

    /// What a mage tower's bolt strikes first (magic-plan.md): the nearest
    /// necromancer within MAGE_RANGE, else the nearest crow, else the
    /// nearest of the dead on the ground - never a giant: the ballista's.
    pub fn mage_aim(&self, b: u16) -> Option<usize> {
        let at = self.buildings.get(b as usize)?.as_ref().map(|b| (b.pose.x, b.pose.y))?;
        let near = |pick: &dyn Fn(&super::dead::Skeleton) -> bool| {
            (0..self.skeletons.len())
                .filter(|&k| self.skeletons[k].hp > 0 && pick(&self.skeletons[k]))
                .map(|k| ((self.skeletons[k].x - at.0).powi(2) + (self.skeletons[k].y - at.1).powi(2), k))
                .filter(|&(d, _)| d < MAGE_RANGE * MAGE_RANGE)
                .min_by(|a, c| a.0.total_cmp(&c.0).then(a.1.cmp(&c.1)))
                .map(|(_, k)| k)
        };
        near(&|s| s.kind == super::dead::DeadKind::Necromancer).or_else(|| near(&|s| s.kind.flies())).or_else(|| near(&|s| !s.giant() && !s.kind.flies()))
    }

    /// A mage tower with its mage at it: gathered a step a tick (`winding`,
    /// down to 0); gathered, it casts a bolt of lightning at its aim
    /// (`mage_aim`) from the rune stone in hand - a new one taken from its
    /// store when that is spent, each good for MAGE_BOLTS - and gathers
    /// again in MAGE_RELOAD ticks. The bolt does MAGE_HIT to the first it
    /// strikes and jumps on (`chain`). Nothing of the town's is harmed.
    fn cast(&mut self, b: u16, crew: usize) {
        let tick = self.clock.tick;
        self.zaps.retain(|z| tick.saturating_sub(z.tick) < ZAP_TICKS);
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        bd.winding = bd.winding.saturating_sub(crew as u16);
        if crew == 0 || bd.winding > 0 || (bd.charge == 0 && bd.goods[Cargo::RuneStones as usize] == 0) {
            return;
        }
        let at = (bd.pose.x, bd.pose.y);
        let Some(first) = self.mage_aim(b) else { return };
        if self.buildings[b as usize].as_ref().is_some_and(|bd| bd.charge == 0) {
            if self.take(b, Cargo::RuneStones, 1) == 0 {
                return;
            }
            self.tally(Cargo::RuneStones, 0, 1);
            if let Some(Some(bd)) = self.buildings.get_mut(b as usize) {
                bd.charge = MAGE_BOLTS;
            }
        }
        let first_at = (self.skeletons[first].x, self.skeletons[first].y);
        if let Some(Some(bd)) = self.buildings.get_mut(b as usize) {
            (bd.winding, bd.aim, bd.charge) = (MAGE_RELOAD * MAGE_CREW as u16, first_at, bd.charge - 1);
        }
        let more = self.crew_ale(b);
        let struck = self.chain(first, MAGE_HIT, MAGE_JUMPS, more, b);
        self.zaps.push(Zap { from: at, struck, tick });
        self.hear(Noise::Zap, at.0, at.1);
    }

    /// A bolt of lightning strikes the dead `first`, `hit` (`more` harder),
    /// then jumps up to `jumps` times, each to the nearest of the dead not
    /// yet struck within MAGE_JUMP of the last - a giant or a crow too -
    /// MAGE_JUMP_HIT to each. Says where it struck, in turn.
    fn chain(&mut self, first: usize, hit: u8, jumps: usize, more: f32, from: u16) -> Vec<(f32, f32)> {
        let mut struck = vec![first];
        let h = self.hit(hit, more);
        self.strike_dead(first, h, from);
        for _ in 0..jumps {
            let last = struck[struck.len() - 1];
            let (lx, ly) = (self.skeletons[last].x, self.skeletons[last].y);
            let next = (0..self.skeletons.len())
                .filter(|k| self.skeletons[*k].hp > 0 && !struck.contains(k))
                .map(|k| ((self.skeletons[k].x - lx).powi(2) + (self.skeletons[k].y - ly).powi(2), k))
                .filter(|&(d, _)| d < MAGE_JUMP * MAGE_JUMP)
                .min_by(|a, c| a.0.total_cmp(&c.0).then(a.1.cmp(&c.1)));
            let Some((_, k)) = next else { break };
            let h = self.hit(MAGE_JUMP_HIT, more);
            self.strike_dead(k, h, from);
            struck.push(k);
        }
        struck.iter().map(|&k| (self.skeletons[k].x, self.skeletons[k].y)).collect()
    }

    /// A fire shell comes down at (x, y): every one of the dead on the
    /// ground within CANNON_BLAST takes CANNON_HIT (`more` harder), and a
    /// wave of fire sets out from there (`burn_blasts`). Nothing of the
    /// town's is harmed (the owner, 2026-11-30).
    pub(super) fn blast(&mut self, x: f32, y: f32, more: f32, from: u16) {
        // (The CANNON_MOST nearest of them, no more.)
        let mut struck: Vec<(f32, usize)> = (0..self.skeletons.len())
            .filter(|&k| !self.skeletons[k].kind.flies() && self.skeletons[k].hp > 0)
            .map(|k| ((self.skeletons[k].x - x).powi(2) + (self.skeletons[k].y - y).powi(2), k))
            .filter(|&(far, _)| far < CANNON_BLAST * CANNON_BLAST)
            .collect();
        struck.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for &(_, k) in struck.iter().take(CANNON_MOST) {
            let hit = self.hit(CANNON_HIT, more);
            self.strike_dead(k, hit, from);
        }
        self.blasts.push(Blast { x, y, tick: self.clock.tick, more, burned: 0, from, big: false });
        self.hear(Noise::Blast, x, y);
    }

    /// The dead `k` struck for `hit`: felled by it, a kill to the tower
    /// `from` it was shot from (NONE: none) - its card's chart. Whether it
    /// was felled by it.
    pub(super) fn strike_dead(&mut self, k: usize, hit: u8, from: u16) -> bool {
        let d = &mut self.skeletons[k];
        let felled = d.hp > 0 && d.hp <= hit;
        d.hp = d.hp.saturating_sub(hit);
        d.hurt = self.clock.tick + HURT_TICKS;
        self.last_blow = self.clock.tick;
        if felled && let Some(Some(b)) = self.buildings.get_mut(from as usize) {
            b.kills_today += 1;
        }
        felled
    }

    /// The waves of fire grow: each of the dead on the ground a wave's ring
    /// passed this tick - between where it was and where it is - takes
    /// CANNON_BURN, once. A blast is let go BLAST_SMOKE_TICKS after its fire.
    fn burn_blasts(&mut self) {
        if self.blasts.is_empty() {
            return;
        }
        let tick = self.clock.tick;
        let mut blasts = std::mem::take(&mut self.blasts);
        for b in blasts.iter_mut().filter(|b| b.burned < b.burns()) {
            let (Some(now), Some(before)) = (b.ring(tick), b.ring(tick.saturating_sub(1)).filter(|_| tick > b.tick)) else { continue };
            // (Those still standing, the nearest first, till the fire is spent.)
            let mut reached: Vec<(f32, usize)> = (0..self.skeletons.len())
                .filter(|&k| !self.skeletons[k].kind.flies() && self.skeletons[k].hp > 0)
                .map(|k| ((self.skeletons[k].x - b.x).powi(2) + (self.skeletons[k].y - b.y).powi(2), k))
                .filter(|&(far, _)| far >= before * before && far < now * now)
                .collect();
            reached.sort_by(|a, c| a.0.total_cmp(&c.0).then(a.1.cmp(&c.1)));
            for &(_, k) in reached.iter().take((b.burns() - b.burned) as usize) {
                let hit = self.hit(CANNON_BURN, b.more);
                self.strike_dead(k, hit, b.from);
                b.burned += 1;
            }
        }
        self.blasts = blasts;
        self.blasts.retain(|b| tick < b.tick + CANNON_FIRE_TICKS + BLAST_SMOKE_TICKS);
    }

    /// A soldier of a tower's own crew, up on it (`drilling`: in sight): at
    /// their place, shooting at the dead within reach - half as far again
    /// as from the ground - with arrows from the tower's store.
    fn man_tower(&mut self, s: &mut Soldier, pose: Pose, place: usize) {
        s.drilling = true;
        let corner = TOWER_PLACES[place % TOWER_PLACES.len()];
        stride(s, pose.world(corner.0, corner.1));
        if s.arrows == 0 {
            let g = s.garrison;
            self.fill_quiver(s, g);
        }
        let marks = self.tower_marks(pose);
        let Some(d) = self.tower_mark(&marks, place) else { return };
        let at = (self.skeletons[d].x, self.skeletons[d].y);
        s.look = at;
        if self.tower_turn(s.garrison, place) && s.arrows > 0 {
            self.loose(s, at);
        }
    }

    /// The dead a tower's bowmen shoot at: the TOWER_ARCHERS nearest it
    /// within its reach, the nearest first, and how many they are.
    fn tower_marks(&self, pose: Pose) -> ([usize; TOWER_ARCHERS], usize) {
        let reach = (BOW_RANGE * TOWER_REACH).powi(2);
        let (mut near, mut n) = ([(0.0f32, 0usize); TOWER_ARCHERS], 0);
        for (k, d) in self.skeletons.iter().enumerate() {
            let far = (d.x - pose.x).powi(2) + (d.y - pose.y).powi(2);
            if far >= reach || (n == TOWER_ARCHERS && far >= near[n - 1].0) {
                continue;
            }
            n = (n + 1).min(TOWER_ARCHERS);
            near[n - 1] = (far, k);
            let mut j = n - 1;
            while j > 0 && near[j].0 < near[j - 1].0 {
                near.swap(j, j - 1);
                j -= 1;
            }
        }
        (near.map(|(_, k)| k), n)
    }

    /// Whom the bowman in `place` on a tower shoots at: each one of their
    /// own while there are as many of the dead in reach as bowmen, and
    /// shared out evenly when there are fewer (the owner, 2026-11-29).
    fn tower_mark(&self, (marks, n): &([usize; TOWER_ARCHERS], usize), place: usize) -> Option<usize> {
        (*n > 0).then(|| marks[place % n])
    }

    /// Is it the turn of the bowman in `place` on tower `t`, with one of
    /// the dead to shoot at, to loose? Once in SHOOT_TICKS each, on their
    /// own beat (`TOWER_BEAT`) - and all of them at once the tick the dead
    /// come into reach of a tower that had none in it for SHOOT_TICKS: a
    /// first arrow at once, then the stream (the owner, 2026-11-30).
    fn tower_turn(&mut self, t: u16, place: usize) -> bool {
        let tick = self.clock.tick;
        let beat = (tick + TOWER_BEAT[place % TOWER_ARCHERS] * SHOOT_TICKS as u64 / TOWER_ARCHERS as u64).is_multiple_of(SHOOT_TICKS as u64);
        let Some(Some(b)) = self.buildings.get_mut(t as usize) else { return beat };
        if tick.saturating_sub(b.aimed.0) > SHOOT_TICKS as u64 {
            b.aimed.1 = tick;
        }
        b.aimed.0 = tick;
        beat || b.aimed.1 == tick
    }

    /// A tick of tower `t` with `crew` of its own (the owner, 2026-12-01):
    /// its training is theirs, each holding a tenth. Those let go since last
    /// tick take their share; each of the crew adds a tick in every
    /// TOWER_ARCHERS, up to a tenth of TOWER_TRAIN_TICKS each.
    fn drill_tower(&mut self, t: u16, crew: usize) {
        let tick = self.clock.tick;
        if let Some(Some(b)) = self.buildings.get_mut(t as usize) {
            let crew = crew.min(TOWER_ARCHERS) as u32;
            if crew < b.crew_was as u32 {
                b.drilled = (b.drilled as u64 * crew as u64 / b.crew_was as u64) as u32;
            }
            b.crew_was = crew as u8;
            let most = (TOWER_TRAIN_TICKS as u64 * crew as u64 / TOWER_ARCHERS as u64) as u32;
            let gain = u32::from(tick % (TOWER_ARCHERS as u64) < crew as u64);
            b.drilled = (b.drilled + gain).min(most);
        }
    }

    /// How much harder the arrows shot from tower `t` hit for its training:
    /// TRAIN_MOST after TOWER_TRAIN_TICKS staffed, and in step before.
    pub fn tower_drill(&self, t: u16) -> f32 {
        self.buildings.get(t as usize).and_then(|b| b.as_ref()).map_or(0.0, |b| TRAIN_MOST * b.drilled.min(TOWER_TRAIN_TICKS) as f32 / TOWER_TRAIN_TICKS as f32)
    }

    /// The tower or machine a company standing at its post mans: the nearest
    /// within TOWER_NEAR with no crew of its own (the first in the list till
    /// 2026-12-04, and the guards left the other to it too) - a tower only
    /// with bowmen; never a mage tower.
    fn posted_at(&self, c: &Company) -> Option<u16> {
        let at_post = (c.anchor.0 - c.post.0).hypot(c.anchor.1 - c.post.1) < 3.0;
        // (Riders man no tower nor machine: they stay with their horses.)
        if !c.out || !at_post || c.wall.is_some() || c.arm.mounted() {
            return None;
        }
        let away = |t: u16| self.buildings[t as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - c.anchor.0).hypot(b.pose.y - c.anchor.1));
        let mans = |b: &Building| b.built && b.kind() != Kind::MageTower && (b.kind().gun() || c.front < c.members.len());
        self.towers.iter().copied().filter(|&t| away(t) < TOWER_NEAR && self.buildings[t as usize].as_ref().is_some_and(mans) && !self.crewed(t)).min_by(|&a, &b| away(a).total_cmp(&away(b)))
    }

    /// The tower or ballista a soldier of company `k`, in `place`, mans -
    /// its door and their place on it - when the company stands at its post
    /// within TOWER_NEAR of one with no crew of its own: on a tower its first
    /// TOWER_ARCHERS bowmen, at a ballista its first BALLISTA_CREW bowmen (or
    /// front-line men, with no bowmen). Never a mage tower.
    fn tower_post(&self, s: &Soldier, k: usize, place: usize) -> Option<(u16, (f32, f32), (f32, f32))> {
        let c = &self.companies[k];
        let t = self.posted_at(c)?;
        let b = self.buildings[t as usize].as_ref()?;
        let spot = if b.kind().gun() {
            let j = if c.front < c.members.len() { place.checked_sub(c.front)? } else { place };
            *gun_places(b.kind()).get(j)?
        } else {
            TOWER_PLACES[place.checked_sub(c.front).filter(|&j| s.arm == Arm::Bow && j < TOWER_ARCHERS)?]
        };
        Some((t, b.door_px(), b.pose.world(spot.0, spot.1)))
    }

    /// A soldier of a ballista's own crew, at their place beside its stock
    /// (`drilling`: in sight), turned to its aim; the ballista looses as its
    /// crew winds it (`man_towers`).
    fn work_ballista(&mut self, s: &mut Soldier, pose: Pose, place: usize) {
        s.drilling = true;
        let places = gun_places(pose.kind);
        let spot = places[place % places.len()];
        stride(s, pose.world(spot.0, spot.1));
        // (A cannon's crew looks where it last shot; so does a mage.)
        let aim = if matches!(pose.kind, Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar) { self.buildings.get(s.garrison as usize).and_then(|b| b.as_ref()).map(|b| b.aim).filter(|&a| a != (0.0, 0.0)) } else { self.ballista_aim(s.garrison) };
        s.look = aim.unwrap_or((pose.x + pose.dx * 10.0, pose.y + pose.dy * 10.0));
    }

    /// The mage tower a soldier stands at, if any.
    pub fn mage_at(&self, x: f32, y: f32) -> Option<u16> {
        self.towers.iter().copied().find(|&t| self.buildings[t as usize].as_ref().is_some_and(|b| b.kind() == Kind::MageTower && b.pose.contains(x, y, 1.0)))
    }

    /// The ballista a soldier stands at, if any.
    pub fn ballista_at(&self, x: f32, y: f32) -> Option<u16> {
        self.towers.iter().copied().find(|&t| self.buildings[t as usize].as_ref().is_some_and(|b| b.kind() == Kind::Ballista && b.pose.contains(x, y, 1.0)))
    }

    /// Is tower `t` manned by soldiers - its own crew, or the bowmen of a
    /// company posted by it? (Then the town guards leave it to them.)
    pub fn manned_by_soldiers(&self, t: u16) -> bool {
        self.crewed(t) || self.companies.iter().any(|c| c.formed && self.posted_at(c) == Some(t))
    }

    /// Is this point up on a tower?
    fn up_tower(&self, x: f32, y: f32) -> bool {
        self.tower_under(x, y).is_some()
    }

    /// The tower (or ballista) this pixel is on, if any.
    fn tower_under(&self, x: f32, y: f32) -> Option<u16> {
        self.towers.iter().copied().find(|&t| self.buildings[t as usize].as_ref().is_some_and(|b| b.pose.contains(x, y, 0.0)))
    }

    /// The tower a guard on duty is standing at, if any.
    /// (Or a villager called up it, flyers being near: `call_up`.)
    pub fn on_tower(&self, n: &npc::Npc) -> Option<u16> {
        self.guard_on_tower(n).or_else(|| (n.state == npc::State::Hide && self.tower_up.contains(&n.id)).then_some(n.at))
    }

    /// A town guard on duty at a tower, or a villager called up it
    /// (`call_up`): `on_tower`, but not those hiding there.
    fn guard_on_tower(&self, n: &npc::Npc) -> Option<u16> {
        ((self.hall == Some(n.job) || n.up == Some(n.at)) && n.state == npc::State::Loiter && self.towers.contains(&n.at)).then_some(n.at)
    }

    /// Every 20 ticks: with a flyer within FLYER_CALL of a tower, its empty
    /// places filled by the grown villagers nearest it within TOWER_CALL -
    /// from indoors too, out of their door - and those called come down
    /// once none is within FLYER_CALL * 1.5 (the owner, 2026-11-26).
    pub(super) fn call_up(&mut self) {
        let flyers: Vec<(f32, f32)> = self.skeletons.iter().filter(|s| s.kind.flies()).map(|s| (s.x, s.y)).collect();
        let near = |x: f32, y: f32, r: f32| flyers.iter().any(|f| (f.0 - x).hypot(f.1 - y) < r);
        let day = self.clock.day();
        let mut npcs = std::mem::take(&mut self.npcs);
        // Down again: no flyer near, or the tower gone.
        for n in npcs.iter_mut().filter(|n| n.up.is_some()) {
            let t = n.up.unwrap();
            let stays = self.buildings.get(t as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && near(b.pose.x, b.pose.y, FLYER_CALL * 1.5));
            if !stays {
                n.up = None;
                if n.state == npc::State::Loiter && n.at == t {
                    (n.state, n.timer) = (npc::State::Wait, 0);
                }
            }
        }
        for t in self.towers.clone() {
            let Some(b) = self.buildings[t as usize].as_ref().filter(|b| b.built && b.kind() == Kind::Tower) else { continue };
            let (at, door) = ((b.pose.x, b.pose.y), b.door_px());
            // (The places its own crew leaves open: `man_towers`.)
            let crew = self.companies.iter().find(|c| c.home == t).map_or(0, |c| c.members.len().min(TOWER_ARCHERS));
            if !near(at.0, at.1, FLYER_CALL) || (crew == 0 && self.manned_by_soldiers(t)) {
                continue;
            }
            let up = npcs.iter().filter(|n| self.on_tower(n) == Some(t) || n.up == Some(t)).count();
            let mut want = TOWER_ARCHERS.saturating_sub(crew + up);
            if want == 0 {
                continue;
            }
            let mut near_by: Vec<(f32, usize)> = npcs
                .iter()
                .enumerate()
                .filter(|(_, n)| n.adult(day) && !n.guest && n.up.is_none() && self.hall != Some(n.job) && !n.on_the_way() && n.carry == 0 && n.cart == 0)
                .filter(|(_, n)| !matches!(n.state, npc::State::Gone | npc::State::Fire | npc::State::Arrive | npc::State::Leave))
                .map(|(i, n)| ((n.x - door.0).hypot(n.y - door.1), i))
                .filter(|&(d, _)| d < TOWER_CALL)
                .collect();
            near_by.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, i) in near_by {
                if want == 0 {
                    break;
                }
                let n = &mut npcs[i];
                n.doze = None;
                n.path.clear();
                n.up = Some(t);
                if self.route_hub(n, t) {
                    n.state = npc::State::ToLoiter;
                    want -= 1;
                } else {
                    n.up = None;
                }
            }
        }
        self.npcs = npcs;
    }

    /// An arrow from the tower's store: the loose ones first, then a new
    /// sheaf opened. False if it has none.
    /// (The loose iron-headed ones are counted in `Building::stored`, the
    /// wooden in `Building::input`; iron is shot first.) None if it has none,
    /// else whether the arrow is iron-headed.
    fn draw_arrow(&mut self, tower: u16) -> Option<bool> {
        let Some(b) = self.buildings[tower as usize].as_ref() else { return None };
        if b.stored == 0 && b.input == 0 {
            let c = Cargo::QUIVER.into_iter().find(|&c| self.take(tower, c, 1) == 1)?;
            self.tally(c, 0, 1);
            let b = self.buildings[tower as usize].as_mut()?;
            if c == Cargo::Arrows {
                b.stored = ARROW_SHEAF as u8;
            } else {
                b.input = ARROW_SHEAF as u8;
            }
        }
        let b = self.buildings[tower as usize].as_mut()?;
        if b.stored > 0 {
            b.stored -= 1;
            Some(true)
        } else {
            b.input -= 1;
            Some(false)
        }
    }

    /// A bowman tops up their quiver from the stores nearest `at`.
    fn fill_quiver(&mut self, s: &mut Soldier, garrison: u16) {
        if s.arrows as u32 >= s.arm.quiver() {
            return;
        }
        // From the garrison's own store.
        self.quiver_from(s, |game, c, n| game.take(garrison, c, n));
    }

    /// Fills a quiver with sheaves taken by `take`: iron-headed arrows
    /// first, then wooden ones - a raider's wooden first, the iron left
    /// for the bowmen (theirs bite as wooden ones do: `fly_arrows`).
    fn quiver_from(&mut self, s: &mut Soldier, take: impl Fn(&mut Game, Cargo, u32) -> u32) {
        let full = s.arm.quiver();
        let order = if s.arm.mounted() { [Cargo::WoodArrows, Cargo::Arrows] } else { Cargo::QUIVER };
        for c in order {
            let want = full.saturating_sub(s.arrows as u32).div_ceil(ARROW_SHEAF);
            let got = take(self, c, want);
            self.tally(c, 0, got);
            let room = full.saturating_sub(s.arrows as u32);
            let more = (got * ARROW_SHEAF).min(room) as u8;
            s.arrows += more;
            if c == Cargo::Arrows {
                s.iron_arrows += more;
            }
        }
    }

    /// Can soldiers stand at this point - on the map, and not on water or in
    /// a building?
    pub(super) fn standable(&self, (x, y): (f32, f32)) -> Result<(), &'static str> {
        let c = CELL as f32;
        if !self.world.inside(x as i32, y as i32) || self.nav.cost_at((x / c).floor() as i32, (y / c).floor() as i32) == 0 {
            return Err("SOLDIERS CANNOT STAND THERE");
        }
        Ok(())
    }

    /// `standable`, as far as the town knows: anywhere on the map not yet
    /// explored will do (the owner, 2026-12-05: "never ever fail in the
    /// dark") - once seen, a stop there no one can stand on moves to the
    /// nearest ground that will do (`keep_to_ground`).
    fn may_stand(&self, at: (f32, f32)) -> Result<(), &'static str> {
        if self.world.inside(at.0 as i32, at.1 as i32) && !self.known(at.0, at.1) {
            return Ok(());
        }
        self.standable(at)
    }

    /// Company `k`'s post and stops, those now seen to be on ground no one
    /// can stand on (a mountain, a lake) moved to the nearest that will do,
    /// up to SCOUT_SNAP px off; none so near, where they were (its way there
    /// fails, and it stops: `way_on`).
    fn keep_to_ground(&mut self, k: usize) {
        let c = &self.companies[k];
        let fix = |at: (f32, f32)| (self.known(at.0, at.1) && self.standable(at).is_err()).then(|| self.ground_near(at)).flatten();
        let post = fix(c.post);
        let stops: Vec<Option<(f32, f32)>> = c.stops.iter().map(|&s| fix(s)).collect();
        let c = &mut self.companies[k];
        if let Some(p) = post {
            c.post = p;
        }
        for (s, to) in c.stops.iter_mut().zip(stops) {
            *s = to.unwrap_or(*s);
        }
    }

    /// The middle of the nearest cell to `at` a soldier can stand on, up to
    /// SCOUT_SNAP px off, ring by ring of cells.
    fn ground_near(&self, at: (f32, f32)) -> Option<(f32, f32)> {
        let c = CELL as f32;
        let (cx, cy) = ((at.0 / c).floor() as i32, (at.1 / c).floor() as i32);
        let middle = |x: i32, y: i32| (x as f32 * c + c / 2.0, y as f32 * c + c / 2.0);
        (1..=(SCOUT_SNAP / c) as i32).find_map(|r| {
            (-r..=r)
                .flat_map(|j| (-r..=r).map(move |i| (i, j)))
                .filter(|&(i, j)| i.abs().max(j.abs()) == r)
                .map(|(i, j)| middle(cx + i, cy + j))
                .filter(|&p| self.standable(p).is_ok())
                .min_by(|a, b| (a.0 - at.0).hypot(a.1 - at.1).total_cmp(&(b.0 - at.0).hypot(b.1 - at.1)))
        })
    }

    /// `nav.wade` as the town knows it (the owner, 2026-12-05: "he does not
    /// know better"): land not yet explored taken as open grass, so a
    /// company sent into the dark goes as the player would guess and finds
    /// its way as it sees. None: the window of a field round `goal`, `reach`
    /// cells each way, is all explored.
    fn wade_known(&self, goal: (usize, usize), reach: usize) -> Option<Vec<u8>> {
        if self.explored.is_empty() || self.debug.no_fog {
            return None;
        }
        let (n, per, sn) = (self.nav.n, SIGHT_CELL / CELL, self.world.size.div_ceil(SIGHT_CELL));
        let (x0, y0) = (goal.0.saturating_sub(reach) / per, goal.1.saturating_sub(reach) / per);
        let (x1, y1) = (((goal.0 + reach + 1).min(n) - 1) / per, ((goal.1 + reach + 1).min(n) - 1) / per);
        let dark: Vec<(usize, usize)> = (y0..=y1).flat_map(|sy| (x0..=x1).map(move |sx| (sx, sy))).filter(|&(sx, sy)| self.explored[sy * sn + sx] < 128).collect();
        if dark.is_empty() {
            return None;
        }
        let mut cost = self.nav.wade.clone();
        for (sx, sy) in dark {
            for cy in sy * per..((sy + 1) * per).min(n) {
                cost[cy * n + sx * per..cy * n + ((sx + 1) * per).min(n)].fill(COST_GRASS as u8);
            }
        }
        Some(cost)
    }

    /// Sets where a garrison's new companies meet (None: the spawn point, or
    /// out before its door).
    pub(super) fn set_rally(&mut self, g: u16, at: Option<(f32, f32)>) -> Result<(), &'static str> {
        if let Some(p) = at {
            self.standable(p)?;
        }
        let b = self.buildings.get_mut(g as usize).and_then(|b| b.as_mut()).filter(|b| raises(b.kind())).ok_or("THAT IS NOT A GARRISON")?;
        b.rally = at;
        Ok(())
    }

    /// Gives a company its order. One at home is called out first: its
    /// soldiers meet at its garrison's rally point. One out of doors takes
    /// it where it stands.
    pub(super) fn order_company(&mut self, id: u32, order: Order) -> Result<(), &'static str> {
        if self.is_crew(id) {
            return Err(CREW_STAYS);
        }
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let rally = self.rally_of(self.companies[k].home);
        // (Out and gathered, it does as it is told at once: since 2026-12-04,
        // the owner's; it formed up first, up to MUSTER_TICKS.)
        let mustering = (!self.gathered(k)).then_some(self.clock.tick);
        if self.companies[k].formed {
            self.companies[k].post = self.companies[k].anchor;
        } else {
            self.call_out_to(k, rally.ok_or("ITS GARRISON IS GONE")?);
        }
        let c = &mut self.companies[k];
        (c.out, c.order, c.mustering, c.marching, c.sweeping) = (true, order, mustering, false, false);
        c.hunt.clear();
        (c.stops, c.patrol) = (Vec::new(), false);
        // Attacking, down off a wall and after the dead; else they stay up.
        if order == Order::Attack {
            c.wall = None;
        }
        Ok(())
    }

    /// Sends a company to `at`, to stand there under its order (an attack
    /// called off: they hold there). From home, they meet there.
    /// A company to a point, drawn out in a line: so many across, facing
    /// `facing` once there (`Command::Form`).
    pub(super) fn form_company(&mut self, id: u32, at: (f32, f32), facing: (f32, f32), rank: u8) -> Result<(), &'static str> {
        self.move_company(id, at)?;
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &mut self.companies[k];
        let d = facing.0.hypot(facing.1);
        if d > 0.01 && c.wall.is_none() {
            c.stand = Some((facing.0 / d, facing.1 / d));
        }
        c.rank = rank.clamp(1, LINE_WIDEST);
        Ok(())
    }

    pub(super) fn move_company(&mut self, id: u32, at: (f32, f32)) -> Result<(), &'static str> {
        if self.is_crew(id) {
            return Err(CREW_STAYS);
        }
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        // Onto a wall: up its stairs, to stand on the walkway (on foot only).
        let wall = match self.wall_at(at) {
            Some(_) if self.companies[k].arm.mounted() => return Err("RIDERS CANNOT GO UP ON A WALL"),
            Some((line, s)) => {
                Some(self.post_on_wall(line, s)?)
            }
            None => {
                self.may_stand(at)?;
                None
            }
        };
        let at = wall.and_then(|w| self.stair_foot(w.line, w.stair)).unwrap_or(at);
        if !self.companies[k].formed {
            self.call_out_to(k, at);
            self.companies[k].mustering = None;
        }
        let c = &mut self.companies[k];
        if c.order == Order::Attack {
            c.order = Order::Hold;
        }
        // (Moved without a line drawn: it faces the way it came.) On the
        // march till it is there, whatever the dead do.
        (c.out, c.post, c.wall, c.stand, c.marching, c.sweeping) = (true, at, wall, None, true, false);
        c.hunt.clear();
        (c.stops, c.patrol) = (Vec::new(), false);
        // Sent back behind itself, out of doors: its ranks kept, facing the
        // way they face, there too - stepping back a short way, else turned
        // and walking (the owner, 2026-12-16).
        let (dx, dy) = (at.0 - c.anchor.0, at.1 - c.anchor.1);
        let far = dx.hypot(dy);
        let behind = c.formed && wall.is_none() && far > 2.0 && (dx * c.facing.0 + dy * c.facing.1) / far < BACK_ANGLE;
        c.back = match behind {
            false => Back::No,
            true if far <= STEP_BACK => Back::Step,
            true => Back::Walk,
        };
        if behind {
            c.stand = Some(c.facing);
        }
        // On its way this tick: its way made afresh at once, and its
        // soldiers off the ways they were on (they went on along them a
        // second before).
        (c.field, c.way_sought) = (None, None);
        c.way.clear();
        let id = c.id;
        for s in self.soldiers.iter_mut().filter(|s| s.company == id && s.duty == Duty::Line && s.up.is_none()) {
            (s.path, s.next) = (Vec::new(), 0);
        }
        Ok(())
    }

    /// FALL BACK (`Command::FallBack`; the owner, 2026-12-16): company `id`
    /// breaks off and runs to `at` - its ranks kept as they face, its
    /// soldiers turned and hurrying, harder to hit (`Back::Run`) - and
    /// stands there facing the way it faced. (Onto a wall: a move.)
    pub(super) fn fall_back(&mut self, id: u32, at: (f32, f32)) -> Result<(), &'static str> {
        self.move_company(id, at)?;
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &mut self.companies[k];
        if c.wall.is_none() && c.formed {
            (c.back, c.stand) = (Back::Run, Some(c.facing));
        }
        Ok(())
    }

    /// Sends a company on its way on to `at` after its last stop
    /// (`Command::Then`).
    pub(super) fn then_company(&mut self, id: u32, at: (f32, f32)) -> Result<(), &'static str> {
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &self.companies[k];
        if c.wall.is_some() || !(c.marching || c.sweeping) {
            return self.move_company(id, at);
        }
        self.may_stand(at)?;
        self.companies[k].stops.push(at);
        Ok(())
    }

    /// A company on its way goes round it again and again, back by where it
    /// stands now, fighting what it meets (`Command::Patrol`; the owner,
    /// 2026-12-05).
    pub(super) fn patrol_company(&mut self, id: u32) -> Result<(), &'static str> {
        if self.is_crew(id) {
            return Err(CREW_STAYS);
        }
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &mut self.companies[k];
        if c.wall.is_some() || !(c.marching || c.sweeping) {
            return Err("SEND IT ON ITS WAY FIRST - RIGHT CLICK, WITH SHIFT FOR MORE STOPS");
        }
        if !c.patrol {
            c.stops.push(c.anchor);
        }
        (c.patrol, c.marching, c.sweeping) = (true, false, true);
        Ok(())
    }

    /// A company just sent somewhere fights what it meets on the way
    /// (`Command::Sweep`); up onto a wall it only marches.
    pub(super) fn sweep_company(&mut self, id: u32) -> Result<(), &'static str> {
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &mut self.companies[k];
        if c.wall.is_none() {
            (c.marching, c.sweeping) = (false, c.marching || c.sweeping);
        }
        Ok(())
    }

    /// The dead linked to `dead` by gaps of ARMY_LINK or less - those in a
    /// raid's front stand RAID_FILE apart - by id: an enemy army, as a right
    /// click on one of them picks it out (`Command::Target`). Empty when
    /// `dead` is gone.
    pub fn army_of(&self, dead: u32) -> Vec<u32> {
        let Some(first) = self.skeletons.iter().position(|d| d.id == dead) else { return Vec::new() };
        let mut taken = vec![false; self.skeletons.len()];
        taken[first] = true;
        let mut todo = vec![first];
        let mut army = Vec::new();
        while let Some(i) = todo.pop() {
            let (x, y) = (self.skeletons[i].x, self.skeletons[i].y);
            army.push(self.skeletons[i].id);
            for (j, d) in self.skeletons.iter().enumerate() {
                if !taken[j] && (d.x - x).hypot(d.y - y) <= ARMY_LINK {
                    taken[j] = true;
                    todo.push(j);
                }
            }
        }
        army
    }

    /// Sends a company against the enemy army `dead` stands in (`army_of`;
    /// the owner, 2026-12-02: "right click an enemy army and get the
    /// selected soldiers to attack that group"): out, down off a wall, its
    /// flag on that one. An attack is called off as by a move: once the
    /// army is down, it holds where it stands.
    pub(super) fn target_company(&mut self, id: u32, dead: u32) -> Result<(), &'static str> {
        if self.is_crew(id) {
            return Err(CREW_STAYS);
        }
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let army = self.army_of(dead);
        let at = self.skeletons.iter().find(|d| d.id == dead).map(|d| (d.x, d.y)).ok_or("NO ENEMY THERE")?;
        let mustering = (!self.gathered(k)).then_some(self.clock.tick);
        if !self.companies[k].formed {
            let rally = self.rally_of(self.companies[k].home).ok_or("ITS GARRISON IS GONE")?;
            self.call_out_to(k, rally);
        }
        let c = &mut self.companies[k];
        if c.order == Order::Attack {
            c.order = Order::Hold;
        }
        (c.out, c.post, c.wall, c.stand, c.marching, c.sweeping, c.mustering) = (true, at, None, None, false, false, mustering);
        (c.hunt, c.hunted) = (army, dead);
        (c.stops, c.patrol) = (Vec::new(), false);
        Ok(())
    }

    /// Company `k`'s hunt (`target_company`) kept up: those of the army
    /// fallen struck off, its flag on the one it stood on, or - that one
    /// down - on the nearest left within ARMY_LINK of where it fell that the
    /// company can get at (a company without bows not the dead in the air).
    /// Where to go after them, or None: none of the army that near, and it
    /// holds where it stands, its flag there (the owner, 2026-12-02).
    fn keep_hunt(&mut self, k: usize, shoots: bool) -> Option<(f32, f32)> {
        if self.companies[k].hunt.is_empty() {
            return None;
        }
        let hunt = std::mem::take(&mut self.companies[k].hunt);
        let living: Vec<(u32, f32, f32)> = self.skeletons.iter().filter(|d| (shoots || !d.kind.flies()) && hunt.contains(&d.id)).map(|d| (d.id, d.x, d.y)).collect();
        let c = &mut self.companies[k];
        let last = c.post;
        let near = |d: &&(u32, f32, f32)| (d.1 - last.0).hypot(d.2 - last.1);
        let flag = living.iter().find(|d| d.0 == c.hunted).or_else(|| living.iter().filter(|d| near(d) <= ARMY_LINK).min_by(|a, b| near(a).total_cmp(&near(b))));
        let Some(&(id, x, y)) = flag else {
            c.post = c.anchor;
            return None;
        };
        c.hunt = living.iter().map(|d| d.0).collect();
        (c.hunted, c.post) = (id, (x, y));
        Some((x, y))
    }

    /// A company back into its garrisons. (There it turns out again only if
    /// the dead come near.)
    pub(super) fn call_home(&mut self, id: u32) -> Result<(), &'static str> {
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &mut self.companies[k];
        (c.out, c.wall, c.marching, c.sweeping) = (false, None, false, false);
        (c.stops, c.patrol) = (Vec::new(), false);
        self.companies[k].hunt.clear();
        if self.companies[k].formed && !self.strike_camp(k) {
            self.stand_down(k);
        }
        Ok(())
    }

    /// The soldiers of company `from` join company `into`, which is raised to
    /// both their sizes and keeps its name and orders. (Hired swords join
    /// others, not others them.)
    pub(super) fn join_companies(&mut self, into: u32, from: u32) -> Result<(), &'static str> {
        if self.is_crew(into) || self.is_crew(from) {
            return Err(CREW_STAYS);
        }
        let (a, b) = (self.company_at(into).ok_or("NO SUCH COMPANY")?, self.company_at(from).ok_or("NO SUCH COMPANY")?);
        if a == b {
            return Err("PICK ANOTHER COMPANY TO JOIN");
        }
        if self.companies[a].arm.mounted() != self.companies[b].arm.mounted() {
            return Err("RIDERS JOIN ONLY RIDERS");
        }
        let gone = self.companies.remove(self.company_at(from).unwrap_or(b));
        let k = self.company_at(into).ok_or("NO SUCH COMPANY")?;
        for s in self.soldiers.iter_mut().filter(|s| s.company == from) {
            s.company = into;
        }
        let c = &mut self.companies[k];
        c.size = c.size.saturating_add(gone.size);
        c.filling |= gone.filling;
        let mut members = std::mem::take(&mut c.members);
        members.extend(gone.members);
        let front = |id: u32| self.soldiers.iter().find(|s| s.id == id).is_some_and(|s| s.arm.front());
        members.sort_by_key(|&m| !front(m));
        self.companies[k].members = members;
        Ok(())
    }

    /// A company takes recruits again till it is back to the size it was raised to.
    pub(super) fn rehire(&mut self, id: u32) -> Result<(), &'static str> {
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        let c = &mut self.companies[k];
        if c.members.len() >= c.size as usize {
            return Err("IT IS AT FULL STRENGTH");
        }
        c.filling = true;
        if self.debug.instant_garrison {
            self.fill_now(k);
        }
        Ok(())
    }

    /// Disbands a company: its soldiers go home and are let go there -
    /// villagers again, their kit back in the store.
    /// A tower's own crew set to `size` bowmen (`Command::Crew`): none, let
    /// go; raised if it has none; else its company to that size - more
    /// recruited as they can be spared, or the last to join let go.
    pub(super) fn set_crew(&mut self, t: u16, size: u8) -> Result<(), &'static str> {
        if self.buildings.get(t as usize).and_then(|b| b.as_ref()).is_none_or(|b| b.kind() != Kind::Tower) {
            return Err("THAT IS NOT A TOWER");
        }
        let size = size.min(TOWER_ARCHERS as u8);
        match self.companies.iter().position(|c| c.home == t) {
            None if size == 0 => Ok(()),
            None => self.hire(t, size, Arm::Bow).map(|_| ()),
            Some(k) if size == 0 => self.disband_company(self.companies[k].id),
            Some(k) => {
                let c = &mut self.companies[k];
                c.size = size;
                let cut: Vec<u32> = c.members.drain((size as usize).min(c.members.len())..).collect();
                for s in self.soldiers.iter_mut().filter(|s| cut.contains(&s.id)) {
                    s.company = NO_COMPANY;
                }
                if self.debug.instant_garrison {
                    self.fill_now(k);
                }
                Ok(())
            }
        }
    }

    pub(super) fn disband_company(&mut self, id: u32) -> Result<(), &'static str> {
        let k = self.company_at(id).ok_or("NO SUCH COMPANY")?;
        self.companies.remove(k);
        for s in self.soldiers.iter_mut().filter(|s| s.company == id) {
            s.company = NO_COMPANY;
        }
        Ok(())
    }

    /// The nearest of the dead within `reach` of `from`.
    /// Works out again, when the buildings have changed, which squares of
    /// the map lie within RAID_MUSTER of one of the
    /// town's works - its walls, gatehouses, towers and ballistas (`Kind::work`),
    /// or with none, of any building: where a raid gathers (`muster_reach`);
    /// and those within RAID_DISTANCE of any building (`town_near`).
    pub(super) fn keep_town_reach(&mut self) {
        let mark = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i, b.pose.x, b.pose.y))).fold(0u64, |h, (i, x, y)| {
            (h ^ (i as u64) ^ (x.to_bits() as u64) << 21 ^ (y.to_bits() as u64) << 42).wrapping_mul(0x100_0000_01B3)
        });
        if self.town_reach == Some(mark) {
            return;
        }
        let (sq, w) = (TOWN_SQUARE as f32, self.world.size.div_ceil(TOWN_SQUARE));
        // The squares with a building - or of the town's works only - then
        // each of those spread round.
        let squares = |works: bool| {
            let mut built = vec![false; w * w];
            for (x, y) in self.buildings.iter().flatten().filter(|b| !works || b.kind().work()).map(|b| ((b.pose.x / sq) as usize, (b.pose.y / sq) as usize)) {
                if x < w && y < w {
                    built[y * w + x] = true;
                }
            }
            built
        };
        let within = |built: &[bool], reach: f32| {
            let mut near = vec![false; w * w];
            let r = (reach / sq).ceil() as i32;
            for k in (0..w * w).filter(|&k| built[k]) {
                let (bx, by) = ((k % w) as i32, (k / w) as i32);
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (x, y) = (bx + dx, by + dy);
                        if (dx * dx + dy * dy) as f32 * sq * sq <= reach * reach && x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < w {
                            near[y as usize * w + x as usize] = true;
                        }
                    }
                }
            }
            near
        };
        let all = squares(false);
        let works = if self.buildings.iter().flatten().any(|b| b.kind().work()) { squares(true) } else { all.clone() };
        self.muster_reach = within(&works, RAID_MUSTER);
        // (So far round, by a distance over the squares, two sweeps of
        // steps across and aslant: a square for each building's square
        // would be thousands of squares each.)
        let mut far = all.iter().map(|&b| if b { 0.0 } else { f32::MAX }).collect::<Vec<f32>>();
        let steps = [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, std::f32::consts::SQRT_2), (1, -1, std::f32::consts::SQRT_2)];
        for pass in 0..2 {
            for k in 0..w * w {
                let k = if pass == 0 { k } else { w * w - 1 - k };
                let (x, y) = ((k % w) as i32, (k / w) as i32);
                for &(dx, dy, d) in &steps {
                    let (dx, dy) = if pass == 0 { (dx, dy) } else { (-dx, -dy) };
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < w {
                        far[k] = far[k].min(far[ny as usize * w + nx as usize] + d);
                    }
                }
            }
        }
        self.town_near = far.iter().map(|&d| d * sq <= RAID_DISTANCE).collect();
        self.town_reach = Some(mark);
    }

    /// Sets the soldier walking to a store's door (`Duty::Refill`).
    fn to_store(&mut self, s: &mut Soldier, store: u16) {
        let Some(door) = self.buildings[store as usize].as_ref().map(|b| b.door_px()) else { return };
        let mut path = std::mem::take(&mut s.path);
        self.route_to(store, (s.x, s.y), door, s.id, &mut path);
        (s.path, s.next, s.duty, s.store) = (path, 0, Duty::Refill, store);
    }

    /// Where a bowman with an empty quiver runs for arrows (`ARROW_RUN`):
    /// the nearest store holding some - not a tower's or a ballista's -
    /// whose door is within ARROW_RUN, with the way there clear of the dead
    /// (`way_clear`); with none of the dead within GUARD_REACH, the nearest
    /// anywhere with the way clear. None: nowhere for now.
    fn quiver_store(&self, s: &Soldier) -> Option<u16> {
        let quiet = !self.dead_near(s.x, s.y, GUARD_REACH);
        let mut stores: Vec<(f32, u16, (f32, f32))> = self
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let door = b.as_ref().filter(|b| b.built && b.kind().is_store() && !crew_post(b.kind()) && Cargo::QUIVER.iter().any(|&c| b.goods[c as usize] > 0))?.door_px();
                Some(((door.0 - s.x).hypot(door.1 - s.y), i as u16, door))
            })
            .filter(|&(d, ..)| quiet || d <= ARROW_RUN)
            .collect();
        stores.sort_by(|a, b| a.0.total_cmp(&b.0));
        stores.into_iter().find(|&(.., door)| self.way_clear((s.x, s.y), door)).map(|(_, i, _)| i)
    }

    /// None of the dead within ARROW_RUN_CLEAR of the way from `from`
    /// straight to `to`, nor of `to` itself - those behind `from`, the way
    /// leading off from them (beyond the wall a bowman comes down from),
    /// not counted.
    pub(super) fn way_clear(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        !self.skeletons.iter().any(|d| {
            let t = ((d.x - from.0) * dx + (d.y - from.1) * dy) / len2;
            if t < 0.0 {
                return false;
            }
            let t = t.min(1.0);
            (d.x - from.0 - t * dx).hypot(d.y - from.1 - t * dy) < ARROW_RUN_CLEAR
        })
    }

    pub(super) fn quarry(&self, reach: f32, from: (f32, f32), fliers: bool) -> Option<(f32, f32)> {
        self.skeletons.iter().filter(|d| fliers || !d.kind.flies()).map(|d| (d.x, d.y)).filter(|d| (d.0 - from.0).hypot(d.1 - from.1) < reach).min_by(|a, b| (a.0 - from.0).hypot(a.1 - from.1).total_cmp(&(b.0 - from.0).hypot(b.1 - from.1)))
    }

    /// What company `k`, keeping the ground round `base` - on guard, its
    /// post; at home, its garrison's door - does about the dead, standing at
    /// `anchor` and marching at `pace` (the owner, 2026-11-29: "they wait
    /// for enemies across rivvers and dont run stupidily away"). Those
    /// close by - within a bow's reach - it fights, if it can walk to them
    /// without a way round: not one in the water, nor over it. The rest it
    /// waits for on their way (`lie_in_wait`), looked at afresh every
    /// GUARD_RETHINK ticks. None: none of the dead comes into its ground.
    fn guard_aim(&mut self, k: usize, base: (f32, f32), anchor: (f32, f32), pace: f32, shoots: bool, bows: bool) -> Aim {
        let tick = self.clock.tick;
        // (None of the dead near: nothing to work out.)
        if self.quarry(GUARD_REACH + GUARD_LOOK, base, shoots).is_none() {
            let c = &mut self.companies[k];
            (c.lie, c.lie_at) = (None, None);
            return Aim::None;
        }
        // Its ground: made afresh when its spot moved, or now and then.
        let c = CELL as f32;
        let from = ((base.0 / c).floor() as i32, (base.1 / c).floor() as i32);
        let ground = match self.companies[k].ground.take() {
            Some(g) if g.from == from && g.gated == bows && tick < g.made + GUARD_GROUND_TICKS => g,
            _ => {
                // (A company of bowmen's stops at the gatehouses: `bow_aim`.)
                let gates: Vec<Pose> = if bows { self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Gate).map(|b| b.pose).collect() } else { Vec::new() };
                Ground::new(&self.nav, base, tick, bows, &gates)
            }
        };
        let aim = if bows { self.bow_aim(k, &ground, base, anchor) } else { self.aim_in(k, &ground, base, anchor, pace, shoots) };
        self.companies[k].ground = Some(ground);
        aim
    }

    fn aim_in(&mut self, k: usize, ground: &Ground, base: (f32, f32), anchor: (f32, f32), pace: f32, shoots: bool) -> Aim {
        // Close by: the nearest it walks to about as straight as it lies.
        let from = ground.walk(anchor.0, anchor.1).unwrap_or_else(|| (anchor.0 - base.0).hypot(anchor.1 - base.1));
        let on_foot = |x: f32, y: f32| {
            let straight = (x - anchor.0).hypot(y - anchor.1);
            ground.walk(x, y).is_some_and(|w| w <= from + straight * 1.5 + 2.0 * CELL as f32)
        };
        let close = self
            .skeletons
            .iter()
            .filter(|d| (shoots || !d.kind.flies()) && (d.x - anchor.0).hypot(d.y - anchor.1) < BOW_RANGE && on_foot(d.x, d.y))
            .min_by(|a, b| (a.x - anchor.0).hypot(a.y - anchor.1).total_cmp(&(b.x - anchor.0).hypot(b.y - anchor.1)));
        if let Some(d) = close {
            return Aim::Fight((d.x, d.y));
        }
        // The rest, on their way: kept between looks, and unless the new
        // place is GUARD_SHIFT from it (or its spot moved).
        let tick = self.clock.tick;
        let c = &self.companies[k];
        let kept = c.lie.filter(|l| l.base == base);
        if c.lie_at.is_some_and(|at| tick < at + GUARD_RETHINK) {
            return kept.map_or(Aim::None, Aim::Wait);
        }
        let lie = self.lie_in_wait(ground, base, anchor, pace).map(|new| match kept {
            Some(old) if (old.at.0 - new.at.0).hypot(old.at.1 - new.at.1) < GUARD_SHIFT => Lie { look: new.look, ..old },
            _ => new,
        });
        let c = &mut self.companies[k];
        (c.lie, c.lie_at) = (lie, Some(tick));
        lie.map_or(Aim::None, Aim::Wait)
    }

    /// Where a company keeping `ground` round `base`, at `anchor`, waits
    /// for the dead (the owner, 2026-11-29: "calculate the enemies position
    /// based on when our soldiers will reach them, and where the enemy will
    /// be at that time"). Each of the dead near - the GUARD_TRACED nearest
    /// cells of them, a raid's head - is followed ahead along its way, the
    /// way the dead go from cell to cell (`way_at`), at its own pace and
    /// slower wading, with when it will be at each cell. Of the cells on
    /// its way that lie in the ground (dry: soldiers stand there) and that
    /// the company gets to first, the nearest `base` as walked is where to
    /// meet it - `base` itself for a way that runs within GUARD_SLACK of it:
    /// it stands and lets them come; else where their way passes nearest,
    /// to cut them off. Of the dead, the one it would meet soonest. One at
    /// work on something - a building, one of the living - or already in
    /// the town, or with no way known, is met where it is; so is one of the
    /// lairs' or the free bands' out (`Lair::awake`): they keep to their own
    /// ground and never come along the raids' way (the owner, 2026-12-06:
    /// militia on guard in town went out to its edge after wanderers 800 px
    /// off, never to come - "i want them to stay on the line i drew"). Those in the
    /// air are not gone after: they outfly a company, and its bows shoot
    /// them as they come (`aim_in`). None: no way of theirs comes into the
    /// ground.
    fn lie_in_wait(&self, ground: &Ground, base: (f32, f32), anchor: (f32, f32), pace: f32) -> Option<Lie> {
        let c = CELL as f32;
        let cell = |x: f32, y: f32| ((x / c).floor() as i32, (y / c).floor() as i32);
        let from = ground.walk(anchor.0, anchor.1).unwrap_or_else(|| (anchor.0 - base.0).hypot(anchor.1 - base.1));
        // (Its march there: as straight as it lies, or round by `base` at the most.)
        let ours = |at: (f32, f32), walk: f32| (from + walk).min((at.0 - anchor.0).hypot(at.1 - anchor.1) * 1.5) / pace.max(0.01);
        let reach = GUARD_REACH + GUARD_LOOK;
        let mut near: Vec<(f32, (i32, i32), usize)> = (0..self.skeletons.len())
            .map(|i| (i, &self.skeletons[i]))
            .filter(|(_, d)| !d.kind.flies())
            .map(|(i, d)| ((d.x - base.0).hypot(d.y - base.1), cell(d.x, d.y), i))
            .filter(|&(r, ..)| r < reach)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
        let mut seen = std::collections::HashSet::new();
        near.retain(|&(_, at, _)| seen.insert(at));
        near.truncate(GUARD_TRACED);
        let wild: std::collections::HashSet<u32> = self.lairs.iter().flat_map(|l| l.awake.iter().copied()).collect();
        // (When we would meet, how far from `base`, where, and the one met.)
        let mut best: Option<(f32, f32, (f32, f32), usize)> = None;
        for &(_, (mut cx, mut cy), i) in &near {
            let d = &self.skeletons[i];
            let way = self.way_at(cx, cy);
            let busy = d.prey != super::dead::Prey::None || d.lured.is_some() || d.reached || way == DIR_NONE || way == DIR_GOAL || wild.contains(&d.id);
            let speed = super::dead::speed_of(d.kind);
            let wade = if d.giant() { GIANT_WADE_PACE } else { MOAT_WADE_PACE };
            // Its own best: the cell of its way nearest `base`.
            let mut mine: Option<(f32, f32, (f32, f32))> = None;
            let mut t = 0.0f32;
            for _ in 0..if busy { 1 } else { GUARD_TRACE } {
                let at = if busy { (d.x, d.y) } else { (cx as f32 * c + c / 2.0, cy as f32 * c + c / 2.0) };
                if let Some(walk) = ground.walk(at.0, at.1).filter(|&w| w <= GUARD_REACH) {
                    let there = ours(at, walk);
                    // (One at work stays where it is: met when we get there.)
                    let when = if busy { there } else { t };
                    if there <= when && mine.is_none_or(|m| walk < m.1) {
                        mine = Some((when, walk, at));
                    }
                }
                let way = self.way_at(cx, cy);
                let Some(&(dx, dy)) = DIRS.get(way as usize).filter(|_| way != DIR_NONE && way != DIR_GOAL && !busy) else { break };
                let step = if dx != 0 && dy != 0 { c * std::f32::consts::SQRT_2 } else { c };
                let wet = self.nav.river_at(cx, cy) || self.nav.stream_at(cx, cy);
                t += step / (speed * if wet { wade } else { 1.0 });
                (cx, cy) = (cx + dx, cy + dy);
            }
            if let Some((when, walk, at)) = mine
                && best.is_none_or(|b| (when, walk) < (b.0, b.1))
            {
                best = Some((when, walk, at, i));
            }
        }
        let (_, walk, at, i) = best?;
        let at = if walk <= GUARD_SLACK { base } else { at };
        Some(Lie { at, look: (self.skeletons[i].x, self.skeletons[i].y), base })
    }

    /// What a company of bowmen alone, keeping the ground round `base`,
    /// does about the dead, standing at `anchor` (the owner, 2026-11-30:
    /// "they will not path threw the gate ... they can move inside the
    /// wall, but should not move if it is not realy needed, if the enemy is
    /// pathing into there range then just hold where they stand"). Its
    /// ground stops at the gatehouses (`Ground::new`). Any of the dead in
    /// its bows' reach: it stands and shoots (`Aim::Fight`, no step toward
    /// them: `step_companies`). One whose way brings it within reach: it
    /// stands where it is. Else to the nearest place in its ground that
    /// has the nearest of them in reach, clear of the other companies
    /// (`bow_place`). Looked at afresh every GUARD_RETHINK ticks. Off its
    /// post it stands, to shoot or to wait, only COMPANY_ROOM clear of the
    /// other companies; else it goes on to its place. (One that stopped
    /// on its way as the dead came in reach stood 30 px from the next,
    /// 2026-12-01. At its post, where it was put, it stands all the same.)
    fn bow_aim(&mut self, k: usize, ground: &Ground, base: (f32, f32), anchor: (f32, f32)) -> Aim {
        let stands = (anchor.0 - base.0).hypot(anchor.1 - base.1) < 3.0 || self.roomy(k, anchor);
        if stands && let Some(d) = self.quarry(BOW_RANGE, anchor, true) {
            return Aim::Fight(d);
        }
        let tick = self.clock.tick;
        let c = &self.companies[k];
        if c.lie_at.is_some_and(|at| tick < at + GUARD_RETHINK) {
            return c.lie.filter(|l| l.base == base).map_or(Aim::None, Aim::Wait);
        }
        let lie = self.bow_place(k, ground, base, anchor, stands);
        let c = &mut self.companies[k];
        (c.lie, c.lie_at) = (lie, Some(tick));
        lie.map_or(Aim::None, Aim::Wait)
    }

    /// Is `at` COMPANY_ROOM clear of the companies but `k` - where they
    /// stand, and where they are going?
    fn roomy(&self, k: usize, at: (f32, f32)) -> bool {
        self.companies
            .iter()
            .enumerate()
            .filter(|&(j, o)| j != k && o.formed)
            .flat_map(|(_, o)| [Some(o.anchor), o.lie.map(|l| l.at)])
            .flatten()
            .all(|o| (o.0 - at.0).hypot(o.1 - at.1) >= COMPANY_ROOM)
    }

    /// `bow_aim`'s place: `anchor` if it `stands` there and the way of one
    /// of the GUARD_TRACED nearest of the dead runs within BOW_STAND of it;
    /// else the cell of the
    /// ground (walked no further than GUARD_REACH) nearest `anchor` with
    /// the nearest of the dead within BOW_STAND, none of the other
    /// companies out - where they stand, or where they are going - within
    /// COMPANY_ROOM of it. None: none of the dead near, or no such place.
    fn bow_place(&self, k: usize, ground: &Ground, base: (f32, f32), anchor: (f32, f32), stands: bool) -> Option<Lie> {
        let c = CELL as f32;
        let mut near: Vec<(f32, usize)> = (0..self.skeletons.len())
            .filter(|&i| !self.skeletons[i].kind.flies())
            .map(|i| ((self.skeletons[i].x - base.0).hypot(self.skeletons[i].y - base.1), i))
            .filter(|&(r, _)| r < GUARD_REACH + GUARD_LOOK)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(GUARD_TRACED);
        let first = *near.first()?;
        let look = |i: usize| (self.skeletons[i].x, self.skeletons[i].y);
        // Coming into reach on its way: stand.
        for &(_, i) in near.iter().filter(|_| stands) {
            let d = &self.skeletons[i];
            let (mut cx, mut cy) = ((d.x / c).floor() as i32, (d.y / c).floor() as i32);
            for _ in 0..GUARD_TRACE {
                if (cx as f32 * c + c / 2.0 - anchor.0).hypot(cy as f32 * c + c / 2.0 - anchor.1) < BOW_STAND {
                    return Some(Lie { at: anchor, look: look(i), base });
                }
                let way = self.way_at(cx, cy);
                let Some(&(dx, dy)) = DIRS.get(way as usize).filter(|_| way != DIR_NONE && way != DIR_GOAL) else { break };
                (cx, cy) = (cx + dx, cy + dy);
            }
        }
        // Else along its ground to have the nearest in reach.
        let (tx, ty) = look(first.1);
        // (The others where they stand and where they are going.)
        let others: Vec<(f32, f32)> = self.companies.iter().enumerate().filter(|&(j, o)| j != k && o.formed).flat_map(|(_, o)| [Some(o.anchor), o.lie.map(|l| l.at)]).flatten().collect();
        // (Nor one the straight way to which passes one of them by, where it
        // stands, within COMPANY_ROOM: one sent on past the next, to the
        // dead beyond it, went by it 29 px off - 2026-12-01.)
        let standing: Vec<(f32, f32)> = self.companies.iter().enumerate().filter(|&(j, o)| j != k && o.formed).map(|(_, o)| o.anchor).collect();
        let by = |to: (f32, f32), o: (f32, f32)| {
            let (dx, dy) = (to.0 - anchor.0, to.1 - anchor.1);
            let t = (((o.0 - anchor.0) * dx + (o.1 - anchor.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
            (anchor.0 + dx * t - o.0).hypot(anchor.1 + dy * t - o.1)
        };
        let r = (BOW_STAND / c).ceil() as i32;
        let (mx, my) = ((tx / c).floor() as i32, (ty / c).floor() as i32);
        (-r..=r)
            .flat_map(|dy| (-r..=r).map(move |dx| (mx + dx, my + dy)))
            .map(|(cx, cy)| (cx as f32 * c + c / 2.0, cy as f32 * c + c / 2.0))
            .filter(|&(x, y)| (x - tx).hypot(y - ty) < BOW_STAND && ground.walk(x, y).is_some_and(|w| w <= GUARD_REACH))
            .filter(|&(x, y)| others.iter().all(|o| (o.0 - x).hypot(o.1 - y) >= COMPANY_ROOM))
            .filter(|&(x, y)| standing.iter().all(|&o| by((x, y), o) >= COMPANY_ROOM))
            .min_by(|a, b| (a.0 - anchor.0).hypot(a.1 - anchor.1).total_cmp(&(b.0 - anchor.0).hypot(b.1 - anchor.1)))
            .map(|at| Lie { at, look: (tx, ty), base })
    }

    /// Can a soldier walk straight from one point to another - nothing in
    /// the way the soldiers' grid shuts (a river, a lake, a house): not
    /// round by a bridge?
    fn open_walk(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        let c = CELL as f32;
        let d = (to.0 - from.0).hypot(to.1 - from.1);
        let steps = (d / 2.0).ceil().max(1.0) as i32;
        (1..=steps).all(|k| {
            let t = k as f32 / steps as f32;
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            self.nav.wade_at((x / c).floor() as i32, (y / c).floor() as i32) != 0
        })
    }

    /// Moves every company. One at home turns out when the dead come within
    /// GUARD_REACH of its garrison, and goes back in when they are gone. One
    /// out of doors calls its soldiers out to it, musters till all are in
    /// their places (or MUSTER_TICKS have gone by), and then by its order
    /// goes out toward the nearest of the dead - halting when they are
    /// near, the front line close up, bowmen alone at a distance - or keeps
    /// to its post.
    fn step_companies(&mut self) {
        let index: std::collections::HashMap<u32, usize> = self.soldiers.iter().enumerate().map(|(i, s)| (s.id, i)).collect();
        let mut k = 0;
        while k < self.companies.len() {
            let c = &mut self.companies[k];
            // (The man behind steps up into a place come free: everyone after
            // it moved along one till 2026-12-04, whole ranks on the move at
            // every one fallen. On a wall they move along it, as before.)
            let strong = c.members.len();
            if c.wall.is_some() {
                c.members.retain(|id| index.contains_key(id));
            }
            while let Some(i) = c.members.iter().position(|id| !index.contains_key(id)) {
                close_up(&mut c.members, c.front, c.rank as usize, i);
                c.front -= (i < c.front) as usize;
            }
            if c.members.len() < strong {
                c.members.sort_by_key(|id| !self.soldiers[index[id]].arm.front());
            }
            c.front = c.members.iter().filter(|id| self.soldiers[index[id]].arm.front()).count();
            // (A tower's or a ballista's crew keeps to it: `step_soldiers`.)
            let home = c.home;
            if self.buildings.get(home as usize).and_then(|b| b.as_ref()).is_some_and(|b| crew_post(b.kind())) {
                k += 1;
                continue;
            }
            let door = self.buildings.get(c.home as usize).and_then(|b| b.as_ref()).map(|b| b.door_px());
            let Some(door) = door else {
                k += 1;
                continue;
            };
            if c.members.is_empty() {
                k += 1;
                continue;
            }
            // (Only a company that shoots goes after the dead in the air.)
            let shoots = c.members.iter().any(|id| self.soldiers[index[id]].arm.bow());
            // (A company of bowmen alone keeps its ground its own way: `bow_aim`.)
            let bows = c.members.iter().all(|id| self.soldiers[index[id]].arm.bow());
            if !c.formed {
                // At home: out against the dead that come near - close by,
                // or whose way comes into the ground round its garrison as
                // soldiers walk (`guard_aim`; since 2026-11-29: within
                // GUARD_REACH as the crow flies before, the dead over a
                // river too).
                let pace = self.march_pace(k, &index);
                let near = match self.guard_aim(k, door, door, pace, shoots, bows) {
                    Aim::Fight(d) => Some(d),
                    Aim::Wait(lie) => Some(lie.look),
                    Aim::None => None,
                };
                if let Some(d) = near {
                    let c = &mut self.companies[k];
                    let (dx, dy) = (d.0 - door.0, d.1 - door.1);
                    let l = dx.hypot(dy).max(0.01);
                    (c.formed, c.anchor, c.post, c.facing, c.field) = (true, door, door, (dx / l, dy / l), None);
                    c.mustering = Some(self.clock.tick);
                } else {
                    k += 1;
                    continue;
                }
            }
            self.call_out(k, &index);
            if self.companies[k].wall.is_some() {
                self.keep_to_wall(k, &index);
                k += 1;
                continue;
            }
            // (The land explored changes once every EXPLORE_TICKS.)
            if (self.companies[k].marching || self.companies[k].sweeping) && self.clock.tick.is_multiple_of(EXPLORE_TICKS) {
                self.keep_to_ground(k);
            }
            let c = &self.companies[k];
            // (On the march, struck: it fights back - and only then: the
            // owner, 2026-12-05.)
            let fights_back = c.marching && c.back == Back::No && self.clock.tick < c.struck + FIGHT_BACK_TICKS;
            let (order, out, post, anchor, marching, sweeping) = (c.order, c.out, c.post, c.anchor, c.marching && !fights_back, c.sweeping || fights_back);
            // (Moving back: a step back slower, a fall back faster.)
            let pace = self.march_pace(k, &index) * c.back.pace();
            // Keeping its ground - on guard round its post, at home round
            // its garrison's door: it fights the dead close by that it can
            // walk to, and waits for the rest on their way where it comes
            // nearest (`guard_aim`; the owner, 2026-11-29). On the march
            // where the player sent it: to its post, the dead or not (its
            // bows shoot in passing: `fight`).
            // After an enemy army (`keep_hunt`): whatever of the dead it
            // meets within a bow's reach first, then on after the army.
            let hunt = if marching { None } else { self.keep_hunt(k, shoots) };
            let hunting = hunt.is_some();
            let (target, lie) = if marching {
                (None, None)
            } else if let Some(army) = hunt {
                (self.quarry(BOW_RANGE, anchor, shoots).or(Some(army)), None)
            } else if sweeping {
                // (Those it can walk straight to: never round by a bridge.)
                (self.nearest_on_foot(anchor.0, anchor.1, BOW_RANGE).map(|d| (self.skeletons[d].x, self.skeletons[d].y)), None)
            } else if !out || order == Order::Guard {
                match self.guard_aim(k, if out { post } else { door }, anchor, pace, shoots, bows) {
                    Aim::Fight(d) => (Some(d), None),
                    Aim::Wait(lie) => (None, Some(lie)),
                    Aim::None => (None, None),
                }
            } else {
                let target = match order {
                    Order::Attack => self.quarry(f32::MAX, anchor, shoots),
                    _ => None,
                };
                // None to attack: they stand where they are, still on attack -
                // out after the next of the dead to come (the owner, 2026-11-21:
                // before, they were put on hold, so an attack ordered with none
                // of the dead about turned to hold at once).
                if order == Order::Attack && target.is_none() {
                    let c = &mut self.companies[k];
                    c.post = c.anchor;
                }
                // Holding, or none in reach: the dead come to them, or not at all.
                (target.or_else(|| self.quarry(BOW_RANGE, anchor, shoots)), None)
            };
            let members: Vec<&Soldier> = self.companies[k].members.iter().map(|id| &self.soldiers[index[id]]).collect();
            let front = members.iter().any(|s| s.arm.front());
            let Some(target) = target else {
                // Nothing to fight: to where it waits for the dead on their
                // way, facing them; else to its post - to stand there, or in.
                // (Raiders: their charge over.)
                let c = &mut self.companies[k];
                (c.mustering, c.charge, c.rest_till, c.hemmed) = (None, None, 0, false);
                let to = lie.map_or(c.post, |l| l.at);
                let away = (anchor.0 - to.0).hypot(anchor.1 - to.1);
                // (There: on to its next stop; at the last, its order again.)
                if away <= 2.0 && (c.marching || c.sweeping) && !c.stops.is_empty() {
                    let next = c.stops.remove(0);
                    if c.patrol {
                        c.stops.push(c.post);
                    }
                    c.post = next;
                    k += 1;
                    continue;
                }
                c.marching &= away > 2.0;
                c.sweeping &= away > 2.0;
                if !c.marching {
                    c.back = Back::No;
                }
                if away > 2.0 {
                    // (Moving back, its ranks keep the way they face, and
                    // it stops for nothing - its bows neither.)
                    let back = c.marching && c.back != Back::No;
                    if !back {
                        let (dx, dy) = (to.0 - anchor.0, to.1 - anchor.1);
                        c.facing = (dx / away, dy / away);
                    }
                    if back || !self.halts_to_shoot(k, &index) {
                        self.advance(k, to, pace);
                    }
                } else if let Some(l) = lie {
                    let (dx, dy) = (l.look.0 - anchor.0, l.look.1 - anchor.1);
                    let d = dx.hypot(dy);
                    if d > 0.5 {
                        c.facing = (dx / d, dy / d);
                    }
                } else if out {
                    // At its post, to the pixel: its soldiers stand where the
                    // line drawn out showed them, facing the way it was drawn.
                    c.anchor = c.post;
                    c.facing = c.stand.unwrap_or(c.facing);
                } else if !self.strike_camp(k) {
                    self.stand_down(k);
                }
                k += 1;
                continue;
            };
            // Holding: they face the dead but do not move off their ground.
            let holding = out && self.companies[k].order == Order::Hold && !hunting && !sweeping;
            let (dx, dy) = (target.0 - anchor.0, target.1 - anchor.1);
            let d = dx.hypot(dy).max(0.01);
            if let Some(since) = self.companies[k].mustering {
                // Formed up, facing the dead, before setting out. (Those away
                // for arrows or their kit are not waited for: 2026-12-04.)
                let formed = self.companies[k].members.iter().enumerate().all(|(place, id)| {
                    let at = self.place_in(k, place);
                    let s = &self.soldiers[index[id]];
                    matches!(s.duty, Duty::Refill | Duty::ToCart | Duty::ToKit | Duty::ToGarrison) || s.duty == Duty::Line && (s.x - at.0).hypot(s.y - at.1) < 6.0
                });
                self.companies[k].facing = (dx / d, dy / d);
                if formed || self.clock.tick >= since + MUSTER_TICKS {
                    self.companies[k].mustering = None;
                }
                k += 1;
                continue;
            }
            // Raiders charge (`ride_charge`).
            if self.companies[k].arm.mounted() {
                if holding {
                    // (Put on HOLD mid-charge: they rein in where they are.)
                    let c = &mut self.companies[k];
                    (c.charge, c.rest_till) = (None, 0);
                } else if self.ride_charge(k, target, &index) {
                    k += 1;
                    continue;
                }
            }
            let members: Vec<&Soldier> = self.companies[k].members.iter().map(|id| &self.soldiers[index[id]]).collect();
            // (A line of blades halts with the dead in reach of its men, who
            // break from it to fight, and does not wheel about while they
            // do: `fight`.)
            let blades = members.iter().any(|s| s.arm == Arm::Sword);
            // (Bowmen alone keeping their ground stand where the dead came
            // into reach: `bow_aim`; the owner, 2026-11-30.)
            let keeping = (!out || order == Order::Guard) && !hunting && !sweeping;
            let hold = if blades { ENGAGE_RANGE / 2.0 } else if front { FRONT_HOLD } else if keeping { f32::INFINITY } else { BOW_RANGE * 0.7 };
            if !blades || d > ENGAGE_RANGE {
                self.face_the_dead(k, target);
            }
            if holding {
            } else if d > hold && !self.halts_to_shoot(k, &index) {
                self.advance(k, target, pace);
            }
            k += 1;
        }
    }

    /// A company of raiders against the dead at `target` (the owner,
    /// 2026-12-16): within CHARGE_FROM it stands CHARGE_REST to shoot, then
    /// charges at the gallop straight through them to the open ground
    /// CHARGE_THROUGH beyond (`charge_ground`), wheels about there and stands
    /// CHARGE_REST again, and charges back; its riders strike each of the
    /// dead they ride by once a pass (`ride`). With no open ground beyond,
    /// it is hemmed in: in with the sword (false, the company moves as a
    /// line of blades). True when it has moved this tick.
    fn ride_charge(&mut self, k: usize, target: (f32, f32), index: &std::collections::HashMap<u32, usize>) -> bool {
        let tick = self.clock.tick;
        let c = &self.companies[k];
        let anchor = c.anchor;
        let (dx, dy) = (target.0 - anchor.0, target.1 - anchor.1);
        let d = dx.hypot(dy).max(0.01);
        if let Some(to) = c.charge {
            if (to.0 - anchor.0).hypot(to.1 - anchor.1) < 3.0 || tick >= c.charge_from + CHARGE_TICKS {
                let c = &mut self.companies[k];
                (c.charge, c.rest_till, c.facing) = (None, tick + CHARGE_REST, (dx / d, dy / d));
                return true;
            }
            // (At the pace of the slowest: an unfed horse gallops at a walk.)
            let fed = c.members.iter().all(|id| self.soldiers[index[id]].horse_fed);
            let pace = SOLDIER_SPEED * if fed { CHARGE_PACE } else { 1.0 } * COMPANY_PACE;
            // (Straight there: the way was open when it set off.)
            let (wx, wy) = (to.0 - anchor.0, to.1 - anchor.1);
            let w = wx.hypot(wy).max(0.01);
            let step = pace.min(w);
            self.companies[k].anchor = (anchor.0 + wx / w * step, anchor.1 + wy / w * step);
            return true;
        }
        if d >= CHARGE_FROM {
            self.companies[k].rest_till = 0;
            return false;
        }
        let c = &mut self.companies[k];
        if c.rest_till == 0 {
            c.rest_till = tick + CHARGE_REST;
        }
        if tick < c.rest_till {
            c.facing = (dx / d, dy / d);
            return true;
        }
        // Through the dead before it, as wide as its front and CHARGE_DEPTH
        // deep, to CHARGE_THROUGH beyond the last of them.
        let (ux, uy) = (dx / d, dy / d);
        let wide = c.rank as f32 * 5.0 * RIDER_ROOM / 2.0;
        let deep = self.skeletons.iter().filter(|s| s.hp > 0 && !s.aloft()).map(|s| (s.x - anchor.0, s.y - anchor.1)).map(|(x, y)| (x * ux + y * uy, (y * ux - x * uy).abs())).filter(|&(along, off)| along > 0.0 && along < CHARGE_DEPTH && off < wide).map(|(along, _)| along).fold(d, f32::max);
        let beyond = |far: f32| (anchor.0 + ux * (deep + far), anchor.1 + uy * (deep + far));
        let to = [CHARGE_THROUGH, CHARGE_THROUGH / 2.0, 0.0].into_iter().map(beyond).find(|&to| self.standable(to).is_ok() && self.open_walk(anchor, to));
        let c = &mut self.companies[k];
        c.hemmed = to.is_none();
        let Some(to) = to else { return false };
        (c.charge, c.charge_from, c.pass, c.facing) = (Some(to), tick, c.pass.wrapping_add(1), (dx / d, dy / d));
        true
    }

    /// A raider at their place in company `k` (`fight`), `was` where they
    /// stood before this tick's step: at the gallop, each of the dead on the
    /// ground within CHARGE_REACH of the way they rode struck for
    /// CHARGE_HIT, once a pass and no more than CHARGE_MOST; standing, the sword on one within reach,
    /// else a weak arrow at one within RAIDER_RANGE every RAIDER_SHOT.
    fn ride(&mut self, s: &mut Soldier, k: usize, was: (f32, f32)) {
        let c = &self.companies[k];
        let (charging, pass, facing) = (c.charge.is_some(), c.pass, c.facing);
        if charging {
            if s.pass != pass {
                (s.pass, s.rode) = (pass, Vec::new());
            }
            s.look = (s.x + facing.0 * 10.0, s.y + facing.1 * 10.0);
            let more = self.fights_harder(s);
            let mut struck = false;
            for d in 0..self.skeletons.len() {
                let dead = &self.skeletons[d];
                if s.rode.len() >= CHARGE_MOST || dead.hp == 0 || dead.aloft() || s.rode.contains(&dead.id) || off_way(was, (s.x, s.y), (dead.x, dead.y)) > CHARGE_REACH {
                    continue;
                }
                s.rode.push(dead.id);
                let hit = self.hit(CHARGE_HIT, more);
                if self.strike_dead(d, hit, NONE) {
                    s.train_for(KILL_TRAIN_TICKS as f32, self.drill_tick());
                }
                struck = true;
            }
            if struck {
                self.hear(Noise::Sword, s.x, s.y);
                s.fought = 0;
            }
            return;
        }
        let near = self.nearest_dead(s.x, s.y, SWORD_REACH, false);
        let shot = if near.is_none() && s.arrows > 0 { self.nearest_dead(s.x, s.y, RAIDER_RANGE, true) } else { None };
        let Some(k) = near.or(shot) else {
            s.look = (s.x + facing.0 * 10.0, s.y + facing.1 * 10.0);
            return;
        };
        let (tx, ty) = (self.skeletons[k].x, self.skeletons[k].y);
        s.look = (tx, ty);
        if s.cool > 0 {
            return;
        }
        let more = self.fights_harder(s);
        if near.is_some() {
            let hit = self.hit(SWORD_HIT, more);
            if self.strike_dead(k, hit, NONE) {
                s.train_for(KILL_TRAIN_TICKS as f32, self.drill_tick());
            }
            self.hear(Noise::Sword, tx, ty);
            (s.cool, s.fought) = (SWORD_SWING, 0);
        } else {
            let aim = self.lead(k, (s.x, s.y), self.arrow_speed(s));
            self.loose(s, aim);
            s.cool = RAIDER_SHOT;
        }
    }

    /// Company `k`, in a fight with the one of the dead at `nearest`, faces
    /// the middle of them - those on the ground no more than half a bow's
    /// reach further from it than that one - turning only when they are
    /// more than FACE_TURN off the way it faces (2026-12-16: it wheeled
    /// after the nearest, a flanker turning the whole line, its bowmen
    /// walking to their new places, not shooting).
    fn face_the_dead(&mut self, k: usize, nearest: (f32, f32)) {
        let at = self.companies[k].anchor;
        let reach = (nearest.0 - at.0).hypot(nearest.1 - at.1) + BOW_RANGE / 2.0;
        let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
        for d in self.skeletons.iter().filter(|d| !d.kind.flies() && (d.x - at.0).hypot(d.y - at.1) < reach) {
            (sx, sy, n) = (sx + d.x, sy + d.y, n + 1.0);
        }
        let middle = if n > 0.0 { (sx / n, sy / n) } else { nearest };
        let c = &mut self.companies[k];
        let (dx, dy) = (middle.0 - c.anchor.0, middle.1 - c.anchor.1);
        let d = dx.hypot(dy);
        if d > 0.5 && (dx * c.facing.0 + dy * c.facing.1) / d < FACE_TURN {
            c.facing = (dx / d, dy / d);
        }
    }

    /// Does company `k`, about to walk on, stand this tick for its bows to
    /// loose (`Company::halts_till`)? Bowmen with arrows and the dead
    /// within a bow's reach of its middle: it stands BOW_HALT_TICKS, then
    /// walks the rest of SHOOT_TICKS whatever comes, then looks again.
    fn halts_to_shoot(&mut self, k: usize, index: &std::collections::HashMap<u32, usize>) -> bool {
        let tick = self.clock.tick;
        let c = &self.companies[k];
        if !c.arm.bow() || tick < c.walks_till && tick >= c.halts_till {
            return false;
        }
        if tick < c.halts_till {
            return true;
        }
        let armed = c.members.iter().any(|id| index.get(id).is_some_and(|&i| self.soldiers[i].duty == Duty::Line && self.soldiers[i].arrows > 0));
        if !armed || self.nearest_dead(c.anchor.0, c.anchor.1, BOW_RANGE, true).is_none() {
            return false;
        }
        let c = &mut self.companies[k];
        c.halts_till = tick + BOW_HALT_TICKS;
        c.walks_till = tick + SHOOT_TICKS as u64;
        true
    }

    /// The soldiers of company `k` at their garrison come out of its door,
    /// on a way to where the company stands; those walking home turn back.
    /// (New recruits fetch their arrows and armour first.)
    fn call_out(&mut self, k: usize, index: &std::collections::HashMap<u32, usize>) {
        let anchor = self.companies[k].anchor;
        for m in 0..self.companies[k].members.len() {
            let i = index[&self.companies[k].members[m]];
            let (duty, drilling, recruit, g, id) = {
                let s = &self.soldiers[i];
                (s.duty, s.drilling, s.recruit, s.garrison, s.id)
            };
            match duty {
                Duty::Garrison if !drilling => {
                    let Some(door) = self.buildings.get(g as usize).and_then(|b| b.as_ref()).map(|b| b.door_px()) else { continue };
                    let mut path = std::mem::take(&mut self.soldiers[i].path);
                    let field = self.fields.get(g as usize).and_then(|f| f.as_ref());
                    if !field.is_some_and(|f| self.nav.route(f, anchor, anchor, true, id, STRAY, &mut path)) {
                        path.clear();
                    }
                    let s = &mut self.soldiers[i];
                    (s.x, s.y, s.duty, s.path, s.next) = (door.0, door.1, Duty::Line, path, 0);
                }
                // (At the training ground or the alehouse, or on the way: from there.)
                Duty::ToGarrison | Duty::Train | Duty::Ale if !recruit => {
                    let s = &mut self.soldiers[i];
                    (s.duty, s.next, s.drilling) = (Duty::Line, 0, false);
                    s.path.clear();
                }
                _ => {}
            }
        }
    }

    /// One step of the company's front toward `target`, by its own flow
    /// field, made afresh as the dead move.
    fn advance(&mut self, k: usize, target: (f32, f32), pace: f32) {
        // (Its tents come down before it moves.)
        if self.strike_camp(k) {
            return;
        }
        let c = CELL as f32;
        let goal = ((target.0 / c) as i32, (target.1 / c) as i32);
        let company = &self.companies[k];
        // (Far off, the dead must have moved further before it is made afresh.)
        let (ax, ay) = company.anchor;
        let away = ((target.0 - ax).hypot(target.1 - ay) / c) as i32;
        let moved = (goal.0 - company.goal.0).abs() + (goal.1 - company.goal.1).abs();
        let stale = company.field.is_none() || moved > (away / 8).max(4);
        // (Made over land not yet explored: made again once more is.)
        let dark = company.dark && (self.clock.tick + k as u64).is_multiple_of(EXPLORE_TICKS);
        if dark || company.field.is_none() || stale && (self.clock.tick + k as u64).is_multiple_of(10) {
            let n = self.nav.n;
            let g = (goal.0.clamp(0, n as i32 - 1) as usize, goal.1.clamp(0, n as i32 - 1) as usize);
            // Wide enough to reach the company, so it goes round what is in
            // the way rather than through it.
            let reach = (away as usize + 32).clamp(COMPANY_FIELD_CELLS, COMPANY_FIELD_MAX);
            // (Over the costs to those who wade: a company goes through a
            // stream, not round it. A road no cheaper than grass: it
            // marches the straight way, not by a road through a wood.)
            let known = self.wade_known(g, reach);
            let field = build_field_floored(known.as_deref().unwrap_or(&self.nav.wade), n, g, Some(reach), COST_GRASS as u8);
            let company = &mut self.companies[k];
            (company.field, company.goal, company.dark) = (Some(field), goal, known.is_some());
        }
        let company = &mut self.companies[k];
        let (ax, ay) = company.anchor;
        let (cx, cy) = ((ax / c).floor() as i32, (ay / c).floor() as i32);
        let dir = company.field.as_ref().map_or(DIR_NONE, |f| f.dir_at(cx, cy));
        let unreached = company.field.is_some() && dir == DIR_NONE;
        // (Its field over the land as known holds it, and finds no way: as
        // far as anyone knows there is none - it stops where it is.)
        let lost = unreached && company.dark && company.field.as_ref().is_some_and(|f| (f.x0..f.x0 + f.w).contains(&(cx as usize)) && (f.y0..f.y0 + f.h).contains(&(cy as usize)));
        let to = match dir {
            DIR_NONE if lost => self.halt_short(k, target),
            DIR_NONE if unreached => self.way_on(k, goal, target),
            DIR_NONE | DIR_GOAL => target,
            d => {
                let (dx, dy) = DIRS[d as usize];
                ((cx + dx) as f32 * c + c / 2.0, (cy + dy) as f32 * c + c / 2.0)
            }
        };
        let d = (to.0 - ax).hypot(to.1 - ay).max(0.01);
        // (Wading a stream, as slow as its soldiers.)
        let wading = self.in_water(ax, ay);
        let company = &mut self.companies[k];
        let step = (pace * if wading { MOAT_WADE_PACE } else { 1.0 }).min(d);
        company.anchor = (ax + (to.0 - ax) / d * step, ay + (to.1 - ay) / d * step);
    }

    /// Where company `k`'s middle steps next when its field does not reach
    /// it (since 2026-11-26: the way round longer than the field goes, it
    /// went straight on over a river while its soldiers walked round by
    /// the bridge, strung out 1,800 px from it): along the way a search
    /// finds to `goal` (`Nav::search`, as a soldier's); with none at all,
    /// to the last open ground toward `target` - its own bank - looking
    /// again now and then (a bridge may be built), and halted there on a
    /// march the player sent it on, the march is over: it stands there
    /// under its order again (or it would let the dead come on unmet);
    /// further than the search looks, straight on till the field reaches
    /// it, as before.
    fn way_on(&mut self, k: usize, goal: (i32, i32), target: (f32, f32)) -> (f32, f32) {
        let c = CELL as f32;
        let (anchor, tick) = (self.companies[k].anchor, self.clock.tick);
        let at = ((anchor.0 / c).floor() as i32, (anchor.1 / c).floor() as i32);
        let company = &self.companies[k];
        let stale = company.way_sought.is_none_or(|(g, when, _)| g != goal || (company.way.is_empty() && tick >= when + SOLDIER_LOST));
        if stale {
            let mut cells = Vec::new();
            let found = self.nav.search(at, goal, SOLDIER_SEARCH_CELLS, &mut cells);
            let company = &mut self.companies[k];
            company.way = if found == Search::Found { cells } else { Vec::new() };
            company.way_sought = Some((goal, tick, found == Search::Nowhere));
        }
        let company = &mut self.companies[k];
        let nowhere = company.way.is_empty() && company.way_sought.is_some_and(|(_, _, none)| none);
        // (The cells it stands by, passed.)
        if let Some(i) = company.way.iter().take(8).rposition(|&(x, y)| (x - at.0).abs() <= 1 && (y - at.1).abs() <= 1) {
            company.way.drain(..=i);
        }
        match company.way.first() {
            Some(&(x, y)) => (x as f32 * c + c / 2.0, y as f32 * c + c / 2.0),
            None if nowhere => self.halt_short(k, target),
            None => target,
        }
    }

    /// No way to `target` for company `k`: to the last open ground toward
    /// it, and there, sent on its way by the player, its way is over - it
    /// stands under its order again, its stops dropped, for the player to
    /// send it on (the owner, 2026-12-05: "stop where the pathing failed").
    fn halt_short(&mut self, k: usize, target: (f32, f32)) -> (f32, f32) {
        let anchor = self.companies[k].anchor;
        let to = self.near_side(anchor, target);
        let company = &mut self.companies[k];
        if (company.marching || company.sweeping) && (to.0 - anchor.0).hypot(to.1 - anchor.1) < 0.5 {
            (company.post, company.marching, company.sweeping) = (anchor, false, false);
            (company.stops, company.patrol) = (Vec::new(), false);
        }
        to
    }

    /// Where the soldier in `place` stands in company `k`: the front line in
    /// ranks of COMPANY_RANK side by side across the front, bowmen in rows of
    /// eight behind them.
    pub fn place_in(&self, k: usize, place: usize) -> (f32, f32) {
        let c = &self.companies[k];
        if c.arm.mounted() {
            // (Riders further apart: RIDER_ROOM.)
            let (back, across) = slot(c.front.min(c.members.len()), c.members.len(), c.rank, place);
            let (m, (fx, fy), r) = (c.anchor, c.facing, RIDER_ROOM);
            return self.near_side(m, (m.0 - fx * back * r - fy * across * r, m.1 - fy * back * r + fx * across * r));
        }
        self.spot_in_line(c.anchor, c.facing, (c.front.min(c.members.len()), c.members.len()), c.rank, place)
    }

    /// Where the soldier in `place` stands in a company of (`front` in its
    /// front line, `members` in all) formed up round `middle`, facing
    /// `facing`, `rank` across (`slot`) - on its own side of whatever is in
    /// the way (`near_side`). Also where a line being drawn out shows them.
    pub fn spot_in_line(&self, middle: (f32, f32), (fx, fy): (f32, f32), (front, members): (usize, usize), rank: u8, place: usize) -> (f32, f32) {
        let (back, across) = slot(front, members, rank, place);
        self.near_side(middle, (middle.0 - fx * back - fy * across, middle.1 - fy * back + fx * across))
    }

    /// `to`, or - the straight way there from `from`, a company's middle,
    /// crossing water, a house, a garden fence, a cell the walking grid has
    /// shut - the last open ground on that way before it: a place in a formation is taken up on the
    /// company's own side, never across a river or a row of houses for its
    /// soldier to go round to (since 2026-11-22, the owner's). From a middle
    /// not open itself, the open ground nearest `to` (`open_ground`).
    pub(super) fn near_side(&self, from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
        let c = CELL as f32;
        let open = |x: f32, y: f32| self.open_to_soldiers(x, y) && self.nav.cost_at((x / c).floor() as i32, (y / c).floor() as i32) > 0;
        if !open(from.0, from.1) {
            return self.open_ground(to);
        }
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as u32;
        let mut last = from;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let p = (from.0 + dx * t, from.1 + dy * t);
            if !open(p.0, p.1) {
                return last;
            }
            last = p;
        }
        to
    }

    /// Where the soldier in `place` stands in company `k` posted on a wall,
    /// as (along, across): in files WALL_FILE apart along the walkway round
    /// the post, two deep - the front line on the outer half, the bowmen on
    /// the inner (four deep for a company of only the one or the other) -
    /// kept to the post's stretch of standing walkway.
    pub fn wall_place(&self, k: usize, place: usize) -> (f32, f32) {
        // (On the walkway: behind the fence, the bank's slope beyond it.)
        const ROWS: [f32; 4] = [1.0, -1.0, -3.0, -5.0];
        let c = &self.companies[k];
        let Some(w) = c.wall else { return (0.0, 0.0) };
        let outside = self.lines.get(w.line as usize).and_then(|l| l.as_ref()).map_or(1.0, |l| l.outside);
        let n = c.members.len();
        let front = c.front.min(n);
        let mixed = front > 0 && front < n;
        let (j, count, rows): (usize, usize, &[f32]) = match (place < front, mixed) {
            (true, true) => (place, front, &ROWS[..2]),
            (false, true) => (place - front, n - front, &ROWS[2..]),
            (true, false) => (place, front, &ROWS),
            (false, false) => (place - front, n - front, &ROWS),
        };
        let r = rows.len();
        let span = (count.div_ceil(r).max(1) - 1) as f32 * WALL_FILE / 2.0;
        let (lo, hi) = (w.lo + 2.0, (w.hi - 2.0).max(w.lo + 2.0));
        let centre = if hi - lo > 2.0 * span { w.s.clamp(lo + span, hi - span) } else { (lo + hi) / 2.0 };
        ((centre - span + (j / r) as f32 * WALL_FILE).clamp(lo, hi), outside * rows[j % r])
    }

    /// Is this soldier up on a wall where their company wants them - out
    /// with it, and it posted on that wall?
    fn wanted_up(&self, s: &Soldier) -> bool {
        let Some(u) = s.up else { return false };
        s.duty == Duty::Line && self.company_at(s.company).is_some_and(|k| self.companies[k].formed && self.companies[k].wall.is_some_and(|w| w.line == u.line))
    }

    /// A company posted on a wall: its post kept up to date as the wall
    /// burns and is built, and the company to the foot of its stair, there
    /// to face out while its soldiers go up. (No way up left, and they hold
    /// where they stand.)
    /// The pace company `k` marches at: its slowest's, COMPANY_PACE of it -
    /// and STRAGGLE_PACE of that while any of its soldiers in sight is more
    /// than STRAGGLE from their place, so they keep together (the owner,
    /// 2026-11-26; the stragglers meanwhile hurry, `to_place`).
    fn march_pace(&self, k: usize, index: &std::collections::HashMap<u32, usize>) -> f32 {
        let c = &self.companies[k];
        let pace = c.members.iter().map(|id| self.soldiers[index[id]].speed()).fold(f32::MAX, f32::min) * COMPANY_PACE;
        let behind = c.members.iter().enumerate().any(|(place, id)| {
            let s = &self.soldiers[index[id]];
            let at = self.place_in(k, place);
            s.visible() && (s.x - at.0).hypot(s.y - at.1) > STRAGGLE
        });
        if behind { pace * STRAGGLE_PACE } else { pace }
    }

    fn keep_to_wall(&mut self, k: usize, index: &std::collections::HashMap<u32, usize>) {
        let Some(w) = self.companies[k].wall.and_then(|w| self.keep_post(w)) else {
            let c = &mut self.companies[k];
            (c.wall, c.post) = (None, c.anchor);
            return;
        };
        let Some(foot) = self.stair_foot(w.line, w.stair) else { return };
        let facing = self.lines[w.line as usize].as_ref().map_or((0.0, 1.0), |l| l.facing(w.s));
        let pace = self.march_pace(k, index);
        let c = &mut self.companies[k];
        (c.wall, c.post, c.mustering) = (Some(w), foot, None);
        let (dx, dy) = (foot.0 - c.anchor.0, foot.1 - c.anchor.1);
        let away = dx.hypot(dy);
        if away > 2.0 {
            c.facing = (dx / away, dy / away);
            self.advance(k, foot, pace);
        } else {
            c.facing = facing;
        }
    }

    /// A step toward the soldier's place in company `k`: in its formation
    /// on the ground - or, the company posted on a wall and come to the foot
    /// of its stair, up the stair and along the walkway to their place there.
    /// (Up on the wall with the way along it broken, or the company not
    /// there, they come down.)
    fn to_place(&self, s: &mut Soldier, k: usize, place: usize) {
        let c = &self.companies[k];
        let at_wall = c.wall.and_then(|w| {
            let foot = self.stair_foot(w.line, w.stair)?;
            ((c.anchor.0 - foot.0).hypot(c.anchor.1 - foot.1) < 2.0).then_some((w, foot))
        });
        match (s.up, at_wall) {
            (Some(u), Some((w, _))) if u.line == w.line => {
                let (ts, td) = self.wall_place(k, place);
                // (On a flight's steps the way is measured from its head:
                // its foot lies before the wall it leads up, which may be
                // down there, and one sent back from it would step onto
                // it again for ever.)
                let from = self.lines[u.line as usize].as_ref().and_then(|l| l.stair_by(u.s).filter(|_| u.d.abs() > WALL_WIDTH / 2.0).map(|st| l.head(st))).unwrap_or(u.s);
                if self.along_open(u.line, from, ts) {
                    self.step_up(s, ts, td);
                } else {
                    self.come_down(s);
                }
            }
            (Some(_), _) => {
                self.come_down(s);
            }
            (None, Some((w, foot))) => {
                if (s.x - foot.0).hypot(s.y - foot.1) < 0.5 {
                    // (At the stair's foot: on a flight, before its lowest step.)
                    let (fs, fd) = self.lines[w.line as usize].as_ref().map_or((w.stair, 0.0), |l| l.foot(w.stair));
                    s.up = Some(Up { line: w.line, s: fs, d: fd, moving: true });
                    (s.x, s.y, s.next) = (foot.0, foot.1, 0);
                    s.path.clear();
                } else {
                    self.go_to(s, foot);
                }
            }
            (None, None) => {
                // Bowmen posted by a tower with no crew man it: in by its
                // door, up to their corner.
                if let Some((t, door, corner)) = self.tower_post(s, k, place) {
                    // (From the door, a few steps across the ground before it:
                    // the door of a tower on a corner's turret may lie as far
                    // out as `find_door` looks, down the corner's inside.)
                    // Past its first steps they are on the way from the door
                    // straight in to the tower.
                    let by = self.buildings[t as usize].as_ref().is_some_and(|b| {
                        let (vx, vy, wx, wy) = (b.pose.x - door.0, b.pose.y - door.1, s.x - door.0, s.y - door.1);
                        let far = vx.hypot(vy).max(1.0);
                        let (along, off) = ((wx * vx + wy * vy) / far, (wx * vy - wy * vx).abs() / far);
                        wx.hypot(wy) < 7.0 || (along > 0.0 && along < far && off < 3.0)
                    });
                    if self.up_tower(s.x, s.y) {
                        stride(s, corner);
                    } else if by {
                        let middle = self.buildings[t as usize].as_ref().map_or(corner, |b| (b.pose.x, b.pose.y));
                        stride(s, middle);
                    } else {
                        self.go_to(s, door);
                    }
                    return;
                }
                let at = self.place_in(k, place);
                // (Fallen behind: they hurry to catch up. Falling back, all.)
                s.hurry = (s.x - at.0).hypot(s.y - at.1) > STRAGGLE || c.marching && c.back == Back::Run;
                self.go_to(s, at);
            }
        }
    }

    /// Does this bowman stand where he is to shoot, out of his place (the
    /// owner, 2026-12-16: "Just make them attack, make them shoot. don't
    /// keep formation")? On the ground with arrows, the dead in reach, his
    /// company not on the march, and he within BOW_LOOSE of his place.
    fn stands_to_shoot(&self, s: &Soldier, k: usize, place: usize) -> bool {
        let c = &self.companies[k];
        if s.arm != Arm::Bow || s.arrows == 0 || s.up.is_some() || c.marching || c.wall.is_some() || self.tower_post(s, k, place).is_some() {
            return false;
        }
        let at = self.place_in(k, place);
        (s.x - at.0).hypot(s.y - at.1) < BOW_LOOSE && self.nearest_dead(s.x, s.y, BOW_RANGE, true).is_some()
    }

    /// Can a soldier stand on this pixel? As the way-finding has it: open
    /// ground, a road, a bridge, a gatehouse or a yard - not a building, its
    /// garden, a wall, a fence or water.
    pub(super) fn open_to_soldiers(&self, x: f32, y: f32) -> bool {
        if !self.world.inside(x as i32, y as i32) {
            return false;
        }
        let i = self.world.idx(x as usize, y as usize);
        match self.world.cover[i] {
            M_GATE => true,
            c if floor(c) => true,
            C_FENCE => false,
            c if c >= C_BUILDING => false,
            c => is_bridge(c) || passable(self.world.ground[i]),
        }
    }

    /// Is this pixel water soldiers and the dead wade (`Nav::wade`): a
    /// stream's or a river's (`nav::wades`; a river's since 2026-12-05, the
    /// owner's: "lets make rivers fordable for soldiers like the enmy can"),
    /// never a lake's; or a moat's.
    pub(super) fn wades(&self, x: f32, y: f32) -> bool {
        if !self.world.inside(x as i32, y as i32) {
            return false;
        }
        // (And a moat, its water and its banks: since 2026-11-30, the owner's.)
        let i = self.world.idx(x as usize, y as usize);
        if self.world.cover[i] == M_MOAT || (self.world.cover[i] == M_SITE && self.world.moat_bank(x, y)) {
            return true;
        }
        super::nav::wades(&self.world, &self.nav, x, y)
    }

    /// In water, not on a bridge, or in a moat: soldiers and the dead wade
    /// it, at MOAT_WADE_PACE of their pace.
    pub(super) fn in_water(&self, x: f32, y: f32) -> bool {
        self.world.inside(x as i32, y as i32) && {
            let i = self.world.idx(x as usize, y as usize);
            (is_water(self.world.ground[i]) && !is_bridge(self.world.cover[i])) || self.world.cover[i] == M_MOAT
        }
    }

    /// How far a soldier steps here: their pace, wading a stream slower.
    fn pace_here(&self, s: &Soldier) -> f32 {
        s.pace() * if self.in_water(s.x, s.y) || self.trap_at(s.x, s.y) { MOAT_WADE_PACE } else { 1.0 }
    }

    /// `at` if a soldier can stand there, else the middle of the nearest open
    /// cell (within a few): a place in a formation that falls on a house,
    /// a garden or water is taken up beside it.
    fn open_ground(&self, at: (f32, f32)) -> (f32, f32) {
        let c = CELL as f32;
        let (cx, cy) = ((at.0 / c).floor() as i32, (at.1 / c).floor() as i32);
        let middle = |x: i32, y: i32| (x as f32 * c + c / 2.0, y as f32 * c + c / 2.0);
        let open = |x: i32, y: i32| self.nav.cost_at(x, y) > 0 && {
            let m = middle(x, y);
            self.open_to_soldiers(m.0, m.1)
        };
        if self.nav.cost_at(cx, cy) > 0 && self.open_to_soldiers(at.0, at.1) {
            return at;
        }
        (1..=4)
            .find_map(|r: i32| {
                let ring = (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]);
                ring.filter(|&(dx, dy)| open(cx + dx, cy + dy)).map(|(dx, dy)| middle(cx + dx, cy + dy)).min_by(|a, b| (a.0 - at.0).hypot(a.1 - at.1).total_cmp(&(b.0 - at.0).hypot(b.1 - at.1)))
            })
            .unwrap_or(at)
    }

    /// Company `k` goes in: its soldiers out of doors go back to their garrisons.
    fn stand_down(&mut self, k: usize) {
        let c = &mut self.companies[k];
        (c.formed, c.mustering, c.field, c.wall) = (false, None, None, None);
        let id = c.id;
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for s in soldiers.iter_mut().filter(|s| s.company == id && matches!(s.duty, Duty::Line | Duty::Refill | Duty::ToCart | Duty::Asleep)) {
            (s.work, s.wood) = (None, 0);
            let g = s.garrison;
            self.route_soldier(s, g);
        }
        self.soldiers = soldiers;
    }

    /// A soldier out with their company: to their place, and at the dead
    /// within reach - a swordsman striking, a bowman shooting; a bowman with
    /// an empty quiver goes for arrows to the nearest store that has them.
    /// With their company gone in (or none), home.
    fn fight(&mut self, s: &mut Soldier) {
        // (Where they stood: a bowman who moved this tick does not shoot.)
        let was = (s.x, s.y);
        let found = self.company_at(s.company).filter(|&k| self.companies[k].formed).and_then(|k| self.companies[k].members.iter().position(|&id| id == s.id).map(|place| (k, place)));
        let Some((k, place)) = found else {
            let g = s.garrison;
            return self.route_soldier(s, g);
        };
        // A bowman with an empty quiver goes for more (`quiver_store`), up
        // on a wall or not, with a camp or not - not from the middle of
        // their camp work. (With nowhere to refill, in a long game half the
        // bowmen of a company on guard stood with empty quivers beside a
        // town holding 160 arrows; 2026-11-21.) Each looks every tenth
        // tick: a look is over every store and every one of the dead.
        // Their company's supply cart standing behind the line (`sim::supply`):
        // an empty quiver goes to it, and with none of the dead within
        // GUARD_REACH any that is not full - before any store, so long as
        // the way is clear. (Not from a wall, nor from their camp work.)
        if s.arm.bow() && s.work.is_none() && s.up.is_none() && (self.clock.tick + s.id as u64).is_multiple_of(10)
            && (s.arrows == 0 || (s.arrows as u32) < ARROWS_CARRIED && !self.dead_near(s.x, s.y, GUARD_REACH))
            && let Some(&(_, _, at)) = self.carts_parked.iter().find(|c| c.0 == s.company)
            && self.way_clear((s.x, s.y), at)
        {
            (s.duty, s.next) = (Duty::ToCart, 0);
            s.path.clear();
            return;
        }
        if s.arm.bow() && s.arrows == 0 && s.work.is_none() && (self.clock.tick + s.id as u64).is_multiple_of(10)
            && let Some(store) = self.quiver_store(s)
        {
            return self.to_store(s, store);
        }
        // Their camp: work on it, to bed in it, or on watch round it.
        let mut watch = None;
        if let Some(ci) = self.camp_of(self.companies[k].id) {
            let camp = &self.war_camps[ci];
            let night = self.soldiers_night() && camp.pitched() && !camp.striking && !self.camp_alarm(ci);
            // (Down off a wall first.)
            if s.up.is_some() && (night || s.work.is_some() || self.camp_job(s, ci, place).is_some()) {
                self.come_down(s);
                return;
            }
            if self.camp_work(s, ci, place) {
                return;
            }
            if night {
                match self.night_place(k, ci, place) {
                    Ok((at, out)) => {
                        self.go_to(s, at);
                        watch = Some(out);
                    }
                    Err(Some(tent)) => {
                        self.turn_in(s, tent);
                        return;
                    }
                    Err(None) => {}
                }
            }
        }
        // A blade breaks from the line for the nearest of the dead within
        // ENGAGE_RANGE of him, and fights on his own - back to his place
        // when none is that near (the owner, 2026-11-24: the line kept its
        // shape and wheeled about, striking).
        // (Raiders only when hemmed in: else they keep their places, and
        // charge with them - `ride_charge`.)
        let c = &self.companies[k];
        let blade = matches!(s.arm, Arm::Sword | Arm::Militia) || s.arm.mounted() && c.hemmed && c.charge.is_none();
        s.gallop = s.arm.mounted() && c.charge.is_some();
        // (Not on the march where the player sent them: they keep their places.)
        // (Only one he can walk straight to: not one in the water or over
        // it - round by a bridge he went, 2026-11-29.)
        // (On HOLD he keeps the line: only one that comes up to his place in it.)
        let c = &self.companies[k];
        let holds = c.out && c.order == Order::Hold && c.hunt.is_empty() && !c.marching && !c.sweeping;
        let marching = c.marching && (c.back != Back::No || self.clock.tick >= c.struck + FIGHT_BACK_TICKS);
        let chase = if watch.is_some() || !blade || s.up.is_some() || marching {
            None
        } else if holds {
            s.braced = s.arm == Arm::Sword || s.shield;
            let at = self.place_in(k, place);
            self.nearest_on_foot(at.0, at.1, HOLD_REACH)
        } else {
            self.nearest_on_foot(s.x, s.y, ENGAGE_RANGE)
        };
        s.loose = chase.is_some();
        if let Some(d) = chase {
            let at = (self.skeletons[d].x, self.skeletons[d].y);
            if (at.0 - s.x).hypot(at.1 - s.y) > SWORD_REACH * 0.8 {
                self.go_to(s, at);
            }
        } else if watch.is_none() && !self.stands_to_shoot(s, k, place) {
            self.to_place(s, k, place);
        }
        if s.arm.mounted() {
            return self.ride(s, k, was);
        }
        // Posted at a ballista: they work it, turned to its aim.
        if let Some(b) = self.ballista_at(s.x, s.y) {
            s.look = self.ballista_aim(b).unwrap_or(s.look);
            return;
        }
        let company = &self.companies[k];
        // (Moving back further than a step: turned the way they go.)
        let going = (company.post.0 - company.anchor.0, company.post.1 - company.anchor.1);
        let far = going.0.hypot(going.1);
        let turned = company.marching && matches!(company.back, Back::Walk | Back::Run) && far > 2.0;
        let facing = watch.unwrap_or(if turned { (going.0 / far, going.1 / far) } else { company.facing });
        if let Some(d) = chase {
            s.look = (self.skeletons[d].x, self.skeletons[d].y);
        } else if !s.up.is_some_and(|u| u.moving) {
            s.look = (s.x + facing.0 * 10.0, s.y + facing.1 * 10.0);
        }
        // Up on a wall, a bowman sees and shoots further.
        let on_wall = s.up.is_some();
        // A bowman with a sword draws it on one of the dead within its reach
        // - one climbed up on the wall beside him - and strikes, holding his
        // place (`bow_sword`; since 2026-11-26).
        let sword = self.bow_sword(s);
        let reach = match s.arm {
            // (A raider has struck already: `ride`.)
            Arm::Sword | Arm::Raider => SWORD_REACH,
            Arm::Militia => MILITIA_REACH,
            Arm::Bow if sword => SWORD_REACH,
            Arm::Bow if self.up_tower(s.x, s.y) => BOW_RANGE * TOWER_REACH,
            Arm::Bow if on_wall => BOW_RANGE * WALL_REACH,
            Arm::Bow => BOW_RANGE,
        };
        // (A blade cannot reach the dead in the air - only a crow come down
        // low on a soldier it pecked; shots reach them all.)
        let shoots = s.arm.bow() && !sword;
        // A bowman up on a tower their company is posted by shoots as its
        // own crew does (`man_tower`): on the beat of their place, at one
        // of the dead of their own (the owner, 2026-11-29).
        let slot = place.saturating_sub(company.front);
        let tower = if shoots { self.tower_under(s.x, s.y) } else { None };
        let mark = match tower.and_then(|t| self.buildings[t as usize].as_ref()) {
            Some(b) => self.tower_mark(&self.tower_marks(b.pose), slot),
            None => self.nearest_dead(s.x, s.y, reach, shoots),
        };
        let Some(k) = mark else { return };
        let (tx, ty) = (self.skeletons[k].x, self.skeletons[k].y);
        s.look = (tx, ty);
        if match tower {
            Some(t) => !self.tower_turn(t, slot),
            None => s.cool > 0,
        } {
            return;
        }
        let more = self.fights_harder(s);
        match s.arm {
            Arm::Sword | Arm::Raider => {
                let hit = self.hit(SWORD_HIT, more);
                if self.strike_dead(k, hit, NONE) {
                    s.train_for(KILL_TRAIN_TICKS as f32, self.drill_tick());
                }
                self.hear(Noise::Sword, tx, ty);
                (s.cool, s.fought) = (SWORD_SWING, 0);
            }
            Arm::Bow if sword => {
                let hit = self.hit(SWORD_HIT, more);
                if self.strike_dead(k, hit, NONE) {
                    s.train_for(KILL_TRAIN_TICKS as f32, self.drill_tick());
                }
                self.hear(Noise::Sword, tx, ty);
                (s.cool, s.fought) = (SWORD_SWING, 0);
            }
            Arm::Militia => {
                let hit = self.hit(MILITIA_HIT, more);
                if self.strike_dead(k, hit, NONE) {
                    s.train_for(KILL_TRAIN_TICKS as f32, self.drill_tick());
                }
                self.hear(Noise::Sword, tx, ty);
                (s.cool, s.fought) = (MILITIA_SWING, 0);
            }
            // (Stopped to shoot: never walking on the ground - run, stop,
            // shoot; the owner, 2026-12-07. Shuffling in their place as the
            // line turns, a step's half or less, is standing. Up on a wall
            // or a tower as before.)
            Arm::Bow if s.arrows > 0 && s.up.is_none() && tower.is_none() && (s.x - was.0).hypot(s.y - was.1) > self.pace_here(s) * 0.5 => {}
            Arm::Bow if s.arrows > 0 => {
                let aim = self.lead(k, (s.x, s.y), self.arrow_speed(s));
                self.loose(s, aim)
            }
            // Out of arrows, and nowhere near to be had with the way clear
            // (`quiver_store`): they hold their place.
            Arm::Bow => {}
        }
    }

    /// Blades after the dead pushed apart from the soldiers they stand too
    /// near (BLADE_ROOM), each by where the others stood as it began, and
    /// only onto ground they may step on. (Those in their places, on a wall
    /// or at a door are left where they are.)
    fn part_blades(&mut self) {
        if !self.soldiers.iter().any(|s| s.loose) {
            return;
        }
        let afoot: Vec<(u32, f32, f32)> = self.soldiers.iter().filter(|s| s.duty == Duty::Line && s.up.is_none()).map(|s| (s.id, s.x, s.y)).collect();
        let by_square = super::squares::Squares::of(BLADE_ROOM, afoot.iter().map(|a| (a.1, a.2)));
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for s in soldiers.iter_mut().filter(|s| s.loose) {
            let (mut px, mut py) = (0.0, 0.0);
            for (id, x, y) in by_square.round(s.x, s.y, 1).map(|i| afoot[i as usize]).filter(|a| a.0 != s.id) {
                let (dx, dy) = (s.x - x, s.y - y);
                let d = (dx * dx + dy * dy).sqrt();
                if d < BLADE_ROOM {
                    // (Two on the very same spot part by their ids.)
                    let (ux, uy) = if d > 0.01 { (dx / d, dy / d) } else if s.id < id { (-0.6, 0.8) } else { (0.6, -0.8) };
                    (px, py) = (px + ux * (BLADE_ROOM - d) / 2.0, py + uy * (BLADE_ROOM - d) / 2.0);
                }
            }
            self.step_to(s, (s.x + px, s.y + py));
        }
        self.soldiers = soldiers;
    }

    /// Does a bowman fight with his sword: one is his, and one of the dead
    /// (on the ground or on the wall, not in the air) is within its reach.
    fn bow_sword(&self, s: &Soldier) -> bool {
        s.arm == Arm::Bow && s.sword && self.nearest_dead(s.x, s.y, SWORD_REACH, false).is_some()
    }

    /// A step toward `at`: along the way found to it while there is one,
    /// else straight. Stuck - sliding along a house, their own garrison, a
    /// wall - a way round is found (`detour`), near or far. (Their place
    /// moved on far from where the way leads, a new way now and then.)
    pub(super) fn go_to(&self, s: &mut Soldier, at: (f32, f32)) {
        let d = (at.0 - s.x).hypot(at.1 - s.y);
        if d > 2.0 && s.path.get(s.next).is_some() {
            let end = s.path[s.path.len() - 1];
            if (end.0 - at.0).hypot(end.1 - at.1) > SOLDIER_REPLAN && (self.clock.tick + s.id as u64).is_multiple_of(20) {
                self.find_way(s, at);
            }
            walk(s, self.pace_here(s));
            return;
        }
        (s.next, s.path) = (0, Vec::new());
        let pace = self.pace_here(s);
        self.step_to(s, at);
        // (Sliding along what is in the way gets them no nearer.)
        let stuck = d - (at.0 - s.x).hypot(at.1 - s.y) < pace * 0.3;
        if d > 1.5 && stuck && (self.clock.tick + s.id as u64).is_multiple_of(5) {
            self.find_way(s, at);
        }
    }

    /// A way round for a soldier to `to` (`detour`) - unless the last search
    /// found none and SOLDIER_LOST ticks have not gone by since: a search
    /// that finds no way looked at every cell it might (20,000) until
    /// 2026-11-25 - the rough grid knows at once now, but one out of reach
    /// still looks at all its cells - and a soldier asked again every five
    /// ticks. (The owner's town, 2026-11-24:
    /// four raiders at their stable, their company 960 px off, were 2.7 ms
    /// of every tick.)
    fn find_way(&self, s: &mut Soldier, to: (f32, f32)) {
        if self.clock.tick >= s.lost && !self.detour(s, to) {
            s.lost = self.clock.tick + SOLDIER_LOST;
        }
    }

    /// A way for a soldier round what stands between them and `to`, near or
    /// far (since 2026-11-22, the owner's: a flow field reaching only a
    /// little past `to` left soldiers standing for good where the way round
    /// was longer - by a bridge, a gatehouse, round a block of houses): the
    /// cells of the cheapest way (`Nav::search`) from where they stand - or
    /// the nearest open cell, standing in a garden or between two houses -
    /// to `to`'s (the nearest open one to it, a spot built over), drawn
    /// straight wherever the ground between is open, `to` itself at the end
    /// where it is. Further than the search looks (`Search::TooFar`), the
    /// way goes by the town hall, whose field covers the whole map
    /// (`Game::way_by_hall`: a company posted far from its garrison had
    /// those who went home for arrows standing there for good). No way
    /// (false), and they keep to the straight step.
    fn detour(&self, s: &mut Soldier, to: (f32, f32)) -> bool {
        let (c, n) = (CELL as f32, self.nav.n as i32);
        s.path.clear();
        s.next = 0;
        let cell = |p: (f32, f32)| (((p.0 / c).floor() as i32).clamp(0, n - 1), ((p.1 / c).floor() as i32).clamp(0, n - 1));
        // (Over the costs to those who wade, as the search goes: a stream is
        // no wall to soldiers.)
        let open_near = |(x, y): (i32, i32)| {
            if self.nav.wade_at(x, y) > 0 {
                return Some((x, y));
            }
            (1..=4).find_map(|r: i32| {
                let ring = (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]);
                ring.filter(|&(dx, dy)| self.nav.wade_at(x + dx, y + dy) > 0).min_by_key(|&(dx, dy)| dx * dx + dy * dy).map(|(dx, dy)| (x + dx, y + dy))
            })
        };
        let (Some(here), Some(goal)) = (open_near(cell((s.x, s.y))), open_near(cell(to))) else { return false };
        // From where they stand; failing that - in a pocket of the grid no
        // way leads out of - from the nearest open cells round them (a
        // pocket's search ends at once, having nowhere to look).
        let (hx, hy) = here;
        let mut starts = vec![here];
        for r in 1..=3i32 {
            let mut ring: Vec<(i32, i32)> = (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]).filter(|&(dx, dy)| self.nav.wade_at(hx + dx, hy + dy) > 0).collect();
            ring.sort_by_key(|&(dx, dy)| (dx * dx + dy * dy, dy, dx));
            ring.dedup();
            starts.extend(ring.into_iter().map(|(dx, dy)| (hx + dx, hy + dy)));
        }
        let mut cells = Vec::new();
        let mut from = None;
        for f in starts.into_iter().take(8) {
            match self.nav.search(f, goal, SOLDIER_SEARCH_CELLS, &mut cells) {
                Search::Found => {
                    from = Some(f);
                    break;
                }
                // (Out of the search's reach, not shut in: no use looking
                // again from beside here - by the hall.)
                Search::TooFar => {
                    let mut path = std::mem::take(&mut s.path);
                    let found = self.way_by_hall((s.x, s.y), to, s.id, STRAY, &mut path);
                    if !found {
                        path.clear();
                    }
                    s.path = path;
                    return found;
                }
                Search::Nowhere => {}
            }
        }
        let Some(from) = from else { return false };
        let middle = |(x, y): (i32, i32)| (x as f32 * c + c / 2.0, y as f32 * c + c / 2.0);
        let mut way: Vec<(f32, f32)> = std::iter::once(middle(from)).chain(cells.iter().map(|&p| middle(p))).collect();
        if self.open_to_soldiers(to.0, to.1) {
            way.push(to);
        }
        // Straight on from each point to the furthest of the way's points
        // in sight of it.
        let mut at = (s.x, s.y);
        let mut i = 0;
        while i < way.len() {
            let mut j = i;
            while j + 1 < way.len() && self.open_line(at, way[j + 1]) {
                j += 1;
            }
            s.path.push(way[j]);
            at = way[j];
            i = j + 1;
        }
        true
    }

    /// Is the straight way from `a` to `b` open to soldiers, pixel by
    /// pixel (`a` itself not asked: one may stand where they should not)?
    /// (Through a stream, which they wade.)
    fn open_line(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as u32;
        (1..=steps).all(|k| {
            let t = k as f32 / steps as f32;
            let (x, y) = (a.0 + dx * t, a.1 + dy * t);
            self.open_to_soldiers(x, y) || self.wades(x, y)
        })
    }

    /// How much harder the shots of a ballista, cannon, mortar or mage tower
    /// hit: TAVERN_FIGHT, for the share of the soldiers at it with ale.
    fn crew_ale(&self, b: u16) -> f32 {
        let Some(Some(bd)) = self.buildings.get(b as usize) else { return 0.0 };
        let day = self.clock.day();
        let (mut crew, mut merry) = (0, 0);
        for s in self.soldiers.iter().filter(|s| s.visible() && bd.pose.contains(s.x, s.y, 1.0)) {
            crew += 1;
            merry += s.had_ale(day) as u32;
        }
        TAVERN_FIGHT * merry as f32 / crew.max(1) as f32
    }

    /// How much harder this soldier strikes: TAVERN_FIGHT with ale, and
    /// their training (`Soldier::drill`) on top.
    pub fn fights_harder(&self, s: &Soldier) -> f32 {
        (if s.had_ale(self.clock.day()) { TAVERN_FIGHT } else { 0.0 }) + s.drill()
    }

    /// A hit of `points`, `more` harder: `points` x `more` points more on
    /// average - the whole of it, and one more with the chance of what is
    /// left over (with ale alone, one more with a chance of `points` x
    /// TAVERN_FIGHT, as before the training ground).
    fn hit(&mut self, points: u8, more: f32) -> u8 {
        let extra = points as f32 * more;
        let whole = extra.floor();
        points.saturating_add(whole as u8).saturating_add((extra > whole && self.rng.f32() < extra - whole) as u8)
    }

    /// How fast this soldier's arrows fly: ALE_ARROW faster with ale.
    fn arrow_speed(&self, s: &Soldier) -> f32 {
        ARROW_SPEED + if s.had_ale(self.clock.day()) { ALE_ARROW } else { 0.0 }
    }

    /// A soldier looses an arrow from their quiver at the dead at `at`
    /// (it lands a little off).
    fn loose(&mut self, s: &mut Soldier, (tx, ty): (f32, f32)) {
        let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * ARROW_SPREAD;
        let (ax, ay) = (tx + spread(&mut self.rng), ty + spread(&mut self.rng));
        let d = (ax - s.x).hypot(ay - s.y).max(0.01);
        let left = (d / self.arrow_speed(s)).ceil() as u16;
        // (A raider's bites as a wooden one does, whatever its head.)
        let head = s.iron_arrows > 0;
        let iron = head && !s.arm.mounted();
        // (Up on a tower: their own training or the tower's, the better.)
        let from = self.tower_under(s.x, s.y);
        let tower = from.map_or(0.0, |t| self.tower_drill(t));
        let more = self.fights_harder(s) + (tower - s.drill()).max(0.0);
        self.arrows_flying.push(Arrow { x: s.x, y: s.y, vx: (ax - s.x) / left as f32, vy: (ay - s.y) / left as f32, left, iron, bolt: false, more, shell: false, thunder: false, from: from.unwrap_or(NONE), by: Some(s.id) });
        self.hear(Noise::Bow, s.x, s.y);
        s.arrows -= 1;
        s.iron_arrows -= head as u8;
        (s.cool, s.fought) = (SHOOT_TICKS, 0);
    }

    /// The nearest of the dead within `r` - those in the air only with
    /// `fliers` (for a shot; a crow down low on a soldier it pecked is
    /// within a blade's reach too, and none already down this tick).
    pub(super) fn nearest_dead(&self, x: f32, y: f32, r: f32, fliers: bool) -> Option<usize> {
        (0..self.skeletons.len())
            .filter(|&k| fliers || self.skeletons[k].hp > 0 && !self.skeletons[k].aloft())
            .map(|k| ((self.skeletons[k].x - x).powi(2) + (self.skeletons[k].y - y).powi(2), k))
            .filter(|&(d, _)| d < r * r)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    /// The nearest of the dead on the ground within `r` that a soldier can
    /// walk straight to (`open_walk`).
    fn nearest_on_foot(&self, x: f32, y: f32, r: f32) -> Option<usize> {
        (0..self.skeletons.len())
            .filter(|&k| self.skeletons[k].hp > 0 && !self.skeletons[k].kind.flies())
            .map(|k| ((self.skeletons[k].x - x).powi(2) + (self.skeletons[k].y - y).powi(2), k))
            .filter(|&(d, _)| d < r * r)
            .filter(|&(_, k)| self.open_walk((x, y), (self.skeletons[k].x, self.skeletons[k].y)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    /// A step toward `to` - straight, or sliding along what is in the way.
    fn step_to(&self, s: &mut Soldier, to: (f32, f32)) {
        let (dx, dy) = (to.0 - s.x, to.1 - s.y);
        let d = dx.hypot(dy);
        if d < 0.01 {
            return;
        }
        let step = self.pace_here(s).min(d);
        let (mx, my) = (dx / d * step, dy / d * step);
        // Only onto ground they can stand on: a wall is shut to soldiers on
        // foot too - they go out and in by the gatehouses - and so are
        // houses, their gardens, fences and water but for a stream, which
        // they wade. (One standing where they should not, a building put
        // up over them, steps off it.)
        let walkable = |x: f32, y: f32| self.open_to_soldiers(x, y) || self.wades(x, y);
        let stranded = !walkable(s.x, s.y);
        // (Nor into a cell the walking grid has shut - a few open pixels
        // beside a house or a fence, at a river's edge - unless standing in
        // one: in through such a gap, a soldier stood for good in a pocket
        // no way on the grid leads out of, 2026-11-22.)
        let c = CELL as f32;
        let shut = |x: f32, y: f32| self.nav.wade_at((x / c).floor() as i32, (y / c).floor() as i32) == 0;
        let in_shut = shut(s.x, s.y);
        let free = |x: f32, y: f32| stranded && self.world.inside(x as i32, y as i32) || walkable(x, y) && (in_shut || !shut(x, y));
        // (Sliding along one way only, no further than `to` lies that way:
        // a full step each time took a soldier past it and back again, tick
        // after tick, before a spot they could not step onto.)
        for (ox, oy) in [(mx, my), (step.min(dx.abs()) * dx.signum(), 0.0), (0.0, step.min(dy.abs()) * dy.signum())] {
            if (ox != 0.0 || oy != 0.0) && free(s.x + ox, s.y + oy) {
                (s.x, s.y) = (s.x + ox, s.y + oy);
                return;
            }
        }
    }

    /// Arrows fly on; where one comes down within ARROW_HIT of one of the
    /// dead (HOUND_ARROW_HIT of a hound), it strikes (a bolt within
    /// BOLT_REACH, for BOLT_HIT).
    fn fly_arrows(&mut self) {
        let drill = self.drill_tick();
        let mut arrows = std::mem::take(&mut self.arrows_flying);
        arrows.retain_mut(|a| {
            (a.x, a.y) = (a.x + a.vx, a.y + a.vy);
            a.left -= 1;
            if a.left > 0 {
                return true;
            }
            // (A fire shell: its blast, whatever it lands by - a thunder
            // shell's, the thunder mortar's.)
            if a.shell {
                if a.thunder {
                    self.thunder_blast(a.x, a.y, a.more, a.from);
                } else {
                    self.blast(a.x, a.y, a.more, a.from);
                }
                return false;
            }
            // A wooden point as often glances off the bone as bites; off
            // iron it always glances, and an iron one bites one time in
            // ARMOURED_BITE_IN (a bolt goes through).
            // (A hound is struck a little farther off: HOUND_ARROW_HIT.)
            let hound = || (0..self.skeletons.len()).filter(|&k| self.skeletons[k].kind == super::dead::DeadKind::Hound).find(|&k| (self.skeletons[k].x - a.x).hypot(self.skeletons[k].y - a.y) < HOUND_ARROW_HIT);
            if let Some(k) = self.nearest_dead(a.x, a.y, if a.bolt { BOLT_REACH } else { ARROW_HIT }, true).or_else(|| if a.bolt { None } else { hound() })
                && (if self.skeletons[k].kind == super::dead::DeadKind::Armoured && !a.bolt {
                    a.iron && self.rng.below(ARMOURED_BITE_IN) == 0
                } else {
                    a.iron || self.rng.f32() < WOOD_ARROW_BITE
                })
            {
                let hit = self.hit(if a.bolt { BOLT_HIT } else { 1 }, a.more);
                // (A soldier's arrow's kill: theirs to learn from.)
                if self.strike_dead(k, hit, a.from)
                    && let Some(s) = a.by.and_then(|id| self.soldiers.iter_mut().find(|s| s.id == id))
                {
                    s.train_for(KILL_TRAIN_TICKS as f32, drill);
                }
                self.hear(if a.bolt { Noise::BoltHit } else { Noise::ArrowHit }, a.x, a.y);
            }
            false
        });
        self.arrows_flying = arrows;
        self.spring_traps();
        self.burn_blasts();
    }

    /// How far trained the soldiers `of` are, on average: the share of
    /// TRAIN_DAYS drilled, and what it adds to their damage and defence
    /// (`Soldier::drill`) - None with none of them.
    pub fn training(&self, of: impl Fn(&Soldier) -> bool) -> Option<(f32, f32)> {
        let (mut n, mut days, mut more) = (0, 0.0, 0.0);
        for s in self.soldiers.iter().filter(|s| of(s)) {
            (n, days, more) = (n + 1, days + s.trained.min(TRAIN_DAYS), more + s.drill());
        }
        (n > 0).then(|| (days / (n as f32 * TRAIN_DAYS), more / n as f32))
    }

    /// Soldiers under arms, and how many of them are bowmen.
    pub fn under_arms(&self) -> (usize, usize) {
        (self.soldiers.len(), self.soldiers.iter().filter(|s| s.arm.bow()).count())
    }

    /// How much of its full strength company `id` has, 0 to 1: the blows its
    /// soldiers can still take, those fallen and not replaced counted in.
    pub fn company_strength(&self, id: u32) -> Option<f32> {
        let c = self.company(id)?;
        let (mut left, mut full, mut n) = (0.0, 0.0, 0.0);
        for s in self.soldiers.iter().filter(|s| s.company == id) {
            left += s.toughness().saturating_sub(s.wounds) as f32;
            full += s.toughness() as f32;
            n += 1.0;
        }
        (n > 0.0).then(|| left / (full / n * n.max(c.size as f32)))
    }

    /// How far a company reaches, for the player's eye (the owner,
    /// 2026-11-24: "I want to see the attack range and engage range of
    /// bowmen, just to have all the information"). `shoots`: where its
    /// bowmen in sight stand between them, and how far they shoot from
    /// where each stands - BOW_RANGE, further up on a wall or a tower (the
    /// furthest of them); None with no bowman out. `engages`: the ground
    /// it goes out over against the dead - on guard, GUARD_REACH round its
    /// post, or round its garrison while it is in; None on hold, when it
    /// stays where it stands and fights only what comes within its own
    /// reach, and on attack, when it goes after the dead anywhere
    /// (`anywhere`).
    pub fn company_reach(&self, id: u32) -> Option<CompanyReach> {
        let c = self.company(id)?;
        let bowmen: Vec<&Soldier> = self.soldiers.iter().filter(|s| s.company == id && s.arm.bow() && s.visible()).collect();
        let shoots = (!bowmen.is_empty()).then(|| {
            // (Round its formation, formed up out of doors; else round its
            // median bowman - not the average, which a straggler or two
            // dragged off the company: the owner, 2026-11-26.)
            let median = |mut v: Vec<f32>| {
                v.sort_by(f32::total_cmp);
                v[v.len() / 2]
            };
            let centre = if c.formed && c.out { c.anchor } else { (median(bowmen.iter().map(|s| s.x).collect()), median(bowmen.iter().map(|s| s.y).collect())) };
            let far = |s: &&Soldier| BOW_RANGE * if self.up_tower(s.x, s.y) { TOWER_REACH } else if s.up.is_some() { WALL_REACH } else { 1.0 };
            (centre, bowmen.iter().map(far).fold(0.0, f32::max))
        });
        let home = self.buildings.get(c.home as usize).and_then(|b| b.as_ref()).map(|b| b.door_px());
        let out = c.formed && c.out;
        let engages = match (out, c.order) {
            (false, _) => home.map(|door| (door, GUARD_REACH)),
            (true, Order::Guard) => Some((c.post, GUARD_REACH)),
            (true, Order::Hold | Order::Attack) => None,
        };
        Some(CompanyReach { shoots, engages, anywhere: out && c.order == Order::Attack })
    }

    /// What of a good its users hold, beside the count (`Game::count`),
    /// for the player's eye - where the bows went: carts out with the
    /// haulers; a bow, a sword, a shield, armour with each soldier who has
    /// drawn theirs, and a bow with each villager who keeps one.
    pub fn in_use(&self, c: Cargo) -> u32 {
        let soldiers = |held: &dyn Fn(&Soldier) -> u32| self.soldiers.iter().map(held).sum::<u32>();
        match c {
            Cargo::Carts => self.carts_out[0],
            Cargo::HorseCarts => self.carts_out[1],
            Cargo::LeatherArmour => soldiers(&|s| (s.armour == 1) as u32),
            Cargo::Mail => soldiers(&|s| (s.armour == 2) as u32),
            Cargo::WoodShields => soldiers(&|s| s.shield as u32),
            Cargo::HorseArmour => soldiers(&|s| s.barding as u32),
            Cargo::Bows | Cargo::Swords | Cargo::Shields | Cargo::WoodSpears => {
                let issued = soldiers(&|s| {
                    let kit: u32 = kit(s.arm).iter().filter(|&&(k, _)| k == c).map(|&(_, n)| n).sum();
                    let bow_sword = (c == Cargo::Swords && s.arm == Arm::Bow && s.sword) as u32;
                    kit.saturating_sub(s.kit_due.iter().filter(|&&k| k == c).count() as u32) + bow_sword
                });
                issued + if c == Cargo::Bows { self.npcs.iter().filter(|n| n.bow).count() as u32 } else { 0 }
            }
            _ => 0,
        }
    }

    /// Every arrow the town has, for the top bar (the owner, 2026-11-23:
    /// how close to death the town is): in the stores - towers, arrow
    /// supplies, garrisons and camps among them - and in the bowmen's
    /// quivers, each split into iron-headed and wooden; and the ballistas'
    /// bolts.
    pub fn arrow_count(&self) -> ArrowCount {
        let posts = |b: &&super::building::Building| matches!(b.kind(), Kind::Tower | Kind::ArrowSupply | Kind::FieldCamp) || is_garrison(b.kind());
        let at_posts: u32 = self.buildings.iter().flatten().filter(|b| b.built).filter(posts).map(|b| Cargo::QUIVER.iter().map(|&c| b.goods[c as usize]).sum::<u32>()).sum::<u32>() * ARROW_SHEAF;
        let bows = self.soldiers.iter().filter(|s| s.arm.bow());
        ArrowCount {
            // (By the count: a sheaf on the fletcher's shelf or in a
            // hauler's hands is the town's too.)
            stored_iron: self.count(Cargo::Arrows) * ARROW_SHEAF,
            stored_wood: self.count(Cargo::WoodArrows) * ARROW_SHEAF,
            at_posts,
            quivers: bows.clone().map(|s| s.arrows as u32).sum(),
            quivers_iron: bows.clone().map(|s| s.iron_arrows as u32).sum(),
            bowmen: bows.count() as u32,
            bolts: self.count(Cargo::Bolts),
            bolts_at_ballistas: self.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Ballista).map(|b| b.goods[Cargo::Bolts as usize]).sum(),
            ballistas: self.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Ballista).count() as u32,
        }
    }
}

/// A company's reach (`Game::company_reach`): each a centre and a radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompanyReach {
    pub shoots: Option<((f32, f32), f32)>,
    pub engages: Option<((f32, f32), f32)>,
    pub anywhere: bool,
}

/// The town's arrows (`Game::arrow_count`), one by one (not in sheaves).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArrowCount {
    /// In every store, iron-headed and wooden.
    pub stored_iron: u32,
    pub stored_wood: u32,
    /// Of those, at the towers, arrow supplies, garrisons and camps.
    pub at_posts: u32,
    /// In the bowmen's quivers, and how many of them iron-headed.
    pub quivers: u32,
    pub quivers_iron: u32,
    pub bowmen: u32,
    /// Ballista bolts in every store, of them at the ballistas, and how
    /// many ballistas stand (shown on the hover, the owner, 2026-11-23).
    pub bolts: u32,
    pub bolts_at_ballistas: u32,
    pub ballistas: u32,
}

impl ArrowCount {
    pub fn total(&self) -> u32 {
        self.stored_iron + self.stored_wood + self.quivers
    }

    /// How many full quivers (ARROWS_CARRIED) that is for each bowman, in
    /// tenths; None with no bowmen.
    pub fn quivers_each_tenths(&self) -> Option<u32> {
        (self.bowmen > 0).then(|| self.total() * 10 / (self.bowmen * ARROWS_CARRIED))
    }
}

/// A step straight toward `to`, over the garrison's own yard (which is
/// part of the building, so `step_to` would not go on it).
fn stride(s: &mut Soldier, to: (f32, f32)) {
    let (dx, dy) = (to.0 - s.x, to.1 - s.y);
    let d = dx.hypot(dy);
    if d > 0.01 {
        let step = s.speed().min(d);
        (s.x, s.y) = (s.x + dx / d * step, s.y + dy / d * step);
    }
}

/// A step along the path; true on arriving at its end.
fn walk(s: &mut Soldier, speed: f32) -> bool {
    let Some(&(tx, ty)) = s.path.get(s.next) else { return true };
    let (dx, dy) = (tx - s.x, ty - s.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d <= speed {
        (s.x, s.y) = (tx, ty);
        s.next += 1;
    } else {
        (s.x, s.y) = (s.x + dx / d * speed, s.y + dy / d * speed);
    }
    s.next >= s.path.len()
}

/// The most a company's line is drawn out across (`Command::Form`).
pub const LINE_WIDEST: u8 = COMPANY_RANK as u8 * 3;

/// Where the soldier in `place` of a company of `members`, `front` of them in
/// its front line, stands in formation, `rank` across: (how far back from
/// its middle, how far to its right) - the front line in ranks of `rank`
/// side by side, 5 px apart, the bowmen in rows a little wider behind them,
/// 4 px apart (`Game::place_in`; the line being drawn out, `Session`).
/// How far `p` lies from the way from `a` to `b`.
fn off_way(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let len = vx * vx + vy * vy;
    let t = if len > 0.0 { (((p.0 - a.0) * vx + (p.1 - a.1) * vy) / len).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - a.0 - vx * t).hypot(p.1 - a.1 - vy * t)
}

pub fn slot(front: usize, members: usize, rank: u8, place: usize) -> (f32, f32) {
    let wide = (rank as usize).max(1);
    if place < front {
        let (rank, file) = (place / wide, place % wide);
        let in_rank = (front - rank * wide).min(wide);
        (rank as f32 * 5.0, (file as f32 - (in_rank as f32 - 1.0) / 2.0) * 5.0)
    } else {
        // (Bowmen stand closer: as wide a row takes a few more of them.)
        let row = (wide * 5 / 4).max(1);
        let j = place - front;
        let ranks = front.div_ceil(wide);
        let rows_from = if front > 0 { (ranks - 1) as f32 * 5.0 + 8.0 } else { 0.0 };
        let in_row = (members - front - j / row * row).min(row);
        (rows_from + (j / row) as f32 * 5.0, ((j % row) as f32 - (in_row as f32 - 1.0) / 2.0) * 4.0)
    }
}

/// The place `i` of a company come free (its `front` in ranks of `rank`, the
/// bowmen in rows a quarter wider: `slot`): filled by the one behind, and so
/// on to the rear, the last man taking the place left open there.
fn close_up(members: &mut Vec<u32>, front: usize, rank: usize, mut i: usize) {
    let front = front.min(members.len());
    let (end, behind) = if i < front { (front, rank.max(1)) } else { (members.len(), (rank * 5 / 4).max(1)) };
    while i + behind < end {
        members.swap(i, i + behind);
        i += behind;
    }
    members.swap(i, end - 1);
    members.remove(end - 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten in three ranks of four: the second of the front rank falls, the
    /// man behind him steps up, and the one behind him; nobody else moves.
    #[test]
    fn the_man_behind_steps_up() {
        let mut members: Vec<u32> = (0..10).collect();
        close_up(&mut members, 10, 4, 1);
        assert_eq!(members, [0, 5, 2, 3, 4, 9, 6, 7, 8]);
    }

    /// A soldier before a spot they cannot step onto - an open pixel in a
    /// cell the walking grid has shut - slides up beside it and stands: no
    /// further along than the spot lies, never past it and back again. (A
    /// full step each way took the owner's bowman to and fro before his
    /// tent's standing spot at every tick, 1.5 and 1.8 px off, for days.)
    #[test]
    fn a_soldier_slides_up_beside_a_shut_spot_and_stands() {
        let mut game = Game::with_world(World::blank(256), 1);
        // (One post shuts its cell of the grid: x 104..108, y 100..104.)
        let i = game.world.idx(107, 103);
        game.world.cover[i] = C_FENCE;
        game.nav.rebuild(&game.world);
        let to = (104.5, 101.5);
        assert!(game.open_to_soldiers(to.0, to.1) && game.nav.cost_at(26, 25) == 0, "an open pixel in a shut cell");
        let mut s = Soldier::fresh(1, 103.0, 100.5, NONE, Arm::Bow, NO_COMPANY);
        let mut off = Vec::new();
        for _ in 0..8 {
            game.step_to(&mut s, to);
            off.push((s.x - to.0).hypot(s.y - to.1));
        }
        assert!(off.windows(2).all(|w| w[1] <= w[0] + 1e-4), "never further off again: {off:?}");
        assert!((s.x, s.y) == (103.0, 101.5), "standing beside it: {:?}", (s.x, s.y));
    }

    /// Soldiers and the dead wade a stream, slowly, and a river (soldiers
    /// since 2026-12-05, the owner's); villagers keep to their bridges.
    /// Across a stream from the town the dead are not taken for shut out by
    /// a wall (the owner, 2026-11-26: a giant stood for good on a stream's
    /// far bank).
    #[test]
    fn soldiers_and_the_dead_wade_a_stream_and_a_river() {
        use super::super::building::Pose;
        use super::super::dead::{DeadKind, Prey, Skeleton};
        let mut world = World::blank(512);
        // A stream 4 px across at x 300, rising at y 40 - a way round it
        // there; a river 12 px across at x 100.
        for y in 0..512 {
            for x in 94..106 {
                world.ground[y * 512 + x] = G_WATER;
            }
            for x in (298..302).filter(|_| y >= 40) {
                world.ground[y * 512 + x] = G_WATER;
            }
        }
        let mut game = Game::with_world(world, 2);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.0, y: 256.0, dx: 1.0, dy: 0.0 }).unwrap();
        let (n, goal) = (game.nav.n, (50, 100));
        let (walk, wade) = (build_field(&game.nav.cost, n, goal, None), build_field(&game.nav.wade, n, goal, None));
        let cells = |f: &Field| {
            let (mut x, mut y, mut k) = (100, 100, 0);
            while f.dir_at(x, y) < DIR_GOAL && k < 1_000 {
                (x, y, k) = (x + DIRS[f.dir_at(x, y) as usize].0, y + DIRS[f.dir_at(x, y) as usize].1, k + 1);
            }
            k
        };
        assert!(cells(&walk) > 2 * cells(&wade), "a villager goes round the stream, they who wade through it: {} cells, {}", cells(&walk), cells(&wade));
        assert!(wade.reaches(50.0, 256.0) && !walk.reaches(50.0, 256.0), "the river waded by soldiers, not by villagers");
        // A soldier wades it, slower than they walk.
        let mut s = Soldier::fresh(1, 330.0, 400.0, NONE, Arm::Bow, NO_COMPANY);
        let (mut wading, mut ticks) = (0, 0);
        while s.x > 270.0 && ticks < 1_000 {
            game.go_to(&mut s, (260.0, 400.0));
            wading += game.in_water(s.x, s.y) as u32;
            (game.clock.tick, ticks) = (game.clock.tick + 1, ticks + 1);
        }
        assert!(s.x <= 270.0, "the soldier crossed: at x {:.0} after {ticks} ticks", s.x);
        assert!(wading as f32 > 4.0 / SOLDIER_SPEED, "wading, slowly: {wading} ticks in the water");
        // A giant comes on through it to the town, and a skeleton beyond
        // it is not shut out: neither goes round.
        while game.dead_far.is_none() || game.wade_far.is_none() {
            game.tick();
        }
        assert!(game.wade_far.as_ref().unwrap().reaches(400.0, 400.0), "not shut out");
        let dead = |id: u32, x: f32, kind: DeadKind| Skeleton { id, x, y: 400.0, hp: 99, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (x, 400.0), striking: false, kind, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 };
        game.skeletons = vec![dead(1, 380.0, DeadKind::Giant), dead(2, 400.0, DeadKind::Skeleton)];
        let mut highest = 400.0f32;
        for _ in 0..2_000 {
            game.tick();
            highest = game.skeletons.iter().map(|s| s.y).fold(highest, f32::min);
            if game.skeletons.iter().all(|s| s.x < 290.0) {
                break;
            }
        }
        for s in &game.skeletons {
            assert!(s.x < 290.0, "{:?} across the stream: at ({:.0},{:.0})", s.kind, s.x, s.y);
        }
        assert!(highest > 200.0, "through it, not round it: up to y {highest:.0}");
    }
}
