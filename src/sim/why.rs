//! Why a workplace or a site is not working: one reason each, for the
//! cards, the save inspector and the tests (`dokumentation/testing-plan.md`).

use super::Game;
use super::building::Kind;
use super::npc::{Cargo, State};
use crate::time::WINTER;

/// What a building is doing, or why not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// At work (or being built).
    Working,
    /// Outside working hours: everyone is at rest.
    Evening,
    /// A seasonal trade, in winter.
    Winter,
    /// The town does not want what it makes just now (`plan`, its own rule).
    NotWanted,
    /// Places wanted, and nobody in them.
    NoWorkers,
    /// Switched off by the player (`Building::disabled`).
    Disabled,
    /// Workers, and nothing for them to do: none of the reasons below.
    Idle,
    /// A farm between its sowing and its reaping.
    Growing,
    /// Short of what it works on.
    Short(Cargo),
    /// Its own yard full, waiting for carriers.
    Full,
    /// The stores have no room for what it makes (`Game::no_room_for`):
    /// stopped, its own yard full or not (the owner, 2026-12-07: a tannery
    /// with every yard full read NOT NEEDED NOW, its leather target 100).
    NoRoom(Cargo),
    /// Nothing of what it works on within reach (`Game::bare`).
    NoneNear(&'static str),
    /// A site without the wood or stone its next step uses.
    NoMaterial(Cargo),
    /// A site with its material and nobody building it.
    NoBuilder,
}

impl Why {
    /// The reason as a card says it.
    pub fn line(self) -> String {
        match self {
            Why::Working => "AT WORK".to_string(),
            Why::Evening => "AT REST TILL MORNING".to_string(),
            Why::Winter => "NOTHING TO DO IN WINTER".to_string(),
            Why::NotWanted => "NOT NEEDED NOW".to_string(),
            Why::NoWorkers => "NOBODY WORKS HERE".to_string(),
            Why::Disabled => "DISABLED - SWITCHED ON AGAIN BY ITS SWITCH".to_string(),
            Why::Idle => "WORKERS WITH NOTHING TO DO".to_string(),
            Why::Growing => "THE FIELDS ARE GROWING".to_string(),
            Why::Short(c) => format!("SHORT OF {}", c.name()),
            Why::NoneNear(what) => format!("NO {what} IN REACH"),
            Why::Full => "FULL - WAITING FOR CARRIERS".to_string(),
            Why::NoRoom(c) => format!("NO ROOM IN THE STORES FOR {}", c.name()),
            Why::NoMaterial(c) => format!("WAITING FOR {}", c.name()),
            Why::NoBuilder => "WAITING FOR BUILDERS".to_string(),
        }
    }
}

