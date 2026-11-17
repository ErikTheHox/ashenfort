//! The military: soldiers recruited into their garrisons, kept and drilled,
//! and sent out in lances against the dead.
//!
//! A soldier is no longer a villager: on enlisting they leave the villagers
//! (their job and their bed) and are kept here, with a simpler life of
//! their own.

use super::building::{Kind, NONE};
use super::nav::{DIR_GOAL, DIR_NONE, DIRS, Field, build_field};
use super::npc::{Cargo, MEALS};
use super::*;

/// What a soldier fights with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    Bow,
    Spear,
    Sword,
    /// From a war stable, mounted: light riders with a sword; cavalry with
    /// lance and shield; horse archers.
    Raider,
    Cavalry,
    HorseArcher,
}

impl Arm {
    /// All but the bowmen stand in the front line.
    pub fn front(self) -> bool {
        !self.bow()
    }

    /// Those who shoot (raiders too, till their arrows are gone).
    pub fn bow(self) -> bool {
        matches!(self, Arm::Bow | Arm::HorseArcher | Arm::Raider)
    }

    /// Those who ride.
    pub fn mounted(self) -> bool {
        matches!(self, Arm::Raider | Arm::Cavalry | Arm::HorseArcher)
    }

    pub fn name(self) -> &'static str {
        match self {
            Arm::Bow => "BOWMEN",
            Arm::Spear => "SPEARMEN",
            Arm::Sword => "SWORDSMEN",
            Arm::Raider => "RAIDERS",
            Arm::Cavalry => "CAVALRY",
            Arm::HorseArcher => "HORSE ARCHERS",
        }
    }

    /// A war stable's next troop round, for the player's button.
    pub fn next_troop(self) -> Arm {
        match self {
            Arm::Raider => Arm::Cavalry,
            Arm::Cavalry => Arm::HorseArcher,
            _ => Arm::Raider,
        }
    }

    /// How many of them one garrison holds.
    pub fn most(self) -> u32 {
        if self == Arm::Raider { RAIDERS_SIZE } else { GARRISON_SIZE }
    }
}

/// What a soldier is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Duty {
    /// On the way to their garrison.
    ToGarrison,
    /// At the garrison: inside, or drilling in its yard by day.
    Garrison,
    /// In a lance, in their place in it.
    Line,
    /// Out of arrows: off to the store `Soldier::store` for more.
    Refill,
}

/// How a garrison's soldiers meet the dead, as in the player's orders.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Hold the ground: never move off it; fight what comes into reach.
    Hold,
    /// Go out against the dead within CLOSE_REACH, then come back.
    Close,
    /// Go out against the dead anywhere on the map.
    World,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Hold => "HOLD",
            Mode::Close => "CLOSE",
            Mode::World => "WORLD",
        }
    }

    /// The next one round, for the player's button.
    pub fn next(self) -> Mode {
        match self {
            Mode::Hold => Mode::Close,
            Mode::Close => Mode::World,
            Mode::World => Mode::Hold,
        }
    }
}

/// A lance: up to LANCE_SIZE soldiers who form up at a garrison and go out
/// together after the dead - a front line of spearmen and the bowmen in rows
/// behind it.
pub struct Lance {
    /// Spearmen first, then bowmen; each one's place is their order here.
    pub members: Vec<u32>,
    /// The middle of the front line, and the way it faces.
    pub anchor: (f32, f32),
    pub facing: (f32, f32),
    /// Forming up, since this tick; else out.
    pub mustering: Option<u64>,
    /// The way to the dead, and the cell it leads to.
    field: Option<Field>,
    goal: (i32, i32),
    /// The garrison its soldiers are from, and where the lance stands when
    /// not fighting: the garrison's rally point (then it stays out), or its
    /// door (then it goes back in when done).
    pub garrison: u16,
    pub home: (f32, f32),
    pub stationed: bool,
    /// Raiders out of arrows, or with nowhere left to fall back: in with the sword.
    pub charging: bool,
}

/// An arrow in flight.
pub struct Arrow {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Ticks until it comes down.
    pub left: u16,
    /// Iron-headed, or of wood alone (and less likely to do harm).
    pub iron: bool,
}

pub struct Soldier {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub garrison: u16,
    pub arm: Arm,
    /// Arrows in the quiver, and how many of them are iron-headed.
    pub arrows: u8,
    pub iron_arrows: u8,
    /// Days gone without a meal, and blows taken.
    pub hunger: u8,
    pub wounds: u8,
    pub duty: Duty,
    pub path: Vec<(f32, f32)>,
    pub next: usize,
    /// Drilling in the yard (and so drawn), turned toward `look`.
    pub drilling: bool,
    pub look: (f32, f32),
    /// The lance they are in (an index into `Game::lances`), if any; ticks
    /// till they can strike or shoot again, and since they last did.
    pub lance: u16,
    pub cool: u16,
    pub fought: u16,
    /// The store they are fetching arrows from.
    pub store: u16,
    /// Armour worn: 0 none, 1 leather, 2 iron.
    pub armour: u8,
    /// A traveller hired for the fight, who walks on after it.
    pub merc: bool,
    /// A rider's horse had its feed today (else it goes at a walk).
    pub horse_fed: bool,
    /// The day they were born and the day they will die, kept for when
    /// they are dismissed and live as villagers again.
    pub born: i32,
    pub dies: i32,
}

impl Soldier {
    fn new(id: u32, x: f32, y: f32, garrison: u16, arm: Arm) -> Soldier {
        let arrows = 0;
        Soldier {
            id,
            x,
            y,
            garrison,
            arm,
            arrows,
            iron_arrows: 0,
            hunger: 0,
            wounds: 0,
            duty: Duty::ToGarrison,
            path: Vec::new(),
            next: 0,
            drilling: false,
            look: (x, y + 1.0),
            lance: NONE,
            cool: 0,
            fought: u16::MAX,
            store: NONE,
            armour: 0,
            merc: false,
            horse_fed: true,
            born: 0,
            dies: i32::MAX,
        }
    }

    /// The blows it takes to fell this soldier: more in armour.
    pub fn toughness(&self) -> u8 {
        SOLDIER_WOUNDS
            + if self.arm.mounted() { RIDER_WOUNDS } else { 0 }
            + match self.armour {
                1 => LEATHER_WOUNDS,
                2 => IRON_WOUNDS,
                _ => 0,
            }
    }

    /// What it costs a day to keep.
    fn pay(&self) -> u32 {
        if self.merc { MERCENARY_PAY } else { SOLDIER_PAY }
    }

