//! Logistics: what each store gathers and what it sends away, and the loads
//! that gives the haulers to move.
//!
//! Every store has a setting for every good it keeps (`Flow`). Left on
//! `Auto`, it follows from what stands around the store: a good is pulled to
//! the store nearest those who use it, and emptied from a store that only has
//! its makers near. One with targets (`Kind::has_targets`) is always on
//! `Auto`: the player sets which goods it takes (`Building::barred`) and how
//! much of each it is to hold (`Building::targets`) instead. `plan_hauls`
//! turns it all into loads, and anyone with free hands takes the nearest
//! (`Game::claim_errand`).

use super::building::{Building, Flow, Kind, NONE};
use super::npc::Cargo;
use super::Game;
use crate::config::*;
use std::collections::HashMap;

/// Loads to carry from a store to another store, or to a workshop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Haul {
    pub from: u16,
    pub to: u16,
    pub cargo: Cargo,
    /// Loads nobody has set out for yet.
    pub loads: u8,
    /// Someone stands idle for want of it: taken before nearer loads.
    pub urgent: bool,
    /// How much is wanted in all (not yet set out for): a hauler weighs it
    /// against the walk (`Game::claim_errand`).
    pub amount: u32,
    /// By the player's hand: up to a store's target (unless urgent),
    /// or a barred good out of one.
    pub asked: bool,
}

/// The kinds of store there are: a building looks to the nearest of each.
const STORE_KINDS: [Kind; 4] = [Kind::TownHall, Kind::Warehouse, Kind::StorageYard, Kind::Yard];

/// What households eat as it comes. A store among houses is short of food
/// when it is short of all of these together, not of each.
const READY_FOOD: [Cargo; 5] = [Cargo::Food, Cargo::Bread, Cargo::Fish, Cargo::Meat, Cargo::Potatoes];

/// The rune stones a bomb forge keeps in hand while it makes thunder shells.
const THUNDER_RUNES_HELD: u32 = 2;

/// What a building that is no store keeps on hand of what it uses up, and
/// how much: haulers bring it from the stores and set it down there, and it
/// is used from there alone. A site keeps the wood and stone for its next
/// stretch of work.
pub fn supplies(b: &Building) -> Vec<(Cargo, u32)> {
    // The wood or tiles for a house's new roof.
    if b.built && b.roofing && b.kind().is_home() {
        return super::homes::roof_needs(b);
    }
    use Cargo::*;
    let load = CARRY_MAX as u32;
    if !b.built {
        let work = b.pose.build_work().max(1);
        let left = |cost: u32| cost - b.progress.min(work) * cost / work;
        return b.pose.build_costs().into_iter().map(|(c, cost)| (c, left(cost))).filter(|&(_, n)| n > 0).map(|(c, n)| (c, n.min(3 * load))).collect();
    }
    // Hay for its horses: their only feed (a mine's eat MINE_HAY_PER_HORSE).
    let horses = |most: u32| if most > 0 { vec![(Hay, 2 + 2 * most)] } else { Vec::new() };
    let mine_horses = || horses((HORSES_PER_MINE + MINE_CART_HORSES) * MINE_HAY_PER_HORSE);
    // Switched off (`Building::disabled`): only its horses' hay.
    if b.disabled {
        return match b.kind() {
            k if k.quarries().is_some() => mine_horses(),
            Kind::Stable | Kind::Farm => horses(b.horses as u32),
            Kind::FireBrigade => horses(BRIGADE_HORSES),
            Kind::Mason => horses(MASON_HORSES),
            _ => Vec::new(),
        };
    }
    let mut v = match b.kind() {
        Kind::FirePit => vec![(Wood, 6)],
        // (An evening's: a mug for each of its 24 seats.)
        Kind::Alehouse => vec![(Ale, 4 * load)],
        // (A stack of each thing it brews from: the owner, 2026-12-03.)
        Kind::Brewery => super::npc::BREWS.iter().map(|&(c, need)| (c, b.day_units(need, BREW_TICKS))).chain([(Barrels, b.day_units(1, BREW_TICKS))]).collect(),
        // A day's work of each (`Building::day_units`, the owner,
        // 2026-11-23): a smith's at its hungriest - swords for the
        // weaponsmith's iron and coal, arrows for the arrowsmith's. (Coal
        // for the forge once there is iron to forge, so the furnaces are not
        // left without.)
        // (And a day's leather for mail, since 2026-12-02.)
        Kind::Weaponsmith if b.goods[Iron as usize] >= 2 => vec![(Iron, b.day_units(2, SWORD_TICKS)), (Coal, b.day_units(1, SWORD_TICKS)), (Leather, b.day_units(MAIL_LEATHER, MAIL_TICKS))],
        Kind::Weaponsmith => vec![(Iron, b.day_units(2, SWORD_TICKS)), (Leather, b.day_units(MAIL_LEATHER, MAIL_TICKS))],
        // (And wooden arrows, to be given iron heads: `Game::supplies_at`.)
        Kind::Arrowsmith => vec![(Iron, b.day_units(1, ARROW_TICKS)), (WoodArrows, WOOD_ARROWS_HELD)],
        // Leather for its coats.
        Kind::Weaver => vec![(Leather, b.day_units(1, COAT_TICKS))],
        Kind::Smelter => vec![(Coal, b.day_units(SMELT_BATCH as u32, SMELT_TICKS * SMELT_BATCH as u32))],
        Kind::Bakery => vec![(Coal, b.day_units(BAKE_COAL, BAKE_TICKS))],
        Kind::Tannery => vec![(Wood, b.day_units(1, TAN_TICKS))],
        Kind::TileKiln => vec![(Coal, b.day_units(1, TILE_TICKS))],
        // The black powder workshops: a day's coal and barrels; a day's
        // powder; the wood and coal of CANNON_HELD cannons.
        Kind::PowderMaker => vec![(Coal, b.day_units(POWDER_COAL, POWDER_TICKS)), (Barrels, b.day_units(1, POWDER_TICKS))],
        Kind::BombForge => vec![(Powder, b.day_units(1, SHELL_TICKS)), (RuneStones, if b.making == ThunderShells { THUNDER_RUNES_HELD } else { 0 })],
        Kind::CannonMaker => vec![(Wood, CANNON_HELD * CANNON_WOOD), (Coal, CANNON_HELD * CANNON_COAL)],
        // (A stone circle: a day's stone.)
        Kind::StoneCircle => vec![(Stone, b.day_units(1, INFUSE_TICKS))],
        Kind::Stable => horses(b.horses as u32),
        // (And its horses' hay.)
        Kind::Mason => MASON_STORE.into_iter().chain(horses(MASON_HORSES)).collect(),
        k if k.quarries().is_some() => mine_horses(),
        // A fire brigade's wagon horse.
        Kind::FireBrigade => horses(BRIGADE_HORSES),
        // A mass grave's cart horse (since 2026-11-27).
        Kind::Farm => {
            let mut v = horses(b.horses as u32);
            if let Some(s) = b.sweep.as_ref() {
                if s.fencing() {
                    v.push((Wood, 4));
                }
            }
            v
        }
        _ => Vec::new(),
    };
    // Tools for the farmers, foresters and miners: TOOLS_PER_JOB a place,
    // so there are spares when one wears out.
    if b.kind().uses_tools() {
        v.push((Tools, TOOLS_PER_JOB * b.jobs() as u32));
    }
    // A workshop's hand cart, from the carpenter's, while it has none (one
    // out with a worker is still its own).
    if b.kind().fetches() && !b.cart_away {
        v.push((Carts, 1));
    }
    v
}

