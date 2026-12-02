//! What villagers build on their own. The player marks sites, but nobody waits
//! for orders: people without a roof found a house, a hungry village a farm or
//! a hunter's hut, a cold one a woodcutter, and homes far from any fire get a
//! fire pit.

use super::building::*;
use super::nav::DIRS;
use super::npc::State;
use super::Game;
use crate::config::*;
use crate::time::WINTER;
use crate::world::*;

impl Game {
    /// Founds at most one new site, for the most pressing unmet need.
    /// A stand-in for the player's defence, for the headless scenarios that
    /// leave everything to the villagers (and a paving yard for their stone
    /// roads, since 2026-11-27): as the villagers once did, raise
    /// two garrisons by the stores from GARRISON_PEOPLE (a swordsmen's and a
    /// bowmen's before 2026-11-26), and hire in them companies of a third of
    /// the villagers in all, half swordsmen and half bowmen, on guard where
    /// they meet. The game itself
    /// never does this: garrisons and companies are the player's.
    pub fn stand_in_defence(&mut self) {
        let Some(hall) = self.hall.filter(|_| self.hall_built()) else { return };
        let Some(centre) = self.buildings[hall as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return };
        let pop = self.villagers();
        let mut have = [0usize; KINDS];
        for b in self.buildings.iter().flatten() {
            have[b.kind() as usize] += 1;
        }
        let stores: Vec<(f32, f32)> = self.store_list().iter().filter_map(|&s| self.buildings[s as usize].as_ref().map(|b| (b.pose.x, b.pose.y))).collect();
        let stores = if stores.is_empty() { vec![centre] } else { stores };
        // A paving yard, the player's too (the owner, 2026-11-27: the stone
        // roads its own building, "the testing still builds it, but not in
        // real games"): one by the stores, as soon as it can be paid for.
        let yard = Kind::PavingYard;
        if have[yard as usize] == 0 && self.wood >= yard.wood_cost() && self.stone >= yard.stone_cost() && self.found_at(yard, &stores, (40.0, 160.0)) {
            return;
        }
        let kind = Kind::Garrison;
        if have[kind as usize] < 2 && pop >= GARRISON_PEOPLE && self.wood >= kind.wood_cost() && self.stone >= kind.stone_cost() && self.found_at(kind, &stores, (60.0, 180.0)) {
            return;
        }
        // A company in each garrison, a third of the people in all (in
        // fives), raised further as the village grows - in a garrison one
        // of swordsmen and one of bowmen, half each (one garrison for both
        // since 2026-11-26). (A sixth in each: with three garrisons filled,
        // half the town were soldiers and its farms went untended - in a
        // long game 60 soldiers to 66 grown-ups starved together;
        // 2026-11-21.)
        use super::war::Arm;
        let garrisons = self.buildings.iter().flatten().filter(|b| b.built && super::war::is_garrison(b.kind())).count().max(1);
        let size = ((pop / 3 / garrisons).min(GARRISON_SIZE as usize) / HIRE_STEP as usize * HIRE_STEP as usize) as u8;
        for g in 0..self.buildings.len() as u16 {
            let Some((kind, own)) = self.buildings[g as usize].as_ref().filter(|b| b.built && super::war::is_garrison(b.kind())).map(|b| (b.kind(), super::war::arm_of(b))) else { continue };
            let (arms, each) = if kind == Kind::Garrison { (vec![Arm::Sword, Arm::Bow], size / 2 / HIRE_STEP * HIRE_STEP) } else { (vec![own], size) };
            for &arm in arms.iter().filter(|_| each > 0) {
                match self.companies.iter_mut().find(|c| c.home == g && !c.hired && c.arm == arm) {
                    None => {
                        let _ = self.hire(g, each, arm);
                    }
                    Some(c) if c.size < each => (c.size, c.filling) = (each, true),
                    _ => {}
                }
            }
        }
    }

    /// The villagers' own sites marked (`found_sites`), each known as theirs
    /// (`Building::founded`).
    pub(super) fn settle(&mut self) {
        let from = self.next_serial;
        self.found_sites();
        if self.next_serial != from {
            for b in self.buildings.iter_mut().flatten().filter(|b| b.serial >= from) {
                b.founded = true;
            }
        }
    }

    fn found_sites(&mut self) {
        // Once the way about is known, the first settlers mark out a start beside the hall.
        if self.start
            && self.far.is_some()
            && let Some(hall) = self.hall
        {
            self.start = false;
            self.found_start(hall);
        }
        let Some(hall) = self.hall.filter(|_| self.hall_built()) else { return };
        // The first days are the player's, to lay the village out.
        if self.grace_left() > 0 {
            return;
        }
        // Sites are founded in working hours.
        let (wake, evening, _) = self.clock.schedule();
        if !(wake..evening).contains(&self.clock.day_frac()) {
            return;
        }
        let Some(centre) = self.buildings[hall as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return };

        let day = self.clock.day();
        let pop = self.villagers();
        let homeless = self.npcs.iter().filter(|n| n.home == NONE && n.state != State::Arrive && !n.guest && n.adult(day)).count();
        let adults = self.adults_by_home();
        let (mut beds, mut farms, mut hunters, mut cutters, mut hearths) = (0usize, 0usize, 0usize, 0usize, 0usize);
        let (mut stores_coming, mut yards_coming, mut promised) = (0u32, 0u32, 0u32);
        // How many there are of each kind, sites included; and how far the
        // houses reach from the hall. Farms and workshops are founded beyond
        // that, so the ground between is left for the town to grow into.
        let (mut count, mut pending) = ([0usize; KINDS], [0usize; KINDS]);
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b else { continue };
            count[b.kind() as usize] += 1;
            pending[b.kind() as usize] += !b.built as usize;
            // Wood already spoken for by sites under way.
            if !b.built {
                let (cost, work) = (b.kind().wood_cost(), b.kind().build_work());
                promised += cost - b.progress * cost / work;
            }
            match b.kind() {
                // Room for grown villagers: two to a house. Houses still being
                // built count, since they are on their way.
                k if k.is_home() => {
                    beds += k.beds().1.saturating_sub(adults[i]) as usize;
                    hearths += 1;
                }
                Kind::FirePit => hearths += 1,
                Kind::Farm => farms += 1,
                Kind::Forager | Kind::Hunter => hunters += 1,
                Kind::Woodcutter => cutters += 1,
                Kind::Warehouse => stores_coming += !b.built as u32,
                Kind::StorageYard => yards_coming += !b.built as u32,
                _ => {}
            }
        }
        // Wood nobody has a claim on yet. Nothing is started that the
        // woodpile cannot pay for, or it would only stand half built.
        let spare = self.wood.saturating_sub(promised);
        let of = |kind: Kind| count[kind as usize];
        let town = self.town_reach(centre);
        // Nor is another of a kind founded while one is still a site - for
        // houses two, or one for every HOMELESS_PER_HOUSE_SITE homeless: the
        // blueprints out are built first.
        // (At most half the sites the town may have open: the rest are for
        // the work the people are to do.)
        let house_sites = (homeless / HOMELESS_PER_HOUSE_SITE).clamp(HOUSE_SITES_LEAST, ((MAX_OPEN_SITES + pop / SITES_PEOPLE) / 2).max(HOUSE_SITES_LEAST));
        // (And farms two while the food will not last to the harvest - one
        // waited for the other until 2026-11-28, the owner, and the farms
        // fell behind a town growing fast.)
        let starving = self.edible() < pop as u32 * self.lean_days() / 2;
        let waiting = |kind: Kind| {
            pending[kind as usize]
                >= match kind {
                    Kind::House => house_sites,
                    Kind::Farm if starving => FARM_SITES_SHORT,
                    _ => 1,
                }
        };
        // (Nor one still locked, `Game::locked`: what it needs stands nowhere.)
        let locks_off = self.locks_off;
        let unlocked = |kind: Kind| locks_off || kind.requires().iter().all(|any| any.iter().any(|k| count[*k as usize] > if kind.built_first().contains(k) { pending[*k as usize] } else { 0 }));
        let afford = |kind: Kind| spare >= kind.wood_cost() && !waiting(kind) && unlocked(kind);

