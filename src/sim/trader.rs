//! The trader (`dokumentation/trader-plan.md`). A caravan of horse carts,
//! each pulling a second wagon, comes in by one of the old roads every
//! TRADER_DAYS, out of winter; it camps on the first open ground along its
//! road outside the town - its wagons driven once round in a ring, a fire
//! and two tents inside - and its people lodge at the tavern. After
//! TRADER_STAY it drives out the way it came. The whole train follows one
//! path from the map's edge and back, at a horse cart's pace: nothing jumps.
//!
//! Trading is by a deal struck while it is camped (`Command::Deal`, `Deal`):
//! so much of what it takes (`TRADE_SELLS`) for so much of what it brought
//! (`TRADE_BUYS`, `RARES`). What the town owes over what it sells is paid at
//! once; the haulers carry what is sold to its yard (or the trading post),
//! each piece worth its price to the town as it arrives; what was bought is
//! handed over, the dearest first, as soon as what has been paid and
//! brought covers it - unloaded in the yard for the haulers to carry off,
//! horses led to a stable, mercenaries formed up as a company, seed learned. Once all
//! is handed over the rest is paid out. It waits for a deal still under way
//! up to TRADER_WAIT past its time. The yard stays after the trader has
//! gone, until it is empty.

use super::Game;
use super::building::{Flow, Kind, Pose};
use super::npc::Cargo;
use super::camp::ROUND;
use crate::config::*;
use crate::time::WINTER;
use crate::world::{BARLEY, HEMP, HOPS};
use crate::world::*;

/// The rarer things the trader may bring besides goods: a horse (led to a
/// stable), a mercenary (in a company of their own, for MERCENARY_DAYS), and
/// seed for a crop farms cannot grow without it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rare {
    Horse,
    Mercenary,
    Seed(u8),
}

pub const RARES: [Rare; 5] = [Rare::Horse, Rare::Mercenary, Rare::Seed(HEMP), Rare::Seed(HOPS), Rare::Seed(BARLEY)];

impl Rare {
    pub fn name(self) -> &'static str {
        match self {
            Rare::Horse => "HORSES",
            Rare::Mercenary => "MERCENARIES",
            Rare::Seed(HEMP) => "HEMP SEED",
            Rare::Seed(HOPS) => "HOPS SEED",
            Rare::Seed(_) => "BARLEY SEED",
        }
    }

    /// The good whose icon stands for it.
    pub fn icon(self) -> Cargo {
        match self {
            Rare::Horse => Cargo::HorseCarts,
            Rare::Mercenary => Cargo::Swords,
            Rare::Seed(HEMP) => Cargo::Hemp,
            Rare::Seed(HOPS) => Cargo::Hops,
            Rare::Seed(_) => Cargo::Barley,
        }
    }
}

/// The caravan on its way, camped, or going home.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Caravan {
    /// Horse carts, each pulling a wagon.
    pub pairs: u8,
    /// The way it drives: in by its road to where it turns off, once round
    /// its ring - and, once it sets off home, back out the same road.
    pub path: Vec<(f32, f32)>,
    /// How far along the path each of its points is.
    lengths: Vec<f32>,
    /// How far along the path the first horse is, and where it stops.
    pub along: f32,
    stop: f32,
    /// The camp's middle, and the ring's radius.
    pub centre: (f32, f32),
    pub radius: f32,
    /// How many of the path's points lead in, up to where it turns off.
    inbound: usize,
    /// The tick it sets off home once camped (0 until it has camped), and
    /// whether it is on its way home.
    pub leaves: u64,
    pub going: bool,
    /// The fire and the tents pitched at its camp.
    pitched: Vec<u16>,
    /// What it brought to sell and has left, in `TRADE_BUYS` order; and how
    /// much it has traded, either way.
    pub wares: Vec<u32>,
    pub traded: u32,
    /// The blows each horse cart has taken from the dead (CART_BLOWS wrecks
    /// it), and how many have been wrecked.
    #[serde(default)]
    pub blows: Vec<u8>,
    /// What it brought of the rarer things (`RARES` order) and has left.
    #[serde(default)]
    pub rare: Vec<u32>,
    #[serde(default)]
    pub lost: u8,
    /// The group its people came as (their road camp, while they clear its).
    #[serde(default)]
    pub folk: u32,
}

/// A deal with the trader (`Command::Deal`), while it is under way. Goods by
/// their place in `Cargo::ALL`; the rarer things in `RARES` order.
#[derive(Clone, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Deal {
    /// Of what the town sells: still to be brought, and brought already.
    pub sell: Vec<u32>,
    pub sold: Vec<u32>,
    /// Of what it buys: still to be handed over, and handed over already.
    pub buy: Vec<u32>,
    pub got: Vec<u32>,
    pub rare: Vec<u32>,
    pub got_rare: Vec<u32>,
    /// Gold on account: paid in at the start and earned by what has been
    /// brought, less what has been handed over; paid out at the end.
    pub credit: u32,
    /// Struck with no trading post: what is handed over is counted at the
    /// dearer prices (`asked`), as it was paid for. (A deal in a save from
    /// before has none: struck at the plain prices.)
    #[serde(default)]
    pub dear: bool,
}

