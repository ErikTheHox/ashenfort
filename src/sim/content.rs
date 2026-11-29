//! Contentment (`dokumentation/happiness-plan.md`): each household's, from
//! the needs of its house's tier being met, worked out once a day.

use super::building::{Building, Kind, Pose, NONE};
use super::npc::Cargo;
use super::Game;
use crate::config::*;

/// What a household needs, by the tier of its house: a cottage the first
/// two, a shingled house the next four as well, a tiled one all. (Water
/// was one until 2026-11-20, when nobody needed it any more.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HouseNeed {
    Food,
    Warmth,
    Clothes,
    Pottery,
    Market,
    FirePit,
    Ale,
    Variety,
    Safe,
}

/// How many needs there are (`HouseNeed::ALL`).
pub const NEEDS: usize = 9;

impl HouseNeed {
    pub const ALL: [HouseNeed; NEEDS] = [
        HouseNeed::Food,
        HouseNeed::Warmth,
        HouseNeed::Clothes,
        HouseNeed::Pottery,
        HouseNeed::Market,
        HouseNeed::FirePit,
        HouseNeed::Ale,
        HouseNeed::Variety,
        HouseNeed::Safe,
    ];

    /// The tier from which a house needs it.
    pub fn tier(self) -> u8 {
        match self {
            HouseNeed::Food | HouseNeed::Warmth => 1,
            HouseNeed::Clothes | HouseNeed::Pottery | HouseNeed::Market | HouseNeed::FirePit => 2,
            HouseNeed::Ale | HouseNeed::Variety | HouseNeed::Safe => 3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            HouseNeed::Food => "FOOD",
            HouseNeed::Warmth => "WARMTH",
            HouseNeed::Clothes => "CLOTHES",
            HouseNeed::Pottery => "POTTERY",
            HouseNeed::Market => "A MARKET",
            HouseNeed::FirePit => "A FIRE PIT",
            HouseNeed::Ale => "ALE",
            HouseNeed::Variety => "KINDS OF FOOD",
            HouseNeed::Safe => "SAFETY",
        }
    }

    fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// What a house's next roof takes, from its tier: wood for shingles, roof
/// tiles from the tile kiln for tiles; none past tiles.
pub fn next_roof(tier: u8) -> Option<(Cargo, u32)> {
    match tier {
        1 => Some((Cargo::Wood, ROOF_WOOD)),
        2 => Some((Cargo::RoofTiles, ROOF_TILES)),
        _ => None,
    }
}

/// What a house's work on its roof takes: its next roof's (`next_roof`),
/// or - joining the cottage beside it into a town house - JOIN_WOOD wood.
pub fn roof_needs(b: &super::building::Building) -> Vec<(Cargo, u32)> {
    if b.joining.is_some() {
        roof_needs_of_town_house()
    } else {
        next_roof(b.tier).into_iter().collect()
    }
}

/// What joining two cottages into a town house uses: JOIN_WOOD wood.
fn roof_needs_of_town_house() -> Vec<(Cargo, u32)> {
    vec![(Cargo::Wood, JOIN_WOOD)]
}

/// The bit in `Building::needs` for a tavern within TAVERN_NEAR.
pub const TAVERN_BIT: u16 = 1 << 15;

/// How a household feels, by its contentment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Happy,
    Content,
    Unhappy,
}

impl Mood {
    pub fn of(content: u8) -> Mood {
        if content >= CONTENT_HAPPY {
            Mood::Happy
        } else if content < CONTENT_UNHAPPY {
            Mood::Unhappy
        } else {
            Mood::Content
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mood::Happy => "HAPPY",
            Mood::Content => "CONTENT",
            Mood::Unhappy => "UNHAPPY",
        }
    }
}

impl Building {
    /// Is this need of the household met (as of the last day's reckoning)?
    pub fn need_met(&self, need: HouseNeed) -> bool {
        self.needs & need.bit() != 0
    }

    /// The needs of its tier the household goes without.
    pub fn wants(&self) -> Vec<HouseNeed> {
        HouseNeed::ALL.into_iter().filter(|n| n.tier() <= self.tier && !self.need_met(*n)).collect()
    }
}

/// What each lived-in house's household is: all fed, all
/// dressed for the winter, any of the grown-ups with ale last evening.
#[derive(Clone, Copy, Default)]
struct Household {
    people: u32,
    /// Its grown-ups who go to an inn of an evening (a third of them).
    drinkers: usize,
    hungry: bool,
    bare: bool,
    ale: bool,
}