        // Burnt down: marked out again as it stood, first of all, once the
        // dead have gone from the town (the owner, 2026-11-26) - whoever
        // built it, past its lock, paid for as when new. Its ruin is cleared
        // away; one whose ground has been taken since is let be.
        if !self.rebuilds.is_empty() && !self.dead_near(centre.0, centre.1, THREAT_RADIUS) {
            let pose = self.rebuilds.remove(0);
            self.ruins.retain(|(p, _)| (p.x, p.y, p.kind) != (pose.x, pose.y, pose.kind));
            if self.place_with(pose, None, None).is_ok() {
                return;
            }
        }
        // Timber first, because everything else is built of it: a woodcutter's
        // hut costs nothing and is always allowed. One to begin with, and more
        // while wood is short and there are hands for it - one for every
        // PEOPLE_PER_FORESTER people and HEARTHS_PER_FORESTER hearths at most,
        // whether this rule or the town plan's founds it (2026-11-30, the
        // owner's 20% fewer: with only this rule held back, the plan's
        // founded the foresters it did not).
        let short = spare < 24 + hearths as u32 * 2;
        let more_foresters = cutters * PEOPLE_PER_FORESTER < pop.max(PEOPLE_PER_FORESTER) && cutters as f32 * HEARTHS_PER_FORESTER <= (hearths + self.sites.len()) as f32;
        if short && !waiting(Kind::Woodcutter) && more_foresters && self.seek(Kind::Woodcutter, |g| g.found_lodge(Kind::Woodcutter, centre, town)) {
            return;
        }
        // Bricks, ahead of the other sites (the owner, 2026-11-26): from the
        // end of the first spring - or sooner, once there is an iron mine,
        // for the smelter and the smiths are built of bricks, a house of
        // tier 2 earning tiles, or a kiln or potter wanting clay - a clay pit
        // and brick kilns, BRICK_KILNS from summer on and one before; the
        // player's own counted. A kiln's site waits for its stone if there is
        // none yet; both kilns may be sites at once.
        // The first clay pit, though, from the first days: standing by the
        // sixth day of spring (the owner, 2026-11-26).
        if afford(Kind::ClayPit) && of(Kind::ClayPit) == 0 && self.seek(Kind::ClayPit, |g| g.found_clay_pit(centre)) {
            return;
        }
        let shingled = self.buildings.iter().flatten().any(|b| b.built && b.kind().is_home() && b.tier >= 2);
        let summer = day >= SEASON_DAYS;
        if summer || shingled || of(Kind::IronMine) + of(Kind::TileKiln) + of(Kind::Potter) > 0 {
            let kilns = if summer { BRICK_KILNS } else { 1 };
            if spare >= Kind::TileKiln.wood_cost() && unlocked(Kind::TileKiln) && of(Kind::TileKiln) < kilns && self.seek(Kind::TileKiln, |g| g.found_in_town(Kind::TileKiln, centre, (48.0, 120.0))) {
                return;
            }
        }
        // The first charcoal burner with the first brick kiln, whose bricks
        // it fires (the owner, 2026-12-02: "vilagers found the first charcoal
        // burner at the same time as a kiln is built") - unless a coal mine
        // is marked already. The player's own counted.
        if of(Kind::TileKiln) > 0 && of(Kind::CharcoalBurner) + of(Kind::CoalMine) == 0 && afford(Kind::CharcoalBurner) && self.seek(Kind::CharcoalBurner, |g| g.found_lodge(Kind::CharcoalBurner, centre, town)) {
            return;
        }
        // Arms by summer, ahead of the other sites too (the owner,
        // 2026-11-26): the first arrowsmith from ARROWSMITH_DAY, the first
        // woodwright from WOODWRIGHT_DAY - and from the first day of summer
        // what the weaponsmith needs, each as what it needs stands - the one
        // before it built since 2026-11-29 (`Kind::built_first`), no day
        // waited for since 2026-12-01 (the owner: "no building should be
        // locked to a timestamp"; the iron mine waited for autumn and the
        // weaponsmith for the first wave from 2026-11-27): a stone quarry (the coal
        // and iron mines' lock), coal (a coal mine, or from CHARCOAL_DAY a
        // charcoal burner where none could be marked), an iron mine, and a
        // smelter by it once it stands (the brick kilns: above). The
        // player's own counted; the stone waited for on site.
        if day >= ARROWSMITH_DAY && of(Kind::Arrowsmith) == 0 && afford(Kind::Arrowsmith) && self.seek(Kind::Arrowsmith, |g| g.found_smith(Kind::Arrowsmith, centre)) {
            return;
        }
        // The woodwright first (the owner, 2026-11-26): the wooden arms by
        // midsummer, wanting no iron; the weaponsmith waits for it.
        if day >= WOODWRIGHT_DAY && of(Kind::Woodwright) == 0 && afford(Kind::Woodwright) && self.seek(Kind::Woodwright, |g| g.found_smith(Kind::Woodwright, centre)) {
            return;
        }
        if summer && of(Kind::Weaponsmith) == 0 {
            let iron_built = self.buildings.iter().flatten().any(|b| b.built && b.kind() == Kind::IronMine);
            let founded = if of(Kind::Mine) == 0 {
                afford(Kind::Mine) && self.seek(Kind::Mine, |g| g.found_mine(Kind::Mine, centre))
            } else if of(Kind::CoalMine) + of(Kind::CharcoalBurner) == 0 {
                (afford(Kind::CoalMine) && self.seek(Kind::CoalMine, |g| g.found_mine(Kind::CoalMine, centre)))
                    || (day >= CHARCOAL_DAY && afford(Kind::CharcoalBurner) && self.seek(Kind::CharcoalBurner, |g| g.found_lodge(Kind::CharcoalBurner, centre, town)))
            } else if of(Kind::CoalMine) == 0 && of(Kind::IronMine) == 0 {
                // (A coal mine before the iron mine even with a charcoal
                // burner for coal: the iron mine's lock, 2026-11-27.)
                afford(Kind::CoalMine) && self.seek(Kind::CoalMine, |g| g.found_mine(Kind::CoalMine, centre))
            } else if of(Kind::IronMine) == 0 {
                afford(Kind::IronMine) && self.seek(Kind::IronMine, |g| g.found_mine(Kind::IronMine, centre))
            } else if of(Kind::Smelter) == 0 {
                iron_built && afford(Kind::Smelter) && self.seek(Kind::Smelter, |g| g.found_smelter())
            } else {
                afford(Kind::Weaponsmith) && self.seek(Kind::Weaponsmith, |g| g.found_smith(Kind::Weaponsmith, centre))
            };
            if founded {
                return;
            }
        }
        // Beyond that, only while few sites are open: what has been started
        // (the player's sites included) comes first.
        if self.sites.len() >= MAX_OPEN_SITES + pop / SITES_PEOPLE {
            return;
        }
        // From the first winter, an arrow tower where the houses stand
        // thickest: one for every TOWER_HOUSES houses, none within
        // TOWER_APART of another (the owner, 2026-11-26).
        let homes = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).count();
        if self.years_in(day) >= 0.75 && afford(Kind::Tower) && of(Kind::Tower) < homes / TOWER_HOUSES && self.seek(Kind::Tower, |g| g.found_tower()) {
            return;
        }
        // The dead are buried: a graveyard when they lie waiting and none has
        // room for them, well out of the town.
        let room_to_bury = self.buildings.iter().flatten().any(|b| b.kind() == Kind::Graveyard && (!b.built || self.free_plot(b).is_some()));
        if afford(Kind::Graveyard) && !self.bodies.is_empty() && !room_to_bury && self.seek(Kind::Graveyard, |g| g.found_graveyard(centre, town)) {
            return;
        }
        // Shelter before food for those already without a roof (the owner,
        // 2026-11-26) - unless the stores will not last to the harvest.
        // A town house once the village is large and there is stone for it.
        let town_house = pop >= TOWN_HOUSE_PEOPLE && self.stone >= Kind::TownHouse.stone_cost() && afford(Kind::TownHouse);
        let home = if town_house { Kind::TownHouse } else { Kind::House };
        if !starving && afford(home) && homeless > beds && self.seek(home, |g| g.found_house(centre, home)) {
            return;
        }
        // Then food. When the stores will not last to the harvest, the woods
        // feed people now, a new field only next year: a hunter's lodge where
        // there is game, or a forager's hut - whichever there are fewer of,
        // the lodge first; in winter, when there is nothing to gather, only
        // the lodge.
        let wild: &[Kind] = if self.clock.season() == WINTER {
            &[Kind::Hunter]
        } else if of(Kind::Hunter) <= of(Kind::Forager) {
            &[Kind::Hunter, Kind::Forager]
        } else {
            &[Kind::Forager, Kind::Hunter]
        };
        if starving && hunters * 16 < pop && wild.iter().any(|&kind| afford(kind) && self.seek(kind, |g| g.found_lodge(kind, centre, town))) {
            return;
        }
        // Food from the water: a fishing dock for every so many people,
        // wherever there is a bank within reach.
        let docks = of(Kind::Dock);
        if afford(Kind::Dock) && docks * PEOPLE_PER_DOCK < pop && self.seek(Kind::Dock, |g| g.found_dock(centre)) {
            return;
        }
        // A henhouse among the houses while the food will not last to the
        // harvest: one from HEN_PEOPLE people, one more for every HEN_PEOPLE
        // more - while there is feed for the hens (the owner, 2026-11-28).
        if starving
            && afford(Kind::Henhouse)
            && pop >= HEN_PEOPLE * (of(Kind::Henhouse) + 1)
            && super::npc::PIG_FEED.iter().any(|&c| self.stock(c) > 0)
            && self.seek(Kind::Henhouse, |g| g.found_in_town(Kind::Henhouse, centre, (40.0, 140.0)))
        {
            return;
        }
        // A mushroom farm by the food trades while the food will not last to
        // the harvest - it grows in winter too: one from MUSHROOM_PEOPLE
        // people, one more for every MUSHROOM_PEOPLE_MORE more, while there is
        // wood to spare for it (the owner, 2026-12-02).
        if starving
            && afford(Kind::MushroomFarm)
            && pop >= MUSHROOM_PEOPLE + MUSHROOM_PEOPLE_MORE * of(Kind::MushroomFarm)
            && spare >= MUSHROOM_SPARE
            && self.seek(Kind::MushroomFarm, |g| g.found_in_town(Kind::MushroomFarm, centre, (48.0, 140.0)))
        {
            return;
        }
        // Otherwise a farm where the soil is good, else a lodge or a forager where the forest is.
        if afford(Kind::Farm)
            // A dock counts for half: the water freezes in winter.
            && pop > farms * PEOPLE_PER_FARM + hunters * PEOPLE_PER_HUNTER + docks * PEOPLE_PER_DOCK / 2
            && (self.seek(Kind::Farm, |g| g.found_farm(centre, town, 0.45, FARM_GREEN)) || wild.iter().any(|&kind| afford(kind) && self.seek(kind, |g| g.found_lodge(kind, centre, town))) || self.seek(Kind::Farm, |g| g.found_farm(centre, town, 0.2, 0.0)))
        {
            return;
        }
        // Then shelter ahead: beds for those on the road and HOUSE_BEDS_AHEAD
        // more grown-ups, about a day's newcomers (the owner, 2026-11-26).
        let coming = self.npcs.iter().filter(|n| n.on_the_way() && !n.guest && n.adult(day)).count();
        if afford(home) && homeless + coming + HOUSE_BEDS_AHEAD > beds && self.seek(home, |g| g.found_house(centre, home)) {
            return;
        }
        // A hauler for every LOGISTICS_PEOPLE people: high in the order
        // (owner, 2026-11-20), right after food and shelter.
        if afford(Kind::Logistics) && (of(Kind::Logistics) as usize) < pop as usize / LOGISTICS_PEOPLE && self.seek(Kind::Logistics, |g| g.found_logistics(centre)) {
            return;
        }
        // A bridge over the river, and more as the village grows.
        if afford(Kind::Bridge) && pop >= BRIDGE_PEOPLE + of(Kind::Bridge) * PEOPLE_PER_BRIDGE && self.seek(Kind::Bridge, |g| g.found_bridge(centre)) {
            return;
        }
        // Room for the harvest: a warehouse before the stores overflow - and
        // one wherever people work a long way from any store.
        let room = self.capacity(super::npc::Cargo::Food) + stores_coming * BARN_HOLDS;
        let at = |b: &Building| (b.pose.x, b.pose.y);
        let stores: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_store()).map(at).collect();
        let far_off = |p: &(f32, f32)| stores.iter().all(|s| (s.0 - p.0).powi(2) + (s.1 - p.1).powi(2) > STORE_REACH * STORE_REACH);
        // Foresters, mines and charcoal kilns far off get a storage yard
        // beside them - one does for all that it brings within reach; those
        // who bring in food far off, a barn; whoever makes anything else, a
        // storage yard (a barn keeps only food since 2026-11-22). (Small
        // yards and small barns until 2026-11-22, the owner: not worth having;
        // and a small yard by every mine with no store within 90 px.)
        let bulk = |b: &&Building| matches!(b.kind(), Kind::Woodcutter | Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine | Kind::CharcoalBurner);
        let remote_bulk: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(bulk).map(at).filter(far_off).collect();
        if afford(Kind::StorageYard) && yards_coming == 0 && !remote_bulk.is_empty() && self.seek(Kind::StorageYard, |g| g.found_at(Kind::StorageYard, &remote_bulk, (30.0, 70.0))) {
            return;
        }
        // (A drain mill's crew is there for a while only: it gets neither a
        // barn nor a house beside it.)
        let food = |b: &&Building| matches!(b.kind(), Kind::Farm | Kind::Forager | Kind::Hunter | Kind::Dock | Kind::Mill | Kind::Bakery | Kind::Brewery | Kind::PigFarm | Kind::HayCutter | Kind::MushroomFarm);
        let remote: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(food).map(at).filter(far_off).collect();
        if afford(Kind::Warehouse) && stores_coming == 0 && !remote.is_empty() && self.seek(Kind::Warehouse, |g| g.found_warehouse(Kind::Warehouse, &remote, &stores)) {
            return;
        }
        let makes = |b: &&Building| !bulk(b) && !food(b) && !super::haul::trades(b).1.is_empty();
        let remote_made: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(makes).map(at).filter(far_off).collect();
        if afford(Kind::StorageYard) && yards_coming == 0 && !remote_made.is_empty() && self.seek(Kind::StorageYard, |g| g.found_warehouse(Kind::StorageYard, &remote_made, &stores)) {
            return;
        }
        // A workplace out beyond the town gets a house beside it for its
        // people, if there is none near.
        let homes_at: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(at).collect();
        let far_out: Vec<(f32, f32)> = self
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.kind().jobs() > 0 && !matches!(b.kind(), Kind::Farm | Kind::Market | Kind::Well | Kind::Graveyard | Kind::Logistics))
            .map(at)
            .filter(|p| (p.0 - centre.0).hypot(p.1 - centre.1) > town + REMOTE_HOME && homes_at.iter().all(|h| (h.0 - p.0).hypot(h.1 - p.1) > REMOTE_HOME_NEAR))
            .collect();
        // (Not held back by the town's own houses waiting to be built.)
        if spare >= Kind::House.wood_cost() && !far_out.is_empty() && self.seek(Kind::House, |g| g.found_at(Kind::House, &far_out, (26.0, 110.0))) {
            return;
        }
        if afford(Kind::Warehouse) && room < pop as u32 * STORE_FOOD_DAYS && self.seek(Kind::Warehouse, |g| g.found_in_town(Kind::Warehouse, centre, (40.0, 110.0))) {
            return;
        }
        // A good whose stores are nine tenths full, or waiting at its makers
        // with no room left for it: a store that keeps the most of it - a
        // storage yard, or a barn - beside its makers, one site at a time
        // (owner, 2026-11-20: "if there are no empty places, new storage is
        // needed").
        if let Some((kind, makers)) = self.store_wanted()
            && afford(kind)
            && (makers.is_empty() || !self.seek(kind, |g| g.found_at(kind, &makers, (30.0, 90.0))))
            && self.seek(kind, |g| g.found_in_town(kind, centre, (40.0, 110.0)))
        {
            return;
        }
        // A tavern for every two hundred people and a market for a village
        // of some size, both where it is busiest.
        let homes: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_home() || b.kind() == Kind::TownHall).map(at).collect();
        // The first at ALEHOUSE_PEOPLE, as near the hall as it fits, before
        // any alehouse (the owner, 2026-11-24).
        let first_inn = of(Kind::Tavern) == 0;
        let tavern_due = pop >= if first_inn { ALEHOUSE_PEOPLE } else { (of(Kind::Tavern) + 1) * PEOPLE_PER_TAVERN };
        if afford(Kind::Tavern) && tavern_due && self.seek(Kind::Tavern, |g| if first_inn { g.found_by_hall(Kind::Tavern, centre) } else { g.found_at(Kind::Tavern, &homes, (48.0, 120.0)) }) {
            return;
        }
        // An alehouse among the houses with no inn within a walk, in a town
        // of ALEHOUSE_PEOPLE with a tavern.
        if afford(Kind::Alehouse) && !first_inn && pop >= ALEHOUSE_PEOPLE && self.seek(Kind::Alehouse, |g| g.found_alehouse()) {
            return;
        }
        // A fire brigade where houses stand out of reach of every other, in
        // a town of BRIGADE_PEOPLE.
        if afford(Kind::FireBrigade) && pop >= BRIGADE_PEOPLE && self.seek(Kind::FireBrigade, |g| g.found_brigade()) {
            return;
        }
        // A market for a neighbourhood that has none: MARKET_UNSERVED houses
        // or more within MARKET_CLUSTER of one another and none within
        // MARKET_REACH of a market get a stall among them, by the house with
        // the most of them about it - however many people the town has (the
        // owner, 2026-11-26; one for every 40 people before, which left
        // houses without). A stall on its own (the owner, 2026-11-25), tight
        // among the houses - on a kitchen garden if need be.
        if afford(Kind::Market) {
            let markets: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Market).map(at).collect();
            let within = |a: &(f32, f32), b: &(f32, f32), r: f32| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) <= r * r;
            let unserved: Vec<(f32, f32)> = homes.iter().filter(|h| !markets.iter().any(|m| within(m, h, MARKET_REACH))).copied().collect();
            let around = |h: &(f32, f32)| unserved.iter().filter(|o| within(h, o, MARKET_CLUSTER)).count();
            if let Some(h) = unserved.iter().max_by_key(|h| around(h)).copied().filter(|h| around(h) >= MARKET_UNSERVED)
                && self.seek(Kind::Market, |g| g.found_at(Kind::Market, &[h], (16.0, 40.0)))
            {
                return;
            }
        }
        // Once there is grain to grind, a mill out by the farms, and for
        // every mill a bakery in the village.
        let (mills, bakeries) = (of(Kind::Mill), of(Kind::Bakery));
        if afford(Kind::Mill) && self.grain >= MILL_MIN_GRAIN && mills <= bakeries && mills * PEOPLE_PER_MILL < pop && self.seek(Kind::Mill, |g| g.found_in_town(Kind::Mill, centre, (48.0, 140.0))) {
            return;
        }
        // Workshops stand by the stores they draw on.
        if afford(Kind::Bakery) && bakeries < mills && self.seek(Kind::Bakery, |g| g.found_in_town(Kind::Bakery, centre, (48.0, 120.0))) {
            return;
        }
        // A horse farm, once there is a mine for its horses to work.
        // (A horse farm is locked till a hay cutter stands, `Kind::requires`:
        // when one is wanted, the hay cutter first.)
        let horse_farm_wanted = of(Kind::Stable) == 0 && pop >= HORSE_PEOPLE && self.mines().count() > 0;
        if horse_farm_wanted && of(Kind::HayCutter) == 0 && afford(Kind::HayCutter) && self.seek(Kind::HayCutter, |g| g.found_lodge(Kind::HayCutter, centre, town)) {
            return;
        }
        if afford(Kind::Stable) && horse_farm_wanted && self.seek(Kind::Stable, |g| g.found_in_town(Kind::Stable, centre, (80.0, 160.0))) {
            return;
        }
        // A brewery, once there are people to drink and something to brew.
        if afford(Kind::Brewery) && of(Kind::Brewery) == 0 && pop >= BREWERY_PEOPLE && self.barley + self.honey + self.potatoes >= 40 && self.seek(Kind::Brewery, |g| g.found_in_town(Kind::Brewery, centre, (48.0, 120.0))) {
            return;
        }
        // A village of some size opens a coal mine and an iron mine, where
        // there is a seam within reach; and with iron in store, a smithy.
        // (The stone quarry first: coal and iron wait for it, `Kind::requires`.)
        for (kind, people) in [(Kind::Mine, STONE_MINE_PEOPLE), (Kind::CoalMine, COAL_MINE_PEOPLE), (Kind::IronMine, IRON_MINE_PEOPLE)] {
            // (No iron mine before a coal mine is marked: the owner, 2026-11-20.)
            // (A coal mine first: the iron mine's lock since 2026-11-27, the
            // owner - a charcoal burner counted from 2026-11-26.)
            let coal_first = kind != Kind::IronMine || of(Kind::CoalMine) > 0;
            if afford(kind) && of(kind) == 0 && pop >= people && coal_first && self.seek(kind, |g| g.found_mine(kind, centre)) {
                return;
            }
        }
        // With iron ore dug, a smelter by the iron mine (`found_smelter`) -
        // and a storage yard beside it at the same time, for its ore, coal
        // and iron.
        if afford(Kind::Smelter) && of(Kind::Smelter) == 0 && self.iron_ore >= SMITHY_MIN_IRON && self.seek(Kind::Smelter, |g| g.found_smelter()) {
            if let Some(s) = self.sites.last().and_then(|&s| self.buildings[s as usize].as_ref()).filter(|b| b.kind() == Kind::Smelter).map(at) {
                self.found_at(Kind::StorageYard, &[s], (30.0, 60.0));
            }
            return;
        }
        // While coal is short and the woodpile has wood to spare, a charcoal
        // burner at the forest's edge.
        // (And, while ore waits at the furnaces with no coal for them, one
        // more for each smelter.)
        // (A bakery's oven counts as a hearth: it bakes only with coal,
        // since 2026-12-01; a brick kiln and a potter's kiln too, firing
        // with coal since 2026-12-02.)
        let coal_short = self.coal < (hearths + of(Kind::Bakery) + of(Kind::TileKiln) + of(Kind::Potter)) as u32 * COAL_PER_HEARTH;
        let furnaces_wait = self.coal == 0 && self.iron_ore >= SMITHY_MIN_IRON && of(Kind::CharcoalBurner) <= of(Kind::Smelter);
        if afford(Kind::CharcoalBurner) && coal_short && spare >= KILN_WOOD * 2 && pop >= CHARCOAL_PEOPLE && (of(Kind::CharcoalBurner) * PEOPLE_PER_CHARCOAL <= pop || furnaces_wait) && self.seek(Kind::CharcoalBurner, |g| g.found_lodge(Kind::CharcoalBurner, centre, town)) {
            return;
        }
        // A smithy where tools are wanted and none is near (`found_smithy`).
        if afford(Kind::Smithy) && self.iron >= SMITHY_MIN_IRON && self.seek(Kind::Smithy, |g| g.found_smithy()) {
            return;
        }
        // Garrisons are the player's to raise. Once there is one, the
        // villagers set up the weaponsmith's, arrowsmith's and
        // leatherworker's to arm it, and in time an armory to keep the arms in.
        let have_stone = self.stone;
        let stone = |kind: Kind| have_stone >= kind.stone_cost();
        for (kind, garrisons) in [(Kind::Woodwright, &[Kind::Garrison][..]), (Kind::Weaponsmith, &[Kind::Garrison][..]), (Kind::Arrowsmith, &[Kind::Garrison][..]), (Kind::Leatherworker, &[Kind::Garrison][..])] {
            let wanted = garrisons.iter().any(|&g| of(g) > 0) && of(kind) == 0 && self.armament(kind).is_some() && (kind != Kind::Leatherworker || self.leather + self.hides > 0);
            if afford(kind) && stone(kind) && wanted && self.seek(kind, |g| g.found_smith(kind, centre)) {
                return;
            }
        }
        // The town plan: an industry short of its aim with every place filled
        // gets another workplace, while there are free hands to work it.
        // (A logistics center's temps are free hands too.)
        let jobless = self.npcs.iter().filter(|n| n.adult(day) && !n.guest && n.home != NONE && (n.job == NONE || n.temp)).count() as u32;
        for kind in self.plan_short() {
            if !(afford(kind) && stone(kind) && jobless >= kind.jobs() as u32) || (kind == Kind::Woodcutter && !more_foresters) {
                continue;
            }
            let founded = match kind {
                Kind::Woodcutter | Kind::Forager | Kind::Hunter | Kind::CharcoalBurner => self.seek(kind, |g| g.found_lodge(kind, centre, town)),
                Kind::IronMine => of(Kind::CoalMine) > 0 && self.seek(kind, |g| g.found_mine(kind, centre)),
                Kind::Mine | Kind::CoalMine => self.seek(kind, |g| g.found_mine(kind, centre)),
                Kind::Smelter => self.seek(Kind::Smelter, |g| g.found_smelter()),
                _ => self.seek(kind, |g| g.found_smith(kind, centre)),
            };
            if founded {
                return;
            }
        }
        // A hay cutter on open ground outside the town while the horses want
        // more hay than there is, one for every HORSES_PER_HAY_CUTTER horses.
        if afford(Kind::HayCutter) && !waiting(Kind::HayCutter) && self.clock.season() != crate::time::WINTER && self.stock(super::npc::Cargo::Hay) < self.hay_target() && (of(Kind::HayCutter) as u32) < 1 + self.horses / HORSES_PER_HAY_CUTTER && self.seek(Kind::HayCutter, |g| g.found_lodge(Kind::HayCutter, centre, town)) {
            return;
        }
        // A pig farm on open ground outside the town from PIG_PEOPLE people,
        // one more for every PIG_PEOPLE more, while there is grain to feed
        // pigs and the stores are short of meat.
        if afford(Kind::PigFarm) && !waiting(Kind::PigFarm) && pop >= PIG_PEOPLE * (of(Kind::PigFarm) as usize + 1) && super::npc::PIG_FEED.iter().any(|&c| self.stock(c) > 0) && self.stock(super::npc::Cargo::Meat) < self.capacity(super::npc::Cargo::Meat) / 2 && self.seek(Kind::PigFarm, |g| g.found_lodge(Kind::PigFarm, centre, town)) {
            return;
        }
        // A sheep farm on open ground outside the town, from SHEEP_PEOPLE
        // people, one more for every SHEEP_PEOPLE more, while wool is short.
        if afford(Kind::SheepFarm) && !waiting(Kind::SheepFarm) && pop >= SHEEP_PEOPLE * (of(Kind::SheepFarm) as usize + 1) && self.wool < WOOL_WANTED && self.seek(Kind::SheepFarm, |g| g.found_lodge(Kind::SheepFarm, centre, town)) {
            return;
        }
        // A spinner once there is wool or hemp to spin and people will have
        // nothing warm to wear by spring.
        if afford(Kind::Spinner) && of(Kind::Spinner) == 0 && (self.wool > 0 || self.hemp > 0) && self.undressed > 0 && self.seek(Kind::Spinner, |g| g.found_in_town(Kind::Spinner, centre, (48.0, 120.0))) {
            return;
        }
        // A weaver once there is yarn to weave and people will have nothing
        // warm to wear by spring.
        if afford(Kind::Weaver) && of(Kind::Weaver) == 0 && self.yarn >= WEAVER_YARN && self.undressed > 0 && self.seek(Kind::Weaver, |g| g.found_in_town(Kind::Weaver, centre, (48.0, 120.0))) {
            return;
        }
        // (The clay pit and brick kilns: up at the top, with the bricks.)
        // A potter, for the pottery a house of tier 2 wants (once the clay
        // pit stands: it is locked till then).
        if afford(Kind::Potter) && of(Kind::Potter) == 0 && shingled && self.seek(Kind::Potter, |g| g.found_in_town(Kind::Potter, centre, (48.0, 120.0))) {
            return;
        }
        // A tannery once a leatherworker stands, or a weaver and people with
        // nothing warm to wear (the leather for coats), and hides to tan:
        // the leatherworker is locked till it does (`Kind::requires`).
        if afford(Kind::Tannery) && of(Kind::Tannery) == 0 && (of(Kind::Leatherworker) > 0 || of(Kind::Weaponsmith) > 0 || (of(Kind::Weaver) > 0 && self.undressed > 0)) && self.hides > 0 && self.seek(Kind::Tannery, |g| g.found_in_town(Kind::Tannery, centre, (48.0, 120.0))) {
            return;
        }
        if afford(Kind::Armory) && stone(Kind::Armory) && of(Kind::Armory) == 0 && pop >= ARMORY_PEOPLE && of(Kind::Garrison) > 0 && self.seek(Kind::Armory, |g| g.found_in_town(Kind::Armory, centre, (48.0, 120.0))) {
            return;
        }
        // A carpenter's, once there are people for carts and stores for barrels.
        if afford(Kind::Carpenter) && of(Kind::Carpenter) == 0 && pop >= CARPENTER_PEOPLE && self.seek(Kind::Carpenter, |g| g.found_in_town(Kind::Carpenter, centre, (48.0, 120.0))) {
            return;
        }
        // (Not through `seek`: with fires enough it looks nowhere, and that is no reason to wait.)
        // (Its stone in store first: it takes no wood since 2026-11-27.)
        if afford(Kind::FirePit) && stone(Kind::FirePit) {
            self.found_fire();
        }
    }

    /// How far the town's homes reach from `centre`: homes filling a disc lie
    /// two thirds of its radius out on average. (Town houses counted with
    /// the houses, since 2026-11-28: their way out was summed but only the
    /// houses divided by, so from the first town house the town "reached"
    /// further than it did - past the build area by its second year, and no
    /// farm or lodge was founded again.)
    /// Never more than half way out of the build area `centre` lies in
    /// (`planner_at`; since 2026-11-28): houses go up beside the far lodges
    /// too, hamlets grow round them, and in two years the homes' mean way
    /// out was the build area's edge - with nothing "beyond the town" left
    /// in it for a farm or a lodge. The outer half stays theirs.
    pub fn town_reach(&self, centre: (f32, f32)) -> f32 {
        let out: Vec<f32> = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| ((b.pose.x - centre.0).powi(2) + (b.pose.y - centre.1).powi(2)).sqrt()).collect();
        let town = (out.iter().sum::<f32>() / out.len().max(1) as f32 * 1.5).max(60.0);
        let area = self.planner_at(centre.0, centre.1).and_then(|p| self.buildings[p as usize].as_ref()).map(|p| p.plan_reach());
        area.map_or(town, |area| town.min(area / 2.0))
    }

    /// A search for somewhere to found a `kind` (`search`) - unless the last
    /// one found nowhere and it is too soon to look again: SEEK_REST ticks,
    /// doubled with every search in a row that found nowhere, up to
    /// SEEK_DOUBLINGS times. Where there was no room a moment ago there
    /// seldom is now, and a search that finds nowhere costs as much as one
    /// that finds a place: in a town of 500, 3 to 4 ms of a tick for a
    /// fishing dock with no water in reach. A search not made counts as
    /// one that found nowhere. (Another search for the same kind in the
    /// same pass is the pass's own, and is made.)
    fn seek(&mut self, kind: Kind, search: impl FnOnce(&mut Game) -> bool) -> bool {
        let (now, (last, row)) = (self.clock.tick, self.sought[kind as usize]);
        if row > 0 && last != now && now < last + (SEEK_REST << (row - 1).min(SEEK_DOUBLINGS)) {
            return false;
        }
        let found = search(self);
        self.sought[kind as usize] = match found {
            true => (now, 0),
            false if last == now && row > 0 => (now, row),
            false => (now, row.saturating_add(1)),
        };
        found
    }

    /// The first settlers do not all crowd round the hall: while some build
    /// it, others mark out two houses, a fire pit and a woodcutter's beside it.
    fn found_start(&mut self, hall: u16) {
        let Some(centre) = self.buildings[hall as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return };
        for _ in 0..2 {
            self.found_house(centre, Kind::House);
        }
        for _ in 0..16 {
            let (ux, uy) = self.unit();
            let r = self.rng.range(48.0, 80.0);
            let pose = Pose { mirror: false, span: 0, kind: Kind::FirePit, x: (centre.0 + ux * r).floor() + 0.5, y: (centre.1 + uy * r).floor() + 0.5, dx: ux, dy: uy };
            if self.free_ground(&pose) && self.place(pose).is_ok() {
                break;
            }
        }
        self.found_lodge(Kind::Woodcutter, centre, 0.0);
    }

    /// Marks out a building near one of the anchors, `reach` pixels from it,
    /// on the busiest ground that still has room for it: door to the path.
    fn found_at(&mut self, kind: Kind, anchors: &[(f32, f32)], reach: (f32, f32)) -> bool {
        self.found_scored(kind, anchors, reach, &|_, _| 0.0)
    }

    /// Marks out a town building where it belongs (`quarter`): near its own
    /// kind and near the town hall - each a soft pull, so many points a pixel
    /// nearer (`PULL_KIN`, `PULL_TOWN`), weighed with how busy the ground is.
    /// The industry keeps together, the first of it just past the houses on
    /// the side toward the woodcutters and mines its goods come from;
    /// the armory goes by the industry; the food trades and barns by the
    /// farms, the houses and each other; any other building among the houses.
    /// The smiths (`works_iron`) have places of their own (`found_smithy`,
    /// `found_smith`) and are no anchor for the rest of the industry: one
    /// out by a far store or garrison does not draw the carpenter's after it.
    pub fn found_in_town(&mut self, kind: Kind, centre: (f32, f32), reach: (f32, f32)) -> bool {
        let at = |b: &Building| (b.pose.x, b.pose.y);
        let all = |test: &dyn Fn(Kind) -> bool| -> Vec<(f32, f32)> { self.buildings.iter().flatten().filter(|b| test(b.kind())).map(at).collect() };
        let homes = all(&|k| k.is_home() || k == Kind::TownHall);
        let industry = all(&|k| quarter(k) == Some(Quarter::Industry) && !works_iron(k));
        let from_hall = |p: &(f32, f32)| ((p.0 - centre.0).powi(2) + (p.1 - centre.1).powi(2)).sqrt();
        let kin = match quarter(kind) {
            Some(Quarter::Industry) if industry.is_empty() => {
                // The first: out from the hall toward where the wood, stone
                // and ore come from, just past the last houses that way (a
                // gap of 96 px ends them: farmhouses beyond do not count).
                let out = all(&|k| matches!(k, Kind::Woodcutter | Kind::CharcoalBurner | Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine));
                let n = out.len().max(1) as f32;
                let (dx, dy) = (out.iter().map(|p| p.0).sum::<f32>() / n - centre.0, out.iter().map(|p| p.1).sum::<f32>() / n - centre.1);
                let d = (dx * dx + dy * dy).sqrt();
                if out.is_empty() || d < 1.0 {
                    Vec::new()
                } else {
                    let (ux, uy) = (dx / d, dy / d);
                    let (mut edge, mut r) = (0.0, 0.0);
                    while r < edge + 96.0 && r < PULL_FAR * 2.0 {
                        let p = (centre.0 + ux * r, centre.1 + uy * r);
                        if homes.iter().any(|h| (h.0 - p.0).powi(2) + (h.1 - p.1).powi(2) < 40.0 * 40.0) {
                            edge = r;
                        }
                        r += 16.0;
                    }
                    vec![(centre.0 + ux * (edge + 48.0), centre.1 + uy * (edge + 48.0))]
                }
            }
            Some(Quarter::Industry | Quarter::Storage) => industry,
            Some(Quarter::Food) => all(&|k| k == Kind::Farm || k.is_home() || quarter(k) == Some(Quarter::Food)),
            None => Vec::new(),
        };
        // Looked for about its own kind; with none yet, about the houses.
        // (Or about the town planner whose turn it is: `plan_anchors`.)
        let anchors = self.plan_anchors(kind, if kin.is_empty() { homes.clone() } else { kin.clone() });
        let near = |pts: &[(f32, f32)], x: f32, y: f32| pts.iter().map(|p| ((p.0 - x).powi(2) + (p.1 - y).powi(2)).sqrt()).fold(PULL_FAR, f32::min);
        let pull = |x: f32, y: f32| -PULL_TOWN * from_hall(&(x, y)).min(PULL_FAR) - if kin.is_empty() { 0.0 } else { PULL_KIN * near(&kin, x, y) };
        !anchors.is_empty() && self.found_scored(kind, &anchors, reach, &pull)
    }

    /// A hauler (logistics center) where the most industry jobs are within
    /// LOGISTICS_GATHER - the workshops, mines, foresters, charcoal burners
    /// and smelters - and never within LOGISTICS_SPACING of another hauler,
    /// built or a site (the owner, 2026-11-22; before, among the industry,
    /// pulled toward the hall and the other haulers, so they bunched). With
    /// no industry yet, by the houses. False if nowhere fits: none is built.
    pub fn found_logistics(&mut self, centre: (f32, f32)) -> bool {
        let at = |b: &Building| (b.pose.x, b.pose.y);
        let works = |k: Kind| k != Kind::Logistics && (quarter(k) == Some(Quarter::Industry) || matches!(k, Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine | Kind::Woodcutter | Kind::CharcoalBurner | Kind::Smelter));
        let industry: Vec<((f32, f32), f32)> = self.buildings.iter().flatten().filter(|b| works(b.kind())).map(|b| (at(b), b.kind().jobs() as f32)).collect();
        let haulers: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Logistics).map(at).collect();
        let anchors: Vec<(f32, f32)> = if industry.is_empty() { self.buildings.iter().flatten().filter(|b| b.kind().is_home() || b.kind() == Kind::TownHall).map(at).collect() } else { industry.iter().map(|&(p, _)| p).collect() };
        let d2 = |p: &(f32, f32), x: f32, y: f32| (p.0 - x).powi(2) + (p.1 - y).powi(2);
        // (The jobs near outweigh any path's wear; nearer the hall decides
        // between spots with as many.)
        let pull = |x: f32, y: f32| {
            if haulers.iter().any(|h| d2(h, x, y) < LOGISTICS_SPACING * LOGISTICS_SPACING) {
                f32::NEG_INFINITY
            } else {
                let jobs: f32 = industry.iter().filter(|(p, _)| d2(p, x, y) < LOGISTICS_GATHER * LOGISTICS_GATHER).map(|&(_, j)| j).sum();
                jobs * PER_JOB - PULL_TOWN * d2(&centre, x, y).sqrt().min(PULL_FAR)
            }
        };
        // Along a road where it can (the owner, 2026-11-24): the best spot
        // facing a road among the industry, its front a little back from it,
        // against the best among the industry as before - a side along a road
        // worth LOGISTICS_ROADSIDE jobs more (`best_scored` counts it too).
        let roads = self.roads_near(&anchors, LOGISTICS_GATHER);
        let by_road = if roads.is_empty() { None } else { self.best_by_road(Kind::Logistics, &roads, &pull) };
        let among = if anchors.is_empty() { None } else { self.best_scored(Kind::Logistics, &anchors, (48.0, 120.0), &pull) };
        let best = [by_road, among].into_iter().flatten().max_by(|a, b| a.0.total_cmp(&b.0));
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// A building facing a road: from a point of road, out a little more
    /// than its depth to the front, in one of the eight ways, turned back to
    /// face the point - where it stands clear (`free_ground`) with a side
    /// along the road (`road_sides`), the best by `pull` (with the road's
    /// worth, as `best_scored` adds it), and its worth. None if none.
    fn best_by_road(&mut self, kind: Kind, roads: &[(f32, f32)], pull: &dyn Fn(f32, f32) -> f32) -> Option<(f32, Pose)> {
        let deep = kind.front();
        let mut best: Option<(f32, Pose)> = None;
        for _ in 0..96 {
            let (rx, ry) = roads[self.rng.below(roads.len() as u32) as usize];
            let a = self.rng.below(8) as f32 * std::f32::consts::FRAC_PI_4;
            let (ux, uy) = (a.cos(), a.sin());
            // (Clear of the road by the open ground left round a building.)
            let d = deep + self.rng.range(6.0, ROADSIDE_GAP as f32 + 2.0);
            let (x, y) = ((rx + ux * d).floor() + 0.5, (ry + uy * d).floor() + 0.5);
            let pose = Pose { mirror: self.rng.below(2) == 0, span: 0, kind, x, y, dx: -ux, dy: -uy };
            if self.over_water((rx, ry), (x, y)) {
                continue;
            }
            let worth = pull(x, y) + self.traffic(x, y) as f32 + roadside_worth(kind);
            if worth == f32::NEG_INFINITY || best.as_ref().is_some_and(|(most, _)| worth <= *most) {
                continue;
            }
            if self.free_ground(&pose) && self.road_sides(&pose) > 0 {
                best = Some((worth, pose));
            }
        }
        best
    }

    /// Road (`is_road`) within `reach` of any of the points: a point of it
    /// every ROAD_GRID px, at most ROAD_POINTS of them.
    fn roads_near(&mut self, around: &[(f32, f32)], reach: f32) -> Vec<(f32, f32)> {
        const ROAD_GRID: i32 = 8;
        const ROAD_POINTS: usize = 400;
        let w = &self.world;
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        let r = (reach as i32 / ROAD_GRID) * ROAD_GRID;
        for &(ax, ay) in around {
            let (gx, gy) = ((ax as i32 / ROAD_GRID) * ROAD_GRID, (ay as i32 / ROAD_GRID) * ROAD_GRID);
            for y in (gy - r..=gy + r).step_by(ROAD_GRID as usize) {
                for x in (gx - r..=gx + r).step_by(ROAD_GRID as usize) {
                    if !w.inside(x, y) || ((x - ax as i32).pow(2) + (y - ay as i32).pow(2)) as f32 > reach * reach || !seen.insert((x, y)) {
                        continue;
                    }
                    let i = w.idx(x as usize, y as usize);
                    if is_road(w.ground[i], w.wear[i]) {
                        out.push((x as f32 + 0.5, y as f32 + 0.5));
                    }
                }
            }
        }
        // (A fair share of them, if there are many.)
        while out.len() > ROAD_POINTS {
            let k = self.rng.below(out.len() as u32) as usize;
            out.swap_remove(k);
        }
        out
    }

    /// A building as near the hall as it fits: rings out from it, the
    /// nearest spot tried in the first ring with room. False if none has.
    pub fn found_by_hall(&mut self, kind: Kind, centre: (f32, f32)) -> bool {
        let pull = |x: f32, y: f32| -1000.0 * (x - centre.0).hypot(y - centre.1);
        // (Each ring looked over three times before the next: a ring with
        // little room left - a barn and a yard by the hall since 2026-11-29 -
        // was passed over on one look as often as one time in four.)
        [(20.0, 45.0), (45.0, 70.0), (70.0, 100.0), (100.0, 140.0), (140.0, 200.0)].into_iter().any(|reach| (0..3).any(|_| self.found_scored(kind, &[centre], reach, &pull)))
    }

    /// An alehouse where the lived-in houses with no inn within a walk
    /// stand thickest - the most of them within ALEHOUSE_GATHER, and
    /// ALEHOUSE_HOUSES at least within ALEHOUSE_NEAR - and never within
    /// ALEHOUSE_SPACING of another tavern or alehouse, built or a site (the
    /// owner, 2026-11-22; before, beside any such house, where the ground
    /// was most worn). False if nowhere fits.
    pub fn found_alehouse(&mut self) -> bool {
        let at = |b: &Building| (b.pose.x, b.pose.y);
        let dry: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home() && b.residents > 0 && b.needs & super::content::TAVERN_BIT == 0).map(at).collect();
        if dry.len() < ALEHOUSE_HOUSES {
            return false;
        }
        let inns: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_inn()).map(at).collect();
        let within = |pts: &[(f32, f32)], x: f32, y: f32, r: f32| pts.iter().filter(|p| (p.0 - x).powi(2) + (p.1 - y).powi(2) < r * r).count();
        // (A house's worth outweighs any path's wear: the wear decides only
        // between spots as thick with houses.)
        let pull = |x: f32, y: f32| {
            if within(&inns, x, y, ALEHOUSE_SPACING) > 0 || within(&dry, x, y, ALEHOUSE_NEAR) < ALEHOUSE_HOUSES {
                f32::NEG_INFINITY
            } else {
                within(&dry, x, y, ALEHOUSE_GATHER) as f32 * 100_000.0
            }
        };
        self.found_scored(Kind::Alehouse, &dry, (30.0, 90.0), &pull)
    }

    /// A fire brigade where the most houses out of every brigade's reach
    /// (built or a site) stand within BRIGADE_REACH of it - BRIGADE_HOUSES
    /// of them at least. False if there are too few, or nowhere fits.
    pub fn found_brigade(&mut self) -> bool {
        let at = |b: &Building| (b.pose.x, b.pose.y);
        let within = |pts: &[(f32, f32)], x: f32, y: f32| pts.iter().filter(|p| (p.0 - x).powi(2) + (p.1 - y).powi(2) < BRIGADE_REACH * BRIGADE_REACH).count();
        let brigades: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::FireBrigade).map(at).collect();
        let bare: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(at).filter(|h| within(&brigades, h.0, h.1) == 0).collect();
        if bare.len() < BRIGADE_HOUSES {
            return false;
        }
        // (A house's worth outweighs any path's wear.)
        let pull = |x: f32, y: f32| match within(&bare, x, y) {
            n if n < BRIGADE_HOUSES => f32::NEG_INFINITY,
            n => n as f32 * 100_000.0,
        };
        self.found_scored(Kind::FireBrigade, &bare, (30.0, 90.0), &pull)
    }

    /// A smithy where its tools are wanted (the owner, 2026-11-23; before,
    /// beside a smelter, and one for every 150 people): 40-100 px from a
    /// store that takes tools and iron - its smiths cart iron from the
    /// nearest store and tools to it, and the haulers carry them on from
    /// there - where the most places of work that use tools, with no smithy
    /// within SMITHY_GATHER of them, stand within SMITHY_GATHER. Never
    /// within SMITHY_SPACING of another smithy, built or a site; and after
    /// the first only where SMITHY_PLACES such places stand together. False
    /// if nowhere fits: none is built.
    pub fn found_smithy(&mut self) -> bool {
        use super::npc::Cargo;
        let at = |b: &Building| (b.pose.x, b.pose.y);
        let d2 = |p: &(f32, f32), x: f32, y: f32| (p.0 - x).powi(2) + (p.1 - y).powi(2);
        let takes = |k: Kind| k.store_room(Cargo::Tools as usize) > 0 && k.store_room(Cargo::Iron as usize) > 0;
        let stores: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.built && takes(b.kind())).map(at).collect();
        let smithies: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Smithy).map(at).collect();
        // The places of work that want tools and have no smithy near.
        let bare: Vec<((f32, f32), u32)> = self
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.kind().uses_tools())
            .map(|b| (at(b), b.jobs() as u32))
            .filter(|(p, _)| smithies.iter().all(|s| d2(s, p.0, p.1) >= SMITHY_GATHER * SMITHY_GATHER))
            .collect();
        let least = if smithies.is_empty() { 0 } else { SMITHY_PLACES };
        if stores.is_empty() || bare.iter().map(|&(_, places)| places).sum::<u32>() < least {
            return false;
        }
        // (A place of work's worth outweighs any path's wear.)
        let pull = |x: f32, y: f32| {
            let places: u32 = bare.iter().filter(|(p, _)| d2(p, x, y) < SMITHY_GATHER * SMITHY_GATHER).map(|&(_, places)| places).sum();
            if places < least || smithies.iter().any(|s| d2(s, x, y) < SMITHY_SPACING * SMITHY_SPACING) { f32::NEG_INFINITY } else { places as f32 * 100_000.0 }
        };
        self.found_scored(Kind::Smithy, &stores, (40.0, 100.0), &pull)
    }

    /// A weaponsmith or an arrowsmith by those it arms (the owner,
    /// 2026-11-23; before, beside a smelter): its smiths cart what they
    /// make to the nearest garrison gathering it. 40-120 px from a
    /// swordsmen's garrison (a weaponsmith) or an archery range (an
    /// arrowsmith) with none of its kind within SMITH_NEAR, as near it as
    /// there is room, on the hall's side rather than the far one; an
    /// arrowsmith then by a tower, ballista or arrow supply with none within
    /// SMITH_NEAR_WALL; with each of those served, by any such garrison;
    /// and with none standing, with the industry (`found_in_town`).
    pub fn found_smith(&mut self, kind: Kind, centre: (f32, f32)) -> bool {
        let (users, more): (&[Kind], &[Kind]) = match kind {
            Kind::Woodwright => (&[Kind::Garrison], &[]),
            Kind::Weaponsmith => (&[Kind::Garrison], &[]),
            Kind::Arrowsmith => (&[Kind::Garrison], &[Kind::Tower, Kind::Ballista, Kind::ArrowSupply]),
            _ => return self.found_in_town(kind, centre, (48.0, 120.0)),
        };
        let d = |p: &(f32, f32), x: f32, y: f32| ((p.0 - x).powi(2) + (p.1 - y).powi(2)).sqrt();
        let all = |kinds: &[Kind]| -> Vec<(f32, f32)> { self.buildings.iter().flatten().filter(|b| kinds.contains(&b.kind())).map(|b| (b.pose.x, b.pose.y)).collect() };
        let smiths = all(&[kind]);
        let bare = |kinds: &[Kind], near: f32| -> Vec<(f32, f32)> { all(kinds).into_iter().filter(|p| smiths.iter().all(|s| d(s, p.0, p.1) >= near)).collect() };
        let Some(anchors) = [bare(users, SMITH_NEAR), bare(more, SMITH_NEAR_WALL), all(users)].into_iter().find(|a| !a.is_empty()) else {
            return self.found_in_town(kind, centre, (48.0, 120.0));
        };
        let pull = |x: f32, y: f32| -PULL_KIN * anchors.iter().map(|p| d(p, x, y)).fold(f32::MAX, f32::min) - PULL_TOWN * d(&centre, x, y);
        self.found_scored(kind, &anchors, (40.0, 120.0), &pull)
    }

    /// A smelter by an iron mine: midway to the nearest coal mine on its
    /// bank within SMELTER_COAL_NEAR of it, else beside the iron mine alone
    /// (the owner, 2026-11-22; before, anywhere 40-100 px from an iron mine).
    /// False with no iron mine built, or nowhere to put it.
    pub fn found_smelter(&mut self) -> bool {
        let mines = |k: Kind| -> Vec<(f32, f32)> { self.buildings.iter().flatten().filter(|b| b.built && b.kind() == k).map(|b| (b.pose.x, b.pose.y)).collect() };
        let (iron, coal) = (mines(Kind::IronMine), mines(Kind::CoalMine));
        let d = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        // Each iron mine with its coal mine - a lone one with itself.
        let pairs: Vec<((f32, f32), (f32, f32))> = iron
            .iter()
            .map(|&i| {
                let near = coal.iter().copied().filter(|&c| d(i, c) < SMELTER_COAL_NEAR && !self.over_water(i, c));
                (i, near.min_by(|&a, &b| d(i, a).total_cmp(&d(i, b))).unwrap_or(i))
            })
            .collect();
        // Looked for about each iron mine and each pair's midpoint, nearest
        // the further mine of a pair.
        let anchors: Vec<(f32, f32)> = pairs.iter().flat_map(|&(i, c)| [i, ((i.0 + c.0) / 2.0, (i.1 + c.1) / 2.0)]).collect();
        let pull = |x: f32, y: f32| -PULL_KIN * pairs.iter().map(|&(i, c)| d(i, (x, y)).max(d(c, (x, y)))).fold(f32::MAX, f32::min);
        !anchors.is_empty() && self.found_scored(Kind::Smelter, &anchors, (40.0, 100.0), &pull)
    }

    /// `found_at`, with `pull` added to how busy a place is (a spot it puts
    /// at minus infinity is not taken).
    /// An arrow tower among the houses where they stand thickest (the most
    /// others within 80 px), beside them, none within TOWER_APART of a tower.
    fn found_tower(&mut self) -> bool {
        let homes: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x, b.pose.y)).collect();
        let towers: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Tower).map(|b| (b.pose.x, b.pose.y)).collect();
        let clear = |x: f32, y: f32| towers.iter().all(|t| (t.0 - x).hypot(t.1 - y) >= TOWER_APART);
        let mut thick: Vec<(usize, (f32, f32))> = homes.iter().filter(|h| clear(h.0, h.1)).map(|&(x, y)| (homes.iter().filter(|h| (h.0 - x).hypot(h.1 - y) < 80.0).count(), (x, y))).collect();
        thick.sort_by(|a, b| b.0.cmp(&a.0));
        let anchors: Vec<(f32, f32)> = thick.iter().take(4).map(|t| t.1).collect();
        if anchors.is_empty() {
            return false;
        }
        // (The thick of the town has no room as a rule: the nearest spot
        // free, out to 140 px.)
        let (cx, cy) = (anchors.iter().map(|a| a.0).sum::<f32>() / anchors.len() as f32, anchors.iter().map(|a| a.1).sum::<f32>() / anchors.len() as f32);
        self.found_scored(Kind::Tower, &anchors, (20.0, 140.0), &|x, y| if clear(x, y) { -(x - cx).hypot(y - cy) * 100.0 } else { f32::NEG_INFINITY })
    }

    fn found_scored(&mut self, kind: Kind, anchors: &[(f32, f32)], reach: (f32, f32), pull: &dyn Fn(f32, f32) -> f32) -> bool {
        let best = self.best_scored(kind, anchors, reach, pull);
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// `found_scored`'s choice, and its worth, not yet placed.
    fn best_scored(&mut self, kind: Kind, anchors: &[(f32, f32)], reach: (f32, f32), pull: &dyn Fn(f32, f32) -> f32) -> Option<(f32, Pose)> {
        let mut best: Option<(f32, Pose)> = None;
        for _ in 0..48.min(anchors.len() * 48) {
            let (ax, ay) = anchors[self.rng.below(anchors.len() as u32) as usize];
            let (ux, uy) = self.unit();
            let r = self.rng.range(reach.0, reach.1);
            let (x, y) = ((ax + ux * r).floor() + 0.5, (ay + uy * r).floor() + 0.5);
            let (dx, dy) = self.face_path(x, y);
            let pose = Pose { mirror: false, span: 0, kind, x, y, dx, dy };
            // On the same bank as what it is put by.
            if self.over_water((ax, ay), (x, y)) {
                continue;
            }
            // (A spot the pull rules out is looked at no closer: fitting a
            // building in against its neighbour is most of the work, and of
            // the spots tried for a smithy, an alehouse or a fire brigade
            // nine in ten are ruled out.)
            if pull(x, y) == f32::NEG_INFINITY {
                continue;
            }
            // A mill, and a well, go on the water if they can.
            let wheel = match kind {
                Kind::Mill => self.world.river_near(x, y, MILL_WATER),
                Kind::Well => self.water_distance(x, y, WELL_SOURCE + 1.0) <= WELL_SOURCE,
                _ => false,
            };
            let busy = self.traffic(x, y) + if wheel { 100_000 } else { 0 };
            // Built tight against a neighbour, side or back to it - most
            // square to it, some a little askew: every town building (the
            // owner, 2026-11-23; until then the bakery, smithy, brewery,
            // carpenter's, mill and barn) but a market stall, a well, a fire
            // pit and a mill on its wheel. (A storage yard too since
            // 2026-12-01: in the owner's own town his yards stood against
            // the mines and workshops they served, as his barns did.)
            let tight = !wheel && !matches!(kind, Kind::Market | Kind::Well | Kind::FirePit);
            let snug = if tight { self.snug(pose) } else { None };
            // (A hauler is weighed where it was put too, if it stands there:
            // tight against a neighbour may take it off its road.)
            let as_put = (snug.is_none() || kind == Kind::Logistics) && self.free_ground(&pose);
            let options = snug.map(|snug| (busy * 2 + 1, snug, false)).into_iter().chain(as_put.then_some((busy, pose, snug.is_none())));
            for (busy, pose, alone) in options {
                // (A spot the pull rules out is no choice at all.) A hauler with
                // a side along a road before any without (the owner, 2026-11-24).
                let roadside = if roadside_worth(kind) > 0.0 && self.road_sides(&pose) > 0 { roadside_worth(kind) } else { 0.0 };
                // (A store on its own only when no spot has a neighbour: `STORE_ALONE`.)
                let lone = if alone && matches!(kind, Kind::Warehouse | Kind::StorageYard) { STORE_ALONE } else { 0.0 };
                let worth = busy as f32 + pull(pose.x, pose.y) + roadside - lone;
                if worth == f32::NEG_INFINITY {
                    continue;
                }
                if best.as_ref().is_none_or(|(most, _)| worth > *most) {
                    best = Some((worth, pose));
                }
            }
        }
        best
    }

    /// How many sides of a building's outline (the box round all its parts)
    /// run along a road: at least half of the side with road (`is_road`)
    /// within ROADSIDE_GAP px outside it.
    pub fn road_sides(&self, pose: &Pose) -> usize {
        let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for p in pose.parts() {
            let (hw, hd) = match p.shape {
                Shape::Rect(hw, hd) => (hw, hd),
                Shape::Disc(r) | Shape::Oct(r) => (r, r),
            };
            (u0, u1, v0, v1) = (u0.min(p.u - hw), u1.max(p.u + hw), v0.min(p.v - hd), v1.max(p.v + hd));
        }
        let w = &self.world;
        let road = |(x, y): (f32, f32)| {
            let (x, y) = (x as i32, y as i32);
            w.inside(x, y) && is_road(w.ground[w.idx(x as usize, y as usize)], w.wear[w.idx(x as usize, y as usize)])
        };
        // Each side: points along it every 2 px, and whether any spot just
        // outside it, out to ROADSIDE_GAP, is road.
        let side = |from: (f32, f32), to: (f32, f32), out: (f32, f32)| {
            let len = (to.0 - from.0).hypot(to.1 - from.1);
            let steps = (len / 2.0).ceil().max(1.0) as usize;
            let on = (0..=steps)
                .filter(|&k| {
                    let t = k as f32 / steps as f32;
                    let (u, v) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
                    (1..=ROADSIDE_GAP).any(|d| road(pose.world(u + out.0 * d as f32, v + out.1 * d as f32)))
                })
                .count();
            on * 2 >= steps + 1
        };
        [((u0, v1), (u1, v1), (0.0, 1.0)), ((u0, v0), (u1, v0), (0.0, -1.0)), ((u0, v0), (u0, v1), (-1.0, 0.0)), ((u1, v0), (u1, v1), (1.0, 0.0))]
            .into_iter()
            .filter(|&(a, b, out)| side(a, b, out))
            .count()
    }

    /// A mine on a seam within a walk of the hall, if one can be found.
    fn found_mine(&mut self, kind: Kind, centre: (f32, f32)) -> bool {
        let Some(ore) = kind.quarries() else { return false };
        // The free nodes of that ore within a walk, nearest first.
        let far = |&&(x, y, _): &&(f32, f32, u8)| (x - centre.0).powi(2) + (y - centre.1).powi(2);
        let reach = if kind == Kind::IronMine { IRON_SEARCH } else { MINE_SEARCH };
        let mut nodes: Vec<(f32, f32, u8)> = self.world.nodes.iter().filter(|n| n.2 == ore && far(n) < reach * reach).copied().collect();
        nodes.sort_by(|a, b| far(&a).total_cmp(&far(&b)));
        for (x, y, _) in nodes {
            if self.node_at(kind, x, y).is_none_or(|(_, taken)| taken) {
                continue;
            }
            for (dx, dy) in DIRS {
                let len = ((dx * dx + dy * dy) as f32).sqrt();
                let pose = Pose { mirror: false, span: 0, kind, x: x.floor() + 0.5, y: y.floor() + 0.5, dx: dx as f32 / len, dy: dy as f32 / len };
                if self.free_ground(&pose) {
                    return self.place(pose).is_ok();
                }
            }
        }
        false
    }

    /// A fishing dock on the nearest bank that can be found: the hut on dry
    /// land, the pier out over the water.
    pub fn found_dock(&mut self, centre: (f32, f32)) -> bool {
        let docks: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Dock).map(|b| (b.pose.x, b.pose.y)).collect();
        for _ in 0..60 {
            let (ux, uy) = self.unit();
            let r = self.rng.range(60.0, DOCK_SEARCH);
            let (x, y) = ((centre.0 + ux * r).floor() + 0.5, (centre.1 + uy * r).floor() + 0.5);
            // Away from the other docks, which would share the fish.
            if docks.iter().any(|d| (d.0 - x).powi(2) + (d.1 - y).powi(2) < DOCK_SPACING * DOCK_SPACING) {
                continue;
            }
            let pose = self.fit_dock(Pose { mirror: false, span: 0, kind: Kind::Dock, x, y, dx: 0.0, dy: 1.0 });
            if self.dock_water(&pose) > 0 && self.free_ground(&pose) {
                return self.place(pose).is_ok();
            }
        }
        false
    }

    /// A clay pit at the shore nearest the town hall where there is room for
    /// one, inside any planner's build area: its pit toward the water, its
    /// door inland. No shore with room in any area: none (the owner,
    /// 2026-11-30: a clay pit stands by water; till then, with no shore
    /// within 1,280 px of the hall, one went by the town, among the farms).
    pub fn found_clay_pit(&mut self, centre: (f32, f32)) -> bool {
        let shore = {
            let w = &self.world;
            let wet = |x: i32, y: i32| w.inside(x, y) && is_water(w.ground[w.idx(x as usize, y as usize)]);
            let areas: Vec<(i32, i32, i32)> = self.buildings.iter().flatten().filter(|b| b.zone[0] > 0 && Self::plans(b)).map(|b| (b.pose.x as i32, b.pose.y as i32, b.plan_reach() as i32)).collect();
            // (One spot of shore to each CLAY_SHORE_CELL square, the nearest
            // the hall: the tries spread along the shore.)
            let mut cells: std::collections::BTreeMap<(i32, i32), (i64, i32, i32)> = std::collections::BTreeMap::new();
            for (ax, ay, r) in areas {
                for y in ((ay - r) & !3..=ay + r).step_by(4) {
                    for x in ((ax - r) & !3..=ax + r).step_by(4) {
                        if (x - ax).pow(2) + (y - ay).pow(2) > r * r || !w.inside(x, y) || wet(x, y) || ![(4, 0), (-4, 0), (0, 4), (0, -4)].iter().any(|&(dx, dy)| wet(x + dx, y + dy)) {
                            continue;
                        }
                        let d2 = (x as i64 - centre.0 as i64).pow(2) + (y as i64 - centre.1 as i64).pow(2);
                        let cell = cells.entry((x.div_euclid(CLAY_SHORE_CELL), y.div_euclid(CLAY_SHORE_CELL))).or_insert((d2, x, y));
                        if d2 < cell.0 {
                            *cell = (d2, x, y);
                        }
                    }
                }
            }
            let mut shore: Vec<(i64, i32, i32)> = cells.into_values().collect();
            shore.sort_unstable();
            shore
        };
        // The pit's middle CLAY_INLAND px from the shore, its dug end toward
        // the water: that end reaches 27 px behind its middle (the square pit,
        // since 2026-11-20), so 3 or 9 px are left between it and the shore.
        // (At 24 px, as for the round pit before, it stood out over the water
        // nearly everywhere, and from 2026-11-26 till 2026-11-30 the pit went
        // by the town instead - among the farms.)
        let wet = |x: f32, y: f32| self.world.inside(x as i32, y as i32) && is_water(self.world.ground[self.world.idx(x as usize, y as usize)]);
        for &(_, x, y) in shore.iter().take(CLAY_SHORE_TRIES) {
            for (dx, dy) in DIRS {
                let len = ((dx * dx + dy * dy) as f32).sqrt();
                let (ux, uy) = (dx as f32 / len, dy as f32 / len);
                for inland in CLAY_INLAND {
                    let (px, py) = ((x as f32 + ux * inland).floor() + 0.5, (y as f32 + uy * inland).floor() + 0.5);
                    if wet(px, py) {
                        continue;
                    }
                    let pose = Pose { mirror: false, span: 0, kind: Kind::ClayPit, x: px, y: py, dx: ux, dy: uy };
                    if self.free_ground(&pose) {
                        return self.place(pose).is_ok();
                    }
                }
            }
        }
        false
    }

    /// How much water a fishery's pier would stand over, on water wide
    /// enough to fish (0 if none).
    fn dock_water(&self, pose: &Pose) -> usize {
        let (ux, uy) = (-pose.dx, -pose.dy);
        let at = |r: i32| ((pose.x + ux * r as f32) as i32, (pose.y + uy * r as f32) as i32);
        let wet = |&r: &i32| {
            let (px, py) = at(r);
            self.world.inside(px, py) && is_water(self.world.ground[self.world.idx(px as usize, py as usize)])
        };
        let count = (4..22).filter(wet).count();
        let wide = (4..22).find(wet).is_some_and(|r| self.water_at_least(at(r), DOCK_WATER));
        if wide { count } else { 0 }
    }

    /// A fishery turned to the water - for the player as for the villagers:
    /// its pier straight out from the shore the way with the most water,
    /// the first way of those where it can stand; its door to the land.
    pub fn fit_dock(&self, pose: Pose) -> Pose {
        let mut ways: Vec<(usize, Pose)> = DIRS
            .iter()
            .map(|&(dx, dy)| {
                let len = ((dx * dx + dy * dy) as f32).sqrt();
                let turned = Pose { dx: -dx as f32 / len, dy: -dy as f32 / len, ..pose };
                (self.dock_water(&turned), turned)
            })
            .filter(|w| w.0 > 0)
            .collect();
        ways.sort_by_key(|w| std::cmp::Reverse(w.0));
        let best = ways.iter().find(|w| self.check_place(&w.1).is_ok()).or(ways.first()).map_or(pose, |w| w.1);
        self.fit_layout(best)
    }

    /// Is the water at a pixel one body of at least `least` pixels?
    fn water_at_least(&self, (x, y): (i32, i32), least: usize) -> bool {
        let w = &self.world;
        let n = w.size as i32;
        let mut seen = std::collections::HashSet::from([(x, y)]);
        let mut stack = vec![(x, y)];
        while let Some((x, y)) = stack.pop() {
            for (px, py) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if px >= 0 && py >= 0 && px < n && py < n && is_water(w.ground[w.idx(px as usize, py as usize)]) && seen.insert((px, py)) {
                    if seen.len() >= least {
                        return true;
                    }
                    stack.push((px, py));
                }
            }
        }
        false
    }

    /// A warehouse where it saves the most walking: by one of the given
    /// places goods come from (farms, lodges, mines, workshops), beside a
    /// well-used path, and well away from the stores there already are.
    fn found_warehouse(&mut self, kind: Kind, producers: &[(f32, f32)], stores: &[(f32, f32)]) -> bool {
        if producers.is_empty() {
            return false;
        }
        let mut best: Option<(f32, Pose)> = None;
        for _ in 0..32 {
            let (ax, ay) = producers[self.rng.below(producers.len() as u32) as usize];
            let (ux, uy) = self.unit();
            let r = self.rng.range(48.0, 110.0);
            let (x, y) = ((ax + ux * r).floor() + 0.5, (ay + uy * r).floor() + 0.5);
            let (dx, dy) = self.face_path(x, y);
            let pose = Pose { mirror: false, span: 0, kind, x, y, dx, dy };
            // On the same bank as what it serves.
            if self.over_water((ax, ay), (x, y)) {
                continue;
            }
            // Set in tight beside what stands nearest, as the town's other
            // buildings are (`snug`; the owner's town, 2026-12-01: its
            // stores stood 2 px from the next building in the mean, the
            // villagers' 13 - three of nineteen with nothing within 80 px,
            // out in the fields). Where nothing is near enough, where it
            // was put.
            let (pose, lone) = match self.snug(pose) {
                Some(snug) => (snug, 0.0),
                None if self.free_ground(&pose) => (pose, STORE_ALONE),
                None => continue,
            };
            let nearest_store = stores.iter().map(|s| ((s.0 - pose.x).powi(2) + (s.1 - pose.y).powi(2)).sqrt()).fold(f32::MAX, f32::min);
            let worth = self.traffic(pose.x, pose.y) as f32 + nearest_store.min(300.0) * 4.0 - lone;
            if best.as_ref().is_none_or(|(most, _)| worth > *most) {
                best = Some((worth, pose));
            }
        }
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// A house where people want to live: beside the most travelled paths,
    /// with easy going to work and to everything else, and not far from the
    /// houses already standing. Houses go up in rows - the next plot along a
    /// row, or the row across the street from one - so the town grows in
    /// streets; failing that, a free plot by any house, door to the path.
    fn found_house(&mut self, centre: (f32, f32), kind: Kind) -> bool {
        // (When it is a town planner's turn for the homes: about it, and
        // the houses and docks in its build area.)
        let turn = self.planner_turn(kind).map(|(planner, _)| planner);
        let anchors: Vec<(Pose, f32)> = self
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.as_ref().map(|b| (i as u16, b)))
            .filter(|&(i, b)| match turn {
                Some(planner) => i == planner || ((b.kind().is_home() || b.kind() == Kind::Dock) && self.planner_at(b.pose.x, b.pose.y) == turn),
                None => b.kind().is_home() || matches!(b.kind(), Kind::TownHall | Kind::Dock),
            })
            .map(|(_, b)| (b.pose, if b.kind().is_home() { b.kind().radius() + kind.radius() * 0.5 + 4.0 } else { 52.0 }))
            .collect();
        // (A town house: two looks in three about one of its own kind, so
        // that their blocks grow. Looked for about any home as a cottage
        // is, among a hundred cottages a plot beside another town house was
        // seldom looked at, and each stood alone: 2026-11-29.)
        let own: Vec<usize> = if kind == Kind::TownHouse { (0..anchors.len()).filter(|&i| anchors[i].0.kind == kind).collect() } else { Vec::new() };
        let mut best: Option<(f32, Pose)> = None;
        let most = row_max(kind);
        for k in 0..48 {
            let pick = if k % 3 != 0 && !own.is_empty() { own[self.rng.below(own.len() as u32) as usize] } else { self.rng.below(anchors.len() as u32) as usize };
            let (anchor, clear) = anchors[pick];
            // (Blocks of their own kind: cottages with cottages, town houses
            // with town houses.)
            let in_row = anchor.kind == kind && k % 3 != 0;
            let mut back = false;
            let pose = if in_row {
                // Along the row either way; behind it, back to back, the
                // block's other row; or across the street, facing it - a new
                // block, turned a little against this one (the owner,
                // 2026-11-23). A block that is full goes on past a gap: a
                // cross street.
                let (along, across) = match self.rng.below(4) {
                    0 => (row_plot(kind, kind), 0.0),
                    1 => (-row_plot(kind, kind), 0.0),
                    2 => (0.0, -row_back(kind, kind)),
                    _ => (0.0, row_street(kind, kind)),
                };
                back = across < 0.0;
                let along = if along != 0.0 && self.row_length(&anchor) >= most { along + along.signum() * ROW_GAP } else { along };
                let (x, y) = anchor.world(along, across);
                let turn = if across != 0.0 { -1.0 } else { 1.0 };
                let (dx, dy) = (anchor.dx * turn, anchor.dy * turn);
                let (dx, dy) = if across > 0.0 { self.skew((dx, dy)) } else { (dx, dy) };
                let pose = Pose { mirror: false, span: 0, kind, x: x.floor() + 0.5, y: y.floor() + 0.5, dx, dy };
                // (A block of town houses: the one turned across its end,
                // which goes before its other plots as its other row does.)
                let turned = self.corner_house(&pose);
                back |= turned.is_some();
                turned.unwrap_or(pose)
            } else {
                let (ux, uy) = self.unit();
                let r = clear + self.rng.range(0.0, 8.0);
                let (x, y) = ((anchor.x + ux * r).floor() + 0.5, (anchor.y + uy * r).floor() + 0.5);
                let (dx, dy) = self.face_path(x, y);
                let (dx, dy) = self.skew((dx, dy));
                Pose { mirror: false, span: 0, kind, x, y, dx, dy }
            };
            // A plot between two blocks would join them: never into one
            // longer than a block (`row_max`).
            if in_row && self.row_length(&pose) > most {
                continue;
            }
            let (x, y) = (pose.x, pose.y);
            // Foot traffic close by counts for most; being in a row for a
            // good deal; being near the middle of the village for a little.
            let far = ((x - centre.0).powi(2) + (y - centre.1).powi(2)).sqrt();
            let neighbours = anchors.iter().filter(|(a, _)| (a.x - x).powi(2) + (a.y - y).powi(2) < NEIGHBOURHOOD * NEIGHBOURHOOD).count();
            // (A block's other row, behind this one, before a new block
            // across the street: there the trodden street counts for the
            // plot, and towns went up in facing rows with few backs.)
            let worth = self.traffic(x, y) as f32 + if in_row { ROW_WORTH } else { 0.0 } + if back { BACK_WORTH } else { 0.0 } + neighbours as f32 * NEIGHBOUR_WORTH - far * 2.0;
            if best.as_ref().is_none_or(|(most, _)| worth > *most) && self.free_ground(&pose) {
                best = Some((worth, pose));
            }
        }
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// The free plot beside a house that (x, y) is close to - within
    /// SNAP_REACH: the next one along its row (past a cross street if the row
    /// is full), or across the street, door to door. For the player's house
    /// tool; away from any such plot the house goes where it is put.
    /// Only while the player has turned it the row's way (to within
    /// SNAP_TURN of a quarter turn of it): turned away it goes free, turned
    /// back it snaps again - it is never turned for the player.
    /// Sites count as houses (a row can be marked out ahead of its builders).
    pub fn plot_beside_house(&self, kind: Kind, x: f32, y: f32, angle: f32) -> Option<Pose> {
        use std::f32::consts::FRAC_PI_2;
        let near = |b: &&Building| b.kind().is_home() && (b.pose.x - x).powi(2) + (b.pose.y - y).powi(2) < (2.0 * ROW_STREET + 12.0).powi(2);
        let mut best: Option<(f32, Pose)> = None;
        for b in self.buildings.iter().flatten().filter(near) {
            let p = b.pose;
            let (plot, street) = (row_plot(p.kind, kind), row_street(p.kind, kind));
            for (along, across) in [(plot, 0.0), (-plot, 0.0), (0.0, street)] {
                let along = if along != 0.0 && self.row_length(&p) >= row_max(p.kind) { along + along.signum() * ROW_GAP } else { along };
                let (px, py) = p.world(along, across);
                let turn = if across > 0.0 { -1.0 } else { 1.0 };
                let row = (p.dy * turn).atan2(p.dx * turn);
                let a = row + ((angle - row) / FRAC_PI_2).round() * FRAC_PI_2;
                let off = (angle - a).sin().abs();
                if off > SNAP_TURN.sin() {
                    continue;
                }
                let pose = Pose { mirror: false, span: 0, kind, x: px.floor() + 0.5, y: py.floor() + 0.5, dx: a.cos(), dy: a.sin() };
                let d = (pose.x - x).powi(2) + (pose.y - y).powi(2);
                if best.as_ref().is_none_or(|(most, _)| d < *most) && self.check_place(&pose).is_ok() {
                    best = Some((d, pose));
                }
            }
        }
        best.filter(|(d, _)| *d < SNAP_REACH * SNAP_REACH).map(|(_, pose)| pose)
    }

    /// A block of town houses has one of them turned (the owner,
    /// 2026-11-29: "3x2 with a corner building rotated 90 deg ish (close
    /// enough, slightly off)" - till then every block was the same two
    /// rows, and the blocks stood in stacks like barracks): the town house
    /// to stand in place of the one at `plot`, if that plot is at the end
    /// of a block as long as it gets (`row_max`) and none of the block's
    /// is turned yet. It stands across the far end of the plot, a quarter
    /// turn and a little more or less (`skew`), its door to the cross
    /// street and its length closing the yard between the block's two
    /// rows - an alley is left between it and the row, into the yard.
    fn corner_house(&mut self, plot: &Pose) -> Option<Pose> {
        if plot.kind != Kind::TownHouse {
            return None;
        }
        let (ahead, behind) = self.row_sides(plot);
        if ahead + behind + 1 != row_max(plot.kind) || ahead.min(behind) != 0 {
            return None;
        }
        // (Out of the block: along the plot's front, away from its row.)
        let out = if ahead == 0 { 1.0 } else { -1.0 };
        let (step, back) = (row_plot(plot.kind, plot.kind), row_back(plot.kind, plot.kind));
        let turned = self.buildings.iter().flatten().any(|b| {
            let (u, v) = plot.local(b.pose.x, b.pose.y);
            b.kind() == plot.kind && (b.pose.dx * plot.dx + b.pose.dy * plot.dy).abs() < 0.3 && (-back - 12.0..12.0).contains(&v) && (-step * 3.0..step).contains(&(u * out))
        });
        if turned {
            return None;
        }
        let mut house = across_end(plot, out);
        (house.dx, house.dy) = self.skew((house.dx, house.dy));
        Some(house)
    }

    /// Two cottages joined into a town house (`join_partner`) at the end of
    /// their block: the town house turned across the row's end, as a block
    /// of town houses founded so has one (`corner_house`; the owner,
    /// 2026-11-29: three town houses in four are cottages joined, and those
    /// rows were the stacks). For `pair`, the town house at the two
    /// cottages' middle: with the row going on one way and no home beyond
    /// the other, and none of the block's turned yet. The outer cottage's
    /// plot and garden, and a strip of the garden behind, are its ground;
    /// the inner cottage's is the alley. (Its turn by where it stands, not
    /// by the dice: asked again when the work is done, it is the same.)
    pub(super) fn join_turned(&self, pair: &Pose) -> Option<Pose> {
        let homes = |fits: &dyn Fn(f32, f32, &Building) -> bool| {
            self.buildings.iter().flatten().any(|b| {
                let (u, v) = pair.local(b.pose.x, b.pose.y);
                b.kind().is_home() && fits(u, v, b)
            })
        };
        // (From the pair's middle the next cottage of its row stands 30 px
        // along, a town house joined there 40; the next block's nearest,
        // past the cross street, 54.)
        let beyond = |side: f32| homes(&|u, v, _| (25.0..47.0).contains(&(u * side)) && v.abs() < 6.0);
        let out = match (beyond(1.0), beyond(-1.0)) {
            (false, true) => 1.0,
            (true, false) => -1.0,
            _ => return None,
        };
        let (length, back) = (ROW_LENGTH as f32 * row_plot(Kind::House, Kind::House), row_back(Kind::House, Kind::House));
        if homes(&|u, v, b| b.kind() == Kind::TownHouse && (b.pose.dx * pair.dx + b.pose.dy * pair.dy).abs() < 0.3 && (-length - 12.0..25.0).contains(&(u * out)) && (-back - 12.0..12.0).contains(&v)) {
            return None;
        }
        let mut house = across_end(pair, out);
        let by = (pair.x + pair.y) as usize;
        (house.dx, house.dy) = turn((house.dx, house.dy), TURNS[by % 4], by / 4 % 2 == 0);
        Some(house)
    }

    /// How long the block this house is in is, counting from it along its
    /// front both ways: plots a plot apart with a house of its kind in its
    /// row (facing the same way) or back to back with it in the block's
    /// other row (facing away) - so the two rows of a block end together,
    /// at the same cross street.
    fn row_length(&self, house: &Pose) -> usize {
        let (ahead, behind) = self.row_sides(house);
        1 + ahead + behind
    }

    /// The block's plots with a house beyond this one (`row_length`) along
    /// its front, and the other way. (The one turned across a plot's end
    /// fills that plot: `corner_house`, some 13 px from the plot's middle.)
    fn row_sides(&self, house: &Pose) -> (usize, usize) {
        let (plot, back) = (row_plot(house.kind, house.kind), row_back(house.kind, house.kind));
        let stands = |(x, y): (f32, f32), same: bool| {
            self.buildings.iter().flatten().any(|b| {
                let (dot, far) = (b.pose.dx * house.dx + b.pose.dy * house.dy, (b.pose.x - x).powi(2) + (b.pose.y - y).powi(2));
                b.kind() == house.kind && (far < 9.0 && if same { dot > 0.9 } else { dot < -0.9 } || far < 225.0 && dot.abs() < 0.3)
            })
        };
        let at = |k: f32| stands(house.world(k * plot, 0.0), true) || stands(house.world(k * plot, -back), false);
        let most = row_max(house.kind);
        // (As far as a whole block beyond it: a plot at the end of a full
        // one is one too many - counted a plot short of that till
        // 2026-11-29, a plot set there from across the street passed.)
        let count = |dir: f32| (1..=most).take_while(|&k| at(dir * k as f32)).count();
        (count(1.0), count(-1.0))
    }

    /// A direction turned a little, 2 to 5 degrees either way (a new block's,
    /// the owner, 2026-11-23). (From a table, not `sin`/`cos`: the same on
    /// every machine.)
    fn skew(&mut self, way: (f32, f32)) -> (f32, f32) {
        let by = TURNS[self.rng.below(4) as usize];
        turn(way, by, self.rng.below(2) == 0)
    }

    /// How much walking goes on around a point: the wear of the ground in a
    /// ring about a house's width away.
    fn traffic(&self, x: f32, y: f32) -> u32 {
        let w = &self.world;
        let mut worn = 0;
        for dy in (-16i32..=16).step_by(4) {
            for dx in (-16i32..=16).step_by(4) {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if w.inside(px, py) && w.cover[w.idx(px as usize, py as usize)] < C_BUILDING {
                    worn += w.wear[w.idx(px as usize, py as usize)] as u32;
                }
            }
        }
        worn
    }

    /// A farm where the land promises the most: outside the town (`town` is
    /// how far its houses reach), but not too far out. Of the places looked
    /// at with a field worth `at_least` and `green` of the ground directly
    /// round the barn green (`Potential::green`), the one with the most
    /// green round the barn (the owner, 2026-11-29: "the more the green
    /// directly around the farm building the better"), then the best
    /// field. Open ground is preferred to forest, which must be cleared
    /// before it can be sown.
    pub fn found_farm(&mut self, centre: (f32, f32), town: f32, at_least: f32, green: f32) -> bool {
        let (centre, town) = self.plan_centre(Kind::Farm, centre, town);
        let farms = self.other_farms(None);
        let reach = (130.0 + 14.0 * farms.len() as f32).min(500.0);
        let mut best: Option<((f32, f32), Pose)> = None;
        for _ in 0..FARM_LOOKS {
            let (ux, uy) = self.unit();
            let r = self.rng.range(town + 50.0, town + 50.0 + reach);
            let (x, y) = ((centre.0 + ux * r).floor() + 0.5, (centre.1 + uy * r).floor() + 0.5);
            if farms.iter().any(|f| (f.0 - x).powi(2) + (f.1 - y).powi(2) < 110.0 * 110.0) {
                continue;
            }
            let (dx, dy) = self.face_path(x, y);
            let pose = self.fit_layout(Pose { mirror: false, span: 0, kind: Kind::Farm, x, y, dx, dy });
            if !self.free_ground(&pose) {
                continue;
            }
            // Soil good enough - and of those, open land first (the owner,
            // 2026-11-28; forest no worse than open land before): under
            // trees the hands fell for years before the field is sown.
            let land = self.farm_potential(x, y, None);
            let open = 1.0 - FARM_FOREST_SHY * land.forest;
            let promise = (land.green * open, land.share * open);
            if land.share >= at_least && land.green >= green && best.as_ref().is_none_or(|(most, _)| promise > *most) {
                best = Some((promise, pose));
            }
        }
        let Some((_, farm)) = best else { return false };
        if self.place(farm).is_err() {
            return false;
        }
        // The farmhouse, a few steps from the barn door and set at its own angle.
        let turn = self.rng.range(0.4, 1.1) * if self.rng.below(2) == 0 { 1.0 } else { -1.0 };
        let (c, s) = (turn.cos(), turn.sin());
        let (dx, dy) = (farm.dx * c - farm.dy * s, farm.dx * s + farm.dy * c);
        for (u, v) in [(12.0, 9.0), (-12.0, 9.0), (15.0, 15.0), (-15.0, 15.0), (0.0, 18.0)] {
            let (x, y) = farm.world(u, farm.kind.front() + v);
            let house = Pose { mirror: false, span: 0, kind: Kind::House, x: x.floor() + 0.5, y: y.floor() + 0.5, dx, dy };
            // (A farm's own house: wherever the farm may stand, whatever
            // weight the planner gives homes.)
            // (Nor on the lane before the barn's door, or any other: 2026-11-24.)
            if self.planner_at(house.x, house.y).is_some() && self.clear_ground(&house) && !self.blocks_a_door(&house) {
                let _ = self.place(house);
                break;
            }
        }
        true
    }

    /// A graveyard out beyond the houses, GRAVEYARD_OUT or more, its gate
    /// toward the town and its fenced ground behind: on open land, off the
    /// roads and fields, with as few trees to clear as can be found.
    fn found_graveyard(&mut self, centre: (f32, f32), town: f32) -> bool {
        self.found_graveyard_kind(Kind::Graveyard, centre, town)
    }

    /// A graveyard of this kind, well out of the town (see
    /// `found_graveyard`).
    fn found_graveyard_kind(&mut self, kind: Kind, centre: (f32, f32), town: f32) -> bool {
        let mut best: Option<(f32, Pose)> = None;
        for k in 0..60 {
            // Further out if there is no room nearer.
            if k == 40 && best.is_some() {
                break;
            }
            let (near, far) = if k < 40 { (0.0, 200.0) } else { (200.0, 480.0) };
            let (ux, uy) = self.unit();
            let r = self.rng.range(town + GRAVEYARD_OUT + near, town + GRAVEYARD_OUT + far);
            let (x, y) = ((centre.0 + ux * r).floor() + 0.5, (centre.1 + uy * r).floor() + 0.5);
            let pose = Pose { mirror: false, span: 0, kind, x, y, dx: -ux, dy: -uy };
            if !self.free_ground(&pose) {
                continue;
            }
            let trees = if kind == Kind::Graveyard {
                let Some(trees) = self.open_pen(&pose) else { continue };
                trees
            } else {
                0
            };
            let cost = trees as f32 + r;
            if best.as_ref().is_none_or(|(least, _)| cost < *least) {
                best = Some((cost, pose));
            }
        }
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// Whether a graveyard's fenced ground is open land, nothing built or
    /// sown on it and no road across it - and if so, how many pixels of it
    /// are under trees.
    fn open_pen(&self, pose: &Pose) -> Option<u32> {
        let (pu, pv) = GRAVE_PEN;
        let r = GRAVE_PEN_HALF + 2.0;
        let mut trees = 0;
        for v in (pv - r) as i32..=(pv + r) as i32 {
            for u in (pu - r) as i32..=(pu + r) as i32 {
                let (x, y) = pose.world(u as f32, v as f32);
                if !self.world.inside(x as i32, y as i32) {
                    return None;
                }
                let i = self.world.idx(x as usize, y as usize);
                let g = self.world.ground[i];
                if self.world.cover[i] != C_NONE || !can_build(g) || is_laid(g) || self.world.wear[i] >= WEAR_DIRT {
                    return None;
                }
                trees += (self.world.canopy[i] != 0) as u32;
            }
        }
        Some(trees)
    }

    /// A woodcutter's or hunter's hut at the forest's edge: outside the town,
    /// and as near it as there are trees around. Its people will walk as far
    /// as they must, but every step out is time not spent working. A sheep
    /// farm the same, but on open ground: the fewer trees round it the better.
    pub fn found_lodge(&mut self, kind: Kind, centre: (f32, f32), town: f32) -> bool {
        let (centre, town) = self.plan_centre(kind, centre, town);
        let mut fallback: Option<Pose> = None;
        // (Never nearer than the first ring: about a town planner, `town` is
        // 0, and a forester's hut went up among its houses - the owner,
        // 2026-11-23.)
        let out = (town - 60.0).max(0.0);
        let homes: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x, b.pose.y)).collect();
        // (The trades out there it may go in with: a hamlet, `HAMLET_REACH`.)
        let outlying: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| matches!(b.kind(), Kind::Woodcutter | Kind::Forager | Kind::Hunter | Kind::CharcoalBurner | Kind::Warehouse | Kind::StorageYard) || b.kind().quarries().is_some()).map(|b| (b.pose.x, b.pose.y)).collect();
        for (near, far) in [(70.0, 200.0), (200.0, 380.0), (380.0, 600.0), (600.0, 900.0)] {
            let mut best: Option<(f32, f32, Pose)> = None;
            for _ in 0..10 {
                let (ux, uy) = self.unit();
                let r = self.rng.range(near + out, far + out);
                let (x, y) = ((centre.0 + ux * r).floor() + 0.5, (centre.1 + uy * r).floor() + 0.5);
                let (dx, dy) = self.face_path(x, y);
                let pose = Pose { mirror: false, span: 0, kind, x, y, dx, dy };
                // A hunter's lodge is no use where the game has been hunted out;
                // a hunter or forager none where another of its kind's woods
                // would overlap it much (they would share them).
                let crowded = matches!(kind, Kind::Hunter | Kind::Forager) && self.buildings.iter().flatten().any(|b| b.kind() == kind && (b.pose.x - x).hypot(b.pose.y - y) < WOODS_APART);
                // (Out of the town: never beside a home.)
                let among_homes = homes.iter().any(|h| (h.0 - x).powi(2) + (h.1 - y).powi(2) < LODGE_FROM_HOMES * LODGE_FROM_HOMES);
                if among_homes || !self.free_ground(&pose) || crowded || (kind == Kind::Hunter && self.game_around(x, y) < GAME_WORTH_HUNTING) {
                    continue;
                }
                fallback.get_or_insert(pose);
                let forest = self.forest_around(x, y, 100);
                let forest = if matches!(kind, Kind::SheepFarm | Kind::HayCutter | Kind::PigFarm) { 1.0 - forest } else { forest };
                // (In a hamlet: tight beside another trade out there, while
                // no home is nearer than LODGE_FROM_HOMES - a lodge the
                // forest holds as well.)
                let hamlet = matches!(kind, Kind::Woodcutter | Kind::Forager | Kind::Hunter | Kind::CharcoalBurner) && outlying.iter().any(|o| (o.0 - x).hypot(o.1 - y) < HAMLET_REACH);
                let (worth, pose) = match self.snug(pose).filter(|p| hamlet && !homes.iter().any(|h| (h.0 - p.x).hypot(h.1 - p.y) < LODGE_FROM_HOMES)) {
                    Some(snug) => (forest + HAMLET_WORTH, snug),
                    None => (forest, pose),
                };
                if best.as_ref().is_none_or(|(most, ..)| worth > *most) {
                    best = Some((worth, forest, pose));
                }
            }
            if let Some((_, forest, pose)) = best
                && forest >= 0.25
            {
                return self.place(pose).is_ok();
            }
        }
        // No forest anywhere near: build close by and let them walk.
        fallback.is_some_and(|pose| self.place(pose).is_ok())
    }

    /// The store a full good wants (`settle`), and where its makers stand:
    /// the first good, in `Cargo` order, whose stores are nine tenths full or
    /// that waits at a maker with no room for it - and the kind that keeps
    /// the most of it (`settle` founds it while none of that kind is a site
    /// already).
    fn store_wanted(&self) -> Option<(Kind, Vec<(f32, f32)>)> {
        use super::npc::{output_of, Cargo};
        for c in Cargo::ALL {
            let cap = self.capacity(c);
            if cap == 0 || c == Cargo::Water {
                continue;
            }
            let makes = |b: &Building| b.built && (output_of(b) == Some(c) || super::haul::trades(b).1.contains(&c));
            let waits = self.buildings.iter().flatten().any(|b| makes(b) && output_of(b) == Some(c) && b.stored >= SLOT_UNITS);
            let stock = self.stock(c);
            if stock * 10 < cap * 9 && !(waits && stock >= cap) {
                continue;
            }
            // (A yard - quick and cheap - for whatever it keeps; a barn for the rest.)
            let (yard, barn) = (Kind::StorageYard.store_room(c as usize), Kind::Warehouse.store_room(c as usize));
            let kind = if yard > 0 { Kind::StorageYard } else if barn > 0 { Kind::Warehouse } else { continue };
            let makers = self.buildings.iter().flatten().filter(|b| makes(b)).map(|b| (b.pose.x, b.pose.y)).collect();
            return Some((kind, makers));
        }
        None
    }

    /// A bridge where it opens up land the village cannot reach yet: over
    /// the nearest water whose far bank is cut off, centred on the channel
    /// and along the shortest way across.
    fn found_bridge(&mut self, centre: (f32, f32)) -> bool {
        // Sixteen ways to lay a bridge: eight axes, each either way round.
        const AXES: [(f32, f32); 8] = [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, -1.0), (2.0, 1.0), (1.0, 2.0), (2.0, -1.0), (1.0, -2.0)];
        let points: Vec<(f32, f32, f32)> = (0..160)
            .map(|_| {
                let (ux, uy) = self.unit();
                let r = self.rng.range(40.0, BRIDGE_SEARCH);
                (centre.0 + ux * r, centre.1 + uy * r, r)
            })
            .collect();
        let Some(far) = self.far.as_ref() else { return false };
        let w = &self.world;
        let wet = |x: f32, y: f32| w.inside(x as i32, y as i32) && is_water(w.ground[w.idx(x as usize, y as usize)]);
        let longest = 2.0 * BRIDGE_LONGEST as f32;
        let mut best: Option<(f32, Pose)> = None;
        for &(x, y, r) in &points {
            if !wet(x, y) {
                continue;
            }
            // How far the water runs each way along an axis.
            let run = |ux: f32, uy: f32| (1..=longest as i32).take_while(|&k| wet(x + ux * k as f32, y + uy * k as f32)).count() as f32;
            // Straight across: the axis the water is narrowest along.
            let Some((span, ux, uy, ahead, behind)) = AXES
                .iter()
                .map(|&(ax, ay)| {
                    let len = (ax * ax + ay * ay).sqrt();
                    let (ux, uy) = (ax / len, ay / len);
                    let (ahead, behind) = (run(ux, uy), run(-ux, -uy));
                    (ahead + behind + 1.0, ux, uy, ahead, behind)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
            else {
                continue;
            };
            // The shortest crossing counts for far more than the nearest.
            let score = span * 16.0 + r * 0.25;
            if span > longest - 6.0 || best.as_ref().is_some_and(|(most, _)| score >= *most) {
                continue;
            }
            // Not over a pond too small to fish: a way round it is short.
            if !self.water_at_least((x as i32, y as i32), DOCK_WATER) {
                continue;
            }
            // Centred on the channel, a few pixels onto each bank, its door
            // on the bank the village can reach.
            let (mx, my) = (x + ux * (ahead - behind) / 2.0, y + uy * (ahead - behind) / 2.0);
            let half = ((span / 2.0).ceil() as u8 + BRIDGE_ONTO_LAND).clamp(BRIDGE_SHORTEST, BRIDGE_LONGEST);
            let end = half as f32 + 1.0;
            let (dx, dy) = match (far.reaches(mx + ux * end, my + uy * end), far.reaches(mx - ux * end, my - uy * end)) {
                (true, false) => (ux, uy),
                (false, true) => (-ux, -uy),
                _ => continue,
            };
            // (Land at its far end, that is: ground to walk on which the
            // village cannot reach - not water or a shore's edge, which it
            // cannot reach either. 2026-11-24: a second bridge was marked
            // out beside the first, along the bank and out into the bay.)
            let (fx, fy) = (mx - dx * end, my - dy * end);
            if self.nav.cost_at(fx as i32 / CELL as i32, fy as i32 / CELL as i32) == 0 {
                continue;
            }
            let pose = Pose { mirror: false, span: half, kind: Kind::Bridge, x: mx.floor() + 0.5, y: my.floor() + 0.5, dx, dy };
            if self.zoned(&pose) && self.check_place(&pose).is_ok() {
                best = Some((score, pose));
            }
        }
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// Does the straight way from a to b cross water?
    fn over_water(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let w = &self.world;
        (1..16).any(|k| {
            let t = k as f32 / 16.0;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            w.inside(x as i32, y as i32) && is_water(w.ground[w.idx(x as usize, y as usize)])
        })
    }

    /// A bridge fitted to the water under it: just long enough to reach
    /// BRIDGE_ONTO_LAND pixels onto each bank along its axis.
    pub fn fit_bridge(&self, mut pose: Pose) -> Pose {
        let w = &self.world;
        let wet = |x: f32, y: f32| w.inside(x as i32, y as i32) && is_water(w.ground[w.idx(x as usize, y as usize)]);
        let longest = 2 * BRIDGE_LONGEST as i32;
        let run = |s: f32| (1..=longest).take_while(|&k| wet(pose.x + pose.dx * s * k as f32, pose.y + pose.dy * s * k as f32)).count() as f32;
        // Only over water: on dry land (or chained from another bridge) it keeps its full length.
        if wet(pose.x, pose.y) {
            let (ahead, behind) = (run(1.0), run(-1.0));
            let half = (ahead.max(behind) as u8 + BRIDGE_ONTO_LAND).clamp(BRIDGE_SHORTEST, BRIDGE_LONGEST);
            pose.span = half;
        }
        pose
    }

    /// A fire pit near a home that has none within reach - while the
    /// village is big enough for another.
    fn found_fire(&mut self) -> bool {
        let pits: Vec<(f32, f32)> =
            self.buildings.iter().flatten().filter(|b| b.kind() == Kind::FirePit).map(|b| (b.pose.x, b.pose.y)).collect();
        if pits.len() >= (self.npcs.len() / PEOPLE_PER_FIRE).max(1) {
            return false;
        }
        // Ask a handful of villagers, starting from a random one.
        let count = self.npcs.len();
        let first = self.rng.below(count.max(1) as u32) as usize;
        let cold_home = (0..count.min(64)).find_map(|k| {
            let home = self.buildings.get(self.npcs[(first + k) % count].home as usize)?.as_ref()?;
            let far = |p: &(f32, f32)| (p.0 - home.pose.x).powi(2) + (p.1 - home.pose.y).powi(2) > FIRE_REACH * FIRE_REACH;
            pits.iter().all(far).then_some((home.pose.x, home.pose.y))
        });
        let Some((hx, hy)) = cold_home else { return false };
        for _ in 0..16 {
            let (ux, uy) = self.unit();
            let r = self.rng.range(32.0, 60.0);
            let pose = Pose { mirror: false, span: 0, kind: Kind::FirePit, x: (hx + ux * r).floor() + 0.5, y: (hy + uy * r).floor() + 0.5, dx: ux, dy: uy };
            if self.free_ground(&pose) {
                return self.place(pose).is_ok();
            }
        }
        false
    }

    /// True if the building fits and would stand on open ground: clear of other
    /// buildings, fields and paths, with room to walk around it. Trees do not
    /// count; they are felled to make room.
    /// The pose turned square to the nearest building within 70 px - the way
    /// of the four that brings its door nearest the way it faced, and one in
    /// three a little askew - and moved in toward that building until it
    /// all but touches it (`free_ground_tight`). None if there is no such
    /// neighbour or no such place.
    fn snug(&self, pose: Pose) -> Option<Pose> {
        let near = self
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.kind() != Kind::Bridge && b.kind() != Kind::FirePit)
            .map(|b| (b, (b.pose.x - pose.x).hypot(b.pose.y - pose.y)))
            .filter(|&(_, d)| d < 70.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        // (A third of them 2 to 5 degrees askew: 5 to 14 until 2026-11-23.)
        let h = crate::rng::hash2(pose.x as u32, pose.y as u32, 0x77);
        let skew = if h % 3 == 0 { (2.0f32 + ((h >> 8) % 4) as f32).to_radians() * if (h >> 4) & 1 == 1 { 1.0 } else { -1.0 } } else { 0.0 };
        let base = near.pose.dy.atan2(near.pose.dx);
        let want = pose.dy.atan2(pose.dx);
        let facing = (0..4).map(|k| base + k as f32 * std::f32::consts::FRAC_PI_2).min_by(|a, b| {
            let off = |t: f32| (t - want).sin().abs() + (1.0 - (t - want).cos());
            off(*a).total_cmp(&off(*b))
        })? + skew;
        let mut at = Pose { dx: facing.cos(), dy: facing.sin(), ..pose };
        if !self.free_ground_tight(&at) {
            return None;
        }
        // In toward the neighbour, a pixel at a time, while there is room.
        let (tx, ty) = (near.pose.x - at.x, near.pose.y - at.y);
        let d = tx.hypot(ty).max(1.0);
        for _ in 0..60 {
            let next = Pose { x: (at.x + tx / d).floor() + 0.5, y: (at.y + ty / d).floor() + 0.5, ..at };
            if next.x == at.x && next.y == at.y {
                break;
            }
            if !self.free_ground_tight(&next) {
                break;
            }
            at = next;
        }
        Some(at)
    }

    /// Like `free_ground`, but standing close: a pixel clear round the
    /// building (two until 2026-11-23), six before its door - and before
    /// every other building's door (`blocks_a_door`).
    fn free_ground_tight(&self, pose: &Pose) -> bool {
        if !self.zoned(pose) || self.check_place(pose).is_err() || !self.far.as_ref().is_some_and(|f| f.reaches(pose.x, pose.y)) || self.blocks_a_door(pose) {
            return false;
        }
        let front = pose.front();
        let mut free = true;
        pose.pixels(6.0, |x, y, u, v| {
            let near_body = pose.contains(x as f32 + 0.5, y as f32 + 0.5, 1.0);
            let before_door = v >= front && v <= front + 6.0 && u.abs() <= 5.0;
            if !(near_body || before_door) {
                return;
            }
            if self.world.inside(x, y) {
                let i = self.world.idx(x as usize, y as usize);
                free &= self.world.cover[i] == C_NONE && (self.world.wear[i] < 2 * WEAR_TRAMPLED || !pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0));
            } else {
                free = false;
            }
        });
        free
    }

    /// A built town planner set down beside the town hall, its build area
    /// a new one's: the player's first planner, for the headless scenarios
    /// and the tests (since 2026-11-27 only a planner plans, `plans`).
    /// Beside or behind the hall, the nearest spot with room; None if there
    /// is none within 160 px.
    pub fn plan_by_hall(&mut self) -> Option<u16> {
        let hall = self.buildings.get(self.hall? as usize)?.as_ref()?.pose;
        for r in [50.0, 70.0, 100.0, 130.0, 160.0] {
            for (u, v) in [(r, 0.0), (-r, 0.0), (0.0, -r), (r, -r), (-r, -r), (r, r), (-r, r)] {
                let (x, y) = hall.world(u, v);
                let pose = Pose { mirror: false, span: 0, kind: Kind::TownPlanner, x: x.floor() + 0.5, y: y.floor() + 0.5, dx: hall.dx, dy: hall.dy };
                if let Ok(i) = self.place_built(pose) {
                    return Some(i);
                }
            }
        }
        None
    }

    /// Does this building plan a build area: a built town planner with its
    /// "auto build" box ticked (the owner, 2026-11-26) - and only a town
    /// planner (the owner, 2026-11-27: "town hall does not support auto
    /// build"; the hall planned one too till then).
    fn plans(b: &Building) -> bool {
        b.kind() == Kind::TownPlanner && b.built && !b.auto_off
    }

    /// The planner whose build area (x, y) lies in (`plans`), each planning
    /// a circle `Building::zone[0]` percent of PLAN_REACH wide - the
    /// nearest, where areas overlap. None: the villagers mark out nothing of
    /// their own there.
    pub fn planner_at(&self, x: f32, y: f32) -> Option<u16> {
        let plans = Self::plans;
        let mut best: Option<(f32, u16)> = None;
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| plans(b)) else { continue };
            let d = (b.pose.x - x).hypot(b.pose.y - y);
            if b.zone[0] > 0 && d <= b.plan_reach() && best.is_none_or(|(least, _)| d < least) {
                best = Some((d, i as u16));
            }
        }
        best.map(|(_, i)| i)
    }

    /// The planner whose turn it is to get a building of a zone, this
    /// tick: the planners take turns by lot, each as often as the weight it
    /// gives the zone (`Building::zone`) is of all their weights together -
    /// so with weights alike each area gets as much of it, one at twice
    /// another's twice as much, and one at none never any. None: no planner
    /// gives it any weight.
    /// (By the tick, not the dice: the town's luck is not touched.)
    pub fn zone_turn(&self, zone: Zone) -> Option<u16> {
        let plans = |b: &Building| b.zone[0] > 0 && Self::plans(b);
        let weights = || self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| plans(b)).map(|b| (i as u16, b.zone[1 + zone as usize] as u32)));
        let all: u32 = weights().map(|(_, w)| w).sum();
        if all == 0 {
            return None;
        }
        let mut lot = crate::rng::hash2(self.clock.tick as u32, zone as u32, 0x70a) % all;
        weights().find_map(|(i, w)| if lot < w { Some(i) } else { lot -= w; None })
    }

    /// The town planner to look about for a spot for a `kind`, when it is
    /// one's turn for its zone (`zone_turn`): its place. None: no planner
    /// gives the zone weight, the kind is of no zone, or the planner's area
    /// holds the town hall - looked for about the hall and its town, as
    /// ever (and built only inside an area, `zoned`). (Since 2026-11-27 the
    /// hall plans nothing: a planner by it plans the town as the hall did,
    /// one out on its own draws building to itself.)
    fn planner_turn(&self, kind: Kind) -> Option<(u16, (f32, f32))> {
        let planner = self.zone_turn(kind.zone()?)?;
        let hall = self.hall.and_then(|h| self.buildings.get(h as usize)?.as_ref()).map(|b| (b.pose.x, b.pose.y));
        if hall.is_some_and(|(x, y)| self.planner_at(x, y) == Some(planner)) {
            return None;
        }
        self.buildings[planner as usize].as_ref().map(|b| (planner, (b.pose.x, b.pose.y)))
    }

    /// Where to look for a spot for a `kind` in the country: about the hall
    /// (`centre`; `town` is how far its houses reach) - or about the town
    /// planner whose turn it is, with no town round it to keep clear of.
    fn plan_centre(&self, kind: Kind, centre: (f32, f32), town: f32) -> ((f32, f32), f32) {
        self.planner_turn(kind).map_or((centre, town), |(_, at)| (at, 0.0))
    }

    /// The anchors to look about for a spot for a `kind` in the town: as
    /// given - or, when it is a town planner's turn, those of them in its
    /// build area and the planner itself.
    fn plan_anchors(&self, kind: Kind, mut anchors: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
        if let Some((planner, at)) = self.planner_turn(kind) {
            anchors.retain(|a| self.planner_at(a.0, a.1) == Some(planner));
            anchors.push(at);
        }
        anchors
    }

    /// May the villagers mark this out of their own accord? Only within a
    /// planner's build area (`planner_at`); and a building of a zone
    /// (`Kind::zone`) only in the area of the planner whose turn it is
    /// (`zone_turn`).
    /// And only a walk of PLAN_WALK of its radii from the planner, by the
    /// way the villagers go (`walk_within`), from where its door would be.
    pub fn zoned(&self, pose: &Pose) -> bool {
        let Some(planner) = self.planner_at(pose.x, pose.y) else { return false };
        if !pose.kind.zone().is_none_or(|zone| self.zone_turn(zone) == Some(planner)) {
            return false;
        }
        let most = self.buildings[planner as usize].as_ref().map_or(0.0, |b| PLAN_WALK * b.plan_reach());
        let from = pose.find_door(&self.world).map_or((pose.x, pose.y), |(x, y)| (x as f32, y as f32));
        self.walk_within(from, planner, most)
    }

    /// Is the walk from `from` to building `to`'s door, the way its flow
    /// field leads, no longer than `most` pixels? No if its field does not
    /// reach there.
    fn walk_within(&self, from: (f32, f32), to: u16, most: f32) -> bool {
        use super::nav::DIR_GOAL;
        let Some(f) = self.fields.get(to as usize).and_then(|f| f.as_ref()) else { return false };
        let (mut cx, mut cy) = ((from.0 / CELL as f32).floor() as i32, (from.1 / CELL as f32).floor() as i32);
        let mut walked = 0.0;
        while walked <= most {
            let d = f.dir_at(cx, cy);
            if d == DIR_GOAL {
                return true;
            }
            let Some(&(dx, dy)) = DIRS.get(d as usize) else { return false };
            walked += if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1.0 } * CELL as f32;
            (cx, cy) = (cx + dx, cy + dy);
        }
        false
    }

    /// Ground the villagers may build on of their own accord (`zoned`),
    /// free and with room about it (`clear_ground`).
    fn free_ground(&self, pose: &Pose) -> bool {
        self.zoned(pose) && self.clear_ground(pose) && !self.blocks_a_door(pose)
    }

    /// Would a building here shut a door: stand on a neighbour's lane - seven
    /// pixels wide out from its front wall, DOOR_LANE past the cell its door
    /// opens onto - or have its own lane run into something built (the
    /// owner, 2026-11-23: built tight, nobody's way in is shut)?
    pub(super) fn blocks_a_door(&self, pose: &Pose) -> bool {
        let lane = |p: Pose| {
            let front = p.front();
            (1..=(CELL as u32 + DOOR_LANE) as i32).flat_map(move |t| (-3..=3).map(move |s| p.world(s as f32, front + t as f32)))
        };
        let reach = pose.kind.radius() + 60.0;
        let own = !doorless(pose.kind);
        self.buildings.iter().flatten().filter(|b| (b.pose.x - pose.x).powi(2) + (b.pose.y - pose.y).powi(2) < reach * reach).any(|b| {
            (!doorless(b.kind()) && lane(b.pose).any(|(x, y)| pose.contains(x, y, 0.5))) || (own && lane(*pose).any(|(x, y)| b.pose.contains(x, y, 0.5)))
        })
    }

    /// Every twenty ticks: whatever lies loose on the cell a door opens
    /// onto - a neighbour's woodbox, a crate, a garden's posts, a pen's
    /// fence, nobody's walls - is taken up, so the door can be walked to
    /// (the audit, 2026-11-24: a fire brigade's door under the woodbox of
    /// the town house joined beside it, a farm's under a crate set down
    /// where its door was no longer looked for; built, and never staffed).
    pub(super) fn clear_doors(&mut self) {
        let c = CELL as i32;
        let mut loose: Vec<(i32, i32)> = Vec::new();
        for b in self.buildings.iter().flatten() {
            let k = b.kind();
            // (A yard's "door" is its middle, a hauler's in its cart yard,
            // a wall's where its builders stand.)
            if doorless(k) || k.laid() || k.is_yard() || k == Kind::Logistics {
                continue;
            }
            let (x0, y0) = (b.door.0 as i32 / c * c, b.door.1 as i32 / c * c);
            for (x, y) in (y0..y0 + c).flat_map(|y| (x0..x0 + c).map(move |x| (x, y))).filter(|&(x, y)| self.world.inside(x, y)) {
                let m = self.world.cover[self.world.idx(x as usize, y as usize)];
                let thing = m == C_FENCE || (m >= C_BUILDING && !floor(m) && !is_wall(m) && !is_bridge(m) && !matches!(m, M_MOAT | M_TRENCH | M_GATE));
                // (Not what stands there: a building's own footprint.)
                let stands = |o: &Building| (o.pose.x - x as f32).abs() < 80.0 && (o.pose.y - y as f32).abs() < 80.0 && !o.kind().laid() && o.pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0);
                if thing && !self.buildings.iter().flatten().any(stands) {
                    loose.push((x, y));
                }
            }
        }
        for (x, y) in loose {
            let i = self.world.idx(x as usize, y as usize);
            self.world.cover[i] = C_NONE;
            self.world.touch(x as usize, y as usize);
            self.nav.rebuild_rect(&self.world, x, y, x, y);
            self.nav_dirty = true;
        }
    }

    fn clear_ground(&self, pose: &Pose) -> bool {
        if self.check_place(pose).is_err() {
            return false;
        }
        // Somewhere the villagers can walk to - not across water they cannot cross.
        if !self.far.as_ref().is_some_and(|f| f.reaches(pose.x, pose.y)) {
            return false;
        }
        let mut free = true;
        // Houses may stand close: a neighbour's porch, woodbox or garden can
        // be a step away; so may market stalls, which take a kitchen garden
        // if need be. Everything else keeps a wider berth.
        let stall = pose.kind == Kind::Market;
        let margin = if pose.kind.is_home() || stall { 0.5 } else { 5.0 };
        pose.pixels(margin, |x, y, _, _| {
            if self.world.inside(x, y) {
                let i = self.world.idx(x as usize, y as usize);
                let c = self.world.cover[i];
                let open = c == C_NONE || (stall && (c == C_GARDEN || c == C_FIELD_FENCE));
                free &= open && self.world.wear[i] < 2 * WEAR_TRAMPLED;
            } else {
                free = false;
            }
        });
        free
    }

    /// The direction a door at (x, y) should face: toward the most worn ground
    /// close by, or any which way if there is no path. Nothing is lined up on
    /// the town hall.
    fn face_path(&mut self, x: f32, y: f32) -> (f32, f32) {
        let mut best = (2 * WEAR_DIRT as u32, None);
        for (dx, dy) in DIRS {
            let len = ((dx * dx + dy * dy) as f32).sqrt();
            let (ux, uy) = (dx as f32 / len, dy as f32 / len);
            let mut worn = 0u32;
            for r in [8.0, 12.0, 16.0, 20.0] {
                let (px, py) = ((x + ux * r) as i32, (y + uy * r) as i32);
                // Under a building the wear layer holds warmth, not traffic.
                if self.world.inside(px, py) && self.world.cover[self.world.idx(px as usize, py as usize)] < C_BUILDING {
                    worn += self.world.wear[self.world.idx(px as usize, py as usize)] as u32;
                }
            }
            if worn > best.0 {
                best = (worn, Some((ux, uy)));
            }
        }
        match best.1 {
            Some(toward_path) => toward_path,
            None => self.unit(),
        }
    }
}

