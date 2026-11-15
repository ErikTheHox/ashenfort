//! The few tests that guard what the game is built on: roads that wear in,
//! fields that spread, people who find their way, and a simulation that repeats.

use final_defense::config::*;
use final_defense::headless::build_village;
use final_defense::sim::building::{Kind, Pose, NONE};
use final_defense::sim::npc::State;
use final_defense::sim::Game;
use final_defense::world::*;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { kind, x, y, dx, dy }
}

/// A flat grass world where only what the test places gets built.
fn bare_game(seed: u64) -> Game {
    let mut game = Game::with_world(World::blank(512), seed);
    game.autonomy = false;
    game
}

fn run(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.tick();
    }
}

/// People walking between their houses and the town hall wear a path that is
/// continuous and narrow: traffic consolidates instead of smearing.
#[test]
fn foot_traffic_wears_a_consolidated_path() {
    let mut game = bare_game(1);
    game.place_built(pose(Kind::TownHall, 110.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [226.0, 256.0, 286.0] {
        game.place_built(pose(Kind::House, 400.0, y, -1.0, 0.0)).unwrap();
    }
    run(&mut game, 5 * DAY_TICKS);

    let w = &game.world;
    let columns = 150..380usize;
    let rows = 190..322usize;
    let mut walked = 0;
    let mut dirt_pixels = 0;
    for x in columns.clone() {
        let column: Vec<u8> = rows.clone().map(|y| w.wear[w.idx(x, y)]).collect();
        walked += column.iter().any(|&v| v >= WEAR_TRAMPLED) as usize;
        dirt_pixels += column.iter().filter(|&&v| v >= WEAR_DIRT).count();
    }
    assert_eq!(walked, columns.len(), "the path should be unbroken from the hall to the houses");
    assert!(dirt_pixels >= columns.len(), "most of it should have worn down to dirt ({dirt_pixels} dirt pixels)");
    assert!(dirt_pixels <= columns.len() * 8, "traffic should share one path, not smear ({dirt_pixels} dirt pixels)");
}

/// A farm sows the free ground around it, and a house built on the field
/// replaces the wheat beneath it.
#[test]
fn wheat_spreads_and_yields_to_buildings() {
    let mut game = bare_game(2);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::House, 250.0, 220.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
    run(&mut game, 2 * DAY_TICKS);

    let sown = |game: &Game| game.world.cover.iter().filter(|&&c| c == C_SOWN).count();
    let before = sown(&game);
    assert!(before > 400, "the farm should have sown a field by now ({before} pixels)");
    let w = &game.world;
    for y in 0..w.size {
        for x in 0..w.size {
            if w.cover[w.idx(x, y)] == C_SOWN {
                let far = (x as f32 - 330.0).powi(2) + (y as f32 - 256.0).powi(2) > (FIELD_RADIUS as f32 + 1.0).powi(2);
                assert!(!far, "wheat at ({x}, {y}) is beyond the farm's reach");
            }
        }
    }

    // Find a sown pixel well clear of the barn and build on it.
    let (x, y) = (330usize..360)
        .flat_map(|x| (275usize..300).map(move |y| (x, y)))
        .find(|&(x, y)| game.world.cover[game.world.idx(x, y)] == C_SOWN)
        .expect("some wheat south of the barn");
    let house = pose(Kind::House, x as f32 + 0.5, y as f32 + 0.5, 0.0, 1.0);
    game.place(house).unwrap();
    house.pixels(0.0, |px, py, _, _| {
        assert!(game.world.cover[game.world.idx(px as usize, py as usize)] >= C_BUILDING);
    });
    assert!(sown(&game) < before, "building on the field should remove wheat");
}

/// Routes go around buildings, and a newcomer at the edge of the map reaches
/// the town hall.
#[test]
fn people_find_their_way() {
    let mut game = bare_game(3);
    let hall = game.place_built(pose(Kind::TownHall, 110.0, 256.0, 1.0, 0.0)).unwrap();
    // A house standing askew, squarely in the way.
    let obstacle = pose(Kind::House, 220.0, 256.0, 0.866, 0.5);
    game.place_built(obstacle).unwrap();
    // Let the flow fields be rebuilt around it.
    run(&mut game, NAV_INSTALL_DELAY as u32 + 5);

    let field = game.fields[hall as usize].as_ref().expect("the hall has a flow field");
    let start = (330.0, 256.0);
    let door = game.buildings[hall as usize].as_ref().unwrap().door_px();
    let mut path = Vec::new();
    assert!(game.nav.route(field, start, door, false, 1, &mut path), "there is a way to the hall");
    let mut from = start;
    let mut length = 0.0;
    for &to in &path {
        assert!(!obstacle.crosses(from, to), "the route cuts through the house between {from:?} and {to:?}");
        length += ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
        from = to;
    }
    let straight = ((door.0 - start.0).powi(2) + (door.1 - start.1).powi(2)).sqrt();
    assert!(length < straight * 1.3, "the detour is too long: {length:.0} px for {straight:.0} px");

    game.spawn_immigrant(506.0, 40.0);
    let newcomer = game.npcs.last().expect("a newcomer at the edge of the map").id;
    assert_eq!(game.npcs.last().unwrap().state, State::Arrive);
    run(&mut game, 1200);
    let now = game.npcs.iter().find(|n| n.id == newcomer).expect("the newcomer is still alive");
    assert_ne!(now.state, State::Arrive, "the newcomer should have reached the hall");
}

/// The player only marks a site. Villagers build it, and then provide for
/// themselves: houses for the homeless, a farm to eat from.
#[test]
fn villagers_build_what_is_marked_and_what_they_lack() {
    let mut game = Game::with_world(World::blank(512), 4);
    let hall = game.place(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    assert!(!game.buildings[hall as usize].as_ref().unwrap().built, "a marked site is not yet a building");
    run(&mut game, 2 * DAY_TICKS);

    let built = |kind: Kind| game.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).count();
    assert_eq!(built(Kind::TownHall), 1, "the settlers should have built the hall");
    assert!(built(Kind::House) >= 1, "the homeless should have built themselves a house");
    assert!(game.buildings.iter().flatten().any(|b| b.kind() == Kind::Farm), "they should have founded a farm");
    assert!(game.npcs.iter().any(|n| n.home != NONE), "someone should have moved in");
}

/// The same seed and the same actions give exactly the same world, although
/// flow fields are built on other threads.
#[test]
fn simulation_is_deterministic() {
    let play = || {
        let mut game = Game::new(512, 7);
        build_village(&mut game, 256.0, 256.0);
        run(&mut game, 3000);
        (game.checksum(), game.npcs.len())
    };
    let (a, b) = (play(), play());
    assert!(a.1 > 0, "the village should have people in it");
    assert_eq!(a, b);
}
