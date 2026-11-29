//! The villagers' speed: each thing made faster keeps a switch back to the
//! plain way it was done before (`Game::plain`, `PLAIN_*`), and here the
//! same town is run both ways - the game must come out the same, pixel for
//! pixel, and the faster way must be faster. Nothing is made faster without
//! a test here that shows it (the owner, 2026-11-22).
//!
//! The figures, by hand, on a town of about 10,000:
//! `cargo test --release --test npc_speed -- --ignored --nocapture`.

use ashenfort::config::*;
use ashenfort::headless::ready_town;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::{Cargo, Npc, State};
use ashenfort::sim::land::farm_land_among;
use ashenfort::world::Mark;
use ashenfort::sim::{Game, PLAIN_CORES, PLAIN_FARMS, PLAIN_KINDS, PLAIN_MADE, PLAIN_ROOM, PLAIN_ROUTE, PLAIN_STEPS, PLAIN_STOCK};
use std::time::Instant;

/// Every switch, with its name.
const SWITCHES: [(u32, &str); 7] = [
    (PLAIN_KINDS, "buildings by kind"),
    (PLAIN_ROOM, "the stores' room"),
    (PLAIN_FARMS, "the farms' neighbours"),
    (PLAIN_STOCK, "the stocktake's room"),
    (PLAIN_ROUTE, "a way's lists"),
    (PLAIN_STEPS, "a step's footsteps"),
    (PLAIN_MADE, "goods where they were made"),
];

/// The switches that play another game: what was made faster by letting
/// the game come out a little otherwise, each with a test of its own.
const OTHER_GAMES: [(u32, &str); 1] = [(PLAIN_CORES, "walkers moved ahead on all cores")];

/// A ready-made town of `houses` houses whose people have work, on a
/// generated map, a garrison of each kind in it so the smiths have wants;
/// run to mid-morning of its first day.
fn town(size: usize, houses: u32, plain: u32) -> Game {
    let mut game = Game::new(size, 7);
    ready_town(&mut game, houses, true).expect("room for the town");
    // (Two garrisons: a bowmen's and a swordsmen's before 2026-11-26.)
    for _ in 0..2 {
        stand(&mut game, Kind::Garrison);
    }
    game.plain = plain;
    game
}

/// One more building of a kind, standing built on the first free ground
/// found round the hall: its index.
fn stand(game: &mut Game, kind: Kind) -> u16 {
    let hall = game.buildings[game.hall.unwrap() as usize].as_ref().unwrap().pose;
    let spot = (0..1600)
        .map(|k| Pose { mirror: false, span: 0, kind, x: hall.x - 400.0 + (k % 40) as f32 * 20.0, y: hall.y - 400.0 + (k / 40) as f32 * 20.0, dx: 0.0, dy: 1.0 })
        .chain((0..6400).map(|k| Pose { mirror: false, span: 0, kind, x: hall.x - 1000.0 + (k % 80) as f32 * 25.0, y: hall.y - 1000.0 + (k / 80) as f32 * 25.0, dx: 0.0, dy: 1.0 }))
        .find(|p| game.check_place(p).is_ok())
        .expect("room for it");
    game.place_built(spot).unwrap()
}

/// The same town run `ticks` ticks: how the game stands after, and the
/// fastest of the ticks' times in turn (ms a tick over each fifty).
fn run(game: &mut Game, ticks: u32) -> (u64, f64) {
    let mut best = f64::MAX;
    for _ in 0..ticks / 50 {
        let t = Instant::now();
        for _ in 0..50 {
            game.tick();
        }
        best = best.min(t.elapsed().as_secs_f64() * 1000.0 / 50.0);
    }
    (game.checksum(), best)
}

/// The fastest of `rounds` timings of `f`, in milliseconds.
fn fastest(rounds: usize, mut f: impl FnMut()) -> f64 {
    (0..rounds)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1000.0
        })
        .fold(f64::MAX, f64::min)
}

/// The plain way and the fast way play the same game: after a morning's
/// work the town stands the same to the pixel, whichever switch is thrown.
#[test]
fn the_plain_way_and_the_fast_way_play_the_same_game() {
    const TICKS: u32 = 1500;
    let (fast, _) = run(&mut town(1024, 60, 0), TICKS);
    for (switch, name) in SWITCHES {
        let (plain, _) = run(&mut town(1024, 60, switch), TICKS);
        assert_eq!(plain, fast, "with {name} the plain way, the game came out another");
    }
}

