//! Supply carts (the owner, 2026-12-16: "horse cart to actually restocks
//! armies in the field if they can access them without too much danger"):
//! a company of bowmen out in the field, its quivers half empty and no store
//! with arrows within its run (`ARROW_RUN`), is sent a horse cart of arrows
//! by a hauler - one cart to a company at a time, all on its own. The hauler
//! takes a horse cart at their hauler's, loads arrows at the store with them
//! nearest the company (iron-headed if it has any, else wooden: any arrows
//! are better than none), drives out to a spot behind the company's line and
//! waits there; the bowmen low on arrows walk to it and fill their quivers
//! (`Duty::ToCart`). It goes only while the way and the spot are clear of
//! the dead, and turns back once they come within a bow's range of it, the
//! company goes in or moves off, every quiver is full or the cart is empty;
//! what is left on it is carried back into a store.

use super::building::NONE;
use super::npc::{Cargo, Npc, State};
use super::war::Arm;
use super::Game;
use crate::config::*;

/// A hauler's supply run (`Npc::supply`, while `State::Supply`): the
/// company, where the cart is to stand, the store it loads at, the tick it
/// set out, and how far it has got.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Supply {
    pub company: u32,
    pub stop: (f32, f32),
    pub store: u16,
    pub since: u64,
    pub leg: Leg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Leg {
    /// To their hauler's for a horse cart.
    ToCart,
    /// To the store, for the arrows.
    ToStore,
    /// Out to the company.
    Out,
    /// Standing behind its line while its bowmen fill their quivers.
    Parked,
}

impl Game {
    /// The hauler out with a supply cart for company `company`, if any (on
    /// any leg of the way).
    pub fn supply_cart_of(&self, company: u32) -> Option<&Npc> {
        self.npcs.iter().find(|n| n.state == State::Supply && n.supply.is_some_and(|s| s.company == company))
    }

    /// The supply carts standing by their companies with arrows on them:
    /// the company, the hauler's id and where the cart stands. Made once a
    /// tick, before the soldiers' turn (`Game::carts_parked`).
    pub(super) fn parked_carts(&self) -> Vec<(u32, u32, (f32, f32))> {
        self.npcs
            .iter()
            .filter(|n| n.state == State::Supply && n.carry > 0 && Cargo::QUIVER.contains(&n.cargo))
            .filter_map(|n| n.supply.filter(|s| s.leg == Leg::Parked).map(|s| (s.company, n.id, (n.x, n.y))))
            .collect()
    }

    /// A store a bowman may run to for arrows (`quiver_store`'s): built, a
    /// store, not a tower's or a ballista's.
    fn gives_arrows(&self, i: usize) -> Option<(f32, f32)> {
        let b = self.buildings.get(i)?.as_ref().filter(|b| b.built && b.kind().is_store() && !super::war::crew_post(b.kind()) && Cargo::QUIVER.iter().any(|&c| b.goods[c as usize] > 0))?;
        Some(b.door_px())
    }

    /// Company `k`'s bowmen: the arrows in their quivers, and how many of
    /// them there are.
    fn company_quivers(&self, k: usize) -> (u32, u32) {
        let c = &self.companies[k];
        self.soldiers.iter().filter(|s| s.company == c.id && s.arm.bow()).fold((0, 0), |(a, n), s| (a + s.arrows as u32, n + 1))
    }

    /// The sheaves that fill company `k`'s quivers: each bowman's by the
    /// whole sheaf, as a quiver is filled (`quiver_from`).
    fn sheaves_wanted(&self, k: usize) -> u32 {
        let c = &self.companies[k];
        self.soldiers.iter().filter(|s| s.company == c.id && s.arm.bow()).map(|s| ARROWS_CARRIED.saturating_sub(s.arrows as u32).div_ceil(ARROW_SHEAF)).sum()
    }

    /// Where a supply cart stands for company `k`: SUPPLY_BEHIND behind the
    /// middle of its front line, or nearer, on open ground - and none of the
    /// dead within SUPPLY_CLEAR of it.
    fn supply_stop(&self, k: usize) -> Option<(f32, f32)> {
        let c = &self.companies[k];
        let (fx, fy) = c.facing;
        let len = (fx * fx + fy * fy).sqrt().max(1e-3);
        let (bx, by) = (-fx / len, -fy / len);
        [1.0, 0.75, 0.5, 0.25].into_iter().map(|f| (c.anchor.0 + bx * SUPPLY_BEHIND * f, c.anchor.1 + by * SUPPLY_BEHIND * f)).find(|&p| self.open_px(p.0, p.1) && !self.dead_near(p.0, p.1, SUPPLY_CLEAR))
    }

