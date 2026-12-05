//! A company sent into the dark (the owner, 2026-12-05): its stops there are
//! never refused; it knows only the land explored, and finds its way as it
//! sees; a stop seen to be on a mountain moves to the nearest ground; with
//! no way that anyone knows of, it stops where its way failed; and on the
//! march it fights back only once struck.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::war::Arm;
use ashenfort::sim::{Command, Game};
use ashenfort::world::*;

const SIZE: usize = 2048;

/// A town hall at (300, 1024) and ten swordsmen formed up at (400, 1024),
/// on a map explored only round them; mountain wherever `rock` says.
fn scouts(rock: impl Fn(usize, usize) -> bool) -> (Game, u32) {
    let mut world = World::blank(SIZE);
    for y in 0..SIZE {
        for x in 0..SIZE {
            if rock(x, y) {
                world.ground[y * SIZE + x] = G_MOUNTAIN;
            }
        }
    }
    let mut game = Game::with_world(world, 3);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 300.5, y: 1024.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 300.5, y: 1124.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Form(c, (400.0, 1024.0), (1.0, 0.0), 5)).unwrap();
    game.explored = vec![0; SIZE.div_ceil(SIGHT_CELL).pow(2)];
    for _ in 0..900 {
        game.tick();
    }
    (game, c)
}

/// Ticks till company `c` is no longer on its way (at most `most`).
fn till_done(game: &mut Game, c: u32, most: u32) -> u32 {
    for t in 0..most {
        game.tick();
        let co = game.company(c).unwrap();
        if !co.marching && !co.sweeping && co.stops.is_empty() {
            return t;
        }
    }
    most
}

/// Stops on a mountain not yet seen are taken; once seen, one 200 px into it
/// moves to its foot and the company stands there. One 600 px in - no
/// ground within SCOUT_SNAP - it cannot reach: it goes looking along the
/// mountain as long as the land unseen may hold a way, and stops at its
/// foot. Seen, a stop on the mountain is refused, as before.
#[test]
fn a_stop_in_the_dark_on_a_mountain_ends_at_its_foot() {
    for (stop, most) in [((1500.0, 1024.0), 6_000), ((1900.0, 1024.0), 40_000)] {
        let (mut game, c) = scouts(|x, y| x >= 1300 && (500..1548).contains(&y));
        assert!(!game.known(stop.0, stop.1), "the mountain is dark");
        game.apply(Command::Move(c, (900.0, 1024.0))).unwrap();
        game.apply(Command::Then(c, stop)).expect("a stop in the dark is never refused");
        let took = till_done(&mut game, c, most);
        let co = game.company(c).unwrap();
        let at = co.anchor;
        assert!(took < most, "{stop:?}: still on its way after {most} ticks, at {at:?}");
        assert!(game.nav.cost_at((at.0 / CELL as f32) as i32, (at.1 / CELL as f32) as i32) > 0, "{stop:?}: it stands on open ground, at {at:?}");
        let foot = (1300.0 - at.0).max(0.0).max(500.0 - at.1).max(at.1 - 1548.0);
        assert!(foot < 60.0, "{stop:?}: it ends at the mountain's foot, {foot:.0} px off, at {at:?}");
    }
    let (mut game, c) = scouts(|x, _| x >= 1300);
    game.explored.clear();
    assert!(game.apply(Command::Move(c, (1500.0, 1024.0))).is_err(), "on the mountain seen: refused");
}

/// A valley shut in by mountains all round, sent to in the dark: the
/// company goes, finds no way in, and stops at the mountain - its next
/// stop dropped, for the player to send it on.
#[test]
fn a_valley_shut_in_by_mountains_ends_the_way_where_it_fails() {
    let ring = |x: usize, y: usize| {
        let d = (x as i32 - 1500).abs().max((y as i32 - 1024).abs());
        (150..450).contains(&d)
    };
    let (mut game, c) = scouts(ring);
    game.apply(Command::Move(c, (1500.0, 1024.0))).unwrap();
    game.apply(Command::Then(c, (600.0, 600.0))).unwrap();
    let took = till_done(&mut game, c, 20_000);
    let co = game.company(c).unwrap();
    let at = co.anchor;
    assert!(took < 20_000, "still on its way, at {at:?}");
    assert!(co.stops.is_empty() && !co.marching, "its way over, its stops dropped");
    let d = (at.0 - 1500.0).abs().max((at.1 - 1024.0).abs());
    assert!((440.0..520.0).contains(&d), "it stopped at the mountain, {d:.0} px from the valley's middle, at {at:?}");
}

/// On the march a company turns aside for none of the dead - till one of
/// its own is struck: then it fights back, and goes on after. (The dead
/// set here walk on for the town past it; it is struck as it meets them.)
#[test]
fn a_company_on_the_march_fights_back_only_once_struck() {
    let (mut game, c) = scouts(|_, _| false);
    game.skeletons.clear();
    game.apply(Command::Move(c, (1400.0, 1024.0))).unwrap();
    for k in 0..4 {
        game.skeletons.push(Skeleton::new(50_000 + k, 1000.0, 1010.0 + k as f32 * 10.0, DeadKind::Skeleton));
    }
    let mut fought = false;
    for _ in 0..4_000 {
        game.tick();
        let k = game.companies.iter().position(|co| co.id == c).unwrap();
        let near = game.skeletons.iter().any(|s| (s.x - game.companies[k].anchor.0).hypot(s.y - game.companies[k].anchor.1) < 40.0);
        if near && game.companies[k].struck == 0 {
            game.companies[k].struck = game.clock.tick;
        }
        if game.soldiers.iter().any(|s| s.loose) {
            assert!(game.companies[k].struck > 0, "none breaks from the line before one is struck");
            fought = true;
        }
    }
    let co = game.company(c).unwrap();
    assert!(fought, "struck, they fought back");
    assert!(game.skeletons.is_empty(), "the dead met beaten");
    assert!(!co.marching && (co.anchor.0 - 1400.0).abs() < 4.0, "then on to where it was sent: {:?}", co.anchor);
}
