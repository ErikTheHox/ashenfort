//! Drain mills: a windmill by the river pumps a marsh dry. Its crew first
//! throws up a dike all round the marsh and digs the ditches out through it
//! (never across a road); then the marsh dries, the far edge first and the
//! mill's own ground last, into polder - the richest farmland, for farms
//! alone - while the crew fells the trees standing on it. The mill stays a
//! drain mill for good.

use super::building::Kind;
use super::*;

/// A drain mill's work.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Drain {
    /// The marsh still to dry, nearest the mill first: dried from the end.
    pub left: Vec<u32>,
    /// How much marsh there was.
    pub total: u32,
    /// The dike round the marsh, in order round it; the ditches, nearest the
    /// mill first; the trees standing on the marsh, once it is drying. Each
    /// with how far the crew has got through it (everything before is done).
    pub dike: Vec<u32>,
    pub diked: usize,
    pub ditch: Vec<u32>,
    pub dug: usize,
    pub trees: Vec<u32>,
    pub felled: usize,
    /// Pixels a crew member is on the way to or working, and since when;
    /// and pixels no one could get to, given up.
    pub claimed: Vec<(u32, u64)>,
    pub given_up: Vec<u32>,
    /// The tick the drying began: once the dike and the ditches are done.
    pub from: Option<u64>,
    /// The ticks the dike and the ditches were begun, to tell how fast
    /// each goes.
    #[serde(default)]
    pub begun: u64,
    #[serde(default)]
    pub ditches_begun: Option<u64>,
}

/// What a crew member does at a pixel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dig {
    Dike,
    Ditch,
    Fell,
}

impl Drain {
    /// How far along the drying is, 0 to 1.
    pub fn done(&self) -> f32 {
        if self.total == 0 { 1.0 } else { 1.0 - self.left.len() as f32 / self.total as f32 }
    }

    /// Ticks the drying takes: a year for DRAIN_NORMAL pixels of marsh, never
    /// less than a season.
    pub fn takes(&self) -> u64 {
        (YEAR_TICKS as u64 * self.total as u64 / DRAIN_NORMAL).max(YEAR_TICKS as u64 / 4)
    }

    /// About how many days the step under way still takes: the dike, the
    /// ditches (each at the pace the crew has kept at it so far - at first a
    /// pixel per EARTH_TICKS of work - twice that with the walking - over
    /// half the day, for every one of them), or the drying.
    pub fn days_to_next(&self, now: u64, workers: u8, size: usize) -> u64 {
        let day = DAY_TICKS as u64;
        if let Some(from) = self.from {
            return self.takes().saturating_sub(now.saturating_sub(from)).div_ceil(day);
        }
        let ditching = self.diked >= self.dike.len() && self.ditches_begun.is_some();
        let (done, left, begun) = match self.ditches_begun {
            Some(t) if ditching => (self.dug, self.ditch.len().saturating_sub(self.dug), t),
            _ => (self.diked, self.dike.len().saturating_sub(self.diked), self.begun),
        };
        // The ditches are dug nearest the mill first: the crew's walk out
        // grows, so the pace so far is slowed by how much farther out what
        // is left lies than what is dug (a walk and the digging, half each).
        let far = if ditching && self.dug > 0 && self.dug < self.ditch.len() {
            let at = |p: u32| ((p as usize % size) as f32, (p as usize / size) as f32);
            let o = at(self.ditch[0]);
            let mean = |ps: &[u32]| ps.iter().map(|&p| { let q = at(p); (q.0 - o.0).hypot(q.1 - o.1) }).sum::<f32>() / ps.len() as f32;
            let (dug, to_dig) = (mean(&self.ditch[..self.dug]), mean(&self.ditch[self.dug..]));
            if dug > 1.0 { (0.5 + 0.5 * to_dig / dug).clamp(1.0, 3.0) as f64 } else { 1.0 }
        } else {
            1.0
        };
        let (done, left) = (done as u64, left as u64);
        let gone = now.saturating_sub(begun);
        // (Measured once there is half a day's work and a few dozen pixels.)
        let per_day = if gone >= day / 2 && done >= 30 {
            done as f64 * day as f64 / gone as f64
        } else {
            workers.max(1) as f64 * (day / 2) as f64 / EARTH_TICKS as f64 / 2.0
        };
        (left as f64 * far / per_day.max(0.01)).ceil() as u64
    }

