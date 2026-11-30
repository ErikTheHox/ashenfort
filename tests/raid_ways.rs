//! The ways a wave comes by (the owner, 2026-11-29: "select one way, but
//! split first when the wave are 200+ in size"; "on small paths, dont send
//! thing there every time having 2-4 wave holds on small paths is logical";
//! the play tester: "if the path sizes are 5%, 15%, 80% then we can
//! randomize it so the smalest path can take up to 4x one wave next 0x",
//! "all enemy is attacking in a cordinated way" - siege-plan.md, R2):
//! `Game::wave_bodies`, `RaidMix::split`, the one horn of `keep_musters`.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, RaidMix};
use ashenfort::sim::debug::Side;
use ashenfort::sim::{Command, Game, Setup};
use ashenfort::world::*;

const SIZE: usize = 4096;
const C: f32 = SIZE as f32 / 2.0;
const R: f32 = 320.0;

/// A town hall inside a square of stone wall 640 px a side in the middle of
/// open land, the ways mapped; dawn.
fn town() -> Game {
    let mut game = Game::with_world(World::blank(SIZE), 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: C + 0.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_build = true;
    let corners = [(C - R, C - R), (C + R, C - R), (C + R, C + R), (C - R, C + R)];
    for k in 0..4 {
        game.apply(Command::PlaceLine(Kind::StoneWall, corners[k], None, corners[(k + 1) % 4], false)).unwrap();
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    game
}

/// A wave under 200 comes by one way, whatever the dice; from 200 by two
/// at the most, from 600 three, from 2,000 four - 600 px and more apart,
/// their shares adding up to the wave, the largest first, the same every
/// time it is asked. And the dice have their say: of fifty waves of 300
/// some come by one way alone (the other's roll next to nothing), and in
/// some the smaller body is a third and more.
#[test]
fn a_wave_comes_by_one_way_and_from_two_hundred_by_several() {
    let game = town();
    let (mut alone, mut even, mut most) = (0, 0, [0usize; 4]);
    for wave in 4..54 {
        assert_eq!(game.wave_bodies(wave, 199).len(), 1, "wave {wave}: 199 by one way");
        for (k, strength) in [300, 700, 2500].into_iter().enumerate() {
            let bodies = game.wave_bodies(wave, strength);
            assert_eq!(bodies, game.wave_bodies(wave, strength), "the same asked twice");
            assert!((1..=k + 2).contains(&bodies.len()), "wave {wave}: {strength} by {} ways", bodies.len());
            most[k + 1] = most[k + 1].max(bodies.len());
            assert!((bodies.iter().map(|b| b.share).sum::<f32>() - 1.0).abs() < 1e-4, "the shares are the whole wave: {bodies:?}");
            assert!(bodies.windows(2).all(|w| w[0].share >= w[1].share), "the largest first: {bodies:?}");
            assert!(bodies.iter().all(|b| b.share * strength as f32 >= RAID_BODY_LEAST), "no body too small to count: {bodies:?}");
            for (i, a) in bodies.iter().enumerate() {
                for b in &bodies[i + 1..] {
                    let apart = (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1);
                    assert!(apart >= RAID_WAYS_APART, "wave {wave}: two ways {apart:.0} px apart");
                }
            }
            if strength == 300 {
                alone += (bodies.len() == 1) as u32;
                even += (bodies.len() == 2 && bodies[1].share >= 0.33) as u32;
            }
        }
    }
    assert_eq!(&most[1..], &[2, 3, 4], "as many ways as the numbers allow, some wave");
    println!("of 50 waves of 300: {alone} by one way alone, {even} with the smaller body a third and more");
    assert!(alone >= 1 && even >= 5, "the dice: {alone} alone, {even} near even");
}

/// A mix is dealt out to the head: every kind's parts add up to it, by
/// their shares.
#[test]
fn a_mix_is_dealt_out_to_the_head() {
    let mix = RaidMix::of([283, 40, 3, 9, 6, 5, 2]);
    let parts = mix.split(&[0.8, 0.15, 0.05]);
    assert_eq!(parts.len(), 3);
    let sum = |pick: &dyn Fn(&RaidMix) -> u32| parts.iter().map(pick).sum::<u32>();
    assert_eq!((sum(&|p| p.skeletons), sum(&|p| p.armoured), sum(&|p| p.giants), sum(&|p| p.hounds), sum(&|p| p.crows), sum(&|p| p.bloated), sum(&|p| p.necros)), (283, 40, 3, 9, 6, 5, 2));
    // (283 by 0.8, 0.15 and 0.05 is 226.4, 42.45 and 14.15: the one over to the largest remainder.)
    assert_eq!((parts[0].skeletons, parts[1].skeletons, parts[2].skeletons), (226, 43, 14));
    assert_eq!(mix.split(&[1.0]), vec![mix]);
}

/// The bodies of a wave storm on one horn: 300 risen by two ways before a
/// walled town halt each before its own side, wait for one another, and
/// the horn blows for both on the same tick; the first of each body is at
/// the wall within 300 ticks of the other's.
#[test]
fn the_bodies_of_a_wave_storm_on_one_horn() {
    let mut game = town();
    // (A wave the dice share out near evenly.)
    game.raids_sent = (4..200).find(|&w| game.wave_bodies(w, 300).get(1).is_some_and(|b| b.share >= 0.3)).expect("a wave by two ways");
    let mut mix = [0u32; 7];
    mix[0] = 300;
    game.spawn_wave(RaidMix::of(mix), Side::Next).unwrap();
    assert_eq!(game.musters.len(), 2, "two bodies, each arrayed");
    assert_eq!(game.raid_spots.len(), 2);
    assert!(game.musters[0].wave != 0 && game.musters[0].wave == game.musters[1].wave && game.musters[0].part != game.musters[1].part);
    let ids: Vec<Vec<u32>> = game.musters.iter().map(|m| m.slots.iter().map(|s| s.0).collect()).collect();
    // How near the wall's ring the nearest of a body is.
    let ring = |x: f32, y: f32| ((x - C).abs().max((y - C).abs()) - R).abs();
    let nearest = |game: &Game, k: usize| game.skeletons.iter().filter(|s| ids[k].contains(&s.id) && s.kind == DeadKind::Skeleton).map(|s| ring(s.x, s.y)).fold(f32::MAX, f32::min);
    let (mut horn, mut at_wall) = (None, [None, None]);
    for t in 0..12_000u64 {
        game.tick();
        if horn.is_none() && game.musters.iter().any(|m| m.storm.is_some()) {
            let storms: Vec<Option<u64>> = game.musters.iter().map(|m| m.storm).collect();
            assert!(storms.len() == 2 && storms[0] == storms[1], "one horn for both: {storms:?}");
            assert!(game.musters.iter().all(|m| m.halted.is_some()), "both had come to their halt");
            horn = Some(t);
        }
        for k in 0..2 {
            if at_wall[k].is_none() && nearest(&game, k) < 12.0 {
                at_wall[k] = Some(t);
            }
        }
        if at_wall.iter().all(Option::is_some) {
            break;
        }
    }
    let (horn, a, b) = (horn.expect("the horn blew"), at_wall[0].expect("the first body came to the wall"), at_wall[1].expect("the second body came to the wall"));
    println!("the horn at {horn}, the bodies at the wall at {a} and {b}");
    assert!(a > horn && b > horn && a.abs_diff(b) <= 300, "at the wall together: {a} and {b}");
}

/// A small way rests after a wave has come by it (the owner, 2026-11-29):
/// on a map of passes, where a pass is under a fifth of the ways together,
/// a raid that comes by a pass leaves it out of the next two raids at the
/// least and four at the most, and comes by it again after.
#[test]
fn a_small_way_rests_two_to_four_waves() {
    let mut game = Game::start(&Setup { layout: Layout::Passes, ..Setup::plain(2048, 5) });
    game.autonomy = false;
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1024.5, y: 1024.5, dx: 0.0, dy: 1.0 }).unwrap();
    while game.far.is_none() {
        game.tick();
    }
    let sizes = game.world.raid_sizes.clone();
    assert_eq!(sizes.len(), game.world.raid_ways.len());
    let all: f32 = sizes.iter().sum();
    assert!(sizes.iter().any(|&s| s < RAID_SMALL_WAY * all) && sizes.iter().any(|&s| s >= RAID_SMALL_WAY * all), "a wide way and small ones: {sizes:?}");
    // Raid by raid: the small ways it came by, and those resting then.
    let mut used: Vec<(u32, (f32, f32))> = Vec::new();
    for k in 0..40 {
        let bodies = game.next_bodies();
        for b in &bodies {
            let rested = used.iter().filter(|u| u.1 == b.at).map(|u| k - u.0).min();
            if b.small {
                // (The first raids come by their ways in turn, resting or not.)
                assert!(k < RAIDS_SIDES || rested.is_none_or(|n| n > RAID_WAY_RESTS.0), "raid {k}: a small way used again after {rested:?} raids");
                used.push((k, b.at));
            }
        }
        game.clock.tick = game.raid_day(k) as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 - 2;
        for _ in 0..4 {
            game.tick();
        }
        assert_eq!(game.raids_sent, k + 1, "raid {k} came");
        assert_eq!(game.raid_spots, bodies.iter().map(|b| b.at).collect::<Vec<_>>(), "as it was told ahead");
        assert!(game.path_rests.iter().all(|r| r.2 > k && r.2 <= k + 1 + RAID_WAY_RESTS.1), "rests of two to four raids: {:?}", game.path_rests);
        game.skeletons.clear();
    }
    let again = used.iter().filter(|u| used.iter().any(|v| v.1 == u.1 && v.0 < u.0)).count();
    println!("{} raids of 40 came by a small way, {again} of them by one used before", used.len());
    assert!(used.len() >= 4 && again >= 2, "small ways are come by, and again after their rest: {used:?}");
}

