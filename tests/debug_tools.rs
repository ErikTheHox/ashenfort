//! The debug tools (the owner, 2026-11-29; the F8 window's COMMANDS and
//! ENEMIES, `sim::debug`): instant build, instant garrison, and a wave
//! spawned by hand.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, RaidMix, Skeleton};
use ashenfort::sim::debug::Side;
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::{Arm, Duty};
use ashenfort::sim::{Command, Game};
use ashenfort::world::World;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// A flat grass world with a town hall standing in its middle, where only
/// what the test places is built, and no kind waits for another.
fn town(size: usize) -> (Game, u16) {
    let mut game = Game::with_world(World::blank(size), 5);
    (game.autonomy, game.locks_off) = (false, true);
    let c = size as f32 / 2.0;
    let hall = game.place_built(pose(Kind::TownHall, c, c, 0.0, 1.0)).unwrap();
    (game, hall)
}

fn run(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.tick();
    }
}

fn built(game: &Game, kind: Kind) -> (usize, usize) {
    let of = |done: bool| game.buildings.iter().flatten().filter(|b| b.kind() == kind && b.built == done).count();
    (of(true), of(false))
}

#[test]
fn instant_build_stands_what_the_player_places_at_once() {
    let (mut game, _) = town(512);
    let (wood, stone) = (game.count(Cargo::Wood), game.count(Cargo::Stone));
    // Switched off, a house the player marks is a site, as ever.
    game.apply(Command::Place(pose(Kind::House, 150.0, 150.0, 0.0, 1.0))).unwrap();
    assert_eq!((built(&game, Kind::House), game.sites.len(), game.debug.used), ((0, 1), 1, false));
    // Switched on, it stands - and the site from before is left to its builders.
    game.debug.instant_build = true;
    game.apply(Command::Place(pose(Kind::House, 200.0, 150.0, 0.0, 1.0))).unwrap();
    assert_eq!((built(&game, Kind::House), game.sites.len()), ((1, 1), 1), "the new house stands, the old site waits");
    assert!(game.debug.used, "the game is marked");
    // A wall, every section of it; a gatehouse cut into it; a moat along it.
    game.apply(Command::PlaceLine(Kind::StoneWall, (120.0, 420.0), None, (400.0, 420.0), false)).unwrap();
    let (up, sites) = built(&game, Kind::StoneWall);
    assert!(up > 0 && sites == 0, "the wall stands: {up} sections, {sites} sites");
    game.apply(Command::CutGate(260.0, 420.0)).unwrap();
    assert_eq!(built(&game, Kind::Gate), (1, 0), "the gatehouse stands");
    let line = game.lines.iter().position(|l| l.is_some()).unwrap() as u16;
    game.apply(Command::Along(Kind::Moat, line)).unwrap();
    let (dug, sites) = built(&game, Kind::Moat);
    assert!(dug > 0 && sites == 0, "the moat is dug: {dug} sections, {sites} sites");
    assert_eq!(game.sites.len(), 1, "nothing of it left a site");
    // For nothing.
    assert_eq!((game.count(Cargo::Wood), game.count(Cargo::Stone)), (wood, stone), "it cost no wood and no stone");
    // What the villagers mark themselves (`Game::place`) they still build.
    game.place(pose(Kind::House, 250.0, 150.0, 0.0, 1.0)).unwrap();
    assert_eq!(built(&game, Kind::House), (1, 2), "the villagers' own site is a site");
    // An upgrade ordered is done.
    let haulers = game.place_built(pose(Kind::Logistics, 400.0, 150.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Upgrade(haulers)).unwrap();
    let b = game.buildings[haulers as usize].as_ref().unwrap();
    assert!(b.upgraded && !b.upgrading && game.upgrades.is_empty(), "the logistics center is upgraded at once");
}

#[test]
fn an_arrow_supply_placed_with_instant_build_is_full_of_arrows_and_bolts() {
    let (mut game, _) = town(512);
    game.debug.instant_build = true;
    game.apply(Command::Place(pose(Kind::ArrowSupply, 150.0, 150.0, 0.0, 1.0))).unwrap();
    let supply = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::ArrowSupply)).unwrap();
    let held = |game: &Game, c: Cargo| game.buildings[supply].as_ref().unwrap().goods[c as usize];
    assert_eq!((held(&game, Cargo::Arrows), held(&game, Cargo::Bolts)), (ARROW_SUPPLY_STORE, INSTANT_BOLTS));
    // In the count, as anything made is.
    assert_eq!((game.count(Cargo::Arrows), game.count(Cargo::Bolts)), (ARROW_SUPPLY_STORE, INSTANT_BOLTS));
    // Without the switch it comes empty.
    let (mut game, _) = town(512);
    game.apply(Command::Place(pose(Kind::ArrowSupply, 150.0, 150.0, 0.0, 1.0))).unwrap();
    assert_eq!((game.count(Cargo::Arrows), game.count(Cargo::Bolts)), (0, 0));
}

