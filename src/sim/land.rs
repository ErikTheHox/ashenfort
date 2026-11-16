//! Reading the land: what a farm, a hunter or a mine could expect from a spot.
//! The player sees this as an aura while placing; villagers use the same
//! numbers when they choose where to found something themselves.

use super::building::*;
use super::Game;
use crate::config::*;
use crate::world::*;

/// What a pixel is worth to a farm.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Soil {
    /// Nothing can be grown here: rock, sand, water, a path, a building.
    Barren,
    /// Would grow crops of this fertility (1..=100) once the trees are cleared.
    Forest(u32),
    /// Open ground of this fertility.
    Open(u32),
}

/// What a farm at some spot could come to.
#[derive(Clone, Copy, Default, Debug)]
pub struct Potential {
    /// 0..=1: how full and how fertile the field would be, compared with a
    /// full field on the best soil.
    pub share: f32,
    /// How many people that would feed.
    pub feeds: u32,
    /// 0..=1: how much of the field is forest that must be cleared first.
    pub forest: f32,
    /// 0..=1: how much of the field is poor soil.
    pub poor: f32,
}

/// What water does for a farm's fields, in percent: more the nearer it is,
/// less where there is none.
pub fn water_bonus(distance: f32) -> i32 {
    if distance >= WATER_SEARCH {
        -WATER_DRY
    } else {
        (WATER_BONUS * (1.0 - distance / WATER_REACH)).max(0.0) as i32
    }
}

impl Game {
    /// About how far it is from a point to open water (a lake or the river),
    /// up to `most` pixels: the nearest square ring around it that touches some.
    pub fn water_distance(&self, x: f32, y: f32, most: f32) -> f32 {
        let w = &self.world;
        let (cx, cy) = (x as i32, y as i32);
        let wet = |px: i32, py: i32| w.inside(px, py) && is_water(w.ground[w.idx(px as usize, py as usize)]);
        let mut r = 0;
        while (r as f32) < most {
            for k in (-r..=r).step_by(3) {
                if wet(cx + k, cy - r) || wet(cx + k, cy + r) || wet(cx - r, cy + k) || wet(cx + r, cy + k) {
                    return r as f32;
                }
            }
            r += 3;
        }
        most
    }

    pub fn soil(&self, x: i32, y: i32) -> Soil {
        let w = &self.world;
        if !w.inside(x, y) {
            return Soil::Barren;
        }
        let i = w.idx(x as usize, y as usize);
        let f = fertility(w.ground[i]);
        if f == 0 || w.cover[i] >= C_PORCH || w.wear[i] >= WEAR_NO_SOW {
            Soil::Barren
        } else if w.canopy[i] != 0 {
            Soil::Forest(f)
        } else {
            Soil::Open(f)
        }
    }

    /// Where the other farms stand (built or still sites), leaving out `except`.
    pub fn other_farms(&self, except: Option<u16>) -> Vec<(f32, f32)> {
        self.buildings
            .iter()
            .enumerate()
            .filter(|(i, _)| Some(*i as u16) != except)
            .filter_map(|(_, b)| b.as_ref())
            .filter(|b| b.kind() == Kind::Farm)
            .map(|b| (b.pose.x, b.pose.y))
            .collect()
    }

    /// What a farm standing at (x, y) could come to. A farm sows the nearest
    /// free ground first, up to its yearly cap, so this looks at exactly that
    /// ground: poor soil counts for less, and ground another farm also reaches
    /// counts half.
    pub fn farm_potential(&self, x: f32, y: f32, except: Option<u16>) -> Potential {
        const STEP: i32 = 3;
        let others = self.other_farms(except);
        let reach2 = (FIELD_RADIUS * FIELD_RADIUS) as f32;
        let mut ground: Vec<(i32, u32, bool, bool)> = Vec::new();
        for dy in (-FIELD_RADIUS..=FIELD_RADIUS).step_by(STEP as usize) {
            for dx in (-FIELD_RADIUS..=FIELD_RADIUS).step_by(STEP as usize) {
                let d2 = dx * dx + dy * dy;
                if d2 >= (FIELD_RADIUS - 1) * (FIELD_RADIUS - 1) {
                    continue;
                }
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                let (worth, forest) = match self.soil(px, py) {
                    Soil::Barren => continue,
                    Soil::Forest(f) => (f, true),
                    Soil::Open(f) => (f, false),
                };
                let shared = others.iter().any(|o| (o.0 - px as f32).powi(2) + (o.1 - py as f32).powi(2) < reach2);
                ground.push((d2, if shared { worth / 2 } else { worth }, forest, worth < 60));
            }
        }
        ground.sort_unstable();
        let full = (FIELD_CAP / (STEP * STEP) as u32) as usize;
        let field = &ground[..ground.len().min(full)];
        let worth: u32 = field.iter().map(|g| g.1).sum();
        let share = worth as f32 / (full * 100) as f32;
        Potential {
            share,
            feeds: (share * FIELD_CAP as f32 / HARVEST_PX_PER_FOOD as f32 / YEAR_DAYS as f32) as u32,
            forest: field.iter().filter(|g| g.2).count() as f32 / full as f32,
            poor: field.iter().filter(|g| g.3).count() as f32 / field.len().max(1) as f32,
        }
    }

