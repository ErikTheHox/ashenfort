//! The military: soldiers recruited into their garrisons, kept and drilled.
//!
//! A soldier is no longer a villager: on enlisting they leave the villagers
//! (their job and their bed) and are kept here, with a simpler life of
//! their own.

use super::building::Kind;
use super::npc::{Cargo, MEALS};
use super::*;

/// What a soldier fights with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Bow,
    Spear,
}

/// What a soldier is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Duty {
    /// On the way to their garrison.
    ToGarrison,
    /// At the garrison: inside, or drilling in its yard by day.
    Garrison,
}

pub struct Soldier {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub garrison: u16,
    pub arm: Arm,
    /// Arrows in the quiver.
    pub arrows: u8,
    /// Days gone without a meal, and blows taken.
    pub hunger: u8,
    pub wounds: u8,
    pub duty: Duty,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
    /// Drilling in the yard (and so drawn), turned toward `look`.
    pub drilling: bool,
    pub look: (f32, f32),
}

impl Soldier {
    fn new(id: u32, x: f32, y: f32, garrison: u16, arm: Arm) -> Soldier {
        let arrows = if arm == Arm::Bow { ARROWS_CARRIED as u8 } else { 0 };
        Soldier { id, x, y, garrison, arm, arrows, hunger: 0, wounds: 0, duty: Duty::ToGarrison, path: Vec::new(), next: 0, drilling: false, look: (x, y + 1.0) }
    }

    /// Is the soldier out where they can be seen?
    pub fn visible(&self) -> bool {
        self.duty != Duty::Garrison || self.drilling
    }
}

/// The kit a garrison issues to each recruit.
fn kit(kind: Kind) -> &'static [(Cargo, u32)] {
    if kind == Kind::Archery { &[(Cargo::Bows, 1), (Cargo::Arrows, ARROWS_CARRIED / ARROW_SHEAF)] } else { &[(Cargo::Spears, 1), (Cargo::Shields, 1)] }
}

impl Game {
    /// Every RECRUIT_TICKS each garrison with room enlists one grown villager,
    /// while its kit is in store and the coin will pay every soldier for
    /// GUARD_FUNDED days - but never more than one in SOLDIER_SHARE of the
    /// grown villagers. The jobless go first, then those in the trades last
    /// in the work order. Their kit comes from the stores nearest the
    /// garrison: the armory, if it stands by.
    pub(super) fn recruit(&mut self) {
        let day = self.clock.day();
        for g in 0..self.buildings.len() {
            let Some(b) = self.buildings[g].as_ref().filter(|b| b.built && matches!(b.kind(), Kind::Archery | Kind::Barracks)) else { continue };
            if b.residents as u32 >= GARRISON_SIZE {
                continue;
            }
            let (kind, at) = (b.kind(), (b.pose.x, b.pose.y));
            let paid = (self.soldiers.len() as u32 + 1) * SOLDIER_PAY * GUARD_FUNDED;
            if kit(kind).iter().any(|&(c, n)| self.stock(c) < n) || self.coin < paid {
                continue;
            }
            let Some(i) = self.recruit_from(day) else { return };
            for &(c, n) in kit(kind) {
                let got = self.take_near(c, n, at);
                self.tally(c, 0, got);
            }
            let n = self.npcs.swap_remove(i);
            self.release(&n);
            let arm = if kind == Kind::Archery { Arm::Bow } else { Arm::Spear };
            let mut s = Soldier::new(n.id, n.x, n.y, g as u16, arm);
            self.route_soldier(&mut s, g as u16);
            if let Some(b) = self.buildings[g].as_mut() {
                b.residents += 1;
            }
            self.soldiers.push(s);
            self.enlisted += 1;
        }
    }

    /// The villager a garrison takes next, if any may go.
    fn recruit_from(&self, day: u32) -> Option<usize> {
        let grown = |n: &npc::Npc| !n.guest && n.adult(day) && !n.on_the_way();
        let adults = self.npcs.iter().filter(|n| grown(n)).count();
        if (self.soldiers.len() + 1) * SOLDIER_SHARE > adults + self.soldiers.len() {
            return None;
        }
        // Lower in the work order is easier spared; the jobless most of all.
        let spare = |n: &npc::Npc| match self.kind_of(n.job) {
            None => usize::MAX,
            Some(kind) => self.order.iter().position(|&k| k == kind).unwrap_or(0),
        };
        (0..self.npcs.len()).filter(|&i| grown(&self.npcs[i]) && self.hall != Some(self.npcs[i].job)).max_by_key(|&i| (spare(&self.npcs[i]), self.npcs[i].id))
    }