#[test]
fn the_bolts_in_an_arrow_supply_are_carried_to_the_ballistas() {
    let (mut game, _) = town(512);
    game.debug.instant_build = true;
    game.apply(Command::Place(pose(Kind::ArrowSupply, 150.0, 256.0, 0.0, 1.0))).unwrap();
    game.apply(Command::Place(pose(Kind::Ballista, 360.0, 256.0, 0.0, 1.0))).unwrap();
    let ballista = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Ballista)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 400);
    let mut got = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        got = game.buildings[ballista].as_ref().unwrap().goods[Cargo::Bolts as usize];
        if got > 0 {
            break;
        }
    }
    assert!(got > 0, "the haulers bring the ballista its bolts within a day");
}

#[test]
fn instant_garrison_raises_a_company_at_once_from_nobody() {
    let (mut game, _) = town(512);
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    // Switched off: a company waits for villagers, and there are none.
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    assert_eq!((game.soldiers.len(), game.debug.used), (0, false));
    // Switched on: twenty swordsmen and ten bowmen stand in it, nobody taken from the town.
    game.debug.instant_garrison = true;
    game.add_settlers(3);
    let people = game.npcs.len();
    game.apply(Command::Hire(g, 20, Arm::Sword)).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Bow)).unwrap();
    assert_eq!((game.soldiers.len(), game.npcs.len()), (30, people), "thirty soldiers on top of the town's people");
    assert!(game.debug.used);
    assert_eq!(game.buildings[g as usize].as_ref().unwrap().residents, 30, "housed in their garrison");
    let (swords, bows): (Vec<_>, Vec<_>) = game.soldiers.iter().partition(|s| s.arm == Arm::Sword);
    assert_eq!((swords.len(), bows.len()), (20, 10));
    assert!(game.soldiers.iter().all(|s| s.armour == 2 && s.trained_up() && !s.recruit && s.kit_due.is_empty()), "in iron, drilled, their kit in hand");
    assert!(bows.iter().all(|s| s.sword && s.arrows as u32 == ARROWS_CARRIED && s.iron_arrows == s.arrows), "the bowmen with a sword and a full quiver of iron-headed arrows");
    let ids: Vec<u32> = game.soldiers.iter().map(|s| s.id).collect();
    assert!(game.npcs.iter().all(|n| !ids.contains(&n.id)), "new people, with ids of their own");
    let (full, short): (Vec<_>, Vec<_>) = game.companies.iter().partition(|c| !c.short());
    assert_eq!((full.len(), short.len()), (2, 1), "the two are full; the one from before still waits");
    // They come out of the garrison's door to where the company meets.
    run(&mut game, 600);
    let out = game.soldiers.iter().filter(|s| s.duty == Duty::Line && s.visible()).count();
    assert_eq!(out, 30, "all thirty out with their companies");
    // The company from before, filled again by hand: at once too.
    let waiting = game.companies.iter().find(|c| c.short()).unwrap().id;
    game.apply(Command::Rehire(waiting)).unwrap();
    assert_eq!(game.soldiers.len(), 40);
    // A tower's crew, set: at once, no more than it holds.
    let t = game.place_built(pose(Kind::Tower, 120.0, 400.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Crew(t, 4)).unwrap();
    assert_eq!(game.soldiers.iter().filter(|s| s.garrison == t).count(), 4);
    game.apply(Command::Crew(t, TOWER_ARCHERS as u8)).unwrap();
    assert_eq!(game.soldiers.iter().filter(|s| s.garrison == t).count(), TOWER_ARCHERS);
    // Let go, they are villagers: people the town did not have before.
    let company = game.companies.iter().find(|c| c.home == g && c.arm == Arm::Bow).unwrap();
    let (company, bowmen) = (company.id, company.members.clone());
    game.apply(Command::Home(company)).unwrap();
    game.apply(Command::Disband(company)).unwrap();
    run(&mut game, 1500);
    assert!(bowmen.iter().all(|id| game.npcs.iter().any(|n| n.id == *id) && !game.soldiers.iter().any(|s| s.id == *id)), "the ten bowmen, let go, live in the town");
}

