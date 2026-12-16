//! The dead: skeletons that come out of the forest in small groups and walk
//! slowly in on the town hall, cutting down whoever they meet and setting
//! light to the buildings they pass. A building on fire burns slowly down.
//! From the fourth raid giants may walk with them: they club down the walls
//! the skeletons climb, and smash what the skeletons would burn. From the
//! second, hounds run ahead of them (`DeadKind`).

use super::building::{Kind, NONE};
use super::nav::{DIR_GOAL, DIR_NONE, DIRS};
use super::npc::State;
use super::*;
use super::noise::Noise;
use super::squares::Squares;
use rayon::prelude::*;
use crate::rng::hash01;

/// Whom a skeleton is after.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Prey {
    None,
    Villager(u32),
    Soldier(u32),
    /// One of the trader's horse carts, when there was a trader (till
    /// 2026-11-26; kept for older saves - after nothing).
    Cart(u8),
}

/// What a raid brings, by kind (`Game::raid_mix`).
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RaidMix {
    pub skeletons: u32,
    pub armoured: u32,
    pub giants: u32,
    pub hounds: u32,
    pub crows: u32,
    pub bloated: u32,
    pub necros: u32,
}

impl RaidMix {
    pub fn total(&self) -> u32 {
        self.skeletons + self.armoured + self.giants + self.hounds + self.crows + self.bloated + self.necros
    }

    /// The mix dealt out by `shares` (taken as parts of their sum), one for
    /// each: every kind by largest remainder, so the parts together are the
    /// mix to the head.
    pub fn split(&self, shares: &[f32]) -> Vec<RaidMix> {
        let all: f32 = shares.iter().sum();
        if shares.len() < 2 || all <= 0.0 {
            return vec![*self; shares.len().min(1)];
        }
        let deal = |n: u32| -> Vec<u32> {
            let exact: Vec<f32> = shares.iter().map(|s| n as f32 * s / all).collect();
            let mut out: Vec<u32> = exact.iter().map(|e| e.floor() as u32).collect();
            let mut order: Vec<usize> = (0..shares.len()).collect();
            order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
            let short = n.saturating_sub(out.iter().sum()) as usize;
            for &k in order.iter().cycle().take(short) {
                out[k] += 1;
            }
            out
        };
        let dealt = [self.skeletons, self.armoured, self.giants, self.hounds, self.crows, self.bloated, self.necros].map(deal);
        (0..shares.len()).map(|k| RaidMix { skeletons: dealt[0][k], armoured: dealt[1][k], giants: dealt[2][k], hounds: dealt[3][k], crows: dealt[4][k], bloated: dealt[5][k], necros: dealt[6][k] }).collect()
    }

    /// Each kind there is any of: how many, and its name.
    pub fn kinds(&self) -> Vec<(u32, &'static str)> {
        [(self.skeletons, "SKELETONS"), (self.armoured, "ARMOURED"), (self.giants, "GIANTS"), (self.hounds, "HOUNDS"), (self.crows, "CROWS"), (self.bloated, "BLOATED"), (self.necros, "NECROMANCERS")].into_iter().filter(|&(n, _)| n > 0).collect()
    }
}

/// What one of the dead is (`dokumentation/enemies-plan.md`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum DeadKind {
    Skeleton,
    /// GIANT_HP: it does not climb a wall but clubs it down, and smashes
    /// buildings rather than setting them alight.
    Giant,
    /// The dead's dogs: fast, scenting the living from afar, one blow;
    /// they do not climb a wall, and burn nothing.
    Hound,
    /// Carrion crows: flying over anything, pecking at the living out of
    /// doors; only arrows and bolts reach them.
    Crow,
    /// Walks behind its raid raising the fallen as skeletons, keeping away
    /// from soldiers; fights no one.
    Necromancer,
    /// A skeleton in rusted iron: arrows all but glance off it.
    Armoured,
    /// Swollen: it bursts at the first wall or building it comes to, or
    /// where it falls, in fire.
    Bloated,
}

impl DeadKind {
    /// Up in the air: over walls and water, out of reach of a blade.
    pub fn flies(self) -> bool {
        self == DeadKind::Crow
    }
}

/// How the war stands, for the music (`Game::war`): none of the dead
/// about; the dead on the map, a raid marching in; or the dead close to the
/// town or its soldiers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum War {
    Calm,
    Threat,
    Battle,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Skeleton {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    /// Blows it can still take.
    pub hp: u8,
    /// Ticks until it can strike again.
    pub wait: u16,
    pub prey: Prey,
    /// Whether it has reached the town hall, and since then the building it
    /// goes on to set alight.
    pub reached: bool,
    pub aim: u16,
    /// The building it has turned to, to tear it down: beside it, or on
    /// its way there (siege-plan.md, B). No more than TEAR_CROWD have
    /// one building (`Game::swarm`).
    #[serde(default)]
    pub lured: Option<u16>,
    /// Turned toward, and whether it is striking (for the picture).
    pub look: (f32, f32),
    pub striking: bool,
    pub kind: DeadKind,
    /// How far it went last tick: bowmen aim ahead of it by this
    /// (`Game::lead`).
    pub step: (f32, f32),
    /// Ticks it has been climbing the stone wall it stands at the foot of
    /// (WALL_CLIMB_TICKS takes it up; forgotten again as it crosses).
    pub climb: u16,
    /// A crow: the ticks it stays down low after pecking a soldier, within
    /// reach of blades (CROW_LOW).
    #[serde(default)]
    pub low: u16,
    /// Struck: shown till this tick (HURT_TICKS).
    #[serde(skip)]
    pub hurt: u64,
}

/// A raid come arrayed (the owner, 2026-11-25: "spread out, hold together,
/// and try to engage together"): its walkers in a front as broad as the
/// town it comes on (`Muster::fronted`), each kept to its place; halted
/// RAID_MUSTER short of the town's works till it is gathered, then
/// storming together (`Game::keep_musters`). Its hounds hunt about it
/// (`hounds`); crows fly free.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Muster {
    /// The raid's number.
    pub raid: u32,
    /// Its walkers: the id, the place across the front (px from its middle,
    /// to the right of the way it goes), how far behind the front rank, and
    /// - once the horn has blown - the tick it sets off to storm.
    pub slots: Vec<(u32, f32, f32, u64)>,
    /// When the first of it halted before the town, and how many it was then.
    pub halted: Option<u64>,
    pub strength: u32,
    /// The tick the horn blew to storm.
    pub storm: Option<u64>,
    /// How its front was made: 1, deep before broad (`fronted`, since
    /// 2026-11-29); 0, by a build before that - one rank as broad as the
    /// town - and made anew if it is still on the march (`keep_musters`).
    #[serde(default)]
    pub shaped: u8,
    /// The wave it rose with (`Game::waves_risen` then; since 2026-11-29)
    /// and which of that wave's bodies it is: the bodies of a wave storm
    /// on one horn (`Game::keep_musters`). Nought in a save from before:
    /// a raid alone.
    #[serde(default)]
    pub wave: u32,
    #[serde(default)]
    pub part: u8,
    /// The dice its front's packs are laid out by (`Muster::fronted`,
    /// siege-plan.md, R3): nought, no packs - a raid before the fourth, or
    /// from a save before them.
    #[serde(default)]
    pub dice: u32,
    /// The open ground where it will halt (`Game::room_before`): when it
    /// was last looked at, how broad the front was made for, and how far
    /// its middle lies to the right of where the raid's way meets the
    /// halt's line. Not saved: looked at anew after a load.
    #[serde(skip)]
    room: Option<(u64, f32, f32)>,
    /// The hounds that rose with it, by id: they hunt about it (HOUND_RING).
    /// None in a save from before 2026-12-01.
    #[serde(default)]
    pub hounds: Vec<u32>,
    /// The stretch of the town's works it goes for (`Aim`, since
    /// 2026-12-01). Not saved: picked anew - by the same dice - after a load.
    #[serde(skip)]
    pub aim: Option<Box<Aim>>,
}

/// Where a raid gathers before the town, by its dice (`Game::make_aim`):
/// a spot on the halt's line, and how many cells each cell of the band
/// outside that line (RAID_AIM_BAND deep) is from it over the ground the
/// dead walk - u16::MAX off the band - over a window of cells. The band's
/// way to the spot is down those counts (`Game::aim_step`).
#[derive(Clone, Debug, Default)]
pub struct Aim {
    pub at: (f32, f32),
    /// The tide it was made on (`Tide::mark`): made anew with the tide.
    mark: u64,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    dist: Vec<u16>,
    /// How near the spot one of it counts as come to it, in px.
    near: f32,
}

impl Aim {
    /// The count at a cell: None off the band, or outside the window.
    fn at_cell(&self, cx: i32, cy: i32) -> Option<u16> {
        let (lx, ly) = (cx - self.x0, cy - self.y0);
        if lx < 0 || ly < 0 || lx >= self.w || ly >= self.h {
            return None;
        }
        Some(self.dist[(ly * self.w + lx) as usize]).filter(|&d| d != u16::MAX)
    }

    /// The count under a pixel (`at_cell`).
    fn count(&self, x: f32, y: f32) -> Option<u16> {
        let c = CELL as f32;
        self.at_cell((x / c).floor() as i32, (y / c).floor() as i32)
    }

    /// On the band but not yet near the spot: one of the raid still on its
    /// way along the town to its stretch.
    fn on_the_way(&self, x: f32, y: f32) -> bool {
        self.count(x, y).is_some_and(|d| d as f32 * CELL as f32 > self.near)
    }
}

impl Muster {
    /// Walkers - each its id and kind, in the order they rose - in the
    /// front they have before the town, at most `breadth` px broad (the
    /// owner, 2026-11-29: "match up to the wall"): the skeletons rank behind
    /// rank, RAID_FILE apart - deep before broad: RAID_DEEP ranks at the
    /// least, so only a raid with the numbers fills the breadth and a small
    /// one is a bunch ("still bunched and not individuals on a long line");
    /// and no fewer abreast than twice the square root of their number,
    /// however small the town - but never broader than `room`, the open
    /// ground where it halts (`Game::room_before`; f32::MAX while that is
    /// not known). In groups: a gap of RAID_GROUP_GAP after
    /// every so many files. A last rank not full stands in its middle.
    /// Behind them a rank of the giants, one of the bloated and one of the
    /// necromancers, each spread along the whole front. (How it marches
    /// there: `Fold`.)
    ///
    /// With `dice` (not nought: a raid from the fourth on, siege-plan.md,
    /// R3) the front stands in packs in place of those groups: one to
    /// every RAID_PACK on foot, RAID_PACKS_MOST at the most, each so many
    /// files abreast as the dice give it - none under a third of another -
    /// and a gap of RAID_PACK_GAP to three times that between two of them,
    /// the gaps together no more than a third of the ground. So a wave
    /// strikes the wall in several places with ground between them, and
    /// its weight lies before another stretch another wave. Too few for
    /// two files to a pack: the groups, as ever.
    pub fn fronted(raid: u32, walkers: &[(u32, DeadKind)], breadth: f32, room: f32, dice: u32) -> Muster {
        let of = |pick: &dyn Fn(DeadKind) -> bool| walkers.iter().filter(|w| pick(w.1)).map(|w| w.0).collect::<Vec<u32>>();
        let behind = |k: DeadKind| matches!(k, DeadKind::Giant | DeadKind::Bloated | DeadKind::Necromancer);
        // (The skeletons in the first ranks, the armoured behind them: the
        // owner, 2026-11-29 - "make the base skeleton hit the meat grinder
        // first". They rise the other way round.)
        let mut foot = of(&|k| k == DeadKind::Skeleton);
        foot.extend(of(&|k| !behind(k) && k != DeadKind::Skeleton));
        let n = foot.len().max(1);
        let square = (2.0 * (n as f32).sqrt()).ceil() as usize;
        // (A group: half as many files again as the square root of them
        // all, six at the least. And as many files as the breadth holds
        // with the gaps between its groups.)
        let group = |files: usize| (1.5 * (files as f32).sqrt()).round().max(6.0) as usize;
        let broad = |files: usize| files as f32 * RAID_FILE + ((files - 1) / group(files)) as f32 * RAID_GROUP_GAP;
        let fill = |breadth: f32| {
            let mut files = (breadth.min(1.0e6) / RAID_FILE) as usize + 1;
            while files > 1 && broad(files) > breadth + RAID_FILE {
                files -= 1;
            }
            files
        };
        let files = n.div_ceil(RAID_DEEP).min(fill(breadth)).max(square).min(fill(room)).min(n);
        let group = group(files);
        let left = |file: usize| file as f32 * RAID_FILE + (file / group) as f32 * RAID_GROUP_GAP;
        // In packs: the gaps first (they take from the ground the files
        // have), then how many files stand in each.
        let packs = if dice == 0 { 1 } else { ((n as u32 + RAID_PACK / 2) / RAID_PACK).clamp(1, RAID_PACKS_MOST) as usize };
        let mut gaps: Vec<f32> = (1..packs).map(|j| RAID_PACK_GAP * (1.0 + 2.0 * hash01(dice, j as u32, 0x1EA0))).collect();
        let (all, most) = (gaps.iter().sum::<f32>(), breadth.min(room).min(1.0e6) / 3.0);
        if all > most {
            gaps.iter_mut().for_each(|g| *g *= most / all);
        }
        let gapped: f32 = gaps.iter().sum();
        let abreast = n.div_ceil(RAID_DEEP).max(square).min(((breadth.min(room).min(1.0e6) - gapped) / RAID_FILE).max(1.0) as usize).min(n);
        let in_packs = packs > 1 && abreast >= 2 * packs;
        let files = if in_packs { abreast } else { files };
        // (Where each pack ends, in files: by its share of the dice, one
        // file at the least.)
        let shares: Vec<f32> = (0..packs).map(|j| 0.5 + hash01(dice, j as u32, 0x9AC0)).collect();
        let whole: f32 = shares.iter().sum();
        let ends: Vec<usize> = (0..packs).scan(0.0f32, |acc, j| { *acc += shares[j]; Some(((files as f32 * *acc / whole).round() as usize).clamp(j + 1, files.saturating_sub(packs - 1 - j).max(j + 1))) }).collect();
        let left = |file: usize| if in_packs { file as f32 * RAID_FILE + gaps.iter().zip(&ends).filter(|&(_, &end)| file >= end).map(|(g, _)| g).sum::<f32>() } else { left(file) };
        let width = left(files - 1) + RAID_FILE;
        let mut slots = Vec::with_capacity(walkers.len());
        let mut rank = 0.0;
        for ids in foot.chunks(files) {
            let first = (files - ids.len()) / 2;
            for (j, &id) in ids.iter().enumerate() {
                slots.push((id, left(first + j) + RAID_FILE / 2.0 - width / 2.0, rank, 0));
            }
            rank += RAID_RANK;
        }
        // (A rank of them, evenly across the front's width.)
        let mut row = |ids: &[u32], rank: f32| {
            for (j, &id) in ids.iter().enumerate() {
                slots.push((id, ((j as f32 + 0.5) / ids.len() as f32 - 0.5) * width, rank, 0));
            }
        };
        for kind in [DeadKind::Giant, DeadKind::Bloated, DeadKind::Necromancer] {
            for ids in of(&|k| k == kind).chunks(files) {
                row(ids, rank + RAID_RANK);
                rank += 2.0 * RAID_RANK;
            }
        }
        Muster { raid, slots, shaped: 1, dice, ..Default::default() }
    }
}

/// How a raid's front folds into the column it marches in, and opens again
/// (the owner, 2026-11-29: over a bridge "they should all continue straight
/// toward the wall and then spread out, still bunched ... more like a shape
/// of a drop that expands toward the wall"). The column is as many abreast
/// as the square root of the raid's number, and no deeper than
/// RAID_COLUMN_DEEP ranks: the front cut into that many slices side by
/// side, each slice's files one behind another in the column's file - so
/// opening, every walker steps out sideways from behind its neighbour, none
/// across another's way. A walker is as far open as it is near the halt
/// itself: the head of the column before its tail.
#[derive(Clone, Copy)]
struct Fold {
    /// The front's left edge (px from its middle) and a slice's breadth.
    lo: f32,
    slice: f32,
    /// The column's files, and how many of the front's files lie in a slice.
    files: usize,
    deep: f32,
    /// Over how many px of the way before the halt it opens.
    fan: f32,
    /// How broad the front is.
    width: f32,
}

impl Fold {
    fn of(slots: &[(u32, f32, f32, u64)]) -> Fold {
        let (lo, hi) = slots.iter().fold((f32::MAX, f32::MIN), |a, s| (a.0.min(s.1), a.1.max(s.1)));
        let (lo, width) = (lo.min(hi) - RAID_FILE / 2.0, (hi - lo).max(0.0) + RAID_FILE);
        let n = slots.len().max(1);
        let abreast = (width / RAID_FILE).round().max(1.0) as usize;
        let files = ((n as f32).sqrt().ceil() as usize).max(n.div_ceil(RAID_COLUMN_DEEP)).clamp(1, abreast);
        let slice = width / files as f32;
        Fold { lo, slice, files, deep: (slice / RAID_FILE).ceil().max(1.0), fan: (RAID_FAN * (width - files as f32 * RAID_FILE).max(0.0) / 2.0).min(RAID_FAN_MAX), width }
    }

    /// How far open (0 the column, 1 the front) a walker is that has `far`
    /// px to go to the town's nearest work: open at the halt, RAID_MUSTER
    /// out, and from `fan` before it; the column where the town is not
    /// known yet.
    fn open(&self, far: Option<f32>) -> f32 {
        match far {
            Some(_) if self.fan < 1.0 => 1.0,
            Some(d) => (1.0 - (d - RAID_MUSTER) / self.fan).clamp(0.0, 1.0),
            None => 0.0,
        }
    }

    /// Where a walker is to be - across, and how far behind the first rank
    /// - whose place in the front is (`across`, `rank`), `open` open.
    fn place(&self, across: f32, rank: f32, open: f32) -> (f32, f32) {
        let file = (((across - self.lo) / self.slice).max(0.0) as usize).min(self.files - 1);
        let behind = ((across - self.lo - file as f32 * self.slice) / RAID_FILE).floor().clamp(0.0, self.deep - 1.0);
        let (ca, cr) = ((file as f32 + 0.5 - self.files as f32 / 2.0) * RAID_FILE, rank * self.deep + behind * RAID_RANK);
        (ca + (across - ca) * open, cr + (rank - cr) * open)
    }
}

/// For a tick: each arrayed walker's raid (an index into `Game::musters`),
/// place across and rank; and where each raid's front is, while it is on
/// the march in sight.
struct Arrays {
    /// By the walker's place in `Game::skeletons` (a map by id till
    /// 2026-11-29): its raid, its place now - across, and behind the first
    /// rank (`Fold::place`) - the tick it storms, and how far behind the
    /// first rank its place in the front is, where it halts (`mustered`).
    slots: Vec<Option<(usize, f32, f32, u64, f32)>>,
    fronts: Vec<Option<Front>>,
    /// Each hound running with a raid (`Muster::hounds`), by id, and the
    /// middle of that raid's walkers.
    packs: Vec<(u32, (f32, f32))>,
    /// Each one awake from a lair (`lair`), by id: the lair's middle - or,
    /// out wandering, where it makes for (`Lair::to`); riled, the building
    /// it goes for (`Lair::riled`) - whether out, the building riled at, and
    /// the lair's own middle.
    lairs: std::collections::HashMap<u32, ((f32, f32), bool, Option<u16>, (f32, f32))>,
    /// The living out of doors, by square, when the dead are many
    /// (`Living`).
    living: Option<Living>,
}

/// The living the dead may go for, by squares of LIVING_SQUARE px
/// (`Game::nearest_prey`): the villagers out of doors, and the soldiers out
/// - each its id and place, a soldier also whether it is up on a work.
/// Made each tick while the dead are DEAD_MANY or more: each of them looks
/// for prey every ten ticks, and looked over every villager of the town.
struct Living {
    /// (And whether a newcomer on the way in: `Npc::newcomer`.)
    villagers: Vec<(u32, f32, f32, bool)>,
    villagers_by: Squares,
    soldiers: Vec<(u32, f32, f32, bool)>,
    soldiers_by: Squares,
}

const LIVING_SQUARE: f32 = 48.0;
/// So many of the dead and more: the living are put by square for them.
const DEAD_MANY: usize = 128;

impl Living {
    fn of(game: &Game) -> Living {
        let villagers: Vec<(u32, f32, f32, bool)> = game.npcs.iter().filter(|n| n.visible()).map(|n| (n.id, n.x, n.y, n.newcomer())).collect();
        let soldiers: Vec<(u32, f32, f32, bool)> = game.soldiers.iter().filter(|m| m.visible()).map(|m| (m.id, m.x, m.y, m.up.is_some())).collect();
        Living { villagers_by: Squares::of(LIVING_SQUARE, villagers.iter().map(|v| (v.1, v.2))), soldiers_by: Squares::of(LIVING_SQUARE, soldiers.iter().map(|m| (m.1, m.2))), villagers, soldiers }
    }
}

/// A raid on the march: the middle of those of it in sight, the way it
/// goes, and their mean rank. And, where some of it are slower than the
/// rest - its giants - the middle and mean rank of those: the raid keeps
/// to its slowest (`keeps_rank`), so it comes before the town together.
/// (Till 2026-11-29 each held only to the middle of them all: the
/// skeletons were at the halt 1,500 ticks and more before a giant, waited
/// out their time for it and stormed without it, and it came on alone.)
#[derive(Clone, Copy)]
struct Front {
    c: (f32, f32),
    h: (f32, f32),
    rank: f32,
    slow: Option<((f32, f32), f32)>,
    /// And while those slowest are behind their place in it - a raid just
    /// risen, its giants in the midst of it and their place at its head -
    /// their pace and the fastest's: they hurry there at that
    /// (`Game::hurry`), where else the whole raid stood a thousand ticks
    /// and more till they had walked to it.
    hurry: Option<(f32, f32)>,
    /// Those slowest's own pace, and how far from the town's works they
    /// are, by the tide's measure, in the mean: what the rest keep to
    /// after the horn (`Game::hurry`). None with no tide there.
    storm: Option<(f32, f32)>,
}

/// How far off its place in the front one of a raid stands at a tick -
/// across it, and along (behind its rank, or before it): up to RAID_RAGGED
/// either way, by its id, and across a sway of RAID_SWAY more, to and fro
/// every RAID_SWAY_TICKS in its own time (a sawtooth's fold: no sines).
fn ragged(id: u32, tick: u64) -> (f32, f32) {
    let unit = |salt: u32| 2.0 * hash01(id, salt, 0x4A66) - 1.0;
    let phase = (tick + (hash01(id, 3, 0x4A66) * RAID_SWAY_TICKS as f32) as u64) % RAID_SWAY_TICKS;
    let sway = 4.0 * (phase as f32 / RAID_SWAY_TICKS as f32 - 0.5).abs() - 1.0;
    (unit(1) * RAID_RAGGED + sway * RAID_SWAY, unit(2) * RAID_RAGGED)
}

/// A walker's own pace on open ground.
pub(super) fn speed_of(kind: DeadKind) -> f32 {
    match kind {
        DeadKind::Giant => GIANT_SPEED,
        DeadKind::Hound => HOUND_SPEED,
        DeadKind::Skeleton | DeadKind::Necromancer => SKELETON_SPEED,
        DeadKind::Crow => CROW_SPEED,
        DeadKind::Armoured => ARMOURED_SPEED,
        DeadKind::Bloated => BLOATED_SPEED,
    }
}

impl Skeleton {
    /// One of the dead of a kind, fresh, at (x, y).
    pub fn new(id: u32, x: f32, y: f32, kind: DeadKind) -> Skeleton {
        let hp = match kind {
            DeadKind::Skeleton => SKELETON_HP,
            DeadKind::Giant => GIANT_HP,
            DeadKind::Hound => HOUND_HP,
            DeadKind::Crow => CROW_HP,
            DeadKind::Necromancer => NECRO_HP,
            DeadKind::Armoured => ARMOURED_HP,
            DeadKind::Bloated => BLOATED_HP,
        };
        Skeleton { id, x, y, hp, wait: 0, prey: Prey::None, reached: false, aim: NONE, look: (x, y), striking: false, kind, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 }
    }

    pub fn giant(&self) -> bool {
        self.kind == DeadKind::Giant
    }

    /// Up in the air, out of reach of blades: a crow but while it is down
    /// low after a peck at a soldier (CROW_LOW).
    pub fn aloft(&self) -> bool {
        self.kind.flies() && self.low == 0
    }
}


/// The lie of the land to the dead: what one of them reads of the game as
/// it is pushed and as it steps - the ground, its ways, where the town is
/// - none of which changes while they are pushed apart, so every core may
/// read it at once (`Game::step_dead`).
pub(super) struct Lay<'a> {
    world: &'a World,
    nav: &'a super::nav::Nav,
    tide: Option<&'a super::tide::Tide>,
    dead_far: Option<&'a super::nav::Field>,
    centre: (f32, f32),
    town_near: &'a [bool],
    /// The part of the map on screen, while the unseen are stepped less.
    view: Option<View>,
}

impl Lay<'_> {
    /// `Game::way_at`.
    fn way_at(&self, cx: i32, cy: i32) -> u8 {
        self.tide.map(|t| t.way.dir_at(cx, cy)).filter(|&d| d != DIR_NONE).or(self.dead_far.map(|f| f.dir_at(cx, cy))).unwrap_or(DIR_NONE)
    }

    /// `Game::far_off`.
    fn far_off(&self, x: f32, y: f32) -> bool {
        let (cx, cy) = self.centre;
        let seen = self.view.as_ref().is_some_and(|v| x >= v.x0 && x <= v.x1 && y >= v.y0 && y <= v.y1);
        (x - cx) * (x - cx) + (y - cy) * (y - cy) > RAID_DISTANCE * RAID_DISTANCE && !self.near_town(x, y) && !seen
    }

    /// Within RAID_DISTANCE of any of the town's buildings (`town_near`):
    /// a town grown far from its hall is not hurried through (the owner,
    /// 2026-11-25: a raid "spawned directly in my settalment" - his houses
    /// stood 1,960 px from the hall, and the dead hurried up to them).
    fn near_town(&self, x: f32, y: f32) -> bool {
        let (sq, w) = (TOWN_SQUARE as f32, self.world.size.div_ceil(TOWN_SQUARE));
        x >= 0.0 && y >= 0.0 && self.town_near.get(((y / sq) as usize).min(w - 1) * w + ((x / sq) as usize).min(w - 1)).copied().unwrap_or(false)
    }

    /// `Game::walled`.
    fn walled(&self, x: f32, y: f32) -> bool {
        !self.world.inside(x as i32, y as i32) || {
            let c = self.world.cover[self.world.idx(x as usize, y as usize)];
            // (A stone wall is not climbed: it stops them as a building does.)
            // (Nor is a moat's bank anything standing: it is drawn in the
            // earth of a building's site, a pixel or two of it each side of
            // the water - and held for a site, it shut the moat to the dead:
            // of 300 before a moated wall some 250 stood on the outer bank,
            // and a trickle got in where the bank's pixels left a gap. The
            // owner, 2026-11-29: "make sure that moat works, that they can
            // traverse them".)
            // (Nor a stone bridge's deck: walked over as the wooden one's.)
            stands_up(c) && !(is_wall(c) && c != M_GATE && !is_stone_wall(c)) && c != M_MOAT && c != M_TRENCH && !(c == M_SITE && self.world.moat_bank(x, y)) && !stone_deck(c)
        }
    }

    /// `Game::blocked`.
    fn blocked(&self, kind: DeadKind, x: f32, y: f32) -> bool {
        self.walled(x, y) || matches!(kind, DeadKind::Giant | DeadKind::Hound | DeadKind::Bloated) && is_wall(self.world.cover[self.world.idx(x as usize, y as usize)])
    }

    /// `Game::wades`, the water alone (`nav::wades`): a stream's or a
    /// river's (since 2026-11-29: RIVER_WIDEST).
    fn wades(&self, x: f32, y: f32) -> bool {
        super::nav::wades(self.world, self.nav, x, y)
    }

    /// `Game::barred`.
    fn barred(&self, kind: DeadKind, x: f32, y: f32) -> bool {
        self.blocked(kind, x, y) || {
            let i = self.world.idx(x as usize, y as usize);
            !passable(self.world.ground[i]) && !is_bridge(self.world.cover[i]) && !self.wades(x, y)
        }
    }

    /// Pushed away from the others close by (`DEAD_SPREAD`, `DEAD_PUSH`),
    /// so a raid comes on as a spread-out crowd and not in single file -
    /// but not onto what it may not step on, nor while far off and unseen
    /// (they hurry there, one behind another), nor in the air. (Each set against the
    /// others by where it stood as the tick began, `was`, as they are in
    /// `crowd`: else all of a crowd walking one way push one another on.)
    fn spread(&self, s: &mut Skeleton, was: (f32, f32), crowd: &Crowd) {
        if s.kind.flies() || self.far_off(s.x, s.y) {
            return;
        }
        let (mut px, mut py) = (0.0f32, 0.0f32);
        for &(id, ox, oy, giant, (gx, gy)) in crowd.near(was.0, was.1, s.giant()) {
            let reach = if giant || s.giant() { 2.0 * DEAD_SPREAD } else { DEAD_SPREAD };
            let (dx, dy) = (was.0 - ox, was.1 - oy);
            // (A giant gives way to giants alone: the rest step out of its
            // way. Pushed by a crowd gathered before it - a raid's ranks,
            // waiting their turn after the horn - it could not get through
            // them, and came to the wall long after them, 2026-11-29.)
            let d2 = dx * dx + dy * dy;
            if id == s.id || d2 >= reach * reach || s.giant() && !giant {
                continue;
            }
            let d = d2.sqrt();
            // (Two on the very same spot part by their ids.)
            let (ux, uy) = if d > 0.01 { (dx / d, dy / d) } else { let a = (s.id as f32) * 2.4; (a.cos(), a.sin()) };
            // (Out of a walking giant's way, not on before it: aside from
            // the line it walks, to the side it stands on - by its id,
            // dead ahead. Pushed straight away from it, those before a
            // giant were driven on ahead of it, out of a raid's ranks
            // gathered for the horn and up to the wall, 2026-11-29.)
            let g = (gx * gx + gy * gy).sqrt();
            let (ux, uy) = if giant && !s.giant() && g > 0.01 && dx * gx + dy * gy > -2.0 * g {
                let (hx, hy) = (gx / g, gy / g);
                let cross = hx * dy - hy * dx;
                let side = if cross.abs() > 0.5 { cross.signum() } else if s.id % 2 == 0 { 1.0 } else { -1.0 };
                (-hy * side, hx * side)
            } else {
                (ux, uy)
            };
            let k = 1.0 - d / reach;
            (px, py) = (px + ux * k, py + uy * k);
        }
        let m = (px * px + py * py).sqrt();
        if m < 0.01 {
            return;
        }
        let step = (m * DEAD_PUSH).min(DEAD_PUSH);
        // On the move, mostly aside: pushed from before and behind alone a
        // file would only bunch and stretch, never widen - so the push
        // across the way it goes counts in full, along it a third, and one
        // pressed only from before or behind steps out to its own side.
        let (wx, wy) = (s.x - was.0, s.y - was.1);
        let w = (wx * wx + wy * wy).sqrt();
        let (px, py) = if w > 0.01 {
            let (hx, hy) = (wx / w, wy / w);
            let along = px * hx + py * hy;
            let (mut lx, mut ly) = (px - along * hx, py - along * hy);
            if lx * lx + ly * ly < 0.0625 * m * m {
                let side = if s.id % 2 == 0 { 1.0 } else { -1.0 };
                (lx, ly) = (-hy * side * m, hx * side * m);
            }
            (lx + along * hx / 3.0, ly + along * hy / 3.0)
        } else {
            (px, py)
        };
        let m = (px * px + py * py).sqrt().max(0.01);
        let (ux, uy) = (px / m, py / m);
        // Straight away - or, with that way shut (crowded against a wall or
        // a building), along it one way or the other.
        let side = if s.id % 2 == 0 { 1.0 } else { -1.0 };
        // (Nor off the ground its way leads over onto ground with no way
        // on: at a pond's edge, where a stream's cell lies beside the
        // pond's own, four of a broad front pushed one another off the one
        // into the other every tick, stepped back, and stood there for
        // good - the peaceful town, 2026-11-29.)
        let c = CELL as f32;
        let leads = |x: f32, y: f32| self.way_at((x / c).floor() as i32, (y / c).floor() as i32) != DIR_NONE;
        let led = leads(s.x, s.y);
        for (wx, wy) in [(ux, uy), (-uy * side, ux * side), (uy * side, -ux * side)] {
            let (nx, ny) = (s.x + wx * step, s.y + wy * step);
            if !self.barred(s.kind, nx, ny) && (!led || leads(nx, ny)) {
                (s.x, s.y) = (nx, ny);
                return;
            }
        }
    }
}

