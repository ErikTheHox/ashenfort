//! What the dead do to a town's buildings (a play tester's list and the
//! owner's rulings, 2026-11-29; siege-plan.md, B): they tear a building
//! down with their hands and set it alight - ten skeletons in under a game
//! hour - a giant fells in one blow what is no soldiers' building; one of
//! them near a building turns to it, ten on one at the most; the town hall
//! can fall, no sooner than two game hours after the first blow on it, and
//! the town falls with it; what was damaged mends, and what was smashed is
//! marked out again; hounds and crows harm no building.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::Game;
use ashenfort::world::*;

fn pose(kind: Kind, x: f32, y: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 }
}

/// A flat world with a town hall and one more building 120 px south of it;
/// nobody lives there, no raids come.
fn town(kind: Kind) -> (Game, u16, u16) {
    let mut game = Game::with_world(World::blank(512), 7);
    (game.autonomy, game.locks_off) = (false, true);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 180.0)).unwrap();
    let other = game.place_built(pose(kind, 256.0, 320.0)).unwrap();
    // (Till the ways to the hall are mapped: the dead go by them.)
    while game.dead_far.is_none() {
        game.tick();
    }
    (game, hall, other)
}

/// So many of the dead set down round a spot, `out` px from it.
fn ring(game: &mut Game, kind: DeadKind, n: u32, (x, y): (f32, f32), out: f32) {
    for k in 0..n {
        // (Round it by eighths and sixteenths of a turn: no sines.)
        let (dx, dy) = [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7), (0.0, -1.0), (0.7, -0.7)][(k % 8) as usize];
        let far = out + (k / 8) as f32 * 6.0;
        let id = game.next_skeleton;
        game.next_skeleton += 1;
        game.skeletons.push(Skeleton::new(id, x + dx * far, y + dy * far, kind));
    }
}

fn health(game: &Game, b: u16) -> Option<u32> {
    game.buildings[b as usize].as_ref().map(|b| b.progress)
}

/// Ten skeletons tear a house down in under a game hour, and it burns as
/// they do; it falls smashed, not burnt, and is marked out again.
#[test]
fn ten_skeletons_tear_a_house_down_within_the_hour() {
    let (mut game, _, house) = town(Kind::House);
    let at = game.buildings[house as usize].as_ref().unwrap().pose;
    ring(&mut game, DeadKind::Skeleton, 10, (at.x, at.y), 30.0);
    let (mut alight, mut fell) = (false, None);
    for t in 0..DAY_TICKS {
        game.tick();
        alight |= game.buildings[house as usize].as_ref().is_some_and(|b| b.burning > 0);
        if game.buildings[house as usize].is_none() {
            fell = Some(t);
            break;
        }
    }
    let fell = fell.expect("the house fell");
    println!("ten skeletons: the house down after {fell} ticks ({} game minutes)", fell / 5);
    assert!(alight, "and it burned as they tore at it");
    assert!((150..=300).contains(&fell), "in half an hour to an hour: {fell} ticks");
    assert_eq!((game.smashed, game.burnt, game.rebuilds.len()), (1, 0, 1), "smashed, and marked out again");
}

/// Every one of the dead near a building turns to it, but no more than ten
/// have one building: of sixteen round a house ten are on it and six go on.
#[test]
fn no_more_than_ten_tear_at_one_building() {
    let (mut game, _, house) = town(Kind::House);
    let at = game.buildings[house as usize].as_ref().unwrap().pose;
    ring(&mut game, DeadKind::Skeleton, 16, (at.x, at.y), 36.0);
    let mut most = 0;
    for _ in 0..120 {
        game.tick();
        most = most.max(game.skeletons.iter().filter(|s| s.lured == Some(house)).count());
    }
    assert_eq!(most, TEAR_CROWD as usize, "ten at one building");
    // One 80 px from any building is not drawn to it.
    let (mut game, ..) = town(Kind::House);
    ring(&mut game, DeadKind::Skeleton, 1, (120.0, 420.0), 0.0);
    for _ in 0..60 {
        game.tick();
    }
    assert!(game.skeletons[0].lured.is_none(), "too far to be drawn");
}

