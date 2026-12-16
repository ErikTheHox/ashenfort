//! Lairs of the dead (`sim/lair.rs`): where they lie on generated maps, and
//! how one sleeps, wakes, goes home and is cleared.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, RaidMix};
use ashenfort::sim::lair::Lair;
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::Arm;
use ashenfort::sim::{Command, Game, Setup};
use ashenfort::world::*;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// On every layout and the two smaller sizes: the home hills' sulphur and
/// crystal guarded, their stone, coal and iron free (the iron since
/// 2026-12-05: in the safe circle); the rest off the roads and
/// away from the start, the ore's guards and the camps in the band along the
/// edge, small groups of skeletons anywhere; and no war for any of them.
#[test]
fn lairs_lie_out_by_the_edge_and_off_the_roads() {
    for (size, share) in [(MAP_SIZES[0], 0.25), (MAP_SIZES[1], 0.28)] {
        for (k, layout) in LAYOUTS.into_iter().enumerate() {
            let game = Game::start(&Setup { layout, size, seed: 1 + k as u64, wave_later: 0 });
            let (w, n, start) = (&game.world, size as f32, game.world.start());
            let (home, out): (Vec<_>, Vec<_>) = game.lairs.iter().partition(|l| w.home.iter().any(|h| (h.0, h.1) == l.at));
            for &(x, y, ore) in &w.home {
                let guard = home.iter().find(|l| l.at == (x, y)).map(|l| (l.asleep.len() as u32, l.asleep.iter().filter(|s| s.kind == DeadKind::Giant).count()));
                let want = match ore {
                    ORE_SULPHUR => Some((22, 2)),
                    ORE_CRYSTAL => Some((23, 3)),
                    _ => None,
                };
                assert_eq!((guard, game.held_by_lair(x, y)), (want, want.is_some()), "{} {size}: the guard of home ore {ore}", layout.name());
            }
            let small = |l: &&Lair| l.asleep.len() <= 15 && l.asleep.iter().all(|s| s.kind == DeadKind::Skeleton) && !w.nodes.iter().any(|k| (k.0, k.1) == l.at);
            let scattered = out.iter().filter(|l| small(l)).count();
            assert!(scattered >= 12, "{} {size}: {scattered} small groups", layout.name());
            assert!(out.iter().filter(|l| small(l)).all(|l| w.nodes.iter().all(|k| (k.0 - l.at.0).hypot(k.1 - l.at.1) >= LAIR_APART)), "{} {size}: no ore held by one", layout.name());
            for l in &out {
                let (x, y) = l.at;
                assert!(small(l) || x.min(y).min(n - x).min(n - y) <= share * n + 1.0, "{} {size}: in the band: {:?}", layout.name(), l.at);
                assert!((x - start.0).hypot(y - start.1) >= LAIR_START, "{} {size}: away from the start: {:?}", layout.name(), l.at);
                let r = LAIR_ROAD as i32 - 8;
                let road = (-r..=r).step_by(4).flat_map(|j| (-r..=r).step_by(4).map(move |i| (i, j))).filter(|(i, j)| i * i + j * j <= r * r).any(|(i, j)| {
                    let (px, py) = (x as i32 + i, y as i32 + j);
                    w.inside(px, py) && is_road(w.ground[w.idx(px as usize, py as usize)], w.wear[w.idx(px as usize, py as usize)])
                });
                assert!(!road, "{} {size}: off the roads: {:?}", layout.name(), l.at);
            }
            // (The summoner camps, danger-plan.md: their number by the map's
            // size, each its three necromancers and known from the start.)
            let summoners: Vec<_> = game.lairs.iter().filter(|l| l.summoner).collect();
            assert_eq!(summoners.len(), ((n / 1024.0) * (n / 1024.0) / SUMMONER_AREA).round().max(1.0) as usize, "{} {size}: summoner camps", layout.name());
            assert!(summoners.iter().all(|l| l.found && l.asleep.iter().filter(|s| s.kind == DeadKind::Necromancer).count() == SUMMONERS as usize), "{} {size}: found, three necromancers", layout.name());
            let dead: usize = game.lairs.iter().map(|l| l.asleep.len()).sum();
            let camps = game.lairs.iter().filter(|l| l.asleep.iter().any(|s| s.kind == DeadKind::Necromancer)).count();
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
    let g = game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [930.0, 960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 4_000);
    for c in [Cargo::WoodSpears, Cargo::WoodShields] {
        game.set_stock(c, 40);
    }
    // (None out wandering: these are of a lair's own ways.)
    game.debug.still_lairs = true;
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
    let (mut game, id) = town(10, RaidMix { skeletons: 8, ..Default::default() });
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

/// A lair with none left at home is cleared, whoever of it still wanders
/// (the owner, 2026-12-06: an iron seam stayed held, nothing on it, by the
/// lair's one wanderer 380 px off): the stack left, the ground let go, the
/// wanderers a free band from then on - which holds no ground. And a lair
/// never sends its last one out, to be cleared with no fight.
#[test]
fn a_lair_with_none_at_home_is_cleared() {
    let (mut game, _) = town(1, RaidMix { skeletons: 8, ..Default::default() });
    game.debug.still_lairs = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        if !game.lairs[0].out.is_empty() {
            break;
        }
    }
    let out = game.lairs[0].out.clone();
    assert!(!out.is_empty() && !game.lairs[0].asleep.is_empty(), "some out wandering, some at home");
    let house = pose(Kind::House, 1200.0, 1060.0, 0.0, 1.0);
    assert_eq!(game.check_place(&house), Err("THE DEAD HOLD THIS GROUND"));
    // Those at home fall.
    game.lairs[0].asleep.clear();
    for _ in 0..100 {
        game.tick();
    }
    assert!(game.check_place(&house) != Err("THE DEAD HOLD THIS GROUND"), "the ground let go");
    assert!(game.buildings.iter().flatten().any(|b| b.kind() == Kind::Stack && b.goods[Cargo::Wood as usize] > 0), "a stack left");
    let band = game.lairs.first().expect("the wanderers, a band");
    assert!(band.band && band.loot == [0; 3] && band.awake == out && out.iter().all(|id| game.skeletons.iter().any(|s| s.id == *id)), "still out, a free band");
    // One alone stays at home, by day and by night.
    let (mut game, _) = town(1, RaidMix { skeletons: 1, ..Default::default() });
    game.debug.still_lairs = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        assert!(game.lairs.len() == 1 && game.lairs[0].asleep.len() == 1 && game.skeletons.is_empty(), "at home, asleep");
    }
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
    game.lay_lair((1150.0, 1024.0), RaidMix { skeletons: 8, ..Default::default() });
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

/// Hunters and foragers with a lair in their woods work the rest of them: out
/// and back they keep LAIR_SHY off it - one whose hut stands nearer, as far
/// off as the hut.
#[test]
fn hunters_and_foragers_keep_off_a_lair() {
    let mut world = World::blank(1024);
    for y in (200..820).step_by(6) {
        for x in (380..1000).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 200.0, 512.0, 1.0, 0.0)).unwrap();
    for y in [400.0, 430.0, 600.0, 630.0] {
        game.place_built(pose(Kind::House, 120.0, y, 1.0, 0.0)).unwrap();
    }
    let at = (560.0, 512.0);
    let huts = [(Kind::Hunter, 350.0, 480.0), (Kind::Forager, 350.0, 544.0), (Kind::Forager, 470.0, 512.0)].map(|(kind, x, y)| game.place_built(pose(kind, x, y, -1.0, 0.0)).unwrap());
    // (No wood of the trees felled for the huts: nobody fetches it from the
    // one nearer the lair.)
    for b in game.buildings.iter_mut().flatten() {
        b.felled = 0;
    }
    game.add_settlers(24);
    game.debug.still_lairs = true;
    game.lay_lair(at, RaidMix { skeletons: 20, giants: 2, ..Default::default() });
    let mut nearest = [f32::MAX; 3];
    for t in 0..5 * DAY_TICKS {
        if t % DAY_TICKS == 0 {
            // (Hungry for what they bring, so they keep at it.)
            for c in [Cargo::Meat, Cargo::Bread, Cargo::Fish] {
                game.set_stock(c, 0);
            }
            game.set_stock(Cargo::Food, 40);
        }
        game.tick();
        for n in game.npcs.iter().filter(|n| n.visible()) {
            if let Some(k) = huts.iter().position(|&h| h == n.job) {
                nearest[k] = nearest[k].min((n.x - at.0).hypot(n.y - at.1));
            }
        }
    }
    let made = huts.map(|h| game.buildings[h as usize].as_ref().unwrap().made[0]);
    println!("nearest {nearest:?}, made {made:?}");
    assert!(nearest[0] > LAIR_SHY - 10.0 && nearest[1] > LAIR_SHY - 10.0 && nearest[2] > 60.0, "kept off: {nearest:?}");
    assert!(made.iter().all(|&m| m > 20), "and still brought food in: {made:?}");
}

/// Noise (danger-plan.md, the owner, 2026-12-07): woodcutters felling
/// within NOISE_REACH of a lair wake it within a day - riled at their hut,
/// it sets it alight - while a lair beyond their noise is never riled.
/// With the hut and its woods in the safe circle, none of it is heard. The
/// lair's giant holds its ground the while (the owner, 2026-12-16), and the
/// lair is never riled onto what burns already or is not built: it was
/// called off at the next look, riled again, and went to and fro.
#[test]
fn felling_near_a_lair_riles_it_onto_the_hut() {
    for safe in [false, true] {
        let mut world = World::blank(2048);
        for y in (930..1120).step_by(5) {
            for x in (1540..1690).step_by(5) {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
        // (A blank map has no safe circle; with home hills it is round the start, 1024, 1024.)
        if safe {
            world.home.push((1024.0, 1024.0, G_ROCK));
        }
        let mut game = Game::with_world(world, 9);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 1300.0, 1024.0, 0.0, 1.0)).unwrap();
        let hut = game.place_built(pose(Kind::Woodcutter, 1500.0, 1024.0, 0.0, 1.0)).unwrap();
        game.add_settlers(8);
        game.set_stock(Cargo::Food, 4_000);
        // (East of the woods, 60 px past them; the other 400 px south of it.)
        game.lay_lair((1750.0, 1024.0), RaidMix { skeletons: 5, giants: 1, ..Default::default() });
        game.lay_lair((1750.0, 1424.0), RaidMix { skeletons: 5, ..Default::default() });
        let giant = game.lairs[0].asleep.iter().find(|s| s.kind == DeadKind::Giant).unwrap().id;
        let (mut riled, mut burnt, mut far, mut strayed, mut unfit, mut was) = (false, false, false, 0.0f32, 0, None);
        for t in 0..2 * DAY_TICKS {
            game.set_stock(Cargo::Wood, 0);
            game.tick();
            riled |= game.lairs[0].riled == Some(hut);
            burnt |= riled && game.buildings[hut as usize].as_ref().is_none_or(|b| b.burning > 0);
            far |= game.lairs[1].riled.is_some();
            let l = &game.lairs[0];
            if let Some(g) = game.skeletons.iter().chain(l.asleep.iter()).find(|s| s.id == giant) {
                strayed = strayed.max((g.x - l.at.0).hypot(g.y - l.at.1));
            }
            // (Newly riled: onto what stands finished and does not burn.)
            if let Some(b) = l.riled.filter(|_| was.is_none()) {
                unfit += game.buildings[b as usize].as_ref().is_none_or(|b| !b.built || b.burning > 0) as u32;
            }
            was = l.riled;
            if burnt && t > DAY_TICKS {
                break;
            }
        }
        assert_eq!((riled, burnt), (!safe, !safe), "safe circle {safe}: riled at the hut, and it set it alight");
        assert!(!far, "the lair beyond the noise is never riled");
        assert!(strayed < LAIR_REST, "safe circle {safe}: the giant kept to its ground, {strayed:.0} px off at the most");
        assert_eq!(unfit, 0, "safe circle {safe}: riled onto what burns or is not built");
    }
}

/// Summoner camps (danger-plan.md, the owner, 2026-12-07): nothing summoned
/// before the main army's first wave; then half that wave gathers in three
/// days and marches - a raiding party for the town's building nearest the
/// camp, which it sets alight - the guard and the necromancers staying home.
/// With its necromancers fallen the camp is cleared and leaves a stack.
#[test]
fn a_summoner_camp_gathers_a_mass_that_marches_on_the_town() {
    let mut game = Game::with_world(World::blank(2048), 7);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    let near = game.place_built(pose(Kind::House, 720.0, 1024.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::House, 500.0, 1024.0, 0.0, 1.0)).unwrap();
    game.lay_lair((1500.0, 1024.0), RaidMix { skeletons: SUMMON_GUARD, necros: SUMMONERS, ..Default::default() });
    game.lairs[0].summoner = true;
    game.raids = true;
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    assert!(game.lairs[0].mass.is_empty() && game.dead_far.is_some(), "nothing summoned before the first wave");
    game.raids_sent = 1;
    let size = ((game.raid_size(1) as f32 * SUMMON_SHARE).round() as u32).max(SUMMON_LEAST);
    let mut marched = None;
    for t in 0..4 * DAY_TICKS {
        game.tick();
        if let Some(&(a, b)) = game.parties.last() {
            marched = Some((t, b - a + 1));
            break;
        }
    }
    let (t, n) = marched.expect("the mass marched");
    let days = t as f32 / DAY_TICKS as f32;
    assert!(n == size && (2.9..=3.1).contains(&days), "{n} of {size} marched after {days:.2} days");
    assert_eq!(game.lairs[0].asleep.len() as u32, SUMMON_GUARD + SUMMONERS, "the guard and the necromancers stay home");
    assert!(game.skeletons.iter().filter(|s| game.in_party(s.id)).all(|s| s.aim == near), "for the building nearest the camp");
    let burning = |game: &Game| game.buildings[near as usize].as_ref().is_none_or(|b| b.burning > 0);
    for _ in 0..DAY_TICKS {
        if burning(&game) {
            break;
        }
        game.tick();
    }
    assert!(burning(&game), "it set it alight");
    // Its necromancers fallen: cleared, a stack left, the guard a free band.
    game.lairs[0].asleep.retain(|s| s.kind != DeadKind::Necromancer);
    for _ in 0..40 {
        game.tick();
    }
    assert!(game.lairs.iter().all(|l| !l.summoner), "cleared");
    assert!(game.buildings.iter().flatten().any(|b| b.kind() == Kind::Stack), "its goods left in a stack");
}

/// A cleared lair's stack is left on the ground while the dead are near it
/// or its way from the hall - here another lair asleep beside it - and
/// carried off once the player has cleared them (the owner, 2026-12-08:
/// "let the player clear before looting, always").
#[test]
fn a_stack_by_the_dead_waits_till_they_are_cleared() {
    let mut game = Game::with_world(World::blank(2048), 5);
    game.autonomy = false;
    game.camping = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [930.0, 960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 4_000);
    game.debug.still_lairs = true;
    let mix = RaidMix { skeletons: 4, ..Default::default() };
    game.lay_lair((1100.0, 1024.0), mix);
    game.lay_lair((1190.0, 1024.0), mix);
    // The near one falls: its stack is left, 90 px from the other.
    game.lairs[0].asleep.clear();
    let stack_wood = |game: &Game| game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Stack).map(|b| b.goods[Cargo::Wood as usize]).sum::<u32>();
    for _ in 0..100 {
        game.tick();
    }
    let left = stack_wood(&game);
    assert!(left > 0 && game.lairs.len() == 1, "one cleared, its stack left: {left}");
    for _ in 0..DAY_TICKS {
        game.tick();
    }
    assert_eq!(stack_wood(&game), left, "untouched beside the sleepers");
    assert!(game.npcs.iter().all(|n| (n.x - 1100.0).hypot(n.y - 1024.0) > 150.0), "nobody went out to it");
    // The other cleared too: both stacks carried off.
    game.lairs[0].asleep.clear();
    for _ in 0..2 * DAY_TICKS {
        game.tick();
    }
    assert_eq!(stack_wood(&game), 0, "carried off once cleared");
}