impl Deal {
    /// Is anything still to be brought or handed over?
    pub fn open(&self) -> bool {
        self.sell.iter().chain(&self.buy).chain(&self.rare).any(|&n| n > 0)
    }
}

/// What a deal comes to: the worth of what the town sells, and the cost of
/// what it buys, of goods and rarer things - the dearer prices with no
/// trading post (`dear`).
pub fn deal_worth(sell: &[(Cargo, u32)], buy: &[(Cargo, u32)], rare: &[(u8, u32)], dear: bool) -> (u32, u32) {
    let worth = sell.iter().map(|&(c, n)| n * PRICE[c as usize]).sum();
    let cost = buy.iter().map(|&(c, n)| n * asked(trader_price(c as usize), dear)).sum::<u32>() + rare.iter().map(|&(k, n)| n * asked(RARE_PRICE[k as usize], dear)).sum::<u32>();
    (worth, cost)
}

/// A horse cart of the trader's the dead wrecked: where it lies, the way it
/// was heading, and the day; gone after WRECK_DAYS.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Wreck {
    pub at: (f32, f32),
    pub heading: (f32, f32),
    pub day: u32,
}

impl Caravan {
    /// From the first horse's nose to the last wagon's tail, and the gap.
    pub fn length(&self) -> f32 {
        self.pairs as f32 * CARAVAN_GAP
    }

    pub fn camped(&self) -> bool {
        self.leaves > 0 && !self.going
    }

    /// Whether pair `j` is still whole.
    pub fn whole(&self, j: usize) -> bool {
        self.blows.get(j).is_none_or(|&b| b < CART_BLOWS)
    }

    /// Where pair `j`'s cart is, while it is whole and on the map.
    pub fn cart_at(&self, j: usize) -> Option<(f32, f32)> {
        self.whole(j).then(|| self.at(self.along - j as f32 * CARAVAN_GAP - 11.0)).flatten().map(|(at, _)| at)
    }

    /// The point `d` along its path, and the step on from it (the way it
    /// heads); None before the start (still beyond the map's edge) or past
    /// the end (gone over it).
    pub fn at(&self, d: f32) -> Option<((f32, f32), (f32, f32))> {
        let last = *self.lengths.last()?;
        if !(0.0..=last).contains(&d) || self.path.len() < 2 {
            return None;
        }
        let k = self.lengths.partition_point(|&l| l <= d).clamp(1, self.path.len() - 1);
        let (a, b) = (self.path[k - 1], self.path[k]);
        let t = (d - self.lengths[k - 1]) / (self.lengths[k] - self.lengths[k - 1]).max(1e-3);
        Some(((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), (b.0 - a.0, b.1 - a.1)))
    }

    fn measure(&mut self) {
        let mut total = 0.0;
        self.lengths = (0..self.path.len())
            .map(|k| {
                if k > 0 {
                    let (a, b) = (self.path[k - 1], self.path[k]);
                    total += (b.0 - a.0).hypot(b.1 - a.1);
                }
                total
            })
            .collect();
    }
}

impl Game {
    /// Every tick: a caravan due sets out of a morning; one on the road
    /// drives on; one come to the end of its ring camps; one camped long
    /// enough sets off home by day; one gone over the edge is done with.
    pub(super) fn keep_caravan(&mut self) {
        let day = self.clock.day();
        let morning = self.daytime(0.05..0.4);
        let by_day = self.daytime(0.0..0.6);
        // The trading post, the trader away, sends what it holds back to
        // the town.
        if self.clock.tick % 20 == 7
            && self.caravan.as_ref().is_none_or(|c| !c.camped())
            && let Some(post) = self.trading_post()
        {
            self.gather_for_sale(post);
        }
        // Wrecks rot away.
        if self.clock.tick % 1000 == 13 {
            self.cart_wrecks.retain(|w| day < w.day + WRECK_DAYS);
        }
        // Its yard, once it has gone and the haulers have emptied it, is taken down.
        if self.caravan.is_none()
            && self.clock.tick % 100 == 37
            && let Some(y) = self.trader_yard
        {
            let gone = self.buildings.get(y as usize).and_then(|b| b.as_ref()).is_none_or(|b| !b.trade || b.goods.iter().all(|&n| n == 0));
            if gone {
                if let Some(p) = self.buildings.get(y as usize).and_then(|b| b.as_ref()).filter(|b| b.trade).map(|b| b.pose) {
                    let _ = self.bulldoze(p.x, p.y);
                }
                self.trader_yard = None;
            }
        }
        let Some(c) = self.caravan.as_mut() else {
            if day >= self.trader_day && morning && self.hall_built() && !self.set_out() {
                // (In winter, or with no road it can take: tomorrow, then.)
                self.trader_day = day + 1;
            }
            return;
        };
        c.along = (c.along + CARAVAN_SPEED).min(c.stop);
        if c.along < c.stop {
            return;
        }
        if c.going {
            // The next brings a pair more if this one traded well, a pair
            // fewer if hardly at all.
            // (And a pair smaller for each the dead wrecked.)
            let (pairs, traded, lost) = (c.pairs as u32, c.traded, c.lost);
            self.trader_pairs = if lost > 0 {
                self.trader_pairs.saturating_sub(lost).max(1)
            } else if traded >= pairs * TRADE_GROW {
                (self.trader_pairs + 1).min(CARAVAN_PAIRS_MAX)
            } else if traded < pairs * TRADE_SHRINK {
                self.trader_pairs.saturating_sub(1).max(CARAVAN_PAIRS_FIRST.min(self.trader_pairs))
            } else {
                self.trader_pairs
            };
            self.caravan = None;
            self.trader_day = day + TRADER_DAYS;
            self.trader_visits += 1;
        } else if c.camped() {
            // (A deal still under way: it waits for it, up to TRADER_WAIT
            // past its time, by day or not.)
            let waiting = self.deal.as_ref().is_some_and(|d| d.open());
            let tick = self.clock.tick;
            let leave = if waiting { tick >= c.leaves + TRADER_WAIT } else { tick >= c.leaves && by_day };
            if self.clock.tick % 100 == 41 {
                self.pitch_trader_camp();
            }
            if self.clock.tick % 20 == 7 {
                self.trade();
            }
            if leave {
                self.break_trader_camp();
            }
        } else if c.leaves == 0 {
            self.make_trader_camp();
        }
    }