/// A body of a wave (`Game::wave_bodies`): where it rises on the map's
/// edge, its share of the wave's numbers, whether its way is a small
/// one - which rests the waves after it was used - and whether it is a
/// valley's side gorge (`World::raid_gorge`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub at: (f32, f32),
    pub share: f32,
    pub small: bool,
    pub gorge: bool,
}

impl Game {
    /// The lie of the land to the dead, as it is now (`Lay`).
    pub(super) fn lay(&self) -> Lay<'_> {
        Lay { world: &self.world, nav: &self.nav, tide: self.tide.as_ref(), dead_far: self.dead_far.as_ref(), centre: self.centre(), town_near: &self.town_near, view: self.view.filter(|_| self.lod) }
    }
}

impl Game {
    /// The war as the music has it (the owner, 2026-12-05): the battle
    /// while blows are struck between the dead and the town - BATTLE_LULL
    /// after the last, the dead near or not; else the threat while the dead
    /// walk; else calm.
    pub fn battle(&self) -> War {
        if self.skeletons.is_empty() {
            War::Calm
        } else if self.last_blow > 0 && self.clock.tick < self.last_blow + BATTLE_LULL {
            War::Battle
        } else {
            War::Threat
        }
    }

    /// How the war stands: Battle while any of the dead is within about
    /// `reach` of a building or a soldier, Threat while there are dead on
    /// the map, else Calm. (On a grid of 64 px cells, each building's and
    /// soldier's neighbourhood marked once: cheap enough to ask each second.)
    pub fn war(&self, reach: f32) -> War {
        if self.skeletons.is_empty() {
            return War::Calm;
        }
        const CELL: f32 = 64.0;
        let n = (self.world.size as f32 / CELL).ceil() as i32;
        let r = (reach / CELL).ceil() as i32;
        let cell = |x: f32, y: f32| (((x / CELL) as i32).clamp(0, n - 1), ((y / CELL) as i32).clamp(0, n - 1));
        let mut near = vec![false; (n * n) as usize];
        let built = self.buildings.iter().flatten().map(|b| (b.pose.x, b.pose.y));
        for (cx, cy) in built.chain(self.soldiers.iter().map(|s| (s.x, s.y))).map(|(x, y)| cell(x, y)) {
            for dy in -r..=r {
                for dx in -r..=r {
                    let (x, y) = (cx + dx, cy + dy);
                    if dx * dx + dy * dy <= r * r && (0..n).contains(&x) && (0..n).contains(&y) {
                        near[(y * n + x) as usize] = true;
                    }
                }
            }
        }
        if self.skeletons.iter().any(|s| {
            let (x, y) = cell(s.x, s.y);
            near[(y * n + x) as usize]
        }) {
            War::Battle
        } else {
            War::Threat
        }
    }

    /// On the morning of the first raid (`Game::first_raid`), and every
    /// RAID_DAYS after that, a raid sets out from the place they come from:
    /// more of them the more raids have come (`raid_size`).
    pub(super) fn raise_dead(&mut self) {
        if !self.raids || self.hall.is_none() || self.dead_far.is_none() {
            return;
        }
        let day = self.clock.day();
        if day < self.raid_day(self.raids_sent) {
            return;
        }
        // By a way of its own for each raid, and from RAID_WAYS_FROM
        // strong by several (`wave_bodies`).
        let mix = self.raid_mix(self.raids_sent + 1, day);
        let bodies = self.wave_bodies(self.raids_sent, mix.total());
        if bodies.is_empty() {
            return;
        }
        // (A small way a body comes by rests the next waves.)
        let wave = self.raids_sent;
        self.path_rests.retain(|r| r.2 > wave);
        for (k, b) in bodies.iter().enumerate().filter(|(_, b)| b.small) {
            let rest = RAID_WAY_RESTS.0 + (hash01(self.world.seed, wave, 0x2E57 + k as u32) * (RAID_WAY_RESTS.1 - RAID_WAY_RESTS.0 + 1) as f32) as u32;
            self.path_rests.push((b.at.0, b.at.1, wave + 1 + rest.min(RAID_WAY_RESTS.1)));
        }
        self.raids_sent += 1;
        self.last_wave = mix.total();
        self.raise_bodies(&bodies, mix, self.raids_sent);
    }

    /// The ways raid `wave` (the next to come is `raids_sent`) comes by,
    /// `strength` strong: where each body rises on the map's edge and its
    /// share of the wave, the largest first (the owner, 2026-11-29: "select
    /// one way, but split first when the wave are 200+ in size";
    /// siege-plan.md, R2). One way till RAID_WAYS_FROM, as ever
    /// (`raid_bearing`); then as many as that allows, each RAID_WAYS_APART
    /// and more from the others. A way's share is its size - a walled
    /// map's mouth by its breadth (`World::raid_sizes`), on open land
    /// every side alike - times a roll of nought to RAID_SHARE_MOST, the
    /// same for a map and a wave every time; a body of fewer than
    /// RAID_BODY_LEAST walks with the largest. A small way that a wave
    /// came by rests (`path_rests`): it is passed over, the next taken.
    /// A valley's side gorge (dokumentation/valley-ways-plan.md; the owner,
    /// 2026-11-30: "never the entire army") comes after its mouth, so a
    /// wave of one way never comes by one, and takes RAID_GORGE_SHARE_MOST
    /// of a wave at the most, the rest going to the mouth.
    /// Empty while the ways in are not mapped.
    pub fn wave_bodies(&self, wave: u32, strength: u32) -> Vec<Body> {
        let seed = self.world.seed;
        let most = 1 + RAID_WAYS_FROM.iter().filter(|&&n| strength >= n).count();
        let apart = |at: (f32, f32), taken: &[Body]| taken.iter().all(|b| (b.at.0 - at.0).hypot(b.at.1 - at.1) >= RAID_WAYS_APART);
        // (Each as its spot, its size and whether it is a small one.)
        let mut ways: Vec<Body> = Vec::new();
        let mapped = &self.world.raid_ways;
        if !mapped.is_empty() {
            // A walled map: its ways in, from the one `raid_bearing` takes
            // round - in turn for the first RAIDS_SIDES, then any by the
            // dice, a valley's gorge as likely as its mouth (the owner,
            // 2026-12-01: "mouth and gorges equal") - those resting left out
            // (all of them resting: none is). Each rises anywhere across its
            // opening, by the wave's dice (`raid_from_in`).
            let sizes: Vec<f32> = (0..mapped.len()).map(|k| self.world.raid_sizes.get(k).copied().unwrap_or(1.0).max(1.0)).collect();
            let (all, widest) = (sizes.iter().sum::<f32>(), sizes.iter().copied().fold(0.0, f32::max));
            let first = self.lead_way(wave);
            let spot = |k: usize| self.raid_from_in(k, hash01(seed, wave, 0x5B07 + k as u32));
            // (A way rests by its opening: where in it a wave rose is the
            // dice's.)
            let rests = |k: usize| wave >= RAIDS_SIDES && self.path_rests.iter().any(|&(x, y, till)| wave < till && self.in_way(k, (x, y)));
            let order: Vec<usize> = (0..mapped.len()).map(|j| (first + j) % mapped.len()).collect();
            let gorge = |k: usize| self.world.raid_gorge.get(k).copied().unwrap_or(false);
            let rested = order.iter().all(|&k| rests(k));
            for &k in &order {
                let Some(at) = spot(k) else { continue };
                if ways.len() < most && (rested || !rests(k)) && apart(at, &ways) {
                    // (The way that leads takes the wave's main share, as
                    // the widest would.)
                    let share = if ways.is_empty() { widest } else { sizes[k] };
                    ways.push(Body { at, share, small: mapped.len() > 1 && sizes[k] < RAID_SMALL_WAY * all, gorge: gorge(k) });
                }
            }
        } else {
            // Open land: the side `raid_bearing` gives, and more sides by
            // the wave's dice (a point in the unit disc is a way to look).
            let toward = self.raid_bearing(wave).0;
            if let Some(at) = self.raid_from_by((toward.cos(), toward.sin())) {
                ways.push(Body { at, share: 1.0, small: false, gorge: false });
            }
            for roll in 0..32 {
                if ways.len() >= most || ways.is_empty() {
                    break;
                }
                let (ux, uy) = (2.0 * hash01(seed, wave, 0x3A70 + 2 * roll) - 1.0, 2.0 * hash01(seed, wave, 0x3A71 + 2 * roll) - 1.0);
                let d = (ux * ux + uy * uy).sqrt();
                if !(0.1..=1.0).contains(&d) {
                    continue;
                }
                if let Some(at) = self.raid_from_by((ux / d, uy / d)).filter(|&at| apart(at, &ways)) {
                    ways.push(Body { at, share: 1.0, small: false, gorge: false });
                }
            }
        }
        // Shares: size by the roll; one way alone takes all.
        if ways.len() > 1 {
            for (k, b) in ways.iter_mut().enumerate() {
                b.share *= RAID_SHARE_MOST * hash01(seed, wave, 0xB0D1 + k as u32);
            }
            let all: f32 = ways.iter().map(|b| b.share).sum();
            if all <= 0.0 {
                ways.truncate(1);
            } else {
                ways.iter_mut().for_each(|b| b.share /= all);
                // (Largest first - the first found, of two alike.)
                ways.sort_by(|a, b| b.share.total_cmp(&a.share));
                let least = RAID_BODY_LEAST / strength.max(1) as f32;
                let kept = ways.iter().filter(|b| b.share >= least).count().max(1);
                let gone: f32 = ways[kept..].iter().map(|b| b.share).sum();
                ways.truncate(kept);
                ways[0].share += gone;
            }
        }
        if let [only] = ways.as_mut_slice() {
            only.share = 1.0;
        }
        ways
    }

    /// Whether a raiding party rises on `day`, and when in it (a share of
    /// the day): from the day after the main army's second wave, with
    /// chance PARTY_CHANCE, by the day's dice - the same for a map every
    /// time.
    pub fn party_at(&self, day: u32) -> Option<f32> {
        if day <= self.raid_day(1) {
            return None;
        }
        (hash01(self.world.seed, day, 0x9A27) < PARTY_CHANCE).then(|| hash01(self.world.seed, day, 0x9A28))
    }

    /// A raiding party rises, on its day and hour (`party_at`), once the
    /// main army's second wave has come (the owner, 2026-12-02): 15% to
    /// 30% of the last wave's plain skeletons and its share of armoured,
    /// on the map's edge nearest the least defended building, which it
    /// goes for. No horn, no muster: it comes on as it is. False if none
    /// rose.
    pub fn raise_party(&mut self) -> bool {
        if !self.raids || self.hall.is_none() || self.dead_far.is_none() || self.raids_sent < 2 {
            return false;
        }
        let day = self.clock.day();
        if self.party_day == day + 1 || self.party_at(day).is_none_or(|at| self.clock.day_frac() < at) {
            return false;
        }
        self.party_day = day + 1;
        let alive: Vec<u32> = self.skeletons.iter().map(|s| s.id).collect();
        self.parties.retain(|&(a, b)| alive.iter().any(|id| (a..=b).contains(id)));
        let Some(target) = self.least_defended(None, Some(false)).or_else(|| self.least_defended(None, None)) else { return false };
        let Some(to) = self.buildings[target as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return false };
        let roll = hash01(self.world.seed, day, 0x9A29);
        let Some(from) = self.party_from(to, roll) else { return false };
        let n = (self.raid_size(self.raids_sent) as f32 * PARTY_SHARE * (1.0 + roll)).round().max(1.0) as u32;
        let armoured = self.armoured_in(self.kinds_wave(self.raids_sent), n);
        let first = self.next_skeleton;
        for k in 0..n + armoured {
            let id = self.next_skeleton;
            self.next_skeleton += 1;
            let (sx, sy) = self.edge_place(from, k, 6.0);
            let mut s = Skeleton::new(id, sx, sy, if k < armoured { DeadKind::Armoured } else { DeadKind::Skeleton });
            (s.look, s.aim) = (to, target);
            self.skeletons.push(s);
        }
        self.parties.push((first, self.next_skeleton - 1));
        true
    }

    /// Where a raiding party for (x, y) rises: on a walled map by the way in
    /// nearest it, anywhere across it by `roll`; else the spot on the edge
    /// most in line with it from the town.
    fn party_from(&self, (x, y): (f32, f32), roll: f32) -> Option<(f32, f32)> {
        let ways = &self.world.raid_ways;
        if let Some(k) = (0..ways.len()).min_by(|&a, &b| (ways[a].0 - x).hypot(ways[a].1 - y).total_cmp(&(ways[b].0 - x).hypot(ways[b].1 - y))) {
            return self.raid_from_in(k, roll);
        }
        let (cx, cy) = self.centre();
        let d = (x - cx).hypot(y - cy).max(1.0);
        self.raid_from_by(((x - cx) / d, (y - cy) / d))
    }

    /// One of a raiding party's (`Game::parties`)?
    pub fn in_party(&self, id: u32) -> bool {
        self.parties.iter().any(|&(a, b)| (a..=b).contains(&id))
    }

