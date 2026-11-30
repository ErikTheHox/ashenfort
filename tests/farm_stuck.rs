//! Farmers stuck on buildings while they sow, mow or reap (the owner,
//! 2026-11-30: "run simulations to see if the farmers get stuck on
//! buildings when plowing/planting the fields"). A whole town nobody plays,
//! and every farm's hands watched as they work its field:
//!
//! - STILL: at work in the field, not moved 1.5 px in an hour (300 ticks)
//!   while the place they are to work at is more than 3 px off - walked
//!   into something they cannot pass (`Game::drift` stops at a building
//!   and counts that as there).
//! - INSIDE: standing on a building's pixel.
//!
//! Each finding with what stands between them and where they were going.
//! Not part of the suite (it measures):
//! `SEED=1 DAYS=44 cargo test --release --test farm_stuck -- --ignored --nocapture`
//! (LAYOUT valley, open or passes; SIZE the map's side, 8192.) Day 44 takes
//! in the second spring's sowing, when the farms the villagers found in
//! the first year sow their first fields.
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::State;
use ashenfort::sim::sweep::Task;
use ashenfort::sim::Setup;
use ashenfort::ui::Session;
use ashenfort::world::*;
use std::collections::{BTreeMap, HashMap};

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[test]
#[ignore = "measures a whole town: see the file's head"]
fn farm_stuck() {
    let (seed, days, size): (u64, u32, usize) = (env("SEED", 1), env("DAYS", 44), env("SIZE", 8192));
    let layout = match std::env::var("LAYOUT").unwrap_or_default().as_str() {
        "open" => Layout::Open,
        "passes" => Layout::Passes,
        _ => Layout::Valley,
    };
    let mut sess = Session::start(&Setup { layout, size, seed, wave_later: 0 });
    let game = &mut sess.game;
    game.raids = env("RAIDS", 1) == 1;
    game.stand_in = true;
    let c = size as f32 / 2.0;
    let (sx, sy) = game.world.start();
    let at = if layout == Layout::Open { (c, c) } else { (sx, sy) };
    if game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: at.0.floor() + 0.5, y: at.1.floor() + 0.5, dx: 0.0, dy: 1.0 }).is_err() {
        game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 }).expect("hall");
    }
    game.plan_by_hall();
    eprintln!("START seed {seed} {layout:?} size {size}: {} people", game.npcs.len());
    // id -> (where, since, reported, work ticks then, path walked since, last seen at)
    let mut still: HashMap<u32, ((f32, f32), u64, bool, u32, f32, (f32, f32))> = HashMap::new();
    let mut finds: BTreeMap<String, (u32, Vec<String>)> = BTreeMap::new();
    let hit = |finds: &mut BTreeMap<String, (u32, Vec<String>)>, key: String, detail: String| {
        let e = finds.entry(key).or_insert((0, Vec::new()));
        if e.1.len() < 4 {
            e.1.push(detail);
        }
        e.0 += 1;
    };
    // Farmer-ticks at work in a field, by task.
    let mut worked: BTreeMap<String, u64> = BTreeMap::new();
    let hour = DAY_TICKS as u64 / 24;
    // Pixels sown in all, each farm's rises added up (a field's count
    // falls at harvest).
    let (mut last_sown, mut sown_all): (HashMap<usize, u32>, u64) = (HashMap::new(), 0);
    // WATCH=id FROM=day: that one's every change of state, place or aim.
    let (watch, from): (u32, u32) = (env("WATCH", u32::MAX), env("FROM", 0));
    let mut seen = String::new();
    for _ in 0..days as u64 * DAY_TICKS as u64 {
        game.tick();
        let tick = game.clock.tick;
        if watch != u32::MAX && game.clock.day() >= from
            && let Some(n) = game.npcs.iter().find(|n| n.id == watch)
        {
            let now = format!("{:?} at {} job {} site {} carry {} pos ({:.0},{:.0}) aim ({:.0},{:.0}) work {} timer {}", n.state, n.at, n.job, n.site, n.carry, n.x, n.y, n.tx, n.ty, n.work / 100, n.timer / 100);
            if now != seen {
                eprintln!("W day {} t {}: {now}", game.clock.day(), tick % DAY_TICKS as u64);
                seen = now;
            }
        }
        if tick % 20 != 0 {
            continue;
        }
        let today = game.clock.day();
        let kind_at = |x: i32, y: i32| game.buildings.iter().flatten().find(|b| b.pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.5)).map(|b| (b.kind(), b.built));
        for n in &game.npcs {
            let Some(b) = game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).filter(|b| b.kind() == Kind::Farm) else { continue };
            let Some(s) = b.sweep.as_ref() else { continue };
            if n.state != State::Work || matches!(s.task, Task::Idle) {
                still.remove(&n.id);
                continue;
            }
            *worked.entry(format!("{:?}", s.task)).or_default() += 20;
            let i = game.world.idx(n.x as usize, n.y as usize);
            let cover = game.world.cover[i];
            if cover >= C_BUILDING && !floor(cover) {
                hit(&mut finds, format!("INSIDE a {:?} while {:?}", kind_at(n.x as i32, n.y as i32).map(|k| k.0), s.task), format!("day {today} npc {} at ({:.0},{:.0}) farm at ({:.0},{:.0})", n.id, n.x, n.y, b.pose.x, b.pose.y));
            }
            // Where they are making for: their target, or the sower's next pixel.
            let aim = if (n.tx - n.x).hypot(n.ty - n.y) > 3.0 { (n.tx, n.ty) } else { s.at };
            let off = (aim.0 - n.x).hypot(aim.1 - n.y);
            let e = still.entry(n.id).or_insert(((n.x, n.y), tick, false, n.work, 0.0, (n.x, n.y)));
            if (n.x - e.0 .0).hypot(n.y - e.0 .1) > 1.5 || off <= 3.0 {
                *e = ((n.x, n.y), tick, false, n.work, 0.0, (n.x, n.y));
                continue;
            }
            e.4 += (n.x - e.5 .0).hypot(n.y - e.5 .1);
            e.5 = (n.x, n.y);
            if !e.2 && tick - e.1 >= hour {
                e.2 = true;
                // What is in the way: the first pixel on the straight line
                // to the aim that cannot be stood on.
                let (dx, dy) = ((aim.0 - n.x) / off, (aim.1 - n.y) / off);
                let block = (1..(off as i32).max(1)).map(|k| ((n.x + dx * k as f32) as i32, (n.y + dy * k as f32) as i32)).find(|&(x, y)| {
                    let j = game.world.idx(x as usize, y as usize);
                    let c = game.world.cover[j];
                    (c >= C_BUILDING && !floor(c)) || !passable(game.world.ground[j])
                });
                let what = block.map_or("nothing in the way".to_string(), |(x, y)| match kind_at(x, y) {
                    Some((k, built)) => format!("{k:?}{}", if built { "" } else { " (site)" }),
                    None => format!("cover {} ground {}", game.world.cover[game.world.idx(x as usize, y as usize)], game.world.ground[game.world.idx(x as usize, y as usize)]),
                });
                // Working all the while (the sweep's pixels done from where
                // they stand), or idle?
                let busy = if n.work.wrapping_sub(e.3) as u64 * 2 >= hour { "working" } else if e.4 > 5.0 { "IDLE, pacing" } else { "IDLE, standing" };
                hit(&mut finds, format!("STILL an hour {busy} while {:?}, against {what}", s.task), format!("day {today} npc {} at ({:.0},{:.0}) aim ({:.0},{:.0}) {off:.0} px off, farm at ({:.0},{:.0}) sown {}; tick of day {}, {} dead about, lod {}", n.id, n.x, n.y, aim.0, aim.1, b.pose.x, b.pose.y, s.sown, tick % DAY_TICKS as u64, game.skeletons.len(), n.lod));
            }
        }
        for (i, b) in game.buildings.iter().enumerate() {
            if let Some(s) = b.as_ref().and_then(|b| b.sweep.as_ref()) {
                let was = last_sown.insert(i, s.sown).unwrap_or(0);
                sown_all += s.sown.saturating_sub(was) as u64;
            }
        }
        if tick % DAY_TICKS as u64 == 0 {
            let farms = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Farm && b.built).count();
            let sown: u32 = game.buildings.iter().flatten().filter_map(|b| b.sweep.as_ref()).map(|s| s.sown).sum();
            eprintln!("DAY {today}: {} people, {farms} farms, {sown} px sown ({sown_all} in all), {} findings", game.npcs.len(), finds.values().map(|f| f.0).sum::<u32>());
        }
    }
    eprintln!("WORKED (farmer-ticks in the field): {worked:?}");
    eprintln!("FINDINGS ({}):", finds.len());
    for (k, (count, details)) in &finds {
        eprintln!("  {count:5}  {k}");
        for d in details {
            eprintln!("          {d}");
        }
    }
}
