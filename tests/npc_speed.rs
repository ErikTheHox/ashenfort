//! The villagers' speed: each thing made faster keeps a switch back to the
//! plain way it was done before (`Game::plain`, `PLAIN_*`), and here the
//! same town is run both ways - the game must come out the same, pixel for
//! pixel, and the faster way must be faster. Nothing is made faster without
//! a test here that shows it (the owner, 2026-11-22).
//!
//! The figures, by hand, on a town of about 10,000:
//! `cargo test --release --test npc_speed -- --ignored --nocapture`.

use final_defense::config::*;
use final_defense::headless::ready_town;
use final_defense::sim::building::Kind;
use final_defense::sim::npc::Cargo;
use final_defense::sim::land::farm_land_among;
use final_defense::sim::{Game, PLAIN_FARMS, PLAIN_KINDS, PLAIN_ROOM, PLAIN_STOCK};
use std::time::Instant;

/// Every switch, with its name.
const SWITCHES: [(u32, &str); 4] = [(PLAIN_KINDS, "buildings by kind"), (PLAIN_ROOM, "the stores' room"), (PLAIN_FARMS, "the farms' neighbours"), (PLAIN_STOCK, "the stocktake's room")];

/// A ready-made town of `houses` houses whose people have work, on a
/// generated map, a garrison of each kind in it so the smiths have wants;
/// run to mid-morning of its first day.
fn town(size: usize, houses: u32, plain: u32) -> Game {
    let mut game = Game::new(size, 7);
    game.trader_day = u32::MAX;
    ready_town(&mut game, houses, true).expect("room for the town");
    for kind in [Kind::Archery, Kind::Barracks, Kind::Swordsmen] {
        stand(&mut game, kind);
    }
    game.plain = plain;
    game
}

/// One more building of a kind, standing built on the first free ground
/// found round the hall: its index.
fn stand(game: &mut Game, kind: Kind) -> u16 {
    let hall = game.buildings[game.hall.unwrap() as usize].as_ref().unwrap().pose;
    let spot = (0..1600)
        .map(|k| final_defense::sim::building::Pose { mirror: false, span: 0, kind, x: hall.x - 400.0 + (k % 40) as f32 * 20.0, y: hall.y - 400.0 + (k / 40) as f32 * 20.0, dx: 0.0, dy: 1.0 })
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
    assert!(game.capacity(Cargo::Wood) > 10_000, "a town with stores");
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
    let kinds = [Kind::StorageYard, Kind::Warehouse, Kind::TownHall, Kind::Armory, Kind::TradingPost, Kind::Barracks, Kind::House];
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
/// least twice as fast over a town's stores.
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
    assert!(fast * 2.0 < plain, "at once {fast:.3} ms against {plain:.3} ms good by good");
}

/// The figures on a town of about 10,000 with work, each switch thrown in
/// turn, over an hour of mid-morning with everyone at work: by hand, for
/// the record in `dokumentation/performance-plan.md`.
#[test]
#[ignore]
fn the_figures() {
    let measure = |plain: u32| {
        let mut game = town(4096, 2000, plain);
        // (To mid-morning.)
        for _ in 0..DAY_TICKS * 9 / 24 {
            game.tick();
        }
        let t = Instant::now();
        let hour = DAY_TICKS / 24;
        for _ in 0..hour {
            game.tick();
        }
        (game.checksum(), t.elapsed().as_secs_f64() * 1000.0 / hour as f64)
    };
    let (all, t_all) = measure(0);
    println!("all fast: {t_all:.3} ms a tick");
    for (switch, name) in SWITCHES {
        let (sum, t) = measure(switch);
        println!("{name} the plain way: {t:.3} ms a tick ({:.2}x){}", t / t_all, if sum == all { "" } else { " - ANOTHER GAME" });
    }
    let every = SWITCHES.iter().fold(0, |a, s| a | s.0);
    let (sum, t) = measure(every);
    println!("everything the plain way: {t:.3} ms a tick ({:.2}x){}", t / t_all, if sum == all { "" } else { " - ANOTHER GAME" });
}
