//! Villagers with bows (the owner, 2026-11-23): every grown villager but
//! the town's guard fetches a bow while the town has bows to spare - more
//! than the garrisons' reserve wants - and keeps it, with VILLAGER_ARROWS
//! arrows, fetched again once all are shot. One of the dead within
//! BOW_RANGE, they stand and shoot (`State::Shoot`) till it is down, out of
//! range, or the arrows are gone - or till one comes within VILLAGER_RUN;
//! then they go on as any villager does - which, with the dead near, is a
//! run for shelter.

use super::building::NONE;
use super::noise::Noise;
use super::npc::{Cargo, Npc, State};
use super::war::Arrow;
use super::*;

/// The two kinds of arrows, the better first, and whether iron-headed.
const HEADS: [(Cargo, bool); 2] = [(Cargo::Arrows, true), (Cargo::WoodArrows, false)];

impl Game {
    /// Bows the town can hand its villagers: those it holds beyond the
    /// garrisons' reserve (`arm_wants`) and what recruits are on their way
    /// to fetch - and no more than lie where a villager may take one (not
    /// in a garrison's store).
    pub fn spare_bows(&self) -> u32 {
        let want = self.arm_wants(Kind::Arrowsmith).into_iter().find(|&(c, _)| c == Cargo::Bows).map_or(0, |(_, w)| w);
        let over = self.stock(Cargo::Bows).saturating_sub(want + self.kit_claimed(Cargo::Bows));
        over.min(self.kit_sources(Cargo::Bows, NONE).map(|(_, have)| have).sum())
    }

    /// Counts the grown villagers who take up a bow: without one, and with
    /// one (`Game::bowmen`).
    pub(super) fn count_bowmen(&mut self) {
        let day = self.clock.day();
        let (mut without, mut with) = (0, 0);
        for n in self.npcs.iter().filter(|n| self.bowman(n, day)) {
            if n.bow { with += 1 } else { without += 1 }
        }
        self.bowmen = (without, with);
    }

    /// What an arrowsmith makes for the villagers once the garrisons want
    /// nothing more (the owner, 2026-11-23: soldiers first): a bow for each
    /// who has none, over and above the garrisons' reserve; and arrows to
    /// refill every villager's quiver once (VILLAGER_ARROWS each), over and
    /// above what the garrisons want. Nothing from any other smith.
    pub(super) fn villager_arms(&self, smith: Kind) -> Vec<(Cargo, u32)> {
        if smith != Kind::Arrowsmith || self.bowmen == (0, 0) {
            return Vec::new();
        }
        let (without, with) = self.bowmen;
        let wants = self.arm_wants(smith);
        let want = |c: Cargo| wants.iter().filter(|&&(k, _)| k == c || (Cargo::QUIVER.contains(&k) && Cargo::QUIVER.contains(&c))).map(|&(_, w)| w).sum::<u32>();
        let sheaves = (with * VILLAGER_ARROWS as u32).div_ceil(ARROW_SHEAF);
        // (Iron-headed while there is iron, as the garrisons' are.)
        let arrows = if self.iron_spare() > 0 { Cargo::Arrows } else { Cargo::WoodArrows };
        vec![(Cargo::Bows, want(Cargo::Bows) + without + self.kit_claimed(Cargo::Bows)), (arrows, want(Cargo::Arrows) + sheaves)]
    }

    /// Whether a bow is to be made for a villager while the garrisons still
    /// want arrows (`Game::armament_of`): the garrisons' bows all there,
    /// villagers without one, fewer spare than they, and room in the stores.
    pub(super) fn villager_bow_due(&self) -> bool {
        let garrisons = self.arm_wants(Kind::Arrowsmith).into_iter().find(|&(c, _)| c == Cargo::Bows).map_or(0, |(_, w)| w);
        let held = self.stock(Cargo::Bows);
        self.bowmen.0 > 0 && held >= garrisons && held < garrisons + self.bowmen.0 + self.kit_claimed(Cargo::Bows) && held < self.capacity(Cargo::Bows)
    }

    /// Whether this villager takes up a bow: a grown villager of the town,
    /// with a home, not of the town's guard.
    fn bowman(&self, n: &Npc, day: u32) -> bool {
        n.adult(day) && !n.guest && n.home != NONE && self.hall.is_none_or(|h| n.job != h)
    }

    /// Where this villager goes for a bow (true), or for arrows for theirs
    /// (false), if they are due one: the nearest place one lies - a store
    /// (not a garrison's) or the arrowsmith's shelf; for arrows, a half
    /// sheaf left at a store first.
    pub(super) fn bow_errand(&self, n: &Npc, day: u32) -> Option<(u16, bool)> {
        if !self.bowman(n, day) {
            return None;
        }
        let near = |i: u16| self.buildings.get(i as usize).and_then(|b| b.as_ref()).map_or(f32::MAX, |b| (b.pose.x - n.x).hypot(b.pose.y - n.y));
        let nearest = |at: Vec<u16>| at.into_iter().min_by(|&a, &b| near(a).total_cmp(&near(b)));
        if !n.bow {
            if self.spare_bows() == 0 {
                return None;
            }
            return nearest(self.kit_sources(Cargo::Bows, NONE).map(|(i, _)| i).collect()).map(|i| (i, true));
        }
        if n.arrows > 0 {
            return None;
        }
        // (Iron-headed ones wherever they lie, before any wooden.)
        let at = HEADS.into_iter().find_map(|(c, iron)| {
            let halves = self.half_sheaves.iter().filter(|&&(i, half)| half == iron && self.serves_villagers(i)).map(|&(i, _)| i).collect();
            nearest(halves).or_else(|| nearest(self.kit_sources(c, NONE).map(|(i, _)| i).collect()))
        })?;
        Some((at, false))
    }

