//! The town plan: how much of each good the town aims to hold, and how many
//! of each industry's places that wants filled. A soft target: around it the
//! places wanted fall away smoothly rather than all at once, and one worker
//! stays on until the town has twice as much (dokumentation/town-plan-plan.md).

use super::building::Kind;
use super::npc::Cargo;
use super::*;
use crate::rng::smoothstep;

/// The groups of goods the town plans for; `PLAN_PER_HEAD`, `PLAN_FLOOR`
/// and `Game::focus` are in this order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Food,
    Wood,
    Stone,
    Metal,
}
pub const GROUPS: usize = 4;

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
        let wanted = ((per_head * self.focus[g] * self.pop as f32) as u32).max(PLAN_FLOOR[g]);
        match aim {
            Aim::Food => wanted,
            Aim::Good(cargo) => wanted.min(self.rooms[cargo as usize]),
        }
    }

    /// Is there anything for an industry of this aim to do: while the town
    /// holds less than TARGET_KEEP times its target.
    pub fn short_of(&self, aim: Aim) -> bool {
        (self.holds(aim) as f32) < self.target(aim) as f32 * TARGET_KEEP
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
        for planned in AIMS {
            let list: Vec<usize> = (0..self.buildings.len()).filter(|&i| self.buildings[i].as_ref().is_some_and(|b| b.built && aim(b.kind()) == Some(planned))).collect();
            let places: u32 = list.iter().map(|&i| self.buildings[i].as_ref().map_or(0, |b| b.kind().jobs() as u32)).sum();
            if places == 0 {
                continue;
            }
            let mut left = (want(self.holds(planned), self.target(planned)) * places as f32).round() as u32;
            if self.short_of(planned) {
                left = left.max(1);
            }
            // In proportion to their places, the rest to the first of them.
            let share = left;
            for &i in &list {
                let b = self.buildings[i].as_mut().unwrap();
                let w = share * b.kind().jobs() as u32 / places;
                b.wanted = w as u8;
                left -= w;
            }
            for &i in &list {
                let b = self.buildings[i].as_mut().unwrap();
                let more = left.min(b.kind().jobs() as u32 - b.wanted as u32);
                b.wanted += more as u8;
                left -= more;
            }
        }
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref().filter(|b| b.built && b.kind().jobs() > 0 && aim(b.kind()).is_none()) else { continue };
            if matches!(b.kind(), Kind::Farm | Kind::CharcoalBurner | Kind::DrainMill | Kind::Market | Kind::Logistics | Kind::TownHall) {
                continue;
            }
            let busy = self.has_work(i as u16);
            let b = self.buildings[i].as_mut().unwrap();
            if busy {
                b.idle_from = u64::MAX;
                b.wanted = u8::MAX;
            } else {
                b.idle_from = b.idle_from.min(tick);
                b.wanted = if tick - b.idle_from >= DAY_TICKS as u64 { 0 } else { u8::MAX };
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
                    && matches!(n.state, State::ToWork | State::Work | State::Rest | State::Wait | State::ToSpot | State::Chop | State::ToForage | State::Forage | State::ToStones | State::Stones | State::ToMow | State::Mow | State::ToStore | State::ToFetch | State::ToPier)
            })
            .count()
            .min(u8::MAX as usize) as u8
    }
}