impl Game {
    /// Once a day, each lived-in house's needs reckoned and its contentment
    /// moved CONTENT_STEP toward what they are worth: the share of its tier's
    /// needs met, and TAVERN_CHEER more with an inn within TAVERN_WALK_SECS'
    /// walk. Each house's drinkers are given the nearest inn in that reach
    /// with seats left for them (`Building::inn`), the houses in turn.
    pub(super) fn tend_contentment(&mut self, day: u32) {
        let spring = self.clock.next_spring();
        let mut homes = vec![Household::default(); self.buildings.len()];
        for n in self.npcs.iter().filter(|n| n.home != NONE && !n.guest) {
            let Some(h) = homes.get_mut(n.home as usize) else { continue };
            h.people += 1;
            h.drinkers += (n.adult(day) && n.id.is_multiple_of(3)) as usize;
            h.hungry |= n.hunger > 0;
            h.bare |= n.worn_out < spring;
            h.ale |= n.adult(day) && n.ale_day + 1 >= day && n.ale_day > 0;
        }
        let built = |kind: Kind| -> Vec<(f32, f32)> { self.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).map(|b| (b.pose.x, b.pose.y)).collect() };
        let (markets, pits) = (built(Kind::Market), built(Kind::FirePit));
        // Which houses have an inn within a walk, and where their drinkers go.
        let inns: Vec<(u16, usize)> = self.taverns.iter().filter_map(|&t| self.buildings[t as usize].as_ref().filter(|b| b.built).map(|b| (t, b.kind().seats().len()))).collect();
        let mut seats: Vec<usize> = inns.iter().map(|i| i.1).collect();
        let furthest = TAVERN_WALK_SECS * TICKS_PER_SEC as f32 * NPC_SPEED * ROAD_PACE;
        let mut inn_of = vec![(false, NONE); self.buildings.len()];
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built && b.kind().is_home() && homes[i].people > 0) else { continue };
            let door = b.door_px();
            let mut near: Vec<(f32, usize)> = inns
                .iter()
                .enumerate()
                .filter(|&(_, &(t, _))| self.buildings[t as usize].as_ref().is_some_and(|inn| (inn.pose.x - door.0).hypot(inn.pose.y - door.1) <= furthest))
                .filter_map(|(k, &(t, _))| self.walk_secs(door, t).filter(|&s| s <= TAVERN_WALK_SECS).map(|s| (s, k)))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let pick = near.iter().map(|&(_, k)| k).find(|&k| seats[k] > 0);
            if let Some(k) = pick {
                seats[k] = seats[k].saturating_sub(homes[i].drinkers);
            }
            inn_of[i] = (!near.is_empty(), pick.map_or(NONE, |k| inns[k].0));
        }
        // Which garrisons have one within the same walk: their soldiers
        // fight TAVERN_FIGHT harder (`Game::rallied`; the owner, 2026-11-25).
        let rallied: Vec<bool> = self
            .buildings
            .iter()
            .map(|b| {
                b.as_ref().filter(|b| b.built && super::war::is_garrison(b.kind())).is_some_and(|b| {
                    let door = b.door_px();
                    inns.iter().any(|&(t, _)| self.buildings[t as usize].as_ref().is_some_and(|inn| (inn.pose.x - door.0).hypot(inn.pose.y - door.1) <= furthest) && self.walk_secs(door, t).is_some_and(|s| s <= TAVERN_WALK_SECS))
                })
            })
            .collect();
        for (b, rallied) in self.buildings.iter_mut().zip(rallied) {
            if let Some(b) = b.as_mut().filter(|b| super::war::is_garrison(b.kind())) {
                // (A garrison keeps no household's needs: the tavern's bit alone.)
                b.needs = if rallied { TAVERN_BIT } else { 0 };
            }
        }
        let near = |list: &[(f32, f32)], b: &Building, reach: f32| list.iter().any(|p| (p.0 - b.pose.x).powi(2) + (p.1 - b.pose.y).powi(2) <= reach * reach);
        let cold = HEAT_BY_SEASON[self.clock.season()] > 0;
        let season_start = (day - day % SEASON_DAYS) as i32;
        let mut roofs = Vec::new();
        // (Nobody leaves while the dead are on the map.)
        let trapped = !self.skeletons.is_empty();
        // (A cottage to be joined into a town house earns no roof meanwhile.)
        let partners: Vec<u16> = self.buildings.iter().flatten().filter_map(|b| b.joining).collect();
        for (i, b) in self.buildings.iter_mut().enumerate() {
            let Some(b) = b.as_mut().filter(|b| b.built && b.kind().is_home()) else { continue };
            let h = homes[i];
            if h.people == 0 {
                continue;
            }
            let kinds = Cargo::EDIBLE.iter().filter(|&&c| b.goods[c as usize] > 0).count();
            let met = |need: HouseNeed| match need {
                HouseNeed::Food => !h.hungry,
                HouseNeed::Warmth => !cold || b.heat > 0,
                HouseNeed::Clothes => !h.bare,
                HouseNeed::Pottery => b.pots_until > day as i32,
                HouseNeed::Market => near(&markets, b, MARKET_REACH),
                HouseNeed::FirePit => near(&pits, b, FIRE_REACH),
                HouseNeed::Ale => h.ale,
                HouseNeed::Variety => kinds >= VARIETY_KINDS,
                HouseNeed::Safe => b.loss_day < season_start,
            };
            let flags = HouseNeed::ALL.map(met);
            let tavern = inn_of[i].0;
            b.inn = inn_of[i].1;
            let mut needs = HouseNeed::ALL.into_iter().zip(flags).filter(|&(_, m)| m).fold(0, |acc, (n, _)| acc | n.bit());
            if tavern {
                needs |= TAVERN_BIT;
            }
            b.needs = needs;
            let (all, got) = HouseNeed::ALL.into_iter().zip(flags).filter(|(n, _)| n.tier() <= b.tier).fold((0u32, 0u32), |(a, g), (_, m)| (a + 1, g + m as u32));
            let worth = (got * 100 / all.max(1)) as u8;
            let target = worth.saturating_add(if tavern { TAVERN_CHEER } else { 0 }).min(100);
            b.content = if b.content < target { (b.content + CONTENT_STEP).min(target) } else { b.content.saturating_sub(CONTENT_STEP).max(target) };
            // Happy a season on end with all its tier's needs met: the house
            // earns its next roof, if the town can make it.
            if Mood::of(b.content) == Mood::Happy && got == all {
                if b.happy_since < 0 {
                    b.happy_since = day as i32;
                } else if day as i32 - b.happy_since >= TIER_DAYS && !b.roofing && next_roof(b.tier).is_some() && !partners.contains(&(i as u16)) {
                    b.roofing = true;
                    roofs.push(i as u16);
                }
            } else {
                b.happy_since = -1;
            }
            // Unhappy two seasons on end: the household packs up and leaves.
            // No longer unhappy - as when kept in town by the dead and things
            // got better meanwhile - those still here stay.
            if Mood::of(b.content) == Mood::Unhappy {
                if b.unhappy_since < 0 {
                    b.unhappy_since = day as i32;
                } else if day as i32 - b.unhappy_since >= LEAVE_DAYS && !trapped {
                    b.leaving = true;
                }
            } else {
                (b.unhappy_since, b.leaving) = (-1, false);
            }
        }
        self.roofs.extend(roofs);
        // The town's average, and how many houses went without each need,
        // against the reckoning before (the top bar's figure and its why).
        let (mut sum, mut count, mut wants) = (0u32, 0u32, [0u16; NEEDS]);
        for b in self.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home() && b.residents > 0) {
            (sum, count) = (sum + b.content as u32, count + 1);
            for n in b.wants() {
                wants[n as usize] += 1;
            }
        }
        let d = &mut self.daily;
        (d.content_was, d.wants_was) = (d.content, d.wants);
        (d.content, d.wants) = ((sum / count.max(1)) as u8, wants);
    }

    /// A house's tier up, its new roof done: the wood or tiles used, the
    /// house drawn again under it, a flag up.
    pub(super) fn roofed(&mut self, h: u16, day: u32) {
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
        let Some((cargo, wanted)) = next_roof(b.tier) else { return };
        let used = b.goods[cargo as usize].min(wanted);
        b.goods[cargo as usize] -= used;
        b.tier += 1;
        b.style = b.tier - 1;
        (b.roofing, b.roof_work, b.happy_since) = (false, 0, day as i32);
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
        let day = self.clock.day();
        for h in std::mem::take(&mut self.joins_done) {
            self.join_houses(h, day);
        }
    }

    /// The work on two cottages joining done (`plan_joins`): the second's
    /// household moves in with the first's, what it held with them, and it
    /// is gone; the first is a town house where the two stood. If the town
    /// house no longer fits, or the second is gone, the work is let be and
    /// the wood stays at the cottage.
    fn join_houses(&mut self, a: u16, day: u32) {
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
        (h.pose, h.door, h.residents, h.happy_since) = (pose, door, h.residents + residents, day as i32);
        pose.clear_ground(&mut self.world, door);
        h.restamp(&mut self.world);
        self.buildings[a as usize] = Some(h);
        self.rebuild_nav_around(&pose);
        self.cheers.push(a);
    }

    /// A grown-up's pace at work from their household's mood (1 with no
    /// home): HAPPY_PACE, 1 or UNHAPPY_PACE; TAVERN_PACE with an inn near.
    /// (And by its roof, ROOF_PACE, all of it at BASE_PACE: the owner,
    /// 2026-11-25. Every trade's work goes by it - a workshop's batch, a
    /// miner's, a forester's, a farm's, a fisher's catch, a forager's and a
    /// hunter's rounds, a hay cutter's swath.)
    pub(super) fn mood_pace(&self, n: &super::npc::Npc) -> f32 {
        let home = self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).filter(|b| b.kind().is_home());
        let mood = match home.map(|b| Mood::of(b.content)) {
            Some(Mood::Happy) => HAPPY_PACE,
            Some(Mood::Unhappy) => UNHAPPY_PACE,
            _ => 1.0,
        };
        let roof = home.map_or(1.0, |b| ROOF_PACE[(b.tier.clamp(1, 3) - 1) as usize]);
        // (A tavern or an alehouse within a walk of the house: TAVERN_PACE,
        // the owner, 2026-11-25.)
        let tavern = if home.is_some_and(|b| b.needs & TAVERN_BIT != 0) { TAVERN_PACE } else { 1.0 };
        BASE_PACE * roof * mood * tavern
    }

    /// The pace at the tools trades: the workplace's tools, the town's ale,
    /// by the household's mood - and at a forester's, FORESTER_PACE.
    pub(super) fn pace_of(&self, n: &super::npc::Npc) -> f32 {
        let job = self.buildings.get(n.job as usize).and_then(|b| b.as_ref());
        let tools = job.map_or(1.0, |b| b.tool_pace());
        let trade = if job.is_some_and(|b| b.kind() == Kind::Woodcutter) { FORESTER_PACE } else { 1.0 };
        tools * trade * self.cheer_pace * self.mood_pace(n)
    }

    /// Ticks to fell a tree, or to cut one up: CHOP_TICKS at the forester's
    /// pace, whoever holds the axe (the owner, 2026-11-27: the builders
    /// clearing a site, a charcoal burner and the free hands worked at the
    /// full pace till then, and the sites gave 60-80% of a young town's
    /// wood). But for a farmer clearing the farm's land, at the farm's pace
    /// as before: a farm in the forest is to sow its first spring (the
    /// owner, 2026-11-26), and the farms gave 0-4% of the wood.
    pub(super) fn fell_ticks(&self, n: &super::npc::Npc) -> u32 {
        let own = match self.kind_of(n.job) {
            // (Its own factor is in `pace_of`.)
            Some(Kind::Woodcutter) => true,
            Some(Kind::Farm) => n.site == NONE,
            _ => false,
        };
        (CHOP_TICKS as f32 / (self.pace_of(n) * if own { 1.0 } else { FORESTER_PACE })) as u32
    }

    /// How the town draws newcomers and keeps travellers, by the average
    /// contentment of its lived-in houses: DRAW_LEAST to DRAW_MOST (1 with
    /// no house lived in yet).
    pub fn draw(&self) -> f32 {
        let (sum, count) = self.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home() && b.residents > 0).fold((0u32, 0u32), |(s, c), b| (s + b.content as u32, c + 1));
        if count == 0 {
            return 1.0;
        }
        DRAW_LEAST + (DRAW_MOST - DRAW_LEAST) * sum as f32 / (count * 100) as f32
    }

    /// Lived-in houses happy, content and unhappy.
    pub fn moods(&self) -> [usize; 3] {
        let mut m = [0; 3];
        for b in self.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home() && b.residents > 0) {
            m[Mood::of(b.content) as usize] += 1;
        }
        m
    }
}