    /// Share of the ground within `radius` of a point that is under trees.
    pub fn forest_around(&self, x: f32, y: f32, radius: i32) -> f32 {
        let (mut trees, mut all) = (0, 0);
        for dy in (-radius..=radius).step_by(6) {
            for dx in (-radius..=radius).step_by(6) {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if dx * dx + dy * dy <= radius * radius && self.world.inside(px, py) {
                    all += 1;
                    trees += (self.world.canopy[self.world.idx(px as usize, py as usize)] != 0) as u32;
                }
            }
        }
        trees as f32 / all.max(1) as f32
    }

    /// The node a mine of this kind standing at (x, y) would work, if any,
    /// and whether a mine already works it.
    pub fn node_at(&self, kind: Kind, x: f32, y: f32) -> Option<((f32, f32), bool)> {
        let ore = kind.quarries()?;
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) < NODE_REACH * NODE_REACH;
        let &(nx, ny, _) = self.world.nodes.iter().find(|&&(nx, ny, o)| o == ore && near((nx, ny), (x, y)))?;
        let taken = self.buildings.iter().flatten().any(|b| b.kind() == kind && near((b.pose.x, b.pose.y), (nx, ny)));
        Some(((nx, ny), taken))
    }

    /// Roughly how much a building would make in a year, worked by a full
    /// crew, as things stand: for those where it can be told - a farm by its
    /// fields, the mines, wells, docks and workshops by their rates. A
    /// workshop's figure is if it never lacks what it works on.
    pub fn expected_year(&self, b: &Building, index: u16) -> Option<u32> {
        let worked = |ticks: f32| b.kind().jobs() as f32 * WORK_SHARE * DAY_TICKS as f32 / ticks * YEAR_DAYS as f32;
        let year = match b.kind() {
            Kind::Farm => {
                let s = b.sweep.as_ref().filter(|s| s.crop < CATTLE)?;
                let fields = self.farm_potential(b.pose.x, b.pose.y, Some(index)).feeds * YEAR_DAYS;
                (fields as f32 * (100 + s.bonus) as f32 / 100.0).max(0.0)
            }
            Kind::Mine | Kind::CoalMine | Kind::IronMine => worked(MINE_TICKS as f32 / (self.mine_yield(b) * self.tool_pace)),
            Kind::Well => worked(WELL_TICKS as f32) * if b.water <= WELL_SOURCE { SOURCE_FACTOR as f32 } else { 1.0 },
            Kind::Dock => {
                // Three seasons on open water: the salmon run at three times
                // the catch; the rest of it no more than its waters grow back
                // (shared with any dock fishing them too).
                let run = (SALMON_RUN.1 - SALMON_RUN.0) * YEAR_DAYS as f32;
                let open = 3.0 * SEASON_DAYS as f32 - run;
                let per_day = worked(FISH_TICKS as f32) / YEAR_DAYS as f32;
                let waters = self.fish_most_near(b.pose.x, b.pose.y) * FISH_REGROWTH;
                per_day.min(waters) * open + per_day * run * SALMON_CATCH as f32
            }
            kind => {
                let (_, _, _, gives, ticks) = super::npc::recipe(kind)?;
                worked(ticks as f32) * gives as f32
            }
        };
        Some(year as u32)
    }

    /// The most fish the water within a dock's reach can hold.
    pub fn fish_most_near(&self, x: f32, y: f32) -> f32 {
        let regions = self.world.size / GAME_REGION;
        let (cx, cy) = (x as usize / GAME_REGION, y as usize / GAME_REGION);
        let mut all = 0.0;
        for ry in cy.saturating_sub(1)..=(cy + 1).min(regions - 1) {
            for rx in cx.saturating_sub(1)..=(cx + 1).min(regions - 1) {
                let (nx, ny) = (x.clamp((rx * GAME_REGION) as f32, ((rx + 1) * GAME_REGION) as f32), y.clamp((ry * GAME_REGION) as f32, ((ry + 1) * GAME_REGION) as f32));
                if (nx - x).powi(2) + (ny - y).powi(2) <= DOCK_REACH * DOCK_REACH {
                    let (x0, y0) = (rx * GAME_REGION, ry * GAME_REGION);
                    let step = GAME_REGION / 8;
                    let wet = (0..64).filter(|k| is_water(self.world.ground[self.world.idx(x0 + (k % 8) * step + step / 2, y0 + (k / 8) * step + step / 2)])).count();
                    all += wet as f32 / 64.0 * FISH_MAX;
                }
            }
        }
        all
    }

    /// How much of what it first dug a mine digs now: all of it when new, half
    /// after MINE_DECLINE_YEARS, and never less.
    pub fn mine_yield(&self, b: &Building) -> f32 {
        let age = self.clock.day().saturating_sub(b.since) as f32 / (MINE_DECLINE_YEARS * YEAR_DAYS) as f32;
        (1.0 - 0.5 * age.min(1.0)) * if self.horsed(b) { HORSE_BOOST } else { 1.0 }
    }

    /// The finished mines, oldest first.
    pub fn mines(&self) -> impl Iterator<Item = &Building> {
        self.buildings.iter().flatten().filter(|m| m.built && m.kind().quarries().is_some())
    }

    /// Does a horse walk this mine's capstan? The horses go to the oldest mines.
    pub fn horsed(&self, b: &Building) -> bool {
        self.mines().take(self.horses as usize).any(|m| std::ptr::eq(m, b))
    }
}