/// A giant fells a house with one blow; a garrison takes its eight.
#[test]
fn a_giant_fells_a_house_in_one_blow_and_a_garrison_in_eight() {
    for (kind, blows) in [(Kind::House, 1u32), (Kind::Garrison, 8)] {
        let (mut game, _, b) = town(kind);
        let at = game.buildings[b as usize].as_ref().unwrap().pose;
        let whole = health(&game, b).unwrap();
        ring(&mut game, DeadKind::Giant, 1, (at.x, at.y + 60.0), 0.0);
        // (Up to it, and its blows: each a notch in the building's health.)
        let (mut seen, mut last) = (0, whole);
        for _ in 0..DAY_TICKS {
            game.tick();
            match health(&game, b) {
                Some(h) if h < last => (seen, last) = (seen + 1, h),
                Some(_) => {}
                None => {
                    seen += 1;
                    break;
                }
            }
        }
        assert!(game.buildings[b as usize].is_none(), "{kind:?} fell");
        assert_eq!(seen, blows, "{kind:?}: a giant's blows");
    }
}

/// A giant's blow lands as its club comes down, the giant standing through
/// the swing (the owner, 2026-12-16: struck at the swing's start, the house
/// was gone before the club fell, and the giant on the move - "like the hero
/// flash"); and it clubs a site down as it does a house - it stood stuck
/// before one for good - which leaves no shell and is marked out again.
#[test]
fn a_giant_clubs_a_house_and_a_site_as_its_club_comes_down() {
    for site in [false, true] {
        let mut game = Game::with_world(World::blank(512), 7);
        (game.autonomy, game.locks_off) = (false, true);
        game.place_built(pose(Kind::TownHall, 256.0, 180.0)).unwrap();
        let b = if site { game.place(pose(Kind::House, 256.0, 320.0)) } else { game.place_built(pose(Kind::House, 256.0, 320.0)) }.unwrap();
        assert_eq!(game.buildings[b as usize].as_ref().unwrap().built, !site);
        while game.dead_far.is_none() {
            game.tick();
        }
        ring(&mut game, DeadKind::Giant, 1, (256.0, 380.0), 0.0);
        let mut was = Vec::new();
        let fell = (0..DAY_TICKS).find(|_| {
            game.tick();
            let g = &game.skeletons[0];
            was.push((g.x, g.y));
            game.buildings[b as usize].is_none()
        });
        assert!(fell.is_some(), "site {site}: clubbed down");
        let g = &game.skeletons[0];
        let stood = was.iter().rev().take(GIANT_SWING as usize / 3).all(|&p| p == (g.x, g.y));
        assert!(g.striking && g.wait == GIANT_SWING - GIANT_SWING / 3 + 1 && stood, "site {site}: the blow as the club came down, standing: wait {}", g.wait);
        assert_eq!((game.rebuilds.len(), game.ruins.len()), (1, !site as usize), "site {site}: marked out again, a shell only of what stood");
    }
}

/// The town hall falls no sooner than two game hours after the first blow
/// on it, however many tear at it - and the town falls with it: the game
/// is over, the hall stands as it fell and takes no more.
#[test]
fn the_town_falls_with_its_hall_no_sooner_than_two_hours() {
    // (No raids on: nobody lives here, and with raids on a town of none
    // has fallen already - `Game::keep_score`.)
    let (mut game, hall, _) = town(Kind::House);
    let at = game.buildings[hall as usize].as_ref().unwrap().pose;
    let whole = health(&game, hall).unwrap();
    ring(&mut game, DeadKind::Skeleton, 40, (at.x, at.y), 40.0);
    let (mut first, mut fell) = (None, None);
    for t in 0..DAY_TICKS {
        game.tick();
        let now = health(&game, hall).expect("the hall is never pulled down");
        if first.is_none() && now < whole {
            first = Some(t);
        }
        if game.over.is_some() {
            fell = Some(t);
            break;
        }
    }
    let (first, fell) = (first.expect("the hall was struck"), fell.expect("the town fell"));
    println!("the hall: first struck at {first}, fallen at {fell} ({} ticks)", fell - first);
    assert!(fell - first >= HALL_FALL_TICKS - 2 && fell - first <= HALL_FALL_TICKS + 2 * STRIKE_TICKS as u32, "two hours from the first blow: {}", fell - first);
    assert!(game.hall_fell && health(&game, hall) == Some(0), "with its hall");
    assert!(game.skeletons.iter().filter(|s| s.lured == Some(hall)).count() <= TEAR_CROWD_HALL as usize, "twenty on the hall at the most");
    game.batter(hall, 1.0);
    assert!(game.buildings[hall as usize].is_some() && game.over.is_some());
}

