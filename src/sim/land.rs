//! Reading the land: what a farm, a hunter or a mine could expect from a spot.
//! The player sees this as an aura while placing; villagers use the same
//! numbers when they choose where to found something themselves.

use super::building::*;
use super::Game;
use crate::config::*;
use crate::rng::vnoise;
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
    /// 0..=1: how much of the ground directly round the barn - the disc a
    /// full field of unbroken ground would fill, FIELD_CAP pixels - is the
    /// farm's own and green in the farm aura (soil of SOIL_GREEN or more,
    /// open or under trees).
    pub green: f32,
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

/// `Game::farm_land` among the farms given (each but the asking one, in
/// the order the buildings stand in): the ones near enough to share its
/// land, and how far its land reaches.
pub fn farm_land_among(farms: impl Iterator<Item = (f32, f32)>, x: f32, y: f32) -> (Vec<(f32, f32)>, i32) {
    let near = |o: &(f32, f32), r: f32| (o.0 - x).powi(2) + (o.1 - y).powi(2) < r * r;
    let others: Vec<(f32, f32)> = farms.filter(|o| near(o, (FIELD_RADIUS_MAX * 2) as f32)).collect();
    let close = others.iter().filter(|o| near(o, FIELD_RADIUS as f32)).count();
    let radius = ((FIELD_RADIUS as f32 * (1.0 + close as f32).sqrt()) as i32).min(FIELD_RADIUS_MAX);
    (others, radius)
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
    /// The other farms (sites too) near enough to share the land of a farm at
    /// (x, y), and how far that farm's land reaches: a farm with neighbours
    /// within FIELD_RADIUS reaches further, so it still has room for a full field.
    pub fn farm_land(&self, x: f32, y: f32, except: Option<u16>) -> (Vec<(f32, f32)>, i32) {
        farm_land_among(self.other_farms(except).into_iter(), x, y)
    }

    /// Every farm, sites too, with its index: listed once by what then asks
    /// after each farm's land in turn (`update_farms`, `farm_land_among`).
    pub fn all_farms(&self) -> Vec<(u16, f32, f32)> {
        self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| b.kind() == Kind::Farm).map(|b| (i as u16, b.pose.x, b.pose.y))).collect()
    }

    pub fn farm_potential(&self, x: f32, y: f32, except: Option<u16>) -> Potential {
        const STEP: i32 = 3;
        let (others, radius) = self.farm_land(x, y, except);
        let mut ground: Vec<(i32, u32, bool, bool)> = Vec::new();
        // (Directly round the barn: all the ground there, and the green of it.)
        let disc = (FIELD_CAP as f32 / std::f32::consts::PI) as i32;
        let (mut around, mut green) = (0u32, 0u32);
        for dy in (-radius..=radius).step_by(STEP as usize) {
            for dx in (-radius..=radius).step_by(STEP as usize) {
                let d2 = dx * dx + dy * dy;
                if d2 >= (radius - 1) * (radius - 1) {
                    continue;
                }
                around += (d2 < disc) as u32;
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                // Land nearer another barn is that farm's.
                if !owns(x, y, &others, px as f32, py as f32) {
                    continue;
                }
                let (worth, forest) = match self.soil(px, py) {
                    Soil::Barren => continue,
                    Soil::Forest(f) => (f, true),
                    Soil::Open(f) => (f, false),
                };
                green += (d2 < disc && worth >= SOIL_GREEN) as u32;
                ground.push((d2, worth, forest, worth < 60));
            }
        }
        ground.sort_unstable();
        let full = (FIELD_CAP / (STEP * STEP) as u32) as usize;
        let field = &ground[..ground.len().min(full)];
        let worth: u32 = field.iter().map(|g| g.1).sum();
        let share = worth as f32 / (full * 100) as f32;
        Potential {
            share,
            feeds: (share * FIELD_CAP as f32 / (HARVEST_PER_FOOD as f32 / 100.0) / YEAR_DAYS as f32) as u32,
            forest: field.iter().filter(|g| g.2).count() as f32 / full as f32,
            poor: field.iter().filter(|g| g.3).count() as f32 / field.len().max(1) as f32,
            green: green as f32 / around.max(1) as f32,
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
        let ore = kind.vein()?;
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) < NODE_REACH * NODE_REACH;
        let &(nx, ny, _) = self.world.nodes.iter().find(|&&(nx, ny, o)| o == ore && near((nx, ny), (x, y)))?;
        let taken = self.buildings.iter().flatten().any(|b| b.kind() == kind && near((b.pose.x, b.pose.y), (nx, ny)));
        Some(((nx, ny), taken))
    }

    /// A sulphur quarry in hand set on the nearest sulphur pit within
    /// PIT_SNAP of it - its middle on the pit's, turned as it was, so it
    /// turns only round the hole (the owner, 2026-11-30); a crystal mine on
    /// a crystal vein the same. Anything else, or with no pit that near, as
    /// it was.
    pub fn fit_pit(&self, pose: Pose) -> Pose {
        let Some(ore) = pose.kind.vein().filter(|_| pose.kind.pit_quarry()) else {
            return pose;
        };
        let d = |&&(x, y, _): &&(f32, f32, u8)| (x - pose.x).hypot(y - pose.y);
        self.world.nodes.iter().filter(|n| n.2 == ore && d(n) < PIT_SNAP).min_by(|a, b| d(a).total_cmp(&d(b))).map_or(pose, |&(x, y, _)| Pose { x, y, ..pose })
    }

    /// Roughly how much a building would make in a year, worked by a full
    /// crew, as things stand: for those where it can be told - a farm by its
    /// fields, the mines, docks and workshops by their rates. A
    /// workshop's figure is if it never lacks what it works on.
    pub fn expected_year(&self, b: &Building, index: u16) -> Option<u32> {
        let worked = |ticks: f32| b.kind().jobs() as f32 * WORK_SHARE * DAY_TICKS as f32 / ticks * YEAR_DAYS as f32;
        let year = match b.kind() {
            Kind::Farm => {
                let s = b.sweep.as_ref().filter(|s| s.crop < CATTLE)?;
                let fields = self.farm_potential(b.pose.x, b.pose.y, Some(index)).feeds * YEAR_DAYS;
                (fields as f32 * (100 + s.bonus) as f32 / 100.0).max(0.0)
            }
            Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine => worked(MINE_TICKS as f32 / (self.mine_pace(b) * b.tool_pace())),
            Kind::Dock => {
                // Three seasons on open water: the salmon run at three times
                // the catch; the rest of it no more than its waters grow back
                // (shared with any dock fishing them too).
                let run = (SALMON_RUN.1 - SALMON_RUN.0) * YEAR_DAYS as f32;
                let open = 3.0 * SEASON_DAYS as f32 - run;
                let per_day = worked(FISH_TICKS as f32) / YEAR_DAYS as f32;
                let (tx, ty) = b.pose.pier_tip();
                let waters = self.fish_most_near(tx, ty) * FISH_REGROWTH;
                per_day.min(waters) * open + per_day * run * SALMON_CATCH as f32
            }
            kind => {
                let (_, _, _, gives, ticks) = super::npc::recipe(kind)?;
                worked(ticks as f32 / b.tool_pace()) * gives as f32
            }
        };
        Some(year as u32)
    }

    /// How fast a mine digs for its horses: HORSE_BOOST with a fed pair at its
    /// capstan. (It dug less as it aged too, down to half after 20 years,
    /// till 2026-11-29: the owner took that out.)
    pub fn mine_yield(&self, b: &Building) -> f32 {
        if self.horsed(b) { HORSE_BOOST } else { 1.0 }
    }

    /// How fast a mine digs: its yield, and a coal mine twice over.
    pub fn mine_pace(&self, b: &Building) -> f32 {
        self.mine_yield(b) * if b.kind() == Kind::CoalMine { COAL_MINE_PACE } else { 1.0 }
    }

    /// The finished mines, oldest first.
    pub fn mines(&self) -> impl Iterator<Item = &Building> {
        self.buildings.iter().flatten().filter(|m| m.built && m.kind().quarries().is_some())
    }

    /// Does a fed pair of horses walk this mine's capstan today (`Game::feed_horses`)?
    pub fn horsed(&self, b: &Building) -> bool {
        b.horsed && b.kind().quarries().is_some()
    }
}

