//! Drain mills: a windmill by the river pumps a marsh dry. Its ditches are
//! dug out through the marsh first; then the marsh dries, the far edge
//! first and the mill's own ground last, and stays dry for good. Done, the
//! mill grinds like any windmill.

use super::building::Kind;
use super::*;

/// A drain mill's work.
pub struct Drain {
    /// The marsh still to dry, nearest the mill first: dried from the end.
    pub left: Vec<u32>,
    /// How much marsh there was.
    pub total: u32,
    /// The ditches' pixels, nearest the mill first, and how many are dug.
    pub ditch: Vec<u32>,
    pub dug: usize,
    /// The tick the work began.
    pub from: u64,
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
}

impl Game {
    /// Every built drain mill: its work planned the first time, then its
    /// ditches dug out from the mill, then the marsh dried as time goes.
    pub(super) fn drain_marshes(&mut self) {
        let tick = self.clock.tick;
        for i in 0..self.buildings.len() {
            let Some(pose) = self.buildings[i].as_ref().filter(|b| b.built && b.kind() == Kind::DrainMill).map(|b| b.pose) else { continue };
            if self.buildings[i].as_ref().is_some_and(|b| b.drain.is_none()) {
                let plan = self.plan_drain(&pose, tick);
                if let Some(b) = self.buildings[i].as_mut() {
                    b.drain = Some(Box::new(plan));
                }
            }
            let Some(mut d) = self.buildings[i].as_mut().and_then(|b| b.drain.take()) else { continue };
            let gone = tick.saturating_sub(d.from);
            // The ditches, out from the mill.
            let to = (d.ditch.len() as u64 * gone.min(DITCH_TICKS) / DITCH_TICKS) as usize;
            for &p in &d.ditch[d.dug..to] {
                let g = &mut self.world.ground[p as usize];
                if !is_water(*g) {
                    *g = G_DITCH;
                }
            }
            d.dug = to;
            // Then the marsh, the farthest first.
            if gone > DITCH_TICKS {
                let f = ((gone - DITCH_TICKS) as f32 / d.takes() as f32).min(1.0);
                let keep = (d.total as f32 * (1.0 - f)).ceil() as usize;
                while d.left.len() > keep {
                    let p = d.left.pop().unwrap() as usize;
                    if self.world.ground[p] == G_MARSH {
                        self.world.ground[p] = G_GRASS;
                    }
                }
            }
            let finished = gone > DITCH_TICKS && d.left.is_empty();
            if let Some(b) = self.buildings[i].as_mut() {
                if finished {
                    // A windmill now - its sails, not a wheel, though it stands by the water.
                    b.pose.kind = Kind::Mill;
                    b.water = WATER_SEARCH;
                    self.drained += 1;
                } else {
                    b.drain = Some(d);
                }
            }
        }
    }

    /// What a drain mill at `pose` has to do: the marsh joined to it within
    /// DRAIN_REACH, and DRAIN_DITCHES ditches out to the far edges of it,
    /// each winding a little, with one more down to the river.
    fn plan_drain(&self, pose: &super::building::Pose, from: u64) -> Drain {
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
        let mut marsh = Vec::new();
        while let Some(p) = stack.pop() {
            marsh.push(p);
            let (x, y) = ((p % w.size) as i32, (p / w.size) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if w.inside(nx, ny) {
                    let q = w.idx(nx as usize, ny as usize);
                    if w.ground[q] == G_MARSH && !seen.contains(&q) && dist(q) <= DRAIN_REACH {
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
                        if w.cover[p] < C_BUILDING && !is_water(w.ground[p]) {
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
        let total = marsh.len() as u32;
        Drain { left: marsh.into_iter().map(|p| p as u32).collect(), total, ditch, dug: 0, from }
    }
}
