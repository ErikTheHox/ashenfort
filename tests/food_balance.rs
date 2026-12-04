//! The food buildings weighed against each other (the owner, 2026-11-27:
//! "run balancing tests, compare hunter vs full pig farm, and test other
//! food producers and see if some building is weaker than another; farm
//! can be stronger, because of its seasons").
//!
//! Each producer stands alone in a town of its own on a generated map -
//! marked where the villagers would mark it (`found_lodge`, `found_dock`,
//! `found_farm`), finished at once, every place filled - and runs a whole
//! two years from the first day of spring, the second measured (a farm's
//! first is spent clearing and sowing). Printed per building: food made in
//! that year, its places, food per worker a day, and for the pig farm the
//! feed it ate (any food but meat) and what that leaves. The town has
//! houses for all (the plan shares out only those with a roof), bread to
//! eat, and the food made taken out of its stores each morning so the plan
//! always wants more.
//!
//! Not part of the suite (it measures):
//! `SEEDS=3 cargo test --release --test food_balance -- --ignored --nocapture`
//! (`KIND="PIG FARM"` for one building alone.)
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::{Cargo, PIG_FEED};
use ashenfort::sim::{Command, Setup};
use ashenfort::ui::Session;
use ashenfort::world::Layout;

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// One producer's year: (food made, its places, worker-days, feed eaten).
fn year_of(kind: Kind, seed: u64, layout: Layout) -> Option<(u32, u8, f32, u32, f32)> {
    let mut sess = Session::start(&Setup { layout, size: 2048, seed, wave_later: 0 });
    let game = &mut sess.game;
    game.autonomy = false;
    game.raids = false;
    game.settlers_due = -1_000.0;
    // (Food in store to spare - and room for what is made: the stores
    // emptied of it now and then below.)
    // The hall where the audit puts it (built, its settlers with it), and
    // the town's way-finding made before anything is marked.
    let c = 1024.0;
    let hall = (0..40).find_map(|k| {
        let (x, y) = (c + (k % 7) as f32 * 24.0 - 72.0, c + (k / 7) as f32 * 24.0 - 72.0);
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: x.floor() + 0.5, y: y.floor() + 0.5, dx: 0.0, dy: 1.0 }).ok()
    })?;
    for _ in 0..FAR_INSTALL_DELAY as u32 + FAR_REFRESH_TICKS as u32 + 50 {
        game.tick();
    }
    let centre = game.buildings[hall as usize].as_ref().map(|b| (b.pose.x, b.pose.y))?;
    // Homes for all (the plan counts only villagers with a roof as hands to
    // share out, `Game::free_hands`): houses built round the hall.
    let mut homes = 0;
    for k in 0..400 {
        if homes >= 35 {
            break;
        }
        let (ring, step) = (60.0 + (k / 24) as f32 * 22.0, k % 24);
        let a = step as f32 * std::f32::consts::TAU / 24.0;
        let (x, y) = (centre.0 + ring * a.cos(), centre.1 + ring * a.sin());
        if game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: x.floor() + 0.5, y: y.floor() + 0.5, dx: 0.0, dy: 1.0 }).is_ok() {
            homes += 1;
        }
    }
    // (A town planner by it: the villagers mark out only in its build area.)
    [(90.0, 150.0), (-100.0, 150.0), (120.0, -150.0), (-120.0, -140.0), (0.0, 190.0), (190.0, 0.0), (-190.0, 0.0)].iter().find_map(|&(dx, dy)| {
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownPlanner, x: (centre.0 + dx).floor() + 0.5, y: (centre.1 + dy).floor() + 0.5, dx: 0.0, dy: 1.0 }).ok()
    })?;
    // (Each alone: a pig farm's lock, a farm, left out.)
    game.locks_off = true;
    // The town's plan all on food, so its producers always have work.
    game.apply(Command::Plan([100, 0, 0, 0, 0])).ok()?;
    let before = game.buildings.len();
    let found = match kind {
        Kind::Forager | Kind::Hunter | Kind::SheepFarm | Kind::PigFarm => game.found_lodge(kind, centre, 200.0),
        Kind::Dock => (0..50).any(|_| game.found_dock(centre)),
        Kind::Farm => game.found_farm(centre, 200.0, 0.0, 0.0),
        _ => false,
    };
    let i = (before..game.buildings.len()).rev().find(|&i| game.buildings[i].as_ref().is_some_and(|b| b.kind() == kind))? as u16;
    if !found {
        return None;
    }
    game.finish(i);
    // How far it stands from the hall, round which its workers live.
    let far = game.buildings[i as usize].as_ref().map_or(0.0, |b| (b.pose.x - centre.0).hypot(b.pose.y - centre.1));
    let jobs = game.buildings[i as usize].as_ref()?.kind().jobs();
    game.apply(Command::Staff(i, Some(jobs))).ok()?;
    if kind == Kind::PigFarm {
        game.buildings[i as usize].as_mut()?.flock = PIG_HERD;
    }
    if kind == Kind::SheepFarm {
        game.buildings[i as usize].as_mut()?.flock = FLOCK_SIZE;
    }
    game.add_settlers(20);
    let (mut worker_days, mut feed, mut pig_was) = (0.0f32, 0u32, 0u32);
    let made = |g: &ashenfort::sim::Game| g.buildings[i as usize].as_ref().map_or(0, |b| b.made_days.iter().sum::<u32>());
    let mut day = game.clock.day();
    // Two years, the second measured: a farm's first year is spent clearing
    // and sowing its land (`made_days` holds the last year's days).
    let year = YEAR_DAYS as u64 * DAY_TICKS as u64;
    for t in 0..2 * year {
        game.tick();
        if t == year {
            (worker_days, feed) = (0.0, 0);
        }
        if t % 20 == 0 {
            worker_days += game.buildings[i as usize].as_ref().map_or(0, |b| b.workers) as f32 * 20.0 / DAY_TICKS as f32;
        }
        if game.clock.day() != day {
            day = game.clock.day();
            if day % 8 == 4 && std::env::var("DBGF").is_ok() { let b = game.buildings[i as usize].as_ref().unwrap(); eprintln!("DBGF {kind:?} day {day} wanted {} at ({:.0},{:.0}) built {} workers {} why {:?} states {:?}", b.wanted, b.pose.x, b.pose.y, b.built, b.workers, game.why(i), game.npcs.iter().filter(|n| n.job == i).map(|n| (n.state, n.reason)).collect::<Vec<_>>()); }
            // Bread to eat (and for the pigs), and the rest taken out of the
            // stores each morning, so the plan always wants more of it.
            game.set_stock(Cargo::Bread, 300);
            for c in [Cargo::Food, Cargo::Meat, Cargo::Fish, Cargo::Grain, Cargo::Potatoes, Cargo::Flour] {
                game.set_stock(c, 0);
            }
        }
        // (The pig farm's feed, as it is eaten: `Game::feed_pigs` takes it
        // from what was carried there - every fall of it there is eaten.)
        if kind == Kind::PigFarm {
            let now: u32 = game.buildings[i as usize].as_ref().map_or(0, |b| PIG_FEED.iter().map(|&c| b.goods[c as usize]).sum());
            feed += pig_was.saturating_sub(now);
            pig_was = now;
        }
    }
    Some((made(game), jobs, worker_days, feed, far))
}

