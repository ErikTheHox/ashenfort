//! Raiders: heavy cavalry hired at the garrison, each with a sword, a
//! shield, a bow, a sheaf of arrows and a horse from a horse farm; their
//! blow is the charge (the owner, 2026-12-16).

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::{Arm, Order};
use ashenfort::sim::{Command, Game};
use ashenfort::world::{World, G_WATER};

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

fn run(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.tick();
    }
}

/// `n` of `arm`, raised at once armoured and drilled (`instant_garrison`),
/// formed up at (1200, 1024) facing east, on ATTACK; and 200 skeletons
/// from 100 px off, twenty across and ten deep.
fn battle(n: u8, arm: Arm) -> (Game, u32) {
    battle_at(n, arm, 1200.0, false)
}

/// The same with the company at `x` and the dead 100 px east of it; with
/// `water` a lake from 60 px past the dead's first rank on east.
fn battle_at(n: u8, arm: Arm, x: f32, water: bool) -> (Game, u32) {
    let mut world = World::blank(2048);
    if water {
        for y in 0..2048 {
            for wx in (x as usize + 160)..2048 {
                world.ground[y * 2048 + wx] = G_WATER;
            }
        }
    }
    let mut game = Game::with_world(world, 5);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    game.place_built(pose(Kind::TownHall, 1000.5, 1024.5, 0.0, 1.0)).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(pose(Kind::Garrison, 920.5, 1124.5, 0.0, -1.0)).unwrap();
    game.apply(Command::Hire(g, n, arm)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Form(c, (x, 1024.0), (1.0, 0.0), 10)).unwrap();
    run(&mut game, 1_500);
    game.apply(Command::Order(c, Order::Attack)).unwrap();
    for k in 0..200 {
        let (x, y) = (x + 100.0 + (k / 20) as f32 * 6.0, 964.0 + (k % 20) as f32 * 6.0);
        game.skeletons.push(Skeleton::new(10_000 + k, x, y, DeadKind::Skeleton));
    }
    (game, c)
}

/// The charge: twenty raiders shoot as the dead come on, then ride straight
/// through them to open ground beyond, wheel about and ride back through,
/// again and again - and fell far more of them than as many swordsmen do.
#[test]
fn raiders_charge_through_the_dead_and_back() {
    let (mut game, c) = battle(20, Arm::Raider);
    let arrows: u32 = game.soldiers.iter().map(|s| s.arrows as u32).sum();
    assert_eq!(arrows, 20 * RAIDER_ARROWS, "a sheaf each");
    let (mut through, mut back, mut passes) = (false, false, 0);
    for _ in 0..1_200 {
        game.tick();
        let co = game.company(c).unwrap();
        passes = co.pass;
        // (Out beyond the far side of the dead, and back past where they began.)
        through |= co.anchor.0 > 1360.0;
        back |= through && co.anchor.0 < 1250.0;
    }
    let left = game.skeletons.iter().filter(|s| s.hp > 0).count();
    assert!(through && back, "rode through the dead and back through them");
    assert!(passes >= 4, "charged again and again: {passes}");
    assert!(game.soldiers.iter().map(|s| s.arrows as u32).sum::<u32>() < arrows, "shot some arrows");
    let (mut swords, _) = battle(20, Arm::Sword);
    run(&mut swords, 1_200);
    let by_swords = 200 - swords.skeletons.iter().filter(|s| s.hp > 0).count();
    assert!(200 - left > 5 * by_swords, "the charge fells {} of 200, swordsmen {by_swords}", 200 - left);
}

/// Hemmed in - the dead with a lake at their backs, no open ground beyond
/// them to charge to - raiders ride in and fight with the sword (and charge
/// once the dead have come on off the shore).
#[test]
fn hemmed_in_raiders_fight_with_the_sword() {
    let (mut game, c) = battle_at(20, Arm::Raider, 1200.0, true);
    let mut hemmed = false;
    for _ in 0..1_200 {
        game.tick();
        hemmed |= game.company(c).is_some_and(|co| co.hemmed);
    }
    let slain = 200 - game.skeletons.iter().filter(|s| s.hp > 0).count();
    assert!(hemmed, "hemmed in");
    eprintln!("hemmed: {slain} of 200 slain, {} riders stand", game.soldiers.len());
    assert!(slain >= 40, "fought them: {slain} of 200 slain");
}

/// Put on HOLD mid-charge, raiders rein in where they are.
#[test]
fn raiders_put_on_hold_mid_charge_rein_in() {
    let (mut game, c) = battle(20, Arm::Raider);
    for _ in 0..600 {
        game.tick();
        if game.company(c).is_some_and(|co| co.charge.is_some()) {
            break;
        }
    }
    assert!(game.company(c).unwrap().charge.is_some(), "charging");
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    game.tick();
    let at = game.company(c).unwrap().anchor;
    run(&mut game, 60);
    let co = game.company(c).unwrap();
    assert!(co.charge.is_none(), "the charge called off");
    assert!((co.anchor.0 - at.0).hypot(co.anchor.1 - at.1) < 3.0, "reined in: {at:?} to {:?}", co.anchor);
}