    /// A caravan sets out from one of the old roads' gates, if one leads to
    /// the town and has open ground for a camp along it. False if not, or
    /// in winter.
    fn set_out(&mut self) -> bool {
        if self.clock.season() == WINTER {
            return false;
        }
        let pairs = self.trader_pairs;
        let radius = (pairs as f32 * CARAVAN_GAP / 6.2 + 2.0).max(CARAVAN_RING_MIN);
        // The roads in, those furthest round from where the dead come first:
        // the trader keeps to the other side of the map.
        let (cx, cy) = self.centre();
        let dead = self.find_raid_from().map_or_else(
            || {
                let a = self.raid_bearing(self.raids_sent).0;
                (a.cos(), a.sin())
            },
            |(x, y)| (x - cx, y - cy),
        );
        let roads = self.world.roads();
        let mut order: Vec<u32> = (0..roads).collect();
        let toward = |r: &u32| {
            let g = self.world.gate(*r);
            let (dx, dy) = (g.0 - cx, g.1 - cy);
            (dx * dead.0 + dy * dead.1) / (dx.hypot(dy) * dead.0.hypot(dead.1)).max(1e-3)
        };
        order.sort_by(|a, b| toward(a).total_cmp(&toward(b)));
        for r in order {
            let gate = self.world.gate(r);
            let mut path = Vec::new();
            let routed = self.far.as_ref().is_some_and(|f| f.reaches(gate.0, gate.1) && self.nav.route(f, gate, self.centre(), false, 0x7AD3, 0.0, &mut path));
            if !routed {
                continue;
            }
            path.insert(0, gate);
            // Beside the trading post, if there is one with room by it; else
            // by its road.
            let Some((k, centre, via)) = self.trading_post().and_then(|post| self.post_ground(&path, post, radius)).or_else(|| self.trader_ground(&path, radius).map(|(k, c)| (k, c, Vec::new()))) else { continue };
            path.truncate(k + 1);
            path.extend(via);
            // (Into a trading post's ring by its gate.)
            if let Some(gate) = self.trading_post().and_then(|t| self.buildings[t as usize].as_ref()).map(|b| b.pose).filter(|p| p.post_ring() == centre).map(|p| p.post_gate()) {
                path.push(gate);
            }
            let inbound = path.len();
            // Off the road onto the ring at its point nearest the road (or
            // the gate), and once round (the ring's points from the 16 ways round).
            let p = path[inbound - 1];
            let entry = (0..16).min_by(|&a, &b| {
                let d = |i: usize| (centre.0 + ROUND[i].0 * radius - p.0).hypot(centre.1 + ROUND[i].1 * radius - p.1);
                d(a).total_cmp(&d(b))
            });
            let entry = entry.unwrap_or(0);
            path.extend((0..=16).map(|s| {
                let (ux, uy) = ROUND[(entry + s) % 16];
                (centre.0 + ux * radius, centre.1 + uy * radius)
            }));
            // What it brings this time: of each kind it may sell, by chance,
            // more or less of it - for each pair of carts.
            let wares = CARAVAN_WARES
                .iter()
                .zip(WARE_CHANCE)
                .map(|(&n, chance)| if self.rng.f32() < chance { (n as f32 * pairs as f32 * self.rng.range(0.5, 1.5)).round() as u32 } else { 0 })
                .collect();
            // And now and then something rarer (seed only while the town has none).
            let rare = (0..RARES.len())
                .map(|k| {
                    let wanted = !matches!(RARES[k], Rare::Seed(crop) if self.seeds[crop as usize]);
                    if wanted && self.rng.f32() < RARE_CHANCE[k] { RARE_LOAD[k] * if k < 2 { pairs as u32 } else { 1 } } else { 0 }
                })
                .collect();
            let blows = vec![0; pairs as usize];
            let mut c = Caravan { pairs, path, lengths: Vec::new(), along: 0.0, stop: 0.0, centre, radius, inbound, leaves: 0, going: false, pitched: Vec::new(), wares, traded: 0, blows, lost: 0, rare, folk: 0 };
            c.measure();
            c.stop = c.lengths.last().copied().unwrap_or(0.0);
            self.caravan = Some(c);
            return true;
        }
        false
    }

