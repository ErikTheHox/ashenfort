//! Fire: lightning in a thunderstorm now and then strikes near the village -
//! a building, which catches fire, or a tree, which starts a forest fire
//! that burns a small patch and dies out. Villagers near a burning building
//! form a bucket line from the nearest water and put it out, if there are
//! hands enough; a building the line cannot save burns down.

use super::building::NONE;
use super::npc::{Npc, State};
use super::Game;
use crate::config::*;
use crate::rng::{hash01, hash2};
use crate::time::Clock;
use crate::world::*;

/// A forest fire: where lightning struck, how far it has burned out from
/// there, how far it will go, and when it burned out (0 while it burns).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wildfire {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub reach: f32,
    pub out: u64,
}

impl Game {
    /// Each tick: lightning, if this is the moment of a strike; else thunder,
    /// if a storm's flash starts now.
    pub(super) fn lightning(&mut self) {
        let (tick, day) = (self.clock.tick, self.clock.day());
        let strikes = [day, day.wrapping_sub(1)].into_iter().any(|d| Clock::strike_tick(d) == Some(tick));
        if !strikes && self.clock.flash().0 >= 1.0 && (Clock { tick: tick.wrapping_sub(1) }).flash().0 < 1.0 {
            self.hear_all(super::noise::Noise::Thunder);
        }
        let Some(hall) = self.hall.and_then(|h| self.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y)) else { return };
        for d in [day, day.wrapping_sub(1)] {
            if Clock::strike_tick(d) == Some(tick) {
                // Somewhere within reach of the village, more often nearer it.
                let (a, r) = (hash01(d, 7, 0xB1) * std::f32::consts::TAU, hash01(d, 8, 0xB1).sqrt() * LIGHTNING_REACH);
                let edge = self.world.size as f32 - 1.0;
                self.strike_at((hall.0 + a.cos() * r).clamp(0.0, edge), (hall.1 + a.sin() * r).clamp(0.0, edge));
            }
        }
    }

    /// Lightning strikes near (x, y): the nearest building there, which
    /// catches fire if it can burn; else the nearest tree, which starts a
    /// forest fire; else the bare ground, which is only scorched.
    pub fn strike_at(&mut self, x: f32, y: f32) {
        self.hear_all(super::noise::Noise::Strike);
        let hit = (0..self.buildings.len())
            .filter_map(|i| self.buildings[i].as_ref().filter(|b| b.built && b.kind() != super::building::Kind::Bridge).map(|b| ((b.pose.x - x).hypot(b.pose.y - y) - b.pose.radius(), i as u16)))
            .filter(|&(d, _)| d < LIGHTNING_PULL)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (sx, sy) = if let Some((_, b)) = hit {
            self.set_alight(b);
            self.buildings[b as usize].as_ref().map_or((x, y), |b| (b.pose.x, b.pose.y))
        } else {
            let w = &self.world;
            let at = (0..=(LIGHTNING_PULL as i32))
                .flat_map(|r| (0..16).map(move |k| (r, k)))
                .map(|(r, k)| {
                    let a = k as f32 / 16.0 * std::f32::consts::TAU;
                    (x + a.cos() * r as f32, y + a.sin() * r as f32)
                })
                .find(|&(tx, ty)| w.inside(tx as i32, ty as i32) && w.canopy[w.idx(tx as usize, ty as usize)] != 0);
            let (fx, fy) = at.unwrap_or((x, y));
            let reach = if at.is_some() { WILDFIRE_REACH.0 + hash01(fx as u32, fy as u32, 0xB2) * (WILDFIRE_REACH.1 - WILDFIRE_REACH.0) } else { 2.0 };
            self.wildfires.push(Wildfire { x: fx, y: fy, radius: 0.0, reach, out: 0 });
            (fx, fy)
        };
        self.strikes.push((sx, sy, self.clock.tick));
        if self.strikes.len() > 4 {
            self.strikes.remove(0);
        }
    }

    /// Every WILDFIRE_STEP ticks: each forest fire burns a little further
    /// out, the trees in its way go up, and so does any building it reaches;
    /// at its reach it dies. A burned-out fire's scorch fades after
    /// SCORCH_DAYS.
    pub(super) fn spread_wildfires(&mut self) {
        let tick = self.clock.tick;
        self.wildfires.retain(|f| f.out == 0 || tick - f.out < SCORCH_DAYS as u64 * DAY_TICKS as u64);
        for k in 0..self.wildfires.len() {
            let mut f = self.wildfires[k];
            if f.out != 0 {
                continue;
            }
            let (from, to) = (f.radius, (f.radius + WILDFIRE_PACE * WILDFIRE_STEP as f32).min(f.reach));
            let r = to.ceil() as i32 + 1;
            for dy in -r..=r {
                for dx in -r..=r {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    let (x, y) = (f.x as i32 + dx, f.y as i32 + dy);
                    if d < from || d > to || !self.world.inside(x, y) {
                        continue;
                    }
                    let i = self.world.idx(x as usize, y as usize);
                    if self.world.canopy[i] != 0 {
                        self.world.canopy[i] = 0;
                        self.world.touch(x as usize, y as usize);
                    }
                }
            }
            for b in 0..self.buildings.len() {
                let reached = self.buildings[b].as_ref().is_some_and(|b| (b.pose.x - f.x).hypot(b.pose.y - f.y) < to + b.pose.radius() * 0.5);
                if reached {
                    self.set_alight(b as u16);
                }
            }
            f.radius = to;
            if to >= f.reach {
                f.out = tick;
            }
            self.wildfires[k] = f;
        }
    }

    /// Where a bucket line to a burning building runs: from the nearest
    /// water - a well, or the water's edge - within FIRE_WATER_REACH, to the
    /// building's side facing it. None if there is no water near enough.
    pub fn fire_line(&self, b: u16) -> Option<((f32, f32), (f32, f32))> {
        let pose = self.buildings.get(b as usize)?.as_ref()?.pose;
        let (cx, cy) = (pose.x, pose.y);
        let well = self.wells.iter().copied().filter(|w| (w.0 - cx).hypot(w.1 - cy) < FIRE_WATER_REACH).min_by(|a, b| (a.0 - cx).hypot(a.1 - cy).total_cmp(&(b.0 - cx).hypot(b.1 - cy)));
        let w = &self.world;
        let shore = (0..24)
            .filter_map(|k| {
                let a = k as f32 / 24.0 * std::f32::consts::TAU;
                let (ux, uy) = (a.cos(), a.sin());
                let mut last = None;
                for step in ((pose.radius() + 2.0) as i32..FIRE_WATER_REACH as i32).step_by(2) {
                    let (x, y) = (cx + ux * step as f32, cy + uy * step as f32);
                    if !w.inside(x as i32, y as i32) {
                        return None;
                    }
                    let i = w.idx(x as usize, y as usize);
                    if is_water(w.ground[i]) {
                        return last;
                    }
                    if w.cover[i] >= C_BUILDING {
                        return None;
                    }
                    last = Some((x, y));
                }
                None
            })
            .min_by(|a, b| (a.0 - cx).hypot(a.1 - cy).total_cmp(&(b.0 - cx).hypot(b.1 - cy)));
        let water = [well, shore].into_iter().flatten().min_by(|a, b| (a.0 - cx).hypot(a.1 - cy).total_cmp(&(b.0 - cx).hypot(b.1 - cy)))?;
        let (dx, dy) = (water.0 - cx, water.1 - cy);
        let d = dx.hypot(dy).max(0.01);
        let edge = pose.radius() * 0.8 + 3.0;
        Some((water, (cx + dx / d * edge, cy + dy / d * edge)))
    }

    /// How many make up a full bucket line of this length.
    fn line_places(water: (f32, f32), fire: (f32, f32)) -> usize {
        (((water.0 - fire.0).hypot(water.1 - fire.1) / BUCKET_SPACING) as usize + 1).clamp(2, FIRE_CREW)
    }

    /// Every 20 ticks: villagers near each burning building that has water
    /// in reach are called to its bucket line, the nearest first, till it is
    /// full - grown villagers out and about or at home, not children, nor
    /// whoever is running from the dead or carrying them; nobody comes
    /// while the dead are at the building.
    pub(super) fn call_fire_crews(&mut self) {
        for b in 0..self.buildings.len() {
            let Some((x, y)) = self.buildings[b].as_ref().filter(|b| b.burning > 0).map(|b| (b.pose.x, b.pose.y)) else { continue };
            let Some((water, fire)) = self.fire_line(b as u16) else { continue };
            if self.dead_near(x, y, FEAR_RADIUS) {
                continue;
            }
            // Out, once enough water has been thrown on it: more for a bigger
            // building, and the further the water.
            let needed = self.buildings[b].as_ref().map_or(0, |b| (b.pose.radius() * QUENCH_WORK as f32 * (1.0 + (water.0 - fire.0).hypot(water.1 - fire.1) / 150.0)) as u32);
            if let Some(bd) = self.buildings[b].as_mut().filter(|bd| bd.quench >= needed) {
                (bd.burning, bd.quench) = (0, 0);
                continue;
            }
            let places = Game::line_places(water, fire);
            let crew = self.npcs.iter().filter(|n| n.state == State::Fire && n.dest == b as u16).count();
            if crew >= places {
                continue;
            }
            let day = self.clock.day();
            let mut near: Vec<(f32, usize)> = self
                .npcs
                .iter()
                .enumerate()
                .filter(|(_, n)| n.adult(day) && !n.guest && n.corpses == 0 && !matches!(n.state, State::Fire | State::Flee | State::Hide | State::Gone | State::Arrive | State::Leave | State::Camp | State::Cart))
                .map(|(k, n)| ((n.x - x).hypot(n.y - y), k))
                .filter(|&(d, _)| d < FIRE_CALL)
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut npcs = std::mem::take(&mut self.npcs);
            let mut place = crew;
            for &(_, k) in near.iter().take(places - crew) {
                let n = &mut npcs[k];
                if self.dead_near(n.x, n.y, FEAR_RADIUS) {
                    continue;
                }
                // Each takes the next place along the line, from the water to the fire.
                let f = (place as f32 + 0.5) / places as f32;
                let spot = (water.0 + (fire.0 - water.0) * f, water.1 + (fire.1 - water.1) * f);
                self.leave_errand(n);
                if n.state == State::Home
                    && let Some(Some(home)) = self.buildings.get(n.home as usize)
                {
                    (n.x, n.y) = home.door_px();
                }
                self.route_to_line(n, spot);
                (n.state, n.dest, n.at, n.tx, n.ty, n.work, n.look) = (State::Fire, b as u16, NONE, spot.0, spot.1, place as u32, fire);
                place += 1;
            }
            self.npcs = npcs;
        }
    }

    /// One tick in a bucket line: getting to one's place in it, then passing
    /// the buckets on, which counts toward putting the fire out
    /// (`call_fire_crews` says when it is). The line breaks up once the fire
    /// is out or the building is gone.
    pub(super) fn fight_fire(&mut self, n: &mut Npc) -> bool {
        if !self.buildings.get(n.dest as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.burning > 0) {
            return false;
        }
        if n.next < n.path.len() {
            let snow = self.clock.snow() > 0.5;
            self.walk(n, snow);
            return true;
        }
        if (n.tx - n.x).hypot(n.ty - n.y) > 1.0 {
            self.drift(n, NPC_SPEED);
            return true;
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.dest as usize) {
            b.quench += 1;
        }
        true
    }

    /// A straight walk to one's place in the line if nothing is in the way;
    /// else by the way-field of the hub nearest the fire that reaches both.
    fn route_to_line(&mut self, n: &mut Npc, spot: (f32, f32)) {
        (n.path, n.next) = (Vec::new(), 0);
        if self.line_open((n.x, n.y), spot) {
            return;
        }
        let mut hubs: Vec<u16> = self.haunts.iter().chain(self.hall.iter()).copied().collect();
        hubs.sort_by(|&a, &b| {
            let d = |h: u16| self.buildings[h as usize].as_ref().map_or(f32::MAX, |b| (b.pose.x - spot.0).hypot(b.pose.y - spot.1));
            d(a).total_cmp(&d(b))
        });
        let seed = hash2(n.id, self.clock.tick as u32, 13);
        for hub in hubs.into_iter().take(4) {
            let (Some(Some(f)), Some(Some(b))) = (self.fields.get(hub as usize), self.buildings.get(hub as usize)) else { continue };
            if !f.reaches(n.x, n.y) || !f.reaches(spot.0, spot.1) {
                continue;
            }
            let mut there = Vec::new();
            if self.nav.route(f, (n.x, n.y), b.door_px(), false, seed, STRAY, &mut n.path) && self.nav.route(f, spot, spot, true, seed, STRAY, &mut there) {
                n.path.extend(there);
                return;
            }
            n.path.clear();
        }
    }
}
