//! The mason's (the owner, 2026-12-03): its masons mend what is damaged
//! before they build, build from its yard with its horse carts, and are 30%
//! faster with tools.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::{Cargo, State};
use ashenfort::sim::{Command, Game};
use ashenfort::world::World;

fn pose(kind: Kind, x: f32, y: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 }
}

/// A hall, houses, a yard with plenty in it, and a mason's with its horses,
/// its four masons at work: nobody else in the town to build or carry.
fn town(tools: u32) -> (Game, u16, u16) {
    let mut game = Game::with_world(World::blank(512), 7);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 160.0, 200.0)).unwrap();
    game.place_built(pose(Kind::House, 160.0, 250.0)).unwrap();
    game.place_built(pose(Kind::House, 160.0, 300.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 256.0, 340.0)).unwrap();
    let mason = game.place_built(pose(Kind::Mason, 330.0, 256.0)).unwrap();
    // (Under tiles already: no roofers.)
    game.buildings.iter_mut().flatten().for_each(|b| b.tier = 3);
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 3_000);
    for (c, keep) in MASON_STORE {
        game.set_stock(c, keep * 4);
    }
    game.set_stock(Cargo::Hay, 60);
    let b = game.buildings[mason as usize].as_mut().unwrap();
    b.horses = MASON_HORSES as u8;
    b.horsed = true;
    b.goods[Cargo::Tools as usize] = tools;
    for _ in 0..DAY_TICKS {
        game.tick();
        game.buildings[mason as usize].as_mut().unwrap().goods[Cargo::Tools as usize] = tools;
    }
    // (Nobody else to build or carry; newcomers kept out.)
    game.npcs.retain(|n| n.job == mason);
    let _ = game.apply(Command::LockPopulation(true));
    (game, mason, house)
}

/// The yard fills, and a house knocked to half is whole within a day, before
/// the site marked out at the same time is built.
#[test]
fn masons_mend_before_they_build() {
    let (mut game, mason, house) = town(0);
    let b = game.buildings[mason as usize].as_ref().unwrap();
    assert_eq!(b.workers, MASONS, "four masons");
    for (c, keep) in MASON_STORE {
        assert!(b.goods[c as usize] * 4 >= keep * 3, "the yard holds {} of {keep} {c:?}", b.goods[c as usize]);
    }
    game.batter(house, 0.5);
    let whole = Kind::House.build_work();
    let site = game.place(pose(Kind::House, 210.0, 130.0)).unwrap();
    let mut mended = None;
    for t in 0..DAY_TICKS {
        game.tick();
        let damaged = game.buildings[house as usize].as_ref().unwrap().progress < whole;
        if !damaged && mended.is_none() {
            mended = Some((t, game.buildings[site as usize].as_ref().unwrap().progress));
        }
    }
    let (t, built) = mended.expect("mended within a day (it takes MEND_DAYS / 2 by itself)");
    println!("mended after {t} ticks, the site {built} along by then");
    assert!(built < whole, "mended before the site was built");
}

/// With the stores empty a site is built from the mason's yard, its
/// materials brought by horse cart, and every cart and horse is home again.
#[test]
fn a_site_is_built_from_the_yard_by_horse_cart() {
    let (mut game, mason, _) = town(0);
    for c in [Cargo::Wood, Cargo::Stone] {
        game.set_stock(c, 0);
    }
    let site = game.place(pose(Kind::House, 210.0, 130.0)).unwrap();
    let mut carted = false;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        carted |= game.npcs.iter().any(|n| n.cart == 2 && n.carry > 0 && n.mine_cart == mason);
    }
    assert!(game.buildings[site as usize].as_ref().unwrap().built, "built");
    assert!(carted, "with a horse cart");
    let b = game.buildings[mason as usize].as_ref().unwrap();
    assert_eq!((b.horses as u32, b.carts_out), (MASON_HORSES, 0), "horses and carts home");
}

