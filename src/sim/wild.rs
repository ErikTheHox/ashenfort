//! The wild: trees that come back, the game that lives among them, and the
//! search for the nearest of either. Woodcutters, hunters and foragers have
//! no fixed reach - as the forest near the village thins they simply walk
//! further. Game is small game, counted per region, never single animals:
//! hunters take it, foragers gather mushrooms, berries and roots.

use super::building::{Building, Kind};
use super::nav::Field;
use super::sweep::Task;
use super::Game;
use crate::config::*;
use crate::rng::hash2;
use crate::time::{AUTUMN, WINTER};
use crate::world::*;

/// Sixteen directions around the compass.
const RAYS: [(f32, f32); 16] = [
    (1.0, 0.0),
    (0.924, 0.383),
    (0.707, 0.707),
    (0.383, 0.924),
    (0.0, 1.0),
    (-0.383, 0.924),
    (-0.707, 0.707),
    (-0.924, 0.383),
    (-1.0, 0.0),
    (-0.924, -0.383),
    (-0.707, -0.707),
    (-0.383, -0.924),
    (0.0, -1.0),
    (0.383, -0.924),
    (0.707, -0.707),
    (0.924, -0.383),
];

/// How far round a felled crown the canopy is tidied (`Game::tidy_canopy`).
const TIDY_REACH: i32 = 8;

impl Game {
    fn region_of(&self, x: f32, y: f32) -> usize {
        let per_row = self.world.size / GAME_REGION;
        let (rx, ry) = ((x as usize / GAME_REGION).min(per_row - 1), (y as usize / GAME_REGION).min(per_row - 1));
        ry * per_row + rx
    }

    /// Share of a region that is under trees, from an 8 x 8 sample.
    fn forest_share(&self, region: usize) -> f32 {
        let per_row = self.world.size / GAME_REGION;
        let (x0, y0) = ((region % per_row) * GAME_REGION, (region / per_row) * GAME_REGION);
        let step = GAME_REGION / 8;
        let mut trees = 0;
        for j in 0..8 {
            for i in 0..8 {
                trees += (self.world.canopy[self.world.idx(x0 + i * step + step / 2, y0 + j * step + step / 2)] != 0) as u32;
            }
        }
        trees as f32 / 64.0
    }

    /// Fills the forest with as much game, and as much to gather, as it can hold.
    pub(super) fn stock_wild(&mut self) {
        let regions = (self.world.size / GAME_REGION).pow(2);
        let shares: Vec<f32> = (0..regions).map(|r| self.forest_share(r)).collect();
        self.game = shares.iter().map(|s| s * GAME_MAX).collect();
        self.forage = shares.iter().map(|s| s * FORAGE_MAX).collect();
        self.shoals = (0..regions).map(|r| self.water_share(r) * FISH_MAX).collect();
    }

    /// How much of a region is open water, 0..=1.
    fn water_share(&self, region: usize) -> f32 {
        let per_row = self.world.size / GAME_REGION;
        let (x0, y0) = ((region % per_row) * GAME_REGION, (region / per_row) * GAME_REGION);
        let step = GAME_REGION / 8;
        let wet = (0..64).filter(|k| is_water(self.world.ground[self.world.idx(x0 + (k % 8) * step + step / 2, y0 + (k / 8) * step + step / 2)])).count();
        wet as f32 / 64.0
    }

    /// Calls `f(region)` for every region with a part within DOCK_REACH of (x, y).
    fn in_reach(&self, x: f32, y: f32, mut f: impl FnMut(usize)) {
        let per_row = (self.world.size / GAME_REGION) as i32;
        let g = GAME_REGION as i32;
        let span = (DOCK_REACH / GAME_REGION as f32).ceil() as i32;
        let (cx, cy) = (x as i32 / g, y as i32 / g);
        for ry in (cy - span).max(0)..=(cy + span).min(per_row - 1) {
            for rx in (cx - span).max(0)..=(cx + span).min(per_row - 1) {
                let (nx, ny) = (x.clamp((rx * g) as f32, ((rx + 1) * g) as f32), y.clamp((ry * g) as f32, ((ry + 1) * g) as f32));
                if (nx - x).powi(2) + (ny - y).powi(2) <= DOCK_REACH * DOCK_REACH {
                    f((ry * per_row + rx) as usize);
                }
            }
        }
    }

    /// Takes a fish from the water within reach of a pier's tip - from
    /// wherever there are most - and gives the middle of that water. None if
    /// those waters are fished out.
    pub(super) fn take_fish(&mut self, x: f32, y: f32) -> Option<(f32, f32)> {
        let mut best: Option<usize> = None;
        self.in_reach(x, y, |r| {
            if best.is_none_or(|b| self.shoals[r] > self.shoals[b]) {
                best = Some(r);
            }
        });
        let r = best.filter(|&r| self.shoals[r] >= 1.0)?;
        self.shoals[r] -= 1.0;
        let per_row = self.world.size / GAME_REGION;
        Some((((r % per_row) * GAME_REGION + GAME_REGION / 2) as f32, ((r / per_row) * GAME_REGION + GAME_REGION / 2) as f32))
    }

    /// The fish in the water within reach of a pier's tip.
    pub fn fish_near(&self, x: f32, y: f32) -> f32 {
        let mut all = 0.0;
        self.in_reach(x, y, |r| all += self.shoals[r]);
        all
    }

