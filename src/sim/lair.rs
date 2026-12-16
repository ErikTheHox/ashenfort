//! Lairs of the dead (`dokumentation/lairs-plan.md`): groups of them asleep
//! on the map from the start, on the ore they guard or camped on their own.
//! Asleep they are no part of the war (`Game::skeletons`); soldiers come near
//! wake the whole lair, which chases them so far and goes home to sleep.

use super::building::{Building, Kind};
use super::dead::{DeadKind, Prey, RaidMix, Skeleton};
use super::npc::{Cargo, State};
use super::Game;
use crate::config::*;
use crate::rng::hash01;
use crate::world::{is_road, Layout, G_COAL, G_IRON, G_ROCK, ORE_CRYSTAL, ORE_SULPHUR};

#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct Lair {
    pub at: (f32, f32),
    pub asleep: Vec<Skeleton>,
    /// Those awake, by id: they are in `Game::skeletons` meanwhile.
    pub awake: Vec<u32>,
    /// What it leaves when the last of it falls: food, wood, iron.
    pub loot: [u32; 3],
    /// Has the player seen it (`sight`)?
    #[serde(default)]
    pub found: bool,
    /// Those of `awake` out wandering, by id, and where they make for
    /// (`Game::send_out`).
    #[serde(default)]
    pub out: Vec<u32>,
    #[serde(default)]
    pub to: (f32, f32),
    /// A free band (`BANDS`): all of it always out, round `at`; no lair to
    /// the player - not marked, nothing left when it falls.
    #[serde(default)]
    pub band: bool,
    /// The noise it has heard (danger-plan.md): at NOISE_WAKE it wakes,
    /// riled. Cools while it is quiet.
    #[serde(default)]
    pub unrest: f32,
    /// Woken by noise: the building it goes for, till that is alight or
    /// gone.
    #[serde(default)]
    pub riled: Option<u16>,
    /// A summoner camp (danger-plan.md): its necromancers summon a mass
    /// that marches on the town (`Game::summon`). Known from the start.
    #[serde(default)]
    pub summoner: bool,
    /// The summoning done toward the next of its mass: a tick of it for
    /// each necromancer living.
    #[serde(default)]
    pub summoning: u32,
    /// Those summoned, by id, waiting to march: with the camp, asleep or
    /// awake.
    #[serde(default)]
    pub mass: Vec<u32>,
}

impl Lair {
    /// How many of it are at home: asleep, or awake and not out wandering.
    fn home(&self) -> usize {
        self.asleep.len() + self.awake.iter().filter(|id| !self.out.contains(id)).count()
    }
}

fn apart(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt()
}

/// How far `p` is from the line from `a` to `b`.
fn from_line(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
    apart(p, (a.0 + dx * t, a.1 + dy * t))
}

