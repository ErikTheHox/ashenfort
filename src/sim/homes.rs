//! The homes and what living in them is worth: each house's inn, its roof
//! and the joining of cottages into town houses, and the bonuses its people
//! work and walk by (`dokumentation/gameplay.md`, Bonuses). Happiness, till
//! 2026-12-03, was reckoned here.

use super::building::{Building, Kind, Pose, NONE};
use super::npc::{Cargo, Npc};
use super::Game;
use crate::config::*;

/// What a house's next roof takes, from its tier: stone, then bricks, twice
/// as much at a town house; none past tiles (the owner, 2026-12-03).
pub fn next_roof(b: &Building) -> Option<(Cargo, u32)> {
    let houses = if b.kind() == Kind::TownHouse { 2 } else { 1 };
    match b.tier {
        1 => Some((Cargo::Stone, ROOF_STONE * houses)),
        2 => Some((Cargo::RoofTiles, ROOF_TILES * houses)),
        _ => None,
    }
}

/// What a house's work on its roof takes: its next roof's (`next_roof`),
/// or - joining the cottage beside it into a town house - JOIN_WOOD wood.
pub fn roof_needs(b: &Building) -> Vec<(Cargo, u32)> {
    if b.joining.is_some() {
        roof_needs_of_town_house()
    } else {
        next_roof(b).into_iter().collect()
    }
}

/// What joining two cottages into a town house uses: JOIN_WOOD wood.
fn roof_needs_of_town_house() -> Vec<(Cargo, u32)> {
    vec![(Cargo::Wood, JOIN_WOOD)]
}

