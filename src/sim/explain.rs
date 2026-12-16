//! Why a villager is doing what they do (owner, 2026-11-20: "when I click an
//! NPC I want to know why he is doing what he is doing"). Each villager's
//! choice is recorded where it is made (`Npc::reason`, `Npc::errand`) and
//! put into words here, with the places and figures behind it.

/// What a villager last chose to do, and why: set where the choice is made
/// (`Game::step_npc`'s wants, the odd jobs of the jobless).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Reason {
    /// Nothing recorded yet (a game just loaded, a newcomer).
    #[default]
    None,
    // By day.
    /// An empty cart going back where it is kept.
    CartBack,
    /// A hunter bringing the kills to the lodge, to be dressed there.
    GameHome,
    /// A forester stacking logs at the hut for its hand cart.
    LogsHome,
    /// A load carried on to where it is wanted (`Npc::drop`).
    CarryOn,
    /// What is in hand taken to the nearest store with room for it.
    Deliver,
    /// To a store for what the workplace has run out of.
    FetchInput,
    /// To work at the workplace.
    ToWork,
    /// A guard on the rounds.
    Rounds,
    /// A night guard sleeping by day.
    NightRest,
    /// A hauler getting a cart before setting out.
    GetCart,
    /// An errand (`Npc::errand` says which).
    Errand,
    /// A hauler with no load to carry, waiting at the center.
    HaulerWaits,
    /// Nothing to do: at the fire or the market.
    NothingToDo,
    /// Odd jobs of the jobless while the stores are short.
    Fell,
    Forage,
    Mow,
    Stones,
    /// Paving a busy path with the day's road stone (`roads.rs`).
    Pave,
    // Of an evening.
    /// Fuel or food in hand going home.
    HomeLoad,
    /// Food from the workplace or the catch going home to the pantry.
    FoodHome,
    /// Supper at home, from the pantry.
    SupperHome,
    /// Supper at a market or a store: nothing in the pantry.
    SupperOut,
    Fuel,
    Clothes,
    /// A bow of their own, or arrows for it (`archers.rs`).
    Bow,
    Arrows,
    /// Food for the pantry.
    Pantry,
    /// The evening at the fire or the alehouse.
    EveningFire,
    /// A child, back to play.
    ChildHome,
    // By night.
    NightDuty,
    Bed,
    Tent,
    /// Homeless on a winter night: in out of the cold.
    WinterShelter,
    /// Homeless: the night by the fire.
    NightFire,
}

/// Which errand a free hand took on (`Game::claim_errand`), and so why.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Errand {
    #[default]
    None,
    /// Kept on with the errand already taken.
    Same,
    /// A starred site calls before anything.
    Star,
    /// A load into a soldiers' store: before any civil load (and in war
    /// before a starred site too).
    Military,
    /// Carrying out what their own workplace has made.
    OwnOutput,
    /// An urgent load into a workplace or site that has run out.
    UrgentInto,
    /// Building a site (the forester's hut first, then the nearest).
    Build,
    /// Putting a new roof on a house.
    Roof,
    /// Working in a building's upgrade.
    Upgrade,
    /// Fetching goods waiting at a mine, kiln or yard for a store.
    Pickup,
    /// One of the haulers' urgent loads.
    UrgentHaul,
    /// One of the haulers' loads.
    Haul,
    /// Arms waiting at a smith, fetched for the soldiers before any civil
    /// load (2026-11-24).
    Arms,
    /// An upgrade's materials: after the starred sites and the soldiers'
    /// loads, before any other (2026-11-30).
    UpgradeLoad,
    /// A stack on the ground where a building was pulled down, carried off
    /// at a medium call (2026-12-01).
    Stack,
    /// A load by the player's targets and ticks on the yards and barns
    /// (2026-12-03).
    Asked,
    /// A mason mending a damaged building, or fetching what it is mended
    /// with (2026-12-03).
    Mend,
    MendLoad,
}

use super::building::{Kind, NONE};
use super::npc::{Cargo, Npc, State};
use super::Game;
use crate::config::*;

