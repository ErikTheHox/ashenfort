//! Each workplace, set up on its own, does its work (the owner, 2026-11-24:
//! "test each building, try to make sure it behaves as it should"). A town
//! growing by itself never builds some of them - the clay and metal trades
//! want water or seams beyond the villagers' build area, which only the
//! player reaches - so here each stands where the test puts it, as the
//! player may put it: a town hall, homes and settlers, the workplace put
//! first in the work order, what it works on and with in store.
//!
//! Each working hour it is asked why it is not working (`sim::why`). It must
//! be at work some of the time, and in the hours it is at work make no less
//! than half what its card says it makes for them, for the hands it has.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::{recipe, Cargo};
use ashenfort::sim::why::Why;
use ashenfort::sim::{haul, Command, Game};
use ashenfort::world::{World, G_ROCK, G_WATER, ORE_SULPHUR};

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// What a workplace did in its days: what it made; what its card says it
/// makes in the hours it was at work, for the hands it had; and how many
/// working hours of all it was at work.
struct Run {
    made: u32,
    card: f32,
    at_work: u32,
    hours: u32,
}

/// `kind` at work in a town of its own for `days`.
fn at_work(kind: Kind, days: u32) -> Run {
    let mut world = World::blank(512);
    // Its seam under a mine; water beside a clay pit.
    let ore = kind.quarries();
    if let Some(g) = ore {
        for y in 330..430 {
            for x in 330..430 {
                // (A sulphur pit has no ground of its own: it is in the rock.)
                world.ground[y * 512 + x] = if g >= ORE_SULPHUR { G_ROCK } else { g };
            }
        }
    }
    if kind == Kind::ClayPit {
        for y in 200..320 {
            for x in 400..470 {
                world.ground[y * 512 + x] = G_WATER;
            }
        }
    }
    let mut game = Game::with_world(world, 11);
    game.autonomy = false;
    let at = if let Some(g) = ore {
        game.world.nodes = vec![(380.5, 380.5, g)];
        (380.5, 380.5)
    } else {
        (370.0, 256.0)
    };
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [100.0, 130.0, 160.0, 190.0, 320.0, 350.0, 380.0, 410.0] {
        game.place_built(pose(Kind::House, 70.0, y, 1.0, 0.0)).unwrap();
    }
    let i = game.place_built(pose(kind, at.0, at.1, -1.0, 0.0)).unwrap_or_else(|e| panic!("{kind:?} placed: {e:?}"));
    game.buildings[i as usize].as_mut().unwrap().yard_clear = true;
    // (A smithy forges for the hands that work with tools and have none.)
    if kind == Kind::Smithy {
        game.place_built(pose(Kind::Woodcutter, 260.0, 120.0, 0.0, 1.0)).unwrap();
    }
    // (A leatherworker makes armour alone, for a garrison's free places,
    // once there are weapons for them: the owner, 2026-11-30.)
    if kind == Kind::Leatherworker {
        game.place_built(pose(Kind::Garrison, 260.0, 120.0, 0.0, 1.0)).unwrap();
        game.set_stock(Cargo::Swords, ARMOUR_AFTER_WEAPONS);
    }
    // (A second yard, for what it makes: the hall's one is filled by what
    // it works on - two came with the hall till 2026-11-29.)
    game.place_built(pose(Kind::StorageYard, 150.0, 340.0, 1.0, 0.0)).unwrap();
    let _ = game.apply(Command::Prioritise(i, true));
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 3_000);
    // (A mushroom farm grows while the town is short of food - by the
    // player's minimum target here - and the barns have room for it.)
    if kind == Kind::MushroomFarm {
        game.set_stock(Cargo::Food, 300);
        let _ = game.apply(Command::MinTarget(Cargo::Food, 50_000));
    }
    // What it works on, and what it uses besides.
    let b = game.buildings[i as usize].as_ref().unwrap();
    let mut wants: Vec<Cargo> = haul::supplies(b).into_iter().map(|(c, _)| c).collect();
    wants.extend(recipe(kind).filter(|r| r.2 > 0).map(|r| r.0));
    for c in wants {
        game.set_stock(c, 200);
    }
    let hour = DAY_TICKS as u64 / 24;
    let (mut card, mut at_work, mut hours) = (0.0f32, 0, 0);
    for _ in 0..days * DAY_TICKS {
        game.tick();
        if game.clock.tick % hour != 0 || game.at_rest() {
            continue;
        }
        hours += 1;
        if game.why(i) == Some(Why::Working) {
            at_work += 1;
            let b = game.buildings[i as usize].as_ref().unwrap();
            let year = game.expected_year(b, i).unwrap_or(0) as f32;
            card += year * b.workers as f32 / kind.jobs().max(1) as f32;
        }
    }
    let per_day = hours as f32 / days as f32;
    Run { made: game.buildings[i as usize].as_ref().unwrap().made[0], card: card / (YEAR_DAYS as f32 * per_day), at_work, hours }
}