/// The pigs' feed a building keeps on hand, of all kinds together
/// (`npc::PIG_FEED`): a few days' worth for a pig farm's herd or a farm's
/// pig pen; 0 where no pigs are kept.
pub fn pig_feed(b: &Building) -> u32 {
    if !b.built {
        return 0;
    }
    match b.kind() {
        Kind::PigFarm => 3 * (b.flock as u32).div_ceil(2).max(1),
        Kind::Farm => b.sweep.as_ref().filter(|s| s.fenced && s.animals == crate::world::PIGS).map_or(0, |s| 3 * (s.herd as u32 * 3).div_ceil(5).max(1)),
        _ => 0,
    }
}

/// What a building uses up of the goods kept in stores, and what it makes.
pub fn trades(b: &Building) -> (&'static [Cargo], &'static [Cargo]) {
    use Cargo::*;
    if !b.built {
        // (Each kind's list made once: whichever of `Kind::build_costs` it takes.)
        static SITES: [std::sync::OnceLock<Vec<Cargo>>; super::building::KINDS] = [const { std::sync::OnceLock::new() }; super::building::KINDS];
        let takes = SITES[b.kind() as usize].get_or_init(|| b.kind().build_costs().into_iter().filter(|&(_, n)| n > 0).map(|(c, _)| c).collect());
        return (takes, &[]);
    }
    match b.kind() {
        Kind::House | Kind::TownHouse => (&[Food, Bread, Fish, Meat, Potatoes, Wood, Coal], &[]),
        Kind::Market => (&[Food, Bread, Fish, Meat, Potatoes], &[]),
        Kind::Alehouse => (&[Ale], &[]),
        Kind::FirePit => (&[Wood], &[]),
        Kind::Mill => (&[Grain], &[Flour]),
        Kind::Bakery => (&[Flour, Coal], &[Bread]),
        Kind::MushroomFarm => (&[Wood], &[Food]),
        Kind::Smithy => (&[Iron], &[Tools]),
        Kind::Smelter => (&[IronOre, Coal], &[Iron]),
        Kind::CharcoalBurner => (&[], &[Coal]),
        Kind::Brewery => (&[Honey, Grain, Potatoes, Barrels], &[Ale]),
        Kind::Carpenter => (&[Wood], &[Barrels, Carts, HorseCarts]),
        Kind::Weaponsmith => (&[Wood, Iron, Coal], &[Shields, Swords, Mail]),
        Kind::Woodwright => (&[Wood], &[WoodSpears, WoodShields]),
        Kind::Leatherworker => (&[Leather], &[LeatherArmour]),
        Kind::Spinner => (&[Wool, Hemp], &[Yarn]),
        Kind::Weaver => (&[Yarn, Leather], &[Clothes, Coats]),
        Kind::ClayPit => (&[], &[Clay]),
        Kind::TileKiln => (&[Clay, Coal], &[RoofTiles]),
        Kind::SheepFarm => (&[], &[Wool, Meat, Hides]),
        Kind::PigFarm => (&[Grain, Potatoes, Food, Flour, Fish, Bread], &[Meat, Hides]),
        Kind::Tannery => (&[Hides, Wood], &[Leather]),
        Kind::Arrowsmith => (&[Wood, Iron], &[Bows, Arrows, WoodArrows, Bolts]),
        Kind::Stable => (&[Hay], &[]),
        Kind::Mine => (&[Hay, Tools], &[Stone]),
        Kind::CoalMine => (&[Hay, Tools], &[Coal]),
        Kind::IronMine => (&[Hay, Tools], &[IronOre]),
        Kind::SulphurMine => (&[Hay, Tools], &[Sulphur]),
        // (Its blasts: a barrel of powder to each batch - a workshop's input
        // since 2026-12-02, no horses.)
        Kind::CrystalMine => (&[Tools, Powder], &[Crystals]),
        Kind::PowderMaker => (&[Sulphur, Coal, Barrels], &[Powder]),
        Kind::BombForge => (&[Iron, Powder, RuneStones], &[FireShells, ThunderShells]),
        Kind::CannonMaker => (&[Iron, Wood, Coal], &[Cannons]),
        Kind::StoneCircle => (&[Crystals, Stone], &[RuneStones]),
        Kind::Woodcutter => (&[Tools], &[Wood]),
        Kind::Mason => (&[Wood, Stone, RoofTiles, Iron, Hay, Tools], &[]),
        Kind::Forager => (&[], &[Food]),
        Kind::HayCutter => (&[], &[Hay]),
        Kind::Hunter => (&[], &[Meat, Hides]),
        Kind::Dock => (&[], &[Fish]),
        // (Hemp is spun at the spinner's, not the farm, since 2026-11-29.)
        Kind::Farm => (&[Tools], &[Grain, Potatoes, Hemp, Hay, Meat, Hides, Honey]),
        _ => (&[], &[]),
    }
}