/// The cosine and sine of 2, 3, 4 and 5 degrees (`Game::skew`).
const TURNS: [(f32, f32); 4] = [(0.999_390_8, 0.034_899_5), (0.998_629_5, 0.052_336), (0.997_564, 0.069_756_5), (0.996_194_7, 0.087_155_7)];

/// A direction turned by the angle of that cosine and sine, `left` or right.
fn turn((dx, dy): (f32, f32), (c, s): (f32, f32), left: bool) -> (f32, f32) {
    let s = if left { s } else { -s };
    (dx * c - dy * s, dx * s + dy * c)
}

/// The town house of `plot` turned a quarter across the plot's far end
/// (`out`: +1 or -1 along its front), its door out of the block: its front
/// end a pixel and a half out past the row's front - clear of the lane
/// before the door across the street - and its far end short of the other
/// row's back wall.
fn across_end(plot: &Pose, out: f32) -> Pose {
    let slack = half_width(plot.kind) - plot.front();
    let (x, y) = plot.world(out * slack, 1.5 - slack);
    Pose { x: x.floor() + 0.5, y: y.floor() + 0.5, dx: -plot.dy * out, dy: plot.dx * out, ..*plot }
}

/// How far apart two homes stand side by side in a row: wall to wall, two
/// pixels between.
fn row_plot(a: Kind, b: Kind) -> f32 {
    ROW_PLOT + (half_width(a) - 10.5) + (half_width(b) - 10.5)
}