/// What the smiths and carpenters ask each tick - what do the garrisons
/// want, what should I make - reads the lists of buildings by kind: in a
/// town of some hundreds of buildings, at least five times as fast as
/// looking at every building, with the same answers.
#[test]
fn asking_after_a_kind_of_building_reads_its_list() {
    let mut game = town(2048, 500, 0);
    game.tick();
    let ask = |game: &Game| {
        let mut sum = 0u32;
        for _ in 0..200 {
            for smith in [Kind::Weaponsmith, Kind::Arrowsmith, Kind::Leatherworker] {
                sum += game.arm_wants(smith).iter().map(|w| w.1).sum::<u32>() + game.armament(smith).map_or(0, |c| c as u32 + 1);
            }
            sum += game.carpentry().map_or(0, |c| c as u32 + 1);
        }
        sum
    };
    let answers = |game: &mut Game, plain: u32| {
        game.plain = plain;
        (ask(game), [Kind::Brewery, Kind::House, Kind::Warehouse, Kind::Weaponsmith].map(|k| game.built_of(k).count()))
    };
    assert_eq!(answers(&mut game, 0), answers(&mut game, PLAIN_KINDS), "the same answers either way");
    assert!(game.built_of(Kind::House).count() >= 400 && game.built_of(Kind::Weaponsmith).count() >= 2, "a town with houses and smiths");
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..5 {
        game.plain = PLAIN_KINDS;
        plain = plain.min(fastest(1, || { std::hint::black_box(ask(&game)); }));
        game.plain = 0;
        fast = fast.min(fastest(1, || { std::hint::black_box(ask(&game)); }));
    }
    println!("asking after kinds: plain {plain:.2} ms, by list {fast:.2} ms ({:.1}x)", plain / fast);
    assert!(fast * 5.0 < plain, "by list {fast:.2} ms against {plain:.2} ms the plain way");
}

/// A building finished, or taken down, in the middle of a tick is on its
/// kind's list, or off it, at once.
#[test]
fn the_lists_by_kind_follow_what_is_built_and_taken_down() {
    let mut game = town(1024, 40, 0);
    game.tick();
    let both = |game: &mut Game, kind: Kind| {
        game.plain = 0;
        let mut listed: Vec<u16> = game.built_of(kind).map(|(i, _)| i).collect();
        game.plain = PLAIN_KINDS;
        let scanned: Vec<u16> = game.built_of(kind).map(|(i, _)| i).collect();
        game.plain = 0;
        listed.sort_unstable();
        (listed, scanned)
    };
    let before = game.built_of(Kind::Brewery).count();
    // One more brewery, built at a stroke between two ticks.
    let new = stand(&mut game, Kind::Brewery);
    let (listed, scanned) = both(&mut game, Kind::Brewery);
    assert_eq!(listed, scanned);
    assert_eq!(listed.len(), before + 1, "listed as soon as it stands");
    // Taken down: off the list at once, and for good after a tick.
    game.buildings[new as usize] = None;
    let (listed, scanned) = both(&mut game, Kind::Brewery);
    assert_eq!((listed.len(), scanned.len()), (before, before), "gone at once");
    game.tick();
    for kind in [Kind::Brewery, Kind::House, Kind::Farm, Kind::StorageYard] {
        let (listed, scanned) = both(&mut game, kind);
        assert_eq!(listed, scanned, "{kind:?}");
    }
}