impl Game {
    /// Lays a new map's lairs: the home hills' iron, sulphur and crystal, then
    /// the ore farther out (the dearest first), the camps, and small groups
    /// all over.
    pub(super) fn place_lairs(&mut self) {
        let (seed, n, start) = (self.world.seed, self.world.size as f32, self.world.start());
        let (small, large) = (MAP_SIZES[0] as f32, MAP_SIZES[2] as f32);
        let band = n * (LAIR_BAND.0 + (LAIR_BAND.1 - LAIR_BAND.0) * ((n - small) / (large - small)).clamp(0.0, 1.0));
        // (The old roads, by 32 px square.)
        const SQ: usize = 32;
        let side = self.world.size.div_ceil(SQ);
        let mut road = vec![false; side * side];
        for y in (0..self.world.size).step_by(4) {
            for x in (0..self.world.size).step_by(4) {
                let i = self.world.idx(x, y);
                road[y / SQ * side + x / SQ] |= is_road(self.world.ground[i], self.world.wear[i]);
            }
        }
        let by_road = |x: f32, y: f32| {
            let r = (LAIR_ROAD / SQ as f32).ceil() as i32 + 1;
            let (cx, cy) = (x as i32 / SQ as i32, y as i32 / SQ as i32);
            (-r..=r).flat_map(|j| (-r..=r).map(move |i| (cx + i, cy + j))).any(|(i, j)| {
                let on = i >= 0 && j >= 0 && (i as usize) < side && (j as usize) < side && road[j as usize * side + i as usize];
                // (To the square's nearest side.)
                let gap = |p: f32, c: i32| (c as f32 * SQ as f32 - p).max(p - (c + 1) as f32 * SQ as f32).max(0.0);
                on && apart((gap(x, i), gap(y, j)), (0.0, 0.0)) < LAIR_ROAD
            })
        };
        let valley = self.world.layout == Layout::Valley;
        let edge = |x: f32, y: f32| x.min(y).min(n - x).min(n - y);
        let far = |x: f32, y: f32| apart((x, y), start) >= LAIR_START && !(valley && x < start.0) && !by_road(x, y);
        let may = |x: f32, y: f32| edge(x, y) <= band && far(x, y);
        let mut spots: Vec<((f32, f32), RaidMix)> = Vec::new();
        let home = self.world.home.clone();
        // (The iron no more: within the safe circle, SAFE_START.)
        for (ore, skeletons, giants) in [(ORE_SULPHUR, 20, 2), (ORE_CRYSTAL, 20, 3)] {
            if let Some(&(x, y, _)) = self.world.nodes.iter().find(|k| k.2 == ore && home.contains(k)) {
                spots.push(((x, y), RaidMix { skeletons, giants, ..Default::default() }));
            }
        }
        for (ore, skeletons, giants) in [(ORE_CRYSTAL, 20, 3), (ORE_SULPHUR, 20, 2), (G_IRON, 15, 1), (G_COAL, 15, 0), (G_ROCK, 10, 0)] {
            for &(x, y, _) in self.world.nodes.iter().filter(|k| k.2 == ore && !home.contains(k)) {
                // (Every other one of the plain ores is free.)
                let free = giants == 0 && hash01(x as u32, y as u32, seed ^ 0x1A12) < 0.5;
                if !free && may(x, y) && spots.iter().all(|s| apart(s.0, (x, y)) >= LAIR_APART) {
                    spots.push(((x, y), RaidMix { skeletons, giants, ..Default::default() }));
                }
            }
        }
        // Camps, in clearings: the nearer the map's edge, the larger.
        let want = ((n / 1024.0) * (n / 1024.0) / 3.0).round() as usize;
        let mut camps = 0;
        for k in 0..400 * want as u32 {
            if camps == want {
                break;
            }
            let (x, y) = (hash01(seed, k, 0xCA3A) * n, hash01(seed, k, 0xCA3B) * n);
            let clear = (-4i32..=4).flat_map(|j| (-4i32..=4).map(move |i| (x + i as f32 * 10.0, y + j as f32 * 10.0)));
            if edge(x, y) < NODE_EDGE || !may(x, y) || spots.iter().any(|s| apart(s.0, (x, y)) < LAIR_APART) {
                continue;
            }
            if clear.filter(|&(px, py)| self.dead_may_stand(px, py) && self.world.canopy[self.world.idx(px as usize, py as usize)] == 0).count() < 70 {
                continue;
            }
            let out = 1.0 - edge(x, y) / band;
            spots.push(((x, y), RaidMix { skeletons: 20 + (20.0 * out) as u32, hounds: 2 + (4.0 * out) as u32, necros: 1, ..Default::default() }));
            camps += 1;
        }
        // Summoner camps (danger-plan.md), in clearings as the camps are.
        let summoners = spots.len()..spots.len() + ((n / 1024.0) * (n / 1024.0) / SUMMONER_AREA).round().max(1.0) as usize;
        for k in 0..20_000u32 {
            if spots.len() == summoners.end {
                break;
            }
            let (x, y) = (hash01(seed, k, 0x5C3A) * n, hash01(seed, k, 0x5C3B) * n);
            if edge(x, y) < NODE_EDGE || !may(x, y) || spots.iter().any(|s| apart(s.0, (x, y)) < LAIR_APART) || self.world.nodes.iter().any(|k| apart((k.0, k.1), (x, y)) < LAIR_APART) {
                continue;
            }
            let clear = (-4i32..=4).flat_map(|j| (-4i32..=4).map(move |i| (x + i as f32 * 10.0, y + j as f32 * 10.0)));
            if clear.filter(|&(px, py)| self.dead_may_stand(px, py) && self.world.canopy[self.world.idx(px as usize, py as usize)] == 0).count() < 70 {
                continue;
            }
            spots.push(((x, y), RaidMix { skeletons: SUMMON_GUARD, necros: SUMMONERS, ..Default::default() }));
        }
        let summoners = summoners.start..spots.len();
        // Small groups all over the map, in the woods too, off the ore left
        // free: the farther from the start, the larger.
        let want = spots.len() + ((n / 1024.0) * (n / 1024.0) * LAIR_SCATTER) as usize;
        for k in 0..20_000 {
            if spots.len() >= want {
                break;
            }
            let (x, y) = (hash01(seed, k, 0x5CA7) * n, hash01(seed, k, 0x5CA8) * n);
            let open = || (-2i32..=2).all(|j| (-2i32..=2).all(|i| self.dead_may_stand(x + i as f32 * 10.0, y + j as f32 * 10.0)));
            let clear = |p: (f32, f32)| apart(p, (x, y)) >= LAIR_APART;
            if edge(x, y) >= NODE_EDGE && far(x, y) && spots.iter().all(|s| clear(s.0)) && self.world.nodes.iter().all(|k| clear((k.0, k.1))) && open() {
                let out = ((apart((x, y), start) - LAIR_START) / LAIR_START).min(1.0);
                spots.push(((x, y), RaidMix { skeletons: 2 + (13.0 * out) as u32, ..Default::default() }));
            }
        }
        // Free bands between them, of 1 to 3, anywhere off the roads beyond
        // the safe circle's wanderers' edge.
        let lairs = spots.len();
        let want = lairs + ((n / 1024.0) * (n / 1024.0) * BANDS) as usize;
        for k in 0..20_000 {
            if spots.len() >= want {
                break;
            }
            let (x, y) = (hash01(seed, k, 0xBA4D) * n, hash01(seed, k, 0xBA4E) * n);
            let beyond = apart((x, y), start) >= SAFE_START + ROAM_MARGIN && !by_road(x, y);
            let clear = |p: (f32, f32)| apart(p, (x, y)) >= LAIR_APART;
            if edge(x, y) >= NODE_EDGE && beyond && spots.iter().all(|s| clear(s.0)) && self.world.nodes.iter().all(|k| clear((k.0, k.1))) && self.dead_may_stand(x, y) {
                spots.push(((x, y), RaidMix { skeletons: 1 + (hash01(seed, k, 0xBA4F) * 3.0) as u32, ..Default::default() }));
            }
        }
        for (k, (at, mix)) in spots.into_iter().enumerate() {
            self.lay_lair(at, mix);
            if summoners.contains(&k) {
                let camp = self.lairs.last_mut().expect("laid");
                (camp.summoner, camp.found) = (true, true);
            }
            if k >= lairs {
                let band = self.lairs.last_mut().expect("laid");
                (band.band, band.loot) = (true, [0; 3]);
            }
        }
    }

