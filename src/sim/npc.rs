//! Villagers: a daily routine expressed as a small state machine.
//!
//! Day: work the farm (or sit by a fire if there is no work). Evening: carry the
//! harvest to the town hall and eat, then gather at the fire pit. Night: home.

use super::building::*;
use super::farm::FarmMode;
use super::Game;
use crate::config::*;
use crate::rng::hash2;
use crate::world::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Indoors, not drawn.
    Home,
    ToWork,
    Work,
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Day,
    Evening,
    Night,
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
    /// The hub (hall, pit or farm) the villager is standing at, if any.
    pub at: u16,
    /// The hub being walked to.
    pub dest: u16,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
    /// Food carried, days gone hungry, and the last day a meal was sought.
    pub carry: u8,
    pub hunger: u8,
    pub fed_day: u32,
    pub timer: u32,
    /// Work counters: ticks at work, and harvested pixels not yet a unit of food.
    pub work: u32,
    pub reaped: u32,
    /// Where the villager is drifting to while working or loitering.
    pub tx: f32,
    pub ty: f32,
}

impl Npc {
    pub fn new(id: u32, x: f32, y: f32) -> Npc {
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
            carry: 0,
            hunger: 0,
            fed_day: u32::MAX,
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

    /// Personal offset to the daily schedule, so the village does not move as one.
    fn stagger(&self) -> f32 {
        (self.id.wrapping_mul(2_654_435_761) >> 24) as f32 / 256.0 * T_STAGGER
    }
}

impl Game {
    pub(super) fn step_npcs(&mut self) {
        let (t, day, tick) = (self.clock.day_frac(), self.clock.day(), self.clock.tick);
        let mut npcs = std::mem::take(&mut self.npcs);
        let mut i = 0;
        while i < npcs.len() {
            if self.step_npc(&mut npcs[i], t, day, tick) {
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
    fn step_npc(&mut self, n: &mut Npc, t: f32, day: u32, tick: u64) -> bool {
        let o = n.stagger();
        let phase = if t < T_WAKE + o || t >= T_SLEEP + o {
            Phase::Night
        } else if t < T_EVENING + o {
            Phase::Day
        } else {
            Phase::Evening
        };
        let my_turn = (tick + n.id as u64).is_multiple_of(20);
        match n.state {
            State::Home => {
                if phase != Phase::Night && my_turn {
                    self.decide(n, phase, day);
                }
            }
            State::Wait => {
                if n.timer > 0 {
                    n.timer -= 1;
                } else {
                    self.decide(n, phase, day);
                }
            }
            State::Work => self.work(n, phase, day),
            State::Build => self.build(n, phase, day, my_turn),
            State::Loiter => {
                self.drift(n, 0.25);
                if my_turn {
                    if self.rng.below(24) == 0 {
                        self.pick_loiter_spot(n);
                    }
                    self.decide(n, phase, day);
                }
            }
            _ => {
                if self.walk(n) {
                    self.arrive(n, phase, day);
                }
            }
        }
        n.hunger < STARVE_DAYS
    }

    pub(super) fn has_work(&self, job: u16) -> bool {
        match self.buildings.get(job as usize) {
            Some(Some(b)) => b.built && b.farm.as_ref().is_some_and(|f| f.mode != FarmMode::Idle),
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
        // Building is daytime work for whoever the farms do not need.
        let free_to_build = phase == Phase::Day && n.carry == 0 && !self.has_work(n.job);
        let site = if free_to_build { self.claim_site(n) } else { self.leave_site(n) };
        let want = match phase {
            Phase::Day => {
                if n.carry > 0 {
                    Want::Hub(hall, State::ToHall)
                } else if self.has_work(n.job) {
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

    /// One tick of building. Every builder adds a tick of labour; the building
    /// rises in stages and is finished when the work is done.
    fn build(&mut self, n: &mut Npc, phase: Phase, day: u32, my_turn: bool) {
        if my_turn {
            if self.rng.below(6) == 0 {
                self.pick_site_spot(n);
            }
            // Evening, or the farm calls: `decide` gives up the site.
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

    /// At the town hall: hand in the harvest and, in the evening, eat.
    fn hall_business(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        self.food += n.carry as u32;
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

    /// Plans a walk to a hub's door. Uses the hub's own field, or failing that
    /// (the villager is outside the hub's window) the field of the hub it stands at.
    pub(super) fn route_hub(&mut self, n: &mut Npc, hub: u16) -> bool {
        let Some(Some(b)) = self.buildings.get(hub as usize) else { return false };
        let door = b.door_px();
        let seed = hash2(n.id, self.clock.tick as u32, 5);
        // Everyone ends on a slightly different pixel, so doorsteps do not wear to a point.
        let end = (door.0 + (seed & 3) as f32 - 1.5, door.1 + ((seed >> 2) & 3) as f32 - 1.5);
        let mut ok = match self.fields.get(hub as usize) {
            Some(Some(f)) => self.nav.route(f, (n.x, n.y), end, false, seed, &mut n.path),
            _ => false,
        };
        if !ok
            && n.at != NONE
            && n.at != hub
            && let Some(Some(f)) = self.fields.get(n.at as usize)
        {
            ok = self.nav.route(f, door, end, true, seed, &mut n.path);
        }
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
        let Some(Some(f)) = self.fields.get(n.at as usize) else { return false };
        let door = home.door_px();
        let seed = hash2(n.id, self.clock.tick as u32, 6);
        if self.nav.route(f, door, door, true, seed, &mut n.path) {
            n.dest = n.home;
            n.at = NONE;
            n.next = 0;
            true
        } else {
            false
        }
    }

    /// Advances along the path, wearing the ground. Returns true on arrival.
    fn walk(&mut self, n: &mut Npc) -> bool {
        let Some(&(tx, ty)) = n.path.get(n.next) else { return true };
        let (dx, dy) = (tx - n.x, ty - n.y);
        let d = (dx * dx + dy * dy).sqrt();
        let (nx, ny) = if d <= NPC_SPEED {
            n.next += 1;
            (tx, ty)
        } else {
            (n.x + dx / d * NPC_SPEED, n.y + dy / d * NPC_SPEED)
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

    fn start_work(&mut self, n: &mut Npc) {
        n.state = State::Work;
        n.work = 0;
        self.pick_field_spot(n);
    }

    /// One tick of farm work.
    fn work(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day || n.carry >= CARRY_MAX || !self.has_work(n.job) {
            // Out in the field, not at any hub.
            n.at = NONE;
            n.state = State::Wait;
            n.timer = 0;
            self.decide(n, phase, day);
            return;
        }
        if self.drift(n, 0.4) && n.work.is_multiple_of(40) {
            self.pick_field_spot(n);
        }
        n.work += 1;
        let Some(b) = self.buildings[n.job as usize].as_mut() else { return };
        let (cx, cy) = (b.pose.x, b.pose.y);
        let Some(farm) = b.farm.as_mut() else { return };
        let harvesting = farm.mode == FarmMode::Harvest;
        let every = if harvesting { HARVEST_TICKS } else { SOW_TICKS };
        if n.work.is_multiple_of(every) && farm.work(cx, cy, &mut self.world) && harvesting {
            n.reaped += 1;
            if n.reaped >= HARVEST_PX_PER_FOOD {
                n.reaped = 0;
                n.carry += 1;
            }
        }
    }

    /// Moves straight toward the drift target without wearing the ground.
    /// Returns true once there (or if the way is blocked).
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
    fn open_px(&self, x: f32, y: f32) -> bool {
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

    /// Somewhere near the edge of the field, where the work is.
    fn pick_field_spot(&mut self, n: &mut Npc) {
        let Some(Some(b)) = self.buildings.get(n.job as usize) else { return };
        let (cx, cy) = (b.pose.x, b.pose.y);
        let front = b.farm.as_ref().map_or(10.0, |f| f.front);
        let (ux, uy) = self.unit();
        let r = (front + self.rng.range(-5.0, 3.0)).clamp(9.0, FIELD_RADIUS as f32);
        let (tx, ty) = (cx + ux * r, cy + uy * r);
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
