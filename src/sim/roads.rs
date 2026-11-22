//! Stone roads. Each day the town sets aside up to `Game::road_budget`
//! stone (the town plan's ROADS slider); free hands with nothing to build
//! take it from a store and pave the busiest worn paths with it, nearest
//! first, PAVE_PX pixels a stone. A stone road (`G_PAVED`) is walked at
//! PAVED_PACE and never wears away; a building may still go up on it.

use super::npc::{Cargo, Npc, Phase, State};
use super::Game;
use crate::config::*;
use crate::world::*;

impl Game {
    /// Stone still to be spent on roads today.
    pub(super) fn pave_left(&self) -> u32 {
        (self.road_budget as u32).saturating_sub(self.paved_today)
    }

    /// Is there road stone left today and stone in store, and was a busy
    /// path to pave found the last time one was looked for (a failed look
    /// is not tried again for PAVE_RETRY ticks)?
    pub(super) fn paving_wanted(&self) -> bool {
        self.pave_left() > 0 && self.stone > 0 && self.clock.tick >= self.pave_miss + PAVE_RETRY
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
    /// its whole worn width (WEAR_DIRT).
    fn pave_next(&self, x: i32, y: i32) -> Option<(f32, f32)> {
        let mut best: Option<((u8, i32), (i32, i32))> = None;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let (px, py) = (x + dx, y + dy);
                if !self.pave_ok(px, py, WEAR_DIRT) {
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
    /// day is over. Stone left over goes back to a store.
    pub(super) fn pave(&mut self, n: &mut Npc, phase: Phase, day: u32) {
        if phase != Phase::Day || n.carry == 0 || n.cargo != Cargo::Stone {
            return self.rethink(n, phase, day);
        }
        if !self.drift(n, 0.8) {
            return;
        }
        if n.timer > 0 {
            n.timer -= 1;
            return;
        }
        let (x, y) = (n.tx as i32, n.ty as i32);
        if self.pave_ok(x, y, WEAR_DIRT) {
            let i = self.world.idx(x as usize, y as usize);
            self.world.ground[i] = G_PAVED;
            self.world.touch(x as usize, y as usize);
            n.reaped += 1;
            if n.reaped >= PAVE_PX {
                n.reaped = 0;
                n.carry -= 1;
                if n.carry == 0 {
                    return self.rethink(n, phase, day);
                }
            }
        }
        match self.pave_next(x, y) {
            Some(spot) => {
                (n.tx, n.ty) = spot;
                n.timer = PAVE_TICKS;
            }
            None => self.rethink(n, phase, day),
        }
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
        (n.cargo, n.carry, n.reaped) = (Cargo::Stone, load as u8, 0);
        n.state = State::ToPave;
        n.reason = super::explain::Reason::Pave;
        true
    }
}