/// A mason's work on a site, for each tick of it: 1 with no tools, 1.3 with
/// a tool for each.
#[test]
fn masons_build_faster_with_tools() {
    let pace = |tools: u32| {
        let (mut game, mason, _) = town(tools);
        let site = game.place(pose(Kind::House, 210.0, 130.0)).unwrap();
        let mut ticks = 0;
        for _ in 0..3 * DAY_TICKS {
            let at = game.npcs.iter().filter(|n| n.site == site && n.state == State::Build).count();
            let before = game.buildings[site as usize].as_ref().unwrap().progress;
            game.tick();
            game.buildings[mason as usize].as_mut().unwrap().goods[Cargo::Tools as usize] = tools;
            let b = game.buildings[site as usize].as_ref().unwrap();
            // (Only the ticks it went up: none while it waits for wood.)
            ticks += if b.progress > before { at } else { 0 };
            if b.built {
                return Kind::House.build_work() as f32 / ticks as f32;
            }
        }
        panic!("not built in three days");
    };
    let (bare, tooled) = (pace(0), pace(MASONS as u32));
    println!("a tick's work: {bare:.2} without tools, {tooled:.2} with");
    assert!((tooled / bare - 1.0 - MASON_TOOL_BOOST).abs() < 0.06, "{bare} and {tooled}");
}

/// What a building is mended with, on its way there when it is whole: taken
/// back to a store, its carrier free again.
#[test]
fn a_load_too_many_is_carried_back() {
    let (mut game, _, house) = town(0);
    game.batter(house, 0.5);
    for _ in 0..DAY_TICKS {
        game.tick();
        if game.npcs.iter().any(|n| n.drop == house && n.carry > 0) {
            break;
        }
    }
    assert!(game.npcs.iter().any(|n| n.drop == house && n.carry > 0), "a load on its way");
    game.buildings[house as usize].as_mut().unwrap().progress = Kind::House.build_work();
    for _ in 0..DAY_TICKS / 4 {
        game.tick();
    }
    assert!(game.npcs.iter().all(|n| n.drop != house && n.carry == 0), "taken back");
}

/// No mason in the town (the owner, 2026-12-16: a sulphur mine lay damaged
/// for days, mended by nobody): anyone mends - a woodcutter's hut knocked to
/// half is whole within a day, its wood carried from the stores, before the
/// site marked out with it is built - and its own woodcutters stop work
/// while it is damaged.
#[test]
fn without_a_mason_anyone_mends_before_building() {
    let mut game = Game::with_world(World::blank(512), 7);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0)).unwrap();
    for y in [200.0, 250.0, 300.0] {
        game.place_built(pose(Kind::House, 160.0, y)).unwrap();
    }
    game.place_built(pose(Kind::StorageYard, 256.0, 340.0)).unwrap();
    let hut = game.place_built(pose(Kind::Woodcutter, 360.0, 200.0)).unwrap();
    game.buildings.iter_mut().flatten().for_each(|b| b.tier = 3);
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 3_000);
    for c in [Cargo::Wood, Cargo::Stone] {
        game.set_stock(c, 200);
    }
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    let _ = game.apply(Command::LockPopulation(true));
    assert!(Kind::Woodcutter.mended_with().is_some(), "mended with a good, carried there");
    game.batter(hut, 0.5);
    let whole = Kind::Woodcutter.build_work();
    let site = game.place(pose(Kind::House, 210.0, 130.0)).unwrap();
    let (mut mended, mut worked) = (None, false);
    for t in 0..DAY_TICKS {
        game.tick();
        let b = game.buildings[hut as usize].as_ref().unwrap();
        if b.progress < whole {
            worked |= game.npcs.iter().any(|n| n.job == hut && matches!(n.state, State::Work | State::Chop) && n.site == ashenfort::sim::building::NONE);
        } else if mended.is_none() {
            mended = Some(t);
            assert!(!game.buildings[site as usize].as_ref().unwrap().built, "the site waits");
        }
    }
    println!("whole after {mended:?} ticks");
    assert!(mended.is_some_and(|t| t < DAY_TICKS / 2), "whole within half a day: {mended:?}");
    assert!(!worked, "its woodcutters stopped while it was damaged");
}