/// What the stores have room for is added up over the stores alone, each
/// kind of store's room looked up in a table: the same figures as adding
/// up every building by the rules, at least five times as fast.
#[test]
fn the_stores_room_is_added_up_over_the_stores() {
    let mut game = town(2048, 500, 0);
    stand(&mut game, Kind::Armory);
    stand(&mut game, Kind::ArrowSupply);
    game.tick();
    // The table against the rules, for every kind standing and every good.
    let kinds: std::collections::BTreeSet<u8> = game.buildings.iter().flatten().map(|b| b.kind() as u8).collect();
    assert!(kinds.len() >= 25, "a town of many kinds: {}", kinds.len());
    for b in game.buildings.iter().flatten() {
        for c in 0..GOODS {
            assert_eq!(b.kind().store_room(c), b.kind().store_room_plain(c), "{:?} {:?}", b.kind(), Cargo::ALL[c]);
        }
    }
    let all = |game: &mut Game, plain: u32| {
        game.plain = plain;
        Cargo::ALL.map(|c| game.capacity(c))
    };
    assert_eq!(all(&mut game, 0), all(&mut game, PLAIN_ROOM), "the same room either way");
    // (9,600 since the hall came with a barn and one yard, not two yards.)
    assert!(game.capacity(Cargo::Wood) > 9_000, "a town with stores: {}", game.capacity(Cargo::Wood));
    let ask = |game: &Game| (0..20).map(|_| Cargo::ALL.iter().map(|&c| game.capacity(c)).sum::<u32>()).sum::<u32>();
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..5 {
        game.plain = PLAIN_ROOM;
        plain = plain.min(fastest(1, || { std::hint::black_box(ask(&game)); }));
        game.plain = 0;
        fast = fast.min(fastest(1, || { std::hint::black_box(ask(&game)); }));
    }
    println!("the stores' room: plain {plain:.2} ms, over the stores {fast:.2} ms ({:.1}x)", plain / fast);
    assert!(fast * 5.0 < plain, "over the stores {fast:.2} ms against {plain:.2} ms the plain way");
    // The table alone against the rules: a store asked after every good.
    let kinds = [Kind::StorageYard, Kind::Warehouse, Kind::TownHall, Kind::Armory, Kind::Logistics, Kind::House];
    let table = fastest(7, || { std::hint::black_box((0..2000).map(|_| kinds.iter().map(|k| (0..GOODS).map(|c| std::hint::black_box(*k).store_room(c)).sum::<u32>()).sum::<u32>()).sum::<u32>()); });
    let rules = fastest(7, || { std::hint::black_box((0..2000).map(|_| kinds.iter().map(|k| (0..GOODS).map(|c| std::hint::black_box(*k).store_room_plain(c)).sum::<u32>()).sum::<u32>()).sum::<u32>()); });
    println!("a store's room: by the rules {rules:.2} ms, from the table {table:.2} ms ({:.1}x)", rules / table);
    assert!(table * 2.0 < rules, "from the table {table:.2} ms against {rules:.2} ms by the rules");
}

/// Each farm's neighbours, looked for among the farms listed once: the
/// same land for every farm as looking through every building for each,
/// at least three times as fast in a town of some hundreds of buildings.
#[test]
fn the_farms_neighbours_are_looked_for_among_the_farms() {
    let game = town(2048, 500, 0);
    let farms = game.all_farms();
    assert!(farms.len() >= 40, "a town with farms: {}", farms.len());
    let plain = |game: &Game| farms.iter().map(|&(i, x, y)| game.farm_land(x, y, Some(i))).collect::<Vec<_>>();
    let listed = |game: &Game| {
        let all = game.all_farms();
        all.iter().map(|&(i, x, y)| farm_land_among(all.iter().filter(|f| f.0 != i).map(|f| (f.1, f.2)), x, y)).collect::<Vec<_>>()
    };
    assert_eq!(plain(&game), listed(&game), "the same land for every farm");
    assert!(plain(&game).iter().any(|l| !l.0.is_empty()), "farms with neighbours");
    let (mut t_plain, mut t_listed) = (f64::MAX, f64::MAX);
    for _ in 0..5 {
        t_plain = t_plain.min(fastest(1, || { std::hint::black_box(plain(&game)); }));
        t_listed = t_listed.min(fastest(1, || { std::hint::black_box(listed(&game)); }));
    }
    println!("the farms' neighbours: plain {t_plain:.3} ms, among the farms {t_listed:.3} ms ({:.1}x)", t_plain / t_listed);
    assert!(t_listed * 3.0 < t_plain, "among the farms {t_listed:.3} ms against {t_plain:.3} ms the plain way");
}

