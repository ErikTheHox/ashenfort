//! Tent cities. The homeless pitch tents of their own, free, TENT_PEOPLE to
//! a tent, CAMP_RING of them round a fire on open ground just beyond the
//! town's edge, and sleep in them, out of the winter cold. A tent is pitched
//! by the first of its sleepers to reach it. A tent nobody slept in last
//! night is taken down at noon, and with the last tent the fire. Those in
//! tents still count as homeless, so houses are still built for them.

use super::Game;
use super::building::{Kind, NONE, Pose};
use super::camp::ROUND;
use super::npc::{Npc, night_of};
use crate::config::*;
use crate::rng::hash2;
use crate::world::*;

/// One tent city: its middle (the fire), the fire once laid, and its places
/// round the fire.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct TentCity {
    pub centre: (f32, f32),
    pub fire: Option<u16>,
    pub places: [Place; CAMP_RING],
}

/// A place for a tent: the tent once pitched, how many sleep in it, and
/// the last night (`npc::night_of`, the evening's day) anyone was given it
/// or slept in it.
#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct Place {
    pub tent: Option<u16>,
    pub sleepers: u8,
    pub slept: u32,
}

impl TentCity {
    /// The building of `b`, if it still stands as `kind`.
    fn standing(game: &Game, b: Option<u16>, kind: Kind) -> Option<u16> {
        b.filter(|&i| game.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == kind))
    }

    /// Where the tent of place `k` stands: round the fire, facing it.
    pub fn pose(&self, k: usize) -> Pose {
        let (ux, uy) = ROUND[k * 16 / CAMP_RING];
        let at = ((self.centre.0 + ux * CAMP_RING_R).floor() + 0.5, (self.centre.1 + uy * CAMP_RING_R).floor() + 0.5);
        Pose { mirror: false, span: 0, kind: Kind::Tent, x: at.0, y: at.1, dx: -ux, dy: -uy }
    }

    fn fire_pose(&self) -> Pose {
        Pose { mirror: false, span: 0, kind: Kind::CampFire, x: self.centre.0, y: self.centre.1, dx: 0.0, dy: 1.0 }
    }

    fn empty(&self) -> bool {
        self.places.iter().all(|p| p.tent.is_none() && p.sleepers == 0)
    }
}

/// Where one stands to go in: just before its door.
pub(super) fn door_of(pose: &Pose) -> (f32, f32) {
    pose.world(0.0, pose.kind.front() + 2.0)
}

impl Game {
    /// The tent place of a homeless villager (`Npc::tent`: city and place),
    /// given one if they have none: in a tent with room, else a free place
    /// in a tent city, else a new tent city. None for those with a home, and
    /// if there is no ground for one.
    pub(super) fn tent_for(&mut self, n: &mut Npc) -> Option<u16> {
        if n.home != NONE || n.guest {
            n.tent = NONE;
            return None;
        }
        if self.tent_place(n.tent).is_some() {
            return Some(n.tent);
        }
        let night = night_of(&self.clock);
        // A tent with room first, then a place to pitch one.
        let mut best: Option<(u8, usize, usize)> = None;
        for (ci, c) in self.tent_cities.iter().enumerate() {
            for (k, p) in c.places.iter().enumerate() {
                if p.sleepers >= TENT_PEOPLE {
                    continue;
                }
                let rank = if p.tent.is_some() { 0 } else if p.sleepers > 0 { 1 } else { 2 };
                if best.is_none_or(|(r, ..)| rank < r) && (p.tent.is_some() || p.sleepers > 0 || self.pitchable(&c.pose(k))) {
                    best = Some((rank, ci, k));
                }
            }
        }
        let (ci, k) = match best {
            Some((_, ci, k)) => (ci, k),
            // (Sought once a night: with no ground found, not again.)
            None if self.no_tent_ground == night => return None,
            None => {
                let Some(ci) = self.found_tent_city() else {
                    self.no_tent_ground = night;
                    return None;
                };
                (ci, (0..CAMP_RING).find(|&k| self.pitchable(&self.tent_cities[ci].pose(k)))?)
            }
        };
        let p = &mut self.tent_cities[ci].places[k];
        (p.sleepers, p.slept) = (p.sleepers + 1, night);
        n.tent = (ci * CAMP_RING + k) as u16;
        Some(n.tent)
    }

