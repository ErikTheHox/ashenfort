//! The fog of war (the owner, 2026-12-04; fog-plan.md): what the player sees.
//! Nothing in the game goes by it - the soldiers and the dead see as they
//! did - so it is kept outside the tick, by whoever draws the game
//! (`look_out`): with nobody looking there is no fog. What has been explored
//! is the game's own (`explore`): only there is anything built.

use super::building::Kind;
use super::dead::Skeleton;
use super::lair::Lair;
use super::Game;
use crate::config::*;

#[derive(Default)]
pub struct Sight {
    /// The map in squares of SIGHT_CELL, so many a side: how well each is
    /// seen, 0 to 255; and as it is drawn, coming and going softly.
    pub n: usize,
    seen: Vec<u8>,
    pub shown: Vec<u8>,
    /// The land explored, as it is drawn: what is not is black.
    pub lit: Vec<u8>,
    /// When it was last worked out, and last drawn.
    made: u64,
    drawn: u64,
    /// The town hall then: marked out, it sees at once.
    hall: Option<u16>,
    /// The middle of each body of the main army.
    pub army: Vec<(f32, f32)>,
}

impl Game {
    /// Keeps what the player sees up to date: to be called before drawing.
    pub fn look_out(&mut self) {
        let tick = self.clock.tick;
        if self.debug.no_fog != self.sight.seen.is_empty() || self.sight.n == 0 || self.sight.hall != self.hall || tick.abs_diff(self.sight.made) >= SIGHT_TICKS {
            self.sight.army = self.army_bodies();
            self.sight.n = self.world.size.div_ceil(SIGHT_CELL);
            (self.sight.made, self.sight.hall) = (tick, self.hall);
            self.sight.seen = if self.debug.no_fog { Vec::new() } else { self.seen_now() };
            for k in 0..self.lairs.len() {
                self.lairs[k].found |= !self.debug.no_fog && !self.lairs[k].band && self.lairs[k].asleep.iter().any(|s| self.sees(s.x, s.y));
            }
        }
        // (Till the town hall is marked out the land is clear, to find it a place.)
        let clear = self.hall.is_none();
        let step = (tick.abs_diff(self.sight.drawn) * SIGHT_FADE).min(255) as u8;
        let s = &mut self.sight;
        s.drawn = tick;
        if s.shown.len() != s.seen.len() {
            s.shown = if clear { vec![255; s.seen.len()] } else { s.seen.clone() };
        }
        for (shown, &seen) in s.shown.iter_mut().zip(&s.seen) {
            let to = if clear { 255 } else { seen };
            *shown = to.clamp(shown.saturating_sub(step), shown.saturating_add(step));
        }
        if s.lit.len() != self.explored.len() {
            s.lit = self.explored.clone();
        }
        for (lit, &to) in s.lit.iter_mut().zip(&self.explored) {
            *lit = to.min(lit.saturating_add(step));
        }
    }

    /// Adds what the town's own see to the land explored.
    pub(super) fn explore(&mut self) {
        let seen = self.seen_now();
        self.explored.iter_mut().zip(seen).for_each(|(e, v)| *e = (*e).max(v));
    }

    /// Has (x, y) been explored?
    pub fn known(&self, x: f32, y: f32) -> bool {
        let n = self.world.size.div_ceil(SIGHT_CELL);
        let cell = |v: f32| (v.max(0.0) as usize / SIGHT_CELL).min(n - 1);
        self.debug.no_fog || self.explored.get(cell(y) * n + cell(x)).is_none_or(|&v| v >= 128)
    }

    /// Does the player see (x, y)?
    pub fn sees(&self, x: f32, y: f32) -> bool {
        let s = &self.sight;
        let cell = |v: f32| (v.max(0.0) as usize / SIGHT_CELL).min(s.n.saturating_sub(1));
        s.seen.get(cell(y) * s.n + cell(x)).is_none_or(|&v| v >= 128)
    }

    /// The dead the player sees.
    pub fn dead_seen(&self) -> impl Iterator<Item = &Skeleton> {
        self.skeletons.iter().filter(|s| self.sees(s.x, s.y))
    }

    /// The lairs the player knows of: once seen, for good.
    pub fn lairs_known(&self) -> impl Iterator<Item = &Lair> {
        self.lairs.iter().filter(|l| !l.band && (l.found || self.sight.seen.is_empty()))
    }

    fn army_bodies(&self) -> Vec<(f32, f32)> {
        if self.musters.is_empty() {
            return Vec::new();
        }
        let at: std::collections::HashMap<u32, (f32, f32)> = self.skeletons.iter().map(|s| (s.id, (s.x, s.y))).collect();
        let middle = |m: &super::dead::Muster| {
            let all: Vec<_> = m.slots.iter().filter_map(|s| at.get(&s.0)).collect();
            let n = all.len() as f32;
            (n > 0.0).then(|| (all.iter().map(|p| p.0).sum::<f32>() / n, all.iter().map(|p| p.1).sum::<f32>() / n))
        };
        self.musters.iter().filter_map(middle).collect()
    }

    /// How well each square is seen - not by newcomers and guests on the
    /// roads: they would open the map by themselves, and light the dark
    /// round them on the way in (the owner, 2026-12-06: none till they reach
    /// the town hall).
    fn seen_now(&self) -> Vec<u8> {
        let n = self.world.size.div_ceil(SIGHT_CELL);
        // Who looks out from each square, by how far they see.
        let mut from = [vec![false; n * n], vec![false; n * n], vec![false; n * n]];
        let mut look = |far: usize, x: f32, y: f32| {
            let (cx, cy) = (x.max(0.0) as usize / SIGHT_CELL, y.max(0.0) as usize / SIGHT_CELL);
            from[far][cy.min(n - 1) * n + cx.min(n - 1)] = true;
        };
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built || self.hall == Some(i as u16)) else { continue };
            match b.kind() {
                Kind::TownHall | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar => look(2, b.pose.x, b.pose.y),
                // (Nobody there to look.)
                Kind::Moat | Kind::Stakes | Kind::PowderMine | Kind::Bridge | Kind::Stack => {}
                _ => look(0, b.pose.x, b.pose.y),
            }
        }
        self.npcs.iter().filter(|p| p.visible() && !p.newcomer()).for_each(|p| look(0, p.x, p.y));
        self.soldiers.iter().filter(|p| p.visible()).for_each(|p| look(1, p.x, p.y));
        let mut seen = vec![0u8; n * n];
        for (from, far) in from.iter().zip(SIGHT) {
            let r = ((far + SIGHT_EDGE / 2.0) / SIGHT_CELL as f32).ceil() as i32;
            let side = (2 * r + 1) as usize;
            let round: Vec<u8> = (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| ((dx * dx + dy * dy) as f32).sqrt() * SIGHT_CELL as f32))
                .map(|d| (((far - d) / SIGHT_EDGE + 0.5).clamp(0.0, 1.0) * 255.0) as u8)
                .collect();
            for k in (0..n * n).filter(|&k| from[k]) {
                let (cx, cy) = ((k % n) as i32, (k / n) as i32);
                let (x0, x1) = ((cx - r).max(0), (cx + r).min(n as i32 - 1));
                for y in (cy - r).max(0)..=(cy + r).min(n as i32 - 1) {
                    let row = &round[(y - cy + r) as usize * side + (x0 - cx + r) as usize..];
                    let out = &mut seen[y as usize * n + x0 as usize..=y as usize * n + x1 as usize];
                    out.iter_mut().zip(row).for_each(|(o, &v)| *o = (*o).max(v));
                }
            }
        }
        seen
    }
}