    /// The building a raiding party goes for (the owner, 2026-12-02: "the
    /// least defended"): of those standing that burn and are not alight,
    /// the one farthest from any defence - a company where it stands (at
    /// its post out, else at its garrison) or a tower of any kind; with
    /// none, from the town hall - less PARTY_DRIFT of its distance from
    /// `from` (a party picking anew, from where it is). Only those inside
    /// the works or only those outside, as `inside` asks.
    pub fn least_defended(&self, from: Option<(f32, f32)>, inside: Option<bool>) -> Option<u16> {
        let mut guards: Vec<(f32, f32)> = self
            .companies
            .iter()
            .filter(|c| !c.members.is_empty())
            .filter_map(|c| if c.out { Some(c.post) } else { self.buildings.get(c.home as usize)?.as_ref().map(|b| (b.pose.x, b.pose.y)) })
            .collect();
        guards.extend(self.buildings.iter().flatten().filter(|b| b.built && stone_tower(b.kind())).map(|b| (b.pose.x, b.pose.y)));
        if guards.is_empty() {
            guards.push(self.centre());
        }
        self.buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let b = b.as_ref().filter(|b| b.built && b.burning == 0 && burns(b.kind()))?;
                if inside.is_some_and(|w| self.within_works(b.door.0 as f32, b.door.1 as f32) != w) {
                    return None;
                }
                let (x, y) = (b.pose.x, b.pose.y);
                let far = guards.iter().map(|g| (g.0 - x).hypot(g.1 - y)).fold(f32::MAX, f32::min);
                let drift = from.map_or(0.0, |(fx, fy)| (fx - x).hypot(fy - y) * PARTY_DRIFT);
                Some((far - drift, i as u16))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    /// A wave rises in its bodies (`wave_bodies`), each by its own spot on
    /// the map's edge with its share of `mix`, on one horn: raid `raid`.
    pub(super) fn raise_bodies(&mut self, bodies: &[Body], mix: RaidMix, raid: u32) {
        self.hear_all(Noise::Horn);
        self.waves_risen += 1;
        self.raid_from = bodies.first().map(|b| b.at);
        self.raid_spots = bodies.iter().map(|b| b.at).collect();
        let shares: Vec<f32> = bodies.iter().map(|b| b.share).collect();
        for (k, (b, part)) in bodies.iter().zip(mix.split(&shares)).enumerate() {
            self.raise_body(b.at, part, raid, k as u8);
        }
    }

    /// A wave rises by the spot (x, y) on the map's edge, the horn blown:
    /// `mix` of each kind, arrayed as raid `raid` (`Muster`) - a wave in
    /// one body, as one spawned by hand from a side is (`Game::spawn_wave`).
    pub(super) fn raise_wave(&mut self, at: (f32, f32), mix: RaidMix, raid: u32) {
        self.raise_bodies(&[Body { at, share: 1.0, small: false, gorge: false }], mix, raid);
    }

    /// One body of the wave rising now (`waves_risen`), its `part`: `mix`
    /// raised by the spot (x, y), its walkers arrayed (`Muster`).
    fn raise_body(&mut self, (x, y): (f32, f32), mix: RaidMix, raid: u32, part: u8) {
        let raise = |game: &mut Game, k: u32, r: f32, kind: DeadKind| {
            let id = game.next_skeleton;
            game.next_skeleton += 1;
            let (sx, sy) = game.edge_place((x, y), k, r);
            let mut s = Skeleton::new(id, sx, sy, kind);
            s.look = (x, y);
            game.skeletons.push(s);
        };
        let first = self.next_skeleton;
        let RaidMix { skeletons, armoured, giants, hounds, crows, bloated, necros } = mix;
        for k in 0..skeletons + armoured {
            raise(self, k, 6.0, if k < armoured { DeadKind::Armoured } else { DeadKind::Skeleton });
        }
        // The giants walk at the back; the hounds run about them all.
        for k in 0..giants {
            raise(self, k, 14.0, DeadKind::Giant);
        }
        for k in 0..hounds {
            raise(self, k, 10.0, DeadKind::Hound);
        }
        // (Nothing flies before Y3: CROWS_YEAR.)
        for k in 0..crows {
            raise(self, k, 8.0, DeadKind::Crow);
        }
        for k in 0..bloated {
            raise(self, k, 12.0, DeadKind::Bloated);
        }
        // The necromancers at the very back.
        for k in 0..necros {
            raise(self, k, 20.0, DeadKind::Necromancer);
        }
        // All but the hounds and crows come on arrayed (`Muster`), in a
        // front as broad as the town seen from here; the hounds hunt about
        // it (`Muster::hounds`).
        let walkers: Vec<(u32, DeadKind)> = self.skeletons.iter().filter(|s| s.id >= first && !matches!(s.kind, DeadKind::Hound | DeadKind::Crow)).map(|s| (s.id, s.kind)).collect();
        if !walkers.is_empty() {
            // (From raid RAID_PACKS_FROM its front stands in packs, by its own dice.)
            let dice = if self.raids_sent >= RAID_PACKS_FROM { crate::rng::hash2(self.world.seed, self.waves_risen, 0x9AC5 + part as u32) | 1 } else { 0 };
            let hounds = self.skeletons.iter().filter(|s| s.id >= first && s.kind == DeadKind::Hound).map(|s| s.id).collect();
            self.musters.push(Muster { wave: self.waves_risen, part, hounds, ..Muster::fronted(raid, &walkers, self.breadth_from((x, y)), f32::MAX, dice) });
        }
    }

    /// The dead with these ids arrayed as raid `raid` where they stand, as
    /// a raid risen is (`raise_wave`) - its hounds hunting about it: for a
    /// test or a picture that sets its own dead down.
    pub fn array_raid(&mut self, raid: u32, ids: &[u32]) {
        let walkers: Vec<(u32, DeadKind, f32, f32)> = self.skeletons.iter().filter(|s| ids.contains(&s.id) && s.kind != DeadKind::Hound).map(|s| (s.id, s.kind, s.x, s.y)).collect();
        let hounds = self.skeletons.iter().filter(|s| ids.contains(&s.id) && s.kind == DeadKind::Hound).map(|s| s.id).collect();
        let n = walkers.len().max(1) as f32;
        let middle = (walkers.iter().map(|w| w.2).sum::<f32>() / n, walkers.iter().map(|w| w.3).sum::<f32>() / n);
        let kinds: Vec<(u32, DeadKind)> = walkers.iter().map(|w| (w.0, w.1)).collect();
        self.musters.push(Muster { hounds, ..Muster::fronted(raid, &kinds, self.breadth_from(middle), f32::MAX, 0) });
    }

    /// How broad the town is, seen from (x, y): its buildings within
    /// TIDE_REACH of the hall, from the leftmost to the rightmost across
    /// the straight line from there to the hall - and a wall's section
    /// more. (By the buildings' middles; sqrt, not hypot: the same on
    /// every machine.)
    pub fn breadth_from(&self, (x, y): (f32, f32)) -> f32 {
        let (cx, cy) = self.centre();
        let d = ((cx - x) * (cx - x) + (cy - y) * (cy - y)).sqrt().max(1.0);
        let (ux, uy) = ((cx - x) / d, (cy - y) / d);
        let across = self.buildings.iter().flatten().filter(|b| (b.pose.x - cx).abs() <= TIDE_REACH && (b.pose.y - cy).abs() <= TIDE_REACH).map(|b| (b.pose.y - cy) * ux - (b.pose.x - cx) * uy);
        let (lo, hi) = across.fold((0.0f32, 0.0f32), |(lo, hi), a| (lo.min(a), hi.max(a)));
        hi - lo + WALL_SECTION
    }

    /// Where the `k`-th of a crowd rises by the spot (x, y) on the map's
    /// edge: spread round it, the more the wider and from `r` out - along
    /// the edge, hardly in from it, never off the map. All of them on the
    /// border.
    fn edge_place(&self, (x, y): (f32, f32), k: u32, r: f32) -> (f32, f32) {
        // (The way in from the edge the spot is by, and along it.)
        let size = self.world.size as f32;
        let (nx, ny) = [(x, (1.0, 0.0)), (size - x, (-1.0, 0.0)), (y, (0.0, 1.0)), (size - y, (0.0, -1.0))].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or((1.0, 0.0), |e| e.1);
        let (a, r) = (k as f32 * 2.4, r + 2.5 * (k as f32).sqrt());
        let (ox, oy) = (a.cos() * r, a.sin() * r);
        let (side, depth) = (ox * -ny + oy * nx, (ox * nx + oy * ny).abs() * 0.3);
        // (Somewhere the town can be walked to from, as the spot itself
        // is: at a valley's mouth the ground beside it is rock, and one
        // set down there stood on the edge for good - 2026-11-25. Nearer
        // the spot till it is, at the last on it.)
        let walks = |x: f32, y: f32| self.dead_far.as_ref().is_none_or(|f| f.reaches(x, y)) && passable(self.world.ground[self.world.idx(x as usize, y as usize)]);
        [1.0, 0.5, 0.25, 0.0]
            .into_iter()
            .map(|near| {
                let (sx, sy) = (x + (-ny * side + nx * depth) * near, y + (nx * side + ny * depth) * near);
                (sx.clamp(2.0, size - 2.0), sy.clamp(2.0, size - 2.0))
            })
            .find(|&(sx, sy)| walks(sx, sy))
            .unwrap_or((x.clamp(2.0, size - 2.0), y.clamp(2.0, size - 2.0)))
    }

    /// The spot on the map's edge (RAID_EDGE in from it) nearest a place.
    fn nearest_edge(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (lo, hi) = (RAID_EDGE, self.world.size as f32 - RAID_EDGE);
        let (cx, cy) = (x.clamp(lo, hi), y.clamp(lo, hi));
        [(cx - lo, (lo, cy)), (hi - cx, (hi, cy)), (cy - lo, (cx, lo)), (hi - cy, (cx, hi))].into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or((lo, cy), |e| e.1)
    }

    /// What raid `wave` (the first is 1) brings, coming on `day`: the
    /// skeletons, so many of them armoured, and the other kinds - the ones
    /// that come raid by raid (armoured, hounds, crows, the bloated) by the
    /// raids at the old pace (`kinds_wave`). A wave is never smaller than
    /// the last (the owner, 2026-11-26): what is short of it comes as
    /// skeletons. (`raise_dead` sends it; the wave timer's tip tells it
    /// ahead, by the town as it is now - the skeletons grow with the
    /// people.)
    pub fn raid_mix(&self, wave: u32, day: u32) -> RaidMix {
        self.mix_over(wave, day, self.last_wave)
    }

    /// `raid_mix`, no smaller than `floor` in all.
    pub(super) fn mix_over(&self, wave: u32, day: u32, floor: u32) -> RaidMix {
        let kw = self.kinds_wave(wave);
        let (giants, hounds, necros) = (self.giants_in(wave), self.hounds_in(kw), self.necros_in(wave));
        let crows = if self.years_in(day) >= CROWS_YEAR { self.crows_in(kw) } else { 0 };
        let bloated = self.bloated_in(kw);
        let others = giants + hounds + crows + bloated + necros;
        // (The armoured on top of the plain skeletons since 2026-12-02, the
        // owner: "only the base skeleton in that number"; a share of them
        // before.)
        let size = self.raid_size(wave).max(floor.saturating_sub(others));
        let armoured = self.armoured_in(kw, size);
        RaidMix { skeletons: size, armoured, giants, hounds, crows, bloated, necros }
    }

    /// How many of raid `wave`'s `size` skeletons wear iron: none before
    /// ARMOURED_FROM, then a share growing raid by raid.
    pub fn armoured_in(&self, wave: u32, size: u32) -> u32 {
        if wave < ARMOURED_FROM {
            return 0;
        }
        let share = (ARMOURED_SHARE + (wave - ARMOURED_FROM) as f32 * ARMOURED_SHARE_GROW).min(ARMOURED_SHARE_MOST);
        (size as f32 * share).round() as u32
    }

    /// How many bloated dead raid `wave` (the first is 1) brings: none
    /// before BLOATED_FROM, then BLOATED_BASE, BLOATED_GROW more every
    /// BLOATED_EVERY raids, up to BLOATED_MOST.
    pub fn bloated_in(&self, wave: u32) -> u32 {
        if wave < BLOATED_FROM {
            return 0;
        }
        (BLOATED_BASE + (wave - BLOATED_FROM) / BLOATED_EVERY * BLOATED_GROW).min(BLOATED_MOST)
    }

    /// How many necromancers raid `wave` (the first is 1) brings: none
    /// before NECROS_FROM, then one, one more every NECROS_EVERY raids, up
    /// to NECROS_MOST.
    pub fn necros_in(&self, wave: u32) -> u32 {
        // (And by the year: from NECROS_YEAR, enough to have one more on
        // the field each quarter.)
        let y = self.years_in(self.raid_day(wave.saturating_sub(1)));
        let wanted = if y >= NECROS_YEAR { 1 + ((y - NECROS_YEAR) * NECROS_A_YEAR) as u32 } else { 0 };
        // (From Y2 on by the field alone: one with every daily raid had
        // a dozen on the field within a fortnight.)
        if y >= 1.0 {
            let on_field = self.skeletons.iter().filter(|s| s.kind == DeadKind::Necromancer).count() as u32;
            return wanted.saturating_sub(on_field);
        }
        if wave < NECROS_FROM { 0 } else { (1 + (wave - NECROS_FROM) / NECROS_EVERY).min(NECROS_MOST) }
    }

    /// The raid `wave` would be at the raids' old pace - a raid every
    /// RAID_DAYS_LATER days - for the kinds that come raid by raid (the
    /// armoured, hounds, crows, the bloated). In Y1 the raid itself; from
    /// Y2, where a raid comes every day, those before Y2 and one for every
    /// RAID_DAYS_LATER days since. (By the raid, a week of daily raids in
    /// Y2 brought the armoured and the bloated on together, and the towns
    /// fell in its first weeks, 2026-11-25.)
    pub fn kinds_wave(&self, wave: u32) -> u32 {
        let year2 = self.raids_year2();
        let day = self.raid_day(wave.saturating_sub(1));
        if day < year2 {
            return wave;
        }
        let before = (1..=wave).take_while(|&w| self.raid_day(w - 1) < year2).count() as u32;
        before + 1 + (day - year2) / RAID_DAYS_LATER
    }

    /// Years since the start of the year the town was founded in, at `day`:
    /// 0 to 1 in Y1, 1.5 at mid Y2 (the game's own years) -
    /// the dead's, `wave_later` days behind the calendar's (the new game
    /// page's FIRST WAVE: all the dead do, their growth too, comes later).
    pub fn years_in(&self, day: u32) -> f32 {
        (day as f32 - (self.founded / YEAR_DAYS * YEAR_DAYS + self.wave_later) as f32) / YEAR_DAYS as f32
    }

    /// How many carrion crows raid `wave` (the first is 1) brings: none
    /// before CROWS_FROM, then a flock of CROW_FLOCK, one more every
    /// CROW_FLOCK_EVERY raids, up to CROW_FLOCK_MOST.
    pub fn crows_in(&self, wave: u32) -> u32 {
        if wave < CROWS_FROM {
            return 0;
        }
        (CROW_FLOCK + (wave - CROWS_FROM) / CROW_FLOCK_EVERY).min(CROW_FLOCK_MOST)
    }

    /// How many plain skeletons the main army's wave `wave` (the first is 1)
    /// brings, whatever the town (the owner, 2026-12-02): MAIN_FIRST at the
    /// first, MAIN_Y2_LAST at MAIN_Y2_WAVE, the last of Y2, the same share
    /// more with each wave between and after. The armoured and the other
    /// kinds come on top (`mix_over`).
    pub fn raid_size(&self, wave: u32) -> u32 {
        let growth = (MAIN_Y2_LAST / MAIN_FIRST).powf(1.0 / (MAIN_Y2_WAVE - 1) as f32);
        (MAIN_FIRST * growth.powi(wave.saturating_sub(1).min(400) as i32)).round().min(1.0e6) as u32
    }

    /// The day the raids' second year begins: the year after the one the
    /// first raid comes in (by the dead's years, `years_in`).
    fn raids_year2(&self) -> u32 {
        ((self.first_raid() - self.wave_later) / YEAR_DAYS + 1) * YEAR_DAYS + self.wave_later
    }

    /// How many hounds raid `wave` (the first is 1) brings: none before
    /// HOUNDS_FROM, then HOUND_PACK, one more every HOUND_PACK_EVERY raids,
    /// up to HOUND_PACK_MOST.
    pub fn hounds_in(&self, wave: u32) -> u32 {
        if wave < HOUNDS_FROM {
            return 0;
        }
        (HOUND_PACK + (wave - HOUNDS_FROM) / HOUND_PACK_EVERY).min(HOUND_PACK_MOST)
    }

    /// How many giants raid `wave` (the first is 1) brings: none before
    /// GIANTS_FROM; then GIANT_ROLLS chances, one more every GIANT_ROLL_EVERY
    /// raids, each a giant by a chance growing raid by raid - so none is
    /// certain on any one raid, and several may come at once - and from
    /// GIANT_ALWAYS on, at least one. The same for a map every time.
    pub fn giants_in(&self, wave: u32) -> u32 {
        if wave < GIANTS_FROM {
            return 0;
        }
        let on = wave - GIANTS_FROM;
        let chance = (GIANT_CHANCE + on as f32 * GIANT_CHANCE_GROW).min(GIANT_CHANCE_MOST);
        let rolls = GIANT_ROLLS + on / GIANT_ROLL_EVERY;
        let giants = (0..rolls).filter(|&k| hash01(self.world.seed ^ 0x6142, wave, k) < chance).count() as u32;
        let giants = if wave >= GIANT_ALWAYS { giants.max(1) } else { giants };
        // From Y2 on, instead, enough to have the year's giants on the field
        // (`giants_wanted`) with those still on it.
        let day = self.raid_day(wave - 1);
        if self.years_in(day) < 1.0 {
            return giants;
        }
        let on_field = self.skeletons.iter().filter(|s| s.kind == DeadKind::Giant).count() as u32;
        self.giants_wanted(day).saturating_sub(on_field)
    }

    /// How many giants the field holds at `day`, from Y2 on (the owner,
    /// 2026-11-25: "by mid year 2 there should be like 4 ... by mid year 3
    /// ... 30-50"): GIANTS_MID_Y2 at mid Y2, GIANTS_A_YEAR times as many a
    /// year on. Each raid brings what is short of it - a raid comes every
    /// day in Y2, and giants are slow to fall: brought that many with
    /// every raid, twenty stood on the field by mid Y2 and the towns fell
    /// a year early.
    pub fn giants_wanted(&self, day: u32) -> u32 {
        let y = self.years_in(day);
        if y < 1.0 { 0 } else { (GIANTS_MID_Y2 * GIANTS_A_YEAR.powf(y - GIANTS_YEAR)).round() as u32 }
    }

    /// War: the dead are about, or the next raid comes within
    /// WAR_WARNING_DAYS - the soldiers' loads then go before even a starred
    /// site (`Game::claim_errand`).
    pub fn at_war(&self) -> bool {
        self.raiders() || (self.raids && self.hall.is_some() && self.clock.day() + WAR_WARNING_DAYS >= self.raid_day(self.raids_sent))
    }

    /// Are any of the dead about besides those of the lairs awake (their
    /// wanderers: no war)? (`lairs_out` counted every 20 ticks.)
    pub fn raiders(&self) -> bool {
        self.skeletons.len() > self.lairs_out
    }

    /// The day raid `n` comes (the first is raid 0): the first RAIDS_SLOW
    /// gaps RAID_DAYS, the next RAIDS_FOUR RAID_DAYS_YEAR2, then every
    /// RAID_DAYS_MID2 (the first raid always falls in mid-autumn, so these
    /// land on the same days of the year in every game with the same FIRST
    /// WAVE, `wave_later`). (A raid rises at
    /// dawn, one a day at the most: a game behind these days - saved
    /// before 2026-11-25 - catches up a raid a day.)
    pub fn raid_day(&self, n: u32) -> u32 {
        let gap = |k: u32| if k < RAIDS_SLOW { RAID_DAYS } else if k < RAIDS_SLOW + RAIDS_FOUR { RAID_DAYS_YEAR2 } else { RAID_DAYS_MID2 };
        self.first_raid() + (0..n.min(2000)).map(gap).sum::<u32>()
    }

    /// The day the dead first come: mid-autumn, the first that falls once the
    /// town hall has been marked - and `wave_later` days after it (the new
    /// game page's FIRST WAVE).
    pub fn first_raid(&self) -> u32 {
        let mid = crate::time::AUTUMN as u32 * SEASON_DAYS + SEASON_DAYS / 2;
        let day = self.founded / YEAR_DAYS * YEAR_DAYS + mid;
        (if day >= self.founded { day } else { day + YEAR_DAYS }) + self.wave_later
    }

    /// The way raid `wave` comes from (east is 0, south a quarter turn), and
    /// how far either side of it: east for the first RAIDS_EAST, then south
    /// or north until RAIDS_SIDES, then any side. On a walled map they come
    /// by its ways in (`World::raid_ways`): the eastmost for the first
    /// RAIDS_EAST, the next until RAIDS_SIDES, then any of them (`lead_way`).
    pub(super) fn raid_bearing(&self, wave: u32) -> (f32, f32) {
        use std::f32::consts::{FRAC_PI_2, TAU};
        let pick = hash01(self.world.seed, wave, 0xDEAD);
        let ways = &self.world.raid_ways;
        if !ways.is_empty() {
            let ((x, y), (cx, cy)) = (ways[self.lead_way(wave)], self.centre());
            return ((y - cy).atan2(x - cx), 0.35);
        }
        if wave < RAIDS_EAST {
            (0.0, 0.35)
        } else if wave < RAIDS_SIDES {
            (if pick < 0.5 { FRAC_PI_2 } else { -FRAC_PI_2 }, 0.35)
        } else {
            (pick * TAU, TAU / 2.0)
        }
    }

    /// The next raid, while raids are on: the day it comes, and the side it
    /// comes from (as the war panel tells it) - from where it will start,
    /// once the way in is known.
    pub fn next_raid(&self) -> Option<(u32, &'static str)> {
        if !self.raids || self.hall.is_none() {
            return None;
        }
        let (cx, cy) = self.centre();
        let bodies = self.next_bodies();
        let toward = bodies.first().map_or(self.raid_bearing(self.raids_sent).0, |b| (b.at.1 - cy).atan2(b.at.0 - cx));
        // Eighths of a turn, clockwise from the east (y grows southward).
        let k = ((toward.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * 8.0).round() as usize) % 8;
        // (By several ways at once: the war map marks each.)
        let side = if bodies.len() > 1 { "SEVERAL SIDES" } else { ["THE EAST", "THE SOUTH-EAST", "THE SOUTH", "THE SOUTH-WEST", "THE WEST", "THE NORTH-WEST", "THE NORTH", "THE NORTH-EAST"][k] };
        // (No sooner than the next dawn: one behind its day comes then.)
        let dawn = self.clock.day() + (self.clock.day_frac() > RAID_RISES) as u32;
        Some((self.raid_day(self.raids_sent).max(dawn), side))
    }

    /// Where the next wave will rise, while raids are on and the hall
    /// stands: a spot on the map's edge for each way it comes by
    /// (`wave_bodies`: one, and from RAID_WAYS_FROM strong several), its
    /// crowd spread along the edge round it (`edge_place`). The war map
    /// marks each with a skull.
    pub fn next_wave_spots(&self) -> Vec<(f32, f32)> {
        if !self.raids || self.hall.is_none() {
            return Vec::new();
        }
        self.next_bodies().iter().map(|b| b.at).collect()
    }

    /// The bodies the next raid will come in, by the town as it is now
    /// (`wave_bodies`; its numbers grow with the people till it rises).
    pub fn next_bodies(&self) -> Vec<Body> {
        let wave = self.raids_sent;
        self.wave_bodies(wave, self.raid_mix(wave + 1, self.raid_day(wave)).total())
    }

    /// Where the dead come from, a spot for each way: those about now,
    /// while there are any; else where the next raid will.
    pub fn raid_starts(&self) -> Vec<(f32, f32)> {
        if self.raiders() && (self.raid_from.is_some() || !self.raid_spots.is_empty()) {
            return if self.raid_spots.is_empty() { self.raid_from.into_iter().collect() } else { self.raid_spots.clone() };
        }
        self.next_bodies().iter().map(|b| b.at).collect()
    }

    /// Where this raid comes from: the first RAIDS_EAST from the east, then
    /// from the south or the north until RAIDS_SIDES, then from any side -
    /// so the first defences can be planned. Always on the map's edge,
    /// RAID_EDGE in from it (the owner, 2026-11-21; without exception since
    /// 2026-11-25 - before, failing a way in at the edge, nearer the town):
    /// of the spots round the whole edge, the one nearest the way the raid
    /// comes from that the town hall can be walked to from; else the open
    /// one nearest that way. Far out and out of sight they hurry
    /// (`step_skeleton`), so they come about when they did.
    pub(super) fn find_raid_from(&self) -> Option<(f32, f32)> {
        self.next_bodies().first().map(|b| b.at)
    }

    /// Which of a walled map's ways in (`World::raid_ways`) wave `wave`
    /// comes by first: the first (a valley's mouth) for the first
    /// RAIDS_EAST, the next (a valley's first gorge) till RAIDS_SIDES, so
    /// the first defences can be planned; then any, each as likely, by the
    /// wave's dice.
    pub(super) fn lead_way(&self, wave: u32) -> usize {
        let n = self.world.raid_ways.len().max(1);
        (if wave < RAIDS_EAST { 0 } else if wave < RAIDS_SIDES { 1 } else { (hash01(self.world.seed, wave, 0xDEAD) * n as f32) as usize }) % n
    }

    /// The spots round the map's edge a wave may rise at: RAID_EDGE in,
    /// every RAID_EDGE along it.
    fn edge_spots(&self) -> impl Iterator<Item = (f32, f32)> + Clone {
        let (lo, hi) = (RAID_EDGE, self.world.size as f32 - RAID_EDGE);
        let n = ((hi - lo) / RAID_EDGE) as i32;
        (0..=n).map(move |k| lo + (hi - lo) * k as f32 / n as f32).flat_map(move |t| [(t, lo), (t, hi), (lo, t), (hi, t)])
    }

    /// Whether a spot on the edge is in way in `k`'s opening: within half
    /// its breadth (`World::raid_sizes`) of its middle, and RAID_EDGE.
    fn in_way(&self, k: usize, (x, y): (f32, f32)) -> bool {
        let (way, half) = (self.world.raid_ways[k], self.world.raid_sizes.get(k).copied().unwrap_or(0.0) / 2.0);
        (x - way.0).abs().max((y - way.1).abs()) <= half + RAID_EDGE
    }

    /// Where a wave rises by way in `k` of a walled map: an open spot on
    /// the edge anywhere across the way's opening (`in_way`) that the
    /// dead's field reaches, picked by `roll` (0 to 1; the owner,
    /// 2026-12-01: "make the spawn location random and not fixed", so the
    /// dead come at the wall by more ways than one). With none such, the
    /// one most in line with the way from the town (`raid_from_by`).
    fn raid_from_in(&self, k: usize, roll: f32) -> Option<(f32, f32)> {
        let far = self.dead_far.as_ref()?;
        let open = |&(x, y): &(f32, f32)| self.world.inside(x as i32, y as i32) && passable(self.world.ground[self.world.idx(x as usize, y as usize)]) && far.reaches(x, y);
        let spots: Vec<(f32, f32)> = self.edge_spots().filter(|&p| self.in_way(k, p)).filter(open).collect();
        if spots.is_empty() {
            let ((x, y), (cx, cy)) = (self.world.raid_ways[k], self.centre());
            let d = (x - cx).hypot(y - cy).max(1.0);
            return self.raid_from_by(((x - cx) / d, (y - cy) / d));
        }
        Some(spots[((roll * spots.len() as f32) as usize).min(spots.len() - 1)])
    }

    /// `find_raid_from`, for a raid coming the way (ux, uy) from the middle
    /// of the town (a unit vector: east is (1, 0), south (0, 1)).
    pub(super) fn raid_from_by(&self, (ux, uy): (f32, f32)) -> Option<(f32, f32)> {
        let (cx, cy) = self.centre();
        // (Their own way: walls and moats are climbed, not gone round.)
        let far = self.dead_far.as_ref()?;
        let open = |&(x, y): &(f32, f32)| self.world.inside(x as i32, y as i32) && passable(self.world.ground[self.world.idx(x as usize, y as usize)]);
        // The spots round the edge (`edge_spots`); the nearer the raid's
        // way from the middle of the town, the better.
        let spots = self.edge_spots();
        let along = |&(x, y): &(f32, f32)| ((x - cx) * ux + (y - cy) * uy) / (x - cx).hypot(y - cy).max(1.0);
        let best = |pick: &dyn Fn(&(f32, f32)) -> bool| spots.clone().filter(open).filter(|p| pick(p)).max_by(|a, b| along(a).total_cmp(&along(b)));
        best(&|&(x, y)| far.reaches(x, y)).or_else(|| best(&|_| true))
    }

    /// Where to aim at the dead `k` from `from` with a shot flying `speed`
    /// a tick: where it will be when the shot comes down, going on as it
    /// went last tick - a hound on the run is missed by a shot at where it
    /// was.
    pub(super) fn lead(&self, k: usize, from: (f32, f32), speed: f32) -> (f32, f32) {
        let s = &self.skeletons[k];
        let mut at = (s.x, s.y);
        for _ in 0..2 {
            let ticks = ((at.0 - from.0).hypot(at.1 - from.1) / speed).ceil();
            at = (s.x + s.step.0 * ticks, s.y + s.step.1 * ticks);
        }
        at
    }

    /// Is one of the dead within `r` of here?
    pub(super) fn dead_near(&self, x: f32, y: f32, r: f32) -> bool {
        // (By square while they are many and the reach is short - a
        // villager's fear, asked for each of them: `keep_dead_by`; else,
        // or with any risen since the tick began, over every one.)
        match self.dead_by.as_ref().filter(|d| r <= DEAD_BY_REACH && d.tick == self.clock.tick && d.at.len() == self.skeletons.len()) {
            Some(d) => d.squares.any_within(x, y, r, |i| d.at[i as usize]),
            None => self.skeletons.iter().any(|s| (s.x - x).powi(2) + (s.y - y).powi(2) < r * r),
        }
    }

    /// Where the dead stand as the tick begins, by squares of
    /// DEAD_BY_SQUARE px (`dead_near`): made each tick while they are
    /// DEAD_MANY or more, before anyone steps.
    pub(super) fn keep_dead_by(&mut self) {
        self.dead_by = (self.skeletons.len() >= DEAD_MANY).then(|| {
            let at: Vec<(f32, f32)> = self.skeletons.iter().map(|s| (s.x, s.y)).collect();
            DeadBy { tick: self.clock.tick, squares: Squares::of(DEAD_BY_SQUARE, at.iter().copied()), at }
        });
    }

    /// How near the dead must be for a villager to run and hide, and stay
    /// hidden: FEAR_RADIUS - but one gone a day without food slips out to
    /// eat with the dead no nearer than FEAR_HUNGRY (the owner,
    /// 2026-11-24: with the dead standing near for days, a hundred starved
    /// in hiding beside full stores). At any hour, as one a day without
    /// eats at any hour (`npc::breakfast`); at first only from the evening
    /// on, and three more starved waiting for it.
    /// And one mending a breach in a wall, or carrying to it, works on with
    /// the dead no nearer than BREACH_SAFE (the owner, 2026-11-26:
    /// "breaches repaired at once": the builders sent ran from the dead
    /// outside the gap, and it stood open).
    pub(super) fn fear_of(&self, n: &Npc) -> f32 {
        let breach = |i: u16| self.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.broken && b.kind().laid());
        if breach(n.site) || breach(n.drop) {
            BREACH_SAFE
        } else if n.hunger >= 1 && n.fed_day != self.clock.day() {
            FEAR_HUNGRY
        } else {
            FEAR_RADIUS
        }
    }

    /// Villagers out in the open who see the dead coming run for the nearest
    /// building that is not burning - one with a way in from where they are -
    /// and hide in it.
    fn take_fright(&mut self) {
        let mut npcs = std::mem::take(&mut self.npcs);
        // (Not the guards up on the towers.)
        let towers = self.towers.clone();
        let hall = self.hall;
        // With crows about, a shelter under a manned tower's bows is run to
        // before a nearer one, if it is within COVER_RUN: the crows after
        // them fly into the tower's arrows (the owner, 2026-11-24).
        let cover: Vec<(f32, f32)> = if self.skeletons.iter().any(|s| s.kind.flies()) {
            let manned = |t: u16| self.manned_by_soldiers(t) || npcs.iter().any(|n| hall == Some(n.job) && n.state == State::Loiter && n.at == t);
            towers.iter().filter_map(|&t| self.buildings[t as usize].as_ref().filter(|b| b.kind() == Kind::Tower && manned(t)).map(|b| (b.pose.x, b.pose.y))).collect()
        } else {
            Vec::new()
        };
        for n in npcs.iter_mut().filter(|n| n.visible() && !matches!(n.state, State::Flee | State::Shoot | State::Gone | State::Arrive | State::Leave)) {
            // (Nor those called up a tower, on their way to it.)
            if (hall == Some(n.job) && n.state == State::Loiter && towers.contains(&n.at)) || n.up.is_some() {
                continue;
            }
            // (With a bow and arrows, one in range: they stand and shoot.)
            if self.takes_aim(n) {
                continue;
            }
            if !self.dead_near(n.x, n.y, self.fear_of(n)) {
                continue;
            }
            let mut shelters: Vec<(bool, f32, u16)> = (0..self.buildings.len())
                .filter_map(|i| {
                    let b = self.buildings[i].as_ref().filter(|b| b.built && b.burning == 0 && shelters(b.kind()))?;
                    let (dx, dy) = (b.door.0 as f32, b.door.1 as f32);
                    let d = (dx - n.x).powi(2) + (dy - n.y).powi(2);
                    let open = d > COVER_RUN * COVER_RUN || !cover.iter().any(|t| (t.0 - dx).hypot(t.1 - dy) < BOW_RANGE * TOWER_REACH);
                    (!self.dead_near(dx, dy, FEAR_RADIUS / 2.0)).then_some((open, d, i as u16))
                })
                .collect();
            shelters.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            for &(_, _, hub) in shelters.iter().take(3) {
                let door = self.buildings[hub as usize].as_ref().map(|b| b.door_px()).unwrap_or((n.x, n.y));
                let Some(field) = self.fields.get(hub as usize).and_then(|f| f.as_ref()) else { continue };
                let mut path = Vec::new();
                if self.nav.route(field, (n.x, n.y), door, false, n.id, STRAY, &mut path) {
                    (n.path, n.next, n.state, n.dest, n.at) = (path, 0, State::Flee, hub, NONE);
                    break;
                }
            }
        }
        self.npcs = npcs;
    }

    /// One tick for every skeleton.
    pub(super) fn step_dead(&mut self) {
        if self.clock.tick.is_multiple_of(BURN_STEP) {
            self.burn();
        }
        self.keep_tide();
        if self.skeletons.is_empty() {
            return;
        }
        if self.clock.tick.is_multiple_of(10) {
            self.take_fright();
        }
        if self.clock.tick.is_multiple_of(20) || self.town_near.is_empty() {
            self.keep_town_reach();
        }
        self.keep_built();
        // (How many are on each building, tearing at it or turned to it.)
        self.swarm.clear();
        self.swarm.resize(self.buildings.len(), 0);
        for b in self.skeletons.iter().filter_map(|s| s.lured) {
            if let Some(n) = self.swarm.get_mut(b as usize) {
                *n = n.saturating_add(1);
            }
        }
        let mut arrays = self.keep_musters();
        if self.skeletons.len() >= DEAD_MANY {
            arrays.living = Some(Living::of(self));
        }
        let mut skeletons = std::mem::take(&mut self.skeletons);
        // Where each stood as the tick began, by square, for the push apart.
        let crowd = Crowd::of(&skeletons);
        // Each steps in its turn; then all are pushed apart at once - on
        // every core when there are enough of them: the push reads only
        // where each stood as the tick began and the lie of the land, and
        // moves only the one pushed, so it comes out the same however it is
        // shared out - and the ground is trodden where they went.
        let was: Vec<(f32, f32)> = skeletons.iter().map(|s| (s.x, s.y)).collect();
        for (k, s) in skeletons.iter_mut().enumerate() {
            let wait = s.wait;
            self.step_skeleton(s, k, &arrays);
            // (A blow struck: its wait begun anew. Not a necromancer's
            // raising of the fallen: it fights no one.)
            if s.wait > wait && s.kind != DeadKind::Necromancer {
                self.last_blow = self.clock.tick;
            }
        }
        {
            let lay = self.lay();
            if skeletons.len() < DEAD_AT_ONCE {
                skeletons.iter_mut().zip(&was).for_each(|(s, &was)| lay.spread(s, was, &crowd));
            } else {
                skeletons.par_iter_mut().zip(was.par_iter()).with_min_len(DEAD_AT_ONCE / 4).for_each(|(s, &was)| lay.spread(s, was, &crowd));
            }
        }
        let mut marks = Vec::new();
        for (s, &was) in skeletons.iter_mut().zip(&was) {
            s.step = (s.x - was.0, s.y - was.1);
            self.trample(was, s, &mut marks);
        }
        self.world.mark_all(&[marks]);
        let before = skeletons.len();
        // (The bloated burst where they fall, or where they came to.)
        for s in skeletons.iter().filter(|s| s.hp == 0 && s.kind == DeadKind::Bloated) {
            self.burst(s.x, s.y);
        }
        for s in skeletons.iter().filter(|s| s.hp == 0 && s.kind != DeadKind::Bloated) {
            self.hear(if s.giant() { Noise::GiantFalls } else { Noise::Bones }, s.x, s.y);
            // (A crow falls to nothing worth a mark.)
            if s.kind.flies() {
                continue;
            }
            // (Lying till a mass grave takes them; a necromancer may raise them.)
            self.fall(s.x, s.y);
            // (A giant's bones lie in a great heap.)
            if s.giant() {
                self.leave_remains(s.x + 3.0, s.y + 1.0, true);
                self.leave_remains(s.x - 2.0, s.y + 3.0, true);
            }
        }
        skeletons.retain(|s| s.hp > 0);
        // (The ways of those gone forgotten.)
        if !self.dead_ways.is_empty() && self.clock.tick.is_multiple_of(200) {
            self.dead_ways.retain(|id, _| skeletons.iter().any(|s| s.id == *id));
        }
        self.slain += (before - skeletons.len()) as u32;
        // (And those a necromancer raised this tick.)
        skeletons.append(&mut self.skeletons);
        self.skeletons = skeletons;
    }