/// A store's room for every good at once, what it holds added up once:
/// the same as asking good by good, for every building of the town, and at
/// least half as fast again over a town's stores. (Twice, till 2026-11-23:
/// with 40 goods the compiler no longer put `room_given` inline by itself;
/// made to, asking good by good got a tenth faster too, and the ratio
/// stands at 1.7 to 2.1.)
#[test]
fn a_stores_room_for_every_good_is_added_up_once() {
    let mut game = town(2048, 500, 0);
    for _ in 0..DAY_TICKS / 3 {
        game.tick();
    }
    let stores: Vec<_> = game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_store()).collect();
    assert!(stores.iter().filter(|b| b.kind().holds().is_some() && b.held() > 0).count() >= 20, "yards and barns with goods in them");
    for b in game.buildings.iter().flatten() {
        assert_eq!(b.rooms(), std::array::from_fn(|c| b.room(c)), "{:?}", b.kind());
    }
    let good_by_good = || stores.iter().map(|b| (0..GOODS).map(|c| b.room(c)).sum::<u32>()).sum::<u32>();
    let at_once = || stores.iter().map(|b| b.rooms().iter().sum::<u32>()).sum::<u32>();
    assert_eq!(good_by_good(), at_once());
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..7 {
        plain = plain.min(fastest(1, || { std::hint::black_box((0..200).map(|_| good_by_good()).sum::<u32>()); }));
        fast = fast.min(fastest(1, || { std::hint::black_box((0..200).map(|_| at_once()).sum::<u32>()); }));
    }
    println!("a store's room for every good: good by good {plain:.3} ms, at once {fast:.3} ms ({:.1}x)", plain / fast);
    assert!(fast * 1.5 < plain, "at once {fast:.3} ms against {plain:.3} ms good by good");
}

/// A good waiting where it was made - at a mine, a kiln, a forester's - is
/// looked for among the workplaces of those kinds, not through every
/// building: the same place found for every good, the nearest source the
/// same for every villager, at least five times as fast.
#[test]
fn a_good_waiting_where_it_was_made_is_looked_for_among_its_makers() {
    let mut game = town(2048, 500, 0);
    for kind in [Kind::Woodcutter, Kind::CharcoalBurner, Kind::Woodcutter] {
        let i = stand(&mut game, kind);
        game.buildings[i as usize].as_mut().unwrap().stored = 5;
    }
    game.tick();
    let ask = |game: &mut Game, plain: u32| {
        game.plain = plain;
        let people: Vec<_> = game.npcs.iter().step_by(7).collect();
        (Cargo::ALL.map(|c| game.producer_with(c)), Cargo::ALL.iter().flat_map(|&c| people.iter().map(move |n| (c, n))).map(|(c, n)| game.nearest_source(n, c)).collect::<Vec<_>>())
    };
    let (listed, scanned) = (ask(&mut game, 0), ask(&mut game, PLAIN_MADE));
    assert!(listed == scanned, "the same places either way");
    assert!(listed.0[Cargo::Wood as usize].is_some() && listed.0[Cargo::Coal as usize].is_some(), "wood and coal waiting where they were made");
    let all = |game: &Game| (0..50).map(|_| Cargo::ALL.iter().filter(|&&c| game.producer_with(c).is_some()).count()).sum::<usize>();
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..7 {
        game.plain = PLAIN_MADE;
        plain = plain.min(fastest(1, || { std::hint::black_box(all(&game)); }));
        game.plain = 0;
        fast = fast.min(fastest(1, || { std::hint::black_box(all(&game)); }));
    }
    println!("a good waiting where it was made: through every building {plain:.2} ms, among its makers {fast:.3} ms ({:.0}x)", plain / fast);
    assert!(fast * 5.0 < plain, "among its makers {fast:.3} ms against {plain:.2} ms through every building");
}

/// Whether a building fits a spot asks only the few buildings that keep
/// ground clear before them - taverns, alehouses, graveyards, picked
/// out once - whether the spot is theirs, not every building for every
/// pixel of the footprint: the same answer for every spot tried across a
/// town, at least ten times as fast.
#[test]
fn a_spot_is_checked_against_the_few_that_keep_ground() {
    let mut game = town(2048, 500, 0);
    stand(&mut game, Kind::Tavern);
    stand(&mut game, Kind::Graveyard);
    let hall = game.buildings[game.hall.unwrap() as usize].as_ref().unwrap().pose;
    let spots: Vec<Pose> = (0..900)
        .map(|k| Pose { mirror: false, span: 0, kind: [Kind::House, Kind::Farm, Kind::Tavern, Kind::Tent][k % 4], x: hall.x - 600.0 + (k % 30) as f32 * 40.0 + 3.0, y: hall.y - 600.0 + (k / 30) as f32 * 40.0 + 5.0, dx: 0.0, dy: 1.0 })
        .collect();
    let check = |plain: bool| spots.iter().map(|p| p.can_place_by(&game.world, &game.buildings, plain)).collect::<Vec<_>>();
    let (few, every) = (check(false), check(true));
    assert!(few == every, "the same answer for every spot");
    let count = |what: &str| few.iter().filter(|r| r.err() == Some(what)).count();
    assert!(few.iter().filter(|r| r.is_ok()).count() > 50 && count("SOMETHING IS IN THE WAY") > 50 && count("THAT GROUND IS KEPT CLEAR") > 0, "spots free, taken and kept clear");
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..3 {
        plain = plain.min(fastest(1, || { std::hint::black_box(check(true)); }));
        fast = fast.min(fastest(1, || { std::hint::black_box(check(false)); }));
    }
    println!("checking {} spots: every building asked {plain:.1} ms, the few {fast:.2} ms ({:.0}x)", spots.len(), plain / fast);
    assert!(fast * 10.0 < plain, "the few {fast:.2} ms against {plain:.1} ms asking every building");
}

