//! Villagers: a daily routine expressed as a small state machine.
//!
//! Day: do the job (farm, mine, fell trees, hunt), or failing that build on a
//! site, or failing that sit by a fire. Evening: carry what was gathered to the
//! town hall and eat, then gather at the fire pit. Night: home. The day is as
//! long as the daylight, so there is far more of it in summer than in winter.

use super::building::*;
use super::sweep::{Step, Task};
use super::Game;
use crate::config::*;
use crate::rng::hash2;
use crate::world::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Indoors, not drawn.
    Home,
    ToWork,
    /// Working a farm's fields or a mine's rock face.
    Work,
    /// On the way to a tree or a hunting ground.
    ToSpot,
    Chop,
    Hunt,
    ToHall,
    ToLoiter,
    /// Standing around a fire pit or the town hall.
    Loiter,
    ToHome,
    ToBuild,
    /// Working on a building site.
    Build,
    /// An immigrant on the way in from the edge of the map.
    Arrive,
    /// Could not find a way; tries again when the timer runs out.
    Wait,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cargo {
    Food,
    Wood,
    Stone,
    Coal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Day,
    Evening,
    Night,
}

/// The facts about this tick that every villager needs.
pub(super) struct Now {
    t: f32,
    day: u32,
    tick: u64,
    wake: f32,
    evening: f32,
    sleep: f32,
    deep_snow: bool,
}

pub struct Npc {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub state: State,
    pub home: u16,
    pub job: u16,
    pub pit: u16,
    /// The building site this villager has taken on, if any.
    pub site: u16,
    /// The hub (hall, pit, workplace) the villager is standing at, if any.
    pub at: u16,
    /// The hub being walked to.
    pub dest: u16,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
    /// What is being carried, and how much of it.
    pub cargo: Cargo,
    pub carry: u8,
    /// Days gone hungry, cold built up over winter nights, last day a meal was sought.
    pub hunger: u8,
    pub cold: u8,
    pub fed_day: u32,
    /// Day of birth and day of death from old age.
    pub born: i32,
    pub dies: i32,
    pub timer: u32,
    /// Work counters: ticks at work, and progress toward the next unit carried.
    pub work: u32,
    pub reaped: u32,
    /// Where the villager is heading while working, hunting or loitering.
    pub tx: f32,
    pub ty: f32,
}

impl Npc {
    pub fn new(id: u32, x: f32, y: f32, born: i32, dies: i32) -> Npc {
        Npc {
            id,
            x,
            y,
            state: State::Wait,
            home: NONE,
            job: NONE,
            pit: NONE,
            site: NONE,
            at: NONE,
            dest: NONE,
            path: Vec::new(),
            next: 0,
            cargo: Cargo::Food,
            carry: 0,
            hunger: 0,
            cold: 0,
            fed_day: u32::MAX,
            born,
            dies,
            timer: 0,
            work: 0,
            reaped: 0,
            tx: x,
            ty: y,
        }
    }

    pub fn visible(&self) -> bool {
        self.state != State::Home
    }

    /// Children do not work; they grow up after CHILD_DAYS.
    pub fn adult(&self, day: u32) -> bool {
        day as i32 - self.born >= CHILD_DAYS
    }

    /// Personal offset to the daily schedule, so the village does not move as one.
    fn stagger(&self) -> f32 {
        (self.id.wrapping_mul(2_654_435_761) >> 24) as f32 / 256.0 * T_STAGGER
    }
}

impl Game {
    pub(super) fn step_npcs(&mut self) {
        let (rise, set) = self.clock.sun();
        let now = Now {
            t: self.clock.day_frac(),
            day: self.clock.day(),
            tick: self.clock.tick,
            wake: rise - WAKE_BEFORE_SUNRISE,
            evening: set - EVENING_BEFORE_SUNSET,
            sleep: set + SLEEP_AFTER_SUNSET,
            deep_snow: self.clock.snow() > 0.5,
        };
        let mut npcs = std::mem::take(&mut self.npcs);
        let mut i = 0;
        while i < npcs.len() {
            if self.step_npc(&mut npcs[i], &now) {
                i += 1;
            } else {
                let dead = npcs.swap_remove(i);
                self.release(&dead);
                self.starved += 1;
            }
        }
        self.npcs = npcs;
    }

