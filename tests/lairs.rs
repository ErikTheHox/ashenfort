//! Lairs of the dead (`sim/lair.rs`): where they lie on generated maps, and
//! how one sleeps, wakes, goes home and is cleared.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::RaidMix;
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::Arm;
use ashenfort::sim::{Command, Game, Setup};
use ashenfort::world::*;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// On every layout and the two smaller sizes: one lair on the home hills'
/// iron; the rest in the band along the edge, off the roads and away from
/// the start; camps among them; and no war for any of them.
#[test]
fn lairs_lie_out_by_the_edge_and_off_the_roads() {
    for (size, share) in [(MAP_SIZES[0], 0.25), (MAP_SIZES[1], 0.28)] {
        for (k, layout) in LAYOUTS.into_iter().enumerate() {
            let game = Game::start(&Setup { layout, size, seed: 1 + k as u64, wave_later: 0 });
            let (w, n, start) = (&game.world, size as f32, game.world.start());
            let iron = w.home.iter().find(|h| h.2 == G_IRON).map(|h| (h.0, h.1)).unwrap();
            let (home, out): (Vec<_>, Vec<_>) = game.lairs.iter().partition(|l| l.at == iron);
            assert_eq!(home.iter().map(|l| l.asleep.len()).collect::<Vec<_>>(), [LAIR_HOME as usize], "the home iron's guard");
            assert!(w.home.iter().all(|h| (h.0, h.1) == iron || !game.held_by_lair(h.0, h.1)), "{} {size}: the other home ores free", layout.name());
            for l in &out {
                let (x, y) = l.at;
                assert!(x.min(y).min(n - x).min(n - y) <= share * n + 1.0, "{} {size}: in the band: {:?}", layout.name(), l.at);
                assert!((x - start.0).hypot(y - start.1) >= LAIR_START, "{} {size}: away from the start: {:?}", layout.name(), l.at);
                let r = LAIR_ROAD as i32 - 8;
                let road = (-r..=r).step_by(4).flat_map(|j| (-r..=r).step_by(4).map(move |i| (i, j))).filter(|(i, j)| i * i + j * j <= r * r).any(|(i, j)| {
                    let (px, py) = (x as i32 + i, y as i32 + j);
                    w.inside(px, py) && is_road(w.ground[w.idx(px as usize, py as usize)], w.wear[w.idx(px as usize, py as usize)])
                });
                assert!(!road, "{} {size}: off the roads: {:?}", layout.name(), l.at);
            }
            let dead: usize = game.lairs.iter().map(|l| l.asleep.len()).sum();
            let camps = game.lairs.iter().filter(|l| l.asleep.iter().any(|s| s.kind == ashenfort::sim::dead::DeadKind::Necromancer)).count();
            println!("{} {size}: {} lairs, {camps} of them camps, {dead} dead", layout.name(), game.lairs.len());
            assert!(out.len() >= 3 && camps >= 1, "{} {size}: {} lairs, {camps} camps", layout.name(), out.len());
            assert!(game.skeletons.is_empty() && !game.at_war(), "asleep, they are no war");
        }
    }
}

/// A town with `militia` out at (900, 1024), and a lair at (1200, 1024).
fn town(militia: u8, mix: RaidMix) -> (Game, u32) {
    let mut game = Game::with_world(World::blank(2048), 5);
    game.autonomy = false;
    game.camping = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [930.0, 960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 680.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 4_000);
    for c in [Cargo::WoodSpears, Cargo::WoodShields] {
        game.put(g, c, 40);
    }
    game.lay_lair((1200.0, 1024.0), mix);
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, militia, Arm::Militia)).unwrap();
    for _ in 0..DAY_TICKS / 3 {
        game.tick();
    }
    let id = game.companies[0].id;
    (game, id)
}

/// Asleep, a lair neither moves nor counts as war, and holds its ground;
/// ten militia sent to it clear one of eight, and it leaves a stack and
/// lets the ground go.
#[test]
fn ten_militia_clear_the_home_lair() {
    let (mut game, id) = town(10, RaidMix { skeletons: LAIR_HOME, ..Default::default() });
    let lay: Vec<_> = game.lairs[0].asleep.iter().map(|s| (s.x, s.y)).collect();
    assert_eq!((lay.len(), game.skeletons.len()), (8, 0), "asleep with the soldiers 300 px off");
    let house = pose(Kind::House, 1200.0, 1060.0, 0.0, 1.0);
    assert_eq!(game.check_place(&house), Err("THE DEAD HOLD THIS GROUND"));
    game.apply(Command::Move(id, (1200.0, 1024.0))).unwrap();
    let cleared = (0..DAY_TICKS).any(|_| {
        game.tick();
        game.lairs.is_empty()
    });
    let left = game.soldiers.len();
    assert!(cleared && left >= 7, "cleared: {cleared}, {left} of 10 militia left, {} dead", game.skeletons.len());
    let stack = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Stack).expect("a stack left");
    assert!(stack.goods[Cargo::Wood as usize] > 0 && stack.goods[Cargo::Food as usize] > 0);
    assert!(game.check_place(&house) != Err("THE DEAD HOLD THIS GROUND"));
}

/// Woken and the soldiers gone off again, the lair goes home and sleeps:
/// none of it comes on to the town.
#[test]
fn a_woken_lair_goes_home_and_sleeps() {
    let (mut game, id) = town(10, RaidMix { skeletons: 30, hounds: 3, necros: 1, giants: 1, ..Default::default() });
    game.apply(Command::Move(id, (1090.0, 1024.0))).unwrap();
    let woke = (0..DAY_TICKS).any(|_| {
        game.tick();
        !game.skeletons.is_empty()
    });
    assert!(woke, "the lair woke");
    // (Its soldiers gone: as if called home.)
    game.soldiers.clear();
    for c in &mut game.companies {
        c.members.clear();
    }
    let mut nearest = f32::MAX;
    let slept = (0..DAY_TICKS).any(|_| {
        game.tick();
        nearest = game.skeletons.iter().map(|s| s.x - 600.0).fold(nearest, f32::min);
        game.skeletons.is_empty()
    });
    assert!(slept && nearest > 200.0, "asleep again: {slept}, {} awake, {nearest:.0} px from the hall at the nearest", game.skeletons.len());
    assert!(game.lairs[0].asleep.len() >= 30 && !game.at_war());
}

/// Fighting soldiers off from its ground, none of a lair drops asleep
/// beside them.
#[test]
fn a_lair_drawn_off_fights_on() {
    let (mut game, _) = town(10, RaidMix::default());
    game.lay_lair((1150.0, 1024.0), RaidMix { skeletons: LAIR_HOME, ..Default::default() });
    let mut woken = std::mem::take(&mut game.lairs[0].asleep);
    for (k, s) in woken.iter_mut().enumerate() {
        (s.x, s.y, s.hp) = (920.0, 1000.0 + 6.0 * k as f32, 99);
    }
    game.lairs[0].awake = woken.iter().map(|s| s.id).collect();
    game.skeletons.append(&mut woken);
    for _ in 0..200 {
        game.tick();
        assert!(game.lairs[0].asleep.is_empty(), "{} asleep in the fight", game.lairs[0].asleep.len());
    }
}
