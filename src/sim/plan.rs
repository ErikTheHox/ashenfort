//! The town plan: how much of each good the town aims to hold, and how many
//! of each industry's places that wants filled. A soft target: around it the
//! places wanted fall away smoothly rather than all at once, and one worker
//! stays on until the town has twice as much. The player sets each group's
//! share of the plan; when there are fewer free hands than places wanted,
//! they are shared out by those shares (dokumentation/town-plan-plan.md).

use super::building::Kind;
use super::npc::Cargo;
use super::*;
use crate::rng::smoothstep;

/// The groups of goods the town plans for; `PLAN_PER_HEAD`, `PLAN_FLOOR`
/// and `Game::plan` are in this order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Food,
    Wood,
    Stone,
    Metal,
    War,
}
pub const GROUPS: usize = 5;
pub const GROUP_LIST: [Group; GROUPS] = [Group::Food, Group::Wood, Group::Stone, Group::Metal, Group::War];
pub const GROUP_NAMES: [&str; GROUPS] = ["FOOD", "WOOD", "STONE", "METAL", "WAR"];

/// Every group an even share.
pub const EVEN: [u8; GROUPS] = [20; GROUPS];

/// The GROWTH plan: more wood and stone, little war. A new game starts on
/// it (the owner, 2026-11-26; before, `EVEN`).
pub const GROWTH: [u8; GROUPS] = [25, 30, 25, 15, 5];

/// Ready-made plans: shares for food, wood, stone, metal and war.
pub const PRESETS: [(&str, [u8; GROUPS]); 3] = [("PEACE", [30, 25, 20, 15, 10]), ("GROWTH", GROWTH), ("AT WAR", [20, 15, 10, 20, 35])];

/// The group a kind of workplace works for, if the plan steers it.
pub fn group_of(kind: Kind) -> Option<Group> {
    match kind {
        Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright | Kind::Leatherworker => Some(Group::War),
        k => aim(k).map(Aim::group),
    }
}

/// The plan's shares with one group's set to `to`: the others take what is
/// left in proportion to their shares (evenly, if they had none), so the
/// whole stays 100.
pub fn reshare(shares: [u8; GROUPS], group: usize, to: u8) -> [u8; GROUPS] {
    let to = to.min(100);
    let left = 100 - to as u32;
    let others: u32 = (0..GROUPS).filter(|&g| g != group).map(|g| shares[g] as u32).sum();
    let mut out = [0u8; GROUPS];
    out[group] = to;
    let mut given = 0;
    for g in (0..GROUPS).filter(|&g| g != group) {
        let share = if others == 0 { left / (GROUPS as u32 - 1) } else { left * shares[g] as u32 / others };
        out[g] = share as u8;
        given += share;
    }
    // What rounding left over, to the others in turn, the largest first.
    let mut order: Vec<usize> = (0..GROUPS).filter(|&g| g != group).collect();
    order.sort_by_key(|&g| (std::cmp::Reverse(shares[g]), g));
    for &g in order.iter().cycle().take((left - given) as usize) {
        out[g] += 1;
    }
    out
}

/// Shares `hands` out among the groups' `wanted` places by their shares of
/// the plan: if there are enough for all, each gets what it wants; else each
/// gets up to its share, and what a group cannot use goes to the others by
/// theirs (water-filling).
pub fn share_out(wanted: [u32; GROUPS], shares: [u8; GROUPS], hands: u32) -> [u32; GROUPS] {
    if wanted.iter().sum::<u32>() <= hands {
        return wanted;
    }
    let mut got = [0u32; GROUPS];
    let mut left = hands;
    loop {
        let open: Vec<usize> = (0..GROUPS).filter(|&g| got[g] < wanted[g] && shares[g] > 0).collect();
        let weight: u32 = open.iter().map(|&g| shares[g] as u32).sum();
        if open.is_empty() || left == 0 || weight == 0 {
            return got;
        }
        let mut given = 0;
        for &g in &open {
            let give = (left * shares[g] as u32 / weight).min(wanted[g] - got[g]);
            got[g] += give;
            given += give;
        }
        if given == 0 {
            // Less left than one to each: one at a time, the largest share first.
            let g = *open.iter().max_by_key(|&&g| (shares[g], std::cmp::Reverse(g))).unwrap();
            got[g] += 1;
            given = 1;
        }
        left -= given;
    }
}

/// How a group stands, for the town plan's forecast: what the town holds
/// and aims to hold, how that changed yesterday, the places its industries
/// want filled, how many of those the free hands would fill, and how many
/// work there now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outlook {
    pub holds: u32,
    pub target: u32,
    pub change: i32,
    pub wanted: u32,
    pub got: u32,
    pub working: u32,
}

