//! The mason's (the owner, 2026-12-03; gameplay.md, *The mason*). Its masons
//! raise what a raid broke down, then mend what it damaged, then build, and
//! with none of it to do are free hands as any other. What they mend and
//! build with is carried there by whoever is free, them too, from the
//! mason's yard or a store (`plan_hauls`).

use super::building::{Building, Kind, NONE};
use super::explain::Errand;
use super::npc::{Cargo, Npc};
use super::Game;
use crate::config::*;

impl Kind {
    /// What it is mended with: of what a mason's yard keeps, the good it is
    /// built of most, and how much of it the whole building takes. None
    /// where it is built of none of them: mended with work alone.
    pub fn mended_with(self) -> Option<(Cargo, u32)> {
        self.build_costs().into_iter().filter(|&(c, n)| n > 0 && MASON_STORE.iter().any(|&(k, _)| k == c)).max_by_key(|&(_, n)| n)
    }
}

impl Building {
    /// Damaged, and still standing: not on fire, not fallen.
    pub fn hurt(&self) -> bool {
        self.built && self.burning == 0 && self.progress > 0 && self.progress < self.kind().build_work()
    }

    /// How much more of its material mending it takes, besides what has been
    /// set down for it; 0 for any other good.
    pub fn mend_needs(&self, cargo: Cargo) -> u32 {
        let Some((_, cost)) = self.kind().mended_with().filter(|&(c, _)| c == cargo && self.hurt()) else { return 0 };
        let work = self.kind().build_work();
        ((work - self.progress).saturating_sub(self.mend) * cost).div_ceil(work)
    }

    /// Can a mason set to mending it: is there material set down for it, or
    /// none needed, and room for one more?
    fn mendable(&self) -> bool {
        self.hurt() && !self.upgrading && !self.roofing && self.builders < MASON_MENDERS && (self.mend > 0 || self.kind().mended_with().is_none())
    }
}

impl Game {
    /// Sets `n` of a good down at building `i` for its mending, as much as it
    /// takes while a mason stands to do it; says how much that was.
    pub(super) fn set_down_to_mend(&mut self, i: u16, cargo: Cargo, n: u32) -> u32 {
        if self.built_of(Kind::Mason).next().is_none() {
            return 0;
        }
        let Some(Some(b)) = self.buildings.get_mut(i as usize) else { return 0 };
        let put = n.min(b.mend_needs(cargo));
        if let Some((_, cost)) = b.kind().mended_with().filter(|_| put > 0) {
            b.mend += put * b.kind().build_work() / cost;
            self.tally(cargo, 0, put);
        }
        put
    }

    /// Is there anything broken or damaged a mason could be at now?
    pub(super) fn mending_calls(&self) -> bool {
        self.hurt.iter().any(|&h| self.buildings[h as usize].as_ref().is_some_and(|b| b.mendable()) && self.safe_to_build(h))
    }

    /// A mason's errand: a breach, then what is damaged - to mend it, or to
    /// fetch what it is mended with - then, while a horse cart stands free in
    /// the yard, what a site waits for from there, then a site, then any
    /// other load a site waits for. The building to go to; None with none of
    /// these, when they do what any free hand does.
    pub(super) fn mason_errand(&mut self, n: &mut Npc) -> Option<u16> {
        // (Off to fetch a load already: that first.)
        if n.site != NONE && n.drop != NONE {
            return Some(n.site);
        }
        let was = n.site;
        self.leave_errand(n);
        n.drop = NONE;
        let at = (n.x, n.y);
        // (What they are at already counts as the nearest of its sort.)
        let far = |i: u16, b: &Building| if i == was { 0.0 } else { (b.pose.x - at.0).powi(2) + (b.pose.y - at.1).powi(2) };
        let nearest = |list: &[u16], ok: &dyn Fn(u16, &Building) -> bool| {
            let open = list.iter().filter_map(|&i| self.buildings[i as usize].as_ref().filter(|b| ok(i, b)).map(|b| (i, far(i, b))));
            open.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
        };
        let site = |i: u16, b: &Building| !b.built && b.builders < b.kind().max_builders() && (b.trees || b.stones || self.can_build(i)) && self.safe_to_build(i);
        // (What the yard holds is fetched from there, with one of its carts.)
        let yard = self.buildings.get(n.job as usize).and_then(|b| b.as_ref());
        let holds = |c: Cargo| yard.is_some_and(|b| b.goods[c as usize] > 0);
        let cart = n.cart == 2 || yard.is_some_and(|b| b.horsed && b.horses > b.builders);
        let load = |wanted: &dyn Fn(&Building) -> bool, yard_only: bool| {
            let open = self.hauls.iter().enumerate().filter(|(_, h)| h.loads > 0 && (!yard_only || holds(h.cargo)) && self.buildings[h.to as usize].as_ref().is_some_and(wanted));
            let best = open.max_by(|a, b| self.haul_worth(a.1, at, n.capacity()).total_cmp(&self.haul_worth(b.1, at, n.capacity())));
            best.map(|(k, h)| (if holds(h.cargo) { n.job } else { h.from }, k))
        };
        let (to, haul, why) = if let Some(s) = nearest(&self.sites, &|i, b| b.broken && site(i, b)) {
            (s, None, Errand::Build)
        } else if let Some(h) = nearest(&self.hurt, &|i, b| b.mendable() && self.safe_to_build(i)) {
            (h, None, Errand::Mend)
        } else if let Some((from, k)) = load(&|b| b.hurt(), false) {
            (from, Some(k), Errand::MendLoad)
        } else if let Some((from, k)) = cart.then(|| load(&|b| !b.built, true)).flatten() {
            (from, Some(k), Errand::Haul)
        } else if let Some((s, k)) = self.star_errand(n) {
            (s, k, Errand::Star)
        } else if let Some(s) = nearest(&self.sites, &site) {
            (s, None, Errand::Build)
        } else if let Some((from, k)) = load(&|b| !b.built, false) {
            (from, Some(k), Errand::Haul)
        } else {
            return None;
        };
        self.take_on(n, to, haul, why);
        // (A horse cart takes all of it: nobody else need set out for it.)
        if let Some(h) = haul.filter(|_| cart && to == n.job).map(|k| &mut self.hauls[k]) {
            (h.loads, h.amount) = (0, 0);
        }
        Some(to)
    }

    /// The horse carts out, less the workplaces' own (`Kind::own_cart`): those
    /// have horses of their own, which are not the spare ones the rest are
    /// drawn by.
    pub(super) fn horse_carts_out(&self) -> u32 {
        let own = [Kind::Mason, Kind::FireBrigade, Kind::Mine, Kind::CoalMine, Kind::IronMine, Kind::SulphurMine];
        self.carts_out[1].saturating_sub(own.into_iter().flat_map(|k| self.built_of(k)).map(|(_, b)| b.carts_out as u32 + b.cart_away as u32).sum())
    }

    /// A mason setting out from the yard with a load takes one of its horse
    /// carts, while a horse fed today is there to draw it.
    pub(super) fn take_mason_cart(&mut self, n: &mut Npc) {
        let Some(b) = self.buildings.get_mut(n.job as usize).and_then(|b| b.as_mut()).filter(|b| b.kind() == Kind::Mason && b.horsed && b.horses > 0) else { return };
        if n.cart != 0 || n.at != n.job {
            return;
        }
        b.horses -= 1;
        b.carts_out += 1;
        self.carts_out[1] += 1;
        (n.cart, n.mine_cart) = (2, n.job);
    }
}