    /// At a store or the arrowsmith's: a bow, if they are due one and one
    /// lies here to spare; arrows for an empty quiver - half a sheaf left
    /// here, else a sheaf opened and half of it left, iron-headed before
    /// wooden. A quiver of wooden ones is changed for iron-headed at a store
    /// that has them (the owner, 2026-12-03).
    pub(super) fn arm_villager(&mut self, n: &mut Npc, day: u32) {
        if n.at == NONE || !self.bowman(n, day) {
            return;
        }
        // (Only where a villager may take one: never from a garrison's store.)
        let here = |game: &Game, c: Cargo| game.kit_sources(c, NONE).any(|(i, _)| i == n.at);
        if !n.bow && self.spare_bows() > 0 && here(self, Cargo::Bows) && self.take_kit(n.at, Cargo::Bows) {
            n.bow = true;
        }
        let store = self.serves_villagers(n.at);
        let change = n.arrows == VILLAGER_ARROWS && n.iron_arrows == 0 && store;
        if !n.bow || n.arrows > 0 && !change {
            return;
        }
        for (c, iron) in HEADS.into_iter().filter(|&(_, iron)| iron || !change) {
            if let Some(k) = self.half_sheaves.iter().position(|&h| h == (n.at, iron) && store) {
                self.half_sheaves.swap_remove(k);
            } else if here(self, c) && self.take_kit(n.at, c) {
                // (The rest of the sheaf left here, for the next - at a store.)
                if store {
                    self.half_sheaves.push((n.at, iron));
                }
            } else {
                continue;
            }
            if change {
                self.put_arrows(n.at, 0, VILLAGER_ARROWS);
            }
            (n.arrows, n.iron_arrows) = (VILLAGER_ARROWS, if iron { VILLAGER_ARROWS } else { 0 });
            return;
        }
    }

    /// A store whose arrows a villager may take: not a garrison's.
    fn serves_villagers(&self, i: u16) -> bool {
        self.keeps_stock(i) && !self.kind_of(i).is_some_and(super::war::is_garrison)
    }

    /// Half sheaves of arrows, iron-headed and wooden, left at a store for
    /// the next villager; two of a kind there are a sheaf again. (Fewer
    /// arrows than a half sheaf are not worth keeping.)
    pub(super) fn put_arrows(&mut self, store: u16, iron: u8, wooden: u8) {
        for (c, half) in HEADS {
            if (if half { iron } else { wooden }) < VILLAGER_ARROWS {
                continue;
            }
            match self.half_sheaves.iter().position(|&h| h == (store, half)) {
                Some(k) => {
                    self.half_sheaves.swap_remove(k);
                    self.put_whole(store, c, 1);
                }
                None => self.half_sheaves.push((store, half)),
            }
        }
    }

    /// With a bow and arrows and one of the dead within BOW_RANGE, a
    /// villager stands to shoot (`State::Shoot`) - not from indoors, nor
    /// from the bucket line or a hauler's cart of the dead, nor one of the
    /// town's guard.
    pub(super) fn takes_aim(&self, n: &mut Npc) -> bool {
        // (One taken into the town's guard since keeps the bow, but the
        // watch fights with the sword.)
        if !self.bowman(n, self.clock.day()) || !n.bow || n.arrows == 0 || matches!(n.state, State::Fire | State::Hide | State::Home | State::Tent) || !n.visible() {
            return false;
        }
        // (Not with one too close already: they run.)
        if self.nearest_dead(n.x, n.y, BOW_RANGE, true).is_none() || self.nearest_dead(n.x, n.y, VILLAGER_RUN, true).is_some() {
            return false;
        }
        (n.state, n.path, n.next, n.timer) = (State::Shoot, Vec::new(), 0, 0);
        true
    }

    /// One tick of a villager standing to shoot: turned to the nearest of
    /// the dead in range, an arrow every SHOOT_TICKS. False once there is
    /// none in range, no arrow left, or one come within VILLAGER_RUN: they
    /// go on as before (and so run for shelter, `take_fright`).
    pub(super) fn shoot(&mut self, n: &mut Npc) -> bool {
        if n.arrows == 0 || self.nearest_dead(n.x, n.y, VILLAGER_RUN, true).is_some() {
            return false;
        }
        let Some(k) = self.nearest_dead(n.x, n.y, BOW_RANGE, true) else { return false };
        n.look = (self.skeletons[k].x, self.skeletons[k].y);
        if !(self.clock.tick + n.id as u64).is_multiple_of(SHOOT_TICKS as u64) {
            return true;
        }
        let target = self.lead(k, (n.x, n.y), ARROW_SPEED);
        let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * ARROW_SPREAD;
        let (ax, ay) = (target.0 + spread(&mut self.rng), target.1 + spread(&mut self.rng));
        let d = (ax - n.x).hypot(ay - n.y).max(0.01);
        let left = (d / ARROW_SPEED).ceil() as u16;
        let iron = n.iron_arrows > 0;
        // (Villagers, no soldiers: their ale is for their work.)
        self.arrows_flying.push(Arrow { x: n.x, y: n.y, vx: (ax - n.x) / left as f32, vy: (ay - n.y) / left as f32, left, iron, bolt: false, more: 0.0, shell: false, thunder: false, from: super::building::NONE, by: None });
        self.hear(Noise::Bow, n.x, n.y);
        n.arrows -= 1;
        n.iron_arrows -= iron as u8;
        true
    }
}