/// A raider is hired only with a horse at the garrison: the horse farm's
/// beyond its breeding pair are led there for the company, one each, and
/// the farm breeds for them. A rider whose horse had its hay rides at
/// RIDE_PACE; one without hay goes at a soldier's pace.
#[test]
fn a_raider_needs_a_horse_and_its_hay() {
    let mut game = Game::with_world(World::blank(512), 9);
    game.autonomy = false;
    game.camping = false;
    game.plan = ashenfort::sim::plan::EVEN;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Stable, 420.0, 300.0, -1.0, 0.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Bows] {
        game.put(g, c, 3);
    }
    game.put(g, Cargo::WoodArrows, 3);
    // (A horse beyond the breeding pair; the other two the farm breeds.)
    game.buildings[farm as usize].as_mut().unwrap().horses = STABLE_KEEPS + 1;
    game.apply(Command::Hire(g, 3, Arm::Raider)).unwrap();
    assert_eq!(game.horses_wanted(), 3, "the horse farm breeds for them");
    run(&mut game, DAY_TICKS / 2);
    assert!(game.soldiers.is_empty(), "no horse at the garrison yet: nobody enlists");
    // Each morning those to spare are led from the farm, and a raider
    // enlists for each.
    let mut days = 0;
    while game.soldiers.len() < 3 && days < 4 {
        run(&mut game, DAY_TICKS);
        days += 1;
        let b = game.buildings[farm as usize].as_ref().unwrap();
        assert!(b.horses >= STABLE_KEEPS, "the farm keeps its breeding pair");
    }
    assert_eq!(game.soldiers.len(), 3, "all three mounted within {days} days");
    assert_eq!(game.raider_horses(g), 0, "no more horses wanted for them");
    assert_eq!(game.buildings[g as usize].as_ref().unwrap().horses, 0, "every horse led there ridden");
    assert!(game.soldiers.iter().all(|s| s.arm == Arm::Raider && s.arrows as u32 == RAIDER_ARROWS && s.iron_arrows == 0), "a sheaf of wooden arrows each");
    // Hay in the town: fed, they ride; none, at a walk.
    game.set_stock(Cargo::Hay, 10);
    run(&mut game, DAY_TICKS);
    assert!(game.soldiers.iter().all(|s| s.horse_fed && s.speed() == SOLDIER_SPEED * RIDE_PACE), "fed horses ride");
    // (No hay anywhere for a day: the farm's own too.)
    for _ in 0..DAY_TICKS {
        for b in game.buildings.iter_mut().flatten() {
            b.goods[Cargo::Hay as usize] = 0;
        }
        game.set_stock(Cargo::Hay, 0);
        game.tick();
    }
    assert!(game.soldiers.iter().all(|s| !s.horse_fed && s.speed() == SOLDIER_SPEED), "unfed, at a soldier's pace");
}

/// Horse armour: three times mail's iron, coal and leather and its hours,
/// made for raiders whose horses have none; worn, two more blows to fell
/// the rider; taken up at the garrison; handed in when let go.
#[test]
fn horse_armour_costs_three_mail_and_takes_two_more_blows() {
    let mail = ashenfort::sim::npc::extras(Cargo::Mail);
    let barding = ashenfort::sim::npc::extras(Cargo::HorseArmour);
    assert_eq!(barding.len(), mail.len());
    for (&(c, n), &(m, k)) in barding.iter().zip(mail) {
        assert_eq!((c, n), (m, 3 * k), "three times mail's {}", c.name());
    }
    assert_eq!(HORSE_ARMOUR_TICKS, 3 * MAIL_TICKS);
    let mut game = Game::with_world(World::blank(512), 4);
    game.autonomy = false;
    game.plan = ashenfort::sim::plan::EVEN;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.apply(Command::Hire(g, 1, Arm::Raider)).unwrap();
    let c = game.companies[0].id;
    let s = &mut game.soldiers[0];
    s.barding = false;
    let bare = s.toughness();
    assert!(game.arm_wants(Kind::Weaponsmith).iter().any(|&(c, n)| c == Cargo::HorseArmour && n >= 1), "the weaponsmith is to make one");
    game.apply(Command::Home(c)).unwrap();
    game.put(g, Cargo::HorseArmour, 1);
    run(&mut game, DAY_TICKS / 2);
    assert!(game.soldiers[0].barding, "taken up at the garrison");
    assert_eq!(game.soldiers[0].toughness(), bare + BARDING_WOUNDS);
    game.apply(Command::Disband(c)).unwrap();
    run(&mut game, DAY_TICKS / 4);
    assert!(game.soldiers.is_empty(), "let go");
    assert_eq!(game.buildings[g as usize].as_ref().unwrap().goods[Cargo::HorseArmour as usize], 1, "the horse armour handed in");
    assert_eq!(game.buildings[g as usize].as_ref().unwrap().horses, 1, "the horse kept at the garrison");
}