    /// Are the dike and the ditches done, so the drying can begin?
    pub fn earthworks_done(&self) -> bool {
        self.diked >= self.dike.len() && self.dug >= self.ditch.len()
    }

    /// Is there work left for the crew?
    pub fn work_left(&self) -> bool {
        !self.earthworks_done() || (self.from.is_some() && self.felled < self.trees.len())
    }

    /// The next pixel for a crew member: the dike first, then the ditches,
    /// then (while the marsh dries) the trees on it - the first not done and
    /// not taken by another, a claim lapsing after DIG_CLAIM ticks.
    pub fn claim(&mut self, world: &World, tick: u64) -> Option<(u32, Dig)> {
        self.claimed.retain(|&(_, t)| tick < t + DIG_CLAIM);
        let given_up = &self.given_up;
        let skip = |p: u32| world.cover[p as usize] >= C_BUILDING || is_road(world.ground[p as usize], world.wear[p as usize]) || given_up.contains(&p);
        // (Done, or no longer to be done: built on, or a road now.)
        let dike_done = |p: u32| world.ground[p as usize] == G_DIKE || is_water(world.ground[p as usize]) || skip(p);
        let ditch_done = |p: u32| world.ground[p as usize] == G_DITCH || is_water(world.ground[p as usize]) || skip(p);
        let tree_done = |p: u32| world.canopy[p as usize] == 0;
        while self.diked < self.dike.len() && dike_done(self.dike[self.diked]) {
            self.diked += 1;
        }
        while self.dug < self.ditch.len() && ditch_done(self.ditch[self.dug]) {
            self.dug += 1;
        }
        while self.felled < self.trees.len() && tree_done(self.trees[self.felled]) {
            self.felled += 1;
        }
        let taken = |p: u32, claimed: &[(u32, u64)]| claimed.iter().any(|&(c, _)| c == p);
        let pick = if self.diked < self.dike.len() {
            self.dike[self.diked..].iter().copied().find(|&p| !dike_done(p) && !taken(p, &self.claimed)).map(|p| (p, Dig::Dike))
        } else if self.dug < self.ditch.len() {
            self.ditch[self.dug..].iter().copied().find(|&p| !ditch_done(p) && !taken(p, &self.claimed)).map(|p| (p, Dig::Ditch))
        } else if self.from.is_some() {
            self.trees[self.felled..].iter().copied().find(|&p| !tree_done(p) && !taken(p, &self.claimed)).map(|p| (p, Dig::Fell))
        } else {
            None
        };
        if let Some((p, _)) = pick {
            self.claimed.push((p, tick));
        }
        pick
    }
}

impl Game {
    /// Every built drain mill: its work planned the first time; once its
    /// crew has thrown up the dike and dug the ditches, the marsh dries as
    /// time goes, the farthest first, into polder. The mill stays a drain
    /// mill for good, keeping it dry.
    pub(super) fn drain_marshes(&mut self) {
        let tick = self.clock.tick;
        for i in 0..self.buildings.len() {
            let Some(pose) = self.buildings[i].as_ref().filter(|b| b.built && b.kind() == Kind::DrainMill).map(|b| b.pose) else { continue };
            if self.buildings[i].as_ref().is_some_and(|b| b.drain.is_none()) {
                let plan = self.plan_drain(&pose);
                if let Some(b) = self.buildings[i].as_mut() {
                    b.drain = Some(Box::new(plan));
                }
            }
            let Some(mut d) = self.buildings[i].as_mut().and_then(|b| b.drain.take()) else { continue };
            if d.ditches_begun.is_none() && d.diked >= d.dike.len() {
                d.ditches_begun = Some(tick);
            }
            if d.from.is_none() && d.earthworks_done() {
                // The drying begins, and the trees on the marsh are to come down.
                d.from = Some(tick);
                d.trees = d.left.iter().copied().filter(|&p| p % 3 == 0 && self.world.canopy[p as usize] != 0).collect();
            }
            if let Some(from) = d.from
                && !d.left.is_empty()
            {
                let f = (tick.saturating_sub(from) as f32 / d.takes() as f32).min(1.0);
                let keep = (d.total as f32 * (1.0 - f)).ceil() as usize;
                while d.left.len() > keep {
                    let p = d.left.pop().unwrap() as usize;
                    if self.world.ground[p] == G_MARSH {
                        self.world.ground[p] = G_POLDER;
                        self.world.touch(p % self.world.size, p / self.world.size);
                    }
                }
                if d.left.is_empty() {
                    self.drained += 1;
                }
            }
            if let Some(b) = self.buildings[i].as_mut() {
                b.drain = Some(d);
            }
        }
    }