#[test]
fn every_workplace_makes_its_goods() {
    let kinds = [
        Kind::Mine, Kind::CoalMine, Kind::IronMine, Kind::SulphurMine, Kind::CrystalMine, Kind::StoneCircle, Kind::PowderMaker, Kind::BombForge, Kind::CannonMaker, Kind::Mill, Kind::Bakery, Kind::Smelter, Kind::Smithy, Kind::Tannery,
        Kind::Leatherworker, Kind::Spinner, Kind::Weaver, Kind::ClayPit, Kind::TileKiln, Kind::Potter, Kind::MushroomFarm,
    ];
    let mut wrong = Vec::new();
    for kind in kinds.into_iter().filter(|k| k.in_game()) {
        let r = at_work(kind, 3);
        eprintln!("{:<16} made {:>4} card {:>6.0} at work {:>2}/{} hours", kind.name(), r.made, r.card, r.at_work, r.hours);
        if r.at_work == 0 {
            wrong.push(format!("{}: never at work in {} working hours", kind.name(), r.hours));
        } else if (r.made as f32) < 0.5 * r.card {
            wrong.push(format!("{}: made {} in its {} hours at work, its card {:.0}", kind.name(), r.made, r.at_work, r.card));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A cannon maker between casts is filled by its founders with all it keeps
/// - the iron, wood and coal of CANNON_HELD cannons - before they begin the
/// next, with its cart (the owner, 2026-11-30: it began each with what was
/// there, half or less); and once the town has the cannons it keeps, they
/// fetch nothing.
#[test]
fn a_cannon_maker_fills_up_before_it_casts() {
    let setup = |cannons: u32| {
        let mut game = Game::with_world(World::blank(512), 11);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [100.0, 130.0, 160.0, 190.0, 320.0, 350.0, 380.0, 410.0] {
            game.place_built(pose(Kind::House, 70.0, y, 1.0, 0.0)).unwrap();
        }
        let i = game.place_built(pose(Kind::CannonMaker, 370.0, 256.0, -1.0, 0.0)).unwrap();
        game.buildings[i as usize].as_mut().unwrap().yard_clear = true;
        game.place_built(pose(Kind::StorageYard, 150.0, 340.0, 1.0, 0.0)).unwrap();
        let _ = game.apply(Command::Prioritise(i, true));
        game.add_settlers(16);
        game.set_stock(Cargo::Food, 3_000);
        for c in [Cargo::Iron, Cargo::Wood, Cargo::Coal] {
            game.set_stock(c, 200);
        }
        game.set_stock(Cargo::Carts, 4);
        game.set_stock(Cargo::Cannons, cannons);
        (game, i)
    };
    let (mut game, i) = setup(0);
    let mut cart = false;
    while game.buildings[i as usize].as_ref().unwrap().dig == 0.0 {
        assert!(game.clock.tick < DAY_TICKS as u64, "a cast begun the first day");
        game.tick();
        cart |= game.buildings[i as usize].as_ref().unwrap().cart_away;
    }
    let b = game.buildings[i as usize].as_ref().unwrap();
    let have = (b.input as u32, b.goods[Cargo::Wood as usize], b.goods[Cargo::Coal as usize]);
    assert!(have.0 >= CANNON_HELD * CANNON_IRON as u32 && have.1 >= CANNON_HELD * CANNON_WOOD && have.2 >= CANNON_HELD * CANNON_COAL, "full before the cast: {have:?} iron, wood, coal");
    assert!(cart, "fetched with its cart");
    // Cannons enough: nothing fetched.
    let (mut game, i) = setup(CANNON_KEEP);
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    let b = game.buildings[i as usize].as_ref().unwrap();
    assert_eq!((b.input, b.dig), (0, 0.0), "cannons enough: nothing fetched, nothing cast");
}