/// Something that makes a villager faster or slower: how many times as fast
/// (1: not in effect), and what it is.
pub type Bonus = (f32, &'static str);

impl Npc {
    /// Ale at an alehouse in the past ALE_DAYS days.
    pub fn had_ale(&self, day: u32) -> bool {
        self.ale_day <= day && day - self.ale_day <= ALE_DAYS
    }

    /// What they walk faster or slower for (the owner, 2026-12-03): the
    /// coat they have, or have not, in the cold (`Clock::cold`); the evening
    /// before by a fire pit; and hunger.
    pub fn walk_bonuses(&self, cold: f32, day: u32) -> [Bonus; 3] {
        let (pace, why) = match (self.dressed(day), self.coat) {
            (true, true) => (1.0, ""),
            (true, false) => (COAT_PACE, "A COAT, NOT A WARM ONE, IN THE COLD"),
            (false, _) => (COLD_PACE, "NO COAT IN THE COLD"),
        };
        let fire = self.fire_day.is_some_and(|d| d + 1 == day);
        [(1.0 - (1.0 - pace) * cold, why), (if fire { FIRE_PACE } else { 1.0 }, "LAST EVENING BY THE FIRE PIT"), (if self.hunger > 0 { HUNGRY_WALK } else { 1.0 }, "HUNGRY")]
    }
}

impl Game {
    /// Once a day, each lived-in house's drinkers are given the nearest inn
    /// within TAVERN_WALK_SECS' walk with seats left for them
    /// (`Building::inn`), the houses in turn; a garrison the nearest there
    /// is (its soldiers go there of an evening, `Duty::Ale`).
    pub(super) fn tend_inns(&mut self, day: u32) {
        let mut drinkers = vec![0; self.buildings.len()];
        for n in self.npcs.iter().filter(|n| !n.guest && n.inn_turn(day) && n.adult(day)) {
            if let Some(d) = drinkers.get_mut(n.home as usize) {
                *d += 1;
            }
        }
        let inns: Vec<(u16, usize)> = self.taverns.iter().filter_map(|&t| self.buildings[t as usize].as_ref().filter(|b| b.built).map(|b| (t, b.pose.seats().len()))).collect();
        let mut seats: Vec<usize> = inns.iter().map(|i| i.1).collect();
        let furthest = TAVERN_WALK_SECS * TICKS_PER_SEC as f32 * NPC_SPEED * ROAD_PACE;
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_ref() else { continue };
            let (home, garrison) = (b.kind().is_home() && b.residents > 0, super::war::is_garrison(b.kind()));
            if !b.built || !(home || garrison) {
                continue;
            }
            let door = b.door_px();
            let near = inns
                .iter()
                .enumerate()
                .filter(|&(k, &(t, _))| (garrison || seats[k] > 0) && self.buildings[t as usize].as_ref().is_some_and(|inn| (inn.pose.x - door.0).hypot(inn.pose.y - door.1) <= furthest))
                .filter_map(|(k, &(t, _))| self.walk_secs(door, t).filter(|&s| s <= TAVERN_WALK_SECS).map(|s| (s, k)))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, k)| k);
            if let Some(k) = near.filter(|_| home) {
                seats[k] = seats[k].saturating_sub(drinkers[i]);
            }
            if let Some(b) = self.buildings[i].as_mut() {
                b.inn = near.map_or(NONE, |k| inns[k].0);
            }
        }
    }

    /// How much of a good the sites, and the houses with a roof coming, have
    /// yet to be brought.
    pub(super) fn still_wanted(&self, cargo: Cargo) -> u32 {
        let of = |costs: &[(Cargo, u32)]| costs.iter().filter(|c| c.0 == cargo).map(|c| c.1).sum::<u32>();
        self.buildings
            .iter()
            .flatten()
            .map(|b| {
                let wanted = if !b.built {
                    let (cost, work) = (of(&b.kind().build_costs()), b.kind().build_work().max(1));
                    cost - b.progress.min(work) * cost / work
                } else if b.roofing && b.kind().is_home() {
                    of(&roof_needs(b))
                } else {
                    0
                };
                wanted.saturating_sub(b.goods[cargo as usize])
            })
            .sum()
    }

    /// Daily: the lived-in houses' next roofs, as many as the stores have
    /// the stone and bricks for over what the sites want and the town keeps
    /// (the owner, 2026-12-03: a flat price, and no other condition).
    pub(super) fn plan_roofs(&mut self) {
        let spare = |c: Cargo, keep: u32| self.stock(c).saturating_sub(self.still_wanted(c) + self.kept(c, keep));
        let (mut stone, mut bricks) = (spare(Cargo::Stone, ROOF_STONE_KEPT), spare(Cargo::RoofTiles, TILES_KEEP));
        // (A cottage to be joined into a town house gets no roof meanwhile.)
        let partners: Vec<u16> = self.buildings.iter().flatten().filter_map(|b| b.joining).collect();
        for (i, b) in self.buildings.iter_mut().enumerate() {
            let Some(b) = b.as_mut().filter(|b| b.built && b.kind().is_home() && b.residents > 0 && !b.roofing && !b.hurt() && !partners.contains(&(i as u16))) else { continue };
            let Some((cargo, wanted)) = next_roof(b) else { continue };
            let left = if cargo == Cargo::Stone { &mut stone } else { &mut bricks };
            if *left >= wanted {
                *left -= wanted;
                b.roofing = true;
                self.roofs.push(i as u16);
            }
        }
    }

    /// A house's tier up, its new roof done: the stone or bricks used, the
    /// house drawn again under it, a flag up.
    pub(super) fn roofed(&mut self, h: u16) {
        // (A join is done after the villagers' pass, `finish_joins`: this is
        // called from within it, where `Game::npcs` is empty, and the second
        // cottage's household was never moved - 2026-11-24.)
        if self.buildings.get(h as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.joining.is_some()) {
            if !self.joins_done.contains(&h) {
                self.joins_done.push(h);
            }
            return;
        }
        let Some(b) = self.buildings.get_mut(h as usize).and_then(|b| b.as_mut()).filter(|b| b.roofing) else { return };
        let Some((cargo, wanted)) = next_roof(b) else { return };
        let used = b.goods[cargo as usize].min(wanted);
        b.goods[cargo as usize] -= used;
        b.tier += 1;
        b.style = b.tier - 1;
        (b.roofing, b.roof_work) = (false, 0);
        b.restamp(&mut self.world);
        self.flow[cargo as usize][1] += used;
        self.roofs.retain(|&r| r != h);
        self.cheers.push(h);
    }

    /// The cottage beside a cottage, in its row (`ROW_PLOT` along it, either
    /// way, turned the same way), that the two could be joined with, and the
    /// town house they would make: at their middle, facing as the first.
    fn join_partner(&self, a: u16) -> Option<(u16, Pose)> {
        let pa = self.buildings.get(a as usize)?.as_ref()?.pose;
        let cottage = |b: &Building| b.built && b.kind() == Kind::House && !b.roofing && b.joining.is_none();
        self.buildings.iter().enumerate().find_map(|(j, b)| {
            let b = b.as_ref().filter(|b| j as u16 != a && cottage(b))?;
            let (rx, ry) = (b.pose.x - pa.x, b.pose.y - pa.y);
            // (Along the row is across the house: u in its own terms.)
            let (along, across) = (-rx * pa.dy + ry * pa.dx, rx * pa.dx + ry * pa.dy);
            let lined = (along.abs() - ROW_PLOT).abs() <= 3.0 && across.abs() <= 3.0 && b.pose.dx * pa.dx + b.pose.dy * pa.dy > 0.98;
            lined.then(|| (j as u16, Pose { mirror: false, span: 0, kind: Kind::TownHouse, x: ((pa.x + b.pose.x) / 2.0).floor() + 0.5, y: ((pa.y + b.pose.y) / 2.0).floor() + 0.5, dx: pa.dx, dy: pa.dy }))
        })
    }

    /// The cottage `a` is to be joined with, the town house the two make
    /// and its door: turned across the end of their block where they end
    /// one (`join_turned`) and it stands there with nobody's door shut,
    /// else at their middle.
    fn join_of(&mut self, a: u16) -> Option<(u16, Pose, (u16, u16))> {
        let (b, pose) = self.join_partner(a)?;
        if let Some(turned) = self.join_turned(&pose)
            && let Some(door) = self.join_fits(a, b, &turned, true)
        {
            return Some((b, turned, door));
        }
        Some((b, pose, self.join_fits(a, b, &pose, false)?))
    }

    /// Would the town house stand where the two cottages are, were they
    /// gone - with `lanes`, on no lane before a door, and nothing on its
    /// own? Its door, if so. (They are lifted off the map to see, and put
    /// back.)
    fn join_fits(&mut self, a: u16, b: u16, pose: &Pose, lanes: bool) -> Option<(u16, u16)> {
        let (ba, bb) = (self.buildings[a as usize].take()?, self.buildings[b as usize].take());
        let Some(bb) = bb else {
            self.buildings[a as usize] = Some(ba);
            return None;
        };
        ba.pose.unstamp_as(&mut self.world, false);
        bb.pose.unstamp_as(&mut self.world, false);
        let door = pose.can_place(&self.world, &self.buildings).ok().filter(|_| !lanes || !self.blocks_a_door(pose));
        ba.restamp(&mut self.world);
        bb.restamp(&mut self.world);
        (self.buildings[a as usize], self.buildings[b as usize]) = (Some(ba), Some(bb));
        door
    }

    /// Daily, from TOWN_HOUSE_PEOPLE villagers while there is the wood: two
    /// cottages side by side in a row are to be joined into a town house
    /// (the owner, 2026-11-21) - the first takes JOIN_WOOD
    /// wood, brought to it, and a roofer's work, as a new roof does;
    /// JOINS_AT_ONCE pairs at a time.
    pub(super) fn plan_joins(&mut self) {
        let joining = self.buildings.iter().flatten().filter(|b| b.joining.is_some()).count();
        if joining >= JOINS_AT_ONCE || self.villagers() < TOWN_HOUSE_PEOPLE || self.wood < JOIN_WOOD {
            return;
        }
        for a in 0..self.buildings.len() as u16 {
            if !self.buildings[a as usize].as_ref().is_some_and(|b| b.built && b.kind() == Kind::House && !b.roofing && b.joining.is_none()) {
                continue;
            }
            let Some((b, ..)) = self.join_of(a) else { continue };
            if let Some(h) = self.buildings[a as usize].as_mut() {
                (h.joining, h.roofing, h.roof_work) = (Some(b), true, 0);
            }
            self.roofs.push(a);
            return;
        }
    }

    /// The joins whose work was done in this tick's pass over the villagers
    /// (`roofed`), carried out now that the villagers are all in their place.
    pub(super) fn finish_joins(&mut self) {
        for h in std::mem::take(&mut self.joins_done) {
            self.join_houses(h);
        }
    }

    /// The work on two cottages joining done (`plan_joins`): the second's
    /// household moves in with the first's, what it held with them, and it
    /// is gone; the first is a town house where the two stood. If the town
    /// house no longer fits, or the second is gone, the work is let be and
    /// the wood stays at the cottage.
    fn join_houses(&mut self, a: u16) {
        self.roofs.retain(|&r| r != a);
        let Some(b) = self.buildings[a as usize].as_mut().and_then(|h| { let b = h.joining.take(); (h.roofing, h.roof_work) = (false, 0); b }) else { return };
        let partner = self.buildings.get(b as usize).and_then(|x| x.as_ref()).is_some_and(|x| x.built && x.kind() == Kind::House);
        let Some((_, pose, door)) = self.join_of(a).filter(|&(j, ..)| partner && j == b) else { return };
        // The second's people and goods to the first; the second gone.
        let gone = self.buildings[b as usize].as_ref().unwrap();
        let (goods, residents) = (gone.goods, gone.residents);
        for n in self.npcs.iter_mut() {
            if n.home == b {
                n.home = a;
            }
            if n.at == b {
                n.at = a;
            }
        }
        self.roofs.retain(|&r| r != b);
        let _ = self.demolish(b);
        let Some(mut h) = self.buildings[a as usize].take() else { return };
        h.pose.unstamp_as(&mut self.world, false);
        // (The wood brought for it used.)
        for (c, n) in roof_needs_of_town_house() {
            h.goods[c as usize] = h.goods[c as usize].saturating_sub(n);
            self.flow[c as usize][1] += n;
        }
        for c in 0..h.goods.len() {
            h.goods[c] += goods[c];
        }
        (h.pose, h.door, h.residents) = (pose, door, h.residents + residents);
        // (Whole: a cottage's work is half a town house's, and it stood damaged.)
        h.progress = h.kind().build_work();
        pose.clear_ground(&mut self.world, door);
        self.buildings[a as usize] = Some(h);
        self.clear_rest(a);
        if let Some(h) = self.buildings[a as usize].as_ref() {
            h.restamp(&mut self.world);
        }
        self.rebuild_nav_around(&pose);
        self.cheers.push(a);
    }

    /// What a grown-up works faster or slower for (the owner, 2026-12-03),
    /// each in their window (`Game::explain`): ale at an alehouse, the food
    /// in their pantry, their roof, and hunger.
    pub fn work_bonuses(&self, n: &Npc) -> [Bonus; 4] {
        let home = self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).filter(|b| b.kind().is_home());
        let varied = home.is_some_and(|b| Cargo::EDIBLE.iter().filter(|&&c| b.goods[c as usize] > 0).count() >= VARIETY_KINDS);
        let tier = home.map_or(1, |b| b.tier.clamp(1, 3)) as usize;
        [
            (if n.had_ale(self.clock.day()) { ALE_PACE } else { 1.0 }, "AT THE ALEHOUSE IN THE PAST 3 DAYS"),
            (if varied { VARIETY_PACE } else { 1.0 }, "THREE KINDS OF FOOD AT HOME"),
            (ROOF_PACE[tier - 1], "A TILED ROOF AT HOME"),
            (if n.hunger > 0 { HUNGRY_PACE } else { 1.0 }, "HUNGRY"),
        ]
    }

    /// A grown-up's pace at work from their bonuses. (Every trade's work
    /// goes by it - a workshop's batch, a miner's, a forester's, a farm's, a
    /// fisher's catch, a forager's and a hunter's rounds, a hay cutter's swath.)
    pub(super) fn work_pace(&self, n: &Npc) -> f32 {
        self.work_bonuses(n).iter().map(|b| b.0).product()
    }

    /// The pace at the tools trades: the workplace's tools, by their own
    /// pace - and at a forester's, FORESTER_PACE.
    pub(super) fn pace_of(&self, n: &Npc) -> f32 {
        let job = self.buildings.get(n.job as usize).and_then(|b| b.as_ref());
        let tools = job.map_or(1.0, |b| b.tool_pace());
        let trade = if job.is_some_and(|b| b.kind() == Kind::Woodcutter) { FORESTER_PACE } else { 1.0 };
        tools * trade * self.work_pace(n)
    }

    /// Ticks to fell a tree, or to cut one up: CHOP_TICKS at the forester's
    /// pace, whoever holds the axe (the owner, 2026-11-27: the builders
    /// clearing a site, a charcoal burner and the free hands worked at the
    /// full pace till then, and the sites gave 60-80% of a young town's
    /// wood). But for a farmer clearing the farm's land, at the farm's pace
    /// as before: a farm in the forest is to sow its first spring (the
    /// owner, 2026-11-26), and the farms gave 0-4% of the wood.
    pub(super) fn fell_ticks(&self, n: &Npc) -> u32 {
        let own = match self.kind_of(n.job) {
            // (Its own factor is in `pace_of`.)
            Some(Kind::Woodcutter) => true,
            Some(Kind::Farm) => n.site == NONE,
            _ => false,
        };
        (CHOP_TICKS as f32 / (self.pace_of(n) * if own { 1.0 } else { FORESTER_PACE })) as u32
    }
}