    /// Where along its road the caravan camps: going out from the town, from
    /// the first ground beside the road with room for a ring of `radius`,
    /// out to CARAVAN_REACH along the road, the one with fewest trees (the
    /// first with none) - its place on the path, and the ring's middle.
    fn trader_ground(&self, path: &[(f32, f32)], radius: f32) -> Option<(usize, (f32, f32))> {
        let farms: Vec<(f32, f32)> = self.buildings.iter().flatten().filter(|b| b.kind() == Kind::Farm).map(|b| (b.pose.x, b.pose.y)).collect();
        let (mut best, mut out): (Option<(u32, usize, (f32, f32))>, f32) = (None, 0.0);
        for k in (1..path.len()).rev() {
            if best.is_some() {
                out += (path[k].0 - path[k + 1].0).hypot(path[k].1 - path[k + 1].1);
                if out > CARAVAN_REACH {
                    break;
                }
            }
            if k % 2 == 1 {
                continue;
            }
            let p = path[k];
            for off in [radius + 10.0, radius + 26.0] {
                for (ux, uy) in ROUND.iter().step_by(2) {
                    let at = ((p.0 + ux * off).floor() + 0.5, (p.1 + uy * off).floor() + 0.5);
                    let farmed = farms.iter().any(|f| (f.0 - at.0).hypot(f.1 - at.1) < FIELD_RADIUS_MAX as f32 + radius);
                    if farmed || !self.open_ring(at, radius) || !self.clear_walk(p, at) {
                        continue;
                    }
                    let trees = self.trees_in(at, radius + 6.0);
                    if best.is_none_or(|b| trees < b.0) {
                        best = Some((trees, k, at));
                    }
                    if trees == 0 {
                        return Some((k, at));
                    }
                }
            }
        }
        best.map(|(_, k, at)| (k, at))
    }

    /// Ground for a ring of `radius` by the trading post - round it, as near
    /// as there is room, out to POST_REACH further - that can be driven to
    /// straight from the nearest point of the road in: that point's place on
    /// the path, and the ring's middle.
    fn post_ground(&self, path: &[(f32, f32)], post: u16, radius: f32) -> Option<(usize, (f32, f32), Vec<(f32, f32)>)> {
        let p = self.buildings[post as usize].as_ref()?.pose;
        // Its own ring first (since 2026-11-20): kept for the largest
        // caravan, so any caravan camps there, while it can be driven to -
        // in at its gate, from the nearest point of the road it can be
        // driven straight from.
        let (ring, gate) = (p.post_ring(), p.post_gate());
        let mut ks: Vec<usize> = (1..path.len()).collect();
        ks.sort_by(|&a, &b| (path[a].0 - gate.0).hypot(path[a].1 - gate.1).total_cmp(&(path[b].0 - gate.0).hypot(path[b].1 - gate.1)));
        if radius <= POST_RING
            && let Some(k) = ks.into_iter().take(40).find(|&k| self.clear_walk(path[k], gate))
        {
            return Some((k, ring, Vec::new()));
        }
        // No straight drive from its road to the gate (the owner, 2026-11-21:
        // half the posts built were passed by, the caravan camping by its
        // road far out): the whole road into town, then the way from the
        // hall to the gate.
        let mut via = Vec::new();
        if radius <= POST_RING
            && let Some(far) = self.far.as_ref().filter(|f| f.reaches(gate.0, gate.1))
            && self.nav.route(far, gate, gate, true, 0x7AD4, 0.0, &mut via)
        {
            return Some((path.len() - 1, ring, via));
        }
        let near = p.kind.radius() + radius + CARAVAN_CLEAR + 2.0;
        let mut spots: Vec<(f32, (usize, (f32, f32)))> = (0..=(POST_REACH / 15.0) as usize)
            .flat_map(|k| ROUND.iter().map(move |&(ux, uy)| (near + k as f32 * 15.0, ux, uy)))
            .map(|(off, ux, uy)| ((p.x + ux * off).floor() + 0.5, (p.y + uy * off).floor() + 0.5))
            .filter(|&at| self.open_ring(at, radius))
            .filter_map(|at| {
                let k = (1..path.len()).min_by(|&a, &b| (path[a].0 - at.0).hypot(path[a].1 - at.1).total_cmp(&(path[b].0 - at.0).hypot(path[b].1 - at.1)))?;
                // (Nearest the post first.)
                let d = (p.x - at.0).hypot(p.y - at.1);
                self.clear_walk(path[k], at).then_some((d, (k, at)))
            })
            .collect();
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        spots.first().map(|&(_, (k, at))| (k, at, Vec::new()))
    }

