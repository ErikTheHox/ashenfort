//! What villagers build on their own. The player marks sites, but nobody waits
//! for orders: people without a roof found a house, a growing village founds
//! another farm, and homes far from any fire get a fire pit.

use super::building::*;
use super::nav::DIRS;
use super::npc::State;
use super::Game;
use crate::config::*;
use crate::world::*;

impl Game {
    /// Founds at most one new site, for the most pressing unmet need.
    pub(super) fn settle(&mut self) {
        let Some(hall) = self.hall.filter(|_| self.hall_built()) else { return };
        // Sites are founded in working hours, and only while few are open: what
        // has been started (the player's sites included) comes first.
        if self.sites.len() >= MAX_OPEN_SITES || !(T_WAKE..T_EVENING).contains(&self.clock.day_frac()) {
            return;
        }
        let Some(centre) = self.buildings[hall as usize].as_ref().map(|b| (b.pose.x, b.pose.y)) else { return };

        let homeless = self.npcs.iter().filter(|n| n.home == NONE && n.state != State::Arrive).count();
        let (mut beds, mut farms) = (0usize, 0usize);
        for b in self.buildings.iter().flatten() {
            match b.kind() {
                // Beds in houses still being built count: they are on their way.
                Kind::House => beds += HOUSE_CAPACITY as usize - if b.built { b.residents as usize } else { 0 },
                Kind::Farm => farms += 1,
                _ => {}
            }
        }
        if homeless > beds && self.found_house(centre) {
            return;
        }
        if self.npcs.len() > farms * PEOPLE_PER_FARM && self.found_farm(centre) {
            return;
        }
        self.found_fire();
    }

    /// A house next to an existing one (or the hall), as close to the centre as
    /// there is room, with its door toward the nearest path.
    fn found_house(&mut self, centre: (f32, f32)) -> bool {
        let anchors: Vec<(f32, f32, f32)> = self
            .buildings
            .iter()
            .flatten()
            .filter(|b| matches!(b.kind(), Kind::House | Kind::TownHall))
            .map(|b| (b.pose.x, b.pose.y, if b.kind() == Kind::TownHall { 28.0 } else { 16.0 }))
            .collect();
        let mut best: Option<(f32, Pose)> = None;
        for _ in 0..24 {
            let (ax, ay, clear) = anchors[self.rng.below(anchors.len() as u32) as usize];
            let (ux, uy) = self.unit();
            let r = clear + self.rng.range(0.0, 16.0);
            let (x, y) = ((ax + ux * r).floor() + 0.5, (ay + uy * r).floor() + 0.5);
            let (dx, dy) = self.face_path(x, y, centre);
            let pose = Pose { kind: Kind::House, x, y, dx, dy };
            let d = (x - centre.0).powi(2) + (y - centre.1).powi(2);
            if best.as_ref().is_none_or(|(best_d, _)| d < *best_d) && self.free_ground(&pose) {
                best = Some((d, pose));
            }
        }
        best.is_some_and(|(_, pose)| self.place(pose).is_ok())
    }

    /// A farm where there is the most open ground to sow, not too far out and
    /// not on top of another farm's fields.
    fn found_farm(&mut self, centre: (f32, f32)) -> bool {
        let farms: Vec<(f32, f32)> =
            self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Farm).map(|b| (b.pose.x, b.pose.y)).collect();
        let reach = ((HUB_RADIUS * CELL) as f32 * 0.8).min(180.0 + 14.0 * farms.len() as f32);
        let mut best: Option<(u32, Pose)> = None;
        for _ in 0..24 {
            let (ux, uy) = self.unit();
            let r = self.rng.range(100.0, reach);
            let (x, y) = ((centre.0 + ux * r).floor() + 0.5, (centre.1 + uy * r).floor() + 0.5);
            if farms.iter().any(|f| (f.0 - x).powi(2) + (f.1 - y).powi(2) < 110.0 * 110.0) {
                continue;
            }
            let pose = Pose { kind: Kind::Farm, x, y, dx: -ux, dy: -uy };
            if !self.free_ground(&pose) {
                continue;
            }
            // Sample the ground the field could cover.
            let mut open = 0;
            for sy in (-60i32..=60).step_by(12) {
                for sx in (-60i32..=60).step_by(12) {
                    let (px, py) = (x as i32 + sx, y as i32 + sy);
                    if sx * sx + sy * sy < FIELD_RADIUS * FIELD_RADIUS && self.world.inside(px, py) {
                        let i = self.world.idx(px as usize, py as usize);
                        let w = &self.world;
                        open += (is_arable(w.ground[i]) && w.cover[i] == C_NONE && w.canopy[i] == 0 && w.wear[i] < WEAR_NO_SOW) as u32;
                    }
                }
            }
            if best.as_ref().is_none_or(|(most, _)| open > *most) {
                best = Some((open, pose));
            }
        }
        best.is_some_and(|(open, pose)| open >= 40 && self.place(pose).is_ok())
    }

    /// A fire pit near a home that has none within reach.
    fn found_fire(&mut self) -> bool {
        let pits: Vec<(f32, f32)> =
            self.buildings.iter().flatten().filter(|b| b.kind() == Kind::FirePit).map(|b| (b.pose.x, b.pose.y)).collect();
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
            let r = self.rng.range(16.0, 30.0);
            let pose = Pose { kind: Kind::FirePit, x: (hx + ux * r).floor() + 0.5, y: (hy + uy * r).floor() + 0.5, dx: -ux, dy: -uy };
            if self.free_ground(&pose) {
                return self.place(pose).is_ok();
            }
        }
        false
    }

    /// True if the building fits and would stand on open ground: clear of other
    /// buildings, fields and paths, with room to walk around it.
    fn free_ground(&self, pose: &Pose) -> bool {
        if self.check_place(pose).is_err() {
            return false;
        }
        let mut free = true;
        pose.pixels(5.0, |x, y, _, _| {
            if self.world.inside(x, y) {
                let i = self.world.idx(x as usize, y as usize);
                free &= self.world.cover[i] == C_NONE && self.world.wear[i] < 2 * WEAR_TRAMPLED;
            } else {
                free = false;
            }
        });
        free
    }

    /// The direction a door at (x, y) should face: toward the most worn ground
    /// close by, or toward the centre of the village if there is no path.
    fn face_path(&self, x: f32, y: f32, centre: (f32, f32)) -> (f32, f32) {
        let mut best = (2 * WEAR_DIRT as u32, None);
        for (dx, dy) in DIRS {
            let len = ((dx * dx + dy * dy) as f32).sqrt();
            let (ux, uy) = (dx as f32 / len, dy as f32 / len);
            let mut worn = 0u32;
            for r in [8.0, 12.0, 16.0, 20.0] {
                let (px, py) = ((x + ux * r) as i32, (y + uy * r) as i32);
                if self.world.inside(px, py) {
                    worn += self.world.wear[self.world.idx(px as usize, py as usize)] as u32;
                }
            }
            if worn > best.0 {
                best = (worn, Some((ux, uy)));
            }
        }
        best.1.unwrap_or_else(|| {
            let (dx, dy) = (centre.0 - x, centre.1 - y);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            (dx / len, dy / len)
        })
    }
}