    /// What a drain mill at `pose` has to do: the marsh joined to it within
    /// DRAIN_REACH, and DRAIN_DITCHES ditches out to the far edges of it,
    /// each winding a little, with one more down to the river.
    fn plan_drain(&self, pose: &super::building::Pose) -> Drain {
        let w = &self.world;
        let (mx, my) = (pose.x, pose.y);
        let dist = |p: usize| ((p % w.size) as f32 + 0.5 - mx).hypot((p / w.size) as f32 + 0.5 - my);
        // The marsh joined to the mill's ground: from what lies within 40 px.
        let mut seen = std::collections::HashSet::new();
        let mut stack: Vec<usize> = Vec::new();
        for dy in -40..=40 {
            for dx in -40..=40 {
                let (x, y) = (mx as i32 + dx, my as i32 + dy);
                if dx * dx + dy * dy <= 1600 && w.inside(x, y) {
                    let p = w.idx(x as usize, y as usize);
                    if w.ground[p] == G_MARSH && seen.insert(p) {
                        stack.push(p);
                    }
                }
            }
        }
        // (Across a road over the marsh too: it is a causeway, and the marsh
        // either side drains alike.)
        let mut marsh = Vec::new();
        while let Some(p) = stack.pop() {
            if w.ground[p] == G_MARSH {
                marsh.push(p);
            }
            let (x, y) = ((p % w.size) as i32, (p / w.size) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if w.inside(nx, ny) {
                    let q = w.idx(nx as usize, ny as usize);
                    if (w.ground[q] == G_MARSH || w.ground[q] == G_ROAD) && !seen.contains(&q) && dist(q) <= DRAIN_REACH {
                        seen.insert(q);
                        stack.push(q);
                    }
                }
            }
        }
        marsh.sort_by(|&a, &b| dist(a).total_cmp(&dist(b)));
        // The ditches: to the farthest marsh in each of DRAIN_DITCHES ways,
        // spread over the way the marsh lies from the mill (measured from
        // the way to its middle, so a marsh on one side gets them all).
        let ang = |p: usize| ((p / w.size) as f32 + 0.5 - my).atan2((p % w.size) as f32 + 0.5 - mx);
        let (sx, sy) = marsh.iter().fold((0.0f32, 0.0f32), |(sx, sy), &p| (sx + ang(p).cos(), sy + ang(p).sin()));
        let mid = sy.atan2(sx);
        let off = |p: usize| (ang(p) - mid + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let (lo, hi) = marsh.iter().filter(|&&p| dist(p) > 24.0).fold((0.0f32, 0.0f32), |(lo, hi), &p| (lo.min(off(p)), hi.max(off(p))));
        let mut ends: Vec<Option<usize>> = vec![None; DRAIN_DITCHES];
        for &p in &marsh {
            let k = (((off(p) - lo) / (hi - lo).max(1e-3) * DRAIN_DITCHES as f32) as usize).min(DRAIN_DITCHES - 1);
            ends[k] = Some(p);
        }
        let mut ditch = std::collections::BTreeSet::new();
        let dig = |a: (f32, f32), b: (f32, f32), wind: f32, ditch: &mut std::collections::BTreeSet<usize>| {
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            let (nx, ny) = (-(b.1 - a.1) / len.max(1.0), (b.0 - a.0) / len.max(1.0));
            for s in 0..=(len as usize) {
                let t = s as f32 / len.max(1.0);
                let sway = (t * std::f32::consts::TAU * 1.5 + wind).sin() * (t * std::f32::consts::PI).sin() * 4.0;
                let (x, y) = (a.0 + (b.0 - a.0) * t + nx * sway, a.1 + (b.1 - a.1) * t + ny * sway);
                // Two pixels wide.
                for (ox, oy) in [(0.0, 0.0), (nx.signum(), 0.0), (0.0, ny.signum())] {
                    let (x, y) = (x + ox, y + oy);
                    if w.inside(x as i32, y as i32) {
                        let p = w.idx(x as usize, y as usize);
                        // (Never across a road.)
                        if w.cover[p] < C_BUILDING && !is_water(w.ground[p]) && !is_road(w.ground[p], w.wear[p]) {
                            ditch.insert(p);
                        }
                    }
                }
            }
        };
        for (k, end) in ends.iter().enumerate() {
            if let Some(p) = end.filter(|&p| dist(p) > 24.0) {
                let to = ((p % w.size) as f32 + 0.5, (p / w.size) as f32 + 0.5);
                dig((mx, my), to, k as f32 * 1.7, &mut ditch);
            }
        }
        // And from the mill down to the nearest open water.
        let r = 40i32;
        let water = (-r..=r)
            .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| w.inside(mx as i32 + dx, my as i32 + dy) && is_water(w.ground[w.idx((mx as i32 + dx) as usize, (my as i32 + dy) as usize)]))
            .min_by_key(|&(dx, dy)| dx * dx + dy * dy);
        if let Some((dx, dy)) = water {
            dig((mx, my), (mx + dx as f32, my + dy as f32), 0.0, &mut ditch);
        }
        let mut ditch: Vec<u32> = ditch.into_iter().map(|p| p as u32).collect();
        ditch.sort_by(|&a, &b| dist(a as usize).total_cmp(&dist(b as usize)));
        // The dike: every pixel just outside the marsh to be dried (marsh
        // beyond the mill's reach included), not water, a road, a building
        // or a ditch - in order round the marsh's middle, so the crew works
        // its way along it.
        let inside: std::collections::HashSet<usize> = marsh.iter().copied().collect();
        let ditched: std::collections::HashSet<u32> = ditch.iter().copied().collect();
        let mut dike = std::collections::BTreeSet::new();
        for &p in &marsh {
            let (x, y) = ((p % w.size) as i32, (p / w.size) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if w.inside(nx, ny) {
                    let q = w.idx(nx as usize, ny as usize);
                    if !inside.contains(&q) && !is_water(w.ground[q]) && passable(w.ground[q]) && w.cover[q] < C_BUILDING && !is_road(w.ground[q], w.wear[q]) && !ditched.contains(&(q as u32)) {
                        dike.insert(q);
                    }
                }
            }
        }
        let n = marsh.len().max(1) as f32;
        let (cx, cy) = marsh.iter().fold((0.0f32, 0.0f32), |(sx, sy), &p| (sx + (p % w.size) as f32 / n, sy + (p / w.size) as f32 / n));
        let mut dike: Vec<u32> = dike.into_iter().map(|p| p as u32).collect();
        dike.sort_by(|&a, &b| {
            let ang = |p: u32| ((p as usize / w.size) as f32 - cy).atan2((p as usize % w.size) as f32 - cx);
            ang(a).total_cmp(&ang(b))
        });
        let total = marsh.len() as u32;
        Drain { left: marsh.into_iter().map(|p| p as u32).collect(), total, dike, diked: 0, ditch, dug: 0, trees: Vec::new(), felled: 0, claimed: Vec::new(), given_up: Vec::new(), from: None, begun: self.clock.tick, ditches_begun: None }
    }
}