impl Game {
    /// Why building `i` is not working - or `Working`; None for one that
    /// has no work at all (a house, a store, a wall).
    pub fn why(&self, i: u16) -> Option<Why> {
        let b = self.buildings.get(i as usize)?.as_ref()?;
        let kind = b.kind();
        if !b.built {
            // Wood, stone or bricks still to be used and none on the site (as
            // its card says): it waits for it.
            let work = b.pose.build_work().max(1);
            let left = |cost: u32| cost - b.progress.min(work) * cost / work;
            let here = |c: Cargo| b.goods[c as usize] + if c == Cargo::Wood { b.felled as u32 } else { 0 } + if self.hall == Some(i) { self.held_at(i, c) } else { 0 };
            for (c, cost) in b.pose.build_costs() {
                if left(cost) > 0 && here(c) == 0 {
                    return Some(Why::NoMaterial(c));
                }
            }
            let building = self.npcs.iter().any(|n| n.site == i && matches!(n.state, State::Build | State::ToBuild | State::Chop));
            return Some(if building { Why::Working } else if self.at_rest() { Why::Evening } else { Why::NoBuilder });
        }
        if kind.jobs() == 0 || kind == Kind::TownHall {
            return None;
        }
        if b.disabled {
            return Some(Why::Disabled);
        }
        if self.at_rest() {
            return Some(Why::Evening);
        }
        if matches!(kind, Kind::Forager | Kind::Dock | Kind::HayCutter) && self.clock.season() == WINTER {
            return Some(Why::Winter);
        }
        // A charcoal kiln burns on its own, its burner let go.
        if kind == Kind::CharcoalBurner && b.kiln > 0 {
            return Some(Why::Working);
        }
        // (No places wanted: full only with its yard full - a few units left
        // in it are not wanted, 2026-11-24, when a mine with five of its
        // twenty read as full.)
        // (The stores with no room for what it makes: so said, not "not
        // needed" or "full" - its places let go, its work stopped, or its
        // yard full with nowhere to take it, alike.)
        if b.workers == 0 {
            return Some(if super::places(b) == 0 { self.no_room_for(i).map_or(if b.made() >= b.yard_room() { Why::Full } else { Why::NotWanted }, Why::NoRoom) } else { Why::NoWorkers });
        }
        // (A mason's people are always at something: free hands at the least.)
        if self.has_work(i) || kind == Kind::Mason {
            return Some(Why::Working);
        }
        if self.bare(i) && self.work_wanted(i) {
            return Some(Why::NoneNear(match kind {
                Kind::Hunter => "GAME",
                Kind::HayCutter => "GRASS",
                Kind::Forager => "WILD FOOD",
                _ => "TREES",
            }));
        }
        // A horse farm breeds while horses are wanted and its pair is fed.
        if kind == Kind::Stable {
            return Some(if b.horsed { Why::NotWanted } else { Why::Short(Cargo::Hay) });
        }
        // (Short of what it works on says so first.)
        let short = self.recipe_of(i).is_some_and(|(from, _, need, ..)| need > 0 && b.to_work_on(from) < need as u32 && self.stock(from) == 0);
        if let Some(c) = self.no_room_for(i).filter(|_| !short) {
            return Some(Why::NoRoom(c));
        }
        // A planned industry the town has enough of (`plan`).
        if super::plan::aim(kind).is_some_and(|a| !self.short_of(a)) && !super::plan::food_of(kind).is_some_and(|c| self.under_target(c)) {
            return Some(Why::NotWanted);
        }
        if b.made() >= b.yard_room() {
            return Some(Why::Full);
        }
        // A farm between sowing and reaping.
        if kind == Kind::Farm {
            return Some(Why::Growing);
        }
        // A smithy with a tool in store for every one wanted; a workshop
        // that stops with enough in store (`stocked_up`: a clay pit's
        // workers stood a day by one with its clay kept, the season test,
        // 2026-11-27, once no more than three might go for stones).
        // (A black powder workshop: nothing ordered either, `powder_next`.)
        let unwanted = match kind {
            Kind::PowderMaker | Kind::CannonMaker | Kind::BombForge => self.powder_next(b).is_none(),
            _ => self.stocked_up(kind),
        };
        if (kind == Kind::Smithy && self.tools >= self.stock_aim(Cargo::Tools)) || unwanted {
            return Some(Why::NotWanted);
        }
        // A hay cutter with as much hay in store as the horses want (none
        // with no horses): its mowers are let go after a day (`plan_places`).
        if kind == Kind::HayCutter && !self.cutting_hay() {
            return Some(Why::NotWanted);
        }
        // A finished batch waiting for its metal, with none to be had.
        if let Some(c) = self.recipe_of(i).and_then(|(_, to, ..)| self.batch_waits_for(b, to)) {
            return Some(Why::Short(c));
        }
        // A workshop with nothing to make, or short of what it makes it from.
        if let Some((from, _, need, ..)) = self.recipe_of(i) {
            if need > 0 && b.to_work_on(from) < need as u32 && self.stock(from) == 0 {
                return Some(Why::Short(from));
            }
        } else if matches!(kind, Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright) && self.arm_wants(kind).iter().any(|&(c, want)| self.arm_held(c) < want && !super::npc::extras(c).is_empty()) {
            // (Arms wanted of it, and no metal it can have for them - or, for
            // mail, no leather: named since 2026-12-02.)
            let lacks = |&(c, k): &(Cargo, u32)| if c == Cargo::Iron { self.iron_spare() < k } else { self.stock(c) < k };
            let wanted = self.arm_wants(kind).into_iter().filter(|&(c, want)| self.arm_held(c) < want);
            let short = wanted.flat_map(|(c, _)| super::npc::extras(c).iter().copied()).find(lacks).map_or(Cargo::Iron, |(c, _)| c);
            return Some(Why::Short(short));
        } else if matches!(kind, Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright | Kind::Leatherworker | Kind::Carpenter | Kind::Logistics) {
            // (A hauler with nothing far to fetch waits for loads, as a hay
            // cutter waits for want of hay: the smaller start of 2026-11-26
            // founds one before anything is far.)
            return Some(Why::NotWanted);
        }
        Some(Why::Idle)
    }

    /// Is it outside working hours: before people rise, or after they stop
    /// for the evening?
    pub fn at_rest(&self) -> bool {
        let (wake, evening, _) = self.clock.schedule();
        let t = self.clock.day_frac();
        t < wake || t >= evening
    }
}