#[test]
fn a_wave_spawned_by_hand_rises_on_the_side_asked_for() {
    let (mut game, _) = town(1024);
    assert_eq!(game.spawn_wave(RaidMix::of([5, 0, 0, 0, 0, 0, 0]), Side::Next).err().is_some(), game.dead_far.is_none(), "not before the ways in are mapped");
    // (The hall's ways mapped.)
    while game.dead_far.is_none() {
        game.tick();
    }
    assert_eq!(game.spawn_wave(RaidMix::default(), Side::East), Err("A WAVE OF NONE"));
    assert_eq!(game.spawn_wave(RaidMix::of([WAVE_BY_HAND_MOST + 1, 0, 0, 0, 0, 0, 0]), Side::East), Err("TOO MANY AT ONCE"));
    game.skeletons.clear();
    game.musters.clear();
    let (sent, last) = (game.raids_sent, game.last_wave);
    let mix = RaidMix::of([10, 4, 1, 3, 2, 1, 1]);
    assert_eq!(game.spawn_wave(mix, Side::West), Ok(22));
    assert_eq!(game.skeletons.len(), 22);
    let of = |game: &Game, kind: DeadKind| game.skeletons.iter().filter(|s| s.kind == kind).count();
    assert_eq!(
        [DeadKind::Skeleton, DeadKind::Armoured, DeadKind::Giant, DeadKind::Hound, DeadKind::Crow, DeadKind::Bloated, DeadKind::Necromancer].map(|k| of(&game, k)),
        [10, 4, 1, 3, 2, 1, 1],
        "so many of each kind"
    );
    assert!(game.skeletons.iter().all(|s| s.x < 120.0), "all by the west edge");
    assert_eq!(game.musters.len(), 1, "arrayed as a raid");
    assert_eq!(game.musters[0].slots.len(), 17, "all but the hounds and the crows");
    assert_eq!((game.raids_sent, game.last_wave), (sent, last), "the raids' own count and size untouched");
    assert!(game.debug.used && !game.raids, "the game marked; the raids still off");
    // The other sides.
    for (side, at) in [(Side::East, (1.0, 0.0)), (Side::South, (0.0, 1.0)), (Side::North, (0.0, -1.0))] {
        game.skeletons.clear();
        game.spawn_wave(RaidMix::of([6, 0, 0, 0, 0, 0, 0]), side).unwrap();
        let far = |s: &ashenfort::sim::dead::Skeleton| (s.x - 512.0) * at.0 + (s.y - 512.0) * at.1;
        assert!(game.skeletons.iter().all(|s| far(s) > 392.0), "{side:?}: all by that edge");
    }
    // They walk in on the town.
    let was: f32 = game.skeletons.iter().map(|s| (s.x - 512.0).hypot(s.y - 512.0)).sum();
    run(&mut game, 400);
    let now: f32 = game.skeletons.iter().map(|s| (s.x - 512.0).hypot(s.y - 512.0)).sum();
    assert!(now < was - 100.0, "the wave comes on: {was:.0} px from the hall in all, then {now:.0}");
}

#[test]
fn the_default_waves_are_told_as_they_would_come() {
    let (mut game, _) = town(512);
    game.raids = true;
    // The first wave in mid-autumn, as the raids' own.
    assert_eq!(game.wave_as_due(1), game.raid_mix(1, game.raid_day(0)));
    assert!(game.wave_as_due(1).total() > 0);
    // Later waves are no smaller, and bring the kinds that come with them.
    let totals: Vec<u32> = (1..=30).map(|w| game.wave_as_due(w).total()).collect();
    assert!(totals.windows(2).all(|w| w[1] >= w[0]), "the waves grow: {totals:?}");
    assert!(game.wave_as_due(30).counts()[1..].iter().sum::<u32>() > 0, "a late wave is not skeletons alone");
    // Not held to the last raid's size, as the raids' own are.
    game.last_wave = 5000;
    assert!(game.wave_as_due(1).total() < 5000 && game.raid_mix(1, game.raid_day(0)).total() >= 5000);
}

