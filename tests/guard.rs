//! Companies on guard by a river (the owner, 2026-11-29: "soldiers will try
//! to path find to enemies that will ford a river. they will leave there
//! post 'in the enemy path' just to attack on some remote path. We need to
//! solve this that they wait for enemies across rivvers and dont run
//! stupidily away"). A river down a 2,048 px map, its one bridge far up it;
//! the town on the west side, the dead raised on the east. The dead wade
//! the river; soldiers do too since 2026-12-05, but a company on guard
//! keeps its own bank (`war::Ground`).
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::{Arm, Duty, Order};
use ashenfort::sim::{Command, Game};
use ashenfort::world::*;

const SIZE: usize = 2048;
/// The river: x 1100-1124, top to bottom; its bridge at y 300.
const RIVER: std::ops::Range<usize> = 1100..1124;
const BRIDGE_Y: f32 = 300.5;
const HALL: (f32, f32) = (300.5, 1024.5);

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// The map: the river and its bridge, the town hall west of it, the dead's
/// way to the town worked out.
fn river_game(seed: u64) -> Game {
    let mut world = World::blank(SIZE);
    for y in 0..SIZE {
        for x in RIVER {
            world.ground[y * SIZE + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, seed);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, HALL.0, HALL.1, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Bridge, 1112.0, BRIDGE_Y, 1.0, 0.0)).unwrap();
    game
}

/// A company of swordsmen and one of bowmen raised at a garrison by the
/// hall and formed up at `post` on guard: their ids.
fn guard_at(game: &mut Game, post: (f32, f32), swords: u8, bows: u8) -> Vec<u32> {
    let g = game.place_built(pose(Kind::Garrison, 350.5, 1160.5, 0.0, -1.0)).unwrap();
    game.add_settlers(swords as u32 + bows as u32 + 40);
    game.set_stock(Cargo::Food, 5_000);
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Bows, Cargo::Arrows] {
        game.put(g, c, GARRISON_KIT);
    }
    let armory = game.place_built(pose(Kind::Armory, 270.5, 1160.5, 0.0, -1.0)).unwrap();
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(armory, c, GARRISON_KIT);
    }
    game.apply(Command::Rally(g, Some(post))).unwrap();
    let mut ids = Vec::new();
    for (arm, n) in [(Arm::Sword, swords), (Arm::Bow, bows)] {
        game.apply(Command::Hire(g, n, arm)).unwrap();
        ids.push(game.companies.last().unwrap().id);
    }
    let there = |game: &Game| {
        ids.iter().all(|&id| {
            game.company(id).is_some_and(|c| c.members.len() == c.size as usize && (c.anchor.0 - post.0).hypot(c.anchor.1 - post.1) < 3.0)
                && game.soldiers.iter().filter(|s| s.company == id).all(|s| s.duty == Duty::Line && (s.x - post.0).hypot(s.y - post.1) < 60.0)
        })
    };
    for _ in 0..2 * DAY_TICKS {
        if there(game) {
            break;
        }
        game.tick();
    }
    assert!(there(game), "both companies formed up at their post");
    for &id in &ids {
        assert_eq!(game.company(id).unwrap().order, Order::Guard, "on guard");
    }
    // (The dead's way to the town worked out.)
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 40 {
        game.tick();
    }
    ids
}

/// So many skeletons put down at `from`.
fn raise(game: &mut Game, from: (f32, f32), n: u32) {
    for k in 0..n {
        let mut s = Skeleton::new(5000 + k, from.0 + (k % 6) as f32 * 8.0, from.1 + (k / 6) as f32 * 8.0, DeadKind::Skeleton);
        s.look = from;
        game.skeletons.push(s);
    }
}

/// What was seen of the guard and the dead.
#[derive(Debug, Default)]
struct Seen {
    /// The furthest any soldier of the companies was north (toward the
    /// bridge) and east of the post, before the first of the dead came out
    /// of the river on the town's side.
    north: f32,
    east: f32,
    /// The furthest a company's middle was from its post before that.
    off_post: f32,
    /// Tick the first of the dead came out of the river on the west bank.
    out_of_river: Option<u32>,
    /// The nearest any company's middle came to the dead's way (along y
    /// 1016) before the first of the dead came out of the river.
    near_way: f32,
    /// The dead left, and where the westmost of them is.
    left: usize,
    westmost: f32,
}