impl Game {
    /// What a villager is doing and why, in lines for their note under its
    /// title (`Game::who`): what they do, why, where they go on to, their
    /// cart and why they have it. (Their home and their next stop were
    /// dropped from it on 2026-11-22, the owner's; what they have with them
    /// is drawn as a list, `Game::carried_by`.)
    pub fn explain(&self, n: &Npc) -> Vec<String> {
        let day = self.clock.day();
        let place = |i: u16| self.kind_of(i).map_or("NOWHERE".to_string(), |k| format!("THE {}", k.name()));
        let job = self.kind_of(n.job);
        let (doing, why) = self.doing_and_why(n, job);
        let mut lines = vec![format!("DOING: {doing}")];
        for (k, w) in why.into_iter().enumerate() {
            lines.push(if k == 0 { format!("WHY: {w}") } else { format!("     {w}") });
        }
        if n.drop != NONE && n.drop != n.dest {
            lines.push(format!("THEN ON TO {}", place(n.drop)));
        }
        if n.cart > 0 {
            lines.push(self.cart_why(n));
        }
        // What makes them faster or slower, and by how much.
        let work = if n.adult(day) { self.work_bonuses(n).to_vec() } else { Vec::new() };
        let walk = n.walk_bonuses(self.clock.cold(), day);
        for ((pace, why), what) in work.into_iter().map(|b| (b, "WORK")).chain(walk.map(|b| (b, "WALKING"))).filter(|((pace, _), _)| *pace != 1.0) {
            lines.push(format!("{:+.0}% {what}: {why}", (pace - 1.0) * 100.0));
        }
        if n.adult(day) && n.hunger > 0 {
            lines.push(format!("HUNGRY {} DAYS", n.hunger));
        }
        lines
    }

    /// What a villager has with them, for their note's list (the owner,
    /// 2026-12-03: "like the statistics or storage views"): the good whose
    /// icon it has, its name and how many - their cart, their load, their
    /// bow and its arrows, their coat.
    pub fn carried_by(&self, n: &Npc) -> Vec<(Cargo, &'static str, u32)> {
        let mut v = Vec::new();
        match n.cart {
            0 => {}
            _ if self.with_water_cart(n) => v.push((Cargo::HorseCarts, "WATER CART", 1)),
            2 => v.push((Cargo::HorseCarts, "HORSE CART", 1)),
            _ => v.push((Cargo::Carts, "HAND CART", 1)),
        }
        if n.carry > 0 {
            v.push((n.cargo, n.cargo.name(), n.cargo.shown(n.carry as u32)));
        }
        if n.bow {
            v.push((Cargo::Bows, "BOW", 1));
        }
        let arrows = [(Cargo::Arrows, "IRON ARROWS", n.iron_arrows), (Cargo::WoodArrows, "WOODEN ARROWS", n.arrows.saturating_sub(n.iron_arrows))];
        v.extend(arrows.into_iter().filter(|a| a.2 > 0).map(|(c, name, k)| (c, name, k as u32)));
        if n.worn_out > self.clock.day() as i32 {
            v.push(if n.coat { (Cargo::Coats, "WARM COAT", 1) } else { (Cargo::Clothes, "COAT", 1) });
        }
        v
    }

    /// A villager's title: their trade (`Kind::worker`), or what else they are.
    pub fn who(&self, n: &Npc) -> String {
        if n.guest {
            return "MOVING AWAY".to_string();
        }
        if !n.adult(self.clock.day()) {
            return "CHILD".to_string();
        }
        match self.kind_of(n.job) {
            Some(Kind::Logistics) if n.temp => "TEMPORARY HAULER".to_string(),
            Some(k) => k.worker().to_string(),
            None => "FREE HAND".to_string(),
        }
    }

