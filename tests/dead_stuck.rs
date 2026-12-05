//! The dead stuck on their way in (the owner, 2026-11-26: "why enemies get
//! stuck in the mountains"): a raid on a valley map, each of the dead on
//! foot followed; one that stands still far from any building is stuck.
//!
//! What it found: in a valley the raid's way crosses water, which the dead
//! wade. One pushed a step off its way at the water's edge (keeping its
//! rank) stood where the way does not lead; made straight for the town, the
//! water barred it, and it stood for good - and the rest of its raid, keeping
//! rank with it, stood with it, 870 to 1,420 px out, on seeds 1 to 3. Now
//! one off its way goes back onto it first (`Game::way_back`).
//!
//! `SEED=1 DAYS=3 LAYOUT=valley cargo test --release --test dead_stuck --
//! --ignored --nocapture` (LAYOUT valley, passes or open) prints each one
//! found stuck: where, what it stands on, what
//! lies straight on to the town, and its last steps.
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::nav::{DIR_GOAL, DIR_NONE};
use ashenfort::sim::Setup;
use ashenfort::ui::Session;
use ashenfort::world::*;
use std::collections::HashMap;

/// Standing still this long is stuck: longer than the muster's wait and the
/// turn to storm after it.
const STILL: u64 = RAID_MUSTER_TICKS + RAID_STORM_WAIT + 600;

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// A valley's first raid followed for `days`, or till the town falls: what was found of the dead
/// standing still longer than a raid ever halts on purpose - mustered
/// before the town till the horn (RAID_MUSTER_TICKS), then its turn to
/// storm (RAID_STORM_WAIT) - with no building within 120 px, and how far
/// from the hall each of them is at the end.
fn follow_raid(layout: Layout, seed: u64, size: usize, days: u32) -> (Vec<String>, Vec<i32>) {
    let mut sess = Session::start(&Setup { layout, size, seed, wave_later: 0 });
    let game = &mut sess.game;
    game.raids = true;
    game.stand_in = true;
    // (The raid alone: none of the lairs' out wandering.)
    game.debug.still_lairs = true;
    let (sx, sy) = game.world.start();
    game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: sx.floor() + 0.5, y: sy.floor() + 0.5, dx: 0.0, dy: 1.0 }).expect("hall");
    game.plan_by_hall();
    for _ in 0..DAY_TICKS {
        game.tick();
    }
    game.clock.tick = (game.first_raid() as u64) * DAY_TICKS as u64 - 10;
    let mut still: HashMap<u32, ((f32, f32), u64)> = HashMap::new();
    let mut trail: HashMap<u32, Vec<(u64, i32, i32, u8, bool)>> = HashMap::new();
    let mut found = Vec::new();
    let mut told = std::collections::HashSet::new();
    for _ in 0..days as u64 * DAY_TICKS as u64 {
        game.tick();
        // (While the town stands: once it has fallen the dead have nothing
        // left to go on to, and stand - 2026-11-27, valley seed 1 with a
        // town planner by the hall, its town undefended.)
        if game.over.is_some() {
            break;
        }
        let tick = game.clock.tick;
        let w = &game.world;
        let at = |x: f32, y: f32| w.ground[w.idx(x as usize, y as usize)];
        let reaches = |x: f32, y: f32| game.dead_far.as_ref().is_some_and(|f| f.reaches(x, y));
        for d in game.skeletons.iter().filter(|d| !d.kind.flies()) {
            if tick.is_multiple_of(150) {
                trail.entry(d.id).or_default().push((tick, d.x as i32, d.y as i32, at(d.x, d.y), reaches(d.x, d.y)));
            }
            let e = still.entry(d.id).or_insert(((d.x, d.y), tick));
            if (d.x - e.0 .0).hypot(d.y - e.0 .1) > 2.0 || d.striking {
                *e = ((d.x, d.y), tick);
                continue;
            }
            let near = game.buildings.iter().flatten().any(|b| (b.pose.x - d.x).hypot(b.pose.y - d.y) < 120.0);
            if tick - e.1 >= STILL && !near && told.insert(d.id) {
                let dir = game.dead_far.as_ref().map_or(DIR_NONE, |f| f.dir_at((d.x / CELL as f32).floor() as i32, (d.y / CELL as f32).floor() as i32));
                let len = (sx - d.x).hypot(sy - d.y);
                let ahead = (1..len as i32).find_map(|k| {
                    let t = k as f32 / len;
                    let g = at(d.x + (sx - d.x) * t, d.y + (sy - d.y) * t);
                    matches!(g, G_MOUNTAIN | G_WATER | G_DEEP).then_some((k, g))
                });
                let steps: Vec<_> = trail.get(&d.id).map(|t| t.iter().rev().take(8).rev().copied().collect()).unwrap_or_default();
                found.push(format!(
                    "{:?} {} at ({:.0},{:.0}), {:.0} px from the hall: stands on {}, its way's direction {dir} (goal {}, none {}), reached {}, prey {:?}; straight on to the town the first water or mountain {ahead:?}; last steps (tick, x, y, ground, on its way) {steps:?}",
                    d.kind, d.id, d.x, d.y, len, at(d.x, d.y), dir == DIR_GOAL, dir == DIR_NONE, d.reached, d.prey
                ));
            }
        }
    }
    let away = game.skeletons.iter().map(|d| (d.x - sx).hypot(d.y - sy) as i32).collect();
    (found, away)
}

/// A valley's first raid comes on to the town: none of the dead stands
/// still far out on its way in (on seeds 1 to 3 every one stood for good,
/// 870 to 1,420 px out, before 2026-11-26).
#[test]
fn a_valleys_first_raid_reaches_the_town() {
    for seed in [1, 3] {
        let (stuck, away) = follow_raid(Layout::Valley, seed, 4096, 3);
        assert!(stuck.is_empty(), "seed {seed}: the dead stood still on their way in:\n{}", stuck.join("\n"));
        assert!(away.iter().all(|&d| d < 400), "seed {seed}: at the town by the third day: {away:?}");
    }
}

/// The first raid comes on to the town over passes and open land too:
/// none of it stands still on the way (before 2026-11-26, with the slower
/// game's smaller town, on these two maps two stood for good 450 px out on
/// the few open pixels of a cell shut by water, and three in the town,
/// none of their ways leading on from where they stood: `Game::step_back`).
#[test]
fn a_first_raid_reaches_the_town_over_passes_and_open_land() {
    for layout in [Layout::Passes, Layout::Open] {
        let (stuck, away) = follow_raid(layout, 1, 4096, 3);
        assert!(stuck.is_empty(), "{layout:?}: the dead stood still on their way in:\n{}", stuck.join("\n"));
        assert!(away.iter().all(|&d| d < 400), "{layout:?}: at the town by the third day: {away:?}");
    }
}

#[test]
#[ignore = "a look for the stuck, printed: see the file's head"]
fn look_for_the_stuck() {
    let layout = match std::env::var("LAYOUT").as_deref() {
        Ok("passes") => Layout::Passes,
        Ok("open") => Layout::Open,
        _ => Layout::Valley,
    };
    let (stuck, away) = follow_raid(layout, env("SEED", 1), env("SIZE", 4096), env("DAYS", 3));
    for s in &stuck {
        eprintln!("STUCK {s}");
    }
    eprintln!("{} stuck; the dead at the end, px from the hall: {away:?}", stuck.len());
}