/// How far apart two homes of a block stand back to back: their backs
/// and what is behind them (a cottage's kitchen garden, a woodbox) one
/// pixel apart (the owner, 2026-11-23).
fn row_back(a: Kind, b: Kind) -> f32 {
    let yard = |k: Kind| if k == Kind::House { 12.0 } else { 9.5 };
    a.front() + b.front() + yard(a) + yard(b) + 1.0
}

/// How many homes a block's row holds: six cottages, three town houses
/// (the owner, 2026-11-23).
fn row_max(kind: Kind) -> usize {
    if kind == Kind::TownHouse { TOWN_ROW_LENGTH } else { ROW_LENGTH }
}

/// How far apart two homes stand across a street, door to door.
fn row_street(a: Kind, b: Kind) -> f32 {
    ROW_STREET + (a.front() - 10.5) + (b.front() - 10.5)
}

/// Half a home's width along its front.
fn half_width(kind: Kind) -> f32 {
    match kind.parts()[0].shape {
        Shape::Rect(hw, _) => hw,
        Shape::Disc(r) | Shape::Oct(r) => r,
    }
}

/// What has no door to keep clear (`Game::blocks_a_door`): walls, bridges,
/// fires and tents - and a storage yard, walked into from any side.
fn doorless(kind: Kind) -> bool {
    matches!(kind, Kind::Bridge | Kind::StoneWall | Kind::Moat | Kind::FirePit | Kind::CampFire | Kind::Tent | Kind::StorageYard)
}