/// A damaged building mends by itself with none of the dead near: a house
/// knocked to half is whole again in six days (two till 2026-12-03: a
/// mason mends it sooner, `tests/mason.rs`).
#[test]
fn a_damaged_house_mends() {
    let (mut game, _, house) = town(Kind::House);
    // (Nobody to mend it, newcomers too: anyone does since 2026-12-16,
    // `tests/mason.rs`.)
    let alone = |game: &mut Game| {
        game.npcs.clear();
        game.tick();
    };
    let whole = health(&game, house).unwrap();
    game.batter(house, 0.5);
    assert_eq!(health(&game, house), Some(whole - whole / 2));
    for _ in 0..DAY_TICKS {
        alone(&mut game);
    }
    let after = health(&game, house).unwrap();
    assert!(after > whole * 11 / 20 && after < whole * 6 / 10, "a twelfth of it a day: {after} of {whole}");
    for _ in 0..DAY_TICKS * 5 + DAY_TICKS / 4 {
        alone(&mut game);
    }
    assert_eq!(health(&game, house), Some(whole), "whole again");
}

/// Hounds and crows harm no building (the play tester: "birds,dogs cant
/// kill the buildings"): beside a house and by the hall all day, neither
/// is the worse for it, nor alight. (The villagers they cut down laid to
/// rest: risen - the bitten turn, 2026-12-07 - they are skeletons, which
/// do burn.)
#[test]
fn hounds_and_crows_harm_no_building() {
    let (mut game, hall, house) = town(Kind::House);
    let at = game.buildings[house as usize].as_ref().unwrap().pose;
    let hall_at = game.buildings[hall as usize].as_ref().unwrap().pose;
    ring(&mut game, DeadKind::Hound, 6, (at.x, at.y), 24.0);
    ring(&mut game, DeadKind::Crow, 6, (hall_at.x, hall_at.y), 30.0);
    let whole = (health(&game, hall), health(&game, house));
    for _ in 0..DAY_TICKS / 2 {
        game.bodies.iter_mut().for_each(|b| b.bitten = false);
        game.tick();
    }
    assert_eq!((health(&game, hall), health(&game, house)), whole);
    assert!(game.buildings.iter().flatten().all(|b| b.burning == 0) && game.over.is_none());
}

/// The fallen dead lie a day and are gone by themselves, and the ground
/// they fell on stays black eight days (a play tester, 2026-11-29: "Stop
/// cleaning up enemy skeletons, make them disapear after 24h, make the
/// ground black, darker"; the owner: the mass grave goes - siege-plan.md,
/// C): six skeletons cut down by a house - their bones lie, one stain to a
/// square of ground; the bones are there most of a day and gone after it;
/// the stains after eight days. Nobody carts them: there is no building
/// for it.
#[test]
fn the_fallen_dead_lie_a_day_and_the_ground_stays_black() {
    let (mut game, _, house) = town(Kind::House);
    let at = game.buildings[house as usize].as_ref().unwrap().pose;
    ring(&mut game, DeadKind::Skeleton, 6, (at.x + 80.0, at.y), 3.0);
    for s in game.skeletons.iter_mut() {
        s.hp = 0;
    }
    game.tick();
    assert!(game.skeletons.is_empty() && game.foes.len() == 6, "cut down: their bones lie ({})", game.foes.len());
    assert!((1..=4).contains(&game.stains.len()), "the ground stained, a stain to a square: {}", game.stains.len());
    let fell = game.clock.tick;
    while game.clock.tick < fell + BONES_TICKS - 120 {
        game.tick();
    }
    assert_eq!(game.foes.len(), 6, "there most of a day");
    for _ in 0..240 {
        game.tick();
    }
    assert!(game.foes.is_empty(), "gone after their day");
    assert!(!game.stains.is_empty(), "the ground black still");
    for _ in 0..(STAIN_DAYS + 1) * DAY_TICKS {
        game.tick();
    }
    assert!(game.stains.is_empty(), "and grown over after eight days");
}
