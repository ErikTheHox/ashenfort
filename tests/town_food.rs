//! A whole town nobody plays, watched for three things (the owner,
//! 2026-11-28: "run simulations, find food industries that are too weak or
//! too strong ... how the game progresses with fewer citizens at the start
//! ... npc stuck on doors during the day"):
//!
//! - FOOD: what each kind of building made, by good, against the hands it
//!   had - meals per worker-day, year by year, and per building a year; a
//!   pig farm's feed. (`tests/food_balance.rs` weighs each food building
//!   alone, fully staffed; this is what they give in a town the villagers
//!   build.)
//! - DAY lines every four days: people, food, the food buildings, losses.
//!   `CUT=10` starts with that many settlers fewer.
//! - FINDINGS: villagers standing still while meant to be walking (2 h,
//!   8 h, a day), on the same spot at a door from one working hour to the
//!   next (by state and building, with the workplace's state), and put to
//!   wait for want of a way. Most "at a door" lines are people at their
//!   work - a stallholder, a miner at the face, a builder: look for `Wait`,
//!   `ToWork` and `ToStore`.
//!
//! Not part of the suite (it measures):
//! `SEED=1 DAYS=64 cargo test --release --test town_food -- --ignored --nocapture`
//! (LAYOUT valley, open or passes; SIZE the map's side, 8192; RAIDS=0 for
//! none; `FARMS=1` a line for each farm every other noon.) About 8 minutes
//! for two years, 15 for four with no raids.
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose, NONE};
use ashenfort::sim::npc::{Cargo, State, PIG_FEED};
use ashenfort::sim::Setup;
use ashenfort::ui::Session;
use ashenfort::world::*;
use std::collections::{BTreeMap, HashMap};

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// Meals per worker-day, or "-" where nobody works (a house's garden).
fn rate(meals: u64, worker_days: f64) -> String {
    if worker_days >= 1.0 { format!("{:.2}", meals as f64 / worker_days) } else { "-".to_string() }
}

#[derive(Default)]
struct Made {
    worker_hours: f64,
    hours_by_season: [f64; 16],
    building_hours: f64,
    goods: BTreeMap<String, u64>,
    meals_by_season: [u64; 16],
    feed: u64,
}