    /// The cart they pull, and why they have it.
    fn cart_why(&self, n: &Npc) -> String {
        let what = if n.cart == 2 { "HORSE CART" } else { "HAND CART" };
        if self.with_water_cart(n) {
            return "FIRE WAGON: THE FIRE BRIGADE'S, DRIVEN TO A FIRE AND BACK BY THE FIRST TO REACH IT".to_string();
        }
        if n.mine_cart != NONE {
            let name = self.kind_of(n.mine_cart).map_or("WORKPLACE", |k| k.name());
            return format!("{what}: THE {name}'S OWN, TAKING ITS OUTPUT TO A STORE");
        }
        if self.kind_of(n.job) == Some(Kind::Logistics) {
            return format!("{what}: A HAULER TAKES ONE FROM ITS CENTER - A HORSE CART WHEN A FED HORSE IS THERE");
        }
        if n.carry == 0 && n.drop == NONE {
            return format!("{what}: LOAD DELIVERED, TAKING IT BACK TO A STORE");
        }
        format!("{what}: TAKEN AT THE STORE IT FETCHED FROM, TO CARRY MORE AT ONCE - IT GOES BACK ONCE THE LOAD IS IN")
    }

    fn doing_and_why(&self, n: &Npc, job: Option<Kind>) -> (String, Vec<String>) {
        let place = |i: u16| self.kind_of(i).map_or("NOWHERE".to_string(), |k| format!("THE {}", k.name()));
        let s = |x: &str| x.to_string();
        let v = |x: &str| vec![x.to_string()];
        // Interruptions first: these are what they are, whatever was chosen.
        match n.state {
            State::Flee => return (format!("RUNNING TO {}", place(n.dest)), v("THE DEAD ARE NEAR: TO SHELTER")),
            State::Hide => return (format!("HIDING IN {}", place(n.dest)), v("THE DEAD ARE NEAR, TILL THEY HAVE GONE BY")),
            State::Shoot => return (s("SHOOTING AT THE DEAD"), vec![format!("{} ARROWS LEFT - THEN BACK TO WHAT THEY WERE DOING", n.arrows)]),
            State::Fire if self.with_water_cart(n) && n.cart == 0 => return (format!("RUNNING TO THE FIRE BRIGADE FOR {}", place(n.dest)), v("IT IS ON FIRE: THE NEAREST TO THE BRIGADE RUN TO IT, THE FIRST DRIVES ITS WAGON THERE")),
            State::Fire if self.with_water_cart(n) => return (format!("AT THE FIRE WAGON'S PUMP AT {}", place(n.dest)), v("IT IS ON FIRE: THE FIRE BRIGADE'S WAGON PUTS IT OUT, NO BUCKET LINE NEEDED")),
            State::Fire if self.water_cart_at(n.dest).is_some() => return (format!("WITH THE FIRE WAGON AT {}", place(n.dest)), v("IT IS ON FIRE: THE BRIGADE'S CREW THROW WATER FROM ITS WAGON")),
            State::Fire => return (format!("IN THE BUCKET LINE AT {}", place(n.dest)), v("IT IS ON FIRE: EVERYONE NEAR HELPS PUT IT OUT")),
            State::Supply => {
                let leg = n.supply.map(|s| s.leg);
                let doing = match leg {
                    Some(crate::sim::supply::Leg::ToCart) => s("TO THE HAULER'S FOR A HORSE CART OF ARROWS"),
                    Some(crate::sim::supply::Leg::ToStore) => format!("TO {} FOR ARROWS", place(n.dest)),
                    Some(crate::sim::supply::Leg::Out) => s("TAKING ARROWS OUT TO BOWMEN IN THE FIELD"),
                    _ => s("WITH A CART OF ARROWS BEHIND THE BOWMEN'S LINE"),
                };
                return (doing, v("A COMPANY OF BOWMEN OUT IN THE FIELD IS SHORT OF ARROWS, WITH NONE NEAR"));
            }
            State::Chat => return (s("TALKING WITH SOMEONE MET ON THE WAY"), v("A SHORT STOP, THEN ON WITH WHAT THEY WERE DOING")),
            State::Cheer => return (s("LOOKING AT A BUILDING JUST FINISHED"), v("A SHORT STOP, THEN ON WITH WHAT THEY WERE DOING")),
            State::Rest => return (s("ON A BREAK ON THE BENCH"), v("A REST BETWEEN SPELLS OF WORK")),
            State::Wait => return (s("STANDING STILL"), v("NO WAY FOUND TO WHERE THEY WANT TO GO: TRYING AGAIN SOON")),
            State::Arrive => return (s("WALKING IN FROM THE EDGE OF THE MAP"), v("A NEWCOMER COME TO LIVE HERE")),
            State::Leave => return (s("WALKING ON, OUT OF THE MAP"), v("LEAVING THE TOWN FOR GOOD")),
            State::Camp => return (s("IN CAMP FOR THE NIGHT"), v("ON THE ROAD WHEN NIGHT FELL")),
            State::Play => return (s("PLAYING ROUND THE HOUSE"), v("A CHILD: PLAY, AND HOME TO EAT")),
            State::Gone => return (s("GONE"), Vec::new()),
            _ => {}
        }
        // The work of their trade.
        if let Some(k) = job {
            let at_work = matches!(n.state, State::Work | State::ToWork | State::ToPier)
                || (matches!(n.state, State::Chop | State::Buck | State::ToSpot) && k == Kind::Woodcutter)
                || (matches!(n.state, State::Forage | State::ToForage) && matches!(k, Kind::Forager | Kind::Hunter))
                || (matches!(n.state, State::Mow | State::ToMow) && k == Kind::HayCutter);
            if at_work && !matches!(n.reason, Reason::GameHome | Reason::LogsHome | Reason::CartBack) {
                let doing = match n.state {
                    State::ToWork => format!("WALKING TO WORK AT THE {}", k.name()),
                    State::ToPier => s("WALKING OUT TO THE BOAT"),
                    State::Chop | State::ToSpot => s("FELLING TREES"),
                    State::Buck => s("CUTTING UP A FELLED TREE"),
                    State::Forage | State::ToForage => s("OUT IN THE WOODS, HUNTING AND FORAGING"),
                    State::Mow | State::ToMow => s("MOWING GRASS FOR HAY"),
                    _ => format!("WORKING AT THE {}", k.name()),
                };
                return (doing, vec![format!("THEIR TRADE, IN WORKING HOURS - {} HAS WORK FOR THEM", place(n.job))]);
            }
        }
        // Clearing a site of its trees and stones, as one of its builders.
        if matches!(n.state, State::Chop | State::ToSpot | State::Buck) && n.site != NONE && self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.built) {
            return (format!("CLEARING THE SITE OF {}", place(n.site)), v("ITS TREES AND STONES GO BEFORE IT IS BUILT - THEIR WOOD AND STONE GO TO IT"));
        }
        let cargo = n.cargo.name();
        let (target, wood) = (self.odd_job_aim(super::npc::Cargo::Wood), self.wood);
        match n.reason {
            Reason::CartBack => (format!("TAKING THE EMPTY CART TO {}", place(n.dest)), v("ITS LOAD IS DELIVERED: CARTS ARE KEPT AT A STORE OR WHERE THEY BELONG")),
            Reason::GameHome => (s("BRINGING THE KILL TO THE LODGE"), v("MEAT AND HIDES ARE DRESSED AT THE LODGE, AND WAIT THERE FOR THE HAULERS")),
            Reason::LogsHome => (s("STACKING LOGS AT THE FORESTER'S HUT"), v("THE HUT'S HAND CART TAKES THEM ON TO A STORE")),
            Reason::CarryOn => (format!("CARRYING {cargo} TO {}", place(n.drop)), self.errand_why(n)),
            Reason::Deliver => (format!("TAKING {cargo} TO {}", place(n.dest)), v("SOMETHING IN HAND IS PUT IN THE NEAREST STORE WITH ROOM FOR IT")),
            Reason::FetchInput => (format!("FETCHING {cargo} FROM {}", place(n.dest)), vec![format!("{} HAS RUN OUT OF WHAT IT WORKS WITH", place(n.job))]),
            Reason::ToWork => (format!("WALKING TO WORK AT {}", place(n.job)), v("WORKING HOURS")),
            Reason::Rounds => (s("WALKING THE ROUNDS"), v("A GUARD ON THE DAY WATCH")),
            Reason::NightRest => (s("SLEEPING BY DAY"), v("A GUARD ON THE NIGHT WATCH")),
            Reason::GetCart => (format!("GETTING A CART AT {}", place(n.dest)), v("A HAULER SETS OUT WITH A CART")),
            Reason::Errand => {
                let site_built = self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built);
                let doing = if n.state == State::Build {
                    format!("BUILDING {}", place(n.site))
                } else if !site_built {
                    format!("ON THE WAY TO BUILD {}", place(n.site))
                } else if n.drop != NONE {
                    format!("GOING TO {} FOR {cargo}, FOR {}", place(n.site), place(n.drop))
                } else {
                    format!("GOING TO FETCH WHAT WAITS AT {}", place(n.site))
                };
                (doing, self.errand_why(n))
            }
            Reason::HaulerWaits => (s("WAITING AT THE CENTER"), v("NO LOAD ON THE HAULERS' LIST")),
            Reason::NothingToDo if !n.adult(self.clock.day()) => (s("STANDING ABOUT"), v("A CHILD: TOO YOUNG TO WORK, AND NO HOUSE TO PLAY BY")),
            Reason::NothingToDo => (s("STANDING ABOUT"), self.idle_why(n)),
            Reason::Fell if n.state == State::ToStore => (format!("WALKING TO {}, TO FELL TREES IN REACH OF IT", place(n.dest)), self.odd_job(n, format!("WOOD {wood} OF {target} - NO TREE IN REACH OF WHERE THEY STOOD"))),
            Reason::Stones if n.state == State::ToStore => (format!("WALKING TO {}, TO PICK UP STONES IN REACH OF IT", place(n.dest)), self.odd_job(n, s("NO LOOSE STONES IN REACH OF WHERE THEY STOOD"))),
            Reason::Pave if n.state == State::ToStore => (format!("WALKING TO {} FOR STONE, TO PAVE A ROAD", place(n.dest)), self.odd_job(n, format!("ROAD STONE TODAY: {} OF {} TAKEN", self.paved_today, self.road_budget()))),
            Reason::Pave => (s("PAVING A ROAD"), self.odd_job(n, format!("ROAD STONE TODAY: {} OF {} TAKEN, THE BUSIEST PATHS FIRST", self.paved_today, self.road_budget()))),
            Reason::Fell => (s("FELLING TREES"), self.odd_job(n, format!("THE STORES HAVE ROOM FOR WOOD: {wood} OF {target} GATHERED"))),
            Reason::Forage => (s("FORAGING IN THE WOODS"), self.odd_job(n, s("FOOD IS SHORT"))),
            Reason::Mow => (s("MOWING GRASS FOR HAY"), self.odd_job(n, s("THE HORSES WANT MORE HAY"))),
            Reason::Stones => (s("PICKING UP LOOSE STONES"), self.odd_job(n, format!("THE STORES HAVE ROOM FOR STONE: {} OF {} GATHERED", self.stone, self.odd_job_aim(super::npc::Cargo::Stone)))),
            Reason::HomeLoad => (format!("CARRYING {cargo} HOME"), v("EVENING: WHAT THE HOUSE NEEDS GOES HOME")),
            Reason::FoodHome => (s("TAKING FOOD HOME"), v("EVENING: FOOD FROM WORK OR THE CATCH GOES TO THE PANTRY")),
            Reason::SupperHome => (s("GOING HOME FOR SUPPER"), v("EVENING, NOT EATEN TODAY, FOOD IN THE PANTRY")),
            Reason::SupperOut => (format!("GOING TO {} FOR SUPPER", place(n.dest)), v("EVENING, NOT EATEN TODAY, AND NO FOOD AT HOME")),
            Reason::Fuel => (format!("GOING TO {} FOR FUEL", place(n.dest)), v("THE HOUSE IS LOW ON FIREWOOD")),
            Reason::Clothes => (format!("GOING TO {} FOR A COAT", place(n.dest)), v(if n.dressed(self.clock.next_spring() as u32 - 1) { "A WARMER ONE FOR THE WINTER" } else { "NONE TO WEAR THROUGH THE WINTER" })),
            Reason::Bow => (format!("GOING TO {} FOR A BOW", place(n.dest)), v("THE TOWN HAS BOWS TO SPARE: ONE FOR EVERY GROWN-UP")),
            Reason::Arrows => (format!("GOING TO {} FOR ARROWS", place(n.dest)), v("THEIR BOW HAS NO ARROWS LEFT")),
            Reason::Pantry => (format!("GOING TO {} FOR FOOD FOR THE PANTRY", place(n.dest)), v("THE PANTRY HAS ROOM AND THE STORES FOOD TO SPARE")),
            Reason::EveningFire => (s("SPENDING THE EVENING AT THE FIRE"), v("WORK IS DONE FOR THE DAY")),
            Reason::ChildHome => (s("GOING HOME"), v("A CHILD: BACK TO PLAY BY THE HOUSE")),
            Reason::NightDuty => (s("ON THE NIGHT WATCH"), v("A GUARD ON THE NIGHT SHIFT")),
            Reason::Bed => (s(if n.state == State::Home { "AT HOME" } else { "GOING HOME" }), v("NIGHT: TO BED")),
            Reason::Tent => (s("GOING TO THEIR TENT"), v("NIGHT, AND NO HOUSE OF THEIR OWN")),
            Reason::WinterShelter => (format!("SHELTERING IN {}", place(n.dest)), v("A WINTER NIGHT, AND NO HOUSE OF THEIR OWN")),
            Reason::NightFire => (s("SPENDING THE NIGHT BY THE FIRE"), v("NO HOUSE OR TENT OF THEIR OWN")),
            Reason::None => match n.state {
                State::Home => (s("AT HOME"), Vec::new()),
                State::Porch => (s("SITTING ON THE PORCH"), v("WORK IS DONE FOR THE DAY")),
                State::Tent | State::ToTent => (s("AT THEIR TENT"), v("NO HOUSE OF THEIR OWN")),
                _ => (format!("{:?}", n.state).to_uppercase(), Vec::new()),
            },
        }
    }

    /// An odd job of a free hand: why it is wanted, and why they are free.
    fn odd_job(&self, n: &Npc, wanted: String) -> Vec<String> {
        let mut why = vec![wanted];
        why.push(match self.kind_of(n.job) {
            Some(k) => format!("THE {} HAS NO WORK FOR THEM JUST NOW, NOR IS THERE A SITE OR LOAD", k.name()),
            None => "NO JOB, NO SITE TO BUILD, NO LOAD TO CARRY".to_string(),
        });
        why
    }

    /// Why a free hand took this errand (`Npc::errand`).
    fn errand_why(&self, n: &Npc) -> Vec<String> {
        let place = |i: u16| self.kind_of(i).map_or("NOWHERE".to_string(), |k| format!("THE {}", k.name()));
        let to = place(n.drop);
        let cargo = n.cargo.name();
        // (A site taken on to build, finished since: what waits there is fetched.)
        let site_built = self.buildings.get(n.site as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built);
        let errand = if n.errand == Errand::Build && site_built && n.state != State::Build { Errand::Pickup } else { n.errand };
        let mut why = vec![match errand {
            Errand::Star => "A STARRED SITE CALLS BEFORE ANYTHING ELSE".to_string(),
            Errand::Military if self.at_war() => format!("WAR: {to} WANTS {cargo} - SOLDIERS' LOADS GO BEFORE ALL ELSE"),
            Errand::Military => format!("{to} WANTS {cargo}: SOLDIERS' LOADS GO BEFORE ANY CIVIL ONE"),
            Errand::OwnOutput => "THEIR OWN WORKPLACE HAS MADE MORE THAN IT CAN KEEP: IT IS CARRIED OUT FIRST".to_string(),
            Errand::UrgentInto => format!("{to} HAS RUN OUT OF {cargo}: AN URGENT LOAD, TAKEN BEFORE ANY OTHER WORK"),
            Errand::Build => "A SITE NEEDING HANDS - THE FORESTER'S HUT FIRST, ELSE THE NEAREST".to_string(),
            Errand::Mend => "IT IS DAMAGED: A MASON MENDS BEFORE BUILDING".to_string(),
            Errand::MendLoad => format!("{to} IS DAMAGED: {cargo} TO MEND IT WITH"),
            Errand::Roof => "A HOUSE HAS EARNED A NEW ROOF AND ITS MATERIAL IS THERE".to_string(),
            Errand::Upgrade => "AN UPGRADE IS ORDERED AND ITS MATERIALS ARE THERE".to_string(),
            Errand::Pickup => format!("GOODS WAIT AT {} FOR A STORE", place(n.site)),
            Errand::Stack => "A STACK LIES WHERE A BUILDING WAS PULLED DOWN: CARRIED OFF BEFORE BUILDING AND OTHER LOADS".to_string(),
            Errand::UrgentHaul => format!("{to} IS OUT OF {cargo}: AN URGENT LOAD ON THE HAULERS' LIST"),
            Errand::Haul => format!("{to} WANTS {cargo}: A LOAD ON THE HAULERS' LIST"),
            Errand::Asked => format!("{cargo} FOR {to}: BY THE TARGETS AND TICKS SET ON THE STORES"),
            Errand::Arms => format!("ARMS WAIT AT {}: FETCHED FOR THE SOLDIERS BEFORE ANY CIVIL LOAD", place(n.site)),
            Errand::UpgradeLoad => format!("{to} IS BEING UPGRADED: ITS {cargo} GOES BEFORE ANY OTHER CIVIL LOAD"),
            Errand::Same | Errand::None => "AN ERRAND TAKEN ON EARLIER".to_string(),
        }];
        if n.job != NONE && !matches!(self.kind_of(n.job), Some(Kind::Logistics | Kind::Mason)) {
            why.push(if self.builders_short { format!("{} CAN SPARE THEM: MORE SITES WANT HANDS THAN THERE ARE", place(n.job)) } else { format!("{} HAS NO WORK FOR THEM JUST NOW", place(n.job)) });
        }
        why
    }

    /// Why a free hand is standing about: each kind of work they could do,
    /// and why it is not wanted or not to be had.
    pub fn idle_why(&self, n: &Npc) -> Vec<String> {
        use super::npc::Cargo;
        let mut why = Vec::new();
        if n.job != NONE {
            why.push(format!("THE {} HAS NO WORK FOR THEM JUST NOW", self.kind_of(n.job).map_or("WORKPLACE", |k| k.name())));
        }
        let open = self.sites.iter().filter(|&&s| self.buildings[s as usize].as_ref().is_some_and(|b| b.builders < b.kind().max_builders())).count();
        why.push(if self.sites.is_empty() { "NO SITE TO BUILD".to_string() } else if open == 0 { format!("ALL {} SITES HAVE THEIR FULL CREW", self.sites.len()) } else { format!("{open} SITES WANT HANDS BUT CANNOT BE BUILT YET (NO MATERIAL ON HAND)") });
        if self.haulers_free > 0 {
            why.push(format!("{} HAULERS WAIT FOR LOADS: FREE HANDS LEAVE THE CARRYING TO THEM", self.haulers_free));
        } else if self.hauls.iter().all(|h| h.loads == 0) {
            why.push("NO LOAD TO CARRY".to_string());
        }
        let (wood, wood_aim) = (self.wood, self.odd_job_aim(Cargo::Wood));
        why.push(if wood >= wood_aim {
            format!("WOOD {wood} - AS MUCH AS IS GATHERED ({wood_aim}): NO FELLING NEEDED")
        } else {
            format!("WOOD {wood} OF {wood_aim}, BUT NO TREE IN REACH OF THE HALL OR A FORESTER'S HUT")
        });
        if self.edible() >= self.pop as u32 * FOOD_SHORT_DAYS {
            why.push("FOOD ENOUGH: NO FORAGING NEEDED".to_string());
        }
        let (stone, stone_aim) = (self.stone, self.odd_job_aim(Cargo::Stone));
        why.push(if stone >= stone_aim { format!("STONE {stone} - AS MUCH AS IS GATHERED ({stone_aim}): NO STONES TO PICK UP") } else { format!("STONE {stone} OF {stone_aim}, BUT NO LOOSE STONES IN REACH") });
        why
    }
}
