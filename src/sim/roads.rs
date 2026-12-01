//! Stone roads. Each day the town sets aside up to `Game::road_budget`
//! stone (its paving yards' sliders; none without one); free hands with nothing to build
//! take it from a store and pave the busiest worn paths with it, nearest
//! first, PAVE_PX pixels a stone. A stone road (`G_PAVED`) is walked at
//! PAVED_PACE and never wears away; a building may still go up on it.

use super::building::Kind;
use super::npc::{Cargo, Npc, Phase, State};
use super::Game;
use crate::config::*;
use crate::world::*;

impl Game {
    /// Stone a day for stone roads: what the paving yards built set aside,
    /// each its own (`Building::road_stone`) - none with no yard (the
    /// owner, 2026-11-27: the town plan's ROADS slider till then).
    pub fn road_budget(&self) -> u32 {
        self.built_of(Kind::PavingYard).map(|(_, b)| b.road_stone as u32).sum()
    }

    /// Today's road stone used so far, charged to each built paving yard:
    /// the town's fills their sliders in turn, the first built first (the
    /// owner, 2026-12-01: each yard up to its own slider). By index.
    pub fn paved_by_yard(&self) -> Vec<(u16, u32)> {
        let mut yards: Vec<(u16, u32)> = self.built_of(Kind::PavingYard).map(|(i, b)| (i, b.road_stone as u32)).collect();
        yards.sort_unstable();
        let mut left = self.paved_today;
        for y in &mut yards {
            y.1 = left.min(y.1);
            left -= y.1;
        }
        yards
    }

    /// Stone still to be spent on roads today.
    pub(super) fn pave_left(&self) -> u32 {
        self.road_budget().saturating_sub(self.paved_today)
    }

    /// Is there road stone left today and stone in store, and was a busy
    /// path to pave found the last time one was looked for (a failed look
    /// is not tried again for PAVE_RETRY ticks)?
    pub(super) fn paving_wanted(&self) -> bool {
        self.pave_left() > 0 && self.stone > 0 && self.clock.tick >= self.pave_miss + PAVE_RETRY
    }

    /// Off to pave, if the day's road stone is not all spent: a load taken
    /// here, at a store with stone, or else off to the nearest such store.
    /// False if neither.
    pub(super) fn go_pave(&mut self, n: &mut Npc, at_store: bool, from: (f32, f32)) -> bool {
        if !self.paving_wanted() {
            return false;
        }
        if self.start_paving(n, at_store) {
            return true;
        }
        if let Some(store) = self.stone_store(from)
            && store != n.at
            && self.route_hub(n, store)
        {
            n.state = State::ToStore;
            n.reason = super::explain::Reason::Pave;
            return true;
        }
        false
    }