    /// How far they go in a tick: a rider on a fed horse faster.
    pub fn speed(&self) -> f32 {
        if self.arm.mounted() && self.horse_fed { SOLDIER_SPEED * RIDE_PACE } else { SOLDIER_SPEED }
    }

    /// Is the soldier out where they can be seen?
    pub fn visible(&self) -> bool {
        self.duty != Duty::Garrison || self.drilling
    }
}

/// The kit each recruit is issued.
fn kit(arm: Arm) -> &'static [(Cargo, u32)] {
    match arm {
        // (And a quiver of arrows, of either kind: `Game::fill_quiver`.)
        Arm::Bow | Arm::HorseArcher => &[(Cargo::Bows, 1)],
        Arm::Sword => &[(Cargo::Swords, 1), (Cargo::Shields, 1)],
        // A bow to keep the dead off, a sword for the charge.
        Arm::Raider => &[(Cargo::Bows, 1), (Cargo::Swords, 1)],
        Arm::Spear | Arm::Cavalry => &[(Cargo::Spears, 1), (Cargo::Shields, 1)],
    }
}

/// Does a war stable training `troop` gather this good? Its kit, armour,
/// arrows for horse archers, food and the horses' hay.
pub fn stable_wants(troop: Arm, c: Cargo) -> bool {
    kit(troop).iter().any(|&(k, _)| k == c)
        || matches!(c, Cargo::Hay | Cargo::Food | Cargo::Bread | Cargo::Fish | Cargo::Meat)
        || (troop.bow() && matches!(c, Cargo::Arrows | Cargo::WoodArrows | Cargo::Leather))
        || (!troop.bow() && c == Cargo::Mail)
}

/// What a garrison's soldiers fight with: by its kind, or the troop a war
/// stable trains.
fn arm_of(b: &Building) -> Arm {
    match b.kind() {
        Kind::Archery => Arm::Bow,
        Kind::Swordsmen => Arm::Sword,
        Kind::WarStable => b.troop,
        _ => Arm::Spear,
    }
}

/// Garrisons, of every kind.
pub fn is_garrison(kind: Kind) -> bool {
    matches!(kind, Kind::Archery | Kind::Barracks | Kind::Swordsmen | Kind::WarStable)
}

impl Game {
    /// Every LEVY_TICKS each garrison short of the levy the player set it
    /// enlists one grown villager, while its kit is in its own store and the
    /// coin will pay every soldier for GUARD_FUNDED days. Those who can be
    /// spared go first - the jobless; with the levy open to the working
    /// folk, then those in the trades last in the work order. The recruit
    /// walks to the garrison, where the kit is.
    pub(super) fn recruit(&mut self) {
        let day = self.clock.day();
        for g in 0..self.buildings.len() {
            let Some(b) = self.buildings[g].as_ref().filter(|b| b.built && is_garrison(b.kind())) else { continue };
            let (arm, workers) = (arm_of(b), b.levy_workers);
            if b.residents >= b.levy || b.residents as u32 >= arm.most() {
                continue;
            }
            let paid = (self.daily_pay() + SOLDIER_PAY) * GUARD_FUNDED;
            let quiver = !arm.bow() || Cargo::QUIVER.iter().map(|&c| b.goods[c as usize]).sum::<u32>() * ARROW_SHEAF >= ARROWS_CARRIED;
            // A rider needs a horse, standing at the stable.
            let horse = !arm.mounted() || b.horses > 0;
            if kit(arm).iter().any(|&(c, n)| b.goods[c as usize] < n) || !quiver || !horse || self.coin < paid {
                continue;
            }
            let Some(i) = self.recruit_from(day, workers) else { continue };
            for &(c, n) in kit(arm) {
                let got = self.take(g as u16, c, n);
                self.tally(c, 0, got);
            }
            if arm.mounted()
                && let Some(b) = self.buildings[g].as_mut()
            {
                b.horses -= 1;
            }
            let n = self.npcs.swap_remove(i);
            self.release(&n);
            let mut s = Soldier::new(n.id, n.x, n.y, g as u16, arm);
            (s.born, s.dies) = (n.born, n.dies);
            self.route_soldier(&mut s, g as u16);
            if let Some(b) = self.buildings[g].as_mut() {
                b.residents += 1;
            }
            self.soldiers.push(s);
            self.enlisted += 1;
        }
    }

    /// The villager a garrison takes next, if any may go: one who can be
    /// spared - without work - or, with `workers`, anyone grown, those in the
    /// trades last in the work order first. Never a guard of the hall.
    fn recruit_from(&self, day: u32, workers: bool) -> Option<usize> {
        let grown = |n: &npc::Npc| !n.guest && n.adult(day) && !n.on_the_way() && self.hall != Some(n.job);
        let spare = |n: &npc::Npc| match self.kind_of(n.job) {
            None => Some(usize::MAX),
            Some(kind) if workers => Some(self.order.iter().position(|&k| k == kind).unwrap_or(0)),
            Some(_) => None,
        };
        (0..self.npcs.len()).filter(|&i| grown(&self.npcs[i])).filter_map(|i| spare(&self.npcs[i]).map(|s| (s, self.npcs[i].id, i))).max().map(|(.., i)| i)
    }

    /// Grown villagers who could be spared for a levy: those without work.
    pub fn reserves(&self) -> usize {
        let day = self.clock.day();
        self.npcs.iter().filter(|n| !n.guest && n.adult(day) && !n.on_the_way() && n.job == NONE).count()
    }