    fn step_skeleton(&mut self, s: &mut Skeleton, k: usize, arrays: &Arrays) {
        if s.kind.flies() {
            return self.fly(s);
        }
        let necro = s.kind == DeadKind::Necromancer;
        // (One of a lair's, awake: the lair's middle.)
        // (A lair's giant holds its ground: noise sends the rest of it,
        // never the giant, which keeps to the lair's own middle - the owner,
        // 2026-12-16.)
        let held = s.kind == DeadKind::Giant;
        let lair = arrays.lairs.get(&s.id).map(|l| if held { l.3 } else { l.0 });
        let riled = arrays.lairs.get(&s.id).and_then(|l| l.2).filter(|_| !held);
        // (Out wandering: never into the safe circle - a lair woken by the
        // player's soldiers fights them wherever they stand.)
        let safe = self.safe_from().filter(|_| arrays.lairs.get(&s.id).is_some_and(|l| l.1));
        if necro && self.conjure(s, lair) {
            return;
        }
        // At a wall or a building: it bursts (`step_dead`).
        if s.kind == DeadKind::Bloated && self.building_beside(s.x, s.y, true).is_some() {
            s.hp = 0;
            return;
        }
        let (giant, hound) = (s.kind == DeadKind::Giant, s.kind == DeadKind::Hound);
        // (A hound running with a raid: that raid's middle.)
        let pack = if hound { arrays.packs.iter().find(|p| p.0 == s.id).map(|p| p.1) } else { None };
        let (swing, reach) = match s.kind {
            DeadKind::Giant => (GIANT_SWING, GIANT_REACH),
            DeadKind::Hound => (HOUND_BITE, STRIKE_REACH),
            DeadKind::Skeleton | DeadKind::Crow | DeadKind::Necromancer | DeadKind::Armoured | DeadKind::Bloated => (STRIKE_TICKS, STRIKE_REACH),
        };
        s.wait = s.wait.saturating_sub(1);
        // (A blade flashes past; a club is brought down over a third of the swing.)
        s.striking = s.wait > swing - if giant { GIANT_SWING / 3 } else { 6 };
        // A giant stands while its club comes down, and the blow lands as it
        // does (the owner, 2026-12-16: struck at the swing's start, what it
        // hit was gone before the club fell, on the move - "like the hero
        // flash").
        if giant && s.striking {
            if s.wait == swing - GIANT_SWING / 3 + 1 {
                self.giant_blow(s, reach, lair.is_some());
            }
            return;
        }
        // (A necromancer fights no one; the bloated go for walls, not people.)
        if (self.clock.tick + s.id as u64).is_multiple_of(10) && !necro && s.kind != DeadKind::Bloated {
            s.prey = self.nearest_prey(s.x, s.y, if lair.is_some() { LAIR_SIGHT } else if hound { HOUND_SIGHT } else { SKELETON_SIGHT }, arrays.living.as_ref(), lair.is_some(), safe);
            // (A lair's giant goes for soldiers alone: villagers at work by
            // it are its skeletons' - the owner, 2026-12-16.)
            if giant && lair.is_some() && matches!(s.prey, Prey::Villager(_)) {
                s.prey = Prey::None;
            }
        }
        let at = match s.prey {
            Prey::Villager(id) => self.npcs.iter().find(|n| n.id == id && n.visible()).map(|n| (n.x, n.y)),
            // (A soldier up on a wall is out of reach but for the dead climbing it.)
            Prey::Soldier(id) => self.soldiers.iter().find(|m| m.id == id && m.visible() && (m.up.is_none() || self.climbing(s.x, s.y))).map(|m| (m.x, m.y)),
            Prey::Cart(_) | Prey::None => None,
        };
        if at.is_none() {
            s.prey = Prey::None;
        }
        // The living behind the town's works are out of reach from before
        // them, and it goes on to the wall (the owner, 2026-11-23) - as
        // those before them are from behind, or from up on a wall
        // (`Tide::side`). A hound runs at them all the same, and along
        // the wall. Where no tide is made: shut out by a stone wall with
        // no way in for the living (none reaches it from the town hall,
        // by the way of those who wade, `wade_far`).
        let cut_off = matches!(s.kind, DeadKind::Skeleton | DeadKind::Armoured) && self.wade_far.as_ref().is_some_and(|f| !f.reaches(s.x, s.y));
        let tide = self.tide.as_ref().filter(|t| t.covers(s.x, s.y));
        let apart = |px: f32, py: f32| match tide {
            Some(t) => !hound && ((t.side(s.x, s.y) == super::tide::OUTSIDE) != (t.side(px, py) == super::tide::OUTSIDE)) && t.side(px, py) != super::tide::ON_WORKS,
            None => cut_off && self.wade_far.as_ref().is_some_and(|f| f.reaches(px, py)),
        };
        // (A hound with its raid: those within HOUND_LEASH of its middle.)
        // (One of a lair's: those within LAIR_LEASH of its middle, never in
        // the safe circle round the start.)
        let leashed = |px: f32, py: f32| pack.is_none_or(|(cx, cy)| (px - cx).hypot(py - cy) <= HOUND_LEASH) && lair.is_none_or(|(cx, cy)| (px - cx).hypot(py - cy) <= LAIR_LEASH) && safe.is_none_or(|s| (px - s.0).hypot(py - s.1) >= SAFE_START);
        if let Some((px, py)) = at.filter(|&(px, py)| !apart(px, py) && leashed(px, py)) {
            s.look = (px, py);
            let d = (px - s.x).hypot(py - s.y);
            if d <= reach {
                if s.wait == 0 {
                    s.wait = swing;
                    // (A giant's lands as its club comes down: `giant_blow`.)
                    if !giant {
                        self.strike(s.prey, s.kind, lair.is_some());
                    }
                }
                return;
            }
            // Straight at them - a hound running along a wall in the way,
            // the rest round it, or over.
            if hound {
                let (ux, uy, pace) = ((px - s.x) / d.max(0.01), (py - s.y) / d.max(0.01), self.pace(s));
                if self.barred(s.kind, s.x + ux * pace, s.y + uy * pace) {
                    self.prowl(s, (ux, uy));
                } else {
                    (s.x, s.y) = (s.x + ux * pace, s.y + uy * pace);
                }
                return;
            }
            if self.shamble(s, (px, py)) {
                return;
            }
        }
        // One of a lair's riled by noise (danger-plan.md), with no one to go
        // for: to the works that made it, setting them alight and tearing
        // them down - a hound only runs there.
        if let Some(b) = riled {
            if !hound && self.building_beside(s.x, s.y, giant) == Some(b) {
                if s.wait == 0 {
                    s.wait = swing;
                    s.look = lair.unwrap_or(s.look);
                    self.set_alight(b);
                    self.batter(b, if giant { GIANT_BLOW } else { SKELETON_BLOW });
                }
            } else if !self.by_its_way(s, b) {
                self.shamble(s, lair.unwrap_or((s.x, s.y)));
            }
            return;
        }
        // One of a lair's, with no one to go for: home, never on to the town.
        if let Some(at) = lair {
            if (at.0 - s.x).hypot(at.1 - s.y) > LAIR_REST / 2.0 {
                self.shamble(s, at);
            }
            return;
        }
        // A hound with its raid hunts about it - unless it has lost it
        // (HOUND_LOST), when it goes on by the dead's way, as one running free.
        if let Some(middle) = pack.filter(|&(cx, cy)| (cx - s.x).hypot(cy - s.y) < HOUND_LOST) {
            return self.hunt_about(s, middle);
        }
        // Else on along the way to the town hall, setting fire to what it passes.
        let c = CELL as f32;
        let (cx, cy) = ((s.x / c).floor() as i32, (s.y / c).floor() as i32);
        // (Down the tide round the town; else the way to the hall.)
        let tided = tide.is_some_and(|t| t.way.dir_at(cx, cy) != DIR_NONE);
        let dir = self.way_at(cx, cy);
        if giant {
            // A giant stands at a building beside it, or a wall in its way,
            // and clubs it till it falls.
            if let Some(b) = self.building_beside(s.x, s.y, true) {
                s.look = self.buildings[b as usize].as_ref().map_or(s.look, |b| match b.line.as_deref() {
                    Some(p) => p.px.iter().min_by(|a, c| ((a.0 as f32 - s.x).hypot(a.1 as f32 - s.y)).total_cmp(&(c.0 as f32 - s.x).hypot(c.1 as f32 - s.y))).map_or((b.pose.x, b.pose.y), |&(x, y, ..)| (x as f32, y as f32)),
                    None => (b.pose.x, b.pose.y),
                });
                if s.wait == 0 {
                    // (The blow lands as the club comes down: `giant_blow`.)
                    s.wait = swing;
                }
                return;
            }
        } else if !hound && !necro {
            // A skeleton at a building tears at it with its hands, and
            // sets alight what will burn (the owner, 2026-11-29: both;
            // siege-plan.md, B) - standing at it till it falls, while
            // there is room at it (`TEAR_CROWD`); one with no room there
            // goes on. A wall's section or a gatehouse it batters in
            // passing, as ever.
            let beside = self.building_beside(s.x, s.y, false);
            let walled = |g: &Game, b: u16| g.buildings[b as usize].as_ref().is_some_and(|b| b.kind().laid());
            match beside {
                Some(b) if walled(self, b) => {
                    if s.wait == 0 {
                        s.wait = swing;
                        s.look = self.buildings[b as usize].as_ref().map_or(s.look, |b| (b.pose.x, b.pose.y));
                        self.batter(b, SKELETON_BLOW);
                    }
                }
                Some(b) if s.lured == Some(b) || self.tearing_room(b) => {
                    if s.lured != Some(b) {
                        s.lured = Some(b);
                        if let Some(n) = self.swarm.get_mut(b as usize) {
                            *n = n.saturating_add(1);
                        }
                    }
                    s.look = self.buildings[b as usize].as_ref().map_or(s.look, |b| (b.pose.x, b.pose.y));
                    if s.wait == 0 {
                        s.wait = swing;
                        let tough = self.buildings[b as usize].as_ref().is_some_and(|b| stout(b.kind()));
                        self.set_alight(b);
                        self.batter(b, if tough { SKELETON_BLOW * TEAR_TOUGH } else { SKELETON_BLOW });
                    }
                    return;
                }
                _ => {}
            }
        }
        // A raiding party's (`Game::parties`): within PARTY_NEAR of what it
        // came for, straight for it; that gone, the least defended from
        // here (the owner, 2026-12-02).
        let party = self.in_party(s.id);
        if party && !s.reached {
            if self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_none_or(|b| b.burning > 0) {
                s.aim = self.least_defended(Some((s.x, s.y)), Some(self.within_works(s.x, s.y))).unwrap_or(NONE);
            }
            s.reached = self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_some_and(|b| (b.pose.x - s.x).hypot(b.pose.y - s.y) < PARTY_NEAR);
        }
        // Off its way with no building near: it has not come to the town,
        // it has strayed - straight for the town till it is on its way
        // again. (Without this, where its way did not lead was taken for
        // the town reached: one risen on the edge at a valley's mouth
        // stepped onto such ground 140 px on and stood there, 380 px from
        // the nearest building, for good - the audit, 2026-11-25.)
        // (With a way to the town at all: with none there is no town to stray from.)
        // (Back onto its way first, a step or two off it - by water, pushed
        // there keeping its rank - before straight for the town: straight on,
        // water barred it, it stood for good, and its whole raid with it,
        // keeping rank - 2026-11-26.)
        if dir == DIR_NONE && !s.reached && self.dead_far.is_some() && !self.buildings.iter().flatten().any(|b| (b.pose.x - s.x).hypot(b.pose.y - s.y) < DEAD_STRAYED) {
            let to = self.way_back(s).unwrap_or_else(|| self.centre());
            self.step_back(s, to);
            return;
        }
        // Arrayed, on the march in sight: to its place across the front,
        // and halted - ahead of its rank, before the town till the horn,
        // or after it till its turn.
        if !s.reached && !self.far_off(s.x, s.y) && (self.aim_step(s, k, arrays) || self.keeps_rank(s, k, arrays)) {
            return;
        }
        s.reached |= dir == DIR_GOAL || dir == DIR_NONE;
        if s.reached {
            // There: to the building it has turned to (`to_lured`); else
            // on to the nearest building that will burn.
            let pace = self.pace(s);
            if self.to_lured(s, pace) {
                return;
            }
            if hound {
                // (A hound burns nothing: it roams, on to another building
                // every HOUND_ROAM ticks - 2026-11-24: one stood on a fire
                // brigade for nine days, and those hiding in it starved.)
                if (self.clock.tick + s.id as u64).is_multiple_of(HOUND_ROAM) || self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_none() {
                    s.aim = self.roam_to(s);
                }
            } else if party {
                // (A party keeps to what it came for till it is alight or
                // gone, then the least defended from here.)
                if self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_none_or(|b| b.burning > 0) {
                    s.aim = self.least_defended(Some((s.x, s.y)), Some(self.within_works(s.x, s.y))).unwrap_or_else(|| self.nearest_tinder(s.x, s.y));
                }
            } else if (self.clock.tick + s.id as u64).is_multiple_of(DEAD_PULL_TICKS) || s.aim != NONE && self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_none_or(|b| b.burning > 0) {
                // (What pulls hardest - a garrison, a home full of people -
                // else the nearest that will burn. With nothing found, not
                // looked for again till its turn: looked for every tick by
                // each, a raid standing in a town with nothing left to
                // burn went over every building for every one of it.)
                s.aim = self.pulled_to(s.x, s.y).unwrap_or_else(|| self.nearest_tinder(s.x, s.y));
            }
            let Some(to) = self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)) else {
                // (Nothing left for it on its side of the works: on with
                // the tide - before a wall, to the wall.)
                s.reached = dir == DIR_GOAL || dir == DIR_NONE;
                return;
            };
            // By the way the living walk to it, where that is known from
            // here: round water, a mountain's spur, what stands between
            // (the owner, 2026-11-24: straight at it, they stood for good
            // behind a pond or a house already burning). Else straight.
            if !self.by_its_way(s, s.aim) && !self.by_a_way_round(s) && !self.shamble(s, to) {
                // (None of those leads on from where it stands - a few open
                // pixels of a cell the grid has shut, at water's edge, where
                // no way starts: back onto the dead's way first, as one
                // strayed - two stood there for good 450 px out, the town
                // across the water, 2026-11-26: `tests/dead_stuck.rs`.)
                if let Some(back) = self.way_back(s) {
                    self.step_back(s, back);
                }
            }
            return;
        }
        // Drawn to a garrison (`pulled_to`): along its own way, from
        // wherever that reaches; else on toward the town as ever. (Not on
        // the tide: its own way is the living's, through the gatehouses -
        // and the whole raid went that way in one file.)
        if !hound && !necro && !tided && !party {
            if (self.clock.tick + s.id as u64).is_multiple_of(DEAD_PULL_TICKS) || self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_none_or(|b| b.burning > 0) {
                s.aim = self.pulled_to(s.x, s.y).unwrap_or(NONE);
            }
            if self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).is_some_and(|b| garrisons(b.kind())) && self.by_its_way(s, s.aim) {
                return;
            }
        }
        let (dx, dy) = DIRS[dir as usize];
        let (tx, ty) = ((cx + dx) as f32 * c + c / 2.0, (cy + dy) as f32 * c + c / 2.0);
        // (Far out and out of sight, DEAD_FAR_PACE times as fast, along
        // their own way as ever: the owner, 2026-11-30, "a gentler
        // speed-up" - DEAD_FAR_CELLS cells of 4 px a tick, ninety times
        // their pace, till then.)
        let far = if self.far_off(s.x, s.y) { DEAD_FAR_PACE } else { 1.0 };
        let pace = self.pace(s) * self.hurry(s, k, arrays) * far;
        // Turned to a building near by: straight for it, at the raid's
        // pace - one free to go only (not held in its rank before the
        // horn, above): the raid comes on as one.
        if self.to_lured(s, pace) {
            return;
        }
        // On the tide, on open ground: straight for the nearest of the town
        // or of the wall before it (`Tide::aim_at`) - a mindless charge -
        // where the way down the height goes that way too, within some
        // fifty degrees. (Where it does not - round a lake, along a wall's
        // foot to a hole in it - by the height's own way, as below.)
        if let Some((ux, uy)) = self.tide.as_ref().filter(|_| tided).and_then(|t| t.aim_at(s.x, s.y)).filter(|&(ux, uy)| (ux * dx as f32 + uy * dy as f32) / ((dx * dx + dy * dy) as f32).sqrt() > 0.64) {
            // (Onto ground with a way on, and a cell's length of it ahead:
            // never onto rock or into deep water its straight way crosses,
            // where the height's own way goes round - by a pass's side the
            // first to try stood on the mountain for good, 2026-11-29.)
            let on = |x: f32, y: f32| self.world.inside(x as i32, y as i32) && !self.barred(s.kind, x, y) && self.way_at((x / c).floor() as i32, (y / c).floor() as i32) != DIR_NONE;
            // (Bent a little toward where the soldiers stand thickest: the
            // owner's "slight pull". Not a necromancer, which keeps off.)
            let (ux, uy) = match self.might.as_ref().filter(|_| !necro).and_then(|m| m.pull_at(s.x, s.y)) {
                Some(((gx, gy), w)) => {
                    let (x, y) = (ux + gx * w * DEAD_DRAWN, uy + gy * w * DEAD_DRAWN);
                    let l = (x * x + y * y).sqrt().max(0.01);
                    (x / l, y / l)
                }
                None => (ux, uy),
            };
            let (nx, ny) = (s.x + ux * pace, s.y + uy * pace);
            if on(nx, ny) && on(nx + ux * c, ny + uy * c) {
                s.look = (s.x + ux * 8.0, s.y + uy * 8.0);
                (s.x, s.y) = (nx, ny);
                return;
            }
        }
        // On open ground, the way the cells round about lead, together: the
        // field's eight ways smoothed, so a spread-out crowd comes on side by
        // side and is not drawn in at a slant onto one line of cells.
        if let Some((ux, uy)) = self.way_field(cx, cy).and_then(|f| smooth_way(f, cx, cy)) {
            let (nx, ny) = (s.x + ux * pace, s.y + uy * pace);
            if !self.blocked(s.kind, nx, ny) && !self.blocked(s.kind, nx + ux * c, ny + uy * c) {
                s.look = (s.x + ux * 8.0, s.y + uy * 8.0);
                (s.x, s.y) = (nx, ny);
                return;
            }
        }
        // Near what is in the way, cell by cell: the way leads through
        // gates; the dead stop at them, and strike.
        let d = (tx - s.x).hypot(ty - s.y).max(0.01);
        let (nx, ny) = (s.x + (tx - s.x) / d * pace, s.y + (ty - s.y) / d * pace);
        s.look = (tx, ty);
        if !self.blocked(s.kind, nx, ny) {
            (s.x, s.y) = (nx, ny);
        } else if hound {
            self.prowl(s, ((tx - s.x) / d, (ty - s.y) / d));
        } else if matches!(s.kind, DeadKind::Skeleton | DeadKind::Armoured) && self.stone(nx, ny) {
            // At a stone wall its way leads over: over it where it stands
            // (the owner, 2026-11-29 - till then only at a wall with no
            // way in at all, and with no giant to club it down). The way
            // up takes it WALL_CLIMB_TICKS at the wall's foot; up there it
            // goes on at its walking pace (`climb_pace`), the climb
            // forgotten as it crosses. (Not at once: one pushed back off
            // the wall's edge by those beside it climbed it all again.)
            let up = self.stone(s.x, s.y);
            s.climb = if up { s.climb.saturating_sub(WALL_CLIMB_TICKS / 40) } else { (s.climb + 1).min(WALL_CLIMB_TICKS) };
            if up || s.climb == WALL_CLIMB_TICKS {
                (s.x, s.y) = (nx, ny);
            }
        }
    }

    /// Each tick, for the raids come arrayed (`Muster`): those with none
    /// left forgotten; for one not storming yet, the first of it halted
    /// before the town noted, and the horn blown once RAID_MUSTER_SHARE of
    /// it and all its giants are there - or RAID_MUSTER_TICKS after the
    /// first halted, or once RAID_MUSTER_LOSS of it has fallen since - all
    /// of it set off at that tick (till 2026-11-29 the slowest first, so
    /// that all came up together; then for a few hours the skeletons at
    /// once and the rest later). And where each raid's front is.
    fn keep_musters(&mut self) -> Arrays {
        let mut arrays = Arrays { slots: vec![None; self.skeletons.len()], fronts: Vec::new(), packs: Vec::new(), lairs: self.lair_members(), living: None };
        if self.musters.is_empty() {
            return arrays;
        }
        // (Each walker's place in the list by its id: they stand in the
        // order they rose, so by halving - a map only if a test has set
        // them down out of order.)
        let sorted = self.skeletons.windows(2).all(|w| w[0].id < w[1].id);
        let by_id: std::collections::HashMap<u32, usize> = if sorted { Default::default() } else { self.skeletons.iter().enumerate().map(|(i, s)| (s.id, i)).collect() };
        let index = Places { sorted, ids: self.skeletons.iter().map(|s| s.id).collect(), by_id };
        self.musters.retain(|m| m.slots.iter().any(|&(id, ..)| index.get(id).is_some()));
        // (Each raid's middle, where its walkers stand, for its hounds.)
        for m in self.musters.iter().filter(|m| !m.hounds.is_empty()) {
            let at: Vec<(f32, f32)> = m.slots.iter().filter_map(|&(id, ..)| index.get(id)).map(|i| (self.skeletons[i].x, self.skeletons[i].y)).collect();
            let n = at.len() as f32;
            let middle = (at.iter().map(|p| p.0).sum::<f32>() / n, at.iter().map(|p| p.1).sum::<f32>() / n);
            arrays.packs.extend(m.hounds.iter().map(|&id| (id, middle)));
        }
        // (A raid arrayed by a build before 2026-11-29 - one rank as broad
        // as the town - and still on the march: its front made anew, deep
        // before broad, round where it is.)
        for m in 0..self.musters.len() {
            if self.musters[m].shaped == 0 && self.musters[m].halted.is_none() && self.musters[m].storm.is_none() {
                let walkers: Vec<(u32, DeadKind, f32, f32)> = self.musters[m].slots.iter().filter_map(|&(id, ..)| index.get(id)).map(|i| &self.skeletons[i]).map(|s| (s.id, s.kind, s.x, s.y)).collect();
                let n = walkers.len().max(1) as f32;
                let middle = (walkers.iter().map(|w| w.2).sum::<f32>() / n, walkers.iter().map(|w| w.3).sum::<f32>() / n);
                let kinds: Vec<(u32, DeadKind)> = walkers.iter().map(|w| (w.0, w.1)).collect();
                self.musters[m].slots = Muster::fronted(self.musters[m].raid, &kinds, self.breadth_from(middle), f32::MAX, self.musters[m].dice).slots;
            }
            self.musters[m].shaped = 1;
        }
        let (tick, mut horn) = (self.clock.tick, false);
        // (Each body still to storm: is it gathered, is it shot down.)
        let mut state = vec![(false, false); self.musters.len()];
        for m in 0..self.musters.len() {
            let (mut n, mut here, mut giants, mut giants_here) = (0u32, 0u32, 0u32, 0u32);
            // How its front folds into the column of the march; and how far
            // aside the open ground's middle is of where it is heading.
            let fold = Fold::of(&self.musters[m].slots);
            let aside = self.musters[m].room.map_or(0.0, |r| r.2);
            // (Those on the march in sight: where, their rank, and how far
            // behind it each may fall before it counts as stuck - a rank
            // where it cannot march at all (no way on from there);
            // DEAD_STUCK_BEHIND ranks once it stood still last tick on
            // the march (not halted to gather nor storming, when those
            // waiting stand still; and a rear rank stands a moment in the
            // press); else never.)
            let on_the_march = self.musters[m].halted.is_none() && self.musters[m].storm.is_none();
            let mut marching: Vec<(f32, f32, f32, f32, f32, f32)> = Vec::new();
            for &(id, across, rank, go) in &self.musters[m].slots {
                let Some(i) = index.get(id) else { continue };
                let s = &self.skeletons[i];
                // Its place now: the column's far out, the front's at its
                // halt, between them as far open as it is near that itself.
                // (Ragged, not drilled - siege-plan.md, F: each a little
                // off its place, its own way, and swaying across it in
                // its own time; where it halts too.)
                let (off_across, off_rank) = ragged(id, tick);
                let halt = (rank + off_rank).max(0.0);
                // (And as it opens, over toward the middle of the open
                // ground: with a mountain close on one side of its way, the
                // drop spreads the other way.)
                let open = fold.open(self.tide.as_ref().and_then(|t| t.far_from(s.x, s.y)).map(|d| d - halt));
                let (across, mut rank) = fold.place(across, rank, open);
                let across = across + aside * open + off_across;
                rank = (rank + off_rank).max(0.0);
                // (A giant goes RAID_VAN ranks behind the column's head, no
                // nearer it and no further back: skeletons before it - the
                // owner, "high end units should not go first" - but the raid
                // keeps to its slowest, `Front::slow`, and with its giants
                // the column's depth behind its first the rest stood at the
                // halt a thousand ticks waiting for them. Before the town
                // it stands behind the ranks, where its place in the front
                // is.)
                if s.giant() {
                    let van = (RAID_VAN * RAID_RANK).min(halt);
                    rank = van + (halt - van) * open;
                }
                // (A raid going for a stretch of its own counts only those
                // come to it: one at the line on its way along does not.)
                let along = self.musters[m].aim.as_ref().is_some_and(|a| a.on_the_way(s.x, s.y));
                let at = !s.reached && !along && self.mustered(s.x, s.y, halt);
                (n, here) = (n + 1, here + at as u32);
                // (A giant counts as up from RAID_GIANT_NEAR short of where
                // it halts: it sets off with the horn as the rest do, and
                // falls behind them from there anyway. Waited for to the
                // pixel, one bound for the far wing of a broad front kept a
                // thousand at the halt their whole 1,500 ticks - the raid
                // trials, 2026-11-29.)
                if s.giant() {
                    (giants, giants_here) = (giants + 1, giants_here + (!s.reached && !along && self.mustered(s.x, s.y, halt + RAID_GIANT_NEAR)) as u32);
                }
                if !s.reached && !self.far_off(s.x, s.y) {
                    let c = CELL as f32;
                    let no_way = self.dead_far.is_some() && self.way_at((s.x / c) as i32, (s.y / c) as i32) == DIR_NONE;
                    // (Not one shut out by a wall, since 2026-11-29: it has
                    // its way on, over the wall. Counted as stuck, every
                    // skeleton before a wall with no gate fell out of its
                    // front as soon as it stood a rank behind its place, the
                    // front's middle was that of the few left, and the
                    // whole raid was pushed aside toward it, a quarter of a
                    // pixel a tick - 340 px along the wall while it
                    // gathered, its giants coming up.)
                    let still = on_the_march && s.step.0.hypot(s.step.1) < DEAD_STILL;
                    let leeway = if no_way { RAID_RANK } else if still { DEAD_STUCK_BEHIND * RAID_RANK } else { f32::MAX };
                    // (And how far it is from the town's works, by the tide.)
                    let off = self.tide.as_ref().and_then(|t| t.near_at(s.x, s.y)).unwrap_or(f32::MAX);
                    marching.push((s.x, s.y, rank, leeway, speed_of(s.kind), off));
                }
                arrays.slots[i] = Some((m, across, rank, go, halt));
            }
            // Where its front is: the middle of those marching, the way the
            // dead go there and their mean rank - leaving out any stuck
            // behind its rank (by water, cut off), not merely slow or
            // waiting. Else those ahead, holding for them, stood for
            // good, and the raid with them (the owner's save, 2026-11-26:
            // two skeletons in a lake's corner held eight and a giant a day).
            type Walks = (f32, f32, f32, f32, f32, f32);
            let middle = |list: &[&Walks]| {
                let n = list.len() as f32;
                ((list.iter().map(|w| w.0).sum::<f32>() / n, list.iter().map(|w| w.1).sum::<f32>() / n), list.iter().map(|w| w.2).sum::<f32>() / n)
            };
            let front_of = |list: &[&Walks]| {
                (!list.is_empty()).then(|| {
                    let (c, rank) = middle(list);
                    // (Its slowest, where some are slower than the rest by a twentieth and more.)
                    let (least, most) = list.iter().fold((f32::MAX, 0.0f32), |a, w| (a.0.min(w.4), a.1.max(w.4)));
                    let slowest: Vec<&Walks> = list.iter().copied().filter(|w| w.4 <= least * 1.05).collect();
                    let slow = (most > least * 1.05).then(|| middle(&slowest));
                    let offs: Vec<f32> = slowest.iter().map(|w| w.5).filter(|&d| d < 1.0e9).collect();
                    let storm = slow.filter(|_| !offs.is_empty()).map(|_| (least, offs.iter().sum::<f32>() / offs.len() as f32));
                    let h = self.heading(c);
                    // (Behind their place: further back from the middle of
                    // all than their rank is behind the mean rank, by two
                    // ranks and more.)
                    let hurry = slow.filter(|&((sx, sy), by)| (sx - c.0) * h.0 + (sy - c.1) * h.1 < rank - by - 2.0 * RAID_RANK).map(|_| (least, most));
                    Front { c, h, rank, slow, hurry, storm }
                })
            };
            let all: Vec<&Walks> = marching.iter().collect();
            let front = front_of(&all).and_then(|f| {
                let stuck = |w: &&Walks| (w.0 - f.c.0) * f.h.0 + (w.1 - f.c.1) * f.h.1 < f.rank - w.2 - w.3;
                let going: Vec<&Walks> = all.iter().copied().filter(|w| !stuck(w)).collect();
                if going.len() == all.len() { Some(f) } else { front_of(&going) }
            });
            // (A raid split round water or a mountain - half by each end
            // of a lake - has its middle out where none of it can go: no
            // front to keep rank by there. Each goes its own way till the
            // middle is on their ground again: kept to a front out on the
            // lake, those ahead of it held for those behind and the push
            // across drew both halves to the shore, where a raid stood a
            // day and more, 2026-11-26 - `tests/pathing.rs`.)
            let front = front.filter(|f| {
                let c = CELL as f32;
                let way = self.way_at((f.c.0 / c) as i32, (f.c.1 / c) as i32) != DIR_NONE;
                way && self.world.inside(f.c.0 as i32, f.c.1 as i32) && !self.barred(DeadKind::Skeleton, f.c.0, f.c.1)
            });
            arrays.fronts.push(front);
            // Till it storms: its front no broader than the open ground
            // where it halts, and aside as far as it must to stand on it -
            // looked at as soon as there is a tide, and every RAID_ROOM_TICKS after
            // (the raid moves over; a wall goes up, a section falls). On the
            // march the front is made anew when the ground is a good deal
            // other than it was made for.
            if let (true, Some(f)) = (self.musters[m].storm.is_none() && self.musters[m].room.is_none_or(|r| tick >= r.0 + RAID_ROOM_TICKS), front) {
                // (No further each way than half the broadest front there
                // could be - the town's breadth, or the front it has, twice
                // the square root of its number abreast before a town of
                // one house: round a town in the open the line goes all the
                // way round.)
                let town = self.breadth_from(f.c);
                // (Its own stretch of the works: picked when it is first
                // looked at, and again with a tide made anew - and the open
                // ground looked at there.)
                // (On a walled map - a valley, passes - where every raid
                // comes by the same few ways and so met the town in the
                // same few places. On open land each comes from its own
                // side, and stands before the town as one drop, as ever.)
                let mark = self.tide.as_ref().map(|t| t.mark);
                if !self.world.raid_ways.is_empty() && self.musters[m].aim.as_ref().is_none_or(|a| Some(a.mark) != mark) {
                    let (raid, part, kept) = (self.musters[m].raid, self.musters[m].part, self.musters[m].aim.as_ref().map(|a| a.at));
                    // (None to be made - the town grown out past its spot,
                    // the raid already on the line with no way down to it:
                    // the stretch it had. It was dropped, and the raid
                    // stormed with none, `tests/raid_ways.rs`, 2026-12-02.)
                    self.musters[m].aim = self.make_aim(raid, part, f.c, fold.width, kept).map(Box::new).or(self.musters[m].aim.take());
                }
                let from = self.musters[m].aim.as_ref().map_or(f.c, |a| a.at);
                if let Some((left, right)) = self.room_before(from, town.max(fold.width) / 2.0 + RAID_FILE) {
                    let breadth = left + right;
                    let mut made_for = self.musters[m].room.map(|r| r.1);
                    let mut width = fold.width;
                    if on_the_march && made_for.is_none_or(|was| (breadth - was).abs() > 0.15 * was.min(breadth)) {
                        let kinds: Vec<(u32, DeadKind)> = self.musters[m].slots.iter().filter_map(|&(id, ..)| index.get(id)).map(|i| (self.skeletons[i].id, self.skeletons[i].kind)).collect();
                        let made = Muster::fronted(self.musters[m].raid, &kinds, town, breadth, self.musters[m].dice);
                        let new = Fold::of(&made.slots).width;
                        if (new - width).abs() > 0.15 * width {
                            (self.musters[m].slots, width) = (made.slots, new);
                        }
                        made_for = Some(breadth);
                    }
                    // Aside only as far as the front needs to stand clear:
                    // nothing with room for its half each way; with too
                    // little on one side, over by what is short there (as
                    // far as the other side has it to spare); with too
                    // little on both, to the middle of what there is.
                    let (lo, hi) = (width / 2.0 - left, right - width / 2.0);
                    let aside = if lo <= hi { 0.0f32.clamp(lo, hi) } else { (right - left) / 2.0 };
                    self.musters[m].room = Some((tick, made_for.unwrap_or(breadth), aside));
                }
            }
            let mu = &mut self.musters[m];
            if mu.storm.is_some() {
                continue;
            }
            if here > 0 && mu.halted.is_none() {
                (mu.halted, mu.strength) = (Some(tick), n);
            }
            if mu.halted.is_some() {
                let gathered = here as f32 >= RAID_MUSTER_SHARE * n as f32 && giants_here == giants;
                let shot = (n as f32) < mu.strength as f32 * (1.0 - RAID_MUSTER_LOSS);
                state[m] = (gathered, shot);
            }
        }
        // One horn for a wave (siege-plan.md, R2; the play tester,
        // 2026-11-29: "all enemy is attacking in a cordinated way"): its
        // bodies storm together - when every one of them is gathered, or
        // one is shot down, or the time is out: RAID_MUSTER_TICKS after
        // the last of them came to its halt, and RAID_WAVE_TICKS after
        // the first at the most (a body still on its way then storms as
        // it comes). A raid alone - one body, or from a save before
        // bodies - is its own wave, as ever.
        for m in 0..self.musters.len() {
            if self.musters[m].storm.is_some() {
                continue;
            }
            let wave = self.musters[m].wave;
            let group: Vec<usize> = if wave == 0 { vec![m] } else { (0..self.musters.len()).filter(|&k| self.musters[k].wave == wave && self.musters[k].storm.is_none()).collect() };
            let halts: Vec<u64> = group.iter().filter_map(|&k| self.musters[k].halted).collect();
            let (Some(&first), Some(&last)) = (halts.iter().min(), halts.iter().max()) else { continue };
            let all_halted = halts.len() == group.len();
            let gathered = all_halted && group.iter().all(|&k| state[k].0);
            let shot = group.iter().any(|&k| state[k].1);
            let out = tick >= first + RAID_WAVE_TICKS || (all_halted && tick >= last + RAID_MUSTER_TICKS);
            if gathered || shot || out {
                for &k in &group {
                    self.musters[k].storm = Some(tick);
                }
                horn = true;
            }
        }
        if horn {
            self.hear_all(Noise::Horn);
            // (What they storm: the town's works, or with none, any building.)
            let works = self.buildings.iter().flatten().any(|b| b.kind().work());
            let targets: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| !works || b.kind().work()).map(|b| (b.pose.x, b.pose.y)).collect();
            // How far one of them has to walk to the nearest of them: by
            // the tide's own measure, to the cell (`Tide::near_at` - the
            // owner, 2026-11-29: the whole line engaged at once); without
            // one, straight to the nearest's middle.
            let far = |s: &Skeleton| self.tide.as_ref().and_then(|t| t.near_at(s.x, s.y)).unwrap_or_else(|| targets.iter().map(|t| (s.x - t.0).hypot(s.y - t.1)).fold(f32::MAX, f32::min));
            // **All of a body's skeletons set off at the one tick.** They go
            // in first (the owner, 2026-11-29: "make the base skeleton hit
            // the meat grinder first") by where they stand - the first
            // ranks - and the rest - the armoured, the giants, the
            // bloated, the necromancers - RAID_AFTER ticks' walk behind
            // the last of them (setting off RAID_AFTER ticks later, since
            // 2026-12-02), the whole of it at the pace of its slowest
            // (`Game::hurry`: the owner, the same day, "the skeletons can
            // keep the same speed as the giants stay with them while
            // getting closer"). (Till then each walker had its own tick,
            // the slowest first so that all came up at once - a giant
            // walked the 300 px before everyone - and then, for a few
            // hours, the rest so as to come RAID_AFTER behind the
            // skeletons at their own pace: a giant came some thousand
            // ticks behind them.)
            // **The bodies of a wave so as to come to the works at once**
            // (siege-plan.md, R2): each body's walk is its nearest's, at
            // the pace of its slowest; the body of them with the longest
            // walk - of those with any gathered - sets off at the horn,
            // the others as much later, RAID_STORM_WAIT at the most; a
            // body further off than that one sets off at once. A raid
            // alone at the horn.
            let storming: Vec<usize> = (0..self.musters.len()).filter(|&m| self.musters[m].storm == Some(tick)).collect();
            let walks: Vec<(u64, bool)> = storming
                .iter()
                .map(|&m| {
                    let (mut least, mut near, mut gathered) = (f32::MAX, f32::MAX, false);
                    for &(id, _, rank, _) in &self.musters[m].slots {
                        let Some(s) = index.get(id).map(|i| &self.skeletons[i]).filter(|s| !s.reached) else { continue };
                        (least, near) = (least.min(speed_of(s.kind)), near.min(far(s)));
                        gathered |= self.mustered(s.x, s.y, rank);
                    }
                    (if near == f32::MAX { 0 } else { (near.min(1.0e6) / least) as u64 }, gathered)
                })
                .collect();
            for (k, &m) in storming.iter().enumerate() {
                let wave = self.musters[m].wave;
                let last = if wave == 0 { walks[k].0 } else { storming.iter().enumerate().filter(|&(j, &o)| self.musters[o].wave == wave && walks[j].1).map(|(j, _)| walks[j].0).max().unwrap_or(walks[k].0) };
                let go = tick + last.saturating_sub(walks[k].0).min(RAID_STORM_WAIT);
                // (The rest RAID_AFTER ticks after the skeletons: since
                // 2026-11-30 every kind walks at a skeleton's pace, and
                // with none slower to keep behind (`Game::hurry`) a giant
                // came to the works with the first of them - 2026-12-02.)
                for slot in self.musters[m].slots.iter_mut() {
                    let rest = index.get(slot.0).is_some_and(|i| self.skeletons[i].kind != DeadKind::Skeleton);
                    slot.3 = go + if rest { RAID_AFTER } else { 0 };
                }
            }
            // (Each walker's tick, as now set, for this tick too.)
            for &(id, .., go) in self.musters.iter().filter(|mu| mu.storm == Some(tick)).flat_map(|mu| &mu.slots) {
                if let Some(slot) = index.get(id).and_then(|i| arrays.slots[i].as_mut()) {
                    slot.3 = go;
                }
            }
        }
        arrays
    }

    /// An arrayed walker keeps its place: a step aside toward it across
    /// the front; and true - it holds this tick - while it is ahead of its
    /// rank, or before the town waiting for the horn, or after the horn
    /// waiting its turn (the faster later, `storm_delay`).
    fn keeps_rank(&self, s: &mut Skeleton, k: usize, arrays: &Arrays) -> bool {
        let Some((m, across, rank, go, halt)) = arrays.slots.get(k).copied().flatten() else { return false };
        // (Its turn come after the horn: no rank is kept in the storm - each
        // runs down the tide by itself, the owner, 2026-11-29.)
        if self.musters[m].storm.is_some() && self.clock.tick >= go {
            return false;
        }
        // (Come to its raid's own stretch: its front is there, facing
        // straight in to the town from there - not the middle of a raid
        // part of which is still on its way along the town. Not the dead's
        // own way there: by rock it leads off along the line, and the
        // front faced along it - all come up from that side counted as
        // ahead of it, and stood, 80 px short of the line; 2026-12-02,
        // `a_raid_whose_way_leads_off_by_its_spot_still_gathers_there_and_storms`.)
        let aimed = self.musters[m].aim.as_ref().filter(|a| a.count(s.x, s.y).is_some()).map(|a| a.at);
        let front = match aimed {
            Some(at) => Some(Front { c: at, h: self.inward(at.0, at.1).unwrap_or_else(|| self.heading(at)), rank: 0.0, slow: None, hurry: None, storm: None }),
            None => arrays.fronts.get(m).copied().flatten(),
        };
        // (Only while its own way goes on with the front's, within sixty
        // degrees: one whose way led off round water, the rest beyond it,
        // was pushed back as far as it walked and stood for good - a giant
        // on a stream's far bank, the owner's town, 2026-11-26. Nor while
        // it wades or climbs, and never straight back against its own
        // way: a giant in a river, its way out of it along the stream and
        // the front's across it, went two steps on and was pushed three
        // back, tick after tick - and its raid, which keeps to its
        // slowest, stood behind it for good; the raid trials, 2026-11-29.)
        let own = self.heading((s.x, s.y));
        if let Some(f) = front.filter(|f| own.0 * f.h.0 + own.1 * f.h.1 > 0.5 && self.climb_pace(s.x, s.y) >= 1.0) {
            let (px, py) = (-f.h.1, f.h.0);
            let push = (across - ((s.x - f.c.0) * px + (s.y - f.c.1) * py)).clamp(-RAID_LANE_PUSH, RAID_LANE_PUSH);
            // (Straight back against its own way - more than some 140
            // degrees from it - no push at all. Aslant of it the push is
            // left whole: the field's ways are eight, and on the flank of a
            // column the cells lead in at a slant.)
            let back = (px * own.0 + py * own.1) * push < -0.8 * push.abs();
            let push = if back { 0.0 } else { push };
            let (nx, ny) = (s.x + px * push, s.y + py * push);
            // (Not across into a cell whose way goes elsewhere: pushed over
            // into one leading back, one at a water's edge was carried back
            // each tick as far as it was pushed, and stood for good, its
            // rank waiting on it - seed 3's valley, 2026-11-27,
            // `tests/dead_stuck.rs`.)
            let c = CELL as f32;
            let cell = |x: f32, y: f32| ((x / c).floor() as i32, (y / c).floor() as i32);
            let (to, at) = (cell(nx, ny), cell(s.x, s.y));
            let other = self.way_at(to.0, to.1) != self.way_at(at.0, at.1);
            // (Nor deeper into the margin they keep from rock and water,
            // `nav::clearance`: in a tight place the column narrows, and
            // does not grind its flank along the rock.)
            let nearer = self.nav.clear_at(to.0, to.1) > self.nav.clear_at(at.0, at.1);
            // (Nor, on the march away from the town, nearer rock or water
            // no one wades than its wide berth: the column narrows there,
            // its flank too keeps off the land - the owner, 2026-12-01.)
            let marching = self.tide.as_ref().and_then(|tide| tide.near_at(s.x, s.y)).is_none_or(|d| d > WIDE_FADE_OUT);
            let (room_to, room_at) = (self.nav.room_at(to.0, to.1) as f32, self.nav.room_at(at.0, at.1) as f32);
            let nearer = nearer || marching && room_to < room_at && room_to < WIDE_KEEP && room_to < self.berth(s.x, s.y);
            // (Nor, before the horn, nearer the town than where it halts:
            // the push is across a straight line and the halt's line bends
            // with the wall - of a thousand halted before a round town,
            // seventy were slid 40 px and more inside it, in bowshot, the
            // raid trials, 2026-11-29. Along the line, or back out to it.)
            let near = |x: f32, y: f32| self.tide.as_ref().and_then(|t| t.near_at(x, y));
            let inward = self.musters[m].storm.is_none() && near(nx, ny).zip(near(s.x, s.y)).is_some_and(|(to, from)| to < RAID_MUSTER + halt - 1.0 && to < from);
            if push.abs() > 0.01 && !other && !nearer && !inward && self.world.inside(nx as i32, ny as i32) && !self.barred(s.kind, nx, ny) {
                (s.x, s.y) = (nx, ny);
            }
        }
        // (On the march, away from the town: one within its wide berth of
        // rock or water no one wades steps away from it, the nearer the
        // harder - up the room it has - so the column narrows there and
        // its flank keeps off the land; the owner, 2026-12-01.)
        if self.musters[m].storm.is_none() && self.tide.as_ref().and_then(|tide| tide.near_at(s.x, s.y)).is_none_or(|d| d > WIDE_FADE_OUT) {
            let c = CELL as f32;
            let room = |x: f32, y: f32| self.nav.room_at((x / c).floor() as i32, (y / c).floor() as i32) as f32;
            let here = room(s.x, s.y);
            let keep = if here < WIDE_KEEP { self.berth(s.x, s.y) } else { WIDE_KEEP };
            if here < keep {
                let (gx, gy) = (room(s.x + c, s.y) - room(s.x - c, s.y), room(s.x, s.y + c) - room(s.x, s.y - c));
                let l = gx.hypot(gy);
                let step = WIDE_REPEL * (keep - here) / keep;
                let (nx, ny) = if l > 0.0 { (s.x + gx / l * step, s.y + gy / l * step) } else { (s.x, s.y) };
                let cell = |x: f32, y: f32| ((x / c).floor() as i32, (y / c).floor() as i32);
                let (to, at) = (cell(nx, ny), cell(s.x, s.y));
                if l > 0.0 && self.world.inside(nx as i32, ny as i32) && !self.barred(s.kind, nx, ny) && self.way_at(to.0, to.1) != DIR_NONE && (to == at || self.way_at(to.0, to.1) == self.way_at(at.0, at.1) || room(nx, ny) > here) {
                    (s.x, s.y) = (nx, ny);
                }
            }
        }
        // (Before the horn, one that the press behind it has pushed inside
        // where it halts steps back out, straight away from the town: of a
        // thousand gathered at a stream's valley 43 stood 40 px and more
        // inside the line, in bowshot - the raid trials, 2026-11-29. Away
        // from the town is up the tide's own measure of how far it is,
        // `near_at`, from the cells either side - not back against
        // `aim_at`, which is the way to the work its way leads to, and
        // where that is not the nearest of the town the step back led
        // further in: 65 of a thousand before the owner's peaceful town,
        // one after another through the same spot. And never to a cell
        // nearer than the one it is in.)
        if self.musters[m].storm.is_none()
            && let Some(t) = self.tide.as_ref()
            && let Some(d) = t.near_at(s.x, s.y).filter(|&d| d < RAID_MUSTER + halt - 6.0)
        {
            let c = CELL as f32;
            let at = |dx: f32, dy: f32| t.near_at(s.x + dx, s.y + dy).unwrap_or(d);
            let (gx, gy) = (at(c, 0.0) - at(-c, 0.0), at(0.0, c) - at(0.0, -c));
            let l = (gx * gx + gy * gy).sqrt();
            let pace = self.pace(s);
            let (nx, ny) = if l > 0.0 { (s.x + gx / l * pace, s.y + gy / l * pace) } else { (s.x, s.y) };
            if l > 0.0 && self.world.inside(nx as i32, ny as i32) && !self.barred(s.kind, nx, ny) && t.near_at(nx, ny).is_some_and(|to| to >= d) {
                (s.x, s.y) = (nx, ny);
            }
        }
        // (Once the first of it has halted, each closes up to where it
        // halts itself: held to its rank behind a front that stands, the
        // wings of a broad one never came up to be counted as gathered.)
        let gathering = self.musters[m].halted.is_some();
        match self.musters[m].storm {
            Some(_) => self.clock.tick < go,
            // (Ahead of its rank: by where its raid's slowest are, if some are slower.)
            None => {
                self.mustered(s.x, s.y, halt)
                    || !gathering
                        && front.is_some_and(|f| {
                            let ((cx, cy), by) = f.slow.unwrap_or((f.c, f.rank));
                            (s.x - cx) * f.h.0 + (s.y - cy) * f.h.1 > by - rank + RAID_RANK
                        })
            }
        }
    }

    /// How many cells off rock and water no one wades one of the dead on the
    /// march keeps (its wide berth, WIDE_KEEP): no more than WIDE_BERTH of
    /// the room the middle of the ground it is on has (`Nav::ridge`) - in a
    /// pass narrower than two berths the column keeps to its middle by as
    /// much as there is, not all of it in one file down the middle.
    fn berth(&self, x: f32, y: f32) -> f32 {
        let c = CELL as f32;
        WIDE_KEEP.min(self.nav.ridge_at((x / c).floor() as i32, (y / c).floor() as i32) as f32 * WIDE_BERTH)
    }

    /// The stretch of the town's works raid `raid`'s body `part`, its
    /// middle at `from` and its front `width` broad, goes for (`Aim`; the
    /// owner, 2026-12-01: "pick parts that is not fastest to walk by, but
    /// are possible to attack"): where its way meets the halt's line, the
    /// band of ground RAID_AIM_BAND deep outside that line walked out from
    /// there - over what the dead stand on, on their way to the town, cell
    /// by cell - and of the line's cells so reached within RAID_AIM_REACH,
    /// one by its dice (one clear of the margin they keep from rock and
    /// water, while there are such). Then each cell of the band counted
    /// from that spot. With a spot `kept` from before (a tide made anew, a
    /// wall gone up), that spot, while the band still holds it or a cell
    /// within four of it: the raid does not turn about for every house the
    /// villagers build. None with
    /// no tide, or no way to the line.
    pub(super) fn make_aim(&self, raid: u32, part: u8, from: (f32, f32), width: f32, kept: Option<(f32, f32)>) -> Option<Aim> {
        let t = self.tide.as_ref()?;
        let c = CELL as f32;
        let near = (width / 2.0).max(RAID_AIM_NEAR);
        // (The window as far round a spot as the band may be walked from it.)
        let r = ((RAID_AIM_REACH + RAID_AIM_BAND) / c).ceil() as i32 + 2;
        let band = |cx: i32, cy: i32| {
            let (px, py) = ((cx as f32 + 0.5) * c, (cy as f32 + 0.5) * c);
            self.world.inside(px as i32, py as i32)
                && t.side(px, py) == super::tide::OUTSIDE
                && t.near_at(px, py).is_some_and(|d| d >= RAID_MUSTER - 12.0 && d <= RAID_MUSTER + RAID_AIM_BAND)
                && t.way.dir_at(cx, cy) != DIR_NONE
                && !self.barred(DeadKind::Skeleton, px, py)
        };
        // Each cell of the band in the window round `mid`, counted from `start`.
        let count_from = |mid: (i32, i32), start: (i32, i32)| {
            let (x0, y0, w) = (mid.0 - r, mid.1 - r, 2 * r + 1);
            let mut dist = vec![u16::MAX; (w * w) as usize];
            let mut queue = std::collections::VecDeque::from([start]);
            dist[((start.1 - y0) * w + start.0 - x0) as usize] = 0;
            while let Some((cx, cy)) = queue.pop_front() {
                let d = dist[((cy - y0) * w + cx - x0) as usize];
                for (dx, dy) in DIRS {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < x0 || ny < y0 || nx >= x0 + w || ny >= y0 + w {
                        continue;
                    }
                    let k = ((ny - y0) * w + nx - x0) as usize;
                    if dist[k] == u16::MAX && band(nx, ny) {
                        dist[k] = d + 1;
                        queue.push_back((nx, ny));
                    }
                }
            }
            dist
        };
        let aim = |spot: (i32, i32)| Aim { at: ((spot.0 as f32 + 0.5) * c, (spot.1 as f32 + 0.5) * c), mark: t.mark, x0: spot.0 - r, y0: spot.1 - r, w: 2 * r + 1, h: 2 * r + 1, dist: count_from(spot, spot), near };
        // (The cell of the band nearest a cell, within four of it.)
        let band_by = |at: (i32, i32)| (-4..=4).flat_map(|dy| (-4..=4).map(move |dx| (at.0 + dx, at.1 + dy))).filter(|&(cx, cy)| band(cx, cy)).min_by_key(|&(cx, cy)| (cx - at.0).abs() + (cy - at.1).abs());
        // The spot it had, while it is still on the band - or the band by
        // it, moved a few px by a house built: not a new spot by the dice.
        if let Some(spot) = kept.and_then(|(kx, ky)| band_by(((kx / c).floor() as i32, (ky / c).floor() as i32))) {
            return Some(aim(spot));
        }
        // Down their way from there to the line.
        let ((mut x, mut y), mut steps) = (from, 0);
        while t.far_from(x, y)? > RAID_MUSTER {
            let h = self.heading((x, y));
            (x, y, steps) = (x + h.0 * c, y + h.1 * c, steps + 1);
            if steps > 4 * self.world.size / CELL || !self.world.inside(x as i32, y as i32) {
                return None;
            }
        }
        // (Into the band from where the way meets the line: the nearest of
        // its cells there.)
        let met = ((x / c).floor() as i32, (y / c).floor() as i32);
        let start = band_by(met)?;
        let reached = count_from(met, start);
        let (x0, y0, w) = (met.0 - r, met.1 - r, 2 * r + 1);
        let on_line = |k: usize| {
            let (cx, cy) = (x0 + k as i32 % w, y0 + k as i32 / w);
            let d = reached[k];
            d != u16::MAX && d as f32 * c <= RAID_AIM_REACH && t.near_at((cx as f32 + 0.5) * c, (cy as f32 + 0.5) * c).is_some_and(|n| n <= RAID_MUSTER + 6.0)
        };
        let line: Vec<usize> = (0..reached.len()).filter(|&k| on_line(k)).collect();
        let clear: Vec<usize> = line.iter().copied().filter(|&k| self.nav.clear_at(x0 + k as i32 % w, y0 + k as i32 / w) == 0).collect();
        let pick = if clear.is_empty() { &line } else { &clear };
        let k = *pick.get(((hash01(self.world.seed, raid, 0xA1A0 + part as u32) * pick.len() as f32) as usize).min(pick.len().saturating_sub(1)))?;
        Some(aim((x0 + k as i32 % w, y0 + k as i32 / w)))
    }

    /// Straight in to the town from a pixel, as a unit step: down the slope
    /// of how far it is (`Tide::near_at`). None with no tide there, or on
    /// level ground.
    fn inward(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let t = self.tide.as_ref()?;
        let d = t.near_at(x, y)?;
        let c = CELL as f32;
        let at = |dx: f32, dy: f32| t.near_at(x + dx, y + dy).unwrap_or(d);
        let (gx, gy) = (at(-c, 0.0) - at(c, 0.0), at(0.0, -c) - at(0.0, c));
        let l = gx.hypot(gy);
        (l > 0.0).then(|| (gx / l, gy / l))
    }

    /// One of a raid going for a stretch of its own (`Aim`), on the band
    /// before the town, before the horn: a step toward it - true. Else
    /// nothing (false): on with its rank, as ever. Not yet near it: along
    /// the town at the distance out it is (across the tide's slope, the
    /// way the counts fall), so the raid comes along as broad as it came,
    /// not one file down the line's edge; where that way is barred or does
    /// not bring it nearer, down the counts. Near it, but not yet where it
    /// halts, and its own way leading off more than sixty degrees from
    /// straight in: straight in, down the tide's slope, to the line by its
    /// spot (where that is barred, down the counts). (Its own way leads to
    /// where the height does - round the end of a wall, say - and need not
    /// lead in by its spot: there one went its way out of the spot's reach,
    /// was brought back, went its way again, a step each tick, and its raid
    /// stood 80 px short of the line for good, never gathered, never
    /// storming - the owner's save, 2026-12-02: with this, it halted and
    /// stormed within 500 ticks.)
    fn aim_step(&self, s: &mut Skeleton, k: usize, arrays: &Arrays) -> bool {
        let Some((m, .., halt)) = arrays.slots.get(k).copied().flatten() else { return false };
        let mu = &self.musters[m];
        let Some(aim) = mu.aim.as_ref().filter(|_| mu.storm.is_none()) else { return false };
        let c = CELL as f32;
        let (cx, cy) = ((s.x / c).floor() as i32, (s.y / c).floor() as i32);
        let Some(here) = aim.at_cell(cx, cy) else { return false };
        let come = !aim.on_the_way(s.x, s.y);
        if come && self.mustered(s.x, s.y, halt) {
            return false;
        }
        let inward = self.inward(s.x, s.y);
        if come
            && inward.is_none_or(|(ix, iy)| {
                let own = self.heading((s.x, s.y));
                own.0 * ix + own.1 * iy > 0.5
            })
        {
            return false;
        }
        let pace = self.pace(s);
        let open = |x: f32, y: f32| self.world.inside(x as i32, y as i32) && !self.barred(s.kind, x, y) && !self.blocked(s.kind, x, y);
        let step = if come {
            // (Straight in, staying on the band.)
            inward.filter(|&(ux, uy)| open(s.x + ux * pace, s.y + uy * pace) && aim.count(s.x + ux * pace, s.y + uy * pace).is_some())
        } else {
            // (Across the slope: the step that keeps its distance out, on
            // the side the counts fall, two cells on.)
            inward.and_then(|(gx, gy)| {
                [(-gy, gx), (gy, -gx)].into_iter().filter_map(|(ux, uy)| aim.count(s.x + ux * 2.0 * c, s.y + uy * 2.0 * c).filter(|&d| d < here).map(|d| (d, (ux, uy)))).min_by_key(|&(d, _)| d).map(|(_, u)| u)
            }).filter(|&(ux, uy)| open(s.x + ux * pace, s.y + uy * pace))
        };
        let (ux, uy) = match step {
            Some(u) => u,
            None => {
                let Some((tx, ty)) = DIRS.iter().filter_map(|&(dx, dy)| aim.at_cell(cx + dx, cy + dy).filter(|&d| d < here).map(|d| (d, (cx + dx, cy + dy)))).min_by_key(|&(d, _)| d).map(|(_, to)| to) else { return false };
                let (gx, gy) = ((tx as f32 + 0.5) * c - s.x, (ty as f32 + 0.5) * c - s.y);
                let l = gx.hypot(gy).max(0.01);
                (gx / l, gy / l)
            }
        };
        let (gx, gy) = (ux, uy);
        let l = 1.0;
        let (nx, ny) = (s.x + gx / l * pace, s.y + gy / l * pace);
        if !self.world.inside(nx as i32, ny as i32) || self.barred(s.kind, nx, ny) || self.blocked(s.kind, nx, ny) {
            return false;
        }
        s.look = (nx + gx, ny + gy);
        (s.x, s.y) = (nx, ny);
        true
    }

    /// How broad the open ground is where a raid coming by `from` will
    /// halt: the stretch of the halt's line - the cells RAID_MUSTER from
    /// the town's works - through the point its way meets it, as far each
    /// way as the dead can stand on it, unbroken by water or rock. (The
    /// owner's town, 2026-11-29: a wall between a mountain and a lake, and
    /// a raid arrayed as broad as the whole town had its wings up against
    /// the mountain.) To the left and to the right of that point, in px,
    /// no further each way than `limit`. None with no tide, or no way to
    /// the line.
    fn room_before(&self, from: (f32, f32), limit: f32) -> Option<(f32, f32)> {
        let t = self.tide.as_ref()?;
        let c = CELL as f32;
        // Down their way from there to the line.
        let ((mut x, mut y), mut steps) = (from, 0);
        while t.far_from(x, y)? > RAID_MUSTER {
            let h = self.heading((x, y));
            (x, y, steps) = (x + h.0 * c, y + h.1 * c, steps + 1);
            if steps > 4 * self.world.size / CELL || !self.world.inside(x as i32, y as i32) {
                return None;
            }
        }
        // The line's cells (a band of it, so a tree or a boulder on it does
        // not end it) that can be stood on, outside the works.
        // (And clear of the margin the dead keep from rock and water,
        // `nav::clearance` - unless their way meets the line in it, a pass
        // narrower than the margins: then all of the line there.)
        let stands = |cx: i32, cy: i32| {
            let (px, py) = ((cx as f32 + 0.5) * c, (cy as f32 + 0.5) * c);
            self.world.inside(px as i32, py as i32) && t.near_at(px, py).is_some_and(|d| (d - RAID_MUSTER).abs() <= 14.0) && t.side(px, py) == super::tide::OUTSIDE && !self.barred(DeadKind::Skeleton, px, py) && self.way_at(cx, cy) != DIR_NONE
        };
        let met = ((x / c).floor() as i32, (y / c).floor() as i32);
        let nearest = |pick: &dyn Fn(i32, i32) -> bool| (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (met.0 + dx, met.1 + dy))).filter(|&(cx, cy)| pick(cx, cy)).min_by_key(|&(cx, cy)| (cx - met.0).abs() + (cy - met.1).abs());
        let clear = |cx: i32, cy: i32| stands(cx, cy) && self.nav.clear_at(cx, cy) == 0;
        let (start, tight) = match nearest(&clear) {
            Some(start) => (start, false),
            None => (nearest(&stands)?, true),
        };
        let on_line = |cx: i32, cy: i32| if tight { stands(cx, cy) } else { clear(cx, cy) };
        // Out along it both ways, cell by cell: how far each way.
        let h = self.heading((x, y));
        let mut seen = std::collections::HashSet::from([start]);
        let mut queue = std::collections::VecDeque::from([(start, 0u32)]);
        let mut reach = [0u32; 2];
        while let Some(((cx, cy), far)) = queue.pop_front() {
            let side = (h.0 * (cy - start.1) as f32 - h.1 * (cx - start.0) as f32 > 0.0) as usize;
            reach[side] = reach[side].max(far);
            if seen.len() > 20_000 {
                break;
            }
            if far as f32 * c >= limit {
                continue;
            }
            for (dx, dy) in DIRS {
                let next = (cx + dx, cy + dy);
                if on_line(next.0, next.1) && seen.insert(next) {
                    queue.push_back((next, far + 1));
                }
            }
        }
        Some(((reach[0] as f32 * c).min(limit), (reach[1] as f32 * c).min(limit)))
    }

    /// Has a walker come to where it halts - within RAID_MUSTER of one of
    /// the town's works (with none, of any building), and `rank` px more
    /// for one that far behind its raid's first rank: so the ranks halt one
    /// behind another, a bunch, not all of them abreast on the one line
    /// (the owner, 2026-11-29)? To the cell where the tide is made
    /// (`Tide::near_at` - the halted raid has the wall's own shape), else
    /// by squares (`muster_reach`).
    fn mustered(&self, x: f32, y: f32, rank: f32) -> bool {
        if let Some(t) = self.tide.as_ref().filter(|t| t.covers(x, y)) {
            return t.near_at(x, y).is_some_and(|d| d <= RAID_MUSTER + rank);
        }
        let (sq, w) = (TOWN_SQUARE as f32, self.world.size.div_ceil(TOWN_SQUARE));
        x >= 0.0 && y >= 0.0 && self.muster_reach.get(((y / sq) as usize).min(w - 1) * w + ((x / sq) as usize).min(w - 1)).copied().unwrap_or(false)
    }

    /// The way the dead go from a point: their field's, smoothed; else its
    /// cell's; else straight for the town.
    fn heading(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let c = CELL as f32;
        let (cx, cy) = ((x / c) as i32, (y / c) as i32);
        let far = self.way_field(cx, cy);
        // (Down the tide: the straight way to the town, where its own way
        // goes that way too, as each of them steps - `step_skeleton`.)
        let straight = self.tide.as_ref().and_then(|t| t.aim_at(x, y).zip(DIRS.get(t.way.dir_at(cx, cy) as usize))).filter(|&((ux, uy), &(dx, dy))| (ux * dx as f32 + uy * dy as f32) / ((dx * dx + dy * dy) as f32).sqrt() > 0.64);
        if let Some((way, _)) = straight {
            return way;
        }
        // (Where the smoothed way fails - by water, a wall - the cell's own
        // way, before straight for the town: by a lake the town lay west,
        // the way north round it, and a giant pushed back into its lane as
        // far as it walked stood for good, its raid waiting for it - the
        // owner's save, 2026-11-26.)
        let cell = || {
            let d = far?.dir_at(cx, cy);
            let (dx, dy) = *DIRS.get(d as usize)?;
            let l = ((dx * dx + dy * dy) as f32).sqrt();
            Some((dx as f32 / l, dy as f32 / l))
        };
        far.and_then(|f| smooth_way(f, cx, cy)).or_else(cell).unwrap_or_else(|| {
            let (tx, ty) = self.centre();
            let d = (tx - x).hypot(ty - y).max(0.01);
            ((tx - x) / d, (ty - y) / d)
        })
    }

    /// The field one of the dead goes by from cell (cx, cy): down the tide
    /// where it has a way (`tide`: round the town, while the dead are
    /// about), else the way to the hall.
    fn way_field(&self, cx: i32, cy: i32) -> Option<&super::nav::Field> {
        self.tide.as_ref().map(|t| &t.way).filter(|f| f.dir_at(cx, cy) != DIR_NONE).or(self.dead_far.as_ref())
    }

    /// The way it leads from that cell: one of DIRS, DIR_GOAL in the town,
    /// DIR_NONE where no way leads on.
    pub(super) fn way_at(&self, cx: i32, cy: i32) -> u8 {
        self.lay().way_at(cx, cy)
    }

    /// Is this pixel a stone wall's?
    fn stone(&self, x: f32, y: f32) -> bool {
        self.world.inside(x as i32, y as i32) && is_stone_wall(self.world.cover[self.world.idx(x as usize, y as usize)])
    }

    /// The ground worn where one of the dead walked this tick, DEAD_WEAR
    /// times a villager's step a pixel - and, coming on cell by cell far
    /// off, along the cells it passed: its footsteps into `marks`, put on
    /// the ground with everyone's (`World::mark_all`).
    fn trample(&mut self, was: (f32, f32), s: &Skeleton, marks: &mut Vec<crate::world::Mark>) {
        if s.kind.flies() {
            return;
        }
        let (dx, dy) = (s.x - was.0, s.y - was.1);
        let d = dx.hypot(dy);
        if d < 0.01 {
            return;
        }
        let (fx, fy) = ((was.0 as i32, was.1 as i32), (s.x as i32, s.y as i32));
        if d <= 2.0 {
            if fx != fy {
                marks.push(crate::world::Mark::Steps { x: fy.0, y: fy.1, times: DEAD_WEAR, count: 1 });
                if s.giant() {
                    self.flatten(s.x, s.y, (dx / d, dy / d));
                }
            }
            return;
        }
        // (A far-off hop of several cells: a footstep a cell along it.)
        let steps = (d / CELL as f32).ceil() as i32;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let (x, y) = (was.0 + dx * t, was.1 + dy * t);
            marks.push(crate::world::Mark::Steps { x: x as i32, y: y as i32, times: DEAD_WEAR, count: CELL as u32 / 2 });
            if s.giant() {
                self.flatten(x, y, (dx / d, dy / d));
            }
        }
    }

    /// A giant's step at (x, y), going `way`: every tree whose crown comes
    /// within GIANT_TRAMPLE goes down, its trunk lying the way the giant
    /// went; and any leaves left under its feet (a crown with no tree in the
    /// map) are trodden away.
    fn flatten(&mut self, x: f32, y: f32, way: (f32, f32)) {
        let fall = if way.0.abs() >= way.1.abs() { if way.0 >= 0.0 { 0 } else { 2 } } else if way.1 >= 0.0 { 1 } else { 3 };
        let reach = ((7.0 + GIANT_TRAMPLE) / crate::config::TREE_CELL as f32).ceil() as i32;
        let w = &self.world;
        // (Every tree of the map still upright, though its crown's middle
        // may be gone already - trodden away, or under another's.)
        let up = |c: usize| w.tree(c).filter(|t| t.state == TreeState::Standing);
        let down: Vec<usize> = w.cells_round(x, y, reach).filter(|&c| up(c).is_some_and(|t| (t.cx() - x).hypot(t.cy() - y) < t.r() + GIANT_TRAMPLE)).collect();
        for cell in down {
            self.world.fell_tree(cell, Some(fall));
        }
        let r = GIANT_TRAMPLE.ceil() as i32;
        for py in y as i32 - r..=y as i32 + r {
            for px in x as i32 - r..=x as i32 + r {
                if !self.world.inside(px, py) || (px as f32 + 0.5 - x).hypot(py as f32 + 0.5 - y) > GIANT_TRAMPLE {
                    continue;
                }
                let i = self.world.idx(px as usize, py as usize);
                if self.world.canopy[i] != 0 {
                    self.world.canopy[i] = 0;
                    self.world.touch(px as usize, py as usize);
                }
            }
        }
    }

    /// A necromancer's tick, when it has something to do: away from a
    /// soldier come near; else to the nearest of the fallen lying within
    /// NECRO_SEEK, and once within NECRO_REACH, raising it as a skeleton
    /// every NECRO_RAISE ticks - the body gone, the skeleton risen on the
    /// map's edge. False with nothing to do: it walks on with
    /// its raid. A lair's (its middle given) raises only those fallen within
    /// LAIR_WAKE of it, where they lie, as more of the lair.
    fn conjure(&mut self, s: &mut Skeleton, lair: Option<(f32, f32)>) -> bool {
        s.wait = s.wait.saturating_sub(1);
        // (Its staff up for a while after each one it raises.)
        s.striking = s.wait > NECRO_RAISE - 40;
        let near = self.soldiers.iter().filter(|m| m.visible() && m.up.is_none()).map(|m| (m.x, m.y, (m.x - s.x).hypot(m.y - s.y))).filter(|m| m.2 < NECRO_KEEP_OFF).min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((mx, my, d)) = near {
            let d = d.max(0.01);
            let away = (s.x + (s.x - mx) / d * 10.0, s.y + (s.y - my) / d * 10.0);
            self.shamble(s, away);
            s.look = (mx, my);
            return true;
        }
        // (Of the town's dead, or of the fallen dead: k past the town's dead
        // is one of those.)
        let lying = self.bodies.iter().map(|b| (b.x, b.y)).enumerate().chain(self.foes.iter().map(|b| (b.x, b.y)).enumerate().map(|(k, p)| (k + self.bodies.len(), p)));
        let body = lying.map(|(k, p)| (k, p, (p.0 - s.x).hypot(p.1 - s.y))).filter(|b| b.2 < NECRO_SEEK && lair.is_none_or(|l| (b.1.0 - l.0).hypot(b.1.1 - l.1) < LAIR_WAKE)).min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((k, at, d)) = body else { return false };
        s.look = at;
        if d > NECRO_REACH {
            self.shamble(s, at);
            return true;
        }
        if s.wait == 0 {
            s.wait = NECRO_RAISE;
            match k.checked_sub(self.bodies.len()) {
                Some(f) => {
                    self.foes.swap_remove(f);
                }
                None => {
                    self.bodies.swap_remove(k);
                }
            }
            // The body is gone from where it lay; the one it is raised as
            // rises on the map's edge, by where the raid came in - or, with
            // no raid to go by, on the edge nearest the necromancer - and
            // walks in from there (the owner, 2026-11-25: every enemy rises
            // on the border, the necromancer's too; till then it stood up
            // where the body lay, in the town or 300 px into the map).
            let id = self.next_skeleton;
            self.next_skeleton += 1;
            let from = self.raid_from.or_else(|| self.find_raid_from()).unwrap_or_else(|| self.nearest_edge((s.x, s.y)));
            let rise = if lair.is_some() { at } else { self.edge_place(from, id % 48, 6.0) };
            if let Some(l) = self.lairs.iter_mut().find(|l| Some(l.at) == lair) {
                l.awake.push(id);
            }
            let mut risen = Skeleton::new(id, rise.0, rise.1, DeadKind::Skeleton);
            risen.look = (s.x, s.y);
            self.skeletons.push(risen);
            self.hear(Noise::Bones, at.0, at.1);
        }
        true
    }

    /// A carrion crow's tick: at whom it goes for (`crow_prey`), pecking
    /// when it is on them; with no one out at all, wheeling round the
    /// town. Straight over anything, a step of CROW_SPEED.
    fn fly(&mut self, s: &mut Skeleton) {
        s.wait = s.wait.saturating_sub(1);
        s.low = s.low.saturating_sub(1);
        s.striking = s.wait > CROW_PECK - 6;
        if (self.clock.tick + s.id as u64).is_multiple_of(10) {
            s.prey = self.crow_prey(s.x, s.y);
        }
        let at = match s.prey {
            Prey::Villager(id) => self.npcs.iter().find(|n| n.id == id && n.visible()).map(|n| (n.x, n.y)),
            Prey::Soldier(id) => self.soldiers.iter().find(|m| m.id == id && m.visible()).map(|m| (m.x, m.y)),
            // (A crow has nothing to peck at on a cart.)
            Prey::Cart(_) | Prey::None => None,
        };
        let to = match at {
            Some((px, py)) => {
                if (px - s.x).hypot(py - s.y) <= STRIKE_REACH {
                    s.look = (px, py);
                    if s.wait == 0 {
                        s.wait = CROW_PECK;
                        // (Down among the soldiers, a blade can reach it.)
                        if matches!(s.prey, Prey::Soldier(_)) {
                            s.low = CROW_LOW;
                        }
                        self.strike(s.prey, s.kind, false);
                    }
                    return;
                }
                (px, py)
            }
            None => {
                s.prey = Prey::None;
                // Round the town: along the circle, drawn in to it or out.
                let (cx, cy) = self.centre();
                let (vx, vy) = (s.x - cx, s.y - cy);
                let d = vx.hypot(vy).max(0.01);
                let pull = ((CROW_CIRCLE - d) / CROW_CIRCLE).clamp(-2.0, 1.0);
                let way = if s.id % 2 == 0 { 1.0 } else { -1.0 };
                let (ux, uy) = (-vy / d * way + vx / d * pull, vx / d * way + vy / d * pull);
                (s.x + ux * 10.0, s.y + uy * 10.0)
            }
        };
        let (dx, dy) = (to.0 - s.x, to.1 - s.y);
        let d = dx.hypot(dy).max(0.01);
        let step = CROW_SPEED.min(d);
        let (nx, ny) = (s.x + dx / d * step, s.y + dy / d * step);
        if self.world.inside(nx as i32, ny as i32) {
            (s.x, s.y) = (nx, ny);
        }
        s.look = to;
    }

    /// A hound at a wall it cannot climb runs along it, one way for a
    /// while and then the other, nosing for a way in.
    fn prowl(&self, s: &mut Skeleton, (ux, uy): (f32, f32)) {
        let way = if (self.clock.tick / HOUND_PROWL + s.id as u64).is_multiple_of(2) { 1.0 } else { -1.0 };
        let pace = self.pace(s);
        // Along it, or along and back off a step (out of a nook between the
        // battlements), the one way and then the other; else straight back.
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let (ax, ay) = (-uy * way, ux * way);
        for (mx, my) in [(ax, ay), ((ax - ux) * h, (ay - uy) * h), (-ax, -ay), ((-ax - ux) * h, (-ay - uy) * h), (-ux, -uy)] {
            let (nx, ny) = (s.x + mx * pace, s.y + my * pace);
            if !self.barred(s.kind, nx, ny) {
                (s.x, s.y, s.look) = (nx, ny, (nx + mx * 4.0, ny + my * 4.0));
                return;
            }
        }
    }

    /// A hound with its raid, the raid's middle at (cx, cy): to its spot
    /// about it - HOUND_RING px out, another every HOUND_SNIFF ticks, by its
    /// id and the hour (no dice: the same game on every machine) - nosing
    /// along a wall in its way (`prowl`); there, it stands scenting,
    /// outward. Far out of sight, as much faster as the raid (DEAD_FAR_PACE).
    fn hunt_about(&self, s: &mut Skeleton, (cx, cy): (f32, f32)) {
        // (Its way out from the middle by plain arithmetic, no sin or cos:
        // two of the hash's figures, -1 to 1, as a unit; a third how far.)
        let h = crate::rng::hash2(s.id, ((self.clock.tick + s.id as u64 * 29) / HOUND_SNIFF) as u32, 0x40E);
        let part = |shift: u32| (h >> shift & 0x3FF) as f32 / 1023.0;
        let (a, b) = (part(0) * 2.0 - 1.0, part(10) * 2.0 - 1.0);
        let l = (a * a + b * b).sqrt().max(0.01);
        let r = HOUND_RING.0 + part(20) * (HOUND_RING.1 - HOUND_RING.0);
        let (tx, ty) = (cx + a / l * r, cy + b / l * r);
        let pace = self.pace(s) * if self.far_off(s.x, s.y) { DEAD_FAR_PACE } else { 1.0 };
        let d = (tx - s.x).hypot(ty - s.y);
        if d <= pace {
            s.look = (tx + (tx - cx), ty + (ty - cy));
            return;
        }
        let (ux, uy) = ((tx - s.x) / d, (ty - s.y) / d);
        if self.barred(s.kind, s.x + ux * pace, s.y + uy * pace) {
            self.prowl(s, (ux, uy));
        } else {
            (s.x, s.y, s.look) = (s.x + ux * pace, s.y + uy * pace, (tx, ty));
        }
    }

    /// How far one of the dead gets on in a tick here. (A giant in a
    /// river's or a stream's water at GIANT_WADE_PACE, not the wader's
    /// crawl.)
    fn pace(&self, s: &Skeleton) -> f32 {
        let here = self.climb_pace(s.x, s.y);
        let striding = s.giant() && here == MOAT_WADE_PACE && self.world.cover[self.world.idx(s.x as usize, s.y as usize)] != M_MOAT;
        speed_of(s.kind) * if striding { GIANT_WADE_PACE } else { here }
    }

    /// How many times its own pace an arrayed walker goes. One of a raid's
    /// slowest, on the march, while they are behind their place in it
    /// (`Front::hurry`): as fast as its fastest. **After the horn, any
    /// faster than its slowest: no faster than they** - the raid comes on
    /// to the town's works as one, at its giants' pace, the skeletons
    /// before them (the owner, 2026-11-29: "the skeletons can keep the same
    /// speed as the giants stay with them while getting closer"). That is:
    /// while it is as far ahead of the slowest as its place in the front
    /// is, or further - by the tide's measure of how far each is from the
    /// works, so round a bend of the wall too - and a skeleton RAID_AFTER
    /// ticks' walk more, so that the skeletons are at the works first by
    /// that much. One behind its place goes at its own pace and comes up;
    /// so does one more than RAID_APART ahead of it (the slowest held up
    /// far behind: there is nobody to stay with), one within two ranks of
    /// the works, one wading or climbing, and one inside the works. Before
    /// the horn, one more than two ranks behind its place: DEAD_CATCH_UP at
    /// the least. 1 for anyone else.
    fn hurry(&self, s: &Skeleton, k: usize, arrays: &Arrays) -> f32 {
        let Some((m, _, rank, ..)) = arrays.slots.get(k).copied().flatten() else { return 1.0 };
        let Some(f) = arrays.fronts.get(m).copied().flatten() else { return 1.0 };
        let own = speed_of(s.kind);
        if self.musters[m].storm.is_some() {
            let (Some((least, off)), Some((_, by)), Some(t)) = (f.storm, f.slow, self.tide.as_ref()) else { return 1.0 };
            if own <= least * 1.05 || s.reached || t.side(s.x, s.y) != super::tide::OUTSIDE || self.climb_pace(s.x, s.y) < 1.0 {
                return 1.0;
            }
            let Some(d) = t.near_at(s.x, s.y).filter(|&d| d > 2.0 * RAID_RANK) else { return 1.0 };
            let due = by - rank + if s.kind == DeadKind::Skeleton { RAID_AFTER as f32 * least } else { 0.0 };
            let lead = off - d;
            return if lead >= due && lead <= due + RAID_APART { least / own } else { 1.0 };
        }
        let behind = (s.x - f.c.0) * f.h.0 + (s.y - f.c.1) * f.h.1 < f.rank - rank - 2.0 * RAID_RANK;
        let catch_up = if behind { DEAD_CATCH_UP } else { 1.0 };
        match f.hurry {
            Some((slow, fast)) if own <= slow * 1.05 => (fast / own).max(catch_up),
            _ => catch_up,
        }
    }

    /// Far from the town and out of sight: beyond RAID_DISTANCE of the town
    /// hall - where the dead rose before 2026-11-21, so all that came after
    /// is as it was - and not on the screen (`Game::view`, while the game
    /// is played: in a test or a headless run nothing is seen).
    fn far_off(&self, x: f32, y: f32) -> bool {
        self.lay().far_off(x, y)
    }

    /// Can one of the dead not step here: into a building - or, for a giant
    /// or a hound, onto a wall, which they do not climb.
    fn blocked(&self, kind: DeadKind, x: f32, y: f32) -> bool {
        self.lay().blocked(kind, x, y)
    }

    /// One of the bloated dead bursting at (x, y): every building within
    /// BLOAT_REACH set alight, every wall's section there knocked down by
    /// BLOAT_BLOWS of a giant's blows; the villagers there killed, the
    /// soldiers wounded.
    fn burst(&mut self, x: f32, y: f32) {
        self.hear(Noise::Smash, x, y);
        self.leave_remains(x, y, false);
        let mut hit: Vec<u16> = Vec::new();
        for r in [3.0, BLOAT_REACH / 2.0, BLOAT_REACH] {
            for (ux, uy) in [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7), (0.0, -1.0), (0.7, -0.7)] {
                if let Some(b) = self.building_by(x + ux * r, y + uy * r).filter(|b| !hit.contains(b)) {
                    hit.push(b);
                }
            }
        }
        for b in hit {
            if self.buildings[b as usize].as_ref().is_some_and(|b| b.kind().laid()) {
                for _ in 0..BLOAT_BLOWS {
                    self.batter(b, GIANT_BLOW);
                }
            } else {
                self.set_alight(b);
            }
        }
        let near = |px: f32, py: f32| (px - x).hypot(py - y) < BLOAT_REACH;
        let villagers: Vec<u32> = self.npcs.iter().filter(|n| n.visible() && near(n.x, n.y)).map(|n| n.id).collect();
        let soldiers: Vec<u32> = self.soldiers.iter().filter(|m| m.visible() && near(m.x, m.y)).map(|m| m.id).collect();
        for id in villagers {
            self.strike(Prey::Villager(id), DeadKind::Bloated, false);
        }
        for id in soldiers {
            self.strike(Prey::Soldier(id), DeadKind::Bloated, false);
        }
    }

    /// One of the dead goes for the building it has turned to (siege-plan.md,
    /// B; a play tester, 2026-11-29: "if they are close to buiudligns like
    /// in 50px ... the skeletons will grivitate toward buildings to
    /// destroy"): a skeleton or an armoured one with none looks, every ten
    /// ticks, for one within DEAD_LURE with room at it (`lure`); one with
    /// a building steps straight for it at `pace`, while it stands, is no
    /// more than twice DEAD_LURE off and the way is open - else it lets
    /// the building go. Did it step?
    fn to_lured(&mut self, s: &mut Skeleton, pace: f32) -> bool {
        if !matches!(s.kind, DeadKind::Skeleton | DeadKind::Armoured) {
            return false;
        }
        if s.lured.is_none() && (self.clock.tick + s.id as u64).is_multiple_of(10) {
            s.lured = self.lure(s.x, s.y);
            if let Some(n) = s.lured.and_then(|b| self.swarm.get_mut(b as usize)) {
                *n = n.saturating_add(1);
            }
        }
        let Some(b) = s.lured else { return false };
        let to = self.buildings.get(b as usize).and_then(|b| b.as_ref()).filter(|t| tears(t) && !self.skeleton_proof(b)).map(|b| (b.pose.x, b.pose.y));
        let step = to.and_then(|(tx, ty)| {
            let d = (tx - s.x).hypot(ty - s.y);
            let (nx, ny) = (s.x + (tx - s.x) / d.max(0.01) * pace, s.y + (ty - s.y) / d.max(0.01) * pace);
            (d <= 2.0 * DEAD_LURE && self.world.inside(nx as i32, ny as i32) && !self.barred(s.kind, nx, ny)).then_some(((tx, ty), (nx, ny)))
        });
        match step {
            Some((look, at)) => {
                (s.look, s.x, s.y) = (look, at.0, at.1);
                true
            }
            None => {
                s.lured = None;
                false
            }
        }
    }

    /// Is `b` a tower - out of a skeleton's reach wherever it stands? Only a
    /// giant's club harms one, as it does the wall; a skeleton neither tears
    /// at it nor is drawn to it, but goes for the wall and climbs it (the
    /// owner, 2026-11-30: "make sure that skeletons dont attack tower, make
    /// sure the only attack wals and climbns them"; earlier that day only
    /// from before the wall it stood on: "not attackable from the front of
    /// the wall, only from on the wall or on the players side").
    fn skeleton_proof(&self, b: u16) -> bool {
        self.buildings.get(b as usize).and_then(|t| t.as_ref()).is_some_and(|t| stone_tower(t.kind()))
    }

    /// Is there room at a building for one more of the dead to tear at it:
    /// fewer than TEAR_CROWD on it (TEAR_CROWD_HALL on the town hall)?
    fn tearing_room(&self, b: u16) -> bool {
        let most = if self.hall == Some(b) { TEAR_CROWD_HALL } else { TEAR_CROWD };
        self.swarm.get(b as usize).is_none_or(|&n| n < most)
    }

    /// The nearest building within DEAD_LURE of a place that the dead tear
    /// at (`tears`) and that has room for one more (`tearing_room`): by its
    /// middle, looked for in the squares round the place (`keep_built`).
    fn lure(&self, x: f32, y: f32) -> Option<u16> {
        let w = self.built.w;
        if w == 0 || x < 0.0 || y < 0.0 {
            return None;
        }
        let reach = (DEAD_LURE / BUILT_SQUARE).ceil() as i32 + 1;
        let (sx, sy) = ((x / BUILT_SQUARE) as i32, (y / BUILT_SQUARE) as i32);
        let mut best: Option<(f32, u16)> = None;
        for qy in (sy - reach).max(0)..=(sy + reach).min(w as i32 - 1) {
            for qx in (sx - reach).max(0)..=(sx + reach).min(w as i32 - 1) {
                let k = qy as usize * w + qx as usize;
                for &i in &self.built.items[self.built.start[k] as usize..self.built.start[k + 1] as usize] {
                    let Some(b) = self.buildings.get(i as usize).and_then(|b| b.as_ref()).filter(|b| tears(b) && !b.kind().laid()).filter(|_| !self.skeleton_proof(i)) else { continue };
                    let d = (b.pose.x - x).hypot(b.pose.y - y);
                    if d <= DEAD_LURE && best.is_none_or(|(least, at)| d < least || (d == least && i < at)) && self.tearing_room(i) {
                        best = Some((d, i));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// A damaged building mends by itself (siege-plan.md, B): all of it in
    /// MEND_DAYS, by the hour, while it stands, is not on fire and none of
    /// the dead are within FEAR_RADIUS of it. Not the town hall once it
    /// has fallen. (A mason mends it sooner: `npc::mend_work`.)
    pub(super) fn mend(&mut self) {
        let hours = MEND_DAYS * 24;
        let hurt: Vec<u16> = (0..self.buildings.len() as u16).filter(|&i| self.buildings[i as usize].as_ref().is_some_and(|b| b.hurt())).collect();
        for i in hurt {
            let Some(b) = self.buildings[i as usize].as_ref() else { continue };
            if self.dead_near(b.pose.x, b.pose.y, FEAR_RADIUS) {
                continue;
            }
            if let Some(b) = self.buildings[i as usize].as_mut() {
                let work = b.pose.build_work();
                b.progress = (b.progress + work.div_ceil(hours)).min(work);
                // (Whole: what is left of its mending materials is used up.)
                b.mend = b.mend.min(work - b.progress);
            }
        }
    }

    /// A blow on a building: `blow` of its build work knocked off (a
    /// giant's GIANT_BLOW, a skeleton's on a wall going up SKELETON_BLOW).
    /// A wall's section or a gatehouse with nothing left standing is a gap
    /// (`breach`); anything else falls to a ruin.
    pub fn batter(&mut self, b: u16, blow: f32) {
        let Some(Some(bd)) = self.buildings.get(b as usize) else { return };
        let work = bd.pose.build_work();
        let mut taken = ((work as f32 * blow) as u32).max(1);
        if bd.kind() == Kind::TownHall {
            // The town hall falls no sooner than HALL_FALL_TICKS after the
            // first blow on it, however many tear at it - HALL_HELD_TICKS
            // while a soldier stands by it: what the blows may take grows
            // by the tick, from nothing at the first of them (after
            // HALL_FALL_TICKS without one, the first again).
            let (at, tick) = ((bd.pose.x, bd.pose.y), self.clock.tick);
            let held = self.soldiers.iter().any(|s| (s.x - at.0).hypot(s.y - at.1) <= HALL_GUARD);
            let rate = work as f32 / if held { HALL_HELD_TICKS } else { HALL_FALL_TICKS } as f32;
            let may = match self.hall_siege {
                Some((last, may)) if tick < last + HALL_FALL_TICKS as u64 => may + (tick - last) as f32 * rate,
                _ => rate,
            };
            taken = taken.min(may as u32);
            self.hall_siege = Some((tick, may - taken as f32));
        }
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        bd.progress = bd.progress.saturating_sub(taken);
        if bd.kind() == Kind::TownHall {
            // (It is not pulled down: it stands as it fell. With it the
            // town falls - the owner, 2026-11-29.)
            let (at, down) = ((bd.pose.x, bd.pose.y), bd.progress == 0);
            if taken > 0 {
                self.hear(if down { Noise::Smash } else if blow < GIANT_BLOW { Noise::Blade } else { Noise::Club }, at.0, at.1);
            }
            if down && self.over.is_none() {
                (self.over, self.hall_fell) = (Some(self.clock.day()), true);
                self.smashed += 1;
            }
            return;
        }
        let (at, laid, down) = ((bd.pose.x, bd.pose.y), bd.kind().laid(), bd.progress == 0);
        self.hear(if down { if laid { Noise::WallFalls } else { Noise::Smash } } else if blow < GIANT_BLOW { Noise::Blade } else { Noise::Club }, at.0, at.1);
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        if !bd.kind().laid() {
            if bd.progress == 0 {
                let (pose, built) = (bd.pose, bd.built);
                if self.bulldoze(pose.x, pose.y).is_ok() {
                    self.smashed += 1;
                    // (A site clubbed down leaves no shell: none stood.)
                    if built {
                        self.leave_ruin(pose);
                    }
                    // (Marked out again when the dead are gone, as one
                    // burnt down is.)
                    self.rebuilds.push(pose);
                }
            }
            return;
        }
        if bd.built && bd.progress > 0 {
            return;
        }
        if self.breach(b) {
            self.smashed += 1;
        }
    }

    /// A wall's section or a gatehouse knocked down to what is left of it:
    /// a site again, `broken`, which the builders raise before any other.
    /// (Each soldier up on a section as it falls comes down with it.) Did it
    /// stand built till now?
    pub(super) fn breach(&mut self, b: u16) -> bool {
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return false };
        let work = bd.pose.build_work();
        let fell = bd.built;
        (bd.built, bd.broken) = (false, true);
        let (pose, style, progress, piece) = (bd.pose, bd.style, bd.progress as f32 / work as f32, bd.line.clone());
        match piece.as_deref() {
            Some(p) => p.stamp(&mut self.world, progress),
            None => pose.stamp(&mut self.world, style, progress, 0),
        }
        if fell {
            self.sites.push(b);
            self.rebuild_nav_around(&pose);
            self.nav_dirty = true;
            if let Some(p) = piece.as_deref() {
                for m in self.soldiers.iter_mut().filter(|m| m.up.is_some_and(|u| u.line == p.line) && p.holds(m.x as i32, m.y as i32)) {
                    m.up = None;
                }
            }
        }
        fell
    }

    /// How fast the dead get on here: a crawl climbing a wall's timber,
    /// slow wading a moat or a stream, else at their walking pace (1) - up
    /// on a stone wall too, the way up being the wait at its foot
    /// (WALL_CLIMB_TICKS).
    fn climb_pace(&self, x: f32, y: f32) -> f32 {
        if !self.world.inside(x as i32, y as i32) {
            return 1.0;
        }
        match self.world.cover[self.world.idx(x as usize, y as usize)] {
            M_MOAT => MOAT_WADE_PACE,
            c if is_trap(c) => MOAT_WADE_PACE,
            c if is_stone_wall(c) => 1.0,
            c if is_wall(c) && c != M_GATE => WALL_CLIMB_PACE,
            _ if self.in_water(x, y) => MOAT_WADE_PACE,
            _ => 1.0,
        }
    }

    /// Where a hound in the town goes next: one of the buildings within
    /// HOUND_ROAM_REACH of it, another than the one it is at, by its id and
    /// the hour (no dice: the same game on every machine). The nearest that
    /// will burn if there is none.
    fn roam_to(&self, s: &Skeleton) -> u16 {
        let side = self.within_works(s.x, s.y);
        let near: Vec<u16> = (0..self.buildings.len() as u16)
            .filter(|&i| i != s.aim && self.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind().is_hub() && (b.pose.x - s.x).hypot(b.pose.y - s.y) < HOUND_ROAM_REACH && self.within_works(b.door.0 as f32, b.door.1 as f32) == side))
            .collect();
        if near.is_empty() {
            return self.nearest_tinder(s.x, s.y);
        }
        near[crate::rng::hash2(s.id, (self.clock.tick / HOUND_ROAM) as u32, 0x40D) as usize % near.len()]
    }

    /// Behind the town's works, or up on them (`Tide::side`): what one of
    /// the dead goes for in the town lies on its own side of them - from
    /// before a wall it is not drawn to a house behind it, by the living's
    /// way through the gatehouse. (False everywhere with no tide made.)
    fn within_works(&self, x: f32, y: f32) -> bool {
        self.tide.as_ref().is_some_and(|t| t.side(x, y) != super::tide::OUTSIDE)
    }

    /// The building that pulls one of the dead at (x, y) hardest, if any
    /// does: a garrison with GARRISON_PULL, a home with HOME_PULL for each
    /// living in it, over its distance - standing, and not alight.
    fn pulled_to(&self, x: f32, y: f32) -> Option<u16> {
        let side = self.within_works(x, y);
        (0..self.buildings.len())
            .filter_map(|i| {
                let b = self.buildings[i].as_ref().filter(|b| b.built && b.burning == 0 && self.within_works(b.door.0 as f32, b.door.1 as f32) == side)?;
                let weight = if garrisons(b.kind()) {
                    GARRISON_PULL
                } else if b.kind().is_home() && b.residents > 0 {
                    HOME_PULL * b.residents as f32
                } else {
                    return None;
                };
                Some((weight / (b.pose.x - x).hypot(b.pose.y - y).max(16.0), i as u16))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    /// The nearest building that will burn and is not burning yet.
    fn nearest_tinder(&self, x: f32, y: f32) -> u16 {
        // (One there is a way to from here before a nearer one beyond
        // water: `by_its_way`.)
        let way = |i: usize| self.fields.get(i).and_then(|f| f.as_ref()).is_some_and(|f| f.reaches(x, y));
        let side = self.within_works(x, y);
        (0..self.buildings.len())
            .filter_map(|i| {
                let b = self.buildings[i].as_ref().filter(|b| b.built && b.burning == 0 && burns(b.kind()) && self.within_works(b.door.0 as f32, b.door.1 as f32) == side)?;
                Some((!way(i), (b.pose.x - x).powi(2) + (b.pose.y - y).powi(2), i as u16))
            })
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map_or(NONE, |(_, _, i)| i)
    }

    /// May one of the dead not step here while it follows a way over the
    /// walking grid (`by_its_way`, `by_a_way_round`): into what stops the
    /// dead (`blocked`: a building, a gatehouse), or a cell shut to
    /// walking. (By the grid's cells as the living walk them, not pixel by
    /// pixel as `barred` asks: a cell at a stream's edge or a bridge's end
    /// is open though a pixel of it is water, and one of the dead held to
    /// the pixels stood there between its way and the field, 2026-11-24.)
    /// (Nor by what stands on a pixel of a cell that is open: a crate in a
    /// yard, a barrel by a door - the living walk through that cell, and
    /// one of the dead held to the pixel went to and fro there between its
    /// way and the straight line, a hound behind the hall for 2,000 ticks.
    /// A gatehouse still stops them, and a wall those that do not climb.)
    fn off_the_way(&self, kind: DeadKind, x: f32, y: f32) -> bool {
        let c = CELL as f32;
        // (A stream's cell is open, and a river's: the dead wade them.)
        if !self.world.inside(x as i32, y as i32) || !self.nav.dead_at((x / c).floor() as i32, (y / c).floor() as i32) {
            return true;
        }
        let m = self.world.cover[self.world.idx(x as usize, y as usize)];
        if m == M_GATE || matches!(kind, DeadKind::Giant | DeadKind::Hound | DeadKind::Bloated) && is_wall(m) {
            return true;
        }
        // (What it has come to burn does stop it: it stands beside it and
        // sets it alight. A hound burns nothing.)
        kind != DeadKind::Hound && self.walled(x, y) && self.building_by(x, y).and_then(|i| self.buildings[i as usize].as_ref()).is_some_and(|b| b.built && b.burning == 0 && burns(b.kind()))
    }

    /// A step toward building `aim` along its own field (`Game::fields`,
    /// the way the living walk to its door), as the dead come in along
    /// theirs: the field's ways smoothed on open ground, cell by cell near
    /// what is in the way. False where the field does not reach, at its
    /// goal, or with the next step barred to the dead.
    fn by_its_way(&self, s: &mut Skeleton, aim: u16) -> bool {
        let Some(f) = self.fields.get(aim as usize).and_then(|f| f.as_ref()) else { return false };
        let c = CELL as f32;
        let (cx, cy) = ((s.x / c).floor() as i32, (s.y / c).floor() as i32);
        let dir = f.dir_at(cx, cy);
        if dir == DIR_GOAL || dir == DIR_NONE {
            return false;
        }
        let pace = self.pace(s);
        // (The smoothed way only where it bends this cell's own, within
        // sixty degrees of it: where the field parts round a building the
        // cells about lead both ways, their sum straight at it or over to
        // the other side, and one of the dead went to and fro between two
        // cells there for good - a hound behind the hall, 2026-11-24.)
        let own = DIRS.get(dir as usize).map(|&(dx, dy)| (dx as f32, dy as f32, ((dx * dx + dy * dy) as f32).sqrt().max(1.0)));
        let bends = |ux: f32, uy: f32| own.is_some_and(|(dx, dy, l)| (ux * dx + uy * dy) / l > 0.5);
        if let Some((ux, uy)) = smooth_way(f, cx, cy).filter(|&(ux, uy)| bends(ux, uy)) {
            let (nx, ny) = (s.x + ux * pace, s.y + uy * pace);
            if !self.off_the_way(s.kind, nx, ny) && !self.off_the_way(s.kind, nx + ux * c, ny + uy * c) {
                s.look = (s.x + ux * 8.0, s.y + uy * 8.0);
                (s.x, s.y) = (nx, ny);
                return true;
            }
        }
        let (dx, dy) = DIRS[dir as usize];
        let (tx, ty) = ((cx + dx) as f32 * c + c / 2.0, (cy + dy) as f32 * c + c / 2.0);
        let d = (tx - s.x).hypot(ty - s.y).max(0.01);
        let (nx, ny) = (s.x + (tx - s.x) / d * pace, s.y + (ty - s.y) / d * pace);
        if self.off_the_way(s.kind, nx, ny) {
            return false;
        }
        s.look = (tx, ty);
        (s.x, s.y) = (nx, ny);
        true
    }

    /// A step toward the building one of the dead aims at along a way
    /// planned for it over the walking grid (`Nav::search`, as a soldier's
    /// way round is) to the building's door: for a house, which has no
    /// field of its own. Planned once for an aim, on the skeleton's turn,
    /// and kept in `Game::dead_ways`. False with no way planned or found,
    /// at its end, or with the next step barred to the dead.
    fn by_a_way_round(&mut self, s: &mut Skeleton) -> bool {
        let c = CELL as f32;
        if self.dead_ways.get(&s.id).is_none_or(|w| w.0 != s.aim) {
            if !(self.clock.tick + s.id as u64).is_multiple_of(20) {
                return false;
            }
            let Some(door) = self.buildings.get(s.aim as usize).and_then(|b| b.as_ref()).map(|b| b.door) else { return false };
            let n = self.nav.n as i32;
            let cell = |x: f32, y: f32| (((x / c).floor() as i32).clamp(0, n - 1), ((y / c).floor() as i32).clamp(0, n - 1));
            // (From the nearest open cell: it may stand at a wall's foot.)
            let (hx, hy) = cell(s.x, s.y);
            let here = (0..=2i32).flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)))).map(|(dx, dy)| (hx + dx, hy + dy)).find(|&(x, y)| self.nav.wade_at(x, y) > 0);
            let mut cells = Vec::new();
            let found = here.is_some_and(|h| self.nav.search(h, cell(door.0 as f32, door.1 as f32), DEAD_SEARCH_CELLS, &mut cells) == super::nav::Search::Found);
            // (The way's points last first, to take them off its end.)
            let way: Vec<(f32, f32)> = if found { cells.iter().rev().map(|&(x, y)| (x as f32 * c + c / 2.0, y as f32 * c + c / 2.0)).collect() } else { Vec::new() };
            self.dead_ways.insert(s.id, (s.aim, way));
        }
        let Some((aim, mut way)) = self.dead_ways.remove(&s.id) else { return false };
        while way.last().is_some_and(|&(x, y)| (x - s.x).hypot(y - s.y) < 1.5) {
            way.pop();
        }
        let step = way.last().copied().and_then(|(tx, ty)| {
            let d = (tx - s.x).hypot(ty - s.y).max(0.01);
            let pace = self.pace(s);
            let (nx, ny) = (s.x + (tx - s.x) / d * pace, s.y + (ty - s.y) / d * pace);
            (!self.off_the_way(s.kind, nx, ny)).then_some(((tx, ty), (nx, ny)))
        });
        // (Barred - a gatehouse on the way, a house gone up since - the
        // way is dropped: straight on from here, and a new one next aim.)
        if step.is_none() {
            way.clear();
        }
        self.dead_ways.insert(s.id, (aim, way));
        let Some((look, at)) = step else { return false };
        (s.look, s.x, s.y) = (look, at.0, at.1);
        true
    }

    /// A step toward `to`, back onto the way (`way_back`): barred even so,
    /// straight there, as onto a wade.
    fn step_back(&self, s: &mut Skeleton, to: (f32, f32)) {
        if !self.shamble(s, to) {
            let d = (to.0 - s.x).hypot(to.1 - s.y).max(0.01);
            let step = self.pace(s).min(d);
            (s.x, s.y) = (s.x + (to.0 - s.x) / d * step, s.y + (to.1 - s.y) / d * step);
        }
    }

    /// The middle of the nearest cell, within DEAD_WAY_BACK cells, that the
    /// dead's way to the town leads on from, if any: where one off it a
    /// step or two goes back to.
    fn way_back(&self, s: &Skeleton) -> Option<(f32, f32)> {
        let far = self.dead_far.as_ref()?;
        let c = CELL as f32;
        let (cx, cy) = ((s.x / c).floor() as i32, (s.y / c).floor() as i32);
        let r = DEAD_WAY_BACK;
        (-r..=r)
            .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| far.dir_at(cx + dx, cy + dy) != DIR_NONE)
            .min_by_key(|&(dx, dy)| dx * dx + dy * dy)
            .map(|(dx, dy)| ((cx + dx) as f32 * c + c / 2.0, (cy + dy) as f32 * c + c / 2.0))
    }

    /// A step straight toward `to` - or, with a wall in the way, along it.
    /// False if it cannot move at all.
    /// A giant's club comes down: on whom it swung at, if still within
    /// `reach`, else on the building beside it - one blow felling what is
    /// no work, no soldiers' building and not the hall (a play tester,
    /// 2026-11-29: "giants hamaering any building non army or town hall,
    /// will be insta destroyed"), a site too; those an eighth. Nothing
    /// there, it falls on nothing.
    fn giant_blow(&mut self, s: &Skeleton, reach: f32, wild: bool) {
        let at = match s.prey {
            Prey::Villager(id) => self.npcs.iter().find(|n| n.id == id && n.visible()).map(|n| (n.x, n.y)),
            Prey::Soldier(id) => self.soldiers.iter().find(|m| m.id == id && m.visible()).map(|m| (m.x, m.y)),
            Prey::Cart(_) | Prey::None => None,
        };
        if at.is_some_and(|(px, py)| (px - s.x).hypot(py - s.y) <= reach) {
            return self.strike(s.prey, s.kind, wild);
        }
        if let Some(b) = self.building_beside(s.x, s.y, true) {
            let stout = self.buildings[b as usize].as_ref().is_some_and(|b| b.kind().laid() || stout(b.kind()) || b.kind() == Kind::TownHall);
            self.batter(b, if stout { GIANT_BLOW } else { 1.0 });
        }
    }

    fn shamble(&self, s: &mut Skeleton, to: (f32, f32)) -> bool {
        let (dx, dy) = (to.0 - s.x, to.1 - s.y);
        let d = dx.hypot(dy).max(0.01);
        let pace = self.pace(s);
        let (sx, sy) = (dx / d * pace, dy / d * pace);
        let along = (pace * dx.signum(), pace * dy.signum());
        s.look = to;
        for (mx, my) in [(sx, sy), (along.0, 0.0), (0.0, along.1)] {
            if (mx != 0.0 || my != 0.0) && !self.barred(s.kind, s.x + mx, s.y + my) {
                (s.x, s.y) = (s.x + mx, s.y + my);
                return true;
            }
        }
        false
    }

    /// Is this pixel inside a building? (A wall the dead climb, a moat they
    /// wade, and a wall's trench they walk through; a gatehouse stops them,
    /// and they strike it.)
    fn walled(&self, x: f32, y: f32) -> bool {
        self.lay().walled(x, y)
    }

    /// Off the way, going straight: a building (or, for a giant, a wall), or
    /// water (but for a bridge, and a stream, which they wade) or a
    /// mountain.
    fn barred(&self, kind: DeadKind, x: f32, y: f32) -> bool {
        self.lay().barred(kind, x, y)
    }

    /// May one of the dead stand on this pixel of ground - not rock, nor
    /// water it does not wade (and no bridge over it)? For a scenario's map
    /// and count.
    pub fn dead_may_stand(&self, x: f32, y: f32) -> bool {
        self.world.inside(x as i32, y as i32) && {
            let i = self.world.idx(x as usize, y as usize);
            passable(self.world.ground[i]) || is_bridge(self.world.cover[i]) || self.lay().wades(x, y)
        }
    }

    /// The buildings listed by square again, if one has been put up or is
    /// gone since they last were (each tick while the dead are about).
    fn keep_built(&mut self) {
        let mark = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i, b))).fold(0xcbf2_9ce4_8422_2325u64, |h, (i, b)| (h ^ (i as u64) ^ (b.pose.x.to_bits() as u64) << 20 ^ (b.pose.y.to_bits() as u64).rotate_left(41)).wrapping_mul(0x100_0000_01B3));
        if self.built.mark == mark && !self.built.start.is_empty() {
            return;
        }
        let w = (self.world.size as f32 / BUILT_SQUARE).ceil() as usize;
        // (The squares a building's ground may reach into: a wall's section
        // by its own pixels, anything else by its reach - and two pixels
        // more, `building_at` looking a pixel round.)
        let squares: Vec<(u16, [usize; 4])> = self
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.as_ref().map(|b| (i, b)))
            .map(|(i, b)| {
                let (x0, y0, x1, y1) = match b.line.as_deref().filter(|p| !p.px.is_empty()) {
                    Some(p) => p.px.iter().fold((f32::MAX, f32::MAX, 0.0f32, 0.0f32), |(x0, y0, x1, y1), &(x, y, ..)| (x0.min(x as f32), y0.min(y as f32), x1.max(x as f32), y1.max(y as f32))),
                    None => {
                        let r = b.pose.reach_all() + 1.0;
                        (b.pose.x - r, b.pose.y - r, b.pose.x + r, b.pose.y + r)
                    }
                };
                let square = |v: f32| ((v / BUILT_SQUARE).floor().max(0.0) as usize).min(w - 1);
                (i as u16, [square(x0 - 2.0), square(y0 - 2.0), square(x1 + 2.0), square(y1 + 2.0)])
            })
            .collect();
        let mut start = vec![0u32; w * w + 1];
        for &(_, [x0, y0, x1, y1]) in &squares {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    start[y * w + x + 1] += 1;
                }
            }
        }
        for k in 0..w * w {
            start[k + 1] += start[k];
        }
        let mut at = start.clone();
        let mut items = vec![0u16; start[w * w] as usize];
        for &(i, [x0, y0, x1, y1]) in &squares {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    items[at[y * w + x] as usize] = i;
                    at[y * w + x] += 1;
                }
            }
        }
        self.built = Built { mark, w, start, items };
    }

    /// `Game::building_at` for the dead: the building at a pixel, looked
    /// for among those of its square, not all the town's (`keep_built`:
    /// each of the dead at a wall asks, every tick - with 3,000 of them
    /// and a wall of 80 sections that was three quarters of a tick).
    fn building_by(&self, x: f32, y: f32) -> Option<u16> {
        let w = self.built.w;
        if w == 0 || x < 0.0 || y < 0.0 {
            return self.building_at(x, y);
        }
        let k = ((y / BUILT_SQUARE) as usize).min(w - 1) * w + ((x / BUILT_SQUARE) as usize).min(w - 1);
        let hit = |b: &Building| match b.line.as_deref() {
            Some(p) => (-1..=1).any(|dy| (-1..=1).any(|dx| p.holds(x as i32 + dx, y as i32 + dy))),
            None => b.pose.contains(x, y, 1.0),
        };
        self.built.items[self.built.start[k] as usize..self.built.start[k + 1] as usize].iter().copied().find(|&i| self.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(hit))
    }

    /// The building, if any, within reach of one of the dead here: for a
    /// skeleton one that will burn and is not burning yet; for a giant one it
    /// can club down - a wall's section or a gatehouse with some of it
    /// standing, or anything that would burn - near or at the club's reach,
    /// all round.
    fn building_beside(&self, x: f32, y: f32, giant: bool) -> Option<u16> {
        const WAYS: [(f32, f32); 8] = [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7), (0.0, -1.0), (0.7, -0.7)];
        let (reaches, ways): (&[f32], &[(f32, f32)]) = if giant { (&[3.0, GIANT_REACH], &WAYS) } else { (&[STRIKE_REACH + 1.0], &[WAYS[0], WAYS[2], WAYS[4], WAYS[6]]) };
        let breaks = |b: &Building| match (giant, b.kind().laid() && !b.built) {
            // (A giant clubs a site down too, however little of it is up:
            // it stood stuck before one for good - the owner, 2026-12-16.)
            (true, _) => !matches!(b.kind(), Kind::Moat | Kind::Stakes) && (b.progress > 0 && (b.kind().laid() || tears(b)) || !b.built && !b.kind().laid()),
            // (A skeleton tears down a wall going up, and a gatehouse
            // standing; and tears at what stands finished - what will
            // burn, and the town hall - alight or not.)
            (false, true) => !matches!(b.kind(), Kind::Moat | Kind::Stakes) && b.progress > 0,
            (false, false) => b.kind() == Kind::Gate || tears(b),
        };
        // (A skeleton never gets at a tower: `skeleton_proof`.)
        ways.iter()
            .flat_map(|&(ux, uy)| reaches.iter().map(move |&r| (ux * r, uy * r)))
            .filter(|&(dx, dy)| self.world.inside((x + dx) as i32, (y + dy) as i32) && self.blocked(if giant { DeadKind::Giant } else { DeadKind::Skeleton }, x + dx, y + dy))
            .filter_map(|(dx, dy)| self.building_by(x + dx, y + dy))
            .find(|&b| self.buildings[b as usize].as_ref().is_some_and(breaks) && (giant || !self.skeleton_proof(b)))
    }

    /// Whom one of the dead goes for: the nearest soldier out in the open
    /// within `sight` (one up on a wall only for the dead climbing it) -
    /// and only with none, the nearest villager (the owner, 2026-11-29:
    /// they go for buildings and villagers "if no real threat to them are
    /// close"; till then the nearest of either).
    /// (`wild`: for one of a lair's - no newcomer on the way in; `safe`,
    /// for one out wandering, the safe circle's middle: none in it. The
    /// owner, 2026-12-05.)
    fn nearest_prey(&self, x: f32, y: f32, sight: f32, living: Option<&Living>, wild: bool, safe: Option<(f32, f32)>) -> Prey {
        let up_too = self.climbing(x, y);
        let fair = |px: f32, py: f32| safe.is_none_or(|s| (px - s.0).hypot(py - s.1) >= SAFE_START);
        // (The nearest; of two as near, the one that comes first in its
        // list - the same either way it is looked for.)
        let mut best = (Prey::None, sight * sight, usize::MAX);
        let near = |best: &mut (Prey, f32, usize), k: usize, px: f32, py: f32, prey: Prey| {
            let d = (px - x).powi(2) + (py - y).powi(2);
            if d < best.1 || d == best.1 && k < best.2 && best.0 != Prey::None {
                *best = (prey, d, k);
            }
        };
        match living {
            // (By square: those in the squares within sight.)
            Some(l) => {
                let reach = (sight / LIVING_SQUARE).ceil() as i32;
                for k in l.soldiers_by.round(x, y, reach) {
                    let (id, px, py, up) = l.soldiers[k as usize];
                    if (!up || up_too) && fair(px, py) {
                        near(&mut best, k as usize, px, py, Prey::Soldier(id));
                    }
                }
                if best.0 == Prey::None {
                    for k in l.villagers_by.round(x, y, reach) {
                        let (id, px, py, newcomer) = l.villagers[k as usize];
                        if fair(px, py) && !(wild && newcomer) {
                            near(&mut best, k as usize, px, py, Prey::Villager(id));
                        }
                    }
                }
            }
            None => {
                for (k, m) in self.soldiers.iter().filter(|m| m.visible()).enumerate().filter(|(_, m)| (m.up.is_none() || up_too) && fair(m.x, m.y)) {
                    near(&mut best, k, m.x, m.y, Prey::Soldier(m.id));
                }
                if best.0 == Prey::None {
                    for (k, n) in self.npcs.iter().filter(|n| n.visible()).enumerate().filter(|(_, n)| fair(n.x, n.y) && !(wild && n.newcomer())) {
                        near(&mut best, k, n.x, n.y, Prey::Villager(n.id));
                    }
                }
            }
        }
        best.0
    }

    /// Whom a crow at (x, y) goes for (the owner, 2026-11-27: crows
    /// gravitate to grouped soldiers, to feel fair - they fly into the
    /// bows): of the living out of doors within CROW_SIGHT (soldiers on a
    /// wall too) the nearest, a soldier as near as its distance over 1 +
    /// the soldiers about it (in the CROW_GROUP cells round its own); with
    /// no one in sight, a soldier of the biggest group on the map, the
    /// nearest of equals.
    pub fn crow_prey(&self, x: f32, y: f32) -> Prey {
        let cell = |x: f32, y: f32| ((x / CROW_GROUP).floor() as i32, (y / CROW_GROUP).floor() as i32);
        let out: Vec<&super::war::Soldier> = self.soldiers.iter().filter(|m| m.visible()).collect();
        let mut cells: std::collections::HashMap<(i32, i32), u32> = Default::default();
        for m in &out {
            *cells.entry(cell(m.x, m.y)).or_default() += 1;
        }
        let about = |m: &super::war::Soldier| {
            let (cx, cy) = cell(m.x, m.y);
            (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (cx + dx, cy + dy))).map(|c| cells.get(&c).copied().unwrap_or(0)).sum::<u32>() - 1
        };
        // (sqrt, not hypot: the same on every machine.)
        let far = |m: &super::war::Soldier| ((m.x - x).powi(2) + (m.y - y).powi(2)).sqrt();
        let mut best = (Prey::None, CROW_SIGHT);
        for n in self.npcs.iter().filter(|n| n.visible()) {
            let d = ((n.x - x).powi(2) + (n.y - y).powi(2)).sqrt();
            if d < best.1 {
                best = (Prey::Villager(n.id), d);
            }
        }
        for m in out.iter().filter(|m| far(m) < CROW_SIGHT) {
            let near = far(m) / (1 + about(m)) as f32;
            if near < best.1 {
                best = (Prey::Soldier(m.id), near);
            }
        }
        if best.0 != Prey::None {
            return best.0;
        }
        out.iter().max_by(|a, b| about(a).cmp(&about(b)).then(far(b).total_cmp(&far(a)))).map_or(Prey::None, |m| Prey::Soldier(m.id))
    }

    /// A blow: a villager falls to it, a soldier is wounded (by a giant
    /// GIANT_WOUNDS times) and falls to their toughness. A villager cut down
    /// rises as one of the dead (the bitten turn, `lay_bitten`) - not by a
    /// lair's (`wild`): the map's own bring no straggler into the safe circle.
    fn strike(&mut self, prey: Prey, kind: DeadKind, wild: bool) {
        let giant = kind == DeadKind::Giant;
        let at = match prey {
            Prey::Villager(id) => self.npcs.iter().find(|n| n.id == id).map(|n| (n.x, n.y)),
            Prey::Soldier(id) => self.soldiers.iter().find(|m| m.id == id).map(|m| (m.x, m.y)),
            Prey::Cart(_) | Prey::None => None,
        };
        if let Some((x, y)) = at {
            self.hear(if giant { Noise::Club } else { Noise::Blade }, x, y);
        }
        match prey {
            Prey::Villager(id) => {
                if let Some(n) = self.npcs.iter_mut().find(|n| n.id == id && n.state != State::Gone) {
                    n.state = State::Gone;
                    self.killed += 1;
                    let (x, y) = (n.x, n.y);
                    self.hear(Noise::Falls, x, y);
                    self.leave_remains(x, y, false);
                    if wild {
                        self.lay_out(x, y);
                    } else {
                        self.lay_bitten(x, y);
                    }
                    self.lose(super::remember::Loss::Killed, x, y);
                }
            }
            Prey::Soldier(id) => {
                let Some(k) = self.soldiers.iter().position(|m| m.id == id) else { return };
                // A trained soldier turns a blow aside one time in
                // 1 + 1 / drill: it takes 1 + drill as many to fell them
                // (the owner, 2026-11-27: up to 50% more defence).
                // (Shield to shield on HOLD, HOLD_GUARD more - not of a club.)
                let drill = self.soldiers[k].drill() + if self.soldiers[k].braced && !giant { HOLD_GUARD } else { 0.0 };
                if drill > 0.0 && self.rng.f32() < drill / (1.0 + drill) {
                    return;
                }
                // (A rider at the gallop is hard to land a blow on: GALLOP_GUARD.)
                if self.soldiers[k].gallop && !giant && self.rng.f32() < GALLOP_GUARD {
                    return;
                }
                // (Falling back, running: harder to hit - the owner, 2026-12-16.)
                let company = self.soldiers[k].company;
                if self.companies.iter().any(|c| c.id == company && c.marching && c.back == super::war::Back::Run) && self.rng.f32() < FALL_BACK_DODGE {
                    return;
                }
                self.soldiers[k].wounds = self.soldiers[k].wounds.saturating_add(if giant { GIANT_WOUNDS } else { 1 });
                self.soldiers[k].hurt = self.clock.tick + HURT_TICKS;
                let (company, tick) = (self.soldiers[k].company, self.clock.tick);
                if let Some(c) = self.companies.iter_mut().find(|c| c.id == company) {
                    c.struck = tick;
                }
                if self.soldiers[k].wounds >= self.soldiers[k].toughness() {
                    let m = self.soldiers.swap_remove(k);
                    self.hear(Noise::Falls, m.x, m.y);
                    self.discharge_fallen(&m);
                }
            }
            Prey::Cart(_) | Prey::None => {}
        }
    }

    /// Sets a building burning, if it can burn: everything but stone - the
    /// town hall and the armory - and what lies on the ground.
    pub(super) fn set_alight(&mut self, b: u16) {
        let Some(Some(bd)) = self.buildings.get_mut(b as usize) else { return };
        if bd.burning == 0 && bd.built && burns(bd.kind()) {
            bd.burning = 1;
            let (x, y) = (bd.pose.x, bd.pose.y);
            self.hear(Noise::Alight, x, y);
        }
    }

    /// Every BURN_STEP ticks, each fire burns on: more of the roof is
    /// charred, and after BURN_TICKS the building is gone.
    fn burn(&mut self) {
        let mut gone = Vec::new();
        for (i, b) in self.buildings.iter_mut().enumerate() {
            let Some(b) = b.as_mut().filter(|b| b.burning > 0) else { continue };
            b.burning += BURN_STEP as u32;
            let charred = b.burning as f32 / BURN_TICKS as f32;
            let world = &mut self.world;
            // (Not a gatehouse's passage: ash stands in the way as any
            // building does, and a gatehouse whose fire was put out stood
            // shut for good - the owner's, 2026-11-24, his raiders behind it
            // with the dead outside.)
            let mut char = |x: i32, y: i32| {
                let k = world.idx(x as usize, y as usize);
                if stands_up(world.cover[k]) && world.cover[k] != M_GATE && hash01(x as u32, y as u32, 0xF1) < charred {
                    world.cover[k] = M_ASH;
                }
            };
            match b.line.as_deref() {
                Some(p) => p.px.iter().for_each(|&(x, y, ..)| char(x as i32, y as i32)),
                None => b.pose.pixels(0.0, |x, y, _, _| char(x, y)),
            }
            if b.burning >= BURN_TICKS {
                gone.push(i);
            }
        }
        for i in gone {
            let Some(b) = self.buildings[i].as_mut() else { continue };
            // A gatehouse burnt out is a gap in its wall, raised again.
            if b.kind().laid() {
                (b.burning, b.progress) = (0, 0);
                self.breach(i as u16);
                self.burnt += 1;
                continue;
            }
            // (A wall's section by one of its own pixels; it leaves no shell.)
            let (pose, at, laid) = match b.line.as_deref() {
                Some(p) => (b.pose, p.px.first().map_or((b.pose.x, b.pose.y), |&(x, y, ..)| (x as f32 + 0.5, y as f32 + 0.5)), true),
                None => (b.pose, (b.pose.x, b.pose.y), false),
            };
            if self.bulldoze(at.0, at.1).is_ok() {
                self.burnt += 1;
                if !laid {
                    self.leave_ruin(pose);
                    // (Marked out again once the dead have gone: `settle`.)
                    self.rebuilds.push(pose);
                }
            }
        }
    }

    /// The dead in sight, for the top bar.
    pub fn the_dead(&self) -> usize {
        self.dead_seen().count()
    }

    /// The dead in sight in groups: those within DEAD_GROUP_REACH of one another,
    /// chained, are one - each group's middle and how many are in it, the
    /// biggest first (the top bar's skull clicked goes to each in turn,
    /// the owner, 2026-11-25).
    pub fn dead_groups(&self) -> Vec<((f32, f32), usize)> {
        let dead: Vec<&Skeleton> = self.dead_seen().collect();
        let n = dead.len();
        let mut group = vec![usize::MAX; n];
        let mut groups = Vec::new();
        for start in 0..n {
            if group[start] != usize::MAX {
                continue;
            }
            let g = groups.len();
            group[start] = g;
            let (mut stack, mut sum, mut count) = (vec![start], (0.0, 0.0), 0);
            while let Some(k) = stack.pop() {
                let s = dead[k];
                (sum.0, sum.1, count) = (sum.0 + s.x, sum.1 + s.y, count + 1);
                for j in 0..n {
                    let o = dead[j];
                    if group[j] == usize::MAX && (o.x - s.x).hypot(o.y - s.y) < DEAD_GROUP_REACH {
                        group[j] = g;
                        stack.push(j);
                    }
                }
            }
            groups.push(((sum.0 / count as f32, sum.1 / count as f32), count));
        }
        groups.sort_by(|a, b| b.1.cmp(&a.1));
        groups
    }
}

