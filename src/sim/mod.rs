//! Game state and the fixed-tick simulation step.
//!
//! The simulation is single-threaded and deterministic: the same seed and the
//! same commands at the same ticks always give the same world. The only work
//! done on other threads is building flow fields, which are pure functions of a
//! snapshot and are installed at a fixed later tick.

pub mod building;
pub mod farm;
pub mod nav;
pub mod npc;
mod settle;

use crate::config::*;
use crate::rng::{hash2, Rng};
use crate::time::Clock;
use crate::world::World;
use building::*;
use farm::Farm;
use nav::{build_field, Field, Nav};
use npc::{Npc, State};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

pub enum Command {
    Place(Pose),
    Bulldoze(f32, f32),
}

/// A round of flow fields being rebuilt on other threads.
struct Refresh {
    install_at: u64,
    rx: Receiver<(usize, u32, Field)>,
    jobs: usize,
}

pub struct Game {
    pub world: World,
    pub clock: Clock,
    pub rng: Rng,
    pub nav: Nav,
    /// Slots are reused after a building is removed; villagers refer to them by index.
    pub buildings: Vec<Option<Building>>,
    /// Flow field toward each hub, by building index.
    pub fields: Vec<Option<Field>>,
    pub npcs: Vec<Npc>,
    pub hall: Option<u16>,
    /// Buildings still under construction.
    pub sites: Vec<u16>,
    /// Whether villagers found buildings on their own when they lack something.
    pub autonomy: bool,
    pub food: u32,
    /// Totals since the start.
    pub arrived: u32,
    pub starved: u32,
    next_id: u32,
    next_serial: u32,
    refresh: Option<Refresh>,
    nav_dirty: bool,
    next_refresh: u64,
    round_robin: usize,
    hub_dirty: Vec<bool>,
}

impl Game {
    pub fn new(size: usize, seed: u64) -> Game {
        Game::with_world(World::generate(size, seed), seed)
    }

    pub fn with_world(world: World, seed: u64) -> Game {
        let nav = Nav::new(&world);
        Game {
            world,
            clock: Clock::new(),
            rng: Rng::new(seed),
            nav,
            buildings: Vec::new(),
            fields: Vec::new(),
            npcs: Vec::new(),
            hall: None,
            sites: Vec::new(),
            autonomy: true,
            food: 0,
            arrived: 0,
            starved: 0,
            next_id: 0,
            next_serial: 1,
            refresh: None,
            nav_dirty: false,
            next_refresh: 0,
            round_robin: 0,
            hub_dirty: Vec::new(),
        }
    }

    /// Advances the simulation by one tick (1/20 s of game time).
    pub fn tick(&mut self) {
        let tick = self.clock.tick;
        if self.refresh.as_ref().is_some_and(|r| tick >= r.install_at) {
            self.install_refresh();
        }
        if self.refresh.is_none() && (self.nav_dirty || tick >= self.next_refresh) {
            self.start_refresh();
        }
        if tick.is_multiple_of(20) {
            self.update_farms();
        }
        if tick % 40 == 7 {
            self.assign();
        }
        if tick % IMMIGRATION_TICKS == 11 {
            self.immigrate();
        }
        if tick % 100 == 53 && self.autonomy {
            self.settle();
        }
        self.step_npcs();
        self.world.decay_wear(tick);
        self.clock.tick += 1;
    }