    /// Lair `l`'s wanderers (`ROAM_DAY`, `ROAM_NIGHT`; a band's all of it):
    /// as many more out as are wanted, from those asleep, skeletons and
    /// hounds; those more than wanted no longer out - they go home and sleep
    /// as any awake with none to go for; and somewhere new to make for now
    /// and then.
    fn send_out(&mut self, l: &mut Lair, night: bool) {
        // (Somewhere to go first: with none, none go out.)
        let phase = l.at.0 as u64 + l.at.1 as u64;
        if l.to == (0.0, 0.0) || (self.clock.tick + phase) % ROAM_TICKS < 20 {
            l.to = self.roam_spot(l).unwrap_or(l.to);
        }
        let share = if self.debug.still_lairs || l.summoner || l.to == (0.0, 0.0) { 0.0 } else if l.band { 1.0 } else if night { ROAM_NIGHT } else { ROAM_DAY };
        let all = l.asleep.len() + l.awake.len();
        // (A lair never sends its last one out: it would leave its ground
        // to nobody, and be cleared without a fight.)
        let want = ((all as f32 * share).ceil() as usize).min(if l.band { all } else { all.saturating_sub(1) });
        while l.out.len() < want {
            let Some(k) = l.asleep.iter().position(|s| matches!(s.kind, DeadKind::Skeleton | DeadKind::Hound)) else { break };
            let s = l.asleep.remove(k);
            l.awake.push(s.id);
            l.out.push(s.id);
            self.skeletons.push(s);
        }
        l.out.truncate(want);
    }