/// A tower's ten bowmen loose a stream, not a volley - never two in a tick,
/// each once in SHOOT_TICKS - and each at one of the dead of their own;
/// with fewer of the dead than bowmen, they share them out (the owner,
/// 2026-11-29).
#[test]
fn a_towers_bowmen_loose_in_a_stream_each_at_their_own() {
    let (mut game, _) = town(1024);
    game.debug.instant_garrison = true;
    let t = game.place_built(pose(Kind::Tower, 300.0, 300.0, 0.0, 1.0)).unwrap();
    game.put(t, Cargo::Arrows, 20);
    game.apply(Command::Crew(t, TOWER_ARCHERS as u8)).unwrap();
    run(&mut game, 200);
    let crew = |g: &Game| g.soldiers.iter().filter(|s| s.garrison == t).map(|s| (s.arrows as i32, (s.look.0.to_bits(), s.look.1.to_bits()))).collect::<Vec<_>>();
    let quivers = |g: &Game| crew(g).iter().map(|c| c.0).sum::<i32>();
    let marks = |g: &Game| crew(g).iter().map(|c| c.1).collect::<std::collections::HashSet<_>>().len();
    assert!(crew(&game).len() == TOWER_ARCHERS && crew(&game).iter().all(|c| c.0 > 0), "ten up, with arrows: {:?}", crew(&game));
    // Twelve of the dead in reach, slow to fall.
    for i in 0..12 {
        let mut d = Skeleton::new(900 + i, 190.0 + i as f32 * 20.0, 420.0, DeadKind::Skeleton);
        d.hp = 200;
        game.skeletons.push(d);
    }
    game.tick();
    assert_eq!(marks(&game), TOWER_ARCHERS, "each bowman at one of the dead of their own");
    let start = quivers(&game);
    let mut before = start;
    for _ in 0..2 * SHOOT_TICKS {
        game.tick();
        let now = quivers(&game);
        assert!(before - now <= 1, "never two arrows in a tick: {}", before - now);
        before = now;
    }
    assert_eq!(start - before, 2 * TOWER_ARCHERS as i32, "each has loosed twice");
    // Three left: shared out.
    game.skeletons.truncate(3);
    game.tick();
    assert_eq!(marks(&game), 3, "with three of the dead, all three are shot at");
}