/// What an industry is planned by: the town's food, or one good.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aim {
    Food,
    Good(Cargo),
}

/// Every aim, in a fixed order.
pub const AIMS: [Aim; 6] = [Aim::Food, Aim::Good(Cargo::Wood), Aim::Good(Cargo::Stone), Aim::Good(Cargo::Coal), Aim::Good(Cargo::IronOre), Aim::Good(Cargo::Iron)];

impl Aim {
    pub fn group(self) -> Group {
        match self {
            Aim::Food => Group::Food,
            Aim::Good(Cargo::Wood) => Group::Wood,
            Aim::Good(Cargo::Stone) => Group::Stone,
            Aim::Good(_) => Group::Metal,
        }
    }
}

/// The aim an industry is planned by; None for one that makes what it is
/// asked for (tools, barrels, arms) or works by the seasons (farms).
pub fn aim(kind: Kind) -> Option<Aim> {
    match kind {
        Kind::Woodcutter => Some(Aim::Good(Cargo::Wood)),
        Kind::Forager | Kind::Hunter | Kind::Dock => Some(Aim::Food),
        Kind::Mine => Some(Aim::Good(Cargo::Stone)),
        Kind::CoalMine => Some(Aim::Good(Cargo::Coal)),
        Kind::IronMine => Some(Aim::Good(Cargo::IronOre)),
        Kind::Smelter => Some(Aim::Good(Cargo::Iron)),
        _ => None,
    }
}

/// What an industry of the food aim brings in (`npc::output_of` has none
/// of them): what the player's minimum target of it goes by.
pub fn food_of(kind: Kind) -> Option<Cargo> {
    match kind {
        Kind::Forager => Some(Cargo::Food),
        Kind::Hunter => Some(Cargo::Meat),
        Kind::Dock => Some(Cargo::Fish),
        _ => None,
    }
}

/// The group of a planned industry by its place in `plan_demand`'s lists.
fn industry_group(k: usize) -> Group {
    AIMS.get(k).map_or(Group::War, |a| a.group())
}

/// The share of an industry's places wanted with `have` against `target`:
/// all at TARGET_SPREAD below the target, half at it, none at TARGET_SPREAD
/// above (a smoothstep: plain arithmetic, the same on every machine).
pub fn want(have: u32, target: u32) -> f32 {
    if target == 0 {
        return 0.0;
    }
    1.0 - smoothstep(1.0 - TARGET_SPREAD, 1.0 + TARGET_SPREAD, have as f32 / target as f32)
}

impl Game {
    /// How much the town holds of what an aim counts.
    pub fn holds(&self, aim: Aim) -> u32 {
        match aim {
            Aim::Food => self.edible(),
            Aim::Good(cargo) => self.stock(cargo),
        }
    }

    /// What the town aims to hold: so much per villager (times its group's
    /// focus), never less than the group's floor, and - for a good - never
    /// more than the stores have room for.
    pub fn target(&self, aim: Aim) -> u32 {
        let g = aim.group() as usize;
        let per_head = if aim == Aim::Food { (self.lean_days() + 6) as f32 } else { PLAN_PER_HEAD[g] };
        let k = AIMS.iter().position(|&a| a == aim).unwrap_or(0);
        let wanted = ((per_head * self.focus(aim.group()) * self.pop as f32) as u32).max(PLAN_FLOOR[g]) + self.plan_extra[k];
        match aim {
            Aim::Food => wanted,
            Aim::Good(cargo) => wanted.min(self.rooms[cargo as usize]),
        }
    }

    /// How much a group's targets are multiplied by: its share of the plan
    /// against an even share, within PLAN_FOCUS.
    pub fn focus(&self, group: Group) -> f32 {
        (self.plan[group as usize] as f32 * GROUPS as f32 / 100.0).clamp(PLAN_FOCUS.0, PLAN_FOCUS.1)
    }

    /// Is there anything for an industry of this aim to do: while the town
    /// holds less than TARGET_KEEP times its target - or, of a good, less
    /// than the player's minimum target (`Game::min_target`) - and the
    /// stores have room for more (`full`).
    pub fn short_of(&self, aim: Aim) -> bool {
        let under = matches!(aim, Aim::Good(c) if self.under_target(c));
        ((self.holds(aim) as f32) < self.target(aim) as f32 * TARGET_KEEP || under) && !self.full(aim)
    }

    /// Is there as much of a good as the stores have room for, counting what
    /// waits where it was made and what is carried (`count`, as `has_work`
    /// asks): nothing for its industry to do, and none of its places wanted.
    /// (Till 2026-11-26 the plan went by the stores alone: a forester kept a
    /// worker standing idle for days, 1,100 wood waiting at the foresters'
    /// and the stores half full - on the Growth plan a game starts on.)
    fn full(&self, aim: Aim) -> bool {
        match aim {
            Aim::Food => false,
            Aim::Good(cargo) => self.count(cargo) >= self.rooms[cargo as usize],
        }
    }