/// A way is traced into the thread's own lists, kept from one way to the
/// next, and not into lists made anew for each: the same ways, to the
/// pixel, and faster (a twentieth at the least) over a town's errands - everyone's way
/// to a store of theirs and to the hall.
#[test]
fn a_way_is_traced_into_lists_kept_between_ways() {
    let mut game = town(2048, 500, 0);
    for _ in 0..40 {
        game.tick();
    }
    let hall = game.hall.unwrap();
    let stores: Vec<u16> = game.built_of(Kind::StorageYard).chain(game.built_of(Kind::Warehouse)).map(|(i, _)| i).collect();
    let errands: Vec<((f32, f32), u16)> = game.npcs.iter().flat_map(|n| [((n.x, n.y), stores[n.id as usize % stores.len()]), ((n.x, n.y), hall)]).filter(|e| game.fields[e.1 as usize].is_some()).collect();
    assert!(errands.len() > 2000, "a town's errands: {}", errands.len());
    let plan = |game: &Game, keep: &mut Vec<Vec<(f32, f32)>>| {
        let mut way = Vec::new();
        let mut found = 0;
        for (k, &(from, hub)) in errands.iter().enumerate() {
            let door = game.buildings[hub as usize].as_ref().unwrap().door_px();
            found += game.nav.route(game.fields[hub as usize].as_ref().unwrap(), from, door, k % 3 == 0, k as u32, 1.5, &mut way) as u32;
            if keep.len() < errands.len() {
                keep.push(way.clone());
            }
        }
        found
    };
    let (mut kept, mut anew) = (Vec::new(), Vec::new());
    game.nav.plain = false;
    let found = plan(&game, &mut kept);
    game.nav.plain = true;
    assert_eq!(plan(&game, &mut anew), found);
    assert!(found > 1500 && kept.iter().map(Vec::len).sum::<usize>() > 3 * found as usize, "ways found, of some length: {found}");
    assert!(kept == anew, "the same ways either way");
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    let mut full = vec![Vec::new(); errands.len()];
    // (Many turns, the fastest of each: a small gain, and other tests run alongside.)
    for _ in 0..60 {
        game.nav.plain = true;
        plain = plain.min(fastest(1, || { std::hint::black_box(plan(&game, &mut full)); }));
        game.nav.plain = false;
        fast = fast.min(fastest(1, || { std::hint::black_box(plan(&game, &mut full)); }));
    }
    println!("tracing {} ways: lists made anew {plain:.2} ms, kept {fast:.2} ms ({:.2}x)", errands.len(), plain / fast);
    assert!(fast * 1.05 < plain, "kept {fast:.2} ms against {plain:.2} ms made anew");
}

/// Walkers cross a map off screen - eight ticks to a step - over ground
/// worn to `worn` already: the ground they leave, and the time it took.
fn crossings(plain: u32, worn: u8) -> ((Vec<u8>, u64), f64) {
    let mut game = Game::new(1024, 7);
    game.plain = plain;
    game.world.wear.iter_mut().for_each(|w| *w = worn);
    let mut seed = 12345u32;
    let mut at = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        16.0 + (seed >> 8) as f32 % 992.0
    };
    let mut walkers: Vec<Npc> = (0..1500)
        .map(|i| {
            let mut n = Npc::new(i, at(), at(), 0, 100);
            n.path = vec![(at(), at()), (at(), at())];
            n.lod = 8;
            n
        })
        .collect();
    let t = Instant::now();
    for _ in 0..2500 {
        let mut all = true;
        for n in walkers.iter_mut() {
            all &= game.walk(n, false);
        }
        if all {
            break;
        }
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    assert!(walkers.iter().all(|n| n.next == 2), "everyone across");
    // (The wear, and the whole of the ground: crops trampled, trees worn away.)
    ((game.world.wear.clone(), game.world.checksum()), ms)
}