/// The bowmen of a company posted by a tower with no crew, up on it, shoot
/// as its own crew does: a stream, each at one of the dead of their own
/// (the owner, 2026-11-29).
#[test]
fn a_posted_companys_bowmen_on_a_tower_loose_in_a_stream_each_at_their_own() {
    let (mut game, _) = town(1024);
    game.debug.instant_garrison = true;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    let g = game.place_built(pose(Kind::Garrison, 420.0, 512.0, 1.0, 0.0)).unwrap();
    let t = game.place_built(pose(Kind::Tower, 300.0, 300.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Rally(g, Some((300.0, 330.0)))).unwrap();
    game.apply(Command::Hire(g, TOWER_ARCHERS as u8, Arm::Bow)).unwrap();
    // (Told to hold: on guard, the company goes out to meet the dead.)
    let company = game.companies.iter().find(|c| c.home == g).unwrap().id;
    game.apply(Command::Order(company, ashenfort::sim::war::Order::Hold)).unwrap();
    run(&mut game, DAY_TICKS / 4);
    let tower = game.buildings[t as usize].as_ref().unwrap().pose;
    let up = |g: &Game| g.soldiers.iter().filter(|s| tower.contains(s.x, s.y, 0.0)).map(|s| (s.arrows as i32, (s.look.0.to_bits(), s.look.1.to_bits()))).collect::<Vec<_>>();
    let quivers = |g: &Game| g.soldiers.iter().map(|s| s.arrows as i32).sum::<i32>();
    let marks = |g: &Game| up(g).iter().map(|c| c.1).collect::<std::collections::HashSet<_>>().len();
    assert!(up(&game).len() == TOWER_ARCHERS && up(&game).iter().all(|c| c.0 > 0), "ten up, with arrows: {:?}", up(&game));
    for i in 0..12 {
        let mut d = Skeleton::new(900 + i, 190.0 + i as f32 * 20.0, 180.0, DeadKind::Skeleton);
        d.hp = 200;
        game.skeletons.push(d);
    }
    game.tick();
    assert_eq!(marks(&game), TOWER_ARCHERS, "each bowman at one of the dead of their own");
    let start = quivers(&game);
    let mut before = start;
    for _ in 0..2 * SHOOT_TICKS {
        game.tick();
        let now = quivers(&game);
        assert!(before - now <= 1, "never two arrows in a tick: {}", before - now);
        before = now;
    }
    assert_eq!(start - before, 2 * TOWER_ARCHERS as i32, "each has loosed twice");
}

/// The debug tools opened (F8, the owner, 2026-11-30: "if i press f8 after
/// loading all towers should have full storage of amo"): every built tower's
/// store of what it shoots is full at once - a bow tower's arrows (a few
/// wooden ones in it already, topped up with iron), a ballista's bolts, a
/// cannon tower's fire shells - the town's count up by as much, the game
/// marked; opened again, nothing more is wanted. A site is left alone.
#[test]
fn opening_the_debug_tools_fills_every_towers_ammunition() {
    let (mut game, _) = town(512);
    let tower = game.place_built(pose(Kind::Tower, 150.0, 150.0, 0.0, 1.0)).unwrap();
    let ballista = game.place_built(pose(Kind::Ballista, 350.0, 150.0, 0.0, 1.0)).unwrap();
    let cannon = game.place_built(pose(Kind::CannonTower, 150.0, 350.0, 0.0, 1.0)).unwrap();
    let mage = game.place_built(pose(Kind::MageTower, 250.0, 420.0, 0.0, 1.0)).unwrap();
    let mortar = game.place_built(pose(Kind::ThunderMortar, 450.0, 250.0, 0.0, 1.0)).unwrap();
    let site = game.place(pose(Kind::CannonTower, 380.0, 380.0, 0.0, 1.0)).unwrap();
    game.put(tower, Cargo::WoodArrows, 3);
    let counts = |g: &Game| [Cargo::Arrows, Cargo::WoodArrows, Cargo::Bolts, Cargo::FireShells, Cargo::RuneStones, Cargo::ThunderShells].map(|c| g.count(c));
    let before = counts(&game);
    let put = game.fill_tower_ammo();
    let b = |i: u16| game.buildings[i as usize].as_ref().unwrap();
    assert_eq!(b(tower).goods[Cargo::Arrows as usize] + 3, TOWER_ARROWS, "the tower's quiver full, its wooden arrows kept");
    assert_eq!(b(ballista).goods[Cargo::Bolts as usize], BALLISTA_BOLTS);
    assert_eq!(b(cannon).goods[Cargo::FireShells as usize], CANNON_SHELLS);
    assert_eq!(b(mage).goods[Cargo::RuneStones as usize], MAGE_STONES);
    assert_eq!(b(mortar).goods[Cargo::ThunderShells as usize], MORTAR_SHELLS);
    assert_eq!(b(site).goods[Cargo::FireShells as usize], 0, "a site gets none");
    assert_eq!(put, TOWER_ARROWS - 3 + BALLISTA_BOLTS + CANNON_SHELLS + MAGE_STONES + MORTAR_SHELLS);
    let after = counts(&game);
    assert_eq!(after.iter().sum::<u32>() - before.iter().sum::<u32>(), put, "in the count");
    assert!(game.debug.used, "the game is marked");
    assert_eq!(game.fill_tower_ammo(), 0, "full already: nothing more");
}

#[test]
fn rebuild_all_puts_right_all_the_dead_broke_and_stands_every_site() {
    let (mut game, _) = town(512);
    let house = |game: &mut Game, x: f32| game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    let (damaged, burning, fallen) = (house(&mut game, 110.0), house(&mut game, 210.0), house(&mut game, 310.0));
    game.batter(damaged, 0.4);
    game.buildings[burning as usize].as_mut().unwrap().burning = 1;
    game.batter(fallen, 1.0);
    assert!(game.buildings[fallen as usize].is_none() && game.rebuilds.len() == 1 && game.ruins.len() == 1, "the third house fell to a ruin");
    // A wall's section knocked down: a breach; and a site the villagers marked.
    game.debug.instant_build = true;
    game.apply(Command::PlaceLine(Kind::StoneWall, (120.0, 420.0), None, (400.0, 420.0), false)).unwrap();
    game.debug.instant_build = false;
    let section = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::StoneWall)).unwrap() as u16;
    game.batter(section, 1.0);
    game.place(pose(Kind::House, 120.0, 320.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.sites.len(), 2, "the breach and the house are sites");
    let (wood, stone) = (game.count(Cargo::Wood), game.count(Cargo::Stone));

    let done = game.rebuild_all();
    assert!(done >= 5, "{done} put right");
    assert!(game.sites.is_empty() && game.rebuilds.is_empty() && game.ruins.is_empty(), "no site, nothing to rebuild, no ruin left");
    for b in game.buildings.iter().flatten() {
        assert!(b.built && b.burning == 0 && b.progress == b.pose.build_work(), "{:?} whole", b.kind());
    }
    assert_eq!(built(&game, Kind::House), (4, 0), "the three houses and the villagers' site stand");
    assert_eq!((game.count(Cargo::Wood), game.count(Cargo::Stone)), (wood, stone), "for nothing");
    assert!(game.debug.used, "the game is marked");
}