    /// The most fish the water within reach of a pier's tip can hold.
    pub fn fish_most_near(&self, x: f32, y: f32) -> f32 {
        let mut all = 0.0;
        self.in_reach(x, y, |r| all += self.water_share(r) * FISH_MAX);
        all
    }

    /// Daily: game breeds back toward what the forest can hold - and leaves
    /// where the forest has been cut down. Mushrooms, berries and roots come
    /// back too, twice as fast in autumn, the mushroom season; in winter
    /// there is nothing to gather.
    pub(super) fn renew_wild(&mut self, season: usize) {
        let regrowth = if season == AUTUMN { FORAGE_REGROWTH * 2.0 } else { FORAGE_REGROWTH };
        for r in 0..self.game.len() {
            let share = self.forest_share(r);
            self.game[r] = (self.game[r] + share * GAME_REGROWTH).min(share * GAME_MAX);
            let winter = season == WINTER;
            self.forage[r] = if winter { 0.0 } else { (self.forage[r] + share * regrowth).min(share * FORAGE_MAX) };
            if !winter {
                let most = self.water_share(r) * FISH_MAX;
                self.shoals[r] = (self.shoals[r] + most * FISH_REGROWTH).min(most);
            }
        }
    }

    /// Gathers what grows around a point: food, or nothing if it has been picked clean.
    pub(super) fn gather(&mut self, x: f32, y: f32) -> u8 {
        let r = self.region_of(x, y);
        if self.forage[r] < 1.0 {
            return 0;
        }
        self.forage[r] -= 1.0;
        FORAGE_FOOD
    }

