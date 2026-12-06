//! The map more dangerous from the start (the owner, 2026-12-05): the lairs'
//! dead out wandering, more by night, free bands between them, none in the
//! safe circle round the start, newcomers spared, none come anew.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Prey, RaidMix};
use ashenfort::sim::{Game, Setup};
use ashenfort::world::*;

/// A day of a new game: wanderers out by day, more by night, never in the
/// safe circle, and no war; the free bands out, none marked as a lair; the
/// home hills' iron unguarded. Every lair cleared, none come anew.
#[test]
fn the_dead_wander_outside_the_safe_circle_more_by_night() {
    let mut game = Game::start(&Setup { layout: Layout::Open, size: 3072, seed: 2, wave_later: 0 });
    let start = game.world.start();
    let iron = game.world.home.iter().find(|h| h.2 == G_IRON).expect("home iron");
    assert!(!game.held_by_lair(iron.0, iron.1), "the home iron unguarded");
    let bands = game.lairs.iter().filter(|l| l.band).count();
    assert!(bands >= 20, "{bands} free bands");
    let (mut day, mut night) = (0, 0);
    for _ in 0..DAY_TICKS {
        game.tick();
        let nearest = game.skeletons.iter().map(|s| (s.x - start.0).hypot(s.y - start.1)).fold(f32::MAX, f32::min);
        assert!(nearest >= SAFE_START, "one of the dead {nearest:.0} px from the start");
        assert!(!game.raiders(), "wanderers are no war");
        let t = game.clock.day_frac();
        if (t - 0.5).abs() < 0.01 {
            day = day.max(game.skeletons.len());
        } else if t < 0.1 {
            night = night.max(game.skeletons.len());
        }
    }
    println!("{bands} bands; out by day {day}, by night {night}");
    assert!(day > bands && night > day + 20, "out by day {day}, by night {night}");
    game.look_out();
    assert!(game.lairs_known().all(|l| !l.band), "a band is no lair to the player");
    for l in &mut game.lairs {
        l.asleep.clear();
    }
    game.skeletons.clear();
    for _ in 0..2 * ROAM_TICKS {
        game.tick();
    }
    assert!(game.lairs.is_empty() && game.skeletons.is_empty(), "cleared, none come anew");
}

/// One of a lair's out wandering goes for a villager near it, never for a
/// newcomer on the way in beside it.
#[test]
fn wanderers_spare_newcomers() {
    let mut game = Game::with_world(World::blank(1024), 4);
    (game.autonomy, game.camping) = (false, false);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 512.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.add_settlers(2);
    let (guest, plain) = (game.npcs[0].id, game.npcs[1].id);
    game.npcs[0].guest = true;
    game.lay_lair((700.0, 512.0), RaidMix { skeletons: 1, ..Default::default() });
    let lair = game.lairs.last_mut().unwrap();
    let mut s = lair.asleep.pop().unwrap();
    (s.x, s.y) = (700.0, 512.0);
    (lair.awake, lair.out, lair.to) = (vec![s.id], vec![s.id], (700.0, 512.0));
    game.skeletons.push(s);
    let mut went = false;
    for _ in 0..200 {
        // (The newcomer the nearer, both held where they are.)
        for (id, at) in [(guest, (730.0, 512.0)), (plain, (700.0, 600.0))] {
            if let Some(n) = game.npcs.iter_mut().find(|n| n.id == id) {
                (n.x, n.y) = at;
            }
        }
        game.tick();
        let prey = game.skeletons.first().map_or(Prey::None, |s| s.prey);
        assert!(prey != Prey::Villager(guest), "it went for the newcomer");
        went |= prey == Prey::Villager(plain);
    }
    assert!(went, "it went for the villager");
}

/// Militia on guard in a new town stay on the line drawn for them while the
/// lairs' dead wander outside the safe circle, within the guard's look but
/// never coming (the owner, 2026-12-06: they went out to the town's edge,
/// "i want them to stay on the line i drew").
#[test]
fn a_guard_in_town_stays_on_its_line_while_the_dead_wander() {
    use ashenfort::sim::war::Arm;
    use ashenfort::sim::Command;
    let mut game = Game::start(&Setup { layout: Layout::Open, size: 4096, seed: 1, wave_later: 0 });
    let start = game.world.start();
    game.debug.instant_garrison = true;
    let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: start.0 + 0.5, y: start.1 + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.apply(Command::Hire(hall, 10, Arm::Militia)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Form(c, (start.0 + 60.0, start.1 + 60.0), (0.0, -1.0), 5)).unwrap();
    let mut watched = false;
    for t in 0..DAY_TICKS {
        game.tick();
        if t >= 1200 && t % 100 == 0 {
            let co = game.company(c).unwrap();
            let off = (co.anchor.0 - co.post.0).hypot(co.anchor.1 - co.post.1);
            assert!(off < 20.0, "{off:.0} px off its line at tick {t}");
            watched |= game.skeletons.iter().any(|s| (s.x - co.post.0).hypot(s.y - co.post.1) < GUARD_REACH + GUARD_LOOK);
        }
    }
    assert!(watched, "none of the dead came within the guard's look: nothing tested");
}
