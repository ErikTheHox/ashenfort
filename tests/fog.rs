//! The fog of war (`sim::sight`; the owner, 2026-12-04).

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, RaidMix, Skeleton};
use ashenfort::sim::Game;
use ashenfort::world::World;

const C: f32 = 1024.0;

/// The dead are seen only near the town's own; the main army is marked
/// wherever it is, a raiding party is not; a lair once seen stays known; and
/// the debug tools' switch shows it all.
#[test]
fn the_fog_hides_the_dead_but_marks_the_main_army() {
    let mut game = Game::with_world(World::blank(2048), 1);
    (game.autonomy, game.locks_off) = (false, true);
    let place = |game: &mut Game, kind, x: f32| game.place_built(Pose { mirror: false, span: 0, kind, x: x + 0.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    place(&mut game, Kind::TownHall, 600.0);
    place(&mut game, Kind::House, 1300.0);
    game.lay_lair((C, 1800.0), RaidMix { skeletons: 5, ..Default::default() });
    // One of a raiding party, and the main army.
    let put = |game: &mut Game, id: u32, x: f32| game.skeletons.push(Skeleton::new(id, x, C, DeadKind::Skeleton));
    put(&mut game, 900, 1800.0);
    put(&mut game, 901, 1900.0);
    game.array_raid(1, &[901]);
    game.look_out();
    assert!(game.sees(600.0 + SIGHT[2] - 40.0, C) && !game.sees(600.0 + SIGHT[2] + 40.0, C), "how far a town hall sees");
    assert!(game.sees(1300.0 + SIGHT[0] - 40.0, C) && !game.sees(1300.0 + SIGHT[0] + 40.0, C), "and a house");
    assert_eq!((game.the_dead(), game.lairs_known().count()), (0, 0), "all of it in the fog");
    assert_eq!(game.sight.army, [(1900.0, C)], "the main army marked, the party not");
    // The party comes up to the house; a tower sees one of the lair's, and
    // it is known from then on.
    game.skeletons[0].x = 1400.0;
    place(&mut game, Kind::Tower, C);
    game.lairs[0].asleep[0].y = C + 100.0;
    game.sight = Default::default();
    game.look_out();
    assert_eq!((game.the_dead(), game.lairs_known().count()), (1, 1), "in sight");
    game.lairs[0].asleep[0].y = 1800.0;
    game.sight = Default::default();
    game.look_out();
    assert_eq!(game.lairs_known().count(), 1, "the lair known for good");
    game.debug.no_fog = true;
    game.look_out();
    assert_eq!(game.the_dead(), 2, "the fog switched off");
}

/// Out of sight the frame is fogged, but not its holes onto the painted
/// world: that is fogged as it is painted.
#[test]
fn the_fog_leaves_the_painted_worlds_holes() {
    use ashenfort::render::{fog::fog_pass, Camera, Frame};
    let mut game = Game::with_world(World::blank(2048), 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 600.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.look_out();
    let mut frame = Frame::new(4, 1);
    (frame.hollow, frame.px) = (true, vec![[200, 120, 40, 255], [200, 120, 40, 0], [200, 120, 40, 255], [200, 120, 40, 0]]);
    fog_pass(&game, &Camera { x: 1600.0, y: C, zoom: 1 }, &mut frame);
    assert!(frame.px[0] != [200, 120, 40, 255] && frame.px[1] == [200, 120, 40, 0], "{:?}", frame.px);
}

/// A newcomer on the way in lights nothing round them, nor opens the map,
/// till they reach the town hall and are of the village (the owner,
/// 2026-12-06).
#[test]
fn newcomers_light_nothing_till_they_reach_the_town_hall() {
    let mut game = Game::with_world(World::blank(2048), 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 600.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.explored = vec![0; 2048usize.div_ceil(SIGHT_CELL).pow(2)];
    game.spawn_immigrant(1800.0, C);
    let id = game.npcs.last().expect("a newcomer").id;
    let mut lit_on_the_way = false;
    for _ in 0..20_000 {
        game.tick();
        let n = game.npcs.iter().find(|n| n.id == id).expect("still there");
        if !n.on_the_way() {
            break;
        }
        let (x, y) = (n.x, n.y);
        game.look_out();
        let far = (x - 600.0).hypot(y - C) > SIGHT[2] + SIGHT[0];
        lit_on_the_way |= far && (game.sees(x, y) || game.known(x, y));
    }
    let n = game.npcs.iter().find(|n| n.id == id).unwrap();
    assert!(!n.on_the_way(), "arrived");
    assert!(!lit_on_the_way, "lit the dark on the way in");
    assert_eq!(game.arrived, 1, "of the village once at the town hall");
}