/// Where in the town villagers put a building (`Game::found_in_town`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Quarter {
    Industry,
    Storage,
    Food,
}

/// The industry together, the armory by it; the food trades and the barns
/// (`Kind::Warehouse`) by the farms and houses. (The smelter stands by its
/// iron mine, the yards and barns by the far-off work they serve, and
/// the rest of the trades out where their work is.)
fn quarter(kind: Kind) -> Option<Quarter> {
    match kind {
        Kind::Smithy | Kind::Carpenter | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright | Kind::Leatherworker | Kind::Tannery | Kind::Weaver | Kind::Spinner | Kind::TileKiln | Kind::Potter | Kind::Logistics | Kind::Stable => Some(Quarter::Industry),
        Kind::Armory => Some(Quarter::Storage),
        Kind::Mill | Kind::Bakery | Kind::Brewery | Kind::MushroomFarm | Kind::Warehouse => Some(Quarter::Food),
        _ => None,
    }
}

/// The smiths: each with a place of its own (`Game::found_smithy`,
/// `Game::found_smith`), not with the industry.
fn works_iron(kind: Kind) -> bool {
    matches!(kind, Kind::Smithy | Kind::Weaponsmith | Kind::Arrowsmith)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A search for a dock that finds a place or none: whether it was made.
    fn dock(game: &mut Game, finds: bool) -> bool {
        let mut made = false;
        game.seek(Kind::Dock, |_| {
            made = true;
            finds
        });
        made
    }

    /// How many ticks go by, a pass every 100, until the next search for a dock is made.
    fn wait(game: &mut Game, finds: bool) -> u64 {
        let from = game.clock.tick;
        loop {
            game.clock.tick += 100;
            // (Another kind is looked for all the while.)
            assert!(game.seek(Kind::Farm, |_| true));
            if dock(game, finds) {
                return game.clock.tick - from;
            }
        }
    }

    /// A kind that found nowhere is not looked for again for SEEK_REST
    /// ticks, twice as long after each search in a row that found nowhere,
    /// doubled SEEK_DOUBLINGS times at most; a second search in the same
    /// pass is made; a place found ends the wait.
    #[test]
    fn a_kind_that_found_nowhere_is_left_alone_a_while() {
        let mut game = Game::with_world(World::blank(256), 1);
        assert!(dock(&mut game, false), "the first search is made");
        assert!(dock(&mut game, false), "and another in the same pass");
        let waits: Vec<u64> = (0..5).map(|_| wait(&mut game, false)).collect();
        let doubled: Vec<u64> = (0..5u8).map(|k| SEEK_REST << k.min(SEEK_DOUBLINGS)).collect();
        assert_eq!(waits, doubled, "each search in the row found nowhere");
        // A place found: looked for again at the next pass, and the row begins anew.
        assert_eq!(wait(&mut game, true), SEEK_REST << SEEK_DOUBLINGS);
        assert_eq!(wait(&mut game, false), 100);
        assert_eq!(wait(&mut game, false), SEEK_REST);
    }

    /// A block of town houses the villagers found has one turned at its
    /// end (the owner, 2026-11-29; `corner_house`): of sixty founded on
    /// open ground one in ten at the least stands a quarter turn, a little
    /// off, across the end of a row - beyond the row's last house, its
    /// front by the row's - and no block has two.
    #[test]
    fn a_block_of_town_houses_has_one_turned_at_its_end() {
        let mut game = Game::with_world(World::blank(1024), 1);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.5, y: 512.5, dx: 0.0, dy: 1.0 }).unwrap();
        game.plan_by_hall().unwrap();
        for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
            game.tick();
        }
        for _ in 0..60 {
            assert!(game.found_house((512.5, 512.5), Kind::TownHouse), "room for a town house");
        }
        let homes: Vec<Pose> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::TownHouse).map(|b| b.pose).collect();
        // Each turned one, with the house of the row it ends: across the far
        // end of the plot beside that house, or of the one behind it.
        let (step, back) = (row_plot(Kind::TownHouse, Kind::TownHouse), row_back(Kind::TownHouse, Kind::TownHouse));
        let ends = |t: &Pose, row: &Pose| {
            let (u, v) = row.local(t.x, t.y);
            let facing = t.dx * row.dx + t.dy * row.dy;
            (0.03..0.1).contains(&facing.abs()) && (u.abs() - step - 10.0).abs() < 3.0 && ((v + 8.5).abs() < 3.0 || (v + back - 8.5).abs() < 3.0)
        };
        let turned: Vec<(&Pose, &Pose)> = homes.iter().filter_map(|t| homes.iter().find(|row| ends(t, row)).map(|row| (t, row))).collect();
        assert!(turned.len() * 10 >= homes.len(), "one in ten turned at a row's end: {} of {}", turned.len(), homes.len());
        // (A block: within its length along the row, in that row or the
        // one back to back with it - not the one across the street - and
        // standing just as it does: a block begun from across a street is
        // turned two degrees or more against its neighbour, `skew`.)
        let same_block = |a: &Pose, b: &Pose| {
            let ((u, v), facing) = (a.local(b.x, b.y), a.dx * b.dx + a.dy * b.dy);
            u.abs() < step * 2.0 + 3.0 && (facing > 0.9999 && v.abs() < 3.0 || facing < -0.9999 && (v + back).abs() < 3.0)
        };
        for (i, (a, row_a)) in turned.iter().enumerate() {
            for (b, row_b) in &turned[i + 1..] {
                assert!(!same_block(row_a, row_b), "two turned in one block: at ({}, {}) and ({}, {}), by the rows of ({}, {}) and ({}, {})", a.x, a.y, b.x, b.y, row_a.x, row_a.y, row_b.x, row_b.y);
            }
        }
    }
}

/// What a hauler's industry job near is worth where it is founded
/// (`found_logistics`).
const PER_JOB: f32 = 100_000.0;

/// What a side along a road adds to a spot (`road_sides`): for a hauler
/// LOGISTICS_ROADSIDE jobs' worth (the owner, 2026-11-24); nothing for the
/// rest.
fn roadside_worth(kind: Kind) -> f32 {
    if kind == Kind::Logistics { LOGISTICS_ROADSIDE * PER_JOB } else { 0.0 }
}