    /// A spot for lair `l`'s wanderers: within ROAM_RANGE of it (a band's
    /// BAND_RANGE), ground the dead may stand on, no nearer the start than
    /// SAFE_START + ROAM_MARGIN (`safe_from`); None in eight tries.
    fn roam_spot(&self, l: &Lair) -> Option<(f32, f32)> {
        let (range, seed, n) = (if l.band { BAND_RANGE } else { ROAM_RANGE }, self.world.seed, self.world.size as f32);
        let away = |p: (f32, f32)| self.safe_from().is_none_or(|s| apart(p, s) >= SAFE_START + ROAM_MARGIN);
        let salt = (self.clock.tick / 20) as u32;
        (0..8u32)
            .map(|k| (l.at.0 + (2.0 * hash01(l.at.0 as u32 ^ salt, k, seed ^ 0x40A3) - 1.0) * range, l.at.1 + (2.0 * hash01(l.at.1 as u32 ^ salt, k, seed ^ 0x40A4) - 1.0) * range))
            .find(|&(x, y)| x.min(y).min(n - x).min(n - y) > 8.0 && away((x, y)) && self.dead_may_stand(x, y))
    }

    /// The middle of the safe circle (`SAFE_START`): the start, on a map with
    /// home hills round it - none on a blank one.
    pub fn safe_from(&self) -> Option<(f32, f32)> {
        (!self.world.home.is_empty()).then(|| self.world.start())
    }

    /// A lair at `at`, asleep.
    pub fn lay_lair(&mut self, at: (f32, f32), mix: RaidMix) {
        let kinds = [(DeadKind::Necromancer, mix.necros), (DeadKind::Giant, mix.giants), (DeadKind::Skeleton, mix.skeletons), (DeadKind::Hound, mix.hounds)];
        let r = 8.0 * (mix.total() as f32).sqrt();
        let mut asleep = Vec::new();
        for kind in kinds.into_iter().flat_map(|(kind, n)| (0..n).map(move |_| kind)) {
            let id = self.next_skeleton;
            self.next_skeleton += 1;
            let roll = |k: u32| 2.0 * hash01(id, k, self.world.seed ^ 0x1A13) - 1.0;
            let (x, y) = (0..16).map(|k| (at.0 + roll(2 * k) * r, at.1 + roll(2 * k + 1) * r)).find(|&p| apart(p, at) <= r && self.dead_may_stand(p.0, p.1)).unwrap_or(at);
            let mut s = Skeleton::new(id, x, y, kind);
            s.look = (x + roll(40), y + roll(41));
            asleep.push(s);
        }
        let camp = if mix.necros > 0 { 2 } else { 1 };
        let n = mix.total() * camp;
        self.lairs.push(Lair { at, asleep, loot: [2 * n, 2 * n, n / 4 + 5 * mix.giants], ..Default::default() });
    }

    /// Does a lair hold the ground at (x, y): nothing is built there, and no
    /// newcomers camp. (A free band holds none: it is no lair to the
    /// player, and nothing shows where it began.)
    pub fn held_by_lair(&self, x: f32, y: f32) -> bool {
        self.lairs.iter().any(|l| !l.band && apart(l.at, (x, y)) < LAIR_HOLDS)
    }

    /// Does a walk from `a` on along `path` keep off the lairs: LAIR_SHY, or
    /// no nearer than the hut it is for stands itself.
    pub(super) fn off_lairs(&self, hut: &Building, a: (f32, f32), path: &[(f32, f32)]) -> bool {
        self.lairs.iter().all(|l| {
            let keep = LAIR_SHY.min(apart((hut.pose.x, hut.pose.y), l.at) - hut.pose.radius());
            let mut a = a;
            path.iter().all(|&b| from_line(l.at, std::mem::replace(&mut a, b), b) >= keep)
        })
    }

