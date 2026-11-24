//! Proofs of two open bugs the audit of 2026-11-24 found
//! (`dokumentation/audit-2026-11-24.md`). Each says what should be, and
//! fails as the game stands - so they are ignored till the bug is fixed:
//! `cargo test --release --test audit_proofs -- --ignored`.

use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::dead::{DeadKind, Skeleton};
use final_defense::sim::npc::Cargo;
use final_defense::sim::Game;
use final_defense::world::*;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

fn bare_game(world: World, seed: u64) -> Game {
    let mut game = Game::with_world(world, seed);
    game.autonomy = false;
    game.trader_day = u32::MAX;
    game
}

/// Two cottages joined into a town house: the second's household lives in
/// the town house after. (As it stands they keep the cottage that is gone
/// as their home: `content::join_houses` looks for them in `Game::npcs`
/// while `step_npcs` has taken the villagers out of it.)
#[test]
#[ignore = "open bug: the joined cottage's household keeps the gone cottage as its home"]
fn the_joined_cottages_household_lives_in_the_town_house() {
    let mut game = bare_game(World::blank(512), 5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let a = game.place_built(pose(Kind::House, 200.5, 300.5, 0.0, 1.0)).unwrap();
    let b = game.place_built(pose(Kind::House, 200.5 - ROW_PLOT, 300.5, 0.0, 1.0)).unwrap();
    game.add_settlers(TOWN_HOUSE_PEOPLE as _);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 500);
    let mut joined = false;
    for _ in 0..7 * DAY_TICKS {
        game.tick();
        if game.buildings[a as usize].as_ref().is_some_and(|h| h.kind() == Kind::TownHouse) {
            joined = true;
            break;
        }
    }
    assert!(joined, "the two cottages joined");
    let residents = game.buildings[a as usize].as_ref().unwrap().residents as usize;
    let living = game.npcs.iter().filter(|n| n.home == a).count();
    let left = game.npcs.iter().filter(|n| n.home == b).count();
    assert_eq!(left, 0, "villagers whose home is still the cottage that is gone");
    assert_eq!(residents, living, "the town house's residents are the villagers living in it");
}

/// One of the dead in the town, a pond between it and the nearest house
/// that would burn: it finds its way round and sets the house alight. (As
/// it stands it walks straight at the house, `dead::shamble`, and stands at
/// the pond for good - as it does at a mountain's spur or a building
/// already burning.)
#[test]
#[ignore = "open bug: the dead in the town stand for good behind water, a mountain or a burning building"]
fn the_dead_find_their_way_round_a_pond() {
    let mut world = World::blank(512);
    for y in 220..290 {
        for x in 220..250 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = bare_game(world, 4);
    game.place_built(pose(Kind::TownHall, 420.0, 256.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 300.0, 256.0, 1.0, 0.0)).unwrap();
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 40 {
        game.tick();
    }
    let mut s = Skeleton::new(1, 200.0, 240.0, DeadKind::Skeleton);
    s.reached = true;
    game.skeletons.push(s);
    for _ in 0..2 * DAY_TICKS {
        game.tick();
    }
    let burnt = game.buildings[house as usize].as_ref().is_none_or(|b| b.burning > 0);
    let at = game.skeletons.first().map(|d| (d.x, d.y));
    assert!(burnt, "two days on the house 60 px beyond the pond stands untouched; the skeleton at {at:?}");
}