    /// The city and place a tent key names, if it is one.
    pub(super) fn tent_place(&self, key: u16) -> Option<(usize, usize)> {
        let (ci, k) = (key as usize / CAMP_RING, key as usize % CAMP_RING);
        (key != NONE && ci < self.tent_cities.len()).then_some((ci, k))
    }

    /// Where the sleeper of tent place `key` goes in.
    pub(super) fn tent_door(&self, key: u16) -> Option<(f32, f32)> {
        let (ci, k) = self.tent_place(key)?;
        Some(door_of(&self.tent_cities[ci].pose(k)))
    }

    /// In for the night: the tent pitched if it is not yet (and the fire
    /// laid), the fire lit. False if it cannot be pitched after all.
    pub(super) fn turn_in_tent(&mut self, n: &mut Npc) -> bool {
        let Some((ci, k)) = self.tent_place(n.tent) else { return false };
        // (One taken down, burnt or pulled down is pitched again.)
        if TentCity::standing(self, self.tent_cities[ci].places[k].tent, Kind::Tent).is_none() {
            let pose = self.tent_cities[ci].pose(k);
            match self.place_built(pose) {
                Ok(t) => self.tent_cities[ci].places[k].tent = Some(t),
                Err(_) => {
                    let p = &mut self.tent_cities[ci].places[k];
                    p.sleepers = p.sleepers.saturating_sub(1);
                    n.tent = NONE;
                    return false;
                }
            }
        }
        if TentCity::standing(self, self.tent_cities[ci].fire, Kind::CampFire).is_none() {
            self.tent_cities[ci].fire = self.place_built(self.tent_cities[ci].fire_pose()).ok();
        }
        self.tent_cities[ci].places[k].slept = night_of(&self.clock);
        // A fire of what they find lying about: no wood from the stores.
        if let Some(b) = self.tent_cities[ci].fire.and_then(|f| self.buildings[f as usize].as_mut()).filter(|b| b.heat == 0) {
            b.heat = 1;
            b.pose.set_heat(&mut self.world, 255);
        }
        true
    }

    /// At noon: whoever has a home now gives up their tent place, a tent
    /// nobody slept in last night (the night of the day before) is taken down (and a place given but
    /// never reached is freed), a city with nothing left its fire too; the
    /// fires are out by day.
    pub(super) fn keep_tent_cities(&mut self) {
        if self.tent_cities.is_empty() {
            return;
        }
        let day = self.clock.day();
        for ci in 0..self.tent_cities.len() {
            for k in 0..CAMP_RING {
                let p = self.tent_cities[ci].places[k];
                if (p.tent.is_some() || p.sleepers > 0) && p.slept + 1 < day {
                    if let Some(t) = TentCity::standing(self, p.tent, Kind::Tent) {
                        let pose = self.buildings[t as usize].as_ref().map(|b| b.pose).unwrap_or(self.tent_cities[ci].pose(k));
                        let _ = self.bulldoze(pose.x, pose.y);
                    }
                    self.tent_cities[ci].places[k] = Place::default();
                }
            }
        }
        // Who sleeps where, counted afresh.
        let mut count = vec![[0u8; CAMP_RING]; self.tent_cities.len()];
        for n in self.npcs.iter_mut() {
            let place = (n.tent != NONE).then(|| (n.tent as usize / CAMP_RING, n.tent as usize % CAMP_RING));
            let kept = place.filter(|&(ci, k)| n.home == NONE && !n.guest && ci < count.len() && {
                let p = &self.tent_cities[ci].places[k];
                p.tent.is_some() || p.slept + 1 >= day
            });
            match kept {
                Some((ci, k)) => count[ci][k] += 1,
                None => n.tent = NONE,
            }
        }
        for (ci, c) in self.tent_cities.iter_mut().enumerate() {
            for (k, p) in c.places.iter_mut().enumerate() {
                p.sleepers = count[ci][k];
            }
        }
        for ci in 0..self.tent_cities.len() {
            let Some(f) = TentCity::standing(self, self.tent_cities[ci].fire, Kind::CampFire) else {
                self.tent_cities[ci].fire = None;
                continue;
            };
            let pose = self.tent_cities[ci].fire_pose();
            if self.tent_cities[ci].empty() {
                let _ = self.bulldoze(pose.x, pose.y);
                self.tent_cities[ci].fire = None;
            } else if let Some(b) = self.buildings[f as usize].as_mut().filter(|b| b.heat > 0) {
                b.heat = 0;
                b.pose.set_heat(&mut self.world, 0);
            }
        }
    }