/// (px, py) as the land's borders take it: moved up to BORDER_BEND along
/// each axis by a slow noise, the same whoever asks - so a line drawn by
/// where a point lies wanders as one ploughed by hand, and the land on
/// either side of it still fits together.
pub fn bent(px: f32, py: f32) -> (f32, f32) {
    let shift = |seed: u32| (vnoise(px / BORDER_WAVE, py / BORDER_WAVE, seed) - 0.5) * 2.0 * BORDER_BEND;
    (px + shift(0xB0D1), py + shift(0xB0D2))
}

/// Is (px, py) nearer the barn at (x, y) than any of the others? A farm's
/// land is what lies nearest its own barn - the point taken as `bent`, so
/// the line between two farms' land is no ruler's; where two are as near,
/// neither's. (Further from every such line than the bend can move a point
/// - BORDER_FAR nearer one barn than another - the answer is the plain one,
/// and no noise is asked: `open_room` and a sweep ask for every pixel.)
pub fn owns(x: f32, y: f32, others: &[(f32, f32)], px: f32, py: f32) -> bool {
    let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
    let mut close = false;
    for o in others {
        let other = ((px - o.0).powi(2) + (py - o.1).powi(2)).sqrt();
        if other < d - BORDER_FAR {
            return false;
        }
        close |= other <= d + BORDER_FAR;
    }
    !close || owns_bent(x, y, others, px, py)
}

/// `owns`, asked the long way: the point bent, then the nearest barn.
pub fn owns_bent(x: f32, y: f32, others: &[(f32, f32)], px: f32, py: f32) -> bool {
    let (px, py) = bent(px, py);
    let d = (px - x).powi(2) + (py - y).powi(2);
    others.iter().all(|o| (px - o.0).powi(2) + (py - o.1).powi(2) > d)
}

/// A point is moved less than BORDER_BEND along each axis (`bent`), so less
/// than 1.42 of it in all, and its distances to two barns change by less
/// than twice that between them: three bends is past it.
const BORDER_FAR: f32 = 3.0 * BORDER_BEND;
