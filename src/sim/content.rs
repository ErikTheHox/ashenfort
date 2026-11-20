//! Contentment (`dokumentation/happiness-plan.md`): each household's, from
//! the needs of its house's tier being met, worked out once a day.

use super::building::{Building, Kind, NONE};
use super::npc::Cargo;
use super::Game;
use crate::config::*;

/// What a household needs, by the tier of its house: a cottage the first
/// three, a shingled house the next three as well, a tiled one all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HouseNeed {
    Food,
    Water,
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
pub const NEEDS: usize = 10;

impl HouseNeed {
    pub const ALL: [HouseNeed; NEEDS] = [
        HouseNeed::Food,
        HouseNeed::Water,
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
            HouseNeed::Food | HouseNeed::Water | HouseNeed::Warmth => 1,
            HouseNeed::Clothes | HouseNeed::Pottery | HouseNeed::Market | HouseNeed::FirePit => 2,
            HouseNeed::Ale | HouseNeed::Variety | HouseNeed::Safe => 3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            HouseNeed::Food => "FOOD",
            HouseNeed::Water => "WATER",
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

/// What each lived-in house's household is: all fed, all with water, all
/// dressed for the winter, any of the grown-ups with ale last evening.
#[derive(Clone, Copy, Default)]
struct Household {
    people: u32,
    hungry: bool,
    thirsty: bool,
    bare: bool,
    ale: bool,
}

impl Game {
    /// Once a day, each lived-in house's needs reckoned and its contentment
    /// moved CONTENT_STEP toward what they are worth: the share of its tier's
    /// needs met, and TAVERN_CHEER more with a tavern within TAVERN_NEAR.
    pub(super) fn tend_contentment(&mut self, day: u32) {
        let spring = self.clock.next_spring();
        let mut homes = vec![Household::default(); self.buildings.len()];
        for n in self.npcs.iter().filter(|n| n.home != NONE && !n.guest) {
            let Some(h) = homes.get_mut(n.home as usize) else { continue };
            h.people += 1;
            h.hungry |= n.hunger > 0;
            h.thirsty |= n.thirst > 0;
            h.bare |= n.worn_out < spring;
            h.ale |= n.adult(day) && n.ale_day + 1 >= day && n.ale_day > 0;
        }
        let built = |kind: Kind| -> Vec<(f32, f32)> { self.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).map(|b| (b.pose.x, b.pose.y)).collect() };
        let (markets, pits, taverns) = (built(Kind::Market), built(Kind::FirePit), built(Kind::Tavern));
        let near = |list: &[(f32, f32)], b: &Building, reach: f32| list.iter().any(|p| (p.0 - b.pose.x).powi(2) + (p.1 - b.pose.y).powi(2) <= reach * reach);
        let cold = HEAT_BY_SEASON[self.clock.season()] > 0;
        let season_start = (day - day % SEASON_DAYS) as i32;
        let mut roofs = Vec::new();
        // (Nobody leaves while the dead are on the map.)
        let trapped = !self.skeletons.is_empty();
        for (i, b) in self.buildings.iter_mut().enumerate() {
            let Some(b) = b.as_mut().filter(|b| b.built && b.kind().is_home()) else { continue };
            let h = homes[i];
            if h.people == 0 {
                continue;
            }
            let kinds = Cargo::EDIBLE.iter().filter(|&&c| b.goods[c as usize] > 0).count();
            let met = |need: HouseNeed| match need {
                HouseNeed::Food => !h.hungry,
                HouseNeed::Water => !WATER_NEEDED || (!h.thirsty && !b.dry),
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
            let tavern = near(&taverns, b, TAVERN_NEAR);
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
                } else if day as i32 - b.happy_since >= TIER_DAYS && !b.roofing && next_roof(b.tier).is_some() {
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

    /// A grown-up's pace at work from their household's mood (1 with no
    /// home): HAPPY_PACE, 1 or UNHAPPY_PACE.
    pub(super) fn mood_pace(&self, n: &super::npc::Npc) -> f32 {
        match self.buildings.get(n.home as usize).and_then(|b| b.as_ref()).filter(|b| b.kind().is_home()).map(|b| Mood::of(b.content)) {
            Some(Mood::Happy) => HAPPY_PACE,
            Some(Mood::Unhappy) => UNHAPPY_PACE,
            _ => 1.0,
        }
    }

    /// The pace at the tools trades: the town's (tools, ale) by the
    /// household's mood.
    pub(super) fn pace_of(&self, n: &super::npc::Npc) -> f32 {
        self.tool_pace * self.mood_pace(n)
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