#[test]
#[ignore = "measures the food buildings: see the file's head"]
fn food_balance() {
    // Maps tried, open land and river valleys by turns, until each building
    // has SAMPLES of its own (a fishery wants water within reach).
    let samples: u32 = env("SAMPLES", 3);
    eprintln!("{:<15} {:>5} {:>7} {:>6} {:>8} {:>10} {:>6} {:>6}", "BUILDING", "SEED", "LAYOUT", "PLACES", "MADE/YR", "PER W-DAY", "FEED", "FAR PX");
    for kind in [Kind::Farm, Kind::Forager, Kind::Hunter, Kind::Dock, Kind::PigFarm, Kind::SheepFarm] {
        if std::env::var("KIND").is_ok_and(|k| k != kind.name()) {
            continue;
        }
        let (mut made, mut wd, mut feed, mut n) = (0u32, 0f32, 0u32, 0u32);
        for k in 0..16u64 {
            if n >= samples {
                break;
            }
            let (seed, layout) = (1 + k / 2, if k % 2 == 0 { Layout::Open } else { Layout::Valley });
            if let Some((m, places, w, f, far)) = year_of(kind, seed, layout) {
                eprintln!("{:<15} {:>5} {:>7} {:>6} {:>8} {:>10.2} {:>6} {:>6.0}", kind.name(), seed, format!("{layout:?}"), places, m, m as f32 / w.max(1.0), f, far);
                (made, wd, feed, n) = (made + m, wd + w, feed + f, n + 1);
            }
        }
        if n > 0 {
            eprintln!("{:<15} {:>5} {:>7} {:>6} {:>8} {:>10.2} {:>6}   <- average, net {}", kind.name(), "all", "", "", made / n, made as f32 / wd.max(1.0), feed / n, (made as i64 - feed as i64) / n as i64);
        } else {
            eprintln!("{:<15} no place found on 16 maps", kind.name());
        }
    }
}