/// A valley's side gorge never carries the whole wave (the owner,
/// 2026-11-30: "never the entire army"; dokumentation/valley-ways-plan.md):
/// on two valleys of 4,096 px, for waves 0 to 60 of 100 to 3,000 strong, the mouth's
/// body is the first and the largest, a wave under 200 comes by the mouth
/// alone, a gorge's body is a fifth of the wave at the most - and from 200
/// strong a gorge is taken now and then.
#[test]
fn a_valley_gorge_takes_a_fifth_of_a_wave_at_the_most() {
    for seed in [5, 2] {
        // (The least map the game offers: on one of 2,048 px a gorge may
        // open within RAID_WAYS_APART of the mouth's spot.)
        let mut game = Game::start(&Setup { layout: Layout::Valley, ..Setup::plain(4096, seed) });
        game.autonomy = false;
        let (sx, sy) = game.world.start();
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: sx.floor() + 0.5, y: sy.floor() + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
        while game.far.is_none() {
            game.tick();
        }
        assert!(game.world.raid_gorge.iter().any(|&g| g), "seed {seed}: a gorge: {:?}", game.world.raid_gorge);
        let (mut by_gorge, mut most) = (0, 0.0f32);
        for wave in 0..60 {
            for strength in [100, 199, 300, 700, 2500, 3000] {
                let bodies = game.wave_bodies(wave, strength);
                assert!(!bodies.is_empty() && !bodies[0].gorge, "seed {seed}, wave {wave}, {strength}: the mouth first: {bodies:?}");
                assert!((bodies.iter().map(|b| b.share).sum::<f32>() - 1.0).abs() < 1e-4, "the shares are the whole wave: {bodies:?}");
                if strength < RAID_WAYS_FROM[0] {
                    assert_eq!(bodies.len(), 1, "seed {seed}, wave {wave}: {strength} by the mouth alone: {bodies:?}");
                }
                for b in bodies.iter().filter(|b| b.gorge) {
                    assert!(b.share <= RAID_GORGE_SHARE_MOST + 1e-4, "seed {seed}, wave {wave}, {strength}: a gorge's share {:.3}", b.share);
                    by_gorge += 1;
                    most = most.max(b.share);
                }
            }
        }
        println!("seed {seed}: {by_gorge} gorge bodies, the largest {:.0}% of its wave", most * 100.0);
        assert!(by_gorge > 0, "seed {seed}: no wave came by a gorge");
    }
}