/// Everything burns but stone - the town hall, the armory and a stone
/// wall's sections (since 2026-11-23) - and what lies on the ground.
/// The garrisons that draw the dead (`pulled_to`): those with soldiers.
fn garrisons(kind: Kind) -> bool {
    matches!(kind, Kind::Garrison)
}

/// What the dead tear at with their hands, and a giant clubs (siege-plan.md,
/// B): a finished building that burns, and the town hall - while anything
/// of it stands.
fn tears(b: &Building) -> bool {
    b.built && b.progress > 0 && (burns(b.kind()) || b.kind() == Kind::TownHall || stone_tower(b.kind()))
}

/// The towers, of stone (the owner, 2026-11-30): nothing sets them alight,
/// but the dead tear at them and giants club them as they did when they
/// burned - as a gatehouse is battered.
fn stone_tower(kind: Kind) -> bool {
    matches!(kind, Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar)
}

/// The soldiers' buildings and the works that are no wall: four times as
/// long under a skeleton's hands as a house, and a giant's eight blows.
fn stout(kind: Kind) -> bool {
    matches!(kind, Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar | Kind::Garrison | Kind::Armory)
}

/// What the dead come to the town for (`tide`): a building that burns, the
/// town hall - not the works against them, which stand in their way, nor
/// the armory, which they cannot harm.
pub(super) fn prize(kind: Kind) -> bool {
    !kind.work() && (burns(kind) || kind == Kind::TownHall)
}