    /// Every SUPPLY_CHECK ticks: a cart sent to each company of bowmen out
    /// in the field that wants one and has none coming (see the top).
    pub(super) fn send_supply_carts(&mut self) {
        for k in 0..self.companies.len() {
            let c = &self.companies[k];
            if c.arm != Arm::Bow || !c.out || !c.formed || c.marching || self.clock.tick < c.supply_after || self.supply_cart_of(c.id).is_some() {
                continue;
            }
            let (held, bowmen) = self.company_quivers(k);
            if bowmen == 0 || held * 2 > bowmen * ARROWS_CARRIED {
                continue;
            }
            let (id, home, anchor) = (c.id, c.home, c.anchor);
            // (A store within its bowmen's run: they go to it themselves.)
            if (0..self.buildings.len()).filter_map(|i| self.gives_arrows(i)).any(|d| (d.0 - anchor.0).hypot(d.1 - anchor.1) <= ARROW_RUN) {
                continue;
            }
            let Some(stop) = self.supply_stop(k) else { continue };
            // The store with arrows nearest the stop that gives them out: not
            // another company's own kit (a garrison's, a camp's), but its own
            // garrison's, the armories and arrow supplies, and the town's.
            let own_kit = |i: usize, kind: super::building::Kind| i != home as usize && kind.is_military() && !matches!(kind, super::building::Kind::Armory | super::building::Kind::ArrowSupply);
            let Some((store, door)) = (0..self.buildings.len())
                .filter_map(|i| Some((i, self.gives_arrows(i)?)))
                .filter(|&(i, _)| self.buildings[i].as_ref().is_some_and(|b| !own_kit(i, b.kind())))
                .min_by(|a, b| (a.1 .0 - stop.0).hypot(a.1 .1 - stop.1).total_cmp(&(b.1 .0 - stop.0).hypot(b.1 .1 - stop.1)))
            else {
                continue;
            };
            // (The straight way from the store clear of the dead: the road
            // taken is looked at once it is known, `supply_run`.)
            if !self.way_clear(door, stop) {
                continue;
            }
            let day = self.clock.day();
            let Some(driver) = self
                .npcs
                .iter()
                .enumerate()
                .filter(|(_, n)| {
                    self.kind_of(n.job) == Some(super::building::Kind::Logistics)
                        && n.adult(day)
                        && n.carry == 0
                        && n.mine_cart == NONE
                        && n.supply.is_none()
                        && !matches!(n.state, State::Fire | State::Flee | State::Hide | State::Gone | State::Arrive | State::Leave | State::Camp | State::Supply)
                        && (n.cart == 2 || self.horse_free(n.job))
                        && !self.dead_near(n.x, n.y, FEAR_RADIUS)
                })
                .min_by(|a, b| (a.1.x - door.0).hypot(a.1.y - door.1).total_cmp(&(b.1.x - door.0).hypot(b.1.y - door.1)))
                .map(|(i, _)| i)
            else {
                continue;
            };
            let mut npcs = std::mem::take(&mut self.npcs);
            let n = &mut npcs[driver];
            self.leave_errand(n);
            n.drop = NONE;
            if n.state == State::Home
                && let Some(Some(h)) = self.buildings.get(n.home as usize)
            {
                (n.x, n.y) = h.door_px();
            }
            let leg = if n.cart == 2 { Leg::ToStore } else { Leg::ToCart };
            let to = if leg == Leg::ToStore { store as u16 } else { n.job };
            if self.route_hub(n, to) {
                Game::walk_to_end(n);
                n.state = State::Supply;
                n.supply = Some(Supply { company: id, stop, store: store as u16, since: self.clock.tick, leg });
                n.doze = None;
            }
            self.npcs = npcs;
        }
    }