    /// Is a stack on the ground cleared to fetch (the owner, 2026-12-08:
    /// "let the player clear before looting, always")? None of the dead
    /// within STACK_SAFE of it, nor of the way to it from the town hall's
    /// door; no lair's sleepers within LAIR_SHY of either. (With no way
    /// there from the hall, or no hall, the stack itself alone.)
    pub(super) fn stack_safe(&self, stack: u16) -> bool {
        let Some(b) = self.buildings.get(stack as usize).and_then(|b| b.as_ref()) else { return true };
        let at = (b.pose.x, b.pose.y);
        let sleepers = self.lairs.iter().filter(|l| !l.band).flat_map(|l| l.asleep.iter()).map(|s| ((s.x, s.y), LAIR_SHY));
        let dead: Vec<((f32, f32), f32)> = self.skeletons.iter().map(|s| ((s.x, s.y), STACK_SAFE)).chain(sleepers).collect();
        if dead.is_empty() {
            return true;
        }
        let door = self.hall.and_then(|h| self.buildings[h as usize].as_ref()).map(|h| h.door_px());
        let mut path = Vec::new();
        if !door.zip(self.far.as_ref()).is_some_and(|(door, far)| self.nav.route(far, at, door, false, 0, 0.0, &mut path)) {
            path.clear();
        }
        dead.iter().all(|&(p, keep)| {
            let mut a = at;
            apart(p, at) >= keep && path.iter().all(|&q| from_line(p, std::mem::replace(&mut a, q), q) >= keep)
        })
    }

    /// Where lair `l`'s necromancers stand, asleep or awake.
    fn necros_of(&self, l: &Lair) -> Vec<(f32, f32)> {
        let awake = self.skeletons.iter().filter(|s| l.awake.contains(&s.id));
        l.asleep.iter().chain(awake).filter(|s| s.kind == DeadKind::Necromancer).map(|s| (s.x, s.y)).collect()
    }

    /// A summoner camp's turn (danger-plan.md; every 20 ticks): from the
    /// main army's first wave each necromancer of it living summons; one
    /// more of its mass rises beside one of them whenever enough is done -
    /// a giant last, from Y2. At its mass, and asleep, the mass marches as
    /// a raiding party (`Game::parties`) for the town's building nearest
    /// the camp - by the dead's way, then straight for it - the guard and
    /// the necromancers staying home.
    fn summon(&mut self, l: &mut Lair) {
        let necros = self.necros_of(l);
        if !self.raids || self.raids_sent == 0 || self.hall.is_none() || necros.is_empty() {
            return;
        }
        l.mass.retain(|id| l.asleep.iter().any(|s| s.id == *id) || l.awake.contains(id));
        let giant = self.years_in(self.clock.day()) >= 1.0;
        let size = ((self.raid_size(self.raids_sent) as f32 * SUMMON_SHARE).round() as u32).max(SUMMON_LEAST) + giant as u32;
        if (l.mass.len() as u32) < size {
            l.summoning += 20 * necros.len() as u32;
            let each = SUMMON_DAYS * DAY_TICKS * SUMMONERS / size;
            if l.summoning < each {
                return;
            }
            l.summoning -= each;
            let id = self.next_skeleton;
            self.next_skeleton += 1;
            let by = necros[l.mass.len() % necros.len()];
            let roll = |k: u32| 2.0 * hash01(id, k, self.world.seed ^ 0x5C3C) - 1.0;
            let (x, y) = (0..8).map(|k| (by.0 + roll(2 * k) * 16.0, by.1 + roll(2 * k + 1) * 16.0)).find(|&p| self.dead_may_stand(p.0, p.1)).unwrap_or(by);
            let mut s = Skeleton::new(id, x, y, if giant && l.mass.len() as u32 + 1 == size { DeadKind::Giant } else { DeadKind::Skeleton });
            s.look = by;
            l.mass.push(id);
            self.hear(super::noise::Noise::Bones, x, y);
            // (With the camp awake, it is up and fighting at once.)
            if l.awake.is_empty() {
                l.asleep.push(s);
            } else {
                l.awake.push(id);
                self.skeletons.push(s);
            }
            return;
        }
        // (Asleep, and with the dead's way made: a party walks it.)
        if !l.awake.is_empty() || self.dead_far.is_none() {
            return;
        }
        let burns = |b: &Building| b.built && b.burning == 0 && super::dead::burns(b.kind());
        let near = |b: &Building| apart((b.pose.x, b.pose.y), l.at);
        let Some((aim, to)) = self.buildings.iter().enumerate().filter_map(|(i, b)| Some((i as u16, b.as_ref().filter(|b| burns(b))?))).min_by(|a, b| near(a.1).total_cmp(&near(b.1))).map(|(i, b)| (i, (b.pose.x, b.pose.y))) else { return };
        // (A party is a run of ids: the mass numbered anew.)
        let first = self.next_skeleton;
        let (mass, home): (Vec<Skeleton>, Vec<Skeleton>) = std::mem::take(&mut l.asleep).into_iter().partition(|s| l.mass.contains(&s.id));
        l.asleep = home;
        for mut s in mass {
            (s.id, s.aim, s.look) = (self.next_skeleton, aim, to);
            self.next_skeleton += 1;
            self.skeletons.push(s);
        }
        self.parties.push((first, self.next_skeleton - 1));
        l.mass.clear();
    }