pub(super) fn burns(kind: Kind) -> bool {
    // (Nor a mass grave: a pit, with nothing standing for the dead to
    // come up beside - `building_beside` - so one sent to burn it stood at
    // it for good, thirteen days in the audit's valley game, 2026-11-24.)
    // (Nor a gatehouse, of stone like its wall, since 2026-11-25: the dead
    // batter it down. It burned like a cottage, and the roads led them to
    // it - the walled towns' way in, in two days.)
    // (Nor ramparts, which are of their wall as its own stairs are.)
    // (Nor the towers, of stone: `stone_tower`.)
    // (Nor a stack of goods on the ground, nothing standing: `Kind::Stack`.)
    !stone_tower(kind) && !matches!(kind, Kind::TownHall | Kind::Armory | Kind::StoneWall | Kind::Gate | Kind::Bridge | Kind::FirePit | Kind::Moat | Kind::Stakes | Kind::PowderMine | Kind::Rampart | Kind::Stack)
}

/// A place to hide from the dead in: a hub. (Not among the graves till the
/// graveyard went on 2026-12-02 - 2026-11-24: seven villagers "hid" in a
/// mass grave, one of the dead two pixels off, and starved there.)
fn shelters(kind: Kind) -> bool {
    kind.is_hub()
}

/// The dead by square, as a tick began (`Game::keep_dead_by`).
pub struct DeadBy {
    tick: u64,
    at: Vec<(f32, f32)>,
    squares: Squares,
}