    /// Where a hunter (`hunting`) or a forager at (x, y) goes next: the best
    /// of the regions around (most game, or most to gather), if any is worth
    /// the walk and still within reach of the hut. A hunter hunts only under
    /// trees, and never near a spot on its lodge's list (`trail`).
    pub(super) fn roam(&self, x: f32, y: f32, hut: u16, id: u32, hunting: bool) -> Option<(f32, f32)> {
        let lodge = self.buildings.get(hut as usize)?.as_ref()?;
        let home = (lodge.pose.x, lodge.pose.y);
        let area = woods_area(lodge);
        let field = self.fields.get(hut as usize).and_then(|f| f.as_ref());
        let per_row = (self.world.size / GAME_REGION) as i32;
        let (cx, cy) = (x as i32 / GAME_REGION as i32, y as i32 / GAME_REGION as i32);
        let reach = area.map_or((LODGE_RADIUS * CELL) as f32 - GAME_REGION as f32, |(_, r)| r);
        let tick = self.clock.tick as u32;
        let mut best: Option<(f32, (f32, f32))> = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (rx, ry) = (cx + dx, cy + dy);
                if rx < 0 || ry < 0 || rx >= per_row || ry >= per_row {
                    continue;
                }
                let r = (ry * per_row + rx) as usize;
                // Toward the most; a little chance in the choice, so two
                // of them do not shadow each other.
                let worth = if hunting { self.game[r].floor() } else { self.forage[r].floor() };
                let luck = (hash2(id, r as u32, tick) & 255) as f32 / 256.0;
                let spot = if hunting {
                    let Some(spot) = field.and_then(|f| self.spot_under_trees(rx as usize, ry as usize, f, &lodge.trail, area)) else { continue };
                    spot
                } else {
                    let h = hash2(r as u32, id, tick);
                    let spot = ((rx as usize * GAME_REGION + (h as usize & 127)) as f32, (ry as usize * GAME_REGION + ((h >> 8) as usize & 127)) as f32);
                    if !self.open_px(spot.0, spot.1) || !in_area(area, spot) {
                        continue;
                    }
                    spot
                };
                let near_home = (spot.0 - home.0).powi(2) + (spot.1 - home.1).powi(2) < reach * reach;
                if worth >= 1.0
                    && near_home
                    && best.is_none_or(|(most, _)| worth + luck > most)
                    && self.off_lairs(lodge, (x, y), &[spot])
                    && field.is_none_or(|f| self.safe_walk(lodge, f, spot))
                {
                    best = Some((worth + luck, spot));
                }
            }
        }
        best.map(|(_, spot)| spot)
    }

    /// Animals within about three regions of a point: what a hunter there can
    /// count on without long marches.
    pub fn game_around(&self, x: f32, y: f32) -> f32 {
        self.around(&self.game, x, y)
    }

    /// Mushrooms, berries and roots within about three regions of a point:
    /// what a forager there can count on.
    pub fn forage_around(&self, x: f32, y: f32) -> f32 {
        self.around(&self.forage, x, y)
    }

    /// The sum of a per-region count within about three regions of a point.
    fn around(&self, count: &[f32], x: f32, y: f32) -> f32 {
        let per_row = (self.world.size / GAME_REGION) as i32;
        let (cx, cy) = (x as i32 / GAME_REGION as i32, y as i32 / GAME_REGION as i32);
        let mut sum = 0.0;
        for ry in (cy - 3).max(0)..=(cy + 3).min(per_row - 1) {
            for rx in (cx - 3).max(0)..=(cx + 3).min(per_row - 1) {
                sum += count[(ry * per_row + rx) as usize];
            }
        }
        sum
    }

    /// Takes one animal from the forest around a point, if there is one.
    pub(super) fn take_game(&mut self, x: f32, y: f32) -> bool {
        let r = self.region_of(x, y);
        let found = self.game[r] >= 1.0;
        if found {
            self.game[r] -= 1.0;
        }
        found
    }

    /// The nearest stretch of forest with game in it (`hunting`), or with
    /// something to gather, that can be reached from the hut: a spot under
    /// the trees to walk to.
    pub(super) fn find_forage(&self, from: (f32, f32), hut: u16, hunting: bool) -> Option<(f32, f32)> {
        let field = self.fields.get(hut as usize)?.as_ref()?;
        let lodge = self.buildings.get(hut as usize)?.as_ref()?;
        // (A hunter keeps away from where its lodge has hunted lately.)
        let hunted: &[(u16, u16)] = if hunting { &lodge.trail } else { &[] };
        // (A hunter's or forager's own hut: only its woods. Free hands
        // gathering for a store go as far as the store's field reaches.)
        let area = woods_area(lodge);
        let per_row = (self.world.size / GAME_REGION) as i32;
        let (cx, cy) = (from.0 as i32 / GAME_REGION as i32, from.1 as i32 / GAME_REGION as i32);
        let reach = match area {
            Some((at, r)) => (((at.0 - from.0).hypot(at.1 - from.1) + r) / GAME_REGION as f32).ceil() as i32 + 1,
            None => (LODGE_RADIUS * CELL / GAME_REGION) as i32,
        };
        // Ring by ring outward; within a ring, the closest spot.
        for ring in 0..=reach {
            let mut best: Option<(f32, (f32, f32))> = None;
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let (rx, ry) = (cx + dx, cy + dy);
                    if dx.abs().max(dy.abs()) != ring || rx < 0 || ry < 0 || rx >= per_row || ry >= per_row {
                        continue;
                    }
                    let r = (ry * per_row + rx) as usize;
                    if (if hunting { self.game[r] } else { self.forage[r] }) < 1.0 {
                        continue;
                    }
                    let Some(spot) = self.spot_under_trees(rx as usize, ry as usize, field, hunted, area) else { continue };
                    let d = (spot.0 - from.0).powi(2) + (spot.1 - from.1).powi(2);
                    if best.is_none_or(|(best_d, _)| d < best_d) && self.safe_walk(lodge, field, spot) {
                        best = Some((d, spot));
                    }
                }
            }
            if let Some((_, spot)) = best {
                return Some(spot);
            }
        }
        None
    }

    /// Does the walk between a hut and a spot in the woods keep off the lairs
    /// of the dead (the owner, 2026-12-03)?
    fn safe_walk(&self, hut: &Building, field: &Field, spot: (f32, f32)) -> bool {
        let mut path = Vec::new();
        self.lairs.is_empty() || (self.nav.route(field, spot, hut.door_px(), false, 0, 0.0, &mut path) && self.off_lairs(hut, spot, &path))
    }

    /// A reachable point under trees somewhere in a region, none within
    /// HUNT_SPACING of a spot in `hunted`.
    fn spot_under_trees(&self, rx: usize, ry: usize, field: &Field, hunted: &[(u16, u16)], area: Option<((f32, f32), f32)>) -> Option<(f32, f32)> {
        let tick = self.clock.tick as u32;
        (0..8u32).find_map(|k| {
            let h = hash2(rx as u32 * 64 + k, ry as u32, tick);
            let (x, y) = (rx * GAME_REGION + (h as usize & 127), ry * GAME_REGION + ((h >> 8) as usize & 127));
            if !in_area(area, (x as f32, y as f32)) {
                return None;
            }
            let under_trees = self.world.canopy[self.world.idx(x, y)] != 0;
            let fresh = hunted.iter().all(|&(hx, hy)| (hx as f32 - x as f32).powi(2) + (hy as f32 - y as f32).powi(2) >= HUNT_SPACING * HUNT_SPACING);
            (under_trees && fresh && field.reaches(x as f32, y as f32)).then_some((x as f32 + 0.5, y as f32 + 0.5))
        })
    }

    /// The nearest standing tree that can be reached from the hut. Looks along
    /// sixteen directions, turned a little each time, and takes the closest
    /// hit, so the cutting spreads evenly around the hut.
    /// A forester (`any` false) spares thin crowns. Nobody fells a tree still
    /// growing (the owner, 2026-12-04), but to clear ground for something.
    pub(super) fn find_tree(&self, from: (f32, f32), hut: u16, any: bool) -> Option<(f32, f32)> {
        let field = self.fields.get(hut as usize)?.as_ref()?;
        let reach = (LODGE_RADIUS * CELL) as f32 - 8.0;
        // A small rotation without trigonometry: (1, t) normalised.
        let t = (hash2(from.0 as u32, from.1 as u32, self.clock.tick as u32) & 255) as f32 / 255.0 * 0.38 - 0.19;
        let (c, s) = (1.0 / (1.0 + t * t).sqrt(), t / (1.0 + t * t).sqrt());
        let mut best: Option<(f32, (f32, f32))> = None;
        for (rx, ry) in RAYS {
            let (ux, uy) = (rx * c - ry * s, rx * s + ry * c);
            let mut r = 6.0;
            while r < best.map_or(reach, |(best_r, _)| best_r) {
                let (x, y) = (from.0 + ux * r, from.1 + uy * r);
                if !self.world.inside(x as i32, y as i32) {
                    break;
                }
                // (The pixel's middle: where crowns meet, the axe is to land on
                // the tree looked at.)
                let spot = (x.floor() + 0.5, y.floor() + 0.5);
                if self.tree_at(x as i32, y as i32, any) && !self.world.growing_at(spot.0, spot.1) && field.reaches(x, y) {
                    best = Some((r, spot));
                    break;
                }
                r += 3.0;
            }
        }
        // A felled tree left lying is chopped up before another is felled -
        // one in the hut's own felling: within TRUNK_OWN of it, or no farther
        // than its nearest standing tree (and a little) - never another
        // hut's, far off.
        let near = best.map_or(reach, |(r, _)| (r + TRUNK_SLACK).max(TRUNK_OWN).min(reach));
        if let Some(t) = self.world.trunk_near(from.0, from.1, near).and_then(|c| self.world.tree(c)).filter(|t| field.reaches(t.cx(), t.cy())) {
            return Some((t.cx(), t.cy()));
        }
        best.map(|(_, spot)| spot)
    }

    /// The farm whose land (x, y) lies on, if it is short of room for a full
    /// field (`Sweep::wants_room`): the nearest barn within FIELD_RADIUS -
    /// nearest as the land's borders go (`land::bent`).
    pub(super) fn farm_wanting_room(&self, x: f32, y: f32) -> Option<u16> {
        let from = |b: &Building, (x, y): (f32, f32)| (b.pose.x - x).powi(2) + (b.pose.y - y).powi(2);
        let (at, d2) = (super::land::bent(x, y), |b: &Building| from(b, (x, y)));
        let (i, b) = self.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| b.kind() == Kind::Farm).map(|b| (i, b))).min_by(|a, b| from(a.1, at).total_cmp(&from(b.1, at)))?;
        (d2(b) < (FIELD_RADIUS * FIELD_RADIUS) as f32 && b.built && b.sweep.as_ref().is_some_and(|s| s.wants_room())).then_some(i as u16)
    }

    /// A tree cut up at (x, y), its crown `r` wide: land cleared for the farm
    /// it stood on, whoever felled it (`Sweep::short_of_land`) - but in the
    /// sowing, when its ground is sown at once and counted as that.
    pub(super) fn note_cleared(&mut self, x: f32, y: f32, r: f32) {
        if let Some(farm) = self.farm_wanting_room(x, y)
            && let Some(sweep) = self.buildings[farm as usize].as_mut().and_then(|b| b.sweep.as_mut())
            && sweep.task != Task::Sow
        {
            sweep.cleared += (std::f32::consts::PI * r * r) as u32;
        }
    }

    /// A tree for a forester from the hut `hut` at `from` to fell on the
    /// land of a farm short of room (the owner, 2026-11-28: forest farms
    /// get more hands to clear the forest, "even taking foresters"): the
    /// nearest such farm within FARM_FELL_REACH, and on its land the tree
    /// nearest its barn that the hut's ways reach - looked for as
    /// `find_tree` looks, whatever stands. (Free hands felling for the
    /// stores were sent so too, for a day: each log went back to a store
    /// across the fields between, and an open farm on their way lost more
    /// than half its crop under their feet - 1,480 meals to 570, measured.
    /// A farm's helpers are the free hands' way to its trees.)
    pub(super) fn farm_tree(&self, from: (f32, f32), hut: u16) -> Option<(f32, f32)> {
        let field = self.fields.get(hut as usize)?.as_ref()?;
        let away = |b: &Building| (b.pose.x - from.0).hypot(b.pose.y - from.1);
        let mut farms: Vec<(f32, u16, (f32, f32))> = self
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.as_ref().map(|b| (i, b)))
            .filter(|(_, b)| b.built && b.kind() == Kind::Farm && away(b) < FARM_FELL_REACH && b.sweep.as_ref().is_some_and(|s| s.wants_room()))
            .map(|(i, b)| (away(b), i as u16, (b.pose.x, b.pose.y)))
            .collect();
        farms.sort_by(|a, b| a.0.total_cmp(&b.0));
        let t = (hash2(from.0 as u32, from.1 as u32, self.clock.tick as u32) & 255) as f32 / 255.0 * 0.38 - 0.19;
        let (c, s) = (1.0 / (1.0 + t * t).sqrt(), t / (1.0 + t * t).sqrt());
        farms.into_iter().find_map(|(_, farm, barn)| {
            let mut best: Option<(f32, (f32, f32))> = None;
            for (rx, ry) in RAYS {
                let (ux, uy) = (rx * c - ry * s, rx * s + ry * c);
                let mut r = 10.0;
                while r < best.map_or(FIELD_RADIUS as f32 - 1.0, |(best_r, _)| best_r) {
                    let (x, y) = (barn.0 + ux * r, barn.1 + uy * r);
                    if self.tree_at(x as i32, y as i32, true) && field.reaches(x, y) && self.farm_wanting_room(x, y) == Some(farm) {
                        best = Some((r, (x, y)));
                        break;
                    }
                    r += 3.0;
                }
            }
            best.map(|(_, spot)| spot)
        })
    }

    /// The nearest loose stone that can be reached from a hub (its middle):
    /// chunk by chunk outward, looking only into chunks with some on the
    /// stone map. A stone built over is taken off the map when it is found
    /// out (`World::stone_lies`).
    pub(super) fn find_stones(&mut self, from: (f32, f32), hub: u16) -> Option<(f32, f32)> {
        let field = self.fields.get(hub as usize)?.as_ref()?;
        let world = &mut self.world;
        let per_row = (world.size / CHUNK) as i32;
        let (cx, cy) = (from.0 as i32 / CHUNK as i32, from.1 as i32 / CHUNK as i32);
        let reach = (HUB_RADIUS * CELL / CHUNK) as i32;
        // (Again from the start whenever the nearest turns out built over.)
        'again: loop {
        for ring in 0..=reach {
            let mut best: Option<(f32, usize, (f32, f32))> = None;
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let (kx, ky) = (cx + dx, cy + dy);
                    if dx.abs().max(dy.abs()) != ring || kx < 0 || ky < 0 || kx >= per_row || ky >= per_row {
                        continue;
                    }
                    let c = (ky * per_row + kx) as usize;
                    if world.stone_count[c] == 0 {
                        continue;
                    }
                    for (cell, s) in world.stones_in_chunk(c).collect::<Vec<_>>() {
                        let spot = (s.cx(), s.cy());
                        let d = (spot.0 - from.0).powi(2) + (spot.1 - from.1).powi(2);
                        if best.is_none_or(|(best_d, ..)| d < best_d) && field.reaches(spot.0, spot.1) {
                            best = Some((d, cell, spot));
                        }
                    }
                }
            }
            if let Some((_, cell, spot)) = best {
                if world.stone_lies(cell) {
                    return Some(spot);
                }
                continue 'again;
            }
        }
        return None;
        }
    }

    /// The middle of the loose stone nearest `from` within `reach` px, if
    /// any (a forester's round its hut: FORESTER_STONE_REACH).
    pub(super) fn stone_near(&mut self, from: (f32, f32), reach: f32) -> Option<(f32, f32)> {
        let world = &mut self.world;
        let per_row = (world.size / CHUNK) as i32;
        let (cx, cy) = (from.0 as i32 / CHUNK as i32, from.1 as i32 / CHUNK as i32);
        let r = reach as i32 / CHUNK as i32 + 1;
        // (Again whenever the nearest turns out built over.)
        loop {
            let mut best: Option<(f32, usize, (f32, f32))> = None;
            for ky in (cy - r).max(0)..=(cy + r).min(per_row - 1) {
                for kx in (cx - r).max(0)..=(cx + r).min(per_row - 1) {
                    let c = (ky * per_row + kx) as usize;
                    if world.stone_count[c] == 0 {
                        continue;
                    }
                    for (cell, s) in world.stones_in_chunk(c) {
                        let spot = (s.cx(), s.cy());
                        let d = (spot.0 - from.0).powi(2) + (spot.1 - from.1).powi(2);
                        if d <= reach * reach && best.is_none_or(|(best_d, ..)| d < best_d) {
                            best = Some((d, cell, spot));
                        }
                    }
                }
            }
            let (_, cell, spot) = best?;
            if world.stone_lies(cell) {
                return Some(spot);
            }
        }
    }

    /// Are the horses short of hay, with no farm yet to mow it? Then idle
    /// hands mow the grass near the town (not under snow).
    pub(super) fn hay_short(&self) -> bool {
        self.horses > 0
            && self.clock.season() != WINTER
            && self.stock(super::npc::Cargo::Hay) < self.hay_target()
            && !self.buildings.iter().flatten().any(|b| b.built && b.kind() == super::building::Kind::Farm)
    }

    /// Whether a hay cutter's mowers are at work: outside winter, while the
    /// stores hold less hay than the horses want.
    pub(super) fn cutting_hay(&self) -> bool {
        self.clock.season() != WINTER && self.stock(super::npc::Cargo::Hay) < self.hay_target()
    }

    /// How much hay the village wants in store: HAY_DAYS a horse in spring;
    /// from summer on, enough for every horse until the next summer's
    /// mowing - autumn, winter and spring have none to cut. No more than the
    /// stores can hold.
    pub(super) fn hay_target(&self) -> u32 {
        let season = self.clock.season();
        let days = if season == crate::time::SPRING {
            HAY_DAYS
        } else {
            // Seasons until the next summer: 4 from the start of this one, 3 from autumn's, 2 from winter's.
            let seasons = (crate::time::SUMMER + 4 - season - 1) % 4 + 1;
            seasons as u32 * SEASON_DAYS - self.clock.day_of_season() + HAY_DAYS
        };
        // (Before the first feeding after a load, a unit a horse.)
        (self.hay_daily.max(self.horses) * days).min(self.capacity(super::npc::Cargo::Hay))
    }

    /// A pixel of grass that can be mown: open, unworn ground that grows
    /// something, with nothing on it.
    pub(super) fn grass_at(&self, x: i32, y: i32) -> bool {
        self.world.inside(x, y) && {
            let i = self.world.idx(x as usize, y as usize);
            is_arable(self.world.ground[i]) && self.world.cover[i] == C_NONE && self.world.canopy[i] == 0 && self.world.wear[i] < WEAR_DIRT
        }
    }

    /// Somewhere to mow, 25 to 140 px from `from`, or None.
    pub(super) fn find_grass(&mut self, from: (f32, f32)) -> Option<(f32, f32)> {
        for _ in 0..60 {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let r = self.rng.range(25.0, 140.0);
            let (x, y) = (from.0 + a.cos() * r, from.1 + a.sin() * r);
            if self.grass_at(x as i32, y as i32) {
                return Some((x.floor() + 0.5, y.floor() + 0.5));
            }
        }
        None
    }

    /// The nearest grass within a few steps, to mow next.
    pub(super) fn grass_near(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let (cx, cy) = (x as i32, y as i32);
        let mut best: Option<(i32, (f32, f32))> = None;
        for dy in -3..=3 {
            for dx in -3..=3 {
                if self.grass_at(cx + dx, cy + dy) && best.is_none_or(|(d, _)| dx * dx + dy * dy < d) {
                    best = Some((dx * dx + dy * dy, ((cx + dx) as f32 + 0.5, (cy + dy) as f32 + 0.5)));
                }
            }
        }
        best.map(|(_, spot)| spot)
    }

    /// A standing tree within a few steps of a point.
    pub(super) fn tree_near(&self, x: f32, y: f32, any: bool) -> Option<(f32, f32)> {
        let mut best: Option<(i32, (f32, f32))> = None;
        for dy in (-26i32..=26).step_by(2) {
            for dx in (-26i32..=26).step_by(2) {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                let d = dx * dx + dy * dy;
                let spot = (px as f32 + 0.5, py as f32 + 0.5);
                if self.tree_at(px, py, any) && best.is_none_or(|(best_d, _)| d < best_d) && !self.world.growing_at(spot.0, spot.1) {
                    best = Some((d, spot));
                }
            }
        }
        best.map(|(_, spot)| spot)
    }

    /// Brings down the tree at a point, and with `replant` - a forester's
    /// way - sets a sapling at the stump. Returns the wood it gives, by how
    /// much crown came down: none if there was nothing big enough.
    /// Where the tree an axe at (x, y) brings down stands: its middle (the
    /// middle of the gap it leaves), or the point itself for a crown with no
    /// tree in the map.
    pub(super) fn felled_spot(&self, x: f32, y: f32) -> (f32, f32) {
        self.world.tree_at_point(x, y).and_then(|c| self.world.tree(c)).map_or((x, y), |t| (t.cx(), t.cy()))
    }

    /// Brings the tree at an axe's point down to lie on the ground, falling
    /// away from the feller at `from`, to be chopped up: its stump. None for
    /// a crown with no tree in the map (felled as `fell` does).
    pub(super) fn fell_to_ground(&mut self, x: f32, y: f32, from: (f32, f32)) -> Option<(f32, f32)> {
        let cell = self.world.tree_at_point(x, y)?;
        let t = self.world.tree(cell)?;
        // Into the open, as a feller drops it: the way with the fewest crowns
        // where the trunk will lie (past its own); on a tie, away from them.
        let (dx, dy) = (t.cx() - from.0, t.cy() - from.1);
        let away = if dx.abs() >= dy.abs() { if dx >= 0.0 { 0 } else { 2 } } else if dy >= 0.0 { 1 } else { 3 };
        let (r, len) = (t.r().ceil() as i32, (t.r() * 2.0).round() as i32);
        let w = &self.world;
        let crowded = |f: usize| {
            let (ux, uy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][f];
            (r..=len).filter(|&k| {
                let (px, py) = (t.x as i32 + ux * k, t.y as i32 + uy * k);
                !w.inside(px, py) || w.canopy[w.idx(px as usize, py as usize)] != 0
            }).count()
        };
        let fall = (0..4).min_by_key(|&f| (crowded(f), f != away)).unwrap_or(away) as u8;
        self.world.fell_tree(cell, Some(fall));
        Some((t.cx(), t.cy()))
    }

    pub(super) fn fell(&mut self, x: f32, y: f32) -> u8 {
        // A tree of the tree map comes down whole, its neighbours' crowns
        // drawn again over the gap.
        if let Some(cell) = self.world.tree_at_point(x, y) {
            let down = self.world.fell_tree(cell, None);
            return if down < 5 { 0 } else { ((down * WOOD_PER_TREE as u32 + TREE_PIXELS / 2) / TREE_PIXELS).clamp(1, WOOD_CARRY as u32) as u8 };
        }
        // Else (a crown with no tree in the map), as before: a tree is only
        // its crown's pixels, and the axe lands near the edge
        // of it. So the whole crown is found first: its middle is the leafy
        // point near by deepest from open ground (no crown is wider than 7),
        // and its edge that depth away - the nearest such, in thick forest.
        let (x0, y0) = (x as i32, y as i32);
        let (depth, cx, cy) = {
            let w = &self.world;
            let leafy = |px: i32, py: i32| w.inside(px, py) && w.canopy[w.idx(px as usize, py as usize)] != 0;
            let mut best = (0, 0, x0, y0);
            for cy in y0 - 6..=y0 + 6 {
                for cx in x0 - 6..=x0 + 6 {
                    if !leafy(cx, cy) {
                        continue;
                    }
                    let mut depth = 64;
                    for dy in -8i32..=8 {
                        for dx in -8i32..=8 {
                            let d = dx * dx + dy * dy;
                            if d < depth && !leafy(cx + dx, cy + dy) {
                                depth = d;
                            }
                        }
                    }
                    let near = -((cx - x0).pow(2) + (cy - y0).pow(2));
                    if (depth, near) > (best.0, best.1) {
                        best = (depth, near, cx, cy);
                    }
                }
            }
            (best.0, best.2, best.3)
        };
        // Deeper than any crown: thick forest, where no crown stands apart,
        // so it comes down a middling tree's worth at a time.
        let reach = if depth >= 64 { 5.5 } else { (depth as f32).sqrt() + 1.0 };
        let r = reach.ceil() as i32;
        let mut cleared = 0;
        for dy in -r..=r {
            for dx in -r..=r {
                let (px, py) = (cx + dx, cy + dy);
                if ((dx * dx + dy * dy) as f32) < reach * reach && self.world.inside(px, py) {
                    let i = self.world.idx(px as usize, py as usize);
                    cleared += (self.world.canopy[i] != 0) as u32;
                    self.world.canopy[i] = 0;
                }
            }
        }
        if cleared > 0 {
            cleared += self.tidy_canopy(cx, cy, reach);
            // A crown can lie across chunks: each of them walks quicker now.
            let r = r + TIDY_REACH;
            let top = self.world.size as i32 - 1;
            for (px, py) in [(cx - r, cy - r), (cx + r, cy - r), (cx - r, cy + r), (cx + r, cy + r)] {
                self.world.touch(px.clamp(0, top) as usize, py.clamp(0, top) as usize);
            }
        }
        if cleared < 5 {
            return 0;
        }
        ((cleared * WOOD_PER_TREE as u32 + TREE_PIXELS / 2) / TREE_PIXELS).clamp(1, WOOD_CARRY as u32) as u8
    }

    /// After a felling, the crowns round the hole as if grown that way: scraps
    /// of crown under SCRAP pixels left standing about it come down (not
    /// saplings), and the new edge is shaded as a crown's edge is - lit
    /// where it faces north-west, a dark rim where it faces south-east.
    /// Returns the pixels taken down.
    fn tidy_canopy(&mut self, cx: i32, cy: i32, reach: f32) -> u32 {
        const SCRAP: usize = 6;
        let r = reach.ceil() as i32 + TIDY_REACH;
        let leafy = |w: &World, x: i32, y: i32| w.inside(x, y) && w.canopy[w.idx(x as usize, y as usize)] != 0;
        let mut taken = 0;
        let mut seen = std::collections::HashSet::new();
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if !leafy(&self.world, x, y) || !seen.insert((x, y)) {
                    continue;
                }
                // The scrap, unless it runs on out of the square or past SCRAP.
                let mut part = vec![(x, y)];
                let (mut k, mut big) = (0, false);
                while k < part.len() && !big {
                    let (px, py) = part[k];
                    k += 1;
                    for (qx, qy) in [(px - 1, py), (px + 1, py), (px, py - 1), (px, py + 1)] {
                        if leafy(&self.world, qx, qy) && seen.insert((qx, qy)) {
                            part.push((qx, qy));
                            big |= part.len() >= SCRAP || (qx - cx).abs() > r || (qy - cy).abs() > r;
                        }
                    }
                }
                let sapling = |&(px, py): &(i32, i32)| self.saplings.iter().any(|s| (s.0 as i32, s.1 as i32) == (px, py));
                if big || part.iter().any(sapling) {
                    continue;
                }
                for &(px, py) in &part {
                    let i = self.world.idx(px as usize, py as usize);
                    self.world.canopy[i] = 0;
                    taken += 1;
                }
            }
        }
        // The new edge, round the hole.
        let edge = reach + 1.5;
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let (dx, dy) = ((x - cx) as f32, (y - cy) as f32);
                if dx * dx + dy * dy > edge * edge || !leafy(&self.world, x, y) {
                    continue;
                }
                // Which way the open ground lies from here.
                let (mut ox, mut oy) = (0, 0);
                for (qx, qy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    if !leafy(&self.world, x + qx, y + qy) {
                        (ox, oy) = (ox + qx, oy + qy);
                    }
                }
                if (ox, oy) == (0, 0) {
                    continue;
                }
                let lit = (-ox - oy) as f32 / ((ox * ox + oy * oy) as f32).sqrt() / 1.414;
                let shade = if lit > 0.28 { 0 } else if lit < 0.05 { 2 } else { 1 };
                let i = self.world.idx(x as usize, y as usize);
                let base = (self.world.canopy[i] - 1) / 3 * 3 + 1;
                self.world.canopy[i] = base + shade;
            }
        }
        taken
    }

    /// Is there a tree here to fell? With `any`, whatever stands; without,
    /// only one big enough to be worth it - saplings and young trees, a few
    /// pixels across, are left to grow.
    fn tree_at(&self, x: i32, y: i32, any: bool) -> bool {
        if any {
            return self.world.inside(x, y) && self.world.canopy[self.world.idx(x as usize, y as usize)] != 0;
        }
        self.grown_tree(x, y)
    }

    fn grown_tree(&self, x: i32, y: i32) -> bool {
        let w = &self.world;
        [(0, 0), (2, 0), (-2, 0), (0, 2), (0, -2)].iter().all(|&(dx, dy)| w.inside(x + dx, y + dy) && w.canopy[w.idx((x + dx) as usize, (y + dy) as usize)] != 0)
    }

    /// Sets a sapling, if the ground is free. It shows at once as a speck of
    /// green and takes TREE_GROW_DAYS to become a tree.
    /// Each morning, a forester's hut chooses the day's work: FELL_DAYS days
    /// felling, then a day planting the ground felled (staggered from hut to
    /// hut) - planting instead while the wood would have nowhere to go (the
    /// stores full of wood, or those within STORE_REACH of the hut), felling
    /// instead while the town has under half the wood it aims for, or there
    /// is nothing to plant. Once the town has the wood it aims for, a hut
    /// with felled ground left plants it all, day after day (2026-11-19).
    /// A hut set to CLEAR CUT never plants (2026-11-30); its felled spots
    /// are still noted, so set back it plants the last TRAIL_LENGTH.
    pub(super) fn plan_forestry(&mut self) {
        use super::npc::Cargo::Wood;
        let day = self.clock.day();
        let full = self.wood >= self.capacity(Wood);
        let short = self.wood < self.target(super::plan::Aim::Good(Wood)) / 2;
        let enough = !self.short_of(super::plan::Aim::Good(Wood));
        let huts: Vec<(usize, bool)> = (0..self.buildings.len())
            .filter_map(|i| self.buildings[i].as_ref().filter(|b| b.built && b.kind() == super::building::Kind::Woodcutter).map(|b| (i, b)))
            .map(|(i, hut)| {
                let near = self.stores.iter().filter_map(|&s| self.buildings[s as usize].as_ref()).filter(|s| (s.pose.x - hut.pose.x).hypot(s.pose.y - hut.pose.y) < STORE_REACH);
                let mut near = near.peekable();
                (i, near.peek().is_some() && near.all(|s| s.goods[Wood as usize] >= s.room(Wood as usize)))
            })
            .collect();
        for (i, near_full) in huts {
            let b = self.buildings[i].as_mut().unwrap();
            let turn = (day + b.serial).is_multiple_of(FELL_DAYS + 1);
            b.planting = !b.clear_cut && !b.trail.is_empty() && !short && (turn || full || near_full || enough);
        }
    }

    /// The nearest spot a forester's hut felled lately, to plant again.
    pub(super) fn plant_spot(&self, hut: u16, from: (f32, f32)) -> Option<(f32, f32)> {
        let b = self.buildings.get(hut as usize)?.as_ref()?;
        let d = |&(x, y): &(u16, u16)| (x as f32 - from.0).hypot(y as f32 - from.1);
        b.trail.iter().min_by(|a, b| d(a).total_cmp(&d(b))).map(|&(x, y)| (x as f32 + 0.5, y as f32 + 0.5))
    }

    pub(super) fn plant_sapling(&mut self, x: i32, y: i32) -> bool {
        let w = &self.world;
        if !w.inside(x, y) {
            return false;
        }
        // (Nor where a tree of the tree map still stands, or lies felled, in
        // that square.)
        let cell = (y as usize / TREE_CELL) * w.size.div_ceil(TREE_CELL) + x as usize / TREE_CELL;
        if w.standing(cell).is_some() || w.trunk(cell).is_some() {
            return false;
        }
        let i = w.idx(x as usize, y as usize);
        // (Not on a path; ground walked over now and then will do.)
        if w.canopy[i] != 0 || w.cover[i] != C_NONE || w.wear[i] >= WEAR_TRAMPLED || is_water(w.ground[i]) {
            return false;
        }
        self.world.plant_as(x as f32 + 0.5, y as f32 + 0.5, 1.0, true);
        self.saplings.push((x as u16, y as u16, self.clock.day() as i32));
        true
    }

    /// Daily: saplings grow, a little every few days, until they are trees.
    /// One that has been built over, sown or worn into a path is gone (a
    /// forester passing through its planting does not kill it).
    pub(super) fn grow_saplings(&mut self) {
        let day = self.clock.day() as i32;
        let mut saplings = std::mem::take(&mut self.saplings);
        saplings.retain(|&(x, y, planted)| {
            let age = day - planted;
            // (Felled, or its crown's middle cleared some other way: it does
            // not come up again.)
            let Some((cell, t)) = self.world.rooted(x, y) else { return false };
            let i = self.world.idx(x as usize, y as usize);
            if self.world.wear[i] > WEAR_DIRT || self.world.canopy[i] == 0 {
                self.world.fell_tree(cell, None);
                return false;
            }
            // (On a site it stands as it is, for the builders to fell.)
            if self.world.cover[i] != C_NONE {
                self.world.set_tree(cell, Some(Tree { fall: 0, ..t }));
                return false;
            }
            if age % 8 == 0 || age >= TREE_GROW_DAYS {
                let full = 3.6 + (hash2(x as u32, y as u32, 91) & 255) as f32 / 255.0 * 2.2;
                let r = 1.0 + (full - 1.0) * (age as f32 / TREE_GROW_DAYS as f32).min(1.0);
                self.world.plant_as(x as f32 + 0.5, y as f32 + 0.5, r, age < TREE_GROW_DAYS);
                self.world.touch(x as usize, y as usize);
            }
            age < TREE_GROW_DAYS
        });
        self.saplings = saplings;
    }

    /// Daily: seedlings take root on open ground that is left alone, wherever
    /// forest is the land's natural state. Paths, fields and the ground right
    /// by a building stay clear.
    pub(super) fn regrow_forest(&mut self) {
        if !self.world.natural_forest {
            return;
        }
        let size = self.world.size;
        for _ in 0..size * size * SAPLINGS_PER_MILLION / 1_000_000 {
            let (x, y) = (self.rng.below(size as u32) as i32, self.rng.below(size as u32) as i32);
            let roll = self.rng.f32();
            let w = &self.world;
            if roll >= w.forest_chance(x as f32, y as f32) {
                continue;
            }
            let crowded = [(6, 0), (-6, 0), (0, 6), (0, -6)]
                .iter()
                .any(|&(dx, dy)| w.inside(x + dx, y + dy) && w.cover[w.idx((x + dx) as usize, (y + dy) as usize)] >= C_BUILDING);
            if !crowded {
                self.plant_sapling(x, y);
            }
        }
    }
}

/// A hunter's lodge's or a forager's hut's woods: its middle and WOODS_REACH;
/// None for anything else.
fn woods_area(b: &super::building::Building) -> Option<((f32, f32), f32)> {
    matches!(b.kind(), super::building::Kind::Hunter | super::building::Kind::Forager).then_some(((b.pose.x, b.pose.y), WOODS_REACH))
}

/// Is a point within the woods (`None`: anywhere)?
fn in_area(area: Option<((f32, f32), f32)>, (x, y): (f32, f32)) -> bool {
    area.is_none_or(|((ax, ay), r)| (x - ax).powi(2) + (y - ay).powi(2) <= r * r)
}