    /// Sets how many soldiers a garrison is to hold, and whether the levy may
    /// take working folk. Fewer than it holds are dismissed: those at the
    /// garrison first, their kit back into its store; they are villagers
    /// again, coming out of its door.
    pub(super) fn set_levy(&mut self, g: u16, count: u8, workers: bool) -> Result<(), &'static str> {
        let b = self.buildings.get_mut(g as usize).and_then(|b| b.as_mut()).filter(|b| is_garrison(b.kind())).ok_or("THAT IS NOT A GARRISON")?;
        let arm = arm_of(b);
        (b.levy, b.levy_workers) = (count.min(arm.most() as u8), workers);
        let door = b.door_px();
        let mut over = b.residents.saturating_sub(b.levy) as usize;
        while over > 0 {
            let pick = (0..self.soldiers.len()).filter(|&i| self.soldiers[i].garrison == g && self.soldiers[i].lance == NONE).max_by_key(|&i| (self.soldiers[i].duty == Duty::Garrison, self.soldiers[i].id));
            let Some(i) = pick else { break };
            let s = self.soldiers.swap_remove(i);
            for &(c, n) in kit(arm) {
                self.put(g, c, n);
            }
            self.discharge(&s);
            let at = if s.visible() { (s.x, s.y) } else { door };
            // A rider's horse goes back to the stable: led in from where
            // they were, or unsaddled there.
            if s.arm.mounted() {
                if s.visible() {
                    self.send_horse(at, g);
                } else if let Some(b) = self.buildings[g as usize].as_mut() {
                    b.horses += 1;
                }
            }
            let mut n = npc::Npc::new(s.id, at.0, at.1, s.born, s.dies);
            n.at = g;
            self.npcs.push(n);
            over -= 1;
        }
        Ok(())
    }

    /// Sets the troop a war stable trains - only while it holds none, so
    /// raiders, cavalry and horse archers each keep their own stable. Raiders
    /// ride out against the dead anywhere; the others meet those near.
    pub(super) fn set_troop(&mut self, g: u16, arm: Arm) -> Result<(), &'static str> {
        let b = self.buildings.get_mut(g as usize).and_then(|b| b.as_mut()).filter(|b| b.kind() == Kind::WarStable).ok_or("THAT IS NOT A WAR STABLE")?;
        if !arm.mounted() {
            return Err("A WAR STABLE TRAINS RIDERS");
        }
        if b.residents > 0 {
            return Err("DISMISS ITS RIDERS FIRST");
        }
        b.troop = arm;
        b.mode = if arm == Arm::Raider { Mode::World } else { Mode::Close };
        b.levy = b.levy.min(arm.most() as u8);
        Ok(())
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
        self.coin = self.coin.saturating_sub(self.daily_pay());
        let mut soldiers = std::mem::take(&mut self.soldiers);
        soldiers.retain_mut(|s| {
            let at = self.buildings.get(s.garrison as usize).and_then(|b| b.as_ref()).map_or((s.x, s.y), |b| (b.pose.x, b.pose.y));
            // Stationed out at a rally point, they live on their field camp:
            // a meal and water a day, or they go hungry.
            let out = self.lances.get(s.lance as usize).filter(|l| l.stationed).map(|l| l.home);
            // A rider's horse: hay, or grain, from the camp out there or the
            // stable's store.
            if s.arm.mounted() {
                let from = out.and_then(|home| self.camp_at(home)).unwrap_or(s.garrison);
                let feed = [Cargo::Hay, Cargo::Grain].into_iter().find(|&c| self.take(from, c, 1) == 1);
                if let Some(c) = feed {
                    self.tally(c, 0, 1);
                }
                s.horse_fed = feed.is_some();
            }
            if let Some(home) = out {
                let camp = self.camp_at(home);
                let meal = camp.and_then(|c| MEALS.into_iter().find(|&m| self.take(c, m, 1) == 1));
                let drink = camp.is_some_and(|c| self.take(c, Cargo::Water, 1) == 1);
                if let Some(m) = meal {
                    self.tally(m, 0, 1);
                }
                if drink {
                    self.tally(Cargo::Water, 0, 1);
                }
                if meal.is_some() && drink {
                    s.hunger = 0;
                    return true;
                }
            } else {
                // From the garrison's own store; else, for now, the stores nearest.
                let g = s.garrison;
                let meal = MEALS.into_iter().find(|&c| self.take(g, c, 1) == 1).or_else(|| MEALS.into_iter().find(|&c| self.take_near(c, 1, at) == 1));
                if let Some(c) = meal {
                    self.tally(c, 0, 1);
                    s.hunger = 0;
                    return true;
                }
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
        // A camp with nobody stationed by it is struck.
        let idle: Vec<(f32, f32)> = self
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.built && b.kind() == Kind::FieldCamp)
            .filter(|b| !self.lances.iter().any(|l| l.stationed && (l.home.0 - b.pose.x).hypot(l.home.1 - b.pose.y) < 60.0))
            .map(|b| (b.pose.x, b.pose.y))
            .collect();
        for (x, y) in idle {
            let _ = self.bulldoze(x, y);
        }
    }

    /// What the soldiers cost a day.
    fn daily_pay(&self) -> u32 {
        self.soldiers.iter().map(Soldier::pay).sum()
    }

    /// Soldiers at their garrisons without armour put some on - each as they
    /// come in, and every so often the rest.
    fn armour_up(&mut self) {
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for s in soldiers.iter_mut().filter(|s| s.duty == Duty::Garrison) {
            self.don_armour(s);
        }
        self.soldiers = soldiers;
    }

    /// Armour from the stores nearest the garrison, if the soldier has none:
    /// bowmen leather if there is any, spearmen iron.
    fn don_armour(&mut self, s: &mut Soldier) {
        if s.armour > 0 {
            return;
        }
        let Some(at) = self.buildings.get(s.garrison as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)) else { return };
        let order = if s.arm.bow() { [(Cargo::Leather, 1), (Cargo::Mail, 2)] } else { [(Cargo::Mail, 2), (Cargo::Leather, 1)] };
        let g = s.garrison;
        if let Some((c, worn)) = order.into_iter().find(|&(c, _)| self.take(g, c, 1) == 1 || self.take_near(c, 1, at) == 1) {
            self.tally(c, 0, 1);
            s.armour = worn;
        }
    }

    /// When the dead come and there are too few soldiers to meet them -
    /// fewer than COUNTER_SOLDIERS for each - travellers out and about in
    /// the village are hired into the garrisons with room: bowmen while there
    /// are fewer than three to each man in the front line, else spearmen or
    /// swordsmen. They bring their
    /// own weapons and leather armour, and cost MERCENARY_PAY a day.
    fn hire_mercenaries(&mut self) {
        let wanted = self.skeletons.len() * COUNTER_SOLDIERS;
        while self.soldiers.len() < wanted && self.coin >= (self.daily_pay() + MERCENARY_PAY) * GUARD_FUNDED {
            let (front, bows) = self.soldiers.iter().fold((0, 0), |(f, b), m| if m.arm.front() { (f + 1, b) } else { (f, b + 1) });
            let room = |kind: Kind| (0..self.buildings.len()).find(|&g| self.buildings[g].as_ref().is_some_and(|b| b.built && b.kind() == kind && (b.residents as u32) < GARRISON_SIZE));
            let first = if bows < front * 3 { [Kind::Archery, Kind::Barracks, Kind::Swordsmen] } else { [Kind::Barracks, Kind::Swordsmen, Kind::Archery] };
            let Some((g, _)) = first.into_iter().find_map(|k| room(k).map(|g| (g, k))) else { return };
            let Some(i) = (0..self.npcs.len()).find(|&i| {
                let n = &self.npcs[i];
                n.guest && n.visible() && !matches!(n.state, npc::State::Arrive | npc::State::Leave | npc::State::Gone)
            }) else {
                return;
            };
            let n = self.npcs.swap_remove(i);
            self.release(&n);
            let Some(arm) = self.buildings[g].as_ref().map(arm_of) else { return };
            let mut s = Soldier::new(n.id, n.x, n.y, g as u16, arm);
            (s.merc, s.armour) = (true, 1);
            if s.arm == Arm::Bow {
                (s.arrows, s.iron_arrows) = (ARROWS_CARRIED as u8, ARROWS_CARRIED as u8);
            }
            self.route_soldier(&mut s, g as u16);
            if let Some(b) = self.buildings[g].as_mut() {
                b.residents += 1;
            }
            self.soldiers.push(s);
            self.hired += 1;
        }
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

    /// One tick for the military: lances formed while the dead are near,
    /// soldiers walking, drilling, standing in line and fighting, and the
    /// arrows in the air.
    pub(super) fn step_soldiers(&mut self) {
        if self.clock.tick.is_multiple_of(20) {
            let (cx, cy) = self.centre();
            if self.dead_near(cx, cy, THREAT_RADIUS) {
                self.hire_mercenaries();
            } else {
                // Hired swords back at a garrison with the dead gone walk on.
                let gone: Vec<usize> = (0..self.soldiers.len()).rev().filter(|&k| self.soldiers[k].merc && self.soldiers[k].duty == Duty::Garrison).collect();
                for k in gone {
                    let s = self.soldiers.swap_remove(k);
                    self.discharge(&s);
                }
            }
            self.form_lances();
        }
        if self.clock.tick % RECRUIT_TICKS == 37 {
            self.armour_up();
        }
        if self.clock.tick % 100 == 71 {
            self.pitch_camps();
        }
        self.step_lances();
        let t = self.clock.day_frac();
        let (wake, evening, _) = self.clock.schedule();
        // No drill while the dead are near: those at drill run back in, to
        // come out of the front door with the rest.
        let (cx, cy) = self.centre();
        let daytime = t >= wake && t < evening && !self.dead_near(cx, cy, THREAT_RADIUS);
        // Each soldier's place at drill: by their order in their garrison, so
        // it stays theirs while others come and go.
        let mut order: Vec<(u16, u32, usize)> = self.soldiers.iter().enumerate().map(|(i, s)| (s.garrison, s.id, i)).collect();
        order.sort_unstable();
        let mut place = vec![0usize; self.soldiers.len()];
        let mut first = 0;
        for (k, w) in order.iter().enumerate() {
            if order[first].0 != w.0 {
                first = k;
            }
            place[w.2] = k - first;
        }
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for (i, s) in soldiers.iter_mut().enumerate() {
            s.cool = s.cool.saturating_sub(1);
            s.fought = s.fought.saturating_add(1);
            match s.duty {
                Duty::ToGarrison => {
                    if walk(s, s.speed()) {
                        s.duty = Duty::Garrison;
                        self.fill_quiver(s, s.garrison);
                        self.don_armour(s);
                    }
                }
                Duty::Garrison => {
                    let Some(Some(b)) = self.buildings.get(s.garrison as usize) else { continue };
                    let k = place[i];
                    let pose = b.pose;
                    // The drill yard is behind: out by the back door, to one's
                    // place; and back in the same way when drill is over.
                    let back = pose.world(0.0, -b.kind().front() - 1.0);
                    // (Nor while their orders send them out against the dead.)
                    let called = !self.skeletons.is_empty() && self.quarry(b.mode, b.rally.unwrap_or(b.door_px())).is_some();
                    if daytime && k < DRILL_PLACES && !called {
                        if !s.drilling {
                            (s.x, s.y, s.drilling) = (back.0, back.1, true);
                        }
                        // Riders further apart: six to a row, a horse's length between rows.
                        let (u, v) = if s.arm.mounted() { (-12.5 + (k % 6) as f32 * 5.0, -14.0 - (k / 6) as f32 * 9.0) } else { (-14.0 + (k % 8) as f32 * 4.0, -15.0 - (k / 8) as f32 * 5.0) };
                        stride(s, pose.world(u, v));
                        s.look = pose.world(u, -40.0);
                    } else if s.drilling {
                        if (back.0 - s.x).hypot(back.1 - s.y) < 1.0 {
                            s.drilling = false;
                        } else {
                            stride(s, back);
                        }
                    }
                }
                Duty::Line => self.fight(s),
                Duty::Refill => {
                    let Some(door) = self.buildings.get(s.store as usize).and_then(|b| b.as_ref()).map(|b| b.door_px()) else {
                        s.duty = Duty::Line;
                        continue;
                    };
                    if (door.0 - s.x).hypot(door.1 - s.y) < 4.0 {
                        let store = s.store;
                        self.quiver_from(s, |game, c, n| game.take(store, c, n));
                        s.duty = Duty::Line;
                    } else {
                        self.step_to(s, door);
                    }
                }
            }
        }
        self.soldiers = soldiers;
        self.man_towers();
        self.fly_arrows();
    }

    /// The guards at a tower: the first TOWER_ARCHERS of them up on its
    /// platform, one at each corner, shooting at the dead in reach with the
    /// tower's bows and arrows. (Turned toward the dead, for the picture.)
    fn man_towers(&mut self) {
        for t in 0..self.towers.len() {
            let tower = self.towers[t];
            let Some(b) = self.buildings[tower as usize].as_ref() else { continue };
            let pose = b.pose;
            let mut up: Vec<usize> = (0..self.npcs.len()).filter(|&i| self.on_tower(&self.npcs[i]) == Some(tower)).collect();
            up.sort_by_key(|&i| self.npcs[i].id);
            for (place, &i) in up.iter().take(TOWER_ARCHERS).enumerate() {
                let corner = [(-4.0, -4.0), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)][place];
                let at = pose.world(corner.0, corner.1);
                // Over to the corner, a step at a time.
                let n = &mut self.npcs[i];
                let d = (at.0 - n.x).hypot(at.1 - n.y);
                let step = d.min(NPC_SPEED);
                if d > 0.01 {
                    (n.x, n.y) = (n.x + (at.0 - n.x) / d * step, n.y + (at.1 - n.y) / d * step);
                }
                (n.tx, n.ty) = at;
                let Some(k) = self.nearest_dead(at.0, at.1, BOW_RANGE * TOWER_REACH) else { continue };
                let target = (self.skeletons[k].x, self.skeletons[k].y);
                self.npcs[i].look = target;
                if !(self.clock.tick + self.npcs[i].id as u64).is_multiple_of(SHOOT_TICKS as u64) {
                    continue;
                }
                let Some(iron) = self.draw_arrow(tower) else { continue };
                let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * ARROW_SPREAD;
                let (ax, ay) = (target.0 + spread(&mut self.rng), target.1 + spread(&mut self.rng));
                let d = (ax - at.0).hypot(ay - at.1).max(0.01);
                let left = (d / ARROW_SPEED).ceil() as u16;
                self.arrows_flying.push(Arrow { x: at.0, y: at.1, vx: (ax - at.0) / left as f32, vy: (ay - at.1) / left as f32, left, iron });
            }
        }
    }

    /// The tower a guard on duty is standing at, if any.
    pub fn on_tower(&self, n: &npc::Npc) -> Option<u16> {
        (self.hall == Some(n.job) && n.state == npc::State::Loiter && self.towers.contains(&n.at)).then_some(n.at)
    }

    /// An arrow from the tower's store: the loose ones first, then a new
    /// sheaf opened. False if it has none.
    /// (The loose iron-headed ones are counted in `Building::stored`, the
    /// wooden in `Building::input`; iron is shot first.) None if it has none,
    /// else whether the arrow is iron-headed.
    fn draw_arrow(&mut self, tower: u16) -> Option<bool> {
        let Some(b) = self.buildings[tower as usize].as_ref() else { return None };
        if b.stored == 0 && b.input == 0 {
            let c = Cargo::QUIVER.into_iter().find(|&c| self.take(tower, c, 1) == 1)?;
            self.tally(c, 0, 1);
            let b = self.buildings[tower as usize].as_mut()?;
            if c == Cargo::Arrows {
                b.stored = ARROW_SHEAF as u8;
            } else {
                b.input = ARROW_SHEAF as u8;
            }
        }
        let b = self.buildings[tower as usize].as_mut()?;
        if b.stored > 0 {
            b.stored -= 1;
            Some(true)
        } else {
            b.input -= 1;
            Some(false)
        }
    }

    /// A bowman tops up their quiver from the stores nearest `at`.
    fn fill_quiver(&mut self, s: &mut Soldier, garrison: u16) {
        if !s.arm.bow() || s.arrows as u32 >= ARROWS_CARRIED {
            return;
        }
        let at = self.buildings.get(garrison as usize).and_then(|b| b.as_ref()).map_or((s.x, s.y), |b| (b.pose.x, b.pose.y));
        // From the garrison's own store; else, for now, the stores nearest.
        self.quiver_from(s, |game, c, n| {
            let got = game.take(garrison, c, n);
            got + game.take_near(c, n - got, at)
        });
    }

    /// Fills a quiver with sheaves taken by `take`: iron-headed arrows
    /// first, then wooden ones.
    fn quiver_from(&mut self, s: &mut Soldier, take: impl Fn(&mut Game, Cargo, u32) -> u32) {
        for c in Cargo::QUIVER {
            let want = (ARROWS_CARRIED - s.arrows as u32).div_ceil(ARROW_SHEAF);
            let got = take(self, c, want);
            self.tally(c, 0, got);
            let room = ARROWS_CARRIED - s.arrows as u32;
            let more = (got * ARROW_SHEAF).min(room) as u8;
            s.arrows += more;
            if c == Cargo::Arrows {
                s.iron_arrows += more;
            }
        }
    }

    /// The field camp of soldiers stationed at `home`, if they have pitched one.
    pub(super) fn camp_at(&self, home: (f32, f32)) -> Option<u16> {
        (0..self.buildings.len()).find(|&i| self.buildings[i].as_ref().is_some_and(|b| b.kind() == Kind::FieldCamp && (b.pose.x - home.0).hypot(b.pose.y - home.1) < 60.0)).map(|i| i as u16)
    }

    /// After dark, soldiers standing at their rally point pitch a field
    /// camp behind their line, if they have none - three tents, kept
    /// supplied from the stores like any store (`haul::trades`).
    fn pitch_camps(&mut self) {
        let t = self.clock.day_frac();
        let (_, evening, _) = self.clock.schedule();
        if t < evening {
            return;
        }
        for k in 0..self.lances.len() {
            let lance = &self.lances[k];
            let at_home = (lance.anchor.0 - lance.home.0).hypot(lance.anchor.1 - lance.home.1) < 3.0;
            if !lance.stationed || !at_home || lance.mustering.is_some() || self.camp_at(lance.home).is_some() {
                continue;
            }
            let ((hx, hy), (fx, fy)) = (lance.home, lance.facing);
            // Behind the line - or, if there is no room, to either side of it.
            for (back, side) in [(24.0, 0.0), (24.0, 14.0), (24.0, -14.0), (34.0, 0.0)] {
                let (x, y) = ((hx - fx * back - fy * side).floor() + 0.5, (hy - fy * back + fx * side).floor() + 0.5);
                if self.place_built(Pose { mirror: false, span: 0, kind: Kind::FieldCamp, x, y, dx: fx, dy: fy }).is_ok() {
                    break;
                }
            }
        }
    }

    /// Sets how a garrison's soldiers meet the dead.
    pub(super) fn set_mode(&mut self, g: u16, mode: Mode) -> Result<(), &'static str> {
        let b = self.buildings.get_mut(g as usize).and_then(|b| b.as_mut()).filter(|b| is_garrison(b.kind())).ok_or("THAT IS NOT A GARRISON")?;
        b.mode = mode;
        Ok(())
    }

    /// Sets where a garrison's soldiers stand: they march out to it and stay
    /// there, on duty; with none, they go back in.
    pub(super) fn set_rally(&mut self, g: u16, at: Option<(f32, f32)>) -> Result<(), &'static str> {
        if let Some((x, y)) = at
            && (!self.world.inside(x as i32, y as i32) || is_water(self.world.ground[self.world.idx(x as usize, y as usize)]))
        {
            return Err("SOLDIERS CANNOT STAND THERE");
        }
        let b = self.buildings.get_mut(g as usize).and_then(|b| b.as_mut()).filter(|b| is_garrison(b.kind())).ok_or("THAT IS NOT A GARRISON")?;
        b.rally = at;
        Ok(())
    }

    /// The nearest of the dead a garrison's soldiers standing at `home`
    /// would go out against, by its mode: none when holding, those within
    /// CLOSE_REACH when close, any when the world is theirs.
    pub(super) fn quarry(&self, mode: Mode, home: (f32, f32)) -> Option<(f32, f32)> {
        let reach = match mode {
            Mode::Hold => return None,
            Mode::Close => CLOSE_REACH,
            Mode::World => f32::MAX,
        };
        self.skeletons.iter().map(|d| (d.x, d.y)).filter(|d| (d.0 - home.0).hypot(d.1 - home.1) < reach).min_by(|a, b| (a.0 - home.0).hypot(a.1 - home.1).total_cmp(&(b.0 - home.0).hypot(b.1 - home.1)))
    }

    /// Each garrison's soldiers indoors form lances at its door: always, if
    /// it has a rally point - they march out to it and stay there - and else
    /// when there are dead for them to go out against (`quarry`). A lance
    /// is spearmen and swordsmen in front, bowmen behind, up to LANCE_SIZE.
    fn form_lances(&mut self) {
        for g in 0..self.buildings.len() {
            let Some(b) = self.buildings[g].as_ref().filter(|b| b.built && is_garrison(b.kind())) else { continue };
            let (door, mode, rally) = (b.door_px(), b.mode, b.rally);
            let (home, stationed) = (rally.unwrap_or(door), rally.is_some());
            if !stationed && self.quarry(mode, home).is_none() {
                continue;
            }
            // (Those still coming in from drill join once they are indoors.)
            let free = |front: bool| -> Vec<usize> {
                (0..self.soldiers.len())
                    .filter(|&i| {
                        let s = &self.soldiers[i];
                        s.garrison == g as u16 && s.lance == NONE && s.arm.front() == front && !s.drilling && s.duty == Duty::Garrison
                    })
                    .collect()
            };
            let (mut spears, mut bows) = (free(true), free(false));
            while !spears.is_empty() || !bows.is_empty() {
                let front: Vec<usize> = spears.drain(..spears.len().min(LANCE_FRONT)).collect();
                let back: Vec<usize> = bows.drain(..bows.len().min(LANCE_SIZE - front.len())).collect();
                let k = self.lances.len() as u16;
                let mut members = Vec::new();
                for &i in front.iter().chain(back.iter()) {
                    let s = &mut self.soldiers[i];
                    // Out of the door.
                    (s.x, s.y) = door;
                    (s.lance, s.duty, s.drilling) = (k, Duty::Line, false);
                    s.path.clear();
                    members.push(s.id);
                }
                self.lances.push(Lance { members, anchor: door, facing: (0.0, 1.0), mustering: Some(self.clock.tick), field: None, goal: (-1, -1), garrison: g as u16, home, stationed, charging: false });
            }
        }
    }

    /// Moves every lance: mustering until all are in their places (or
    /// MUSTER_TICKS have gone by), then out toward the nearest of the dead,
    /// halting when they are near - the front line close up, a lance of
    /// bowmen alone at a distance. With no dead left near the town, home.
    fn step_lances(&mut self) {
        let mut k = 0;
        while k < self.lances.len() {
            let ids: std::collections::HashSet<u32> = self.soldiers.iter().map(|s| s.id).collect();
            self.lances[k].members.retain(|id| ids.contains(id));
            // The garrison's orders: how to meet the dead, and where to stand.
            let g = self.lances[k].garrison;
            let orders = self.buildings.get(g as usize).and_then(|b| b.as_ref()).map(|b| (b.mode, b.rally, b.door_px()));
            let Some((mode, rally, door)) = orders.filter(|_| !self.lances[k].members.is_empty()) else {
                self.stand_down(k);
                continue;
            };
            // Stationed with no rally point any more: back to the garrison.
            if self.lances[k].stationed && rally.is_none() {
                self.stand_down(k);
                continue;
            }
            let home = rally.unwrap_or(door);
            self.lances[k].home = home;
            let target = self.quarry(mode, home).or_else(|| {
                // Holding, or none in reach: the dead come to them, or not at all.
                let lance = &self.lances[k];
                self.skeletons.iter().map(|d| (d.x, d.y)).find(|d| (d.0 - lance.anchor.0).hypot(d.1 - lance.anchor.1) < BOW_RANGE)
            });
            let Some(target) = target else {
                // Nothing to fight: home - to stand at the rally point, or in.
                self.lances[k].charging = false;
                let anchor = self.lances[k].anchor;
                let away = (anchor.0 - home.0).hypot(anchor.1 - home.1);
                self.lances[k].mustering = None;
                if away > 2.0 {
                    let (dx, dy) = (home.0 - anchor.0, home.1 - anchor.1);
                    self.lances[k].facing = (dx / away, dy / away);
                    self.advance(k, home);
                } else if !self.lances[k].stationed {
                    self.stand_down(k);
                    continue;
                }
                k += 1;
                continue;
            };
            // Holding: they face the dead but do not move off their ground.
            let holding = mode == Mode::Hold;
            let lance = &self.lances[k];
            let (dx, dy) = (target.0 - lance.anchor.0, target.1 - lance.anchor.1);
            let d = dx.hypot(dy).max(0.01);
            if let Some(since) = lance.mustering {
                // Formed up, facing the dead, before setting out.
                let formed = self.lances[k].members.iter().enumerate().all(|(place, id)| {
                    let at = self.place_in(k, place);
                    self.soldiers.iter().find(|s| s.id == *id).is_none_or(|s| (s.x - at.0).hypot(s.y - at.1) < 6.0)
                });
                self.lances[k].facing = (dx / d, dy / d);
                if formed || self.clock.tick >= since + MUSTER_TICKS {
                    self.lances[k].mustering = None;
                }
                k += 1;
                continue;
            }
            let members: Vec<&Soldier> = self.soldiers.iter().filter(|s| self.lances[k].members.contains(&s.id)).collect();
            let spears = members.iter().any(|s| s.arm.front());
            // Mounted bowmen alone keep their distance; raiders among them
            // charge once none has an arrow left.
            let riders = members.iter().all(|s| s.arm.mounted() && s.arm.bow());
            let raiders = members.iter().any(|s| s.arm == Arm::Raider);
            if raiders && members.iter().filter(|s| s.arm == Arm::Raider).all(|s| s.arrows == 0) {
                self.lances[k].charging = true;
            }
            let charging = self.lances[k].charging;
            let hold = if spears || charging { SPEAR_REACH + 3.0 } else { BOW_RANGE * 0.7 };
            self.lances[k].facing = (dx / d, dy / d);
            if holding {
            } else if riders && !charging && d < KEEP_OFF {
                // Too close: fall back, away from them - unless there is no
                // way back (water, a building, the edge), and then raiders charge.
                let anchor = self.lances[k].anchor;
                let back = (anchor.0 - dx / d * KEEP_OFF, anchor.1 - dy / d * KEEP_OFF);
                let c = CELL as f32;
                let open = |p: (f32, f32)| self.nav.cost_at((p.0 / c).floor() as i32, (p.1 / c).floor() as i32) > 0;
                let mid = (anchor.0 - dx / d * KEEP_OFF / 2.0, anchor.1 - dy / d * KEEP_OFF / 2.0);
                if open(back) && open(mid) {
                    self.advance(k, back);
                } else if raiders {
                    self.lances[k].charging = true;
                }
            } else if d > hold {
                self.advance(k, target);
            }
            k += 1;
        }
    }

    /// One step of the lance's front toward `target`, by the lance's own
    /// flow field, made afresh as the dead move.
    fn advance(&mut self, k: usize, target: (f32, f32)) {
        let c = CELL as f32;
        let goal = ((target.0 / c) as i32, (target.1 / c) as i32);
        let lance = &self.lances[k];
        let stale = lance.field.is_none() || (goal.0 - lance.goal.0).abs() + (goal.1 - lance.goal.1).abs() > 4;
        if stale && (self.clock.tick + k as u64).is_multiple_of(10) {
            let n = self.nav.n;
            let g = (goal.0.clamp(0, n as i32 - 1) as usize, goal.1.clamp(0, n as i32 - 1) as usize);
            let field = build_field(&self.nav.cost, n, g, Some(LANCE_FIELD_CELLS));
            let lance = &mut self.lances[k];
            (lance.field, lance.goal) = (Some(field), goal);
        }
        let lance = &mut self.lances[k];
        let (ax, ay) = lance.anchor;
        let (cx, cy) = ((ax / c).floor() as i32, (ay / c).floor() as i32);
        let dir = lance.field.as_ref().map_or(DIR_NONE, |f| f.dir_at(cx, cy));
        let to = match dir {
            DIR_NONE | DIR_GOAL => target,
            d => {
                let (dx, dy) = DIRS[d as usize];
                ((cx + dx) as f32 * c + c / 2.0, (cy + dy) as f32 * c + c / 2.0)
            }
        };
        let d = (to.0 - ax).hypot(to.1 - ay).max(0.01);
        // A lance goes at the pace of its slowest.
        let pace = self.soldiers.iter().filter(|s| lance.members.contains(&s.id)).map(Soldier::speed).fold(f32::MAX, f32::min).min(SOLDIER_SPEED * RIDE_PACE) * LANCE_PACE;
        let lance = &mut self.lances[k];
        lance.anchor = (ax + (to.0 - ax) / d * pace, ay + (to.1 - ay) / d * pace);
    }

    /// Where the soldier in `place` stands in lance `k`: spearmen side by
    /// side across the front, bowmen in rows of eight behind them.
    fn place_in(&self, k: usize, place: usize) -> (f32, f32) {
        let lance = &self.lances[k];
        let front = lance.members.iter().filter(|id| self.soldiers.iter().any(|s| s.id == **id && s.arm.front())).count();
        let (fx, fy) = lance.facing;
        let (sx, sy) = (-fy, fx);
        let (back, across) = if place < front {
            (0.0, (place as f32 - (front as f32 - 1.0) / 2.0) * 5.0)
        } else {
            let j = place - front;
            let rows_from = if front > 0 { 8.0 } else { 0.0 };
            let in_row = (lance.members.len() - front - j / 8 * 8).min(8);
            (rows_from + (j / 8) as f32 * 5.0, ((j % 8) as f32 - (in_row as f32 - 1.0) / 2.0) * 4.0)
        };
        (lance.anchor.0 - fx * back + sx * across, lance.anchor.1 - fy * back + sy * across)
    }

    /// The lance is done: its soldiers go back to their garrisons.
    fn stand_down(&mut self, k: usize) {
        let lance = self.lances.swap_remove(k);
        let moved = self.lances.len() as u16;
        let mut soldiers = std::mem::take(&mut self.soldiers);
        for s in soldiers.iter_mut() {
            if lance.members.contains(&s.id) {
                s.lance = NONE;
                let g = s.garrison;
                self.route_soldier(s, g);
            } else if s.lance == moved {
                // The last lance took the place of the one stood down.
                s.lance = k as u16;
            }
        }
        self.soldiers = soldiers;
    }

    /// A soldier in a lance: to their place, and at the dead within reach -
    /// a spearman striking, a bowman shooting; a bowman with an empty quiver
    /// goes for arrows to the nearest store that has them.
    fn fight(&mut self, s: &mut Soldier) {
        let Some(place) = self.lances.get(s.lance as usize).and_then(|l| l.members.iter().position(|&id| id == s.id)) else {
            s.lance = NONE;
            let g = s.garrison;
            return self.route_soldier(s, g);
        };
        let at = self.place_in(s.lance as usize, place);
        // Straight to their place - or, with something in the way (their own
        // garrison, often), round it by a way found to it.
        let far = (at.0 - s.x).hypot(at.1 - s.y) > 12.0;
        if far && s.path.get(s.next).is_some() {
            walk(s, s.speed());
        } else {
            let before = (at.0 - s.x).hypot(at.1 - s.y);
            self.step_to(s, at);
            // (Sliding along what is in the way gets them no nearer.)
            let stuck = before - (at.0 - s.x).hypot(at.1 - s.y) < s.speed() * 0.3;
            if far && stuck && (self.clock.tick + s.id as u64).is_multiple_of(5) {
                self.detour(s, at);
            }
        }
        let lance = &self.lances[s.lance as usize];
        s.look = (s.x + lance.facing.0 * 10.0, s.y + lance.facing.1 * 10.0);
        // Up on a wall, a bowman sees and shoots further.
        let on_wall = self.world.inside(s.x as i32, s.y as i32) && is_wall(self.world.cover[self.world.idx(s.x as usize, s.y as usize)]);
        // A raider shoots while the lance keeps its distance, else draws the sword.
        let sword = s.arm == Arm::Raider && (lance.charging || s.arrows == 0);
        let reach = match s.arm {
            Arm::Spear | Arm::Cavalry => SPEAR_REACH,
            Arm::Sword => SWORD_REACH,
            Arm::Raider if sword => SWORD_REACH,
            Arm::Bow | Arm::HorseArcher | Arm::Raider if on_wall => BOW_RANGE * WALL_REACH,
            Arm::Bow | Arm::HorseArcher | Arm::Raider => BOW_RANGE,
        };
        let Some(k) = self.nearest_dead(s.x, s.y, reach) else { return };
        let (tx, ty) = (self.skeletons[k].x, self.skeletons[k].y);
        s.look = (tx, ty);
        if s.cool > 0 {
            return;
        }
        match s.arm {
            Arm::Spear => {
                let d = &mut self.skeletons[k];
                d.hp = d.hp.saturating_sub(SPEAR_HIT);
                (s.cool, s.fought) = (THRUST_TICKS, 0);
            }
            Arm::Sword => {
                let d = &mut self.skeletons[k];
                d.hp = d.hp.saturating_sub(SWORD_HIT);
                (s.cool, s.fought) = (SWORD_SWING, 0);
            }
            Arm::Raider if sword => {
                let d = &mut self.skeletons[k];
                d.hp = d.hp.saturating_sub(SWORD_HIT);
                (s.cool, s.fought) = (SWORD_SWING, 0);
            }
            Arm::Cavalry => {
                let d = &mut self.skeletons[k];
                d.hp = d.hp.saturating_sub(CHARGE_HIT);
                (s.cool, s.fought) = (THRUST_TICKS, 0);
            }
            Arm::Bow | Arm::HorseArcher | Arm::Raider if s.arrows > 0 => {
                // Loosed at where they stand, a little off.
                let spread = |r: &mut crate::rng::Rng| (r.f32() - 0.5) * 2.0 * ARROW_SPREAD;
                let (ax, ay) = (tx + spread(&mut self.rng), ty + spread(&mut self.rng));
                let d = (ax - s.x).hypot(ay - s.y).max(0.01);
                let left = (d / ARROW_SPEED).ceil() as u16;
                let iron = s.iron_arrows > 0;
                self.arrows_flying.push(Arrow { x: s.x, y: s.y, vx: (ax - s.x) / left as f32, vy: (ay - s.y) / left as f32, left, iron });
                s.arrows -= 1;
                s.iron_arrows -= iron as u8;
                (s.cool, s.fought) = (SHOOT_TICKS, 0);
            }
            // (A raider with no arrows has drawn the sword, above.)
            Arm::Raider => {}
            Arm::Bow | Arm::HorseArcher => {
                if let Some(store) = self.arrow_store(s.x, s.y) {
                    (s.duty, s.store) = (Duty::Refill, store);
                }
            }
        }
    }

    /// A way for a soldier round what stands between them and `to`: the
    /// cells of a flow field made to it, followed from where they stand.
    fn detour(&self, s: &mut Soldier, to: (f32, f32)) {
        let (c, n) = (CELL as f32, self.nav.n);
        let goal = ((to.0 / c).clamp(0.0, n as f32 - 1.0) as usize, (to.1 / c).clamp(0.0, n as f32 - 1.0) as usize);
        let reach = (((to.0 - s.x).hypot(to.1 - s.y) / c) as usize + 8).min(LANCE_FIELD_CELLS);
        let field = build_field(&self.nav.cost, n, goal, Some(reach));
        let (mut cx, mut cy) = ((s.x / c).floor() as i32, (s.y / c).floor() as i32);
        s.path.clear();
        s.next = 0;
        for _ in 0..4 * reach {
            let d = field.dir_at(cx, cy);
            if d == DIR_NONE || d == DIR_GOAL {
                break;
            }
            let (dx, dy) = DIRS[d as usize];
            (cx, cy) = (cx + dx, cy + dy);
            s.path.push((cx as f32 * c + c / 2.0, cy as f32 * c + c / 2.0));
        }
    }

    /// The nearest store with arrows in it, within REFILL_REACH.
    fn arrow_store(&self, x: f32, y: f32) -> Option<u16> {
        self.stores
            .iter()
            .copied()
            .filter_map(|i| {
                let b = self.buildings[i as usize].as_ref().filter(|b| Cargo::QUIVER.iter().any(|&c| b.goods[c as usize] > 0))?;
                let d = (b.pose.x - x).hypot(b.pose.y - y);
                (d < REFILL_REACH).then_some((d, i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    /// The nearest of the dead within `r`.
    fn nearest_dead(&self, x: f32, y: f32, r: f32) -> Option<usize> {
        (0..self.skeletons.len())
            .map(|k| ((self.skeletons[k].x - x).powi(2) + (self.skeletons[k].y - y).powi(2), k))
            .filter(|&(d, _)| d < r * r)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    /// A step toward `to` - straight, or along a wall in the way.
    fn step_to(&self, s: &mut Soldier, to: (f32, f32)) {
        let (dx, dy) = (to.0 - s.x, to.1 - s.y);
        let d = dx.hypot(dy);
        if d < 0.3 {
            return;
        }
        let step = s.speed().min(d);
        let (mx, my) = (dx / d * step, dy / d * step);
        let free = |x: f32, y: f32| self.world.inside(x as i32, y as i32) && {
            // Soldiers climb onto the walls and walk along the top.
            let c = self.world.cover[self.world.idx(x as usize, y as usize)];
            !stands_up(c) || is_wall(c)
        };
        for (ox, oy) in [(mx, my), (step * dx.signum(), 0.0), (0.0, step * dy.signum())] {
            if (ox != 0.0 || oy != 0.0) && free(s.x + ox, s.y + oy) {
                (s.x, s.y) = (s.x + ox, s.y + oy);
                return;
            }
        }
    }

    /// Arrows fly on; where one comes down within ARROW_HIT of one of the
    /// dead, it strikes.
    fn fly_arrows(&mut self) {
        let mut arrows = std::mem::take(&mut self.arrows_flying);
        arrows.retain_mut(|a| {
            (a.x, a.y) = (a.x + a.vx, a.y + a.vy);
            a.left -= 1;
            if a.left > 0 {
                return true;
            }
            // A wooden point as often glances off the bone as bites.
            if let Some(k) = self.nearest_dead(a.x, a.y, ARROW_HIT)
                && (a.iron || self.rng.f32() < WOOD_ARROW_BITE)
            {
                let d = &mut self.skeletons[k];
                d.hp = d.hp.saturating_sub(1);
            }
            false
        });
        self.arrows_flying = arrows;
    }

    /// Soldiers under arms, and how many of them are bowmen.
    pub fn under_arms(&self) -> (usize, usize) {
        (self.soldiers.len(), self.soldiers.iter().filter(|s| s.arm.bow()).count())
    }
}

/// A step straight toward `to`, over the garrison's own yard (which is
/// part of the building, so `step_to` would not go on it).
fn stride(s: &mut Soldier, to: (f32, f32)) {
    let (dx, dy) = (to.0 - s.x, to.1 - s.y);
    let d = dx.hypot(dy);
    if d > 0.01 {
        let step = s.speed().min(d);
        (s.x, s.y) = (s.x + dx / d * step, s.y + dy / d * step);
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