const DEAD_BY_SQUARE: f32 = 64.0;
/// The furthest `dead_near` asks the squares for: further, it is as quick
/// to look over every one of them.
const DEAD_BY_REACH: f32 = 200.0;

/// Each of the dead's place in `Game::skeletons` by its id
/// (`Game::keep_musters`).
struct Places {
    sorted: bool,
    ids: Vec<u32>,
    by_id: std::collections::HashMap<u32, usize>,
}

impl Places {
    fn get(&self, id: u32) -> Option<usize> {
        if self.sorted { self.ids.binary_search(&id).ok() } else { self.by_id.get(&id).copied() }
    }
}

/// The buildings by squares of BUILT_SQUARE px (`Game::building_by`): for
/// each square, those whose ground may reach into it, lowest first. Made
/// anew when a building is put up or gone (`Game::keep_built`).
#[derive(Default)]
pub struct Built {
    mark: u64,
    w: usize,
    start: Vec<u32>,
    items: Vec<u16>,
}

const BUILT_SQUARE: f32 = 32.0;

/// The dead on the ground as they stood when the tick began, for the push
/// apart (`Game::spread`): each its id, place, whether it is a giant, and
/// how far it went the tick before - all of them by squares of
/// DEAD_SPREAD, and the giants among them by squares twice that, their
/// berth (`squares::Squares`; a map of lists till 2026-11-29, which with
/// thousands of them took half a raid's time).
struct Crowd {
    all: Vec<Crowded>,
    by_square: Squares,
    giants: Vec<Crowded>,
    giants_by_square: Squares,
}