    /// Crown pixels within `r` of `at`, counted every third pixel.
    fn trees_in(&self, at: (f32, f32), r: f32) -> u32 {
        let w = &self.world;
        let r = r as i32;
        let mut trees = 0;
        for dy in (-r..=r).step_by(3) {
            for dx in (-r..=r).step_by(3) {
                let (x, y) = (at.0 as i32 + dx, at.1 as i32 + dy);
                if dx * dx + dy * dy <= r * r && w.inside(x, y) && w.canopy[w.idx(x as usize, y as usize)] != 0 {
                    trees += 1;
                }
            }
        }
        trees
    }

    /// Ground for a ring of `radius` at `at`: walkable, nothing built,
    /// sown or worn into a path on it, and nothing of the town's within
    /// CARAVAN_CLEAR of the ring. (Trees may stand: the wagons stand among them.)
    fn open_ring(&self, at: (f32, f32), radius: f32) -> bool {
        let w = &self.world;
        let (r, clear) = ((radius + 6.0) as i32, (radius + CARAVAN_CLEAR) as i32);
        for dy in (-clear..=clear).step_by(3) {
            for dx in (-clear..=clear).step_by(3) {
                let d2 = dx * dx + dy * dy;
                if d2 > clear * clear {
                    continue;
                }
                let (x, y) = (at.0 as i32 + dx, at.1 as i32 + dy);
                if !w.inside(x, y) {
                    return false;
                }
                let i = w.idx(x as usize, y as usize);
                if w.cover[i] != C_NONE {
                    return false;
                }
                if d2 <= r * r && (is_laid(w.ground[i]) || w.wear[i] >= 2 * WEAR_TRAMPLED || !self.open_px(x as f32 + 0.5, y as f32 + 0.5)) {
                    return false;
                }
            }
        }
        true
    }

    /// Come round its ring: its yard set out in the middle (where trees
    /// stand or not: it is crates on the ground), the fire lit and two tents
    /// pitched inside the ring, its people off to the tavern, its stay begun.
    fn make_trader_camp(&mut self) {
        let Some(c) = self.caravan.as_ref() else { return };
        let (centre, gate, pairs) = (c.centre, c.path[0], c.pairs);
        // (The last trader's yard, if still standing, is the town's to empty.)
        if let Some(old) = self.trader_yard.take()
            && let Some(b) = self.buildings.get_mut(old as usize).and_then(|b| b.as_mut())
        {
            b.trade = false;
            b.policy = [Flow::Empty; GOODS];
        }
        // (With a trading post, that is its yard.)
        let yard = Pose { mirror: false, span: 0, kind: Kind::TraderYard, x: centre.0, y: centre.1 - 8.0, dx: 0.0, dy: 1.0 };
        if let Some(y) = self.trading_post().is_none().then(|| self.place_built(yard).ok()).flatten() {
            if let Some(b) = self.buildings[y as usize].as_mut() {
                b.trade = true;
                b.policy = [Flow::Empty; GOODS];
            }
            self.trader_yard = Some(y);
        }
        // Its people step down and go to the tavern for the night; and the
        // settlers who came along with it walk on into the town. Where trees
        // stand on its ground, they all first fell them - a road camp
        // held there by day too (`Camp::hold`), the settlers its guests - and
        // then go on.
        let folk = self.next_party;
        self.spawn_group(centre.0, centre.1, pairs as u32, Some(gate));
        // (The population locked: only as many as there is room for.)
        let coming = self.room_to_come().map_or(CARAVAN_SETTLERS * pairs as u32, |room| room.min(CARAVAN_SETTLERS * pairs as u32));
        let settlers = if coming > 0 { self.next_party } else { folk };
        if coming > 0 {
            self.spawn_group(centre.0, centre.1, coming, None);
        }
        let trees = self.trees_on(centre.0, centre.1);
        if trees > 0 {
            self.camps.push(super::Camp { x: centre.0, y: centre.1, party: folk, people: 0, trees, logs: 0, guests: [settlers, 0, 0], hold: true });
            let k = self.camps.len() - 1;
            for n in self.npcs.iter_mut().filter(|n| n.party == folk || n.party == settlers) {
                let a = self.camps[k].people as f32 * 2.4;
                (n.tx, n.ty) = (centre.0 + a.cos() * 7.0, centre.1 + a.sin() * 7.0);
                self.camps[k].people += 1;
                (n.back, n.state, n.timer) = (n.state, super::npc::State::Camp, 0);
            }
        }
        let leaves = self.clock.tick + TRADER_STAY;
        if let Some(c) = self.caravan.as_mut() {
            (c.leaves, c.folk) = (leaves, folk);
        }
        self.pitch_trader_camp();
    }