fn watch(game: &mut Game, ids: &[u32], post: (f32, f32), ticks: u32) -> Seen {
    let mut seen = Seen { near_way: f32::MAX, ..Default::default() };
    for t in 0..ticks {
        game.tick();
        if seen.out_of_river.is_none() && game.skeletons.iter().any(|d| d.x < RIVER.start as f32 - 4.0) {
            seen.out_of_river = Some(t);
        }
        if seen.out_of_river.is_some() {
            continue;
        }
        for s in game.soldiers.iter().filter(|s| ids.contains(&s.company) && s.duty == Duty::Line) {
            seen.north = seen.north.max(post.1 - s.y);
            seen.east = seen.east.max(s.x - post.0);
        }
        for &id in ids {
            let c = game.company(id).unwrap();
            seen.off_post = seen.off_post.max((c.anchor.0 - post.0).hypot(c.anchor.1 - post.1));
            seen.near_way = seen.near_way.min((c.anchor.1 - 1016.0).abs());
        }
    }
    seen.left = game.skeletons.len();
    seen.westmost = game.skeletons.iter().map(|d| d.x).fold(f32::MAX, f32::min);
    seen
}

/// A company posted on the near bank where the dead will cross waits for
/// them there: it does not go round by the bridge 700 px up the river to
/// get at them while they are on the far side or in the water, and fights
/// them as they come out of it - or, its bowmen stepping just into reach
/// of them on the bank (since 2026-11-30: `bow_aim`), shoots them all
/// down in the water. (Before: the dead within 500 px of its post as the
/// crow flies, it set off for the bridge, and they crossed where it had
/// stood.)
#[test]
fn a_guard_at_a_ford_waits_for_the_dead_to_cross() {
    let mut game = river_game(3);
    let post = (1080.0, 1024.0);
    let ids = guard_at(&mut game, post, 15, 10);
    raise(&mut game, (1700.0, 1000.0), 30);
    let seen = watch(&mut game, &ids, post, 4_500);
    assert!(seen.out_of_river.is_some() || seen.left == 0, "the dead crossed, or were all shot down in the water: {seen:?}");
    assert!(seen.north < 120.0, "nobody set off up the river for the bridge: {seen:?}");
    assert!(seen.off_post < 40.0, "the companies kept to their post while the dead were over the river: {seen:?}");
    assert!(seen.left <= 3, "the dead met and cut down at the ford: {seen:?}");
    assert!(seen.westmost > 900.0 || seen.left == 0, "none got past the ford toward the town: {seen:?}");
}

/// A company posted on the near bank 290 px to the side of the dead's way
/// - they make for a house by the river where they cross, nearer them than
/// the company's camp - goes to stand on that way before they get there,
/// and meets them as they come out of the river, before the house; it does
/// not go round by the bridge after them. (A company's camp is the town's
/// ground to the dead, as a house is: with nothing nearer, they make for
/// it, and so for the company - which then waits for them where it is.)
#[test]
fn a_guard_cuts_off_the_dead_passing_by() {
    let mut game = river_game(4);
    let house = game.place_built(pose(Kind::House, 1000.5, 1000.5, 0.0, 1.0)).unwrap();
    let post = (1060.0, 1300.0);
    let ids = guard_at(&mut game, post, 15, 10);
    raise(&mut game, (1700.0, 1000.0), 30);
    let seen = watch(&mut game, &ids, post, 4_500);
    assert!(seen.out_of_river.is_some(), "the dead crossed: {seen:?}");
    assert!(seen.near_way < 40.0, "the companies stood on the dead's way before they came over: {seen:?}");
    assert!(seen.east < 60.0, "nobody went over the river: {seen:?}");
    assert!(seen.north < 400.0, "nobody set off up the river for the bridge: {seen:?}");
    assert!(seen.left <= 3, "the dead met and cut down: {seen:?}");
    let b = game.buildings[house as usize].as_ref().expect("the house stands");
    assert_eq!(b.progress, b.kind().build_work(), "the house untouched");
}

/// What guarding costs (not in the suite: `cargo test --release --test
/// guard -- --ignored --nocapture`): eight companies on guard along the
/// near bank, a thousand skeletons over the river coming on, the tick's
/// mean over 3,000 ticks.
#[test]
#[ignore]
fn guard_cost() {
    let mut game = river_game(5);
    game.camping = false;
    let g = game.place_built(pose(Kind::Garrison, 350.5, 1160.5, 0.0, -1.0)).unwrap();
    game.add_settlers(160);
    game.set_stock(Cargo::Food, 20_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 200);
    }
    for k in 0..8 {
        game.apply(Command::Rally(g, Some((1060.0, 700.0 + k as f32 * 90.0)))).unwrap();
        game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    }
    for _ in 0..DAY_TICKS {
        game.tick();
    }
    for k in 0..1000 {
        let mut s = Skeleton::new(9000 + k, 1500.0 + (k % 25) as f32 * 8.0, 700.0 + (k / 25) as f32 * 16.0, DeadKind::Skeleton);
        s.look = (1500.0, 1024.0);
        game.skeletons.push(s);
    }
    let start = std::time::Instant::now();
    for _ in 0..3_000 {
        game.tick();
    }
    let out = game.companies.iter().filter(|c| c.formed).count();
    eprintln!("GUARD COST: {:.2} ms a tick, {} companies out, {} dead left", start.elapsed().as_secs_f64() * 1000.0 / 3000.0, out, game.skeletons.len());
}