    /// Where noise is made now (danger-plan.md): villagers felling, chopping
    /// up a felled tree or at a mine's face, with the building they work
    /// for (NOISE_WORK each); and the shots heard since the last look
    /// (NOISE_SHOT). None in the safe circle, nor for a building in it.
    fn loud_spots(&mut self) -> Vec<((f32, f32), Option<u16>, f32)> {
        let shots = std::mem::take(&mut self.shots);
        let safe = self.safe_from();
        let heard = |p: (f32, f32)| safe.is_none_or(|s| apart(p, s) >= SAFE_START);
        let at = |b: u16| self.buildings.get(b as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y));
        let mut loud: Vec<_> = self
            .npcs
            .iter()
            .filter(|n| matches!(n.state, State::Chop | State::Buck) || n.state == State::Work && matches!(self.kind_of(n.job), Some(Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine)))
            .filter_map(|n| {
                let b = [n.job, n.site].into_iter().find(|&b| at(b).is_some());
                (heard((n.x, n.y)) && b.and_then(at).is_none_or(heard)).then_some(((n.x, n.y), b, NOISE_WORK))
            })
            .collect();
        loud.extend(shots.into_iter().filter(|&p| heard(p)).map(|p| (p, None, NOISE_SHOT)));
        loud
    }

    /// Lair `l` hears the noise within NOISE_REACH of it, or cools; true
    /// if that riles it now - set on the building nearest it that made the
    /// noise (for a shot, the building nearest where it was heard). A
    /// free band, and a lair riled already or with none asleep, hears none;
    /// nor any with the lairs kept still (`debug.still_lairs`).
    fn hear_noise(&self, l: &mut Lair, loud: &[((f32, f32), Option<u16>, f32)]) -> bool {
        if self.debug.still_lairs || l.band || l.summoner || l.riled.is_some() || l.asleep.is_empty() {
            return false;
        }
        let near = loud.iter().filter(|n| apart(n.0, l.at) < NOISE_REACH);
        let heard: f32 = near.clone().map(|n| n.2).sum();
        l.unrest = if heard > 0.0 { l.unrest + heard } else { (l.unrest - NOISE_COOL).max(0.0) };
        if l.unrest < NOISE_WAKE {
            return false;
        }
        let Some(&(p, b, _)) = near.min_by(|a, b| apart(a.0, l.at).total_cmp(&apart(b.0, l.at))) else { return false };
        // (Only onto what stands finished and is not alight: riled at a
        // site or at what burns already, it was called off at the next look
        // and riled again, and went to and fro at the edge of the woods -
        // 2026-12-16. Till there is one, the unrest waits.)
        let fit = |bd: &Building| bd.built && bd.burning == 0;
        let riled = match b {
            Some(b) => self.buildings.get(b as usize).and_then(|bd| bd.as_ref()).filter(|bd| fit(bd)).map(|_| b),
            None => {
                let built = self.buildings.iter().enumerate().filter_map(|(i, b)| Some((i as u16, b.as_ref().filter(|b| fit(b))?)));
                built.min_by(|a, b| apart((a.1.pose.x, a.1.pose.y), p).total_cmp(&apart((b.1.pose.x, b.1.pose.y), p))).map(|(i, _)| i)
            }
        };
        if riled.is_none() {
            return false;
        }
        (l.unrest, l.riled) = (0.0, riled);
        true
    }

    /// Each one awake of a lair, by id (`dead::Arrays::lairs`): the
    /// middle it keeps to - the lair's, where it makes for when out
    /// wandering, or the building it is riled at - whether out, that
    /// building, and the lair's own middle.
    pub(super) fn lair_members(&self) -> std::collections::HashMap<u32, ((f32, f32), bool, Option<u16>, (f32, f32))> {
        let mut by = std::collections::HashMap::new();
        for l in &self.lairs {
            let riled = l.riled.and_then(|b| self.buildings.get(b as usize)?.as_ref().map(|bd| (b, (bd.pose.x, bd.pose.y))));
            for &id in &l.awake {
                let one = match riled {
                    _ if l.out.contains(&id) => (l.to, true, None, l.at),
                    Some((b, at)) => (at, false, Some(b), l.at),
                    None => (l.at, false, None, l.at),
                };
                by.insert(id, one);
            }
        }
        by
    }

    /// Lairs wake with soldiers near, all of one together; with none near,
    /// those with no one to go for sleep, once home or with no way there. One
    /// with none left at home is cleared, its goods left in a stack and its
    /// ground free - those of it still out wandering a free band from then
    /// on (the owner, 2026-12-06: a seam stayed held, nothing on it, by the
    /// lair's one wanderer 380 px off).
    pub(super) fn keep_lairs(&mut self) {
        let loud = self.loud_spots();
        if self.lairs.is_empty() {
            return;
        }
        let soldiers: Vec<(f32, f32)> = self.soldiers.iter().filter(|s| s.visible()).map(|s| (s.x, s.y)).collect();
        let night = {
            let ((rise, set), t) = (self.clock.sun(), self.clock.day_frac());
            t < rise || t > set
        };
        let mut lairs = std::mem::take(&mut self.lairs);
        for l in &mut lairs {
            // (Near any of them: one may sleep off its ground, no farther than LAIR_LEASH.)
            let near = |&s: &(f32, f32)| apart(s, l.at) < LAIR_LEASH + LAIR_WAKE && (apart(s, l.at) < LAIR_WAKE || l.asleep.iter().any(|d| apart(s, (d.x, d.y)) < LAIR_WAKE));
            let woken = soldiers.iter().any(near);
            // (Riled: till what it went for is alight or gone, or none of it is up.)
            if l.riled.is_some_and(|b| l.awake.is_empty() || self.buildings.get(b as usize).and_then(|b| b.as_ref()).is_none_or(|b| b.burning > 0 || !b.built)) {
                l.riled = None;
            }
            let riled = self.hear_noise(l, &loud);
            if woken || riled {
                l.awake.extend(l.asleep.iter().map(|s| s.id));
                self.skeletons.append(&mut l.asleep);
            } else if !l.awake.is_empty() && l.riled.is_none() {
                let mut k = 0;
                while k < self.skeletons.len() {
                    let s = &self.skeletons[k];
                    let still = s.step.0.abs() + s.step.1.abs() < 0.05;
                    if l.awake.contains(&s.id) && !l.out.contains(&s.id) && s.prey == Prey::None && (still || apart((s.x, s.y), l.at) < LAIR_REST) {
                        let mut s = self.skeletons.remove(k);
                        (s.striking, s.wait, s.step) = (false, 0, (0.0, 0.0));
                        l.asleep.push(s);
                    } else {
                        k += 1;
                    }
                }
            }
            if !l.awake.is_empty() {
                l.awake.retain(|&id| self.skeletons.iter().any(|s| s.id == id));
            }
            l.out.retain(|id| l.awake.contains(id));
            // (One with none at home is cleared below: nobody called in.)
            if l.band || l.home() > 0 {
                self.send_out(l, night);
            }
            if l.summoner {
                self.summon(l);
            }
        }
        self.lairs_out = lairs.iter().map(|l| l.awake.len()).sum();
        for mut l in lairs {
            // (A summoner camp is cleared once its necromancers have fallen,
            // whoever of it is left: a free band from then on.)
            let summoned = l.summoner && !self.necros_of(&l).is_empty();
            if (l.home() > 0 && (!l.summoner || summoned)) || (l.band && !l.awake.is_empty()) {
                self.lairs.push(l);
                continue;
            }
            if l.summoner {
                l.awake.extend(l.asleep.iter().map(|s| s.id));
                self.skeletons.append(&mut l.asleep);
                (l.out, l.summoner) = (l.awake.clone(), false);
                l.mass.clear();
            }
            let mut goods = [0; GOODS];
            for (c, n) in [Cargo::Food, Cargo::Wood, Cargo::Iron].into_iter().zip(l.loot) {
                goods[c as usize] = n;
            }
            self.stack_at(l.at, &goods);
            // (Its wanderers: a free band round where it lay.)
            if !l.out.is_empty() {
                (l.band, l.loot) = (true, [0; 3]);
                self.lairs.push(l);
            }
        }
    }
}
