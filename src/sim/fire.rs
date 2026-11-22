//! Fire: lightning in a thunderstorm now and then strikes near the village -
//! a building, which catches fire, or a tree, which starts a forest fire
//! that burns a small patch and dies out. Villagers near a burning building
//! form a bucket line from the nearest water and put it out, if there are
//! hands enough; a building the line cannot save burns down. Where a fire
//! brigade stands near, a volunteer pulls its water cart to the fire and
//! pumps: no line, and no water near needed.

use super::building::{Kind, NONE};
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

    /// Whether a villager has a fire brigade's water cart in hand, or is
    /// sent for one (`Npc::mine_cart` the brigade; no cart yet).
    pub fn with_water_cart(&self, n: &Npc) -> bool {
        n.mine_cart != NONE && self.kind_of(n.mine_cart) == Some(Kind::FireBrigade)
    }

    /// A burning building's water cart: None if none is coming, else
    /// whether it is there, drawn up and pumping.
    pub fn water_cart_at(&self, b: u16) -> Option<bool> {
        self.npcs.iter().find(|n| n.state == State::Fire && n.dest == b && self.with_water_cart(n)).map(|n| n.cart > 0 && n.next >= n.path.len() && (n.tx - n.x).hypot(n.ty - n.y) <= 1.0)
    }

    /// Where a water cart is drawn up at a burning building: BRIGADE_STAND
    /// clear of it on open ground, on the side nearest `from` that has any.
    fn cart_stand(&self, b: u16, from: (f32, f32)) -> Option<(f32, f32)> {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        let pose = self.buildings.get(b as usize)?.as_ref()?.pose;
        let (r, w) = (pose.radius() + BRIGADE_STAND, &self.world);
        let at = |(ux, uy): (f32, f32)| (pose.x + ux * r, pose.y + uy * r);
        let open = |&d: &(f32, f32)| {
            let (x, y) = at(d);
            w.inside(x as i32, y as i32) && {
                let i = w.idx(x as usize, y as usize);
                !is_water(w.ground[i]) && w.cover[i] < C_BUILDING
            }
        };
        let toward = |d: &(f32, f32)| d.0 * (from.0 - pose.x) + d.1 * (from.1 - pose.y);
        [(1.0, 0.0), (D, D), (0.0, 1.0), (-D, D), (-1.0, 0.0), (-D, -D), (0.0, -1.0), (D, -D)].into_iter().filter(open).max_by(|a, b| toward(a).total_cmp(&toward(b))).map(at)
    }

    /// Who may be called to a fire: grown villagers out and about or at
    /// home, not guests, nor whoever is running from the dead or carrying
    /// them, in camp or on the road in or out.
    fn fights_fires(n: &Npc, day: u32) -> bool {
        n.adult(day) && !n.guest && n.corpses == 0 && !matches!(n.state, State::Fire | State::Flee | State::Hide | State::Gone | State::Arrive | State::Leave | State::Camp | State::Cart)
    }

    /// Sends for a water cart to a burning building: the nearest fire
    /// brigade within BRIGADE_REACH whose cart is home and not sent for,
    /// and for a volunteer the villager nearest its door (within
    /// BRIGADE_REACH of it, with no cart of their own in hand), who goes to
    /// the brigade for the cart first. False if there is no such brigade,
    /// nobody to pull, or no open ground by the fire to draw up on.
    fn send_water_cart(&mut self, b: u16) -> bool {
        let Some((x, y)) = self.buildings.get(b as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)) else { return false };
        let sent: Vec<u16> = self.npcs.iter().filter(|n| n.state == State::Fire && n.cart == 0 && self.with_water_cart(n)).map(|n| n.mine_cart).collect();
        let far = |s: &super::building::Building| (s.pose.x - x).hypot(s.pose.y - y);
        let Some((brigade, door)) = self.built_of(Kind::FireBrigade).filter(|(i, s)| !s.cart_away && !sent.contains(i) && far(s) < BRIGADE_REACH).min_by(|a, b| far(a.1).total_cmp(&far(b.1)).then(a.0.cmp(&b.0))).map(|(i, s)| (i, s.door_px())) else { return false };
        if self.cart_stand(b, door).is_none() {
            return false;
        }
        let day = self.clock.day();
        let Some((_, k)) = self
            .npcs
            .iter()
            .enumerate()
            .filter(|(_, n)| Game::fights_fires(n, day) && n.cart == 0 && n.mine_cart == NONE && !n.wagon)
            .map(|(k, n)| ((n.x - door.0).hypot(n.y - door.1), k))
            .filter(|&(d, k)| d < BRIGADE_REACH && !self.dead_near(self.npcs[k].x, self.npcs[k].y, FEAR_RADIUS))
            .min_by(|a, b| a.0.total_cmp(&b.0))
        else {
            return false;
        };
        let mut npcs = std::mem::take(&mut self.npcs);
        let n = &mut npcs[k];
        self.leave_errand(n);
        if n.state == State::Home
            && let Some(Some(home)) = self.buildings.get(n.home as usize)
        {
            (n.x, n.y) = home.door_px();
        }
        if !self.route_hub(n, brigade) {
            self.route_to_line(n, door);
        }
        let end = n.path.last().copied().unwrap_or(door);
        (n.state, n.dest, n.at, n.tx, n.ty, n.work, n.look, n.mine_cart) = (State::Fire, b, NONE, end.0, end.1, 0, (x, y), brigade);
        self.npcs = npcs;
        true
    }

    /// Every 20 ticks, for each burning building: a fire brigade's water
    /// cart is sent for, if one can come (`send_water_cart`) and nobody is
    /// at the fire yet. Else villagers near it, if it has water in reach,
    /// are called to its bucket line, the nearest first, till it is full
    /// (`fights_fires`). Nobody comes while the dead are at the building.
    pub(super) fn call_fire_crews(&mut self) {
        for b in 0..self.buildings.len() {
            let Some((x, y)) = self.buildings[b].as_ref().filter(|b| b.burning > 0).map(|b| (b.pose.x, b.pose.y)) else { continue };
            let carted = self.water_cart_at(b as u16).is_some();
            let line = self.fire_line(b as u16);
            if self.dead_near(x, y, FEAR_RADIUS) {
                continue;
            }
            // Out, once enough water has been thrown on it: more for a bigger
            // building, and the further the water (a cart's is beside it).
            let far = line.filter(|_| !carted).map_or(0.0, |(water, fire)| (water.0 - fire.0).hypot(water.1 - fire.1));
            let needed = self.buildings[b].as_ref().map_or(0, |b| (b.pose.radius() * QUENCH_WORK as f32 * (1.0 + far / 150.0)) as u32);
            if let Some(bd) = self.buildings[b].as_mut().filter(|bd| bd.quench >= needed) {
                (bd.burning, bd.quench) = (0, 0);
                continue;
            }
            if carted {
                continue;
            }
            let crew = self.npcs.iter().filter(|n| n.state == State::Fire && n.dest == b as u16).count();
            if crew == 0 && self.send_water_cart(b as u16) {
                continue;
            }
            let Some((water, fire)) = line else { continue };
            let places = Game::line_places(water, fire);
            if crew >= places {
                continue;
            }
            let day = self.clock.day();
            let mut near: Vec<(f32, usize)> = self
                .npcs
                .iter()
                .enumerate()
                .filter(|(_, n)| Game::fights_fires(n, day))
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
    /// is out or the building is gone. Whoever was sent for a fire
    /// brigade's water cart goes to the brigade, takes the cart there, pulls
    /// it to the fire and pumps (BRIGADE_PUMP hands' worth).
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
        let carted = self.with_water_cart(n);
        // At the brigade's door: out with its cart, and to the fire.
        if carted && n.cart == 0 {
            let brigade = n.mine_cart;
            let home = self.buildings.get(brigade as usize).and_then(|s| s.as_ref()).filter(|s| s.built && !s.cart_away).map(|s| s.door_px());
            let Some(stand) = home.and_then(|door| self.cart_stand(n.dest, door)) else {
                n.mine_cart = NONE;
                return false;
            };
            if let Some(Some(s)) = self.buildings.get_mut(brigade as usize) {
                s.cart_away = true;
            }
            self.carts_out[0] += 1;
            n.cart = 1;
            self.route_to_line(n, stand);
            (n.tx, n.ty) = stand;
            return true;
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.dest as usize) {
            b.quench += if carted { BRIGADE_PUMP } else { 1 };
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