    /// One tick of a supply run (`State::Supply`). False: it is over, and
    /// the hauler goes back to their own work.
    pub(super) fn supply_run(&mut self, n: &mut Npc) -> bool {
        let Some(mut sup) = n.supply else { return false };
        let company = self.companies.iter().position(|c| c.id == sup.company && c.out && c.formed);
        let looks = (self.clock.tick + n.id as u64).is_multiple_of(10);
        // Over: the company in, gone or moved off; the dead near the cart;
        // out too long; at its spot with nothing left on it or every quiver full.
        let moved = company.is_some_and(|k| {
            let a = self.companies[k].anchor;
            (a.0 - sup.stop.0).hypot(a.1 - sup.stop.1) > ARROW_RUN
        });
        let done = sup.leg == Leg::Parked && looks && (n.carry == 0 || company.is_some_and(|k| {
            let (held, bowmen) = self.company_quivers(k);
            held >= bowmen * ARROWS_CARRIED
        }));
        if company.is_none() || moved || done || self.clock.tick > sup.since + SUPPLY_WAIT as u64 || (looks && self.dead_near(n.x, n.y, BOW_RANGE)) {
            return self.end_supply(n);
        }
        if n.next < n.path.len() {
            let snow = self.clock.snow() > 0.5;
            self.walk(n, snow);
            return true;
        }
        if (n.tx - n.x).hypot(n.ty - n.y) > 1.0 {
            self.drift(n, NPC_SPEED);
            return true;
        }
        match sup.leg {
            // At their hauler's: a horse cart for a hand cart, and on to the store.
            Leg::ToCart => {
                n.at = n.job;
                if n.cart == 1 {
                    self.return_cart(n, n.job);
                }
                self.take_cart(n, n.job, true);
                if n.cart != 2 || !self.route_hub(n, sup.store) {
                    return self.end_supply(n);
                }
                Game::walk_to_end(n);
                sup.leg = Leg::ToStore;
            }
            // At the store: as many sheaves as the company's quivers lack, as
            // many as the cart takes - iron-headed if there are any, else
            // wooden. Then out, if the road there is clear.
            Leg::ToStore => {
                n.at = sup.store;
                let k = company.unwrap_or_default();
                let want = self.sheaves_wanted(k).min(n.capacity()).min(u8::MAX as u32);
                let cargo = if self.held_at(sup.store, Cargo::Arrows) > 0 { Cargo::Arrows } else { Cargo::WoodArrows };
                let got = self.take(sup.store, cargo, want);
                if got == 0 {
                    return self.end_supply(n);
                }
                n.take_load(cargo, got as u8);
                self.route_to_point(n, sup.stop);
                if n.path.iter().step_by(4).any(|p| self.dead_near(p.0, p.1, FEAR_RADIUS)) {
                    return self.end_supply(n);
                }
                (n.tx, n.ty) = sup.stop;
                sup.leg = Leg::Out;
            }
            Leg::Out => {
                n.at = NONE;
                if let Some(k) = company {
                    n.look = self.companies[k].anchor;
                }
                sup.leg = Leg::Parked;
            }
            Leg::Parked => {}
        }
        n.supply = Some(sup);
        true
    }

    /// A supply run over: what is left on the cart is carried into the
    /// store nearest (the one it was loaded at first, if it stands), and the
    /// hauler back to their work. False if nothing is left to carry.
    fn end_supply(&mut self, n: &mut Npc) -> bool {
        let Some(sup) = n.supply.take() else { return false };
        n.state = State::Wait;
        if sup.leg != Leg::Parked {
            let until = self.clock.tick + SUPPLY_REST;
            if let Some(c) = self.companies.iter_mut().find(|c| c.id == sup.company) {
                c.supply_after = until;
            }
        }
        if n.carry == 0 {
            return false;
        }
        let near = |g: &Game, i: usize| g.buildings[i].as_ref().filter(|b| b.built && b.kind().is_store() && !super::war::crew_post(b.kind())).map(|b| (b.pose.x - n.x).hypot(b.pose.y - n.y));
        let back = if near(self, sup.store as usize).is_some() {
            Some(sup.store)
        } else {
            (0..self.buildings.len()).filter_map(|i| Some((near(self, i)?, i as u16))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i)| i)
        };
        if let Some(store) = back
            && self.route_hub(n, store)
        {
            n.state = State::ToStore;
            Game::walk_to_end(n);
            return true;
        }
        false
    }

    /// Where a way just found ends is where the hauler makes for.
    fn walk_to_end(n: &mut Npc) {
        (n.tx, n.ty) = n.path.last().copied().unwrap_or((n.x, n.y));
    }

    /// The way to a spot in the open: straight if nothing is in the way,
    /// else as a bucket line's (`route_to_line`), else by the hall.
    fn route_to_point(&mut self, n: &mut Npc, spot: (f32, f32)) {
        self.route_to_line(n, spot);
        if n.path.is_empty() && !self.line_open((n.x, n.y), spot) {
            let mut path = Vec::new();
            if self.way_by_hall((n.x, n.y), spot, n.id, CART_STRAY, &mut path) {
                (n.path, n.next) = (path, 0);
            }
        }
    }
}