impl Game {
    /// What a load is worth to a hauler at `at` who can carry `capacity`:
    /// what it can carry of what is wanted, over the walk to the store and
    /// on to where it goes (plus HAUL_WALK).
    pub fn haul_worth(&self, h: &Haul, at: (f32, f32), capacity: u32) -> f32 {
        let pos = |i: u16| self.buildings.get(i as usize).and_then(|b| b.as_ref()).map_or(at, |b| (b.pose.x, b.pose.y));
        let (f, t) = (pos(h.from), pos(h.to));
        let walk = (f.0 - at.0).hypot(f.1 - at.1) + (t.0 - f.0).hypot(t.1 - f.1);
        // Tools weigh more; a workshop's stock, which its own workers fetch
        // too, less until it runs out (the owner, 2026-11-23).
        let fill = !h.urgent && self.buildings.get(h.to as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && b.kind().fetches());
        let weight = if h.cargo == Cargo::Tools {
            TOOL_HAUL_WEIGHT
        } else if fill {
            FILL_HAUL_WEIGHT
        } else {
            1.0
        };
        weight * h.amount.clamp(1, capacity) as f32 / (walk + HAUL_WALK)
    }

    /// Sets what a store does with a good (not one with targets: theirs is
    /// `set_store_target`).
    pub(super) fn set_flow(&mut self, store: u16, cargo: Cargo, flow: Flow) -> Result<(), &'static str> {
        let b = self.buildings.get_mut(store as usize).and_then(|b| b.as_mut()).filter(|b| b.kind().is_store() && !b.kind().has_targets()).ok_or("THAT CANNOT BE SET HERE")?;
        if b.kind().store_room(cargo as usize) == 0 {
            return Err("IT DOES NOT KEEP THAT");
        }
        b.policy[cargo as usize] = flow;
        self.layout.0 = usize::MAX;
        Ok(())
    }

    /// Bars a store with targets from taking `cargo` in (`barred`), or lets
    /// it again; with None, every good it keeps (the owner, 2026-12-02: "a
    /// button to disable/allow all, then ability to disable individual
    /// input"). What it holds of a barred good is sent away.
    pub(super) fn bar_good(&mut self, store: u16, cargo: Option<Cargo>, barred: bool) -> Result<(), &'static str> {
        let b = self.buildings.get_mut(store as usize).and_then(|b| b.as_mut()).filter(|b| b.kind().has_targets()).ok_or("IT HAS NO TARGETS")?;
        match cargo {
            Some(c) if b.kind().store_room(c as usize) == 0 => return Err("IT DOES NOT KEEP THAT"),
            Some(c) => b.barred[c as usize] = barred,
            None => {
                for g in 0..GOODS {
                    b.barred[g] = barred && b.kind().store_room(g) > 0;
                }
            }
        }
        self.layout.0 = usize::MAX;
        Ok(())
    }

    /// Sets how much of a good a store is to hold (0: no target), at
    /// most what it has room for.
    pub(super) fn set_store_target(&mut self, store: u16, cargo: Cargo, n: u32) -> Result<(), &'static str> {
        let b = self.buildings.get_mut(store as usize).and_then(|b| b.as_mut()).filter(|b| b.kind().has_targets()).ok_or("IT HAS NO TARGETS")?;
        b.targets[cargo as usize] = n.min(b.kind().store_room(cargo as usize));
        Ok(())
    }

    /// Works out what every store pulls, empties and keeps, where the player
    /// has left it to the store: it pulls a good if it is the nearest store
    /// (that keeps the good) to anyone who uses it, empties it if it is the
    /// nearest only to those who make it - but for the town hall - and keeps
    /// it otherwise. Done again
    /// whenever something has been built, marked out or removed, and every
    /// FLOW_TICKS besides.
    pub(super) fn plan_flows(&mut self) {
        let layout = (self.buildings.iter().flatten().filter(|b| b.built).count(), self.sites.len());
        if layout == self.layout && !self.clock.tick.is_multiple_of(FLOW_TICKS) {
            return;
        }
        self.layout = layout;
        let stores: Vec<(u16, f32, f32, usize)> = self
            .store_list()
            .into_iter()
            .filter_map(|s| {
                let b = self.buildings[s as usize].as_ref().filter(|b| b.built)?;
                Some((s, b.pose.x, b.pose.y, STORE_KINDS.iter().position(|&k| k == b.kind())?))
            })
            .collect();
        // (Where there are targets, no longer the player's to set, since
        // 2026-12-03: one set in an older save is let go.)
        for b in self.buildings.iter_mut().flatten().filter(|b| b.kind().has_targets()) {
            b.policy = [Flow::Auto; GOODS];
        }
        let mut wants = vec![[false; GOODS]; stores.len()];
        let mut gives = vec![[false; GOODS]; stores.len()];
        // (What each bars the player has barred: `Building::barred`.)
        let barred: Vec<[bool; GOODS]> = stores.iter().map(|&(s, ..)| self.buildings[s as usize].as_ref().map_or([false; GOODS], |b| b.barred)).collect();
        for b in self.buildings.iter().flatten().filter(|b| !b.kind().is_store()) {
            let (uses, makes) = trades(b);
            if uses.is_empty() && makes.is_empty() {
                continue;
            }
            // The nearest store of each kind, and so the nearest that keeps a good.
            let mut near = [(usize::MAX, f32::MAX); STORE_KINDS.len()];
            for (k, &(_, x, y, kind)) in stores.iter().enumerate() {
                let d = (x - b.pose.x).powi(2) + (y - b.pose.y).powi(2);
                if d < near[kind].1 {
                    near[kind] = (k, d);
                }
            }
            let nearest = |c: Cargo| {
                let keeps = |&k: &usize| near[k].0 != usize::MAX && STORE_KINDS[k].store_room(c as usize) > 0;
                let first = (0..STORE_KINDS.len()).filter(keeps).min_by(|&a, &b| near[a].1.total_cmp(&near[b].1)).map(|k| near[k].0);
                match first {
                    // That one barred from it (since 2026-12-02): the nearest
                    // store that keeps it and is not.
                    Some(s) if barred[s][c as usize] => {
                        let far = |&(_, x, y, _): &(u16, f32, f32, usize)| (x - b.pose.x).powi(2) + (y - b.pose.y).powi(2);
                        let open = |k: &usize| STORE_KINDS[stores[*k].3].store_room(c as usize) > 0 && !barred[*k][c as usize];
                        (0..stores.len()).filter(open).min_by(|&a, &z| far(&stores[a]).total_cmp(&far(&stores[z])))
                    }
                    other => other,
                }
            };
            for &c in uses {
                // Hay is for horses: nobody wants it before there are any.
                if let Some(k) = nearest(c).filter(|_| c != Cargo::Hay || self.horses > 0) {
                    wants[k][c as usize] = true;
                }
            }
            for &c in makes {
                if let Some(k) = nearest(c) {
                    gives[k][c as usize] = true;
                }
            }
        }
        // A logistics center gathers carts, horse carts and hay for its
        // haulers; an armory arms and armour, an arrow supply arrows, a
        // ballista bolts, and a garrison its soldiers' kit and food.
        for b in self.buildings.iter_mut() {
            let Some(b) = b.as_mut().filter(|b| b.built && matches!(b.kind(), Kind::Logistics | Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar | Kind::Garrison | Kind::FieldCamp | Kind::WoodPile)) else { continue };
            for g in 0..GOODS {
                b.flow[g] = match b.policy[g] {
                    // (What it has no room for and holds all the same - the
                    // wood left over from building it - is sent away.)
                    _ if (b.kind().store_room(g) == 0 || b.barred[g]) && b.goods[g] > 0 => Flow::Empty,
                    _ if b.kind().store_room(g) == 0 || b.barred[g] => Flow::Keep,
                    Flow::Auto => Flow::Pull,
                    set => set,
                };
            }
        }
        for (k, &(s, ..)) in stores.iter().enumerate() {
            let Some(b) = self.buildings[s as usize].as_mut() else { continue };
            for g in 0..GOODS {
                b.flow[g] = match b.policy[g] {
                    // (What it holds with no room for it - the wood left over
                    // from building it - is sent to a store that keeps it:
                    // the audit, 2026-11-24.)
                    _ if b.kind().store_room(g) == 0 && b.goods[g] > 0 && b.kind() != Kind::TownHall => Flow::Empty,
                    _ if b.kind().store_room(g) == 0 => Flow::Keep,
                    // Barred by the player: what it holds of it sent away,
                    // nothing gathered (`Building::barred`).
                    _ if b.barred[g] && b.goods[g] > 0 => Flow::Empty,
                    _ if b.barred[g] => Flow::Keep,
                    Flow::Auto if wants[k][g] => Flow::Pull,
                    // The town hall is the middle of the village: it has nowhere to send things.
                    Flow::Auto if gives[k][g] && b.kind() != Kind::TownHall => Flow::Empty,
                    Flow::Auto => Flow::Keep,
                    set => set,
                };
            }
        }
    }

    /// Lists the loads to be moved, from the stores' settings and what they
    /// hold now, counting what is already on its way:
    ///
    /// - A store under its target of a good is filled up to it from another
    ///   with some over its own target. Between yards and barns, and between
    ///   the soldiers' stores, nothing under a target is ever moved
    ///   (`Building::gives`); whoever uses the good takes it all the same.
    /// - A pulling store under half full of a good draws it from the nearest
    ///   store that empties it, or keeps it and has a load to spare. One that
    ///   has run out draws from any store with plenty, and that load is urgent.
    /// - An emptying store sends what it holds to the nearest pulling store
    ///   with room, or failing that to a keeping store nearer the middle of
    ///   the village.
    /// - A keeping store nearly full sends a load to the nearest with room to spare.
    /// - A camp left behind and kept (`camp::keep_camps`) is left as it is:
    ///   nothing brought to it, nothing drawn from it till it empties.
    /// - A store among houses that has run low on food altogether is brought
    ///   whichever kind another store has most of.
    /// - A market with a stall minded is brought the water or food it wants.
    /// - A workshop with hands at work and less than a load to work on is
    ///   brought one from the nearest store that has it.
    pub(super) fn plan_hauls(&mut self) {
        let load = CARRY_MAX as u32;
        // What is on its way to each place, and what someone has set out to
        // fetch from each store.
        let (mut coming, mut spoken) = (HashMap::new(), HashMap::new());
        for n in self.npcs.iter().filter(|n| n.drop != NONE) {
            *coming.entry((n.drop, n.cargo as u8)).or_insert(0) += if n.carry > 0 { n.carry as u32 } else { load };
            if n.carry == 0 {
                *spoken.entry((n.site, n.cargo as u8)).or_insert(0) += load;
            }
        }
        let coming = |to: u16, c: Cargo| coming.get(&(to, c as u8)).copied().unwrap_or(0);
        let free = |s: u16, b: &Building, c: Cargo| b.goods[c as usize].saturating_sub(spoken.get(&(s, c as u8)).copied().unwrap_or(0));
        let stores: Vec<(u16, &Building)> = self.store_list().into_iter().filter_map(|s| self.buildings[s as usize].as_ref().filter(|b| b.built).map(|b| (s, b))).collect();
        let centre = self.centre();
        let out = |b: &Building| (b.pose.x - centre.0).powi(2) + (b.pose.y - centre.1).powi(2);
        let apart = |a: &Building, b: &Building| (a.pose.x - b.pose.x).powi(2) + (a.pose.y - b.pose.y).powi(2);
        let mut hauls = Vec::new();
        for c in Cargo::ALL {
            if self.stock(c) == 0 || stores.len() < 2 {
                continue;
            }
            // Horse carts are fetched one at a time: a logistics center has
            // room for fewer than a load of them (LOGISTICS_STORE), and the
            // carpenter's few wait in a yard - at a load each, none ever
            // reached a center, so no horse was sent to draw one (2026-11-21).
            let load = if c == Cargo::HorseCarts { 1 } else { load };
            let g = c as usize;
            // What each store still has to give, and what it will hold.
            let mut left: Vec<u32> = stores.iter().map(|&(s, b)| free(s, b, c)).collect();
            let mut due: Vec<u32> = stores.iter().map(|&(s, b)| b.goods[g] + coming(s, c)).collect();
            // (Of what is left, what a store of kind `to` may have of it.)
            let gives = |left: &[u32], s: usize, to: Kind| left[s].saturating_sub(stores[s].1.goods[g] - stores[s].1.gives(to, g));
            // The targets first: from the store with the most to carry for the
            // walk - a yard or barn never from a soldiers' store.
            for t in 0..stores.len() {
                let (ti, tb) = stores[t];
                let gap = tb.targets[g].min(tb.room(g)).saturating_sub(due[t]);
                if gap == 0 {
                    continue;
                }
                let worth = |s: usize| gives(&left, s, tb.kind()).min(load) as f32 / (apart(stores[s].1, tb).sqrt() + HAUL_WALK);
                let has = |&s: &usize| {
                    let n = gives(&left, s, tb.kind());
                    s != t && stores[s].1.kind().has_targets() && (tb.kind().holds().is_none() || stores[s].1.kind().holds().is_some()) && n > 0 && (n >= load.min(tb.targets[g]) || apart(stores[s].1, tb) < TARGET_NEAR * TARGET_NEAR)
                };
                let Some(s) = (0..stores.len()).filter(has).max_by(|&a, &b| worth(a).total_cmp(&worth(b))) else { continue };
                let most = gives(&left, s, tb.kind());
                let loads = gap.div_ceil(load).min((most / load).max(1)).min(HAUL_LOADS);
                let amount = (loads * load).min(most);
                // (Run out among those who use it: urgent, as without a target.)
                let urgent = due[t] < load && tb.flow[g] == Flow::Pull && !READY_FOOD.contains(&c);
                left[s] -= amount;
                due[t] += amount;
                hauls.push(Haul { from: stores[s].0, to: ti, cargo: c, loads: loads as u8, urgent, amount, asked: !urgent });
            }
            for t in 0..stores.len() {
                let (ti, tb) = stores[t];
                // (One with a target is filled by that alone.)
                if tb.targets[g] > 0 {
                    continue;
                }
                let room = tb.room(g);
                let empty = due[t] < load && !READY_FOOD.contains(&c);
                // Soldiers live on their store alone: theirs is filled from
                // any store with plenty, not only once it is empty.
                let military = matches!(tb.kind(), Kind::Garrison | Kind::FieldCamp | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar | Kind::WoodPile);
                // (A machine's shots, of which it holds about a load or less:
                // from half down, from any store with some.)
                let shots = tb.kind().gun() && matches!(c, Cargo::Bolts | Cargo::FireShells | Cargo::RuneStones | Cargo::ThunderShells);
                let low = if shots { room > 0 && due[t] * 2 <= room } else { due[t] + load <= if empty { room } else { room / 2 } };
                if tb.flow[g] != Flow::Pull || !low {
                    continue;
                }
                // (A garrison's, a tower's or a camp's kit is its own
                // soldiers': never drawn off to another's - a tower drained
                // a bowmen's garrison of its arrows while its bowmen walked
                // to and fro for them, 2026-11-21. The armory and arrow
                // supply are there to give, and a garrison to a camp's
                // kitchen tent: its soldiers' kit carried into the field.)
                let own_kit = |k: Kind| k.is_military() && !matches!(k, Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage);
                // (Nor is a camp's - in use, or left behind and kept for a
                // company to move into - drawn off by the town's stores: a
                // barn drew the meals from a kept kitchen tent, 2026-12-06.
                // Emptying, it gives.)
                let camp = |b: &Building| matches!(b.kind(), Kind::FieldCamp | Kind::WoodPile);
                let spares = |&s: &usize| {
                    let n = gives(&left, s, tb.kind());
                    s != t
                        && !(camp(stores[s].1) && !camp(tb) && stores[s].1.flow[g] != Flow::Empty)
                        && !(military && own_kit(stores[s].1.kind()) && tb.kind() != Kind::FieldCamp)
                        && match stores[s].1.flow[g] {
                            Flow::Empty => n > 0,
                            _ if shots => n > 0,
                            Flow::Keep => n >= load,
                            // (A garrison's kit is drawn from a store holding a load.)
                            _ => (empty || military) && n >= if military && Cargo::ARMS.contains(&c) { load } else { 3 * load },
                        }
                };
                let Some(s) = (0..stores.len()).filter(spares).min_by(|&a, &b| apart(stores[a].1, tb).total_cmp(&apart(stores[b].1, tb))) else { continue };
                let wanted = if empty { 1 } else { (room / 2 - due[t]) / load };
                let most = gives(&left, s, tb.kind());
                let loads = wanted.min((most / load).max(1)).min(HAUL_LOADS);
                let amount = (loads * load).min(most);
                left[s] = left[s].saturating_sub(loads * load);
                due[t] += loads * load;
                hauls.push(Haul { from: stores[s].0, to: ti, cargo: c, loads: loads as u8, urgent: empty, amount, asked: false });
            }
            for s in 0..stores.len() {
                let (si, sb) = stores[s];
                // (A camp left behind is emptied to the last, to be taken down.)
                // (So is what a store holds with no room for it.)
                let least = if matches!(sb.kind(), Kind::FieldCamp | Kind::WoodPile) || sb.room(g) == 0 { 1 } else { SLOT_UNITS as u32 };
                let most = gives(&left, s, Kind::StorageYard);
                if sb.flow[g] != Flow::Empty || most < least {
                    continue;
                }
                // (Not to one with a target, which is filled by that alone.)
                let nearest = |flow: Flow| {
                    // (Nor to a camp left behind and kept: it holds what it held.)
                    let kept = |b: &Building| flow == Flow::Keep && matches!(b.kind(), Kind::FieldCamp | Kind::WoodPile);
                    let takes = |&t: &usize| t != s && stores[t].1.targets[g] == 0 && stores[t].1.flow[g] == flow && !kept(stores[t].1) && due[t] + load <= stores[t].1.room(g) && (flow == Flow::Pull || out(stores[t].1) < out(sb));
                    (0..stores.len()).filter(takes).min_by(|&a, &b| apart(stores[a].1, sb).total_cmp(&apart(stores[b].1, sb)))
                };
                // (A camp left behind sends what it held to another camp's
                // kitchen tent, wood pile or pens first, if one wants it: the
                // owner, 2026-11-23.)
                let camp = |k: Kind| matches!(k, Kind::FieldCamp | Kind::WoodPile);
                let to_camp = || {
                    let takes = |&t: &usize| t != s && camp(stores[t].1.kind()) && stores[t].1.flow[g] == Flow::Pull && due[t] + load <= stores[t].1.room(g);
                    (0..stores.len()).filter(takes).min_by(|&a, &b| apart(stores[a].1, sb).total_cmp(&apart(stores[b].1, sb)))
                };
                let first = if camp(sb.kind()) { to_camp() } else { None };
                // (A barred good goes anywhere that takes it and has room.)
                let anywhere = || {
                    let takes = |&t: &usize| t != s && sb.barred[g] && stores[t].1.kind().has_targets() && due[t] + load <= stores[t].1.room(g);
                    (0..stores.len()).filter(takes).min_by(|&a, &b| apart(stores[a].1, sb).total_cmp(&apart(stores[b].1, sb)))
                };
                let Some(t) = first.or_else(|| nearest(Flow::Pull)).or_else(|| nearest(Flow::Keep)).or_else(anywhere) else { continue };
                let loads = (most / load).max(1).min((stores[t].1.room(g) - due[t]) / load).min(HAUL_LOADS);
                let amount = (loads * load).min(most);
                left[s] = left[s].saturating_sub(loads * load);
                due[t] += loads * load;
                hauls.push(Haul { from: si, to: stores[t].0, cargo: c, loads: loads as u8, urgent: false, amount, asked: sb.barred[g] });
            }
            for s in 0..stores.len() {
                let (si, sb) = stores[s];
                // (A camp left behind keeps what it holds, full or not, for a
                // company to move into.)
                let camp = matches!(sb.kind(), Kind::FieldCamp | Kind::WoodPile);
                if sb.flow[g] != Flow::Keep || camp || gives(&left, s, Kind::StorageYard) < load || sb.goods[g] * 10 < sb.room(g) * 9 {
                    continue;
                }
                // (Not to a camp left behind and kept.)
                let kept = |b: &Building| b.flow[g] == Flow::Keep && matches!(b.kind(), Kind::FieldCamp | Kind::WoodPile);
                let spare = |&t: &usize| t != s && stores[t].1.flow[g] != Flow::Empty && !kept(stores[t].1) && (due[t] + load) * 10 <= stores[t].1.room(g) * 8;
                if let Some(t) = (0..stores.len()).filter(spare).min_by(|&a, &b| apart(stores[a].1, sb).total_cmp(&apart(stores[b].1, sb))) {
                    due[t] += load;
                    hauls.push(Haul { from: si, to: stores[t].0, cargo: c, loads: 1, urgent: false, amount: load, asked: false });
                }
            }
        }
        for &(t, tb) in &stores {
            let room = tb.room(Cargo::Food as usize);
            let due: u32 = Cargo::EDIBLE.iter().map(|&c| tb.goods[c as usize] + coming(t, c)).sum();
            if tb.flow[Cargo::Food as usize] != Flow::Pull || due * 10 >= room {
                continue;
            }
            let most = stores
                .iter()
                .filter(|&&(s, _)| s != t)
                .flat_map(|&(s, b)| Cargo::EDIBLE.iter().map(move |&c| (b.gives(tb.kind(), c as usize), s, c)))
                .filter(|&(_, _, c)| tb.flow[c as usize] != Flow::Empty && tb.room(c as usize) > 0)
                .max_by_key(|&(amount, ..)| amount);
            if let Some((_, s, c)) = most.filter(|&(amount, ..)| amount >= 3 * load) {
                hauls.push(Haul { from: s, to: t, cargo: c, loads: 1, urgent: true, amount: load, asked: false });
            }
        }
        // A soldiers' store (a garrison, a kitchen tent) under half full of
        // food altogether is brought a load of whatever kind of meal the
        // town's stores hold most of - from any store with some, urgently
        // once it has none. (By kind alone, a store had to hold three loads
        // of one before it gave any, and companies starved beside full
        // stores.) Only of a meal it gathers: a camp left behind (its
        // kitchen tent keeping or emptying, `keep_camps`) is brought none -
        // till 2026-12-06 the meals carried out of one to take it down were
        // brought straight back, to and fro between it and a barn for good.
        for &(t, tb) in stores.iter().filter(|(_, b)| matches!(b.kind(), Kind::Garrison | Kind::FieldCamp)) {
            let room = tb.room(Cargo::Food as usize);
            let due: u32 = super::npc::MEALS.iter().map(|&c| tb.goods[c as usize] + coming(t, c)).sum();
            if room == 0 || due * 2 >= room {
                continue;
            }
            let most = stores
                .iter()
                .filter(|&&(s, b)| s != t && !matches!(b.kind(), Kind::Garrison | Kind::FieldCamp))
                .flat_map(|&(s, b)| super::npc::MEALS.iter().map(move |&c| (free(s, b, c), s, c)))
                .filter(|&(amount, _, c)| amount > 0 && tb.flow[c as usize] == Flow::Pull)
                .max_by(|a, b| a.0.cmp(&b.0).then_with(|| apart(stores.iter().find(|x| x.0 == b.1).unwrap().1, tb).total_cmp(&apart(stores.iter().find(|x| x.0 == a.1).unwrap().1, tb))));
            if let Some((amount, s, c)) = most {
                let loads = ((room / 2 - due).div_ceil(load)).min(amount.div_ceil(load)).clamp(1, HAUL_LOADS);
                hauls.push(Haul { from: s, to: t, cargo: c, loads: loads as u8, urgent: due == 0, amount: (room / 2 - due).min(amount), asked: false });
            }
        }
        // Pigs (a pig farm, a farm's pig pen) down to half their feed are
        // brought a load of whatever food but meat the stores hold most of
        // (`npc::PIG_FEED`) - urgently once they have none.
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref() else { continue };
            let keep = pig_feed(b);
            let due: u32 = super::npc::PIG_FEED.iter().map(|&c| b.goods[c as usize] + coming(i as u16, c)).sum();
            if keep == 0 || due * 2 > keep {
                continue;
            }
            let most = stores
                .iter()
                .flat_map(|&(s, sb)| super::npc::PIG_FEED.iter().map(move |&c| (free(s, sb, c), s, sb, c)))
                .filter(|&(amount, ..)| amount > 0)
                .max_by(|x, y| x.0.cmp(&y.0).then_with(|| apart(y.2, b).total_cmp(&apart(x.2, b))));
            if let Some((amount, s, _, c)) = most {
                let loads = (keep - due).div_ceil(load).clamp(1, 3);
                let have: u32 = super::npc::PIG_FEED.iter().map(|&c| b.goods[c as usize]).sum();
                hauls.push(Haul { from: s, to: i as u16, cargo: c, loads: loads as u8, urgent: have == 0, amount: (keep - due).min(amount), asked: false });
            }
        }
        // A market with someone minding a stall is brought what it most
        // wants: urgently, if it has none of it.
        for (i, market) in self.buildings.iter().enumerate() {
            let Some(market) = market.as_ref().filter(|b| b.built && b.kind() == Kind::Market && b.workers > 0) else { continue };
            let Some(cargo) = self.market_needs(market) else { continue };
            let due = |c: Cargo| market.goods[c as usize] + coming(i as u16, c);
            let (have, most) = (Cargo::EDIBLE.iter().map(|&c| due(c)).sum::<u32>(), MARKET_FOOD);
            if have >= most {
                continue;
            }
            let holds = |&&(s, b): &&(u16, &Building)| free(s, b, cargo) > 0;
            if let Some(&(s, _)) = stores.iter().filter(holds).min_by(|a, b| apart(a.1, market).total_cmp(&apart(b.1, market))) {
                let loads = (most - have).div_ceil(load).min(2);
                hauls.push(Haul { from: s, to: i as u16, cargo, loads: loads as u8, urgent: market.goods[cargo as usize] == 0, amount: most - have, asked: false });
            }
        }
        // Each building's supply on hand, topped up from the nearest store
        // holding it once it is down to half - urgently, when it is out. A
        // starred site is kept full, always urgently; so is a house's new
        // roof, which takes all of it.
        // (A site's from a mason's yard too.)
        let yards: Vec<(u16, &Building)> = self.built_of(Kind::Mason).collect();
        for (i, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| !(b.kind().is_store() && (b.built || self.hall == Some(i as u16)))) else { continue };
            let starred = self.starred.contains(&(i as u16));
            let full = starred || (b.roofing && b.kind().is_home());
            for (c, keep) in self.supplies_at(i as u16, b) {
                // (Iron for a weaponsmith's or arrowsmith's only of what is
                // not kept for tools: `iron_spare`.)
                if c == Cargo::Iron && b.built && super::npc::arms_smith(b.kind()) && self.iron_spare() == 0 {
                    continue;
                }
                let felled = if c == Cargo::Wood && !b.built { b.felled as u32 } else { 0 };
                let have = b.goods[c as usize] + felled + coming(i as u16, c);
                // (A workshop's stock once down to a quarter: from half its
                // own workers go for it - but tools and its cart as any.)
                let part = if b.built && b.kind().fetches() && !matches!(c, Cargo::Tools | Cargo::Carts) { 4 } else { 2 };
                // (A mason's yard is kept all but full - never urgently, and
                // only of what the stores have plenty of: MASON_SPARE.)
                let yard = b.built && b.kind() == Kind::Mason && MASON_STORE.iter().any(|&(k, _)| k == c);
                let low = if yard { have * 4 <= keep * 3 && self.stock(c) >= MASON_SPARE * keep } else { have * part <= keep || full };
                if have >= keep || !low {
                    continue;
                }
                // (The soldiers' ale is theirs: never an alehouse's.)
                // (Nor their wooden arrows, for iron heads, while they hold
                // fewer iron-headed ones - but the armory's.)
                let quivers = |sb: &Building| c == Cargo::WoodArrows && sb.kind().is_military() && sb.kind() != Kind::Armory && sb.goods[Cargo::Arrows as usize] < sb.goods[c as usize];
                // (Nor a mage tower's rune stones.)
                let holds = |&&(s, sb): &&(u16, &Building)| free(s, sb, c) > 0 && !(matches!(c, Cargo::Ale | Cargo::RuneStones) && sb.kind().is_military()) && !quivers(sb);
                if let Some(&(s, sb)) = stores.iter().chain(yards.iter().filter(|_| !b.built)).filter(holds).min_by(|x, y| apart(x.1, b).total_cmp(&apart(y.1, b))) {
                    let loads = (keep - have).div_ceil(load).clamp(1, 3);
                    // (Tools while it has fewer than one a place.)
                    let tools_short = c == Cargo::Tools && b.goods[c as usize] < b.jobs() as u32;
                    hauls.push(Haul { from: s, to: i as u16, cargo: c, loads: loads as u8, urgent: starred || tools_short || (b.goods[c as usize] + felled == 0 && !matches!(c, Cargo::Carts | Cargo::WoodArrows) && !yard), amount: (keep - have).min(free(s, sb, c)), asked: false });
                }
            }
        }
        // What a damaged building is mended with: from the nearest mason's
        // yard or store holding it, urgently (anyone mends, before any site,
        // since 2026-12-16 - the owner's; till then only with a mason).
        for &h in self.hurt.iter() {
            let Some(b) = self.buildings[h as usize].as_ref().filter(|b| !b.upgrading && !b.roofing) else { continue };
            let Some((c, _)) = b.kind().mended_with() else { continue };
            let need = b.mend_needs(c).saturating_sub(coming(h, c));
            let holds = |&&(s, sb): &&(u16, &Building)| s != h && free(s, sb, c) > 0;
            if need > 0
                && let Some(&(s, sb)) = stores.iter().chain(&yards).filter(holds).min_by(|x, y| apart(x.1, b).total_cmp(&apart(y.1, b)))
            {
                hauls.push(Haul { from: s, to: h, cargo: c, loads: need.div_ceil(load).min(3) as u8, urgent: true, amount: need.min(free(s, sb, c)), asked: false });
            }
        }
        // An upgrade ordered (`Game::upgrade`): all its materials, into its
        // own count (`Building::up_goods` - a logistics center is a store,
        // and they are not stock), from the nearest other store.
        for &u in &self.upgrades {
            let Some(b) = self.buildings.get(u as usize).and_then(|b| b.as_ref()).filter(|b| b.upgrading) else { continue };
            for (k, &(c, need)) in b.pose.upgrade_cost().iter().enumerate() {
                let have = b.up_goods[k] as u32 + coming(u, c);
                // (A stone quarry's stone is its own: `Building::stone_for_upgrade`.)
                if have >= need || (c == Cargo::Stone && b.kind() == Kind::Mine) {
                    continue;
                }
                let holds = |&&(s, sb): &&(u16, &Building)| s != u && free(s, sb, c) > 0;
                if let Some(&(s, sb)) = stores.iter().filter(holds).min_by(|x, y| apart(x.1, b).total_cmp(&apart(y.1, b))) {
                    let loads = (need - have).div_ceil(load).clamp(1, 3);
                    hauls.push(Haul { from: s, to: u, cargo: c, loads: loads as u8, urgent: false, amount: (need - have).min(free(s, sb, c)), asked: false });
                }
            }
        }
        for (i, shop) in self.buildings.iter().enumerate() {
            let Some(shop) = shop.as_ref().filter(|b| b.built && b.workers > 0 && !b.kind().is_store()) else { continue };
            let Some((from, _, need, ..)) = self.recipe_of(i as u16).filter(|r| r.2 > 0) else { continue };
            // (A day's work of it: `input_target`.)
            let target = self.input_target(i as u16);
            let have = shop.input as u32 + coming(i as u16, from);
            // (Topped up once down to a quarter: from half its own workers
            // go for it, the owner, 2026-11-23.)
            if have * 4 >= target || !self.has_work(i as u16) {
                continue;
            }
            let holds = |&&(s, b): &&(u16, &Building)| free(s, b, from) > 0;
            if let Some(&(s, sb)) = stores.iter().filter(holds).min_by(|a, b| apart(a.1, shop).total_cmp(&apart(b.1, shop))) {
                let loads = (target - have).div_ceil(load).clamp(1, 3);
                hauls.push(Haul { from: s, to: i as u16, cargo: from, loads: loads as u8, urgent: shop.input < need, amount: (target - have).min(free(s, sb, from)), asked: false });
            }
        }
        self.hauls = hauls;
    }
}
