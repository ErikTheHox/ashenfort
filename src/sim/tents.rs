//! Tent cities. The homeless pitch tents of their own, free, TENT_PEOPLE to
//! a tent, CAMP_RING of them round a fire on open ground just beyond the
//! town's edge, and sleep in them, out of the winter cold. A tent is pitched
//! by the first of its sleepers to reach it. A tent nobody slept in last
//! night is taken down at noon, and with the last tent the fire. Those in
//! tents still count as homeless, so houses are still built for them.

use super::Game;
use super::building::{Kind, NONE, Pose};
use super::camp::ROUND;
use super::npc::{Npc, State, night_of};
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
                // (Open ground before ground with trees to fell: a city at
                // the forest's edge takes no more of the forest than it must.)
                let rank = if p.tent.is_some() { 0 } else if p.sleepers > 0 { 1 } else if self.pitchable(&c.pose(k), false) { 2 } else { 3 };
                if best.is_none_or(|(r, ..)| rank < r) && (rank < 3 || self.pitchable(&c.pose(k), true)) {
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
                let c = &self.tent_cities[ci];
                (ci, (0..CAMP_RING).find(|&k| self.pitchable(&c.pose(k), false)).or_else(|| (0..CAMP_RING).find(|&k| self.pitchable(&c.pose(k), true)))?)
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

    /// A standing tree on the ground of this sleeper's tent - or of the
    /// city's fire, not yet laid - if any: its tree-map square.
    pub(super) fn tent_tree(&self, n: &Npc) -> Option<usize> {
        let (ci, k) = self.tent_place(n.tent)?;
        let c = &self.tent_cities[ci];
        let mut poses = vec![c.pose(k)];
        if TentCity::standing(self, c.fire, Kind::CampFire).is_none() {
            poses.push(c.fire_pose());
        }
        if poses.len() == 1 && TentCity::standing(self, c.places[k].tent, Kind::Tent).is_some() {
            return None;
        }
        let w = &self.world;
        let mut found = None;
        for pose in &poses {
            pose.pixels(0.0, |x, y, _, _| {
                if found.is_none() && w.inside(x, y) && w.canopy[w.idx(x as usize, y as usize)] != 0 {
                    found = w.tree_at_point(x as f32 + 0.5, y as f32 + 0.5).filter(|&cell| w.standing(cell).is_some());
                }
            });
        }
        found
    }

    /// One tick of a sleeper felling the trees on their tent's ground in
    /// the forest, quickly - a tree every TENT_CHOP_TICKS, down whole - and
    /// pitching the tent once none is left (`turn_in_tent`).
    pub(super) fn clear_tent(&mut self, n: &mut Npc) {
        let Some(cell) = self.tent_tree(n) else {
            (n.state, n.timer) = if self.turn_in_tent(n) { (State::Tent, 0) } else { (State::Wait, 0) };
            return;
        };
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        // (Down whole, as a site's clearing takes them: no trunk left lying
        // to draw the foresters from their own felling.)
        if let Some(t) = self.world.standing(cell) {
            n.look = (t.cx(), t.cy());
            self.fell(t.cx(), t.cy());
        }
        n.timer = TENT_CHOP_TICKS;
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

    /// A new tent city: every way round, beyond the town's last home that
    /// way (and TENT_CITY_CLEAR past it; a mill or mine out on its own is no
    /// edge), with nothing of the town within TENT_CITY_CLEAR (nothing
    /// built, sown or fenced), off any farm's land, and room for its fire
    /// and most of its tents - the open ground nearest the town hall by the
    /// way walked (since 2026-11-26, the owner; as the crow flies before);
    /// with none within TENT_CLEARING_WALK px that way, the forest nearest
    /// by the way walked, its trees felled as the tents are pitched
    /// (`clear_tent`). An empty city's record is used again. Its index.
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
        // forest before; the first way that had room was taken) - and the
        // nearest forest ground, should no open ground be near enough by
        // the way walked.
        // How far by the way walked: as the crow flies, and whatever a way
        // round - water, a wall, a forest's tangle - adds over a quarter more
        // (the field's way to the hall's door; out of its field, as the crow
        // flies). (Not the walk alone: it put every city before the hall's
        // door, where its way in is shortest, in the trader's road.)
        // (As the crow flies: how far out it was looked for that way.)
        let walk = |g: &Game, at: (f32, f32), straight: f32| {
            let path = g.hall.and_then(|h| g.path_px(at, h)).unwrap_or(straight);
            Some(straight + (path - straight * 1.25).max(0.0))
        };
        let mut best: Option<(f32, TentCity)> = None;
        let mut wooded: Option<(f32, TentCity)> = None;
        for j in 0..16 {
            let (ux, uy) = ROUND[(start + j * 7) % 16];
            // The town's edge that way: its furthest home within an eighth
            // of the way round either side.
            let edge = homes.iter().filter(|&&(dx, dy)| dx * ux + dy * uy > 0.7 * dx.hypot(dy)).map(|&(dx, dy)| dx.hypot(dy)).fold(0.0, f32::max);
            let mut r = TENT_CITY_FROM.max(edge + TENT_CITY_CLEAR);
            // (That way: the first open ground, and the first forest ground
            // with room, each by its walk to the hall.)
            let mut forest_seen = false;
            while r < TENT_CITY_REACH {
                let at = ((cx + ux * r).floor() + 0.5, (cy + uy * r).floor() + 0.5);
                r += 8.0;
                let crowded = self.tent_cities.iter().any(|c| !c.empty() && (c.centre.0 - at.0).hypot(c.centre.1 - at.1) < 3.0 * CAMP_RING_R);
                if crowded || farmed(at) || built(at) || !self.far.as_ref().is_some_and(|f| f.reaches(at.0, at.1)) {
                    continue;
                }
                let city = TentCity { centre: at, fire: None, places: [Place::default(); CAMP_RING] };
                let room = |wooded: bool| self.pitchable(&city.fire_pose(), wooded) && (0..CAMP_RING).filter(|&k| self.pitchable(&city.pose(k), wooded)).count() > CAMP_RING / 2;
                if room(false) {
                    if let Some(secs) = walk(self, at, r - 8.0)
                        && best.as_ref().is_none_or(|b| secs < b.0)
                    {
                        best = Some((secs, city));
                    }
                    break;
                }
                if !forest_seen && room(true) {
                    forest_seen = true;
                    if let Some(secs) = walk(self, at, r - 8.0)
                        && wooded.as_ref().is_none_or(|w| secs < w.0)
                    {
                        wooded = Some((secs, city));
                    }
                }
            }
        }
        // (Open ground near enough by the way walked; else the forest.)
        let near = best.as_ref().is_some_and(|b| b.0 <= TENT_CLEARING_WALK);
        let (_, city) = if near { best? } else { wooded.or(best)? };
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

    /// How far it is from `from` to building `to`'s door by the way its flow
    /// field leads, in px; None if its field does not reach there.
    pub(super) fn path_px(&self, from: (f32, f32), to: u16) -> Option<f32> {
        use super::nav::{DIRS, DIR_GOAL};
        let f = self.fields.get(to as usize)?.as_ref()?;
        let (mut cx, mut cy) = ((from.0 / CELL as f32).floor() as i32, (from.1 / CELL as f32).floor() as i32);
        let mut px = 0.0;
        for _ in 0..f.w * f.h {
            let d = f.dir_at(cx, cy);
            if d == DIR_GOAL {
                return Some(px);
            }
            let (dx, dy) = *DIRS.get(d as usize)?;
            px += if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1.0 } * CELL as f32;
            (cx, cy) = (cx + dx, cy + dy);
        }
        None
    }

    /// Can a tent or fire go here: open ground with nothing on it - no
    /// tree (unless `wooded`: its trees to be felled), crop, road, busy path
    /// or anything built.
    fn pitchable(&self, pose: &Pose, wooded: bool) -> bool {
        let w = &self.world;
        // (Never before a door: `blocks_a_door`.)
        let mut clear = pose.can_place(w, &self.buildings).is_ok() && !self.blocks_a_door(pose);
        pose.pixels(0.0, |x, y, _, _| {
            clear &= w.inside(x, y) && {
                let i = w.idx(x as usize, y as usize);
                w.cover[i] == C_NONE && (wooded || w.canopy[i] == 0) && !is_laid(w.ground[i]) && w.wear[i] < 2 * WEAR_TRAMPLED
            };
        });
        clear
    }
}