    /// Frees the villager's bed, job and place on a building site.
    pub(super) fn release(&mut self, n: &Npc) {
        if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
            b.builders = b.builders.saturating_sub(1);
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.home as usize) {
            b.residents = b.residents.saturating_sub(1);
        }
        if let Some(Some(b)) = self.buildings.get_mut(n.job as usize) {
            b.workers = b.workers.saturating_sub(1);
        }
    }

    /// Returns false when the villager has starved.
    fn step_npc(&mut self, n: &mut Npc, now: &Now) -> bool {
        let o = n.stagger();
        let phase = if now.t < now.wake + o || now.t >= now.sleep + o {
            Phase::Night
        } else if now.t < now.evening + o {
            Phase::Day
        } else {
            Phase::Evening
        };
        let my_turn = (now.tick + n.id as u64).is_multiple_of(20);
        match n.state {
            State::Home => {
                if phase != Phase::Night && my_turn {
                    self.decide(n, phase, now.day);
                }
            }
            State::Wait => {
                if n.timer > 0 {
                    n.timer -= 1;
                } else {
                    self.decide(n, phase, now.day);
                }
            }
            State::Work => self.work(n, phase, now.day),
            State::Chop => self.chop(n, phase, now.day),
            State::Hunt => self.hunt(n, phase, now.day),
            State::Build => self.build(n, phase, now.day, my_turn),
            State::Loiter => {
                self.drift(n, 0.25);
                if my_turn {
                    if self.rng.below(24) == 0 {
                        self.pick_loiter_spot(n);
                    }
                    self.decide(n, phase, now.day);
                }
            }
            _ => {
                if self.walk(n, now.deep_snow) {
                    self.arrive(n, phase, now.day);
                }
            }
        }
        n.hunger < STARVE_DAYS
    }

    fn kind_of(&self, building: u16) -> Option<Kind> {
        self.buildings.get(building as usize)?.as_ref().map(|b| b.kind())
    }

    /// Is there anything to do at this workplace right now? Farms follow the
    /// seasons and mines run out; woodcutters and hunters rest when the village
    /// has plenty, so the forest is not emptied for nothing.
    pub(super) fn has_work(&self, job: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(job as usize) else { return false };
        if !b.built {
            return false;
        }
        match b.kind() {
            Kind::Farm | Kind::Mine | Kind::CoalMine => b.sweep.as_ref().is_some_and(|s| s.task != Task::Idle),
            Kind::Woodcutter => self.wood < self.hearths as u32 * WOOD_PER_HEARTH + 12,
            Kind::Hunter => self.food < self.pop as u32 * HUNT_UNTIL_FOOD_DAYS,
            _ => false,
        }
    }

    /// Chooses what to do next and sets off. Safe to call at any time: if the
    /// villager is already doing the right thing, nothing changes.
    pub(super) fn decide(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let Some(hall) = self.hall else {
            self.wait(n);
            return;
        };
        if n.at == hall && n.state != State::Home {
            self.hall_business(n, phase, day);
        }
        enum Want {
            Hub(u16, State),
            Loiter(u16),
            Home,
        }
        let fire = if n.pit != NONE { n.pit } else { hall };
        let adult = n.adult(day);
        let working = adult && self.has_work(n.job);
        // Building is daytime work for whoever has no job to do.
        let free_to_build = phase == Phase::Day && adult && n.carry == 0 && !working;
        let site = if free_to_build { self.claim_site(n) } else { self.leave_site(n) };
        let want = match phase {
            Phase::Day => {
                if n.carry > 0 {
                    Want::Hub(hall, State::ToHall)
                } else if working {
                    Want::Hub(n.job, State::ToWork)
                } else if site != NONE {
                    Want::Hub(site, State::ToBuild)
                } else {
                    Want::Loiter(fire)
                }
            }
            Phase::Evening => {
                if n.carry > 0 || n.fed_day != day {
                    Want::Hub(hall, State::ToHall)
                } else if n.pit != NONE || n.home == NONE {
                    Want::Loiter(fire)
                } else {
                    Want::Home
                }
            }
            Phase::Night => {
                if n.home != NONE {
                    Want::Home
                } else {
                    Want::Loiter(fire)
                }
            }
        };
        match want {
            Want::Home => {
                if n.state == State::Home {
                    return;
                }
                if n.at != NONE && self.route_home(n) {
                    n.state = State::ToHome;
                } else if n.at != hall && self.route_hub(n, hall) {
                    // Out in the open, or home is beyond this hub's reach: go by the hall.
                    n.state = State::ToHall;
                } else {
                    self.wait(n);
                }
            }
            Want::Loiter(hub) => {
                if n.at == hub && n.state != State::Home {
                    if n.state != State::Loiter {
                        n.state = State::Loiter;
                        self.pick_loiter_spot(n);
                    }
                } else if self.route_hub(n, hub) || (hub != hall && self.route_hub(n, hall)) {
                    n.state = State::ToLoiter;
                } else {
                    self.wait(n);
                }
            }
            Want::Hub(hub, state) => {
                if state == State::ToWork && n.at == hub && n.state != State::Home {
                    self.start_work(n);
                } else if state == State::ToBuild && n.state == State::Build {
                    // Already at it.
                } else if self.route_hub(n, hub) {
                    n.state = state;
                } else if hub != hall && n.at != hall && self.route_hub(n, hall) {
                    // No direct way known from here: the hall knows the way to everything.
                    n.state = State::ToHall;
                } else {
                    self.wait(n);
                }
            }
        }
    }

    /// The site this villager should work on: the one already taken on, or else
    /// the nearest that still needs hands. NONE if there is nothing to build.
    fn claim_site(&mut self, n: &mut Npc) -> u16 {
        if self.buildings.get(n.site as usize).is_some_and(|b| b.as_ref().is_some_and(|b| !b.built)) {
            return n.site;
        }
        n.site = NONE;
        let (mut best, mut best_d) = (NONE, f32::MAX);
        for &s in &self.sites {
            let Some(b) = self.buildings[s as usize].as_ref() else { continue };
            let d = (b.pose.x - n.x).powi(2) + (b.pose.y - n.y).powi(2);
            if b.builders < b.kind().max_builders() && d < best_d {
                (best, best_d) = (s, d);
            }
        }
        if let Some(Some(b)) = self.buildings.get_mut(best as usize) {
            b.builders += 1;
            n.site = best;
        }
        best
    }

    /// Gives up the villager's place on a site, if any. Returns NONE.
    fn leave_site(&mut self, n: &mut Npc) -> u16 {
        if let Some(Some(b)) = self.buildings.get_mut(n.site as usize) {
            b.builders = b.builders.saturating_sub(1);
        }
        n.site = NONE;
        NONE
    }

    /// At the town hall: hand in what was gathered and, in the evening, eat.
    fn hall_business(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let stock = match n.cargo {
            Cargo::Food => &mut self.food,
            Cargo::Wood => &mut self.wood,
            Cargo::Stone => &mut self.stone,
            Cargo::Coal => &mut self.coal,
        };
        *stock += n.carry as u32;
        n.carry = 0;
        if (phase != Phase::Day || n.state == State::Arrive) && n.fed_day != day {
            n.fed_day = day;
            if self.food > 0 {
                self.food -= 1;
                n.hunger = 0;
            } else {
                n.hunger += 1;
            }
        }
    }

    fn wait(&mut self, n: &mut Npc) {
        n.state = State::Wait;
        n.timer = 50 + self.rng.below(60);
        n.path.clear();
    }

    /// Plans a walk to a hub's door: by the hub's own field, or (for the hall,
    /// from far away) the map-wide one, or failing that backwards along the
    /// field of the hub the villager stands at.
    pub(super) fn route_hub(&mut self, n: &mut Npc, hub: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(hub as usize) else { return false };
        let door = b.door_px();
        let seed = hash2(n.id, self.clock.tick as u32, 5);
        // Everyone ends on a slightly different pixel, so doorsteps do not wear to a point.
        let end = (door.0 + (seed & 3) as f32 - 1.5, door.1 + ((seed >> 2) & 3) as f32 - 1.5);
        let here = (n.x, n.y);
        let hall = self.hall == Some(hub);
        let at_hall = self.hall == Some(n.at);
        let own = self.fields.get(hub as usize).and_then(|f| f.as_ref());
        let stood_at = if n.at != hub { self.fields.get(n.at as usize).and_then(|f| f.as_ref()) } else { None };
        let far = self.far.as_ref();
        let ok = own.is_some_and(|f| self.nav.route(f, here, end, false, seed, &mut n.path))
            || (hall && far.is_some_and(|f| self.nav.route(f, here, end, false, seed, &mut n.path)))
            || stood_at.is_some_and(|f| self.nav.route(f, door, end, true, seed, &mut n.path))
            || (at_hall && !hall && far.is_some_and(|f| self.nav.route(f, door, end, true, seed, &mut n.path)));
        if ok {
            n.dest = hub;
            n.at = NONE;
            n.next = 0;
        }
        ok
    }

    /// Plans the walk home from the hub the villager stands at: the way from
    /// home to that hub, walked backwards.
    fn route_home(&mut self, n: &mut Npc) -> bool {
        let Some(Some(home)) = self.buildings.get(n.home as usize) else { return false };
        let door = home.door_px();
        let seed = hash2(n.id, self.clock.tick as u32, 6);
        let stood_at = self.fields.get(n.at as usize).and_then(|f| f.as_ref());
        let far = if self.hall == Some(n.at) { self.far.as_ref() } else { None };
        let ok = stood_at.is_some_and(|f| self.nav.route(f, door, door, true, seed, &mut n.path))
            || far.is_some_and(|f| self.nav.route(f, door, door, true, seed, &mut n.path));
        if ok {
            n.dest = n.home;
            n.at = NONE;
            n.next = 0;
        }
        ok
    }

    /// Plans the walk from the workplace out to a spot in the wild: the way
    /// from that spot to the workplace, walked backwards.
    fn route_spot(&mut self, n: &mut Npc, spot: (f32, f32)) -> bool {
        let Some(Some(f)) = self.fields.get(n.job as usize) else { return false };
        let seed = hash2(n.id, self.clock.tick as u32, 7);
        if !self.nav.route(f, spot, spot, true, seed, &mut n.path) {
            return false;
        }
        (n.tx, n.ty) = spot;
        n.at = NONE;
        n.next = 0;
        true
    }

    /// Advances along the path, wearing the ground. Roads are quick, rough
    /// ground and forest slow, and deep snow slower still. Returns true on arrival.
    fn walk(&mut self, n: &mut Npc, deep_snow: bool) -> bool {
        let Some(&(tx, ty)) = n.path.get(n.next) else { return true };
        let i = self.world.idx((n.x as usize).min(self.world.size - 1), (n.y as usize).min(self.world.size - 1));
        let wear = self.world.wear[i];
        let mut speed = NPC_SPEED
            * if wear >= WEAR_PACKED {
                1.2
            } else if wear >= WEAR_DIRT {
                1.1
            } else {
                pace(self.world.ground[i]) * if self.world.canopy[i] != 0 { 0.85 } else { 1.0 }
            };
        if deep_snow && wear < WEAR_TRAMPLED {
            speed *= SNOW_PACE;
        }
        let (dx, dy) = (tx - n.x, ty - n.y);
        let d = (dx * dx + dy * dy).sqrt();
        let (nx, ny) = if d <= speed {
            n.next += 1;
            (tx, ty)
        } else {
            (n.x + dx / d * speed, n.y + dy / d * speed)
        };
        let before = (n.x as i32, n.y as i32);
        n.x = nx;
        n.y = ny;
        if (nx as i32, ny as i32) != before {
            self.world.footstep(nx as i32, ny as i32);
        }
        n.next >= n.path.len()
    }

    fn arrive(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        match n.state {
            State::ToHome => {
                n.state = State::Home;
                n.at = NONE;
            }
            State::ToLoiter => {
                n.at = n.dest;
                n.state = State::Loiter;
                self.pick_loiter_spot(n);
            }
            State::ToBuild => {
                // A house site is no hub; the others are.
                n.at = if self.fields.get(n.dest as usize).is_some_and(|f| f.is_some()) { n.dest } else { NONE };
                if n.dest == n.site {
                    n.state = State::Build;
                    self.pick_site_spot(n);
                } else {
                    n.state = State::Wait;
                    n.timer = 0;
                }
            }
            State::ToWork => {
                n.at = n.dest;
                if n.dest == n.job && self.has_work(n.job) {
                    self.start_work(n);
                } else {
                    n.state = State::Wait;
                    n.timer = 0;
                }
            }
            State::ToSpot => match self.kind_of(n.job) {
                Some(Kind::Woodcutter) => {
                    n.state = State::Chop;
                    n.timer = CHOP_TICKS;
                }
                Some(Kind::Hunter) => {
                    n.state = State::Hunt;
                    n.timer = HUNT_TICKS;
                }
                _ => {
                    n.state = State::Wait;
                    n.timer = 0;
                }
            },
            State::ToHall | State::Arrive => {
                n.at = n.dest;
                if n.state == State::Arrive {
                    self.arrived += 1;
                    self.hall_business(n, phase, day);
                }
                n.state = State::Wait;
                n.timer = 0;
                self.decide(n, phase, day);
            }
            _ => {}
        }
    }

    /// At the workplace: get to it. Farmers and miners work the ground around
    /// the building; woodcutters and hunters head out into the wild.
    fn start_work(&mut self, n: &mut Npc) {
        n.work = 0;
        n.reaped = 0;
        n.timer = 0;
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return self.wait(n) };
        let (kind, from) = (b.kind(), (b.pose.x, b.pose.y));
        let spot = match kind {
            Kind::Woodcutter => self.find_tree(from, n.job),
            Kind::Hunter => self.find_game(from, n.job),
            _ => {
                n.state = State::Work;
                self.pick_field_spot(n);
                return;
            }
        };
        match spot {
            Some(spot) if self.route_spot(n, spot) => n.state = State::ToSpot,
            // Nothing within reach just now.
            _ => self.wait(n),
        }
    }

    /// Stops what the villager was doing out in the open and thinks again.
    fn rethink(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        n.at = NONE;
        n.state = State::Wait;
        n.timer = 0;
        self.decide(n, phase, day);
    }

    /// One tick of work on a farm or in a mine.
    fn work(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        let mining = matches!(self.kind_of(n.job), Some(Kind::Mine | Kind::CoalMine));
        let load = if mining { CARRY_MAX / 2 } else { CARRY_MAX };
        if phase != Phase::Day || n.carry >= load || !self.has_work(n.job) {
            return self.rethink(n, phase, day);
        }
        if self.drift(n, 0.4) && n.work.is_multiple_of(40) {
            self.pick_field_spot(n);
        }
        n.work += 1;
        if n.timer > 0 {
            // Still busy clearing trees.
            n.timer -= 1;
            return;
        }
        let Some(b) = self.buildings[n.job as usize].as_mut() else { return };
        let (cx, cy, kind) = (b.pose.x, b.pose.y, b.kind());
        let Some(sweep) = b.sweep.as_mut() else { return };
        let every = match sweep.task {
            Task::Sow => SOW_TICKS,
            Task::Harvest => HARVEST_TICKS,
            _ => QUARRY_TICKS,
        };
        if !n.work.is_multiple_of(every) {
            return;
        }
        match sweep.work(cx, cy, &mut self.world) {
            Step::Cleared => n.timer = SOW_TICKS * CLEARING_WORK,
            Step::Reaped(fertility) => {
                // Poor soil gives a thinner crop.
                n.cargo = Cargo::Food;
                n.reaped += fertility;
                if n.reaped >= HARVEST_PX_PER_FOOD * 100 {
                    n.reaped -= HARVEST_PX_PER_FOOD * 100;
                    n.carry += 1;
                }
            }
            Step::Quarried => {
                n.cargo = if kind == Kind::CoalMine { Cargo::Coal } else { Cargo::Stone };
                n.reaped += 1;
                if n.reaped >= QUARRY_PX_PER_UNIT {
                    n.reaped = 0;
                    n.carry += 1;
                }
            }
            Step::Sown | Step::Done => {}
        }
    }

    /// One tick of a woodcutter at a tree: walk up to it, chop, and when it
    /// falls move on to the next until the load is full.
    fn chop(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day || !self.has_work(n.job) {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 0.5) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        if self.fell(n.tx, n.ty) {
            n.cargo = Cargo::Wood;
            n.carry += WOOD_PER_TREE;
        }
        match self.tree_near(n.x, n.y) {
            Some(spot) if n.carry < WOOD_CARRY => {
                (n.tx, n.ty) = spot;
                n.timer = CHOP_TICKS;
            }
            // A full load goes to the hall; with no tree close by, back to the hut to look again.
            _ => self.rethink(n, phase, day),
        }
    }

    /// One tick of a hunter stalking: after a while the hunt succeeds if there
    /// is still game in this part of the forest.
    fn hunt(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day {
            return self.rethink(n, phase, day);
        }
        if self.drift(n, 0.3) && n.timer.is_multiple_of(50) {
            let (ux, uy) = self.unit();
            let (tx, ty) = (n.x + ux * 12.0, n.y + uy * 12.0);
            if self.open_px(tx, ty) {
                (n.tx, n.ty) = (tx, ty);
            }
        }
        n.timer = n.timer.saturating_sub(1);
        if n.timer == 0 {
            if self.take_game(n.x, n.y) {
                n.cargo = Cargo::Food;
                n.carry = GAME_FOOD;
            }
            self.rethink(n, phase, day);
        }
    }

    /// One tick of building. Every builder adds a tick of labour; the building
    /// rises in stages and is finished when the work is done.
    fn build(&mut self, n: &mut Npc, phase: Phase, day: u32, my_turn: bool) {
        if my_turn {
            if self.rng.below(6) == 0 {
                self.pick_site_spot(n);
            }
            // Evening, or the job calls: `decide` gives up the site.
            if phase != Phase::Day || self.has_work(n.job) {
                self.decide(n, phase, day);
                return;
            }
        }
        self.drift(n, 0.3);
        let Some(Some(b)) = self.buildings.get_mut(n.site as usize) else { return };
        b.progress += 1;
        let (work, stage) = (b.kind().build_work(), b.kind().build_work() / 8);
        if b.progress >= work {
            self.finish(n.site);
            n.site = NONE;
            n.state = State::Wait;
            n.timer = 0;
        } else if b.progress.is_multiple_of(stage) {
            let (pose, style, progress) = (b.pose, b.style, b.progress as f32 / work as f32);
            pose.stamp(&mut self.world, style, progress);
        }
    }

    /// Moves straight toward the target without wearing the ground. Returns
    /// true once there (or if the way is blocked).
    fn drift(&mut self, n: &mut Npc, speed: f32) -> bool {
        let (dx, dy) = (n.tx - n.x, n.ty - n.y);
        let d = (dx * dx + dy * dy).sqrt();
        if d < 0.6 {
            return true;
        }
        let (nx, ny) = (n.x + dx / d * speed, n.y + dy / d * speed);
        if !self.open_px(nx, ny) {
            n.tx = n.x;
            n.ty = n.y;
            return true;
        }
        n.x = nx;
        n.y = ny;
        false
    }

    /// True if a pixel can be stood on.
    pub(super) fn open_px(&self, x: f32, y: f32) -> bool {
        if !self.world.inside(x as i32, y as i32) {
            return false;
        }
        let i = self.world.idx(x as usize, y as usize);
        self.world.cover[i] < C_BUILDING && !is_water(self.world.ground[i])
    }

    /// A random unit vector, without trigonometry (keeps the simulation portable).
    pub(super) fn unit(&mut self) -> (f32, f32) {
        loop {
            let (x, y) = (self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
            let d2 = x * x + y * y;
            if d2 > 0.01 && d2 <= 1.0 {
                let d = d2.sqrt();
                return (x / d, y / d);
            }
        }
    }

    /// Somewhere near the edge of the worked ground, where the work is.
    fn pick_field_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return };
        let (cx, cy) = (b.pose.x, b.pose.y);
        let front = b.sweep.as_ref().map_or(10.0, |s| s.front);
        let (ux, uy) = self.unit();
        let r = (front + self.rng.range(-5.0, 3.0)).clamp(9.0, FIELD_RADIUS as f32);
        let (tx, ty) = (cx + ux * r, cy + uy * r);
        if self.open_px(tx, ty) {
            n.tx = tx;
            n.ty = ty;
        }
    }

    /// A place to stand while building: somewhere by the door of the site.
    fn pick_site_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.site as usize) else { return };
        let door = b.door_px();
        let (ux, uy) = self.unit();
        let r = self.rng.range(0.5, 6.0);
        let (tx, ty) = (door.0 + ux * r, door.1 + uy * r);
        if self.open_px(tx, ty) {
            n.tx = tx;
            n.ty = ty;
        }
    }

    /// A place to stand around the hub: a ring around a fire, or in front of the hall.
    fn pick_loiter_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.at as usize) else { return };
        let (is_pit, centre, door) = (b.kind() == Kind::FirePit, (b.pose.x, b.pose.y), b.door_px());
        let (ux, uy) = self.unit();
        let (tx, ty) = if is_pit {
            let r = self.rng.range(5.5, 9.5);
            (centre.0 + ux * r, centre.1 + uy * r)
        } else {
            let r = self.rng.range(1.0, 9.0);
            (door.0 + ux * r, door.1 + uy * r)
        };
        if self.open_px(tx, ty) {
            n.tx = tx;
            n.ty = ty;
        }
    }
}
