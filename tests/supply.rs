//! Supply carts (the owner, 2026-12-16): a hauler drives a horse cart of
//! arrows out to a company of bowmen in the field (`sim::supply`).

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::npc::{Cargo, State};
use ashenfort::sim::war::{Arm, Order};
use ashenfort::sim::{Command, Game};
use ashenfort::world::World;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x: x + 0.5, y: y + 0.5, dx, dy }
}

/// A town with a hauler's (two horses, fed, and horse carts), an arrow
/// supply full (30 sheaves, all it has room for), and ten bowmen formed up
/// 400 px east of it on hold, far out of their run to any store, each with
/// 20 arrows of 60 - two sheaves short.
/// Returns the game, the company and the arrow supply.
fn field_company(seed: u64) -> (Game, u32, u16) {
    let mut game = Game::with_world(World::blank(2048), seed);
    (game.autonomy, game.locks_off, game.camping, game.raids) = (false, true, false, false);
    game.place_built(pose(Kind::TownHall, 1000.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [900.0, 930.0, 1120.0, 1150.0] {
        game.place_built(pose(Kind::House, 900.0, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 1000.0, 1160.0, 0.0, -1.0)).unwrap();
    let supply = game.place_built(pose(Kind::ArrowSupply, 1080.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Hay, 80);
    game.put(center, Cargo::HorseCarts, 2);
    game.buildings[center as usize].as_mut().unwrap().horses = 2;
    game.debug.instant_garrison = true;
    let g = game.place_built(pose(Kind::Garrison, 960.0, 960.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Bow)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    game.apply(Command::Form(c, (1480.0, 1024.0), (1.0, 0.0), 5)).unwrap();
    // (The horses are fed the next morning; the company is out by then.)
    for _ in 0..DAY_TICKS {
        game.tick();
    }
    game.put(supply, Cargo::Arrows, 40);
    for s in game.soldiers.iter_mut().filter(|s| s.company == c) {
        (s.arrows, s.iron_arrows) = (20, 20);
    }
    (game, c, supply)
}

/// Every arrow the town has: in the stores and carts (by the sheaf) and in
/// the quivers.
/// Arrows loosed this tick: what the quivers lost since `was`.
fn loosed(game: &Game, was: &mut Vec<(u32, u8)>) -> u32 {
    let shot = game.soldiers.iter().filter_map(|s| was.iter().find(|w| w.0 == s.id).map(|w| w.1.saturating_sub(s.arrows) as u32)).sum();
    *was = game.soldiers.iter().map(|s| (s.id, s.arrows)).collect();
    shot
}

fn arrows(game: &Game) -> u32 {
    (game.count(Cargo::Arrows) + game.count(Cargo::WoodArrows)) * ARROW_SHEAF + game.soldiers.iter().map(|s| s.arrows as u32).sum::<u32>()
}

fn quivers(game: &Game, c: u32) -> u32 {
    game.soldiers.iter().filter(|s| s.company == c).map(|s| s.arrows as u32).sum()
}

/// The way it goes: a hauler takes a horse cart of arrows out to the
/// company, loaded with what fills their quivers (20 sheaves of the 30),
/// waits behind its line while the bowmen fill them, and goes back - one
/// cart at a time, no arrow lost.
#[test]
fn a_cart_takes_arrows_out_to_bowmen_in_the_field() {
    let (mut game, c, supply) = field_company(41);
    let (before, quivered) = (arrows(&game), quivers(&game, c));
    assert!(game.company(c).unwrap().out, "the company is out");
    let (mut sent, mut parked, mut most) = (false, false, 0);
    for _ in 0..DAY_TICKS {
        game.tick();
        most = most.max(game.supply_cart_of(c).map_or(0, |n| n.carry));
        let out = game.npcs.iter().filter(|n| n.state == State::Supply).count();
        assert!(out <= 1, "one cart to a company: {out}");
        if let Some(n) = game.supply_cart_of(c) {
            sent = true;
            parked |= n.supply.is_some_and(|s| s.leg == ashenfort::sim::supply::Leg::Parked);
            assert!(n.cart == 2 || n.carry == 0, "a horse cart");
        }
        if sent && game.supply_cart_of(c).is_none() && game.npcs.iter().all(|n| !Cargo::QUIVER.contains(&n.cargo) || n.carry == 0) {
            break;
        }
    }
    let now = quivers(&game, c);
    println!("quivers {quivered} -> {now}, arrows {before} -> {}, supply holds {}", arrows(&game), game.buildings[supply as usize].as_ref().unwrap().goods[Cargo::Arrows as usize]);
    assert!(sent && parked, "a cart went out and stood by the company");
    assert_eq!(now, 10 * ARROWS_CARRIED, "the quivers filled: {quivered} -> {now}");
    assert!(game.supply_cart_of(c).is_none(), "and the cart came back");
    assert_eq!(most, 20, "loaded with what the quivers want, not all 30");
    assert_eq!(arrows(&game), before, "no arrow lost");
}

/// No cart goes with one of the dead within two bow ranges of where it
/// would stand.
#[test]
fn no_cart_goes_with_the_dead_near() {
    let (mut game, c, _) = field_company(42);
    let stop_x = game.company(c).unwrap().anchor.0 - SUPPLY_BEHIND;
    game.skeletons.push(Skeleton::new(50_000, stop_x, 1024.0 - 160.0, DeadKind::Skeleton));
    for _ in 0..600 {
        for d in game.skeletons.iter_mut() {
            (d.x, d.y, d.hp, d.wait) = (stop_x, 1024.0 - 160.0, 40, u16::MAX);
        }
        game.tick();
        assert!(game.supply_cart_of(c).is_none(), "no cart with the dead by its spot");
    }
}

/// The company called in while its cart is out: the cart turns back and
/// the arrows on it go into a store.
#[test]
fn a_cart_turns_back_when_its_company_goes_in() {
    let (mut game, c, _) = field_company(43);
    let before = arrows(&game);
    let mut loaded = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        if game.supply_cart_of(c).is_some_and(|n| n.carry > 0) {
            loaded = true;
            break;
        }
    }
    assert!(loaded, "a cart set out loaded");
    game.apply(Command::Home(c)).unwrap();
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    assert!(game.supply_cart_of(c).is_none(), "the run over");
    let carried: u32 = game.npcs.iter().filter(|n| Cargo::QUIVER.contains(&n.cargo)).map(|n| n.carry as u32).sum();
    assert_eq!(carried, 0, "the arrows carried back in");
    let after = arrows(&game);
    assert_eq!(after, before, "none lost");
}

/// A hauler's supply run is saved and loaded with the game.
#[test]
fn a_supply_run_is_saved_and_loaded() {
    use ashenfort::sim::supply::{Leg, Supply};
    let mut session = ashenfort::ui::Session::new(256, 3);
    session.game.npcs.push(ashenfort::sim::npc::Npc::new(9_999, 100.0, 100.0, -100, 1_000));
    let run = Supply { company: 7, stop: (120.0, 130.0), store: 2, since: 99, leg: Leg::Parked };
    let n = session.game.npcs.last_mut().unwrap();
    (n.state, n.supply) = (State::Supply, Some(run));
    let id = n.id;
    let loaded = ashenfort::save::decode(&ashenfort::save::encode(&session)).expect("loads").game;
    let n = loaded.npcs.iter().find(|n| n.id == id).unwrap();
    assert_eq!((n.state, n.supply), (State::Supply, Some(run)), "the run as it was");
}

/// One of the dead come within a bow's range of a cart standing by its
/// company: it turns back, and its arrows go into a store - and so they do
/// with it come near enough that the hauler runs (FEAR_RADIUS) and hides
/// with them first.
#[test]
fn a_cart_turns_back_from_the_dead() {
    for (seed, off) in [(45, (-60.0, -30.0)), (47, (-30.0, -10.0))] {
        let (mut game, c, _) = field_company(seed);
        let before = arrows(&game);
        let mut at = None;
        for _ in 0..DAY_TICKS {
            game.tick();
            if let Some(n) = game.supply_cart_of(c).filter(|n| n.supply.is_some_and(|s| s.leg == ashenfort::sim::supply::Leg::Parked)) {
                at = Some((n.x, n.y));
                break;
            }
        }
        let (x, y) = at.expect("a cart stood by the company");
        // (Behind the cart, away from the company's bows.)
        let (dx, dy) = (x + off.0, y + off.1);
        game.skeletons.push(Skeleton::new(50_000, dx, dy, DeadKind::Skeleton));
        let (mut gone, mut fled, mut shot) = (false, false, 0);
        let mut was = Vec::new();
        loosed(&game, &mut was);
        for _ in 0..200 {
            for d in game.skeletons.iter_mut() {
                (d.x, d.y, d.hp, d.wait) = (dx, dy, 40, u16::MAX);
            }
            game.tick();
            shot += loosed(&game, &mut was);
            fled |= game.npcs.iter().any(|n| n.state == State::Flee && Cargo::QUIVER.contains(&n.cargo) && n.carry > 0);
            if game.supply_cart_of(c).is_none() {
                gone = true;
                break;
            }
        }
        assert!(gone, "the cart turned back ({off:?})");
        game.skeletons.clear();
        for _ in 0..DAY_TICKS / 2 {
            game.tick();
        }
        let carried: u32 = game.npcs.iter().filter(|n| Cargo::QUIVER.contains(&n.cargo)).map(|n| n.carry as u32).sum();
        println!("{off:?}: fled {fled}, carried {carried}, {shot} shot, arrows {before} -> {}", arrows(&game));
        assert_eq!(carried, 0, "the arrows carried in ({off:?})");
        // (The dead gone, the bowmen may walk to their garrison for its
        // arrows, a quiver taking whole sheaves: the odd ones are lost.)
        let after = arrows(&game) + shot;
        assert!(after <= before && after + 10 * ARROW_SHEAF >= before, "none lost but those shot and a quiver's odd ones: {before} -> {after} ({off:?})");
    }
}

/// One of the dead standing off to the side of the road out, too far from
/// the spot to keep a cart from being sent and too near the road for it
/// to go: a hauler loads, turns back and unloads - and is not sent again
/// and again all day (`SUPPLY_REST`).
#[test]
fn a_cart_turned_back_is_not_sent_again_at_once() {
    let (mut game, c, supply) = field_company(46);
    let door = game.buildings[supply as usize].as_ref().unwrap().door_px();
    let stop = (game.company(c).unwrap().anchor.0 - SUPPLY_BEHIND, game.company(c).unwrap().anchor.1);
    let (x, y) = ((door.0 + stop.0) / 2.0, (door.1 + stop.1) / 2.0 - 40.0);
    game.skeletons.push(Skeleton::new(50_000, x, y, DeadKind::Skeleton));
    let (mut loads, mut had) = (0, false);
    for _ in 0..DAY_TICKS {
        for d in game.skeletons.iter_mut() {
            (d.x, d.y, d.hp, d.wait) = (x, y, 40, u16::MAX);
        }
        game.tick();
        let has = game.npcs.iter().any(|n| n.state == State::Supply && n.carry > 0);
        loads += (has && !had) as u32;
        had = has;
    }
    println!("{loads} loads, quivers {}", quivers(&game, c));
    assert!(loads <= 5, "loaded {loads} times in a day (30 before SUPPLY_REST)");
}