    /// The nearest built store holding stone.
    pub(super) fn stone_store(&self, from: (f32, f32)) -> Option<u16> {
        let d = |b: &super::building::Building| (b.pose.x - from.0).powi(2) + (b.pose.y - from.1).powi(2);
        self.stores
            .iter()
            .filter_map(|&s| self.buildings[s as usize].as_ref().filter(|b| b.built && b.goods[Cargo::Stone as usize] > 0).map(|b| (s, d(b))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(s, _)| s)
    }

    /// May the pixel (x, y) be paved: a path (or an old road) worn to at
    /// least `wear`, in the open, on ground that bears building, not paved yet.
    pub(super) fn pave_ok(&self, x: i32, y: i32, wear: u8) -> bool {
        let w = &self.world;
        if !w.inside(x, y) {
            return false;
        }
        let i = w.idx(x as usize, y as usize);
        let g = w.ground[i];
        g != G_PAVED && (can_build(g) || g == G_ROAD) && w.cover[i] == C_NONE && w.canopy[i] == 0 && w.wear[i] >= wear
    }

    /// The nearest pixel to pave that can be reached from a hub: chunk by
    /// chunk outward, looking only into worn chunks.
    pub(super) fn find_pave(&self, from: (f32, f32), hub: u16) -> Option<(f32, f32)> {
        let field = self.fields.get(hub as usize)?.as_ref()?;
        let w = &self.world;
        let per_row = (w.size / CHUNK) as i32;
        let (cx, cy) = (from.0 as i32 / CHUNK as i32, from.1 as i32 / CHUNK as i32);
        let reach = (HUB_RADIUS * CELL / CHUNK) as i32;
        for ring in 0..=reach {
            let mut best: Option<(f32, (f32, f32))> = None;
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let (kx, ky) = (cx + dx, cy + dy);
                    if dx.abs().max(dy.abs()) != ring || kx < 0 || ky < 0 || kx >= per_row || ky >= per_row || !w.chunk_worn[(ky * per_row + kx) as usize] {
                        continue;
                    }
                    let (x0, y0) = (kx * CHUNK as i32, ky * CHUNK as i32);
                    for y in y0..y0 + CHUNK as i32 {
                        for x in x0..x0 + CHUNK as i32 {
                            if !self.pave_ok(x, y, PAVE_WEAR) {
                                continue;
                            }
                            let spot = (x as f32 + 0.5, y as f32 + 0.5);
                            let d = (spot.0 - from.0).powi(2) + (spot.1 - from.1).powi(2);
                            if best.is_none_or(|(best_d, _)| d < best_d) && field.reaches(spot.0, spot.1) {
                                best = Some((d, spot));
                            }
                        }
                    }
                }
            }
            if let Some((_, spot)) = best {
                return Some(spot);
            }
        }
        None
    }

    /// The next pixel to pave close by (x, y): the most worn within two
    /// pixels, the nearest of those - so a paver follows the road, out to
    /// its packed width (PAVE_EDGE).
    fn pave_next(&self, x: i32, y: i32) -> Option<(f32, f32)> {
        let mut best: Option<((u8, i32), (i32, i32))> = None;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let (px, py) = (x + dx, y + dy);
                if !self.pave_ok(px, py, PAVE_EDGE) {
                    continue;
                }
                let key = (self.world.wear[self.world.idx(px as usize, py as usize)], -(dx * dx + dy * dy));
                if best.is_none_or(|(k, _)| key > k) {
                    best = Some((key, (px, py)));
                }
            }
        }
        best.map(|(_, (px, py))| (px as f32 + 0.5, py as f32 + 0.5))
    }

    /// One tick of paving: a pixel every PAVE_TICKS, a stone used up every
    /// PAVE_PX pixels, on along the road until the stone is gone or the
    /// day is over. Stone left over goes back to a store - and back to the
    /// day's road stone, for the next paver (the owner, 2026-11-24: carried
    /// back, it still counted as spent, and a day's ten stone laid twenty
    /// pixels).
    pub(super) fn pave(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day || n.carry == 0 || n.cargo != Cargo::Stone {
            return self.stop_paving(n, phase, day);
        }
        if !self.drift(n, 0.8) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        let (x, y) = (n.tx as i32, n.ty as i32);
        if self.pave_ok(x, y, PAVE_EDGE) {
            // The pixel, and beside it any packed one with stone on two
            // sides or more: a road laid whole, not in strands with dirt
            // between (the owner, 2026-11-24).
            let mut lay = vec![(x, y)];
            self.lay_stone(x, y);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (px, py) = (x + dx, y + dy);
                if self.pave_ok(px, py, PAVE_EDGE) && self.paved_beside(px, py) >= 2 {
                    self.lay_stone(px, py);
                    lay.push((px, py));
                }
            }
            n.reaped += lay.len() as u32;
            while n.reaped >= PAVE_PX && n.carry > 0 {
                n.reaped -= PAVE_PX;
                n.carry -= 1;
            }
            if n.carry == 0 {
                n.reaped = 0;
                return self.rethink(n, phase, day);
            }
        }
        match self.pave_next(x, y) {
            Some(spot) => {
                (n.tx, n.ty) = spot;
                n.timer = PAVE_TICKS;
            }
            None => self.stop_paving(n, phase, day),
        }
    }

    /// A pixel of stone road laid.
    fn lay_stone(&mut self, x: i32, y: i32) {
        let i = self.world.idx(x as usize, y as usize);
        self.world.ground[i] = G_PAVED;
        self.world.touch(x as usize, y as usize);
    }

    /// How many of a pixel's four neighbours are stone road.
    fn paved_beside(&self, x: i32, y: i32) -> usize {
        let w = &self.world;
        [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|&&(dx, dy)| w.inside(x + dx, y + dy) && w.ground[w.idx((x + dx) as usize, (y + dy) as usize)] == G_PAVED).count()
    }

    /// Done paving: the stone still in hand counts no longer as the day's
    /// road stone spent.
    fn stop_paving(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if n.cargo == Cargo::Stone {
            self.paved_today = self.paved_today.saturating_sub(n.carry as u32);
        }
        self.rethink(n, phase, day)
    }

    /// A free hand at a store with stone, while today's road stone is not
    /// all spent: a load of it taken, and off to the nearest busy path in
    /// reach. False if there is none, or no stone to spare.
    pub(super) fn start_paving(&mut self, n: &mut Npc, at_store: bool) -> bool {
        let left = self.pave_left();
        if left == 0 || !at_store || !self.paving_wanted() {
            return false;
        }
        let Some(from) = self.buildings.get(n.at as usize).and_then(|b| b.as_ref()).filter(|b| b.goods[Cargo::Stone as usize] > 0).map(|b| (b.pose.x, b.pose.y)) else { return false };
        let Some(spot) = self.find_pave(from, n.at) else {
            self.pave_miss = self.clock.tick;
            return false;
        };
        let hub = n.at;
        let load = self.take(hub, Cargo::Stone, left.min(STONE_CARRY as u32));
        if load == 0 {
            return false;
        }
        if !self.route_spot(n, hub, spot) {
            // (Put back: nothing was carried anywhere.)
            self.put(hub, Cargo::Stone, load);
            return false;
        }
        self.tally(Cargo::Stone, 0, load);
        self.paved_today += load;
        n.take_load(Cargo::Stone, load as u8);
        n.reaped = 0;
        n.state = State::ToPave;
        n.reason = super::explain::Reason::Pave;
        true
    }
}