    /// Sets the soldier walking to their garrison's door.
    fn route_soldier(&mut self, s: &mut Soldier, g: u16) {
        let Some(b) = self.buildings[g as usize].as_ref() else { return };
        let door = b.door_px();
        let mut path = std::mem::take(&mut s.path);
        let routed = self.fields.get(g as usize).and_then(|f| f.as_ref()).is_some_and(|f| self.nav.route(f, (s.x, s.y), door, false, s.id, &mut path));
        if !routed {
            path.clear();
            path.push(door);
        }
        (s.path, s.next, s.duty) = (path, 0, Duty::ToGarrison);
    }

    /// Midnight: each soldier is paid SOLDIER_PAY coin, as far as the coin
    /// goes, and eats a meal from the stores nearest their garrison. Those
    /// with nothing to eat for STARVE_DAYS die.
    pub(super) fn keep_soldiers(&mut self) {
        self.coin = self.coin.saturating_sub(self.soldiers.len() as u32 * SOLDIER_PAY);
        let mut soldiers = std::mem::take(&mut self.soldiers);
        soldiers.retain_mut(|s| {
            let at = self.buildings.get(s.garrison as usize).and_then(|b| b.as_ref()).map_or((s.x, s.y), |b| (b.pose.x, b.pose.y));
            let meal = MEALS.into_iter().find(|&c| self.take_near(c, 1, at) == 1);
            if let Some(c) = meal {
                self.tally(c, 0, 1);
                s.hunger = 0;
                return true;
            }
            s.hunger += 1;
            if s.hunger < STARVE_DAYS {
                return true;
            }
            self.starved += 1;
            self.discharge(s);
            false
        });
        self.soldiers = soldiers;
    }

    /// The soldier's place at the garrison is free again.
    fn discharge(&mut self, s: &Soldier) {
        if let Some(Some(b)) = self.buildings.get_mut(s.garrison as usize) {
            b.residents = b.residents.saturating_sub(1);
        }
    }

    /// A soldier cut down by the dead.
    pub(super) fn discharge_fallen(&mut self, s: &Soldier) {
        self.fallen += 1;
        self.discharge(s);
    }

    /// Soldiers whose garrison has been pulled down go home: they leave.
    pub(super) fn disband(&mut self, garrison: u16) {
        self.soldiers.retain(|s| s.garrison != garrison);
    }

    /// One tick for every soldier: walking to the garrison, and by day the
    /// first DRILL_PLACES drilling in its yard in rows - the bowmen facing
    /// the targets, the spearmen the rack.
    pub(super) fn step_soldiers(&mut self) {
        let t = self.clock.day_frac();
        let (wake, evening, _) = self.clock.schedule();
        let daytime = t >= wake && t < evening;
        let mut drilled = vec![0usize; self.buildings.len()];
        for s in self.soldiers.iter_mut() {
            match s.duty {
                Duty::ToGarrison => {
                    if walk(s, SOLDIER_SPEED) {
                        s.duty = Duty::Garrison;
                    }
                }
                Duty::Garrison => {
                    let Some(Some(b)) = self.buildings.get(s.garrison as usize) else { continue };
                    let k = drilled[s.garrison as usize];
                    s.drilling = daytime && k < DRILL_PLACES;
                    if s.drilling {
                        drilled[s.garrison as usize] += 1;
                        let (u, v) = (-14.0 + (k % 8) as f32 * 4.0, -15.0 - (k / 8) as f32 * 5.0);
                        (s.x, s.y) = b.pose.world(u, v);
                        s.look = b.pose.world(u, -40.0);
                    }
                }
            }
        }
    }

    /// Soldiers under arms, and how many of them are bowmen.
    pub fn under_arms(&self) -> (usize, usize) {
        (self.soldiers.len(), self.soldiers.iter().filter(|s| s.arm == Arm::Bow).count())
    }
}

/// A step along the path; true on arriving at its end.
fn walk(s: &mut Soldier, speed: f32) -> bool {
    let Some(&(tx, ty)) = s.path.get(s.next) else { return true };
    let (dx, dy) = (tx - s.x, ty - s.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d <= speed {
        (s.x, s.y) = (tx, ty);
        s.next += 1;
    } else {
        (s.x, s.y) = (s.x + dx / d * speed, s.y + dy / d * speed);
    }
    s.next >= s.path.len()
}