    /// A trading post's fire and two tents, pitched in its ring when it is
    /// finished, to stand there for good (the owner, 2026-11-20: the trader's
    /// permanent ground); the fire is lit while a trader is camped.
    pub(super) fn pitch_post_camp(&mut self, post: Pose) {
        for p in camp_poses(post.post_ring()) {
            if self.building_at(p.x, p.y).is_none() {
                let _ = self.place_built(p);
            }
        }
    }

    /// The fire lit and two tents pitched in its ring, those not yet up -
    /// only where no tree stands (its people fell those first). A fire
    /// already standing there - a trading post's - is lit.
    fn pitch_trader_camp(&mut self) {
        let Some(c) = self.caravan.as_ref() else { return };
        let [fire_at, ..] = camp_poses(c.centre);
        if let Some(f) = self.building_at(fire_at.x, fire_at.y)
            && let Some(b) = self.buildings[f as usize].as_mut().filter(|b| b.kind() == Kind::CampFire && b.heat == 0)
        {
            b.heat = 1;
            b.pose.set_heat(&mut self.world, 255);
        }
        let Some(c) = self.caravan.as_ref() else { return };
        let centre = (c.centre.0, c.centre.1 + 8.0);
        let up = |game: &Game, kind: Kind| c.pitched.iter().filter(|&&b| game.buildings.get(b as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == kind)).count();
        let (fires, tents) = (up(self, Kind::CampFire), up(self, Kind::Tent));
        let mut pitched = Vec::new();
        let treeless = |game: &Game, p: &Pose| {
            let mut clear = true;
            p.pixels(0.0, |x, y, _, _| clear &= game.world.inside(x, y) && game.world.canopy[game.world.idx(x as usize, y as usize)] == 0);
            clear
        };
        let fire = Pose { mirror: false, span: 0, kind: Kind::CampFire, x: centre.0, y: centre.1, dx: 0.0, dy: 1.0 };
        if fires == 0
            && let Some(f) = treeless(self, &fire).then(|| self.place_built(fire).ok()).flatten()
        {
            if let Some(b) = self.buildings[f as usize].as_mut() {
                b.heat = 1;
                b.pose.set_heat(&mut self.world, 255);
            }
            pitched.push(f);
        }
        // (Either side of it: the fire's way out, to the south, kept clear.)
        if tents < 2 {
            for i in [0, 8] {
                let (ux, uy) = ROUND[i];
                let at = ((centre.0 + ux * CAMP_RING_R).floor() + 0.5, (centre.1 + uy * CAMP_RING_R).floor() + 0.5);
                let tent = Pose { mirror: false, span: 0, kind: Kind::Tent, x: at.0, y: at.1, dx: -ux, dy: -uy };
                if self.building_at(at.0, at.1).is_none()
                    && let Some(t) = treeless(self, &tent).then(|| self.place_built(tent).ok()).flatten()
                {
                    pitched.push(t);
                }
            }
        }
        if let Some(c) = self.caravan.as_mut() {
            c.pitched.extend(pitched);
        }
    }

    /// Off home: the camp struck, and the train drives on out of its ring
    /// back down its road to the map's edge.
    fn break_trader_camp(&mut self) {
        // A deal not done: the gold on account comes back; what was bought
        // and not handed over goes with it, what was not brought stays the
        // town's (the yard sends it home).
        if let Some(d) = self.deal.take() {
            self.coin += d.credit;
        }
        let Some(pitched) = self.caravan.as_mut().map(|c| std::mem::take(&mut c.pitched)) else { return };
        for b in pitched {
            if let Some(p) = self.buildings.get(b as usize).and_then(|b| b.as_ref()).map(|b| b.pose) {
                let _ = self.bulldoze(p.x, p.y);
            }
        }
        // (A trading post's fire, which stays, is let go out.)
        let [fire_at, ..] = camp_poses(self.caravan.as_ref().map_or((0.0, 0.0), |c| c.centre));
        if let Some(f) = self.building_at(fire_at.x, fire_at.y)
            && let Some(b) = self.buildings[f as usize].as_mut().filter(|b| b.kind() == Kind::CampFire)
        {
            b.heat = 0;
            b.pose.set_heat(&mut self.world, 0);
        }
        if let Some(b) = self.trader_yard.and_then(|y| self.buildings.get_mut(y as usize)).and_then(|b| b.as_mut()) {
            b.policy = [Flow::Empty; GOODS];
        }
        // (Its people go on, the clearing done or not.)
        let folk = self.caravan.as_ref().map_or(0, |c| c.folk);
        for camp in self.camps.iter_mut().filter(|c| c.hold && c.party == folk) {
            camp.hold = false;
        }
        let Some(c) = self.caravan.as_mut() else { return };
        let back: Vec<(f32, f32)> = c.path[..c.inbound].iter().rev().copied().collect();
        c.path.extend(back);
        c.measure();
        c.stop = c.lengths.last().copied().unwrap_or(0.0) + c.length();
        c.going = true;
    }