    /// Applies a player action. Works while paused: it happens between ticks.
    pub fn apply(&mut self, cmd: Command) -> Result<(), &'static str> {
        match cmd {
            Command::Place(pose) => self.place(pose).map(|_| ()),
            Command::Bulldoze(x, y) => self.bulldoze(x, y),
        }
    }

    /// Why this building cannot go here, if it cannot.
    pub fn check_place(&self, pose: &Pose) -> Result<(u16, u16), &'static str> {
        match (pose.kind, self.hall) {
            (Kind::TownHall, Some(_)) => return Err("THERE IS ALREADY A TOWN HALL"),
            (Kind::TownHall, None) => {}
            (_, None) => return Err("BUILD A TOWN HALL FIRST"),
            _ => {}
        }
        pose.can_place(&self.world, &self.buildings)
    }

    /// Marks out a building site. It becomes a building once villagers have
    /// built it; until then it only occupies the ground.
    pub fn place(&mut self, pose: Pose) -> Result<u16, &'static str> {
        let door = self.check_place(&pose)?;
        let style = (hash2(pose.x as u32, pose.y as u32, 5) % 2) as u8;
        pose.clear_ground(&mut self.world, door);
        pose.stamp(&mut self.world, style, 0.0);
        let building = Building {
            pose,
            door,
            residents: 0,
            workers: 0,
            serial: self.next_serial,
            style,
            built: false,
            progress: 0,
            builders: 0,
            farm: (pose.kind == Kind::Farm).then(Farm::new),
        };
        self.next_serial += 1;
        let idx = match self.buildings.iter().position(|b| b.is_none()) {
            Some(i) => {
                self.buildings[i] = Some(building);
                i
            }
            None => {
                self.buildings.push(Some(building));
                self.fields.push(None);
                self.hub_dirty.push(false);
                self.buildings.len() - 1
            }
        };
        self.rebuild_nav_around(&pose);
        if pose.kind.is_hub() {
            self.fields[idx] = Some(self.hub_field(idx));
        }

        // Nobody stays underneath a new building, and anyone whose way led
        // through it stops until the flow fields have been rebuilt around it.
        let door_px = (door.0 as f32, door.1 as f32);
        for n in self.npcs.iter_mut() {
            if n.state == State::Home {
                continue;
            }
            let under = pose.contains(n.x, n.y, 1.5);
            if under {
                (n.x, n.y) = door_px;
            }
            let mut from = (n.x, n.y);
            let blocked = n.path.iter().skip(n.next).any(|&to| {
                let hit = pose.crosses(from, to);
                from = to;
                hit
            });
            if under || blocked {
                n.state = State::Wait;
                n.timer = NAV_INSTALL_DELAY as u32 + 5;
                n.at = NONE;
                n.path.clear();
            }
        }

        self.sites.push(idx as u16);
        if pose.kind == Kind::TownHall {
            // The first settlers arrive with what food they carry, and start building.
            self.hall = Some(idx as u16);
            self.food = START_FOOD;
            self.add_settlers(START_SETTLERS);
        }
        Ok(idx as u16)
    }

    /// Places a building already standing (for scripted set-ups and tests).
    pub fn place_built(&mut self, pose: Pose) -> Result<u16, &'static str> {
        let idx = self.place(pose)?;
        self.finish(idx);
        Ok(idx)
    }

    /// Turns a site into a working building and sends its builders on their way.
    pub(crate) fn finish(&mut self, idx: u16) {
        let Some(b) = self.buildings[idx as usize].as_mut() else { return };
        b.built = true;
        b.progress = b.kind().build_work();
        b.builders = 0;
        let (pose, style, kind) = (b.pose, b.style, b.kind());
        pose.stamp(&mut self.world, style, 1.0);
        self.sites.retain(|&s| s != idx);
        for n in self.npcs.iter_mut() {
            if n.site == idx {
                n.site = NONE;
                if matches!(n.state, State::Build | State::ToBuild) {
                    n.state = State::Wait;
                    n.timer = 0;
                    n.path.clear();
                }
            }
            // A new fire may be closer: let everyone choose again.
            if kind == Kind::FirePit {
                n.pit = NONE;
            }
        }
    }

    /// Adds villagers standing at the town hall door.
    pub fn add_settlers(&mut self, count: u32) {
        let Some(Some(hall)) = self.hall.map(|h| self.buildings[h as usize].as_ref()) else { return };
        let (door, at) = (hall.door_px(), self.hall.unwrap_or(NONE));
        for k in 0..count {
            let mut n = Npc::new(self.next_id, door.0 + (k % 3) as f32 - 1.0, door.1 + (k / 3 % 3) as f32 - 1.0);
            n.at = at;
            self.next_id += 1;
            self.npcs.push(n);
        }
    }

    pub fn bulldoze(&mut self, x: f32, y: f32) -> Result<(), &'static str> {
        let idx = self.building_at(x, y).ok_or("NOTHING TO REMOVE HERE")?;
        if Some(idx) == self.hall {
            return Err("THE TOWN HALL STAYS");
        }
        let Some(b) = self.buildings[idx as usize].take() else { return Ok(()) };
        self.fields[idx as usize] = None;
        self.sites.retain(|&s| s != idx);
        b.pose.unstamp(&mut self.world);
        self.rebuild_nav_around(&b.pose);
        for n in self.npcs.iter_mut() {
            let walking_there = n.dest == idx && !matches!(n.state, State::Home | State::Work | State::Loiter | State::Wait);
            if n.home == idx {
                n.home = NONE;
            }
            if n.job == idx {
                n.job = NONE;
            }
            if n.pit == idx {
                n.pit = NONE;
            }
            if n.site == idx {
                n.site = NONE;
            }
            if n.at == idx || walking_there || (n.state == State::Home && n.home == NONE) {
                n.at = NONE;
                n.state = State::Wait;
                n.timer = 0;
                n.path.clear();
            }
        }
        Ok(())
    }

    pub fn building_at(&self, x: f32, y: f32) -> Option<u16> {
        self.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.pose.contains(x, y, 1.0))).map(|i| i as u16)
    }

    /// Villagers with no home (newcomers still on the road included).
    pub fn homeless(&self) -> usize {
        self.npcs.iter().filter(|n| n.home == NONE).count()
    }

    fn hall_built(&self) -> bool {
        self.hall.is_some_and(|h| self.buildings[h as usize].as_ref().is_some_and(|b| b.built))
    }

    /// Digest of everything that matters, for the determinism test.
    pub fn checksum(&self) -> u64 {
        let mut h = self.world.checksum() ^ self.rng.state() ^ ((self.food as u64) << 32) ^ self.npcs.len() as u64;
        for n in &self.npcs {
            h = (h ^ n.x.to_bits() as u64 ^ ((n.y.to_bits() as u64) << 32)).wrapping_mul(0x0100_0000_01B3);
        }
        h
    }

    fn rebuild_nav_around(&mut self, pose: &Pose) {
        let (hw, hd) = pose.kind.half();
        let r = (hw + hd) as i32 + 8;
        let (x, y) = (pose.x as i32, pose.y as i32);
        self.nav.rebuild_rect(&self.world, x - r, y - r, x + r, y + r);
        // Fields whose window covers this spot are now out of date.
        let reach = ((HUB_RADIUS + 8) * CELL) as f32;
        for (i, b) in self.buildings.iter().enumerate() {
            if let Some(b) = b
                && b.kind().is_hub()
                && (b.pose.x - pose.x).abs() < reach
                && (b.pose.y - pose.y).abs() < reach
            {
                self.hub_dirty[i] = true;
            }
        }
        self.nav_dirty = true;
    }

    fn hub_goal(&self, idx: usize) -> ((usize, usize), Option<usize>, u32) {
        let b = self.buildings[idx].as_ref().expect("hub exists");
        let goal = (b.door.0 as usize / CELL, b.door.1 as usize / CELL);
        // The town hall is reachable from the whole map; other hubs only locally.
        let radius = if b.kind() == Kind::TownHall { None } else { Some(HUB_RADIUS) };
        (goal, radius, b.serial)
    }

    fn hub_field(&self, idx: usize) -> Field {
        let (goal, radius, _) = self.hub_goal(idx);
        build_field(&self.nav.cost, self.nav.n, goal, radius)
    }

    /// Refreshes costs from the world and starts rebuilding fields in the background.
    fn start_refresh(&mut self) {
        self.nav.refresh(&mut self.world);
        self.nav_dirty = false;
        self.next_refresh = self.clock.tick + NAV_REFRESH_TICKS;
        let hubs: Vec<usize> =
            self.buildings.iter().enumerate().filter(|(_, b)| b.as_ref().is_some_and(|b| b.kind().is_hub())).map(|(i, _)| i).collect();
        if hubs.is_empty() {
            return;
        }
        // The hall every round, then hubs known to be stale, then the rest in turn.
        let mut chosen: Vec<usize> = Vec::new();
        chosen.extend(self.hall.map(|h| h as usize));
        for &i in &hubs {
            if self.hub_dirty[i] && chosen.len() <= HUB_FIELDS_PER_ROUND && !chosen.contains(&i) {
                chosen.push(i);
            }
        }
        let mut k = 0;
        while chosen.len() <= HUB_FIELDS_PER_ROUND && k < hubs.len() {
            let i = hubs[(self.round_robin + k) % hubs.len()];
            k += 1;
            if !chosen.contains(&i) {
                chosen.push(i);
            }
        }
        self.round_robin = (self.round_robin + k) % hubs.len();

        let snapshot = Arc::new(self.nav.cost.clone());
        let (tx, rx) = channel();
        for &i in &chosen {
            self.hub_dirty[i] = false;
            let (goal, radius, serial) = self.hub_goal(i);
            let (snapshot, tx, n) = (snapshot.clone(), tx.clone(), self.nav.n);
            rayon::spawn(move || {
                let _ = tx.send((i, serial, build_field(&snapshot, n, goal, radius)));
            });
        }
        self.refresh = Some(Refresh { install_at: self.clock.tick + NAV_INSTALL_DELAY, rx, jobs: chosen.len() });
    }

    /// Installs the finished fields. Always at the same tick, in the same order,
    /// waiting for stragglers if need be, so timing never changes the outcome.
    fn install_refresh(&mut self) {
        let Some(r) = self.refresh.take() else { return };
        let mut done: Vec<(usize, u32, Field)> = (0..r.jobs).map(|_| r.rx.recv().expect("field job finished")).collect();
        done.sort_by_key(|d| d.0);
        for (i, serial, field) in done {
            if self.buildings[i].as_ref().is_some_and(|b| b.serial == serial) {
                self.fields[i] = Some(field);
            }
        }
    }

    fn update_farms(&mut self) {
        let (season, year, yf) = (self.clock.season(), self.clock.year(), self.clock.year_frac());
        for b in self.buildings.iter_mut().flatten().filter(|b| b.built) {
            if let Some(farm) = b.farm.as_mut() {
                farm.season_tick(&b.pose, &self.world, season, year, yf);
            }
        }
    }

    /// Gives the homeless a house, the jobless a farm, and everyone a fire to sit by.
    fn assign(&mut self) {
        let mut houses: Vec<u16> = Vec::new();
        let mut farms: Vec<u16> = Vec::new();
        let mut pits: Vec<u16> = Vec::new();
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built) else { continue };
            match b.kind() {
                Kind::House if b.residents < HOUSE_CAPACITY => houses.push(i as u16),
                Kind::Farm if b.workers < FARM_SLOTS => farms.push(i as u16),
                Kind::FirePit => pits.push(i as u16),
                _ => {}
            }
        }
        if houses.is_empty() && farms.is_empty() && pits.is_empty() {
            return;
        }
        let dist2 = |b: &Building, p: (f32, f32)| (b.pose.x - p.0).powi(2) + (b.pose.y - p.1).powi(2);
        // Looking for work or a fire means checking every farm or pit, and in a
        // big town most people find none: only an eighth of them look each time.
        let pass = self.clock.tick / 40;
        for n in self.npcs.iter_mut() {
            if n.state == State::Arrive {
                continue;
            }
            let looking = (n.id as u64 + pass).is_multiple_of(8);
            if n.home == NONE && !houses.is_empty() {
                let (mut best, mut best_d) = (0, f32::MAX);
                for (k, &h) in houses.iter().enumerate() {
                    let d = dist2(self.buildings[h as usize].as_ref().unwrap(), (n.x, n.y));
                    if d < best_d {
                        (best, best_d) = (k, d);
                    }
                }
                let h = houses[best];
                let b = self.buildings[h as usize].as_mut().unwrap();
                b.residents += 1;
                n.home = h;
                n.pit = NONE;
                if b.residents >= HOUSE_CAPACITY {
                    houses.swap_remove(best);
                }
            }
            let Some(Some(home)) = self.buildings.get(n.home as usize) else {
                // Homeless: sit by the nearest fire.
                if n.pit == NONE && looking {
                    n.pit = nearest(&pits, &self.buildings, &self.fields, (n.x, n.y)).map_or(NONE, |(_, p)| p);
                }
                continue;
            };
            let door = home.door_px();
            if n.job == NONE
                && looking
                && let Some((k, f)) = nearest(&farms, &self.buildings, &self.fields, door)
            {
                let b = self.buildings[f as usize].as_mut().unwrap();
                b.workers += 1;
                n.job = f;
                if b.workers >= FARM_SLOTS {
                    farms.swap_remove(k);
                }
            }
            if n.pit == NONE && looking {
                n.pit = nearest(&pits, &self.buildings, &self.fields, door).map_or(NONE, |(_, p)| p);
            }
        }
    }

    /// Now and then, people walk in from the edge of the map - if there is food
    /// to spare. They do not wait for a bed: they will build their own.
    fn immigrate(&mut self) {
        let Some(hall) = self.hall else { return };
        let pop = self.npcs.len();
        if !self.hall_built() || self.homeless() >= MAX_HOMELESS || self.food <= pop as u32 * IMMIGRANT_FOOD_DAYS {
            return;
        }
        let size = self.world.size as f32;
        for _ in 0..12 {
            let along = self.rng.range(8.0, size - 8.0);
            let (x, y) = match self.rng.below(4) {
                0 => (along, 6.0),
                1 => (along, size - 6.0),
                2 => (6.0, along),
                _ => (size - 6.0, along),
            };
            if !self.fields[hall as usize].as_ref().is_some_and(|f| f.reaches(x, y)) {
                continue;
            }
            for _ in 0..1 + self.rng.below(3) {
                let (ox, oy) = (self.rng.range(-3.0, 3.0), self.rng.range(-3.0, 3.0));
                self.spawn_immigrant(x + ox, y + oy);
            }
            return;
        }
    }

    /// Adds a newcomer at a point and sends them to the town hall. Does nothing
    /// if there is no way from there.
    pub fn spawn_immigrant(&mut self, x: f32, y: f32) {
        let Some(hall) = self.hall else { return };
        let mut n = Npc::new(self.next_id, x, y);
        if self.route_hub(&mut n, hall) {
            self.next_id += 1;
            n.state = State::Arrive;
            self.npcs.push(n);
        }
    }
}

/// The nearest building in `list` whose flow field reaches `from`.
fn nearest(list: &[u16], buildings: &[Option<Building>], fields: &[Option<Field>], from: (f32, f32)) -> Option<(usize, u16)> {
    let mut best: Option<(usize, u16)> = None;
    let mut best_d = f32::MAX;
    for (k, &i) in list.iter().enumerate() {
        let (Some(b), Some(f)) = (&buildings[i as usize], &fields[i as usize]) else { continue };
        let d = (b.pose.x - from.0).powi(2) + (b.pose.y - from.1).powi(2);
        if d < best_d && f.reaches(from.0, from.1) {
            best = Some((k, i));
            best_d = d;
        }
    }
    best
}