#[test]
#[ignore = "measures a whole town: see the file's head"]
fn town_food() {
    let (seed, days, raids, size, cut): (u64, u32, u32, usize, usize) = (env("SEED", 1), env("DAYS", 48), env("RAIDS", 1), env("SIZE", 8192), env("CUT", 0));
    let layout = match std::env::var("LAYOUT").unwrap_or_default().as_str() {
        "open" => Layout::Open,
        "passes" => Layout::Passes,
        _ => Layout::Valley,
    };
    let mut sess = Session::start(&Setup { layout, size, seed, wave_later: 0 });
    let game = &mut sess.game;
    game.raids = raids == 1;
    game.stand_in = true;
    let c = size as f32 / 2.0;
    let (sx, sy) = game.world.start();
    let at = if layout == Layout::Open { (c, c) } else { (sx, sy) };
    if game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: at.0.floor() + 0.5, y: at.1.floor() + 0.5, dx: 0.0, dy: 1.0 }).is_err() {
        game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 }).expect("hall");
    }
    // (Only a town planner builds of itself, since 2026-11-27: one by the hall.)
    game.plan_by_hall();
    // CUT grown settlers fewer at the start.
    game.npcs.drain(0..cut.min(game.npcs.len()));
    eprintln!("START seed {seed} {layout:?} size {size} raids {raids}: {} people ({} cut)", game.npcs.len(), cut);

    let mut made: BTreeMap<String, Made> = BTreeMap::new();
    // (By the building's serial too: a place in the list is used again.)
    // (The day each count was read on: a count made as the day turns - a
    // henhouse's eggs, the same every day, till it went on 2026-12-02 -
    // reads the same from one day to the next, and was taken for nothing
    // new until 2026-11-28.)
    let mut seen: HashMap<(usize, u32, usize), (u32, u32)> = HashMap::new();
    let mut fed: HashMap<usize, u32> = HashMap::new();
    // id -> (where, since, reported)
    let mut stood: HashMap<u32, ((f32, f32), u64, u8)> = HashMap::new();
    let mut prev: HashMap<u32, (State, f32, f32)> = HashMap::new();
    let mut hourly: HashMap<u32, (f32, f32)> = HashMap::new();
    let mut finds: BTreeMap<String, (u32, String)> = BTreeMap::new();
    let hit = |finds: &mut BTreeMap<String, (u32, String)>, key: String, detail: String| {
        let e = finds.entry(key).or_insert((0, String::new()));
        if e.0 < 3 {
            e.1 += &format!("\n        {detail}");
        }
        e.0 += 1;
    };
    let hour = DAY_TICKS as u64 / 24;
    let mut day = game.clock.day();
    let mut starved_was = 0;
    for _ in 0..days as u64 * DAY_TICKS as u64 {
        game.tick();
        let tick = game.clock.tick;
        let today = game.clock.day();
        let frac = game.clock.day_frac();
        let (rise, eve, _) = game.clock.schedule();
        let daytime = frac > rise + 0.04 && frac < eve - 0.02;
        let kind_of = |i: u16| game.buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| b.kind());
        // The nearest door to a point: (kind, built, distance).
        let door = |x: f32, y: f32| game.buildings.iter().flatten().map(|b| (b.kind(), b.built, (b.door.0 as f32 - x).hypot(b.door.1 as f32 - y))).min_by(|a, b| a.2.total_cmp(&b.2));
        if tick % 60 == 0 {
            // A pig farm's feed as it is eaten.
            for (i, b) in game.buildings.iter().enumerate() {
                let Some(b) = b.as_ref().filter(|b| b.kind() == Kind::PigFarm) else { continue };
                let now: u32 = PIG_FEED.iter().map(|&c| b.goods[c as usize] as u32).sum();
                let was = fed.insert(i, now).unwrap_or(now);
                made.entry("PigFarm".into()).or_default().feed += was.saturating_sub(now) as u64;
            }
            stood.retain(|id, _| game.npcs.iter().any(|p| p.id == *id));
            for p in &game.npcs {
                if p.guest {
                    continue;
                }
                // No way found.
                let was = prev.insert(p.id, (p.state, p.x, p.y));
                if p.state == State::Wait && was.is_some_and(|w| w.0 != State::Wait) && daytime {
                    let d = door(p.x, p.y);
                    hit(&mut finds, format!("NO WAY (Wait) after {:?}, to {:?}", was.unwrap().0, kind_of(p.dest)), format!("day {today} {:.2} npc {} at ({:.0},{:.0}) job {:?} site {:?} nearest door {:?}", frac, p.id, p.x, p.y, kind_of(p.job), kind_of(p.site), d));
                }
                // Standing still while meant to be walking (or waiting for a way).
                let walking = matches!(p.state, State::ToWork | State::ToSpot | State::ToForage | State::ToStones | State::ToPave | State::ToMow | State::ToStore | State::ToFetch | State::ToTent | State::ToPier | State::ToLoiter | State::ToHome | State::ToBuild | State::Arrive | State::Wait);
                let e = stood.entry(p.id).or_insert(((p.x, p.y), tick, 0));
                if !walking || (p.x - e.0 .0).hypot(p.y - e.0 .1) > 1.5 {
                    *e = ((p.x, p.y), tick, 0);
                } else {
                    for (level, ticks, name) in [(1u8, 2 * hour, "2h"), (2, 8 * hour, "8h"), (3, DAY_TICKS as u64, "24h")] {
                        if e.2 < level && tick - e.1 >= ticks {
                            e.2 = level;
                            let d = door(p.x, p.y);
                            let near = d.filter(|d| d.2 < 4.0).map_or("away from doors".to_string(), |d| format!("at the door of {:?}{}", d.0, if d.1 { "" } else { " (site)" }));
                            hit(&mut finds, format!("STOOD {name} while {:?}, {near}", p.state), format!("day {today} {:.2} npc {} at ({:.0},{:.0}) dest {:?} job {:?} site {:?} cart {} carry {} {:?} path {}/{} hunger {}", frac, p.id, p.x, p.y, kind_of(p.dest), kind_of(p.job), kind_of(p.site), p.cart, p.carry, p.cargo, p.next, p.path.len(), p.hunger));
                        }
                    }
                }
            }
        }
        if tick % hour == 0 {
            // Anyone out of doors on the same spot at a door as an hour ago, in working hours.
            for p in &game.npcs {
                let out = !p.guest && !matches!(p.state, State::Home | State::Tent | State::Camp | State::Gone | State::Hide | State::Flee | State::Porch | State::Play);
                let was = hourly.insert(p.id, (p.x, p.y));
                if !out || !daytime {
                    continue;
                }
                if let (Some(w), Some(d)) = (was, door(p.x, p.y)) {
                    if (w.0 - p.x).hypot(w.1 - p.y) < 1.0 && d.2 < 3.0 {
                        let own = game.buildings.get(p.job as usize).and_then(|b| b.as_ref()).map(|b| format!("stored {} making {:?} input {} has_work {} why {:?} reason {:?} dig {:.2} next {:?} here iron {} coal {} town iron {} spare {} coal {}", b.stored, b.making, b.input, game.has_work(p.job), game.why(p.job), p.reason, b.dig, game.smithing_at(b), b.goods[Cargo::Iron as usize], b.goods[Cargo::Coal as usize], game.iron, game.iron_spare(), game.coal));
                        hit(&mut finds, format!("AN HOUR AT A DOOR while {:?}, of {:?}{}", p.state, d.0, if d.1 { "" } else { " (site)" }), format!("day {today} {:.2} npc {} at ({:.0},{:.0}) dest {:?} job {:?} site {:?} at {:?} cart {} carry {} {:?} | {own:?}", frac, p.id, p.x, p.y, kind_of(p.dest), kind_of(p.job), kind_of(p.site), kind_of(p.at), p.cart, p.carry, p.cargo));
                    }
                }
            }
            if std::env::var("FARMS").is_ok() && (frac - 0.5).abs() < 0.03 && today % 2 == 0 {
                for (i, b) in game.buildings.iter().enumerate() {
                    let Some(b) = b.as_ref().filter(|b| b.kind() == Kind::Farm) else { continue };
                    let canopy = (0..40).flat_map(|dy| (0..40).map(move |dx| (dx, dy))).filter(|&(dx, dy)| { let (x, y) = (b.pose.x as i32 - 100 + dx * 5, b.pose.y as i32 - 100 + dy * 5); game.world.inside(x, y) && game.world.canopy[game.world.idx(x as usize, y as usize)] != 0 }).count();
                    let mut st: BTreeMap<String, u32> = BTreeMap::new();
                    for p in game.npcs.iter().filter(|p| p.job == i as u16) {
                        *st.entry(format!("{:?}", p.state)).or_default() += 1;
                    }
                    eprintln!("FARM day {today} #{i} at ({:.0},{:.0}) built {} workers {} sweep {:?} made {:?} canopy {canopy}/1600 why {:?} {st:?}", b.pose.x, b.pose.y, b.built, b.workers, b.sweep.as_ref().map(|s| (s.task, s.sown, s.front as i32, s.crop, s.years)), b.made, game.why(i as u16));
                }
            }
            // What each kind made, and the hands it had.
            let season = ((today / SEASON_DAYS) as usize).min(15);
            for (i, b) in game.buildings.iter().enumerate() {
                let Some(b) = b.as_ref().filter(|b| b.built) else { continue };
                let m = made.entry(format!("{:?}", b.kind())).or_default();
                m.worker_hours += b.workers as f64;
                m.hours_by_season[season] += b.workers as f64;
                m.building_hours += 1.0;
                for (c, days) in &b.made_week {
                    // (The counts move on a tick after the clock's day turns:
                    // keyed on that tick, or a midnight reading counts a day twice.)
                    let counted = (tick.saturating_sub(1) / DAY_TICKS as u64) as u32;
                    let (on, last) = seen.insert((i, b.serial, *c as usize), (counted, days[0])).unwrap_or((counted, 0));
                    let delta = if on == counted { days[0].saturating_sub(last) } else { days[1].saturating_sub(last) + days[0] } as u64;
                    if delta > 0 {
                        *m.goods.entry(format!("{c:?}")).or_default() += delta;
                        if Cargo::EDIBLE.contains(c) {
                            m.meals_by_season[season] += delta;
                        }
                    }
                }
            }
        }
        if today != day {
            day = today;
            if game.starved > starved_was {
                eprintln!("STARVED day {today}: {} more (edible {} people {})", game.starved - starved_was, game.edible(), game.npcs.len());
                starved_was = game.starved;
            }
            if today % 4 == 0 || today == days {
                let n = |k: Kind| game.buildings.iter().flatten().filter(|b| b.kind() == k && b.built).count();
                let jobless = game.npcs.iter().filter(|p| !p.guest && p.job == NONE).count();
                eprintln!(
                    "DAY {today:>3} people {:>4} (children {:>3} homeless {:>3} jobless {:>3}) soldiers {:>3} dead {:>3} | food {:>5} wood {:>4} stone {:>4} tools {:>3} | farms {} foragers {} hunters {} docks {} pigs {} sheep {} mills {} bakeries {} mushrooms {} houses {} | arrived {} born {} starved {} frozen {} killed {} fallen {} moved away {} over {:?}",
                    game.villagers(), game.children(), game.homeless(), jobless, game.soldiers.len(), game.skeletons.len(),
                    game.edible(), game.wood, game.stone, game.tools,
                    n(Kind::Farm), n(Kind::Forager), n(Kind::Hunter), n(Kind::Dock), n(Kind::PigFarm), n(Kind::SheepFarm), n(Kind::Mill), n(Kind::Bakery), n(Kind::MushroomFarm),
                    game.buildings.iter().flatten().filter(|b| b.kind().is_home() && b.built).count(),
                    game.arrived, game.born, game.starved, game.frozen, game.killed, game.fallen, game.moved_away, game.over
                );
            }
        }
    }
    eprintln!("FOOD seed {seed} cut {cut}: per kind over {days} days - meals, worker-days, meals per worker-day, buildings (mean), meals per building a year, by season, goods");
    for (kind, m) in &made {
        let meals: u64 = m.meals_by_season.iter().sum();
        if meals == 0 && !["Mill", "Bakery"].contains(&kind.as_str()) {
            continue;
        }
        let wd = m.worker_hours / 24.0;
        let bd = m.building_hours / 24.0;
        let years: Vec<String> = (0..4).map(|y| {
            let meals: u64 = m.meals_by_season[y * 4..y * 4 + 4].iter().sum();
            let wd: f64 = m.hours_by_season[y * 4..y * 4 + 4].iter().sum::<f64>() / 24.0;
            format!("Y{} {meals:>5} / {wd:>4.0} wd = {:>5}", y + 1, rate(meals, wd))
        }).collect();
        eprintln!("  {kind:<10} {} | feed {}", years.join(" | "), m.feed);
        eprintln!(
            "  {kind:<10} meals {meals:>6}  worker-days {wd:>7.0}  per worker-day {:>5}  buildings {:>5.1}  per building-year {:>6.0}  seasons {:?}  feed {}  {:?}",
            rate(meals, wd), bd / days as f64, meals as f64 / bd.max(1.0) * YEAR_DAYS as f64, m.meals_by_season, m.feed, m.goods
        );
    }
    eprintln!("FINDINGS seed {seed} cut {cut}:");
    for (k, (n, eg)) in &finds {
        eprintln!("  [{n:>5}x] {k}{eg}");
    }
}