    /// A deal struck (`Command::Deal`): only while the trader is camped and
    /// no other is under way; no more sold than the town has, nor bought
    /// than the trader has left; what is bought over what is sold paid now.
    /// What it buys is set aside for the town at once.
    pub(super) fn strike_deal(&mut self, sell: &[(Cargo, u32)], buy: &[(Cargo, u32)], rare: &[(u8, u32)]) -> Result<(), &'static str> {
        if !self.caravan.as_ref().is_some_and(|c| c.camped()) {
            return Err("THE TRADER IS NOT HERE");
        }
        if self.deal.as_ref().is_some_and(|d| d.open()) {
            return Err("A DEAL IS UNDER WAY");
        }
        if sell.iter().chain(buy).all(|&(_, n)| n == 0) && rare.iter().all(|&(_, n)| n == 0) {
            return Err("NOTHING TO TRADE");
        }
        let c = self.caravan.as_ref().unwrap();
        for &(cargo, n) in sell {
            if n > 0 && (!TRADE_SELLS.contains(&cargo) || n > self.has(cargo)) {
                return Err("THE TOWN HAS NOT SO MUCH");
            }
        }
        for &(cargo, n) in buy {
            let left = TRADE_BUYS.iter().position(|&b| b == cargo).map_or(0, |k| c.wares[k]);
            if n > left {
                return Err("THE TRADER HAS NOT SO MUCH");
            }
        }
        for &(k, n) in rare {
            let left = c.rare.get(k as usize).copied().unwrap_or(0);
            let seed_known = matches!(RARES.get(k as usize), Some(Rare::Seed(crop)) if self.seeds[*crop as usize]);
            if n > left || (n > 0 && seed_known) {
                return Err("THE TRADER HAS NOT SO MUCH");
            }
        }
        let dear = self.trading_post().is_none();
        let (worth, cost) = deal_worth(sell, buy, rare, dear);
        let owed = cost.saturating_sub(worth);
        if owed > self.coin {
            return Err("NOT ENOUGH GOLD");
        }
        self.coin -= owed;
        let mut d = Deal { sell: vec![0; GOODS], sold: vec![0; GOODS], buy: vec![0; GOODS], got: vec![0; GOODS], rare: vec![0; RARES.len()], got_rare: vec![0; RARES.len()], credit: owed, dear };
        let cv = self.caravan.as_mut().unwrap();
        for &(cargo, n) in sell {
            d.sell[cargo as usize] += n;
        }
        for &(cargo, n) in buy {
            d.buy[cargo as usize] += n;
            if let Some(k) = TRADE_BUYS.iter().position(|&b| b == cargo) {
                cv.wares[k] -= n;
            }
        }
        for &(k, n) in rare {
            d.rare[k as usize] += n;
            if let Some(r) = cv.rare.get_mut(k as usize) {
                *r -= n;
            }
        }
        self.deal = Some(d);
        Ok(())
    }

    /// While camped, every so often: the deal moves on. What the haulers
    /// have brought to the yard of what is sold is taken and credited; what
    /// was bought is handed over, the dearest first, as far as the credit
    /// covers it; once all is handed over the credit is paid out. The yard
    /// is set to gather what is still to be brought and send off the rest.
    fn trade(&mut self) {
        let yard = self.trader_yard.filter(|&y| self.buildings.get(y as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.trade));
        let Some(y) = yard.or_else(|| self.trading_post()) else { return };
        let Some(mut d) = self.deal.take() else {
            self.gather_for_sale(y);
            return;
        };
        let mut traded = 0;
        // Brought: taken, and its worth credited.
        for c in TRADE_SELLS {
            let g = c as usize;
            if d.sell[g] == 0 {
                continue;
            }
            let held = self.buildings[y as usize].as_ref().map_or(0, |b| b.goods[g]);
            let taken = self.take(y, c, held.min(d.sell[g]));
            (d.sell[g], d.sold[g]) = (d.sell[g] - taken, d.sold[g] + taken);
            self.tally(c, 0, taken);
            d.credit += taken * PRICE[g];
            traded += taken;
        }
        // Handed over, the dearest first, one at a time once the credit
        // covers it (and, for goods, the yard has room): a cheaper one does
        // not go ahead of a dearer still waiting.
        let at = self.caravan.as_ref().map_or((0.0, 0.0), |c| c.centre);
        loop {
            let goods = TRADE_BUYS.iter().filter(|&&c| d.buy[c as usize] > 0).map(|&c| (asked(trader_price(c as usize), d.dear), Ok(c)));
            let rares = (0..RARES.len()).filter(|&k| d.rare[k] > 0).map(|k| (asked(RARE_PRICE[k], d.dear), Err(k)));
            let Some((price, item)) = goods.chain(rares).max_by_key(|&(p, _)| p).filter(|&(p, _)| p <= d.credit) else { break };
            let handed = match item {
                Ok(c) => {
                    let n = self.put(y, c, 1);
                    if n > 0 {
                        self.tally(c, n, 0);
                        (d.buy[c as usize], d.got[c as usize]) = (d.buy[c as usize] - 1, d.got[c as usize] + 1);
                    }
                    n > 0
                }
                Err(k) => {
                    let done = match RARES[k] {
                        Rare::Horse => {
                            self.stable_horse(at);
                            true
                        }
                        Rare::Mercenary => self.sign_mercenaries(at, 1) > 0,
                        Rare::Seed(crop) => {
                            self.seeds[crop as usize] = true;
                            true
                        }
                    };
                    if done {
                        (d.rare[k], d.got_rare[k]) = (d.rare[k] - 1, d.got_rare[k] + 1);
                    }
                    done
                }
            };
            if !handed {
                break;
            }
            d.credit -= price;
            traded += 1;
        }
        // All handed over: what is left on account is the town's.
        if d.buy.iter().chain(&d.rare).all(|&n| n == 0) {
            self.coin += d.credit;
            d.credit = 0;
        }
        if let Some(cv) = self.caravan.as_mut() {
            cv.traded += traded;
        }
        self.deal = Some(d);
        self.gather_for_sale(y);
    }

    /// What the town has of a good: in its stores, and in the hands of
    /// those carrying it between them.
    pub fn has(&self, c: Cargo) -> u32 {
        self.stock(c) + self.npcs.iter().filter(|n| n.carry > 0 && n.cargo == c).map(|n| n.carry as u32).sum::<u32>()
    }

    /// The trading post, if one stands built.
    pub fn trading_post(&self) -> Option<u16> {
        (0..self.buildings.len()).find(|&i| self.buildings[i].as_ref().is_some_and(|b| b.built && b.kind() == Kind::TradingPost)).map(|i| i as u16)
    }

    /// The trader's yard, or the trading post, set to gather what the deal
    /// still has to be brought and hold it, and to send off everything else.
    fn gather_for_sale(&mut self, y: u16) {
        let policy: Vec<Flow> = Cargo::ALL
            .iter()
            .map(|&c| {
                let g = c as usize;
                let due = self.deal.as_ref().map_or(0, |d| d.sell[g]);
                let here = self.buildings[y as usize].as_ref().map_or(0, |b| b.goods[g]);
                match () {
                    _ if due == 0 => Flow::Empty,
                    _ if here < due => Flow::Pull,
                    _ => Flow::Keep,
                }
            })
            .collect();
        // (Its flows at once, too: the haulers' refresh of flows knows only
        // the town's own kinds of store, and runs now and then.)
        if let Some(b) = self.buildings[y as usize].as_mut() {
            b.policy.copy_from_slice(&policy);
            b.flow.copy_from_slice(&policy);
        }
    }

    /// The dead strike pair `j`'s cart: with CART_BLOWS it is wrecked where it
    /// stands, its horse bolting, its share of the trader's goods lost; with
    /// every cart wrecked the trader leaves at once.
    pub(super) fn strike_cart(&mut self, j: usize, blows: u8) {
        let day = self.clock.day();
        let Some(c) = self.caravan.as_mut() else { return };
        if !c.whole(j) {
            return;
        }
        let Some(b) = c.blows.get_mut(j) else { return };
        *b = b.saturating_add(blows);
        let wrecked = *b >= CART_BLOWS;
        let at = c.at(c.along - j as f32 * CARAVAN_GAP - 11.0);
        if !wrecked {
            if let Some((p, _)) = at {
                self.hear(super::noise::Noise::Smash, p.0, p.1);
            }
            return;
        }
        let left = (c.pairs - c.lost) as u32;
        for w in c.wares.iter_mut() {
            *w -= *w / left.max(1);
        }
        c.lost += 1;
        if c.lost == c.pairs && c.camped() {
            c.leaves = self.clock.tick;
        }
        if let Some((p, heading)) = at {
            self.cart_wrecks.push(Wreck { at: p, heading, day });
            self.hear(super::noise::Noise::Smash, p.0, p.1);
        }
    }
}

/// The trader's fire and its two tents in a ring about `centre`: the fire a
/// little below the middle, a tent either side of it facing it.
pub(super) fn camp_poses(centre: (f32, f32)) -> [Pose; 3] {
    let c = (centre.0, centre.1 + 8.0);
    let tent = |i: usize| {
        let (ux, uy) = ROUND[i];
        let at = ((c.0 + ux * CAMP_RING_R).floor() + 0.5, (c.1 + uy * CAMP_RING_R).floor() + 0.5);
        Pose { mirror: false, span: 0, kind: Kind::Tent, x: at.0, y: at.1, dx: -ux, dy: -uy }
    };
    [Pose { mirror: false, span: 0, kind: Kind::CampFire, x: c.0, y: c.1, dx: 0.0, dy: 1.0 }, tent(0), tent(8)]
}