/// Off screen a step stands for several ticks, and its footsteps all fall
/// on one spot: laid as one, each pixel underfoot visited once, they leave
/// the ground worn the same to the pixel as laid one by one - fresh ground,
/// where each wears by what the ones before left, and a road - and the
/// walking is at least a fifth faster.
#[test]
fn a_steps_footsteps_are_laid_as_one() {
    for (worn, ground) in [(0, "fresh ground"), (70, "ground nearly a road"), (100, "a road")] {
        let (one_by_one, as_one) = (crossings(PLAIN_STEPS, worn).0, crossings(0, worn).0);
        assert!(one_by_one.0.iter().any(|&w| w > worn.max(WEAR_DIRT)), "{ground}: walked on");
        assert!(one_by_one == as_one, "{ground}: worn the same either way");
    }
    // (Turn and turn about, the fastest of each: other tests run alongside.)
    let (mut plain, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..7 {
        plain = plain.min(crossings(PLAIN_STEPS, 100).1);
        fast = fast.min(crossings(0, 100).1);
    }
    println!("walking off screen: footsteps one by one {plain:.1} ms, as one {fast:.1} ms ({:.2}x)", plain / fast);
    assert!(fast * 1.2 < plain, "as one {fast:.1} ms against {plain:.1} ms one by one");
}

/// Walkers cross a map for `ticks` ticks, every one of them stepped every
/// tick: each in turn, or (`ahead`) all moved ahead of their turns on the
/// cores of `threads` threads. The ground they leave and where they got
/// to, and the time it took.
fn commute(ahead: bool, threads: usize, ticks: u64) -> (u64, f64) {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
    let mut game = Game::new(2048, 7);
    game.world.wear.iter_mut().for_each(|w| *w = 100);
    let mut seed = 4321u32;
    let mut at = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        16.0 + (seed >> 8) as f32 % 2016.0
    };
    let mut walkers: Vec<Npc> = (0..8000)
        .map(|i| {
            let mut n = Npc::new(i, at(), at(), 0, 100);
            n.path = vec![(at(), at()), (at(), at()), (at(), at())];
            n.state = State::ToWork;
            n
        })
        .collect();
    let t = Instant::now();
    pool.install(|| {
        for tick in 0..ticks {
            if ahead {
                game.walk_ahead(&mut walkers, tick, false);
            }
            for n in walkers.iter_mut() {
                game.walk(n, false);
            }
        }
    });
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    let place = walkers.iter().fold(0u64, |h, n| (h ^ n.x.to_bits() as u64 ^ ((n.y.to_bits() as u64) << 32)).wrapping_mul(0x0100_0000_01B3));
    (game.world.checksum() ^ place, ms)
}