type Crowded = (u32, f32, f32, bool, (f32, f32));

impl Crowd {
    fn of(dead: &[Skeleton]) -> Crowd {
        let all: Vec<Crowded> = dead.iter().filter(|s| !s.kind.flies()).map(|s| (s.id, s.x, s.y, s.giant(), s.step)).collect();
        let giants: Vec<Crowded> = all.iter().filter(|c| c.3).copied().collect();
        Crowd { by_square: Squares::of(DEAD_SPREAD, all.iter().map(|c| (c.1, c.2))), giants_by_square: Squares::of(2.0 * DEAD_SPREAD, giants.iter().map(|c| (c.1, c.2))), all, giants }
    }

    /// Those who may push one that stood at (x, y): the giants in the
    /// squares round it - and, for one that is no giant itself, the others
    /// in the squares round it. (A giant gives way to giants alone.)
    fn near(&self, x: f32, y: f32, giant: bool) -> impl Iterator<Item = &Crowded> {
        let small = (!giant).then(|| self.by_square.round(x, y, 1).map(|i| &self.all[i as usize]).filter(|c| !c.3));
        self.giants_by_square.round(x, y, 1).map(|i| &self.giants[i as usize]).chain(small.into_iter().flatten())
    }
}

/// The way the dead's field leads about cell (cx, cy), smoothed: the
/// ways of the cells within two of it added up, as a unit step. None
/// where any of them is shut, the goal or has no way (near a wall, a gate,
/// water, the town hall: there the field is followed cell by cell), or
/// where they cancel out.
fn smooth_way(field: &super::nav::Field, cx: i32, cy: i32) -> Option<(f32, f32)> {
    let (mut x, mut y) = (0.0f32, 0.0f32);
    for oy in -2..=2 {
        for ox in -2..=2 {
            let d = field.dir_at(cx + ox, cy + oy);
            if d == DIR_GOAL || d == DIR_NONE {
                return None;
            }
            let (dx, dy) = DIRS[d as usize];
            let l = ((dx * dx + dy * dy) as f32).sqrt();
            (x, y) = (x + dx as f32 / l, y + dy as f32 / l);
        }
    }
    let l = x.hypot(y);
    (l > 5.0).then(|| (x / l, y / l))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::building::Pose;
    use crate::sim::war::Arm;

    /// A 4,096 px map, its middle, and the half side of the town's wall
    /// (`walled`).
    const SIZE: usize = 4096;
    const MID: f32 = SIZE as f32 / 2.0;
    const HALF: f32 = 320.0;

    /// A bridge is walked by the dead, of wood or upgraded to stone (whose
    /// deck stands as a building's floor: the owner, 2026-12-06).
    #[test]
    fn the_dead_walk_a_stone_bridge() {
        let mut world = World::blank(512);
        for y in 0..512 {
            for x in 240..270 {
                world.ground[y * 512 + x] = G_WATER;
            }
        }
        let mut game = Game::with_world(world, 1);
        game.locks_off = true;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 150.5, y: 256.5, dx: 1.0, dy: 0.0 }).unwrap();
        let p = game.bridge_across((220.0, 256.5), (300.0, 256.5)).ok().expect("a bridge");
        let i = game.place_built(p).unwrap();
        assert!(!game.walled(p.x, 256.5), "the wooden deck");
        game.upgraded(i).unwrap();
        assert!(!game.walled(p.x, 256.5), "the stone deck");
    }

    /// Rock on a blank map, x and y in the ranges given.
    fn rock(world: &mut World, xs: std::ops::Range<f32>, ys: std::ops::Range<f32>) {
        for y in ys.start as usize..ys.end as usize {
            for x in xs.start as usize..xs.end as usize {
                world.ground[y * SIZE + x] = crate::world::G_MOUNTAIN;
            }
        }
    }

    /// The town hall in the middle of `world` in a square of stone wall
    /// 640 px a side, its tide made, and a raid of `dead` skeletons risen
    /// in the east; dawn.
    fn walled(world: World, dead: u32) -> Game {
        let mut game = Game::with_world(world, 1);
        (game.autonomy, game.locks_off) = (false, true);
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: MID + 0.5, y: MID + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
        game.debug.instant_build = true;
        let corners = [(MID - HALF, MID - HALF), (MID + HALF, MID - HALF), (MID + HALF, MID + HALF), (MID - HALF, MID + HALF)];
        for k in 0..4 {
            game.apply(crate::sim::Command::PlaceLine(Kind::StoneWall, corners[k], None, corners[(k + 1) % 4], false)).unwrap();
        }
        for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
            game.tick();
        }
        game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
        game.spawn_wave(RaidMix::of([dead, 0, 0, 0, 0, 0, 0]), crate::sim::debug::Side::East).unwrap();
        game.make_tide();
        game
    }

    /// The raid's spot (`Aim`) set at `spot` on its halt's line, as its
    /// dice would have it.
    fn aim_at(game: &mut Game, spot: (f32, f32)) {
        let (raid, part) = (game.musters[0].raid, game.musters[0].part);
        let width = Fold::of(&game.musters[0].slots).width;
        let n = game.skeletons.len() as f32;
        let from = (game.skeletons.iter().map(|s| s.x).sum::<f32>() / n, game.skeletons.iter().map(|s| s.y).sum::<f32>() / n);
        game.musters[0].aim = game.make_aim(raid, part, from, width, Some(spot)).map(Box::new);
        assert!(game.musters[0].aim.is_some(), "the spot");
    }

    /// A raid sent for a stretch of the town where its own way runs along
    /// the line it halts on, not in to it, still comes in to that line by
    /// its spot, gathers there and storms (`Game::keeps_rank`: the front at
    /// the spot faces straight in). Rock to the north-east from 250 px off
    /// the east wall, 120 risen in the east, south of it; their spot, of
    /// the line's cells south of the rock, that where the dead's way 70 px
    /// out runs furthest off straight in - by the rock, where the wide
    /// berth leads the way south along the line. It halts no later than
    /// RAID_MUSTER_TICKS after the first of it comes to its stretch (with
    /// the front there facing the dead's own way, along the line, all come
    /// up from the south stood as ahead of it: 4,145 ticks).
    #[test]
    fn a_raid_whose_way_leads_off_by_its_spot_still_gathers_there_and_storms() {
        let mut world = World::blank(SIZE);
        rock(&mut world, MID + HALF + 250.0..SIZE as f32, 0.0..MID - 250.0);
        let mut game = walled(world, 120);
        let c = CELL as f32;
        let t = game.tide.as_ref().unwrap();
        let f = &t.way;
        let mut worst: Option<(f32, (f32, f32))> = None;
        for cy in f.y0..f.y0 + f.h {
            for cx in f.x0..f.x0 + f.w {
                let (x, y) = ((cx as f32 + 0.5) * c, (cy as f32 + 0.5) * c);
                if y < MID - 250.0 || t.side(x, y) != super::tide::OUTSIDE || t.near_at(x, y).is_none_or(|d| (d - RAID_MUSTER).abs() > 2.0) || game.barred(DeadKind::Skeleton, x, y) {
                    continue;
                }
                let Some((ix, iy)) = game.inward(x, y) else { continue };
                let (ox, oy) = (x - ix * 70.0, y - iy * 70.0);
                let Some((jx, jy)) = game.inward(ox, oy).filter(|_| !game.barred(DeadKind::Skeleton, ox, oy) && game.way_at((ox / c) as i32, (oy / c) as i32) != DIR_NONE) else { continue };
                let own = game.heading((ox, oy));
                let off = own.0 * jx + own.1 * jy;
                if worst.is_none_or(|(most, _)| off < most) {
                    worst = Some((off, (x, y)));
                }
            }
        }
        let (off, spot) = worst.expect("the line's cells");
        println!("the spot ({:.0}, {:.0}): the way 70 px out {:.0} degrees off straight in", spot.0, spot.1, off.clamp(-1.0, 1.0).acos().to_degrees());
        assert!(off < 0.5, "a spot where the way leads off by more than sixty degrees: {off:.2}");
        aim_at(&mut game, spot);
        let at = game.musters[0].aim.as_ref().unwrap().at;
        // (When the first of it came to its stretch, and when the raid halted.)
        let (mut come, mut halted) = (None, None);
        let stormed = (0..20_000u64).any(|i| {
            game.tick();
            let m = &game.musters[0];
            let a = m.aim.as_ref().unwrap();
            if come.is_none() && game.skeletons.iter().any(|s| a.count(s.x, s.y).is_some() && !a.on_the_way(s.x, s.y)) {
                come = Some(i);
            }
            if halted.is_none() && m.halted.is_some() {
                halted = Some(i);
            }
            m.storm.is_some()
        });
        let near = game.skeletons.iter().filter(|s| (s.x - at.0).hypot(s.y - at.1) < 150.0).count();
        println!("come at {come:?}, halted at {halted:?}, stormed {stormed}; {near} of {} within 150 px of ({:.0}, {:.0})", game.skeletons.len(), at.0, at.1);
        let (come, halted) = (come.expect("come to its stretch"), halted.expect("halted"));
        assert!(halted - come <= RAID_MUSTER_TICKS, "halted {} ticks after the first came to its stretch", halted - come);
        assert!(stormed, "the horn blew");
        assert!(near * 2 >= game.skeletons.len(), "gathered at its spot: {near} of {}", game.skeletons.len());
    }

    /// One come to its raid's spot but not yet where it halts, its own way
    /// leading off and out of the spot's reach, steps straight in
    /// (`Game::aim_step`; the owner's save, 2026-12-02: each went its way
    /// out of reach and was brought back, a step each tick, and the raid
    /// stood 80 px short of the line for good, never halting). A ridge of
    /// rock 600 px long before the east wall, from 120 to 300 px off it -
    /// inside the halt's line - so the dead's way near the line leads out
    /// from its face, then round its ends; 44 risen in the east (as the
    /// owner's raid), their spot on the line before the ridge's middle.
    /// Set down by the spot where their own way leads off furthest from
    /// straight in - 12 px along it out of the spot's reach - and out of
    /// where any of them halts, the raid halts within RAID_MUSTER_TICKS,
    /// and storms (29 ticks; without the step in, none of it halted in
    /// 1,500).
    #[test]
    fn a_raid_set_down_by_its_spot_where_its_way_leads_off_comes_in_to_the_line() {
        let mut world = World::blank(SIZE);
        rock(&mut world, MID + HALF + 120.0..MID + HALF + 300.0, MID - 300.0..MID + 300.0);
        let mut game = walled(world, 44);
        let t = game.tide.as_ref().unwrap();
        let line = (0..400).map(|dx| MID + HALF + dx as f32 + 0.5).find(|&x| t.near_at(x, MID + 0.5).is_some_and(|d| d >= RAID_MUSTER)).expect("the halt's line");
        aim_at(&mut game, (line, MID + 0.5));
        let a = game.musters[0].aim.as_ref().unwrap();
        let t = game.tide.as_ref().unwrap();
        let deepest = game.musters[0].slots.iter().map(|s| s.2).fold(0.0f32, f32::max);
        let reach = a.near as i32 + 8;
        let mut worst: Option<(f32, (f32, f32))> = None;
        for dy in (-reach..=reach).step_by(4) {
            for dx in (-reach..=reach).step_by(4) {
                let (x, y) = (a.at.0 + dx as f32, a.at.1 + dy as f32);
                if a.count(x, y).is_none() || a.on_the_way(x, y) || t.near_at(x, y).is_none_or(|d| d < RAID_MUSTER + deepest + 20.0) || game.barred(DeadKind::Skeleton, x, y) {
                    continue;
                }
                let (Some((ix, iy)), own) = (game.inward(x, y), game.heading((x, y))) else { continue };
                let off = own.0 * ix + own.1 * iy;
                if a.on_the_way(x + own.0 * 12.0, y + own.1 * 12.0) && worst.is_none_or(|(most, _)| off < most) {
                    worst = Some((off, (x, y)));
                }
            }
        }
        let (off, (x, y)) = worst.expect("a place by the spot whose way leads out of its reach");
        println!("spot ({:.0}, {:.0}); set down at ({x:.0}, {y:.0}), {:.0} px out from the line: the way there {:.0} degrees off straight in", a.at.0, a.at.1, t.near_at(x, y).unwrap() - RAID_MUSTER, off.clamp(-1.0, 1.0).acos().to_degrees());
        assert!(off < 0.5, "the way leads off by more than sixty degrees: {off:.2}");
        for (i, s) in game.skeletons.iter_mut().enumerate() {
            (s.x, s.y) = (x + (i % 7) as f32 * 2.0 - 6.0, y + (i / 7) as f32 * 2.0 - 6.0);
        }
        let halted = (0..RAID_MUSTER_TICKS).find(|_| {
            game.tick();
            game.musters[0].halted.is_some()
        });
        let stormed = halted.is_some()
            && (0..20_000).any(|_| {
                game.tick();
                game.musters.first().is_some_and(|m| m.storm.is_some())
            });
        println!("halted after {halted:?} ticks, stormed {stormed}");
        assert!(halted.is_some(), "halted within {RAID_MUSTER_TICKS} ticks");
        assert!(stormed, "the horn blew");
    }

    /// The town hall under blows (siege-plan.md, B; the play tester,
    /// 2026-11-29: "town hall should take minimum of 30s to fall, if
    /// defending npc army are close then 60s to fall"): struck as hard as
    /// can be every tick it stands HALL_FALL_TICKS from the first blow,
    /// and HALL_HELD_TICKS with a soldier within HALL_GUARD of it - one
    /// further off does not hold it.
    #[test]
    fn the_hall_holds_twice_as_long_with_a_soldier_by_it() {
        let stands = |soldier: Option<f32>| {
            let mut game = Game::with_world(World::blank(512), 3);
            (game.autonomy, game.locks_off) = (false, true);
            let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 256.5, dx: 0.0, dy: 1.0 }).unwrap();
            if let Some(off) = soldier {
                game.soldiers.push(crate::sim::war::Soldier::fresh(1, 256.5 + off, 256.5, NONE, Arm::Sword, 0));
            }
            (0..10_000u64).find(|_| {
                game.clock.tick += 1;
                game.batter(hall, 1.0);
                game.over.is_some()
            }).expect("the hall fell")
        };
        let (alone, held, far) = (stands(None), stands(Some(HALL_GUARD - 8.0)), stands(Some(HALL_GUARD + 40.0)));
        assert!(alone.abs_diff(HALL_FALL_TICKS as u64) <= 2, "alone: {alone} ticks");
        assert!(held.abs_diff(HALL_HELD_TICKS as u64) <= 2, "a soldier by it: {held} ticks");
        assert_eq!(far, alone, "a soldier further off holds nothing");
    }

    /// What the dead find by square is what a look over the whole town
    /// finds (2026-11-29, `dokumentation/horde-plan.md`, phase 5): the
    /// building at a pixel (`building_by` against `building_at`), whether
    /// any of the dead is near a place (`dead_near` with and without
    /// `keep_dead_by`), and whom one of them goes for (`nearest_prey` with
    /// and without `Living`) - over a town with a wall, houses, villagers
    /// and soldiers, and a few hundred of the dead about it.
    #[test]
    fn what_is_found_by_square_is_what_a_whole_look_finds() {
        let mut game = Game::with_world(World::blank(1024), 9);
        (game.autonomy, game.locks_off) = (false, true);
        let at = |kind: Kind, x: f32, y: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        game.place_built(at(Kind::TownHall, 512.5, 512.5)).unwrap();
        for k in 0..6 {
            game.place_built(at(Kind::House, 400.5 + 40.0 * k as f32, 600.5)).unwrap();
        }
        (game.debug.instant_build, game.debug.instant_garrison) = (true, true);
        game.apply(Command::PlaceLine(Kind::StoneWall, (300.0, 380.0), None, (720.0, 420.0), false)).unwrap();
        let g = game.place_built(at(Kind::Garrison, 620.5, 560.5)).unwrap();
        game.apply(Command::Hire(g, 20, Arm::Sword)).unwrap();
        let company = game.companies.last().unwrap().id;
        game.apply(Command::Move(company, (512.0, 440.0))).unwrap();
        for _ in 0..600 {
            game.tick();
        }
        let pick = |i: u32, salt: u32| crate::rng::hash2(i, salt, 0x77) % 1000;
        // The building at a pixel.
        game.keep_built();
        for i in 0..4_000 {
            let (x, y) = (200.0 + pick(i, 1) as f32 * 0.6, 300.0 + pick(i, 2) as f32 * 0.4);
            assert_eq!(game.building_by(x, y), game.building_at(x, y), "the building at ({x}, {y})");
        }
        // The dead near a place.
        for i in 0..300 {
            game.skeletons.push(Skeleton::new(i, 250.0 + pick(i, 3) as f32 * 0.5, 250.0 + pick(i, 4) as f32 * 0.5, DeadKind::Skeleton));
        }
        game.keep_dead_by();
        assert!(game.dead_by.is_some(), "the dead by square");
        let by_square: Vec<bool> = (0..2_000).map(|i| game.dead_near(200.0 + pick(i, 5) as f32 * 0.6, 200.0 + pick(i, 6) as f32 * 0.6, 8.0 + (i % 7) as f32 * 30.0)).collect();
        game.dead_by = None;
        let by_all: Vec<bool> = (0..2_000).map(|i| game.dead_near(200.0 + pick(i, 5) as f32 * 0.6, 200.0 + pick(i, 6) as f32 * 0.6, 8.0 + (i % 7) as f32 * 30.0)).collect();
        assert_eq!(by_square, by_all);
        assert!(by_all.iter().any(|&b| b) && by_all.iter().any(|&b| !b), "some near, some not");
        // Whom one of the dead goes for.
        let living = Living::of(&game);
        let mut found = [0; 3];
        for i in 0..4_000 {
            let (x, y) = (350.0 + pick(i, 7) as f32 * 0.35, 380.0 + pick(i, 8) as f32 * 0.3);
            for sight in [SKELETON_SIGHT, HOUND_SIGHT] {
                let safe = Some((400.0, 400.0));
                let wild = game.nearest_prey(x, y, sight, Some(&living), true, safe);
                assert_eq!(wild, game.nearest_prey(x, y, sight, None, true, safe), "one of a lair's, from ({x}, {y}), sight {sight}");
                let prey = game.nearest_prey(x, y, sight, Some(&living), false, None);
                assert_eq!(prey, game.nearest_prey(x, y, sight, None, false, None), "from ({x}, {y}), sight {sight}");
                found[match prey {
                    Prey::Soldier(_) => 0,
                    Prey::Villager(_) => 1,
                    _ => 2,
                }] += 1;
            }
        }
        assert!(found.iter().all(|&n| n > 0), "soldiers, villagers and no one found: {found:?}");
    }
}