    /// A new tent city: the nearest open ground to the town hall, every way
    /// round, beyond the town's last home that way (and
    /// TENT_CITY_CLEAR past it; a mill or mine out on its own is no edge), with nothing of the town within
    /// TENT_CITY_CLEAR (nothing built, sown or fenced), off any farm's land,
    /// and room for its fire and most of its tents. An empty city's record
    /// is used again. Its index.
    fn found_tent_city(&mut self) -> Option<usize> {
        let (cx, cy) = self.centre();
        let farms: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Farm).map(|b| (b.pose.x, b.pose.y)).collect();
        let farmed = |at: (f32, f32)| farms.iter().any(|f| (f.0 - at.0).hypot(f.1 - at.1) < FIELD_RADIUS_MAX as f32 + CAMP_RING_R);
        let w = &self.world;
        let r = TENT_CITY_CLEAR as i32;
        let built = |at: (f32, f32)| {
            (-r..=r).step_by(4).any(|dy| {
                (-r..=r).step_by(4).any(|dx| {
                    let (x, y) = (at.0 as i32 + dx, at.1 as i32 + dy);
                    dx * dx + dy * dy <= r * r && w.inside(x, y) && w.cover[w.idx(x as usize, y as usize)] != C_NONE
                })
            })
        };
        let start = hash2(self.clock.day(), self.tent_cities.len() as u32, 0x7E) as usize;
        let homes: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x - cx, b.pose.y - cy)).collect();
        // Every way round looked at, the nearest open ground to the hall
        // taken (since 2026-11-20, the owner's: a city far out across a
        // forest before; the first way that had room was taken).
        let mut best: Option<(f32, TentCity)> = None;
        for j in 0..16 {
            let (ux, uy) = ROUND[(start + j * 7) % 16];
            // The town's edge that way: its furthest home within an eighth
            // of the way round either side.
            let edge = homes.iter().filter(|&&(dx, dy)| dx * ux + dy * uy > 0.7 * dx.hypot(dy)).map(|&(dx, dy)| dx.hypot(dy)).fold(0.0, f32::max);
            let mut r = TENT_CITY_FROM.max(edge + TENT_CITY_CLEAR);
            while r < TENT_CITY_REACH.min(best.as_ref().map_or(f32::MAX, |b| b.0)) {
                let at = ((cx + ux * r).floor() + 0.5, (cy + uy * r).floor() + 0.5);
                r += 8.0;
                let crowded = self.tent_cities.iter().any(|c| !c.empty() && (c.centre.0 - at.0).hypot(c.centre.1 - at.1) < 3.0 * CAMP_RING_R);
                if crowded || farmed(at) || built(at) || !self.far.as_ref().is_some_and(|f| f.reaches(at.0, at.1)) {
                    continue;
                }
                let city = TentCity { centre: at, fire: None, places: [Place::default(); CAMP_RING] };
                if !self.pitchable(&city.fire_pose()) || (0..CAMP_RING).filter(|&k| self.pitchable(&city.pose(k))).count() < CAMP_RING / 2 + 1 {
                    continue;
                }
                best = Some((r - 8.0, city));
                break;
            }
        }
        let (_, city) = best?;
        Some(match self.tent_cities.iter().position(|c| c.empty() && c.fire.is_none()) {
            Some(i) => {
                self.tent_cities[i] = city;
                i
            }
            None => {
                self.tent_cities.push(city);
                self.tent_cities.len() - 1
            }
        })
    }

    /// Can a tent or fire go here: open ground with nothing on it - no
    /// tree, crop, road, busy path or anything built.
    fn pitchable(&self, pose: &Pose) -> bool {
        let w = &self.world;
        // (Never before a door: `blocks_a_door`.)
        let mut clear = pose.can_place(w, &self.buildings).is_ok() && !self.blocks_a_door(pose);
        pose.pixels(0.0, |x, y, _, _| {
            clear &= w.inside(x, y) && {
                let i = w.idx(x as usize, y as usize);
                w.cover[i] == C_NONE && w.canopy[i] == 0 && !is_laid(w.ground[i]) && w.wear[i] < 2 * WEAR_TRAMPLED
            };
        });
        clear
    }
}