/// The walkers are moved ahead of everyone's turn on all cores at once,
/// and their footsteps put on the ground on all cores, the map in bands:
/// the same ground and the same places whatever the number of cores - one,
/// two, three, four - in a crowd of walkers and in a town's morning; and on
/// four cores or more, the walking at least a quarter faster than each in
/// turn.
#[test]
fn walkers_are_moved_ahead_on_all_cores() {
    let one = commute(true, 1, 300).0;
    for threads in [2, 3, 4] {
        assert_eq!(commute(true, threads, 300).0, one, "on {threads} threads, another ground than on one");
    }
    assert_ne!(commute(false, 1, 300).0, one, "moved ahead, a walker's pace is of ground not yet trodden this tick: another game than each in turn");
    // The marks alone: many at once, the map in bands, leave the ground as
    // one by one in the same order does - piles at the bands' edges too.
    let marks: Vec<Mark> = (0..6000u32).map(|k| Mark::Steps { x: 20 + (k * 37 % 980) as i32, y: if k % 3 == 0 { 60 + (k % 15) as i32 * 64 + (k % 7) as i32 } else { 20 + (k * 101 % 980) as i32 }, times: 1 + (k % 2) as u8, count: 1 + k % 9 }).collect();
    let (mut banded, mut in_turn) = (Game::new(1024, 7), Game::new(1024, 7));
    banded.world.mark_all(&[marks[..2500].to_vec(), marks[2500..].to_vec()]);
    marks.iter().for_each(|&m| in_turn.world.mark(m));
    assert!(banded.world.wear == in_turn.world.wear && banded.world.checksum() == in_turn.world.checksum(), "the marks in bands, another ground than one by one");
    assert!(banded.world.chunk_worn == in_turn.world.chunk_worn && banded.world.chunk_dirty == in_turn.world.chunk_dirty, "the same chunks marked worn");
    // A town, from before dawn through the morning's walk to work.
    let morning = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| run(&mut town(2048, 500, 0), DAY_TICKS * 9 / 24).0)
    };
    let (alone, four) = (morning(1), morning(4));
    assert_eq!(alone, four, "a town's morning on four threads, another game than on one");
    let cores = std::thread::available_parallelism().map_or(1, |c| c.get());
    let (mut turn, mut fast) = (f64::MAX, f64::MAX);
    for _ in 0..5 {
        turn = turn.min(commute(false, cores, 300).1);
        fast = fast.min(commute(true, cores, 300).1);
    }
    println!("8,000 walking, 300 ticks: each in turn {turn:.0} ms, moved ahead on {cores} cores {fast:.0} ms ({:.2}x)", turn / fast);
    if cores >= 4 {
        assert!(fast * 1.25 < turn, "moved ahead {fast:.0} ms against {turn:.0} ms each in turn");
    }
}

/// The figures on a town of about 10,000 with work, each switch thrown in
/// turn, over a day - the whole of it, and its hour of mid-morning with
/// everyone at work: by hand, for the record in
/// `dokumentation/performance-plan.md`. (AF_ONLY=16,32 measures those
/// switches alone; AF_VIEW=1 as in play, the screen on the town's middle
/// and those off it stepped every few ticks.)
#[test]
#[ignore]
fn the_figures() {
    let view = std::env::var("AF_VIEW").is_ok_and(|v| v != "0");
    let only: Option<Vec<u32>> = std::env::var("AF_ONLY").ok().map(|v| v.split(',').filter_map(|b| b.parse().ok()).collect());
    // (AF_HOUSES=6000 AF_SIZE=8192: a town of 30,000.)
    let env = |name: &str, or: usize| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (size, houses) = (env("AF_SIZE", 4096), env("AF_HOUSES", 2000) as u32);
    let measure = |plain: u32| {
        let mut game = town(size, houses, plain);
        if view {
            let hall = game.buildings[game.hall.unwrap() as usize].as_ref().unwrap().pose;
            game.lod = true;
            game.view = Some(ashenfort::sim::View::of(hall.x, hall.y, 480.0, 270.0, 1));
        }
        let hour = DAY_TICKS / 24;
        let hours: Vec<f64> = (0..24)
            .map(|_| {
                let t = Instant::now();
                for _ in 0..hour {
                    game.tick();
                }
                t.elapsed().as_secs_f64() * 1000.0 / hour as f64
            })
            .collect();
        (game.checksum(), hours.iter().sum::<f64>() / 24.0, hours[9])
    };
    let (all, day_all, morning_all) = measure(0);
    println!("all fast: {day_all:.3} ms a tick over the day, {morning_all:.3} at mid-morning");
    let mut every = 0;
    for (switch, name) in SWITCHES.iter().chain(&OTHER_GAMES) {
        every |= switch;
        if only.as_ref().is_some_and(|o| !o.contains(switch)) {
            continue;
        }
        let (sum, day, morning) = measure(*switch);
        let same = if OTHER_GAMES.iter().any(|o| o.0 == *switch) {
            " - another game, as meant"
        } else if sum == all {
            ""
        } else {
            " - ANOTHER GAME"
        };
        println!("{name} the plain way: {day:.3} ms over the day ({:.2}x), {morning:.3} at mid-morning ({:.2}x){same}", day / day_all, morning / morning_all);
    }
    if only.is_none() {
        let (_, day, morning) = measure(every);
        println!("everything the plain way: {day:.3} ms over the day ({:.2}x), {morning:.3} at mid-morning ({:.2}x)", day / day_all, morning / morning_all);
    }
}