    /// Each logistics center wants its own haulers (`Building::hauler_places`:
    /// LOGISTICS_STAFF, twice that upgraded), and temps from the
    /// jobless: all centers together as many as half of those without work
    /// (the temps counted in, so that taking them on does not shrink the
    /// half), at most LOGISTICS_TEMPS a center, the first built first.
    pub(super) fn plan_logistics(&mut self) {
        let day = self.clock.day();
        let free = self.npcs.iter().filter(|n| !n.guest && n.adult(day) && !n.on_the_way() && (n.job == NONE || n.temp)).count() as u32;
        let mut half = free / 2;
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.kind() == Kind::Logistics) {
            let t = half.min(LOGISTICS_TEMPS as u32);
            half -= t;
            b.wanted = b.hauler_places() + t as u8;
        }
    }

    /// Sets how many of its places each workplace wants filled (`Building::
    /// wanted`). A planned industry's places wanted are shared among its
    /// buildings - one kept while there is anything for it to do at all.
    /// Any other workplace wants all its places, and none once it has had
    /// nothing to do for a whole day. Farms, kilns and drain mills keep their
    /// own rules (`places`); the hall's watch, stalls and haulers are not
    /// planned.
    pub(super) fn plan_places(&mut self) {
        let tick = self.clock.tick;
        self.plan_extra = self.war_inputs();
        // Any other workplace: all its places while it has work, none once it
        // has had nothing to do for a whole day.
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(|b| b.built && b.kind().jobs() > 0 && aim(b.kind()).is_none()) else { continue };
            if matches!(b.kind(), Kind::Farm | Kind::CharcoalBurner | Kind::Market | Kind::Logistics | Kind::Mason | Kind::TownHall) {
                continue;
            }
            let busy = self.work_wanted(i as u16);
            let b = self.buildings[i].as_mut().unwrap();
            if busy {
                b.idle_from = u64::MAX;
                b.wanted = u8::MAX;
            } else {
                b.idle_from = b.idle_from.min(tick);
                b.wanted = if tick - b.idle_from >= DAY_TICKS as u64 { 0 } else { u8::MAX };
            }
        }
        let (lists, wanted, demand) = self.plan_demand();
        // In war the war workshops' places are filled first, the rest shared
        // by the plan (the owner, 2026-11-21: soldiers before civil things,
        // in war all the more - five arrowsmiths stood empty for days while
        // the bowmen's quivers ran dry).
        let hands = self.free_hands();
        let war = Group::War as usize;
        let got = if self.at_war() {
            let first = demand[war].min(hands);
            let mut rest = demand;
            rest[war] = 0;
            let mut got = share_out(rest, self.plan, hands - first);
            got[war] = first;
            got
        } else {
            share_out(demand, self.plan, hands)
        };
        // Each industry's places scaled to what its group gets, shared among
        // its buildings in proportion to their places, the rest to the first.
        for (k, list) in lists.iter().enumerate() {
            let g = industry_group(k) as usize;
            let mut left = if demand[g] == 0 { 0 } else { (wanted[k] * got[g]).div_ceil(demand[g]).min(wanted[k]) };
            let places: u32 = list.iter().map(|&i| self.jobs_at(i)).sum();
            let share = left;
            for &i in list {
                let jobs = self.jobs_at(i);
                let w = if places == 0 { 0 } else { share * jobs / places };
                self.buildings[i].as_mut().unwrap().wanted = w as u8;
                left -= w;
            }
            for &i in list {
                let jobs = self.jobs_at(i);
                let b = self.buildings[i].as_mut().unwrap();
                let more = left.min(jobs - b.wanted as u32);
                b.wanted += more as u8;
                left -= more;
            }
        }
        // A forester's hut planting its felled ground keeps its foresters at
        // it, wood wanted or not, till it is all planted.
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.kind() == Kind::Woodcutter && b.planting && !b.trail.is_empty()) {
            b.wanted = b.jobs();
        }
        // So does a stone quarry with its upgrade short of stone, stone wanted
        // or not, till the upgrade has it (`Building::stone_for_upgrade`).
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built && b.stone_for_upgrade().is_some()) {
            b.wanted = b.jobs();
        }
        // A workplace the player put first wants all its places; so does one
        // with work, what it makes under the player's minimum target.
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(|b| b.built) else { continue };
            let under = food_of(b.kind()).or_else(|| super::npc::output_of(b)).is_some_and(|c| self.under_target(c));
            if b.first || (under && self.work_wanted(i as u16)) {
                self.buildings[i].as_mut().unwrap().wanted = u8::MAX;
            }
        }
        // So does one with an order of the player's it can make (owner,
        // 2026-11-21: a smith's order is made though the garrisons want
        // nothing).
        for i in 0..self.buildings.len() {
            if self.buildings[i].as_ref().is_some_and(|b| b.built && b.orders != [0; 4] && self.ordered_next(b).is_some()) {
                self.buildings[i].as_mut().unwrap().wanted = u8::MAX;
            }
        }
    }

    /// The planned industries' workplaces (each of `AIMS`, and last the war
    /// workshops not idle a whole day), the places each industry wants, and
    /// each group's total.
    fn plan_demand(&self) -> (Vec<Vec<usize>>, Vec<u32>, [u32; GROUPS]) {
        let tick = self.clock.tick;
        let mut lists = vec![Vec::new(); AIMS.len() + 1];
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built) else { continue };
            if let Some(k) = aim(b.kind()).and_then(|a| AIMS.iter().position(|&x| x == a)) {
                lists[k].push(i);
            } else if group_of(b.kind()) == Some(Group::War) && (b.idle_from == u64::MAX || tick - b.idle_from < DAY_TICKS as u64) {
                lists[AIMS.len()].push(i);
            }
        }
        let mut wanted = vec![0u32; AIMS.len() + 1];
        for (k, list) in lists.iter().enumerate() {
            let places: u32 = list.iter().map(|&i| self.jobs_at(i)).sum();
            wanted[k] = match AIMS.get(k) {
                Some(&planned) if places > 0 && !self.full(planned) => {
                    let w = (want(self.holds(planned), self.target(planned)) * places as f32).round() as u32;
                    if self.short_of(planned) { w.max(1) } else { w }
                }
                Some(_) => 0,
                _ => places,
            };
        }
        let mut demand = [0u32; GROUPS];
        for (k, &w) in wanted.iter().enumerate() {
            demand[industry_group(k) as usize] += w;
        }
        (lists, wanted, demand)
    }

    fn jobs_at(&self, i: usize) -> u32 {
        self.buildings[i].as_ref().map_or(0, |b| b.jobs() as u32)
    }

    /// What the arms the garrisons still want would take, for each planned
    /// good (`AIMS`): their wood, iron and coal - and the ore and coal to
    /// smelt that iron.
    fn war_inputs(&self) -> [u32; AIMS.len()] {
        let (mut wood, mut iron, mut coal) = (0, 0, 0);
        for smith in [Kind::Weaponsmith, Kind::Arrowsmith, Kind::Woodwright] {
            for (c, want) in self.arm_wants(smith) {
                let short = want.saturating_sub(self.arm_held(c));
                let (w, i, k) = match c {
                    Cargo::Arrows | Cargo::Bolts => (1, 1, 0),
                    Cargo::Shields => (2, 1, 0),
                    Cargo::Bows => (2, 0, 0),
                    Cargo::Mail | Cargo::Swords => (0, 2, 1),
                    Cargo::HorseArmour => (0, HORSE_ARMOUR_IRON, HORSE_ARMOUR_COAL),
                    Cargo::WoodArrows | Cargo::WoodSpears => (1, 0, 0),
                    Cargo::WoodShields => (2, 0, 0),
                    _ => (0, 0, 0),
                };
                (wood, iron, coal) = (wood + short * w, iron + short * i, coal + short * k);
            }
        }
        let at = |good: Cargo| AIMS.iter().position(|&a| a == Aim::Good(good)).unwrap();
        let mut extra = [0; AIMS.len()];
        extra[at(Cargo::Wood)] = wood;
        extra[at(Cargo::Iron)] = iron;
        // (An ingot takes a unit of ore and one of coal.)
        extra[at(Cargo::IronOre)] = iron;
        extra[at(Cargo::Coal)] = coal + iron;
        extra
    }

    /// How much the stores hold of an arm: arrows counted together, of
    /// whichever kind.
    pub fn arm_held(&self, c: Cargo) -> u32 {
        // (By the count: what is on a smith's shelf or in a hauler's hands
        // is held too - by the stores alone a smith made one past its
        // floor while the last was still on its shelf, 2026-11-25.)
        if Cargo::QUIVER.contains(&c) { self.count(Cargo::Arrows) + self.count(Cargo::WoodArrows) } else { self.count(c) }
    }

    /// The kinds of workplace the town plan would have the villagers found
    /// another of: an industry whose town holds under half its aim, with
    /// every place in its makers filled and none still a site - for food a
    /// hunter's lodge or a forager's hut (docks, a quarter as much through the ice, are not counted);
    /// for coal a mine, else a charcoal burner (a burning kiln lets its
    /// burner go, so only the mines count); for war the smith whose goods
    /// are short.
    pub fn plan_short(&self) -> Vec<Kind> {
        let full = |kinds: &[Kind]| {
            let mut any = false;
            for b in self.buildings.iter().flatten().filter(|b| kinds.contains(&b.kind())) {
                if !b.built || b.workers < b.jobs() {
                    return false;
                }
                any = true;
            }
            any
        };
        // Every one of them with work to do: something to work on, and
        // something wanted of it (`has_work`).
        let busy = |kinds: &[Kind]| self.buildings.iter().enumerate().filter(|(_, b)| b.as_ref().is_some_and(|b| kinds.contains(&b.kind()))).all(|(i, _)| self.work_wanted(i as u16));
        let mut out = Vec::new();
        for planned in AIMS {
            let (makers, found): (&[Kind], &[Kind]) = match planned {
                Aim::Food => (&[Kind::Hunter, Kind::Forager], &[Kind::Hunter, Kind::Forager]),
                Aim::Good(Cargo::Wood) => (&[Kind::Woodcutter], &[Kind::Woodcutter]),
                Aim::Good(Cargo::Stone) => (&[Kind::Mine], &[Kind::Mine]),
                Aim::Good(Cargo::Coal) => (&[Kind::CoalMine], &[Kind::CoalMine, Kind::CharcoalBurner]),
                Aim::Good(Cargo::IronOre) => (&[Kind::IronMine], &[Kind::IronMine]),
                Aim::Good(_) => (&[Kind::Smelter], &[Kind::Smelter]),
            };
            // (A smelter only while every one that stands has ore to smelt
            // and the stores hold a day's ore for another: with the ore
            // short it would only stand by, as four did on a map with none
            // to spare - and seven where a lump at the mine was ore enough,
            // 2026-11-23.)
            let ore = (Kind::Smelter.jobs() as u32 * SMELT_BATCH as u32 * (WORK_SHARE * DAY_TICKS as f32) as u32).div_ceil(SMELT_TICKS * SMELT_BATCH as u32);
            if self.holds(planned) * 2 < self.target(planned) && full(makers) && (planned != Aim::Good(Cargo::Iron) || (busy(makers) && self.stock(Cargo::IronOre) >= ore)) {
                out.extend_from_slice(found);
            }
        }
        for smith in [Kind::Weaponsmith, Kind::Arrowsmith, Kind::Woodwright, Kind::Leatherworker] {
            // Short of what the stores hold the metal for: with none of it
            // to spare the smiths that stand are waiting for it, and another
            // would only wait with them (ten weaponsmiths on one smelter's
            // iron, 2026-11-23) - and only while every one of them is at
            // work.
            let metal = |c: Cargo| super::npc::extras(c).iter().all(|&(m, k)| if m == Cargo::Iron { self.iron_spare() >= k } else { self.stock(m) >= k });
            let (want, have) = self.arm_wants(smith).iter().filter(|&&(c, _)| metal(c)).fold((0, 0), |(w, h), &(c, want)| (w + want, h + self.arm_held(c)));
            // (And no more of them than one for so many people, begun.)
            let people = match smith {
                Kind::Weaponsmith | Kind::Woodwright => PEOPLE_PER_WEAPONSMITH,
                Kind::Arrowsmith => PEOPLE_PER_ARROWSMITH,
                Kind::Leatherworker => PEOPLE_PER_LEATHERWORKER,
                _ => 0,
            };
            let many = self.buildings.iter().flatten().filter(|b| b.kind() == smith).count() * people >= self.pop && people > 0;
            if have * 2 < want && !many && full(&[smith]) && busy(&[smith]) && self.armament(smith).is_some() {
                out.push(smith);
            }
        }
        out
    }

    /// The hands the plan can share out: grown villagers with a home, less
    /// those the work order keeps where the plan cannot draw them from - at
    /// a trade it does not steer that comes before all of its trades (the
    /// farms, at first), on the watch or at a stall.
    pub fn free_hands(&self) -> u32 {
        let day = self.clock.day();
        let grown = self.npcs.iter().filter(|n| n.adult(day) && !n.guest && n.home != NONE).count() as u32;
        let rank = |kind: Kind| self.order.iter().position(|&k| k == kind);
        let built = || self.buildings.iter().flatten().filter(|b| b.built);
        let first = built().filter(|b| group_of(b.kind()).is_some()).filter_map(|b| rank(b.kind())).min().unwrap_or(usize::MAX);
        let fixed: u32 = built().filter(|b| group_of(b.kind()).is_none() && rank(b.kind()).is_none_or(|r| r < first)).map(|b| b.workers as u32).sum();
        grown.saturating_sub(fixed)
    }

    /// The town plan's forecast for each group (`Outlook`).
    pub fn forecast(&self) -> [Outlook; GROUPS] {
        let mut out = [Outlook::default(); GROUPS];
        for &planned in &AIMS {
            let o = &mut out[planned.group() as usize];
            o.holds += self.holds(planned);
            o.target += self.target(planned);
        }
        for smith in [Kind::Weaponsmith, Kind::Arrowsmith, Kind::Woodwright, Kind::Leatherworker] {
            for (c, want) in self.arm_wants(smith) {
                out[Group::War as usize].target += want;
                out[Group::War as usize].holds += self.arm_held(c);
            }
        }
        let goods = |g: Group| -> Vec<Cargo> {
            match g {
                Group::Food => Cargo::EDIBLE.to_vec(),
                Group::Wood => vec![Cargo::Wood],
                Group::Stone => vec![Cargo::Stone],
                Group::Metal => vec![Cargo::Coal, Cargo::IronOre, Cargo::Iron],
                Group::War => Cargo::ARMS.to_vec(),
            }
        };
        for g in GROUP_LIST {
            out[g as usize].change = goods(g).iter().map(|&c| self.flow_yesterday[c as usize][0] as i32 - self.flow_yesterday[c as usize][1] as i32).sum();
        }
        for b in self.buildings.iter().flatten().filter(|b| b.built) {
            if let Some(g) = group_of(b.kind()) {
                out[g as usize].working += b.workers as u32;
            }
        }
        // The places wanted, and what the free hands would fill, shared by
        // the plan as it is set now - before the town follows.
        let (_, _, demand) = self.plan_demand();
        let got = share_out(demand, self.plan, self.free_hands());
        for g in 0..GROUPS {
            (out[g].wanted, out[g].got) = (demand[g], got[g]);
        }
        out
    }

    /// Once a day, at midnight, the nearer worker takes over: two of a trade
    /// at different workplaces swap them when each walk gets SWAP_GAIN
    /// shorter, and a free villager living COMMUTE_GAIN nearer a workplace
    /// than its furthest worker takes that worker's place, who is then free.
    /// No workplace gains or loses a hand. (Not the watch, nor a stall.)
    pub(super) fn nearer_hands(&mut self) {
        let day = self.clock.day();
        let at = |b: u16| self.buildings.get(b as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y));
        let walk = |home: u16, job: u16| match (at(home), at(job)) {
            (Some(h), Some(j)) => (h.0 - j.0).hypot(h.1 - j.1),
            _ => f32::MAX,
        };
        // (From the home's door, as a hire is judged: its middle is under its roof.)
        let door = |b: u16| self.buildings.get(b as usize).and_then(|b| b.as_ref()).map(|b| (b.door.0 as f32, b.door.1 as f32));
        let reaches = |job: u16, home: u16| door(home).is_some_and(|(x, y)| self.fields.get(job as usize).and_then(|f| f.as_ref()).is_some_and(|f| f.reaches(x, y)));
        let trade = |job: u16| self.buildings.get(job as usize).and_then(|b| b.as_ref()).map(|b| b.kind()).filter(|k| !matches!(k, Kind::TownHall | Kind::Market));
        let mut moves: Vec<(usize, u16)> = Vec::new();
        let mut moved = vec![false; self.npcs.len()];
        // Two of a trade, each nearer the other's work.
        let mut by_trade: Vec<Vec<usize>> = vec![Vec::new(); KINDS];
        for (k, n) in self.npcs.iter().enumerate() {
            if let Some(kind) = trade(n.job).filter(|_| n.home != NONE && !n.guest) {
                by_trade[kind as usize].push(k);
            }
        }
        for list in &by_trade {
            for (x, &a) in list.iter().enumerate() {
                for &b in &list[x + 1..] {
                    let (na, nb) = (&self.npcs[a], &self.npcs[b]);
                    if moved[a] || moved[b] || na.job == nb.job {
                        continue;
                    }
                    let shorter = |n: &Npc, to: u16| walk(n.home, to) + SWAP_GAIN < walk(n.home, n.job) && reaches(to, n.home);
                    if shorter(na, nb.job) && shorter(nb, na.job) {
                        moves.extend([(a, nb.job), (b, na.job)]);
                        moved[a] = true;
                        moved[b] = true;
                    }
                }
            }
        }
        // A free villager near by takes the place of one from afar.
        let mut free: Vec<usize> = (0..self.npcs.len()).filter(|&k| {
            let n = &self.npcs[k];
            n.job == NONE && n.home != NONE && !n.guest && n.adult(day)
        }).collect();
        // (Each workplace's furthest-living worker, in one look over everyone.)
        let mut furthest: Vec<Option<(usize, f32)>> = vec![None; self.buildings.len()];
        for (k, n) in self.npcs.iter().enumerate() {
            if trade(n.job).is_some() && !moved[k] && n.home != NONE {
                let d = walk(n.home, n.job);
                let slot = &mut furthest[n.job as usize];
                if slot.is_none_or(|(_, far)| d > far) {
                    *slot = Some((k, d));
                }
            }
        }
        for (job, &slot) in furthest.iter().enumerate() {
            let Some((far, far_walk)) = slot.filter(|&(_, d)| d > COMMUTE_GAIN) else { continue };
            let job = job as u16;
            let Some((f, near)) = free.iter().enumerate().map(|(f, &k)| (f, walk(self.npcs[k].home, job))).min_by(|a, b| a.1.total_cmp(&b.1)) else { break };
            if near + COMMUTE_GAIN < far_walk && reaches(job, self.npcs[free[f]].home) {
                moves.extend([(free[f], job), (far, NONE)]);
                moved[far] = true;
                free.swap_remove(f);
            }
        }
        for (k, job) in moves {
            let n = &mut self.npcs[k];
            n.job = job;
            // Whatever was being done is dropped, where it was being done.
            if matches!(n.state, State::Work | State::ToWork | State::ToSpot | State::ToForage | State::Chop | State::Buck | State::Forage) {
                n.state = State::Wait;
                n.timer = 0;
                n.at = NONE;
                n.path.clear();
            }
        }
    }

    /// People move house, one by one, nearer their work (the owner,
    /// 2026-12-03: "families dont need to stay together"): into a free place,
    /// or changing homes with whoever lives there, if the walks get HOME_GAIN
    /// shorter in all. One villager in HOME_ROUND looks each time. Children
    /// left with no grown-up go to the nearest home with one and a bed for
    /// a child.
    pub(super) fn nearer_homes(&mut self) {
        struct Home {
            id: u16,
            at: (f32, f32),
            door: (f32, f32),
            /// How many it sleeps, and how many of them grown (`Kind::beds`).
            beds: (usize, usize),
            grown: Vec<usize>,
            young: Vec<usize>,
        }
        let (day, turn) = (self.clock.day(), self.clock.tick / HOME_TICKS);
        let apart = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let mut homes: Vec<Home> = Vec::new();
        let mut home_of = vec![usize::MAX; self.buildings.len()];
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built && b.kind().is_home()) else { continue };
            let (sleeps, adults) = b.kind().beds();
            home_of[i] = homes.len();
            homes.push(Home { id: i as u16, at: (b.pose.x, b.pose.y), door: b.door_px(), beds: (sleeps as usize, adults as usize), grown: Vec::new(), young: Vec::new() });
        }
        // Which home each lives in.
        let mut lives: Vec<usize> = self.npcs.iter().map(|n| if n.guest { usize::MAX } else { home_of.get(n.home as usize).copied().unwrap_or(usize::MAX) }).collect();
        for (k, n) in self.npcs.iter().enumerate() {
            if let Some(h) = homes.get_mut(lives[k]) {
                if n.adult(day) { &mut h.grown } else { &mut h.young }.push(k);
            }
        }
        // (The jobless, and a logistics center's temps, live as well anywhere.)
        let job = |k: usize| Some(&self.npcs[k]).filter(|n| !n.temp).and_then(|n| self.buildings.get(n.job as usize)?.as_ref());
        let walk = |k: usize, h: &Home| job(k).map_or(0.0, |b| apart((b.pose.x, b.pose.y), h.at));
        let reaches = |k: usize, h: &Home| job(k).is_none() || self.fields.get(self.npcs[k].job as usize).and_then(|f| f.as_ref()).is_some_and(|f| f.reaches(h.door.0, h.door.1));
        let child_bed = |h: &Home| !h.grown.is_empty() && h.young.len() < h.beds.0 - h.beds.1;
        for k in (0..lives.len()).filter(|&k| (self.npcs[k].id as u64 + turn).is_multiple_of(HOME_ROUND) && self.npcs[k].adult(day)) {
            let old = lives[k];
            let Some(from) = homes.get(old) else { continue };
            let now = walk(k, from);
            // (The gain, the home, and who there changes homes with them.)
            let mut best = (HOME_GAIN, usize::MAX, None);
            for (h, home) in homes.iter().enumerate() {
                let gain = now - walk(k, home);
                if gain <= 0.0 || !reaches(k, home) {
                    continue;
                }
                if gain > best.0 && home.grown.len() < home.beds.1 && home.grown.len() + home.young.len() < home.beds.0 {
                    best = (gain, h, None);
                }
                for &m in &home.grown {
                    let both = gain + walk(m, home) - walk(m, from);
                    if both > best.0 && reaches(m, from) {
                        best = (both, h, Some(m));
                    }
                }
            }
            let (_, new, other) = best;
            // (The last grown-up stays with the children while no other home
            // has beds for them.)
            let alone = other.is_none() && from.grown.len() == 1;
            if new == usize::MAX || (alone && from.young.len() > homes.iter().enumerate().filter(|&(h, o)| h != old && child_bed(o)).map(|(_, o)| o.beds.0 - o.beds.1 - o.young.len()).sum()) {
                continue;
            }
            for (who, from, to) in [(Some(k), old, new), (other, new, old)] {
                if let Some(who) = who {
                    homes[from].grown.retain(|&g| g != who);
                    homes[to].grown.push(who);
                    lives[who] = to;
                }
            }
        }
        for h in 0..homes.len() {
            while homes[h].grown.is_empty() && !homes[h].young.is_empty() {
                let away = |o: usize| apart(homes[o].at, homes[h].at);
                let Some(to) = (0..homes.len()).filter(|&o| child_bed(&homes[o])).min_by(|&a, &b| away(a).total_cmp(&away(b))) else { break };
                let child = homes[h].young.pop().unwrap();
                homes[to].young.push(child);
                lives[child] = to;
            }
        }
        for (n, &to) in self.npcs.iter_mut().zip(&lives) {
            let Some(to) = homes.get(to).map(|h| h.id).filter(|&to| to != n.home) else { continue };
            if let Some(Some(b)) = self.buildings.get_mut(n.home as usize) {
                b.residents = b.residents.saturating_sub(1);
            }
            if let Some(Some(b)) = self.buildings.get_mut(to as usize) {
                b.residents += 1;
            }
            (n.home, n.pit) = (to, NONE);
            // In or at the old house, or on the way there: off to the new one.
            if matches!(n.state, State::Home | State::Porch | State::Play | State::ToHome) {
                (n.state, n.timer, n.at) = (State::Wait, 0, NONE);
                n.path.clear();
            }
        }
    }

    /// How many are at work at a building just now: of those holding a job
    /// there, the ones about its work while there is work to do - none at
    /// night, at supper, or while it waits for work.
    pub fn at_work(&self, building: u16) -> u8 {
        if !self.has_work(building) {
            return 0;
        }
        self.npcs
            .iter()
            .filter(|n| {
                n.job == building
                    && matches!(n.state, State::ToWork | State::Work | State::Rest | State::Wait | State::ToSpot | State::Chop | State::Buck | State::ToForage | State::Forage | State::ToStones | State::Stones | State::ToMow | State::Mow | State::ToStore | State::ToFetch | State::ToPier)
            })
            .count()
            .min(u8::MAX as usize) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// People move house nearer their work (the owner, 2026-12-03): into an
    /// empty house by it, the children left behind taken in next door; and
    /// where it is full, changing homes with one who works elsewhere.
    #[test]
    fn people_move_house_nearer_their_work() {
        let mut game = Game::with_world(World::blank(512), 1);
        game.autonomy = false;
        let mut stand = |kind, x, y| game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: -1.0 }).unwrap();
        stand(Kind::TownHall, 256.0, 256.0);
        let [far, next, near] = [110.0, 140.0, 400.0].map(|x| stand(Kind::House, x, 330.0));
        let (east, west) = (stand(Kind::Forager, 400.0, 400.0), stand(Kind::Woodcutter, 110.0, 400.0));
        for _ in 0..200 {
            game.tick();
        }
        game.npcs.clear();
        game.buildings.iter_mut().flatten().for_each(|b| b.residents = 0);
        game.add_settlers(6);
        let live = |game: &mut Game, k: usize, home: u16, job: u16| {
            (game.npcs[k].home, game.npcs[k].job) = (home, job);
            game.buildings[home as usize].as_mut().unwrap().residents += 1;
        };
        // (Everyone has looked once.)
        let look = |game: &mut Game| {
            for _ in 0..HOME_ROUND {
                game.clock.tick += HOME_TICKS;
                game.nearer_homes();
            }
        };
        live(&mut game, 0, far, east);
        live(&mut game, 1, next, NONE);
        game.add_child(far);
        game.add_child(far);
        look(&mut game);
        let homes = |game: &Game| game.npcs.iter().map(|n| n.home).collect::<Vec<_>>();
        assert_eq!(homes(&game), [near, next, NONE, NONE, NONE, NONE, next, next], "moved in by their work, the children next door");
        live(&mut game, 2, near, west);
        live(&mut game, 3, far, east);
        live(&mut game, 4, far, NONE);
        live(&mut game, 5, next, NONE);
        look(&mut game);
        assert_eq!(homes(&game)[..6], [near, next, far, near, far, next], "every place taken: the two changed homes");
        let lived_in = [far, next, near].map(|h| game.buildings[h as usize].as_ref().unwrap().residents);
        assert_eq!(lived_in, [2, 4, 2]);
    }
}
