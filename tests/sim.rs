//! The few tests that guard what the game is built on: roads that wear in,
//! fields that spread, people who find their way, and a simulation that repeats.

use ashenfort::config::*;
use ashenfort::headless::build_village;
use ashenfort::sim::building::{Flow, Kind, Pose, BRIDGE_HALF_WIDE, FARM_LAYOUT, NONE};
use ashenfort::sim::land::{owns, Soil};
use ashenfort::sim::npc::{Cargo, State};
use ashenfort::sim::nav::build_field;
use ashenfort::sim::war::Arm;
use ashenfort::sim::{Command, Game, Setup};
use ashenfort::world::*;

/// The grown-ups a town hall came with before 2026-12-01 (35) less those it
/// comes with now: the tests whose figures were worked out on 35 add them.
const AS_BEFORE: u32 = 35 - START_SETTLERS;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// A flat grass world where only what the test places gets built.
fn bare_game(seed: u64) -> Game {
    let mut game = Game::with_world(World::blank(512), seed);
    game.autonomy = false;
    // (No trader: its caravan, people and settlers are tests of their own.)
    // (Even shares, as a game started till 2026-11-26: the tests' figures
    // are worked out on them, not on the Growth plan a game starts on now.)
    game.plan = ashenfort::sim::plan::EVEN;
    game
}

/// The two storage yards set up with the town hall, in its back corners:
/// they keep what the hall does not.
fn hall_yards(game: &Game, hall: u16) -> Vec<u16> {
    hall_stores(game, hall, Kind::StorageYard)
}

/// The barn put up beside the hall when it was founded (since 2026-11-29:
/// the hall itself holds nothing).
fn hall_barn(game: &Game, hall: u16) -> u16 {
    *hall_stores(game, hall, Kind::Warehouse).first().expect("the hall's barn")
}

fn hall_stores(game: &Game, hall: u16, kind: Kind) -> Vec<u16> {
    let h = game.buildings[hall as usize].as_ref().unwrap();
    (0..game.buildings.len() as u16)
        .filter(|&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == kind && (b.pose.x - h.pose.x).hypot(b.pose.y - h.pose.y) < 60.0))
        .collect()
}

fn run(game: &mut Game, ticks: u32) {
    for _ in 0..ticks {
        game.tick();
    }
}

/// Only as many villagers as the homes sleep, and nobody else comes: since
/// 2026-11-19 the homeless take any work too, so a test of who works where
/// keeps to a housed town.
fn only_the_housed(game: &mut Game) {
    let day = game.clock.day();
    let (mut grown, mut young) = (0u32, 0u32);
    for b in game.buildings.iter().flatten().filter(|b| b.kind().is_home()) {
        let (all, adults) = b.kind().beds();
        (grown, young) = (grown + adults as u32, young + (all - adults) as u32);
    }
    // (Once some have homes, the others go; before, the first come.)
    let housed = game.npcs.iter().any(|n| n.home != NONE);
    let (mut a, mut c) = (0, 0);
    game.npcs.retain(|n| if housed { n.home != NONE } else if n.adult(day) { a += 1; a <= grown } else { c += 1; c <= young });
    game.settlers_due = -1000.0;
}

/// People walking between their houses and the town hall wear a path that is
/// continuous and narrow: traffic consolidates instead of smearing.
#[test]
fn foot_traffic_wears_a_consolidated_path() {
    let mut game = bare_game(1);
    game.place_built(pose(Kind::TownHall, 110.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [184.0, 208.0, 232.0, 256.0, 280.0, 304.0, 328.0] {
        game.place_built(pose(Kind::House, 400.0, y, -1.0, 0.0)).unwrap();
    }
    // Only as many as the houses sleep: the homeless's tent cities would
    // wear ways of their own.
    let ((beds, grown), day) = (Kind::House.beds(), game.clock.day());
    let (mut adults, mut young) = (0, 0);
    game.npcs.retain(|n| if n.adult(day) { adults += 1; adults <= 7 * grown } else { young += 1; young <= 7 * (beds - grown) });
    game.settlers_due = -1_000.0;
    run(&mut game, 5 * DAY_TICKS);

    let w = &game.world;
    let columns = 150..380usize;
    let rows = 150..362usize;
    let mut walked = 0;
    let mut dirt_pixels = 0;
    for x in columns.clone() {
        let column: Vec<u8> = rows.clone().map(|y| w.wear[w.idx(x, y)]).collect();
        walked += column.iter().any(|&v| v >= WEAR_TRAMPLED) as usize;
        dirt_pixels += column.iter().filter(|&&v| v >= WEAR_DIRT).count();
    }
    assert_eq!(walked, columns.len(), "the path should be unbroken from the hall to the houses");
    assert!(dirt_pixels >= columns.len(), "most of it should have worn down to dirt ({dirt_pixels} dirt pixels)");
    // A road at twice the scale is some ten pixels wide.
    assert!(dirt_pixels <= columns.len() * 16, "traffic should share one path, not smear ({dirt_pixels} dirt pixels)");
    assert!(game.world.ruts.iter().all(|c| c.is_none()), "feet alone wear no wheel ruts");
}

/// People keep to the road there is (the owner, 2026-11-20): an L of road
/// from the hall round to the houses stays walked and worn, and the straight
/// way across the corner - shorter, over grass - wears no new road.
#[test]
fn people_keep_to_the_road_round_a_corner() {
    let mut game = bare_game(1);
    game.place_built(pose(Kind::TownHall, 110.0, 120.0, 1.0, 0.0)).unwrap();
    for y in [300.0, 324.0, 348.0, 372.0] {
        game.place_built(pose(Kind::House, 420.0, y, -1.0, 0.0)).unwrap();
    }
    let ((beds, grown), day) = (Kind::House.beds(), game.clock.day());
    let (mut adults, mut young) = (0, 0);
    game.npcs.retain(|n| if n.adult(day) { adults += 1; adults <= 4 * grown } else { young += 1; young <= 4 * (beds - grown) });
    game.settlers_due = -1_000.0;
    // The road: east from the hall's door, then south down to the houses.
    let road = |x: usize, y: usize| ((140..=400).contains(&x) && (117..=123).contains(&y)) || ((394..=400).contains(&x) && (117..=372).contains(&y));
    for y in 100..400 {
        for x in 100..440 {
            if road(x, y) {
                game.world.add_wear(x, y, 255);
            }
        }
    }
    // Who walks between the hall and the houses, now and then: on the road
    // (within 10 px of it), or off it across the corner.
    let (mut on, mut off) = (0u32, 0u32);
    for t in 0..5 * DAY_TICKS {
        game.tick();
        if t % 10 == 0 {
            for n in game.npcs.iter().filter(|n| n.visible() && n.next < n.path.len() && (160.0..410.0).contains(&n.x) && (110.0..360.0).contains(&n.y)) {
                if (n.y - 120.0).abs() < 10.0 || (n.x - 397.0).abs() < 10.0 {
                    on += 1;
                } else {
                    off += 1;
                }
            }
        }
    }
    // (Before 2026-11-20, 8% of them cut across; now some 2%, mostly
    // stepping from a door to the road.)
    assert!(on > 1000 && off * 25 <= on + off, "keeping to the road: {on} on it, {off} off it");
    let w = &game.world;
    let worn = |x: usize, y: usize| w.wear[w.idx(x, y)] >= WEAR_DIRT;
    // Along the road, every few pixels, the middle of it still worn.
    let kept = (150..390).step_by(10).filter(|&x| worn(x, 120)).count() + (130..360).step_by(10).filter(|&y| worn(397, y)).count();
    assert!(kept >= 45, "the road stays worn: {kept} of 47 points");
}

/// A farm sows the free ground around it; the crop then grows through its
/// stages to ripeness; and a house built on the field replaces what is under it.
#[test]
fn crops_spread_grow_and_yield_to_buildings() {
    let mut game = bare_game(2);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::House, 250.0, 220.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::House, 250.0, 290.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
    run(&mut game, 4 * DAY_TICKS);

    let count = |game: &Game, wanted: fn(u8) -> bool| game.world.cover.iter().filter(|&&c| wanted(c)).count();
    let crops = count(&game, is_crop);
    assert!(crops > 400, "the farm should have sown a field by now ({crops} pixels)");
    let ripe = count(&game, is_ripe);
    assert!(ripe * 20 < crops, "four days after sowing began almost nothing can be ripe ({ripe} of {crops})");
    assert!(count(&game, |c| is_crop(c) && c & 7 > STAGE_SOWN) > 0, "the first crops should be coming up");
    let w = &game.world;
    for y in 0..w.size {
        for x in 0..w.size {
            if is_crop(w.cover[w.idx(x, y)]) {
                let far = (x as f32 - 330.0).powi(2) + (y as f32 - 256.0).powi(2) > (FIELD_RADIUS as f32 + 1.0).powi(2);
                assert!(!far, "a crop at ({x}, {y}) is beyond the farm's reach");
            }
        }
    }

    // Build a house on the field, on the first crop pixel where it fits.
    let field: Vec<(usize, usize)> = (260usize..400)
        .flat_map(|x| (186usize..326).map(move |y| (x, y)))
        .filter(|&(x, y)| is_crop(game.world.cover[game.world.idx(x, y)]))
        .collect();
    let house = field
        .iter()
        .map(|&(x, y)| pose(Kind::House, x as f32 + 0.5, y as f32 + 0.5, 0.0, 1.0))
        .find(|&house| game.place(house).is_ok())
        .expect("a house fits somewhere on the field");
    house.pixels(0.0, |px, py, _, _| {
        assert!(game.world.cover[game.world.idx(px as usize, py as usize)] >= C_BUILDING);
    });
    assert!(count(&game, is_crop) < crops, "building on the field should remove crops");

    // By late autumn the crop has ripened and been brought in.
    game.set_stock(Cargo::Food, 100_000);
    run(&mut game, 18 * DAY_TICKS);
    assert!(count(&game, |c| c == C_STUBBLE) > 200, "the ripe crop should have been reaped");
}

/// The land is read the way the farm aura shows it: good soil promises a full
/// field, a neighbouring farm takes the ground nearer its own barn (and this
/// one reaches further for its field), and rock promises nothing.
#[test]
fn land_tells_what_a_farm_could_be() {
    let mut game = bare_game(5);
    let open = game.farm_potential(256.0, 256.0, None);
    assert!(open.share > 0.95 && open.forest == 0.0, "open lush grass is as good as it gets: {open:?}");
    assert_eq!(open.feeds, FIELD_CAP * 100 / HARVEST_PER_FOOD / YEAR_DAYS);
    assert_eq!(game.soil(256, 256), Soil::Open(100));

    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Farm, 280.0, 256.0, -1.0, 0.0)).unwrap();
    let (others, radius) = game.farm_land(256.0, 256.0, None);
    assert!(radius > FIELD_RADIUS, "with a neighbour close by, a farm's land reaches further ({radius})");
    assert!(owns(256.0, 256.0, &others, 240.0, 256.0) && !owns(256.0, 256.0, &others, 275.0, 256.0), "the ground nearer the other barn is the other farm's");
    let shared = game.farm_potential(256.0, 256.0, None);
    assert!(shared.share > 0.95, "on open land there is still room for a full field: {shared:?}");

    // A slab of rock where the second farm would stand.
    let size = game.world.size;
    for y in 120..400 {
        for x in 150..360 {
            game.world.ground[y * size + x] = G_ROCK;
        }
    }
    assert_eq!(game.soil(256, 256), Soil::Barren);
    assert!(game.farm_potential(256.0, 256.0, None).share < 0.05, "nothing grows on rock");
}

/// Villagers found a farm on open land before forest (the owner,
/// 2026-11-28: by soil alone most farms stood in thick forest, and their
/// hands felled for years before the field was sown).
#[test]
fn villagers_found_farms_on_open_land_first() {
    for seed in 1..=8 {
        let mut game = bare_game(seed);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game.plan_by_hall();
        // (Till the villagers know their way about.)
        while game.far.is_none() {
            game.tick();
        }
        // Woods west of the hall, the same soil open east of it.
        let size = game.world.size;
        for y in 0..size {
            for x in 0..246 {
                game.world.canopy[y * size + x] = 1;
            }
        }
        assert!(game.found_farm((256.0, 256.0), 60.0, 0.45, FARM_GREEN), "seed {seed}: a farm is founded");
        let (i, x, y) = game.all_farms()[0];
        let land = game.farm_potential(x, y, Some(i));
        assert!(land.forest < 0.25, "seed {seed}: the farm at {x},{y} stands in the open: {land:?}");
    }
}

/// Villagers found a farm where the ground round the barn is green (the
/// owner, 2026-11-29: "at least half their area directly around the farm
/// building"): with dry grass west of the hall and lush east of it, half or
/// more of the ground directly round the barn is lush, on eight seeds (by
/// the field's worth alone, all dry grass passed). On land all dry grass no
/// farm is founded so - only as the last resort, which takes what there is.
#[test]
fn villagers_found_farms_on_green_land() {
    let hall = |seed: u64, lush_from: usize| {
        let mut game = bare_game(seed);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game.plan_by_hall();
        while game.far.is_none() {
            game.tick();
        }
        let size = game.world.size;
        for y in 0..size {
            for x in 0..lush_from.min(size) {
                game.world.ground[y * size + x] = G_GRASS_DRY;
            }
        }
        game
    };
    for seed in 1..=8 {
        let mut game = hall(seed, 300);
        assert!(game.found_farm((256.0, 256.0), 60.0, 0.45, FARM_GREEN), "seed {seed}: a farm is founded");
        let (_, x, y) = game.all_farms()[0];
        // (As the villagers saw it: the same land with no barn on it yet.)
        let land = hall(seed, 300).farm_potential(x, y, None);
        assert!(land.green >= FARM_GREEN, "seed {seed}: the farm at {x},{y} has green round its barn: {land:?}");
    }
    let mut game = hall(1, usize::MAX);
    assert!(!game.found_farm((256.0, 256.0), 60.0, 0.45, FARM_GREEN), "no farm on land all dry grass while there is the wild to try");
    assert!(game.found_farm((256.0, 256.0), 60.0, 0.2, 0.0), "the last resort takes dry grass");
}

/// How far the town reaches is the same whichever homes it is built of
/// (fixed 2026-11-28: town houses were summed but not divided by, so the
/// town "reached" many times further and no farm was founded in the build
/// area again) - and never past half of its build area.
#[test]
fn a_town_of_town_houses_reaches_no_further() {
    let reach = |kind: Kind| {
        let mut game = bare_game(1);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::House, 256.0, 156.0, 0.0, 1.0)).unwrap();
        for x in [136.0, 196.0, 316.0, 376.0] {
            game.place_built(pose(kind, x, 356.0, 0.0, 1.0)).unwrap();
        }
        let free = game.town_reach((256.0, 256.0));
        // In a build area 200 px wide the town reaches half way out at most:
        // the outer half is left to the farms and lodges.
        let planner = game.plan_by_hall().unwrap();
        game.buildings[planner as usize].as_mut().unwrap().zone[0] = 20;
        assert_eq!(game.town_reach((256.0, 256.0)), PLAN_REACH * 0.2 / 2.0);
        free
    };
    let (houses, town_houses) = (reach(Kind::House), reach(Kind::TownHouse));
    assert!((150.0..210.0).contains(&houses), "five homes 100 to 156 px out: {houses}");
    assert_eq!(houses, town_houses);
}

/// Woodcutters, hunters and miners go out for what the village lacks and bring
/// it back to the town hall - the hunters by way of their lodge, where the
/// meat and the hides wait for the haulers.
#[test]
fn trades_bring_in_wood_game_and_stone() {
    // A wood to the east, a slab of rock to the north-west.
    let mut world = World::blank(512);
    for y in (40..470).step_by(6) {
        for x in (330..480).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    for y in 60..170 {
        for x in 60..170 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let trees = |game: &Game| game.world.canopy.iter().filter(|&&c| c != 0).count();
    let rock = |game: &Game| game.world.ground.iter().filter(|&&g| g == G_ROCK).count();

    let mut game = Game::with_world(world, 8);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 300.0), (230.0, 320.0), (280.0, 320.0), (310.0, 300.0), (256.0, 340.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    // (North of the hall's barn, which stands behind its east wing.)
    game.place_built(pose(Kind::Woodcutter, 300.0, 175.0, -1.0, 0.0)).unwrap();
    let lodge = game.place_built(pose(Kind::Hunter, 330.0, 250.0, -1.0, 0.0)).unwrap();
    // The rock is a node; the mine stands on it.
    let &(nx, ny, _) = game.world.nodes.iter().find(|n| n.2 == G_ROCK).expect("the rock should make a node");
    game.place_built(pose(Kind::Mine, nx, ny, 0.6, 0.8)).unwrap();
    // (For food: a barn keeps nothing else since 2026-11-22.)
    let room = game.capacity(Cargo::Meat);
    game.place_built(pose(Kind::Warehouse, 256.0, 200.0, 0.0, 1.0)).unwrap();
    assert!(game.capacity(Cargo::Meat) > room, "a warehouse adds storage");
    assert!(game.place(pose(Kind::Mine, 256.0, 420.0, 0.0, -1.0)).is_err(), "a mine must stand on a node");
    assert!(game.place(pose(Kind::Mine, nx + 6.0, ny + 6.0, 0.0, -1.0)).is_err(), "one mine to a node");
    game.add_settlers(6);
    // Short of everything, so nobody rests.
    game.set_stock(Cargo::Wood, 0);
    game.set_stock(Cargo::Food, 30);
    let (trees_before, rock_before, game_before) = (trees(&game), rock(&game), game.game.iter().sum::<f32>());
    assert!(game_before > 1.0, "there should be game in the wood");
    only_the_housed(&mut game);
    // (Meat comes in and, food being short, is eaten: seen at any time.)
    let (mut meat, mut hides) = (false, false);
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        let yard = game.buildings[lodge as usize].as_ref().unwrap().yard;
        meat |= game.stock(Cargo::Meat) + yard[0] as u32 > 0;
        hides |= game.stock(Cargo::Hides) + yard[1] as u32 > 0;
    }

    assert!(trees(&game) < trees_before, "trees should have been felled");
    assert!(game.wood > 0, "wood should have reached the town hall");
    assert_eq!(rock(&game), rock_before, "a mine on a node never wears the rock away");
    assert!(game.stone > 0, "stone should have reached the town hall");
    assert!(game.game.iter().sum::<f32>() < game_before, "game should have been taken");
    assert!(meat, "the hunters should have brought in meat");
    assert!(hides, "and hides");
}

/// Hunters walk from a lodge in the open out to the forest and hunt only
/// under the trees, never twice at a spot the lodge has hunted lately: every
/// spot on its list stands under trees, and none close by another.
#[test]
fn hunters_hunt_under_trees_and_not_twice_in_one_spot() {
    let mut world = World::blank(512);
    for y in (20..490).step_by(6) {
        for x in (340..500).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    // In the town, a long walk from the wood.
    let lodge = game.place_built(pose(Kind::Hunter, 220.0, 256.0, 1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 20);
    only_the_housed(&mut game);
    // Each spot looked at against the trees as the hunter saw them when it
    // claimed it - those standing as that tick began: crowns grow over the
    // days, trails wear them away, free hands fell them, so neither the
    // trees at the start, nor at the end, nor after the tick tell.
    let mut seen = std::collections::HashSet::new();
    for _ in 0..2 * DAY_TICKS {
        let canopy = game.world.canopy.clone();
        game.tick();
        for &(x, y) in &game.buildings[lodge as usize].as_ref().unwrap().trail {
            if seen.insert((x, y)) {
                assert!(canopy[game.world.idx(x as usize, y as usize)] != 0, "hunted at {x},{y}, not under trees");
            }
        }
    }
    let trail = game.buildings[lodge as usize].as_ref().unwrap().trail.clone();
    assert!(trail.len() >= 4, "the hunters should have hunted ({} spots)", trail.len());
    for (i, a) in trail.iter().enumerate() {
        for b in &trail[i + 1..] {
            let d = (a.0 as f32 - b.0 as f32).hypot(a.1 as f32 - b.1 as f32);
            assert!(d >= HUNT_SPACING, "two spots {d:.0} px apart: {a:?} and {b:?}");
        }
    }
}

/// Food short, idle hands forage for the stores - a weaponsmith's with
/// nothing to make among them - and what they gather is not their
/// workplace's making: its card lists none (it listed food till
/// 2026-12-05).
#[test]
fn forage_gathered_for_the_stores_is_not_the_workplaces() {
    let mut world = World::blank(512);
    for y in (380..500).step_by(9) {
        for x in (30..480).step_by(9) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 5);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 190.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::StorageYard, 150.0, 330.0, 0.0, -1.0)).unwrap();
    let w = game.place_built(pose(Kind::Weaponsmith, 330.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.apply(Command::Staff(w, Some(2))).unwrap();
    game.set_stock(Cargo::Food, 20);
    // (Wood and stone enough: food the odd job wanted.)
    for c in [Cargo::Wood, Cargo::Stone] {
        let room = game.capacity(c);
        game.set_stock(c, room);
    }
    for f in game.forage.iter_mut() {
        *f = 50.0;
    }
    let mut foraged = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        foraged |= game.npcs.iter().any(|n| n.job == w && n.carry > 0 && n.cargo == Cargo::Food);
    }
    assert!(foraged, "its workers forage");
    assert!(game.buildings[w as usize].as_ref().unwrap().made_week.is_empty(), "none of it the weaponsmith's");
}

/// Hunters and foragers do not stack (the owner, 2026-11-20): each hut works
/// the woods within WOODS_REACH of it, as a dock its water, so huts built
/// side by side share them - three make well under three times one. A hut
/// with no woods round it - among fields, grass or houses - brings in
/// nothing worth having, and none works beyond its reach. (Since 2026-12-07,
/// for a quicker test run: the hunters and the foragers in one town, a row
/// of each, on a map 1,024 across - one, three and one in the open hunted
/// 94, 96 and 0 and foraged 118, 238 and 0; apart on 2,048, 81, 99 and 0 and
/// 122, 248 and 0.)
#[test]
fn hunters_and_foragers_share_their_woods() {
    // `clear`: the half-width of the open square round the town. What the
    // hunters made, and the foragers, over the last four of seven days.
    let made = |huts: usize, clear: i32| -> [u32; 2] {
        let mut world = World::blank(1024);
        for y in (20..1004).step_by(6) {
            for x in (20..1004).step_by(6) {
                if (x as i32 - 512).abs() > clear || (y as i32 - 512).abs() > clear {
                    world.plant(x as f32, y as f32, 4.0);
                }
            }
        }
        let mut game = Game::with_world(world, 9);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
        for k in 0..8 {
            game.place_built(pose(Kind::House, 428.0 + k as f32 * 24.0, 428.0, 0.0, 1.0)).unwrap();
        }
        // The hunters' lodges in a row, the foragers' huts in a row behind them.
        let row = |game: &mut Game, kind: Kind, y: f32| -> Vec<u16> { (0..huts).map(|k| game.place_built(pose(kind, 448.0 + k as f32 * 50.0, y, 0.0, -1.0)).unwrap()).collect() };
        let lodges = [row(&mut game, Kind::Hunter, 598.0), row(&mut game, Kind::Forager, 648.0)];
        game.npcs.clear();
        game.add_settlers(24);
        game.set_stock(Cargo::Wood, 300);
        let total = |g: &Game| lodges.each_ref().map(|l| l.iter().map(|&l| g.buildings[l as usize].as_ref().unwrap().made[0]).sum::<u32>());
        let mut first = [0, 0];
        for day in 0..7 {
            // Hungry for what they bring, so they keep at it.
            game.set_stock(Cargo::Food, 40);
            game.set_stock(Cargo::Meat, 0);
            game.set_stock(Cargo::Bread, 0);
            game.set_stock(Cargo::Fish, 0);
            run(&mut game, DAY_TICKS);
            if day == 2 {
                first = total(&game);
            }
            for &l in lodges.iter().flatten() {
                let b = game.buildings[l as usize].as_ref().unwrap();
                for &(x, y) in &b.trail {
                    let d = (x as f32 - b.pose.x).hypot(y as f32 - b.pose.y);
                    assert!(d <= WOODS_REACH + 2.0, "{:?} worked at {x},{y}, {d:.0} px from its hut", b.kind());
                }
            }
        }
        // The last four days: once the woods' first plenty is taken.
        let last = total(&game);
        [last[0] - first[0], last[1] - first[1]]
    };
    let (one, three, open) = (made(1, 160), made(3, 160), made(1, 400));
    for (k, kind) in [Kind::Hunter, Kind::Forager].into_iter().enumerate() {
        let (one, three, open) = (one[k], three[k], open[k]);
        println!("{kind:?}: one {one}, three side by side {three}, one in the open {open}");
        // (A hunter's half since 2026-11-27, the owner: half the meat a kill.)
        let plenty = if kind == Kind::Hunter { 50 } else { 100 };
        assert!(one >= plenty, "{kind:?}: one hut by the woods should bring in plenty ({one})");
        // (2.5 times since 2026-11-21: doubled yards shifted foraging, three
        // huts then 2.25 times one; they still share.)
        assert!(three * 10 <= one * 25, "{kind:?}: three side by side should share the woods ({three} against {one})");
        assert!(open * 10 <= one, "{kind:?}: a hut in the open should find little ({open} against {one})");
    }
}

/// Villagers put town buildings where they belong: industry by industry -
/// the first out toward the woodcutter its goods come from - the armory by
/// the industry, food trades and barns by the farms and houses; never out
/// by a far-off lumber yard, though it is a store.
#[test]
fn town_buildings_go_to_their_quarter() {
    let town = |industry: bool| {
        let mut game = bare_game(61);
        // (A tannery and a smithy with nothing to work: locks are not what is
        // tested.)
        game.locks_off = true;
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game.plan_by_hall();
        for (x, y) in [(220.0, 200.0), (256.0, 200.0), (292.0, 200.0), (220.0, 320.0), (256.0, 320.0), (292.0, 320.0)] {
            game.place_built(pose(Kind::House, x, y, 0.0, 1.0)).unwrap();
        }
        // Out east, a woodcutter with its own yard; north, a farm.
        game.place_built(pose(Kind::Woodcutter, 470.0, 256.0, -1.0, 0.0)).unwrap();
        game.place_built(pose(Kind::StorageYard, 470.0, 300.0, 0.0, -1.0)).unwrap();
        game.place_built(pose(Kind::Farm, 256.0, 70.0, 0.0, 1.0)).unwrap();
        if industry {
            // (A tannery: the smiths go by a smelter and draw no industry.)
            game.place_built(pose(Kind::Tannery, 160.0, 256.0, 1.0, 0.0)).unwrap();
        }
        // (Till the hall's way to everywhere is known: only ground it
        // reaches is built on.)
        run(&mut game, FAR_REFRESH_TICKS as u32 / 2 + FAR_INSTALL_DELAY as u32);
        game
    };
    let site = |game: &Game| game.buildings.iter().flatten().filter(|b| !b.built).map(|b| (b.pose.x, b.pose.y)).last().unwrap();
    let d = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    let (tannery, yard) = ((160.0, 256.0), (470.0, 300.0));
    for kind in [Kind::Carpenter, Kind::Armory] {
        let mut game = town(true);
        assert!(game.found_in_town(kind, (256.0, 256.0), (48.0, 120.0)), "a {} should be marked out", kind.name());
        let at = site(&game);
        assert!(d(at, tannery) < 130.0 && d(at, tannery) < d(at, yard) / 2.0, "a {} by the tannery, not out by the yard: {at:?}", kind.name());
    }
    // The first industry: at the town's edge toward the woodcutter.
    let mut game = town(false);
    assert!(game.found_in_town(Kind::Smithy, (256.0, 256.0), (48.0, 120.0)));
    let at = site(&game);
    // (East of the hall, toward the woodcutter: where exactly varies with the
    // villagers' rolls - 287 to 383 over sixteen seeds.)
    assert!(at.0 > 280.0 && at.0 < 420.0, "the first smithy at the edge toward the woodcutter: {at:?}");
    // Food and barns by the farms and houses.
    let homes = [(220.0, 200.0), (256.0, 200.0), (292.0, 200.0), (220.0, 320.0), (256.0, 320.0), (292.0, 320.0), (256.0, 70.0)];
    for kind in [Kind::Bakery, Kind::Warehouse] {
        let mut game = town(true);
        assert!(game.found_in_town(kind, (256.0, 256.0), (48.0, 120.0)));
        let at = site(&game);
        assert!(homes.iter().any(|&h| d(at, h) < 80.0) && d(at, yard) > 150.0, "a {} among the houses and farm: {at:?}", kind.name());
    }
}

/// A starred site is built before the rest: free hands go to it first, and
/// bring its wood first - though another site is nearer, with its wood on
/// hand - so it stands sooner than it would without its star. Its star goes once it stands; a
/// building that stands cannot be starred.
#[test]
fn a_starred_site_is_built_first() {
    // Ticks till the far site stands, starred or not.
    let build = |star: bool| {
        let mut game = bare_game(71);
        let hall = game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        for x in [180.0, 210.0, 300.0, 330.0] {
            game.place_built(pose(Kind::House, x, 190.0, 0.0, 1.0)).unwrap();
        }
        // Hands for one site at a time: three.
        game.npcs.clear();
        game.add_settlers(3);
        let three: Vec<u32> = game.npcs.iter().map(|n| n.id).collect();
        game.set_stock(Cargo::Food, 3_000);
        game.set_stock(Cargo::Wood, 300);
        // (The sites marked as a work day begins, so both runs start alike
        // whatever the hours: where in their morning the builders are
        // decides which site they take up.)
        while !(game.clock.day() == 1 && game.clock.day_frac() >= game.clock.schedule().0) {
            game.tick();
        }
        let near = game.place(pose(Kind::Warehouse, 256.0, 330.0, 0.0, -1.0)).unwrap();
        // (A carpenter without a forester: locks are not what is tested.)
        game.locks_off = true;
        let far = game.place(pose(Kind::Carpenter, 420.0, 400.0, -1.0, 0.0)).unwrap();
        // The near site has its wood on hand already; the far one waits for its.
        game.buildings[near as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = Kind::Warehouse.wood_cost();
        assert!(game.apply(Command::Star(hall)).is_err(), "a building that stands cannot be starred");
        if star {
            game.apply(Command::Star(far)).unwrap();
        }
        let built = |game: &Game| game.buildings[far as usize].as_ref().is_none_or(|b| b.built);
        while !built(&game) && game.clock.tick < 5 * DAY_TICKS as u64 {
            run(&mut game, 20);
            // (Only the three: newcomers would give both sites their hands.)
            game.npcs.retain(|n| three.contains(&n.id));
        }
        assert!(built(&game) && game.buildings[near as usize].is_some(), "the far site stands");
        assert!(game.starred.is_empty(), "and no star is left on it");
        game.clock.tick
    };
    let (plain, starred) = (build(false), build(true));
    assert!(starred < plain, "starred, it stands sooner: at tick {starred}, against {plain}");
}

/// Grain is carried to the mill, flour to the bakery, and bread comes back to
/// the stores; fishers bring in food from the pier; the hall keeps a watch.
#[test]
fn workshops_and_docks_feed_the_village() {
    let mut world = World::blank(512);
    for y in 330..400 {
        for x in 100..400 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 4);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Mill, 180.0, 250.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::Bakery, 330.0, 250.0, 0.0, -1.0)).unwrap();
    assert!(game.place(pose(Kind::Dock, 256.0, 120.0, 0.0, -1.0)).is_err(), "a dock needs water under its pier");
    game.place_built(pose(Kind::Dock, 256.0, 318.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 20);
    game.set_stock(Cargo::Grain, 150);
    // (The oven's coal: no bread without it, since 2026-12-01.)
    game.set_stock(Cargo::Coal, 50);
    let (mut baked, mut fish_in) = (0, 0);
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        baked = baked.max(game.bread);
        fish_in = fish_in.max(game.flow[Cargo::Fish as usize][0]);
    }
    assert!(game.grain < 150, "grain should have gone to the mill");
    assert!(baked > 0, "bread should have reached the stores");
    assert!(fish_in > 0, "the fishers should have brought in their catch");
}

/// The work order decides which trade gets the hands: moving a trade to the
/// top fills it, drawing people from the trades below.
#[test]
fn the_work_order_decides_who_works_where() {
    let mut world = World::blank(512);
    for y in 60..170 {
        for x in 60..170 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [200.0, 230.0, 290.0] {
        game.place_built(pose(Kind::House, x, 320.0, 0.0, -1.0)).unwrap();
    }
    let farm = game.place_built(pose(Kind::Farm, 380.0, 256.0, -1.0, 0.0)).unwrap();
    let &(nx, ny, _) = game.world.nodes.iter().find(|n| n.2 == G_ROCK).unwrap();
    let mine = game.place_built(pose(Kind::Mine, nx, ny, 0.6, 0.8)).unwrap();
    let workers = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().workers;
    // Six adults have a home, and the farm - first in the order, and
    // sowing, so with room for helpers too - takes them all (one kept watch
    // at the hall till its guards were dropped, 2026-12-09).
    only_the_housed(&mut game);
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, farm), 6, "the farm should be filled first");
    assert_eq!(workers(&game, mine), 0);
    for _ in 0..game.order.len() {
        game.apply(ashenfort::sim::Command::Promote(Kind::Mine)).unwrap();
    }
    assert_eq!(game.order[0], Kind::Mine);
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, mine), Kind::Mine.jobs(), "the mine should now be filled first");
    assert_eq!(workers(&game, farm), 6 - Kind::Mine.jobs());
}

/// A workplace put first (the owner, 2026-11-21: "force people into a coal
/// mine that is far away"): filled before every trade, drawing hands from
/// the farm above it in the work order, kept full though the stores hold
/// plenty of what it makes; switched off, the work order rules again. And
/// by default the mines come before the foresters.
#[test]
fn a_workplace_put_first_is_filled_first_and_full() {
    let at = |game: &Game, k: Kind| game.order.iter().position(|&o| o == k).unwrap();
    let game = Game::new(256, 1);
    assert!(at(&game, Kind::CoalMine) < at(&game, Kind::Woodcutter) && at(&game, Kind::IronMine) < at(&game, Kind::Woodcutter), "mines before foresters");
    let mut world = World::blank(512);
    for y in 60..170 {
        for x in 60..170 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [200.0, 230.0, 290.0] {
        game.place_built(pose(Kind::House, x, 320.0, 0.0, -1.0)).unwrap();
    }
    let farm = game.place_built(pose(Kind::Farm, 380.0, 256.0, -1.0, 0.0)).unwrap();
    let &(nx, ny, _) = game.world.nodes.iter().find(|n| n.2 == G_ROCK).unwrap();
    let mine = game.place_built(pose(Kind::Mine, nx, ny, 0.6, 0.8)).unwrap();
    let workers = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().workers;
    only_the_housed(&mut game);
    // (Nor do newcomers come: homeless, they would take the farm's work.)
    game.apply(Command::LockPopulation(true)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, farm), 6, "the farm, first in the order, takes everyone");
    assert_eq!(workers(&game, mine), 0);
    // Stone enough that the plan wants no miners: put first, it is full.
    game.set_stock(Cargo::Stone, 400);
    assert!(game.apply(Command::Prioritise(game.hall.unwrap(), true)).is_err(), "not the hall");
    game.apply(Command::Prioritise(mine, true)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, mine), Kind::Mine.jobs(), "the mine put first is filled from the farm");
    assert_eq!(workers(&game, farm), 6 - Kind::Mine.jobs());
    game.apply(Command::Prioritise(mine, false)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, mine), 0, "back in the order, the farm takes them again");
    // Disabled (the owner, 2026-11-30): its people go to other work, nothing
    // is made there or brought to it, and the plan founds none in its place;
    // switched on again, it works as before.
    game.apply(Command::Prioritise(mine, true)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, mine), Kind::Mine.jobs());
    game.apply(Command::Disable(mine, true)).unwrap();
    let b = game.buildings[mine as usize].as_ref().unwrap();
    assert!(b.disabled && !b.first, "disabled, and so no longer first");
    run(&mut game, DAY_TICKS / 3);
    // (The farm's own places at least: more while it sows, with helpers.)
    assert_eq!(workers(&game, mine), 0, "its miners gone");
    assert!(workers(&game, farm) >= Kind::Farm.jobs(), "back to the farm: {}", workers(&game, farm));
    let made = game.buildings[mine as usize].as_ref().unwrap().made[0];
    run(&mut game, DAY_TICKS);
    let b = game.buildings[mine as usize].as_ref().unwrap();
    assert_eq!(b.made[0], made, "nothing dug while disabled");
    assert!(ashenfort::sim::haul::supplies(b).iter().all(|&(c, _)| c == Cargo::Hay), "only its horses' hay brought: {:?}", ashenfort::sim::haul::supplies(b));
    assert_eq!(game.why(mine), Some(ashenfort::sim::why::Why::Disabled));
    assert!(game.apply(Command::Disable(game.hall.unwrap(), true)).is_err(), "not the hall");
    game.apply(Command::Disable(mine, false)).unwrap();
    game.apply(Command::Prioritise(mine, true)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    assert_eq!(workers(&game, mine), Kind::Mine.jobs(), "switched on, filled again");
}

/// A horse farm's count toward its next foal is not goods waiting to be
/// carried (2026-11-24: it read as a full yard, so the status overlay showed
/// FULL over a horse farm most of the time): with no horses wanted it is
/// not wanted, with its pair unfed short of hay - never full.
#[test]
fn a_horse_farm_breeding_is_never_full() {
    use ashenfort::sim::why::Why;
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Stable, 380.0, 256.0, -1.0, 0.0)).unwrap();
    let set = |g: &mut Game, horsed: bool| {
        let b = g.buildings[farm as usize].as_mut().unwrap();
        (b.yard_clear, b.workers, b.horsed, b.stored) = (true, 2, horsed, 60);
    };
    set(&mut game, true);
    assert_eq!(game.horses_wanted(), 0);
    assert_eq!(game.buildings[farm as usize].as_ref().unwrap().made(), 0, "nothing waits at a horse farm");
    assert_eq!(game.why(farm), Some(Why::NotWanted), "no horses wanted");
    set(&mut game, false);
    assert_eq!(game.why(farm), Some(Why::Short(Cargo::Hay)), "its pair unfed");
}

/// A mine's yard holds four slots (the owner, 2026-11-24: four miners dig a
/// third more, and the yard fills no sooner): with three slots' worth
/// waiting its miners still have work; with four, they wait for carriers.
#[test]
fn a_mines_yard_holds_four_slots() {
    let mut world = World::blank(512);
    for y in 60..170 {
        for x in 60..170 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let &(nx, ny, _) = game.world.nodes.iter().find(|n| n.2 == G_ROCK).unwrap();
    let mine = game.place_built(pose(Kind::Mine, nx, ny, 0.6, 0.8)).unwrap();
    // (The town short of stone, so the mine is wanted.)
    game.set_stock(Cargo::Stone, 0);
    game.tick();
    let waiting = |g: &mut Game, slots: u8| {
        g.buildings[mine as usize].as_mut().unwrap().stored = slots * SLOT_UNITS;
        g.has_work(mine)
    };
    assert!(waiting(&mut game, 3), "three slots full (all a yard held before): still room to dig");
    assert!(!waiting(&mut game, 4), "four: full, waiting for carriers");
    // With no miners wanted, a slot's worth left in the yard is not full
    // (2026-11-24: it read as full); four slots are.
    use ashenfort::sim::why::Why;
    let why_with = |g: &mut Game, slots: u8| {
        let b = g.buildings[mine as usize].as_mut().unwrap();
        (b.workers, b.wanted, b.stored) = (0, 0, slots * SLOT_UNITS);
        g.why(mine)
    };
    assert_eq!(why_with(&mut game, 1), Some(Why::NotWanted), "a slot left: not wanted");
    assert_eq!(why_with(&mut game, 4), Some(Why::Full), "four: full");
}

/// A mine upgraded (the owner, 2026-11-21), its materials brought and built
/// in: twice the miners, two more sheds behind it on free ground; refused a
/// second time.
#[test]
fn an_upgraded_mine_takes_twice_the_miners() {
    let mut world = World::blank(512);
    for y in 60..170 {
        for x in 60..170 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 210.0, 240.0, 270.0, 300.0] {
        game.place_built(pose(Kind::House, x, 320.0, 0.0, -1.0)).unwrap();
    }
    let &(nx, ny, _) = game.world.nodes.iter().find(|n| n.2 == G_ROCK).unwrap();
    let mine = game.place_built(pose(Kind::Mine, nx, ny, 0.6, 0.8)).unwrap();
    game.apply(Command::Upgrade(mine)).unwrap();
    assert!(!game.buildings[mine as usize].as_ref().unwrap().upgraded, "ordered, not done: its materials to be brought and built in");
    assert!(game.apply(Command::Upgrade(mine)).is_err(), "only once");
    game.upgraded(mine).unwrap();
    assert!(game.apply(Command::Upgrade(mine)).is_err(), "only once");
    let b = game.buildings[mine as usize].as_ref().unwrap();
    assert_eq!(b.jobs(), 2 * Kind::Mine.jobs());
    assert_eq!(b.pose.span, ashenfort::sim::building::MINE_SHEDS, "room for the sheds on the open rock");
    let (sx, sy) = b.pose.world(15.0, -13.0);
    assert!(game.world.cover[game.world.idx(sx as usize, sy as usize)] >= C_BUILDING, "a shed stands behind it");
    for _ in 0..game.order.len() {
        game.apply(Command::Promote(Kind::Mine)).unwrap();
    }
    game.set_stock(Cargo::Food, 2000);
    only_the_housed(&mut game);
    run(&mut game, DAY_TICKS / 3);
    let workers = game.buildings[mine as usize].as_ref().unwrap().workers;
    assert_eq!(workers, 2 * Kind::Mine.jobs(), "eight miners");
}

/// A stone quarry's upgrade is fed its stone by the quarry alone (the
/// owner, 2026-12-16: "Stone Quarters will dedicate all their stone output
/// until their upgrade is completed"): the stone in its yard goes into it
/// the moment it is ordered, all it digs after till the 80 are there - in a
/// town with stone to spare, where it would stand idle - and none is
/// hauled to it from the stores.
#[test]
fn a_stone_quarry_feeds_its_own_upgrade() {
    let mut world = World::blank(512);
    for y in 60..170 {
        for x in 60..170 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 210.0, 240.0, 270.0, 300.0] {
        game.place_built(pose(Kind::House, x, 320.0, 0.0, -1.0)).unwrap();
    }
    game.place_built(pose(Kind::Warehouse, 330.0, 200.0, 0.0, 1.0)).unwrap();
    let &(nx, ny, _) = game.world.nodes.iter().find(|n| n.2 == G_ROCK).unwrap();
    let mine = game.place_built(pose(Kind::Mine, nx, ny, 0.6, 0.8)).unwrap();
    for _ in 0..game.order.len() {
        game.apply(Command::Promote(Kind::Mine)).unwrap();
    }
    game.set_stock(Cargo::Food, 2000);
    game.set_stock(Cargo::Stone, 2000);
    only_the_housed(&mut game);
    let stone_at = |g: &Game| {
        let b = g.buildings[mine as usize].as_ref().unwrap();
        let k = b.pose.upgrade_cost().iter().position(|&(c, _)| c == Cargo::Stone).unwrap();
        (b.up_goods[k] as u32, b.stored as u32)
    };
    game.buildings[mine as usize].as_mut().unwrap().stored = 30;
    game.apply(Command::Upgrade(mine)).unwrap();
    assert_eq!(stone_at(&game), (30, 0), "the yard's stone into it at once");
    let mut hauled = false;
    for _ in 0..2 * DAY_TICKS {
        run(&mut game, 1);
        hauled |= game.hauls.iter().any(|h| h.to == mine && h.cargo == Cargo::Stone);
        if stone_at(&game).0 >= 80 {
            break;
        }
    }
    assert!(!hauled, "no stone hauled to the quarry");
    assert_eq!(stone_at(&game).0, 80, "its stone dug into it in a town with stone to spare");
}

/// Two cottages side by side in a row are joined into a town house of five
/// households once the town is big enough (the owner, 2026-11-21): the
/// second's people move in with the first's; a cottage on its own stays.
#[test]
fn two_cottages_in_a_row_are_joined_into_a_town_house() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    // (Facing down the map, a row runs across it: ROW_PLOT apart.)
    let a = game.place_built(pose(Kind::House, 200.5, 300.5, 0.0, 1.0)).unwrap();
    let b = game.place_built(pose(Kind::House, 200.5 - ROW_PLOT, 300.5, 0.0, 1.0)).unwrap();
    let lone = game.place_built(pose(Kind::House, 330.5, 300.5, 0.0, 1.0)).unwrap();
    game.add_settlers(TOWN_HOUSE_PEOPLE as _);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 500);
    let homes = |g: &Game| g.npcs.iter().filter(|n| n.home != NONE).count();
    run(&mut game, DAY_TICKS);
    let housed = homes(&game);
    let mut joined = false;
    for _ in 0..6 {
        run(&mut game, DAY_TICKS);
        if game.buildings[a as usize].as_ref().is_some_and(|h| h.kind() == Kind::TownHouse) {
            joined = true;
            break;
        }
    }
    assert!(joined, "the two cottages should have been joined");
    assert!(game.buildings[b as usize].as_ref().is_none_or(|h| h.kind() != Kind::House || (h.pose.x - (200.5 - ROW_PLOT)).abs() > 1.0), "the second cottage is gone");
    assert_eq!(game.buildings[lone as usize].as_ref().unwrap().kind(), Kind::House, "a cottage on its own stays");
    assert_eq!(Kind::TownHouse.beds().0, 25);
    assert!(homes(&game) >= housed, "nobody lost a home: {} before, {} after", housed, homes(&game));
}

/// The pair of cottages at the end of a row is joined into a town house
/// turned across the row's end, its door out of the block (the owner,
/// 2026-11-29: "3x2 with a corner building rotated 90 deg ish (close
/// enough, slightly off)"): on the end cottage's plot, a quarter turn and
/// two to five degrees; the row's other pair is joined as it stands - one
/// turned to a block.
#[test]
fn the_end_pair_of_a_row_is_joined_into_a_town_house_turned_across_it() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    // (Facing down the map, a row runs across it: wall to wall, 20 apart.)
    for k in 0..4 {
        game.place_built(pose(Kind::House, 200.5 + 20.0 * k as f32, 300.5, 0.0, 1.0)).unwrap();
    }
    game.add_settlers(TOWN_HOUSE_PEOPLE as _);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 500);
    let town_houses = |g: &Game| g.buildings.iter().flatten().filter(|b| b.kind() == Kind::TownHouse).map(|b| b.pose).collect::<Vec<_>>();
    for _ in 0..14 {
        run(&mut game, DAY_TICKS);
        if town_houses(&game).len() == 2 {
            break;
        }
    }
    let mut homes = town_houses(&game);
    assert_eq!(homes.len(), 2, "both pairs joined");
    homes.sort_by(|a, b| a.x.total_cmp(&b.x));
    let (turned, straight) = (homes[0], homes[1]);
    // Across the row's west end: on the end cottage's plot, its door west.
    assert!(turned.dx < -0.99 && (0.03..0.1).contains(&turned.dy.abs()), "a quarter turn and a little, facing out of the row: ({}, {})", turned.dx, turned.dy);
    assert!((turned.x - 200.5).abs() <= 1.0 && (turned.y - 292.0).abs() <= 1.0, "across the end cottage's plot: ({}, {})", turned.x, turned.y);
    assert!((straight.x - 250.5).abs() <= 1.0 && (straight.y - 300.5).abs() <= 1.0 && straight.dy > 0.99, "the other pair joined as it stood: ({}, {}) facing ({}, {})", straight.x, straight.y, straight.dx, straight.dy);
    assert!(game.buildings.iter().flatten().all(|b| b.kind() != Kind::House), "no cottage left");
    assert!(game.npcs.iter().filter(|n| n.home != NONE).count() >= 16, "the households still housed");
}

/// The spinner spins yarn in summer as in winter - wool first, then hemp -
/// and the farmers spin no more in winter (the owner, 2026-11-29).
#[test]
fn a_spinner_spins_wool_then_hemp_and_the_farmers_no_more() {
    let town = |season: u64, spinner: bool| {
        let mut game = bare_game(9);
        game.clock.tick = season * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        for x in [200.0, 230.0, 290.0] {
            game.place_built(pose(Kind::House, x, 320.0, 0.0, -1.0)).unwrap();
        }
        game.place_built(pose(Kind::Farm, 380.0, 256.0, -1.0, 0.0)).unwrap();
        let at = spinner.then(|| game.place_built(pose(Kind::Spinner, 256.0, 160.0, 0.0, 1.0)).unwrap());
        game.set_stock(Cargo::Food, 5000);
        // (Room left in the hall's one yard for the yarn.)
        game.set_stock(Cargo::Wood, 300);
        (game, at)
    };
    let spun = |game: &Game, at: Option<u16>| game.yarn + at.map_or(0, |i| game.buildings[i as usize].as_ref().unwrap().stored as u32);
    // Summer: wool spun first.
    let (mut game, at) = town(1, true);
    game.set_stock(Cargo::Wool, 8);
    game.set_stock(Cargo::Hemp, 40);
    run(&mut game, DAY_TICKS);
    assert!(spun(&game, at) > 0 && game.wool < 8, "wool spun in summer: {} yarn, {} wool left", spun(&game, at), game.wool);
    // Then hemp.
    run(&mut game, DAY_TICKS);
    assert!(game.hemp < 40, "then hemp: {} left", game.hemp);
    // Winter, with no spinner: the farmers leave the hemp alone.
    let (mut game, at) = town(3, false);
    game.set_stock(Cargo::Hemp, 40);
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!((spun(&game, at), game.hemp), (0, 40), "no yarn from the farm");
}

/// A bridge dragged across a river (the owner, 2026-12-06) lies from bank
/// to bank, BRIDGE_ONTO_LAND (6) px onto each past the water (3 until
/// 2026-11-27), both corners of each end on the land: the same bridge
/// wherever the drag is let go along the line - far up a bank, or in the
/// water - and square across or askew. 17 px wide; its wood by its length.
#[test]
fn a_dragged_bridge_lands_on_both_banks() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 246..266 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 2);
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, 120.0, 400.0, 1.0, 0.0)).unwrap();
    let across = |a: (f32, f32), b: (f32, f32)| game.bridge_across(a, b).map_err(|(_, why)| why).expect("a bridge");
    let p = across((200.0, 256.5), (300.0, 256.5));
    // (20 px of water, then the land.)
    assert_eq!((p.span, p.long()), (10 + BRIDGE_ONTO_LAND, 2 * (10 + BRIDGE_ONTO_LAND) as u32), "half its length: the water and {BRIDGE_ONTO_LAND} px of land");
    for (a, b) in [((150.0, 256.5), (380.0, 256.5)), ((256.0, 256.5), (300.0, 256.5)), ((256.0, 256.5), (250.0, 256.5)), ((300.0, 256.5), (200.0, 256.5))] {
        let q = across(a, b);
        assert_eq!((q.x, q.y, q.span, q.dx.abs()), (p.x, p.y, p.span, 1.0), "let go at {a:?} and {b:?}");
    }
    // Askew, its corners on the banks too.
    let q = across((200.0, 230.0), (310.0, 280.0));
    for (u, v) in [(-BRIDGE_HALF_WIDE + 0.5, q.front() - 0.5), (BRIDGE_HALF_WIDE - 0.5, q.front() - 0.5), (-BRIDGE_HALF_WIDE + 0.5, 0.5 - q.front()), (BRIDGE_HALF_WIDE - 0.5, 0.5 - q.front())] {
        let (x, y) = q.world(u, v);
        assert!(!is_water(game.world.ground[y as usize * 512 + x as usize]), "a corner in the water at {:?}", (x, y));
    }
    game.check_place(&q).expect("it can be built");
    // It takes a wood a pixel of its length; built, its deck and rails are
    // 17 px wide (25 for an afternoon), a lantern at each corner.
    assert_eq!(p.build_costs()[0], (Cargo::Wood, p.long() * BRIDGE_WOOD_A_PX));
    game.place_built(p).unwrap();
    // (Across it 2 px from its middle: between its rails' posts, off its pier.)
    let x = (p.x + 2.0 * p.dx) as usize;
    let wide = (230..290).filter(|&y| is_bridge(game.world.cover[y * 512 + x])).count();
    assert_eq!(wide, 17, "its width");
    let lit = |&(x, y): &(f32, f32)| game.world.cover[y as usize * 512 + x as usize] == M_LANTERN;
    assert!(p.bridge_lanterns().iter().all(lit), "its lanterns");
    // Piers beside it, in the water.
    let beside = |&(x, y): &(usize, usize)| {
        let (u, v) = p.local(x as f32 + 0.5, y as f32 + 0.5);
        u.abs() > BRIDGE_HALF_WIDE && v.abs() < p.front() - 3.0 && game.world.cover[y * 512 + x] == M_STAKE
    };
    let piers: Vec<(usize, usize)> = (200..320).flat_map(|x| (220..300).map(move |y| (x, y))).filter(beside).collect();
    assert!(!piers.is_empty() && piers.iter().all(|&(x, y)| is_water(game.world.ground[y * 512 + x])), "piers in the water: {piers:?}");
    // No water on the line, no bridge.
    assert!(game.bridge_across((100.0, 100.5), (200.0, 100.5)).is_err());
}

/// A bridge may cross a stream (the owner, 2026-12-06), and it counts as a
/// road: cheaper to cross than wading the stream beside it.
#[test]
fn a_bridge_crosses_a_stream_and_is_walked() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 255..258 {
            world.ground[y * 512 + x] = G_DITCH;
        }
    }
    let mut game = Game::with_world(world, 2);
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, 120.0, 400.0, 1.0, 0.0)).unwrap();
    let p = game.bridge_across((230.0, 256.5), (280.0, 256.5)).map_err(|(_, why)| why).expect("a bridge over the stream");
    game.place_built(p).unwrap();
    let (on, beside) = (game.nav.cost_at(256 / CELL as i32, 256 / CELL as i32), game.nav.cost_at(256 / CELL as i32, 300 / CELL as i32));
    assert_eq!(on as u32, COST_BRIDGE, "on the bridge");
    assert!(on < beside, "the bridge {on} cheaper than wading {beside}");
}

/// A wooden bridge upgraded to stone (the owner, 2026-12-06): its stone by
/// length and the bricks carried to it, worked in by the builders while it
/// stays open; then its deck is flagstones, walked at a stone road's pace,
/// and the search still knows it for a bridge.
#[test]
fn a_bridge_upgraded_to_stone_is_walked_faster() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 240..270 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [180.0, 210.0, 300.0, 330.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let p = game.bridge_across((220.0, 256.5), (300.0, 256.5)).map_err(|(_, why)| why).expect("a bridge over the river");
    let i = game.place_built(p).unwrap();
    let mid = 256 * 512 + p.x as usize;
    let wood = game.world.pace_at(mid);
    assert_eq!(p.upgrade_cost(), vec![(Cargo::Stone, p.long() * BRIDGE_STONE_A_PX), (Cargo::RoofTiles, UPGRADE_BRICKS)]);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    game.add_settlers(8);
    game.set_stock(Cargo::Stone, 200);
    game.set_stock(Cargo::RoofTiles, 100);
    game.apply(Command::Upgrade(i)).unwrap();
    let mut days = 0;
    while !game.buildings[i as usize].as_ref().unwrap().upgraded {
        assert!(days < 6, "upgraded within six days: {:?}", game.buildings[i as usize].as_ref().map(|b| (b.up_goods, b.up_work, b.builders)));
        assert!(is_bridge(game.world.cover[mid]), "open while it is upgraded");
        run(&mut game, DAY_TICKS);
        days += 1;
    }
    assert!(game.stock(Cargo::Stone) <= 200 - p.long() && game.stock(Cargo::RoofTiles) <= 100 - UPGRADE_BRICKS, "its stone and bricks used");
    assert!(stone_deck(game.world.cover[mid]), "a stone deck: {}", game.world.cover[mid]);
    let stone = game.world.pace_at(mid);
    assert!(stone > wood, "walked faster: {stone} to the wood's {wood}");
    assert_eq!(game.nav.cost_at(p.x as i32 / CELL as i32, 256 / CELL as i32) as u32, COST_BRIDGE, "still a bridge to the search");
}

/// A river can only be crossed where there is a bridge - and once one is
/// built, the way is open.
#[test]
fn a_bridge_opens_the_way_across() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 240..258 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 2);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    let across = |game: &Game| {
        let n = game.nav.n;
        build_field(&game.nav.cost, n, (10, 64), None).reaches(400.0, 256.0)
    };
    assert!(!across(&game), "the river should be in the way");
    assert!(game.place(pose(Kind::Bridge, 120.0, 400.0, 1.0, 0.0)).is_err(), "a bridge must cross water");
    game.place_built(pose(Kind::Bridge, 249.0, 300.5, 1.0, 0.0)).unwrap();
    assert!(across(&game), "the bridge should open the way");
}

/// Two adults with a house of their own and food in store have children, who
/// grow up without working. (A year since 2026-12-07, two till then, for a
/// quicker test run: four born in it, the first in its first four days and
/// grown by its end.)
#[test]
fn households_have_children() {
    let mut game = bare_game(6);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 320.0), (256.0, 320.0), (312.0, 320.0), (200.0, 190.0), (256.0, 190.0), (312.0, 190.0), (150.0, 256.0), (360.0, 256.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 100_000);
    run(&mut game, YEAR_DAYS * DAY_TICKS);
    assert!(game.born > 0, "eight households should have had a child in a year");
    for house in game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House) {
        assert!(house.residents <= HOUSE_CAPACITY);
    }
    let day = game.clock.day();
    for (i, grown) in game.adults_by_home().iter().enumerate() {
        assert!(*grown <= HOUSE_ADULTS, "house {i} holds {grown} adults");
    }
    assert!(game.npcs.iter().filter(|n| !n.adult(day)).all(|n| n.job == NONE), "children do not work");
}

/// Routes go around buildings, and a newcomer at the edge of the map reaches
/// the town hall.
#[test]
fn people_find_their_way() {
    let mut game = bare_game(3);
    let hall = game.place_built(pose(Kind::TownHall, 110.0, 256.0, 1.0, 0.0)).unwrap();
    // A house standing askew, squarely in the way.
    let obstacle = pose(Kind::House, 220.0, 256.0, 0.866, 0.5);
    game.place_built(obstacle).unwrap();
    // Let the flow fields be rebuilt around it.
    run(&mut game, NAV_INSTALL_DELAY as u32 + 5);

    let field = game.fields[hall as usize].as_ref().expect("the hall has a flow field");
    let start = (330.0, 256.0);
    let door = game.buildings[hall as usize].as_ref().unwrap().door_px();
    let mut path = Vec::new();
    assert!(game.nav.route(field, start, door, false, 1, ashenfort::config::STRAY, &mut path), "there is a way to the hall");
    let mut from = start;
    let mut length = 0.0;
    // (Ways are planned on 4-pixel cells: a corner may be clipped by a pixel
    // or two, but no more.)
    let through = |a: (f32, f32), b: (f32, f32)| {
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        (0..=(len * 2.0) as usize).any(|k| {
            let t = k as f32 / (len * 2.0).max(1.0);
            obstacle.contains(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, -2.0)
        })
    };
    for &to in &path {
        assert!(!through(from, to), "the route cuts through the house between {from:?} and {to:?}");
        length += ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
        from = to;
    }
    let straight = ((door.0 - start.0).powi(2) + (door.1 - start.1).powi(2)).sqrt();
    assert!(length < straight * 1.3, "the detour is too long: {length:.0} px for {straight:.0} px");

    game.spawn_immigrant(506.0, 40.0);
    let newcomer = game.npcs.last().expect("a newcomer at the edge of the map").id;
    assert_eq!(game.npcs.last().unwrap().state, State::Arrive);
    run(&mut game, 1200);
    let now = game.npcs.iter().find(|n| n.id == newcomer).expect("the newcomer is still alive");
    assert_ne!(now.state, State::Arrive, "the newcomer should have reached the hall");
}

/// The player only marks a site. Villagers build it, and then provide for
/// themselves: houses for the homeless, a farm to eat from.
#[test]
fn villagers_build_what_is_marked_and_what_they_lack() {
    let mut game = Game::with_world(World::blank(512), 4);
    let hall = game.place(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    assert!(!game.buildings[hall as usize].as_ref().unwrap().built, "a marked site is not yet a building");
    // (The 50 settlers it was set for: with the 35 of 2026-11-26 the food
    // lasts and no farm is wanted yet.)
    game.add_settlers(50 - START_SETTLERS);
    // (And the wood for a farm at its cost since 2026-11-26, a third more.)
    game.set_stock(Cargo::Wood, 600);
    run(&mut game, (GRACE_DAYS + 2) * DAY_TICKS);

    let built = |kind: Kind| game.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).count();
    assert_eq!(built(Kind::TownHall), 1, "the settlers should have built the hall");
    assert!(built(Kind::House) >= 1, "the homeless should have built themselves a house");
    assert!(game.buildings.iter().flatten().any(|b| b.kind() == Kind::Farm), "they should have founded a farm");
    assert!(game.npcs.iter().any(|n| n.home != NONE), "someone should have moved in");
}

/// A pasture fenced round a barn stops short of a house standing near:
/// the fence runs between them, never round the house (the owner,
/// 2026-11-20: an animal pen was put up over a house).
#[test]
fn a_pasture_is_never_fenced_round_a_house() {
    let mut world = World::blank(512);
    world.ground.fill(G_GRASS_DRY);
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [200.0, 230.0] {
        game.place_built(pose(Kind::House, 250.0, y, 1.0, 0.0)).unwrap();
    }
    let farm = game.place_built(pose(Kind::Farm, 350.0, 256.0, -1.0, 0.0)).unwrap();
    // A house 32 px off the barn, inside where the pasture would reach -
    // facing it, its garden behind, away from the barn.
    let house = game.place_built(pose(Kind::House, 350.0, 300.0, 0.0, -1.0)).unwrap();
    game.set_stock(Cargo::Wood, 200);
    run(&mut game, 6 * DAY_TICKS);
    let sweep = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap();
    assert!(sweep.crop >= CATTLE && sweep.fenced, "a fenced pasture");
    let h = game.buildings[house as usize].as_ref().unwrap();
    // Past the house, on from the barn, there is no fence: the ring ends
    // before it (since 2026-11-24 a lane short of it - at three pixels the
    // fence stood on the cell the house's door opens onto, and nobody could
    // walk in; here the barn's own wall closes the pasture on that side).
    let beyond = (100..220).map(|k| k as f32 / 100.0).map(|t| (350.0 + (h.pose.x - 350.0) * t, 256.0 + (h.pose.y - 256.0) * t)).any(|(x, y)| (-1..=1).any(|d| game.world.cover[game.world.idx((x as i32 + d) as usize, y as usize)] == C_FENCE));
    assert!(!beyond, "no fence on the far side of the house");
    // And its door is walked to from the hall.
    let nav = ashenfort::sim::nav::Nav::new(&game.world);
    let cell = |d: (u16, u16)| (d.0 as i32 / CELL as i32, d.1 as i32 / CELL as i32);
    let hall = game.buildings.iter().flatten().find(|b| b.kind() == Kind::TownHall).unwrap().door;
    let mut way = Vec::new();
    assert!(nav.search(cell(hall), cell(h.door), 50_000, &mut way) == ashenfort::sim::nav::Search::Found, "the house's door is open to the town, no fence before it");
}

/// On poor grazing land a farm chooses by itself to keep animals: the farmers
/// fence a pasture, which costs wood, and a herd grows inside and gives food.
#[test]
fn poor_land_becomes_fenced_pasture() {
    let mut world = World::blank(512);
    world.ground.fill(G_GRASS_DRY);
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [200.0, 230.0, 290.0] {
        game.place_built(pose(Kind::House, 250.0, y, 1.0, 0.0)).unwrap();
    }
    let farm = game.place_built(pose(Kind::Farm, 350.0, 256.0, -1.0, 0.0)).unwrap();
    game.set_stock(Cargo::Wood, 200);
    run(&mut game, 6 * DAY_TICKS);

    let sweep = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap();
    assert!(sweep.crop >= CATTLE, "poor soil should be grazed, not sown ({})", FARM_NAMES[sweep.crop as usize]);
    assert!(sweep.fenced, "the farmers should have closed the fence");
    assert!(sweep.herd >= 2, "there should be animals in the pasture");
    let fence = game.world.cover.iter().filter(|&&c| c == C_FENCE).count();
    assert!(fence > 150, "a fence should ring the pasture ({fence} pixels)");
    assert!(game.wood < 200, "the fence should have cost wood");

    // The animals give meat every day, and it is carried to the store (where
    // it is the first thing eaten, so watch for it arriving).
    let mut most_meat_in_store = 0;
    for _ in 0..8 * DAY_TICKS / 100 {
        run(&mut game, 100);
        most_meat_in_store = most_meat_in_store.max(game.meat);
    }
    assert!(most_meat_in_store > 0, "the herd's meat should have been carried to the store");
}

/// Forest is the land's default state: a patch cut bare grows trees again by
/// itself when it is left alone - slowly, from saplings.
#[test]
fn forest_grows_back() {
    let mut game = Game::new(512, 11);
    let size = game.world.size;
    // The most wooded 64-pixel block on the map.
    let trees_in = |game: &Game, bx: usize, by: usize| {
        (by..by + 64).flat_map(|y| (bx..bx + 64).map(move |x| (x, y))).filter(|&(x, y)| game.world.canopy[y * size + x] != 0).count()
    };
    let (bx, by) = (0..size / 64)
        .flat_map(|j| (0..size / 64).map(move |i| (i * 64, j * 64)))
        .max_by_key(|&(bx, by)| trees_in(&game, bx, by))
        .unwrap();
    assert!(trees_in(&game, bx, by) > 3000, "the map should have dense forest somewhere");
    for y in by..by + 64 {
        for x in bx..bx + 64 {
            game.world.canopy[y * size + x] = 0;
        }
    }
    run(&mut game, YEAR_DAYS * DAY_TICKS);
    let young = trees_in(&game, bx, by);
    assert!(young > 20, "a year on, saplings should be up ({young} pixels of canopy)");
    run(&mut game, 2 * YEAR_DAYS * DAY_TICKS);
    let regrown = trees_in(&game, bx, by);
    assert!(regrown > young * 2, "they should keep growing into trees ({young} then {regrown} pixels)");
}

/// The same seed and the same actions give exactly the same world, although
/// flow fields are built on other threads.
#[test]
fn simulation_is_deterministic() {
    let play = || {
        let mut game = Game::new(512, 7);
        build_village(&mut game, 256.0, 256.0);
        run(&mut game, 3000);
        (game.checksum(), game.npcs.len())
    };
    let (a, b) = (play(), play());
    assert!(a.1 > 0, "the village should have people in it");
    assert_eq!(a, b);
}

/// A dock's boats go out as far as DOCK_REACH from the tip of the pier: they
/// catch in water two regions off, beyond the squares around the dock itself.
#[test]
fn boats_fish_far_out() {
    // A lake across the south of the map; the dock's pier reaches into it.
    let mut world = World::blank(512);
    for y in 330..512 {
        for x in 0..512 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let dock = game.place_built(pose(Kind::Dock, 256.0, 318.0, 0.0, -1.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 20);
    // Fish only in the water two regions west of the pier's region.
    let per_row = 512 / GAME_REGION;
    let far = 3 * per_row;
    for r in 0..game.shoals.len() {
        game.shoals[r] = if r == far { FISH_MAX } else { 0.0 };
    }
    run(&mut game, DAY_TICKS * 9 / 10);
    assert!(game.shoals[far] < FISH_MAX, "the fishers should have fished the far water");
    let at = game.buildings[dock as usize].as_ref().unwrap().fishing_at;
    assert!(at.0 < GAME_REGION as f32 && at.1 >= 3.0 * GAME_REGION as f32, "the boats should be out on that water, not at {at:?}");
}

/// A new village does not all crowd round the hall: some settlers start on
/// houses, a fire pit and a woodcutter's. (No more than a quarter felled
/// trees until 2026-11-20, when the owner lifted the cap for free hands with
/// nothing else to do.)
#[test]
fn settlers_spread_out_at_the_start() {
    let mut world = World::blank(512);
    for y in (40..470).step_by(6) {
        for x in (380..490).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 10);
    let hall = game.place(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.plan_by_hall();
    let (mut most_fellers, mut most_people) = (0, 0);
    let mut elsewhere = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        most_fellers = most_fellers.max(game.fellers);
        most_people = most_people.max(game.npcs.len());
        let building_elsewhere = game.npcs.iter().filter(|n| matches!(n.state, State::Build | State::ToBuild) && n.site != hall && n.site != NONE).count();
        elsewhere = elsewhere.max(building_elsewhere);
    }
    let others = game.buildings.iter().flatten().filter(|b| matches!(b.kind(), Kind::House | Kind::FirePit | Kind::Woodcutter)).count();
    assert!(others >= 3, "the settlers should have marked out houses, a fire pit and a woodcutter's ({others})");
    assert!(elsewhere > 0, "some settlers should build something besides the hall");
}

/// Two farms side by side share the land between them, each sowing what lies
/// nearest its barn - so both still sow a full field, reaching further out.
#[test]
fn farms_side_by_side_share_the_land() {
    let mut game = bare_game(11);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0, 390.0, 420.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let a = game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
    // (Far enough apart for a silo or shed behind the first.)
    let b = game.place_built(pose(Kind::Farm, 370.0, 256.0, -1.0, 0.0)).unwrap();
    let (_, radius) = game.farm_land(330.0, 256.0, Some(a));
    assert!(radius > FIELD_RADIUS, "a farm with a neighbour reaches further ({radius})");
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 100_000);
    // The most that stood in the fields at once, before the reaping began.
    let mut crops = 0;
    for tick in 0..(YEAR_TICKS as f32 * 0.4) as u32 {
        game.tick();
        if tick % 600 == 0 {
            crops = crops.max(game.world.cover.iter().filter(|&&c| is_crop(c)).count() as u32);
        }
    }
    let sown = |i: u16| game.buildings[i as usize].as_ref().unwrap().sweep.as_ref().unwrap().sown;
    assert_eq!((sown(a), sown(b)), (FIELD_CAP, FIELD_CAP), "both farms should sow a full field");
    // (Less the few in a hundred trampled by the paths worn across the fields.)
    assert!(crops * 100 >= 2 * FIELD_CAP * 90, "two full fields, none counted twice ({crops} pixels)");
}

/// A farm short of land - built after the sowing, its land mostly forest -
/// clears it in autumn and winter for next year's field: its farmers fell
/// the trees as foresters do, tree by tree - down, cut up - and mine the
/// loose stones on it (the owner, 2026-11-26), with extra hands while it
/// clears, till its land has room for a full field (the stones beyond that
/// left for its tidying, `a_farm_tidies_its_field_in_its_down_time`). Built so with grass
/// enough round it - a strip of forest east of the barn - its farmers fell
/// nothing (since 2026-11-30, the owner: "clear only if land is short";
/// it cleared that strip all winter before).
#[test]
fn farms_clear_forest_off_season() {
    for short in [true, false] {
        let mut world = World::blank(512);
        let spots = [(220.5f32, 220.5f32), (220.5, 290.5), (205.5, 256.5)];
        let (xs, ys) = if short { (200..340, 150..365) } else { (300..340, 190..330) };
        for y in ys.step_by(5) {
            for x in xs.clone().step_by(5) {
                // (The stones in the open: a tree felled over one hid it.)
                if spots.iter().all(|&(sx, sy)| (sx - x as f32).hypot(sy - y as f32) > 9.0) {
                    world.plant(x as f32, y as f32, 4.0);
                }
            }
        }
        // (Seed 13 since 2026-12-02: with the children's chores gone the
        // dice fall otherwise, and on 12 no stone was through by the end.)
        let mut game = Game::with_world(world, 13);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, 80.0, y, 1.0, 0.0)).unwrap();
        }
        game.add_settlers(8);
        game.set_stock(Cargo::Food, 100_000);
        game.clock.tick = (YEAR_TICKS as f32 * 0.45) as u64;
        let farm = game.place_built(pose(Kind::Farm, 256.0, 256.0, 1.0, 0.0)).unwrap();
        // Loose stones on its land west of the barn.
        let stones: Vec<usize> = spots.iter().map(|&(x, y)| {
            assert!(game.world.lay_stone(x, y, 2));
            game.world.stone_at(x as i32, y as i32).unwrap()
        }).collect();
        game.set_stock(Cargo::Stone, 100);
        // (With grass enough: wood in store, so nobody fells for the stores.)
        if !short {
            game.set_stock(Cargo::Wood, 100_000);
        }
        // The ground its land has to sow: arable, open, nothing on it.
        let room = |game: &Game| (256 - FIELD_RADIUS..256 + FIELD_RADIUS).flat_map(|y| (256 - FIELD_RADIUS..256 + FIELD_RADIUS).map(move |x| (x, y))).filter(|&(x, y)| {
            let i = game.world.idx(x as usize, y as usize);
            (x as f32 - 256.0).hypot(y as f32 - 256.0) < FIELD_RADIUS as f32 && is_arable(game.world.ground[i]) && game.world.canopy[i] == 0 && game.world.cover[i] == C_NONE
        }).count() as u32;
        let (before, wood) = (room(&game), game.wood);
        // (The stock is the measure while the trees come in; houses burn
        // wood all winter after.)
        let (mut most, mut felling, mut mining, mut hands) = (wood, false, false, 0);
        for _ in 0..(YEAR_TICKS as f32 * 0.5) as u32 {
            game.tick();
            most = most.max(game.wood + game.buildings[farm as usize].as_ref().unwrap().felled as u32);
            let farmers = game.npcs.iter().filter(|n| n.job == farm);
            felling |= farmers.clone().any(|n| matches!(n.state, State::Chop | State::Buck));
            mining |= farmers.clone().any(|n| matches!(n.state, State::ToStones | State::Stones));
            if game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().is_some_and(|s| s.task == ashenfort::sim::sweep::Task::Clear) {
                hands = hands.max(game.buildings[farm as usize].as_ref().unwrap().workers);
            }
        }
        if !short {
            assert!(before >= FIELD_CAP && !felling, "grass enough for a full field ({before} px): its farmers fell nothing");
            continue;
        }
        assert!(before < FIELD_CAP / 2, "its land mostly forest: {before} px open");
        assert!(room(&game) >= FIELD_CAP * 9 / 10, "cleared till its land has room for a full field ({before} -> {} px)", room(&game));
        assert!(most > wood, "the felled trees are carried in, wood for the village ({wood} -> at most {most})");
        assert!(felling, "its farmers fell and cut up the trees");
        // (Not every stone: it stops once its land has room, and those
        // further out wait for its down-time tidying once the field is sown.)
        assert!(mining && stones.iter().any(|&c| game.world.stone(c).is_none()), "and mine the stones on its land");
        assert!(hands > Kind::Farm.jobs(), "extra hands while it clears: {hands}");
    }
}

/// A farm in thick forest, with a forester's hut near by: woods all round
/// the barn at (300, 256), a hall with houses in the open to the west.
fn forest_farm(people: u32) -> (Game, u16, u16) {
    let mut world = World::blank(512);
    for y in (20..492).step_by(6) {
        for x in (210..492).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 12);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 100.0, 256.0, 1.0, 0.0)).unwrap();
    for (k, y) in [130.0, 160.0, 190.0, 320.0, 350.0, 380.0, 410.0, 100.0].into_iter().enumerate() {
        game.place_built(pose(Kind::House, if k % 2 == 0 { 60.0 } else { 150.0 }, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(people);
    game.set_stock(Cargo::Food, 100_000);
    let farm = game.place_built(pose(Kind::Farm, 300.0, 256.0, -1.0, 0.0)).unwrap();
    let hut = game.place_built(pose(Kind::Woodcutter, 200.0, 180.0, 1.0, 0.0)).unwrap();
    (game, farm, hut)
}

/// A town of eight houses round its hall at (100, 256) on a 512 px map,
/// its stores full of food, wood and stone (so nobody fells or gathers for
/// them), the ground east of `edge` turned to `ground` or planted thick with
/// trees; a farm at `farm`, its barn facing `face`.
fn edge_farm(edge: usize, rock: bool, farm: (f32, f32), face: f32) -> (Game, u16) {
    let mut world = World::blank(512);
    for y in (if rock { 0..512 } else { 20..492 }).step_by(if rock { 1 } else { 6 }) {
        for x in (edge..if rock { 512 } else { 492 }).step_by(if rock { 1 } else { 6 }) {
            if rock {
                let i = world.idx(x, y);
                world.ground[i] = G_ROCK;
            } else {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
    }
    let mut game = Game::with_world(world, 12);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 100.0, 256.0, 1.0, 0.0)).unwrap();
    for (k, y) in [130.0, 160.0, 190.0, 320.0, 350.0, 380.0, 410.0, 100.0].into_iter().enumerate() {
        game.place_built(pose(Kind::House, if k % 2 == 0 { 60.0 } else { 150.0 }, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(16);
    // (Nobody else comes: newcomers' tents in the forest would fell it too.)
    game.settlers_due = -1000.0;
    for (c, n) in [(Cargo::Food, 100_000), (Cargo::Wood, 100_000), (Cargo::Stone, 100_000)] {
        game.set_stock(c, n);
    }
    let f = game.place_built(pose(Kind::Farm, farm.0, farm.1, face, 0.0)).unwrap();
    (game, f)
}

/// A farm at the edge of a forest, open grass the other side (the owner,
/// 2026-11-30: "if a farm is placed beside a forest and have open farmland
/// to the side will it build the farm land on the open grassland or cut
/// down trees?"): its first full field is nine tenths and more on the
/// grass, and by the end of its first summer its own hands have felled less
/// than a tenth of the forest within its reach - the trees close by the
/// barn (FIELD_CLEAR_NEAR). It is not short of land before its first
/// sowing (`Sweep::short_of_land`).
#[test]
fn a_farm_by_a_forest_sows_the_grass() {
    let (mut game, farm) = edge_farm(300, false, (280.0, 256.0), -1.0);
    let in_reach = |g: &Game| (0..512usize).flat_map(|y| (300..512usize).map(move |x| (x, y))).filter(|&(x, y)| (x as f32 - 280.0).hypot(y as f32 - 256.0) < FIELD_RADIUS as f32 && g.world.canopy[g.world.idx(x, y)] != 0).count();
    let crops = |g: &Game, forest: bool| (0..512usize).flat_map(|y| (0..512usize).map(move |x| (x, y))).filter(|&(x, y)| (x >= 300) == forest && is_crop(g.world.cover[g.world.idx(x, y)])).count();
    let trees = in_reach(&game);
    let mut first = None;
    for _ in 0..YEAR_TICKS / 2 {
        game.tick();
        let sown = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap().sown;
        if first.is_none() && sown >= FIELD_CAP * 9 / 10 {
            first = Some((crops(&game, false), crops(&game, true)));
        }
    }
    let (grass, forest) = first.expect("a full field in its first spring");
    assert!(grass >= 9 * (grass + forest) / 10, "its field on the grass: {grass} px, {forest} in the forest");
    let felled = trees - in_reach(&game);
    assert!(felled < trees / 10, "little of the forest felled: {felled} px of {trees}");
}

/// A farm whose barn stands on bare rock 20 px from the grass (the owner,
/// 2026-11-30: "if on the side of a mountain with grassland, will it still
/// build same size farm on the grassland even if the farm building is on
/// the stone?"): its field crosses the rock and is sown on the grass - nine
/// tenths and more of the arable ground within its reach (it sowed none
/// before) - and reaped there.
#[test]
fn a_farm_on_rock_sows_the_grass_beyond() {
    let (mut game, farm) = edge_farm(300, true, (320.0, 256.0), -1.0);
    let arable = (0..512usize).flat_map(|y| (0..512usize).map(move |x| (x, y))).filter(|&(x, y)| (x as f32 - 320.0).hypot(y as f32 - 256.0) < FIELD_RADIUS as f32 && is_arable(game.world.ground[game.world.idx(x, y)])).count() as u32;
    let (mut sown, mut reaped) = (0, 0);
    for _ in 0..3 * (YEAR_TICKS / 4) {
        game.tick();
        sown = sown.max(game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap().sown);
        reaped = reaped.max((0..512usize).flat_map(|y| (0..300usize).map(move |x| (x, y))).filter(|&(x, y)| game.world.cover[game.world.idx(x, y)] == C_STUBBLE).count());
    }
    assert!(sown >= arable.min(FIELD_CAP) * 9 / 10, "the grass within reach sown: {sown} px of {arable}");
    assert!(reaped as u32 >= sown / 2, "and reaped: {reaped} px of stubble");
}

/// A farm tidies its field in its down time (the owner, 2026-11-30: "allow
/// farmers to clear forest and stones from its field when the farm is sown
/// as well, then next year it will have a better layout"): its field sown
/// round clumps of trees and loose stones, its own hands fell the clumps
/// standing within it and gather the stones there by the end of spring;
/// those beyond the field stand and lie as they were.
#[test]
fn a_farm_tidies_its_field_in_its_down_time() {
    let mut world = World::blank(512);
    let inside = [(330.0, 256.0), (270.0, 230.0), (320.0, 210.0)];
    let outside = [(420.0, 256.0), (300.0, 380.0)];
    for &(x, y) in inside.iter().chain(&outside) {
        for (dx, dy) in [(0.0, 0.0), (5.0, 2.0), (-3.0, 5.0)] {
            world.plant(x + dx, y + dy, 3.0);
        }
    }
    let (stones_in, stones_out) = ([(285.5, 275.5), (300.5, 222.5)], [(430.5, 300.5)]);
    for &(x, y) in stones_in.iter().chain(&stones_out) {
        assert!(world.lay_stone(x, y, 3));
    }
    let mut game = Game::with_world(world, 12);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 100.0, 256.0, 1.0, 0.0)).unwrap();
    for (k, y) in [130.0, 160.0, 190.0, 320.0, 350.0, 380.0, 410.0, 100.0].into_iter().enumerate() {
        game.place_built(pose(Kind::House, if k % 2 == 0 { 60.0 } else { 150.0 }, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(16);
    for (c, n) in [(Cargo::Food, 100_000), (Cargo::Wood, 100_000), (Cargo::Stone, 100_000)] {
        game.set_stock(c, n);
    }
    game.place_built(pose(Kind::Farm, 300.0, 256.0, -1.0, 0.0)).unwrap();
    let trees = |g: &Game, (x, y): (f32, f32)| (-4..=8).flat_map(|dy| (-6..=8).map(move |dx| (dx, dy))).filter(|&(dx, dy)| g.world.canopy[g.world.idx((x as i32 + dx) as usize, (y as i32 + dy) as usize)] != 0).count();
    let stone = |g: &Game, (x, y): (f32, f32)| g.world.cover[g.world.idx(x as usize, y as usize)] == C_STONES;
    let before: Vec<usize> = outside.iter().map(|&c| trees(&game, c)).collect();
    run(&mut game, YEAR_TICKS / 4);
    assert!(inside.iter().all(|&c| trees(&game, c) == 0), "the clumps within the field felled: {:?}", inside.map(|c| trees(&game, c)));
    assert!(stones_in.iter().all(|&s| !stone(&game, s)), "the stones within it gathered");
    assert_eq!(outside.iter().map(|&c| trees(&game, c)).collect::<Vec<_>>(), before, "the clumps beyond it standing");
    assert!(stones_out.iter().all(|&s| stone(&game, s)), "the stone beyond it lying");
}

/// A farm in thick forest has a full field in its second spring (the owner,
/// 2026-11-28: "forest farms get a few more hands to clear the forest").
/// Till then it sowed 3,400 to 4,100 px of the 7,200 there, and 5,000 in its
/// third: a tree was counted cleared when a hand was sent to it, felled or
/// not, so a few tries made a full field of it and the clearing stopped; the
/// hands sent from the barn's door to a tree behind the barn stopped at its
/// wall; and four helpers were all it had.
#[test]
fn a_forest_farm_has_a_full_field_in_its_second_spring() {
    let (mut game, farm, _) = forest_farm(8);
    let mut hands = 0;
    for _ in 0..YEAR_TICKS + 8 * DAY_TICKS {
        game.tick();
        hands = hands.max(game.buildings[farm as usize].as_ref().unwrap().workers);
    }
    let sown = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap().sown;
    assert!(sown >= FIELD_CAP * 9 / 10, "a full field in its second spring: {sown} px sown of {FIELD_CAP}");
    assert_eq!(hands, Kind::Farm.jobs() + FARM_CLEARERS, "more hands while there is forest to fell");
}

/// Whoever fells for the stores fells first on the land of a farm short of
/// room (the owner, 2026-11-28): a forester from the hut goes to a tree on
/// the farm's land, and plants nothing there again.
#[test]
fn foresters_fell_on_a_forest_farms_land_first() {
    let (mut game, _, hut) = forest_farm(16);
    let on_land = |n: &ashenfort::sim::npc::Npc| matches!(n.state, State::ToSpot | State::Chop | State::Buck) && (n.tx - 300.0).hypot(n.ty - 256.0) < FIELD_RADIUS as f32;
    let mut forester = false;
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        forester |= game.npcs.iter().any(|n| n.job == hut && on_land(n));
    }
    assert!(forester, "a forester fells on the farm's land");
    let trail = &game.buildings[hut as usize].as_ref().unwrap().trail;
    assert!(trail.iter().all(|&(x, y)| (x as f32 - 300.0).hypot(y as f32 - 256.0) >= FIELD_RADIUS as f32), "nothing to plant again on the farm's land: {trail:?}");
}

/// How many loose stones the stone map holds.
fn stones_on_map(game: &Game) -> usize {
    (0..game.world.stones.len()).filter(|&c| game.world.stone(c).is_some()).count()
}

/// Loose stones lying about are mined by villagers with nothing better to
/// do, each whole in one trip, carried to the stores, and do not come back.
#[test]
fn loose_stones_are_gathered_once() {
    let mut game = bare_game(13);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 300);
    // Eight stones of five east of the hall: forty units.
    for k in 0..8 {
        assert!(game.world.lay_stone(300.5 + 15.0 * (k % 4) as f32, 240.5 + 15.0 * (k / 4) as f32, 5));
    }
    assert_eq!(stones_on_map(&game), 8);
    // (No stone roads: every stone stays in store.)
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!(stones_on_map(&game), 0, "every stone should have been mined");
    assert!(game.stone >= 35, "the stones should be in store ({})", game.stone);
    run(&mut game, DAY_TICKS);
    assert!(!game.world.cover.contains(&C_STONES), "loose stones do not come back");
}

/// Under STONE_KEEP in store, idle hands mine stone before they fell trees
/// for wood, however short of wood - STONE_HANDS of them, the rest felling
/// (the owner, 2026-11-27: not everyone); over it, the trees come first (the
/// owner, 2026-11-26: "always try to keep 20").
#[test]
fn twenty_stone_are_kept_before_anything_else() {
    let busy = |stone: u32| {
        let mut game = bare_game(14);
        game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
        }
        game.add_settlers(8);
        game.set_stock(Cargo::Food, 100_000);
        game.set_stock(Cargo::Wood, 0);
        game.set_stock(Cargo::Stone, stone);
        // (Trees enough for every free hand: one with none to fell goes on
        // to the stones, wood wanted or not.)
        for k in 0..80 {
            game.world.plant(290.0 + (k % 16) as f32 * 9.0, 180.0 + (k / 16) as f32 * 9.0, 4.0);
        }
        for k in 0..6 {
            game.world.lay_stone(290.5 + 15.0 * k as f32, 320.5, 3);
        }
        let (mut miners, mut fellers) = (0, 0);
        for _ in 0..400 {
            game.tick();
            miners = miners.max(game.npcs.iter().filter(|n| matches!(n.state, State::ToStones | State::Stones)).count());
            fellers = fellers.max(game.npcs.iter().filter(|n| matches!(n.state, State::ToSpot | State::Chop)).count());
        }
        (miners, fellers)
    };
    let (miners, fellers) = busy(10);
    assert!(miners > 0 && miners <= STONE_HANDS as usize + 1 && fellers > 0, "ten in store: stone first, for a few ({miners} mining, {fellers} felling)");
    let (miners, fellers) = busy(30);
    assert!(fellers > 0 && miners == 0, "thirty in store: wood first ({miners} mining, {fellers} felling)");
}

/// With every hand at work and under STONE_KEEP in store, one villager is
/// still sent to mine loose stone, leaving their work (the owner,
/// 2026-11-26: "someone should always cut stone until the 20 mark, at least
/// 1") - and kept at it till the stores hold twenty; then nobody is sent.
#[test]
fn one_is_always_sent_for_stone_under_twenty() {
    let mut game = bare_game(16);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
    }
    // Two foresters' huts in a wood, wood kept short: always work for all.
    for y in [140.0, 380.0] {
        game.place_built(pose(Kind::Woodcutter, 250.0, y, 0.0, 1.0)).unwrap();
        for k in 0..60 {
            game.world.plant(200.0 + (k % 10) as f32 * 10.0, y - 40.0 + (k / 10) as f32 * 9.0, 4.0);
        }
    }
    // (The hall's founding settlers gone: six, and work for all of them.)
    game.npcs.clear();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Stone, 0);
    for k in 0..12 {
        assert!(game.world.lay_stone(300.5 + 15.0 * (k % 4) as f32, 236.5 + 15.0 * (k / 4) as f32, 3));
    }
    // Everyone at work first (any idle meanwhile mine stone of their own
    // accord); then the stores emptied of stone.
    let day = game.clock.day();
    let employed = |g: &Game| g.npcs.iter().filter(|n| n.adult(day) && !n.guest).all(|n| n.job != NONE);
    // (Nobody new comes: the six alone.)
    let tick = |g: &mut Game| {
        (g.settlers_due, g.wood) = (0.0, 0);
        g.tick();
    };
    for _ in 0..DAY_TICKS {
        if employed(&game) {
            break;
        }
        tick(&mut game);
    }
    assert!(employed(&game), "every hand at work: {:?}", game.npcs.iter().map(|n| n.job).collect::<Vec<_>>());
    game.set_stock(Cargo::Stone, 0);
    let mining = |g: &Game| g.npcs.iter().filter(|n| matches!(n.state, State::ToStones | State::Stones)).count();
    let mut most = 0;
    for _ in 0..2 * DAY_TICKS {
        tick(&mut game);
        most = most.max(mining(&game));
        if game.stone >= STONE_KEEP {
            break;
        }
    }
    assert!(most >= 1, "one sent for stone");
    assert!(game.stone >= STONE_KEEP, "kept at it till the stores hold twenty: {}", game.stone);
    assert!(game.stone_cutter.is_none() || run_and_clear(&mut game), "nobody sent once there are twenty");
}

/// A few ticks on, nobody is the stone cutter.
fn run_and_clear(game: &mut Game) -> bool {
    run(game, 40);
    game.stone_cutter.is_none()
}

/// Every tree and loose stone at a building is cleared by hand, never only
/// gone (the owner, 2026-12-04: "we should always clear the stones like we
/// clear trees"): placing it takes none of them - not at its door either -
/// its builders clear them all, its garden and yard too, before it goes up,
/// and none is left when it stands.
#[test]
fn trees_and_stones_are_cleared_by_the_builders() {
    for kind in [Kind::House, Kind::Alehouse, Kind::Smithy, Kind::SheepFarm, Kind::Forager] {
        let mut world = World::blank(512);
        for k in 0..196 {
            let (x, y) = (228.5 + 14.0 * (k % 14) as f32, 158.5 + 14.0 * (k / 14) as f32);
            world.lay_stone(x, y, 3);
            if k % 3 == 0 {
                world.plant(x + 6.0, y + 6.0, 3.0);
            }
        }
        let mut game = Game::with_world(world, 15);
        (game.autonomy, game.locks_off) = (false, true);
        game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
        game.add_settlers(12);
        for c in Cargo::ALL {
            game.set_stock(c, 300);
        }
        let lying = |game: &Game| (game.world.canopy.iter().filter(|&&c| c != 0).count(), game.world.cover.iter().filter(|&&c| c == C_STONES).count());
        let before = lying(&game);
        let i = game.place(pose(kind, 320.5, 256.5, 0.0, 1.0)).unwrap() as usize;
        assert_eq!(lying(&game), before, "placing a {} clears nothing", kind.name());
        let left = |game: &Game| {
            let (mut n, w) = (0, &game.world);
            game.buildings[i].as_ref().unwrap().ground(true, |x, y| {
                let j = w.idx(x as usize, y as usize);
                n += (w.canopy[j] != 0 || w.cover[j] == C_STONES) as u32;
            });
            n
        };
        assert!(left(&game) > 0, "trees and stones at a {}", kind.name());
        for _ in 0..12 * DAY_TICKS {
            game.tick();
            let b = game.buildings[i].as_ref().unwrap();
            if b.progress == 1 {
                assert_eq!(left(&game), 0, "a {} goes up on clear ground", kind.name());
            }
            if b.built {
                break;
            }
        }
        assert!(game.buildings[i].as_ref().unwrap().built, "a {} is built", kind.name());
        assert_eq!(left(&game), 0, "nothing left at a {}", kind.name());
    }
}

/// A site marked over loose stones (since 2026-11-26): they lie on it till
/// its builders mine them, and nothing goes up before; their stone goes to
/// the building as far as it wants it - a town house's twenty, three stones
/// of five toward it - and the rest is piled there for the haulers (a house
/// wants none: both its stones).
#[test]
fn a_site_on_stones_is_cleared_of_them_first() {
    let mut game = bare_game(15);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Stone, 100);
    let stones = [(290.5, 256.5), (300.5, 256.5), (312.5, 256.5), (300.5, 330.5), (314.5, 330.5)];
    for &(x, y) in &stones {
        assert!(game.world.lay_stone(x, y, 5));
    }
    let cells: Vec<usize> = stones.iter().map(|&(x, y)| game.world.stone_at(x as i32, y as i32).unwrap()).collect();
    let town = game.place(pose(Kind::TownHouse, 300.5, 256.5, 0.0, 1.0)).unwrap();
    let house = game.place(pose(Kind::House, 306.5, 330.5, 0.0, 1.0)).unwrap();
    assert!(game.buildings[town as usize].as_ref().unwrap().trees && game.buildings[house as usize].as_ref().unwrap().trees, "both marked as to be cleared");
    assert!(game.world.cover[game.world.idx(300, 256)] == C_STONES, "the stones lie on the site");
    let b = |game: &Game, i: u16| game.buildings[i as usize].as_ref().map(|b| (b.built, b.progress)).unwrap();
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        for (i, these) in [(town, &cells[..3]), (house, &cells[3..])] {
            if b(&game, i).1 > 0 {
                assert!(these.iter().all(|&c| game.world.stone(c).is_none()), "nothing goes up on {i} before its stones are mined");
            }
        }
        if b(&game, town).0 && b(&game, house).0 && game.npcs.iter().all(|n| n.carry == 0) {
            break;
        }
    }
    assert!(b(&game, town).0 && b(&game, house).0, "both built");
    // (Twenty went into the town house of the twenty-five there were; the
    // rest is in the stores, or piled at the two for the haulers.)
    let piled: u32 = game.buildings.iter().flatten().map(|b| b.stone_pile as u32).sum();
    assert_eq!(game.stone + piled, 100 + 25 - 20, "all the rest kept ({piled} piled)");
}

/// A sheep farm marked over a stone and a tree in its pen (the owner's,
/// 2026-11-29): the whole of its ground - the pen too, not only the shed
/// and fold - is cleared before anything goes up.
#[test]
fn a_sheep_farms_pen_is_cleared_before_it_is_built() {
    let mut game = bare_game(16);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Stone, 100);
    let farm = pose(Kind::SheepFarm, 320.5, 256.5, 1.0, 0.0);
    let (sx, sy) = farm.world(6.0, -30.0);
    assert!(game.world.lay_stone(sx, sy, 4));
    let cell = game.world.stone_at(sx as i32, sy as i32).unwrap();
    let (tx, ty) = farm.world(-4.0, -40.0);
    game.world.plant(tx, ty, 3.0);
    let i = game.place(farm).unwrap();
    let b = |game: &Game| game.buildings[i as usize].as_ref().map(|b| (b.built, b.progress, b.trees)).unwrap();
    assert!(b(&game).2, "marked as to be cleared");
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        if b(&game).1 > 0 {
            assert!(game.world.stone(cell).is_none(), "nothing goes up before the pen's stone is mined");
            assert!(farm.tree_in_gin(&game.world).is_none(), "nor before the pen's tree is down");
        }
        if b(&game).0 {
            break;
        }
    }
    assert!(b(&game).0, "built");
}

/// A woodcutter far from any store gets a (small) storage yard beside it, not a warehouse.
#[test]
fn remote_woodcutter_gets_a_storage_yard() {
    let mut world = World::blank(512);
    for y in (100..420).step_by(6) {
        for x in (440..500).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 14);
    // (Nobody new comes: newcomers stream in every day since 2026-11-26.)
    game.settlers_due = -1_000.0;
    game.place_built(pose(Kind::TownHall, 80.0, 256.0, 1.0, 0.0)).unwrap();
    game.plan_by_hall();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 50.0, y, 1.0, 0.0)).unwrap();
    }
    game.place_built(pose(Kind::Woodcutter, 400.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 300);
    run(&mut game, 4 * DAY_TICKS);
    let yards: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.kind().is_yard()).map(|b| (b.pose.x, b.pose.y)).collect();
    assert!(yards.iter().any(|&(x, y)| (x - 400.0).hypot(y - 256.0) < 100.0), "a storage yard should stand by the woodcutter: {yards:?}");
    // Houses and farms founded out there may get a warehouse of their own,
    // but the woodcutter's store - the nearest to it - is a yard.
    let d = |b: &ashenfort::sim::building::Building| (b.pose.x - 400.0).hypot(b.pose.y - 256.0);
    let nearest = game.buildings.iter().flatten().filter(|b| b.kind().is_store() && b.kind() != Kind::Woodcutter).min_by(|a, b| d(a).total_cmp(&d(b))).map(|b| b.kind());
    assert!(nearest.is_some_and(|k| k.is_yard()), "the woodcutter gets a yard, not a warehouse: {nearest:?}");
}

/// Every store keeps its own goods, which add up to the village's. Goods
/// move toward those who use them: the hall's barn among the houses pulls
/// food from a warehouse standing by itself, and its yard wood, and nothing
/// is sent back.
#[test]
fn stores_keep_their_own_goods() {
    let mut game = bare_game(15);
    let hall = game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let store = game.place_built(pose(Kind::Warehouse, 330.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 40);
    game.put(store, Cargo::Wood, 200);
    game.put(store, Cargo::Bread, 200);
    let held = |game: &Game, i: u16, c: Cargo| game.buildings[i as usize].as_ref().unwrap().goods[c as usize];
    run(&mut game, DAY_TICKS);
    for c in Cargo::ALL {
        let sum: u32 = game.buildings.iter().flatten().filter(|b| b.kind().is_store()).map(|b| b.goods[c as usize]).sum();
        assert_eq!(sum, game.stock(c), "the stores' {} should add up to the village's", c.name());
    }
    let flow = |game: &Game, i: u16, c: Cargo| game.buildings[i as usize].as_ref().unwrap().flow[c as usize];
    let yards = hall_yards(&game, hall);
    assert_eq!(yards.len(), 1, "the hall has its yard");
    assert_eq!((flow(&game, yards[0], Cargo::Wood), flow(&game, store, Cargo::Wood)), (Flow::Pull, Flow::Keep));
    assert!(yards.iter().map(|&y| held(&game, y, Cargo::Wood)).sum::<u32>() > 0, "the hall's yard among the houses should have pulled wood");
    assert!(held(&game, hall_barn(&game, hall), Cargo::Bread) > 0, "and its barn bread");
    assert_eq!(held(&game, store, Cargo::Food), 0, "nothing goes back to a store nobody is near");
}

/// A yard barred from a good takes none of it in and sends away what it
/// holds (the owner, 2026-12-02: "disable/allow all, then ability to
/// disable individual input"): the hall's yard among the houses, barred
/// from wood, has no room for it, and its wood goes to the other yard; let
/// again, it pulls wood back. Barring all bars every good it keeps, and
/// nothing it does not.
#[test]
fn a_yard_barred_from_a_good_sends_it_away() {
    use ashenfort::sim::building::Flow;
    let mut game = bare_game(20);
    let hall = game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let other = game.place_built(pose(Kind::StorageYard, 400.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 300);
    run(&mut game, 40);
    let yard = hall_yards(&game, hall)[0];
    game.put(yard, Cargo::Wood, 100);
    fn b(game: &Game, i: u16) -> &ashenfort::sim::building::Building {
        game.buildings[i as usize].as_ref().unwrap()
    }
    game.apply(Command::Bar(yard, Some(Cargo::Wood), true)).unwrap();
    assert_eq!(b(&game, yard).room(Cargo::Wood as usize), 0, "barred: no room for wood");
    run(&mut game, 40);
    assert_eq!(b(&game, yard).flow[Cargo::Wood as usize], Flow::Empty, "what it holds is sent away");
    run(&mut game, DAY_TICKS);
    assert_eq!(b(&game, yard).goods[Cargo::Wood as usize], 0, "its wood all gone");
    assert!(b(&game, other).goods[Cargo::Wood as usize] > 0, "to the other yard");
    game.apply(Command::Bar(yard, Some(Cargo::Wood), false)).unwrap();
    run(&mut game, DAY_TICKS);
    assert!(b(&game, yard).goods[Cargo::Wood as usize] > 0, "let again, among the houses it pulls wood back");
    // All at once.
    game.apply(Command::Bar(yard, None, true)).unwrap();
    let y = b(&game, yard);
    assert!((0..GOODS).all(|g| y.barred[g] == (y.kind().store_room(g) > 0)), "every good it keeps barred, nothing else");
    game.apply(Command::Bar(yard, None, false)).unwrap();
    assert!(b(&game, yard).barred.iter().all(|&x| !x), "all let again");
    assert!(game.apply(Command::Bar(hall, None, true)).is_err(), "only a yard or a barn");
    assert!(game.apply(Command::Bar(yard, Some(Cargo::Bread), true)).is_err(), "a yard does not keep bread");
}

/// A yard's edge is planks laid on its earth (the owner, 2026-12-06: "can
/// just be plans place on the dirt marking of the yard area"), two pixels
/// deep and all round, the gate too: walked over as its earth is, so every
/// pixel of a yard, large or small, square or turned, is floor.
#[test]
fn a_yards_edge_is_planks_walked_over() {
    for kind in [Kind::StorageYard, Kind::Yard] {
        for (dx, dy) in [(0.0, 1.0), (0.6, 0.8)] {
            let mut game = bare_game(5);
            game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
            game.place_built(pose(kind, 300.5, 300.5, dx, dy)).unwrap();
            let w = &game.world;
            let at = |x: usize, y: usize| w.cover[w.idx(x, y)];
            let (mut planks, mut earth) = (0, 0);
            for y in 260..340 {
                for x in 260..340 {
                    let c = at(x, y);
                    if c < C_BUILDING {
                        continue;
                    }
                    assert!(floor(c), "{kind:?} turned {dx}: {c} at {x},{y} is not walked over");
                    let plank = (M_PLANK..M_PLANK + 3).contains(&c);
                    (planks, earth) = (planks + plank as u32, earth + (c == M_YARD) as u32);
                    // (Its outer pixels planks, all round.)
                    let edge = [(0, 1), (1, 0), (0, -1), (-1, 0)].iter().any(|&(i, j)| at((x as i32 + i) as usize, (y as i32 + j) as usize) < C_BUILDING);
                    assert!(!edge || plank, "{kind:?} turned {dx}: its edge at {x},{y} is {c}, not a plank");
                }
            }
            assert!(planks > 100 && earth > planks / 3, "{kind:?} turned {dx}: {planks} planks round {earth} of earth");
        }
    }
}

/// Two yards with 8 settlers and a hall: (game, the hall's yard, the other).
fn two_yards() -> (Game, u16, u16) {
    let mut game = bare_game(20);
    let hall = game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    let other = game.place_built(pose(Kind::StorageYard, 400.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 600);
    run(&mut game, 40);
    let yard = hall_yards(&game, hall)[0];
    (game, yard, other)
}

/// A yard is filled up to its target (the owner, 2026-12-03) from another
/// with more than its own - never from what that one's target keeps - while
/// those who use the good take it whatever the target.
#[test]
fn a_yard_is_filled_to_its_target_from_what_others_have_over_theirs() {
    let (mut game, yard, other) = two_yards();
    let iron = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().goods[Cargo::Iron as usize];
    game.put(yard, Cargo::Iron, 100);
    game.apply(Command::StoreTarget(yard, Cargo::Iron, 60)).unwrap();
    game.apply(Command::StoreTarget(other, Cargo::Iron, 25)).unwrap();
    run(&mut game, DAY_TICKS);
    assert!((25..35).contains(&iron(&game, other)), "filled to its target, to the load: {}", iron(&game, other));
    game.apply(Command::StoreTarget(other, Cargo::Iron, 100)).unwrap();
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        assert!(iron(&game, yard) >= 60, "never under the other's target: {}", iron(&game, yard));
    }
    assert_eq!((iron(&game, yard), iron(&game, other)), (60, 40), "all that is over it");
    // A smithy takes what it works on from under the targets.
    game.place_built(pose(Kind::Smithy, 250.0, 330.0, 0.0, -1.0)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    assert!(iron(&game, yard) + iron(&game, other) < 100, "the smithy has its iron");
}

/// The soldiers' stores go by targets as the yards do (the owner,
/// 2026-12-03): one is filled from what another has over its own, and it
/// stays there; an unticked good is carried to a yard. Each of the arms has
/// its own room in the armory (one off from 2026-11-23, the spears gone).
#[test]
fn the_soldiers_stores_go_by_their_targets() {
    let (mut game, yard, _) = two_yards();
    let [a, b] = [(256.0, 120.0), (256.0, 400.0)].map(|(x, y)| game.place_built(pose(Kind::ExplosiveStorage, x, y, 0.0, 1.0)).unwrap());
    let held = |game: &Game, i: u16, c: Cargo| game.buildings[i as usize].as_ref().unwrap().goods[c as usize];
    game.put(a, Cargo::FireShells, 40);
    game.put(a, Cargo::Powder, 10);
    game.apply(Command::StoreTarget(a, Cargo::FireShells, 20)).unwrap();
    game.apply(Command::StoreTarget(b, Cargo::FireShells, 60)).unwrap();
    for i in [a, b] {
        game.apply(Command::Bar(i, Some(Cargo::Powder), true)).unwrap();
    }
    run(&mut game, DAY_TICKS);
    for _ in 0..DAY_TICKS {
        game.tick();
        assert_eq!((held(&game, a, Cargo::FireShells), held(&game, b, Cargo::FireShells)), (20, 20), "what is over the first's target, and it stays");
    }
    assert_eq!((held(&game, a, Cargo::Powder), held(&game, yard, Cargo::Powder)), (0, 10), "the powder carried to the yard");
    let room = |c: Cargo| Kind::Armory.store_room(c as usize);
    assert_eq!((room(Cargo::WoodArrows), room(Cargo::Bolts)), (600, 100));
}

/// With more building to do than hands, one errand in TARGET_TRIPS at least
/// is still a load to a target (the owner, 2026-12-03).
#[test]
fn targets_have_their_share_of_the_errands() {
    let (mut game, yard, other) = two_yards();
    assert_eq!(game.put(yard, Cargo::Iron, 100), 100);
    game.put(yard, Cargo::Wood, 400);
    game.apply(Command::StoreTarget(other, Cargo::Iron, 100)).unwrap();
    for k in 0..12 {
        let _ = game.place(pose(Kind::House, 60.0 + 36.0 * k as f32, if k % 2 == 0 { 120.0 } else { 400.0 }, 0.0, if k % 2 == 0 { 1.0 } else { -1.0 }));
    }
    let waits = |game: &Game| game.hauls.iter().any(|h| h.asked && h.loads > 0);
    while !waits(&game) {
        game.tick();
    }
    // From the first load waiting for one to be taken: the errands before it.
    game.since_asked = 1;
    let mut most = 0;
    while game.since_asked > 0 {
        most = most.max(game.since_asked);
        game.tick();
    }
    assert!(most < TARGET_TRIPS, "{most} errands before one to the target");
}

/// A storage yard with only a woodcutter near empties its wood toward the
/// houses, into the hall's yards - but for what the player's target keeps.
#[test]
fn a_yard_by_a_woodcutter_empties_its_wood() {
    let mut game = bare_game(20);
    let hall = game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let yard = game.place_built(pose(Kind::StorageYard, 400.0, 256.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 440.0, 300.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 300);
    game.put(yard, Cargo::Wood, 150);
    let held = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().goods[Cargo::Wood as usize];
    run(&mut game, 40);
    assert_eq!(game.buildings[yard as usize].as_ref().unwrap().flow[Cargo::Wood as usize], Flow::Empty, "only a woodcutter is near");
    let yards = hall_yards(&game, hall);
    assert!(game.hauls.iter().any(|h| h.from == yard && yards.contains(&h.to) && h.cargo == Cargo::Wood), "a load for the haulers: {:?}", game.hauls);
    assert!(game.apply(Command::Flow(yard, Cargo::Wood, Flow::Keep)).is_err(), "a yard goes by its targets");
    game.apply(Command::StoreTarget(yard, Cargo::Wood, 150)).unwrap();
    run(&mut game, 40);
    // (A load already on its way may finish: none waits to be set out for.)
    assert!(!game.hauls.iter().any(|h| h.from == yard && yards.contains(&h.to) && h.loads > 0), "under its target, the yard sends nothing: {:?}", game.hauls);
    game.apply(Command::StoreTarget(yard, Cargo::Wood, 0)).unwrap();
    // The hall's yard with a target of its own: brought that much, no more.
    let to = yards[0];
    game.apply(Command::StoreTarget(to, Cargo::Wood, held(&game, to) + 20)).unwrap();
    run(&mut game, 40);
    let wanted: u32 = game.hauls.iter().filter(|h| h.from == yard && h.to == to && h.cargo == Cargo::Wood).map(|h| h.amount).sum();
    assert!(wanted <= 20, "no more than its target: {:?}", game.hauls);
    game.apply(Command::StoreTarget(to, Cargo::Wood, 0)).unwrap();
    run(&mut game, DAY_TICKS);
    let by_hall: u32 = yards.iter().map(|&y| held(&game, y)).sum();
    assert!(held(&game, yard) < 150 && by_hall > 0, "wood should have gone from the yard ({}) to the hall's yards ({by_hall})", held(&game, yard));
}

/// A warehouse beside a mill pulls grain from the hall, and haulers bring
/// the mill its grain.
#[test]
fn a_store_by_a_mill_pulls_grain() {
    let mut game = bare_game(21);
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let store = game.place_built(pose(Kind::Warehouse, 400.0, 256.0, -1.0, 0.0)).unwrap();
    let mill = game.place_built(pose(Kind::Mill, 400.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 300);
    game.set_stock(Cargo::Grain, 200);
    let (mut supplied, mut gathered) = (false, 0);
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        supplied |= game.hauls.iter().any(|h| h.to == mill && h.cargo == Cargo::Grain);
        gathered = gathered.max(game.buildings[store as usize].as_ref().unwrap().goods[Cargo::Grain as usize]);
    }
    let b = |i: u16| game.buildings[i as usize].as_ref().unwrap();
    assert_eq!(b(store).flow[Cargo::Grain as usize], Flow::Pull, "the mill's nearest store gathers grain");
    assert!(gathered >= 100, "grain should have been hauled to the store by the mill (at most {gathered} there)");
    assert!(supplied, "the haulers should have been given grain to take to the mill");
    assert!(b(mill).made[0] > 0, "and the mill should have ground some");
}

/// A mine's pair of horses eats MINE_HAY_PER_HORSE hay each a day - all of
/// it or none: short of enough for both, none is eaten. Unfed (grain is no
/// feed), the pair does not walk the capstan and the mine digs no faster
/// for it - till hay comes later that day: then they eat, and work (from
/// 2026-12-05; the next morning before, and a pair led there after the
/// morning's feeding showed unfed all its first day). In spring and summer
/// they graze their pen instead, while it is grass.
#[test]
fn horses_eat_only_hay() {
    let mut world = World::blank(512);
    for y in 200..320 {
        for x in 330..450 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 16);
    game.autonomy = false;
    game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    let mine = game.place_built(pose(Kind::Mine, 390.5, 260.5, -1.0, 0.0)).unwrap();
    game.set_stock(Cargo::Food, 100_000);
    // (No newcomers: they bring hay, and a horse.)
    game.apply(Command::LockPopulation(true)).unwrap();
    // (Not the hay the settlers brought.)
    game.set_stock(Cargo::Hay, 0);
    // (Fed this morning: else they eat as soon as there is hay.)
    if let Some(b) = game.buildings[mine as usize].as_mut() {
        (b.horses, b.yard_clear, b.horsed) = (HORSES_PER_MINE as u8, true, true);
    }
    let horsed = |game: &Game| game.horsed(game.buildings[mine as usize].as_ref().unwrap());
    // Winter: nothing to graze, nor any grass to mow.
    game.clock.tick = 3 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
    // On to the next morning's feeding, which runs on the first tick of the day.
    let next_day = |game: &mut Game| {
        let day = game.clock.day();
        while game.clock.day() == day {
            game.tick();
        }
        game.tick();
    };
    // They eat what is kept at the mine, carried there.
    let kept = |game: &Game, c: Cargo| game.buildings[mine as usize].as_ref().unwrap().goods[c as usize];
    let keep = |game: &mut Game, c: Cargo, n: u32| game.buildings[mine as usize].as_mut().unwrap().goods[c as usize] = n;
    keep(&mut game, Cargo::Hay, 10);
    next_day(&mut game);
    assert!(horsed(&game), "fed on hay, the pair walks the capstan");
    assert_eq!(kept(&game, Cargo::Hay), 10 - HORSES_PER_MINE * MINE_HAY_PER_HORSE);
    // One short of a full feed: none eaten, the pair unfed.
    keep(&mut game, Cargo::Hay, HORSES_PER_MINE * MINE_HAY_PER_HORSE - 1);
    next_day(&mut game);
    assert!(!horsed(&game), "short of a full feed, the pair does not work");
    assert_eq!(kept(&game, Cargo::Hay), HORSES_PER_MINE * MINE_HAY_PER_HORSE - 1, "and nothing is eaten");
    keep(&mut game, Cargo::Hay, HORSES_PER_MINE * MINE_HAY_PER_HORSE);
    run(&mut game, LATE_FEED_TICKS as u32);
    assert!(horsed(&game) && kept(&game, Cargo::Hay) == 0, "the hay come later that day: fed then, at work");
    keep(&mut game, Cargo::Hay, 0);
    keep(&mut game, Cargo::Grain, 10);
    next_day(&mut game);
    assert!(!horsed(&game), "with no hay, unfed - grain is not horse feed - the horses do not work");
    assert_eq!(kept(&game, Cargo::Grain), 10, "the grain left alone");
    // Hay in store is carried out to the mine, not eaten from afar.
    game.add_settlers(4);
    game.set_stock(Cargo::Hay, 20);
    run(&mut game, DAY_TICKS);
    assert!(kept(&game, Cargo::Hay) > 0 && game.hay < 20, "hay carried to the mine: {} there, {} in store", kept(&game, Cargo::Hay), game.hay);
    // The next spring they graze the pen, and need neither.
    // (Its ground grass, the rock it was dug in gone.)
    game.world.ground.iter_mut().filter(|g| **g == G_ROCK).for_each(|g| *g = G_GRASS);
    keep(&mut game, Cargo::Hay, 0);
    game.set_stock(Cargo::Hay, 0);
    game.clock.tick = 4 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
    // (The season skipped is no season gone hungry.)
    for n in &mut game.npcs {
        n.fed_day = u32::MAX;
    }
    next_day(&mut game);
    assert!(horsed(&game), "in spring the pair grazes its pen");
}

/// While the village has horses to feed, farms make hay: they mow the grass
/// on their land in summer, and wheat leaves straw.
#[test]
fn farms_make_hay_for_horses() {
    let mut game = bare_game(17);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let farm = game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 1_000);
    // Six horses that came with a wagon, kept at the hall.
    let hall = game.hall.unwrap();
    game.buildings[hall as usize].as_mut().unwrap().horses = 6;
    run(&mut game, (YEAR_TICKS as f32 * 0.6) as u32);
    let waiting = game.buildings[farm as usize].as_ref().unwrap().yard[4] as u32;
    assert!(game.hay + waiting > 0, "the farm should have made hay (stores {}, at the farm {waiting})", game.hay);
}

/// Barrels: each in a store adds room for food and ale, and a brewery fills
/// one with every batch - without barrels it brews nothing.
#[test]
fn breweries_need_barrels_which_add_room() {
    let mut game = bare_game(18);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.set_stock(Cargo::Barrels, 0);
    let room = game.capacity(Cargo::Food);
    game.set_stock(Cargo::Barrels, 5);
    // (In the hall's barn, where each barrel takes a place of its own.)
    assert_eq!(game.capacity(Cargo::Food), room + 5 * BARREL_ROOM - 5, "barrels add room for food");
    game.set_stock(Cargo::Barrels, 0);
    let brewery = game.place_built(pose(Kind::Brewery, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 200);
    game.set_stock(Cargo::Honey, 100);
    let brewed = |game: &Game| game.buildings[brewery as usize].as_ref().unwrap().made[0];
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!(brewed(&game), 0, "no ale without barrels");
    game.set_stock(Cargo::Barrels, 5);
    run(&mut game, 2 * DAY_TICKS);
    assert!(brewed(&game) > 0, "with barrels, the brewery brews");
    assert_eq!(game.barrels, 0, "each batch fills a barrel, and it stops when they are gone");
    assert_eq!(brewed(&game), 5 * 2, "five barrels, five batches of two");
}

/// Ale is brewed of wheat as well as of potatoes: a stack of each at the
/// brewery, and a batch of the one, then of the other (the owner, 2026-12-03).
/// With only the one in store, it brews from that.
#[test]
fn breweries_brew_wheat_and_potatoes() {
    for (wheat, potatoes) in [(200, 200), (200, 0), (0, 200)] {
        let mut game = bare_game(18);
        game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        for x in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
        }
        let brewery = game.place_built(pose(Kind::Brewery, 256.0, 280.0, 0.0, -1.0)).unwrap();
        game.add_settlers(8);
        for (c, n) in [(Cargo::Food, 500), (Cargo::Barrels, 20), (Cargo::Grain, wheat), (Cargo::Potatoes, potatoes)] {
            game.set_stock(c, n);
        }
        let (mut both, mut from) = (false, Vec::new());
        for _ in 0..2 * DAY_TICKS / 60 {
            run(&mut game, 60);
            let b = game.buildings[brewery as usize].as_ref().unwrap();
            both |= b.to_work_on(Cargo::Grain) >= 10 && b.to_work_on(Cargo::Potatoes) >= 10;
            let (c, ..) = game.recipe_of(brewery).unwrap();
            if b.dig > 0.0 && !from.contains(&c) {
                from.push(c);
            }
        }
        let brewed = game.buildings[brewery as usize].as_ref().unwrap().made[0];
        println!("{brewed} ale of {wheat} wheat and {potatoes} potatoes, from {from:?}");
        assert!(brewed >= 20, "{brewed} ale of {wheat} wheat and {potatoes} potatoes");
        assert_eq!(both, wheat > 0 && potatoes > 0, "a stack of each");
        assert_eq!((from.contains(&Cargo::Grain), from.contains(&Cargo::Potatoes)), (wheat > 0, potatoes > 0), "brewed from {from:?}");
    }
}

/// A carpenter's turns wood into the barrels the stores want and the carts
/// the people want.
#[test]
fn carpenter_makes_barrels_and_carts() {
    let mut game = bare_game(19);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 210.0, 300.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Carpenter, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Barrels, 0);
    game.tick();
    assert_eq!(game.carpentry(), Some(Cargo::Barrels), "nothing is wanted more than barrels for the empty store");
    run(&mut game, 4 * DAY_TICKS);
    assert!(game.barrels > 0 && game.carts > 0, "barrels {} and carts {} should have been made", game.barrels, game.carts);
    assert!(game.wood < 300, "from the wood in store");
}

/// The homeless pitch tents of their own round fires beyond the town's
/// edge and sleep in them, two to a tent, still counted homeless; tents
/// nobody slept in are taken down at noon, and a fire with its last tent.
#[test]
fn the_homeless_pitch_tents_and_strike_them_unused() {
    let mut game = bare_game(23);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 1_000);
    // (The hall's first settlers, and nobody else.)
    game.settlers_due = -1_000.0;
    // (No trader: its camp has a fire and tents too.)
    let homeless = game.npcs.len();
    // To two hours past midnight (the last abed, the first not yet up).
    while game.clock.day() < 2 || game.clock.day_frac() < 0.09 {
        game.tick();
    }
    let kinds = |game: &Game, kind: Kind| game.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).map(|b| (b.pose.x, b.pose.y)).collect::<Vec<_>>();
    let (tents, fires) = (kinds(&game, Kind::Tent), kinds(&game, Kind::CampFire));
    let asleep = game.npcs.iter().filter(|n| n.state == State::Tent).count();
    // (All but those keeping the night watch: since 2026-11-19 the homeless take any work.)
    let guards = game.npcs.iter().filter(|n| Some(n.job) == game.hall).count();
    // (Two to a tent; the night watch, abed by day, may have one of its own.)
    assert!(asleep + guards >= homeless && (asleep.div_ceil(2)..=(asleep + guards).div_ceil(2)).contains(&tents.len()), "{asleep} of {homeless} asleep in {} tents ({guards} guards)", tents.len());
    assert!(fires.iter().all(|f| (f.0 - 256.0).hypot(f.1 - 256.0) >= TENT_CITY_CLEAR), "beyond the town's edge: {fires:?}");
    assert!(tents.iter().all(|t| fires.iter().any(|f| ((t.0 - f.0).hypot(t.1 - f.1) - CAMP_RING_R).abs() < 1.5)), "round the fires: {tents:?} {fires:?}");
    assert!(game.homeless() >= homeless, "still homeless, so houses are still built for them: {} of {homeless}", game.homeless());
    // Nobody left to sleep in them: by noon the day after next, all gone.
    game.npcs.clear();
    while game.clock.day() < 3 || game.clock.day_frac() < 0.55 {
        game.tick();
    }
    assert!(kinds(&game, Kind::Tent).is_empty() && kinds(&game, Kind::CampFire).is_empty(), "tents and fires taken down");
}

/// A tent city goes up on the nearest open ground to the town hall, every
/// way round looked at - not far out across a forest (the owner, 2026-11-20).
#[test]
fn a_tent_city_is_pitched_nearest_the_hall() {
    // A ring of forest round the town but a clearing to the south-east, near.
    let mut world = World::blank(1024);
    for y in (0..1024).step_by(6) {
        for x in (0..1024).step_by(6) {
            let (dx, dy) = (x as f32 - 512.0, y as f32 - 512.0);
            let d = dx.hypot(dy);
            let clearing = dx > 60.0 && dy > 60.0 && d < 280.0;
            // (A ring of forest, open land beyond it: room far out too.)
            if d > 110.0 && d < 400.0 && !clearing {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
    }
    let mut game = Game::with_world(world, 23);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 1_000);
    game.settlers_due = -1_000.0;
    while game.clock.day() < 2 || game.clock.day_frac() < 0.04 {
        game.tick();
    }
    let fires: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::CampFire).map(|b| (b.pose.x, b.pose.y)).collect();
    assert!(!fires.is_empty(), "a tent city");
    assert!(fires.iter().all(|f| (f.0 - 512.0).hypot(f.1 - 512.0) < 260.0), "in the near clearing, not out across the forest: {fires:?}");
}

/// A tent city goes on the open ground nearest the hall by the way walked,
/// not as the crow flies (the owner, 2026-11-26): a clearing near to the
/// south-east but behind water, walked to only the long way round, loses to
/// one further off to the north-west straight out through the gap.
#[test]
fn a_tent_city_goes_nearest_by_the_way_walked() {
    let mut world = World::blank(1024);
    for y in (0..1024).step_by(6) {
        for x in (0..1024).step_by(6) {
            let (dx, dy) = (x as f32 - 512.0, y as f32 - 512.0);
            let d = dx.hypot(dy);
            let near = dx > 60.0 && dy > 60.0 && d < 280.0;
            let far = dx < -80.0 && dy < -80.0 && d > 190.0 && d < 330.0;
            if d > 110.0 && d < 400.0 && !near && !far {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
    }
    // Water round the town at 100 px, a gap only to the north-west.
    for y in 0..1024 {
        for x in 0..1024 {
            let (dx, dy) = (x as f32 - 512.0, y as f32 - 512.0);
            let d = dx.hypot(dy);
            if (100.0..106.0).contains(&d) && !(dx < -30.0 && dy < -30.0) {
                let i = world.idx(x, y);
                world.ground[i] = G_WATER;
            }
        }
    }
    let mut game = Game::with_world(world, 23);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 1_000);
    game.settlers_due = -1_000.0;
    while game.clock.day() < 2 || game.clock.day_frac() < 0.04 {
        game.tick();
    }
    let fires: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::CampFire).map(|b| (b.pose.x, b.pose.y)).collect();
    assert!(!fires.is_empty(), "a tent city");
    assert!(fires.iter().all(|f| f.0 < 512.0 && f.1 < 512.0), "the north-west clearing, out through the gap - not the nearer one behind the water: {fires:?}");
}

/// With no open ground near enough by the way walked - the town ringed by
/// forest - a tent city goes into the forest, its sleepers felling the
/// trees on their tents' ground before they pitch them (the owner,
/// 2026-11-26); and the ground stays cleared: once that city is gone, the
/// next homeless pitch theirs on it again, felling nothing.
#[test]
fn a_tent_city_in_the_forest_is_cleared_and_used_again() {
    use ashenfort::sim::npc::State;
    let mut world = World::blank(1024);
    for y in (0..1024).step_by(6) {
        for x in (0..1024).step_by(6) {
            if (x as f32 - 512.0).hypot(y as f32 - 512.0) > 90.0 {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
    }
    let mut game = Game::with_world(world, 24);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 10_000);
    game.settlers_due = -1_000.0;
    let night = |game: &mut Game| {
        let mut cleared = false;
        let day = game.clock.day() + 1;
        while game.clock.day() < day || game.clock.day_frac() < 0.04 {
            game.tick();
            cleared |= game.npcs.iter().any(|n| n.state == State::ClearTent);
        }
        let tents: Vec<Pose> = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Tent).map(|b| b.pose).collect();
        (cleared, tents)
    };
    let (cleared, tents) = night(&mut game);
    assert!(tents.len() >= 4, "tents pitched: {}", tents.len());
    assert!(cleared, "their trees felled first");
    let centre = game.tent_cities.iter().find(|c| c.fire.is_some()).map(|c| c.centre).expect("a city with its fire");
    assert!((centre.0 - 512.0).hypot(centre.1 - 512.0) > 100.0, "out in the forest: {centre:?}");
    let w = &game.world;
    for p in &tents {
        let mut shaded = 0;
        p.pixels(0.0, |x, y, _, _| shaded += (w.canopy[w.idx(x as usize, y as usize)] != 0) as u32);
        assert_eq!(shaded, 0, "no crown left over a tent");
    }
    // Everyone gone: a noon after a night nobody slept there, the tents are
    // struck, the fire too.
    game.npcs.clear();
    let day = game.clock.day() + 1;
    while game.clock.day() < day || game.clock.day_frac() < 0.6 {
        game.tick();
    }
    assert!(game.buildings.iter().flatten().all(|b| !matches!(b.kind(), Kind::Tent | Kind::CampFire)), "the city taken down");
    // New homeless: on the same ground, nothing felled.
    game.add_settlers(10);
    let (cleared, tents) = night(&mut game);
    assert!(tents.len() >= 4, "tents pitched again: {}", tents.len());
    let again = game.tent_cities.iter().find(|c| c.fire.is_some()).map(|c| c.centre).expect("a city again");
    assert!((again.0 - centre.0).hypot(again.1 - centre.1) < 10.0, "on the cleared ground: {again:?} against {centre:?}");
    assert!(!cleared, "nothing felled the second time");
}

/// A fishery set down by a lake turns its pier to the water by itself, lays
/// its deck along the water's edge both ways from the pier, and lifts it
/// again when it is pulled down.
#[test]
fn a_fishery_turns_to_the_water_and_decks_the_shore() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 0..512 {
            if ((x as f32 - 300.0) / 90.0).powi(2) + ((y as f32 - 260.0) / 60.0).powi(2) < 1.0 {
                let i = world.idx(x, y);
                world.ground[i] = G_WATER;
            }
        }
    }
    let mut game = Game::with_world(world, 5);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
    // Set down facing away from the lake, south of it.
    let fishery = game.fit_dock(pose(Kind::Dock, 300.0, 335.0, 0.0, -1.0));
    assert!(fishery.dy > 0.9, "turned to face the land, its pier to the water: ({}, {})", fishery.dx, fishery.dy);
    let i = game.place_built(fishery).unwrap();
    let deck = game.buildings[i as usize].as_ref().unwrap().deck.clone();
    let w = &game.world;
    assert!(deck.iter().all(|&(x, y, c)| is_water(w.ground[w.idx(x as usize, y as usize)]) && w.cover[w.idx(x as usize, y as usize)] == c), "planks over the water");
    let (west, east) = (deck.iter().filter(|p| p.0 < 290).count(), deck.iter().filter(|p| p.0 > 310).count());
    assert!(west > 20 && east > 20, "along the edge both ways: {west} west, {east} east");
    game.bulldoze(fishery.x, fishery.y).unwrap();
    let w = &game.world;
    assert!(deck.iter().all(|&(x, y, _)| w.cover[w.idx(x as usize, y as usize)] == C_NONE), "lifted with it");
}


/// With the town holding all the wood it aims for, a forester's hut keeps
/// its foresters to plant the ground it felled; once it is all planted they
/// are let go to other work. (Before 2026-11-19 the plan let them go as soon
/// as the wood was in, the ground left bare.)
#[test]
fn foresters_plant_their_felled_ground_after_the_wood_is_in() {
    let mut game = bare_game(33);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 210.0, 300.0] {
        game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 380.0, 256.0, -1.0, 0.0)).unwrap();
    only_the_housed(&mut game);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 1_000);
    // The ground it felled lately, east of the hut.
    game.buildings[hut as usize].as_mut().unwrap().trail = (0..6).map(|k| (400 + k * 9, 230 + (k % 2) * 30)).collect();
    let mut planted_with = 0;
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        let b = game.buildings[hut as usize].as_ref().unwrap();
        if b.planting {
            planted_with = planted_with.max(b.workers);
        }
    }
    let b = game.buildings[hut as usize].as_ref().unwrap();
    assert!(planted_with >= 1, "its foresters planted, though the wood was in");
    assert!(b.trail.is_empty() && game.saplings.len() >= 6, "all its ground planted: {} spots left, {} saplings", b.trail.len(), game.saplings.len());
    assert_eq!(b.workers, 0, "and then let go");
}

/// A forester's hut set to CLEAR CUT (the owner, 2026-11-30) never plants:
/// with the wood in, its foresters are let go and its felled ground stays
/// bare, still remembered. Set back to CUT & PLANT, it plants that ground.
#[test]
fn a_clear_cut_forester_never_plants() {
    let mut game = bare_game(33);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 210.0, 300.0] {
        game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 380.0, 256.0, -1.0, 0.0)).unwrap();
    only_the_housed(&mut game);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 1_000);
    game.buildings[hut as usize].as_mut().unwrap().trail = (0..6).map(|k| (400 + k * 9, 230 + (k % 2) * 30)).collect();
    game.apply(Command::ClearCut(hut, true)).unwrap();
    let mut planted = false;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        planted |= game.buildings[hut as usize].as_ref().unwrap().planting;
    }
    let b = game.buildings[hut as usize].as_ref().unwrap();
    assert!(!planted && game.saplings.is_empty(), "no planting: {} saplings", game.saplings.len());
    assert_eq!(b.trail.len(), 6, "its felled ground remembered");
    assert_eq!(b.workers, 0, "its foresters let go, the wood in");
    game.apply(Command::ClearCut(hut, false)).unwrap();
    run(&mut game, 3 * DAY_TICKS);
    let b = game.buildings[hut as usize].as_ref().unwrap();
    assert!(b.trail.is_empty() && game.saplings.len() >= 6, "set back, all of it planted: {} spots left, {} saplings", b.trail.len(), game.saplings.len());
}

/// The tree map: felling a tree takes its whole crown and nothing of the
/// trees about it - their crowns, drawn again over the gap, stay whole.
#[test]
fn a_felled_tree_leaves_its_neighbours_whole() {
    let mut world = World::blank(256);
    // Three crowns overlapping in a row, the middle one on top.
    for (x, r) in [(100.0, 4.6), (110.0, 4.6), (105.0, 5.0)] {
        world.plant(x, 100.0, r);
    }
    let cell = |w: &World, x: usize, y: usize| (y / TREE_CELL) * w.size.div_ceil(TREE_CELL) + x / TREE_CELL;
    let middle = world.tree_at_point(105.5, 100.5).expect("the middle tree shows at its middle");
    assert_eq!(middle, cell(&world, 105, 100));
    world.fell_tree(middle, None);
    assert!(world.tree(middle).is_none(), "gone from the map");
    for x in [100usize, 110] {
        let t = world.standing(cell(&world, x, 100)).expect("its neighbours stand");
        let (cx, cy, r) = (t.cx(), t.cy(), t.r());
        let whole = (0..256usize).flat_map(|y| (0..256usize).map(move |x| (x, y))).filter(|&(px, py)| (px as f32 + 0.5 - cx).powi(2) + (py as f32 + 0.5 - cy).powi(2) <= r * r).all(|(px, py)| world.canopy[world.idx(px, py)] != 0);
        assert!(whole, "the crown at {x} is whole");
    }
    // Between them, where only the felled crown was, open ground.
    let open = (102..109).filter(|&x| world.canopy[world.idx(x, 95)] == 0).count();
    assert!(open > 0, "a gap where it stood");
}



/// A store's site that is finished with wood left over from building it
/// counts that wood in the town's stock, and pulled down again takes no
/// more than that with it. (Before 2026-11-19 the leftovers were never counted.)
#[test]
fn a_finished_store_counts_its_leftover_wood() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let before = game.wood;
    let barn = game.place(pose(Kind::Warehouse, 256.0, 370.0, 0.0, -1.0)).unwrap();
    game.buildings[barn as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = 8;
    game.finish(barn);
    assert_eq!(game.wood, before + 8, "the leftover wood is counted");
    let held = |game: &Game| (0..game.buildings.len()).filter_map(|i| game.buildings[i].as_ref().filter(|b| b.kind().is_store() && (b.built || game.hall == Some(i as u16)))).map(|b| b.goods[Cargo::Wood as usize]).sum::<u32>();
    assert_eq!(game.wood, held(&game));
    // (Pulled down, what it held goes to the other stores - over their
    // room if need be: since 2026-11-24 nothing is gone with a store.)
    game.bulldoze(256.0, 370.0).unwrap();
    assert_eq!(game.wood, before + 8, "pulled down, its wood is in the town's other stores");
    assert_eq!(game.wood, held(&game));
}

/// The carpenter's targets grow with the people but stop at what is used:
/// barrels the first BARRELS_COUNTED in each main store, carts CARTS_LOOSE
/// and one for each logistics hauler, horse carts only for a logistics
/// center's rail. (Before 2026-11-18 every barn and garrison wanted 20
/// barrels, and 300 people 12 carts and 10 horse carts.)
#[test]
fn carpenter_stops_at_what_is_used() {
    let mut game = bare_game(19);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.add_settlers(300);
    game.tick();
    game.set_stock(Cargo::Barrels, BARRELS_COUNTED);
    game.set_stock(Cargo::Carts, CARTS_LOOSE);
    assert_eq!(game.carpentry(), None, "300 people, one main store: {} barrels and {} carts are all that are used", game.barrels, game.carts);
    game.place_built(pose(Kind::Logistics, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.tick();
    assert_eq!(game.carpentry(), Some(Cargo::HorseCarts), "a logistics center's rail wants its horse carts most");
}

/// Clothing against the winter: in autumn a weaver weaves yarn into
/// clothes while people will have nothing warm by spring, and they fetch
/// them from the stores. In winter one with nothing warm walks slower than
/// one dressed, and gains a cold more a night in an unheated house.
#[test]
fn a_weaver_clothes_the_village_against_the_winter() {
    let mut game = bare_game(37);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let weaver = game.place_built(pose(Kind::Weaver, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(8);
    for n in game.npcs.iter_mut() {
        n.worn_out = 0;
    }
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 400);
    game.set_stock(Cargo::Yarn, 60);
    // Autumn.
    game.clock.tick = 2 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    let settlers: Vec<u32> = game.npcs.iter().map(|n| n.id).collect();
    run(&mut game, 5 * DAY_TICKS);
    let day = game.clock.day();
    let made = game.buildings[weaver as usize].as_ref().unwrap().made[0];
    assert!(made >= 8 && game.yarn < 60, "the weaver turns yarn into clothes ({made} made)");
    // (Those there from the start: a child born since fetches nothing from
    // a store, so may still be bare.)
    let bare: Vec<u32> = game.npcs.iter().filter(|n| !n.guest && settlers.contains(&n.id) && !n.dressed(day)).map(|n| n.id).collect();
    assert!(bare.is_empty(), "everyone dressed for the winter, but not {bare:?}");

    // Winter: two newcomers set out from the same spot, one with nothing warm.
    game.clock.tick = 3 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 3;
    let k = game.npcs.len();
    game.spawn_immigrant(40.0, 470.0);
    game.spawn_immigrant(40.0, 470.0);
    assert_eq!(game.npcs.len(), k + 2);
    game.npcs[k + 1].worn_out = 0;
    let (warm, bare) = (game.npcs[k].id, game.npcs[k + 1].id);
    // (Before either reaches the hall.)
    run(&mut game, 200);
    let gone = |id: u32| game.npcs.iter().find(|n| n.id == id).map(|n| (n.x - 40.0).hypot(n.y - 470.0)).unwrap();
    assert!(gone(bare) < gone(warm) * 0.95, "no coat, slower than in a plain one: {:.0} px against {:.0}", gone(bare), gone(warm));

    // A winter night in houses with no fuel - and no clothes left to fetch.
    for b in game.buildings.iter_mut().flatten().filter(|b| matches!(b.kind(), Kind::House | Kind::Weaver)) {
        (b.input, b.heat, b.stored) = (0, 0, 0);
    }
    for c in [Cargo::Wood, Cargo::Yarn, Cargo::Clothes] {
        game.set_stock(c, 0);
    }
    let housed: Vec<usize> = (0..game.npcs.len()).filter(|&i| game.npcs[i].home != NONE && game.npcs[i].adult(day)).take(2).collect();
    assert_eq!(housed.len(), 2);
    game.npcs[housed[1]].worn_out = 0;
    let (a, b) = (game.npcs[housed[0]].id, game.npcs[housed[1]].id);
    for n in game.npcs.iter_mut() {
        n.cold = 0;
    }
    let to_morning = DAY_TICKS - (game.clock.tick % DAY_TICKS as u64) as u32 + DAY_TICKS / 4;
    run(&mut game, to_morning);
    let cold = |id: u32| game.npcs.iter().find(|n| n.id == id).map(|n| n.cold).unwrap();
    assert_eq!(cold(b), cold(a) + COLD_UNDRESSED, "a cold more with nothing warm ({} against {})", cold(b), cold(a));
}

/// Coats: a weaver weaves coats from yarn and leather (the owner,
/// 2026-11-30; leather and wool at the leatherworker's before) while people
/// will have nothing warm by spring, and they take a coat before clothes. In
/// a coat a cold night counts one less than in clothes.
#[test]
fn a_weaver_makes_coats_warmer_than_clothes() {
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let shop = game.place_built(pose(Kind::Weaver, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(8);
    for n in game.npcs.iter_mut() {
        n.worn_out = 0;
    }
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 400);
    game.set_stock(Cargo::Yarn, 40);
    game.set_stock(Cargo::Leather, 20);
    game.set_stock(Cargo::Clothes, 20);
    // (Those there now: a child born meanwhile has not been out for clothes yet.)
    let first = game.npcs.iter().map(|n| n.id).max().unwrap_or(0);
    // Autumn.
    game.clock.tick = 2 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    run(&mut game, 5 * DAY_TICKS);
    let day = game.clock.day();
    let made = game.buildings[shop as usize].as_ref().unwrap().made[0];
    assert!(made >= 4 && game.leather < 20, "coats woven from yarn and leather ({made})");
    let coats = game.npcs.iter().filter(|n| !n.guest && n.dressed(day) && n.coat).count();
    assert!(coats > 0, "coats taken before clothes");
    assert!(game.npcs.iter().filter(|n| !n.guest && n.id <= first).all(|n| n.dressed(day)), "everyone dressed for the winter");

    // With warm coats over, the plain ones are changed for them (the owner,
    // 2026-12-03).
    game.set_stock(Cargo::Coats, 20);
    run(&mut game, 2 * DAY_TICKS);
    assert!(game.npcs.iter().filter(|n| !n.guest && n.id <= first).all(|n| n.coat), "everyone in a warm coat");

    // Winter: a night in houses with no fuel, one in a coat, one in clothes.
    game.clock.tick = 3 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 3;
    for b in game.buildings.iter_mut().flatten().filter(|b| b.kind() == Kind::House) {
        (b.input, b.heat) = (0, 0);
    }
    game.set_stock(Cargo::Wood, 0);
    let housed: Vec<usize> = (0..game.npcs.len()).filter(|&i| game.npcs[i].home != NONE && game.npcs[i].adult(day)).take(2).collect();
    assert_eq!(housed.len(), 2);
    let far = day as i32 + 100;
    (game.npcs[housed[0]].worn_out, game.npcs[housed[0]].coat) = (far, true);
    (game.npcs[housed[1]].worn_out, game.npcs[housed[1]].coat) = (far, false);
    let (warm, plain) = (game.npcs[housed[0]].id, game.npcs[housed[1]].id);
    for n in game.npcs.iter_mut() {
        n.cold = 0;
    }
    let to_morning = DAY_TICKS - (game.clock.tick % DAY_TICKS as u64) as u32 + DAY_TICKS / 4;
    run(&mut game, to_morning);
    let cold = |id: u32| game.npcs.iter().find(|n| n.id == id).map(|n| n.cold).unwrap();
    assert_eq!((cold(warm), cold(plain)), (COLD_UNHEATED - COAT_WARMTH, COLD_UNHEATED), "a coat keeps a cold off");
}

/// A pig farm: fed on any food but meat carried to it (owner, 2026-11-20),
/// its herd grows to PIG_HERD and is thinned for meat and hides, which reach
/// the stores; with only meat in the stores the herd does not grow (the
/// owner, 2026-11-20: "add a pig farm, for meat and hides").
#[test]
fn a_pig_farm_turns_any_food_but_meat_into_meat_and_hides() {
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [110.0, 140.0, 260.0, 290.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Warehouse, 120.0, 300.0, 0.0, 1.0)).unwrap();
    let sty = game.place_built(pose(Kind::PigFarm, 380.0, 400.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(10);
    for c in ashenfort::sim::npc::PIG_FEED {
        game.set_stock(c, 0);
    }
    game.set_stock(Cargo::Meat, 400);
    let herd = |game: &Game| game.buildings[sty as usize].as_ref().map_or(0, |b| b.flock);
    // (Food the town brings in - forage at midnight - is cleared away each
    // hour: only meat is left.)
    for _ in 0..3 * 24 {
        for c in ashenfort::sim::npc::PIG_FEED {
            game.set_stock(c, 0);
            game.buildings[sty as usize].as_mut().unwrap().goods[c as usize] = 0;
        }
        run(&mut game, DAY_TICKS / 24);
    }
    assert_eq!(herd(&game), PIGS_START, "only meat: no piglets");
    // Potatoes, not grain: pigs eat any food but meat.
    game.set_stock(Cargo::Potatoes, 400);
    let meat = game.stock(Cargo::Meat);
    // (A week to fill the pen, then two slaughtered at a time: hides go in
    // loads of five.)
    run(&mut game, 14 * DAY_TICKS);
    assert!(herd(&game) >= PIG_HERD - PIGS_CULLED, "fed on potatoes, the herd grew: {}", herd(&game));
    let made = game.buildings[sty as usize].as_ref().unwrap().made[0];
    assert!(made > 0, "pigs slaughtered for meat");
    let yard = game.buildings[sty as usize].as_ref().unwrap().yard;
    assert!(game.stock(Cargo::Hides) > 0, "hides carried in (yard {yard:?}, meat {meat} -> {})", game.stock(Cargo::Meat));
}

/// Buildings are locked until one of what they need stands, a marked site
/// enough (owner, 2026-11-20): a horse farm until a hay cutter, a smelter
/// until an iron mine and a coal mine or charcoal burner, the industry until
/// a forester, an armory until a weaponsmith, an arrow supply until an
/// arrowsmith, a pig farm until a farm, a garrison until a weaponsmith or
/// a fletcher is built; the player is
/// told what to build first, and the villagers found none either.
#[test]
fn buildings_are_locked_until_what_they_need_stands() {
    let mut game = bare_game(7);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    // The industry starts with a forester (owner, 2026-11-21).
    assert_eq!(game.locked(Kind::Mine), Some("BUILD A FORESTER BEFORE A STONE QUARRY"));
    assert_eq!(game.locked(Kind::Stable), Some("BUILD A FORESTER BEFORE A HORSE FARM"));
    game.place(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::Mine), None);
    let stable = pose(Kind::Stable, 120.0, 380.0, 0.0, -1.0);
    assert_eq!(game.place(stable), Err("BUILD A HAY CUTTER BEFORE A HORSE FARM"));
    assert_eq!(game.locked(Kind::Stable), Some("BUILD A HAY CUTTER BEFORE A HORSE FARM"));
    // A hay cutter only marked out does not unlock it; built, it does (the
    // owner, 2026-11-26: before, its site did).
    let cutter = game.place(pose(Kind::HayCutter, 400.0, 400.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::Stable), Some("FINISH THE HAY CUTTER BEFORE A HORSE FARM"), "its site is not enough");
    game.finish(cutter);
    assert_eq!(game.locked(Kind::Stable), None);
    assert!(game.place(stable).is_ok(), "unlocked by the hay cutter built");
    // Two needs: the first missing one is named.
    assert_eq!(game.locked(Kind::Smelter), Some("BUILD AN IRON MINE BEFORE A SMELTER"));
    // The stores of arms wait for their makers; the pig farm for a farm.
    assert_eq!(game.locked(Kind::Armory), Some("BUILD A WEAPONSMITH OR A WOODWRIGHT BEFORE AN ARMORY"));
    // (The arrowsmith a fletcher by name since 2026-11-26.)
    assert_eq!(game.locked(Kind::ArrowSupply), Some("BUILD A FLETCHER BEFORE AN ARROW SUPPLY"));
    assert_eq!(game.locked(Kind::PigFarm), Some("BUILD A FARM BEFORE A PIG FARM"));
    // A garrison waits for a weaponsmith or a fletcher, built (the owner,
    // 2026-12-01).
    assert_eq!(game.locked(Kind::Garrison), Some("BUILD A WEAPONSMITH OR A FLETCHER BEFORE A GARRISON"));
    let fletcher = game.place(pose(Kind::Arrowsmith, 400.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::Garrison), Some("FINISH THE WEAPONSMITH OR FLETCHER BEFORE A GARRISON"), "its site is not enough");
    game.finish(fletcher);
    assert_eq!(game.locked(Kind::Garrison), None);
    // The messages are made from the buildings' names (owner, 2026-11-21).
    assert_eq!(game.locked(Kind::Tannery), Some("BUILD A HUNTER'S LODGE, A SHEEP FARM OR A PIG FARM BEFORE A TANNERY"));
    // Open kinds stay open.
    for k in [Kind::House, Kind::Farm, Kind::Forager, Kind::Woodcutter, Kind::HayCutter] {
        assert_eq!(game.locked(k), None, "{} is open", k.name());
    }
}

/// No building waits for a day (the owner, 2026-12-01: "no building
/// should be locked to a timestamp"): on the first day of a game with the
/// raids on, the iron mine and the weaponsmith ask only for what they need
/// (till then they waited for the first wave's autumn and its day), the
/// ballista for nothing, and mail is wanted at once (the third wave's day
/// till earlier that day, the owner: "i dont like artificial locks").
#[test]
fn no_building_waits_for_a_day() {
    let mut game = bare_game(7);
    game.raids = true;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.clock.day(), 0);
    assert_eq!(game.locked(Kind::IronMine), Some("BUILD A FORESTER BEFORE AN IRON MINE"), "only what it needs is asked for");
    assert_eq!(game.locked(Kind::Weaponsmith), Some("BUILD A FORESTER BEFORE A WEAPONSMITH"));
    game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let smith = game.place_built(pose(Kind::Weaponsmith, 120.0, 400.0, 0.0, -1.0)).unwrap();
    let mail = |game: &Game| game.arm_wants(Kind::Weaponsmith).iter().find(|w| w.0 == Cargo::Mail).map_or(0, |w| w.1);
    assert_eq!(game.locked(Kind::Ballista), None, "the ballista waits for no wave");
    assert!(mail(&game) > 0, "mail wanted at once: {}", mail(&game));
    game.apply(Command::MakeOrder(smith, Cargo::Mail, 3)).unwrap();
    game.set_stock(Cargo::Iron, 20);
    game.set_stock(Cargo::Coal, 20);
    game.apply(Command::MakeOrder(smith, Cargo::Swords, 3)).unwrap();
    let next = |game: &Game| game.smithing_at(game.buildings[smith as usize].as_ref().unwrap());
    // (An order it has no leather for holds up no other: the mail ordered
    // stopped the swords till 2026-12-04.)
    assert_eq!(next(&game), Some(Cargo::Swords), "no leather for the mail: the swords");
    game.set_stock(Cargo::Leather, 10);
    game.apply(Command::MakeOrder(smith, Cargo::Swords, 0)).unwrap();
    assert_eq!(next(&game), Some(Cargo::Mail), "and made to order");
}

/// The new game page's FIRST WAVE (the owner, 2026-11-28: "+6days and last
/// is +12 days"): all the dead do comes that many days later - every
/// wave's day and what each wave brings, their
/// growth by the years too - so it is the same game, the dead's clock
/// started later. +6 brings the first wave in winter, +12 on the first
/// day of the second year.
#[test]
fn a_later_first_wave_moves_all_the_dead_do() {
    let game = |later: u32| {
        let mut game = bare_game(7);
        game.raids = true;
        game.wave_later = later;
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game
    };
    let normal = game(0);
    for later in [6, 12] {
        let late = game(later);
        for wave in 1..120 {
            let day = normal.raid_day(wave - 1);
            assert_eq!(late.raid_day(wave - 1), day + later, "wave {wave} {later} days later");
            assert_eq!(late.raid_mix(wave, day + later), normal.raid_mix(wave, day), "wave {wave} brings the same");
        }
    }
    assert_eq!((game(6).raid_day(0) / SEASON_DAYS) as usize % 4, ashenfort::time::WINTER, "+6: the first wave in winter");
    assert_eq!(game(12).raid_day(0), YEAR_DAYS, "+12: on the first day of the second year");
}

/// Iron step by step (the owner, 2026-11-27): a smelter waits for an iron
/// mine built, not only marked out, and a smithy - and since 2026-11-29 a
/// weaponsmith - for a smelter built - the
/// player told to finish the one that stands marked.
#[test]
fn a_smelter_waits_for_a_finished_iron_mine_and_a_smithy_for_a_finished_smelter() {
    let mut game = bare_game(7);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::Smelter), Some("BUILD AN IRON MINE BEFORE A SMELTER"));
    // (Marked with the locks off: what an iron mine itself waits for is another test's.)
    game.world.nodes.push((380.0, 380.0, Kind::IronMine.quarries().unwrap()));
    game.locks_off = true;
    let mine = game.place(pose(Kind::IronMine, 380.0, 380.0, 0.0, -1.0)).unwrap();
    game.locks_off = false;
    assert_eq!(game.locked(Kind::Smelter), Some("FINISH THE IRON MINE BEFORE A SMELTER"), "its site is not enough");
    game.finish(mine);
    let why = game.locked(Kind::Smelter);
    assert!(why.is_some_and(|w| !w.contains("IRON MINE")), "the iron mine built, the next thing is asked for: {why:?}");
    game.locks_off = true;
    let smelter = game.place(pose(Kind::Smelter, 120.0, 400.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::TileKiln, 400.0, 120.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Woodwright, 430.0, 250.0, 0.0, 1.0)).unwrap();
    game.locks_off = false;
    assert_eq!(game.locked(Kind::Smithy), Some("FINISH THE SMELTER BEFORE A SMITHY"), "its site is not enough");
    assert_eq!(game.locked(Kind::Weaponsmith), Some("FINISH THE SMELTER BEFORE A WEAPONSMITH"));
    game.finish(smelter);
    assert_eq!(game.locked(Kind::Smithy), None);
    assert_eq!(game.locked(Kind::Weaponsmith), None);
}

/// Coats and clothes are the weaver's, coats first and both to one aim (the
/// owner, 2026-11-30: "wamr coat should always be produced first over
/// cloath, they can use the same pool so dont produce cloth because there is
/// enough warm coats"): with leather it weaves coats, not clothes; with coats
/// enough in store, nothing; with no leather, clothes. A leatherworker with
/// leather and wool and no garrison makes nothing: armour is all it makes.
#[test]
fn a_weaver_weaves_coats_first_and_clothes_to_one_aim() {
    let mut game = bare_game(47);
    game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [110.0, 140.0, 260.0, 290.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let leatherworker = game.place_built(pose(Kind::Leatherworker, 330.0, 300.0, 0.0, -1.0)).unwrap();
    let weaver = game.place_built(pose(Kind::Weaver, 120.0, 300.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Yarn, 60);
    game.set_stock(Cargo::Leather, 40);
    game.set_stock(Cargo::Wool, 20);
    for c in [Cargo::Clothes, Cargo::Coats] {
        game.set_stock(c, 0);
    }
    let made = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().made[0];
    run(&mut game, 2 * DAY_TICKS);
    let (coats, clothes) = (game.count(Cargo::Coats), game.count(Cargo::Clothes));
    assert!(coats > 0 && clothes == 0, "coats first: {coats} coats, {clothes} clothes");
    assert_eq!(made(&game, leatherworker), 0, "nothing but armour at the leatherworker's");
    // Coats enough in store for the aim, and a warm one for everyone (since
    // 2026-12-03): nothing more woven.
    game.set_stock(Cargo::Coats, 100);
    let was = made(&game, weaver);
    run(&mut game, DAY_TICKS);
    assert_eq!((made(&game, weaver), game.count(Cargo::Clothes)), (was, 0), "no clothes with coats enough");
    // No leather: clothes.
    game.set_stock(Cargo::Coats, 0);
    game.set_stock(Cargo::Leather, 0);
    game.buildings[weaver as usize].as_mut().unwrap().goods[Cargo::Leather as usize] = 0;
    run(&mut game, 2 * DAY_TICKS);
    assert!(game.count(Cargo::Clothes) > 0, "clothes with no leather for coats");
}

/// A sheep farm: its shepherds' flock grows with lambs in spring to
/// FLOCK_SIZE; every sheep is shorn WOOL_SHEARS times in WOOL_ROUND days, each
/// on days of its own (since 2026-11-25; once a year in summer before) - a
/// flock's worth twice in any WOOL_ROUND, a little every day, brought in to the stores -
/// and it is thinned on the first day of autumn to FLOCK_KEEP for meat and
/// hides. Its wool is spun into yarn at the spinner's.
#[test]
fn a_sheep_farm_keeps_a_flock_for_wool() {
    let mut game = bare_game(41);
    game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [110.0, 140.0, 260.0, 290.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let fold = game.place_built(pose(Kind::SheepFarm, 380.0, 400.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Farm, 130.0, 360.0, 0.0, -1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 3_000);
    game.set_stock(Cargo::Wood, 300);
    let flock = |game: &Game| game.buildings[fold as usize].as_ref().map_or(0, |b| b.flock);
    let until = |game: &mut Game, day: u32| {
        // Nothing when already past it: the wool round runs into autumn.
        let left = (day as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4).saturating_sub(game.clock.tick);
        run(game, left as u32);
    };
    assert_eq!(flock(&game), FLOCK_START);
    // Spring: lambs.
    until(&mut game, SEASON_DAYS - 1);
    assert_eq!(flock(&game), FLOCK_SIZE, "lambs in spring, up to the most the pen keeps");
    // Over the next WOOL_ROUND the whole flock shorn WOOL_SHEARS times, a few a day.
    let made = |game: &Game| game.buildings[fold as usize].as_ref().map_or(0, |b| b.made[0]);
    let (mut most, before) = (0, made(&game));
    for day in SEASON_DAYS..SEASON_DAYS + WOOL_ROUND {
        let was = made(&game);
        until(&mut game, day);
        most = most.max(made(&game) - was);
    }
    assert_eq!(made(&game) - before, FLOCK_SIZE as u32 * WOOL_PER_HEAD as u32 * WOOL_SHEARS, "WOOL_SHEARS shearings a head in a round of WOOL_ROUND");
    assert!(most < FLOCK_SIZE as u32, "spread over the days, not all at once ({most} in one day)");
    until(&mut game, SEASON_DAYS + WOOL_ROUND + 1);
    assert!(game.wool > 0, "the wool brought in to the stores");
    // The first day of autumn: thinned for meat and hides.
    until(&mut game, 2 * SEASON_DAYS + 1);
    assert_eq!(flock(&game), FLOCK_KEEP, "thinned in autumn");
    let lying = game.buildings[fold as usize].as_ref().map_or(0, |b| b.yard[1] as u32);
    assert!(game.hides + lying >= (FLOCK_SIZE - FLOCK_KEEP) as u32, "a hide from each sheep culled");
    // Winter, no hemp: the spinner spins the wool.
    until(&mut game, 3 * SEASON_DAYS);
    game.place_built(pose(Kind::Spinner, 200.0, 280.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Hemp, 0);
    game.set_stock(Cargo::Wool, 40);
    game.set_stock(Cargo::Yarn, 0);
    run(&mut game, 3 * DAY_TICKS);
    let _ = farm;
    assert!(game.yarn > 0, "yarn spun from wool, carried in");
}

/// Villagers found an alehouse where the lived-in houses with no inn stand
/// thickest - never by a lone few - and never within ALEHOUSE_SPACING of
/// another inn, even one whose houses do not yet count as served (the
/// owner, 2026-11-22: they went up 86 px apart, and by two houses far out).
#[test]
fn an_alehouse_goes_where_the_houses_are_thickest_away_from_other_inns() {
    // Two rows of four houses about `at`, or a row of three; all lived in.
    let town = |clusters: &[((f32, f32), usize)]| {
        let mut game = bare_game(47);
        // (An alehouse needs a brewery standing: not the point here.)
        game.locks_off = true;
        game.place_built(pose(Kind::TownHall, 256.0, 470.0, 0.0, -1.0)).unwrap();
        game.plan_by_hall();
        for &((x, y), n) in clusters {
            for k in 0..n {
                let h = game.place_built(pose(Kind::House, x - 45.0 + (k % 4) as f32 * 30.0, y - 20.0 + (k / 4) as f32 * 40.0, 0.0, 1.0)).unwrap();
                game.buildings[h as usize].as_mut().unwrap().residents = 2;
            }
        }
        // (The ground the villagers can reach, worked out.)
        run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
        game
    };
    let inns = |game: &Game| game.buildings.iter().flatten().filter(|b| b.kind().is_inn()).map(|b| (b.pose.x, b.pose.y)).collect::<Vec<_>>();
    let (thick, few) = ((125.0, 110.0), (410.0, 300.0));
    let mut game = town(&[(thick, 8), (few, 3)]);
    assert!(game.found_alehouse(), "an alehouse founded");
    let ale = inns(&game)[0];
    assert!((ale.0 - thick.0).hypot(ale.1 - thick.1) < ALEHOUSE_GATHER, "among the eight houses, not the three: {ale:?}");
    // Another inn among the first houses (a site: theirs not yet served).
    let other = (395.0, 340.0);
    let mut game = town(&[(thick, 8), (other, 8)]);
    game.place(pose(Kind::Alehouse, thick.0, thick.1 + 50.0, 0.0, 1.0)).unwrap();
    assert!(game.found_alehouse(), "an alehouse founded");
    let all = inns(&game);
    let ale = all.iter().find(|p| (p.0 - thick.0).hypot(p.1 - thick.1 - 50.0) > 1.0).copied().unwrap();
    assert!((ale.0 - other.0).hypot(ale.1 - other.1) < ALEHOUSE_GATHER, "by the houses with no inn near: {ale:?}");
    assert!(all.iter().all(|p| *p == ale || (p.0 - ale.0).hypot(p.1 - ale.1) >= ALEHOUSE_SPACING), "away from the other inn");
}

/// The top bar's arrows (the owner, 2026-11-23: how close to death the
/// town is): every arrow, where it lies - sheaves in the stores, a garrison
/// among them, and the bowmen's quivers - and the ballistas' bolts.
#[test]
fn the_top_bar_counts_every_arrow() {
    let mut game = bare_game(46);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let archery = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let ballista = game.place_built(pose(Kind::Ballista, 420.0, 400.0, 0.0, -1.0)).unwrap();
    let none = game.arrow_count();
    assert_eq!((none.total(), none.bowmen, none.quivers_each_tenths()), (0, 0, None), "nothing, and no bowmen");
    game.put(archery, Cargo::Arrows, 3);
    game.put(archery, Cargo::WoodArrows, 2);
    game.put(ballista, Cargo::Bolts, 7);
    // (Bows for the recruits to fetch.)
    game.put(archery, Cargo::Bows, 4);
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.apply(Command::Hire(archery, 2, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS);
    let a = game.arrow_count();
    let quivers: u32 = game.soldiers.iter().filter(|s| s.arm.bow()).map(|s| s.arrows as u32).sum();
    let iron = game.stock(Cargo::Arrows) * ARROW_SHEAF;
    let wood = game.stock(Cargo::WoodArrows) * ARROW_SHEAF;
    assert!(a.bowmen >= 1, "bowmen hired: {a:?}");
    assert_eq!((a.stored_iron, a.stored_wood, a.quivers), (iron, wood, quivers), "where they lie: {a:?}");
    assert_eq!(a.total(), 5 * ARROW_SHEAF, "the five sheaves, in store or in the quivers: {a:?}");
    assert_eq!(a.at_posts, iron + wood, "what is in store lies at the garrison: {a:?}");
    assert_eq!(a.quivers_each_tenths(), Some(a.total() * 10 / (a.bowmen * ARROWS_CARRIED)), "full quivers each, in tenths");
    assert_eq!((a.bolts, a.bolts_at_ballistas, a.ballistas), (7, 7, 1), "the ballista's bolts");
}

/// A smelter goes midway between an iron mine and a coal mine within
/// SMELTER_COAL_NEAR of it, else beside the iron mine (the owner,
/// 2026-11-22).
#[test]
fn a_smelter_goes_between_its_mines() {
    let d = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    let (hall, iron) = ((150.5, 512.5), (600.5, 400.5));
    for coal in [(600.5, 640.5), (600.5, 800.5)] {
        let mut game = Game::with_world(World::blank(1024), 48);
        game.autonomy = false;
        game.locks_off = true;
        game.place_built(pose(Kind::TownHall, hall.0, hall.1, 1.0, 0.0)).unwrap();
        game.plan_by_hall();
        game.world.nodes = vec![(iron.0, iron.1, G_IRON), (coal.0, coal.1, G_COAL)];
        game.place_built(pose(Kind::IronMine, iron.0, iron.1, 1.0, 0.0)).unwrap();
        game.place_built(pose(Kind::CoalMine, coal.0, coal.1, 1.0, 0.0)).unwrap();
        // (The ground the villagers can reach, worked out.)
        run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
        assert!(game.found_smelter(), "a smelter founded");
        let smelter = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Smelter).map(|b| (b.pose.x, b.pose.y)).unwrap();
        if d(iron, coal) < SMELTER_COAL_NEAR {
            assert!(d(smelter, iron).max(d(smelter, coal)) < 150.0, "between the mines: {smelter:?}");
        } else {
            assert!(d(smelter, iron) <= 101.0, "beside the iron mine: {smelter:?}");
        }
    }
}

/// The smiths go where their work is wanted (the owner, 2026-11-23; before,
/// all beside a smelter). A smithy by the store with the most places of
/// work that use tools about it; no second one for a few such places left
/// without, but one by them once they are SMITHY_PLACES, SMITHY_SPACING
/// from the first. A weaponsmith by the swordsmen's garrison, an arrowsmith
/// by the archery range, and the next arrowsmith by a tower.
#[test]
fn smiths_go_where_their_work_is() {
    let d = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    let (hall, yard) = ((150.5, 512.5), (800.5, 500.5));
    let mut game = Game::with_world(World::blank(1024), 49);
    game.autonomy = false;
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, hall.0, hall.1, 1.0, 0.0)).unwrap();
    game.plan_by_hall();
    game.place_built(pose(Kind::StorageYard, yard.0, yard.1, 0.0, 1.0)).unwrap();
    // Four foresters about the far yard, one by the hall.
    for at in [(740.5, 400.5), (860.5, 400.5), (740.5, 620.5), (860.5, 620.5), (150.5, 360.5)] {
        game.place_built(pose(Kind::Woodcutter, at.0, at.1, 0.0, 1.0)).unwrap();
    }
    // (One garrison, for both smiths: a swordsmen's and an archery range
    // before 2026-11-26.)
    let (garrison, tower) = ((480.5, 180.5), (940.5, 880.5));
    game.place_built(pose(Kind::Garrison, garrison.0, garrison.1, 0.0, 1.0)).unwrap();
    // (The ground the villagers can reach, worked out.)
    run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
    let of = |game: &Game, kind: Kind| game.buildings.iter().flatten().filter(|b| b.kind() == kind).map(|b| (b.pose.x, b.pose.y)).collect::<Vec<_>>();
    assert!(game.found_smithy(), "a smithy founded");
    let first = of(&game, Kind::Smithy)[0];
    assert!(d(first, yard) < 110.0, "by the yard the four foresters stand about: {first:?}");
    assert!(!game.found_smithy(), "none for the one forester left without");
    for at in [(260.5, 360.5), (150.5, 660.5)] {
        game.place_built(pose(Kind::Woodcutter, at.0, at.1, 0.0, 1.0)).unwrap();
    }
    assert!(game.found_smithy(), "a second smithy, for three foresters");
    let second = of(&game, Kind::Smithy)[1];
    assert!(d(second, hall) < 200.0 && d(second, first) >= SMITHY_SPACING, "by the hall, away from the first: {second:?}");
    assert!(game.found_smith(Kind::Weaponsmith, hall) && game.found_smith(Kind::Arrowsmith, hall), "a weaponsmith and an arrowsmith founded");
    let (weapons, arrows) = (of(&game, Kind::Weaponsmith)[0], of(&game, Kind::Arrowsmith)[0]);
    assert!(d(weapons, garrison) <= 121.0, "the weaponsmith by the garrison: {weapons:?}");
    assert!(d(arrows, garrison) <= 121.0, "the arrowsmith by the garrison: {arrows:?}");
    game.place_built(pose(Kind::Tower, tower.0, tower.1, 0.0, 1.0)).unwrap();
    assert!(game.found_smith(Kind::Arrowsmith, hall), "another arrowsmith founded");
    let next = of(&game, Kind::Arrowsmith)[1];
    assert!(d(next, tower) <= 121.0, "the next arrowsmith by the tower: {next:?}");
}

/// A shepherd walks the whole round - the hay rack at the pen's gate, a
/// sheep out in the pen, the trough before the shed - at a sheep farm and a
/// pig farm turned every which way. (Before 2026-11-21 they stood at the
/// front all day: the round never went on, and the way to the pen was shut
/// by the trough and the rack.)
#[test]
fn shepherds_walk_their_round() {
    for (kind, dx, dy) in [(Kind::SheepFarm, 0.0, 1.0), (Kind::SheepFarm, -0.87, 0.5), (Kind::SheepFarm, 0.6, -0.8), (Kind::PigFarm, -0.97, 0.26)] {
        let mut game = bare_game(41);
        game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
        for x in [110.0, 140.0, 260.0, 290.0] {
            game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
        }
        let fold = game.place_built(pose(kind, 380.0, 400.0, dx, dy)).unwrap();
        game.npcs.clear();
        game.add_settlers(10);
        game.set_stock(Cargo::Food, 3_000);
        let spots: Vec<(f32, f32)> = {
            let p = game.buildings[fold as usize].as_ref().unwrap().pose;
            p.work_spots().iter().map(|s| p.yard_point(s.stand)).collect()
        };
        let mut reached = vec![false; spots.len()];
        for _ in 0..DAY_TICKS {
            game.tick();
            for n in game.npcs.iter().filter(|n| n.job == fold && n.state == State::Work) {
                for (k, s) in spots.iter().enumerate() {
                    reached[k] |= (n.x - s.0).hypot(n.y - s.1) < 3.0;
                }
            }
        }
        assert!(reached.iter().all(|&r| r), "{kind:?} turned ({dx}, {dy}): spots reached {reached:?}");
    }
}

/// An animal farm's pen and the lane to its gate are kept clear from the
/// day it is marked out, and no pen goes on another (the owner, 2026-11-22:
/// its fence went up only when it was finished, so a house could be put in
/// the pen meanwhile; and two sheep farms side by side had their pens over
/// each other, a shepherd stuck against the other's fold). Two farms as
/// close as they may stand: both shepherds walk the whole round.
#[test]
fn a_pen_is_kept_from_the_start_and_neighbours_walk_their_round() {
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [110.0, 140.0, 260.0, 290.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let a = game.place(pose(Kind::SheepFarm, 300.5, 400.5, 0.0, 1.0)).unwrap();
    let at = game.buildings[a as usize].as_ref().unwrap().pose;
    let pen = at.pen_box().unwrap();
    for (u, v, what) in [((pen.u.0 + pen.u.1) / 2.0, (pen.v.0 + pen.v.1) / 2.0, "pen"), (pen.u.0 - 3.0, 0.0, "lane")] {
        let (x, y) = at.world(u, v);
        let pit = pose(Kind::FirePit, x.floor() + 0.5, y.floor() + 0.5, 0.0, 1.0);
        assert_eq!(game.check_place(&pit).err(), Some("THAT GROUND IS KEPT CLEAR"), "a fire pit in the site's {what}");
    }
    // Back to back, the buildings apart: refused while the pens overlap.
    let behind = |y: f32| game.check_place(&pose(Kind::SheepFarm, 300.5, y, 0.0, -1.0));
    assert_eq!(behind(310.5).err(), Some("THAT GROUND IS KEPT CLEAR"), "a pen on the other's");
    assert!(behind(290.5).is_ok(), "the pens apart, it fits");
    game.finish(a);
    let b = (0..80).map(|k| 330.5 + k as f32).find(|&x| game.check_place(&pose(Kind::SheepFarm, x, 400.5, 0.0, 1.0)).is_ok()).expect("room beside");
    let b = game.place_built(pose(Kind::SheepFarm, b, 400.5, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(14);
    game.set_stock(Cargo::Food, 3_000);
    let spots = |i: u16| {
        let p = game.buildings[i as usize].as_ref().unwrap().pose;
        p.work_spots().iter().map(|s| p.yard_point(s.stand)).collect::<Vec<_>>()
    };
    let farms = [(a, spots(a)), (b, spots(b))];
    let mut reached = [vec![false; farms[0].1.len()], vec![false; farms[1].1.len()]];
    for _ in 0..DAY_TICKS {
        game.tick();
        for (k, (i, spots)) in farms.iter().enumerate() {
            for n in game.npcs.iter().filter(|n| n.job == *i && n.state == State::Work) {
                for (j, s) in spots.iter().enumerate() {
                    reached[k][j] |= (n.x - s.0).hypot(n.y - s.1) < 3.0;
                }
            }
        }
    }
    assert!(reached.iter().flatten().all(|&r| r), "spots reached at each farm: {reached:?}");
}

/// A weaponsmith's arms a swordsmen's garrison: swords (of iron and coal)
/// and shields; with no garrison to arm, still ARMS_FLOOR of each it has
/// the metal for (the owner, 2026-11-20: a smith with iron and coal made
/// nothing) - with no coal, shields alone, and with no leather (a shield
/// takes none). (Spears, of wood and iron, till 2026-11-23: the owner took
/// them out.)
#[test]
fn weaponsmith_arms_the_garrison() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Weaponsmith, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    game.set_stock(Cargo::Iron, 40);
    run(&mut game, 2 * DAY_TICKS);
    // (Each of its crew may be a batch into one as the floor is met.)
    let crew = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Weaponsmith).map_or(0, |b| b.jobs() as u32);
    assert!(game.shields > 0 && game.shields <= ARMS_FLOOR + crew, "no garrison: shields still made, up to the floor ({})", game.shields);
    assert_eq!(game.swords, 0, "no sword without coal");
    game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.set_stock(Cargo::Coal, 20);
    run(&mut game, 6 * DAY_TICKS);
    // (A town of 20 keeps the floor of each: a reserve by the people, `ARMS_SHARE`.)
    assert!(game.swords > 0 && game.shields > 0, "swords {} and shields {} should have been made", game.swords, game.shields);
    assert!(game.iron < 40 && game.coal < 20, "blades take iron and coal");
}

/// Weapons before armour: for a swordsmen's garrison alone, a weaponsmith's
/// makes swords first, then shields, and no mail at all till the stores
/// hold ARMOUR_AFTER_WEAPONS weapons.
#[test]
fn weapons_are_made_before_armour() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Weaponsmith, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Iron, 60);
    game.set_stock(Cargo::Coal, 40);
    // (Shields and mail take leather since 2026-12-02.)
    game.set_stock(Cargo::Leather, 60);
    // (The stores' room is worked out as the game runs.)
    game.tick();
    assert_eq!(game.armament(Kind::Weaponsmith), Some(Cargo::Swords), "a sword first");
    let mut first = None;
    for _ in 0..8 * DAY_TICKS {
        game.tick();
        if first.is_none() && game.swords + game.shields + game.mail > 0 {
            first = Some((game.swords, game.shields, game.mail));
        }
        assert!(game.mail == 0 || game.swords + game.bows >= ARMOUR_AFTER_WEAPONS, "mail with {} weapons in store", game.swords);
    }
    assert!(first.is_some_and(|(swords, shields, mail)| swords > 0 && shields == 0 && mail == 0), "swords come in first: {first:?}");
    assert!(game.swords >= ARMOUR_AFTER_WEAPONS && game.shields > 0, "swords {} and shields {}", game.swords, game.shields);
}

/// With no iron an arrowsmith's makes wooden arrows, and bowmen take them.
#[test]
fn wooden_arrows_without_iron() {
    let mut game = bare_game(45);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Arrowsmith, 256.0, 280.0, 0.0, -1.0)).unwrap();
    let archery = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.apply(Command::Hire(archery, 6, Arm::Bow)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    game.set_stock(Cargo::Iron, 0);
    run(&mut game, 4 * DAY_TICKS);
    assert_eq!(game.arrows, 0, "no iron, no iron-headed arrows");
    let bowmen: Vec<_> = game.soldiers.iter().filter(|s| s.arrows > 0).collect();
    assert!(!bowmen.is_empty() && bowmen.iter().all(|s| s.iron_arrows == 0), "bowmen should enlist with wooden arrows");
}

/// Bowmen take a sword each, no shield, from their garrison (the owner,
/// 2026-11-26): with one of the dead within a sword's reach a bowman holds
/// his place and strikes it, shooting none; further off he shoots as before.
/// The weaponsmith counts a sword for every bowman without one.
#[test]
fn bowmen_take_swords_and_strike_the_dead_beside_them() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Arm;
    let mut game = bare_game(46);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let archery = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for (c, n) in [(Cargo::Bows, 10), (Cargo::Arrows, 20)] {
        game.put(archery, c, n);
    }
    game.apply(Command::Hire(archery, 5, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert!(game.soldiers.iter().all(|s| s.arm == Arm::Bow && !s.sword), "no swords yet: none in store");
    // (No swordsmen nor riders: the swords wanted are the bowmen's.)
    assert!(game.arm_wants(Kind::Weaponsmith).iter().any(|&(c, n)| c == Cargo::Swords && n > 0), "swords wanted for the bowmen: {:?}", game.arm_wants(Kind::Weaponsmith));
    assert_eq!(game.put(archery, Cargo::Swords, 10), 10, "the bowmen's garrison keeps swords");
    run(&mut game, DAY_TICKS + 10);
    assert!(game.soldiers.iter().all(|s| s.sword), "each has a sword now");
    // One of the dead beside the first of them, slow to fall.
    let (id, at) = game.soldiers.iter().find(|s| s.visible()).map(|s| (s.id, (s.x, s.y))).unwrap();
    let mut d = Skeleton::new(900, at.0 + 2.0, at.1, DeadKind::Skeleton);
    d.hp = 200;
    game.skeletons.push(d);
    let arrows = |g: &Game| g.soldiers.iter().find(|s| s.id == id).map(|s| s.arrows).unwrap();
    let before = arrows(&game);
    for _ in 0..120 {
        game.tick();
        if let Some(d) = game.skeletons.iter_mut().find(|d| d.id == 900) {
            // (Held where it stands, the bowman beside it.)
            let s = game.soldiers.iter().find(|s| s.id == id).map(|s| (s.x, s.y)).unwrap();
            (d.x, d.y) = (s.0 + 2.0, s.1);
        }
    }
    let hp = game.skeletons.iter().find(|d| d.id == 900).map_or(0, |d| d.hp);
    assert!(hp < 200, "struck with the sword: {hp} left");
    assert_eq!(arrows(&game), before, "no arrow shot at one so near");
}

/// A company is hired in a garrison: nobody enlists before; then it fills
/// from the villagers - those who can be spared first - each taking their kit from the garrison's store, and its soldiers
/// meet at the garrison's rally point, formed up, on guard. A garrison takes
/// only as many as it houses. Disbanded, the soldiers go home and are
/// villagers again, their kit back in the store.
#[test]
fn a_company_is_hired_and_meets_at_its_rally_point() {
    use ashenfort::sim::war::{Duty, Order};
    let mut game = bare_game(33);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Mail] {
        game.put(g, c, 20);
    }
    run(&mut game, DAY_TICKS / 4);
    assert!(game.soldiers.is_empty(), "nobody enlists until a company is hired");
    game.apply(Command::Rally(g, Some((256.0, 320.0)))).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 8);
    assert!(!game.soldiers.is_empty(), "they enlist with no gold: soldiers cost none");
    let (spare, villagers, already) = (game.reserves(), game.npcs.len() + game.soldiers.len(), game.soldiers.len());
    // The company fills and meets at the rally point.
    let company = game.companies[0].id;
    let mut met = false;
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
        let c = game.company(company).unwrap();
        met = c.members.len() == 10
            && (0..c.members.len()).all(|p| {
                let at = game.place_in(0, p);
                game.soldiers.iter().any(|s| s.id == c.members[p] && s.duty == Duty::Line && (s.x - at.0).hypot(s.y - at.1) < 2.0)
            });
        if met {
            break;
        }
    }
    let c = game.company(company).unwrap();
    assert_eq!(game.soldiers.len(), 10, "ten raised");
    assert!(met, "they meet at the rally point, each in their place");
    assert!((c.anchor.0 - 256.0).hypot(c.anchor.1 - 320.0) < 1.0 && c.order == Order::Guard && !c.filling, "formed up at the rally point, on guard");
    assert!(spare < 10 - already || game.reserves() + 10 - already <= spare, "those who could be spared went first ({spare} could)");
    assert!(game.soldiers.iter().all(|s| game.npcs.iter().all(|n| n.id != s.id)), "soldiers leave the villagers");
    let held = |game: &Game, c: Cargo| game.buildings[g as usize].as_ref().unwrap().goods[c as usize];
    assert_eq!(held(&game, Cargo::Swords), 10, "each took a sword from the garrison's store");
    assert!(game.soldiers.iter().all(|s| s.armour == 2), "swordsmen put on iron armour at the garrison");
    // A second company of sixty, the ten out or not (since 2026-11-24, the
    // owner's: till then only the room it had left, fifty).
    game.apply(Command::Hire(g, 60, Arm::Sword)).unwrap();
    assert_eq!(game.companies[1].size as u32, GARRISON_SIZE, "a second company of sixty");
    game.apply(Command::Disband(game.companies[1].id)).unwrap();
    // Disbanded: home, and villagers again.
    game.apply(Command::Disband(company)).unwrap();
    for _ in 0..DAY_TICKS / 4 {
        game.tick();
        if game.soldiers.is_empty() {
            break;
        }
    }
    assert!(game.soldiers.is_empty() && game.companies.is_empty(), "all let go");
    assert_eq!(game.npcs.len(), villagers, "the soldiers are villagers again");
    assert_eq!(held(&game, Cargo::Swords), 20, "their swords back in the garrison");
}

/// Recruits fetch their own weapons (the owner, 2026-11-22): from any
/// store, or straight off the smith's shelf, then go to the garrison. A
/// garrison enlists only as many as there is kit for; one who finds no more
/// of it gives up, hands in what they fetched, and is a villager again.
#[test]
fn recruits_fetch_their_kit_from_stores_and_smiths() {
    let mut game = bare_game(33);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let barn = game.place_built(pose(Kind::Armory, 120.0, 300.0, 0.0, 1.0)).unwrap();
    let smith = game.place_built(pose(Kind::Weaponsmith, 400.0, 300.0, 0.0, 1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.put(barn, Cargo::Swords, 2);
    let shelf = |game: &mut Game, n: u8| {
        let b = game.buildings[smith as usize].as_mut().unwrap();
        (b.making, b.stored) = (Cargo::Shields, n);
    };
    shelf(&mut game, 2);
    game.apply(Command::Hire(g, 3, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.soldiers.len(), 2, "kit for two: two enlist");
    assert!(game.soldiers.iter().all(|s| s.kit_due.is_empty() && !s.recruit), "both fetched sword and shield and reached the garrison");
    // (Straight from the weaponsmith by a recruit, or - since 2026-11-24,
    // arms being fetched from a smith before any civil load - carried out
    // to them first.)
    assert_eq!(game.buildings[smith as usize].as_ref().unwrap().stored, 0, "the weaponsmith's shields taken");
    assert_eq!(game.stock(Cargo::Swords), 0, "the armory's swords taken");
    // A third: a sword, but the shield gone before they get it.
    game.put(barn, Cargo::Swords, 1);
    shelf(&mut game, 1);
    let mut gave_up = None;
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
        if let Some(s) = game.soldiers.iter().find(|s| s.kit_due == [Cargo::Shields]) {
            gave_up = Some(s.id);
            // (Wherever it is: on the shelf, or carried on to a store.)
            shelf(&mut game, 0);
            game.set_stock(Cargo::Shields, 0);
        }
        if gave_up.is_some() && game.soldiers.len() == 2 {
            break;
        }
    }
    assert!(gave_up.is_some() && game.soldiers.len() == 2, "with no shield anywhere, the third gives up");
    assert!(game.npcs.iter().any(|n| Some(n.id) == gave_up), "and is a villager again");
    assert_eq!(game.buildings[g as usize].as_ref().unwrap().goods[Cargo::Swords as usize], 1, "their sword handed in at the garrison");
    assert!(game.companies[0].filling && game.companies[0].members.len() == 2, "the company's place open again");
}

/// Arms at a smith are fetched from the first one made, before civil work,
/// and carried straight to the armory - not to the nearer town hall (the
/// owner, 2026-11-24: arms sat at the smiths as the first wave came). Two
/// swords on the shelf, under a slot's worth, with a house site waiting.
#[test]
fn arms_at_a_smith_go_to_the_armory_first() {
    let mut game = bare_game(34);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let armory = game.place_built(pose(Kind::Armory, 100.0, 320.0, 0.0, 1.0)).unwrap();
    let smith = game.place_built(pose(Kind::Weaponsmith, 400.0, 300.0, 0.0, 1.0)).unwrap();
    let site = game.place(pose(Kind::House, 330.0, 260.0, 0.0, 1.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    {
        let b = game.buildings[smith as usize].as_mut().unwrap();
        (b.making, b.stored) = (Cargo::Swords, 2);
    }
    let held = |game: &Game| game.buildings[armory as usize].as_ref().unwrap().goods[Cargo::Swords as usize];
    let mut ticks = 0;
    while held(&game) < 2 && ticks < DAY_TICKS / 2 {
        game.tick();
        ticks += 1;
    }
    assert_eq!(held(&game), 2, "both swords in the armory within half a day");
    assert!(!game.buildings[site as usize].as_ref().unwrap().built, "before the house site was finished");
}

/// A weaponsmith's full shelf - swords made and waiting, the smith stopped
/// for want of room - is cleared by the hauler's own haulers within a day,
/// every sword carried to the armory (the owner, 2026-11-24: "make sure that
/// haulers remove produced weapons from the weaponsmiths").
#[test]
fn haulers_clear_a_weaponsmiths_full_shelf() {
    let mut game = bare_game(35);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    // (Set for the 50 settlers a town hall brought till 2026-11-26.)
    game.add_settlers(50 - START_SETTLERS);
    let armory = game.place_built(pose(Kind::Armory, 100.0, 320.0, 0.0, 1.0)).unwrap();
    let hauler = game.place_built(pose(Kind::Logistics, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let smith = game.place_built(pose(Kind::Weaponsmith, 400.0, 300.0, 0.0, 1.0)).unwrap();
    // Only as many as the hauler's places (the hall's settlers sent off, no
    // newcomers), housed - the homeless take no hauler's place: haulers first
    // in the work order, so nobody else is free to carry - the jobless would
    // fetch arms too. They are hired before the shelf fills.
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 100.0, 0.0, 1.0)).unwrap();
    }
    game.npcs.clear();
    game.settlers_due = -1_000.0;
    // (One more, for the hall's guard: the hall took one of the six, and
    // the test passed only on a newcomer arriving - till roads faded
    // faster, 2026-11-29.)
    game.add_settlers(LOGISTICS_STAFF as u32 + 1);
    game.set_stock(Cargo::Food, 1_000);
    game.put(hauler, Cargo::Carts, 3);
    // (Hiring is the villagers' own doing.)
    game.autonomy = true;
    let hired = |game: &Game| game.npcs.iter().filter(|n| n.job == hauler).count();
    for _ in 0..2 * DAY_TICKS {
        if hired(&game) == LOGISTICS_STAFF as usize {
            break;
        }
        game.tick();
    }
    assert_eq!(hired(&game), LOGISTICS_STAFF as usize, "all of them hired as haulers");
    let full = {
        let b = game.buildings[smith as usize].as_mut().unwrap();
        b.making = Cargo::Swords;
        b.stored = b.yard_room();
        b.stored
    };
    let shelf = |game: &Game| game.buildings[smith as usize].as_ref().unwrap().stored;
    let armed = |game: &Game| game.buildings[armory as usize].as_ref().unwrap().goods[Cargo::Swords as usize];
    // Who carried swords off the shelf: the hauler's own haulers among them.
    let mut by_haulers = false;
    let mut ticks = 0;
    while (armed(&game) < full as u32 || shelf(&game) > 0) && ticks < DAY_TICKS {
        game.tick();
        ticks += 1;
        by_haulers |= game.npcs.iter().any(|n| n.job == hauler && n.cargo == Cargo::Swords && n.carry > 0);
    }
    assert_eq!(shelf(&game), 0, "the shelf of {full} cleared within a day ({ticks} ticks)");
    assert_eq!(armed(&game), full as u32, "every sword in the armory");
    assert!(by_haulers, "the hauler's haulers carried swords");
}

/// A company of sixty, though the garrison has soldiers out already (the
/// owner, 2026-11-24: "49 of 60 max - I want to set 60"): hired, its
/// recruits come at once - workers too, their work dropped - each taking
/// their kit from the garrison's own store before an armory's; and when
/// soldiers fall, replacements join by themselves.
#[test]
fn a_company_of_sixty_is_raised_at_once_and_kept_full() {
    let mut game = bare_game(36);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let armory = game.place_built(pose(Kind::Armory, 120.0, 300.0, 0.0, 1.0)).unwrap();
    // Seventy-two grown, ten of them at work at a carpenter's: seventy-one
    // soldiers take workers too (seventy-four, two or three of them the
    // hall's guards, never taken, till they were dropped on 2026-12-09).
    let carpenter = game.place_built(pose(Kind::Carpenter, 380.0, 280.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(72);
    for n in game.npcs.iter_mut().take(10) {
        n.job = carpenter;
    }
    game.set_stock(Cargo::Food, 5_000);
    let kit = |game: &Game, b: u16| [Cargo::Swords, Cargo::Shields].map(|c| game.buildings[b as usize].as_ref().unwrap().goods[c as usize]);
    // Eleven out already.
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 80);
        game.put(armory, c, 80);
    }
    // (A garrison keeps no more than GARRISON_KIT of each.)
    let own = kit(&game, g);
    game.apply(Command::Hire(g, 11, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 4);
    assert_eq!(game.soldiers.len(), 11, "the first eleven");
    // Sixty more: all of them, at once.
    game.apply(Command::Hire(g, 60, Arm::Sword)).unwrap();
    assert_eq!(game.companies[1].size, 60, "a company of sixty, eleven out or not");
    let people = game.people();
    run(&mut game, ENLIST_TICKS as u32 + 1);
    assert_eq!(game.soldiers.len(), 71, "the sixty enlisted at the first levy");
    assert_eq!(game.people(), people, "joining the army is no loss of people (the owner, 2026-11-26)");
    // (One of them may be spared: the one grown villager left.)
    assert!(game.npcs.iter().filter(|n| n.job == carpenter).count() <= 1, "the workers taken too, their work dropped");
    run(&mut game, DAY_TICKS / 2);
    assert!(game.soldiers.iter().all(|s| s.kit_due.is_empty()), "all kitted");
    assert_eq!(kit(&game, g), [0, 0], "the garrison's own kit taken first");
    assert_eq!(kit(&game, armory), own.map(|o| 80 - (71 - o)), "then the armory's, only what the garrison had not");
    // Five fall: replacements join by themselves.
    let company = game.companies[1].id;
    for _ in 0..5 {
        let k = game.soldiers.iter().position(|s| s.company == company).unwrap();
        let s = game.soldiers.swap_remove(k);
        game.buildings[s.garrison as usize].as_mut().unwrap().residents -= 1;
    }
    // (Five newcomers to stand in: they came faster than the 4 a day of
    // 2026-11-26.)
    game.add_settlers(5);
    // The garrison's kit gone (the armory's as it was): the armory's taken.
    for c in [Cargo::Swords, Cargo::Shields] {
        game.set_stock(c, 0);
        game.put(armory, c, 80);
    }
    run(&mut game, DAY_TICKS / 4);
    let members = game.companies.iter().find(|c| c.id == company).unwrap().members.len();
    assert_eq!(members, 60, "back to sixty");
    assert!(kit(&game, armory).iter().all(|&n| n < 80), "the replacements' kit from the armory: {:?}", kit(&game, armory));
}

/// A company drawn out in a line with the right button (`Command::Form`)
/// marches there, stands as many across as the line was long, and faces the
/// way it was drawn - not the way it came.
#[test]
fn a_company_drawn_out_in_a_line() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 256.0, 150.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 100.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    let id = game.companies[0].id;
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
        if game.company(id).unwrap().members.len() == 10 {
            break;
        }
    }
    // Sent east, drawn out facing north: five across, two deep.
    game.apply(Command::Form(id, (380.0, 300.0), (0.0, -1.0), 5)).unwrap();
    run(&mut game, DAY_TICKS / 4);
    let k = game.companies.iter().position(|c| c.id == id).unwrap();
    let c = &game.companies[k];
    // (Each soldier on the dot the line drawn out showed for them: the owner, 2026-12-03.)
    for (place, m) in c.members.iter().enumerate() {
        let dot = game.spot_in_line((380.0, 300.0), (0.0, -1.0), (c.front.min(c.members.len()), c.members.len()), 5, place);
        let s = game.soldiers.iter().find(|s| s.id == *m).unwrap();
        assert!((s.x - dot.0).hypot(s.y - dot.1) < 0.1, "soldier {place} at {:?}, the dot at {dot:?}", (s.x, s.y));
    }
    assert!(c.facing.1 < -0.99, "facing north as drawn, not east the way it came ({:?})", c.facing);
    let places: Vec<(f32, f32)> = (0..10).map(|p| game.place_in(k, p)).collect();
    assert!(places[..5].iter().all(|p| (p.1 - places[0].1).abs() < 1.0) && places[5].1 > places[0].1 + 3.0, "five across, the second rank behind: {places:?}");
}

/// Hounds come from the second raid on, more as the raids go by. One runs
/// down a villager out in the woods, quicker than they can run there; a
/// wall stops it - it runs along it. (A skeleton shut out climbs it: see
/// `shut_out_by_a_wall_a_skeleton_crowds_by_a_giant_or_climbs_it`.)
#[test]
fn hounds_run_down_the_living_but_not_over_a_wall() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    // In the woods, far from shelter: caught.
    let mut world = World::blank(512);
    for y in (300..512).step_by(5) {
        for x in (0..512).step_by(5) {
            world.plant(x as f32, y as f32, 3.0);
        }
    }
    let mut game = Game::with_world(world, 71);
    game.autonomy = false;
    assert_eq!((game.hounds_in(1), game.hounds_in(HOUNDS_FROM), game.hounds_in(99)), (0, HOUND_PACK, HOUND_PACK_MOST), "none on the first raid, then more");
    game.place_built(pose(Kind::TownHall, 256.0, 60.0, 0.0, 1.0)).unwrap();
    game.add_settlers(1);
    game.set_stock(Cargo::Food, 1_000);
    (game.npcs[0].x, game.npcs[0].y) = (256.0, 460.0);
    game.skeletons.push(Skeleton::new(0, 366.0, 460.0, DeadKind::Hound));
    run(&mut game, 600);
    assert_eq!(game.killed, 1, "the hound ran the villager down");
    // A wall across the only way in, mountains either side.
    let mut world = World::blank(512);
    for y in 180..320usize {
        for x in (0..80usize).chain(432..512) {
            world.ground[y * 512 + x] = G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 72);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 2_000);
    lay(&mut game, Kind::StoneWall, (90.0, 250.0), None, (422.0, 250.0));
    run(&mut game, FAR_REFRESH_TICKS as u32 + FAR_INSTALL_DELAY as u32 + 20);
    game.skeletons.push(Skeleton::new(0, 256.0, 150.0, DeadKind::Hound));
    let (mut deepest, mut along) = (0.0f32, 0.0f32);
    for _ in 0..2_500 {
        game.tick();
        if let Some(h) = game.skeletons.iter().find(|s| s.kind == DeadKind::Hound) {
            deepest = deepest.max(h.y);
            along = along.max((h.x - 256.0).abs());
        }
    }
    assert!(deepest < 250.0, "the hound never got past the wall: {deepest:.0}");
    assert!(along > 20.0, "it ran along the wall: {along:.0} px");
}

/// Carrion crows come from the fifth raid. One flies straight in over the
/// wall's ditch to the soldiers on it; among a company, swords cannot touch
/// it aloft - only for CROW_LOW ticks after it pecks a soldier, down low
/// among them (the owner, 2026-12-01) - and the bowmen's arrows bring it
/// down.
#[test]
fn crows_fly_over_walls_and_fall_to_shots_or_to_blades_when_low() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let (mut game, _, company) = walled_company(76);
    assert_eq!((game.crows_in(CROWS_FROM - 1), game.crows_in(CROWS_FROM), game.crows_in(99)), (0, CROW_FLOCK, CROW_FLOCK_MOST), "none before the fifth raid, then more");
    let quivers: Vec<(u8, u8)> = game.soldiers.iter().map(|s| (s.arrows, s.iron_arrows)).collect();
    for s in game.soldiers.iter_mut() {
        (s.arrows, s.iron_arrows) = (0, 0);
    }
    // (And none in store: bowmen with a store to refill at go for more.)
    for c in Cargo::QUIVER {
        game.set_stock(c, 0);
    }
    // Over the wall, 150 px north of it, as a bird flies.
    let mut crow = Skeleton::new(0, 400.0, 150.0, DeadKind::Crow);
    crow.hp = 200;
    game.skeletons.push(crow);
    let over = (0..300).find(|_| {
        game.tick();
        game.skeletons[0].y > 285.0
    });
    assert!(over.is_some_and(|t| t < 250), "at the wall in {over:?} ticks, straight over the ditch (a skeleton climbs at a crawl)");
    // Among the company, the bowmen with no arrows: aloft - pecking no one
    // for 400 ticks - no blade touches it.
    let at = game.companies.iter().find(|c| c.id == company).unwrap().anchor;
    (game.skeletons[0].x, game.skeletons[0].y, game.skeletons[0].wait) = (at.0, at.1, 400);
    run(&mut game, 300);
    assert_eq!(game.skeletons[0].hp, 200, "swords cannot reach a crow aloft");
    // Once it pecks a soldier it is down low for CROW_LOW ticks: the blades
    // strike it then, and only then.
    let (mut low, mut aloft) = (0, 0);
    for _ in 0..600 {
        let before = (game.skeletons[0].hp, game.skeletons[0].low);
        game.tick();
        let c = &game.skeletons[0];
        if c.hp < before.0 {
            if before.1 > 0 || c.low > 0 { low += 1 } else { aloft += 1 }
        }
    }
    assert!(low > 0, "blades strike a crow down low on a soldier it pecked");
    assert_eq!(aloft, 0, "and never one aloft");
    // Their arrows back: shot down.
    for (s, q) in game.soldiers.iter_mut().zip(quivers) {
        (s.arrows, s.iron_arrows) = q;
    }
    run(&mut game, 400);
    assert!(game.skeletons.first().is_none_or(|c| c.hp < 200), "the bowmen's arrows hit it");
}

/// A necromancer comes from the eighth raid. It walks to the fallen lying
/// near and raises them as skeletons, one at a time - each risen on the
/// map's edge, the body gone from where it lay; it steps away from
/// soldiers come near.
#[test]
fn a_necromancer_raises_the_fallen() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::remember::Body;
    let mut game = bare_game(77);
    // (None in Y1's raids; from Y2 by the year, `raids_and_newcomers_grow_with_the_town`.)
    assert_eq!(game.necros_in(NECROS_FROM - 1), 0, "none before the eighth raid");
    assert!(game.necros_in(99) >= 1, "and later, some");
    game.place_built(pose(Kind::TownHall, 256.0, 100.0, 0.0, 1.0)).unwrap();
    game.add_settlers(2);
    game.set_stock(Cargo::Food, 1_000);
    for (x, y) in [(300.0, 400.0), (320.0, 410.0), (290.0, 430.0)] {
        game.bodies.push(Body { x, y, at: game.clock.tick, bitten: false });
    }
    game.skeletons.push(Skeleton::new(0, 140.0, 460.0, DeadKind::Necromancer));
    // (Each as it rises: how far from the map's edge.)
    let (mut seen, mut inland) = (std::collections::HashSet::new(), 0.0f32);
    for _ in 0..400 + NECRO_RAISE as u32 * 2 {
        game.tick();
        for s in game.skeletons.iter().filter(|s| s.kind == DeadKind::Skeleton) {
            if seen.insert(s.id) {
                inland = inland.max(s.x.min(s.y).min(512.0 - s.x).min(512.0 - s.y));
            }
        }
    }
    let risen = seen.len();
    assert!(risen >= 2 && game.bodies.len() == 3 - risen, "the fallen raised one at a time: {risen} risen, {} lying", game.bodies.len());
    // (The owner, 2026-11-25: every enemy rises on the border. Till then
    // they stood up where the bodies lay, 80 px and more into this map.)
    assert!(inland <= RAID_EDGE + 16.0, "each rises on the map's edge, not where the body lay: {inland:.0} px in");
    // Near a company: it steps away from the soldiers.
    let (mut game, _, company) = walled_company(78);
    let at = game.companies.iter().find(|c| c.id == company).unwrap().anchor;
    let from = (at.0 + 30.0, at.1 + 10.0);
    game.skeletons.push(Skeleton::new(0, from.0, from.1, DeadKind::Necromancer));
    run(&mut game, 20);
    let n = &game.skeletons[0];
    let (gone, out) = ((n.x - from.0, n.y - from.1), (from.0 - at.0, from.1 - at.1));
    assert!(gone.0 * out.0 + gone.1 * out.1 > 0.0, "away from the company: {from:?} -> ({:.0},{:.0})", n.x, n.y);
}

/// The bitten turn (danger-plan.md, the owner, 2026-12-07): a villager the
/// dead cut down rises as a skeleton where they lie within the hour - not
/// before it, and not with a soldier near the body then.
#[test]
fn a_villager_cut_down_rises_within_the_hour_unless_a_soldier_is_near() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::remember::Body;
    let mut game = bare_game(79);
    game.place_built(pose(Kind::TownHall, 256.0, 60.0, 0.0, 1.0)).unwrap();
    game.add_settlers(1);
    game.set_stock(Cargo::Food, 1_000);
    (game.npcs[0].x, game.npcs[0].y) = (256.0, 420.0);
    game.skeletons.push(Skeleton::new(0, 258.0, 420.0, DeadKind::Skeleton));
    for _ in 0..200 {
        game.tick();
        if game.killed == 1 {
            break;
        }
    }
    assert_eq!(game.killed, 1, "the skeleton cut the villager down");
    let body = game.bodies[0];
    assert!(body.bitten, "bitten by the dead");
    // (Its killer taken away: only the risen one is counted.)
    game.skeletons.clear();
    run(&mut game, BITE_TICKS as u32 - 60);
    assert!(game.skeletons.is_empty() && game.bodies.len() == 1, "still lying before the hour is up");
    run(&mut game, 120);
    assert!(game.bodies.is_empty(), "the body is gone");
    assert_eq!(game.skeletons.len(), 1, "a skeleton has risen");
    let s = &game.skeletons[0];
    assert!((s.x - body.x).hypot(s.y - body.y) < 64.0, "where they lay: {:?}, the body at {:?}", (s.x, s.y), (body.x, body.y));
    // A soldier near: laid to rest for good.
    let (mut game, _, company) = walled_company(80);
    let at = game.companies.iter().find(|c| c.id == company).unwrap().anchor;
    game.bodies.push(Body { x: at.0 + 40.0, y: at.1, at: game.clock.tick, bitten: true });
    run(&mut game, BITE_TICKS as u32 + 120);
    assert!(game.skeletons.is_empty() && game.bodies.len() == 1 && !game.bodies[0].bitten, "a soldier by the body: it lies at rest");
}

/// From the tenth raid a share of the skeletons wear iron, growing raid by
/// raid up to half. Wooden arrows glance off them where they bite a bare
/// skeleton half the time; iron arrows bite about one time in three.
#[test]
fn the_armoured_dead_shrug_off_arrows() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Arrow;
    let mut game = bare_game(79);
    assert_eq!((game.armoured_in(ARMOURED_FROM - 1, 20), game.armoured_in(ARMOURED_FROM, 20), game.armoured_in(99, 20)), (0, 2, 10), "none before the tenth raid, then up to half");
    let mut hits = |kind: DeadKind, iron: bool| {
        game.skeletons.clear();
        let mut d = Skeleton::new(0, 256.0, 256.0, kind);
        d.hp = 200;
        game.skeletons.push(d);
        for _ in 0..60 {
            game.arrows_flying.push(Arrow { x: 256.0, y: 256.0, vx: 0.0, vy: 0.0, left: 1, iron, bolt: false, more: 0.0, shell: false, thunder: false, from: u16::MAX, by: None });
            game.tick();
        }
        200 - game.skeletons[0].hp as u32
    };
    let (bare_wood, iron_wood, iron_iron) = (hits(DeadKind::Skeleton, false), hits(DeadKind::Armoured, false), hits(DeadKind::Armoured, true));
    assert!(bare_wood > 15, "wooden arrows bite a bare skeleton: {bare_wood} of 60");
    assert_eq!(iron_wood, 0, "and glance off iron");
    assert!((8..=32).contains(&iron_iron), "iron arrows bite about a third: {iron_iron} of 60");
}

/// An arrow coming down 4 px from a hound strikes it - HOUND_ARROW_HIT,
/// the owner's "a little better at hitting dogs", 2026-11-26 - where 4 px
/// from a skeleton it misses (ARROW_HIT).
#[test]
fn arrows_strike_a_hound_a_little_farther_off() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Arrow;
    let mut game = bare_game(79);
    let mut hits = |kind: DeadKind| {
        game.skeletons.clear();
        let mut d = Skeleton::new(0, 256.0, 256.0, kind);
        d.hp = 200;
        game.skeletons.push(d);
        for _ in 0..20 {
            game.skeletons[0].step = (0.0, 0.0);
            (game.skeletons[0].x, game.skeletons[0].y) = (256.0, 256.0);
            game.arrows_flying.push(Arrow { x: 260.0, y: 256.0, vx: 0.0, vy: 0.0, left: 1, iron: true, bolt: false, more: 0.0, shell: false, thunder: false, from: u16::MAX, by: None });
            game.tick();
        }
        200 - game.skeletons[0].hp as u32
    };
    assert_eq!(hits(DeadKind::Skeleton), 0, "4 px off a skeleton: a miss");
    assert!(hits(DeadKind::Hound) >= 20, "4 px off a hound: every iron arrow strikes");
}

/// The bloated dead come from the twelfth raid. One makes its way to a
/// wall and bursts there, knocking a quarter off the section; one cut down
/// near a house bursts where it falls and sets the house alight.
#[test]
fn the_bloated_dead_burst() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut world = World::blank(512);
    for y in 180..320usize {
        for x in (0..80usize).chain(432..512) {
            world.ground[y * 512 + x] = G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 80);
    game.autonomy = false;
    assert_eq!((game.bloated_in(BLOATED_FROM - 1), game.bloated_in(BLOATED_FROM), game.bloated_in(BLOATED_FROM + BLOATED_EVERY), game.bloated_in(99)), (0, 2, 4, 16), "none before the twelfth raid, then two, two more every third raid, up to sixteen (twice as many since 2026-11-30)");
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    game.add_settlers(4);
    game.set_stock(Cargo::Food, 2_000);
    let line = lay(&mut game, Kind::StoneWall, (90.0, 250.0), None, (422.0, 250.0));
    run(&mut game, FAR_REFRESH_TICKS as u32 + FAR_INSTALL_DELAY as u32 + 20);
    game.skeletons.push(Skeleton::new(0, 256.0, 150.0, DeadKind::Bloated));
    for _ in 0..3_000 {
        game.tick();
        if game.skeletons.is_empty() {
            break;
        }
    }
    assert!(game.skeletons.is_empty(), "it burst");
    let sections = game.lines[line as usize].as_ref().unwrap().sections.clone();
    let hurt = sections.iter().filter_map(|&b| game.buildings[b as usize].as_ref()).filter(|b| b.progress < b.kind().build_work()).count();
    assert!(hurt >= 1, "a section of the wall knocked about");
    // Cut down near a house: it bursts there.
    let mut game = bare_game(81);
    game.place_built(pose(Kind::TownHall, 256.0, 100.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 256.0, 300.0, 0.0, -1.0)).unwrap();
    let mut d = Skeleton::new(0, 256.0, 285.0, DeadKind::Bloated);
    d.hp = 0;
    game.skeletons.push(d);
    game.tick();
    assert!(game.buildings[house as usize].as_ref().unwrap().burning > 0, "the house set alight");
}

/// The towers are of stone (the owner, 2026-11-30): a tower and a ballista
/// cost 40 stone besides their wood, and nothing sets one alight - one of
/// the bloated bursting at its foot, as it does a house - but the dead
/// still bring it down: a giant at it clubs it.
#[test]
fn a_stone_tower_does_not_burn_but_a_giant_clubs_it() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    assert_eq!((Kind::Tower.stone_cost(), Kind::Ballista.stone_cost()), (40, 40));
    for kind in [Kind::Tower, Kind::Ballista, Kind::CannonTower] {
        let mut game = bare_game(81);
        game.place_built(pose(Kind::TownHall, 256.0, 100.0, 0.0, 1.0)).unwrap();
        let t = game.place_built(pose(kind, 256.0, 300.0, 0.0, -1.0)).unwrap();
        let mut d = Skeleton::new(0, 256.0, 284.0, DeadKind::Bloated);
        d.hp = 0;
        game.skeletons.push(d);
        game.tick();
        assert_eq!(game.buildings[t as usize].as_ref().unwrap().burning, 0, "{kind:?} not set alight");
        let whole = game.buildings[t as usize].as_ref().unwrap().progress;
        game.skeletons.push(Skeleton::new(1, 256.0, 318.0, DeadKind::Giant));
        let clubbed = (0..2_000).any(|_| {
            game.tick();
            game.buildings[t as usize].as_ref().is_none_or(|b| b.progress < whole)
        });
        assert!(clubbed, "{kind:?} clubbed by the giant at it");
        assert!(game.buildings.iter().flatten().all(|b| b.burning == 0), "{kind:?}: nothing burns");
    }
}

/// No skeleton harms a tower (the owner, 2026-11-30: "make sure that
/// skeletons dont attack tower, make sure the only attack wals and climbns
/// them"; earlier that day only from before the wall it stood on): ten
/// skeletons crowding a tower's outer face leave it whole, and so do ten at
/// it inside the wall; a giant before the wall clubs it.
#[test]
fn no_skeleton_harms_a_tower_but_a_giant_does() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    for kind in [Kind::Tower, Kind::Ballista, Kind::CannonTower] {
        for (who, y) in [(DeadKind::Skeleton, 180.0), (DeadKind::Skeleton, 222.0), (DeadKind::Giant, 180.0)] {
            let mut game = bare_game(101);
            game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
            lay(&mut game, Kind::StoneWall, (60.0, 200.0), None, (452.0, 200.0));
            let p = game.fit_tower(pose(kind, 256.0, 212.0, 1.0, 0.0));
            let t = game.place_built(p).unwrap();
            let whole = game.buildings[t as usize].as_ref().unwrap().progress;
            let many = if who == DeadKind::Giant { 1 } else { 10 };
            for k in 0..many {
                game.skeletons.push(Skeleton::new(k, 246.0 + (k % 5) as f32 * 5.0, y + (k / 5) as f32 * if y < 200.0 { -5.0 } else { 5.0 }, who));
            }
            let mut hurt = false;
            for _ in 0..600 {
                game.tick();
                hurt |= game.buildings[t as usize].as_ref().is_none_or(|b| b.progress < whole);
            }
            let before = y < 200.0;
            let want = who == DeadKind::Giant;
            assert_eq!(hurt, want, "{kind:?}: {who:?} {} the wall should {}harm it", if before { "before" } else { "behind" }, if want { "" } else { "not " });
        }
    }
}

/// A garrison's food is brought from the town's stores even when the town
/// has only a little of each kind, and only kinds a garrison cannot keep for
/// long (potatoes): soldiers at home eat from it. (A war stable's until
/// 2026-11-26, when it was dropped.)
#[test]
fn a_garrison_is_fed_from_small_stores() {
    let mut game = bare_game(82);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 330.0] {
        game.place_built(pose(Kind::House, x, 300.0, 0.0, -1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 380.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 0);
    let barn = hall_barn(&game, hall);
    for (c, n) in [(Cargo::Bread, 15), (Cargo::Fish, 15), (Cargo::Potatoes, 200)] {
        game.put(barn, c, n);
    }
    let meals = |game: &Game| ashenfort::sim::npc::MEALS.iter().map(|&c| game.buildings[g as usize].as_ref().unwrap().goods[c as usize]).sum::<u32>();
    let mut most = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        most = most.max(meals(&game));
    }
    assert!(most > 0, "food carried to the garrison");
}

/// A hauler weighs a load by the most wanted for the walk (owner,
/// 2026-11-20): ten wood wanted 30 px further beats one wood near; but not
/// at any distance.
#[test]
fn haulers_weigh_need_against_the_walk() {
    use ashenfort::sim::haul::Haul;
    let mut game = bare_game(83);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let near = game.place_built(pose(Kind::FirePit, 256.0, 330.0, 0.0, 1.0)).unwrap();
    let further = game.place_built(pose(Kind::FirePit, 256.0, 360.0, 0.0, 1.0)).unwrap();
    let far = game.place_built(pose(Kind::FirePit, 256.0, 480.0, 0.0, 1.0)).unwrap();
    let load = |to: u16, amount: u32| Haul { from: hall, to, cargo: Cargo::Wood, loads: 1, urgent: false, amount, asked: false };
    let at = (256.0, 270.0);
    let cap = CARRY_MAX as u32;
    assert!(game.haul_worth(&load(further, 10), at, cap) > game.haul_worth(&load(near, 1), at, cap), "ten wood 30 px further first");
    assert!(game.haul_worth(&load(near, 10), at, cap) > game.haul_worth(&load(further, 10), at, cap), "the same wanted: the nearer");
    assert!(game.haul_worth(&load(near, 5), at, cap) > game.haul_worth(&load(far, 10), at, cap), "five near before ten far off");
    assert!(game.haul_worth(&load(further, 30), at, 3 * cap) > game.haul_worth(&load(further, 30), at, cap), "a cart carries more of it");
}

/// Soldiers' loads go before civil ones (owner, 2026-11-21): a free hand
/// takes the arrows for a tower before the wood for a fire pit that has run
/// out, though the fire pit is nearer.
#[test]
fn soldiers_loads_go_before_civil_ones() {
    let first_drop = |tower: bool| {
        let mut game = bare_game(84);
        let hall = game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::House, 180.0, 300.0, 0.0, -1.0)).unwrap();
        let pit = game.place_built(pose(Kind::FirePit, 300.0, 290.0, 0.0, 1.0)).unwrap();
        let t = if tower { game.place_built(pose(Kind::Tower, 256.0, 420.0, 0.0, -1.0)).unwrap() } else { u16::MAX };
        game.put(hall, Cargo::Wood, 60);
        game.put(hall, Cargo::Arrows, 60);
        game.add_settlers(1);
        game.settlers_due = -1_000.0;
        game.set_stock(Cargo::Food, 1_000);
        for _ in 0..DAY_TICKS {
            game.tick();
            if let Some(n) = game.npcs.iter().find(|n| n.drop != u16::MAX) {
                return (n.drop, pit, t);
            }
        }
        panic!("nobody took a load");
    };
    let (drop, pit, _) = first_drop(false);
    assert_eq!(drop, pit, "without a tower, the fire pit's wood");
    let (drop, _, tower) = first_drop(true);
    assert_eq!(drop, tower, "with one, the tower's arrows first");
}

/// A bowman out with a company that has no camp, their quiver empty, goes
/// for arrows to the nearest store with some - since 2026-12-02, with none
/// of the dead about, anywhere (`ARROW_RUN`) - and comes back with some (2026-11-21:
/// only a camp's kitchen tent refilled them, and in a long game half the
/// bowmen on guard stood with empty quivers beside a town full of arrows;
/// a camp pitched by then has none in its kitchen tent).
#[test]
fn bowmen_on_guard_fetch_arrows_when_out() {
    let mut game = bare_game(85);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let a = game.place_built(pose(Kind::Garrison, 200.0, 330.0, 1.0, 0.0)).unwrap();
    let supply = game.place_built(pose(Kind::ArrowSupply, 330.0, 250.0, 0.0, 1.0)).unwrap();
    game.add_settlers(12);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 2_000);
    game.put(a, Cargo::Bows, 10);
    game.put(a, Cargo::Arrows, 40);
    game.apply(Command::Hire(a, 5, Arm::Bow)).unwrap();
    // (More at an arrow supply, for when the garrison has run out.)
    game.put(supply, Cargo::Arrows, 30);
    // (By day, so no camp goes up for the night.)
    run(&mut game, 600);
    while game.clock.day_frac() < 0.3 || game.clock.day_frac() > 0.31 {
        game.tick();
    }
    let id = game.companies[0].id;
    game.apply(Command::Move(id, (330.0, 330.0))).unwrap();
    run(&mut game, 1_200);
    assert_eq!(game.soldiers.len(), 5, "five bowmen out");
    for s in game.soldiers.iter_mut() {
        s.arrows = 0;
        s.iron_arrows = 0;
    }
    run(&mut game, 1_200);
    let empty = game.soldiers.iter().filter(|s| s.arrows == 0).count();
    assert_eq!(empty, 0, "all five went for arrows and have some");
}

/// Soldiers eat before households (owner, 2026-11-21): with the stores
/// empty of food, a garrison's soldiers are fed from the houses' pantries
/// rather than starve beside them.
#[test]
fn soldiers_eat_from_pantries_when_the_stores_are_empty() {
    let mut game = bare_game(86);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let a = game.place_built(pose(Kind::Garrison, 200.0, 330.0, 1.0, 0.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 330.0, 300.0, 0.0, -1.0)).unwrap();
    game.add_settlers(12);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    game.put(a, Cargo::Bows, 10);
    game.put(a, Cargo::Arrows, 20);
    game.apply(Command::Hire(a, 5, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.soldiers.len(), 5, "five bowmen");
    // Every meal out of the stores and the garrison; a pantry's worth in the house.
    for c in ashenfort::sim::npc::MEALS {
        game.set_stock(c, 0);
    }
    game.buildings[house as usize].as_mut().unwrap().goods[Cargo::Bread as usize] = 40;
    run(&mut game, 2 * DAY_TICKS);
    let most = game.soldiers.iter().map(|s| s.hunger).max().unwrap_or(9);
    assert_eq!(most, 0, "fed from the pantry, two midnights on");
    assert!(game.buildings[house as usize].as_ref().unwrap().goods[Cargo::Bread as usize] < 40, "the pantry gave them their bread");
}

/// Wounds heal (genre-comparison.md, item 4): a soldier fed at midnight and
/// resting - asleep in camp, as here, or in the garrison - loses a wound a
/// day; one on watch, or gone hungry, keeps them all.
#[test]
fn a_fed_soldier_at_rest_loses_a_wound_a_day() {
    use ashenfort::sim::war::Duty;
    let mut game = bare_game(86);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let a = game.place_built(pose(Kind::Garrison, 200.0, 330.0, 1.0, 0.0)).unwrap();
    game.add_settlers(12);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    game.put(a, Cargo::Bows, 10);
    game.put(a, Cargo::Arrows, 20);
    game.apply(Command::Hire(a, 5, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.soldiers.len(), 5, "five bowmen");
    let wounds = |game: &Game| game.soldiers.iter().map(|s| s.wounds).collect::<Vec<_>>();
    game.soldiers.iter_mut().for_each(|s| s.wounds = 3);
    // (Out in camp - hired with no post, the company stands by its
    // garrison - most asleep at midnight; the watch on its feet does not
    // rest, and heals no wound that night.)
    let day = game.clock.day();
    while game.clock.day_frac() < 0.999 || game.clock.day() != day {
        game.tick();
    }
    let resting: Vec<u8> = game.soldiers.iter().map(|s| if matches!(s.duty, Duty::Garrison | Duty::Asleep) { 2 } else { 3 }).collect();
    assert!(resting.contains(&2), "some at rest: {:?}", game.soldiers.iter().map(|s| s.duty).collect::<Vec<_>>());
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(wounds(&game), resting, "a night fed at rest: a wound healed - not on watch");
    for c in ashenfort::sim::npc::MEALS {
        game.set_stock(c, 0);
    }
    run(&mut game, DAY_TICKS);
    assert_eq!(wounds(&game), resting, "a night hungry: none");
}

/// In war the war workshops are staffed first (owner, 2026-11-21): with too
/// few hands for every workplace, an arrowsmith gets all its places once the
/// dead are about, and fewer in peace.
#[test]
fn in_war_the_arrowsmiths_are_staffed_first() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let wanted = |war: bool| {
        let mut game = bare_game(87);
        game.raids = false;
        game.place_built(pose(Kind::TownHall, 256.0, 160.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::Garrison, 150.0, 300.0, 1.0, 0.0)).unwrap();
        let smith = game.place_built(pose(Kind::Arrowsmith, 360.0, 300.0, -1.0, 0.0)).unwrap();
        for (k, x) in [140.0, 180.0, 220.0].into_iter().enumerate() {
            game.place_built(pose(Kind::House, x, 420.0, 0.0, if k % 2 == 0 { 1.0 } else { -1.0 })).unwrap();
        }
        for (kind, x, y) in [(Kind::Woodcutter, 420.0, 160.0), (Kind::Forager, 100.0, 160.0), (Kind::Hunter, 420.0, 440.0)] {
            let _ = game.place_built(pose(kind, x, y, 0.0, 1.0));
        }
        game.add_settlers(40);
        only_the_housed(&mut game);
        // (Five grown for six places: the sixth was the hall's guard till
        // 2026-12-09.)
        let day = game.clock.day();
        let last = game.npcs.iter().rposition(|n| n.adult(day)).unwrap();
        game.npcs.remove(last);
        game.set_stock(Cargo::Food, 0);
        game.set_stock(Cargo::Wood, 0);
        game.set_stock(Cargo::Stone, 0);
        game.put(smith, Cargo::Wood, 10);
        if war {
            game.skeletons.push(Skeleton::new(0, 500.0, 500.0, DeadKind::Skeleton));
            game.skeletons[0].wait = u16::MAX;
        }
        run(&mut game, 200);
        let b = game.buildings[smith as usize].as_ref().unwrap();
        (b.wanted, b.kind().jobs())
    };
    let (peace, jobs) = wanted(false);
    let (war, _) = wanted(true);
    assert_eq!(war, jobs, "in war, all its places");
    assert!(peace < jobs, "in peace fewer, by the plan: {peace} of {jobs}");
}

/// The main army grows by the wave, not by the town (the owner,
/// 2026-12-02): 20 plain skeletons at the first, 150 at the last of Y2
/// (wave 12), some 20% more a wave between and after, without end; the
/// newcomers making up their minds to come grow with the town.
#[test]
fn raids_grow_by_the_wave_and_newcomers_with_the_town() {
    let town = |people: u32| {
        let mut game = bare_game(73);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game.add_settlers(people);
        game.set_stock(Cargo::Food, 100_000);
        game.tick();
        game
    };
    let (small, big) = (town(20), town(200));
    let at = |game: &Game, years: f32| (1..400).find(|&w| game.years_in(game.raid_day(w - 1)) >= years).unwrap();
    let y2_last = at(&small, 2.0) - 1;
    assert_eq!(y2_last, MAIN_Y2_WAVE, "wave {MAIN_Y2_WAVE} is the last of Y2");
    for game in [&small, &big] {
        assert_eq!(game.raid_size(1), 20, "the first wave 20, whatever the town");
        assert_eq!(game.raid_size(MAIN_Y2_WAVE), 150, "150 at the last of Y2");
    }
    assert_eq!(small.raid_size(2), 24, "some 20% more a wave");
    assert_eq!(small.raid_size(MAIN_Y2_WAVE + 1), 180, "and on after Y2 at that");
    assert!(small.raid_size(200) > 10_000, "no end to it: {}", small.raid_size(200));
    // The armoured come on top of the plain skeletons.
    let mix = |w: u32| small.raid_mix(w, small.raid_day(w - 1));
    let w = (1..100).find(|&w| mix(w).armoured > 0).expect("armoured by wave 100");
    assert_eq!(mix(w).skeletons, small.raid_size(w), "{} plain and {} armoured", mix(w).skeletons, mix(w).armoured);
    let (mid2, mid3) = (at(&big, 2.5), at(&big, 3.5));
    // (Giants and necromancers by how many the field holds: with none on
    // it, a raid brings them all.)
    let day = |w: u32| big.raid_day(w - 1);
    // (Twice as many giants since 2026-11-30, the owner's.)
    assert!((6..=12).contains(&big.giants_wanted(day(mid2))), "about eight giants by mid Y3: {}", big.giants_wanted(day(mid2)));
    assert!((60..=100).contains(&big.giants_wanted(day(mid3))), "sixty to a hundred by mid Y4: {}", big.giants_wanted(day(mid3)));
    assert_eq!(big.giants_in(mid3), big.giants_wanted(day(mid3)), "a raid onto an empty field brings them all");
    assert!(big.necros_in(mid2) >= 1, "a necromancer by mid Y3: {}", big.necros_in(mid2));
    assert!(big.necros_in(mid3) >= 5, "more by mid Y4: {}", big.necros_in(mid3));
    // The kinds that come raid by raid keep the old pace in Y2's daily raids.
    let (y2, later) = (at(&big, 1.0), at(&big, 1.5));
    assert_eq!(big.kinds_wave(y2 - 1), y2 - 1, "Y1's raids as they are");
    assert!(big.kinds_wave(later) - big.kinds_wave(y2) <= (day(later) - day(y2)) / RAID_DAYS_LATER + 1, "a raid every {RAID_DAYS_LATER} days for them from Y2: {} to {}", big.kinds_wave(y2), big.kinds_wave(later));
    // A day's newcomers making up their minds (the most waiting in a day).
    // (The people counted before the day: its group comes since
    // 2026-11-26, roofs or not, and would be counted too.)
    let due = |mut game: Game| {
        game.settlers_due = 0.0;
        let people = (game.npcs.len() + game.soldiers.len()) as f32;
        let mut most = 0.0f32;
        for _ in 0..DAY_TICKS {
            game.tick();
            most = most.max(game.settlers_due);
        }
        (most, IMMIGRANTS_PER_DAY + people * IMMIGRANT_SHARE)
    };
    for (got, want) in [due(town(20)), due(town(200))] {
        assert!((got - want).abs() < 2.0, "a day's newcomers: {got:.0}, {want:.0} wanted (10.9 and 9.1% of the town)");
    }
}

/// With no one left alive in a real game, the town has fallen: the day is
/// kept and no more newcomers make up their minds to come; its score holds
/// its record. The table keeps the ten longest-held towns, longest first.
#[test]
fn the_town_falls_when_no_one_is_left() {
    use ashenfort::sim::score::{rank, Score, BEST};
    let mut game = bare_game(74);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.add_settlers(4);
    game.set_stock(Cargo::Food, 1_000);
    game.raids = true;
    run(&mut game, 300);
    assert!(game.over.is_none() && game.peak > 0, "a town with people stands");
    let peak = game.peak;
    for n in game.npcs.iter_mut() {
        n.state = State::Gone;
    }
    run(&mut game, 100);
    assert_eq!(game.over, Some(game.clock.day()), "no one left: fallen");
    let due = game.settlers_due;
    run(&mut game, DAY_TICKS);
    assert!(game.settlers_due <= due, "no one comes to a fallen town");
    let score = game.score();
    assert!(score.peak == peak && score.days == game.over.unwrap() - game.founded);
    assert_eq!(Score::parse(&score.line()), Some(score.clone()), "a score reads back as written");
    // The table: longest first, ten at most.
    let mut table: Vec<Score> = (0..BEST as u32).map(|k| Score { days: 100 - k * 10, ..Score::default() }).collect();
    assert_eq!(rank(&mut table, Score { days: 55, ..Score::default() }), Some(5));
    assert_eq!((table.len(), table[5].days, table[9].days), (BEST, 55, 20), "in its place, the shortest dropped");
    assert_eq!(rank(&mut table, Score { days: 1, ..Score::default() }), None, "too short for the ten");
}

/// The dead come on the morning they are due, walk in on the town and set
/// what stands in it alight (the houses, the hall's yards), tearing at it
/// as it burns (since 2026-11-29: siege-plan.md, B) - and a building they
/// are at falls, torn down or burnt out.
#[test]
fn the_dead_come_and_houses_burn() {
    let mut game = bare_game(35);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [160.0, 190.0, 320.0, 350.0] {
        game.place_built(pose(Kind::House, x, 300.0, 0.0, -1.0)).unwrap();
    }
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.raids = true;
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.first_raid(), 2 * SEASON_DAYS + SEASON_DAYS / 2, "mid-autumn of the first year");
    assert!(game.skeletons.is_empty(), "not before the first raid");
    // On to the night before the first raid.
    game.clock.tick = (game.first_raid() as u64 - 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
    run(&mut game, DAY_TICKS);
    assert_eq!(game.raids_sent, 1);
    let alight = (0..DAY_TICKS).any(|_| {
        game.tick();
        game.buildings.iter().flatten().any(|b| b.burning > 0)
    });
    assert!(alight, "the dead should set a building alight");
    // (The homeless pitch tents and camp fires as the houses fall - more of
    // them since children grow up in 24 days, 2026-11-30 - so those are
    // left out of the count.)
    let built = |game: &Game| game.buildings.iter().flatten().filter(|b| !matches!(b.kind(), Kind::Tent | Kind::CampFire)).count();
    let standing = built(&game);
    run(&mut game, BURN_TICKS + DAY_TICKS / 4);
    assert!(game.burnt + game.smashed > 0 && built(&game) < standing, "a building they are at falls: {} burnt, {} torn down", game.burnt, game.smashed);
}

/// The dead rise at the edge of the map (owner, 2026-11-21), the way the
/// raid comes from - far beyond RAID_DISTANCE - and, far out and out of
/// sight, hurry along their way at DEAD_FAR_PACE times their pace (since
/// 2026-11-30); in sight they walk at their pace. Then on to the town as
/// ever.
#[test]
fn the_dead_rise_at_the_map_edge_and_hurry_unseen() {
    let mut game = Game::with_world(World::blank(4096), 36);
    game.autonomy = false;
    let (hx, hy) = (2048.0, 2048.0);
    game.place_built(pose(Kind::TownHall, hx, hy, 0.0, 1.0)).unwrap();
    for x in [1950.0, 1980.0, 2110.0, 2140.0] {
        game.place_built(pose(Kind::House, x, 2140.0, 0.0, -1.0)).unwrap();
    }
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.raids = true;
    run(&mut game, DAY_TICKS / 2);
    game.clock.tick = (game.first_raid() as u64 - 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
    while game.raids_sent == 0 {
        game.tick();
    }
    let from = game.raid_from.expect("where the raid rose");
    let out = (from.0 - hx).hypot(from.1 - hy);
    assert!(out > 1900.0, "risen by the map's edge, {out:.0} out");
    let nearest = |g: &Game| g.skeletons.iter().map(|s| (s.x - hx).hypot(s.y - hy)).fold(f32::MAX, f32::min);
    // In sight, at their pace.
    game.lod = true;
    game.view = Some(ashenfort::sim::View::of(from.0, from.1, 600.0, 600.0, 1));
    let was = nearest(&game);
    run(&mut game, 100);
    assert!(was - nearest(&game) < 100.0 * SKELETON_SPEED * 1.5, "seen, they walk: {:.0} px in 100 ticks", was - nearest(&game));
    // Out of sight, they hurry - at DEAD_FAR_PACE times their pace (the
    // owner, 2026-11-30: "a gentler speed-up"; some ninety times till then).
    game.view = None;
    let was = nearest(&game);
    run(&mut game, 100);
    let went = was - nearest(&game);
    assert!(went > 100.0 * SKELETON_SPEED * 2.0 && went < 100.0 * SKELETON_SPEED * DEAD_FAR_PACE * 1.5, "unseen, they hurry, gently: {went:.0} px in 100 ticks");
    let mut ticks = 0;
    while nearest(&game) > RAID_DISTANCE + 10.0 && ticks < 2_000 {
        game.tick();
        ticks += 1;
    }
    assert!(ticks < 2_000, "unseen, in the town's reach in {ticks} ticks more");
    // And on to the town: at the nearest of its buildings within the day
    // (the hall or a house, whichever lies before them, since 2026-11-29 -
    // till then all to the hall first), and setting the town alight - when,
    // hangs on who steps out past a house for them to chase (some 6,500
    // ticks on with each walker moved in turn, 15,300 with the walkers
    // moved ahead, 2026-11-22), so within three days.
    let to_town = |g: &Game| g.skeletons.iter().flat_map(|s| g.buildings.iter().flatten().map(move |b| (s.x - b.pose.x).hypot(s.y - b.pose.y))).fold(f32::MAX, f32::min);
    let mut at_town = None;
    let alight = (0..3 * DAY_TICKS).any(|t| {
        game.tick();
        if at_town.is_none() && to_town(&game) < 60.0 {
            at_town = Some(t);
        }
        game.buildings.iter().flatten().any(|b| b.burning > 0)
    });
    assert!(at_town.is_some_and(|t| t < DAY_TICKS), "on to the town within the day: {at_town:?}");
    assert!(alight, "and setting the town alight");
}

/// The dead rise on the map's edge, without exception (the owner,
/// 2026-11-25: "any enemy spawn must be on the world border"): with the
/// whole east side, the way the first raids come from, a mountain range, the
/// raid rises on the edge elsewhere - before, it rose nearer the town - and
/// every one of them by the border.
#[test]
fn the_dead_rise_on_the_edge_even_with_their_side_shut() {
    let mut world = World::blank(1024);
    for y in 0..1024 {
        for x in 800..1024 {
            world.ground[y * 1024 + x] = ashenfort::world::G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 36);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 420.0, 512.0, 0.0, 1.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    game.raids = true;
    run(&mut game, DAY_TICKS / 2);
    game.clock.tick = (game.first_raid() as u64 - 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
    while game.raids_sent == 0 {
        game.tick();
    }
    let border = |x: f32, y: f32| x.min(y).min(1024.0 - x).min(1024.0 - y);
    let (fx, fy) = game.raid_from.expect("where the raid rose");
    assert!(border(fx, fy) <= RAID_EDGE + 1.0, "risen on the edge: ({fx:.0}, {fy:.0})");
    assert!(fx < 800.0, "not in the mountains");
    assert!(!game.skeletons.is_empty());
    for s in &game.skeletons {
        assert!(border(s.x, s.y) <= 50.0, "every one by the border: ({:.0}, {:.0})", s.x, s.y);
    }
}

/// When the dead come near, companies on guard go out and put them down,
/// and then go back to their posts. Nobody jumps.
#[test]
fn companies_put_down_the_dead() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = bare_game(37);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let barracks = game.place_built(pose(Kind::Garrison, 180.0, 400.0, 0.0, -1.0)).unwrap();
    let archery = game.place_built(pose(Kind::Garrison, 340.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for (g, c, n) in [(barracks, Cargo::Swords, 10), (barracks, Cargo::Shields, 10), (archery, Cargo::Bows, 10), (archery, Cargo::Arrows, 20)] {
        game.put(g, c, n);
    }
    game.apply(Command::Hire(barracks, 8, Arm::Sword)).unwrap();
    game.apply(Command::Hire(archery, 6, Arm::Bow)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    assert!(game.under_arms().1 > 0 && game.under_arms().0 > game.under_arms().1, "both garrisons should have recruited: {:?}", game.under_arms());
    for k in 0..4 {
        let (x, y) = (420.0 + k as f32 * 6.0, 300.0);
        game.skeletons.push(Skeleton { id: k, x, y, hp: SKELETON_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (x, y), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    }
    // Nobody jumps: soldiers seen on one tick are no more than a step from
    // where they were the tick before (coming out of a building, they appear
    // at its door).
    let mut seen: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut jumps = Vec::new();
    let mut went = false;
    for _ in 0..DAY_TICKS / 4 + 40 {
        game.tick();
        went |= game.companies.iter().any(|c| (c.anchor.0 - c.post.0).hypot(c.anchor.1 - c.post.1) > 20.0);
        let visible: Vec<_> = game.soldiers.iter().filter(|s| s.visible()).collect();
        for s in &visible {
            if let Some(&(x, y)) = seen.get(&s.id)
                && (s.x - x).hypot(s.y - y) > 4.0
                && jumps.len() < 8
            {
                jumps.push(format!("{} {:?} from ({x:.0},{y:.0}) to ({:.0},{:.0})", s.id, s.duty, s.x, s.y));
            }
        }
        seen = visible.iter().map(|s| (s.id, (s.x, s.y))).collect();
    }
    assert!(went, "the companies should go out against them");
    assert!(jumps.is_empty(), "soldiers jumped: {jumps:#?}");
    assert!(game.skeletons.is_empty() && game.slain == 4, "the dead should be put down: {} left", game.skeletons.len());
    assert!(game.companies.iter().all(|c| (c.anchor.0 - c.post.0).hypot(c.anchor.1 - c.post.1) < 3.0), "and the companies back at their posts");
}

/// A tower's crew is set by its slider (`Command::Crew`): raised, cut,
/// let go. The places it leaves open go to the grown villagers hiding in
/// the tower, who shoot from them with its arrows (the owner, 2026-11-26).
#[test]
fn a_towers_crew_is_set_and_its_refugees_take_the_open_places() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
    let t = game.place_built(pose(Kind::Tower, 300.0, 320.0, 0.0, -1.0)).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 1_000);
    let crew = |game: &Game| game.companies.iter().find(|c| c.home == t).map(|c| c.size);
    game.apply(Command::Crew(t, 4)).unwrap();
    assert_eq!(crew(&game), Some(4), "a crew of four raised");
    game.apply(Command::Crew(t, 2)).unwrap();
    assert_eq!(crew(&game), Some(2), "cut to two");
    game.apply(Command::Crew(t, 0)).unwrap();
    assert_eq!(crew(&game), None, "let go");
    // Twelve grown villagers hiding in it, one of the dead in its reach:
    // ten of them up at its places, shooting.
    game.buildings[t as usize].as_mut().unwrap().goods[Cargo::Arrows as usize] = 20;
    let door = game.buildings[t as usize].as_ref().unwrap().door_px();
    let day = game.clock.day();
    let hiding: Vec<u32> = game.npcs.iter().filter(|n| n.adult(day)).take(12).map(|n| n.id).collect();
    assert_eq!(hiding.len(), 12);
    for n in game.npcs.iter_mut().filter(|n| hiding.contains(&n.id)) {
        (n.state, n.at, n.x, n.y) = (State::Hide, t, door.0, door.1);
    }
    // (Near enough to keep them hiding: within FEAR_RADIUS; held still.)
    let mut dead = Skeleton::new(0, 300.0, 370.0, DeadKind::Skeleton);
    dead.hp = 200;
    game.skeletons.push(dead);
    for _ in 0..200 {
        (game.skeletons[0].x, game.skeletons[0].y, game.skeletons[0].step) = (300.0, 370.0, (0.0, 0.0));
        game.tick();
    }
    // (A guard on duty may stand by as well, with no place left for it.)
    assert_eq!(game.tower_up.len(), TOWER_ARCHERS, "ten of the twelve up");
    assert!(game.tower_up.iter().all(|id| hiding.contains(id)), "all of them those hiding there");
    assert!(game.npcs.iter().filter(|n| game.tower_up.contains(&n.id)).all(|n| game.on_tower(n) == Some(t)), "and counted as up on it");
    assert!(game.skeletons.first().is_some_and(|d| d.hp < 200), "and shooting");
}

/// With a crow after them, a villager runs past the nearest shelter to one
/// under a manned tower's bows; from the dead on foot, to the nearest as
/// ever (the owner, 2026-11-24).
#[test]
fn from_crows_villagers_run_to_shelter_under_a_tower() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = bare_game(43);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 90.0, 0.0, 1.0)).unwrap();
    let t = game.place_built(pose(Kind::Tower, 256.0, 200.0, 0.0, -1.0)).unwrap();
    let covered = game.place_built(pose(Kind::StorageYard, 256.0, 280.0, 0.0, 1.0)).unwrap();
    let open = game.place_built(pose(Kind::StorageYard, 256.0, 400.0, 0.0, 1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    // (Manned by its own crew: the hall's guards went up till 2026-12-09.)
    game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
    game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
    game.apply(Command::Crew(t, TOWER_ARCHERS as u8)).unwrap();
    // (A quarter of a day, for the crew to go up and the ways to the
    // shelters to be found.)
    run(&mut game, DAY_TICKS / 4);
    assert!(game.manned_by_soldiers(t), "its crew should go up the tower");
    for (kind, to) in [(DeadKind::Skeleton, open), (DeadKind::Crow, covered)] {
        let i = game.npcs.iter().position(|n| n.visible() && n.job != hall && !n.bow && n.state != State::Flee).expect("a villager about");
        let id = game.npcs[i].id;
        // (They take fright every tenth tick: held there till then.)
        for _ in 0..10 {
            let mut dead = Skeleton::new(0, 310.0, 370.0, kind);
            dead.hp = 200;
            game.skeletons = vec![dead];
            let n = &mut game.npcs[i];
            if n.state != State::Flee {
                (n.x, n.y, n.state) = (256.0, 370.0, State::Wait);
            }
            game.tick();
        }
        let n = game.npcs.iter().find(|n| n.id == id).unwrap();
        assert_eq!((n.state, n.dest), (State::Flee, to), "from a {kind:?}: the yard by the tower is {covered}, the nearer one {open}");
    }
}

/// The tower is open from the start (the owner, 2026-11-26; a war stable
/// first 2026-11-24 to 26, dropped since). The garrison was too till
/// 2026-12-01; since, it waits for a weaponsmith or a fletcher
/// (`buildings_are_locked_until_what_they_need_stands`).
#[test]
fn the_tower_is_open_from_the_start() {
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    assert!(game.locked(Kind::Tower).is_none(), "the tower open with nothing else built");
    assert!(game.locked(Kind::Garrison).is_some(), "the garrison waits for a weaponsmith or a fletcher");
}

/// One garrison raises both (the owner, 2026-11-26: the bowmen's and the
/// swordsmen's garrisons merged, a hire button for each): a company of
/// swordsmen and one of bowmen hired in it, each recruit of his company's
/// arm and with its kit.
#[test]
fn one_garrison_raises_swordsmen_and_bowmen() {
    let mut game = bare_game(46);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    for (c, n) in [(Cargo::Swords, 10), (Cargo::Shields, 10), (Cargo::Bows, 10), (Cargo::Arrows, 20)] {
        game.put(g, c, n);
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.apply(Command::Hire(g, 5, Arm::Sword)).unwrap();
    game.apply(Command::Hire(g, 5, Arm::Bow)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    let of = |arm: Arm| game.soldiers.iter().filter(|s| s.garrison == g && s.arm == arm).count();
    assert_eq!((of(Arm::Sword), of(Arm::Bow)), (5, 5), "five of each");
    for c in game.companies.iter().filter(|c| c.home == g) {
        assert!(game.soldiers.iter().filter(|s| s.company == c.id).all(|s| s.arm == c.arm), "each in a company of his own arm");
    }
    assert!(game.soldiers.iter().filter(|s| s.arm == Arm::Bow).all(|s| s.arrows > 0), "the bowmen with arrows");
    assert_eq!((game.stock(Cargo::Shields), game.stock(Cargo::Bows)), (5, 5), "a shield to each swordsman, a bow to each bowman");
}

/// A company waiting for its kit holds no other back (2026-11-27: iron arms
/// come with the first wave, the bows before it): with no sword in the
/// town, the swordsmen hired first in a garrison wait, and the bowmen
/// hired after them in the same garrison are raised all the same. (Only
/// the garrison's first short company was looked at till then.)
#[test]
fn bowmen_are_raised_while_the_swordsmen_wait_for_swords() {
    let mut game = bare_game(46);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    for (c, n) in [(Cargo::Bows, 10), (Cargo::Arrows, 20)] {
        game.put(g, c, n);
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.apply(Command::Hire(g, 5, Arm::Sword)).unwrap();
    game.apply(Command::Hire(g, 5, Arm::Bow)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    let of = |arm: Arm| game.soldiers.iter().filter(|s| s.garrison == g && s.arm == arm).count();
    assert_eq!((of(Arm::Sword), of(Arm::Bow)), (0, 5), "no swordsman without a sword, the five bowmen all the same");
}

/// Swords and shields wanted and no iron in the town: the weaponsmith's
/// smiths have no work (the card: SHORT OF IRON), and do not go in and out
/// of the door. (Till 2026-11-28 a batch of shields was begun without a
/// look for the iron of their rims, could not be finished, and its smiths
/// thought again every tick - at work, on the way to work - for as long as
/// there was no iron.)
#[test]
fn smiths_with_no_iron_for_the_batch_do_not_flicker_at_the_door() {
    use ashenfort::sim::why::Why;
    let mut game = bare_game(46);
    game.raids = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let smith = game.place_built(pose(Kind::Weaponsmith, 120.0, 300.0, 1.0, 0.0)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    game.apply(Command::Hire(g, 5, Arm::Sword)).unwrap();
    let (mut set_out, mut was): (u32, std::collections::HashMap<u32, State>) = (0, Default::default());
    // (Three quarters of a day: after a whole day with no work its places
    // are no longer wanted, `plan_places`.)
    let mut said = false;
    for _ in 0..3 * DAY_TICKS / 4 {
        game.tick();
        said |= game.why(smith) == Some(Why::Short(Cargo::Iron));
        for n in game.npcs.iter().filter(|n| n.job == smith) {
            set_out += (n.state == State::ToWork && was.insert(n.id, n.state) != Some(State::ToWork)) as u32;
            was.insert(n.id, n.state);
        }
    }
    assert!(!was.is_empty(), "the weaponsmith has its smiths");
    assert!(said, "the weaponsmith says it is short of iron");
    assert!(set_out < 30, "its smiths set out for work {set_out} times in a day");
}

/// The militia (the owner, 2026-11-26; the town hall's since 2026-12-04, with
/// a wooden shield needed): the woodwright is open with a forester alone;
/// a hall with wooden spears but no shields raises nobody; with a
/// woodwright making both from wood, no iron, it raises the company, each
/// with a spear and a shield, and they put down the dead.
#[test]
fn militia_are_raised_with_wooden_arms_and_fight() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Arm;
    let mut game = bare_game(43);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    assert!(game.locked(Kind::Woodwright).is_none(), "the woodwright open with a forester alone");
    for x in [100.0, 130.0, 160.0, 350.0, 380.0, 410.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::StorageYard, 330.0, 200.0, 0.0, 1.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 3_000);
    game.set_stock(Cargo::Wood, 600);
    game.set_stock(Cargo::Iron, 0);
    game.set_stock(Cargo::WoodSpears, 4);
    game.apply(Command::Hire(hall, 4, Arm::Militia)).unwrap();
    let militia = |g: &Game| g.soldiers.iter().filter(|s| s.arm == Arm::Militia).count();
    run(&mut game, DAY_TICKS / 8);
    assert_eq!(militia(&game), 0, "no militiaman raised without a wooden shield");
    game.place_built(pose(Kind::Woodwright, 180.0, 300.0, 0.0, -1.0)).unwrap();
    let raised = (0..4 * DAY_TICKS).any(|_| {
        game.tick();
        militia(&game) >= 4 && game.soldiers.iter().filter(|s| s.arm == Arm::Militia).all(|s| s.shield && s.kit_due.is_empty())
    });
    assert!(raised, "four militia raised, each with a spear and a wooden shield: {} of them, {} shields, spears {} shields {} in store", militia(&game), game.soldiers.iter().filter(|s| s.shield).count(), game.stock(Cargo::WoodSpears), game.stock(Cargo::WoodShields));
    assert!(game.soldiers.iter().filter(|s| s.arm == Arm::Militia).all(|s| s.toughness() == SOLDIER_WOUNDS + WOOD_SHIELD_WOUNDS + if s.armour == 1 { LEATHER_WOUNDS } else { 0 }), "a wooden shield takes a blow more");
    // One of the dead walks up to them where they stand.
    let c = game.companies.iter().find(|c| c.home == hall).unwrap().anchor;
    game.skeletons.push(Skeleton::new(0, c.0 + 30.0, c.1, DeadKind::Skeleton));
    run(&mut game, DAY_TICKS / 6);
    assert!(game.skeletons.is_empty() && game.slain >= 1, "the militia put it down: {} left", game.skeletons.len());
}

/// What the wave timer's tip tells of the next raid (`Game::raid_mix`)
/// is what comes (the owner, 2026-11-27: the enemies listed on hover).
#[test]
fn the_raid_told_ahead_is_the_raid_that_comes() {
    use ashenfort::sim::dead::{DeadKind, RaidMix};
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 3_000);
    game.raids = true;
    run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
    for _ in 0..2 {
        let (day, _) = game.next_raid().expect("a raid ahead");
        // (Sent at dawn, a quarter into its day. The clock put on days at
        // once, the town is let settle first - those who missed their meals
        // die - for the raid grows with the people, told as it is now.)
        game.clock.tick = day as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 - 5;
        run(&mut game, 3);
        let told = game.raid_mix(game.raids_sent + 1, day);
        game.skeletons.clear();
        run(&mut game, 7);
        let n = |k: DeadKind| game.skeletons.iter().filter(|s| s.kind == k).count() as u32;
        let came = RaidMix { skeletons: n(DeadKind::Skeleton), armoured: n(DeadKind::Armoured), giants: n(DeadKind::Giant), hounds: n(DeadKind::Hound), crows: n(DeadKind::Crow), bloated: n(DeadKind::Bloated), necros: n(DeadKind::Necromancer) };
        assert!(told.total() > 0 && told == came, "told {told:?}, came {came:?}");
    }
}

/// The dead are drawn to a garrison before the town hall and the houses
/// by it (the owner, 2026-11-26: "a magnetic pull"): one coming in from
/// the north, the hall to the south, a garrison off to the east, goes to
/// the garrison.
#[test]
fn the_dead_make_for_a_garrison_first() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 150.0, 400.0, 0.0, 1.0)).unwrap();
    for x in [110.0, 190.0] {
        game.place_built(pose(Kind::House, x, 340.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 400.0, 250.0, -1.0, 0.0)).unwrap();
    game.npcs.clear();
    run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
    let mut dead = Skeleton::new(0, 250.0, 120.0, DeadKind::Skeleton);
    dead.hp = 200;
    game.skeletons.push(dead);
    let at = game.buildings[g as usize].as_ref().unwrap().pose;
    let near = (0..3_000).any(|_| {
        game.tick();
        game.skeletons.first().is_some_and(|s| (s.x - at.x).hypot(s.y - at.y) < 30.0)
    });
    let s = game.skeletons.first().map(|s| (s.x, s.y));
    assert!(near, "the skeleton went to the garrison: at {s:?}");
}

/// Coal and iron mines wait for a stone quarry (the owner, 2026-11-26),
/// open as soon as one is marked; the iron mine then waits for a coal mine
/// built, not only marked out (the owner, 2026-11-29).
#[test]
fn coal_and_iron_mines_wait_for_a_stone_mine() {
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    for kind in [Kind::CoalMine, Kind::IronMine] {
        let why = game.locked(kind);
        assert!(why.is_some_and(|w| w.contains(Kind::Mine.name())), "{kind:?} locked with no stone quarry: {why:?}");
    }
    assert!(game.locked(Kind::Mine).is_none(), "a stone quarry is not");
    game.world.nodes.push((380.0, 380.0, Kind::Mine.quarries().unwrap()));
    game.place(pose(Kind::Mine, 380.0, 380.0, 0.0, -1.0)).unwrap();
    assert!(game.locked(Kind::CoalMine).is_none(), "a coal mine open once a stone quarry is marked");
    // And the iron mine once a coal mine stands (the owner, 2026-11-29; its
    // site was enough from 2026-11-27).
    assert_eq!(game.locked(Kind::IronMine), Some("BUILD A COAL MINE BEFORE AN IRON MINE"));
    game.world.nodes.push((120.0, 380.0, Kind::CoalMine.quarries().unwrap()));
    let coal = game.place(pose(Kind::CoalMine, 120.0, 380.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::IronMine), Some("FINISH THE COAL MINE BEFORE AN IRON MINE"), "its site is not enough");
    game.finish(coal);
    assert!(game.locked(Kind::IronMine).is_none(), "an iron mine open once a coal mine is built");
}

/// Black powder (the owner, 2026-11-30): a sulphur quarry waits for a brick
/// kiln and a smelter, both built, stands only on a sulphur pit - its middle
/// on the pit's, the pit the middle of it ("auto lock it to the round
/// hole"): in hand it goes onto a pit within PIT_SNAP and turns round it -
/// and is built of iron ingots and bricks besides wood and stone - his
/// figures as they are.
#[test]
fn a_sulphur_quarry_waits_for_a_brick_kiln_and_a_smelter_and_stands_on_a_pit() {
    if !BLACK_POWDER {
        return;
    }
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::SulphurMine), Some("BUILD A BRICK KILN BEFORE A SULPHUR QUARRY"));
    game.locks_off = true;
    let kiln = game.place(pose(Kind::TileKiln, 400.0, 120.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Smelter, 120.0, 400.0, 0.0, -1.0)).unwrap();
    game.locks_off = false;
    assert_eq!(game.locked(Kind::SulphurMine), Some("FINISH THE BRICK KILN BEFORE A SULPHUR QUARRY"), "its site is not enough");
    game.finish(kiln);
    assert_eq!(game.locked(Kind::SulphurMine), None);
    let mine = pose(Kind::SulphurMine, 380.0, 380.0, 0.0, -1.0);
    assert_eq!(game.place(mine).err(), Some("A SULPHUR QUARRY MUST STAND ON A SULPHUR PIT"));
    game.world.nodes.push((380.0, 380.0, ashenfort::world::ORE_SULPHUR));
    // Beside the pit's middle, not on it: refused. In hand within PIT_SNAP
    // of it, onto it, turned as it was; further off, left where it is.
    let (s, c) = 30f32.to_radians().sin_cos();
    let near = pose(Kind::SulphurMine, 400.0, 410.0, c, s);
    assert_eq!(game.place(near).err(), Some("A SULPHUR QUARRY MUST STAND ON A SULPHUR PIT"), "off the pit's middle");
    let fitted = game.fit_pit(near);
    assert_eq!((fitted.x, fitted.y, fitted.dx, fitted.dy), (380.0, 380.0, c, s), "onto the pit, turned as it was");
    let far = pose(Kind::SulphurMine, 380.0 + PIT_SNAP + 2.0, 380.0, 0.0, -1.0);
    assert_eq!((game.fit_pit(far).x, game.fit_pit(far).y), (far.x, far.y), "too far off: no pit");
    game.place(fitted).unwrap();
    assert_eq!(Kind::SulphurMine.build_costs().map(|(_, n)| n), [60, 60, 80, 40, 0, 0, 0, 0], "wood, stone, bricks, iron ingots (and no cannon, no rune stones)");
}

/// The owner's figures (2026-12-01, as they are, not raised): a tower takes
/// 10 iron ingots besides its wood and stone (a ballista none), an iron mine
/// 40 stone besides its wood and bricks, a smithy 20 stone besides its wood
/// and bricks.
#[test]
fn a_tower_takes_iron_and_an_iron_mine_and_a_smithy_stone() {
    assert_eq!(Kind::Tower.build_costs().map(|(_, n)| n), [80, 40, 0, 10, 0, 0, 0, 0], "wood, stone, bricks, iron ingots");
    assert_eq!(Kind::Ballista.build_costs().map(|(_, n)| n), [40, 40, 0, 0, 0, 0, 0, 0], "a ballista as it was");
    assert_eq!(Kind::IronMine.build_costs().map(|(_, n)| n), [30, 40, 10, 0, 0, 0, 0, 0], "wood, stone, bricks");
    assert_eq!(Kind::Smithy.build_costs().map(|(_, n)| n), [35, 20, 15, 0, 0, 0, 0, 0], "wood, stone, bricks");
}

/// The stacks on the ground (`Kind::Stack`), and what is in each.
fn stacks(game: &Game) -> Vec<(u16, (f32, f32), Vec<(Cargo, u32)>)> {
    (0..game.buildings.len() as u16)
        .filter_map(|i| game.buildings[i as usize].as_ref().filter(|b| b.kind() == Kind::Stack).map(|b| (i, (b.pose.x, b.pose.y), Cargo::ALL.iter().map(|&c| (c, b.goods[c as usize])).filter(|&(_, n)| n > 0).collect())))
        .collect()
}

/// Pulled down by the player (the owner, 2026-12-01): a building leaves a
/// stack at its middle of three quarters of what it was built of - a
/// house's 20 wood, 15 - and a store everything it held besides, whole; a
/// stone quarry what waits in its yard. Nothing goes into a store by
/// itself: the stack is counted where it lies, the haulers carry it off,
/// and it is gone once empty - nothing lost on the way.
#[test]
fn a_building_pulled_down_leaves_a_stack_of_three_quarters() {
    let mut game = bare_game(66);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 120.0, 330.0, 0.0, -1.0)).unwrap();
    let at = game.buildings[house as usize].as_ref().unwrap().pose;
    run(&mut game, 1);
    let wood = game.count(Cargo::Wood);
    game.apply(Command::Bulldoze(at.x, at.y)).unwrap();
    run(&mut game, 1);
    let st = stacks(&game);
    assert_eq!(st.len(), 1, "one stack: {st:?}");
    assert!((st[0].1 .0 - at.x).hypot(st[0].1 .1 - at.y) < 1.0, "at its middle");
    assert_eq!(st[0].2, vec![(Cargo::Wood, 15)], "three quarters of its 20 wood");
    assert_eq!(game.count(Cargo::Wood), wood + 15, "counted where it lies");
    // A storage yard with 50 stone in it: the stone, whole, and three
    // quarters of its own wood.
    let yard = game.place_built(pose(Kind::StorageYard, 380.0, 330.0, 0.0, -1.0)).unwrap();
    game.put(yard, Cargo::Stone, 50);
    let at = game.buildings[yard as usize].as_ref().unwrap().pose;
    let cost = Kind::StorageYard.wood_cost();
    run(&mut game, 1);
    let (stone, wood) = (game.count(Cargo::Stone), game.count(Cargo::Wood));
    game.apply(Command::Bulldoze(at.x, at.y)).unwrap();
    run(&mut game, 1);
    let yard_stack = stacks(&game).into_iter().find(|s| (s.1 .0 - at.x).hypot(s.1 .1 - at.y) < 1.0).expect("its stack");
    assert!(yard_stack.2.contains(&(Cargo::Stone, 50)) && yard_stack.2.contains(&(Cargo::Wood, (cost * 3 + 2) / 4)), "its stone whole, its wood three quarters: {:?}", yard_stack.2);
    assert_eq!((game.count(Cargo::Stone), game.stock(Cargo::Stone)), (stone, 0), "the stone out of the stores, still counted");
    assert_eq!(game.count(Cargo::Wood), wood + (cost * 3 + 2) / 4);
    // A stone quarry with ten stone in its yard.
    game.world.nodes.push((380.0, 120.0, Kind::Mine.quarries().unwrap()));
    let mine = game.place_built(pose(Kind::Mine, 380.0, 120.0, 0.0, 1.0)).unwrap();
    game.buildings[mine as usize].as_mut().unwrap().stored = 10;
    run(&mut game, 1);
    let stone = game.count(Cargo::Stone);
    game.apply(Command::Bulldoze(380.0, 120.0)).unwrap();
    run(&mut game, 1);
    assert_eq!(game.count(Cargo::Stone), stone, "its yard's stone lies in its stack");
    // The haulers carry it all to a store; the stacks are gone.
    let total: Vec<u32> = [Cargo::Wood, Cargo::Stone].iter().map(|&c| game.count(c)).collect();
    game.place_built(pose(Kind::StorageYard, 256.0, 420.0, 0.0, -1.0)).unwrap();
    for x in [150.0, 190.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    run(&mut game, 2 * DAY_TICKS);
    assert!(stacks(&game).is_empty(), "every stack carried off: {:?}", stacks(&game));
    let now: Vec<u32> = [Cargo::Wood, Cargo::Stone].iter().map(|&c| game.count(c)).collect();
    assert!(now[1] >= total[1], "no stone lost: {} of {}", now[1], total[1]);
}

/// What is on a building's bench lies in its stack too, though it has nothing
/// to make just then: a house's firewood, an unlit charcoal kiln's wood, a
/// weaponsmith's wood between orders (lost till 2026-12-05).
#[test]
fn a_building_pulled_down_leaves_its_bench_in_its_stack() {
    for kind in [Kind::House, Kind::CharcoalBurner, Kind::Weaponsmith] {
        let mut game = bare_game(67);
        game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        let b = game.place_built(pose(kind, 256.0, 340.0, 0.0, -1.0)).unwrap();
        game.buildings[b as usize].as_mut().unwrap().input = 12;
        game.salvage(b).unwrap();
        let wood: u32 = stacks(&game).iter().flat_map(|s| s.2.iter()).filter(|g| g.0 == Cargo::Wood).map(|g| g.1).sum();
        assert_eq!(wood, (kind.wood_cost() * 3 + 2) / 4 + 12, "{}: the 12 wood on its bench with its own", kind.name());
    }
}

/// A site marked over a stack (the owner, 2026-12-01: "new buildings can be
/// placed on these stacks, but they must be cleared before the building can
/// be built"): it is placed, but nobody builds it till the haulers have
/// carried the stack off; then it goes up. A site pulled down leaves what
/// was brought to it whole and three quarters of what was built in.
#[test]
fn a_site_over_a_stack_waits_till_it_is_carried_off() {
    let mut game = bare_game(67);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    // A site half built, ten wood brought to it: pulled down.
    let site = game.place(pose(Kind::House, 120.0, 330.0, 0.0, -1.0)).unwrap();
    {
        let b = game.buildings[site as usize].as_mut().unwrap();
        b.progress = Kind::House.build_work() / 2;
        b.goods[Cargo::Wood as usize] = 10;
    }
    game.apply(Command::Bulldoze(120.0, 330.0)).unwrap();
    run(&mut game, 1);
    let st = stacks(&game);
    assert_eq!(st.len(), 1);
    assert_eq!(st[0].2, vec![(Cargo::Wood, 10 + (10 * 3 + 2) / 4)], "the ten brought whole, three quarters of the half built in");
    // A house marked over it.
    let over = game.place(pose(Kind::House, 120.0, 330.0, 0.0, -1.0)).expect("a building may be placed over a stack");
    game.place_built(pose(Kind::StorageYard, 380.0, 330.0, 0.0, -1.0)).unwrap();
    for x in [300.0, 340.0, 380.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    let mut cleared = None;
    for t in 0..2 * DAY_TICKS / 20 {
        run(&mut game, 20);
        let stacked = !stacks(&game).is_empty();
        let b = game.buildings[over as usize].as_ref().unwrap();
        assert!(!stacked || b.progress == 0, "nothing built while the stack lies there");
        if !stacked && cleared.is_none() {
            cleared = Some(t);
        }
        if b.built {
            break;
        }
    }
    assert!(cleared.is_some(), "the stack carried off");
    assert!(game.buildings[over as usize].as_ref().unwrap().built, "and the house built after");
}

/// Magic (the owner, 2026-12-01; magic-plan.md): a crystal mine waits for a
/// black powder maker, built; stands only on a crystal vein, its middle on
/// the vein's as a sulphur quarry's on its pit, and goes onto one within
/// PIT_SNAP in hand; is built of wood, stone, bricks and iron ingots; and,
/// a workshop since 2026-12-02 (the owner's: "like a producer, like
/// smithy"), blasts a batch of MINE_BATCH crystals out with each barrel of
/// black powder its miners fetch, CRYSTAL_POWDER at most, while the town
/// holds fewer than CRYSTAL_KEEP and a stone circle site's crystals besides.
#[test]
fn a_crystal_mine_blasts_crystals_out_with_black_powder() {
    if !MAGIC {
        return;
    }
    let mut game = bare_game(44);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::CrystalMine), Some("BUILD A BLACK POWDER MAKER BEFORE A CRYSTAL MINE"));
    game.locks_off = true;
    let maker = game.place(pose(Kind::PowderMaker, 400.0, 120.0, 0.0, 1.0)).unwrap();
    game.locks_off = false;
    assert_eq!(game.locked(Kind::CrystalMine), Some("FINISH THE BLACK POWDER MAKER BEFORE A CRYSTAL MINE"), "its site is not enough");
    game.finish(maker);
    assert_eq!(game.locked(Kind::CrystalMine), None);
    assert_eq!(game.place(pose(Kind::CrystalMine, 380.0, 380.0, 0.0, -1.0)).err(), Some("A CRYSTAL MINE MUST STAND ON A CRYSTAL VEIN"));
    game.world.nodes.push((380.0, 380.0, ORE_CRYSTAL));
    let near = pose(Kind::CrystalMine, 395.0, 400.0, 0.0, -1.0);
    assert_eq!(game.place(near).err(), Some("A CRYSTAL MINE MUST STAND ON A CRYSTAL VEIN"), "off the vein's middle");
    let fitted = game.fit_pit(near);
    assert_eq!((fitted.x, fitted.y), (380.0, 380.0), "onto the vein");
    assert_eq!(Kind::CrystalMine.build_costs().map(|(_, n)| n), [60, 80, 80, 60, 0, 0, 0, 0], "wood, stone, bricks, iron ingots (and no cannon, no rune stones)");
    let mine = game.place_built(fitted).unwrap();
    game.buildings[mine as usize].as_mut().unwrap().yard_clear = true;
    for x in [120.0, 150.0, 180.0, 330.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    // Its card's band as a smithy's: a barrel of black powder > 5 crystals.
    let ((from, to, need, gives, _), _) = game.batch(mine).unwrap();
    assert_eq!((from, to, need, gives), (Cargo::Powder, Cargo::Crystals, 1, MINE_BATCH), "black powder into crystals");
    assert_eq!(game.input_target(mine), CRYSTAL_POWDER, "the barrels it keeps");
    // No powder: no blast, no crystals.
    run(&mut game, 2 * DAY_TICKS);
    let made = |game: &Game| game.buildings[mine as usize].as_ref().unwrap().made[0];
    assert_eq!(made(&game), 0, "nothing blasted without black powder");
    // Six barrels in store: its miners fetch them and blast a batch of
    // crystals out with each.
    let barrels = 6;
    game.set_stock(Cargo::Powder, barrels);
    run(&mut game, 4 * DAY_TICKS);
    let b = game.buildings[mine as usize].as_ref().unwrap();
    let used = barrels - game.count(Cargo::Powder) - b.input as u32;
    assert!(used >= 3, "barrels blasted: {used}, {} crystals", made(&game));
    assert_eq!(made(&game), used * MINE_BATCH as u32, "{} crystals to each barrel", MINE_BATCH);
    assert_eq!(b.horses, 0, "no horses at a crystal mine");
    // It stops at CRYSTAL_KEEP, and goes on for a stone circle site's.
    game.buildings[mine as usize].as_mut().unwrap().input = 1;
    let held = game.count(Cargo::Crystals) - game.stock(Cargo::Crystals);
    game.set_stock(Cargo::Crystals, CRYSTAL_KEEP - held);
    assert!(!game.work_wanted(mine), "the town holds its {CRYSTAL_KEEP}");
    let spots = [(120.0, 330.0), (200.0, 330.0), (260.0, 440.0), (120.0, 440.0)];
    assert!(spots.iter().any(|&(x, y)| game.place(pose(Kind::StoneCircle, x, y, 0.0, -1.0)).is_ok()), "a stone circle site");
    assert!(game.work_wanted(mine), "and {STONE_CIRCLE_CRYSTALS} more for the stone circle to be built");
}

/// A crystal mine from a save made while it dug as a mine (before
/// 2026-12-02): the barrels in its store become what it works on, the units
/// dug toward its batch the batch begun, and its horses are led to the
/// hall the next morning.
#[test]
fn a_crystal_mine_from_an_old_save_is_a_workshop() {
    if !MAGIC {
        return;
    }
    let mut game = bare_game(44);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.world.nodes.push((380.0, 380.0, ORE_CRYSTAL));
    game.locks_off = true;
    let mine = game.place_built(pose(Kind::CrystalMine, 380.0, 380.0, 0.0, -1.0)).unwrap();
    let b = game.buildings[mine as usize].as_mut().unwrap();
    (b.goods[Cargo::Powder as usize], b.dug, b.dig, b.horses) = (2, 3, 0.5, 2);
    game.after_load(&[], false);
    let b = game.buildings[mine as usize].as_ref().unwrap();
    assert_eq!((b.input, b.goods[Cargo::Powder as usize], b.dug), (2, 0, 0), "its barrels to work on");
    assert!((b.dig - 3.5 / MINE_BATCH as f32).abs() < 1e-4, "its batch begun: {}", b.dig);
    run(&mut game, DAY_TICKS);
    assert_eq!(game.buildings[mine as usize].as_ref().unwrap().horses, 0, "its horses led away");
}

/// Magic, the stone circle (2026-12-01; magic-plan.md): it waits for a
/// crystal mine, built; costs 20 wood and 120 stone; with crystals and
/// stone in store, and no ale, its keepers make a rune stone of one of each,
/// and stop once the town holds RUNE_KEEP of them.
#[test]
fn a_stone_circle_makes_rune_stones_of_crystals_and_stone() {
    if !MAGIC {
        return;
    }
    let mut game = bare_game(45);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    assert_eq!(game.locked(Kind::StoneCircle), Some("BUILD A CRYSTAL MINE BEFORE A STONE CIRCLE"));
    game.world.nodes.push((90.0, 420.0, ORE_CRYSTAL));
    game.locks_off = true;
    let mine = game.place(pose(Kind::CrystalMine, 90.0, 420.0, 0.0, -1.0)).unwrap();
    game.locks_off = false;
    assert_eq!(game.locked(Kind::StoneCircle), Some("FINISH THE CRYSTAL MINE BEFORE A STONE CIRCLE"), "its site is not enough");
    game.finish(mine);
    assert_eq!(game.locked(Kind::StoneCircle), None);
    assert_eq!(Kind::StoneCircle.build_costs().map(|(_, n)| n), [20, 120, 0, 0, 0, 0, 10, 0], "wood and stone, as they are, and 10 crystals");
    let circle = game.place_built(pose(Kind::StoneCircle, 260.0, 320.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 380.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(24);
    game.set_stock(Cargo::Food, 1_000);
    for (c, n) in [(Cargo::Crystals, 40), (Cargo::Stone, 40), (Cargo::Ale, 0)] {
        game.set_stock(c, n);
    }
    run(&mut game, 3 * DAY_TICKS);
    let made = game.buildings[circle as usize].as_ref().unwrap().made[0];
    assert!(made >= 6, "rune stones infused: {made} in three days");
    assert!(game.count(Cargo::RuneStones) <= RUNE_KEEP + 1, "no more than it keeps: {}", game.count(Cargo::RuneStones));
    // (What its keepers have taken to work on is theirs, out of the count.)
    let b = game.buildings[circle as usize].as_ref().unwrap();
    assert_eq!(game.count(Cargo::Crystals) + b.input as u32, 40 - made, "a crystal to each");
    assert!(game.count(Cargo::Stone) + b.goods[Cargo::Stone as usize] <= 40 - made, "and a stone");
}

/// Magic, the mage tower (2026-12-01; magic-plan.md): it waits for a stone
/// circle and is built with five rune stones besides; its own mage at it and
/// rune stones in its store, it casts at a necromancer in reach before the
/// nearer dead, never at a giant alone, and the bolt jumps through the dead
/// in close order - six struck, the dozen's ranks 7 px apart. A rune stone
/// is spent on the first of every MAGE_BOLTS bolts.
#[test]
fn a_mage_tower_strikes_the_necromancer_first_and_its_bolt_jumps() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    if !MAGIC {
        return;
    }
    assert_eq!(Kind::MageTower.build_costs().map(|(_, n)| n), [30, 50, 30, 10, 0, 5, 0, 0], "wood, stone, bricks, iron ingots, no cannon, rune stones");
    let mut game = bare_game(63);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::MageTower), Some("BUILD A STONE CIRCLE BEFORE A MAGE TOWER"));
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
    }
    let b = game.place_built(pose(Kind::MageTower, 256.0, 230.0, 0.0, 1.0)).unwrap();
    game.add_settlers(20 + AS_BEFORE);
    game.set_stock(Cargo::Food, 1_000);
    game.apply(Command::Hire(b, MAGE_CREW as u8, Arm::Bow)).unwrap();
    let at_it = |game: &Game| game.soldiers.iter().filter(|s| s.visible() && game.buildings[b as usize].as_ref().unwrap().pose.contains(s.x, s.y, 1.0)).count();
    assert!((0..DAY_TICKS).any(|_| {
        game.tick();
        at_it(&game) == MAGE_CREW
    }), "its mage should come to it");
    // A dozen of the dead in close order 100 px off; a necromancer alone
    // further; a giant alone, nearer than either.
    for k in 0..12u32 {
        game.skeletons.push(Skeleton::new(1 + k, 236.0 + (k % 4) as f32 * 7.0, 330.0 + (k / 4) as f32 * 7.0, DeadKind::Skeleton));
    }
    game.skeletons.push(Skeleton::new(50, 380.0, 420.0, DeadKind::Necromancer));
    game.skeletons.push(Skeleton::new(60, 160.0, 280.0, DeadKind::Giant));
    game.buildings[b as usize].as_mut().unwrap().goods[Cargo::RuneStones as usize] = 2;
    game.rune_stones = 2;
    let mut bolts: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut seen = 0;
    for _ in 0..DAY_TICKS / 2 {
        let necro = game.skeletons.iter().find(|s| s.id == 50).map(|s| (s.x, s.y));
        game.tick();
        if let Some(z) = game.zaps.last().filter(|z| z.tick > seen) {
            seen = z.tick;
            if bolts.is_empty() {
                assert_eq!(Some(z.struck[0]), necro, "the necromancer first, not the dozen nor the giant");
                let b = game.buildings[b as usize].as_ref().unwrap();
                assert_eq!((b.goods[Cargo::RuneStones as usize], b.charge), (1, MAGE_BOLTS - 1), "a rune stone taken, a bolt of it spent");
            }
            bolts.push(z.struck.clone());
        }
        if bolts.len() == 6 {
            break;
        }
    }
    let giant = game.skeletons.iter().find(|s| s.id == 60).expect("the giant still stands");
    assert_eq!(giant.hp, GIANT_HP, "never struck: a giant alone is the ballista's");
    assert!(!game.skeletons.iter().any(|s| s.id == 50), "the necromancer felled in its first bolts: {bolts:?}");
    let most = bolts.iter().map(|b| b.len()).max().unwrap_or(0);
    assert_eq!(most, 1 + MAGE_JUMPS, "a bolt into the dozen jumps through six: {bolts:?}");
    let b = game.buildings[b as usize].as_ref().unwrap();
    assert_eq!(b.goods[Cargo::RuneStones as usize], 0, "the second stone taken at the sixth bolt");
}

/// Magic, the thunder mortar (2026-12-01; magic-plan.md): built with two
/// cannons and five rune stones besides, once a mage tower and a cannon
/// maker stand; never set onto a wall. Its crew of six at it and thunder
/// shells in store, it shoots at the dozen in close order, not at a pair
/// nearer by, and the shell's blast fells most of them, its forks of
/// lightning going out from the burst; a thunder shell's blast is wider
/// than a fire shell's.
#[test]
fn a_thunder_mortar_lobs_a_thunder_shell_into_the_mass() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    if !MAGIC {
        return;
    }
    assert_eq!(Kind::ThunderMortar.build_costs().map(|(_, n)| n), [40, 60, 80, 20, 2, 5, 0, 0], "wood, stone, bricks, iron ingots, cannons, rune stones");
    assert!(!Kind::ThunderMortar.sits_on_wall(), "never on a wall");
    let mut game = bare_game(64);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::ThunderMortar), Some("BUILD A MAGE TOWER BEFORE A THUNDER MORTAR"));
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
    }
    let b = game.place_built(pose(Kind::ThunderMortar, 256.0, 230.0, 0.0, 1.0)).unwrap();
    game.add_settlers(24);
    game.set_stock(Cargo::Food, 1_000);
    game.apply(Command::Hire(b, MORTAR_CREW as u8, Arm::Bow)).unwrap();
    let at_it = |game: &Game| game.soldiers.iter().filter(|s| s.visible() && game.buildings[b as usize].as_ref().unwrap().pose.contains(s.x, s.y, 1.0)).count();
    assert!((0..DAY_TICKS).any(|_| {
        game.tick();
        at_it(&game) == MORTAR_CREW
    }), "its crew of six should come to it: {} there", at_it(&game));
    // A pair 100 px off to one side; a dozen in close order 230 px off to
    // the other, and a ring of six round them, 25 px out, for the forks.
    let mut id = 0;
    let mut dead = |game: &mut Game, x: f32, y: f32| {
        id += 1;
        game.skeletons.push(Skeleton::new(id, x, y, DeadKind::Skeleton));
    };
    dead(&mut game, 150.0, 300.0);
    dead(&mut game, 160.0, 310.0);
    let far = (380.0, 420.0);
    for k in 0..12 {
        dead(&mut game, far.0 + (k % 4) as f32 * 6.0, far.1 + (k / 4) as f32 * 6.0);
    }
    for (dx, dy) in [(9.0, -25.0), (35.0, 6.0), (9.0, 38.0), (-17.0, 6.0)] {
        dead(&mut game, far.0 + dx, far.1 + dy);
    }
    run(&mut game, 40);
    game.buildings[b as usize].as_mut().unwrap().goods[Cargo::ThunderShells as usize] = MORTAR_SHELLS;
    game.thunder_shells = MORTAR_SHELLS;
    let before = game.slain;
    let mut first = None;
    // (The dozen's middle as it was the tick before: they walk on while
    // the shell flies, and the blast takes those it fells out of the count.)
    let mut middle = far;
    for _ in 0..DAY_TICKS / 8 {
        game.tick();
        if let Some(blast) = game.blasts.first() {
            first = Some((blast.x, blast.y, blast.big, game.zaps.len()));
            break;
        }
        let dozen: Vec<(f32, f32)> = game.skeletons.iter().filter(|s| (3..=14).contains(&s.id)).map(|s| (s.x, s.y)).collect();
        middle = (dozen.iter().map(|p| p.0).sum::<f32>() / dozen.len() as f32, dozen.iter().map(|p| p.1).sum::<f32>() / dozen.len() as f32);
    }
    let (x, y, big, forks) = first.expect("a thunder shell should come down");
    assert!(big, "a thunder shell's blast, the wider");
    assert!((x - middle.0).hypot(y - middle.1) < 20.0, "at the dozen ({:.0}, {:.0}), not the pair: ({x:.0}, {y:.0})", middle.0, middle.1);
    assert!(game.slain - before >= 10, "most of the dozen felled: {}", game.slain - before);
    assert!(forks >= 2, "forks of lightning out from the burst: {forks}");
    assert!(game.skeletons.iter().filter(|s| s.id <= 2).count() == 2, "the pair untouched");
}

/// Magic, thunder shells (2026-12-01): the bomb forge makes them - iron
/// ingots brought, a barrel of powder and a rune stone to each batch of
/// THUNDER_BATCH - only while there is a thunder mortar, and then while the
/// town holds fewer than it keeps and its store besides.
#[test]
fn the_bomb_forge_makes_thunder_shells_once_a_mortar_is_marked() {
    if !MAGIC {
        return;
    }
    for mortar in [false, true] {
        let mut game = bare_game(65);
        game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
            game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
        }
        let forge = game.place_built(pose(Kind::BombForge, 260.0, 300.0, 0.0, -1.0)).unwrap();
        game.place_built(pose(Kind::StorageYard, 380.0, 330.0, 0.0, -1.0)).unwrap();
        // (Built: a site would take five rune stones of its own.)
        if mortar {
            game.place_built(pose(Kind::ThunderMortar, 120.0, 400.0, 0.0, -1.0)).unwrap();
        }
        game.add_settlers(24);
        game.set_stock(Cargo::Food, 1_000);
        // (Fire shells enough: the forge has only thunder shells to make.)
        for (c, n) in [(Cargo::Iron, 120), (Cargo::Powder, 20), (Cargo::RuneStones, 10), (Cargo::FireShells, SHELL_KEEP + 10)] {
            game.set_stock(c, n);
        }
        run(&mut game, 3 * DAY_TICKS);
        let thunder = game.count(Cargo::ThunderShells);
        if !mortar {
            assert_eq!(thunder, 0, "no thunder shells while no mortar is marked");
            continue;
        }
        assert!(thunder >= THUNDER_BATCH as u32, "thunder shells made: {thunder}");
        assert!(thunder <= THUNDER_KEEP + MORTAR_SHELLS + THUNDER_BATCH as u32, "no more than it keeps: {thunder}");
        let b = game.buildings[forge as usize].as_ref().unwrap();
        let stones = game.count(Cargo::RuneStones) + b.goods[Cargo::RuneStones as usize];
        assert_eq!(10 - stones, thunder / THUNDER_BATCH as u32, "a rune stone to each batch of {THUNDER_BATCH}");
    }
}

/// Black powder to order (the owner, 2026-12-01: "add orders like
/// carpetener has"): a powder maker with the POWDER_KEEP barrels the town
/// keeps in store stands idle, and makes the barrels ordered on its card all
/// the same - those, and no more.
#[test]
fn a_powder_maker_makes_what_is_ordered_past_its_keep() {
    if !BLACK_POWDER {
        return;
    }
    let mut game = bare_game(63);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let maker = game.place_built(pose(Kind::PowderMaker, 180.0, 300.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(24);
    game.set_stock(Cargo::Food, 1_000);
    for (c, n) in [(Cargo::Sulphur, 60), (Cargo::Coal, 120), (Cargo::Barrels, 30), (Cargo::Powder, POWDER_KEEP)] {
        game.set_stock(c, n);
    }
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!(game.count(Cargo::Powder), POWDER_KEEP, "none made with the town's keep in store");
    game.apply(Command::MakeOrder(maker, Cargo::Powder, 3)).unwrap();
    run(&mut game, 4 * DAY_TICKS);
    assert_eq!(game.count(Cargo::Powder), POWDER_KEEP + 3, "the three ordered made, and no more");
    assert_eq!(game.buildings[maker as usize].as_ref().unwrap().orders[0], 0, "the order filled");
}

/// Black powder, the chain (the owner, 2026-11-30): with sulphur, coal,
/// barrels and iron in store, the powder maker fills barrels of black
/// powder, the bomb forge makes fire shells of them and of iron, and the
/// explosive storage gathers the shells. Each waits for the one before it,
/// built: the powder maker for a sulphur mine, the bomb forge and the
/// cannon maker for the powder maker.
#[test]
fn black_powder_becomes_fire_shells_in_the_explosive_storage() {
    if !BLACK_POWDER {
        return;
    }
    let mut game = bare_game(62);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    assert_eq!(game.locked(Kind::PowderMaker), Some("BUILD A SULPHUR QUARRY BEFORE A BLACK POWDER MAKER"));
    assert_eq!(game.locked(Kind::CannonMaker), Some("BUILD A SMELTER BEFORE A CANNON MAKER"));
    assert_eq!(game.locked(Kind::BombForge), Some("BUILD A BLACK POWDER MAKER BEFORE A BOMB FORGE"));
    assert_eq!(game.locked(Kind::ExplosiveStorage), Some("BUILD A BLACK POWDER MAKER BEFORE AN EXPLOSIVE STORAGE"));
    game.world.nodes.push((90.0, 420.0, ashenfort::world::ORE_SULPHUR));
    game.place_built(pose(Kind::SulphurMine, 90.0, 420.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::PowderMaker), None);
    game.place_built(pose(Kind::PowderMaker, 180.0, 300.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::BombForge), None);
    game.place_built(pose(Kind::BombForge, 260.0, 300.0, 0.0, -1.0)).unwrap();
    let store = game.place_built(pose(Kind::ExplosiveStorage, 350.0, 300.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 256.0, 400.0, 0.0, -1.0)).unwrap();
    assert_eq!(Kind::PowderMaker.build_costs().map(|(_, n)| n), [50, 40, 60, 20, 0, 0, 0, 0], "the owner's figures, as they are");
    game.add_settlers(24);
    game.set_stock(Cargo::Food, 1_000);
    for (c, n) in [(Cargo::Sulphur, 60), (Cargo::Coal, 120), (Cargo::Barrels, 30), (Cargo::Iron, 120)] {
        game.set_stock(c, n);
    }
    run(&mut game, 4 * DAY_TICKS);
    let b = game.buildings[store as usize].as_ref().unwrap();
    let (shells, powder) = (b.goods[Cargo::FireShells as usize], b.goods[Cargo::Powder as usize]);
    assert!(shells > 0, "fire shells in the explosive storage: {shells} there, {} in the town, {} barrels of powder", game.count(Cargo::FireShells), game.count(Cargo::Powder));
    assert!(shells <= EXPLOSIVE_SHELLS && powder <= EXPLOSIVE_POWDER, "no more than it keeps: {shells} shells, {powder} barrels");
    assert!(game.count(Cargo::Sulphur) < 60 + 4 * 30 && game.count(Cargo::Barrels) < 30, "sulphur and barrels used");
}

/// Black powder, the cannon tower (the owner, 2026-11-30): built with a
/// cannon and iron ingots; its own crew of four at the cannon, fire shells
/// in its store, it shells the densest of the dead in its reach - not the
/// few nearer by - and the one shell fells those in its blast, about half of
/// that group; at two of the dead it never shoots.
#[test]
fn a_cannon_tower_shells_the_densest_of_the_dead() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    if !BLACK_POWDER {
        return;
    }
    assert_eq!(Kind::CannonTower.build_costs().map(|(_, n)| n), [40, 40, 0, 10, 1, 0, 0, 0], "wood, stone, bricks, iron ingots, cannons");
    for mass in [true, false] {
        let mut game = bare_game(61);
        game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
        for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
            game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
        }
        let b = game.place_built(pose(Kind::CannonTower, 256.0, 230.0, 0.0, 1.0)).unwrap();
        game.add_settlers(20);
        game.set_stock(Cargo::Food, 1_000);
        game.apply(Command::Hire(b, CANNON_CREW as u8, Arm::Bow)).unwrap();
        let at_it = |game: &Game| game.soldiers.iter().filter(|s| s.visible() && game.buildings[b as usize].as_ref().unwrap().pose.contains(s.x, s.y, 1.0)).count();
        let crewed = (0..DAY_TICKS).any(|_| {
            game.tick();
            assert!(game.npcs.iter().all(|n| game.on_tower(n) != Some(b)), "no guard takes up a cannon");
            at_it(&game) == CANNON_CREW
        });
        assert!(crewed, "its crew of four should come to it: {} there", at_it(&game));
        // Two of the dead near by, to one side; and, the first time, a
        // dozen in close order further off, to the other.
        let mut id = 0;
        let mut dead = |game: &mut Game, x: f32, y: f32| {
            id += 1;
            game.skeletons.push(Skeleton::new(id, x, y, DeadKind::Skeleton));
        };
        dead(&mut game, 120.0, 330.0);
        dead(&mut game, 150.0, 345.0);
        let far = (400.0, 440.0);
        if mass {
            for k in 0..12 {
                dead(&mut game, far.0 + (k % 4) as f32 * 6.0, far.1 + (k / 4) as f32 * 6.0);
            }
        }
        // (Its shells once the dead are on their way: set down standing,
        // they are not yet going anywhere for it to lead its aim by.)
        run(&mut game, 40);
        game.buildings[b as usize].as_mut().unwrap().goods[Cargo::FireShells as usize] = CANNON_SHELLS;
        game.fire_shells = CANNON_SHELLS;
        let mut first = None;
        // (The dozen's middle as it was the tick before: the blast takes
        // those it fells out of the count.)
        let mut middle = far;
        for _ in 0..DAY_TICKS / 8 {
            game.tick();
            if first.is_none()
                && let Some(blast) = game.blasts.first()
            {
                first = Some(((blast.x - middle.0).hypot(blast.y - middle.1), (blast.x - 256.0).hypot(blast.y - 230.0), game.clock.tick));
            }
            if first.is_none() {
                let group: Vec<(f32, f32)> = game.skeletons.iter().filter(|s| s.id > 2).map(|s| (s.x, s.y)).collect();
                let n = group.len().max(1) as f32;
                middle = (group.iter().map(|p| p.0).sum::<f32>() / n, group.iter().map(|p| p.1).sum::<f32>() / n);
            }
            // (The first shell's blast and its wave of fire, and no more.)
            if first.is_some_and(|(.., at)| game.clock.tick == at + CANNON_FIRE_TICKS + 2) {
                break;
            }
        }
        let shells = game.buildings[b as usize].as_ref().unwrap().goods[Cargo::FireShells as usize];
        if !mass {
            assert!(first.is_none() && shells == CANNON_SHELLS, "no shell spent on two of the dead: {first:?}, {shells} shells");
            continue;
        }
        let (off, from, _) = first.expect("a shell at the mass");
        assert!(off < 12.0, "at the middle of the dozen, not at the two near by: {off:.0} px off");
        assert!(from > BALLISTA_RANGE * 0.5 && from < CANNON_RANGE, "from afar: {from:.0} px");
        assert_eq!(shells, CANNON_SHELLS - 1, "one shell from its store");
        // (The dozen stand 6 px apart: eight of them within the blast's 10 px
        // of their middle, and the fire's 2 alone fells no skeleton. 7 px
        // apart till 2026-12-01: six within it, and a shell's spread of 3
        // px felled three to six. Eight and more with the 12 px blast,
        // before 2026-11-30's 10 and 18 px.)
        assert!(game.slain >= 5, "the one shell felled those in its blast: {} slain, {} of the dead left", game.slain, game.skeletons.len());
    }
}

/// The villagers' first inn - an alehouse since 2026-12-02, a tavern
/// before - goes as near the hall as it fits: houses all round it 60-120 px
/// out, it is still put inside them, not out past them (the owner,
/// 2026-11-24).
#[test]
fn the_first_alehouse_goes_by_the_hall() {
    let mut game = bare_game(43);
    let hall = (256.0, 256.0);
    game.place_built(pose(Kind::TownHall, hall.0, hall.1, 0.0, 1.0)).unwrap();
    // (Its planner out beyond the houses, leaving the ground by the hall free.)
    game.place_built(pose(Kind::TownPlanner, hall.0, hall.1 + 160.0, 0.0, 1.0)).unwrap();
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        let _ = game.place_built(pose(Kind::House, hall.0 + 100.0 * a.cos(), hall.1 + 100.0 * a.sin(), 0.0, 1.0));
    }
    game.locks_off = true;
    // (The ground the villagers can reach, worked out.)
    run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
    assert!(game.found_by_hall(Kind::Alehouse, hall), "an alehouse founded");
    let t = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Alehouse).unwrap();
    let d = (t.pose.x - hall.0).hypot(t.pose.y - hall.1);
    assert!(d < 75.0, "by the hall, inside the houses: {d:.0} px");
}

/// Settlers come in groups, of a morning, with children among them; nobody
/// sets out after dark. (Travellers came two or three together too, till
/// 2026-12-02.)
#[test]
fn newcomers_come_in_groups() {
    let mut game = bare_game(22);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    // (The first settlers would keep newcomers away until they had roofs.)
    game.npcs.clear();
    for x in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap();
    }
    game.set_stock(Cargo::Food, 3000);
    game.settlers_due = 10.0;
    // Every group seen: its size, its children.
    let mut groups: std::collections::BTreeMap<u32, (usize, usize)> = Default::default();
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        let (wake, evening, _) = game.clock.schedule();
        let day = game.clock.day();
        for party in game.npcs.iter().map(|n| n.party).filter(|&p| p > 0) {
            if !groups.contains_key(&party) {
                assert!((wake..evening).contains(&game.clock.day_frac()), "a group set out at {:.2} of the day", game.clock.day_frac());
                let members: Vec<_> = game.npcs.iter().filter(|n| n.party == party).collect();
                groups.insert(party, (members.len(), members.iter().filter(|n| !n.adult(day)).count()));
            }
        }
    }
    let settlers: Vec<_> = groups.values().collect();
    assert_eq!(settlers.first().copied(), Some(&(10, 3)), "the first group: ten, three of them children ({groups:?})");
    // (One group a day - every day since 2026-11-26, nothing holding them:
    // the first ten and one for each of the four mornings after.)
    assert!(settlers.len() <= 4 * GROUPS_PER_DAY as usize + 1, "{} groups in four days", settlers.len());
    // Groups of six and more bring a wagon: its horse and the wagon stay;
    // the ten led a second horse in besides.
    assert!(game.horse_carts >= 1 && game.horses > game.horse_carts, "{} horses, {} horse carts", game.horses, game.horse_carts);
}

/// The population locked (the owner, 2026-11-24): newcomers come grown
/// only, no more than the room under the cap; the cap raised, no more than
/// the free beds - nobody arrives homeless.
#[test]
fn a_locked_population_takes_only_grown_newcomers_into_free_beds() {
    let mut game = bare_game(22);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    for x in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap();
    }
    game.set_stock(Cargo::Food, 3000);
    game.apply(Command::LockPopulation(true)).unwrap();
    assert_eq!(game.pop_cap, 100, "locked the first time: the villagers rounded up to the next 100");
    game.apply(Command::PopulationCap(5)).unwrap();
    game.settlers_due = 30.0;
    let settled = |g: &Game| g.npcs.iter().filter(|n| !n.guest && n.party > 0).count();
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        // (Newcomers: a child born in the town is none of them.)
        assert!(settled(&game) <= 5, "{} newcomers over a cap of 5: {:?}", settled(&game), game.npcs.iter().map(|n| (n.party, n.guest, n.state, n.born)).collect::<Vec<_>>());
    }
    let day = game.clock.day();
    assert_eq!(settled(&game), 5, "up to the cap");
    // The cap raised far: only as many more as there are free grown beds.
    let beds = game.housing().1 + game.arriving() + game.homeless();
    game.apply(Command::PopulationCap(1000)).unwrap();
    game.settlers_due = 30.0;
    for _ in 0..3 * DAY_TICKS {
        game.tick();
    }
    let came = settled(&game);
    assert!(came > 5 && came <= 5 + beds, "{came} came, with {beds} beds free");
    assert!(game.npcs.iter().filter(|n| !n.guest && n.party > 0).all(|n| n.adult(day)), "no children among them");
    // Unlocked, they come as before, children and all.
    game.apply(Command::LockPopulation(false)).unwrap();
    assert_eq!(game.room_to_come(), None);
}

/// Newcomers stream in every day, winter the same (the owner, 2026-11-26):
/// each day the day's newcomers come and no more - a crowd left waiting
/// from before does not all come at once.
#[test]
fn newcomers_stream_in_every_day_even_in_winter() {
    let mut game = bare_game(27);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    for y in [120.0, 160.0, 360.0, 400.0] {
        for x in [120.0, 160.0, 200.0, 300.0, 340.0, 380.0] {
            game.place_built(pose(Kind::House, x, y, 0.0, 1.0)).unwrap();
        }
    }
    game.set_stock(Cargo::Food, 50_000);
    // Into winter, a crowd of a hundred said to be waiting as the day turns
    // at midnight.
    while game.clock.season() != ashenfort::time::WINTER {
        game.clock.tick += DAY_TICKS as u64;
    }
    game.clock.tick = (game.clock.tick / DAY_TICKS as u64 + 1) * DAY_TICKS as u64 - 1;
    game.settlers_due = 100.0;
    let mut seen = std::collections::BTreeSet::new();
    let mut by_day: Vec<usize> = Vec::new();
    for _ in 0..4 {
        let mut came = 0;
        for _ in 0..DAY_TICKS {
            game.tick();
            for n in game.npcs.iter().filter(|n| n.party > 0 && !n.guest) {
                if seen.insert(n.id) {
                    came += 1;
                }
            }
        }
        by_day.push(came);
    }
    let daily = (IMMIGRANTS_PER_DAY * 2.0) as usize;
    assert!(by_day.iter().all(|&n| n > 0), "newcomers every winter day: {by_day:?}");
    assert!(by_day.iter().all(|&n| n <= daily), "a day's worth, not the crowd of a hundred: {by_day:?}");
}

/// A group still far from the village at bedtime makes camp, and walks on
/// in the morning.
#[test]
fn groups_on_the_road_camp_by_night() {
    let mut game = Game::with_world(World::blank(2048), 23);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 3000);
    // Shortly before bedtime, a group sets out from a long way off.
    while game.clock.day_frac() < game.clock.schedule().2 - 0.03 {
        game.tick();
    }
    assert_eq!(game.spawn_group(60.0, 1024.0, 6), 6);
    let group = |game: &Game| game.npcs.iter().filter(|n| n.party > 0 && !n.guest).map(|n| (n.state, (n.x - 1024.0).hypot(n.y - 1024.0))).collect::<Vec<_>>();
    let day = game.clock.day();
    while game.clock.day() == day {
        game.tick();
    }
    assert_eq!(game.camps.len(), 1, "one camp for the group: {:?}", game.camps);
    assert_eq!(game.camps[0].people, 6);
    assert!(group(&game).iter().all(|&(state, away)| state == State::Camp && away > CAMP_FAR), "all in camp, out on the road: {:?}", group(&game));
    assert_eq!(game.arriving(), 6, "they still count as on their way");
    run(&mut game, DAY_TICKS / 2);
    assert!(game.camps.is_empty(), "the camp is struck in the morning");
    assert!(game.arriving() == 0 && game.arrived >= 6, "and they walk in by day: {} on the way, {} arrived", game.arriving(), game.arrived);
}

/// Two groups on the road within CAMP_JOIN of each other at dusk camp as one:
/// the group nearer the map's edge walks to the other's camp. A group far
/// from both camps on its own. In the morning all go on.
#[test]
fn groups_near_each_other_camp_together() {
    let mut game = Game::with_world(World::blank(2048), 23);
    game.autonomy = false;
    // (The town far in the east: nobody reaches it by dark.)
    game.place_built(pose(Kind::TownHall, 1900.0, 1024.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 3000);
    // (Only the groups: the town's own people would draw on the dice too.)
    game.npcs.clear();
    game.settlers_due = -1000.0;
    // Just before the hour they look for a clearing, three groups set out.
    while game.clock.day_frac() < game.clock.schedule().2 - CAMP_LOOK - 0.005 {
        game.tick();
    }
    let mut party = |game: &mut Game, x: f32, y: f32| {
        assert_eq!(game.spawn_group(x, y, 5), 5);
        game.npcs.last().unwrap().party
    };
    let (edge, ahead, alone) = (party(&mut game, 50.0, 1024.0), party(&mut game, 170.0, 1024.0), party(&mut game, 1024.0, 60.0));
    let day = game.clock.day();
    while game.clock.day() == day {
        game.tick();
    }
    let camp_of = |p: u32| game.camps.iter().position(|c| c.party == p);
    assert_eq!(game.camps.len(), 2, "one camp for the two near, one for the far: {:?}", game.camps);
    let shared = &game.camps[camp_of(ahead).expect("the group ahead has the camp")];
    assert!(camp_of(edge).is_none() && shared.guests.contains(&edge), "the group nearer the edge joined it: {:?}", game.camps);
    assert_eq!(shared.people, 10);
    let near = |p: u32| game.npcs.iter().filter(|n| n.party == p).all(|n| n.state == State::Camp && (n.x - shared.x).hypot(n.y - shared.y) < 20.0);
    assert!(near(edge) && near(ahead), "both round its fire");
    assert_eq!(game.camps[camp_of(alone).expect("the far group camps alone")].people, 5);
    run(&mut game, DAY_TICKS / 2);
    assert!(game.camps.is_empty(), "the camps are struck in the morning");
}

/// The status overlay (R held): a building on fire shows fire, a workshop
/// nobody works at shows it; one with no trouble shows nothing.
#[test]
fn the_status_overlay_shows_troubles() {
    use ashenfort::render::art::Sign;
    use ashenfort::settings::{Action, Settings};
    use ashenfort::ui::status::Trouble;
    use ashenfort::render::Camera;
    use ashenfort::ui::Session;
    let mut session = Session::with_game(bare_game(66), Camera { x: 256.0, y: 256.0, zoom: 1 });
    let game = &mut session.game;
    let c = 256.0;
    game.place_built(pose(Kind::TownHall, c, c, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    let smithy = game.place_built(pose(Kind::Smithy, c + 80.0, c, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, c - 80.0, c, 0.0, 1.0)).unwrap();
    game.buildings[smithy as usize].as_mut().unwrap().wanted = 1;
    let of = |s: &Session, i: u16| s.troubles().into_iter().find(|t| t.0 == i).map(|t| t.1);
    assert_eq!(of(&session, smithy), Some(Trouble::Sign(Sign::NoWorkers)), "nobody works at the smithy");
    session.game.buildings[smithy as usize].as_mut().unwrap().burning = 1;
    assert_eq!(of(&session, smithy), Some(Trouble::Sign(Sign::Fire)), "fire comes first");
    assert_eq!(of(&session, house), None, "a house nobody lives in yet shows nothing");
    assert!(Settings::default().keys.iter().any(|(a, k)| *a == Action::Status && k[0] == "R"), "held on R");
}

/// The village does not move as one: some are up before the common hour,
/// others still abed after it. And people who meet by day stop to talk for
/// a moment, then go on - never at night, and never for long.
#[test]
fn villagers_keep_their_own_hours_and_stop_to_talk() {
    let mut game = bare_game(24);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (k, x) in [120.0, 150.0, 180.0, 210.0, 300.0, 330.0, 360.0, 390.0].into_iter().enumerate() {
        game.place_built(pose(Kind::House, x, 180.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap();
        if k % 4 == 1 {
            game.place_built(pose(Kind::FirePit, x + 15.0, 256.0, 0.0, 1.0)).unwrap();
        }
    }
    game.set_stock(Cargo::Food, 3000);
    game.set_stock(Cargo::Wood, 300);
    let (mut talks, mut longest, mut by_night) = (0, 0, 0);
    let mut talking: std::collections::HashMap<u32, u32> = Default::default();
    let (mut up_early, mut abed_late) = (false, false);
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        let (wake, _, sleep) = game.clock.schedule();
        let t = game.clock.day_frac();
        let chatting: Vec<u32> = game.npcs.iter().filter(|n| n.state == State::Chat).map(|n| n.id).collect();
        talking.retain(|id, _| chatting.contains(id));
        for id in chatting {
            let ticks = talking.entry(id).or_insert(0);
            talks += (*ticks == 0) as u32;
            *ticks += 1;
            longest = longest.max(*ticks);
            // (The dead of night: from well after the latest bedtime to well
            // before the earliest waking - past midnight, if bedtime is late.)
            let (late, early) = ((sleep + 0.09).fract(), wake - 0.06);
            by_night += if late < early { t > late && t < early } else { t > late || t < early } as u32;
        }
        // (From the second day: on the first everyone starts at the hall door.)
        if game.clock.day() >= 1 {
            let housed = || game.npcs.iter().filter(|n| n.home != NONE);
            up_early |= (wake - 0.03..wake - 0.02).contains(&t) && housed().any(|n| n.state != State::Home);
            abed_late |= (wake + 0.03..wake + 0.04).contains(&t) && housed().any(|n| n.state == State::Home);
        }
    }
    assert!(up_early && abed_late, "some up before the hour ({up_early}), some abed after it ({abed_late})");
    assert!(talks > 10, "people should have stopped to talk: {talks} times");
    assert!(longest <= CHAT_TICKS.1 + 1, "no talk runs on: {longest} ticks");
    assert_eq!(by_night, 0, "nobody stands talking in the dead of night");
    assert_eq!(game.starved, 0);
}

/// Places to be: of an evening people sit on the benches round the fire,
/// and bakers and millers take a break on the bench outside - but not
/// while the village is short of food.
#[test]
fn villagers_sit_by_the_fire_and_take_breaks() {
    let village = |seed: u64, food: u32, grain: u32| {
        let mut game = bare_game(seed);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        for x in [120.0, 150.0, 180.0, 210.0, 300.0, 330.0, 360.0, 390.0] {
            game.place_built(pose(Kind::House, x, 180.0, 0.0, 1.0)).unwrap();
            game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap();
        }
        let pit = game.place_built(pose(Kind::FirePit, 200.0, 256.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::Mill, 330.0, 256.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::Bakery, 380.0, 256.0, 0.0, 1.0)).unwrap();
        // (A second barn: the hall's fills with the food and grain set
        // below, and a mill with no room for its flour stands idle.)
        game.place_built(pose(Kind::Warehouse, 256.0, 430.0, 0.0, -1.0)).unwrap();
        game.set_stock(Cargo::Food, food);
        game.set_stock(Cargo::Wood, 300);
        game.set_stock(Cargo::Grain, grain);
        game.set_stock(Cargo::Coal, 100);
        (game, pit)
    };
    let (mut game, pit) = village(25, 3000, 600);
    let seats: Vec<(f32, f32)> = {
        let b = game.buildings[pit as usize].as_ref().unwrap();
        Kind::FirePit.seats().iter().map(|&((u, v), _)| b.pose.world(u, v)).collect()
    };
    let (mut seated, mut breaks) = (0, 0);
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        let on_seat = |n: &&ashenfort::sim::npc::Npc| n.state == State::Loiter && seats.iter().any(|s| (s.0 - n.x).abs() < 0.7 && (s.1 - n.y).abs() < 0.7);
        seated = seated.max(game.npcs.iter().filter(on_seat).count());
        breaks += game.npcs.iter().filter(|n| n.state == State::Rest).count();
    }
    assert!(seated >= 2, "people should sit on the benches round the fire (at most {seated} at once)");
    assert!(breaks > 0, "the millers and bakers should take a break now and then");
    // (Grain counts as food: there is little of either.)
    let (mut hungry, _) = village(25, 40, 150);
    let mut breaks = 0;
    for _ in 0..DAY_TICKS {
        hungry.tick();
        breaks += hungry.npcs.iter().filter(|n| n.state == State::Rest).count();
    }
    assert_eq!(breaks, 0, "nobody sits down while food is short");
}

/// People standing about go and watch others build; when the building is
/// finished those near by stop to look; and after dark
/// children at play keep to their own porch.
#[test]
fn a_finished_building_draws_a_crowd() {
    let mut game = bare_game(26);
    // (A bakery without a mill: locks are not what is tested.)
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 210.0, 300.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 180.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap();
    }
    game.place_built(pose(Kind::FirePit, 200.0, 256.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 3000);
    game.set_stock(Cargo::Wood, 400);
    let site = game.place(pose(Kind::Bakery, 150.0, 256.0, 0.0, 1.0)).unwrap();
    let centre = (150.0, 256.0);
    let (mut watchers, mut crowd, mut strays) = (0, 0, 0);
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        let b = game.buildings[site as usize].as_ref().unwrap();
        if !b.built {
            watchers += game.npcs.iter().filter(|n| n.state == State::Loiter && n.look == centre).count();
        }
        crowd = crowd.max(game.npcs.iter().filter(|n| n.state == State::Cheer && n.look == centre).count());
        // An hour after sunset, the children still up are by their own door.
        let (day, t, (_, set)) = (game.clock.day(), game.clock.day_frac(), game.clock.sun());
        if (set + 0.04..set + 0.05).contains(&t) {
            let door = |n: &ashenfort::sim::npc::Npc| game.buildings[n.home as usize].as_ref().unwrap().door_px();
            strays += game.npcs.iter().filter(|n| !n.adult(day) && n.state == State::Play && (door(n).0 - n.x).hypot(door(n).1 - n.y) > 9.0).count();
        }
    }
    let b = game.buildings[site as usize].as_ref().unwrap();
    assert!(b.built && b.raised > 0, "the bakery should be finished, and its flag raised");
    assert!(watchers > 0, "someone should have gone to watch the building");
    assert!(crowd >= 3, "a small crowd should have stopped to look at it ({crowd})");
    assert!(!game.npcs.iter().any(|n| n.state == State::Cheer), "and gone on its way");
    assert_eq!(strays, 0, "no child at play far from its porch after dark");
}

/// Haulers stock a market while someone minds a stall there; one with
/// nobody to mind it is brought nothing.
#[test]
fn haulers_stock_a_minded_market() {
    let village = |farm: bool| {
        let mut game = bare_game(27);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        for x in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap();
        }
        // (Stalls are minded by a farm's people.)
        if farm {
            game.place_built(pose(Kind::Farm, 256.0, 420.0, 0.0, -1.0)).unwrap();
        }
        let market = game.place_built(pose(Kind::Market, 256.0, 320.0, 0.0, -1.0)).unwrap();
        game.set_stock(Cargo::Food, 2000);
        let (mut hauled, mut stocked) = (false, 0);
        for _ in 0..2 * DAY_TICKS {
            game.tick();
            hauled |= game.hauls.iter().any(|h| h.to == market);
            stocked = stocked.max(Game::market_food(game.buildings[market as usize].as_ref().unwrap()));
        }
        (hauled, stocked, game.buildings[market as usize].as_ref().unwrap().workers)
    };
    let (hauled, stocked, minders) = village(true);
    assert!(minders > 0 && hauled && stocked > 0, "a minded market is stocked ({minders} minding, hauls {hauled}, {stocked} food)");
    // (With no farm, someone without work minds it: shut for good till 2026-12-04.)
    let (hauled, stocked, minders) = village(false);
    assert!(minders > 0 && hauled && stocked > 0, "minded with no farm too ({minders} minding, hauls {hauled}, {stocked} food)");
}

/// A hauler fetching from a store that holds a cart takes it, and carries
/// three loads at once; at the far end the cart goes back into store.
#[test]
fn a_cart_triples_a_load() {
    let mut game = bare_game(28);
    let hall = game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let yard = game.place_built(pose(Kind::StorageYard, 400.0, 256.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 440.0, 300.0, -1.0, 0.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 300);
    game.set_stock(Cargo::Wood, 0);
    // (The carts' square first: the wood fills the other five.)
    game.put(yard, Cargo::Carts, 2);
    game.put(yard, Cargo::Wood, 150);
    let mut most = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        most = most.max(game.npcs.iter().filter(|n| n.cart == 1 && n.cargo == Cargo::Wood).map(|n| n.carry as u32).max().unwrap_or(0));
    }
    assert_eq!(most, CARRY_MAX as u32 * CART_LOADS, "a cart should carry three loads");
    let held = |i: u16, c: Cargo| game.buildings[i as usize].as_ref().unwrap().goods[c as usize];
    let yards = hall_yards(&game, hall);
    assert!(yards.iter().map(|&y| held(y, Cargo::Wood)).sum::<u32>() >= most, "the wood should have reached the hall's yards");
    let carts: u32 = game.buildings.iter().flatten().filter(|b| b.kind().is_store()).map(|b| b.goods[Cargo::Carts as usize]).sum();
    // (Not counting the forester's own hand cart, if it is out.)
    let own = game.npcs.iter().filter(|n| n.cart == 1 && n.mine_cart != NONE).count() as u32;
    assert_eq!(carts + game.carts_out[0] - own, 2, "no cart lost or made");
    assert!(game.world.ruts.iter().flatten().any(|c| c.iter().any(|&r| r > RUT_SHOW)), "the cart's wheels should wear ruts");
}

/// On a windy autumn day kites go up only over a meadow - open ground with
/// no tree, building or fence near, none in the streets - and only a few
/// children hold one: on average under one in ten.
#[test]
fn kites_go_up_over_a_meadow_and_only_a_few() {
    use ashenfort::sim::npc::Play;
    use ashenfort::time::{Clock, AUTUMN};
    // Forest all round, but a clearing for the town and a meadow to the east.
    let mut world = World::blank(512);
    for y in (2..510).step_by(6) {
        for x in (2..510).step_by(6) {
            let town = (130..330).contains(&x) && (150..360).contains(&y);
            let meadow = (360..450).contains(&x) && (200..300).contains(&y);
            if !town && !meadow {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
    }
    let mut game = Game::with_world(world, 33);
    // (Nobody new comes: newcomers stream in every day since 2026-11-26.)
    game.settlers_due = -1_000.0;
    game.autonomy = false;
    // A windy autumn morning.
    let start = (0..).map(|d: u64| d * DAY_TICKS as u64 + DAY_TICKS as u64 * 2 / 5).map(|tick| Clock { tick }).find(|c| c.season() == AUTUMN && c.wind().0 > 0.5).unwrap();
    game.clock.tick = start.tick - DAY_TICKS as u64 / 10;
    game.place_built(pose(Kind::TownHall, 230.0, 256.0, 0.0, 1.0)).unwrap();
    // (Set for the 50 settlers a town hall brought till 2026-11-26.)
    game.add_settlers(50 - START_SETTLERS);
    let mut houses = Vec::new();
    for (x, y) in [(170.0, 320.0), (230.0, 320.0), (290.0, 320.0), (170.0, 190.0), (230.0, 190.0), (290.0, 190.0)] {
        houses.push(game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap());
    }
    game.add_settlers(12);
    for &h in &houses {
        for _ in 0..3 {
            game.add_child(h);
        }
    }
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 100_000);
    let (mut held, mut seen) = (0usize, 0usize);
    for _ in 0..DAY_TICKS / 2 / 40 {
        run(&mut game, 40);
        if game.clock.wind().0 <= 0.4 {
            continue;
        }
        for n in &game.npcs {
            let Some((play, _, slot)) = game.playing(n) else { continue };
            seen += 1;
            if play != Play::Kites || slot % 2 != 0 {
                continue;
            }
            held += 1;
            // Nothing in the way: no tree, building, porch or fence within 12 px.
            for dy in (-12i32..=12).step_by(2) {
                for dx in (-12i32..=12).step_by(2) {
                    if dx * dx + dy * dy > 144 {
                        continue;
                    }
                    let i = game.world.idx((n.x as i32 + dx) as usize, (n.y as i32 + dy) as usize);
                    assert!(game.world.canopy[i] == 0 && game.world.cover[i] < C_PORCH, "a kite at {:.0},{:.0} with something in the way at {},{}", n.x, n.y, n.x as i32 + dx, n.y as i32 + dy);
                }
            }
        }
    }
    assert!(held > 0, "some kites should go up on a windy autumn day");
    assert!((held as f32) < seen as f32 * 0.10, "only a few children fly kites: {held} of {seen} at play");
}

/// Children at play take up several games, not one.
#[test]
fn children_play_games() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let mut houses = Vec::new();
    for (x, y) in [(200.0, 320.0), (256.0, 320.0), (312.0, 320.0), (200.0, 190.0), (256.0, 190.0), (312.0, 190.0)] {
        houses.push(game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap());
    }
    game.add_settlers(12);
    for &h in &houses {
        game.add_child(h);
        game.add_child(h);
    }
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 100_000);
    let mut games = std::collections::HashSet::new();
    for _ in 0..6 * DAY_TICKS / 50 {
        run(&mut game, 50);
        games.extend(game.npcs.iter().filter_map(|n| game.playing(n)).map(|p| p.0));
    }
    assert!(games.len() >= 4, "the gangs should take up several games, not one ({games:?})");
}

/// The dead lie a day where they died, as the enemy's bones do, and are
/// gone: nobody buries them (no graveyard since 2026-12-02, the owner's).
#[test]
fn the_dead_lie_a_day_and_are_gone() {
    use ashenfort::sim::remember::Body;
    let mut game = bare_game(32);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.add_settlers(4);
    game.set_stock(Cargo::Food, 1_000);
    for x in [200.0, 312.0] {
        game.bodies.push(Body { x, y: 330.0, at: game.clock.tick, bitten: false });
    }
    run(&mut game, BONES_TICKS as u32 - 120);
    assert_eq!(game.bodies.len(), 2, "both lying still, near a day on");
    run(&mut game, 240);
    assert!(game.bodies.is_empty(), "and gone after their day");
}

/// Logistics haulers set out with a horse cart from their center while a
/// spare horse, fed, is free to draw it - else with a hand cart.
#[test]
fn logistics_haulers_take_horse_carts_with_fed_horses() {
    let run_with = |horses: u32| {
        let mut game = bare_game(29);
        game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
        }
        let center = game.place_built(pose(Kind::Logistics, 220.0, 380.0, 0.0, -1.0)).unwrap();
        let yard = game.place_built(pose(Kind::StorageYard, 420.0, 256.0, -1.0, 0.0)).unwrap();
        game.place_built(pose(Kind::Woodcutter, 460.0, 300.0, -1.0, 0.0)).unwrap();
        // A woodcutter's pair, and the center's six.
        game.add_settlers(5);
        game.set_stock(Cargo::Food, 300);
        game.set_stock(Cargo::Hay, 50);
        game.set_stock(Cargo::Wood, 0);
        game.put(center, Cargo::HorseCarts, 2);
        game.put(center, Cargo::Carts, 2);
        // Spare horses kept at the center.
        game.buildings[center as usize].as_mut().unwrap().horses = horses as u8;
        // The horses are first fed the next morning; then there is wood to move.
        run(&mut game, DAY_TICKS);
        game.put(yard, Cargo::Wood, 200);
        let (mut most, mut pulled) = (0, [false; 3]);
        for _ in 0..DAY_TICKS {
            game.tick();
            for n in game.npcs.iter().filter(|n| n.job == center) {
                pulled[n.cart as usize] = true;
                most = most.max(n.carry as u32);
            }
            assert!(game.carts_out[1] <= game.spare_horses, "no horse cart without a fed horse");
        }
        (most, pulled)
    };
    let (most, pulled) = run_with(2);
    assert!(pulled[2] && most > CARRY_MAX as u32 * CART_LOADS, "with fed horses, horse carts (most carried {most})");
    // (A horse may come in with settlers later on, and draw a cart then:
    // never one without a fed horse, as above.)
    let (_, pulled) = run_with(0);
    assert!(pulled[1], "with no horses, hand carts ({pulled:?})");
}

/// Haulers out with hand carts - no horse at the center fed that morning -
/// trade them there for horse carts once one is: hay carried in late, or a
/// horse come (the owner, 2026-11-29: they kept the hand carts all day).
#[test]
fn haulers_trade_hand_carts_for_horse_carts_once_a_horse_is_fed() {
    let mut game = bare_game(29);
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 220.0, 380.0, 0.0, -1.0)).unwrap();
    game.add_settlers(5);
    game.set_stock(Cargo::Food, 300);
    // (No newcomers: one may lead in a horse.)
    game.apply(Command::LockPopulation(true)).unwrap();
    game.put(center, Cargo::HorseCarts, 2);
    game.put(center, Cargo::Carts, 6);
    // No horse at the center: by late morning every hauler is out with a
    // hand cart.
    while game.clock.day() < 1 || game.clock.day_frac() < 0.45 {
        game.tick();
    }
    let carts = |g: &Game| g.npcs.iter().filter(|n| n.job == center).map(|n| n.cart).collect::<Vec<_>>();
    let before = carts(&game);
    assert!(!before.is_empty() && before.iter().all(|&c| c == 1), "hand carts, every one: {before:?}");
    // Two horses come, and their hay: fed (`feed_late`), they may draw.
    game.buildings[center as usize].as_mut().unwrap().horses = 2;
    assert_eq!(game.put(center, Cargo::Hay, 4), 4);
    while game.clock.day_frac() < 0.6 {
        game.tick();
        assert!(game.carts_out[1] <= game.spare_horses, "no horse cart without a fed horse");
    }
    let after = carts(&game);
    assert!(after.contains(&2), "a horse cart once a horse is fed: {after:?}");
}

/// Horse carts waiting in a yard, as the carpenter's do, are fetched to the
/// logistics center, and its haulers drive them (before 2026-11-21 a center,
/// with room for fewer than a load of them, never pulled any).
#[test]
fn horse_carts_in_a_yard_reach_the_logistics_center() {
    let mut game = bare_game(29);
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 220.0, 380.0, 0.0, -1.0)).unwrap();
    let yard = game.place_built(pose(Kind::StorageYard, 420.0, 256.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 460.0, 300.0, -1.0, 0.0)).unwrap();
    game.add_settlers(5);
    game.set_stock(Cargo::Food, 300);
    game.set_stock(Cargo::Hay, 50);
    game.set_stock(Cargo::Wood, 0);
    game.put(yard, Cargo::HorseCarts, 3);
    game.put(center, Cargo::Carts, 2);
    game.buildings[center as usize].as_mut().unwrap().horses = 2;
    let mut driven = false;
    for day in 0..3 {
        if day == 1 {
            game.put(yard, Cargo::Wood, 200);
        }
        for _ in 0..DAY_TICKS {
            game.tick();
            driven |= game.npcs.iter().any(|n| n.job == center && n.cart == 2);
        }
    }
    let at_center = game.buildings[center as usize].as_ref().unwrap().goods[Cargo::HorseCarts as usize] + game.carts_out[1];
    assert!(at_center > 0, "the yard's horse carts fetched to the center");
    assert!(driven, "a hauler drives one");
}

/// A hauler (owner, 2026-11-20) has LOGISTICS_STAFF haulers of its own and
/// no temps, filled first of all the trades: with a woodcutter's hut also
/// wanting hands and only that many free, the haulers are hired. They stay
/// on with nothing to carry.
#[test]
fn a_hauler_is_staffed_first_and_keeps_its_haulers() {
    let mut game = bare_game(31);
    let hall = game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [170.0, 200.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 330.0, 150.0, 0.0, 1.0)).unwrap();
    let center = game.place_built(pose(Kind::Logistics, 220.0, 380.0, 0.0, -1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(2);
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    let day = game.clock.day();
    let grown = game.npcs.iter().filter(|n| n.adult(day)).count();
    run(&mut game, DAY_TICKS / 2);
    let crew = |game: &Game, j: u16| game.npcs.iter().filter(|n| n.job == j).count();
    // (The town hall's watch comes before any trade.)
    let free = grown - crew(&game, hall);
    assert_eq!(crew(&game, center), (LOGISTICS_STAFF as usize).min(free), "the hauler's places filled first ({free} free)");
    assert!(game.npcs.iter().all(|n| !n.temp), "no temps");
    if free <= LOGISTICS_STAFF as usize {
        assert_eq!(crew(&game, hut), 0, "nobody left for the woodcutter");
    }
    // Nothing to carry for a day: they stay.
    let before = crew(&game, center);
    run(&mut game, DAY_TICKS);
    assert!(crew(&game, center) >= before, "kept on with nothing to carry");
}

/// A hauler upgraded (owner, 2026-11-21) takes twice
/// LOGISTICS_STAFF haulers of its own; and the most allowed there, set with
/// - and + on its card as at any workplace, holds: those over it are let go.
#[test]
fn a_hauler_upgraded_takes_twice_the_haulers() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    // (Homes enough for an upgraded center's twelve and the hall's guard.)
    for y in [80.0, 110.0, 140.0, 170.0, 200.0, 330.0, 360.0, 390.0, 420.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 220.0, 380.0, 0.0, -1.0)).unwrap();
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    while game.npcs.iter().filter(|n| n.adult(0)).count() < 4 * LOGISTICS_STAFF as usize {
        game.add_settlers(2);
    }
    let crew = |game: &Game| game.npcs.iter().filter(|n| n.job == center).count();
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(crew(&game), LOGISTICS_STAFF as usize, "its own haulers");
    // Ordered: its wood and stone carried to it from the hall and worked
    // in by the builders, the center at work meanwhile (the owner,
    // 2026-11-26: no gold - "materials, built like a site").
    game.set_stock(Cargo::Wood, 200);
    game.set_stock(Cargo::Stone, 200);
    game.set_stock(Cargo::RoofTiles, 200);
    game.apply(Command::Upgrade(center)).unwrap();
    let mut days = 0;
    while !game.buildings[center as usize].as_ref().unwrap().upgraded {
        assert!(days < 6, "upgraded within six days: {:?}", game.buildings[center as usize].as_ref().map(|b| (b.up_goods, b.up_work, b.builders)));
        run(&mut game, DAY_TICKS);
        days += 1;
    }
    assert!(game.stock(Cargo::Wood) <= 160 && game.stock(Cargo::Stone) <= 180 && game.stock(Cargo::RoofTiles) <= 160, "its materials used: {} wood, {} stone, {} bricks", game.stock(Cargo::Wood), game.stock(Cargo::Stone), game.stock(Cargo::RoofTiles));
    // (Every upgrade takes at least UPGRADE_BRICKS bricks: the owner, 2026-11-27.)
    for kind in [Kind::Mine, Kind::CoalMine, Kind::IronMine, Kind::Logistics] {
        assert!(kind.upgrade_cost().iter().any(|&(c, n)| c == Cargo::RoofTiles && n >= UPGRADE_BRICKS), "{} upgrade: at least {UPGRADE_BRICKS} bricks", kind.name());
    }
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(crew(&game), 2 * LOGISTICS_STAFF as usize, "upgraded: twice the haulers");
    game.apply(Command::Staff(center, Some(3))).unwrap();
    run(&mut game, DAY_TICKS / 4);
    assert_eq!(crew(&game), 3, "no more than the most allowed");
}

/// A mason's upgraded (the owner, 2026-12-16: "so it can hold twice the
/// amount of workers") takes twice MASONS masons, for twice what one is
/// built of and 20 bricks, brought and built in as any upgrade.
#[test]
fn a_mason_upgraded_takes_twice_the_masons() {
    let costs = Kind::Mason.build_costs();
    let twice: Vec<(Cargo, u32)> = costs.iter().filter(|c| c.1 > 0).map(|&(c, n)| (c, 2 * n)).chain([(Cargo::RoofTiles, 20)]).collect();
    let mut asked = Kind::Mason.upgrade_cost().to_vec();
    asked.sort_by_key(|c| c.0 as usize);
    let mut twice = twice;
    twice.sort_by_key(|c| c.0 as usize);
    assert_eq!(asked, twice, "twice its own cost and 20 bricks");
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [80.0, 110.0, 140.0, 170.0, 200.0, 330.0, 360.0, 390.0, 420.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let mason = game.place_built(pose(Kind::Mason, 220.0, 380.0, 0.0, -1.0)).unwrap();
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    while game.npcs.iter().filter(|n| n.adult(0)).count() < 16 {
        game.add_settlers(2);
    }
    for c in [Cargo::Wood, Cargo::Stone, Cargo::RoofTiles, Cargo::Iron] {
        game.set_stock(c, 200);
    }
    assert_eq!(game.buildings[mason as usize].as_ref().unwrap().jobs(), MASONS);
    game.apply(Command::Upgrade(mason)).unwrap();
    let mut days = 0;
    while !game.buildings[mason as usize].as_ref().unwrap().upgraded {
        assert!(days < 6, "upgraded within six days: {:?}", game.buildings[mason as usize].as_ref().map(|b| (b.up_goods, b.up_work, b.builders)));
        run(&mut game, DAY_TICKS);
        days += 1;
    }
    assert_eq!(game.buildings[mason as usize].as_ref().unwrap().jobs(), 2 * MASONS, "twice the places");
    assert!(game.count(Cargo::Iron) <= 200 - 2 * MASON_IRON, "its iron used: {}", game.count(Cargo::Iron));
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.npcs.iter().filter(|n| n.job == mason).count(), 2 * MASONS as usize, "twice the masons at work");
}

/// An upgrade's materials go before any other civil load (the owner,
/// 2026-11-30: they went last of all): with a site beside it out of
/// everything - urgent loads - a center's haulers all set out first with
/// the upgrade's.
#[test]
fn haulers_carry_an_upgrade_before_other_loads() {
    use ashenfort::sim::explain::Errand;
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [80.0, 110.0, 140.0, 170.0, 200.0] {
        game.place_built(pose(Kind::House, 60.0, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 220.0, 380.0, 0.0, -1.0)).unwrap();
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 1_000);
    while game.npcs.iter().filter(|n| n.adult(0)).count() < 2 * LOGISTICS_STAFF as usize {
        game.add_settlers(2);
    }
    run(&mut game, DAY_TICKS / 2);
    let crew: Vec<usize> = (0..game.npcs.len()).filter(|&k| game.npcs[k].job == center).collect();
    assert_eq!(crew.len(), LOGISTICS_STAFF as usize, "its own haulers");
    game.set_stock(Cargo::Wood, 200);
    game.set_stock(Cargo::Stone, 200);
    game.set_stock(Cargo::RoofTiles, 200);
    game.place(pose(Kind::Warehouse, 330.0, 250.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Upgrade(center)).unwrap();
    // (Each hauler's first load after: an errand it had not before.)
    let before: Vec<Errand> = crew.iter().map(|&k| game.npcs[k].errand).collect();
    let loads = [Errand::UpgradeLoad, Errand::UrgentInto, Errand::UrgentHaul, Errand::Haul, Errand::Pickup, Errand::OwnOutput];
    let mut first: Vec<Option<Errand>> = vec![None; crew.len()];
    for _ in 0..DAY_TICKS / 4 {
        run(&mut game, 1);
        for (j, &k) in crew.iter().enumerate() {
            let e = game.npcs[k].errand;
            if first[j].is_none() && e != before[j] && loads.contains(&e) {
                first[j] = Some(e);
            }
        }
    }
    // (Till evening: one may be home before it is given any.)
    let taken: Vec<Errand> = first.iter().flatten().copied().collect();
    assert!(taken.len() >= crew.len() - 1 && taken.iter().all(|&e| e == Errand::UpgradeLoad), "every hauler's first load the upgrade's: {first:?}");
}

/// The center's haulers bring wood in from a yard far out all day - on foot
/// with no carts, by hand cart, by horse cart, or both - each load by what
/// there is: a hand cart taken off by a hauler gone to other work is fetched
/// back, and carts go home to the center at the end of the day. Horse carts
/// with no horse to draw them do not keep the haulers coming back for them:
/// they carry on foot.
#[test]
fn logistics_haulers_carry_on_foot_by_hand_cart_and_by_horse_cart() {
    let day_of = |carts: u32, horse_carts: u32, horses: u8| {
        let mut game = Game::with_world(World::blank(768), 32);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 200.5, 384.5, 1.0, 0.0)).unwrap();
        for y in [250.5, 280.5, 310.5, 460.5, 490.5, 520.5] {
            game.place_built(pose(Kind::House, 140.5, y, 1.0, 0.0)).unwrap();
        }
        let center = game.place_built(pose(Kind::Logistics, 330.5, 480.5, 0.0, -1.0)).unwrap();
        let yard = game.place_built(pose(Kind::StorageYard, 600.5, 384.5, -1.0, 0.0)).unwrap();
        game.place_built(pose(Kind::Woodcutter, 640.5, 430.5, -1.0, 0.0)).unwrap();
        game.npcs.clear();
        // (As many hands left over as with a forester of two.)
        game.add_settlers(8 + Kind::Woodcutter.jobs() as u32);
        game.set_stock(Cargo::Food, 2_000);
        for c in [Cargo::Wood, Cargo::Carts, Cargo::HorseCarts] {
            game.set_stock(c, 0);
        }
        game.set_stock(Cargo::Hay, 100);
        game.put(center, Cargo::Carts, carts);
        game.put(center, Cargo::HorseCarts, horse_carts);
        // (Hay at the center from the start: its horses fed every dawn.)
        game.put(center, Cargo::Hay, 40);
        game.buildings[center as usize].as_mut().unwrap().horses = horses;
        // From the second morning (the horses are fed each morning), the yard
        // kept full and what reaches the town used at once.
        // (With no horses, none ever: one a newcomer brings is taken away.)
        let no_horses = |game: &mut Game| {
            if horses == 0 {
                game.led.clear();
                game.buildings.iter_mut().flatten().for_each(|b| b.horses = 0);
            }
        };
        for _ in 0..DAY_TICKS + DAY_TICKS / 4 {
            no_horses(&mut game);
            game.tick();
        }
        let (mut loads, mut carrying, mut brought) = ([0u32; 3], vec![0u8; game.npcs.len()], 0);
        // Ticks a hauler with no cart spends walking to the center for one.
        let mut for_cart = 0;
        for t in 0..DAY_TICKS / 2 {
            if t % 20 == 0 {
                let left = game.buildings[yard as usize].as_ref().unwrap().goods[Cargo::Wood as usize];
                brought += game.stock(Cargo::Wood) - left;
                game.set_stock(Cargo::Wood, 0);
                game.put(yard, Cargo::Wood, 400);
            }
            no_horses(&mut game);
            game.tick();
            for (k, n) in game.npcs.iter().enumerate().take(carrying.len()) {
                if n.job == center && n.carry > 0 && carrying[k] == 0 {
                    loads[n.cart.min(2) as usize] += 1;
                }
                carrying[k] = n.carry;
                for_cart += (n.job == center && n.cart == 0 && n.state == State::ToStore && n.dest == center) as u32;
            }
        }
        assert_eq!(game.buildings[center as usize].as_ref().unwrap().workers, Kind::Logistics.jobs(), "the center full");
        (loads, brought, for_cart)
    };
    let (on_foot, walked, _) = day_of(0, 0, 0);
    assert!(on_foot[0] >= 15 && on_foot[1] + on_foot[2] == 0, "no carts: on foot ({on_foot:?})");
    let (carts, by_cart, _) = day_of(6, 0, 0);
    assert!(carts[1] >= 9 * carts[0] && carts[2] == 0, "hand carts nearly always ({carts:?})");
    let (horses, by_horse, _) = day_of(0, 6, 8);
    // (7 to 1: a few loads go on foot while a horse is out drawing another.)
    assert!(horses[2] >= 7 * horses[0] && horses[1] == 0, "horse carts nearly always ({horses:?})");
    let (both, ..) = day_of(3, 3, 8);
    assert!(both[1] > 0 && both[2] > 0, "with both, both kinds of cart ({both:?})");
    let (unhorsed, _, for_cart) = day_of(0, 6, 0);
    assert!(unhorsed[0] >= 15 && unhorsed[2] == 0, "horse carts and no horses: on foot ({unhorsed:?})");
    assert_eq!(for_cart, 0, "nobody walks to the center for a cart they cannot take");
    assert!(walked < by_cart && by_cart < by_horse, "carts bring more in: {walked}, {by_cart}, {by_horse}");
}

/// Why a building is not working (`sim::why`): a site with no wood waits
/// for it; one holding its wood with nobody about waits for builders; at
/// night everything rests; a bakery with bakers and no flour is short of it.
#[test]
fn every_building_says_why_it_is_not_working() {
    use ashenfort::sim::why::Why;
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.set_stock(Cargo::Wood, 0);
    let bare = game.place(pose(Kind::House, 120.0, 330.0, 0.0, 1.0)).unwrap();
    // (Halfway up, where its next step uses wood: the first needs none.)
    game.buildings[bare as usize].as_mut().unwrap().progress = Kind::House.build_work() / 2;
    let supplied = game.place(pose(Kind::House, 200.0, 330.0, 0.0, 1.0)).unwrap();
    game.buildings[supplied as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = 20;
    let bakery = game.place_built(pose(Kind::Bakery, 380.0, 330.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Flour, 0);
    // (Midday, for the working hours.)
    while game.clock.day_frac() < 0.5 {
        game.tick();
    }
    assert_eq!(game.why(bare), Some(Why::NoMaterial(Cargo::Wood)), "no wood, no building");
    assert_eq!(game.why(supplied), Some(Why::NoBuilder), "its wood there and nobody to build");
    assert_eq!(game.why(bakery), Some(Why::NoWorkers), "its places wanted, and nobody to take them");
    game.buildings[bakery as usize].as_mut().unwrap().workers = 2;
    assert_eq!(game.why(bakery), Some(Why::Short(Cargo::Flour)), "bakers and no flour");
    let (_, _, bed) = game.clock.schedule();
    while game.clock.day_frac() < bed {
        game.tick();
    }
    assert_eq!(game.why(supplied), Some(Why::Evening), "at night everyone rests");
}

/// A tannery by a yard full to the brim - of hemp and hides - tans: each
/// hide taken frees the room for its leather (till 2026-12-07 its rule
/// counted the free room alone, and the owner's tannery, every yard full of
/// hemp and 91 hides in them, never began, reading NOT NEEDED NOW). With
/// no hides left in the yard and its own to work on, the stores have no room
/// for its leather, and it says so.
#[test]
fn a_tannery_by_a_full_yard_tans_its_hides_or_says_there_is_no_room() {
    use ashenfort::sim::why::Why;
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    let yard = game.place_built(pose(Kind::Yard, 150.0, 330.0, 0.0, 1.0)).unwrap();
    let tannery = game.place_built(pose(Kind::Tannery, 380.0, 330.0, 0.0, 1.0)).unwrap();
    let room = game.buildings[yard as usize].as_ref().unwrap().kind().holds().unwrap();
    let fill = |game: &mut Game, hides: u32| {
        for c in [Cargo::Hemp, Cargo::Hides, Cargo::Wood] {
            game.set_stock(c, 0);
        }
        for (c, n) in [(Cargo::Wood, 10), (Cargo::Hides, hides), (Cargo::Hemp, room - hides - 10)] {
            assert_eq!(game.put(yard, c, n), n, "room in the yard");
        }
    };
    while game.clock.day_frac() < 0.5 {
        game.tick();
    }
    fill(&mut game, 30);
    // (The yard the only store: none in the hall, as in play.)
    for b in game.buildings.iter_mut().flatten().filter(|b| b.kind() != Kind::Yard) {
        b.barred[Cargo::Leather as usize] = true;
    }
    game.buildings[tannery as usize].as_mut().unwrap().workers = 2;
    assert_eq!(game.capacity(Cargo::Leather), 0, "the yard full to the brim");
    assert_eq!(game.why(tannery), Some(Why::Working), "hides to tan, their room freed for the leather");
    fill(&mut game, 0);
    let t = game.buildings[tannery as usize].as_mut().unwrap();
    (t.workers, t.input) = (2, 3);
    assert_eq!(game.why(tannery), Some(Why::NoRoom(Cargo::Leather)), "no hides in the yard: no room for leather");
    assert_eq!(Why::NoRoom(Cargo::Leather).line(), "NO ROOM IN THE STORES FOR LEATHER");
}

/// While more sites want hands than there are free hands, the workmates
/// beyond the first of each workplace help build (the owner, 2026-11-20: a
/// growing town's 45 sites waited on a handful of jobless builders) - but
/// not those who make food.
#[test]
fn workers_help_build_when_hands_are_short() {
    assert!(workmates_build(Kind::Woodcutter), "a forester beyond the first helped build");
    assert!(!workmates_build(Kind::MushroomFarm), "a mushroom farm's growers stay with the mushrooms");
}

/// Four house sites with their wood, and hands only for the places of one
/// workplace of `kind`: does a workmate beyond the first build?
fn workmates_build(kind: Kind) -> bool {
    let mut game = bare_game(23);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 190.0, 320.0, 360.0] {
        game.place_built(pose(Kind::House, x, 130.0, 0.0, 1.0)).unwrap();
    }
    let hut = game.place_built(pose(kind, 120.0, 300.0, 0.0, 1.0)).unwrap();
    let sites: Vec<u16> = [(220.0, 320.0), (270.0, 320.0), (320.0, 320.0), (370.0, 320.0)].iter().map(|&(x, y)| game.place(pose(Kind::House, x, y, 0.0, 1.0)).unwrap()).collect();
    for &s in &sites {
        game.buildings[s as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = 20;
    }
    game.npcs.clear();
    // Hands for the forester's places only: nobody left over to build.
    game.add_settlers(kind.jobs() as u32);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 0);
    // (A mushroom farm grows while food is short, on the wood it has.)
    if kind == Kind::MushroomFarm {
        game.apply(Command::MinTarget(Cargo::Food, 50_000)).unwrap();
        game.buildings[hut as usize].as_mut().unwrap().input = 40;
    }
    let mut helped = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        helped |= game.npcs.iter().any(|n| n.job == hut && n.rank >= 1 && matches!(n.state, State::Build | State::ToBuild));
    }
    assert!(game.buildings[hut as usize].as_ref().unwrap().workers >= 2, "{}: its people hired", kind.name());
    assert!(!helped || sites.iter().any(|&s| game.buildings[s as usize].as_ref().is_some_and(|b| b.progress > 0)), "the sites went up");
    helped
}

/// A house in the player's hand snaps to the plot beside a house - one still
/// being built too - while it is turned the row's way; turned away, it goes
/// where it is put; turned back, it snaps again (the owner, 2026-11-20).
#[test]
fn a_house_in_hand_snaps_to_sites_and_turns_free() {
    let mut game = bare_game(3);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    let site = game.place(pose(Kind::House, 200.0, 300.0, 0.0, 1.0)).unwrap();
    assert!(!game.buildings[site as usize].as_ref().unwrap().built, "a site");
    let row = 1.0f32.atan2(0.0);
    let snapped = game.plot_beside_house(Kind::House, 226.0, 302.0, row);
    assert!(snapped.is_some(), "it snaps to the plot beside a site");
    let turned = game.plot_beside_house(Kind::House, 226.0, 302.0, row + std::f32::consts::FRAC_PI_6);
    assert!(turned.is_none(), "turned a twelfth away from the row, it is free");
    let back = game.plot_beside_house(Kind::House, 226.0, 302.0, row + std::f32::consts::FRAC_PI_6 * 0.2);
    assert!(back.is_some(), "turned back to the row's way: it snaps again");
}

/// A site removed before anyone worked on it leaves the ground as it was:
/// no bare footprint (the owner, 2026-11-20: a yard placed and removed at
/// once left one); a building that stood leaves trodden earth.
#[test]
fn removing_an_untouched_site_leaves_no_footprint() {
    let mut game = bare_game(7);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    let worn = |game: &Game, x: f32, y: f32| (-6..=6).flat_map(|dy| (-6..=6).map(move |dx| (dx, dy))).map(|(dx, dy)| game.world.wear[game.world.idx((x as i32 + dx) as usize, (y as i32 + dy) as usize)] as u32).sum::<u32>();
    let yard = pose(Kind::StorageYard, 200.0, 320.0, 0.0, 1.0);
    game.place(yard).unwrap();
    game.bulldoze(200.0, 320.0).unwrap();
    assert_eq!(worn(&game, 200.0, 320.0), 0, "an untouched site leaves no footprint");
    game.place_built(pose(Kind::StorageYard, 330.0, 320.0, 0.0, 1.0)).unwrap();
    game.bulldoze(330.0, 320.0).unwrap();
    assert!(worn(&game, 330.0, 320.0) > 0, "a yard that stood leaves trodden earth");
}

/// A forester's hut is built before any other site, however far (the
/// owner, 2026-11-20: "woodcutters should always be built first").
#[test]
fn a_foresters_site_is_built_first() {
    let mut game = bare_game(71);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 210.0, 300.0, 330.0] {
        game.place_built(pose(Kind::House, x, 190.0, 0.0, 1.0)).unwrap();
    }
    game.npcs.clear();
    game.add_settlers(3);
    game.set_stock(Cargo::Food, 3_000);
    game.set_stock(Cargo::Wood, 300);
    // A barn beside the hall, its wood on hand; the forester's hut far off.
    let near = game.place(pose(Kind::Warehouse, 256.0, 330.0, 0.0, -1.0)).unwrap();
    let hut = game.place(pose(Kind::Woodcutter, 420.0, 400.0, -1.0, 0.0)).unwrap();
    game.buildings[near as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = Kind::Warehouse.wood_cost();
    game.buildings[hut as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = Kind::Woodcutter.wood_cost();
    let progress = |game: &Game, s: u16| game.buildings[s as usize].as_ref().map_or(0, |b| b.progress);
    while progress(&game, near) + progress(&game, hut) == 0 && game.clock.tick < 2 * DAY_TICKS as u64 {
        run(&mut game, 20);
    }
    assert!(progress(&game, hut) > 0 && progress(&game, near) == 0, "the forester's hut is begun first (hut {}, barn {})", progress(&game, hut), progress(&game, near));
}

/// A hay cutter's mowers cut the open grass round it while the horses want
/// more hay than the stores hold, and the hay is carried to the stores
/// (the owner, 2026-11-20: hay is a key chain, and farms alone made too little).
#[test]
fn a_hay_cutter_mows_hay_for_the_horses() {
    let mut game = bare_game(17);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 190.0, 320.0, 360.0] {
        game.place_built(pose(Kind::House, x, 130.0, 0.0, 1.0)).unwrap();
    }
    let cutter = game.place_built(pose(Kind::HayCutter, 256.0, 380.0, 0.0, -1.0)).unwrap();
    // (A farm, so idle hands do not mow by the hall - they do only while
    // there is none - and a barn to keep the hay: the hall holds none.)
    game.place_built(pose(Kind::Farm, 420.0, 420.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Warehouse, 140.0, 280.0, 0.0, 1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Hay, 0);
    // (Horses enough that idle hands mowing by the hall do not keep up.)
    game.buildings[hall as usize].as_mut().unwrap().horses = 40;
    run(&mut game, 2 * DAY_TICKS);
    let made = game.buildings[cutter as usize].as_ref().unwrap().made[0];
    assert!(made >= 40, "the mowers made hay: {made}");
    // Its card's figures: what it made yesterday, and the past year's days
    // adding up to what it made but today's.
    let b = game.buildings[cutter as usize].as_ref().unwrap();
    let yesterday = (game.clock.day() + YEAR_DAYS - 1) % YEAR_DAYS;
    assert!(b.made_days[yesterday as usize] > 0, "hay made yesterday");
    assert_eq!(b.made_days.iter().sum::<u32>() + (b.made[0] - b.made_at_dawn), b.made[0], "the days add up");
    assert!(game.stock(Cargo::Hay) >= 20, "and it reached the stores: {}", game.stock(Cargo::Hay));
}

/// Two foresters' huts 500 px apart, in one forest: each fells and chops
/// round its own hut, never in the other's area (the trunks lying there).
#[test]
fn foresters_keep_to_their_own_area() {
    let mut world = World::blank(1024);
    for y in (300..724).step_by(5) {
        for x in (150..874).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [420.0, 470.0, 560.0, 610.0] {
        game.place_built(pose(Kind::House, x, 130.0, 0.0, 1.0)).unwrap();
    }
    let huts = [game.place_built(pose(Kind::Woodcutter, 262.0, 280.0, 0.0, 1.0)).unwrap(), game.place_built(pose(Kind::Woodcutter, 762.0, 280.0, 0.0, 1.0)).unwrap()];
    game.place_built(pose(Kind::StorageYard, 512.0, 280.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 0);
    // Each forester's farthest chop from its own hut, and nearest to the
    // other's. (Trunks free hands felled by the town are chopped up by
    // whichever forester is nearest - by the storage yard half way between,
    // some 250 px from either hut - but never in the other hut's area.)
    let (mut farthest, mut nearest_other) = ([0.0f32; 2], [f32::MAX; 2]);
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        for n in game.npcs.iter().filter(|n| n.state == State::Chop) {
            if let Some(k) = huts.iter().position(|&h| h == n.job) {
                let d = |h: u16| game.buildings[h as usize].as_ref().map_or(0.0, |b| (n.x - b.pose.x).hypot(n.y - b.pose.y));
                farthest[k] = farthest[k].max(d(huts[k]));
                nearest_other[k] = nearest_other[k].min(d(huts[1 - k]));
            }
        }
    }
    assert!(farthest.iter().all(|&d| d > 0.0 && d < 300.0), "each fells round its own hut: {farthest:?}");
    assert!(nearest_other.iter().all(|&d| d > 150.0), "never in the other's area: {nearest_other:?}");
}

/// A planted tree is left till it is full-grown, TREE_GROW_DAYS on (the
/// owner, 2026-12-04: "wait to cut the planted tree untill fully grown"),
/// however short of wood - by the foresters and by free hands. One where a
/// house is placed is felled for it, and does not come up again. (One the
/// villagers' feet wear a path over dies, as any sapling does: not felled.)
#[test]
fn planted_trees_are_left_till_full_grown() {
    let mut game = bare_game(18);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    game.place_built(pose(Kind::Woodcutter, 250.0, 256.0, 1.0, 0.0)).unwrap();
    game.add_settlers(8);
    // Planted 28 days ago: big enough to fell, but not full-grown.
    let planted = game.clock.day() as i32 - 28;
    for k in 0..60u16 {
        let (x, y) = (300 + 10 * (k % 10), 216 + 10 * (k / 10));
        game.world.plant_as(x as f32 + 0.5, y as f32 + 0.5, 3.8, true);
        game.saplings.push((x, y, planted));
    }
    let house = game.place(pose(Kind::House, 345.5, 241.5, 0.0, 1.0)).unwrap() as usize;
    let at = |k: usize| (300 + 10 * (k % 10), 216 + 10 * (k / 10));
    let up = |game: &Game, k: usize| game.world.canopy[game.world.idx(at(k).0, at(k).1)] != 0;
    let standing = |game: &Game| (0..60usize).filter(|&k| up(game, k)).count();
    let mut left = 0;
    let mut kept: Vec<usize> = Vec::new();
    for d in 0..TREE_GROW_DAYS - 28 + 8 {
        game.set_stock(Cargo::Food, 10_000);
        game.set_stock(Cargo::Wood, 40);
        run(&mut game, DAY_TICKS);
        if d == 5 {
            assert!(game.buildings[house].as_ref().unwrap().built, "the house is built");
            left = standing(&game);
            kept = (0..60).filter(|&k| up(&game, k)).collect();
            assert!((20..60).contains(&left), "felled for the house, and only there: {left} of 60 left");
        } else if d > 5 && d < TREE_GROW_DAYS - 28 - 1 {
            for &k in kept.iter().filter(|&&k| !up(&game, k)) {
                let wear = game.world.wear[game.world.idx(at(k).0, at(k).1)];
                assert!(wear > WEAR_DIRT, "left to grow, on day {d}: tree {k} gone on ground worn {wear}, not trodden into a path");
            }
            kept.retain(|&k| up(&game, k));
            left = kept.len();
        }
    }
    assert!(standing(&game) < left, "full-grown, they are felled: {} of {left} left", standing(&game));
}

/// A forester's hut fells for FELL_DAYS days, setting no saplings, then
/// spends a day planting round the spots felled - felling again that day
/// only once the last of them is planted (since 2026-11-28: before, its
/// foresters stood at the door for the rest of it).
/// With the stores full of wood it plants on a felling day too.
#[test]
fn foresters_fell_two_days_then_plant_one() {
    use ashenfort::sim::plan::Aim;
    let mut world = World::blank(512);
    for y in (60..460).step_by(5) {
        for x in (300..500).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 9);
    // (Nobody new comes: newcomers stream in every day since 2026-11-26.)
    game.settlers_due = -1_000.0;
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 280.0, 256.0, 1.0, 0.0)).unwrap();
    // (Room for the wood felled, so that the stores do not fill.)
    game.place_built(pose(Kind::StorageYard, 200.0, 120.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    let mut days = Vec::new();
    // (Days counted midnight to midnight, as the huts choose their day's
    // work at midnight: work starts before the game's first 06:00.)
    while game.clock.day_frac() > 0.0 {
        game.tick();
    }
    for _ in 0..6 {
        // Each morning the wood is wanted, but not short. (The whole day
        // counted: a few spots are planted by first light.)
        let made = |game: &Game| game.buildings[hut as usize].as_ref().map_or(0, |b| b.made[0]);
        let (before, saplings) = (made(&game), game.saplings.len() as i64);
        run(&mut game, DAY_TICKS / 4);
        let want = game.target(Aim::Good(Cargo::Wood));
        game.set_stock(Cargo::Wood, want * 3 / 4);
        let planting = game.buildings[hut as usize].as_ref().is_some_and(|b| b.planting);
        run(&mut game, 3 * DAY_TICKS / 4);
        days.push((planting, made(&game) - before, game.saplings.len() as i64 - saplings));
    }
    assert!(days.iter().filter(|d| d.0).count() == 2, "a planting day in every three: {days:?}");
    assert!(days.iter().filter(|d| d.0).map(|d| d.2).sum::<i64>() >= 20, "the felled ground planted again: {days:?}");
    let most = days.iter().filter(|d| !d.0).map(|d| d.1).max().unwrap_or(0);
    for &(planting, felled, set) in &days[1..] {
        if planting {
            assert!(set > 0 && felled * 2 < most, "a planting day: saplings set, little felled: {days:?}");
        } else {
            assert!(felled > 0 && set <= 0, "a felling day: wood felled, no saplings: {days:?}");
        }
    }
    // A felling day by turn (the second after a planting day), the stores
    // filled late the night before (people take wood home of an evening):
    // planting.
    let planting = |game: &Game| game.buildings[hut as usize].as_ref().is_some_and(|b| b.planting);
    // (From midnight: to 23:00 the day after next, then past midnight.)
    run(&mut game, DAY_TICKS + 23 * DAY_TICKS / 24);
    for i in 0..game.buildings.len() as u16 {
        if game.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind().is_store()) {
            game.put(i, Cargo::Wood, 10_000);
        }
    }
    run(&mut game, 2 * DAY_TICKS / 24);
    assert!(planting(&game), "the stores full of wood: a planting day");
}

/// A planting day ends when the last felled spot is planted: with wood
/// still wanted the foresters fell again. (Till 2026-11-28 they stood at
/// the hut's door for the rest of the day: `planting` stayed set, and
/// there was nothing to plant.)
#[test]
fn foresters_fell_again_once_the_planting_is_done() {
    let mut world = World::blank(512);
    for y in (60..460).step_by(5) {
        for x in (300..500).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 9);
    game.settlers_due = -1_000.0;
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 280.0, 256.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 200.0, 120.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    // A day's felling and a morning's, then a planting day with one spot
    // left to plant.
    game.set_stock(Cargo::Wood, 0);
    run(&mut game, DAY_TICKS);
    while game.clock.day_frac() < 0.4 {
        game.tick();
    }
    let b = game.buildings[hut as usize].as_mut().unwrap();
    assert!(!b.trail.is_empty(), "the hut has felled");
    b.trail.truncate(1);
    b.planting = true;
    let made = game.buildings[hut as usize].as_ref().unwrap().made[0];
    run(&mut game, DAY_TICKS / 4);
    let b = game.buildings[hut as usize].as_ref().unwrap();
    assert!(!b.planting, "the last spot planted: the planting is over");
    assert!(b.made[0] > made, "and the foresters fell again: {} then, {} now", made, b.made[0]);
}

/// Hunters with no game within reach are free hands for a while - at a
/// site, a load, the fire - and the lodge says why. (Till 2026-11-28 they
/// stood at its door, looking again every minute, the lodge "at work".)
#[test]
fn hunters_with_no_game_in_reach_do_not_stand_at_the_door() {
    use ashenfort::sim::why::Why;
    // (No trees: nothing to hunt under.)
    let mut game = Game::with_world(World::blank(512), 9);
    game.settlers_due = -1_000.0;
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    game.place_built(pose(Kind::FirePit, 200.0, 256.0, 1.0, 0.0)).unwrap();
    let lodge = game.place_built(pose(Kind::Hunter, 330.0, 256.0, -1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(4);
    game.set_stock(Cargo::Food, 30);
    let door = game.buildings[lodge as usize].as_ref().unwrap().door_px();
    let (mut looks, mut stood, mut said) = (0, 0, false);
    for _ in 0..DAY_TICKS {
        game.tick();
        if game.at_rest() || !game.clock.tick.is_multiple_of(20) {
            continue;
        }
        said |= game.why(lodge) == Some(Why::NoneNear("GAME"));
        for n in game.npcs.iter().filter(|n| n.job == lodge) {
            looks += 1;
            stood += (n.state == State::Wait && (n.x - door.0).hypot(n.y - door.1) < 8.0) as u32;
        }
    }
    assert!(looks > 100, "the lodge has its hunters: {looks} looks");
    assert!(said, "the lodge says there is no game in reach");
    assert!(stood * 4 < looks, "hunters stood at the door {stood} of {looks} looks");
}

/// A felled tree goes whole: the axe lands near the edge of the crown, but
/// none of the crown is left standing.
#[test]
fn a_felled_tree_goes_whole() {
    let mut world = World::blank(512);
    let crowns: Vec<(f32, f32)> = (0..6).flat_map(|i| (0..6).map(move |j| (330.0 + i as f32 * 20.0, 150.0 + j as f32 * 20.0))).collect();
    for &(x, y) in &crowns {
        world.plant(x, y, 6.0);
    }
    let mut game = Game::with_world(world, 8);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 300.0), (230.0, 320.0), (280.0, 320.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    // (North of the hall's barn, which stands behind its east wing.)
    game.place_built(pose(Kind::Woodcutter, 300.0, 175.0, -1.0, 0.0)).unwrap();
    game.add_settlers(4 + AS_BEFORE);
    game.set_stock(Cargo::Wood, 0);
    game.set_stock(Cargo::Food, 30);
    // (Crown pixels, not those of saplings planted again since.)
    let left = |game: &Game, (x, y): (f32, f32)| {
        let w = &game.world;
        let young = |px: i32, py: i32| game.saplings.iter().any(|&(sx, sy, _)| (sx as i32 - px).pow(2) + (sy as i32 - py).pow(2) <= 9);
        (-6i32..=6)
            .flat_map(|dy| (-6i32..=6).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| w.canopy[w.idx((x as i32 + dx) as usize, (y as i32 + dy) as usize)] != 0 && !young(x as i32 + dx, y as i32 + dy))
            .count()
    };
    let whole: Vec<usize> = crowns.iter().map(|&c| left(&game, c)).collect();
    run(&mut game, 2 * DAY_TICKS);
    let mut felled = 0;
    for (&c, &full) in crowns.iter().zip(&whole) {
        let now = left(&game, c);
        assert!(now == full || now <= 5, "a crown of {full} pixels at {c:?} left {now} standing");
        felled += (now < full) as u32;
    }
    assert!(felled > 0, "trees should have been felled");
}

/// In winter a lived-in house - a cottage or a town house alike - burns two
/// and a half logs' worth a day from its own fuel (a quarter more since
/// 2026-11-25): ten in four days, where it burnt eight. Under shingles 15%
/// less, under tiles 30% (the owner, 2026-12-03): whole logs, over a season.
#[test]
fn houses_burn_a_quarter_more_in_winter() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let houses = [game.place_built(pose(Kind::House, 150.0, 200.0, 0.0, 1.0)).unwrap(), game.place_built(pose(Kind::TownHouse, 340.0, 200.0, 0.0, 1.0)).unwrap()];
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 2_000);
    // (No fuel in the stores: the houses burn only what they keep.)
    game.set_stock(Cargo::Wood, 0);
    game.set_stock(Cargo::Coal, 0);
    game.clock.tick = 3 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 3;
    for &h in &houses {
        game.buildings[h as usize].as_mut().unwrap().input = HOUSE_FUEL;
    }
    run(&mut game, 4 * DAY_TICKS);
    for &h in &houses {
        let b = game.buildings[h as usize].as_ref().unwrap();
        assert!(b.residents > 0, "{:?} lived in", b.kind());
        assert_eq!(HOUSE_FUEL - b.input, 10, "{:?}: four winter days' fuel", b.kind());
    }
    // A whole winter under each roof, and back to a full store each time.
    let mut burnt = Vec::new();
    for tier in 1..=3u8 {
        game.clock.tick = 3 * SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 3;
        let b = game.buildings[houses[0] as usize].as_mut().unwrap();
        (b.tier, b.input) = (tier, HOUSE_FUEL);
        run(&mut game, (SEASON_DAYS - 1) * DAY_TICKS);
        burnt.push(HOUSE_FUEL - game.buildings[houses[0] as usize].as_ref().unwrap().input);
    }
    assert!(burnt[0] > burnt[1] && burnt[1] > burnt[2], "less under a better roof: {burnt:?}");
}

/// Households carry food home to a pantry of a couple of days, and eat
/// supper from it - while the stores have food to spare.
#[test]
fn households_keep_a_pantry() {
    let mut game = bare_game(27);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let houses: Vec<u16> = [150.0, 180.0, 330.0, 360.0].iter().map(|&x| game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap()).collect();
    // (A fire pit for their evenings: with none, the idle spend them at the
    // hall's stores and sup there - the hall's guards, out on their rounds,
    // were the ones who went home to the pantry till 2026-12-09.)
    game.place_built(pose(Kind::FirePit, 256.0, 150.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 3000);
    let pantry = |game: &Game, h: u16| Cargo::EDIBLE.iter().map(|&c| game.buildings[h as usize].as_ref().unwrap().goods[c as usize]).sum::<u32>();
    let (mut most, mut eaten) = (0, 0);
    let mut last: Vec<u32> = houses.iter().map(|&h| pantry(&game, h)).collect();
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        for (k, &h) in houses.iter().enumerate() {
            let now = pantry(&game, h);
            most = most.max(now);
            eaten += last[k].saturating_sub(now);
            last[k] = now;
        }
    }
    assert!(most > 0 && most <= PANTRY_DAYS * HOUSE_CAPACITY as u32, "pantries should fill, to at most their size ({most})");
    assert!(eaten > 0, "suppers should be eaten from the pantry");
    // With nothing to spare in the stores, nobody fills a pantry.
    let mut lean = bare_game(27);
    lean.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let h = lean.place_built(pose(Kind::House, 150.0, 200.0, 0.0, 1.0)).unwrap();
    for c in Cargo::EDIBLE {
        lean.set_stock(c, 0);
    }
    lean.set_stock(Cargo::Food, 20);
    run(&mut lean, 2 * DAY_TICKS);
    assert_eq!(pantry(&lean, h), 0, "no pantry is filled while food is short");
}

/// A farm founded in the middle of spring sows at once - before its pen is
/// fenced, and even with no wood in store for the posts - and harvests on
/// time; and a farm in the forest sows its first spring, felling as it goes
/// - the wood logged as the farm's, for its card.
#[test]
fn farms_sow_at_once() {
    let farm_at = |forest: bool| {
        let mut world = World::blank(512);
        if forest {
            for y in (150..360).step_by(3) {
                for x in (250..420).step_by(3) {
                    world.plant(x as f32, y as f32, 4.0);
                }
            }
        }
        let mut game = Game::with_world(world, 30);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
        }
        only_the_housed(&mut game);
        while game.clock.day() < SEASON_DAYS / 2 {
            game.tick();
        }
        let farm = game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
        game.add_settlers(12);
        only_the_housed(&mut game);
        game.set_stock(Cargo::Food, 3000);
        game.set_stock(Cargo::Wood, 0);
        (game, farm)
    };
    let (mut game, farm) = farm_at(false);
    let sweep = |game: &Game| {
        let s = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap();
        (s.sown, s.fenced)
    };
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!(sweep(&game), (FIELD_CAP, false), "a full field in two days, the pen waiting for wood");
    let mut reaped = false;
    while game.clock.season() < 2 {
        game.tick();
        reaped |= game.buildings[farm as usize].as_ref().unwrap().made[0] > 0;
    }
    assert!(reaped, "and the harvest is brought in");
    // In the forest - a tree every 3 px - each tree is felled as a forester
    // fells one, cut up and its wood carried to the barn (since 2026-11-26,
    // the owner: before, the crowns were cleared a patch at a time, and half
    // a field was sown in three days): slower, but it sows its first spring.
    let (mut game, farm) = farm_at(true);
    let trees = |g: &Game| (0..g.world.trees.len()).filter(|&c| g.world.standing(c).is_some()).count();
    let before = trees(&game);
    // (Nobody swings an axe where no tree stands: till 2026-11-28 a farm
    // hand sent at a tree behind the barn walked straight at it, stopped at
    // the barn's wall and felled nothing there, a whole felling long.)
    let mut at_nothing = 0;
    for _ in 0..8 * DAY_TICKS {
        game.tick();
        let w = &game.world;
        at_nothing += game.npcs.iter().filter(|n| n.job == farm && n.state == State::Chop && n.timer > 0 && (n.x - n.tx).hypot(n.y - n.ty) < 0.6 && w.tree_at_point(n.tx, n.ty).is_none() && w.trunk_at(n.tx, n.ty).is_none()).count();
    }
    assert!(at_nothing < DAY_TICKS as usize / 10, "farm hands felling at nothing: {at_nothing} ticks");
    let s = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap();
    assert!(s.crop < CATTLE && s.sown > FIELD_CAP / 8, "a farm in the forest sows its first spring ({} sown)", s.sown);
    assert!(trees(&game) + 40 < before, "trees felled, whole: {} of {before} left", trees(&game));
    // (The trees it fells are logged as the farm's wood, day by day, for
    // its card.)
    let b = game.buildings[farm as usize].as_ref().unwrap();
    let logged = (b.cleared_days.iter().sum::<u32>(), b.cleared_today);
    assert!(logged.0 + logged.1 > 100, "the farm's wood logged: {logged:?}");
}

/// A new mine in the forest: its miners first fell the trees where the horse
/// gin and its pen are to stand - wood for the village - and then dig.
#[test]
fn miners_clear_the_horse_gin_first() {
    let mut world = World::blank(512);
    for y in 200..320 {
        for x in 330..450 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    for y in (190..330).step_by(3) {
        for x in (300..460).step_by(3) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 31);
    game.autonomy = false;
    game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 390.5, 260.5, -1.0, 0.0)).unwrap();
    assert!(game.buildings[mine as usize].as_ref().unwrap().pose.tree_in_gin(&game.world).is_some(), "trees stand where the gin goes");
    game.npcs.clear();
    game.add_settlers(3);
    game.set_stock(Cargo::Food, 1000);
    game.set_stock(Cargo::Wood, 0);
    let mut dug_while_trees = false;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        let b = game.buildings[mine as usize].as_ref().unwrap();
        dug_while_trees |= !b.yard_clear && b.made[0] > 0;
    }
    let b = game.buildings[mine as usize].as_ref().unwrap();
    assert!(b.yard_clear && b.pose.tree_in_gin(&game.world).is_none(), "the gin and its pen are cleared");
    assert!(!dug_while_trees, "no digging before the clearing is done");
    assert!(b.made[0] > 0, "and then the digging starts");
    assert!(game.flow[Cargo::Wood as usize][0] > 0 || game.wood > 0, "the trees are wood for the village");
}

/// A horse farm clears its pen first, then breeds; each horse it can spare
/// goes to a mine short of its pair and stays there. The farm keeps its
/// breeding pair.
#[test]
fn horse_farms_deliver_horses_to_mines() {
    let mut world = World::blank(512);
    for y in 200..320 {
        for x in 330..450 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 32);
    game.autonomy = false;
    game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
    // (The trader on day 3, as it came before 2026-11-20: its settlers are
    // the hands that clear the mine's gin.)
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 390.5, 260.5, -1.0, 0.0)).unwrap();
    // Trees where the horse farm's pen will be.
    let stable_at = pose(Kind::Stable, 220.0, 380.0, 0.0, 1.0);
    let (px, py) = stable_at.world(ashenfort::sim::building::STABLE_PEN.0, ashenfort::sim::building::STABLE_PEN.1);
    for dy in (-15..=15).step_by(3) {
        for dx in (-15..=15).step_by(3) {
            game.world.plant(px + dx as f32, py + dy as f32, 3.0);
        }
    }
    let stable = game.place_built(stable_at).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 2000);
    game.set_stock(Cargo::Hay, 300);
    let (mut fewest, mut bred_before_clear, mut walked, mut longest) = (u8::MAX, false, false, 0.0f32);
    // (Each horse known by where it goes and where its path began: one
    // arriving and another setting out in the same tick are not one horse.)
    let mut was: Vec<(u16, Option<(f32, f32)>, f32, f32)> = Vec::new();
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        let s = game.buildings[stable as usize].as_ref().unwrap();
        fewest = fewest.min(s.horses);
        bred_before_clear |= !s.yard_clear && s.made[0] > 0;
        // A horse sent to the mine walks there, a step a tick.
        walked |= game.led.iter().any(|h| h.to == mine);
        for h in &game.led {
            if let Some(&(.., x, y)) = was.iter().find(|w| w.0 == h.to && w.1 == h.path.first().copied()) {
                longest = longest.max((h.x - x).hypot(h.y - y));
            }
        }
        was = game.led.iter().map(|h| (h.to, h.path.first().copied(), h.x, h.y)).collect();
    }
    assert!(walked && longest <= NPC_SPEED + 0.01, "horses walk to the mine (longest step {longest})");
    let (s, m) = (game.buildings[stable as usize].as_ref().unwrap(), game.buildings[mine as usize].as_ref().unwrap());
    assert!(s.yard_clear && !bred_before_clear, "the pen is cleared before any breeding");
    assert_eq!(m.horses as u32 + m.cart_away as u32, HORSES_PER_MINE + MINE_CART_HORSES, "the mine has its pair, and its cart horse");
    assert!(fewest >= STABLE_KEEPS, "the farm keeps its breeding pair (fewest {fewest})");
    // (At home, at the mine, with its cart - or on the road between.)
    assert_eq!(game.horses, s.horses as u32 + m.horses as u32 + m.cart_away as u32 + game.led.len() as u32, "every horse is somewhere");
}

/// Six houses or more out of every market's reach get a market of their
/// own, however few people the town has; five do not (the owner,
/// 2026-11-26: "an autobuild if market is not covering a house area").
#[test]
fn a_neighbourhood_of_six_houses_without_a_market_gets_one() {
    let found = |houses: usize| {
        let mut game = Game::with_world(World::blank(1024), 34);
        game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
        game.plan_by_hall();
        game.place_built(pose(Kind::Market, 200.0, 260.0, 0.0, 1.0)).unwrap();
        let far: Vec<(f32, f32)> = (0..houses).map(|k| (640.0 + (k % 3) as f32 * 30.0, 640.0 + (k / 3) as f32 * 70.0)).collect();
        for &(x, y) in &far {
            game.place_built(pose(Kind::House, x, y, 0.0, 1.0)).unwrap();
        }
        // (Beds enough besides, in houses by the hall's market - with the
        // beds kept ahead, HOUSE_BEDS_AHEAD - and no newcomers: no more
        // houses are founded.)
        for k in 0..8 {
            game.place_built(pose(Kind::House, 120.0 + k as f32 * 26.0, 330.0, 0.0, 1.0)).unwrap();
        }
        game.settlers_due = -1000.0;
        game.npcs.clear();
        game.add_settlers(8);
        game.set_stock(Cargo::Food, 5_000);
        game.set_stock(Cargo::Wood, 1_000);
        game.autonomy = true;
        // (Past the first days, which are the player's.)
        run(&mut game, (GRACE_DAYS + 1) * DAY_TICKS);
        game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Market).any(|b| far.iter().any(|h| (h.0 - b.pose.x).hypot(h.1 - b.pose.y) <= MARKET_REACH))
    };
    assert!(found(6), "six houses out of reach: a market among them, with only 8 people");
    assert!(!found(5), "five: none");
}

/// A market is a single stall minded by one; the villagers set them up one
/// by one, close among the houses - not in pairs side by side (the owner,
/// 2026-11-25) - till every house has one in reach (2026-11-26).
#[test]
fn villagers_set_up_market_stalls_one_by_one_among_the_houses() {
    let mut game = bare_game(34);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    let mut homes = Vec::new();
    for (k, x) in [140.0, 166.0, 192.0, 218.0, 294.0, 320.0, 346.0, 372.0].into_iter().enumerate() {
        let (dx, dy) = if k % 2 == 0 { (0.0, 1.0) } else { (0.26, 0.966) };
        game.place_built(pose(Kind::House, x, 330.0, dx, dy)).unwrap();
        game.place_built(pose(Kind::House, x, 400.0, 0.0, -1.0)).unwrap();
        homes.extend([(x, 330.0), (x, 400.0)]);
    }
    game.add_settlers(MARKET_PEOPLE as u32 + 10);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 1_000);
    game.autonomy = true;
    run(&mut game, 4 * DAY_TICKS);
    let stalls: Vec<&ashenfort::sim::building::Building> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Market).collect();
    let at: Vec<(f32, f32)> = stalls.iter().map(|b| (b.pose.x, b.pose.y)).collect();
    // (The houses set out here: more the villagers build later, fewer than
    // MARKET_UNSERVED out of reach, need none.)
    assert!(homes.iter().all(|h| at.iter().any(|p| (h.0 - p.0).hypot(h.1 - p.1) <= MARKET_REACH)), "every house with a market in reach: {at:?}");
    let paired = at.iter().any(|&p| at.iter().any(|&q| q != p && (q.0 - p.0).hypot(q.1 - p.1) < MARKET_SPACING));
    assert!(!paired, "none beside another: {at:?}");
    assert!(stalls.iter().all(|b| b.pose.parts().len() == 1 && Kind::Market.jobs() == 1), "a single stall, minded by one");
    assert!(at.iter().all(|p| homes.iter().any(|h| (h.0 - p.0).hypot(h.1 - p.1) < 45.0)), "close among the houses: {at:?}");
}

/// Nothing in the village teleports: from one tick to the next nobody -
/// villager, child, fisher, farmer, miner - moves further than a quick step.
/// (Someone going indoors, or coming out of a building, may appear at its
/// door: that is a few pixels at most.)
#[test]
fn nobody_teleports() {
    let mut world = World::blank(512);
    for y in 360..440 {
        for x in 60..460 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    for y in 60..140 {
        for x in 360..460 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 35);
    game.autonomy = false;
    game.world.nodes = vec![(410.5, 100.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 256.0, 230.0, 0.0, 1.0)).unwrap();
    for x in [140.0, 165.0, 190.0, 322.0, 347.0, 372.0] {
        game.place_built(pose(Kind::House, x, 180.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::House, x, 290.0, 0.0, -1.0)).unwrap();
    }
    game.place_built(pose(Kind::Dock, 256.0, 345.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::Farm, 100.0, 230.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Mine, 410.5, 100.5, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::FirePit, 256.0, 290.0, 0.0, 1.0)).unwrap();
    game.add_settlers(14);
    game.set_stock(Cargo::Food, 3000);
    game.set_stock(Cargo::Wood, 400);
    // Into the summer, so the farm reaps and the dock fishes.
    while game.clock.season() == 0 {
        game.tick();
    }
    let mut last: std::collections::HashMap<u32, (f32, f32, String)> = Default::default();
    let mut jumps = Vec::new();
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        for n in &game.npcs {
            let state = format!("{:?}", n.state);
            if let Some(&(x, y, ref was)) = last.get(&n.id) {
                let d = (n.x - x).hypot(n.y - y);
                if d > 6.0 && jumps.len() < 12 {
                    jumps.push(format!("{} {was}->{state} {d:.0} px from ({x:.0},{y:.0}) to ({:.0},{:.0})", n.id, n.x, n.y));
                }
            }
            last.insert(n.id, (n.x, n.y, state));
        }
    }
    assert!(jumps.is_empty(), "jumps: {jumps:#?}");
}

/// The dead come from the east the first raids, then from the south or the
/// north, and only then from any side.
#[test]
fn raids_come_from_the_east_first() {
    let mut game = Game::with_world(World::blank(4096), 46);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 2048.0, 2048.0, 0.0, 1.0)).unwrap();
    game.raids = true;
    // The map-wide way-field the dead come by is built in the background.
    while game.far.is_none() {
        game.tick();
    }
    let mut from = Vec::new();
    for k in 0..5 {
        // On to the morning of each raid.
        game.clock.tick = game.raid_day(k) as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 - 2;
        run(&mut game, 4);
        assert_eq!(game.raids_sent, k + 1);
        from.push(game.raid_from.unwrap());
        // (Not to be fought here: the dead are cleared away.)
        game.skeletons.clear();
    }
    let (cx, cy) = (2048.0, 2048.0);
    for (k, &(x, y)) in from.iter().enumerate() {
        let (dx, dy) = (x - cx, y - cy);
        if (k as u32) < RAIDS_EAST {
            assert!(dx > dy.abs(), "raid {k} from the east: {:?}", (dx, dy));
        } else if (k as u32) < RAIDS_SIDES {
            assert!(dy.abs() > dx.abs(), "raid {k} from the south or north: {:?}", (dx, dy));
        }
    }
}

/// On a walled map the dead come by its ways in: in the valley always from
/// the east, the old road's side never; through the passes, the eastmost
/// for the first raids, the next for those after, then any of them.
#[test]
fn on_a_walled_map_the_dead_come_by_its_ways_in() {
    for layout in [Layout::Valley, Layout::Passes] {
        let mut game = Game::start(&Setup { layout, ..Setup::plain(2048, 5) });
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
        while game.far.is_none() {
            game.tick();
        }
        let ways = game.world.raid_ways.clone();
        // (A valley: its mouth, one or two side gorges and the one through its
        // north or south edge, all in the east.)
        assert!(if layout == Layout::Valley { (3..=4).contains(&ways.len()) } else { ways.len() == 3 }, "{layout:?}: {ways:?}");
        // The way in a raid started nearest, and how far from it.
        let by = |(x, y): (f32, f32)| ways.iter().map(|w| (w.0 - x).hypot(w.1 - y)).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        for k in 0..8 {
            game.clock.tick = game.raid_day(k) as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 - 2;
            run(&mut game, 4);
            assert_eq!(game.raids_sent, k + 1, "{layout:?}: raid {k} came");
            let from = game.raid_from.unwrap();
            let (way, off) = by(from);
            assert!(off < 500.0, "{layout:?}: raid {k} rose at {from:?}, {off:.0} px from the nearest way in");
            if layout == Layout::Valley {
                assert!(from.0 > 2048.0 * 0.75, "raid {k} from the east end of the valley: {from:?}");
            } else if k < RAIDS_SIDES {
                assert_eq!(way, if k < RAIDS_EAST { 0 } else { 1 }, "raid {k} by the passes in turn: {from:?}");
            }
            game.skeletons.clear();
        }
    }
}

/// A company keeps its order. Holding, it does not move off its ground for
/// the dead; on guard it goes out against the dead within 500 px of its
/// post, not further, and comes back; attacking, it goes out after the dead
/// anywhere, and when none are left holds where it stands. Sent home, its
/// soldiers go in; ordered out again, they meet at the rally point.
#[test]
fn a_company_keeps_its_order() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    use ashenfort::sim::war::{Duty, Order};
    let setup = || {
        let mut game = Game::with_world(World::blank(2048), 47);
        game.autonomy = false;
        game.camping = false;
        game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
        for y in [960.0, 990.0, 1060.0, 1090.0] {
            game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
        }
        let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
        game.add_settlers(16);
        game.set_stock(Cargo::Food, 2_000);
        for c in [Cargo::Swords, Cargo::Shields] {
            game.put(g, c, 20);
        }
        game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
        game.apply(Command::Hire(g, 6, Arm::Sword)).unwrap();
        run(&mut game, DAY_TICKS / 2);
        let id = game.companies[0].id;
        (game, id)
    };
    let anchor = |game: &Game| game.companies[0].anchor;
    let (mut game, c) = setup();
    assert_eq!(game.soldiers.len(), 6);
    let at = anchor(&game);
    assert!((at.0 - 900.0).hypot(at.1 - 1024.0) < 4.0, "at the rally point: {at:?}");
    let dead = |game: &mut Game, x: f32| {
        game.skeletons.clear();
        game.skeletons.push(Skeleton { id: 0, x, y: 1024.0, hp: 99, wait: u16::MAX, prey: Prey::None, reached: false, aim: u16::MAX, look: (x, 1024.0), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    };
    // Holding: the dead 200 px off are faced, not gone out against.
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    dead(&mut game, 1100.0);
    run(&mut game, 300);
    assert!((anchor(&game).0 - 900.0).abs() < 4.0, "holding, they stay");
    // Guard: the dead 700 px off are let be; 300 px off and coming at its
    // post, waited for there (since 2026-11-29, the owner's: before, gone
    // out against); 300 px off and passing to the side, cut off on their
    // way; gone, back to the post.
    game.apply(Command::Order(c, Order::Guard)).unwrap();
    dead(&mut game, 1600.0);
    run(&mut game, 300);
    assert!((anchor(&game).0 - 900.0).abs() < 4.0, "guard: too far to go out");
    dead(&mut game, 1200.0);
    run(&mut game, 300);
    assert!((anchor(&game).0 - 900.0).hypot(anchor(&game).1 - 1024.0) < 4.0, "guard: the dead coming at the post waited for there: {:?}", anchor(&game));
    dead(&mut game, 1200.0);
    (game.skeletons[0].y, game.skeletons[0].look) = (1400.0, (1200.0, 1400.0));
    run(&mut game, 300);
    // (Their way ends at the town's edge, 170 px round the garrison's door:
    // the nearest it comes to the post, 50 px south-west of it.)
    assert!(anchor(&game).1 > 1050.0 && (anchor(&game).0 - 900.0).hypot(anchor(&game).1 - 1024.0) > 30.0, "guard: the dead passing to the side cut off on their way: {:?}", anchor(&game));
    game.skeletons.clear();
    run(&mut game, 600);
    assert!((anchor(&game).0 - 900.0).hypot(anchor(&game).1 - 1024.0) < 3.0, "guard: back to the post");
    // Home: in; and out again to the rally point.
    game.apply(Command::Home(c)).unwrap();
    run(&mut game, 600);
    assert!(!game.companies[0].formed && game.soldiers.iter().all(|s| s.duty == Duty::Garrison), "sent home, they go in");
    game.apply(Command::Order(c, Order::Guard)).unwrap();
    run(&mut game, 600);
    assert!(game.soldiers.iter().all(|s| s.duty == Duty::Line && (s.x - 900.0).hypot(s.y - 1024.0) < 20.0), "called out, they meet at the rally point");
    // Attack: ordered with none of the dead about, it stays an attack;
    // then out against them anywhere; none left, they stand where they
    // are, still on attack.
    let (mut game, c) = setup();
    game.apply(Command::Order(c, Order::Attack)).unwrap();
    run(&mut game, 100);
    assert_eq!(game.companies[0].order, Order::Attack, "no dead about: still on attack");
    dead(&mut game, 1700.0);
    run(&mut game, 300);
    assert!(anchor(&game).0 > 950.0, "attack: out against the dead anywhere");
    game.skeletons.clear();
    run(&mut game, 20);
    let co = &game.companies[0];
    assert!(co.order == Order::Attack && (co.post.0 - co.anchor.0).abs() < 1.0 && co.post.0 > 950.0, "none left: they stand where they are, still on attack");
    // Moved: to the point given.
    game.apply(Command::Move(c, (800.0, 1100.0))).unwrap();
    run(&mut game, 600);
    assert!((anchor(&game).0 - 800.0).hypot(anchor(&game).1 - 1100.0) < 3.0, "moved where they were sent");
}

/// A company sent somewhere goes there (the owner, 2026-11-26: raiders on
/// guard rode on after flyers over a lake instead): on guard, with one of
/// the dead in its reach off to the side of the way, it marches to the
/// point, its swordsmen keeping their places; there, on guard again, it
/// goes out after it.
#[test]
fn a_company_sent_somewhere_goes_there_first() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Order;
    let mut game = Game::with_world(World::blank(2048), 47);
    (game.autonomy, game.camping) = (false, false);
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, 6, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    let c = game.companies[0].id;
    game.apply(Command::Order(c, Order::Guard)).unwrap();
    run(&mut game, 50);
    let (post, foe) = ((1250.0, 1024.0), (1150.0, 1250.0));
    let mut dead = Skeleton::new(0, foe.0, foe.1, DeadKind::Skeleton);
    (dead.hp, dead.wait) = (99, u16::MAX);
    game.skeletons.push(dead);
    game.apply(Command::Move(c, post)).unwrap();
    let mut there = None;
    for t in 0..900 {
        game.tick();
        game.skeletons[0].hp = 99;
        let a = game.companies[0].anchor;
        assert!((a.1 - 1024.0).abs() < 4.0, "straight on to the point, not off after the dead: {a:?} at tick {t}");
        if (a.0 - post.0).hypot(a.1 - post.1) < 3.0 {
            there = Some(t);
            break;
        }
    }
    assert!(there.is_some(), "at the point it was sent to");
    run(&mut game, 300);
    // (Nearer the dead than the point is - where it has walked to by then,
    // on its way to the town: since 2026-12-02 the dead walk at 0.5, and
    // it was no longer near where it rose.)
    let (a, d) = (game.companies[0].anchor, (game.skeletons[0].x, game.skeletons[0].y));
    assert!((a.0 - d.0).hypot(a.1 - d.1) < (post.0 - d.0).hypot(post.1 - d.1) - 20.0, "there, on guard again: out after the dead: {a:?}, the dead at {d:?}");
}

/// A right click on one of the dead sends the picked companies against its
/// army (the owner, 2026-12-02): the dead linked to it by gaps of ARMY_LINK
/// or less, not one standing off to the side. A company on hold goes out
/// after them, its flag on one of them and moving on to the nearest within
/// ARMY_LINK as each falls; with none of the army that near - all down, or
/// the last walked off - it holds where it stands, its flag there, and the
/// one off to the side is left alone.
#[test]
fn a_company_attacks_the_enemy_army_clicked() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Order;
    let mut game = Game::with_world(World::blank(2048), 47);
    (game.autonomy, game.camping) = (false, false);
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, 6, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    let c = game.companies[0].id;
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    run(&mut game, 50);
    // Three in a file 8 px apart, 300 px off; one alone 300 px to the side.
    for (id, x, y) in [(1, 1200.0, 1024.0), (2, 1208.0, 1024.0), (3, 1216.0, 1024.0), (4, 900.0, 1324.0)] {
        let mut d = Skeleton::new(id, x, y, DeadKind::Skeleton);
        (d.hp, d.wait) = (1, u16::MAX);
        game.skeletons.push(d);
    }
    let mut army = game.army_of(2);
    army.sort();
    assert_eq!(army, vec![1, 2, 3], "the army: those linked by gaps of {ARMY_LINK} px");
    game.apply(Command::Target(c, 1)).unwrap();
    let mut flags = Vec::new();
    for _ in 0..1_500 {
        // (They stay where they are put; the third, of the army when it
        // was clicked, walks 100 px off from the other two.)
        for d in game.skeletons.iter_mut() {
            d.wait = u16::MAX;
            match d.id {
                3 => (d.x, d.y) = (1316.0, 1024.0),
                4 => (d.x, d.y) = (900.0, 1324.0),
                _ => {}
            }
        }
        game.tick();
        let co = &game.companies[0];
        if !co.hunt.is_empty() && flags.last() != Some(&co.hunted) {
            flags.push(co.hunted);
        }
        if co.hunt.is_empty() {
            break;
        }
    }
    let co = &game.companies[0];
    assert!(co.hunt.is_empty(), "the hunt is over");
    let mut left: Vec<u32> = game.skeletons.iter().map(|d| d.id).collect();
    left.sort();
    assert_eq!(left, vec![3, 4], "the two near each other down; the one walked off and the one to the side left");
    assert_eq!(flags, vec![1, 2], "the flag on the one clicked, then on to the nearest within {ARMY_LINK} px");
    assert!(co.order == Order::Hold && (co.post.0 - co.anchor.0).hypot(co.post.1 - co.anchor.1) < 1.0 && co.anchor.0 > 1100.0, "it holds where it stands: {:?} {:?}", co.post, co.anchor);
    // A move calls the hunt off.
    game.apply(Command::Target(c, 4)).unwrap();
    assert!(!game.companies[0].hunt.is_empty());
    game.apply(Command::Move(c, (1000.0, 1024.0))).unwrap();
    assert!(game.companies[0].hunt.is_empty(), "a move calls the hunt off");
}

/// A company keeps together (the owner, 2026-11-26): on the march, a
/// soldier pulled 40 px back from their place hurries CATCH_UP faster while
/// the company eases to STRAGGLE_PACE - back in place within 80 ticks (some
/// 120 at the plain paces) - and once all are in, it marches at full pace.
#[test]
fn a_company_waits_for_its_stragglers() {
    let mut game = Game::with_world(World::blank(2048), 47);
    (game.autonomy, game.camping) = (false, false);
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, 6, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    let c = game.companies[0].id;
    game.apply(Command::Move(c, (1500.0, 1024.0))).unwrap();
    run(&mut game, 60);
    let anchor = |game: &Game| game.companies[0].anchor.0;
    let laggard = game.companies[0].members[0];
    let s = game.soldiers.iter_mut().find(|s| s.id == laggard).unwrap();
    s.x -= 40.0;
    let from = anchor(&game);
    run(&mut game, 20);
    let eased = anchor(&game) - from;
    let full = 20.0 * SOLDIER_SPEED * COMPANY_PACE;
    assert!(eased < full * (STRAGGLE_PACE + 1.0) / 2.0, "the company eases while one lags: {eased:.1} of {full:.1} px");
    // (Six swordsmen stand in one rank: each one's place is level with the
    // middle of the front line, across the way they march.)
    let mut ticks = 20;
    while game.soldiers.iter().find(|s| s.id == laggard).unwrap().x < anchor(&game) - STRAGGLE && ticks < 200 {
        run(&mut game, 1);
        ticks += 1;
    }
    assert!(ticks < 80, "caught up in {ticks} ticks");
    let from = anchor(&game);
    run(&mut game, 40);
    assert!(anchor(&game) - from > 40.0 * SOLDIER_SPEED * COMPANY_PACE * (STRAGGLE_PACE + 1.0) / 2.0, "all in: on at full pace");
}

/// A swordsmen's and a bowmen's company out at two posts, joined: one
/// company of both, the swordsmen in front and the bowmen behind, at the
/// first one's post. A company that has lost soldiers is not filled again
/// until it is rehired; rehired, it fills back to the size it was raised to.
#[test]
fn companies_join_and_fill_again() {
    use ashenfort::sim::war::Duty;
    let mut game = Game::with_world(World::blank(1024), 49);
    game.autonomy = false;
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 400.0, 512.0, 0.0, 1.0)).unwrap();
    for y in [450.0, 480.0, 550.0, 580.0] {
        game.place_built(pose(Kind::House, 340.0, y, 1.0, 0.0)).unwrap();
    }
    let swords = game.place_built(pose(Kind::Garrison, 480.0, 470.0, -1.0, 0.0)).unwrap();
    let bows = game.place_built(pose(Kind::Garrison, 480.0, 560.0, -1.0, 0.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 3_000);
    for (g, c, n) in [(swords, Cargo::Swords, 20), (swords, Cargo::Shields, 20), (bows, Cargo::Bows, 20), (bows, Cargo::Arrows, 40)] {
        game.put(g, c, n);
    }
    game.apply(Command::Rally(swords, Some((620.0, 470.0)))).unwrap();
    game.apply(Command::Rally(bows, Some((620.0, 600.0)))).unwrap();
    game.apply(Command::Hire(swords, 5, Arm::Sword)).unwrap();
    game.apply(Command::Hire(bows, 5, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.soldiers.len(), 10);
    let (a, b) = (game.companies[0].id, game.companies[1].id);
    game.apply(Command::Join(a, b)).unwrap();
    assert_eq!(game.companies.len(), 1, "one company");
    let c = &game.companies[0];
    assert!(c.id == a && c.members.len() == 10 && c.size == 10, "of both: {} of {}", c.members.len(), c.size);
    assert!(game.soldiers.iter().all(|s| s.company == a), "every soldier in it");
    run(&mut game, 600);
    let c = &game.companies[0];
    assert!((c.anchor.0 - 620.0).hypot(c.anchor.1 - 470.0) < 3.0, "at the first one's post");
    for (p, id) in c.members.iter().enumerate() {
        let s = game.soldiers.iter().find(|s| s.id == *id).unwrap();
        let at = game.place_in(0, p);
        assert!(s.duty == Duty::Line && (s.x - at.0).hypot(s.y - at.1) < 3.0, "{:?} {id} in its place {at:?}: ({:.0},{:.0})", s.arm, s.x, s.y);
        assert_eq!(s.arm.front(), p < 5, "the swordsmen in front, the bowmen behind");
    }
    // Three lost: replacements join by themselves (since 2026-11-24, the
    // owner's; till then not till rehired).
    for _ in 0..3 {
        let s = game.soldiers.pop().unwrap();
        game.buildings[s.garrison as usize].as_mut().unwrap().residents -= 1;
    }
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.companies[0].members.len(), 10, "back to its size, replacements joined");
    assert!(game.apply(Command::Rehire(a)).is_err(), "at full strength");
}

/// A company standing out at its post pitches a field camp at nightfall;
/// haulers keep it in food and water, which the soldiers live on - with
/// none there, nor food at their garrison, they eat and drink from the
/// town's stores; sent home, the camp is struck - its kitchen tent kept for
/// some days for a company to move into, then taken down.
#[test]
fn stationed_soldiers_camp_and_are_supplied() {
    let mut game = Game::with_world(World::blank(1024), 48);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 400.0, 512.0, 0.0, 1.0)).unwrap();
    for y in [450.0, 480.0, 550.0, 580.0] {
        game.place_built(pose(Kind::House, 340.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 480.0, 512.0, -1.0, 0.0)).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((680.0, 512.0)))).unwrap();
    game.apply(Command::Hire(g, 5, Arm::Sword)).unwrap();
    let camp = |game: &Game| game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::FieldCamp));
    let mut pitched = None;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        if pitched.is_none() && let Some(c) = camp(&game) {
            let (wake, evening, _) = game.clock.schedule();
            let t = game.clock.day_frac();
            assert!(t >= evening || t < wake, "the camp is pitched between nightfall and morning");
            pitched = Some(c);
        }
    }
    let c = pitched.expect("a kitchen tent should have been pitched") as u16;
    let b = game.buildings[c as usize].as_ref().unwrap();
    assert!((b.pose.x - 680.0).hypot(b.pose.y - 512.0) < CAMP_REACH + 40.0, "near the rally point");
    assert!(game.soldiers.iter().all(|s| s.hunger == 0), "the soldiers fed from the camp: {:?}", game.soldiers.iter().map(|s| s.hunger).collect::<Vec<_>>());
    // The kitchen tent and the garrison run dry of food at each midnight's
    // meal: they eat from the town's stores
    // and do not starve beside them.
    for _ in 0..STARVE_DAYS as u32 + 1 {
        while (game.clock.tick + 1) % DAY_TICKS as u64 != 0 {
            game.tick();
        }
        for b in game.buildings.iter_mut().flatten().filter(|b| matches!(b.kind(), Kind::FieldCamp | Kind::Garrison)) {
            for k in ashenfort::sim::npc::MEALS {
                b.goods[k as usize] = 0;
            }
        }
        run(&mut game, 2);
    }
    assert!(game.soldiers.len() == 5 && game.soldiers.iter().all(|s| s.hunger == 0), "nothing at the camp, still fed: {:?}", game.soldiers.iter().map(|s| s.hunger).collect::<Vec<_>>());
    game.apply(Command::Home(game.companies[0].id)).unwrap();
    run(&mut game, DAY_TICKS);
    let tents = game.war_camps.iter().any(|k| k.standing());
    assert!(!tents && camp(&game).is_some(), "sent home, the tents struck; the kitchen tent kept for a company to move into");
    run(&mut game, DAY_TICKS * (CAMP_ROT_DAYS + CAMP_LEFT_DAYS));
    let standing = game.war_camps.iter().any(|k| k.pieces.iter().any(|p| p.built.is_some()));
    assert!(camp(&game).is_none() && !standing, "and once it has rotted, emptied and taken down");
}

/// With the stand-in for the player on, a village nobody plays raises a
/// garrison and its levy, and puts down its first raid.
#[test]
fn a_stand_in_defends_a_village_nobody_plays() {
    let mut game = Game::with_world(World::blank(2048), 50);
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    game.autonomy = true;
    game.stand_in = true;
    game.raids = true;
    // A forester, a smelter and a fletcher, as a played town has: what the
    // smiths' and the garrison's locks ask for (`Kind::requires`).
    game.place_built(pose(Kind::Woodcutter, 1300.0, 1024.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Smelter, 750.0, 1024.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Arrowsmith, 1024.0, 1300.0, 0.0, -1.0)).unwrap();
    game.add_settlers(70);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 2_000);
    game.set_stock(Cargo::Stone, 200);
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Bows, Cargo::Arrows] {
        game.set_stock(c, 40);
    }
    // Until the stand-in has raised a dozen soldiers; then on to the morning
    // of the first raid, and through that day.
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        if game.soldiers.len() >= 12 {
            break;
        }
    }
    assert!(game.soldiers.len() >= 12, "the stand-in should have raised soldiers ({})", game.soldiers.len());
    game.clock.tick = game.first_raid() as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 - 2;
    run(&mut game, 4);
    assert!(game.raids_sent >= 1, "the first raid should have come");
    run(&mut game, DAY_TICKS);
    assert!(game.slain >= 4, "the soldiers should put the first raid down ({} slain, {} still about)", game.slain, game.skeletons.len());
}

/// With no horse farm, a horse brought in goes to a farm while its pen has
/// room for FARM_HORSES, walking there; beyond that, to the town hall.
#[test]
fn farms_keep_two_spare_horses() {
    let mut game = bare_game(51);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Farm, 380.0, 256.0, -1.0, 0.0)).unwrap();
    for _ in 0..4 {
        game.stable_horse((256.0, 300.0));
    }
    assert!(game.led.len() == 4, "the horses are led, not set down");
    run(&mut game, 600);
    let held = |i: u16| game.buildings[i as usize].as_ref().unwrap().horses;
    assert_eq!(held(farm), FARM_HORSES, "the farm keeps two");
    assert_eq!(held(hall), 4 - FARM_HORSES, "the rest at the hall");
}






/// A building placed mirrored stands mirrored side to side - its barn,
/// its door's surroundings, all on the other side.
#[test]
fn flipped_buildings_stand_mirrored() {
    let mut game = bare_game(55);
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    let plain = pose(Kind::Stable, 150.0, 200.0, 0.0, 1.0);
    let flipped = Pose { mirror: true, ..pose(Kind::Stable, 350.0, 200.0, 0.0, 1.0) };
    game.place_built(plain).unwrap();
    game.place_built(flipped).unwrap();
    let cover = |game: &Game, (x, y): (f32, f32)| game.world.cover[game.world.idx(x as usize, y as usize)];
    // The barn (the second part, 21 px to the side): on opposite sides.
    let side = |p: &Pose, u: f32| Pose { mirror: false, ..*p }.world(u, -3.0);
    assert!(stands_up(cover(&game, side(&plain, 21.0))) && !stands_up(cover(&game, side(&plain, -21.0))));
    assert!(stands_up(cover(&game, side(&flipped, -21.0))) && !stands_up(cover(&game, side(&flipped, 21.0))));
}

/// The dead hurry out of sight only far from every building, not just far
/// from the hall (the owner, 2026-11-25: a raid "spawned directly in my
/// settalment" - his houses stood 1,960 px from the hall, and the dead,
/// still "far off", hurried up to them in a few game minutes).
#[test]
fn the_dead_walk_the_last_of_the_way_to_a_town_grown_far_from_its_hall() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = Game::with_world(World::blank(2048), 61);
    game.autonomy = false;
    game.settlers_due = -1000.0;
    game.place_built(pose(Kind::TownHall, 200.5, 1024.5, 1.0, 0.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 1700.5, 1024.5, 1.0, 0.0)).unwrap();
    for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
        game.tick();
    }
    let at = game.buildings[house as usize].as_ref().unwrap().pose;
    game.skeletons.push(Skeleton::new(1, 2040.0, 1024.0, DeadKind::Skeleton));
    run(&mut game, 300);
    let s = &game.skeletons[0];
    let off = (s.x - at.x).hypot(s.y - at.y);
    assert!(off > 150.0, "walked, not hurried, toward the house: {off:.0} px from it after 300 ticks");
}

/// A fire pit, a ring of stones, costs 5 stone and no wood (the owner,
/// 2026-11-27); a site of one is built with the stone brought, and stone
/// left on it carried back to a store - nothing leaves the count.
#[test]
fn a_fire_pit_is_built_of_stone() {
    assert_eq!((Kind::FirePit.stone_cost(), Kind::FirePit.wood_cost()), (5, 0));
    let mut game = bare_game(9);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 0);
    game.set_stock(Cargo::Stone, 30);
    // (No road stone: what is left is what the pit took.)
    let pit = game.place(pose(Kind::FirePit, 300.0, 256.0, 0.0, 1.0)).unwrap();
    run(&mut game, DAY_TICKS);
    assert!(game.buildings[pit as usize].as_ref().is_some_and(|b| b.built), "built with stone and no wood");
    assert_eq!(game.count(Cargo::Stone), 25, "its five stone used, any brought over carried back");
}

/// A new town has no stone, and while the stores hold under STONE_KEEP a
/// stone comes before any other odd job - but for a few at a time, not
/// everyone (the owner, 2026-11-27: "make sure that not everyone runs for
/// the stones in the beginning of the game"). Over the first two days on
/// a generated map: never more than STONE_HANDS out for stones (and
/// the one the town sends, `cut_stone`), some always, and stone comes in.
#[test]
fn not_everyone_runs_for_the_stones_at_the_start() {
    let mut game = Game::new(2048, 1);
    game.stand_in = true;
    game.place(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).expect("the town hall");
    let (mut most, mut ever, mut idle_most) = (0usize, false, 0usize);
    for t in 0..2 * DAY_TICKS {
        game.tick();
        if t % 10 != 0 {
            continue;
        }
        let out = game.npcs.iter().filter(|n| matches!(n.state, State::ToStones | State::Stones) && n.site == NONE).count();
        most = most.max(out);
        ever |= out > 0;
        idle_most = idle_most.max(game.npcs.len());
    }
    assert!(ever, "someone went for stones");
    assert!(most <= STONE_HANDS as usize + 1, "at most {} out for stones at once: {most} of up to {idle_most}", STONE_HANDS + 1);
    assert!(game.count(Cargo::Stone) > 0, "stone came in: {}", game.count(Cargo::Stone));
}

/// A raid whose stragglers are stuck - two on an island in a pond, where
/// the dead's way leads nowhere - goes on without them: those ahead do not
/// hold for them for good (the owner's save, 2026-11-26: two skeletons in
/// a lake's corner held eight and a giant a whole day).
#[test]
fn a_raid_does_not_wait_for_its_stuck() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut world = World::blank(2048);
    // (A pond's ring round an island at (1024, 560).)
    for y in 480..640usize {
        for x in 944..1104usize {
            let d = (x as f32 - 1024.0).hypot(y as f32 - 560.0);
            if (30.0..70.0).contains(&d) {
                world.ground[y * 2048 + x] = G_DEEP;
            }
        }
    }
    let mut game = Game::with_world(world, 61);
    game.autonomy = false;
    game.settlers_due = -1000.0;
    let hall = game.place_built(pose(Kind::TownHall, 1024.5, 1600.5, 0.0, -1.0)).unwrap();
    for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
        game.tick();
    }
    let at = game.buildings[hall as usize].as_ref().unwrap().pose;
    // The two stuck the last of the array, the rest before them.
    let mut ids = Vec::new();
    for k in 0..20u32 {
        game.skeletons.push(Skeleton::new(k, 990.0 + (k % 5) as f32 * 16.0, 680.0 + (k / 5) as f32 * 8.0, DeadKind::Skeleton));
        ids.push(k);
    }
    for k in 20..22u32 {
        game.skeletons.push(Skeleton::new(k, 1018.0 + (k - 20) as f32 * 12.0, 560.0, DeadKind::Skeleton));
        ids.push(k);
    }
    game.array_raid(1, &ids);
    run(&mut game, DAY_TICKS);
    let near = game.skeletons.iter().filter(|s| s.id < 20 && (s.x - at.x).hypot(s.y - at.y) < 400.0).count();
    assert!(near >= 15, "the raid came on without its stuck: {near} of 20 near the town after a day");
}

/// A raid's hounds hunt about it (the owner, 2026-12-01: "make the enemy
/// hounds follow the skeletons, make them hunt around the army it
/// follows"; till then they ran on ahead): on the march every hound keeps
/// within HOUND_LEASH of the raid's middle - never on ahead to the town -
/// going round it; its raid fallen, it runs free on to the town.
#[test]
fn a_raids_hounds_hunt_about_it() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = Game::with_world(World::blank(2048), 61);
    game.autonomy = false;
    game.settlers_due = -1000.0;
    let hall = game.place_built(pose(Kind::TownHall, 1024.5, 1600.5, 0.0, -1.0)).unwrap();
    for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
        game.tick();
    }
    let at = game.buildings[hall as usize].as_ref().unwrap().pose;
    let mut ids = Vec::new();
    for k in 0..20u32 {
        game.skeletons.push(Skeleton::new(k, 1000.0 + (k % 5) as f32 * 8.0, 600.0 + (k / 5) as f32 * 8.0, DeadKind::Skeleton));
        ids.push(k);
    }
    for k in 50..53u32 {
        game.skeletons.push(Skeleton::new(k, 1020.0 + (k - 50) as f32 * 6.0, 650.0, DeadKind::Hound));
        ids.push(k);
    }
    game.array_raid(1, &ids);
    let hounds = |g: &Game| g.skeletons.iter().filter(|s| s.kind == DeadKind::Hound).map(|s| (s.id, s.x, s.y)).collect::<Vec<_>>();
    let middle = |g: &Game| {
        let w: Vec<&Skeleton> = g.skeletons.iter().filter(|s| s.kind != DeadKind::Hound).collect();
        let n = w.len() as f32;
        (w.iter().map(|s| s.x).sum::<f32>() / n, w.iter().map(|s| s.y).sum::<f32>() / n)
    };
    // (Which quarters round the middle each hound has been in.)
    let mut quarters = [[false; 4]; 3];
    for t in 0..DAY_TICKS {
        game.tick();
        if game.musters.first().is_none_or(|m| m.storm.is_some()) {
            break;
        }
        let (cx, cy) = middle(&game);
        for (id, x, y) in hounds(&game).into_iter().filter(|_| t >= 60) {
            let d = (x - cx).hypot(y - cy);
            assert!(d < HOUND_LEASH + 30.0, "tick {t}: hound {id} {d:.0} px from its raid's middle");
            quarters[(id - 50) as usize][(x > cx) as usize * 2 + (y > cy) as usize] = true;
        }
    }
    assert!(quarters.iter().all(|q| q.iter().filter(|&&b| b).count() >= 3), "each hound round its raid: {quarters:?}");
    // Its raid gone, a hound runs free: on to the town.
    game.skeletons.retain(|s| s.kind == DeadKind::Hound);
    let from = hounds(&game).iter().map(|&(_, x, y)| (x - at.x).hypot(y - at.y)).fold(f32::MAX, f32::min);
    run(&mut game, DAY_TICKS / 4);
    let now = hounds(&game).iter().map(|&(_, x, y)| (x - at.x).hypot(y - at.y)).fold(f32::MAX, f32::min);
    assert!(now < 250.0 && now < from, "on to the town: {from:.0} px from the hall, then {now:.0}");
}

/// Every tower and engine is one of the works the dead's way leads to and a
/// raid halts short of: 100 px from one, the town is under 100 px off by
/// their measure, not as far as the hall (the thunder mortar was not, till
/// 2026-12-05).
#[test]
fn the_dead_count_every_tower_among_the_works() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    for kind in [Kind::Tower, Kind::Ballista, Kind::CannonTower, Kind::MageTower, Kind::ThunderMortar] {
        let mut game = Game::with_world(World::blank(2048), 61);
        game.autonomy = false;
        game.settlers_due = -1000.0;
        game.place_built(pose(Kind::TownHall, 1024.5, 1600.5, 0.0, -1.0)).unwrap();
        game.place_built(pose(kind, 1024.5, 1250.5, 0.0, -1.0)).unwrap();
        game.skeletons.push(Skeleton::new(1, 1024.0, 400.0, DeadKind::Skeleton));
        run(&mut game, 400);
        let off = game.tide.as_ref().and_then(|t| t.near_at(1024.0, 1150.0)).expect("the dead's way");
        assert!(off < 100.0, "{}: the town {off} px off", kind.name());
    }
}

/// A raid comes on arrayed: spread across a broad front, halting short of
/// the town - out of a tower's bowshot - till it is gathered, then storming
/// together: the skeletons first, at their giant's pace, and the giant
/// behind them - at the town's first building after the first of them and
/// no more than 700 ticks later (to the nearest of the town, by the tide's
/// measure, since 2026-11-29 - not to the hall's middle; and the giant
/// behind, not with the first, since later that day: the owner's "high end
/// units should not go first" and "the skeletons can keep the same speed
/// as the giants stay with them while getting closer". Five ranks, the
/// giant's own and RAID_AFTER ticks' walk are some 400 ticks at its pace).
/// (Until 2026-11-25 the dead came in a file and were shot down a few at a
/// time: the owner's "spread out, hold together, and try to engage
/// together".)
#[test]
fn a_raid_gathers_out_of_bowshot_and_storms_together() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = Game::with_world(World::blank(2048), 61);
    game.autonomy = false;
    // (No newcomers: their tents would be the town's edge.)
    game.settlers_due = -1000.0;
    let hall = game.place_built(pose(Kind::TownHall, 1024.5, 1600.5, 0.0, -1.0)).unwrap();
    // (Set for the 50 settlers a town hall brought till 2026-11-26.)
    game.add_settlers(50 - START_SETTLERS);
    for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
        game.tick();
    }
    let at = game.buildings[hall as usize].as_ref().unwrap().pose;
    let mut ids = Vec::new();
    for k in 0..60u32 {
        game.skeletons.push(Skeleton::new(k, 1000.0 + (k % 8) as f32 * 6.0, 700.0 + (k / 8) as f32 * 6.0, DeadKind::Skeleton));
        ids.push(k);
    }
    game.skeletons.push(Skeleton::new(99, 1024.0, 640.0, DeadKind::Giant));
    ids.push(99);
    game.array_raid(1, &ids);
    let off = |s: &Skeleton| (s.x - at.x).hypot(s.y - at.y);
    // (How far one of them is from the nearest of the town's buildings.)
    let short = |g: &Game, s: &Skeleton| g.tide.as_ref().and_then(|t| t.near_at(s.x, s.y)).unwrap_or(f32::MAX);
    let (mut nearest, mut width, mut horn) = (f32::MAX, 0.0f32, None);
    let (mut first_in, mut giant_in, mut came) = (None, None, (0.0f32, 0.0f32));
    for t in 0..(3 * DAY_TICKS) {
        game.tick();
        let storm = game.musters.first().and_then(|m| m.storm);
        if horn.is_none() && storm.is_some() {
            horn = Some(t);
            let xs: Vec<f32> = game.skeletons.iter().filter(|s| !s.giant()).map(|s| s.x).collect();
            width = xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min);
        }
        if horn.is_none() {
            nearest = game.skeletons.iter().map(off).fold(nearest, f32::min);
        }
        // (Where the first of them came to the town: since 2026-11-29 they
        // tear down what they come to - siege-plan.md, B - and what the
        // first stood at is gone before the giant is up; it is at the
        // town when it is where they came to it.)
        if first_in.is_none() {
            if let Some(s) = game.skeletons.iter().find(|s| !s.giant() && short(&game, s) < 24.0) {
                (first_in, came) = (Some(t), (s.x, s.y));
            }
        }
        if giant_in.is_none() && first_in.is_some() && game.skeletons.iter().any(|s| s.giant() && (s.x - came.0).hypot(s.y - came.1) < 48.0) {
            giant_in = Some(t);
        }
        if first_in.is_some() && giant_in.is_some() {
            break;
        }
    }
    let horn = horn.expect("the horn to storm");
    assert!(nearest > RAID_MUSTER - 2.0 * TOWN_SQUARE as f32, "none came nearer than {nearest:.0} px before the horn");
    assert!(width > 100.0, "on a broad front: {width:.0} px across");
    let (first_in, giant_in) = (first_in.expect("the dead at the hall"), giant_in.expect("the giant at the hall"));
    assert!(first_in > horn, "nobody at the town before the horn");
    // (Under 700 till 2026-11-29: with the barn and the yard behind the
    // hall, the town's ground reaching round to the barn's door, the giant
    // comes 600 to 840 ticks after the first of the skeletons over seeds
    // 61 to 66 - 540 to 640 with two yards there - 755 for this one.)
    assert!(giant_in > first_in && giant_in - first_in < 900, "the giant up behind the skeletons, and with them: {giant_in} and {first_in}");
}

/// The war panel's forecast: the next raid's day and the side it comes
/// from - the east for the first ones, then the south or the north.
#[test]
fn the_next_raid_is_foretold() {
    let mut game = bare_game(57);
    assert_eq!(game.next_raid(), None, "no hall, no raids");
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.raids = true;
    let (day, side) = game.next_raid().unwrap();
    assert_eq!((day, side), (game.first_raid(), "THE EAST"));
    game.raids_sent = RAIDS_EAST;
    let (later, side) = game.next_raid().unwrap();
    assert_eq!(later, game.first_raid() + RAIDS_EAST * RAID_DAYS);
    // The first five waves 6 days apart, two more 4 days apart, then every
    // other day (the owner, 2026-11-27): Y1 Fall5, Y1 Winter3, Y2 Spring1,
    // Spring7, Summer5, Fall1, Fall5, Fall7...
    let year = game.first_raid() / YEAR_DAYS * YEAR_DAYS;
    let days: Vec<u32> = (0..10).map(|n| game.raid_day(n) - year).collect();
    assert_eq!(days, [20, 26, 32, 38, 44, 48, 52, 54, 56, 58]);
    assert!(side == "THE SOUTH" || side == "THE NORTH", "then the south or the north: {side}");
}

/// Goods are carried to where they are used, never taken from afar: a fire
/// pit burns only the logs brought to it, and a site is built only from the
/// wood carried to it.
#[test]
fn goods_are_carried_to_where_they_are_used() {
    let setup = |people: u32| {
        let mut game = bare_game(59);
        game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [200.0, 230.0, 290.0, 320.0] {
            game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
        }
        game.npcs.clear();
        game.add_settlers(people);
        game.set_stock(Cargo::Food, 2_000);
        game.set_stock(Cargo::Wood, 200);
        let pit = game.place_built(pose(Kind::FirePit, 330.0, 256.0, -1.0, 0.0)).unwrap();
        let site = game.place(pose(Kind::Warehouse, 330.0, 150.0, 0.0, 1.0)).unwrap();
        (game, pit, site)
    };
    // Nobody to carry: the pit stays dark, the site bare, though the hall is full of wood.
    let (mut game, pit, site) = setup(0);
    // And nobody arriving, or they would carry it: no settlers (in winter,
    // as when travellers came, till 2026-12-02).
    game.settlers_due = -1_000.0;
    game.clock.tick = 3 * SEASON_DAYS as u64 * DAY_TICKS as u64;
    run(&mut game, 2 * DAY_TICKS);
    assert!(game.npcs.is_empty(), "nobody came");
    assert_eq!(game.buildings[pit as usize].as_ref().unwrap().heat, 0, "no logs brought, no fire");
    let progress = game.buildings[site as usize].as_ref().unwrap().progress;
    assert!(game.buildings[site as usize].as_ref().unwrap().felled == 0 || progress == 0, "nobody builds");
    // With people: the logs are carried out, the fire lit; the site goes up.
    let (mut game, pit, site) = setup(10);
    run(&mut game, 3 * DAY_TICKS);
    let (pit, site) = (game.buildings[pit as usize].as_ref().unwrap(), game.buildings[site as usize].as_ref().unwrap());
    assert!(pit.heat > 0 || pit.goods[Cargo::Wood as usize] > 0, "logs carried to the fire");
    assert!(site.built || site.progress > 0, "the site built from wood carried to it");
}


/// Lightning strikes the ground about once a year, no more.
#[test]
fn lightning_is_rare() {
    let strikes = (0..50 * YEAR_DAYS).filter(|&d| ashenfort::time::Clock::strike_tick(d).is_some()).count();
    assert!((20..=90).contains(&strikes), "{strikes} strikes in fifty years");
}

/// A storm's flashes are followed by thunder, and lightning striking the
/// ground by the crack of the strike - once, not thunder as well.
#[test]
fn thunder_follows_lightning() {
    use ashenfort::sim::noise::Noise;
    let day = (0..10 * YEAR_DAYS).find(|&d| ashenfort::time::Clock::strike_tick(d).is_some()).unwrap();
    let at = ashenfort::time::Clock::strike_tick(day).unwrap();
    let mut game = bare_game(36);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.clock.tick = at - DAY_TICKS as u64 / 3;
    let (mut thunder, mut strikes) = (0, 0);
    for _ in 0..2 * DAY_TICKS / 3 {
        game.tick();
        for h in game.sounds.drain(..) {
            thunder += (h.noise == Noise::Thunder && h.everywhere) as u32;
            strikes += (h.noise == Noise::Strike && h.everywhere) as u32;
        }
    }
    assert!(thunder >= 2, "the storm should thunder ({thunder})");
    assert_eq!(strikes, 1, "one strike, heard once");
}

/// A house struck by lightning catches fire. With a well near by, the
/// neighbours form a bucket line and put it out, and it stands, charred;
/// with no water in reach it burns down.
#[test]
fn a_bucket_line_puts_out_a_fire_near_water() {
    let run_with = |water: bool| {
        // (A pond by the houses, or none: since 2026-12-02 a well is none.)
        let mut world = World::blank(512);
        if water {
            for y in 372..392 {
                for x in 220..240 {
                    world.ground[y * 512 + x] = G_WATER;
                }
            }
        }
        let mut game = Game::with_world(world, 34);
        game.autonomy = false;
        game.plan = ashenfort::sim::plan::EVEN;
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        let mut houses = Vec::new();
        for x in [200.0, 256.0, 312.0] {
            houses.push(game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap());
        }
        game.add_settlers(12);
        game.set_stock(Cargo::Food, 1_000);
        run(&mut game, DAY_TICKS / 8);
        let (x, y) = game.buildings[houses[1] as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap();
        game.strike_at(x, y);
        assert!(game.buildings[houses[1] as usize].as_ref().is_some_and(|b| b.burning > 0), "the house should catch fire");
        let mut crew = 0;
        for _ in 0..DAY_TICKS / 20 {
            run(&mut game, 20);
            crew = crew.max(game.npcs.iter().filter(|n| n.state == State::Fire).count());
        }
        (game.buildings[houses[1] as usize].as_ref().map(|b| b.burning), crew, game.burnt)
    };
    let (saved, crew, burnt) = run_with(true);
    assert!(crew >= 4, "the neighbours should form a bucket line ({crew})");
    assert_eq!((saved, burnt), (Some(0), 0), "the house should stand, its fire put out");
    // (It burns out in 14 hours since 2026-11-29, and is marked out again
    // before the day is over: counted, not looked for.)
    let (_, crew, burnt) = run_with(false);
    assert_eq!(crew, 0, "with no water there is no bucket line");
    assert_eq!(burnt, 1, "with no water in reach it burns down");
}

/// A fire brigade's wagon puts a fire out with no water near and no bucket
/// line (the owner, 2026-11-24): the BRIGADE_CREW nearest the brigade run
/// there, the first drives the wagon - its horse in the shafts - to the
/// burning house, the rest go on to it and throw water from it; the house
/// stands, and the wagon and its horse go home. With two houses alight the
/// one wagon puts out one after the other.
#[test]
fn a_fire_brigades_wagon_puts_out_a_fire() {
    let mut game = bare_game(34);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let houses: Vec<u16> = [200.0, 256.0, 312.0].into_iter().map(|x| game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap()).collect();
    let brigade = game.place_built(pose(Kind::FireBrigade, 150.0, 256.0, 0.0, 1.0)).unwrap();
    game.buildings[brigade as usize].as_mut().unwrap().horses = 1;
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Hay, 100);
    run(&mut game, DAY_TICKS / 8);
    let at = |game: &Game, h: u16| game.buildings[h as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap();
    let burning = |game: &Game, h: u16| game.buildings[h as usize].as_ref().map(|b| b.burning);
    let away = |game: &Game| game.buildings[brigade as usize].as_ref().unwrap().cart_away;
    let horses = |game: &Game| game.buildings[brigade as usize].as_ref().unwrap().horses;
    let carts = |game: &Game| game.npcs.iter().filter(|n| n.cart > 0 && game.with_water_cart(n)).count();
    assert!(game.fire_line(houses[1]).is_none(), "no water in reach of the house");
    let (x, y) = at(&game, houses[1]);
    game.strike_at(x, y);
    let (mut crew, mut out, mut pumping, mut horsed) = (0, 0, false, false);
    for k in 0..DAY_TICKS / 40 {
        run(&mut game, 20);
        crew = crew.max(game.npcs.iter().filter(|n| n.state == State::Fire).count());
        pumping |= game.water_cart_at(houses[1]) == Some(true);
        horsed |= game.npcs.iter().any(|n| n.cart == 2 && game.with_water_cart(n));
        assert!(carts(&game) <= 1 && (carts(&game) == 0 || away(&game)), "one wagon, and it is not at the brigade while it is out");
        if out == 0 && burning(&game, houses[1]) == Some(0) {
            out = (k + 1) * 20;
        }
    }
    println!("out after {out} ticks, {crew} answered");
    assert_eq!(crew, BRIGADE_CREW, "the nearest {BRIGADE_CREW} answer, no bucket line");
    assert!(horsed, "the wagon drawn by its horse");
    assert!(pumping, "the wagon should be drawn up at the house, pumping");
    assert!(out > 0 && out < DAY_TICKS / 8, "the house should be saved within the hour or so (after {out} ticks)");
    assert!(!away(&game) && carts(&game) == 0 && horses(&game) == 1, "the wagon and its horse should be home again");
    // Two at once: the one wagon, one fire after the other.
    for h in [houses[0], houses[2]] {
        let (x, y) = at(&game, h);
        game.strike_at(x, y);
    }
    run(&mut game, 60);
    let fires: std::collections::BTreeSet<u16> = game.npcs.iter().filter(|n| n.state == State::Fire).map(|n| n.dest).collect();
    assert_eq!(fires.len(), 1, "one wagon: its crew at one fire, the other waits");
    run(&mut game, DAY_TICKS / 2);
    assert_eq!((burning(&game, houses[0]), burning(&game, houses[2])), (Some(0), Some(0)), "both should be saved, one after the other");
    assert!(!away(&game) && carts(&game) == 0, "the wagon should be home again");
}

/// The nearest fire brigade goes to a fire however far (the owner,
/// 2026-11-30: "not care about distance"; within BRIGADE_REACH till then -
/// a save's coal mine 444 px from its brigade burnt down with nobody
/// there): a house twice that from the only brigade, no water by it, is
/// put out by the brigade's wagon and those nearest the brigade.
#[test]
fn the_nearest_fire_brigade_goes_however_far() {
    let mut game = Game::with_world(World::blank(1024), 35);
    game.autonomy = false;
    game.plan = ashenfort::sim::plan::EVEN;
    game.place_built(pose(Kind::TownHall, 150.0, 400.0, 0.0, 1.0)).unwrap();
    let brigade = game.place_built(pose(Kind::FireBrigade, 150.0, 512.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 970.0, 512.0, 0.0, -1.0)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    run(&mut game, DAY_TICKS / 8);
    let b = |game: &Game, i: u16| game.buildings[i as usize].as_ref().map(|b| (b.pose.x, b.pose.y, b.burning)).unwrap();
    let (bx, by, _) = b(&game, brigade);
    let (x, y, _) = b(&game, house);
    assert!((x - bx).hypot(y - by) > 2.0 * BRIGADE_REACH && game.fire_line(house).is_none(), "far from the brigade, no water by it");
    game.strike_at(x, y);
    let (mut pumping, mut out) = (false, false);
    for _ in 0..DAY_TICKS / 40 {
        run(&mut game, 20);
        pumping |= game.water_cart_at(house) == Some(true);
        if game.buildings[house as usize].as_ref().is_some_and(|b| b.burning == 0) {
            out = true;
            break;
        }
    }
    assert!(pumping && out, "the wagon drawn up at the house and the fire out: pumping {pumping}, out {out}");
}

/// A fire brigade has its wagon's horse led in from a horse farm, and fed.
#[test]
fn a_fire_brigade_gets_its_wagon_horse() {
    let mut game = bare_game(35);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let brigade = game.place_built(pose(Kind::FireBrigade, 150.0, 256.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Stable, 380.0, 256.0, 0.0, 1.0)).unwrap();
    game.buildings[farm as usize].as_mut().unwrap().horses = 4;
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Hay, 100);
    run(&mut game, DAY_TICKS);
    assert_eq!(game.buildings[brigade as usize].as_ref().unwrap().horses, 1, "its wagon horse, led in");
}

/// The villagers found a spinner once a sheep farm stands, there is wool
/// to spin beyond what the coats keep, and people will have nothing warm
/// by spring - the only way to yarn since the farmers spin no more (the
/// owner, 2026-11-29).
#[test]
fn villagers_found_a_spinner_for_the_wool() {
    let mut game = bare_game(37);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Woodcutter, 120.0, 330.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::SheepFarm, 400.0, 400.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(8);
    for n in game.npcs.iter_mut() {
        n.worn_out = 0;
    }
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 400);
    game.set_stock(Cargo::Wool, 30);
    game.autonomy = true;
    let spinner = |g: &Game| g.buildings.iter().flatten().any(|b| b.kind() == Kind::Spinner);
    let mut ticks = 0;
    // (Three days: other sites may come first - two left 346 ticks to spare.)
    while !spinner(&game) && ticks < (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY) as u32 + 3 * DAY_TICKS {
        game.tick();
        ticks += 1;
    }
    assert!(spinner(&game), "a spinner marked out for the wool");
}

/// The villagers found a fire brigade among houses that stand out of reach
/// of every other, and no second one while those houses are in its reach.
#[test]
fn villagers_found_a_fire_brigade_among_houses_out_of_reach() {
    let mut game = bare_game(34);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    for k in 0..BRIGADE_HOUSES {
        game.place_built(pose(Kind::House, 150.0 + 35.0 * k as f32, 340.0, 0.0, -1.0)).unwrap();
    }
    // (Until the ways about are known nothing is founded.)
    run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
    assert!(game.found_brigade(), "a brigade should be marked out among the houses");
    let site = game.buildings.iter().flatten().find(|b| b.kind() == Kind::FireBrigade).expect("the site").pose;
    let reached = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House && (b.pose.x - site.x).hypot(b.pose.y - site.y) < BRIGADE_REACH).count();
    assert_eq!(reached, BRIGADE_HOUSES, "every house within its reach");
    assert!(!game.found_brigade(), "no second one: no house is out of reach");
}

/// Nobody works in a burning building: a mine's crew leaves it when it
/// catches fire, and nothing more is dug while it burns.
#[test]
fn nobody_works_in_a_burning_building() {
    let mut world = World::blank(512);
    for y in 200..320 {
        for x in 330..450 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 16);
    game.autonomy = false;
    game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 390.5, 260.5, -1.0, 0.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 100_000);
    let at_work = |game: &Game| game.npcs.iter().filter(|n| n.job == mine && n.state == State::Work).count();
    let made = |game: &Game| game.buildings[mine as usize].as_ref().unwrap().made[0];
    let mut ticks = 0;
    while at_work(&game) == 0 && ticks < DAY_TICKS {
        game.tick();
        ticks += 1;
    }
    assert!(at_work(&game) > 0, "the miners should be at work to begin with");
    game.strike_at(390.5, 260.5);
    assert!(game.buildings[mine as usize].as_ref().is_some_and(|b| b.burning > 0), "the mine should catch fire");
    assert!(!game.has_work(mine), "a burning building has no work");
    game.tick();
    let dug = made(&game);
    for _ in 0..DAY_TICKS / 4 {
        game.tick();
        assert_eq!(at_work(&game), 0, "nobody works in it while it burns");
    }
    assert_eq!(made(&game), dug, "nothing is dug while it burns");
}

/// Lightning in a wood starts a forest fire that burns a small patch round
/// the tree it struck, and dies out.
#[test]
fn a_forest_fire_burns_a_small_patch() {
    let mut world = World::blank(512);
    for y in (100..400).step_by(4) {
        for x in (100..400).step_by(4) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 35);
    game.autonomy = false;
    let before = game.world.canopy.clone();
    game.strike_at(250.0, 250.0);
    run(&mut game, DAY_TICKS);
    assert!(game.wildfires.iter().all(|f| f.out != 0), "the fire should have burned out");
    let lost = |near: bool| (0..512 * 512).filter(|&i| before[i] != 0 && game.world.canopy[i] == 0 && (((i % 512) as f32 - 250.0).hypot((i / 512) as f32 - 250.0) <= WILDFIRE_REACH.1 + 2.0) == near).count();
    let most = (std::f32::consts::PI * WILDFIRE_REACH.1 * WILDFIRE_REACH.1) as usize;
    assert!(lost(true) > 100 && lost(true) <= most, "a small patch should have burned ({} pixels of tree, at most {most})", lost(true));
    assert_eq!(lost(false), 0, "the wood beyond the fire's reach should stand");
}

/// A path across a farm's land does not stop its field: the field goes on
/// beyond it, the path left unsown. Two farmers sow, walking the rows.
#[test]
fn fields_go_on_past_a_path() {
    let mut game = bare_game(41);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    // A worn path round the barn, 20 px out: the old sweep stopped at it.
    let (fx, fy) = (330.0f32, 256.0f32);
    for y in 0..512 {
        for x in 0..512 {
            let d = (x as f32 + 0.5 - fx).hypot(y as f32 + 0.5 - fy);
            if (20.0..22.0).contains(&d) {
                game.world.wear[y * 512 + x] = 200;
            }
        }
    }
    let farm = game.place_built(pose(Kind::Farm, fx, fy, -1.0, 0.0)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 3000);
    let mut sowers = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        let s = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap();
        if s.task == ashenfort::sim::sweep::Task::Sow {
            sowers = sowers.max(game.npcs.iter().filter(|n| n.job == farm && n.state == State::Work).count());
        }
    }
    let beyond = (0..512 * 512).filter(|&i| is_crop(game.world.cover[i]) && ((i % 512) as f32 + 0.5 - fx).hypot((i / 512) as f32 + 0.5 - fy) > 23.0).count();
    let on_path = (0..512 * 512).filter(|&i| is_crop(game.world.cover[i]) && (20.0..22.0).contains(&((i % 512) as f32 + 0.5 - fx).hypot((i / 512) as f32 + 0.5 - fy))).count();
    assert!(beyond > 500, "the field goes on past the path ({beyond} px beyond it)");
    assert_eq!(on_path, 0, "the path itself is not sown");
    assert!((1..=SOWERS).contains(&sowers), "two farmers sow, no more ({sowers})");
}

/// A smelter makes iron ingots from iron ore, a unit of coal for each, the
/// coal carried to it, in batches of SMELT_BATCH (owner, 2026-11-21); with
/// no coal it makes none.
#[test]
fn a_smelter_makes_ingots_from_ore_and_coal() {
    let mut game = bare_game(43);
    let hall = game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let smelter = game.place_built(pose(Kind::Smelter, 300.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 3000);
    game.set_stock(Cargo::IronOre, 40);
    game.set_stock(Cargo::Coal, 0);
    let made = |game: &Game| game.buildings[smelter as usize].as_ref().unwrap().made[0];
    run(&mut game, DAY_TICKS);
    assert_eq!(made(&game), 0, "no coal, no iron");
    game.set_stock(Cargo::Coal, 40);
    run(&mut game, 2 * DAY_TICKS);
    assert!(made(&game) > 0, "with ore and coal the smelter makes ingots");
    assert_eq!(made(&game) % SMELT_BATCH as u32, 0, "in whole batches: {}", made(&game));
    assert!(game.iron_ore < 40 && game.coal < 40, "from the ore and coal in store ({} ore, {} coal left)", game.iron_ore, game.coal);
    let _ = hall;
}

/// A tannery tans hides into leather, three at a batch, a unit of wood (its
/// bark) carried to it for each; with no wood it makes none. Leather in store
/// does not stop it (the owner, 2026-11-20: it stopped at 20 before, its
/// hands let go with hides waiting) - only having no room for more.
#[test]
fn a_tannery_tans_hides_with_wood_into_leather() {
    let mut game = bare_game(45);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let tannery = game.place_built(pose(Kind::Tannery, 300.0, 256.0, -1.0, 0.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 3000);
    game.set_stock(Cargo::Hides, 30);
    game.set_stock(Cargo::Wood, 0);
    let made = |game: &Game| game.buildings[tannery as usize].as_ref().unwrap().made[0];
    run(&mut game, DAY_TICKS);
    assert_eq!(made(&game), 0, "no wood, no leather");
    game.set_stock(Cargo::Wood, 40);
    run(&mut game, 2 * DAY_TICKS);
    assert!(made(&game) > 0 && made(&game) % 3 == 0, "with hides and wood it tans, three at a batch ({})", made(&game));
    assert!(game.hides < 30, "from the hides in store ({} left)", game.hides);
    game.set_stock(Cargo::Hides, 30);
    game.set_stock(Cargo::Leather, 24);
    let before = made(&game);
    run(&mut game, DAY_TICKS);
    assert!(made(&game) >= before + 3, "with 24 leather in store it still tans ({} more)", made(&game) - before);
    let room = game.capacity(Cargo::Leather);
    game.set_stock(Cargo::Leather, room);
    let before = made(&game);
    run(&mut game, DAY_TICKS);
    assert!(made(&game) <= before + 3, "with no room for more leather it stops (at most the batch under way)");
}

/// A kiln with less than a load of coal left - a smith fetched one of its 50
/// itself - is emptied all the same and lit again (it stood cold for good
/// till 2026-12-05: the haulers fetched only a load of 5).
#[test]
fn a_charcoal_kiln_with_coal_left_is_emptied_and_lit_again() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 190.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::StorageYard, 150.0, 330.0, 0.0, -1.0)).unwrap();
    let k = game.place_built(pose(Kind::CharcoalBurner, 300.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 2_000);
    if let Some(b) = game.buildings[k as usize].as_mut() {
        (b.stored, b.input) = (4, KILN_WOOD as u8);
    }
    run(&mut game, DAY_TICKS / 2);
    let b = game.buildings[k as usize].as_ref().unwrap();
    assert!(b.stored == 0 && b.kiln > 0, "the 4 coal carried off, the kiln lit: {} left, lit {}", b.stored, b.kiln > 0);
}

/// A charcoal burner fells wood and stacks it in the kiln; full, the kiln
/// burns for days on its own - the burner free for other work - and leaves
/// coal for the carts.
#[test]
fn a_charcoal_kiln_burns_wood_into_coal() {
    let mut world = World::blank(512);
    for y in (60..200).step_by(4) {
        for x in (300..460).step_by(4) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 44);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 300.0, 1.0, 0.0)).unwrap();
    for y in [200.0, 230.0, 380.0, 410.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let kiln = game.place_built(pose(Kind::CharcoalBurner, 330.0, 250.0, 0.0, 1.0)).unwrap();
    game.add_settlers(10 + AS_BEFORE);
    game.set_stock(Cargo::Food, 3000);
    let b = |game: &Game| {
        let b = game.buildings[kiln as usize].as_ref().unwrap();
        (b.input as u32, b.kiln, b.stored as u32, b.workers)
    };
    let mut lit = None;
    for t in 0..10 * DAY_TICKS {
        game.tick();
        if lit.is_none() && b(&game).1 > 0 {
            lit = Some(t);
            assert_eq!(b(&game).0, KILN_WOOD, "lit once full");
        }
        if lit.is_some_and(|l| t == l + DAY_TICKS) {
            assert_eq!(b(&game).3, 0, "while it burns, its burner is let go");
            // Its card's ring: a day of the burn gone.
            let ring = game.batch(kiln).and_then(|(_, p)| p).expect("the ring while it burns");
            assert!((ring - 1.0 / KILN_DAYS as f32).abs() < 0.02, "a day into the burn the ring stands at {ring}");
        }
        if b(&game).2 > 0 {
            break;
        }
    }
    let lit = lit.expect("the kiln should have been filled and lit");
    assert_eq!(b(&game).2, KILN_COAL, "it leaves its coal");
    assert!(game.clock.tick >= lit as u64 + (KILN_DAYS * DAY_TICKS) as u64 - 40, "after burning its days");
}

/// A mine's card ring tells the truth: with one miner, it comes round to
/// full just as a batch (MINE_BATCH units) comes up, and starts again
/// (`Game::batch`); nothing comes up between batches.
#[test]
fn a_mines_ring_comes_round_as_it_digs() {
    let mut world = World::blank(512);
    for y in 200..320 {
        for x in 330..450 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 16);
    game.autonomy = false;
    game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 390.5, 260.5, -1.0, 0.0)).unwrap();
    game.apply(Command::Staff(mine, Some(1))).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 100_000);
    let made = |game: &Game| game.buildings[mine as usize].as_ref().unwrap().made[0];
    let ring = |game: &Game| game.batch(mine).and_then(|(_, p)| p);
    let mut batches = 0;
    for _ in 0..2 * DAY_TICKS {
        let (before, ring_before) = (made(&game), ring(&game));
        game.tick();
        let up = made(&game) - before;
        assert!(up == 0 || up == MINE_BATCH as u32, "a whole batch at a time: {up}");
        if up > 0 {
            batches += 1;
            let (b, a) = (ring_before.unwrap_or(0.0), ring(&game).unwrap_or(0.0));
            assert!(b >= 0.95 && a <= 0.05, "a batch up as the ring came round: {b} before, {a} after");
        }
    }
    assert!(batches >= 2, "the miner dug {batches} batches");
}

/// A stone quarry's quarrymen keep their own places (the owner, 2026-12-06:
/// "have npc work on fixed sites"): each at the spot of their place among
/// their workmates all day - two at the faces, one at the windlass, one at
/// the banker - whichever way the quarry is turned or mirrored, and an
/// upgraded quarry's crew too, its eight places all open; and it digs.
#[test]
fn quarrymen_keep_their_own_places() {
    use ashenfort::sim::building::QUARRY_SPOTS;
    for (k, (dx, dy, mirror, upgraded)) in [(-1.0, 0.0, false, false), (0.6, 0.8, true, false), (0.0, 1.0, false, true)].into_iter().enumerate() {
        let mut world = World::blank(512);
        for y in 200..320 {
            for x in 330..450 {
                world.ground[y * 512 + x] = G_ROCK;
            }
        }
        let mut game = Game::with_world(world, 16 + k as u64);
        game.autonomy = false;
        game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
        game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
        }
        let mine = game.place_built(Pose { mirror, ..pose(Kind::Mine, 390.5, 260.5, dx, dy) }).unwrap();
        if upgraded {
            game.apply(Command::Upgrade(mine)).unwrap();
            game.upgraded(mine).unwrap();
        }
        let crew = if upgraded { 8 } else { 4 };
        game.apply(Command::Staff(mine, Some(crew as u8))).unwrap();
        game.add_settlers(2 * crew as u32);
        game.set_stock(Cargo::Food, 100_000);
        let p = game.buildings[mine as usize].as_ref().unwrap().pose;
        let places: Vec<(f32, f32)> = QUARRY_SPOTS[..crew].iter().map(|s| p.yard_point(s.stand)).collect();
        // Every place stood on: open ground, or the pit's or the derrick's.
        for &(x, y) in &places {
            let c = game.world.cover[game.world.idx(x as usize, y as usize)];
            assert!(c < C_BUILDING || floor(c), "a place to stand at ({x}, {y}): {c} (case {k})");
        }
        // Which place each quarryman has been found at (by id), and the
        // most found at their own places at once. (Afresh as the crew
        // grows: a place goes by their place among their workmates, which a
        // newcomer may shift.)
        let mut kept: std::collections::HashMap<u32, usize> = Default::default();
        let (mut most, mut hired) = (0, 0);
        for _ in 0..DAY_TICKS {
            game.tick();
            let now = game.npcs.iter().filter(|n| n.job == mine).count();
            if now != hired {
                (hired, most) = (now, 0);
                kept.clear();
            }
            let mut at = vec![];
            for n in game.npcs.iter().filter(|n| n.job == mine && n.state == State::Work) {
                if let Some(s) = places.iter().position(|&(x, y)| (n.tx - x).hypot(n.ty - y) < 1.5 && (n.x - x).hypot(n.y - y) < 1.5) {
                    assert_eq!(*kept.entry(n.id).or_insert(s), s, "a quarryman keeps to one place (case {k})");
                    at.push(s);
                }
            }
            at.sort_unstable();
            at.dedup();
            most = most.max(at.len());
        }
        assert!(hired >= 4, "a crew hired: {hired} (case {k})");
        assert_eq!(most, hired, "all at their own places at once (case {k})");
        assert!(game.buildings[mine as usize].as_ref().unwrap().made[0] > 0, "and the quarry digs");
    }
}

/// A bakery's ring with three bakers (the owner, 2026-11-25, of a smithy:
/// "after it is 100% does it sometimes start 80% then 20%" - each worker
/// had a batch of their own, and the ring showed the furthest): one batch
/// for them all, which never goes back but, as bread is made, from full
/// to empty.
#[test]
fn a_workshops_ring_is_one_batch_for_all_its_workers() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 190.0, 320.0, 360.0] {
        game.place_built(pose(Kind::House, x, 130.0, 0.0, 1.0)).unwrap();
    }
    let bakery = game.place_built(pose(Kind::Bakery, 380.0, 330.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Staff(bakery, Some(3))).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Flour, 1_000);
    game.set_stock(Cargo::Coal, 1_000);
    let made = |game: &Game| game.buildings[bakery as usize].as_ref().unwrap().made[0];
    let ring = |game: &Game| game.batch(bakery).and_then(|(_, p)| p);
    let (mut batches, mut most_at_work) = (0, 0);
    for _ in 0..DAY_TICKS {
        let (before, ring_before) = (made(&game), ring(&game).unwrap_or(0.0));
        game.tick();
        most_at_work = most_at_work.max(game.npcs.iter().filter(|n| n.job == bakery && n.state == ashenfort::sim::npc::State::Work).count());
        let after = ring(&game).unwrap_or(0.0);
        if made(&game) > before {
            batches += 1;
            assert!(ring_before >= 0.9 && after <= 0.1, "bread made as the ring came round: {ring_before} before, {after} after");
        } else {
            assert!(after >= ring_before, "the ring never goes back: {ring_before} then {after}");
        }
    }
    assert!(most_at_work >= 2, "bakers at work together: {most_at_work}");
    assert!(batches >= 2, "the bakers baked {batches} batches");
}

/// The bakery's oven takes coal (the owner, 2026-12-01: "make bakery take
/// flour + coal to make bread"): with flour and no coal its bakers bake
/// nothing; once coal comes, a unit to each batch of three loaves. And the
/// mill grinds five at a time ("make the mill batch produce flour in 5
/// instead of 1"): its flour comes in fives.
#[test]
fn a_bakery_bakes_only_with_coal_and_a_mill_grinds_five_at_a_time() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 190.0, 320.0, 360.0] {
        game.place_built(pose(Kind::House, x, 130.0, 0.0, 1.0)).unwrap();
    }
    let bakery = game.place_built(pose(Kind::Bakery, 380.0, 330.0, 0.0, 1.0)).unwrap();
    let mill = game.place_built(pose(Kind::Mill, 150.0, 330.0, 0.0, 1.0)).unwrap();
    game.add_settlers(8);
    // (No more than the hall has room for: overfull, there is none for bread.)
    game.set_stock(Cargo::Food, 400);
    game.set_stock(Cargo::Grain, 1_000);
    game.set_stock(Cargo::Coal, 0);
    // (The flour the mill's own: a store full of it stops the mill.)
    let made = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().made[0];
    run(&mut game, DAY_TICKS);
    assert_eq!(made(&game, bakery), 0, "no coal, no bread");
    let flour = made(&game, mill);
    assert!(flour > 0 && flour % 5 == 0, "the mill's flour in fives: {flour}");
    game.set_stock(Cargo::Coal, 100);
    run(&mut game, DAY_TICKS);
    let bread = made(&game, bakery);
    assert!(bread > 0 && bread % 3 == 0, "bread once the coal came: {bread}");
    // (Coal the bakery holds has left the count: its user has it.)
    let held = game.buildings[bakery as usize].as_ref().unwrap().goods[Cargo::Coal as usize];
    assert_eq!(100 - game.count(Cargo::Coal) - held, bread / 3, "a unit of coal to each batch of three loaves");
}

/// A mine's ring with four miners, over four days and nights, tools coming
/// and wearing out (the owner, 2026-11-24: it jumped back and forth, and
/// lost its place): every tick it is there, it never goes back and never
/// moves more than a sliver - but when it comes round, at the very tick a
/// whole batch comes up into the yard, from full to empty; it holds its
/// place overnight; and the stone reaches the stores.
#[test]
fn a_mines_ring_fills_steadily_with_many_miners_over_days() {
    let mut world = World::blank(512);
    for y in 200..320 {
        for x in 330..450 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 16);
    game.autonomy = false;
    game.world.nodes = vec![(390.5, 260.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 390.5, 260.5, -1.0, 0.0)).unwrap();
    game.apply(Command::Staff(mine, Some(4))).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Stone, 0);
    // (Tools to be carried out to the mine: its pace changes as they come and wear.)
    game.set_stock(Cargo::Tools, 6);
    let b = |game: &Game| game.buildings[mine as usize].as_ref().map(|b| (b.made[0], b.stored as u32)).unwrap();
    let ring = |game: &Game| game.batch(mine).and_then(|(_, p)| p).expect("a built mine always shows its ring");
    let (mut batches, mut most_at_work, mut nights_held, mut most_step) = (0, 0, 0, 0.0f32);
    for _ in 0..4 * DAY_TICKS {
        let (before, (made, stored)) = (ring(&game), b(&game));
        game.tick();
        let (after, (made_now, stored_now)) = (ring(&game), b(&game));
        let at_work = game.npcs.iter().filter(|n| n.job == mine && n.state == State::Work).count();
        most_at_work = most_at_work.max(at_work);
        let up = made_now - made;
        if up == 0 {
            assert!(after >= before, "it never goes back: {before} then {after}");
            most_step = most_step.max(after - before);
            assert!(after - before < 0.01, "a sliver a tick, never a jump: {before} then {after}");
            if at_work == 0 && before > 0.05 {
                assert_eq!(after, before, "it holds its place while nobody digs");
                nights_held += 1;
            }
        } else {
            assert_eq!(up, MINE_BATCH as u32, "a whole batch at a time");
            assert!(before >= 0.97 && after <= 0.03, "full to empty as the batch comes up: {before} then {after}");
            assert_eq!(stored_now, stored + MINE_BATCH as u32, "the batch is in the yard");
            batches += 1;
        }
    }
    assert!(most_at_work >= 3, "several miners at once: {most_at_work}");
    assert!(batches >= 8, "{batches} batches in four days");
    assert!(nights_held > DAY_TICKS / 4, "held through the nights: {nights_held} ticks");
    assert!(game.stone > 0, "the stone reached the stores");
    eprintln!("batches {batches}, most at work {most_at_work}, held {nights_held} ticks, largest step {most_step}");
}

/// A mine far from any store gets a storage yard close by; and a workplace
/// far out beyond the town gets a house beside it for its people. (A small
/// yard until 2026-11-22, the owner: taken out, not worth having.)
#[test]
fn a_far_mine_gets_a_yard_and_a_house() {
    let mut world = World::blank(1024);
    for y in 450..580 {
        for x in 700..830 {
            world.ground[y * 1024 + x] = G_COAL;
        }
    }
    let mut game = Game::with_world(world, 45);
    // (Nobody new comes: newcomers stream in every day since 2026-11-26.)
    game.settlers_due = -1_000.0;
    game.autonomy = false;
    game.world.nodes = vec![(765.5, 515.5, G_COAL)];
    game.place_built(pose(Kind::TownHall, 150.0, 512.0, 1.0, 0.0)).unwrap();
    game.plan_by_hall();
    for y in [420.0, 450.0, 580.0, 610.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::CoalMine, 765.5, 515.5, -1.0, 0.0)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 600);
    game.autonomy = true;
    // (Past the first two days, when they build only what is marked.)
    run(&mut game, 4 * DAY_TICKS);
    let (mx, my) = { let m = game.buildings[mine as usize].as_ref().unwrap(); (m.pose.x, m.pose.y) };
    let near = |k: Kind, reach: f32| game.buildings.iter().flatten().any(|b| b.kind() == k && (b.pose.x - mx).hypot(b.pose.y - my) < reach);
    assert!(near(Kind::StorageYard, 100.0), "a storage yard close by the mine");
    assert!(near(Kind::House, REMOTE_HOME_NEAR), "a house beside the far mine");
}

/// Far from any store, those who bring in food get a barn beside them, and
/// a workshop making anything else a storage yard: a barn keeps only food
/// (the owner, 2026-11-22; the small barn and small yard, taken out the same
/// day, before).
#[test]
fn far_food_gets_a_barn_and_a_far_workshop_a_yard() {
    let near = |maker: Kind, store: Kind| {
        let mut game = Game::with_world(World::blank(1024), 45);
        // (Nobody new comes: newcomers stream in every day since 2026-11-26.)
        game.settlers_due = -1_000.0;
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 150.0, 512.0, 1.0, 0.0)).unwrap();
        game.plan_by_hall();
        // (A yard by the hall, which keeps no wood, for the wood to build with.)
        game.place_built(pose(Kind::StorageYard, 150.0, 460.0, 0.0, 1.0)).unwrap();
        for y in [420.0, 450.0, 580.0, 610.0] {
            game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
        }
        let far = game.place_built(pose(maker, 765.5, 515.5, -1.0, 0.0)).unwrap();
        game.add_settlers(12);
        // (Food short of the hall's room: with more than the stores hold a
        // barn goes up by whoever brings it in, far or not.)
        game.set_stock(Cargo::Food, 800);
        // (Wood enough for the houses and the barn: with 600 the houses
        // took it all first as often as not - since 2026-12-02, when the
        // travellers no longer drew on the game's dice.)
        game.set_stock(Cargo::Wood, 1500);
        game.autonomy = true;
        run(&mut game, 4 * DAY_TICKS);
        let (x, y) = { let b = game.buildings[far as usize].as_ref().unwrap(); (b.pose.x, b.pose.y) };
        game.buildings.iter().flatten().any(|b| b.kind() == store && (b.pose.x - x).hypot(b.pose.y - y) < 150.0)
    };
    assert!(near(Kind::Forager, Kind::Warehouse) && !near(Kind::Forager, Kind::StorageYard), "a barn by the far forager");
    assert!(near(Kind::Tannery, Kind::StorageYard) && !near(Kind::Tannery, Kind::Warehouse), "a yard by the far tannery");
}

/// The war map flags what wants the commander's hand: a broken wall
/// section, a garrison raising soldiers without the kit for them, one with
/// soldiers and no food, a tower low on arrows - and each flag goes once it
/// is put right: the kit by bows in an armory, where its recruits fetch
/// them (only the garrison's own store was counted till 2026-12-05).
#[test]
fn the_war_map_flags_breaches_kit_food_and_arrows() {
    use ashenfort::render::{war_alerts, WarAlert};
    let mut game = bare_game(47);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let tower = game.place_built(pose(Kind::Tower, 120.0, 380.0, 0.0, 1.0)).unwrap();
    let archery = game.place_built(pose(Kind::Garrison, 300.0, 400.0, 0.0, -1.0)).unwrap();
    let wall = lay(&mut game, Kind::StoneWall, (440.0, 100.0), None, (440.0, 300.0));
    game.add_settlers(10);
    game.apply(Command::Hire(archery, 6, Arm::Bow)).unwrap();
    let section = game.lines[wall as usize].as_ref().unwrap().sections[0];
    game.buildings[section as usize].as_mut().unwrap().broken = true;
    game.buildings[archery as usize].as_mut().unwrap().residents = 2;
    let flags = |game: &Game| {
        let mut f: Vec<WarAlert> = war_alerts(game).into_iter().map(|a| a.2).collect();
        f.sort_by_key(|a| *a as u8);
        f
    };
    assert_eq!(flags(&game), vec![WarAlert::Breach, WarAlert::NoKit, WarAlert::NoFood, WarAlert::LowArrows]);
    game.buildings[section as usize].as_mut().unwrap().broken = false;
    game.put(tower, Cargo::Arrows, TOWER_ARROWS);
    let armory = game.place_built(pose(Kind::Armory, 380.0, 420.0, 0.0, -1.0)).unwrap();
    game.put(armory, Cargo::Bows, 6);
    // (Potatoes: soldiers eat any of `MEALS`.)
    game.put(archery, Cargo::Potatoes, 10);
    assert_eq!(flags(&game), vec![], "all put right");
}

/// What makes a villager faster or slower (the owner, 2026-12-03, in place of
/// happiness): ale at the alehouse in the past three days, three kinds of
/// food at home, the roof and hunger at work; in winter the coat, and the
/// evening before by the fire pit, walking - each a line in their window.
#[test]
fn villagers_have_bonuses_and_their_window_says_so() {
    let mut game = bare_game(53);
    game.place_built(pose(Kind::TownHall, 256.0, 260.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 150.0, 140.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(1);
    game.clock.tick = (3 * SEASON_DAYS as u64 + 4) * DAY_TICKS as u64;
    let day = game.clock.day();
    let mut n = game.npcs.pop().unwrap();
    let pace = |bonuses: &[(f32, &str)]| bonuses.iter().map(|b| b.0).product::<f32>();
    let near = |a: f32, b: f32| (a - b).abs() < 0.001;
    game.buildings[house as usize].as_mut().unwrap().goods = [0; GOODS];
    (n.home, n.hunger, n.worn_out) = (house, 0, day as i32 + 50);
    assert!(near(pace(&game.work_bonuses(&n)), 1.0), "nothing yet, and never at an alehouse");
    n.ale_day = day - ALE_DAYS;
    assert!(near(pace(&game.work_bonuses(&n)), ALE_PACE), "ale three days ago");
    n.ale_day = day - ALE_DAYS - 1;
    assert!(near(pace(&game.work_bonuses(&n)), 1.0), "four days ago: no more");
    let b = game.buildings[house as usize].as_mut().unwrap();
    for c in [Cargo::Bread, Cargo::Meat, Cargo::Fish] {
        b.goods[c as usize] = 1;
    }
    b.tier = 3;
    n.hunger = 1;
    assert!(near(pace(&game.work_bonuses(&n)), VARIETY_PACE * ROOF_PACE[2] * HUNGRY_PACE), "food, roof and hunger");
    // Walking: no coat, a plain one, a warm one; and the fire last evening.
    n.hunger = 0;
    let coat = |n: &ashenfort::sim::npc::Npc, winter: bool| pace(&n.walk_bonuses(winter as u8 as f32, day));
    assert!(near(coat(&n, true), COAT_PACE) && near(coat(&n, false), 1.0), "a plain coat, in winter alone");
    n.coat = true;
    assert!(near(coat(&n, true), 1.0), "a warm coat: as fast as ever");
    n.worn_out = 0;
    assert!(near(coat(&n, true), COLD_PACE), "no coat");
    // Half of that in the four days before winter and after it, but the first spring's.
    let clock = |year: u32, season: u32, d: u32| ashenfort::time::Clock { tick: (year * YEAR_DAYS + season * SEASON_DAYS + d) as u64 * DAY_TICKS as u64 };
    for (c, cold) in [(clock(0, 0, 0), 0.0), (clock(0, 2, 3), 0.0), (clock(0, 2, 4), 0.5), (clock(0, 3, 0), 1.0), (clock(1, 0, 3), 0.5), (clock(1, 0, 4), 0.0)] {
        assert_eq!(c.cold(), cold, "day {}", c.day());
    }
    assert!(near(pace(&n.walk_bonuses(0.5, day)), 0.9), "no coat, in the days beside winter");
    n.fire_day = Some(day - 1);
    assert!(near(coat(&n, false), FIRE_PACE), "by the fire last evening");
    n.hunger = 1;
    let lines = game.explain(&n);
    for line in ["+5% WORK: THREE KINDS OF FOOD AT HOME", "+5% WORK: A TILED ROOF AT HOME", "-10% WORK: HUNGRY", "-20% WALKING: NO COAT IN THE COLD", "-5% WALKING: HUNGRY", "+5% WALKING: LAST EVENING BY THE FIRE PIT"] {
        assert!(lines.iter().any(|l| l == line), "{line}: {lines:?}");
    }
}

/// An inn serves the houses within TAVERN_WALK_SECS' walk of it, along the
/// way there (`Game::walk_secs`), not those beyond; their drinkers go to it
/// of an evening.
#[test]
fn an_inn_serves_the_houses_a_walk_away() {
    let mut game = Game::with_world(World::blank(1024), 68);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 300.0, 300.0, 0.0, 1.0)).unwrap();
    let inn = game.place_built(pose(Kind::Alehouse, 300.0, 420.0, 0.0, -1.0)).unwrap();
    let near: Vec<u16> = [230.0, 260.0, 340.0, 370.0].iter().map(|&x| game.place_built(pose(Kind::House, x, 480.0, 0.0, -1.0)).unwrap()).collect();
    let far = game.place_built(pose(Kind::House, 900.0, 900.0, 0.0, -1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 400);
    game.set_stock(Cargo::Ale, 200);
    run(&mut game, 2 * DAY_TICKS);
    let b = |i: u16| game.buildings[i as usize].as_ref().unwrap();
    let door = b(near[0]).door_px();
    let secs = game.walk_secs(door, inn).expect("the alehouse's field reaches the house");
    assert!(secs > 0.0 && secs < TAVERN_WALK_SECS, "a short walk: {secs} s");
    assert!(game.walk_secs(b(far).door_px(), inn).is_none_or(|s| s > TAVERN_WALK_SECS), "the far house is more than a walk away");
    for &h in &near {
        if b(h).residents > 0 {
            assert_eq!(b(h).inn, inn, "a house near by drinks at the alehouse");
        }
    }
    assert!(b(far).residents > 0 && b(far).inn == NONE, "the far house is lived in, and has no inn");
    // Of an evening, some are at the alehouse.
    let mut seen = 0;
    for _ in 0..DAY_TICKS / 20 {
        run(&mut game, 20);
        seen = seen.max(game.npcs.iter().filter(|n| !n.guest && n.at == inn).count());
    }
    assert!(seen > 0, "drinkers at the alehouse of an evening");
    // Another third each evening: in three, all the grown-ups of the houses
    // near by have had their ale (the same third every evening till
    // 2026-12-03).
    run(&mut game, 2 * DAY_TICKS);
    let today = game.clock.day();
    let locals: Vec<_> = game.npcs.iter().filter(|n| near.contains(&n.home) && n.adult(today)).collect();
    let dry = locals.iter().filter(|n| !n.had_ale(today)).count();
    assert!(locals.len() >= 6 && dry * 5 <= locals.len(), "{dry} of {} without ale in three evenings", locals.len());
    // And they stay on there an hour longer than they would go in (INN_LATE,
    // the owner, 2026-11-24) - past midnight too: the latest of them, a
    // little before their evening ends, still out.
    let day = game.clock.day();
    let goer = game.npcs.iter().filter(|n| game.inn_goer(n, day)).max_by(|a, b| game.evening_end(a).total_cmp(&game.evening_end(b))).map(|n| n.id).expect("someone drinks at the alehouse");
    let end = game.evening_end(game.npcs.iter().find(|n| n.id == goer).unwrap());
    assert!(end > game.clock.schedule().2, "an inn-goer's evening ends after the common hour");
    let wait = (((end - 0.01 + 2.0 - game.clock.day_frac()) % 1.0) * DAY_TICKS as f32) as u32;
    run(&mut game, wait);
    let n = game.npcs.iter().find(|n| n.id == goer).unwrap();
    use ashenfort::sim::npc::State;
    assert!(!matches!(n.state, State::Home | State::ToHome | State::Porch), "{} INN_LATE past their own bedtime, still out: {:?} at {:.3}", n.id, n.state, game.clock.day_frac());
}

/// An alehouse seats 24 (the owner, 2026-12-02: 16 before, "2 sides of
/// the buildign can be tables"): its tables before it and down the side
/// its tower, wing or lean-to is not on - in every shape, mirrored or not,
/// every seat and table on the yard it keeps, none on the building.
#[test]
fn an_alehouse_seats_twenty_four_on_two_sides() {
    for span in 0..3u8 {
        for mirror in [false, true] {
            let p = Pose { mirror, span, kind: Kind::Alehouse, x: 250.5, y: 150.5, dx: 0.0, dy: 1.0 };
            let seats = p.seats();
            assert_eq!(seats.len(), 24, "shape {span}");
            let side = seats.iter().filter(|((u, _), _)| u.abs() > 13.0).count();
            assert_eq!(side, 8, "two tables down one side, shape {span}");
            for &((u, v), (tu, tv)) in &seats {
                for (u, v) in [(u, v), (tu, tv)] {
                    let (x, y) = p.world(u, v);
                    assert!(p.owns(x, y) && !p.contains(x, y, 0.0), "shape {span}{}: ({u}, {v}) on its yard, off the building", if mirror { " mirrored" } else { "" });
                }
            }
        }
    }
}

/// A household with tiles and ale works faster (ROOF_PACE, ALE_PACE): a mill
/// grinds more.
#[test]
fn a_tiled_household_grinds_more() {
    let town = |tier: u8| {
        let mut game = bare_game(59);
        game.place_built(pose(Kind::TownHall, 256.0, 260.0, 0.0, 1.0)).unwrap();
        for x in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
        }
        let mill = game.place_built(pose(Kind::Mill, 256.0, 380.0, 0.0, -1.0)).unwrap();
        // (A barn for the flour before the hall, where the hall's door took
        // it till 2026-11-29: the hall's own barn is round the back of it,
        // and the walk there took up the day and hid how fast the grinding
        // went; right by the mill, the town had all the flour it wanted by
        // midday and the mill stopped.)
        game.place_built(pose(Kind::Warehouse, 256.0, 305.0, 0.0, 1.0)).unwrap();
        game.npcs.clear();
        game.add_settlers(8);
        // (No newcomers: they would blur the tiers.)
        game.settlers_due = f32::NEG_INFINITY;
        game.set_stock(Cargo::Food, 2_000);
        game.set_stock(Cargo::Grain, 600);
        game.set_stock(Cargo::Wood, 200);
        run(&mut game, DAY_TICKS);
        for b in game.buildings.iter_mut().flatten().filter(|b| b.kind() == Kind::House) {
            b.tier = tier;
        }
        let day = game.clock.day();
        for n in game.npcs.iter_mut().filter(|_| tier == 3) {
            n.ale_day = day;
        }
        let before = game.buildings[mill as usize].as_ref().unwrap().made[0];
        // (One day: by the second, the town has the flour it wants and the
        // plan stops the mill either way.)
        run(&mut game, DAY_TICKS);
        game.buildings[mill as usize].as_ref().unwrap().made[0] - before
    };
    let (tiled, thatched) = (town(3), town(1));
    assert!(tiled as f32 > thatched as f32 * 1.03, "tiles and ale, and more ground: {tiled} against {thatched}");
}

/// A mill beside a barn of grain keeps its millers with every store full
/// (the owner, 2026-12-01: "If i dont priorityze the building they dont
/// work in it", 2,830 food in storage): the room for flour counts what
/// taking the barn's grain frees. Till then the room for flour was 0, the
/// mill had no work and after a day its places went, 300 grain beside it.
#[test]
fn a_mill_grinds_with_the_barns_full() {
    let mut game = Game::with_world(World::blank(1024), 59);
    game.autonomy = false;
    game.plan = ashenfort::sim::plan::EVEN;
    game.place_built(pose(Kind::TownHall, 512.0, 300.0, 0.0, 1.0)).unwrap();
    for x in [400.0, 430.0, 600.0, 630.0] {
        game.place_built(pose(Kind::House, x, 200.0, 0.0, 1.0)).unwrap();
    }
    let mill = game.place_built(pose(Kind::Mill, 512.0, 620.0, 0.0, -1.0)).unwrap();
    let barn = game.place_built(pose(Kind::Warehouse, 512.0, 400.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(8);
    game.settlers_due = f32::NEG_INFINITY;
    game.set_stock(Cargo::Grain, 0);
    game.put(barn, Cargo::Grain, 300);
    for i in 0..game.buildings.len() as u16 {
        if game.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind().is_store()) {
            game.put(i, Cargo::Food, 100_000);
        }
    }
    assert_eq!(game.capacity(Cargo::Flour), 0, "no room for flour left in the stores");
    run(&mut game, 2 * DAY_TICKS);
    let b = game.buildings[mill as usize].as_ref().unwrap();
    assert!(b.workers > 0, "the mill keeps its millers");
    assert!(game.count(Cargo::Flour) >= 50, "and grinds the barn's grain: {} flour", game.count(Cargo::Flour));
}

/// House tiers (the owner, 2026-12-03: a flat price): with stone to spare the
/// villagers put a shingled roof on the houses for ROOF_STONE each - carried
/// there, a roofer's work - and the house is drawn again under it, a tier
/// up; a town house takes twice that. With none to spare they let it be,
/// and tiles wait for bricks.
#[test]
fn houses_are_reroofed_from_spare_stone() {
    let town = |stone: u32| {
        let mut game = bare_game(61);
        game.place_built(pose(Kind::TownHall, 256.0, 260.0, 0.0, 1.0)).unwrap();
        let houses: Vec<u16> = [150.0, 180.0, 330.0, 360.0].iter().map(|&x| game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap()).collect();
        game.npcs.clear();
        game.add_settlers(12);
        game.settlers_due = f32::NEG_INFINITY;
        game.set_stock(Cargo::Food, 3_000);
        game.set_stock(Cargo::Wood, 400);
        game.set_stock(Cargo::Stone, stone);
        run(&mut game, 5 * DAY_TICKS);
        let roofs: Vec<_> = houses.iter().map(|&h| game.buildings[h as usize].as_ref().map_or((0, 0), |b| (b.tier, b.style))).collect();
        (roofs, game.count(Cargo::Stone))
    };
    let (roofs, left) = town(ROOF_STONE_KEPT + 4 * ROOF_STONE);
    let shingled = roofs.iter().filter(|&&r| r == (2, 1)).count() as u32;
    assert!(shingled > 0 && roofs.iter().all(|&(t, s)| t <= 2 && s == t - 1), "under shingles, and no tiles without bricks: {roofs:?}");
    assert!(left >= ROOF_STONE_KEPT, "the town's own stone kept: {left}");
    assert!(town(ROOF_STONE_KEPT).0.iter().all(|&r| r == (1, 0)), "none to spare: thatch");
    let mut game = bare_game(61);
    game.place_built(pose(Kind::TownHall, 256.0, 260.0, 0.0, 1.0)).unwrap();
    let big = game.place_built(pose(Kind::TownHouse, 150.0, 140.0, 0.0, 1.0)).unwrap();
    let price = ashenfort::sim::homes::next_roof(game.buildings[big as usize].as_ref().unwrap());
    assert_eq!(price, Some((Cargo::Stone, 2 * ROOF_STONE)), "a town house's is double");
    // Damaged, a house is mended before its roof.
    game.buildings[big as usize].as_mut().unwrap().roofing = true;
    game.batter(big, 0.5);
    run(&mut game, 40);
    assert!(!game.buildings[big as usize].as_ref().unwrap().roofing, "the roof of a damaged house waits");
}

/// A building burnt down is marked out again as it stood - the same kind,
/// place and way round, past its lock - once the dead have gone from the
/// town, not while they are near (the owner, 2026-11-26).
#[test]
fn a_building_burnt_down_is_marked_out_again() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = bare_game(83);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 210.0, 300.0, 330.0] {
        game.place_built(pose(Kind::House, x, 190.0, 0.0, 1.0)).unwrap();
    }
    // (A carpenter's, locked till a forester stands: none does.)
    let shop = game.place_built(pose(Kind::Carpenter, 360.0, 340.0, 0.0, -1.0)).unwrap();
    let was = game.buildings[shop as usize].as_ref().unwrap().pose;
    assert!(game.locked(Kind::Carpenter).is_some());
    game.add_settlers(10);
    game.settlers_due = -1000.0;
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 500);
    game.autonomy = true;
    game.clock.tick = (GRACE_DAYS + 1) as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    let mut dead = Skeleton::new(0, 20.0, 20.0, DeadKind::Skeleton);
    (dead.hp, dead.wait) = (99, u16::MAX);
    game.skeletons.push(dead);
    game.buildings[shop as usize].as_mut().unwrap().burning = 1;
    let carpenters = |g: &Game| g.buildings.iter().flatten().filter(|b| b.kind() == Kind::Carpenter).map(|b| ((b.pose.x, b.pose.y, b.pose.dx, b.pose.dy), b.built)).collect::<Vec<_>>();
    for _ in 0..(BURN_TICKS + 1200) / 100 {
        run(&mut game, 100);
        if let Some(d) = game.skeletons.first_mut() {
            d.hp = 99;
        }
    }
    assert!(carpenters(&game).is_empty() && game.rebuilds.len() == 1, "burnt down, to be put back - not while the dead are near: {:?}", carpenters(&game));
    game.skeletons.clear();
    // (By day: a building burns out in 14 hours since 2026-11-29, and it
    // is night by now.)
    for _ in 0..DAY_TICKS / 100 {
        run(&mut game, 100);
        if !carpenters(&game).is_empty() {
            break;
        }
    }
    let now = carpenters(&game);
    assert_eq!(now.len(), 1, "marked out again once the dead are gone");
    let (p, built) = now[0];
    assert!(!built && p == (was.x, was.y, was.dx, was.dy), "as it stood: {p:?} for {:?}", (was.x, was.y, was.dx, was.dy));
    assert!(game.rebuilds.is_empty() && game.ruins.is_empty(), "its ruin cleared away");
}

/// The town of `an_arrowsmith_and_a_weaponsmith_by_summer`, on the first
/// day of its first summer.
fn arms_town() -> Game {
    let mut world = World::blank(1024);
    for y in 0..1024 {
        for x in 900..1024 {
            world.ground[y * 1024 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 73);
    game.world.nodes = vec![(700.0, 200.0, G_ROCK), (300.0, 200.0, G_COAL), (300.0, 820.0, G_IRON)];
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    game.place_built(pose(Kind::Woodcutter, 380.0, 380.0, 0.0, 1.0)).unwrap();
    for x in [450.0, 480.0, 545.0, 575.0] {
        for y in [440.0, 590.0] {
            game.place_built(pose(Kind::House, x, y, 0.0, 1.0)).unwrap();
        }
    }
    game.add_settlers(30 + AS_BEFORE);
    game.settlers_due = -1000.0;
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 5_000);
    game.autonomy = true;
    game.clock.tick = SEASON_DAYS as u64 * DAY_TICKS as u64;
    game
}

/// Arms by summer (the owner, 2026-11-26): left to the villagers, with no
/// garrison to arm, the first arrowsmith is marked before summer's 5th day,
/// and within summer a weaponsmith - its stone quarry, coal mine, iron mine
/// and smelter first, each standing before the next is marked (the owner,
/// 2026-11-29), so that it is unlocked by then. (By the end of summer's 7th
/// day till 2026-11-30, when the iron mine wanted a coal mine only marked;
/// the iron mine's 40 stone, the owner's, has it built a day later.) With the
/// raids on: no day waited for since 2026-12-01 (the owner: "no building
/// should be locked to a timestamp"; the iron mine waited for autumn and the
/// weaponsmith for the first wave from 2026-11-27, and this ran with the
/// raids off).
#[test]
fn an_arrowsmith_and_a_weaponsmith_by_summer() {
    let mut game = arms_town();
    game.raids = true;
    let of = |g: &Game, k: Kind| g.buildings.iter().flatten().filter(|b| b.kind() == k).count();
    let mut arrows = None;
    while game.clock.day() < 2 * SEASON_DAYS {
        run(&mut game, 100);
        if arrows.is_none() && of(&game, Kind::Arrowsmith) > 0 {
            arrows = Some(game.clock.day());
        }
    }
    let kinds: Vec<(&str, usize)> = [Kind::Mine, Kind::CoalMine, Kind::CharcoalBurner, Kind::IronMine, Kind::Smelter, Kind::TileKiln, Kind::Arrowsmith, Kind::Weaponsmith].iter().map(|&k| (k.name(), of(&game, k))).collect();
    assert!(arrows.is_some_and(|d| d < SEASON_DAYS + 4), "an arrowsmith before summer's 5th day: on day {arrows:?}");
    assert!(of(&game, Kind::Weaponsmith) > 0, "a weaponsmith within summer: {kinds:?}");
    assert!(of(&game, Kind::IronMine) > 0 && of(&game, Kind::Smelter) > 0, "its iron mine and smelter: {kinds:?}");
}

/// With the raids on the villagers' iron goes step by step as the player's
/// does, with no day to wait for (the owner, 2026-11-29): the iron mine
/// marked only once a coal mine stands, the weaponsmith once a smelter does
/// - and by summer's 7th day the fletcher and the woodwright are marked.
#[test]
fn the_villagers_iron_goes_step_by_step() {
    let mut game = arms_town();
    game.raids = true;
    let of = |g: &Game, k: Kind| g.buildings.iter().flatten().filter(|b| b.kind() == k).count();
    let built = |g: &Game, k: Kind| g.buildings.iter().flatten().any(|b| b.kind() == k && b.built);
    let wave = game.raid_day(0);
    let (mut mine, mut smith) = (None, None);
    // (Looked at after each step: what stands then stood when the next was
    // marked, within the step.)
    while game.clock.day() < wave && smith.is_none() {
        run(&mut game, 100);
        let day = game.clock.day();
        if day == SEASON_DAYS + 6 {
            assert!(of(&game, Kind::Arrowsmith) > 0 && of(&game, Kind::Woodwright) > 0, "a fletcher and a woodwright by summer's 7th day");
        }
        if mine.is_none() && of(&game, Kind::IronMine) > 0 {
            assert!(built(&game, Kind::CoalMine), "no iron mine before a coal mine stands");
            mine = Some(day);
        }
        if smith.is_none() && of(&game, Kind::Weaponsmith) > 0 {
            assert!(built(&game, Kind::Smelter), "no weaponsmith before a smelter stands");
            smith = Some(day);
        }
    }
    assert!(mine.is_some_and(|d| d < wave - SEASON_DAYS / 2), "the iron mine before autumn, not waiting for it: day {mine:?}");
    assert!(smith.is_some_and(|d| d < wave), "a weaponsmith before the first wave's day ({wave}): day {smith:?}");
}

/// The villagers' first clay pit stands by the sixth day of spring, in a
/// town started as a new game starts (the owner, 2026-11-26).
#[test]
fn the_first_clay_pit_stands_by_the_sixth_day_of_spring() {
    let mut world = World::blank(2048);
    for y in 0..2048 {
        for x in 1300..1400 {
            world.ground[y * 2048 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 71);
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    game.autonomy = true;
    let by = 6 * DAY_TICKS as u64;
    let built = |g: &Game| g.buildings.iter().flatten().any(|b| b.kind() == Kind::ClayPit && b.built);
    while game.clock.tick < by && !built(&game) {
        game.tick();
    }
    assert!(built(&game), "a clay pit built by the end of spring 6 (day {}, pit {:?})", game.clock.day(), game.buildings.iter().flatten().find(|b| b.kind() == Kind::ClayPit).map(|b| (b.progress, b.kind().build_work())));
}

/// Bricks come early (the owner, 2026-11-26). In the first spring, with no
/// iron mine, no house of tier 2 and no kiln, nobody marks a clay pit; an
/// iron mine placed, the villagers mark a clay pit by the water - some 600
/// px off, beyond the 320 they looked before - and a brick kiln, with no
/// stone in store, and with it the first charcoal burner for its coal (the
/// owner, 2026-12-02; no coal mine marked); from the first day of summer a
/// second kiln.
#[test]
fn bricks_are_started_by_an_iron_mine_and_by_summer() {
    let mut world = World::blank(2048);
    for y in 0..2048 {
        for x in 1620..1700 {
            world.ground[y * 2048 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 71);
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    game.place_built(pose(Kind::Woodcutter, 880.0, 880.0, 0.0, 1.0)).unwrap();
    for x in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, x, 960.0, 0.0, 1.0)).unwrap();
    }
    game.add_settlers(16);
    game.settlers_due = -1000.0;
    game.set_stock(Cargo::Food, 3_000);
    game.set_stock(Cargo::Wood, 3_000);
    game.set_stock(Cargo::Stone, 0);
    // (Coal enough that none is short: a charcoal burner comes with the
    // kiln, not for want of coal.)
    game.set_stock(Cargo::Coal, 100);
    game.autonomy = true;
    // (Past the first days, which are the player's: GRACE_DAYS.)
    game.clock.tick = (GRACE_DAYS + 1) as u64 * DAY_TICKS as u64;
    let of = |g: &Game, k: Kind| g.buildings.iter().flatten().filter(|b| b.kind() == k).count();
    run(&mut game, FAR_INSTALL_DELAY as u32 + DAY_TICKS / 2);
    // (The first clay pit comes in any case, since 2026-11-26; no kiln yet.)
    assert_eq!(of(&game, Kind::TileKiln), 0, "no bricks wanted yet in spring");
    assert_eq!(of(&game, Kind::CharcoalBurner), 0, "nor coal for them");
    game.world.nodes = vec![(1024.0, 1420.0, G_IRON)];
    game.place_built(pose(Kind::IronMine, 1024.5, 1420.5, 0.0, -1.0)).unwrap();
    run(&mut game, DAY_TICKS);
    let pit = game.buildings.iter().flatten().find(|b| b.kind() == Kind::ClayPit).map(|b| (b.pose.x, b.pose.y));
    assert!(pit.is_some_and(|p| p.0 - 1024.0 > 320.0), "a clay pit by the water, beyond 320 px: {pit:?}");
    assert_eq!(of(&game, Kind::TileKiln), 1, "a brick kiln for the iron mine, no stone in store");
    assert_eq!(of(&game, Kind::CharcoalBurner), 1, "and the first charcoal burner with it, for its coal");
    assert!(game.clock.day() < SEASON_DAYS, "still spring");
    let summer = SEASON_DAYS as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
    let left = (summer - game.clock.tick) as u32;
    run(&mut game, left);
    assert_eq!(of(&game, Kind::TileKiln), BRICK_KILNS, "two kilns from summer on");
}

/// A clay pit stands by water again (the owner, 2026-11-30: the villagers
/// had dug one among the farms): water within CLAY_WATER of it, for the
/// player and the villagers alike. With the only water outside every build
/// area the villagers found none - not one by the town; with a shore in
/// the area, one there, its dug end clear of the water.
#[test]
fn a_clay_pit_stands_by_water() {
    let mut world = World::blank(2048);
    for y in 0..2048 {
        // (The shore off the 4 px grid the villagers look along: a pit
        // 24 px inland of it, as till 2026-11-30, stood out over the water.)
        for x in 1898..2048 {
            world.ground[y * 2048 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 71);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    let planner = game.plan_by_hall().expect("a planner");
    game.place_built(pose(Kind::Woodcutter, 880.0, 880.0, 0.0, 1.0)).unwrap();
    // The player: away from the water refused, by it allowed.
    assert_eq!(game.check_place(&pose(Kind::ClayPit, 1300.5, 1300.5, -1.0, 0.0)).err(), Some("A CLAY PIT MUST STAND BY WATER"));
    let pit = |x: f32| pose(Kind::ClayPit, x, 600.5, 1.0, 0.0);
    let reach = (1700..1898).rev().map(|x| x as f32 + 0.5).find(|&x| game.check_place(&pit(x)).is_err_and(|e| e == "A CLAY PIT MUST STAND BY WATER")).expect("too far at some point");
    assert!(game.check_place(&pit(reach + 1.0)).is_ok(), "allowed a pixel nearer the water ({reach})");
    let gap = 1898.0 - (reach + 1.0);
    assert!(gap > CLAY_WATER, "the pit's middle more than CLAY_WATER from the water, its side within it: {gap}");
    // The villagers: the water beyond the build area, so no pit at all.
    game.buildings[planner as usize].as_mut().unwrap().zone[0] = 50;
    run(&mut game, FAR_INSTALL_DELAY as u32 + 100);
    assert!(!game.found_clay_pit((1024.0, 1024.0)), "no shore in the build area: no pit");
    assert!(!game.buildings.iter().flatten().any(|b| b.kind() == Kind::ClayPit), "and none by the town");
    // The build area out to the water: one at the shore.
    game.buildings[planner as usize].as_mut().unwrap().zone[0] = 100;
    assert!(game.found_clay_pit((1024.0, 1024.0)), "a shore in the build area: a pit");
    let at = game.buildings.iter().flatten().find(|b| b.kind() == Kind::ClayPit).map(|b| b.pose.x).unwrap();
    assert!(at > 1800.0, "by the water: {at}");
}

/// Tiles: a clay pit stands only by water; it digs clay, and the tile kiln
/// fires it with wood into the roof tiles a shingled house earning its tiles
/// waits for - carried there and laid, the house a tier up under tiles.
#[test]
fn a_clay_pit_and_a_tile_kiln_roof_a_house_in_tiles() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 440..512 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 63);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 260.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    // (The industry starts with a forester.)
    game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    // (Anywhere since 2026-11-26, the owner: "clay anywhere" - the
    // villagers still look for a shore first.)
    // The villagers mark theirs at the bank nearest the town hall (once the
    // hall's way-finding is made, a moment after it stands).
    run(&mut game, FAR_INSTALL_DELAY as u32 + 100);
    assert!(game.found_clay_pit((256.0, 260.0)), "a clay pit marked");
    let pit = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::ClayPit)).expect("the clay pit") as u16;
    let at = game.buildings[pit as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap();
    assert!(at.0 > 380.0 && (at.1 - 260.0).abs() < 60.0, "by the water, near the town: {at:?}");
    game.finish(pit);
    game.place_built(pose(Kind::TileKiln, 330.0, 330.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 180.0, 140.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 3_000);
    game.set_stock(Cargo::Wood, 300);
    // (Coal to fire with: since 2026-12-02, not wood.)
    game.set_stock(Cargo::Coal, 100);
    // The house a tier up already, under shingles, and earning its tiles.
    {
        let b = game.buildings[house as usize].as_mut().unwrap();
        (b.tier, b.style, b.roofing) = (2, 1, true);
    }
    game.roofs.push(house);
    run(&mut game, 6 * DAY_TICKS);
    let b = game.buildings[house as usize].as_ref().unwrap();
    assert_eq!((b.tier, b.style), (3, 2), "the house a tier up under tiles: clay {} tiles {} at the house {}", game.clay, game.roof_tiles, b.goods[Cargo::RoofTiles as usize]);
}

/// A mushroom farm grows forage on wood in winter too, when the woods give
/// nothing (the owner, 2026-12-02): MUSHROOM_WOOD wood into MUSHROOM_FOOD
/// forage a batch, about MUSHROOM_BATCHES batches a day for its growers
/// (fewer in the short winter days, as all work follows the light) - while
/// the town is short of food.
#[test]
fn a_mushroom_farm_grows_forage_from_wood_in_winter() {
    let mut game = bare_game(64);
    game.place_built(pose(Kind::TownHall, 256.0, 260.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::MushroomFarm, 330.0, 360.0, 0.0, 1.0)).unwrap();
    for x in [140.0, 180.0, 330.0, 370.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    game.npcs.clear();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    // (Short of food by the player's minimum target.)
    game.apply(Command::MinTarget(Cargo::Food, 50_000)).unwrap();
    let _ = game.apply(Command::Prioritise(farm, true));
    while game.clock.season() != ashenfort::time::WINTER {
        game.clock.tick += DAY_TICKS as u64;
    }
    run(&mut game, DAY_TICKS);
    let b = game.buildings[farm as usize].as_ref().unwrap();
    // (Its growers fetch the wood a load at a time: what lies at the farm
    // for the next batches is in hand, not used.)
    let (made, wood) = (b.made[0], game.count(Cargo::Wood) + b.input as u32);
    run(&mut game, 2 * DAY_TICKS);
    let b = game.buildings[farm as usize].as_ref().unwrap();
    let batches = (b.made[0] - made) / MUSHROOM_FOOD as u32;
    assert_eq!(game.clock.season(), ashenfort::time::WINTER);
    assert_eq!(b.workers, MUSHROOM_GROWERS, "a full crew");
    assert!((3..=2 * MUSHROOM_BATCHES + 1).contains(&batches), "about {MUSHROOM_BATCHES} batches a day, fewer in winter: {batches} in two days");
    // (The wood it grew on gone from the count and the farm, MUSHROOM_WOOD
    // a batch - give or take the one under way.)
    let used = wood - game.count(Cargo::Wood) - b.input as u32;
    eprintln!("mushroom farm in winter: {batches} batches in two days, {} forage, {used} wood", batches * MUSHROOM_FOOD as u32);
    assert!(used.abs_diff(batches * MUSHROOM_WOOD as u32) <= MUSHROOM_WOOD as u32, "{used} wood used for {batches} batches");
}

/// A wall's builders work on past the evening, two hours (WALL_OVERTIME),
/// while a house's stop (the owner, 2026-11-26).
#[test]
fn walls_are_built_into_the_evening() {
    let mut game = bare_game(64);
    game.place_built(pose(Kind::TownHall, 256.0, 300.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    for (c, n) in [(Cargo::Food, 3_000), (Cargo::Wood, 500), (Cargo::Stone, 500)] {
        game.set_stock(c, n);
    }
    let house = game.place(pose(Kind::House, 200.0, 330.0, 0.0, 1.0)).unwrap();
    let plan = game.plan_line(Kind::StoneWall, (150.0, 140.0), None, (360.0, 140.0), false);
    let line = game.place_line(plan, false).unwrap();
    let sections = game.lines[line as usize].as_ref().unwrap().sections.clone();
    let wall = |game: &Game| sections.iter().map(|&s| game.buildings[s as usize].as_ref().map_or(0, |b| b.progress)).sum::<u32>();
    // Past the evening, later than anyone's working day runs on its own
    // (T_STAGGER): the wall's builders still at it.
    run(&mut game, 60);
    let evening = game.clock.schedule().1;
    let late = (1.0 - T_EARLY) * T_STAGGER + 0.002;
    while game.clock.day_frac() < evening + late {
        game.tick();
    }
    let (house_then, wall_then) = (game.buildings[house as usize].as_ref().unwrap().progress, wall(&game));
    assert!(wall_then > 0, "the wall was begun first");
    while game.clock.day_frac() < evening + late + 0.03 {
        game.tick();
    }
    let at_wall = game.npcs.iter().filter(|n| sections.contains(&n.site)).count();
    assert!(at_wall > 0 && wall(&game) > wall_then, "late in the evening the wall still goes up: {at_wall} at it, {wall_then} -> {}", wall(&game));
    assert_eq!(game.buildings[house as usize].as_ref().unwrap().progress, house_then, "the house's work stopped at the evening");
}

/// With a garrison's card open, a right click on the map sets its rally
/// point there; a right drag still moves the view, and with a building in
/// hand a right click only puts it away (the owner, 2026-11-26).
#[test]
fn a_right_click_sets_the_open_garrisons_rally_point() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Session, Tool};
    let mut session = Session::new(64, 64);
    session.game = bare_game(64);
    session.game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let g = session.game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    session.pinned = Some(g);
    (session.cam.x, session.cam.y, session.cam.zoom) = (260.0, 310.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    // (Left of the garrison's panel, which stands beside its card at the right.)
    let at = session.cam.to_frame(w, h, 70.0, 330.0);
    let mut click = |s: &mut Session| {
        s.frame(&Input { mx: at.0, my: at.1, right_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: at.0, my: at.1, ..Default::default() }, 0.0, &mut world, &mut ui);
    };
    session.tool = Tool::Build(Kind::House);
    click(&mut session);
    assert!(session.game.buildings[g as usize].as_ref().unwrap().rally.is_none(), "a building in hand: only put away");
    assert!(session.tool == Tool::None, "and the building put away");
    click(&mut session);
    let rally = session.game.buildings[g as usize].as_ref().unwrap().rally;
    assert!(rally.is_some_and(|(x, y)| (x - 70.0).abs() < 2.0 && (y - 330.0).abs() < 2.0), "the rally point where clicked: {rally:?}");
}

/// Lays a wall (or moat) from `a` to `b` through `bend`, built at once.
fn lay(game: &mut Game, kind: Kind, a: (f32, f32), bend: Option<(f32, f32)>, b: (f32, f32)) -> u16 {
    let plan = game.plan_line(kind, a, bend, b, false);
    game.place_line(plan, true).unwrap_or_else(|why| panic!("a line {a:?} -> {b:?} refused: {why}"))
}

/// Can one get across the nav grid straight from north to south at `x`?
fn crossing_open(game: &Game, x: f32) -> bool {
    let c = CELL as f32;
    (0..512 / CELL as i32).all(|cy| game.nav.cost_at((x / c) as i32, cy) != 0)
}

/// Can one walk the nav grid from its north edge to its south, keeping
/// between x0 and x1?
fn passage(game: &Game, x0: f32, x1: f32) -> bool {
    let c = CELL as f32;
    let (a, b, n) = ((x0 / c) as i32, (x1 / c) as i32, 512 / CELL as i32);
    let mut seen = std::collections::HashSet::new();
    let mut stack: Vec<(i32, i32)> = (a..=b).map(|x| (x, 0)).filter(|&(x, y)| game.nav.cost_at(x, y) != 0).collect();
    while let Some((x, y)) = stack.pop() {
        if y == n - 1 {
            return true;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= a && nx <= b && ny >= 0 && ny < n && game.nav.cost_at(nx, ny) != 0 && seen.insert((nx, ny)) {
                stack.push((nx, ny));
            }
        }
    }
    false
}

/// A pass through the mountains narrower than WALL_MIN_LEN is walled off
/// by a wall from face to face, sealed into the rock at both ends (the
/// owner, 2026-11-25: "how can a wall be too short?").
#[test]
fn a_narrow_pass_is_walled_off() {
    for gap in [8, 16] {
        let mut world = World::blank(512);
        let (l, r) = (256 - gap / 2, 256 + gap / 2);
        for y in 200..300 {
            for x in 0..512 {
                if x < l || x >= r {
                    world.ground[y * 512 + x] = G_MOUNTAIN;
                }
            }
        }
        let mut game = Game::with_world(world, 41);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 256.0, 440.0, 0.0, -1.0)).unwrap();
        assert!(passage(&game, 0.0, 511.0), "a {gap} px pass open");
        let wall = lay(&mut game, Kind::StoneWall, (l as f32, 250.0), None, (r as f32, 250.0));
        let ends = game.lines[wall as usize].as_ref().unwrap().ends;
        assert!(ends.iter().all(|e| *e == ashenfort::sim::wall::End::Ground), "sealed into the rock at both ends: {ends:?}");
        assert!(!passage(&game, 0.0, 511.0), "the {gap} px pass shut");
    }
}

/// A wall laid from point to point - straight or bent through the point it
/// was dragged to - shuts the way with no gap, at any angle; its sections
/// own each pixel once; a gatehouse cut into it opens the way again.
#[test]
fn walls_shut_the_way_and_gatehouses_open_it() {
    let mut game = bare_game(41);
    game.place_built(pose(Kind::TownHall, 80.0, 440.0, 0.0, -1.0)).unwrap();
    let line = lay(&mut game, Kind::StoneWall, (60.0, 120.0), None, (460.0, 260.0));
    game.nav.rebuild(&game.world);
    for x in [150.0, 200.0, 256.0, 330.0, 420.0] {
        assert!(!crossing_open(&game, x), "the wall should shut the way at x {x}");
    }
    assert!(!passage(&game, 100.0, 420.0), "no way through between its ends");
    // Every pixel in one section only.
    let l = game.lines[line as usize].as_ref().unwrap();
    let mut seen = std::collections::HashSet::new();
    for &i in &l.sections {
        for &(x, y, ..) in &game.buildings[i as usize].as_ref().unwrap().line.as_ref().unwrap().px {
            assert!(seen.insert((x, y)), "pixel {x},{y} in two sections");
        }
    }
    assert!(l.sections.len() >= 12, "cut into sections about 32 px long ({})", l.sections.len());
    // A gatehouse cut in at the middle opens it.
    let mid = l.samples[l.samples.len() / 2];
    game.apply(Command::CutGate(mid.x, mid.y)).unwrap();
    let gate = *game.lines[line as usize].as_ref().unwrap().gates.last().unwrap();
    game.finish(gate);
    game.nav.rebuild(&game.world);
    assert!(passage(&game, 100.0, 420.0), "the gatehouse opens the way");
    // Bent: the curve passes the point it was bent through, and is shut along it.
    let mut game = bare_game(54);
    game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    let bent = lay(&mut game, Kind::StoneWall, (60.0, 250.0), Some((160.0, 190.0)), (260.0, 250.0));
    game.nav.rebuild(&game.world);
    let l = game.lines[bent as usize].as_ref().unwrap();
    assert!(l.samples.iter().any(|p| (p.x - 160.0).hypot(p.y - 190.0) < 1.0), "through the dragged point");
    let c = CELL as f32;
    for p in l.samples.iter().step_by(8) {
        assert_eq!(game.nav.cost_at((p.x / c) as i32, (p.y / c) as i32), 0, "the wall line is closed at {:.0},{:.0}", p.x, p.y);
    }
}

/// Where a road crosses a wall, a gatehouse goes in by itself, facing
/// across the wall; a road running along under it gets none.
#[test]
fn a_wall_across_a_road_gets_a_gatehouse() {
    let mut game = bare_game(49);
    game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    for y in 0..512 {
        for x in 397..404 {
            game.world.ground[y * 512 + x] = G_ROAD;
        }
    }
    let line = lay(&mut game, Kind::StoneWall, (300.0, 200.0), None, (470.0, 230.0));
    let l = game.lines[line as usize].as_ref().unwrap();
    assert_eq!(l.gates.len(), 1, "one gatehouse");
    let g = game.buildings[l.gates[0] as usize].as_ref().unwrap();
    assert!((g.pose.x - 400.5).abs() < 4.0, "on the road: {}", g.pose.x);
    game.nav.rebuild(&game.world);
    assert!(crossing_open(&game, 400.0), "the road runs on through it");
    // A road along under a wall: none.
    for x in 60..250 {
        for y in 298..302 {
            game.world.ground[y * 512 + x] = G_ROAD;
        }
    }
    let along = lay(&mut game, Kind::StoneWall, (80.0, 300.0), None, (230.0, 300.0));
    assert!(game.lines[along as usize].as_ref().unwrap().gates.is_empty(), "no gatehouse for a road along under it");
}

/// A wall's end near a mountainside is carried into the rock, the pocket
/// between filled: the way round its end is shut.
#[test]
fn a_wall_seals_against_the_mountain() {
    let mut world = World::blank(512);
    // A ragged rock face at x ~ 300, all the way down.
    for y in 0..512usize {
        let face = 300 + (y * 7 % 5);
        for x in face..512 {
            world.ground[y * 512 + x] = G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 60);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 100.0, 440.0, 0.0, -1.0)).unwrap();
    // From the map's west edge (sealed by the edge rows) to 14 px short of the rock, a little askew.
    let line = lay(&mut game, Kind::StoneWall, (40.0, 200.0), None, (286.0, 214.0));
    assert_eq!(game.lines[line as usize].as_ref().unwrap().ends[1], ashenfort::sim::wall::End::Ground, "the end is sealed");
    assert!((0..512 * 512).all(|i| !is_wall(game.world.cover[i]) || game.world.ground[i] != G_MOUNTAIN), "no wall painted on the rock");
    game.nav.rebuild(&game.world);
    // From the north of the wall, nothing reaches the south between the wall's end and the rock.
    let c = CELL as f32;
    let shut = (((286.0 / c) as i32)..((310.0 / c) as i32)).all(|cx| (((190.0 / c) as i32)..((240.0 / c) as i32)).any(|cy| game.nav.cost_at(cx, cy) == 0));
    assert!(shut, "no gap between the wall's end and the rock");
}

/// A section burnt or pulled down takes only its own pixels: the sections
/// either side stay whole, and the way opens only in the gap.
#[test]
fn a_wall_section_goes_alone() {
    let mut game = bare_game(61);
    // (Out of the way of the gap's straight crossing: its barn stands
    // across the columns under the gap when it is in the middle.)
    game.place_built(pose(Kind::TownHall, 400.0, 450.0, 0.0, -1.0)).unwrap();
    let line = lay(&mut game, Kind::StoneWall, (60.0, 200.0), None, (452.0, 200.0));
    let secs = game.lines[line as usize].as_ref().unwrap().sections.clone();
    let count = |game: &Game, i: u16| game.buildings[i as usize].as_ref().map_or(0, |b| b.line.as_ref().unwrap().px.iter().filter(|&&(x, y, ..)| is_wall(game.world.cover[game.world.idx(x as usize, y as usize)])).count());
    let (before, after) = (count(&game, secs[4]), count(&game, secs[6]));
    let gone = game.buildings[secs[5] as usize].as_ref().unwrap().line.as_ref().unwrap().px[0];
    game.bulldoze(gone.0 as f32 + 0.5, gone.1 as f32 + 0.5).unwrap();
    assert_eq!((count(&game, secs[4]), count(&game, secs[6])), (before, after), "the neighbours stay whole");
    game.nav.rebuild(&game.world);
    let open: Vec<f32> = (60..452).step_by(4).map(|x| x as f32).filter(|&x| crossing_open(&game, x)).collect();
    assert!(!open.is_empty() && open.iter().all(|&x| (x - gone.0 as f32).abs() < 40.0), "open only at the gap: {open:?}");
}

/// Any layout is allowed (the owner, 2026-11-25; refused until then): over
/// a house - left standing, the wall either side of it - across wide water,
/// short, bent sharply; a second wall started near the first's end joins it
/// exactly.
#[test]
fn wall_placement_rules_and_joins() {
    let mut game = bare_game(62);
    game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::House, 150.0, 150.0, 0.0, 1.0)).unwrap();
    // (Wider than a wall may cross: a river up to WALL_WATER_SPAN it does.)
    for y in 300..380 {
        for x in 0..512 {
            game.world.ground[y * 512 + x] = G_WATER;
        }
    }
    let refused = |game: &Game, a: (f32, f32), bend: Option<(f32, f32)>, b: (f32, f32)| game.plan_line(Kind::StoneWall, a, bend, b, false).error;
    assert_eq!(refused(&game, (200.0, 250.0), None, (200.0, 420.0)), None, "across water");
    assert_eq!(refused(&game, (100.0, 100.0), None, (110.0, 100.0)), None, "short");
    assert_eq!(refused(&game, (100.0, 230.0), Some((105.0, 180.0)), (110.0, 230.0)), None, "bent sharply");
    // Over the house: laid either side of it, the house untouched.
    let house: Vec<usize> = (0..512 * 512).filter(|&i| game.world.cover[i] >= C_BUILDING).collect();
    let plan = game.plan_line(Kind::StoneWall, (100.0, 150.0), None, (220.0, 150.0), false);
    assert_eq!(plan.error, None, "over a house");
    let px: Vec<(u16, u16)> = plan.pixels().collect();
    assert!(px.iter().any(|p| p.0 < 135) && px.iter().any(|p| p.0 > 165), "the wall either side of it");
    game.place_line(plan, true).unwrap();
    assert!(house.iter().all(|&i| game.world.cover[i] >= C_BUILDING && !is_wall(game.world.cover[i])), "the house's ground still the house's");
    let first = lay(&mut game, Kind::StoneWall, (60.0, 80.0), None, (200.0, 80.0));
    let second = lay(&mut game, Kind::StoneWall, (206.0, 85.0), None, (300.0, 160.0));
    let s = game.lines[second as usize].as_ref().unwrap();
    assert_eq!(s.ends[0], ashenfort::sim::wall::End::Line(first), "joined to the first wall");
    let start = s.samples.iter().find(|p| p.s == 0.0).unwrap();
    assert!((start.x - 200.0).abs() < 1.0 && (start.y - 80.0).abs() < 1.0, "starting exactly on its end: {:.1},{:.1}", start.x, start.y);
}

/// A gatehouse is stone (the owner, 2026-11-30: "make the gate house in
/// stone and not wood, visually i mean, add corner stones or protruding
/// corners like the tower has"): every pixel of one built is the stone
/// wall's or the way through - so the dead still take it for the wall -
/// and a corner stone stands out past each corner, beyond both its sides.
#[test]
fn a_gatehouse_is_stone_with_a_stone_at_each_corner() {
    let mut game = bare_game(59);
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    lay(&mut game, Kind::StoneWall, (60.0, 256.0), None, (452.0, 256.0));
    let g = game.cut_gate(256.0, 256.0).unwrap();
    game.finish(g);
    let gate = game.buildings[g as usize].as_ref().unwrap().pose;
    let mut odd = Vec::new();
    gate.pixels(0.0, |x, y, _, _| {
        let c = game.world.cover[game.world.idx(x as usize, y as usize)];
        if !is_stone_wall(c) && c != M_GATE {
            odd.push((x, y, c));
        }
    });
    assert!(odd.is_empty(), "all stone or the way through: {odd:?}");
    let (u, v) = (GATEHOUSE_LEN / 2.0 + GATE_CORNER / 2.0 - 1.5, WALL_WIDTH / 2.0 + 4.0 + GATE_CORNER / 2.0 - 1.5);
    for (su, sv) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let (x, y) = gate.world(su * u, sv * v);
        assert!(is_stone_wall(game.world.cover[game.world.idx(x as usize, y as usize)]), "a corner stone out past its corner at {x},{y}");
    }
}

/// Stairs onto a wall come down alone (the owner, 2026-11-30: "allow the
/// destruction of ramparts up onto the wall during construction and
/// after"): Clear on wall stairs, the wall going up and again built, takes
/// them and nothing else - even from a step that lies against the wall's
/// face; the wall keeps every section. (A wall is laid with no stairs of
/// its own since 2026-12-07; those of an older save: `tests/wall_path.rs`.)
#[test]
fn stairs_come_down_alone_and_the_wall_stays() {
    for built in [false, true] {
        let mut game = bare_game(58);
        game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
        let plan = game.plan_line(Kind::StoneWall, (60.0, 256.0), None, (452.0, 256.0), false);
        let wall = game.place_line(plan, built).unwrap();
        let counts = |g: &Game| g.lines[wall as usize].as_ref().map(|l| (l.sections.len(), l.stairs.len())).unwrap();
        let (sections, stairs) = counts(&game);
        assert_eq!(stairs, 0, "a wall is laid with no stairs");
        for (k, done) in [false, true].into_iter().enumerate() {
            let r = game.add_rampart(120.0 + k as f32 * 100.0, 256.0, 1.0).expect("wall stairs set on the wall");
            if done {
                game.finish(r);
            }
            assert_eq!(counts(&game), (sections, 1));
            let face = game.buildings[r as usize].as_ref().unwrap().line.as_ref().unwrap().px.iter().map(|&(x, y, ..)| (x as f32 + 0.5, y as f32 + 0.5)).min_by(|a, b| (a.1 - 256.0).abs().total_cmp(&(b.1 - 256.0).abs())).unwrap();
            game.apply(Command::Bulldoze(face.0, face.1)).unwrap();
            // (Built, they leave their stone in a stack where they stood.)
            assert!(game.buildings[r as usize].as_ref().is_none_or(|b| b.kind() != Kind::Rampart) && counts(&game) == (sections, 0), "the stairs gone, the wall whole (wall built: {built}, stairs: {done})");
            assert!(game.lines[wall as usize].as_ref().unwrap().ramparts.is_empty());
        }
    }
}

/// A moat dug along a wall lies outside it, its length, with a gap before
/// each gatehouse; it shuts the ground it lies on.
#[test]
fn a_moat_follows_its_wall_with_a_gap_at_the_gatehouse() {
    let mut game = bare_game(56);
    let hall = (256.0, 420.0);
    game.place_built(pose(Kind::TownHall, hall.0, hall.1, 0.0, -1.0)).unwrap();
    let wall = lay(&mut game, Kind::StoneWall, (80.0, 250.0), Some((240.0, 230.0)), (400.0, 260.0));
    let mid = { let l = game.lines[wall as usize].as_ref().unwrap(); l.samples[l.samples.len() / 2] };
    let gate = game.cut_gate(mid.x, mid.y).unwrap();
    game.finish(gate);
    let plan = game.plan_along(Kind::Moat, wall).unwrap();
    assert!(plan.error.is_none(), "the moat may be dug: {:?}", plan.error);
    let moat: Vec<(u16, u16)> = plan.pixels().collect();
    game.place_line(plan, true).unwrap();
    let (cx, cy) = hall;
    let wall_px: Vec<(f32, f32)> = (0..512 * 512).filter(|&i| is_wall(game.world.cover[i])).map(|i| ((i % 512) as f32, (i / 512) as f32)).collect();
    for &(x, y) in moat.iter().step_by(37) {
        let (x, y) = (x as f32, y as f32);
        let w = wall_px.iter().min_by(|a, b| (a.0 - x).hypot(a.1 - y).total_cmp(&(b.0 - x).hypot(b.1 - y))).unwrap();
        assert!((x - cx).hypot(y - cy) > (w.0 - cx).hypot(w.1 - cy), "outside the wall: {x},{y}");
    }
    let g = game.buildings[gate as usize].as_ref().unwrap().pose;
    let before = g.world(0.0, WALL_WIDTH / 2.0 + MOAT_GAP + MOAT_DEPTH / 2.0);
    assert!(moat.iter().all(|&(x, y)| (x as f32 - before.0).hypot(y as f32 - before.1) > 10.0), "a gap before the gatehouse");
    game.nav.rebuild(&game.world);
    let c = CELL as f32;
    assert!(game.nav.cost_at((before.0 / c) as i32, (before.1 / c) as i32) > 0, "the way out of the gatehouse stays open");
}

/// A gatehouse cut into a wall whose moat is dug already: the moat gets its
/// gap before it, as one dug after (it ran on across its way till
/// 2026-12-05), and the way out of it is open.
#[test]
fn a_gatehouse_cut_in_later_opens_its_moat() {
    let mut game = bare_game(56);
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    let wall = lay(&mut game, Kind::StoneWall, (80.0, 250.0), Some((240.0, 230.0)), (400.0, 260.0));
    let plan = game.plan_along(Kind::Moat, wall).unwrap();
    game.place_line(plan, true).unwrap();
    let mid = { let l = game.lines[wall as usize].as_ref().unwrap(); l.samples[l.samples.len() / 2] };
    let gate = game.cut_gate(mid.x, mid.y).unwrap();
    game.finish(gate);
    let before = game.buildings[gate as usize].as_ref().unwrap().pose.world(0.0, WALL_WIDTH / 2.0 + MOAT_GAP + MOAT_DEPTH / 2.0);
    let water = (0..512 * 512).filter(|&i| game.world.cover[i] == M_MOAT && ((i % 512) as f32 - before.0).hypot((i / 512) as f32 - before.1) < 10.0).count();
    assert_eq!(water, 0, "a gap before the gatehouse");
    assert!((0..512 * 512).any(|i| game.world.cover[i] == M_MOAT), "the rest of the moat still there");
    game.nav.rebuild(&game.world);
    let c = CELL as f32;
    assert!(game.nav.cost_at((before.0 / c) as i32, (before.1 / c) as i32) > 0, "the way out of the gatehouse open");
}

/// The living wade a moat, slowly (the owner, 2026-11-30: "make the moats
/// thicker like 50% thicker, make it so normal soldiers, and npcs can walk
/// across moats slowly"): one dug with no gap is 12 px of water, the ways of
/// villagers and soldiers lead across it - each of its cells dearer than
/// grass - the dead still pay COST_CLIMB there, and its water is walked at
/// MOAT_WADE_PACE.
#[test]
fn the_living_wade_a_moat_slowly() {
    let mut game = bare_game(57);
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    lay(&mut game, Kind::Moat, (60.0, 256.0), None, (452.0, 256.0));
    game.nav.rebuild(&game.world);
    let water: Vec<usize> = (200..312).map(|y| game.world.idx(256, y)).filter(|&i| game.world.cover[i] == M_MOAT).collect();
    assert!(water.len() >= 11, "15 px across, 12 of them water: {}", water.len());
    // The way from 70 px north of it to 70 px south: straight through
    // (under 45 cells), not round an end of it (103 without the wading).
    let n = game.nav.n;
    let goal = (256 / CELL, 330 / CELL);
    let cells = |grid: &[u8]| {
        let f = build_field(grid, n, goal, None);
        let (mut x, mut y, mut k) = (256 / CELL as i32, 180 / CELL as i32, 0);
        while f.dir_at(x, y) < ashenfort::sim::nav::DIR_GOAL && k < 1_000 {
            let (dx, dy) = ashenfort::sim::nav::DIRS[f.dir_at(x, y) as usize];
            (x, y, k) = (x + dx, y + dy, k + 1);
        }
        k
    };
    assert!(cells(&game.nav.cost) < 45 && cells(&game.nav.wade) < 45, "villagers' and soldiers' ways across it: {} and {} cells", cells(&game.nav.cost), cells(&game.nav.wade));
    let mid = water[water.len() / 2];
    let (cx, cy) = (256 / CELL as i32, (mid / 512) as i32 / CELL as i32);
    assert!(game.nav.cost_at(cx, cy) as u32 > 2 * COST_GRASS, "dearer than grass: {}", game.nav.cost_at(cx, cy));
    assert_eq!(game.nav.dead_costs()[cy as usize * n + cx as usize] as u32, COST_CLIMB, "the dead climb it as before");
    assert_eq!(game.world.pace_at(mid), MOAT_WADE_PACE, "waded slowly");
}

/// The wall tool, driven as a player would: press where it starts, drag to
/// where it ends and let go; drag the diamond halfway along - it becomes a
/// point of the wall, a square - to bend it; press Enter. The wall laid is
/// the one drawn: one wall, rounded at the point the diamond was left at.
/// (Till 2026-12-07 the diamond bent its length through itself.)
#[test]
fn a_wall_is_drawn_out_and_bent_by_its_marker() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Key, Session, Tool};
    let mut session = Session::new(64, 63);
    session.game = bare_game(63);
    session.game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    (session.cam.x, session.cam.y, session.cam.zoom) = (220.0, 200.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    session.pick(Tool::Build(Kind::StoneWall));
    let mut step = |s: &mut Session, (x, y): (f32, f32), pressed: bool, down: bool, keys: Vec<Key>| {
        let (fx, fy) = s.cam.to_frame(w, h, x, y);
        let input = Input { mx: fx * UI_DETAIL as i32, my: fy * UI_DETAIL as i32, world_mouse: Some((fx, fy)), left_pressed: pressed, left_down: down, keys, ..Default::default() };
        s.frame(&input, 0.016, &mut world, &mut ui);
    };
    let (a, b, bend) = ((140.0, 200.0), (300.0, 210.0), (220.0, 170.0));
    step(&mut session, a, true, true, vec![]);
    step(&mut session, (220.0, 205.0), false, true, vec![]);
    step(&mut session, b, false, true, vec![]);
    step(&mut session, b, false, false, vec![]);
    assert!(session.game.lines.is_empty(), "nothing built yet");
    // The marker starts halfway: drag it up to bend the wall.
    step(&mut session, (220.0, 205.0), true, true, vec![]);
    step(&mut session, (220.0, 180.0), false, true, vec![]);
    step(&mut session, bend, false, true, vec![]);
    step(&mut session, bend, false, false, vec![]);
    // (To the pixel: the cursor is at a pixel's middle.)
    let pts = session.wall_points().0;
    assert!(pts.len() == 3 && pts.iter().zip([a, bend, b]).all(|(p, q)| (p.0 - q.0).abs() < 1.0 && (p.1 - q.1).abs() < 1.0), "the diamond dragged is a point of the wall: {pts:?}");
    step(&mut session, bend, false, false, vec![Key::Confirm]);
    let lines: Vec<_> = session.game.lines.iter().flatten().collect();
    assert_eq!(lines.len(), 1, "one wall laid");
    let l = lines[0];
    let off = |q: (f32, f32)| l.samples.iter().map(|p| (p.x - q.0).hypot(p.y - q.1)).fold(f32::MAX, f32::min);
    assert!(off(bend) < 12.0 && off((220.0, 205.0)) > 20.0 && l.corners.is_empty(), "bent to the marker, rounded there: {} px off it", off(bend));
    let start = l.samples.iter().find(|p| p.s == 0.0).unwrap();
    assert!((start.x - a.0).abs() < 1.5 && (start.y - a.1).abs() < 1.5, "from where it was started");
}

/// A wall drawn out length after length (the owner, 2026-11-22): the first
/// by a drag, each next by a click where it ends, the wall following the
/// cursor in between; a joint dragged takes both its lengths along; and
/// nothing is laid until a right click builds all of it. Esc drops it all.
#[test]
fn a_wall_is_drawn_out_in_lengths_and_built_at_once() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Key, Session, Tool};
    let mut session = Session::new(64, 63);
    session.game = bare_game(63);
    session.game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    (session.cam.x, session.cam.y, session.cam.zoom) = (240.0, 200.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    session.pick(Tool::Build(Kind::StoneWall));
    // (left pressed, left down, right down)
    let mut step = |s: &mut Session, (x, y): (f32, f32), (pressed, down, right): (bool, bool, bool), keys: Vec<Key>| {
        let (fx, fy) = s.cam.to_frame(w, h, x, y);
        let input = Input { mx: fx * UI_DETAIL as i32, my: fy * UI_DETAIL as i32, world_mouse: Some((fx, fy)), left_pressed: pressed, left_down: down, right_down: right, keys, ..Default::default() };
        s.frame(&input, 0.016, &mut world, &mut ui);
    };
    let (up, press, held) = ((false, false, false), (true, true, false), (false, true, false));
    let (a, b, c, d) = ((100.0, 200.0), (200.0, 200.0), (300.0, 200.0), (380.0, 150.0));
    let draw = |s: &mut Session, step: &mut dyn FnMut(&mut Session, (f32, f32), (bool, bool, bool), Vec<Key>)| {
        // The first length by a drag; the next two by a click each.
        step(s, a, press, vec![]);
        step(s, (150.0, 200.0), held, vec![]);
        step(s, b, held, vec![]);
        step(s, b, up, vec![]);
        for p in [c, d] {
            step(s, p, up, vec![]);
            step(s, p, press, vec![]);
            step(s, p, up, vec![]);
        }
    };
    draw(&mut session, &mut step);
    assert!(session.game.lines.is_empty(), "nothing laid while it is drawn out");
    // Esc drops all of it.
    step(&mut session, (250.0, 120.0), up, vec![Key::Cancel]);
    step(&mut session, (250.0, 120.0), (false, false, true), vec![]);
    step(&mut session, (250.0, 120.0), up, vec![]);
    assert!(session.game.lines.is_empty() && session.tool == Tool::None, "dropped: a right click then puts the tool away");
    // Drawn again; the joint between the first two lengths dragged down;
    // a right click keeps it all (the owner, 2026-11-23); its window's
    // BUILD builds the three lengths, and the tool stays in hand.
    session.pick(Tool::Build(Kind::StoneWall));
    assert!(session.menu.is_none(), "the build list closed once the wall is in hand");
    draw(&mut session, &mut step);
    let joint = (200.0, 230.0);
    step(&mut session, b, press, vec![]);
    step(&mut session, (200.0, 215.0), held, vec![]);
    step(&mut session, joint, held, vec![]);
    step(&mut session, joint, up, vec![]);
    step(&mut session, (250.0, 120.0), (false, false, true), vec![]);
    step(&mut session, (250.0, 120.0), up, vec![]);
    assert!(session.game.lines.is_empty(), "a right click builds nothing");
    // (Its BUILD and DROP are the buttons drawn last frame.)
    let spots = session.close_spots();
    assert_eq!(spots.len(), 3, "the wall's window, with BUILD, FLIP and DROP");
    let build = spots[0];
    session.frame(&Input { mx: build.0 + 4, my: build.1 + 4, left_pressed: true, left_down: true, ..Default::default() }, 0.016, &mut world, &mut ui);
    let lines: Vec<_> = session.game.lines.iter().flatten().collect();
    assert_eq!(lines.len(), 1, "its three lengths laid as one wall (a wall each till 2026-12-07)");
    assert!(session.tool == Tool::Build(Kind::StoneWall), "the wall tool still in hand");
    let l = lines[0];
    let at = |s: f32| l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len).min_by(|p, q| (p.s - s).abs().total_cmp(&(q.s - s).abs())).map(|p| (p.x, p.y)).unwrap();
    let near = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1) < 2.0;
    assert!(near(at(0.0), a) && near(at(l.len), d), "from its start to the last click: {:?} to {:?}", at(0.0), at(l.len));
    // (Each point between rounded: the wall passes a few pixels inside it.)
    let off = |q: (f32, f32)| l.samples.iter().map(|p| (p.x - q.0).hypot(p.y - q.1)).fold(f32::MAX, f32::min);
    assert!(off(joint) < 7.0 && off(c) < 7.0 && off(b) > 20.0, "by the joint as dragged and the second click: {} and {} px off them", off(joint), off(c));
}

/// With the cursor on a length already drawn out (the owner, 2026-11-23),
/// as on one of its markers, no next length is offered and a click ends
/// none there: only off the wall is the next length drawn on to the cursor.
#[test]
fn no_next_length_is_offered_on_a_wall_being_drawn() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Session, Tool};
    let mut session = Session::new(64, 63);
    session.game = bare_game(63);
    session.game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    (session.cam.x, session.cam.y, session.cam.zoom) = (240.0, 200.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    session.pick(Tool::Build(Kind::StoneWall));
    // (left pressed, left down, right down)
    let mut step = |s: &mut Session, (x, y): (f32, f32), (pressed, down, right): (bool, bool, bool)| {
        let (fx, fy) = s.cam.to_frame(w, h, x, y);
        let input = Input { mx: fx * UI_DETAIL as i32, my: fy * UI_DETAIL as i32, world_mouse: Some((fx, fy)), left_pressed: pressed, left_down: down, right_down: right, ..Default::default() };
        s.frame(&input, 0.016, &mut world, &mut ui);
    };
    let (up, press, held) = ((false, false, false), (true, true, false), (false, true, false));
    // Two lengths: the first by a drag, the second by a click.
    step(&mut session, (100.0, 200.0), press);
    step(&mut session, (150.0, 200.0), held);
    step(&mut session, (200.0, 200.0), held);
    step(&mut session, (200.0, 200.0), up);
    step(&mut session, (300.0, 200.0), up);
    step(&mut session, (300.0, 200.0), press);
    step(&mut session, (300.0, 200.0), up);
    // Off the wall: the next length, on to the cursor.
    step(&mut session, (340.0, 140.0), up);
    assert!(session.wall_offered, "the next length offered on open ground");
    // On the first length, between its markers (they are at 100, 150 and
    // 200), and at its edge: none - and a click there ends none.
    for on in [(125.0, 200.0), (175.0, 206.0)] {
        step(&mut session, on, up);
        assert!(!session.wall_offered, "none offered on the wall at {on:?}");
        step(&mut session, on, press);
        step(&mut session, on, up);
        assert!(!session.wall_offered, "nor after a click there");
    }
    // Just off it again: offered.
    step(&mut session, (175.0, 216.0), up);
    assert!(session.wall_offered, "offered again off the wall");
    // Built (its window's BUILD): still the two lengths, one wall.
    step(&mut session, (340.0, 140.0), up);
    let build = session.close_spots()[0];
    session.frame(&Input { mx: build.0 + 4, my: build.1 + 4, left_pressed: true, left_down: true, ..Default::default() }, 0.016, &mut world, &mut ui);
    let lines: Vec<_> = session.game.lines.iter().flatten().collect();
    assert!(lines.len() == 1 && (lines[0].len - 200.0).abs() < 2.0, "the clicks on the wall ended no length: {} px", lines[0].len);
}

/// A notice under the top bar when the dead set out, saying from where; its
/// X dismisses it (the owner, 2026-11-20).
#[test]
fn the_dead_coming_raises_a_notice_that_can_be_dismissed() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{note_close, note_rects, Input, Session};
    let mut session = Session::new(64, 68);
    let c = session.game.world.size as f32 / 2.0;
    session.game.place_built(pose(Kind::TownHall, c, c, 0.0, 1.0)).unwrap();
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    session.paused = true;
    session.frame(&Input::default(), 0.0, &mut world, &mut ui);
    assert!(session.notes.is_empty(), "no notice before a raid");
    session.game.raids_sent += 1;
    session.game.raid_from = Some((c + 300.0, c - 300.0));
    session.frame(&Input::default(), 0.0, &mut world, &mut ui);
    assert_eq!(session.notes.len(), 1, "the dead have come");
    assert!(session.notes[0].title.contains("DEAD") && session.notes[0].line.contains("NORTH-EAST"), "{} - {}", session.notes[0].title, session.notes[0].line);
    let (x, y, w, h) = note_close(note_rects(ui.w as i32, &session.notes)[0]);
    session.frame(&Input { mx: x + w / 2, my: y + h / 2, left_pressed: true, ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!(session.notes.is_empty(), "its X dismisses it");
}

/// A figure typed (here the town's population cap): its digits typed,
/// Enter sets it, and the digits do not change the game's speed while
/// typed (the owner, 2026-11-20: an input field to type in, as well as -
/// and +).
#[test]
fn a_figure_is_typed_in() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Key, Session, CAP_TYPING};
    let mut session = Session::new(64, 67);
    let c = session.game.world.size as f32 / 2.0;
    session.game.place_built(pose(Kind::TownHall, c, c, 0.0, 1.0)).unwrap();
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    session.people = true;
    session.typing = Some((CAP_TYPING, 0, String::new()));
    let speed = session.speed;
    session.frame(&Input { typed: vec!['3', '5'], keys: vec![Key::Speed(3)], ..Default::default() }, 0.0, &mut world, &mut ui);
    assert_eq!(session.speed, speed, "digits typed do not change the speed");
    session.frame(&Input { keys: vec![Key::Confirm], ..Default::default() }, 0.0, &mut world, &mut ui);
    assert_eq!(session.game.pop_cap, 35, "Enter sets it");
    assert!(session.typing.is_none(), "and the field is left");
}
/// With a building in hand the wheel only zooms; F flips it front to back -
/// a point ahead of its middle is as far behind it, the door on the other
/// side, a house's too - and a second F flips it back; there is no R; and
/// Q/E turn it at TURN_SPEED, about a quarter turn a second.
#[test]
fn the_wheel_zooms_and_f_flips() {
    use ashenfort::render::Frame;
    use ashenfort::settings::Settings;
    use ashenfort::ui::{Input, Key, Session, Tool};
    let mut session = Session::new(64, 66);
    // (With no town hall, the hall is all there is to build.)
    let c = session.game.world.size as f32 / 2.0;
    session.game.place_built(pose(Kind::TownHall, c, c, 0.0, 1.0)).unwrap();
    session.pick(Tool::Build(Kind::House));
    assert!(session.tool == Tool::Build(Kind::House), "a house in hand");
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    let (view, a0) = (session.view(), session.angle);
    session.frame(&Input { mx: 240, my: 130, wheel: -1, ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!(session.view() != view && session.angle == a0, "zoomed, not turned: view {} -> {}, angle {}", view, session.view(), session.angle);
    let f = |s: &mut Session, w: &mut Frame, u: &mut Frame| s.frame(&Input { mx: 240, my: 130, keys: vec![Key::Flip], ..Default::default() }, 0.0, w, u);
    let held = |s: &Session, kind: Kind| Pose { kind, span: 0, x: 0.0, y: 0.0, dx: s.angle.cos(), dy: s.angle.sin(), mirror: s.mirror };
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3;
    let house = held(&session, Kind::House);
    f(&mut session, &mut world, &mut ui);
    assert!(near(held(&session, Kind::House).world(0.0, house.front()), house.world(0.0, -house.front())), "a house's door to the other side");
    session.pick(Tool::Build(Kind::Leatherworker));
    let before = held(&session, Kind::Leatherworker);
    f(&mut session, &mut world, &mut ui);
    let after = held(&session, Kind::Leatherworker);
    assert!([(5.0, 3.0), (-7.0, -2.0), (12.0, 9.0)].iter().all(|&(u, v)| near(after.world(u, v), before.world(u, -v))), "F flips a leatherworker's front to back");
    f(&mut session, &mut world, &mut ui);
    let back = held(&session, Kind::Leatherworker);
    assert!([(5.0, 3.0), (-7.0, -2.0)].iter().all(|&(u, v)| near(back.world(u, v), before.world(u, v))), "and back");
    let a0 = session.angle;
    // (R no longer turns or flips: since 2026-11-19 it is held for the status overlay.)
    assert!(Settings::default().keys.iter().all(|(a, k)| !k.iter().any(|k| k == "R") || *a == ashenfort::settings::Action::Status), "no R for turning");
    // Q/E: a press turns it a step (of TURNS) at once; held a second, on at
    // twice TURN_SPEED after TURN_DELAY.
    let step = std::f32::consts::TAU / TURNS;
    let snapped = (a0 / step).round() * step;
    session.frame(&Input { mx: 240, my: 130, rotate: 1.0, ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!((session.angle - snapped - step).abs() < 1e-4, "a press, a step: {}", session.angle - snapped);
    let pressed = session.angle;
    session.frame(&Input { mx: 240, my: 130, rotate: 1.0, ..Default::default() }, 1.0, &mut world, &mut ui);
    let held = session.angle - pressed;
    assert!((held - 2.0 * TURN_SPEED * (1.0 - TURN_DELAY)).abs() <= step + 1e-3, "held a second: {held}");
    session.frame(&Input { mx: 240, my: 130, ..Default::default() }, 0.1, &mut world, &mut ui);
    let let_go = session.angle;
    session.frame(&Input { mx: 240, my: 130, rotate: -1.0, ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!((session.angle - let_go + step).abs() < 1e-4, "let go and pressed the other way: a step back");
}

/// Zooming out keeps as many pixels as the screen has: the frame's pixels
/// shrink first - 4, 2, then 1 screen pixel - and only then does each stand
/// for more of the world; each step shows twice the world across, the spot
/// under the mouse stays under it, and a change of the finest allowed keeps
/// the step.
#[test]
fn zooming_out_keeps_the_pixels() {
    use ashenfort::render::{view_ladder, Frame};
    use ashenfort::ui::{Input, Session};
    assert_eq!(view_ladder(4, 1), [(4, 1), (2, 1), (1, 1), (1, 2), (1, 4), (1, 8)]);
    assert_eq!(view_ladder(4, 2), [(4, 1), (2, 1), (2, 2), (2, 4), (2, 8), (2, 16)]);
    assert_eq!(view_ladder(5, 1), [(5, 1), (2, 1), (1, 1), (1, 2), (1, 4), (1, 8)]);
    let mut session = Session::new(2048, 67);
    // A 1920 x 1080 screen; the mouse at (880, 500) on it (near enough the
    // middle that the camera stays on the map).
    let mut view = session.view();
    for step in 1..6 {
        let s = session.scale as i32;
        let (mut world, mut ui) = (Frame::new(1920 / s as usize, 1080 / s as usize), Frame::layer(480, 270, UI_DETAIL));
        let mouse = |s: i32| Some((880 / s, 500 / s));
        let under = session.cam.to_world(world.w, world.h, 880 / s, 500 / s);
        session.frame(&Input { mx: 220, my: 125, world_mouse: mouse(s), wheel: -1, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!((session.scale, session.cam.zoom), view_ladder(4, 1)[step], "step {step}");
        assert_eq!(session.view(), 2.0 * view, "twice the world across");
        view = session.view();
        let s = session.scale as i32;
        let now = session.cam.to_world(1920 / s as usize, 1080 / s as usize, 880 / s, 500 / s);
        assert!((now.0 - under.0).abs() <= 2.0 * session.cam.zoom as f32 && (now.1 - under.1).abs() <= 2.0 * session.cam.zoom as f32, "step {step}: {under:?} stays under the mouse: {now:?}");
    }
    // Three steps in, then the finest allowed doubles: the same view, coarser.
    for _ in 0..3 {
        let s = session.scale as usize;
        let (mut world, mut ui) = (Frame::new(1920 / s, 1080 / s), Frame::layer(480, 270, UI_DETAIL));
        session.frame(&Input { mx: 220, my: 125, wheel: 1, ..Default::default() }, 0.0, &mut world, &mut ui);
    }
    assert_eq!((session.scale, session.cam.zoom, session.view()), (1, 1, 4.0));
    session.set_view(4, 2);
    assert_eq!((session.scale, session.cam.zoom, session.view()), (2, 2, 4.0));
}

/// The top bar: every good is in exactly one place - on its own (the
/// basics), in the food, in the arms, or among the other goods.
#[test]
fn every_good_has_one_place_in_the_top_bar() {
    use ashenfort::ui::{TOP_ARMS, TOP_BASICS, TOP_OTHERS};
    // (Water is no good of the town's since 2026-11-20, nor hops and barley
    // since 2026-11-26: nowhere.)
    for c in Cargo::ALL {
        let places = [TOP_BASICS.contains(&c), Cargo::EDIBLE.contains(&c), TOP_ARMS.contains(&c), TOP_OTHERS.contains(&c)].iter().filter(|&&p| p).count();
        assert_eq!(places, 1, "{} is in {places} places", c.name());
    }
    assert!(Cargo::ARMS.iter().all(|c| TOP_ARMS.contains(c)), "the arms are the arms");
}

/// No cheer is heard when a building is finished (the owner, 2026-11-20:
/// "the cheering when finishing needs to stop"): two houses built, no cheer.
#[test]
fn no_cheer_when_a_building_is_finished() {
    use ashenfort::sim::noise::Noise;
    let mut game = bare_game(21);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    for x in [200.0, 320.0] {
        game.apply(Command::Place(pose(Kind::House, x, 340.0, 0.0, -1.0))).unwrap();
    }
    let mut cheers = 0;
    for _ in 0..3 * DAY_TICKS {
        game.tick();
        cheers += game.sounds.drain(..).filter(|h| h.noise == Noise::Finished).count();
    }
    let houses = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House && b.built).count();
    assert_eq!((houses, cheers), (2, 0), "both built, no cheer");
}

/// The ends of every wall laid, as clicked, are remembered for the wall
/// tool to snap to - each once, however many walls meet there.
#[test]
fn wall_ends_are_remembered_for_snapping() {
    let mut game = bare_game(12);
    game.place_built(pose(Kind::TownHall, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.set_stock(Cargo::Wood, 500);
    game.apply(Command::PlaceLine(Kind::StoneWall, (100.0, 200.0), None, (250.0, 200.0), false)).unwrap();
    // (Each new length started at the last one's end, though that is still going up.)
    game.apply(Command::PlaceLine(Kind::StoneWall, (250.0, 200.0), None, (400.0, 200.0), false)).unwrap();
    game.apply(Command::PlaceLine(Kind::StoneWall, (400.0, 200.0), Some((440.0, 150.0)), (420.0, 90.0), false)).unwrap();
    assert_eq!(game.wall_nodes, vec![(100.0, 200.0), (250.0, 200.0), (400.0, 200.0), (420.0, 90.0)], "both ends of each, a shared one once");
    assert_eq!(game.wall_node_near((256.0, 205.0), WALL_NODE_SNAP), Some((250.0, 200.0)), "a click near one snaps to it");
    assert_eq!(game.wall_node_near((200.0, 260.0), WALL_NODE_SNAP), None, "and none far from them");
}

/// A stone wall sealed into the rock at both ends with no gatehouse shuts
/// the way for the living; the dead still have a way to it. A skeleton
/// come to it climbs over at a crawl, where it stands - with a giant on
/// the field too (the owner, 2026-11-29: "yes they climb"; till then it
/// went to the nearest giant and crowded in front of it, never onto the
/// wall). It never sets the stone alight (the owner, 2026-11-23). It costs
/// stone, not wood.
#[test]
fn at_a_stone_wall_a_skeleton_climbs_it_where_it_stands() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    assert_eq!((Kind::StoneWall.stone_cost(), Kind::StoneWall.wood_cost()), (20, 0));
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in (0..60).chain(452..512) {
            world.ground[y * 512 + x] = G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 64);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 360.0, 0.0, -1.0)).unwrap();
    let line = lay(&mut game, Kind::StoneWall, (70.0, 160.0), None, (442.0, 160.0));
    assert_eq!(game.lines[line as usize].as_ref().unwrap().ends, [ashenfort::sim::wall::End::Ground; 2], "sealed at both ends");
    run(&mut game, FAR_REFRESH_TICKS as u32 + FAR_INSTALL_DELAY as u32 + 20);
    assert!(!game.far.as_ref().unwrap().reaches(256.0, 80.0), "the living cannot get past the wall");
    assert!(game.dead_far.as_ref().unwrap().reaches(256.0, 80.0), "the dead still have a way to it");
    let dead = |x: f32, y: f32, kind: DeadKind| Skeleton { id: kind as u32, x, y, hp: if kind == DeadKind::Giant { GIANT_HP } else { SKELETON_HP }, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (x, y), striking: false, kind, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 };
    // A giant held short of the wall, out of its club's reach of it: the
    // skeleton goes on to the wall all the same, and over it where it came.
    let giant = (150.0, 138.0);
    game.skeletons = vec![dead(256.0, 100.0, DeadKind::Skeleton), dead(giant.0, giant.1, DeadKind::Giant)];
    let (mut deepest, mut aside) = (0.0f32, 0.0f32);
    for _ in 0..4000 {
        game.tick();
        let g = game.skeletons.iter_mut().find(|s| s.giant()).unwrap();
        (g.x, g.y) = giant;
        let s = &game.skeletons[0];
        if s.y < 170.0 {
            aside = aside.max((s.x - 256.0).abs());
        }
        deepest = deepest.max(s.y);
    }
    assert!(deepest > 175.0, "over the wall (got to y {deepest:.1})");
    assert!(aside < 40.0, "where it came to it, not by the giant: {aside:.0} px aside");
    assert!(game.buildings.iter().flatten().all(|b| b.kind() != Kind::StoneWall || b.burning == 0), "stone is never set alight");
}

/// A wall going up: the road runs on through its gatehouse's site from
/// the first; a skeleton tears a section down that is still going up, a
/// blow a quarter of a giant's; a gatehouse burnt out is a gap, open, and
/// the builders raise it again (the owner, 2026-11-23).
#[test]
fn a_wall_going_up_is_torn_down_and_a_burnt_gatehouse_raised_again() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = bare_game(49);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    // (Nothing else to burn: the skeleton stays at the wall.)
    for y in hall_yards(&game, hall) {
        let p = game.buildings[y as usize].as_ref().unwrap().pose;
        game.bulldoze(p.x, p.y).unwrap();
    }
    // (And nothing to build with: what the yards held went to the hall
    // when they were pulled down, since 2026-11-24.)
    for c in [Cargo::Wood, Cargo::Stone] {
        game.set_stock(c, 0);
    }
    for y in 0..512 {
        for x in 397..404 {
            game.world.ground[y * 512 + x] = G_ROAD;
        }
    }
    let plan = game.plan_line(Kind::StoneWall, (300.0, 200.0), None, (470.0, 230.0), false);
    let line = game.place_line(plan, false).unwrap();
    let l = game.lines[line as usize].as_ref().unwrap();
    let (gate, section) = (l.gates[0], l.sections[0]);
    game.nav.rebuild(&game.world);
    assert!(crossing_open(&game, 400.0), "the road runs through the gatehouse's site");
    // A section nearly up, a skeleton outside it.
    let work = Kind::StoneWall.build_work();
    let b = game.buildings[section as usize].as_mut().unwrap();
    b.progress = work - 1;
    b.line.as_ref().unwrap().stamp(&mut game.world, (work - 1) as f32 / work as f32);
    // (By the end it rose from, the last of it to stand.)
    let first: Vec<(f32, f32)> = b.line.as_ref().unwrap().px.iter().filter(|p| p.3 < 6).map(|p| (p.0 as f32, p.1 as f32)).collect();
    let (mx, my) = (first.iter().map(|p| p.0).sum::<f32>() / first.len() as f32, first.iter().map(|p| p.1).sum::<f32>() / first.len() as f32);
    let l = game.lines[line as usize].as_ref().unwrap();
    let p = *l.samples.iter().min_by(|a, b| (a.x - mx).hypot(a.y - my).total_cmp(&(b.x - mx).hypot(b.y - my))).unwrap();
    let (nx, ny) = p.normal();
    let out = WALL_WIDTH / 2.0 + 2.0;
    let (sx, sy) = (p.x + nx * l.outside * out, p.y + ny * l.outside * out);
    game.skeletons.push(Skeleton { id: 0, x: sx, y: sy, hp: SKELETON_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (p.x, p.y), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    // (Nobody to mend it meanwhile: a breach is mended with the dead near,
    // since 2026-11-26.)
    game.npcs.clear();
    // (Held beside it: with a way to the town it would go on round the
    // wall's end, striking as it passed.)
    for _ in 0..40 * STRIKE_TICKS as u32 {
        game.tick();
        (game.skeletons[0].x, game.skeletons[0].y) = (sx, sy);
    }
    let b = game.buildings[section as usize].as_ref().unwrap();
    assert!(!b.built && b.progress == 0, "torn down to its trench: {} of {work}", b.progress);
    game.skeletons.clear();
    // The gatehouse finished; on fire, and the fire put out when it is
    // nearly burnt out: the way through it open all the while, and after.
    // (Until 2026-11-24 its passage was charred with the rest and stood
    // shut for good.)
    game.finish(gate);
    game.nav.rebuild(&game.world);
    assert!(crossing_open(&game, 400.0), "open, finished");
    game.buildings[gate as usize].as_mut().unwrap().burning = 1;
    while game.buildings[gate as usize].as_ref().unwrap().burning < BURN_TICKS - 2 * BURN_STEP as u32 {
        game.tick();
    }
    game.buildings[gate as usize].as_mut().unwrap().burning = 0;
    game.nav.rebuild(&game.world);
    let g = game.buildings[gate as usize].as_ref().unwrap();
    assert!(g.built && crossing_open(&game, 400.0), "open after a fire put out");
    // Then burnt out.
    game.buildings[gate as usize].as_mut().unwrap().burning = BURN_TICKS - 1;
    run(&mut game, 2 * BURN_STEP as u32);
    let g = game.buildings[gate as usize].as_ref().expect("the gatehouse is still there, as a site");
    assert!(!g.built && g.broken, "a gap to raise again");
    game.nav.rebuild(&game.world);
    assert!(crossing_open(&game, 400.0), "and open meanwhile");
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 500);
    game.set_stock(Cargo::Stone, 500);
    run(&mut game, 2 * DAY_TICKS);
    let g = game.buildings[gate as usize].as_ref().unwrap();
    assert!(g.built && !g.broken, "raised again ({} of {})", g.progress, Kind::Gate.build_work());
}

/// A wall pulled down section by section: the remembered point at its end
/// moves to the end of what is left, a shared point stays while the other
/// wall stands there, and a wall with nothing left is forgotten - a new one
/// drawn there does not join it.
#[test]
fn a_wall_pulled_down_moves_its_ends() {
    use ashenfort::sim::wall::End;
    let mut game = bare_game(12);
    game.place_built(pose(Kind::TownHall, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.apply(Command::PlaceLine(Kind::StoneWall, (100.0, 200.0), None, (250.0, 200.0), false)).unwrap();
    game.apply(Command::PlaceLine(Kind::StoneWall, (250.0, 200.0), None, (400.0, 200.0), false)).unwrap();
    let second = game.lines.iter().rposition(|l| l.is_some()).unwrap();
    let sections = game.lines[second].as_ref().unwrap().sections.clone();
    let at = |game: &Game, i: u16| { let p = game.buildings[i as usize].as_ref().unwrap().line.as_ref().unwrap(); let q = p.px[p.px.len() / 2]; (q.0 as f32, q.1 as f32) };
    let last = *sections.iter().max_by(|&&a, &&b| at(&game, a).0.total_cmp(&at(&game, b).0)).unwrap();
    let (x, y) = at(&game, last);
    game.apply(Command::Bulldoze(x, y)).unwrap();
    assert!(game.wall_node_near((400.0, 200.0), WALL_SNAP).is_none(), "the end pulled down is not snapped to: {:?}", game.wall_nodes);
    assert!(game.wall_nodes.iter().any(|n| n.0 > 330.0 && n.0 < 390.0 && (n.1 - 200.0).abs() < 3.0), "the end moved to what is left: {:?}", game.wall_nodes);
    for &i in &sections {
        if game.buildings[i as usize].is_some() {
            let (x, y) = at(&game, i);
            game.apply(Command::Bulldoze(x, y)).unwrap();
        }
    }
    assert!(game.lines[second].is_none(), "nothing left: forgotten");
    assert_eq!(game.wall_nodes, vec![(100.0, 200.0), (250.0, 200.0)], "the first wall's ends stay");
    let plan = game.plan_line(Kind::StoneWall, (330.0, 205.0), None, (330.0, 300.0), false);
    assert_eq!(plan.ends[0], End::Free, "nothing to join where it stood");
}

/// A workshop's product switched off on its card is not made there: a
/// carpenter told not to make barrels makes something else, or nothing.
#[test]
fn a_product_switched_off_is_not_made() {
    let mut game = bare_game(65);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 210.0, 300.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let carpenter = game.place_built(pose(Kind::Carpenter, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Barrels, 0);
    game.tick();
    assert_eq!(game.recipe_of(carpenter).map(|r| r.1), Some(Cargo::Barrels), "barrels are wanted most");
    game.apply(Command::Product(carpenter, Cargo::Barrels, false)).unwrap();
    let to = game.recipe_of(carpenter).map(|r| r.1);
    assert!(to != Some(Cargo::Barrels), "switched off, it makes something else, or nothing: {to:?}");
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!(game.barrels, 0, "no barrels made");
    game.apply(Command::Product(carpenter, Cargo::Barrels, true)).unwrap();
    assert_eq!(game.recipe_of(carpenter).map(|r| r.1), Some(Cargo::Barrels), "and on again");
}

/// A carpenter's order (`Command::MakeOrder`) is made whatever the town
/// wants, one of each ordered good in turn, each order counting down; with
/// all made, it is back to what the town wants.
#[test]
fn a_carpenter_makes_its_order_then_goes_back_to_the_town() {
    let mut game = bare_game(67);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let carpenter = game.place_built(pose(Kind::Carpenter, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    game.tick();
    // (Ten people want nothing from a carpenter's.)
    let auto = game.recipe_of(carpenter).map(|r| r.1);
    game.apply(Command::MakeOrder(carpenter, Cargo::Carts, 2)).unwrap();
    game.apply(Command::MakeOrder(carpenter, Cargo::HorseCarts, 1)).unwrap();
    assert!(game.apply(Command::MakeOrder(carpenter, Cargo::Swords, 1)).is_err(), "a carpenter's makes no swords");
    // (What is made, in order: each time an order counts down.)
    let (mut made, mut was) = (Vec::new(), [0, 2, 1, 0]);
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        let now = game.buildings[carpenter as usize].as_ref().unwrap().orders;
        made.extend((0..3).filter(|&k| now[k] < was[k]).map(|k| ashenfort::sim::CARPENTRY[k]));
        was = now;
        if now == [0; 4] {
            break;
        }
    }
    let b = game.buildings[carpenter as usize].as_ref().unwrap();
    assert_eq!(b.orders, [0; 4], "the order should be made: {made:?}");
    assert_eq!(made, vec![Cargo::Carts, Cargo::HorseCarts, Cargo::Carts], "one of each in turn");
    game.tick();
    assert_eq!(game.recipe_of(carpenter).map(|r| r.1), auto, "then back to what the town wants");
}

/// Smoke rises from a building's own chimney: on a cottage of any shape,
/// mirrored or not, the point it rises from is a chimney pixel.
#[test]
fn smoke_rises_from_the_chimney() {
    let mut game = bare_game(66);
    game.place_built(pose(Kind::TownHall, 256.0, 460.0, 0.0, -1.0)).unwrap();
    let mut shapes = std::collections::HashSet::new();
    for k in 0..12 {
        let (x, y) = (60.0 + (k % 6) as f32 * 70.0, 120.0 + (k / 6) as f32 * 120.0);
        let p = Pose { mirror: k % 4 == 1, ..pose(Kind::House, x, y, 0.0, 1.0) };
        let Ok(i) = game.place_built(p) else { continue };
        let b = game.buildings[i as usize].as_ref().unwrap().pose;
        shapes.insert(b.house_shape());
        let (cx, cy) = b.chimney_point().unwrap();
        let c = game.world.cover[game.world.idx(cx as usize, cy as usize)];
        assert_eq!(c, M_CHIMNEY, "house {k} ({:?}, mirror {}): smoke at {cx:.1},{cy:.1} is not on its chimney", b.house_shape(), b.mirror);
    }
    assert!(shapes.len() >= 3, "several shapes tried: {shapes:?}");
}

/// A mine keeps its own horse cart and a third horse: once a load waits, its
/// first miner drives it to the nearest store with room and brings the cart
/// back to the mine, its horse to the pen - and haulers leave it alone while
/// its yard has room (`a_full_mine_is_fetched_from_by_the_haulers`).
#[test]
fn a_miner_drives_the_mines_own_horse_cart() {
    let mut world = World::blank(512);
    for y in 300..440 {
        for x in 300..440 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 71);
    game.autonomy = false;
    game.world.nodes = vec![(370.5, 370.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 130.0, 200.0, 1.0, 0.0)).unwrap();
    for y in [140.0, 170.0, 230.0, 260.0] {
        game.place_built(pose(Kind::House, 70.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 370.5, 370.5, -1.0, 0.0)).unwrap();
    let yard = game.place_built(pose(Kind::StorageYard, 300.0, 250.0, 0.0, 1.0)).unwrap();
    {
        let b = game.buildings[mine as usize].as_mut().unwrap();
        (b.horsed, b.horses, b.yard_clear, b.stored) = (true, (HORSES_PER_MINE + MINE_CART_HORSES) as u8, true, 12);
    }
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Hay, 200);
    let (mut drove, mut parked) = (false, false);
    let held = |g: &Game| g.buildings[yard as usize].as_ref().unwrap().goods[Cargo::Stone as usize];
    let before = held(&game);
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        // (The driver, like everyone, travels: no step longer than a quick one.)
        for n in game.npcs.iter().filter(|n| n.mine_cart != NONE) {
            if let Some(&(x, y)) = last.get(&n.id) {
                assert!((n.x - x).hypot(n.y - y) <= 6.0, "the driver jumped");
            }
            last.insert(n.id, (n.x, n.y));
        }
        let m = game.buildings[mine as usize].as_ref().unwrap();
        // (Haulers never fetch from it: whoever carries its stone has its cart.)
        assert!(!game.npcs.iter().any(|n| n.carry > 0 && n.cargo == Cargo::Stone && n.mine_cart == NONE && n.at == mine), "a hauler took stone from a mine with its own cart");
        if game.npcs.iter().any(|n| n.mine_cart == mine && n.cart == 2 && n.carry > 0) {
            assert!(m.cart_away && m.horses as u32 == HORSES_PER_MINE, "the cart and its horse are out");
            drove = true;
        }
        if drove && !m.cart_away {
            assert_eq!(m.horses as u32, HORSES_PER_MINE + MINE_CART_HORSES, "the horse back in the pen");
            parked = true;
            break;
        }
    }
    assert!(drove, "a miner drove the cart off with a load");
    assert!(held(&game) > before, "the load reached the yard: {} -> {}", before, held(&game));
    assert!(parked, "and the cart came back to the mine");
}

/// A full mine is fetched from (2026-11-24): its own horse cart out and its
/// yard full, the carriers - the haulers, or free hands - take its stone
/// away; before, it stood full till the cart came back and a miner happened
/// to be at work to drive it, its crew carrying a load or two by hand.
#[test]
fn a_full_mine_is_fetched_from_by_the_haulers() {
    let mut world = World::blank(512);
    for y in 300..440 {
        for x in 300..440 {
            world.ground[y * 512 + x] = G_ROCK;
        }
    }
    let mut game = Game::with_world(world, 71);
    game.autonomy = false;
    game.world.nodes = vec![(370.5, 370.5, G_ROCK)];
    game.place_built(pose(Kind::TownHall, 130.0, 200.0, 1.0, 0.0)).unwrap();
    for y in [80.0, 110.0, 140.0, 170.0, 230.0, 260.0, 290.0] {
        game.place_built(pose(Kind::House, 70.0, y, 1.0, 0.0)).unwrap();
    }
    let mine = game.place_built(pose(Kind::Mine, 370.5, 370.5, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Logistics, 200.0, 330.0, 0.0, -1.0)).unwrap();
    {
        let b = game.buildings[mine as usize].as_mut().unwrap();
        (b.horsed, b.horses, b.yard_clear, b.cart_away) = (true, HORSES_PER_MINE as u8, true, true);
        b.stored = b.yard_room();
    }
    // (No miners: nobody digs, nobody of its own carries a load by hand -
    // only carriers can empty its yard.)
    game.apply(Command::Staff(mine, Some(0))).unwrap();
    game.add_settlers(14);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Hay, 200);
    let stored = |g: &Game| g.buildings[mine as usize].as_ref().unwrap().stored;
    let full = stored(&game);
    let mut fetched = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        if stored(&game) < full {
            fetched = true;
            break;
        }
    }
    assert!(fetched, "the carriers fetched from the full mine");
}

/// A workshop's work yard (smithy, weaponsmith, smelter, carpenter,
/// leatherworker): every work spot stands on open
/// ground of the yard, and every leg of the round - and from the door to
/// the first spot - is a straight walk on open ground, mirrored or not, at
/// every turn.
#[test]
fn work_yard_spots_and_legs_are_open() {
    use ashenfort::sim::building::Labour;
    let kinds = [Kind::Smithy, Kind::Weaponsmith, Kind::Smelter, Kind::Carpenter, Kind::Leatherworker, Kind::Tannery, Kind::Brewery, Kind::Arrowsmith, Kind::Mill, Kind::Bakery, Kind::Stable, Kind::Mine, Kind::CoalMine, Kind::IronMine];
    for (kind, span) in kinds.into_iter().flat_map(|k| (0..k.layouts()).map(move |s| (k, s))) {
        for mirror in [false, true] {
            for (dx, dy) in [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)] {
                let mut game = bare_game(5);
                game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
                // (A building's middle on a pixel's middle, as the villagers
                // place them, and on a pixel's corner.)
                let at = if mirror { 300.0 } else { 300.5 };
                // (A mine stands on a node of its ore.)
                if let Some(ore) = kind.quarries() {
                    game.world.nodes.push((at, at, ore));
                }
                // (A span past its layouts, so the layout is kept as given.)
                let i = game.place_built(Pose { mirror, span: span + kind.layouts(), ..pose(kind, at, at, dx, dy) }).unwrap();
                assert_eq!(game.buildings[i as usize].as_ref().unwrap().pose.layout(), span, "{} kept its layout", kind.name());
                let b = game.buildings[i as usize].as_ref().unwrap();
                let p = b.pose;
                let w = &game.world;
                // (A stone quarry's places stand on its pit and derrick ground.)
                let open = |(x, y): (f32, f32)| {
                    let c = w.cover[w.idx(x as usize, y as usize)];
                    c < C_BUILDING || c == M_YARD || is_quarry(c)
                };
                let walk = |a: (f32, f32), b: (f32, f32)| w.clear_line(a, b);
                let spots = p.work_spots();
                let mut round: Vec<(f32, f32)> = spots.iter().map(|s| p.yard_point(s.stand)).collect();
                // (The second smith's round, the striker's place for the anvil's.)
                let second: Vec<(f32, f32)> = spots.iter().map(|s| p.yard_point(s.striker.unwrap_or(s.stand))).collect();
                let floor = p.floor_part().is_some();
                for (k, (&at, s)) in round.iter().chain(&second).zip(spots.iter().chain(spots)).enumerate() {
                    let on_floor = w.cover[w.idx(at.0 as usize, at.1 as usize)] == M_YARD;
                    assert!(open(at) && (on_floor || !floor || s.labour == Labour::Inside), "{} {span} spot {k} on the yard floor (mirror {mirror}, {dx},{dy})", kind.name());
                }
                // From the door to every spot: straight, or by the route
                // points round the building (the last one in sight, each time).
                // From the door to every spot, and along every leg of the
                // round: straight, or as `walk_spots` goes when blocked
                // (`Pose::way_to`: by the route, or the round's earlier spots).
                let reach = |from: (f32, f32), to: (f32, f32), earlier: &[(f32, f32)]| {
                    let mut at = from;
                    for _ in 0..12 {
                        if walk(at, to) {
                            return true;
                        }
                        let next = p.way_to(at, to, earlier, &|a, b| walk(a, b));
                        if next == to || (next.0 - at.0).hypot(next.1 - at.1) < 0.01 {
                            return false;
                        }
                        at = next;
                    }
                    false
                };
                // (Fixed places: no round, only the way there from the door.)
                if kind.fixed_places() {
                    for (i, &at) in round.iter().enumerate() {
                        assert!(reach(b.door_px(), at, &[]), "{} {span}: from the door to place {i} {at:?} (mirror {mirror}, {dx},{dy})", kind.name());
                    }
                    continue;
                }
                for r in [&round, &second] {
                    for i in 0..r.len() {
                        assert!(reach(b.door_px(), r[i], &r[..i]), "{} {span}: from the door to spot {i} {:?} (mirror {mirror}, {dx},{dy})", kind.name(), r[i]);
                        let j = (i + 1) % r.len();
                        assert!(reach(r[i], r[j], &r[..j]), "{} {span}: leg {i} {:?} -> {:?} (mirror {mirror}, {dx},{dy})", kind.name(), r[i], r[j]);
                    }
                }
            }
        }
    }
}

/// Two smiths at a smithy walk their round of the work yard - each to at
/// least three spots, never jumping, never at the same spot at once - and
/// the tools are made as before.
#[test]
fn smiths_walk_their_round_of_the_work_yard() {
    let mut game = bare_game(9);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let shop = game.place_built(pose(Kind::Smithy, 256.0, 330.0, 0.0, 1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 2_000);
    run(&mut game, DAY_TICKS + DAY_TICKS / 3);
    let door = game.buildings[shop as usize].as_ref().unwrap().door_px();
    let mut smiths = Vec::new();
    for n in game.npcs.iter_mut().filter(|n| n.adult(1) && !n.guest).take(2) {
        (n.job, n.at, n.state, n.x, n.y, n.tx, n.ty, n.work) = (shop, shop, State::Work, door.0, door.1, door.0, door.1, 0);
        n.path.clear();
        smiths.push(n.id);
    }
    // (As if work had just come in: a smithy idle a whole day would have let them go.)
    if let Some(b) = game.buildings[shop as usize].as_mut() {
        (b.workers, b.input, b.idle_from, b.wanted) = (2, 40, u64::MAX, u8::MAX);
    }
    let made_before = game.buildings[shop as usize].as_ref().unwrap().made[0];
    let mut seen: std::collections::HashMap<u32, std::collections::HashSet<(i32, i32)>> = Default::default();
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    for _ in 0..TOOL_TICKS * 2 {
        game.tick();
        let at: Vec<&ashenfort::sim::npc::Npc> = game.npcs.iter().filter(|n| smiths.contains(&n.id) && n.state == State::Work).collect();
        for n in &at {
            if let Some(&(x, y)) = last.get(&n.id) {
                assert!((n.x - x).hypot(n.y - y) <= 1.0, "a smith jumped");
            }
            last.insert(n.id, (n.x, n.y));
            if (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6 {
                seen.entry(n.id).or_default().insert((n.tx as i32, n.ty as i32));
            }
        }
        if at.len() == 2 {
            assert!((at[0].tx - at[1].tx).hypot(at[0].ty - at[1].ty) > 1.0, "never both making for the same spot");
        }
    }
    for id in &smiths {
        assert!(seen.get(id).is_some_and(|s| s.len() >= 3), "smith {id} walked to at least three spots: {:?}", seen.get(id));
    }
    assert!(game.buildings[shop as usize].as_ref().unwrap().made[0] > made_before, "tools made");
}

/// The army's interface, driven as a player would: a click on a swordsmen's
/// garrison opens its panel; `-` and `+` set the size five at a time, never
/// under five nor over what it houses; `HIRE` raises the company and picks
/// it out. A click on one of its soldiers picks it out; `HOLD` holds it;
/// `MOVE` and a click on the map send it there; `JOIN` and a click on
/// another company's soldier brings that company's soldiers into it.
#[test]
fn companies_are_hired_and_ordered_from_their_panels() {
    use ashenfort::render::Frame;
    use ashenfort::sim::war::{Duty, Order};
    use ashenfort::ui::{Input, Session};
    let mut session = Session::new(64, 64);
    session.game = bare_game(64);
    let game = &mut session.game;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(40);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 40);
    }
    (session.cam.x, session.cam.y, session.cam.zoom) = (256.0, 340.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    let mut click = |s: &mut Session, (x, y): (i32, i32)| {
        s.frame(&Input { mx: x, my: y, left_pressed: true, left_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: x, my: y, ..Default::default() }, 0.0, &mut world, &mut ui);
    };
    let on_map = |s: &Session, x: f32, y: f32| s.cam.to_frame(w, h, x, y);
    let button = |s: &Session, label: &str| s.army_button(w as i32, h as i32, label).unwrap_or_else(|| panic!("no {label} button"));
    let soldier_of = |s: &Session, c: u32| s.game.soldiers.iter().find(|x| x.company == c && x.duty == Duty::Line).map(|x| (x.x, x.y)).unwrap();
    let run_to = |s: &mut Session, ticks: u32| {
        for _ in 0..ticks {
            s.game.tick();
        }
    };
    // The garrison's panel.
    let at = on_map(&session, 256.0, 400.0);
    click(&mut session, at);
    assert_eq!(session.pinned, Some(g), "the garrison's panel is open");
    assert_eq!(session.hire_size, HIRE_SIZE);
    let (less, more) = (button(&session, "-"), button(&session, "+"));
    click(&mut session, more);
    click(&mut session, more);
    assert_eq!(session.hire_size, HIRE_SIZE + 2 * HIRE_STEP, "five more a click");
    for _ in 0..10 {
        click(&mut session, less);
    }
    assert_eq!(session.hire_size, HIRE_STEP, "never under five");
    for _ in 0..20 {
        click(&mut session, more);
    }
    assert_eq!(session.hire_size as u32, GARRISON_SIZE, "nor over what it houses");
    for _ in 0..10 {
        click(&mut session, less);
    }
    assert_eq!(session.hire_size, 10);
    let hire = button(&session, "HIRE");
    click(&mut session, hire);
    assert_eq!(session.game.companies.len(), 1, "hired");
    let first = session.game.companies[0].id;
    assert_eq!((session.game.companies[0].size, session.picked.clone()), (10, vec![first]), "of ten, and picked out");
    // A second company of five, then the first picked again by a click on a soldier.
    // (The buttons found again: with the company's row the panel stands taller,
    // and on a 480 x 270 screen it rises to clear the build menu's tabs.)
    let (less, hire) = (button(&session, "-"), button(&session, "HIRE"));
    click(&mut session, less);
    click(&mut session, hire);
    let second = session.game.companies[1].id;
    run_to(&mut session, DAY_TICKS / 2);
    assert_eq!(session.game.soldiers.len(), 15, "both filled");
    // (The panel closed, the view on the companies.)
    session.pinned = None;
    (session.cam.x, session.cam.y) = session.game.companies[0].anchor;
    let s = soldier_of(&session, first);
    let at = on_map(&session, s.0, s.1);
    click(&mut session, at);
    assert_eq!(session.picked, vec![first], "a click on a soldier picks out the company");
    // Hold.
    let hold = button(&session, "HOLD");
    click(&mut session, hold);
    assert_eq!(session.game.company(first).unwrap().order, Order::Hold);
    // Moved with the right button: a click sends it to a point on the map...
    let right = |s: &mut Session, from: (i32, i32), to: (i32, i32)| {
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
        s.frame(&Input { mx: from.0, my: from.1, right_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: to.0, my: to.1, right_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: to.0, my: to.1, ..Default::default() }, 0.0, &mut world, &mut ui);
    };
    let (cam_x, cam_y) = (session.cam.x, session.cam.y);
    let to = on_map(&session, 300.0, 330.0);
    right(&mut session, to, to);
    let post = session.game.company(first).unwrap().post;
    assert!((post.0 - 300.0).abs() < 1.5 && (post.1 - 330.0).abs() < 1.5, "sent where the map was right-clicked: {post:?}");
    // ...and a drag draws out its front: there, as many across, facing up.
    let (a, b) = (on_map(&session, 280.0, 330.0), on_map(&session, 320.0, 330.0));
    right(&mut session, a, b);
    let c = session.game.company(first).unwrap();
    assert!((c.post.0 - 300.0).abs() < 1.5 && (c.rank, c.stand) == (9, Some((0.0, -1.0))), "drawn out: {:?} {} {:?}", c.post, c.rank, c.stand);
    assert_eq!((session.cam.x, session.cam.y), (cam_x, cam_y), "the view does not move while a line is drawn");
    assert!(session.army_button(w as i32, h as i32, "MOVE").is_none() && session.army_button(w as i32, h as i32, "HOME").is_none(), "no MOVE or HOME buttons");
    run_to(&mut session, 400);
    // Join: the second company's soldiers into the first.
    let join = button(&session, "JOIN");
    click(&mut session, join);
    let s = soldier_of(&session, second);
    let at = on_map(&session, s.0, s.1);
    click(&mut session, at);
    assert_eq!(session.game.companies.len(), 1, "joined into one");
    let c = session.game.company(first).unwrap();
    assert_eq!((c.members.len(), c.size), (15, 15), "of both");
}

/// Companies picked by a box drawn round them with the left button, Shift
/// adding and Ctrl dropping one by a click (the owner, 2026-11-26); a right
/// click moves them as they stand, a right drag draws them out along one
/// line, shared out by their sizes, each on the stretch nearest it - and
/// each soldier stands where the line drawn out showed it would.
#[test]
fn companies_are_boxed_moved_and_drawn_out_together() {
    use ashenfort::render::Frame;
    use ashenfort::sim::war::Duty;
    use ashenfort::ui::{Input, Session};
    let mut session = Session::new(64, 64);
    session.game = bare_game(64);
    let game = &mut session.game;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(40);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 40);
    }
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    game.apply(Command::Hire(g, 5, Arm::Sword)).unwrap();
    let (left, right) = (game.companies[0].id, game.companies[1].id);
    game.apply(Command::Move(left, (230.0, 300.0))).unwrap();
    game.apply(Command::Move(right, (290.0, 300.0))).unwrap();
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    (session.cam.x, session.cam.y, session.cam.zoom) = (260.0, 310.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    let on_map = |s: &Session, x: f32, y: f32| s.cam.to_frame(w, h, x, y);
    let mut frame = |s: &mut Session, input: Input| s.frame(&input, 0.0, &mut world, &mut ui);
    let soldier_of = |s: &Session, c: u32| s.game.soldiers.iter().find(|x| x.company == c && x.duty == Duty::Line && x.visible()).map(|x| (x.x, x.y)).unwrap();
    // A box round both.
    let (a, b) = (on_map(&session, 200.0, 270.0), on_map(&session, 320.0, 330.0));
    frame(&mut session, Input { mx: a.0, my: a.1, left_pressed: true, left_down: true, ..Default::default() });
    frame(&mut session, Input { mx: b.0, my: b.1, left_down: true, ..Default::default() });
    frame(&mut session, Input { mx: b.0, my: b.1, ..Default::default() });
    session.picked.sort();
    assert_eq!(session.picked, vec![left, right], "both boxed in");
    // Ctrl drops one, Shift adds it back.
    let at = soldier_of(&session, right);
    let at = on_map(&session, at.0, at.1);
    frame(&mut session, Input { mx: at.0, my: at.1, left_pressed: true, left_down: true, ctrl: true, ..Default::default() });
    frame(&mut session, Input { mx: at.0, my: at.1, ctrl: true, ..Default::default() });
    assert_eq!(session.picked, vec![left], "Ctrl dropped it");
    frame(&mut session, Input { mx: at.0, my: at.1, left_pressed: true, left_down: true, shift: true, ..Default::default() });
    frame(&mut session, Input { mx: at.0, my: at.1, shift: true, ..Default::default() });
    assert_eq!(session.picked, vec![left, right], "Shift added it back");
    // A right click: both go, each as far from the other as it was.
    let posts = |s: &Session| (s.game.company(left).unwrap().post, s.game.company(right).unwrap().post);
    let to = on_map(&session, 260.0, 340.0);
    frame(&mut session, Input { mx: to.0, my: to.1, right_down: true, ..Default::default() });
    frame(&mut session, Input { mx: to.0, my: to.1, ..Default::default() });
    let (l, r) = posts(&session);
    assert!((r.0 - l.0 - 60.0).abs() < 4.0 && (r.1 - l.1).abs() < 4.0, "kept apart as they stood: {l:?} {r:?}");
    assert!(((l.0 + r.0) / 2.0 - 260.0).abs() < 4.0 && ((l.1 + r.1) / 2.0 - 340.0).abs() < 4.0, "round the click: {l:?} {r:?}");
    for _ in 0..600 {
        session.game.tick();
    }
    // A right drag from left to right: one line, the bigger company the
    // longer stretch, each on its own side, facing up.
    // (Clear of the camps they pitched where they stood before - behind
    // them, to the south, their tents out to y 330: moved back, they still
    // face north, since 2026-12-16; the line was drawn at y 370 till then.)
    let (from, to) = ((200.0, 290.0), (300.0, 290.0));
    let shown = session.line_out(from, to);
    assert_eq!(shown.len(), 2);
    assert_eq!((shown[0].0, shown[1].0), (left, right), "each on the stretch nearest it");
    assert_eq!(shown[0].3 as usize + shown[1].3 as usize, 21, "a place every 5 px");
    assert!(shown[0].3 > shown[1].3, "ten across more than five: {} {}", shown[0].3, shown[1].3);
    // (The view over the line, clear of the order menu at the bottom left.)
    (session.cam.x, session.cam.y) = (230.0, 350.0);
    let (a, b) = (on_map(&session, from.0, from.1), on_map(&session, to.0, to.1));
    frame(&mut session, Input { mx: a.0, my: a.1, right_down: true, ..Default::default() });
    frame(&mut session, Input { mx: b.0, my: b.1, right_down: true, ..Default::default() });
    frame(&mut session, Input { mx: b.0, my: b.1, ..Default::default() });
    for _ in 0..1_500 {
        session.game.tick();
    }
    for (id, middle, _, rank, spots) in shown {
        let k = session.game.companies.iter().position(|c| c.id == id).unwrap();
        let c = &session.game.companies[k];
        assert!((c.post.0 - middle.0).hypot(c.post.1 - middle.1) < 1.5 && c.rank == rank && c.stand == Some((0.0, -1.0)), "drawn out: {:?} {} {:?}", c.post, c.rank, c.stand);
        for (place, spot) in spots.into_iter().enumerate() {
            let p = session.game.place_in(k, place);
            // (A company halts a pixel or so short of its post.)
            assert!((p.0 - spot.0).hypot(p.1 - spot.1) < 2.0, "soldier {place} of {id} where it was shown: {p:?} against {spot:?}");
        }
    }
}

/// The war panel's list of companies (the chamber of war's until 2026-11-26,
/// the building dropped): a click on a company's name finds
/// it - the view taken to it, the company picked out; `REHIRE` on one that
/// has lost soldiers fills it back to its size; `DISBAND` asks, and on a
/// second click the company is gone and its soldiers are villagers again.
#[test]
fn the_war_panel_finds_rehires_and_disbands() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Session};
    let mut session = Session::new(64, 66);
    session.game = bare_game(66);
    let game = &mut session.game;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 40);
    }
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    let id = game.companies[0].id;
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    assert_eq!(session.game.soldiers.len(), 10);
    // Two lost.
    for _ in 0..2 {
        session.game.soldiers.pop();
        session.game.buildings[g as usize].as_mut().unwrap().residents -= 1;
    }
    session.game.tick();
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    let mut click = |s: &mut Session, (x, y): (i32, i32)| {
        s.frame(&Input { mx: x, my: y, left_pressed: true, left_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: x, my: y, ..Default::default() }, 0.0, &mut world, &mut ui);
    };
    let button = |s: &Session, label: &str| s.war_button(w as i32, h as i32, label).unwrap_or_else(|| panic!("no {label} on the war panel"));
    (session.cam.x, session.cam.y, session.war) = (100.0, 100.0, true);
    let name = button(&session, "1ST SWORDSMEN");
    click(&mut session, name);
    let anchor = session.game.companies[0].anchor;
    assert_eq!(session.picked, vec![id], "found and picked out");
    assert!((session.cam.x - anchor.0).hypot(session.cam.y - anchor.1) < 1.0, "the view taken to it");
    // (No REHIRE since 2026-11-24: short, it takes recruits by itself.)
    assert!(session.war_button(w as i32, h as i32, "REHIRE").is_none(), "no REHIRE");
    for _ in 0..DAY_TICKS / 2 {
        session.game.tick();
    }
    assert_eq!(session.game.companies[0].members.len(), 10, "back to its size");
    let ids: Vec<u32> = session.game.soldiers.iter().map(|s| s.id).collect();
    let disband = button(&session, "DISBAND");
    click(&mut session, disband);
    assert_eq!(session.game.companies.len(), 1, "asked first");
    let sure = button(&session, "DISBAND");
    click(&mut session, sure);
    assert!(session.game.companies.is_empty(), "then disbanded");
    for _ in 0..DAY_TICKS / 4 {
        session.game.tick();
    }
    assert!(session.game.soldiers.is_empty(), "the soldiers let go");
    assert!(ids.iter().all(|id| session.game.npcs.iter().any(|n| n.id == *id)), "villagers again");
}

/// Soldiers are not lost among houses: a company in wide ranks marched
/// through a crowded village to a point beyond it, then to a point in its
/// midst and back out, has every soldier in their place each time, none
/// standing on a building or in a kitchen garden.
#[test]
fn soldiers_are_not_lost_among_houses() {
    use ashenfort::sim::war::Duty;
    let mut game = Game::with_world(World::blank(1024), 61);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 300.0, 300.0, 0.0, 1.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 200.0, 512.0, 1.0, 0.0)).unwrap();
    let a = game.place_built(pose(Kind::Garrison, 200.0, 600.0, 1.0, 0.0)).unwrap();
    let mut houses = 0;
    for row in 0..7 {
        for col in 0..9 {
            let (x, y) = (290.0 + col as f32 * 26.0 + (row % 2) as f32 * 12.0, 430.0 + row as f32 * 26.0);
            houses += game.place_built(pose(Kind::House, x, y, 0.0, if row % 2 == 0 { 1.0 } else { -1.0 })).is_ok() as u32;
        }
    }
    assert!(houses > 30, "a crowded village: {houses} houses");
    game.add_settlers(70);
    game.set_stock(Cargo::Food, 4_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 40);
    }
    game.put(a, Cargo::Bows, 30);
    game.put(a, Cargo::Arrows, 60);
    game.apply(Command::Hire(g, 20, Arm::Sword)).unwrap();
    game.apply(Command::Hire(a, 5, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS);
    let (swords, bows) = (game.companies[0].id, game.companies[1].id);
    game.apply(Command::Join(swords, bows)).unwrap();
    let n = game.soldiers.len();
    assert_eq!(n, 25, "a company two ranks deep, and bowmen");
    let on_building = |game: &Game, x: f32, y: f32| {
        let c = game.world.cover[game.world.idx(x as usize, y as usize)];
        stands_up(c) || c == M_GARDEN
    };
    let lost = |game: &Game| -> Vec<String> {
        let c = &game.companies[0];
        let mut out = Vec::new();
        for (p, id) in c.members.iter().enumerate() {
            let Some(s) = game.soldiers.iter().find(|s| s.id == *id) else { continue };
            let at = game.place_in(0, p);
            let off = (s.x - at.0).hypot(s.y - at.1);
            let on = on_building(game, s.x, s.y);
            if s.duty != Duty::Line || off > 3.0 || on {
                out.push(format!("{} {:?} at ({:.0},{:.0}), place ({:.0},{:.0}) {off:.0} px off{}", s.id, s.duty, s.x, s.y, at.0, at.1, if on { " ON A BUILDING" } else { "" }));
            }
        }
        out
    };
    // (And nobody jumps on the way.)
    let mut seen: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut jumps = Vec::new();
    for (to, name) in [((560.0, 520.0), "beyond the village"), ((395.0, 505.0), "in its midst"), ((250.0, 520.0), "back out")] {
        game.apply(Command::Move(swords, to)).unwrap();
        // (Soldiers' loads go first, so a camp pitched on the way is up by
        // nightfall and the company turns in: it is woken by day and given
        // time to take its places again.)
        let mut awake = 0;
        for t in 0.. {
            if t >= 2_400 && awake >= 600 {
                break;
            }
            awake = if game.soldiers.iter().any(|s| s.duty == Duty::Asleep) { 0 } else { awake + 1 };
            assert!(t < 2_400 + DAY_TICKS, "{name}: the company never woke");
            game.tick();
            for s in game.soldiers.iter().filter(|s| s.visible()) {
                if let Some(&(x, y)) = seen.get(&s.id)
                    && (s.x - x).hypot(s.y - y) > 4.0
                {
                    jumps.push(format!("{} from ({x:.0},{y:.0}) to ({:.0},{:.0})", s.id, s.x, s.y));
                }
            }
            seen = game.soldiers.iter().filter(|s| s.visible()).map(|s| (s.id, (s.x, s.y))).collect();
        }
        assert!(jumps.is_empty(), "{name}: soldiers jumped: {jumps:#?}");
        let c = &game.companies[0];
        assert!((c.anchor.0 - to.0).hypot(c.anchor.1 - to.1) < 3.0, "{name}: the company got there: {:?}", c.anchor);
        let lost = lost(&game);
        assert!(lost.is_empty(), "{name}: {} soldiers lost: {lost:#?}", lost.len());
    }
}


/// Every farm stands the same way (the owner, 2026-11-25): its silo at its
/// side, its shed behind the barn - placed by hand or by the villagers.
#[test]
fn farms_all_stand_alike() {
    let mut game = bare_game(12);
    game.place_built(pose(Kind::TownHall, 400.0, 420.0, 0.0, 1.0)).unwrap();
    let mut placed: Vec<u16> = (0..6).filter_map(|k| game.place_built(pose(Kind::Farm, 100.5 + k as f32 * 60.0, 120.5, 0.0, 1.0)).ok()).collect();
    game.apply(Command::Place(pose(Kind::Farm, 130.5, 250.5, 1.0, 0.0))).unwrap();
    placed.push(game.buildings.iter().rposition(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Farm)).unwrap() as u16);
    assert!(placed.len() >= 5, "farms placed: {}", placed.len());
    for &i in &placed {
        let p = game.buildings[i as usize].as_ref().unwrap().pose;
        assert_eq!(p.span, FARM_LAYOUT, "farm {i} stands as the others");
        let parts = p.parts();
        assert!(parts[1].u > 14.0 && parts[1].v.abs() < 8.0, "the silo at its side");
        assert!(parts[2].u == 0.0 && parts[2].v < -8.0, "the shed behind the barn");
    }
}

/// A walled town (a wall 500 px long north of the hall, a gatehouse cut in
/// at its middle) with a company of five swordsmen and five bowmen out at
/// the rally point south of the wall. The wall's line and the company's id.
fn walled_company(seed: u64) -> (Game, u16, u32) {
    walled(seed, true)
}

/// The same, the wall with its wall stairs - two each side of the gatehouse
/// (a wall is laid with none since 2026-12-07) - or bare.
fn walled(seed: u64, stairs: bool) -> (Game, u16, u32) {
    let mut game = Game::with_world(World::blank(1024), seed);
    game.autonomy = false;
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 400.0, 600.0, 0.0, 1.0)).unwrap();
    for y in [540.0, 570.0, 640.0, 670.0] {
        game.place_built(pose(Kind::House, 340.0, y, 1.0, 0.0)).unwrap();
    }
    let swords = game.place_built(pose(Kind::Garrison, 480.0, 560.0, -1.0, 0.0)).unwrap();
    let bows = game.place_built(pose(Kind::Garrison, 480.0, 650.0, -1.0, 0.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 3_000);
    for (g, c, n) in [(swords, Cargo::Swords, 20), (swords, Cargo::Shields, 20), (bows, Cargo::Bows, 20), (bows, Cargo::Arrows, 40)] {
        game.put(g, c, n);
    }
    let plan = game.plan_line(Kind::StoneWall, (150.0, 300.0), None, (650.0, 300.0), false);
    let line = game.place_line(plan, true).unwrap();
    let gate = game.cut_gate(400.0, 300.0).unwrap();
    game.finish(gate);
    for x in [200.0, 330.0, 470.0, 600.0].into_iter().filter(|_| stairs) {
        let i = game.add_rampart(x, 300.0, 1.0).unwrap();
        game.finish(i);
    }
    game.apply(Command::Rally(swords, Some((300.0, 420.0)))).unwrap();
    game.apply(Command::Rally(bows, Some((300.0, 440.0)))).unwrap();
    game.apply(Command::Hire(swords, 5, Arm::Sword)).unwrap();
    game.apply(Command::Hire(bows, 5, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.soldiers.len(), 10);
    let (a, b) = (game.companies[0].id, game.companies[1].id);
    game.apply(Command::Join(a, b)).unwrap();
    (game, line, a)
}

/// A company moved onto a wall goes up it by a stair and stands on the
/// walkway round where it was sent, the swordsmen on the outer half and the
/// bowmen on the inner: every step a walked one, no longer than their pace,
/// the faces crossed only at a stair, nobody on the wall but by it.
#[test]
fn soldiers_take_the_stairs_onto_the_wall() {
    let (mut game, line, c) = walled_company(81);
    let wall = game.lines[line as usize].clone().unwrap();
    assert_eq!(wall.stairs.len(), 4, "the wall stairs set on it, and none of its own: {:?}", wall.stairs);
    game.apply(Command::Move(c, (300.0, 292.0))).unwrap();
    let half = WALL_WIDTH / 2.0;
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    for _ in 0..2500 {
        game.tick();
        for s in &game.soldiers {
            let (x, y) = (s.x, s.y);
            if let Some(&(px, py)) = last.get(&s.id) {
                let step = (x - px).hypot(y - py);
                assert!(step <= s.pace() + 0.01, "soldier {} jumped {step:.2} px", s.id);
            }
            if s.duty == ashenfort::sim::war::Duty::Line {
                last.insert(s.id, (x, y));
            } else {
                last.remove(&s.id);
            }
            let c = game.world.cover[game.world.idx(x as usize, y as usize)];
            match s.up {
                None => assert!(!is_wall(c) || c == M_GATE, "soldier {} on the wall at {x:.1},{y:.1} without going up", s.id),
                Some(u) => {
                    // (Over the face only at a stair's head; beyond it, on
                    // the stair's steps or at its foot.)
                    if u.d.abs() > half - WALL_FACE {
                        let st = wall.stair_by(u.s).unwrap_or_else(|| panic!("soldier {} over the face away from a stair: {u:?}", s.id));
                        assert!(u.d.abs() > half || (u.s - wall.head(st)).abs() < 0.01, "soldier {} over the face away from the stair's head: {u:?}", s.id);
                    }
                }
            }
        }
    }
    let outside = game.lines[line as usize].as_ref().unwrap().outside;
    for s in &game.soldiers {
        let u = s.up.unwrap_or_else(|| panic!("soldier {} up on the wall ({:.0},{:.0})", s.id, s.x, s.y));
        assert!(u.line == line && u.d.abs() < half - WALL_FACE && (u.s - 150.0).abs() < 30.0, "on the walkway round the post: {u:?}");
        assert!(is_wall(game.world.cover[game.world.idx(s.x as usize, s.y as usize)]), "standing on the wall");
        // (The walkway lies behind the fence, the bank's slope beyond: the
        // front line in its outer two rows, the bowmen in its inner two.)
        assert_eq!(u.d * outside > -2.0, s.arm.front(), "{:?}: the front line on the outer rows, bowmen the inner", s.arm);
    }
}

/// A flight turned to rise toward the wall's start, on a wall that slants:
/// up it and down it again step by step, nobody jumping. And with the wall
/// broken under a flight's foot - its head standing - the company still
/// goes up by it (till 2026-12-07 the way was measured from the foot, and
/// they stood there for ever).
#[test]
fn a_turned_flight_on_a_slanted_wall_and_one_with_the_wall_down_at_its_foot() {
    // The slanted wall, the flight turned.
    let (mut game, _, c) = walled(83, false);
    let plan = game.plan_line(Kind::StoneWall, (150.0, 470.0), None, (330.0, 380.0), false);
    let slant = game.place_line(plan, true).expect("the slanted wall");
    let mid = game.lines[slant as usize].as_ref().unwrap().point(100.0, 0.0);
    let i = game.add_rampart(mid.0, mid.1, -1.0).expect("the turned flight");
    game.finish(i);
    let post = game.lines[slant as usize].as_ref().unwrap().point(140.0, 0.0);
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut walk = |game: &mut Game, ticks: u32| {
        for _ in 0..ticks {
            game.tick();
            for s in &game.soldiers {
                if let Some(&(px, py)) = last.get(&s.id) {
                    let step = (s.x - px).hypot(s.y - py);
                    assert!(step <= s.pace() + 0.01, "soldier {} jumped {step:.2} px at {:.1},{:.1} ({:?})", s.id, s.x, s.y, s.up);
                }
                last.insert(s.id, (s.x, s.y));
            }
        }
    };
    game.apply(Command::Move(c, post)).expect("up the slanted wall");
    walk(&mut game, 2500);
    let up = game.soldiers.iter().filter(|s| s.up.is_some_and(|u| u.line == slant && u.d.abs() < WALL_WIDTH / 2.0)).count();
    assert_eq!(up, 10, "all up on the slanted wall's walkway");
    game.apply(Command::Move(c, (300.0, 520.0))).unwrap();
    walk(&mut game, 2500);
    assert!(game.soldiers.iter().all(|s| s.up.is_none()), "all down again");

    // The wall down under a flight's foot.
    let (mut game, line, c) = walled_company(84);
    let wall = game.lines[line as usize].clone().unwrap();
    let st = wall.stairs[0];
    let (foot, head) = (wall.foot(st).0, wall.head(st));
    assert!(foot < head - 8.0);
    for k in -8..=4 {
        for d in -5..=5 {
            let p = wall.point(foot + k as f32 * 0.5, d as f32 * 0.5 * (WALL_WIDTH / 5.0));
            let i = game.world.idx(p.0 as usize, p.1 as usize);
            if is_stone_wall(game.world.cover[i]) {
                game.world.cover[i] = 0;
            }
        }
    }
    let at = wall.point(head + 25.0, 0.0);
    game.apply(Command::Move(c, at)).expect("sent up by the stair whose head stands");
    assert_eq!(game.company(c).and_then(|c| c.wall).map(|w| w.stair), Some(st), "by that stair");
    run(&mut game, 2500);
    let up = game.soldiers.iter().filter(|s| s.up.is_some_and(|u| u.d.abs() < WALL_WIDTH / 2.0)).count();
    assert_eq!(up, 10, "all up past the gap under the flight's foot");
}

/// Wall stairs (the owner, 2026-12-07; ramparts since 2026-11-29): the way
/// up a wall, set onto it by the player - only on a wall, clear of its ends
/// and of the stairs it has, a flight of stone steps lying along its inner
/// face, rising toward the wall's end or, turned, its start. A wall is laid
/// with none: no company can be sent up it till wall stairs stand; then it
/// goes up by them - from their foot along the flight to its head, over the
/// face nowhere else - and comes down the same way. Pulled down, their
/// stair is the wall's no more; and the wall's section pulled down takes
/// the stairs on it along.
#[test]
fn wall_stairs_are_the_way_up_a_wall() {
    let (mut game, line, c) = walled(83, false);
    let l = game.lines[line as usize].clone().unwrap();
    assert!(l.stairs.is_empty(), "a wall is laid with no stairs");
    let (st, half) = (120.0, WALL_WIDTH / 2.0);
    let (on, at_end) = (l.point(st, 0.0), l.point(3.0, 0.0));
    assert_eq!(game.apply(Command::Move(c, (on.0, 300.0))), Err("NO STAIRS UP TO THAT PART OF THE WALL - BUILD WALL STAIRS THERE"));
    assert_eq!(game.apply(Command::Rampart(300.0, 400.0, false)), Err("WALL STAIRS GO ON A WALL"));
    assert_eq!(game.apply(Command::Rampart(at_end.0, at_end.1, false)), Err("TOO NEAR THE END OF THE WALL"));
    game.apply(Command::Rampart(on.0, on.1, false)).unwrap();
    assert_eq!(game.apply(Command::Rampart(on.0 + 12.0, on.1, true)), Err("THE WALL HAS STAIRS THERE ALREADY"));
    let l = game.lines[line as usize].clone().unwrap();
    let (stairs, got) = l.ramparts[0];
    assert!((got - st).abs() < 1.0 && l.stairs == [got] && l.rise(got) == 1.0, "a stair of the wall's where it was clicked: {got} for {st}");
    let st = got;
    let b = game.buildings[stairs as usize].as_ref().unwrap();
    assert!(b.kind() == Kind::Rampart && !b.built && b.kind().name() == "WALL STAIRS", "a site of its own");
    let px = b.line.as_ref().unwrap().px.clone();
    let inside = -l.outside;
    let out = |y: u16| (y as f32 + 0.5 - 300.0) * inside - half;
    assert!(px.len() >= 50 && px.iter().all(|&(x, y, ..)| out(y) > -1.0 && out(y) < FLIGHT_DEPTH + 1.0 && (x as f32 + 0.5 - on.0).abs() <= FLIGHT_LEN / 2.0 + 1.0), "its steps along the inside of the wall, at the click: {}", px.len());
    assert_eq!(game.apply(Command::Move(c, (on.0, 300.0))), Err("NO STAIRS UP TO THAT PART OF THE WALL - BUILD WALL STAIRS THERE"), "none up a flight still going up");
    game.finish(stairs);
    assert!(px.iter().all(|&(x, y, ..)| { let m = game.world.cover[game.world.idx(x as usize, y as usize)]; is_wall(m) && !is_stone_wall(m) }), "built, they are of the wall: stone steps");
    game.apply(Command::Move(c, (on.0, 300.0))).unwrap();
    let (foot, head, lane) = (l.foot(st), l.head(st), l.lane(st));
    assert!(foot.0 < st - FLIGHT_LEN / 2.0 && head > st && foot.1 * inside > half + FLIGHT_DEPTH && lane * inside > half, "the foot before the lowest step, out from the wall; the head up the wall: {foot:?}, {head}");
    // Off the walkway on the inside: on the flight - in its lane, between
    // its foot and its head - or between its foot and its lowest step, or
    // stepping across the face at its head.
    let on_stairs = |(us, ud): (f32, f32)| us >= foot.0 - 0.01 && us <= head + 0.01 && ((ud - lane).abs() < 0.01 || (us - foot.0).abs() < 0.01 && ud * inside <= foot.1 * inside + 0.01 || (us - head).abs() < 0.01 && ud * inside < lane * inside);
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut climbed = 0;
    for _ in 0..2500 {
        game.tick();
        for s in &game.soldiers {
            if let Some(&(px, py)) = last.get(&s.id) {
                let step = (s.x - px).hypot(s.y - py);
                assert!(step <= s.pace() + 0.01, "soldier {} jumped {step:.2} px", s.id);
            }
            if s.duty == ashenfort::sim::war::Duty::Line {
                last.insert(s.id, (s.x, s.y));
            } else {
                last.remove(&s.id);
            }
            let Some(u) = s.up else { continue };
            if u.d.abs() > half {
                assert!(on_stairs((u.s, u.d)), "soldier {} off the wall away from the stairs: {u:?}", s.id);
                climbed += 1;
            } else if u.d.abs() > half - WALL_FACE {
                assert!((u.s - head).abs() < 0.01, "soldier {} over the face away from the stairs' head: {u:?}", s.id);
            }
        }
    }
    assert!(climbed > 100, "they climbed the flight: {climbed} steps on it");
    assert!(game.soldiers.iter().all(|s| s.up.is_some_and(|u| u.line == line && !u.moving)), "all up on the wall by the stairs");
    // Down again the same way, to the ground at the foot.
    game.apply(Command::Move(c, (300.0, 420.0))).unwrap();
    let mut down = 0;
    for _ in 0..1500 {
        game.tick();
        for s in &game.soldiers {
            if let Some(&(px, py)) = last.get(&s.id) {
                assert!((s.x - px).hypot(s.y - py) <= s.pace() + 0.01, "soldier {} jumped coming down: {:.2} px from ({px:.1},{py:.1}) to ({:.1},{:.1}), {:?}", s.id, (s.x - px).hypot(s.y - py), s.x, s.y, s.up);
            }
            if s.duty == ashenfort::sim::war::Duty::Line {
                last.insert(s.id, (s.x, s.y));
            } else {
                last.remove(&s.id);
            }
            if let Some(u) = s.up.filter(|u| u.d.abs() > half) {
                assert!(on_stairs((u.s, u.d)), "soldier {} down off the wall away from the stairs: {u:?}", s.id);
                down += 1;
            }
        }
    }
    assert!(down > 100 && game.soldiers.iter().all(|s| s.up.is_none()), "all down by the stairs: {down} steps on them");
    // Pulled down: the stair is the wall's no more, its ground open again.
    let mid = game.buildings[stairs as usize].as_ref().unwrap().pose;
    game.bulldoze(mid.x, mid.y).unwrap();
    let l = game.lines[line as usize].as_ref().unwrap();
    assert!(l.ramparts.is_empty() && l.stairs.is_empty() && game.buildings[stairs as usize].is_none(), "gone with their stair");
    assert!(px.iter().all(|&(x, y, ..)| game.world.cover[game.world.idx(x as usize, y as usize)] < C_BUILDING), "the ground open again");
    // Set again, turned - rising toward the wall's start - and the wall's
    // section under them pulled down: they go too.
    game.apply(Command::Rampart(on.0, on.1, true)).unwrap();
    let l = game.lines[line as usize].clone().unwrap();
    let (again, st) = l.ramparts[0];
    assert!(l.rise(st) == -1.0 && l.foot(st).0 > st && l.head(st) < st, "turned: the foot toward the wall's end");
    game.bulldoze(on.0, 300.0).unwrap();
    assert!(game.buildings[again as usize].is_none(), "wall stairs go with the wall under them");
    assert!(game.lines[line as usize].as_ref().is_none_or(|l| l.ramparts.is_empty() && l.stairs.is_empty()));
}

/// Wall stairs marked out are built by the villagers, of stone from the
/// stores, as any site is (of 10 wood till 2026-12-07).
#[test]
fn villagers_build_the_wall_stairs() {
    let (mut game, line, _) = walled(84, false);
    game.set_stock(Cargo::Stone, 200);
    let on = game.lines[line as usize].as_ref().unwrap().point(120.0, 0.0);
    let (stone, wood) = (game.count(Cargo::Stone), game.count(Cargo::Wood));
    game.apply(Command::Rampart(on.0, on.1, false)).unwrap();
    let i = game.lines[line as usize].as_ref().unwrap().ramparts[0].0;
    let mut days = 0;
    while days < 4 && !game.buildings[i as usize].as_ref().unwrap().built {
        run(&mut game, DAY_TICKS);
        days += 1;
    }
    assert!(game.buildings[i as usize].as_ref().unwrap().built, "built within four days");
    // (The stone the town's other sites took in those days besides.)
    assert_eq!((Kind::Rampart.stone_cost(), Kind::Rampart.wood_cost()), (WALL_STAIRS_STONE, 0), "of {WALL_STAIRS_STONE} stone, and no wood");
    assert!(game.count(Cargo::Stone) <= stone - WALL_STAIRS_STONE && game.count(Cargo::Wood) >= wood, "stone {stone} to {}, wood {wood} to {}", game.count(Cargo::Stone), game.count(Cargo::Wood));
}

/// Up on the wall, the soldiers are out of reach of the dead below: one
/// held at the foot of the outer face, within a blow of a swordsman, strikes
/// nobody in 600 ticks. And a bowman up there shoots further than from the
/// ground: at the dead WALL_REACH times BOW_RANGE off.
#[test]
fn up_on_the_wall_out_of_reach() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let (mut game, line, c) = walled_company(82);
    game.apply(Command::Move(c, (300.0, 292.0))).unwrap();
    run(&mut game, 2500);
    assert!(game.soldiers.iter().all(|s| s.up.is_some_and(|u| !u.moving)), "all up and in place");
    let l = game.lines[line as usize].as_ref().unwrap();
    let outside = l.outside;
    let sword = game.soldiers.iter().find(|s| s.arm.front() && s.up.is_some_and(|u| u.d * outside > 0.5)).unwrap();
    let u = sword.up.unwrap();
    // Just off the outer face, on the ground, by the swordsman.
    let at = [8.2f32, 8.4, 8.6]
        .iter()
        .map(|&d| l.point(u.s, outside * d))
        .find(|p| !is_wall(game.world.cover[game.world.idx(p.0 as usize, p.1 as usize)]))
        .unwrap();
    // (Behind the fence, the bank's slope between them: further off than a blow.)
    assert!((at.0 - sword.x).hypot(at.1 - sword.y) < 12.0, "just below the swordsman");
    let hold = |game: &mut Game, at: (f32, f32), wait: bool| {
        game.skeletons.clear();
        game.skeletons.push(Skeleton { id: 0, x: at.0, y: at.1, hp: 200, wait: if wait { u16::MAX } else { 0 }, prey: Prey::None, reached: false, aim: u16::MAX, look: at, striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    };
    for _ in 0..600 {
        hold(&mut game, at, false);
        game.tick();
    }
    assert!(game.soldiers.len() == 10 && game.soldiers.iter().all(|s| s.wounds == 0), "nobody struck from below");
    // A bowman up there shoots past BOW_RANGE.
    let bow = game.soldiers.iter().find(|s| s.arm.bow()).unwrap();
    let (bx, by) = (bow.x, bow.y);
    let (fx, fy) = game.lines[line as usize].as_ref().unwrap().facing(bow.up.unwrap().s);
    let far = (bx + fx * BOW_RANGE * 1.15, by + fy * BOW_RANGE * 1.15);
    let arrows: u32 = game.soldiers.iter().map(|s| s.arrows as u32).sum();
    for _ in 0..200 {
        hold(&mut game, far, true);
        game.tick();
    }
    let after: u32 = game.soldiers.iter().map(|s| s.arrows as u32).sum();
    assert!(after < arrows, "a bowman on the wall shoots at the dead {:.0} px off", BOW_RANGE * 1.15);
}

/// Soldiers on foot do not cross a wall: a company sent to a point beyond
/// it goes round by the gatehouse, and gets there.
#[test]
fn soldiers_on_foot_go_by_the_gatehouse() {
    let (mut game, _, c) = walled_company(83);
    game.apply(Command::Move(c, (300.0, 200.0))).unwrap();
    let mut by_gate = false;
    for _ in 0..3000 {
        game.tick();
        for s in &game.soldiers {
            let cv = game.world.cover[game.world.idx(s.x as usize, s.y as usize)];
            assert!(s.up.is_none() && (!is_wall(cv) || cv == M_GATE), "soldier {} over the wall at {:.0},{:.0}", s.id, s.x, s.y);
            by_gate |= (s.x - 400.0).abs() < 8.0 && (s.y - 300.0).abs() < 10.0;
        }
    }
    let a = game.companies[0].anchor;
    assert!((a.0 - 300.0).hypot(a.1 - 200.0) < 3.0, "got there: {a:?}");
    assert!(by_gate, "through the gatehouse");
    assert!(game.soldiers.iter().all(|s| s.y < 290.0), "all beyond the wall");
}

/// A company out at its post: at nightfall its soldiers pitch a camp behind
/// the line - a tent for every two in rings facing their fires, a kitchen
/// tent and a wood pile, every piece of it up (no tent's door on a fire) -
/// and by night all but the watch are asleep in the tents; at dawn they are
/// back in the line. Nobody jumps.
#[test]
fn a_company_makes_camp_at_nightfall() {
    use ashenfort::sim::war::Duty;
    let mut game = Game::with_world(World::blank(2048), 91);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    let n = game.soldiers.len();
    assert!(n >= 8, "the company raised: {n}");
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut slept = 0;
    // On through the night to the next morning.
    let day = game.clock.day();
    while game.clock.day() == day || game.clock.day_frac() < 0.35 {
        game.tick();
        for s in &game.soldiers {
            if let Some(&(px, py)) = last.get(&s.id) {
                assert!((s.x - px).hypot(s.y - py) <= s.pace() + 0.01, "soldier {} jumped", s.id);
            }
            last.insert(s.id, (s.x, s.y));
        }
        slept = slept.max(game.soldiers.iter().filter(|s| s.duty == Duty::Asleep).count());
        if game.clock.day() > day && game.clock.day_frac() < 0.1 && game.clock.tick % 600 == 0 {
            let camp = game.war_camps.first().expect("a camp");
            assert!(camp.pitched(), "pitched by midnight");
        }
    }
    let camp = game.war_camps.first().expect("a camp");
    let c = &game.companies[0];
    let tents: Vec<u16> = camp.built(Kind::Tent).collect();
    let fires: Vec<u16> = camp.built(Kind::CampFire).collect();
    assert_eq!(tents.len(), n.div_ceil(TENT_SLEEPS), "a tent for every two");
    assert!(!fires.is_empty() && camp.built(Kind::FieldCamp).count() == 1 && camp.built(Kind::WoodPile).count() == 1, "fires, a kitchen tent and a wood pile");
    assert!(camp.pieces.iter().all(|p| p.built.is_some()), "every piece up, every fire among them");
    let at = |i: u16| { let b = game.buildings[i as usize].as_ref().unwrap(); (b.pose.x, b.pose.y, b.pose.dx, b.pose.dy) };
    for &t in &tents {
        let (x, y, dx, dy) = at(t);
        let f = fires.iter().map(|&f| at(f)).min_by(|a, b| (a.0 - x).hypot(a.1 - y).total_cmp(&(b.0 - x).hypot(b.1 - y))).unwrap();
        let (fx, fy) = (f.0 - x, f.1 - y);
        let d = fx.hypot(fy);
        // (A tent in the hollow amid three rings looks out between two.)
        if d < WAR_RING_R + 2.0 {
            assert!((fx * dx + fy * dy) / d > 0.9, "tent {t} faces its fire");
        }
    }
    let (cx, cy) = camp.centre;
    assert!((cx - c.post.0) * c.facing.0 + (cy - c.post.1) * c.facing.1 < 0.0, "behind the line");
    assert_eq!(slept, n - 2, "all but the watch of two asleep in the night");
    assert!(game.soldiers.iter().all(|s| s.duty == Duty::Line), "up in the morning");
    for (p, id) in c.members.iter().enumerate() {
        let s = game.soldiers.iter().find(|s| s.id == *id).unwrap();
        let at = game.place_in(0, p);
        assert!((s.x - at.0).hypot(s.y - at.1) < 3.0, "soldier {id} back in its place in the line");
    }
}

/// A swordsmen's company of ten raised in a garrison and out at its post at
/// (900, 1024), facing east, by the afternoon; `ground` first makes the
/// land (trees, say). The company's id.
fn posted_company(seed: u64, ground: impl Fn(&mut World)) -> (Game, u32) {
    posted_company_of(seed, 10, ground)
}

/// The same with a company of `n` soldiers.
fn posted_company_of(seed: u64, n: u32, ground: impl Fn(&mut World)) -> (Game, u32) {
    let mut world = World::blank(2048);
    ground(&mut world);
    let mut game = Game::with_world(world, seed);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 680.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(n + 10);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, n.max(20));
    }
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, n as u8, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    let id = game.companies[0].id;
    (game, id)
}

/// Soldiers find their way round, near or far, and take up their places on
/// their company's own side (the owner, 2026-11-22: by a river, a soldier
/// whose place fell across the water stood at the bank for good, the bridge
/// out of reach of the short search for a way round). A company halted on
/// the bank, half its line over the water, every soldier in their place on
/// this side; across by the bridge, every one with it; and one put back on
/// this bank, round by the bridge 270 px off to their place.
#[test]
fn soldiers_find_their_way_round_and_keep_to_their_side() {
    use ashenfort::sim::war::Duty;
    let mut world = World::blank(1024);
    for y in 0..1024 {
        for x in 640..662 {
            world.ground[y * 1024 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 7);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 150.5, 512.5, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Bridge, 651.0, 250.5, 1.0, 0.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 200.5, 650.5, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 3_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((230.0, 512.0)))).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS / 3);
    let id = game.companies[0].id;
    // (Each step begun in the morning: no camp in the way.)
    let morning = |game: &mut Game| game.clock.tick = (game.clock.tick / DAY_TICKS as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 * 3 / 10;
    let order = |game: &mut Game, to: (f32, f32), ticks: u32| {
        morning(game);
        game.apply(Command::Move(id, to)).unwrap();
        run(game, ticks);
    };
    let off = |game: &Game| -> Vec<(u32, f32, f32)> {
        let k = game.companies.iter().position(|c| c.id == id).unwrap();
        let line = game.soldiers.iter().filter(|s| s.company == id && s.duty == Duty::Line);
        line.filter_map(|s| {
            let at = game.place_in(k, game.companies[k].members.iter().position(|&m| m == s.id).unwrap());
            ((s.x - at.0).hypot(s.y - at.1) > 3.0).then_some((s.id, s.x, s.y))
        })
        .collect()
    };
    order(&mut game, (634.0, 520.0), 1_500);
    assert_eq!(game.soldiers.iter().filter(|s| s.company == id && s.duty == Duty::Line).count(), 10, "all ten out");
    assert!(off(&game).is_empty(), "halted on the bank, each in their place: off {:?}", off(&game));
    assert!(game.soldiers.iter().filter(|s| s.company == id).all(|s| s.x < 640.0), "none across the water");
    order(&mut game, (690.0, 520.0), 3_000);
    assert!(off(&game).is_empty(), "across by the bridge, each in their place: off {:?}", off(&game));
    morning(&mut game);
    let one = game.soldiers.iter().position(|s| s.company == id).unwrap();
    let s = &mut game.soldiers[one];
    (s.x, s.y, s.next) = (620.0, 520.0, 0);
    s.path.clear();
    run(&mut game, 2_000);
    assert!(off(&game).is_empty(), "round by the bridge to their place: off {:?}", off(&game));
}

/// On to the middle of the coming night.
fn to_midnight(game: &mut Game) {
    let day = game.clock.day();
    while game.clock.day() == day {
        game.tick();
    }
}

/// Behind a company posted at the edge of a wood the camp goes to a
/// clearing near by, if there is one. With none, it goes up in the wood:
/// the trees on its ground are felled first, and their wood stacked on the
/// pile, and the fires are lit.
#[test]
fn a_camp_goes_to_a_clearing_or_fells_its_trees() {
    let clearing = (855.0f32, 979.0f32);
    let wood = |open: bool| {
        move |w: &mut World| {
            for y in (920..1130).step_by(7) {
                for x in (745..885).step_by(7) {
                    let (x, y) = (x as f32, y as f32);
                    if !open || (x - clearing.0).hypot(y - clearing.1) > 45.0 {
                        w.plant(x, y, 3.0);
                    }
                }
            }
        }
    };
    let (mut game, _) = posted_company(92, wood(true));
    to_midnight(&mut game);
    let c = game.war_camps.first().expect("a camp").centre;
    assert!((c.0 - clearing.0).hypot(c.1 - clearing.1) < 20.0, "in the clearing: {c:?}");
    let (mut game, _) = posted_company(93, wood(false));
    to_midnight(&mut game);
    let camp = game.war_camps.first().expect("a camp in the wood");
    assert!(camp.pitched() && camp.built(Kind::Tent).count() >= 2, "pitched in the wood");
    for p in camp.pieces.iter().filter(|p| p.built.is_some()) {
        let mut leafy = 0;
        p.pose.pixels(0.0, |x, y, _, _| leafy += (game.world.canopy[game.world.idx(x as usize, y as usize)] != 0) as u32);
        assert_eq!(leafy, 0, "no tree left standing on the {:?}", p.pose.kind);
    }
    let lit = camp.built(Kind::CampFire).all(|f| game.buildings[f as usize].as_ref().unwrap().heat > 0);
    assert!(lit, "the fires lit with the wood felled");
}

/// A camp is never pitched in an animal farm's pen (the owner, 2026-11-21):
/// with a sheep farm's pen just where the camp would go, the camp goes
/// elsewhere, no piece in the pen and its ring clear of the farm's ground.
#[test]
fn a_camp_is_never_in_an_animal_pen() {
    let (mut game, _) = posted_company(92, |_| {});
    to_midnight(&mut game);
    let spot = game.war_camps.first().expect("a camp").centre;
    let (mut game, _) = posted_company(92, |_| {});
    // A sheep farm whose pen's middle is the camp's spot.
    // (Its door toward the post, the camp's spot in its pen: a little off
    // the middle, toward the fold's side, so a 10's camp still finds
    // room on the other.)
    let off = pose(Kind::SheepFarm, 0.0, 0.0, 1.0, 0.0).world(12.0, -28.0);
    let farm = game.place_built(pose(Kind::SheepFarm, spot.0 - off.0, spot.1 - off.1, 1.0, 0.0)).expect("the farm stands");
    let fold = game.buildings[farm as usize].as_ref().unwrap().pose;
    let (u, v) = fold.local(spot.0, spot.1);
    assert!(fold.pen_box().unwrap().holds(u, v, -5.0), "the pen on the camp's spot");
    to_midnight(&mut game);
    let camp = game.war_camps.first().expect("a camp all the same");
    assert!(fold.pen_gap(camp.centre.0, camp.centre.1).unwrap() >= camp.ring, "its ring clear of the pen: {:?}", camp.centre);
    for p in &camp.pieces {
        p.pose.pixels(0.0, |x, y, _, _| assert!(!fold.owns(x as f32 + 0.5, y as f32 + 0.5), "a {:?} in the pen", p.pose.kind));
    }
}

/// A camp left behind is brought nothing more (the owner, 2026-12-06:
/// villagers ran to and fro between an old kitchen tent and a barn - the
/// meals carried out of it to be taken down were brought straight back, a
/// soldiers' store under half its food). The company marched off and
/// camped anew, the old kitchen tent is emptied and taken down.
#[test]
fn a_camp_left_behind_is_brought_no_meals() {
    let (mut game, c) = posted_company(92, |_| {});
    to_midnight(&mut game);
    let old = game.war_camps.first().expect("a camp").centre;
    let tent = game.war_camps[0].built(Kind::FieldCamp).next().expect("a kitchen tent");
    game.put(tent, Cargo::Food, 10);
    game.apply(Command::Move(c, (1500.0, 1024.0))).unwrap();
    let stands = |game: &Game| game.war_camps.iter().any(|k| k.centre == old && k.built(Kind::FieldCamp).next().is_some());
    let mut brought = 0;
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        let left = game.war_camps.iter().any(|k| k.centre == old && k.company == ashenfort::sim::war::NO_COMPANY);
        if left && stands(&game) {
            brought += game.hauls.iter().filter(|h| h.to == tent).count();
        }
    }
    assert_eq!(brought, 0, "nothing asked for at a camp left behind");
    assert!(game.war_camps.iter().any(|k| k.company == c && k.pitched()), "the company in a new camp");
    assert!(!stands(&game), "the old kitchen tent emptied and taken down");
}

/// Nor is a camp left behind and kept, no other pitched, drawn on by the
/// town (the owner's save, 2026-12-06: a barn drew the meals from the kept
/// kitchen tent, and they were brought back): a day on, with a barn by it,
/// it holds what it held.
#[test]
fn a_camp_kept_is_neither_drawn_on_nor_filled() {
    let (mut game, c) = posted_company(92, |_| {});
    to_midnight(&mut game);
    let tent = game.war_camps[0].built(Kind::FieldCamp).next().expect("a kitchen tent");
    game.camping = false;
    game.apply(Command::Move(c, (1500.0, 1024.0))).unwrap();
    while game.war_camps[0].company != ashenfort::sim::war::NO_COMPANY {
        game.tick();
    }
    // (A barn nearer it than any other store; a load or two of meals in
    // the tent, under half of what it keeps.)
    let at = game.war_camps[0].centre;
    game.place_built(pose(Kind::Warehouse, at.0, at.1 + 90.0, 0.0, -1.0)).expect("a barn by the camp");
    game.buildings[tent as usize].as_mut().unwrap().goods[Cargo::Food as usize] = 20;
    let held = |game: &Game| game.buildings[tent as usize].as_ref().expect("the tent stands").goods;
    let before = held(&game);
    let mut asked = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        asked += game.hauls.iter().filter(|h| h.to == tent || h.from == tent).count();
    }
    assert_eq!((asked, held(&game)), (0, before), "kept as it was left");
}

/// A camp's kitchen tent brought down (by the dead, as here, or a fire) is
/// its camp's no more: a house put up after it, taking its number, is not
/// the camp's kitchen (it was till 2026-12-05), and the company pitches a
/// kitchen tent again.
#[test]
fn a_camp_tent_brought_down_is_pitched_again() {
    let mut game = Game::with_world(World::blank(2048), 91);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, 20);
    }
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    let day = game.clock.day();
    while game.clock.day() == day || game.clock.day_frac() < 0.35 {
        game.tick();
    }
    let kitchen = |game: &Game| game.war_camps[0].built(Kind::FieldCamp).next();
    let k = kitchen(&game).expect("a kitchen tent");
    let at = game.buildings[k as usize].as_ref().unwrap().pose;
    game.bulldoze(at.x, at.y).unwrap();
    let house = game.place_built(pose(Kind::House, 400.0, 700.0, 0.0, 1.0)).unwrap();
    assert_eq!(house, k, "the house takes the tent's number");
    assert_eq!(kitchen(&game), None, "and is not the camp's kitchen");
    run(&mut game, DAY_TICKS);
    assert!(kitchen(&game).is_some_and(|k| game.buildings[k as usize].as_ref().is_some_and(|b| b.kind() == Kind::FieldCamp)), "pitched again");
}

/// A company in camp, moved, strikes its tents and puts out its fires
/// before it leaves its post. And none is made with the dead in reach.
#[test]
fn a_camp_is_struck_before_the_company_moves() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let (mut game, c) = posted_company(94, |_| {});
    to_midnight(&mut game);
    assert!(game.war_camps.first().is_some_and(|k| k.pitched() && k.standing()), "in camp");
    game.apply(Command::Move(c, (900.0, 1300.0))).unwrap();
    let mut moved = false;
    for _ in 0..2000u32 {
        let standing = game.camp_of(c).is_some_and(|k| game.war_camps[k].standing());
        game.tick();
        let a = game.companies[0].anchor;
        if !moved && (a.0 - 900.0).hypot(a.1 - 1024.0) > 0.5 {
            moved = true;
            assert!(!standing, "moving off with tents standing");
        }
    }
    assert!(moved, "the tents struck, and off");
    let a = game.companies[0].anchor;
    assert!((a.0 - 900.0).hypot(a.1 - 1300.0) < 3.0, "and then off where it was sent");
    // The dead 300 px off: no camp.
    let (mut game, _) = posted_company(95, |_| {});
    game.skeletons.push(Skeleton { id: 0, x: 1200.0, y: 1024.0, hp: 99, wait: u16::MAX, prey: Prey::None, reached: false, aim: u16::MAX, look: (0.0, 0.0), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    game.companies[0].order = ashenfort::sim::war::Order::Hold;
    let day = game.clock.day();
    while game.clock.day() == day {
        game.skeletons[0].x = 1200.0;
        game.tick();
    }
    assert!(game.war_camps.is_empty(), "no camp with the dead in reach");
}

/// A tent whose standing spot cannot be stepped onto - a post driven in
/// there - is struck from beside it, and the company moves off. (Until
/// 2026-11-24 a soldier sliding to and fro before such a spot, moving at
/// every tick and no nearer, never began: the owner's bowmen were held at
/// their camp for days by their last tent.)
#[test]
fn a_tent_is_struck_from_beside_a_spot_that_cannot_be_stood_on() {
    let (mut game, c) = posted_company(94, |_| {});
    to_midnight(&mut game);
    let spots: Vec<(f32, f32)> = game.war_camps[0].pieces.iter().filter(|p| p.built.is_some()).map(|p| p.pose.world(0.0, p.pose.kind.front() + 2.0)).collect();
    assert!(spots.len() >= 3, "tents and fires pitched: {}", spots.len());
    for (x, y) in spots {
        let i = game.world.idx(x as usize, y as usize);
        game.world.cover[i] = C_FENCE;
        game.world.touch(x as usize, y as usize);
    }
    game.nav.rebuild(&game.world);
    game.apply(Command::Move(c, (900.0, 1300.0))).unwrap();
    run(&mut game, 3000);
    assert!(!game.war_camps[0].standing(), "every tent of that camp struck");
    let a = game.companies[0].anchor;
    assert!((a.0 - 900.0).hypot(a.1 - 1300.0) < 3.0, "and the company off where it was sent: {a:?}");
}

/// A company posted on a wall comes down at night and camps on the wall's
/// inside, never on the dead's side.
#[test]
fn on_a_wall_the_camp_is_on_the_inside() {
    let (mut game, line, c) = walled_company(84);
    game.camping = true;
    game.apply(Command::Move(c, (300.0, 292.0))).unwrap();
    to_midnight(&mut game);
    let camp = game.war_camps.first().expect("a camp");
    assert!(camp.pitched(), "pitched");
    let l = game.lines[line as usize].as_ref().unwrap();
    let (fx, fy) = l.facing(150.0);
    let p = l.point(150.0, 0.0);
    for pc in camp.pieces.iter().filter(|pc| pc.built.is_some()) {
        let out = (pc.pose.x - p.0) * fx + (pc.pose.y - p.1) * fy;
        assert!(out < -WALL_WIDTH, "{:?} on the inside: {out:.0}", pc.pose.kind);
    }
}

/// A camp that stays grows: a fence on its third day, watchtowers on its
/// fifth, and crates and barrels a couple a day, up to a dozen - a company of
/// CAMP_SMALL (20) soldiers' or more. Left behind, all that rots away over
/// some days, and the camp is gone.
#[test]
fn a_camp_that_stays_grows_and_rots_when_left() {
    let (mut game, c) = posted_company_of(97, CAMP_SMALL as u32, |_| {});
    assert_eq!(game.company(c).unwrap().members.len(), CAMP_SMALL, "a company of {CAMP_SMALL}");
    to_midnight(&mut game);
    let (day0, centre) = (game.war_camps[0].day, game.war_camps[0].centre);
    let until = |game: &mut Game, day: u32| {
        while game.clock.day() < day {
            game.tick();
        }
        run(game, 200);
        let k = &game.war_camps[0];
        (k.fence, k.towers, k.clutter as u32)
    };
    assert_eq!(until(&mut game, day0 + CAMP_FENCE_DAY), (true, false, CAMP_FENCE_DAY * CAMP_CLUTTER_A_DAY), "a fence on its third day");
    assert_eq!(until(&mut game, day0 + CAMP_TOWER_DAY), (true, true, CAMP_TOWER_DAY * CAMP_CLUTTER_A_DAY), "watchtowers on its fifth");
    assert_eq!(until(&mut game, day0 + 9).2, CAMP_CLUTTER_MOST, "clutter up to its most");
    game.apply(Command::Move(c, (900.0, 1400.0))).unwrap();
    let old = |game: &Game| game.war_camps.iter().find(|k| k.centre == centre).map(|k| k.rot);
    run(&mut game, DAY_TICKS * CAMP_ROT_DAYS / 2);
    let half = old(&game).expect("still there, rotting");
    assert!(half > 0.3 && half < 0.7, "half rotted halfway: {half}");
    run(&mut game, DAY_TICKS * CAMP_ROT_DAYS / 2 + DAY_TICKS);
    assert_eq!(old(&game), None, "rotted away and gone");
}


/// A company of fewer than CAMP_SMALL (20) soldiers camps in tents round a
/// fire, with its kitchen tent and wood pile, and nothing grows round it (the
/// owner, 2026-12-06: "if <20 soldiers then never build a perimitor just do
/// tents and fire"): past its fifth day no fence, no watchtowers, no clutter.
#[test]
fn a_small_companys_camp_grows_nothing() {
    let (mut game, c) = posted_company(97, |_| {});
    assert!(game.company(c).unwrap().members.len() < CAMP_SMALL);
    to_midnight(&mut game);
    let day0 = game.war_camps[0].day;
    while game.clock.day() < day0 + CAMP_TOWER_DAY + 1 {
        game.tick();
    }
    let k = &game.war_camps[0];
    for kind in [Kind::Tent, Kind::CampFire, Kind::FieldCamp, Kind::WoodPile] {
        assert!(k.built(kind).next().is_some(), "its {kind:?}");
    }
    assert_eq!((k.fence, k.towers, k.clutter), (false, false, 0), "nothing grown round it");
}

/// A tower staffed from its panel raises a crew of TOWER_ARCHERS bowmen of
/// its own (ten since 2026-11-25, four before), who stand up on it and shoot
/// further than from the ground;
/// they take no orders but to be disbanded, and then are let go. A tower with
/// no crew is manned by the bowmen of a company posted by it, not the guards.
#[test]
fn a_tower_has_its_own_crew() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    use ashenfort::sim::war::Order;
    let town = |seed: u64| {
        let mut game = Game::with_world(World::blank(2048), seed);
        game.autonomy = false;
        game.camping = false;
        game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
        game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
        for y in [960.0, 990.0, 1060.0, 1090.0] {
            game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
        }
        game.add_settlers(20);
        game.set_stock(Cargo::Food, 2_000);
        game
    };
    let mut game = town(99);
    let t = game.place_built(pose(Kind::Tower, 760.0, 1024.0, -1.0, 0.0)).unwrap();
    game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
    game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
    game.apply(Command::Hire(t, 10, Arm::Bow)).unwrap();
    assert_eq!(game.companies[0].size as usize, TOWER_ARCHERS, "a crew of TOWER_ARCHERS");
    run(&mut game, DAY_TICKS / 2);
    let tp = game.buildings[t as usize].as_ref().unwrap().pose;
    assert_eq!(game.soldiers.len(), TOWER_ARCHERS, "the crew raised");
    for s in &game.soldiers {
        assert!(s.garrison == t && tp.contains(s.x, s.y, 0.0) && s.visible(), "soldier {} up on the tower: {:.0},{:.0}", s.id, s.x, s.y);
    }
    let c = game.companies[0].id;
    assert!(game.apply(Command::Order(c, Order::Attack)).is_err(), "no orders for a tower's crew");
    let arrows: u32 = game.soldiers.iter().map(|s| s.arrows as u32).sum();
    for _ in 0..200 {
        game.skeletons.clear();
        game.skeletons.push(Skeleton { id: 0, x: 760.0 + BOW_RANGE * 1.3, y: 1024.0, hp: 99, wait: u16::MAX, prey: Prey::None, reached: false, aim: u16::MAX, look: (0.0, 0.0), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
        game.tick();
    }
    let after: u32 = game.soldiers.iter().map(|s| s.arrows as u32).sum();
    assert!(after < arrows, "the crew shoots past BOW_RANGE");
    game.skeletons.clear();
    game.apply(Command::Disband(c)).unwrap();
    run(&mut game, 300);
    assert!(game.soldiers.is_empty(), "disbanded, let go");
    // No crew: the bowmen of a company posted by it man it.
    let mut game = town(100);
    let t = game.place_built(pose(Kind::Tower, 760.0, 1024.0, -1.0, 0.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 680.0, 1024.0, -1.0, 0.0)).unwrap();
    game.put(g, Cargo::Bows, TOWER_ARCHERS as u32 + 2);
    game.put(g, Cargo::Arrows, 40);
    game.apply(Command::Rally(g, Some((800.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, TOWER_ARCHERS as u8 + 2, Arm::Bow)).unwrap();
    // (Arrows in store besides: a recruit takes a full quiver, and the
    // armoury holds fewer than a dozen's.)
    game.set_stock(Cargo::Arrows, 200);
    run(&mut game, DAY_TICKS);
    let tp = game.buildings[t as usize].as_ref().unwrap().pose;
    let up = game.soldiers.iter().filter(|s| tp.contains(s.x, s.y, 0.0)).count();
    assert_eq!(up, TOWER_ARCHERS, "TOWER_ARCHERS of the bowmen posted by it up on the tower");
    assert!(game.npcs.iter().all(|n| game.on_tower(n) != Some(t)), "no guard on it");
}

/// A tower's bowmen loose at once when the dead come into reach - all
/// together, then each on their own beat - and the tower trains as it is
/// staffed: after TOWER_TRAIN_TICKS (a year) its arrows hit TRAIN_MOST
/// harder (the owner, 2026-11-30).
#[test]
fn a_tower_shoots_at_once_and_trains_as_it_is_staffed() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = Game::with_world(World::blank(2048), 99);
    game.autonomy = false;
    game.camping = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    let t = game.place_built(pose(Kind::Tower, 760.0, 1024.0, -1.0, 0.0)).unwrap();
    game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
    game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
    game.apply(Command::Hire(t, TOWER_ARCHERS as u8, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    let drilled = game.buildings[t as usize].as_ref().unwrap().drilled;
    assert!(drilled > 0 && drilled < TOWER_TRAIN_TICKS, "training while staffed: {drilled}");
    // One of the dead in reach: ten arrows at once, then one at a time.
    let dead = |id: u32| Skeleton { id, x: 760.0 + BOW_RANGE * 1.3, y: 1024.0, hp: 200, wait: u16::MAX, prey: Prey::None, reached: false, aim: u16::MAX, look: (0.0, 0.0), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 };
    let held = |g: &Game| g.soldiers.iter().map(|s| s.arrows as u32).sum::<u32>();
    game.skeletons.push(dead(0));
    let before = held(&game);
    game.tick();
    assert_eq!(before - held(&game), TOWER_ARCHERS as u32, "all of the crew loose at once");
    let mut shot = 0;
    for _ in 0..SHOOT_TICKS {
        let was = held(&game);
        game.tick();
        let now = was - held(&game);
        assert!(now <= 1, "then a stream, not a volley");
        shot += now;
    }
    assert_eq!(shot, TOWER_ARCHERS as u32, "each once in SHOOT_TICKS");
    // A year staffed: trained to the full, and its arrows hit harder.
    game.skeletons.clear();
    run(&mut game, 2 * SHOOT_TICKS as u32);
    game.buildings[t as usize].as_mut().unwrap().drilled = TOWER_TRAIN_TICKS - 5;
    run(&mut game, 10);
    assert_eq!(game.buildings[t as usize].as_ref().unwrap().drilled, TOWER_TRAIN_TICKS, "trained to the full, no further");
    assert_eq!(game.tower_drill(t), TRAIN_MOST);
    game.skeletons.push(dead(1));
    game.tick();
    assert!(!game.arrows_flying.is_empty() && game.arrows_flying.iter().all(|a| a.more == TRAIN_MOST), "its arrows TRAIN_MOST harder");
}

/// A tower's training is its own crew's (the owner, 2026-12-01: "if you
/// remove staff from arrow tower then that tower will lose that training
/// level, if completely emypty all training is lost, if 1 stay max training
/// will be 10% if it was 100% when fully staffed"): trained to the full with
/// all ten, cut to one it keeps a tenth; ten again, it is no more than that
/// at first; let go, none; guards up on it add nothing.
#[test]
fn a_towers_training_goes_with_its_crew() {
    let mut game = Game::with_world(World::blank(2048), 99);
    game.autonomy = false;
    game.camping = false;
    game.debug.instant_garrison = true;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    let t = game.place_built(pose(Kind::Tower, 760.0, 1024.0, -1.0, 0.0)).unwrap();
    game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
    game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
    game.apply(Command::Crew(t, TOWER_ARCHERS as u8)).unwrap();
    run(&mut game, 20);
    let crew = |g: &Game| g.companies.iter().find(|c| c.home == t).map_or(0, |c| c.members.len());
    assert_eq!(crew(&game), TOWER_ARCHERS, "a full crew");
    let drilled = |g: &Game| g.buildings[t as usize].as_ref().unwrap().drilled;
    game.buildings[t as usize].as_mut().unwrap().drilled = TOWER_TRAIN_TICKS;
    game.tick();
    assert_eq!(game.tower_drill(t), TRAIN_MOST, "a full crew a year: all of it");
    game.apply(Command::Crew(t, 1)).unwrap();
    game.tick();
    assert_eq!(drilled(&game), TOWER_TRAIN_TICKS / TOWER_ARCHERS as u32, "one left: a tenth of it");
    run(&mut game, 100);
    assert_eq!(drilled(&game), TOWER_TRAIN_TICKS / TOWER_ARCHERS as u32, "and no more, however long");
    game.apply(Command::Crew(t, TOWER_ARCHERS as u8)).unwrap();
    run(&mut game, 20);
    assert_eq!(crew(&game), TOWER_ARCHERS, "ten again");
    assert!(drilled(&game) <= TOWER_TRAIN_TICKS / TOWER_ARCHERS as u32 + 20, "the new nine untrained: {}", drilled(&game));
    game.apply(Command::Crew(t, 0)).unwrap();
    game.tick();
    assert_eq!((drilled(&game), game.tower_drill(t)), (0, 0.0), "let go, none of it left");
    // Guards up on it with no crew of its own add nothing.
    run(&mut game, DAY_TICKS);
    assert_eq!(drilled(&game), 0, "guards and villagers add none");
}

/// What a tower's crew fells is counted to the tower, a day at a time as a
/// workplace's goods (the owner, 2026-11-30: its kills charted on its panel):
/// so far today, then into its record of the year at dawn.
#[test]
fn a_towers_kills_are_counted_to_it() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = Game::with_world(World::blank(2048), 99);
    game.autonomy = false;
    game.camping = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    let t = game.place_built(pose(Kind::Tower, 760.0, 1024.0, -1.0, 0.0)).unwrap();
    game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
    game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
    game.apply(Command::Hire(t, TOWER_ARCHERS as u8, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 4);
    // Five of the dead in reach, standing, an iron arrow enough for each.
    let dead = |id: u32| Skeleton { id, x: 760.0 + BOW_RANGE * 1.3, y: 1000.0 + id as f32 * 12.0, hp: 1, wait: u16::MAX, prey: Prey::None, reached: false, aim: u16::MAX, look: (0.0, 0.0), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 };
    game.skeletons.extend((0..5).map(dead));
    let slain = game.slain;
    for _ in 0..40 * SHOOT_TICKS {
        if game.skeletons.is_empty() {
            break;
        }
        game.tick();
    }
    assert!(game.skeletons.is_empty(), "all five shot down: {} left", game.skeletons.len());
    let kills = |g: &Game| g.buildings[t as usize].as_ref().map(|b| (b.kills_today, b.kills_days.iter().sum::<u32>())).unwrap();
    assert_eq!(game.slain - slain, 5);
    assert_eq!(kills(&game), (5, 0), "five today, counted to the tower");
    // Dawn: today's into its record of the year.
    let left = DAY_TICKS as u64 - game.clock.tick % DAY_TICKS as u64;
    run(&mut game, left as u32 + 1);
    assert_eq!(kills(&game), (0, 5), "at dawn, yesterday's five");
}

/// A gatehouse is of stone, as its wall (the owner, 2026-11-29: "the wall
/// gate needs to be stone"; of timber till then): it costs 30 stone and no
/// wood, and what stands of it round the passage is the wall's own masonry
/// and flagstones - no stake, plank or post.
#[test]
fn a_gatehouse_is_of_stone() {
    assert_eq!((Kind::Gate.stone_cost(), Kind::Gate.wood_cost()), (30, 0));
    let (game, ..) = walled_company(81);
    let gate = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Gate).expect("the gatehouse");
    let (mut stone, mut passage, mut timber) = (0, 0, Vec::new());
    for y in (gate.pose.y - 20.0) as usize..(gate.pose.y + 20.0) as usize {
        for x in (gate.pose.x - 20.0) as usize..(gate.pose.x + 20.0) as usize {
            if !gate.pose.contains(x as f32 + 0.5, y as f32 + 0.5, -1.0) {
                continue;
            }
            match game.world.cover[game.world.idx(x, y)] {
                M_GATE => passage += 1,
                c if is_stone_wall(c) => stone += 1,
                c if matches!(c, M_STAKE | M_STAKE_LIT | M_FRAME | M_RIDGE | M_WALK | M_LOGS) => timber.push((x, y, c)),
                _ => {}
            }
        }
    }
    assert!(stone > 150 && passage > 60, "towers of stone either side of the passage: {stone} px of stone, {passage} of passage");
    assert!(timber.is_empty(), "nothing of it timber: {timber:?}");
}

/// A tower set down by a wall goes onto it: over its middle, its door on
/// the inside. The wall under it is cut away, the way through stays shut,
/// and the walkway runs on through the tower.
#[test]
fn a_tower_stands_on_a_wall() {
    let mut game = bare_game(101);
    game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    let line = lay(&mut game, Kind::StoneWall, (60.0, 200.0), None, (452.0, 200.0));
    let p = game.fit_tower(pose(Kind::Tower, 250.0, 212.0, 1.0, 0.0));
    assert!((p.y - 200.5).abs() < 1.0 && p.dy > 0.9, "onto the wall, facing in: {:?}", (p.x, p.y, p.dx, p.dy));
    let t = game.place_built(p).unwrap();
    let b = game.buildings[t as usize].as_ref().unwrap();
    assert!(b.door.1 > 210, "its door inside: {:?}", b.door);
    let l = game.lines[line as usize].as_ref().unwrap();
    let under = l.sections.iter().flat_map(|&i| game.buildings[i as usize].as_ref().unwrap().line.as_ref().unwrap().px.iter()).filter(|&&(x, y, ..)| b.pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0)).count();
    assert_eq!(under, 0, "the wall under it cut away");
    assert!(game.lines[line as usize].as_ref().unwrap().towers.contains(&t), "the wall knows its tower");
    game.nav.rebuild(&game.world);
    assert!(!passage(&game, 60.0, 450.0), "still no way through");
    let (lo, hi) = game.stretch(line, 20.0).unwrap();
    assert!(lo < 1.0 && hi > 380.0, "the walkway runs on through the tower: {lo}..{hi}");
}

/// Beside a tower on a wall the walkway holds: a company posted there goes
/// up by the stair once, and every one of it stays up at their place. (At
/// the tower's side a box of logs lies on the walkway, and the edge it is
/// drawn with is neither wall nor inside the tower: a soldier whose place
/// lay on it or beyond it fell off at that step, walked back to the stair
/// and went up again, for ever - three bowmen of sixty in the owner's town,
/// 2026-11-29.)
#[test]
fn beside_a_tower_soldiers_stay_up_on_the_wall() {
    let (mut game, line, c) = walled_company(81);
    let p = game.fit_tower(pose(Kind::Tower, 250.0, 312.0, 1.0, 0.0));
    let t = game.place_built(p).unwrap();
    assert!(game.lines[line as usize].as_ref().unwrap().towers.contains(&t), "the tower on the wall");
    // (Posted with its middle file on the box of logs, 12.5 px from the
    // tower's middle: one file inside the tower, one on the box, one beyond.)
    game.apply(Command::Move(c, (p.x + 12.5, 292.0))).unwrap();
    let mut went_up: std::collections::HashMap<u32, u32> = Default::default();
    let mut was: std::collections::HashMap<u32, bool> = Default::default();
    for _ in 0..3000 {
        game.tick();
        for s in &game.soldiers {
            let up = s.up.is_some();
            if up && !was.insert(s.id, up).unwrap_or(false) {
                *went_up.entry(s.id).or_default() += 1;
            }
            was.insert(s.id, up);
        }
    }
    let places: Vec<(f32, f32)> = game.soldiers.iter().filter_map(|s| s.up.map(|u| (u.s, u.d))).collect();
    assert!(places.iter().any(|&(s, d)| (s - (p.x + 12.5 - 150.0)).abs() < 1.5 && d.abs() < 4.0), "a place on the box of logs at the tower's side: {places:?}");
    assert!(game.soldiers.iter().all(|s| s.up.is_some_and(|u| !u.moving)), "everyone up at their place: {:?}", game.soldiers.iter().map(|s| s.up).collect::<Vec<_>>());
    assert!(went_up.values().all(|&n| n == 1) && went_up.len() == game.soldiers.len(), "each went up the stair once: {went_up:?}");
}

/// Bowmen up on a wall out of arrows in a fight (the owner, 2026-12-02:
/// "1.5 bow ranges, closest win ... and enemy is not in the way"): with one
/// of the dead at the door of an arrow supply close behind the wall, they
/// hold their places - and do not go to their garrison, out of ARROW_RUN,
/// either; with the dead out beyond the wall instead, they come down, fill
/// their quivers there and go back up.
#[test]
fn wall_bowmen_run_for_arrows_close_by_with_the_way_clear() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::{Duty, Order};
    let (mut game, _, c) = walled_company(81);
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    game.apply(Command::Move(c, (300.0, 292.0))).unwrap();
    run(&mut game, 2500);
    assert!(game.soldiers.iter().all(|s| s.up.is_some_and(|u| !u.moving)), "all up on the wall");
    let supply = game.place_built(pose(Kind::ArrowSupply, 300.0, 380.0, 0.0, -1.0)).unwrap();
    game.put(supply, Cargo::Arrows, 30);
    let door = game.buildings[supply as usize].as_ref().unwrap().door_px();
    let garrison = game.soldiers.iter().find(|s| s.arm == Arm::Bow).unwrap().garrison;
    assert!(game.buildings[garrison as usize].as_ref().unwrap().goods[Cargo::Arrows as usize] > 0, "arrows in the garrison too");
    for s in game.soldiers.iter_mut().filter(|s| s.arm == Arm::Bow) {
        assert!((s.x - door.0).hypot(s.y - door.1) < ARROW_RUN, "the arrow supply within reach of bowman {}", s.id);
        (s.arrows, s.iron_arrows) = (0, 0);
    }
    // (One of the dead held where it is put, never striking.)
    let hold = |game: &mut Game, at: (f32, f32), ticks: u32| {
        for _ in 0..ticks {
            let d = &mut game.skeletons[0];
            (d.x, d.y, d.wait, d.hp) = (at.0, at.1, u16::MAX, 200);
            game.tick();
        }
    };
    game.skeletons.push(Skeleton::new(0, door.0, door.1, DeadKind::Skeleton));
    hold(&mut game, door, 300);
    let bows = |game: &Game| game.soldiers.iter().filter(|s| s.arm == Arm::Bow).map(|s| (s.duty, s.up.is_some(), s.arrows)).collect::<Vec<_>>();
    assert!(bows(&game).iter().all(|&(duty, up, n)| duty == Duty::Line && up && n == 0), "the way blocked: all hold their places, empty: {:?}", bows(&game));
    // (Where each fills their quiver.)
    let mut filled: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    for _ in 0..2500 {
        hold(&mut game, (300.0, 150.0), 1);
        for s in game.soldiers.iter().filter(|s| s.arm == Arm::Bow && s.arrows > 0) {
            filled.entry(s.id).or_insert((s.x, s.y));
        }
    }
    assert!(bows(&game).iter().all(|&(duty, up, n)| duty == Duty::Line && up && n > 0), "the way clear: all refilled and back up: {:?}", bows(&game));
    assert!(filled.len() == 5 && filled.values().all(|at| (at.0 - door.0).hypot(at.1 - door.1) < 6.0), "all filled at the arrow supply's door {door:?}: {filled:?}");
}

/// A tower - and a ballista, which stands on a tower's structure (the
/// owner, 2026-11-22) - goes onto a wall still to be built as onto one that
/// stands ("SOMETHING IS IN THE WAY" until then): the trench under it cut
/// away, the wall knowing it; never onto a moat being dug.
#[test]
fn a_tower_and_a_ballista_go_onto_a_wall_not_yet_built() {
    assert!(Kind::Ballista.radius() <= Kind::Tower.radius(), "a ballista's octagon no broader than a tower: {} and {}", Kind::Ballista.radius(), Kind::Tower.radius());
    for (kind, x) in [(Kind::Tower, 150.0), (Kind::Ballista, 350.0)] {
        let mut game = bare_game(101);
        game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
        game.apply(Command::PlaceLine(Kind::StoneWall, (60.0, 200.0), None, (452.0, 200.0), false)).unwrap();
        game.apply(Command::PlaceLine(Kind::Moat, (60.0, 300.0), None, (452.0, 300.0), false)).unwrap();
        assert!(game.buildings.iter().flatten().all(|b| b.built || b.kind().laid()), "only the wall and the moat to build");
        let p = game.fit_tower(pose(kind, x, 208.0, 1.0, 0.0));
        assert!((p.y - 200.5).abs() < 1.0 && p.dy > 0.9, "{}: onto the wall, facing in: {:?}", kind.name(), (p.x, p.y, p.dx, p.dy));
        game.apply(Command::Place(p)).unwrap_or_else(|why| panic!("{} on a wall not yet built: {why}", kind.name()));
        let t = game.building_at(p.x, p.y).expect("it stands there");
        let b = game.buildings[t as usize].as_ref().unwrap();
        assert_eq!(b.kind(), kind);
        let line = game.lines.iter().position(|l| l.as_ref().is_some_and(|l| l.kind == Kind::StoneWall)).unwrap();
        let l = game.lines[line].as_ref().unwrap();
        let under = l.sections.iter().flat_map(|&i| game.buildings[i as usize].as_ref().unwrap().line.as_ref().unwrap().px.iter()).filter(|&&(x, y, ..)| b.pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0)).count();
        assert_eq!(under, 0, "the wall's trench under it cut away");
        assert!(l.towers.contains(&t), "the wall knows it");
        assert!(game.check_place(&pose(kind, x, 300.0, 1.0, 0.0)).is_err(), "not onto a moat being dug");
    }
}

/// Stock you can see: a mill's bay shows its grain sacks and flour sacks as
/// it holds them (no more than the bay has room for), a warehouse's crates
/// as full as it is; and every pile lies on the building or just before
/// it, in every layout, mirrored or not, at every turn.
#[test]
fn piles_show_the_stock() {
    let mut game = bare_game(110);
    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
    let m = game.place_built(pose(Kind::Mill, 300.5, 300.5, 0.0, 1.0)).unwrap();
    let b = game.buildings[m as usize].as_mut().unwrap();
    (b.input, b.stored) = (3, 5);
    let piles = b.pose.piles();
    assert_eq!((b.pile_cells(&piles[0]), b.pile_cells(&piles[1])), (3, 5), "three grain sacks, five of flour");
    b.input = 50;
    assert_eq!(b.pile_cells(&piles[0]), 8, "no more than the bay has room for");
    let w = game.place_built(pose(Kind::Warehouse, 300.5, 420.5, 0.0, 1.0)).unwrap();
    let b = game.buildings[w as usize].as_mut().unwrap();
    b.goods[Cargo::Grain as usize] = BARN_HOLDS / 2;
    let p = b.pose.piles()[0];
    assert_eq!(b.pile_cells(&p), (p.cols as usize * p.rows as usize) / 2, "a half-full warehouse, half its crates");
    for kind in [Kind::Mill, Kind::Bakery, Kind::Brewery, Kind::Smithy, Kind::Weaponsmith, Kind::Smelter, Kind::Tannery, Kind::Warehouse, Kind::Dock, Kind::Logistics, Kind::Market] {
        for span in 0..kind.layouts() {
            for mirror in [false, true] {
                for (dx, dy) in [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)] {
                    let p = Pose { mirror, span: span + kind.layouts(), ..pose(kind, 300.5, 300.5, dx, dy) };
                    for pile in p.piles() {
                        for k in 0..pile.cols as usize * pile.rows as usize {
                            let (u, v) = (pile.at.0 + (k % pile.cols as usize) as f32, pile.at.1 + (k / pile.cols as usize) as f32);
                            let (x, y) = p.yard_point((u, v));
                            assert!(p.contains(x, y, 4.0), "{} {span}: pile cell {u},{v} off the building (mirror {mirror}, {dx},{dy})", kind.name());
                        }
                    }
                }
            }
        }
    }
}

/// The breeders walk their round of the horse farm: out before the door,
/// round the stable and in by the gate in the pen's fence to a bale and a
/// horse, and back out to the trough - never over the fence, never jumping.
#[test]
fn breeders_go_round_by_the_pen_gate() {
    let mut game = bare_game(111);
    game.place_built(pose(Kind::TownHall, 256.0, 440.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Stable, 256.5, 300.5, 0.0, 1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 2_000);
    game.horse_carts = 6;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    run(&mut game, 200);
    let (door, pose) = game.buildings[farm as usize].as_ref().map(|b| (b.door_px(), b.pose)).unwrap();
    if let Some(b) = game.buildings[farm as usize].as_mut() {
        (b.workers, b.yard_clear, b.horsed) = (2, true, true);
    }
    let mut hands = Vec::new();
    for n in game.npcs.iter_mut().filter(|n| n.adult(1) && !n.guest).take(2) {
        (n.job, n.at, n.state, n.x, n.y, n.tx, n.ty, n.work) = (farm, farm, State::Work, door.0, door.1, door.0, door.1, 0);
        n.path.clear();
        hands.push(n.id);
    }
    let pen = pose.pen_box().unwrap();
    let (mut in_pen, mut out_front) = (false, false);
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    for _ in 0..STABLE_ROUND * 2 {
        game.tick();
        for n in game.npcs.iter().filter(|n| hands.contains(&n.id) && n.state == State::Work) {
            if let Some(&(x, y)) = last.get(&n.id) {
                assert!((n.x - x).hypot(n.y - y) <= 1.0, "a breeder jumped");
            }
            last.insert(n.id, (n.x, n.y));
            let c = game.world.cover[game.world.idx(n.x as usize, n.y as usize)];
            assert!(c != C_FENCE, "a breeder over the fence at {:.0},{:.0}", n.x, n.y);
            let (u, v) = pose.local(n.x, n.y);
            in_pen |= pen.holds(u, v, -3.0);
            out_front |= in_pen && (n.x - door.0).hypot(n.y - door.1) < 8.0;
        }
    }
    assert!(in_pen, "into the pen");
    assert!(out_front, "and back out to the front");
}

/// A dock may have a smokehouse on the bank beside its hut - on dry ground
/// only: where it would stand in the water, that layout is refused and the
/// plain dock chosen. Its smoke rises from the smokehouse.
#[test]
fn a_dock_smokehouse_stands_on_the_bank() {
    let shore = |seed: u64, water_beside: bool| {
        let mut w = World::blank(512);
        for y in 0..512usize {
            for x in 0..512usize {
                if y < 380 || (water_beside && x < 246 && y < 420) {
                    w.ground[y * 512 + x] = G_WATER;
                }
            }
        }
        let mut game = Game::with_world(w, seed);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 256.0, 470.0, 0.0, 1.0)).unwrap();
        game
    };
    let smoky = Pose { span: 1 + Kind::Dock.layouts(), ..pose(Kind::Dock, 256.5, 397.5, 0.0, 1.0) };
    let mut game = shore(112, false);
    let d = game.place_built(smoky).unwrap();
    let p = game.buildings[d as usize].as_ref().unwrap().pose;
    assert_eq!(p.layout(), 1, "the dock with its smokehouse");
    let (sx, sy) = p.chimney_point().expect("a smokehouse's smoke");
    assert!(!is_water(game.world.ground[game.world.idx(sx as usize, sy as usize)]), "on dry ground");
    let game = shore(113, true);
    assert!(game.check_place(&smoky).is_err(), "no smokehouse in the water");
    let plain = game.fit_layout(pose(Kind::Dock, 256.5, 397.5, 0.0, 1.0));
    assert!(plain.layout() == 0 && game.check_place(&plain).is_ok(), "the plain dock there");
}

/// The town plan: woodcutters all work while the town is short of wood, all
/// but one are let go above one and a half times the target, and the last
/// once there is twice the target; those let go are free hands. A card
/// counts only those at work just now: none at night.
#[test]
fn woodcutters_ease_off_around_the_wood_target() {
    use ashenfort::sim::plan::Aim;
    let mut game = bare_game(21);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 330.0), (240.0, 345.0), (280.0, 345.0), (320.0, 330.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    // (One forester of four.)
    let cutters = [game.place_built(pose(Kind::Woodcutter, 200.0, 170.0, 0.0, 1.0)).unwrap()];
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 0);
    let staff = |g: &Game| cutters.iter().map(|&c| g.buildings[c as usize].as_ref().unwrap().workers as u32).sum::<u32>();
    let jobless = |g: &Game| g.npcs.iter().filter(|n| n.adult(g.clock.day()) && !n.guest && n.job == NONE).count();
    run(&mut game, DAY_TICKS);
    assert_eq!(staff(&game), 4, "short of wood, every place is filled");

    // At night they are all at home: the card counts nobody at work.
    let (_, _, bed) = game.clock.schedule();
    while game.clock.day_frac() < bed + 0.02 {
        game.tick();
    }
    assert_eq!(staff(&game), 4, "still their jobs at night");
    assert!(cutters.iter().all(|&c| game.at_work(c) == 0), "nobody at work at night");

    let target = game.target(Aim::Good(Cargo::Wood));
    let free = jobless(&game);
    game.set_stock(Cargo::Wood, target * 16 / 10);
    run(&mut game, 200);
    assert_eq!(staff(&game), 1, "over one and a half times the target, one woodcutter stays on");
    assert_eq!(jobless(&game), free + 3, "the three let go are free hands");
    game.set_stock(Cargo::Wood, target * 21 / 10);
    run(&mut game, 200);
    assert_eq!(staff(&game), 0, "twice the target: the last is let go too");
    game.set_stock(Cargo::Wood, target / 2);
    run(&mut game, DAY_TICKS);
    assert_eq!(staff(&game), 4, "short again: every place filled again");
}

/// The player's minimum target of a good (the statistics, the owner,
/// 2026-12-01): with twice the plan's wood and food to spare the foresters
/// and the foragers are let go; a minimum target of wood over what the
/// town holds, and of wild food, fills their places again.
#[test]
fn a_min_target_puts_the_makers_back_to_work() {
    use ashenfort::sim::plan::Aim;
    let mut game = bare_game(21);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 330.0), (240.0, 345.0), (280.0, 345.0), (320.0, 330.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    let cutter = game.place_built(pose(Kind::Woodcutter, 200.0, 170.0, 0.0, 1.0)).unwrap();
    let forager = game.place_built(pose(Kind::Forager, 320.0, 170.0, 0.0, 1.0)).unwrap();
    game.add_settlers(12);
    // (Bread to eat: no wild food, and the town not short of food.)
    game.set_stock(Cargo::Bread, 4_000);
    game.set_stock(Cargo::Food, 0);
    run(&mut game, DAY_TICKS);
    let target = game.target(Aim::Good(Cargo::Wood));
    game.set_stock(Cargo::Wood, target * 21 / 10);
    let staff = |g: &Game, i: u16| g.buildings[i as usize].as_ref().unwrap().workers;
    run(&mut game, 200);
    assert_eq!((staff(&game, cutter), staff(&game, forager)), (0, 0), "plenty of both: nobody at either");
    game.apply(Command::MinTarget(Cargo::Wood, target * 3)).unwrap();
    game.apply(Command::MinTarget(Cargo::Food, 1_000)).unwrap();
    run(&mut game, DAY_TICKS);
    assert_eq!(staff(&game, cutter), Kind::Woodcutter.jobs(), "under the wood's minimum target: every forester's place filled");
    assert_eq!(staff(&game, forager), Kind::Forager.jobs(), "and every forager's");
}

/// The town plan's shares: moving one moves the others, the whole always
/// 100; and short of hands, the places wanted are filled by the shares.
#[test]
fn plan_shares_move_together_and_share_out_the_hands() {
    use ashenfort::sim::plan::{reshare, share_out, EVEN, PRESETS};
    for (_, preset) in PRESETS {
        assert_eq!(preset.iter().map(|&s| s as u32).sum::<u32>(), 100, "a preset adds up to 100");
    }
    let war = reshare(EVEN, 4, 60);
    assert_eq!(war, [10, 10, 10, 10, 60], "the others share what is left alike");
    let more = reshare([30, 25, 20, 15, 10], 0, 50);
    assert_eq!(more.iter().map(|&s| s as u32).sum::<u32>(), 100, "always 100: {more:?}");
    assert!(more[1] > more[2] && more[2] > more[3] && more[3] > more[4], "in proportion to what they had: {more:?}");
    // Enough hands: each gets what it wants; too few: by the shares.
    assert_eq!(share_out([2, 4, 0, 0, 0], EVEN, 10), [2, 4, 0, 0, 0]);
    assert_eq!(share_out([2, 4, 0, 0, 0], EVEN, 4), [2, 2, 0, 0, 0]);
    assert_eq!(share_out([2, 4, 0, 0, 0], reshare(EVEN, 1, 60), 4), [0, 4, 0, 0, 0]);
}

/// Short of hands, raising wood's share of the plan moves workers from the
/// forager to the woodcutters: in the forecast at once, then in the town.
#[test]
fn raising_a_share_moves_workers_to_it() {
    use ashenfort::sim::plan::{reshare, Group};
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 330.0), (256.0, 345.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    let cutters = [game.place_built(pose(Kind::Woodcutter, 200.0, 170.0, 0.0, 1.0)).unwrap(), game.place_built(pose(Kind::Woodcutter, 320.0, 170.0, 0.0, 1.0)).unwrap()];
    let forager = game.place_built(pose(Kind::Hunter, 330.0, 280.0, -1.0, 0.0)).unwrap();
    game.add_settlers(6 + AS_BEFORE);
    // (Nobody new comes: a group walking in at the end took a cutter back
    // to build for them - since 2026-12-02, when the travellers no longer
    // came and put it off.)
    game.settlers_due = -1_000.0;
    let staff = |g: &Game, list: &[u16]| list.iter().map(|&b| g.buildings[b as usize].as_ref().unwrap().workers as u32).sum::<u32>();
    let short = |g: &mut Game| {
        g.set_stock(Cargo::Wood, 0);
        g.set_stock(Cargo::Bread, 40);
    };
    short(&mut game);
    run(&mut game, DAY_TICKS / 2);
    short(&mut game);
    let even = game.forecast();
    let (wood, food) = (Group::Wood as usize, Group::Food as usize);
    assert!(even[wood].wanted + even[food].wanted > game.free_hands(), "fewer hands than places wanted: {even:?}, {} hands", game.free_hands());
    let (cutting, foraging) = (staff(&game, &cutters), staff(&game, &[forager]));

    game.apply(Command::Plan(reshare(game.plan, wood, 60))).unwrap();
    let raised = game.forecast();
    assert!(raised[wood].got > even[wood].got, "the forecast gives wood more hands at once: {} -> {}", even[wood].got, raised[wood].got);
    assert!(raised[food].got < even[food].got, "and food fewer: {} -> {}", even[food].got, raised[food].got);
    for _ in 0..4 {
        short(&mut game);
        run(&mut game, DAY_TICKS / 8);
    }
    assert!(staff(&game, &cutters) > cutting, "more woodcutters: {cutting} -> {}", staff(&game, &cutters));
    assert!(staff(&game, &[forager]) < foraging, "fewer foragers: {foraging} -> {}", staff(&game, &[forager]));
}

/// At war, the arms the garrisons still want raise the town plan's aims for
/// what they are made of: wood, iron, coal - and the ore to smelt the iron.
#[test]
fn a_war_focus_raises_the_aims_for_what_arms_take() {
    use ashenfort::sim::plan::{Aim, PRESETS};
    let mut game = bare_game(41);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Warehouse, 256.0, 180.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Garrison, 340.0, 256.0, -1.0, 0.0)).unwrap();
    // (And bowmen, whose bows and arrows are the wood: swords take none.)
    game.place_built(pose(Kind::Garrison, 170.0, 256.0, 1.0, 0.0)).unwrap();
    let aims = |g: &Game| [Cargo::Wood, Cargo::Iron, Cargo::Coal, Cargo::IronOre].map(|c| g.target(Aim::Good(c)));
    run(&mut game, 100);
    let even = aims(&game);
    game.apply(Command::Plan(PRESETS[2].1)).unwrap();
    run(&mut game, 100);
    let war = aims(&game);
    for (k, good) in ["wood", "iron", "coal", "iron ore"].iter().enumerate() {
        assert!(war[k] > even[k], "at war the aim for {good} rises: {} -> {}", even[k], war[k]);
    }
    // Shields take iron too: with enough of them in store, less is wanted.
    game.set_stock(Cargo::Shields, 100);
    run(&mut game, 100);
    assert!(aims(&game)[1] < war[1], "the shields' iron: {} -> {}", war[1], aims(&game)[1]);
}

/// A smithy is built of bricks (the owner, 2026-11-25): none can be placed
/// before a brick kiln stands; its site, with wood to spare and no bricks in
/// store, waits for them, the kiln fires them for it - with no roof wanting
/// any - the haulers carry them over, and it is built with its 10.
#[test]
fn a_smithy_is_built_of_bricks_fired_for_it() {
    let mut game = bare_game(57);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(190.0, 330.0), (225.0, 345.0), (290.0, 345.0), (325.0, 330.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    game.place_built(pose(Kind::Logistics, 400.0, 330.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 470.0, 120.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Smelter, 60.0, 120.0, 1.0, 0.0)).unwrap();
    let smithy = pose(Kind::Smithy, 150.0, 190.0, 0.0, 1.0);
    assert!(game.place(smithy).is_err(), "no smithy before a brick kiln");
    let kiln = game.place_built(pose(Kind::TileKiln, 360.0, 180.0, -1.0, 0.0)).unwrap();
    // (A yard for the kiln's coal, as a town keeps it: in the hall it took
    // the bricks' room, and they lay at the kiln. Since 2026-12-02.)
    game.place_built(pose(Kind::StorageYard, 256.0, 170.0, 0.0, 1.0)).unwrap();
    let site = game.place(smithy).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 500);
    // (Coal to fire with: since 2026-12-02, not wood.)
    game.set_stock(Cargo::Coal, 100);
    // (And its stone, since 2026-12-01: SMITH_STONE.)
    game.set_stock(Cargo::Stone, 100);
    game.set_stock(Cargo::Clay, 60);
    game.set_stock(Cargo::RoofTiles, 0);
    for _ in 0..3 * DAY_TICKS / 100 {
        run(&mut game, 100);
        if game.buildings[site as usize].as_ref().is_some_and(|b| b.built) {
            break;
        }
    }
    // (Today's firing too, as its card counts it: since 2026-12-01 the
    // smithy can be built on the first day, before any day's figure is kept.)
    let k = game.buildings[kiln as usize].as_ref().unwrap();
    let made: u32 = k.made_days.iter().sum::<u32>() + k.made[0].saturating_sub(k.made_at_dawn);
    assert!(made >= SMITH_BRICKS, "the kiln fired the smithy's bricks: {made}");
    let b = game.buildings[site as usize].as_ref().unwrap();
    assert!(b.built, "the smithy built of them: {} of {} work", b.progress, Kind::Smithy.build_work());
}

/// A weaponsmith with every place filled that stays short of the arms the
/// garrison wants: the villagers found a second, while there are free hands.
#[test]
fn villagers_found_another_workshop_the_plan_is_short_of() {
    use ashenfort::sim::plan::PRESETS;
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.plan_by_hall();
    for (x, y) in [(190.0, 320.0), (225.0, 340.0), (260.0, 350.0), (295.0, 340.0), (330.0, 320.0), (160.0, 290.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    game.place_built(pose(Kind::Garrison, 360.0, 230.0, -1.0, 0.0)).unwrap();
    // (Two garrisons, so the arms stay short: with yards twice the size since
    // 2026-11-21 wood comes fast, and one smith alone made one garrison's
    // shields before a second was founded.)
    game.place_built(pose(Kind::Garrison, 360.0, 330.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Weaponsmith, 200.0, 190.0, 0.0, 1.0)).unwrap();
    // A forester, as a played town has, a woodwright and a brick kiln: the
    // weaponsmith's lock (`Kind::requires`, since 2026-11-26), and bricks.
    game.place_built(pose(Kind::Woodcutter, 60.0, 120.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Woodwright, 470.0, 120.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::TileKiln, 470.0, 470.0, -1.0, 0.0)).unwrap();
    // (And a smelter, built: the weaponsmith's lock since 2026-11-29.)
    game.place_built(pose(Kind::Smelter, 60.0, 440.0, 1.0, 0.0)).unwrap();
    game.set_stock(Cargo::RoofTiles, 200);
    // (More than PEOPLE_PER_WEAPONSMITH of them, or one weaponsmith is all
    // the villagers found; and iron and coal to spare, so that the swords
    // and mail count as short: `Game::plan_short`.)
    game.add_settlers(100);
    game.set_stock(Cargo::Bread, 6_000);
    game.set_stock(Cargo::Wood, 3_000);
    game.set_stock(Cargo::Stone, 500);
    game.set_stock(Cargo::Iron, 300);
    game.set_stock(Cargo::Coal, 200);
    // (And leather, for mail since 2026-12-02.)
    game.set_stock(Cargo::Leather, 200);
    game.apply(Command::Plan(PRESETS[2].1)).unwrap();
    game.autonomy = true;
    let smiths = |g: &Game| g.buildings.iter().flatten().filter(|b| b.kind() == Kind::Weaponsmith).count();
    for _ in 0..4 * DAY_TICKS / 100 {
        run(&mut game, 100);
        if smiths(&game) > 1 {
            return;
        }
    }
    panic!("no second weaponsmith founded in four days");
}

/// A giant does not climb a wall: it clubs a section down and walks through
/// the gap. No one works on the broken section while the dead are near it;
/// once they are gone the builders raise it again.
#[test]
fn a_giant_breaks_through_a_wall_raised_again_once_it_is_gone() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    // A wall across the way in, its ends carried into rock on either side:
    // there is no going round it.
    let mut world = World::blank(512);
    for y in 180..320usize {
        for x in (0..80usize).chain(432..512) {
            world.ground[y * 512 + x] = G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 91);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 300);
    // (Stone to raise the broken section again.)
    game.set_stock(Cargo::Stone, 100);
    let plan = game.plan_line(Kind::StoneWall, (90.0, 250.0), None, (422.0, 250.0), false);
    let line = game.place_line(plan, true).unwrap();
    // On until the dead's way in has been worked out with the wall there.
    run(&mut game, FAR_REFRESH_TICKS as u32 + FAR_INSTALL_DELAY as u32 + 20);
    assert!(game.dead_far.is_some(), "the dead's way in is known");
    game.skeletons.push(Skeleton { id: 0, x: 256.0, y: 150.0, hp: GIANT_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (256.0, 250.0), striking: false, kind: DeadKind::Giant, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    let sections = game.lines[line as usize].as_ref().unwrap().sections.clone();
    let mut broke = None;
    let mut through = false;
    let (mut was, mut at_gap) = (0, 0);
    for _ in 0..6000 {
        // (Where it stood as the tick began: the builders work before it
        // steps.)
        let from = (game.skeletons[0].x, game.skeletons[0].y);
        game.tick();
        let g = &game.skeletons[0];
        assert!(!is_wall(game.world.cover[game.world.idx(g.x as usize, g.y as usize)]), "a giant never stands on the wall: at ({:.0},{:.0})", g.x, g.y);
        broke = broke.or_else(|| sections.iter().copied().find(|&b| game.buildings[b as usize].as_ref().is_some_and(|b| b.broken)));
        if let Some(b) = broke {
            let b = game.buildings[b as usize].as_ref().unwrap();
            let mid = b.line.as_ref().map(|p| p.px[p.px.len() / 2]).unwrap();
            // (A breach is mended with the dead near, since 2026-11-26 - but
            // not with one at its very gap: a builder sees it at their next
            // look round, every 20 ticks, and works no more.)
            at_gap = if (from.0 - mid.0 as f32).hypot(from.1 - mid.1 as f32) < BREACH_SAFE { at_gap + 1 } else { 0 };
            if at_gap > 20 {
                assert!(b.progress <= was, "no one works on a broken section with a giant at it: {} after {was}", b.progress);
            }
            was = b.progress;
        }
        if g.y > 262.0 {
            through = true;
            break;
        }
    }
    assert!(broke.is_some() && game.smashed >= 1, "a section should be clubbed down");
    assert!(through, "and the giant walk through the gap: at {:?}", (game.skeletons[0].x, game.skeletons[0].y));
    game.skeletons.clear();
    run(&mut game, 2 * DAY_TICKS);
    let b = game.buildings[broke.unwrap() as usize].as_ref().unwrap();
    assert!(b.built && !b.broken, "the builders raise it again once the dead are gone ({} of {})", b.progress, b.kind().build_work());
}

/// No giant comes in the first year (its two raids since 2026-11-26, a raid
/// every 6 days: the chance from the fourth raid never comes up); from the
/// second year each raid brings what the field is short of the year's
/// giants (`giants_wanted`), none while it holds them.
#[test]
fn giants_come_by_the_field_from_the_second_year() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let y = |game: &Game, w: u32| game.years_in(game.raid_day(w - 1));
    for wave in (1..40).take_while(|&w| y(&game, w) < 1.0) {
        assert_eq!(game.giants_in(wave), 0, "none in Y1's raid {wave}");
    }
    let w = (1..200).find(|&w| y(&game, w) >= 2.5).unwrap();
    let want = game.giants_wanted(game.raid_day(w - 1));
    assert!(want >= 3, "a few giants wanted by mid Y3: {want}");
    assert_eq!(game.giants_in(w), want, "onto an empty field, all of them");
    for k in 0..want {
        let mut g = ashenfort::sim::dead::Skeleton::new(k, 10.0, 10.0, ashenfort::sim::dead::DeadKind::Giant);
        g.hp = 1;
        game.skeletons.push(g);
    }
    assert_eq!(game.giants_in(w), 0, "none while the field holds them");
}

/// Every weapon hurts a giant: swordsmen and bowmen called out against one
/// bring it down.
#[test]
fn swords_and_arrows_bring_a_giant_down() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = bare_game(17);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let barracks = game.place_built(pose(Kind::Garrison, 180.0, 400.0, 0.0, -1.0)).unwrap();
    let archery = game.place_built(pose(Kind::Garrison, 340.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for (g, c, n) in [(barracks, Cargo::Swords, 10), (barracks, Cargo::Shields, 10), (archery, Cargo::Bows, 10), (archery, Cargo::Arrows, 40)] {
        game.put(g, c, n);
    }
    game.apply(Command::Hire(barracks, 8, Arm::Sword)).unwrap();
    game.apply(Command::Hire(archery, 6, Arm::Bow)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    game.skeletons.push(Skeleton { id: 0, x: 420.0, y: 300.0, hp: GIANT_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (420.0, 300.0), striking: false, kind: DeadKind::Giant, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    run(&mut game, DAY_TICKS / 2);
    assert!(game.skeletons.is_empty() && game.slain == 1, "the giant should be brought down: {:?}", game.skeletons.first().map(|g| g.hp));
}

/// The nearer worker takes over: woodcutters living by each other's hut,
/// across the village, swap huts at midnight - each walk shorter, and the
/// whole walked less.
#[test]
fn workers_living_by_each_others_work_swap() {
    let mut game = bare_game(51);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let (west, east) = (game.place_built(pose(Kind::House, 110.0, 330.0, 0.0, -1.0)).unwrap(), game.place_built(pose(Kind::House, 400.0, 330.0, 0.0, -1.0)).unwrap());
    let cutters = [game.place_built(pose(Kind::Woodcutter, 110.0, 400.0, 0.0, -1.0)).unwrap(), game.place_built(pose(Kind::Woodcutter, 400.0, 400.0, 0.0, -1.0)).unwrap()];
    game.add_settlers(6);
    game.set_stock(Cargo::Bread, 1_000);
    // (The town's start of wood as it was: with more, one woodcutter is enough.)
    game.set_stock(Cargo::Wood, 200);
    only_the_housed(&mut game);
    run(&mut game, DAY_TICKS / 3);
    // Each house's woodcutters sent to the hut by the other house.
    let mut crossed = 0;
    for n in game.npcs.iter_mut().filter(|n| cutters.contains(&n.job)) {
        n.job = if n.home == west { cutters[1] } else if n.home == east { cutters[0] } else { n.job };
        crossed += 1;
    }
    for &c in &cutters {
        let staff = game.npcs.iter().filter(|n| n.job == c).count() as u8;
        game.buildings[c as usize].as_mut().unwrap().workers = staff;
    }
    assert!(crossed >= 2, "woodcutters to cross: {crossed}");
    let homes: Vec<u16> = game.npcs.iter().filter(|n| cutters.contains(&n.job)).map(|n| n.home).collect();
    assert!(homes.contains(&west) && homes.contains(&east), "woodcutters from both houses: {homes:?}");
    let at = |g: &Game, b: u16| g.buildings[b as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap();
    let walked = |g: &Game| g.npcs.iter().filter(|n| cutters.contains(&n.job)).map(|n| {
        let (h, j) = (at(g, n.home), at(g, n.job));
        (h.0 - j.0).hypot(h.1 - j.1)
    }).sum::<f32>();
    let before = walked(&game);
    let today = game.clock.day();
    while game.clock.day() == today {
        game.set_stock(Cargo::Wood, 0);
        game.tick();
    }
    run(&mut game, 10);
    // (A swap takes two: one left over, with nobody to swap with, stays.)
    let home_hut = game.npcs.iter().filter(|n| cutters.contains(&n.job) && n.job == if n.home == west { cutters[0] } else { cutters[1] }).count();
    assert!(home_hut >= 2, "two of them swapped to the hut by home: {home_hut}");
    assert!(walked(&game) < before, "the whole walked less: {before} -> {}", walked(&game));
}

/// A ballista staffed with its own crew of two, bolts in its store: the
/// first harm to a giant walking in is a bolt's, struck beyond a tower
/// bow's reach, and the giant is brought down. With no bolts it never
/// shoots. The town guards never take it up.
#[test]
fn a_staffed_ballista_brings_down_a_giant_from_afar() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    for bolts in [BALLISTA_BOLTS, 0] {
        let mut game = bare_game(61);
        game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
        for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
            game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
        }
        let b = game.place_built(pose(Kind::Ballista, 256.0, 260.0, 0.0, 1.0)).unwrap();
        game.add_settlers(20);
        game.set_stock(Cargo::Food, 1_000);
        game.buildings[b as usize].as_mut().unwrap().goods[Cargo::Bolts as usize] = bolts;
        game.bolts = bolts;
        game.apply(Command::Hire(b, 2, Arm::Bow)).unwrap();
        let guards_off = |game: &Game| game.npcs.iter().all(|n| game.on_tower(n) != Some(b));
        let crewed = (0..DAY_TICKS).any(|_| {
            game.tick();
            assert!(guards_off(&game), "no guard takes up a ballista");
            game.soldiers.iter().filter(|s| game.ballista_at(s.x, s.y) == Some(b)).count() == BALLISTA_CREW
        });
        assert!(crewed, "its crew of two should come to it");
        // (Walking in: its step toward the hall, which the bolt leads it by.
        // Standing, the first bolt went where it stood and missed - and at
        // the dead's pace of 0.5, since 2026-12-02, one more is all it has
        // time for before a tower bow's reach.)
        let (x, y) = (256.0 + (BALLISTA_RANGE - 4.0) * 0.7, 260.0 + (BALLISTA_RANGE - 4.0) * 0.7);
        let to = ((256.0 - x) / (256.0 - x).hypot(120.0 - y), (120.0 - y) / (256.0 - x).hypot(120.0 - y));
        game.skeletons.push(Skeleton { id: 0, x, y, hp: GIANT_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (256.0, 120.0), striking: false, kind: DeadKind::Giant, step: (to.0 * GIANT_SPEED, to.1 * GIANT_SPEED), climb: 0, lured: None, low: 0, hurt: 0 });
        let mut first_hit = None;
        for _ in 0..DAY_TICKS / 3 {
            game.tick();
            assert!(guards_off(&game), "no guard takes up a ballista");
            let Some(g) = game.skeletons.first() else { break };
            if g.hp < GIANT_HP && first_hit.is_none() {
                first_hit = Some(((g.x - 256.0).hypot(g.y - 260.0), GIANT_HP - g.hp));
            }
        }
        if bolts == 0 {
            assert!(first_hit.is_none_or(|(d, _)| d < BOW_RANGE * TOWER_REACH), "with no bolts it never shoots: {first_hit:?}");
            continue;
        }
        let (d, harm) = first_hit.expect("the giant should be hit");
        assert!(d > BOW_RANGE * TOWER_REACH && harm == BOLT_HIT, "first struck by a bolt, from afar: {harm} at {d:.0} px");
        assert!(game.skeletons.is_empty() && game.slain == 1, "and brought down");
        assert!(game.bolts < bolts, "with bolts from its store");
    }
}

/// A company posted by a ballista with no crew of its own works it - two of
/// its men, swordsmen when it has no bowmen - and looses its bolts at a
/// giant coming in.
#[test]
fn a_company_posted_by_a_ballista_works_it() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = bare_game(63);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
    }
    let b = game.place_built(pose(Kind::Ballista, 256.0, 260.0, 0.0, 1.0)).unwrap();
    let barracks = game.place_built(pose(Kind::Garrison, 120.0, 300.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(barracks, c, 10);
    }
    game.buildings[b as usize].as_mut().unwrap().goods[Cargo::Bolts as usize] = BALLISTA_BOLTS;
    game.bolts = BALLISTA_BOLTS;
    game.apply(Command::Hire(barracks, 5, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS);
    let company = game.companies.last().unwrap().id;
    // (Clear of its bastions: it stands on a tower's structure since 2026-11-22.)
    game.apply(Command::Move(company, (256.0, 232.0))).unwrap();
    let working = (0..DAY_TICKS / 2).any(|_| {
        game.tick();
        game.soldiers.iter().filter(|s| game.ballista_at(s.x, s.y) == Some(b)).count() == BALLISTA_CREW
    });
    assert!(working, "two of the swordsmen should work the ballista");
    game.skeletons.push(Skeleton { id: 0, x: 256.0 + (BALLISTA_RANGE - 4.0) * 0.7, y: 260.0 + (BALLISTA_RANGE - 4.0) * 0.7, hp: GIANT_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (256.0, 120.0), striking: false, kind: DeadKind::Giant, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    // Its crew looses at the giant as it comes into range. (Whether the
    // company then brings it down in the melee that follows - the crew
    // leave the ballista to meet it - turns on where it comes in: since
    // 2026-11-23 the dead keep to no road, and here it wins.)
    let hp = |game: &Game| game.skeletons.first().map_or(0, |s| s.hp);
    let struck = (0..DAY_TICKS / 6).any(|_| {
        game.tick();
        hp(&game) <= GIANT_HP - BOLT_HIT
    });
    assert!(struck, "the giant struck by a bolt ({} of {GIANT_HP} left)", hp(&game));
    assert!(game.bolts < BALLISTA_BOLTS, "with the ballista's bolts");
}

/// A mage tower is its own mage's alone: a company posted by one without
/// works nothing there, up on it or beside it, and it casts at none of the
/// dead in reach (magic-plan.md).
#[test]
fn a_company_posted_by_a_mage_tower_casts_nothing() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    if !MAGIC {
        return;
    }
    let mut game = bare_game(63);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
    }
    let t = game.place_built(pose(Kind::MageTower, 256.0, 260.0, 0.0, 1.0)).unwrap();
    let barracks = game.place_built(pose(Kind::Garrison, 120.0, 300.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(barracks, c, 10);
    }
    game.put(t, Cargo::RuneStones, 2);
    game.apply(Command::Hire(barracks, 5, Arm::Sword)).unwrap();
    run(&mut game, DAY_TICKS);
    let company = game.companies.last().unwrap().id;
    game.apply(Command::Move(company, (256.0, 232.0))).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert!(game.soldiers.iter().all(|s| game.mage_at(s.x, s.y).is_none()), "none of them goes up");
    // One of them beside it, and the dead in its reach.
    for k in 0..6 {
        game.skeletons.push(Skeleton::new(1 + k, 236.0 + k as f32 * 7.0, 440.0, DeadKind::Skeleton));
    }
    for _ in 0..60 {
        (game.soldiers[0].x, game.soldiers[0].y) = (256.0, 260.0);
        game.tick();
    }
    assert!(game.zaps.is_empty(), "no mage, no lightning");
}

/// A mage tower holds fewer rune stones than a hauler's load, a thunder
/// mortar fewer shells: they are brought what they have room for all the
/// same (never, till 2026-12-04).
#[test]
fn a_machine_holding_less_than_a_load_is_restocked() {
    for (kind, c, room) in [(Kind::MageTower, Cargo::RuneStones, MAGE_STONES), (Kind::ThunderMortar, Cargo::ThunderShells, MORTAR_SHELLS)] {
        let mut game = bare_game(64);
        game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
            game.place_built(pose(Kind::House, x, 120.0, 0.0, 1.0)).unwrap();
        }
        game.place_built(pose(Kind::ExplosiveStorage, 130.0, 420.0, 1.0, 0.0)).unwrap();
        let t = game.place_built(pose(kind, 256.0, 400.0, 0.0, -1.0)).unwrap();
        game.add_settlers(20);
        game.set_stock(Cargo::Food, 1_000);
        game.set_stock(c, 30);
        game.buildings[t as usize].as_mut().unwrap().goods[c as usize] = 0;
        run(&mut game, 2 * DAY_TICKS);
        assert_eq!(game.buildings[t as usize].as_ref().unwrap().goods[c as usize], room, "{}: full", kind.name());
    }
}

/// A garrison pulled down leaves its soldiers villagers, and a horse farm's
/// horses are led off to where they are kept (gone with the building till
/// 2026-12-04).
#[test]
fn soldiers_and_horses_outlive_their_building() {
    let mut game = bare_game(65);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 120.0, 0.0, 1.0)).unwrap();
    }
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    let garrison = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(garrison, c, 10);
    }
    game.apply(Command::Hire(garrison, 8, Arm::Sword)).unwrap();
    let stable = game.place_built(pose(Kind::Stable, 120.0, 300.0, 1.0, 0.0)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    assert_eq!(game.soldiers.len(), 8, "raised");
    let people = game.people();
    game.salvage(garrison).unwrap();
    assert_eq!((game.soldiers.len(), game.people()), (0, people), "soldiers, people");
    let horses = |g: &Game| g.buildings.iter().flatten().map(|b| b.horses as usize).sum::<usize>() + g.led.len();
    let herd = horses(&game);
    assert!(herd >= 2, "the farm's pair");
    game.salvage(stable).unwrap();
    assert_eq!(horses(&game), herd, "none gone");
}

/// An arrowsmith with a ballista to keep makes bolts - wood carried to it,
/// iron from the stores - and the haulers carry them to the ballista.
#[test]
fn an_arrowsmith_makes_bolts_for_a_ballista() {
    let mut game = bare_game(62);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    game.place_built(pose(Kind::Arrowsmith, 180.0, 300.0, 0.0, -1.0)).unwrap();
    let b = game.place_built(pose(Kind::Ballista, 340.0, 320.0, 0.0, 1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    game.set_stock(Cargo::Iron, 40);
    let _ = hall;
    run(&mut game, 3 * DAY_TICKS);
    let at = game.buildings[b as usize].as_ref().unwrap().goods[Cargo::Bolts as usize];
    assert!(at > 0, "bolts carried to the ballista: {} made, {at} there", game.bolts);
}

/// A woodcutter's hut with a horse keeps a timber wagon: its woodcutters
/// stack the logs at the hut, and once a wagon load is there one of them
/// drives it to a store and back.
#[test]
fn woodcutters_drive_their_logs_in_a_timber_wagon() {
    let mut world = World::blank(512);
    for y in (60..200).step_by(5) {
        for x in (300..460).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 61);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 300.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(140.0, 380.0), (190.0, 395.0), (240.0, 395.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 300.0, 250.0, 0.0, 1.0)).unwrap();
    if let Some(b) = game.buildings[hut as usize].as_mut() {
        (b.horses, b.horsed) = (1, true);
        b.goods[Cargo::Hay as usize] = 40;
    }
    game.add_settlers(8);
    // (A housed town: the jobless carry off a stack of five, and with many
    // of them the wagon's ten seldom gather.)
    only_the_housed(&mut game);
    game.set_stock(Cargo::Bread, 1_000);
    let mut driven = false;
    // (Four days: since 2026-11-19 a felled tree is chopped up where it lies
    // before there is wood, and these small crowns give two each.)
    for _ in 0..4 * DAY_TICKS {
        game.set_stock(Cargo::Wood, 0);
        game.tick();
        driven |= game.npcs.iter().any(|n| n.mine_cart == hut && n.carry > 0 && n.cargo == Cargo::Wood);
    }
    assert!(driven, "a woodcutter drove a wagon load of logs from the hut");
    assert!(game.flow_yesterday[Cargo::Wood as usize][0] > 0 || game.flow[Cargo::Wood as usize][0] > 0, "the logs reached a store");
}

/// A forester's felled tree lies on the ground, its crown gone, until the
/// same forester has chopped it up there - as long again as felling it -
/// and only then is there wood; then it is gone from the map.
#[test]
fn a_felled_tree_lies_until_it_is_chopped_up() {
    let mut world = World::blank(512);
    for y in (60..200).step_by(5) {
        for x in (300..460).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 61);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 300.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(140.0, 380.0), (190.0, 395.0), (240.0, 395.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 300.0, 250.0, 0.0, 1.0)).unwrap();
    game.add_settlers(8);
    only_the_housed(&mut game);
    game.set_stock(Cargo::Bread, 1_000);
    let made = |g: &Game| g.buildings[hut as usize].as_ref().unwrap().made[0];
    // The first tree down: it lies, and nothing is made yet.
    let mut t = 0;
    while game.world.trunks.is_empty() && t < DAY_TICKS {
        game.tick();
        t += 1;
    }
    let cell = *game.world.trunks.first().expect("a felled tree lies on the ground") as usize;
    let tree = game.world.tree(cell).unwrap();
    assert!(made(&game) == 0 && game.world.canopy[game.world.idx(tree.x as usize, tree.y as usize)] == 0, "it lies with its crown gone and no wood yet");
    // Chopped up where it lies: not before the time felling took.
    let fell_time = t;
    let mut lay = 0;
    while game.world.trunk(cell).is_some() && lay < DAY_TICKS {
        game.tick();
        lay += 1;
    }
    assert!(game.world.tree(cell).is_none(), "chopped up, it is gone from the map");
    assert!(lay * 2 >= CHOP_TICKS as u32 && made(&game) > 0, "it lay {lay} ticks (felling took {fell_time}) before the wood came");
}

/// A tower's and a ballista's own crews eat from their store, which the
/// haulers keep in meals: a week on, neither crew has starved.
#[test]
fn tower_and_ballista_crews_are_fed() {
    let mut game = bare_game(64);
    game.place_built(pose(Kind::TownHall, 256.0, 120.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 70.0, 0.0, 1.0)).unwrap();
    }
    let t = game.place_built(pose(Kind::Tower, 200.0, 300.0, 0.0, 1.0)).unwrap();
    let b = game.place_built(pose(Kind::Ballista, 320.0, 300.0, 0.0, 1.0)).unwrap();
    game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
    game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.apply(Command::Hire(t, TOWER_ARCHERS as u8, Arm::Bow)).unwrap();
    game.apply(Command::Hire(b, 2, Arm::Bow)).unwrap();
    run(&mut game, 7 * DAY_TICKS);
    let crew = |g: u16| game.soldiers.iter().filter(|s| s.garrison == g).count();
    assert_eq!((crew(t), crew(b), game.starved), (TOWER_ARCHERS, BALLISTA_CREW, 0), "both crews whole, none starved");
}

/// A group on the road at dusk, deep in a forest with no clearing near:
/// at dark it camps where the trees are fewest, its grown-ups fell those
/// trees first, and in the morning the logs the fire did not take are
/// left lying where it camped.
#[test]
fn a_group_in_the_forest_fells_trees_to_camp() {
    let mut world = World::blank(1024);
    for y in (0..1024).step_by(5) {
        for x in (0..760).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 71);
    game.autonomy = false;
    let hall = game.place_built(pose(Kind::TownHall, 900.0, 512.0, -1.0, 0.0)).unwrap();
    game.set_stock(Cargo::Bread, 1_000);
    game.add_settlers(6);
    let party = game.npcs[0].party;
    // On the road to the hall, 700 px out.
    for (k, n) in game.npcs.iter_mut().enumerate() {
        let x0 = 200.0 + k as f32 * 3.0;
        (n.x, n.y, n.tx, n.ty) = (x0, 512.0, x0, 512.0);
        (n.state, n.party, n.home, n.at, n.dest) = (State::Arrive, party, NONE, NONE, hall);
        n.path = (0..=170).map(|s| (x0 + s as f32 * 4.0, 512.0)).collect();
        n.next = 0;
    }
    // In the hour of looking, a little before dark, on the first evening.
    let (_, _, sleep) = game.clock.schedule();
    game.clock.tick = DAY_TICKS as u64 + ((sleep - 0.01) * DAY_TICKS as f32) as u64;
    let (mut camped, mut trees_at_first) = (false, 0);
    // Where each stopped: nobody walks or rides far to the camp afterwards.
    let mut stopped: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    for _ in 0..DAY_TICKS {
        game.tick();
        for n in game.npcs.iter().filter(|n| n.state == State::Camp) {
            let &mut (x, y) = stopped.entry(n.id).or_insert((n.x, n.y));
            assert!((n.x - x).hypot(n.y - y) < 80.0, "{} went {:.0} px from where they stopped", n.id, (n.x - x).hypot(n.y - y));
        }
        if let Some(c) = game.camps.iter().find(|c| c.people > 0) {
            if !camped {
                trees_at_first = c.trees;
                camped = true;
            }
        }
        if camped && game.camps.is_empty() {
            break;
        }
    }
    assert!(camped, "the group made camp");
    assert!(trees_at_first > 0, "in the forest, trees stood on the camp's ground");
    assert!(game.camps.is_empty(), "struck in the morning");
    assert!(!game.logs_lying.is_empty(), "logs left lying where they felled the trees");
}

/// With a clearing beside the road ahead, a group at dusk finds it and camps
/// there: nothing to fell, nothing left lying.
#[test]
fn a_group_at_dusk_camps_in_a_clearing_it_finds() {
    let mut world = World::blank(1024);
    for y in (0..1024).step_by(5) {
        for x in (0..760).step_by(5) {
            if (x as f32 - 330.0).hypot(y as f32 - 485.0) > 40.0 {
                world.plant(x as f32, y as f32, 4.0);
            }
        }
    }
    let mut game = Game::with_world(world, 73);
    game.autonomy = false;
    let hall = game.place_built(pose(Kind::TownHall, 900.0, 512.0, -1.0, 0.0)).unwrap();
    game.set_stock(Cargo::Bread, 1_000);
    game.add_settlers(6);
    let party = game.npcs[0].party;
    for (k, n) in game.npcs.iter_mut().enumerate() {
        let x0 = 200.0 + k as f32 * 3.0;
        (n.x, n.y, n.tx, n.ty) = (x0, 512.0, x0, 512.0);
        (n.state, n.party, n.home, n.at, n.dest) = (State::Arrive, party, NONE, NONE, hall);
        n.path = (0..=170).map(|s| (x0 + s as f32 * 4.0, 512.0)).collect();
        n.next = 0;
    }
    let (_, _, sleep) = game.clock.schedule();
    game.clock.tick = DAY_TICKS as u64 + ((sleep - 0.035) * DAY_TICKS as f32) as u64;
    let mut at = None;
    for _ in 0..DAY_TICKS {
        game.tick();
        if let Some(c) = game.camps.iter().find(|c| c.people > 0) {
            at.get_or_insert((c.x, c.y, c.trees));
        }
        if at.is_some() && game.camps.is_empty() {
            break;
        }
    }
    let (x, y, trees) = at.expect("the group made camp");
    assert!((x - 330.0).hypot(y - 485.0) < 25.0 && trees == 0, "in the clearing: ({x:.0}, {y:.0}), {trees} trees");
    assert!(game.logs_lying.is_empty(), "nothing felled, nothing left lying");
}

/// The sim notes what there is to hear (`Game::sounds`): a raid's horn,
/// heard everywhere; bows loosed and arrows striking where the fight is; the
/// dead falling. With no window to empty it, only the latest are kept.
#[test]
fn the_sim_notes_what_there_is_to_hear() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    use ashenfort::sim::noise::Noise;
    let mut game = bare_game(65);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let archery = game.place_built(pose(Kind::Garrison, 340.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    game.put(archery, Cargo::Bows, 10);
    game.put(archery, Cargo::Arrows, 40);
    game.apply(Command::Hire(archery, 6, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS);
    game.sounds.clear();
    for k in 0..3 {
        let (x, y) = (400.0 + k as f32 * 8.0, 300.0);
        game.skeletons.push(Skeleton { id: k, x, y, hp: SKELETON_HP, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (x, y), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    }
    let mut heard = std::collections::HashSet::new();
    for _ in 0..DAY_TICKS / 4 {
        game.tick();
        heard.extend(game.sounds.drain(..).map(|h| h.noise));
    }
    for n in [Noise::Bow, Noise::ArrowHit, Noise::Bones] {
        assert!(heard.contains(&n), "{n:?} should be heard: {heard:?}");
    }
    for _ in 0..3 * DAY_TICKS {
        game.tick();
    }
    assert!(game.sounds.len() <= 512, "unheard, only the latest kept: {}", game.sounds.len());
}

/// Of an evening a baker leaving the bakery with bread there, while the
/// home pantry has room and the stores food to spare, carries a load of it
/// home - walking, not set down there - and it goes into the pantry.
#[test]
fn bakers_take_bread_home() {
    let mut game = bare_game(66);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 140.0, 0.0, 1.0)).unwrap();
    }
    let bakery = game.place_built(pose(Kind::Bakery, 256.0, 320.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Flour, 200);
    game.set_stock(Cargo::Coal, 100);
    let mut carried = None;
    only_the_housed(&mut game);
    for t in 0..3 * DAY_TICKS {
        // (The bakers' pantries emptied each morning, so that each evening
        // they have room: one that went home by a store and filled it there
        // took no bread from then on.)
        if t % DAY_TICKS == 0 && carried.is_none() {
            let homes: Vec<u16> = game.npcs.iter().filter(|n| n.job == bakery).map(|n| n.home).collect();
            for h in homes {
                if let Some(Some(b)) = game.buildings.get_mut(h as usize) {
                    for c in ashenfort::sim::npc::MEALS {
                        b.goods[c as usize] = 0;
                    }
                }
            }
        }
        game.tick();
        if let Some(n) = game.npcs.iter().find(|n| n.job == bakery && n.home_load && n.cargo == Cargo::Bread && n.carry > 0) {
            carried.get_or_insert((n.id, n.home));
        }
        if let Some((id, home)) = carried
            && game.buildings[home as usize].as_ref().unwrap().goods[Cargo::Bread as usize] > 0
        {
            let n = game.npcs.iter().find(|n| n.id == id).unwrap();
            assert_eq!(n.carry, 0, "set down at home");
            return;
        }
    }
    panic!("no baker took bread home: {carried:?}");
}

/// A building marked in the forest keeps its trees: its builders fell them
/// first - clearance - the logs left on the site; nothing goes up till the
/// site is clear; then it is built, no crown over it.
#[test]
fn a_site_in_the_forest_is_cleared_before_it_is_built() {
    let mut world = World::blank(512);
    for y in 300..360usize {
        for x in 226..286usize {
            world.canopy[y * 512 + x] = 1 + ((x / 5 + y / 5) % 9) as u8;
        }
    }
    let mut game = Game::with_world(world, 67);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 180.0, 0.0, 1.0)).unwrap();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 200);
    let site = game.place(pose(Kind::House, 256.0, 330.0, 0.0, -1.0)).unwrap();
    let canopy_on_site = |game: &Game| {
        let mut n = 0;
        game.buildings[site as usize].as_ref().unwrap().pose.pixels(0.0, |x, y, _, _| n += (game.world.canopy[game.world.idx(x as usize, y as usize)] != 0) as u32);
        n
    };
    assert!(game.buildings[site as usize].as_ref().unwrap().trees && canopy_on_site(&game) > 0, "its trees still stand");
    let mut cleared = false;
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        let b = game.buildings[site as usize].as_ref().unwrap();
        if b.trees {
            assert_eq!(b.progress, 0, "nothing goes up before the site is clear");
        } else {
            cleared = true;
        }
        if b.built {
            break;
        }
    }
    let b = game.buildings[site as usize].as_ref().unwrap();
    assert!(cleared && b.built, "cleared and then built: trees {}, built {}, progress {}", b.trees, b.built, b.progress);
    assert_eq!(canopy_on_site(&game), 0, "no crown over the house");
}

/// How the war stands for the town's alarm (`Game::war`): calm with none of
/// the dead about, a threat while they are on the map far off, a battle once
/// one is close to a building.
#[test]
fn the_war_is_calm_then_a_threat_then_a_battle() {
    use ashenfort::sim::dead::{DeadKind, Skeleton, War};
    let mut game = Game::with_world(World::blank(1024), 5);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.war(300.0), War::Calm);
    game.skeletons.push(Skeleton::new(0, 900.0, 900.0, DeadKind::Skeleton));
    assert_eq!(game.war(300.0), War::Threat, "far off");
    (game.skeletons[0].x, game.skeletons[0].y) = (350.0, 260.0);
    assert_eq!(game.war(300.0), War::Battle, "close to the hall");
}

/// The war as the music hears it (`Game::battle`; the owner, 2026-12-05):
/// the dead close to the hall striking no one are a threat; a blow struck
/// makes it a battle; BATTLE_LULL after the last blow, a threat again - its
/// music fades.
#[test]
fn the_battle_is_its_blows() {
    use ashenfort::sim::dead::{DeadKind, Skeleton, War};
    use ashenfort::sim::npc::Npc;
    let mut game = Game::with_world(World::blank(1024), 5);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 200.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.battle(), War::Calm);
    game.skeletons.push(Skeleton::new(0, 350.0, 260.0, DeadKind::Skeleton));
    assert_eq!(game.battle(), War::Threat, "close to the hall, striking no one");
    // A villager (gone to the hall as one comes), and the dead beside them: a blow.
    game.npcs.push(Npc::new(1, 352.0, 260.0, -(CHILD_DAYS as i32) - 1, 1_000_000));
    game.tick();
    assert_eq!(game.battle(), War::Threat, "no blow yet");
    (game.skeletons[0].x, game.skeletons[0].y) = (game.npcs[0].x + 2.0, game.npcs[0].y);
    let mut ticks = 0;
    while game.battle() != War::Battle && ticks < 100 {
        game.tick();
        ticks += 1;
    }
    assert_eq!(game.battle(), War::Battle, "no blow in {ticks} ticks");
    // The dead drawn off, out of reach of anything: no more blows.
    game.npcs.clear();
    (game.skeletons[0].x, game.skeletons[0].y) = (900.0, 900.0);
    let blow = game.last_blow;
    while game.clock.tick < blow + BATTLE_LULL - 1 {
        game.tick();
    }
    assert_eq!((game.battle(), game.last_blow), (War::Battle, blow), "the battle ends before BATTLE_LULL");
    game.tick();
    assert_eq!(game.battle(), War::Threat, "the battle lasts past BATTLE_LULL");
}

// The production chains end to end (`dokumentation/testing-plan.md`, phase
// 4): from raw goods in store to what the chain is for, each in a small
// town, within a few days.

/// A small town for a chain: the hall, four houses, a barn, settlers, food.
fn chain_town(seed: u64, settlers: u32) -> Game {
    let mut game = bare_game(seed);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    game.place_built(pose(Kind::Warehouse, 200.0, 140.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(settlers);
    game.set_stock(Cargo::Food, 3_000);
    game
}

/// Ore and coal -> iron ingots (smelter) -> swords (weaponsmith).
#[test]
fn chain_ore_to_iron_to_weapons() {
    let mut game = chain_town(71, 14);
    let smelter = game.place_built(pose(Kind::Smelter, 300.0, 256.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Weaponsmith, 300.0, 360.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Garrison, 330.0, 150.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::IronOre, 40);
    game.set_stock(Cargo::Coal, 40);
    game.set_stock(Cargo::Iron, 0);
    game.set_stock(Cargo::Wood, 200);
    run(&mut game, 6 * DAY_TICKS);
    assert!(game.buildings[smelter as usize].as_ref().unwrap().made[0] > 0, "ore smelted into iron");
    assert!(game.swords > 0, "swords forged from the iron");
}

/// Grain -> flour (mill) -> bread (bakery).
#[test]
fn chain_grain_to_flour_to_bread() {
    let mut game = chain_town(72, 12);
    let mill = game.place_built(pose(Kind::Mill, 300.0, 256.0, -1.0, 0.0)).unwrap();
    let bakery = game.place_built(pose(Kind::Bakery, 300.0, 360.0, -1.0, 0.0)).unwrap();
    game.set_stock(Cargo::Grain, 80);
    game.set_stock(Cargo::Bread, 0);
    game.set_stock(Cargo::Wood, 200);
    game.set_stock(Cargo::Coal, 100);
    run(&mut game, 5 * DAY_TICKS);
    assert!(game.buildings[mill as usize].as_ref().unwrap().made[0] > 0, "grain ground into flour");
    // (Bakers take bread home too: what was baked, wherever it went.)
    assert!(game.buildings[bakery as usize].as_ref().unwrap().made[0] > 0, "bread baked from the flour");
}

/// Hides and wood -> leather (tannery) -> leather armour (leatherworker),
/// for a bowmen's garrison.
#[test]
fn chain_hides_to_leather_to_armour() {
    let mut game = chain_town(73, 14);
    let tannery = game.place_built(pose(Kind::Tannery, 300.0, 256.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Leatherworker, 300.0, 360.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Garrison, 330.0, 150.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Hides, 30);
    game.set_stock(Cargo::Leather, 0);
    game.set_stock(Cargo::Wood, 200);
    // (Armour comes once the stores hold weapons enough: ARMOUR_AFTER_WEAPONS.)
    game.set_stock(Cargo::Swords, ARMOUR_AFTER_WEAPONS);
    run(&mut game, 8 * DAY_TICKS);
    assert!(game.buildings[tannery as usize].as_ref().unwrap().made[0] > 0, "hides tanned into leather");
    assert!(game.stock(Cargo::LeatherArmour) > 0, "leather armour made from the leather");
}

/// A horse farm and a hay cutter -> a horse at the logistics center, fed ->
/// its haulers out with horse carts.
#[test]
fn chain_hay_and_horses_to_horse_carts() {
    let mut game = chain_town(74, 20);
    game.place_built(pose(Kind::Farm, 420.0, 420.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Stable, 330.0, 130.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::HayCutter, 400.0, 250.0, -1.0, 0.0)).unwrap();
    let center = game.place_built(pose(Kind::Logistics, 250.0, 330.0, 0.0, -1.0)).unwrap();
    let yard = game.place_built(pose(Kind::StorageYard, 440.0, 330.0, -1.0, 0.0)).unwrap();
    game.put(center, Cargo::HorseCarts, 2);
    game.set_stock(Cargo::Hay, 0);
    let mut horse_cart = false;
    for t in 0..8 * DAY_TICKS {
        if t % 200 == 0 {
            game.put(yard, Cargo::Wood, 100);
        }
        game.tick();
        horse_cart |= game.npcs.iter().any(|n| n.job == center && n.cart == 2);
    }
    assert!(game.stock(Cargo::Hay) > 0 || game.horses > 0, "hay mown, horses raised");
    assert!(horse_cart, "a hauler out with a horse cart");
}

/// The player caps how many work at a workplace (the - and + on its card):
/// those over the cap are let go, the cap lifted lets the plan's number back.
#[test]
fn the_player_caps_a_workplace() {
    let mut game = Game::new(512, 7);
    build_village(&mut game, 256.0, 256.0);
    run(&mut game, 3 * DAY_TICKS);
    let busy = |game: &Game| game.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| b.built && b.workers >= 2 && !matches!(b.kind(), Kind::TownHall | Kind::Market | Kind::Logistics)).map(|_| i as u16)).next();
    let i = busy(&game).expect("a workplace with two at work");
    game.apply(Command::Staff(i, Some(1))).unwrap();
    run(&mut game, DAY_TICKS / 4);
    let b = game.buildings[i as usize].as_ref().unwrap();
    assert!(b.workers <= 1, "{:?} should keep at most one, has {}", b.kind(), b.workers);
    assert_eq!(game.npcs.iter().filter(|n| n.job == i).count(), b.workers as usize);
    // As many as its places: the cap is gone, the plan rules again.
    let jobs = b.kind().jobs();
    game.apply(Command::Staff(i, Some(jobs))).unwrap();
    assert_eq!(game.buildings[i as usize].as_ref().unwrap().staff, None);
}

/// A villager clicked on says what they do and why (owner, 2026-11-20):
/// free hands with a site to build say they build it, as the nearest site
/// needing hands; with nothing to do, they say why - no site, no load, and
/// the wood and stone the town wants already in store.
#[test]
fn a_villager_says_what_they_do_and_why() {
    let mut game = bare_game(9);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for x in [180.0, 330.0] {
        game.place_built(pose(Kind::House, x, 180.0, 0.0, 1.0)).unwrap();
    }
    game.npcs.clear();
    game.add_settlers(4);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 500);
    game.set_stock(Cargo::Stone, 500);
    game.place(pose(Kind::FirePit, 256.0, 340.0, 0.0, -1.0)).unwrap();
    let says = |game: &Game, words: &str| game.npcs.iter().any(|n| game.explain(n).join("\n").contains(words));
    let mut building = false;
    for _ in 0..DAY_TICKS {
        game.tick();
        if says(&game, "BUILDING THE FIRE PIT") && says(&game, "A SITE NEEDING HANDS") {
            building = true;
            break;
        }
    }
    assert!(building, "a builder says what and why");
    // Built, and nothing more to do: they stand about, and say why.
    let mut idle = false;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        if game.sites.is_empty() && says(&game, "STANDING ABOUT") && says(&game, "NO SITE TO BUILD") && says(&game, "NO FELLING NEEDED") {
            idle = true;
            break;
        }
    }
    assert!(idle, "an idle villager says why: {:?}", game.npcs.iter().map(|n| game.explain(n)).collect::<Vec<_>>());
    // The note's title is what they are; no home or next stop in it (the owner, 2026-11-22).
    for n in &game.npcs {
        let (who, lines) = (game.who(n), game.explain(n).join("\n"));
        assert!(!who.is_empty() && !who.starts_with("WORKS AT"), "{who}");
        assert!(!lines.contains("NEXT STOP") && !lines.contains("HOME:"), "{lines}");
    }
}

/// Stores full of wood, and logs waiting at the forester's hut with no room
/// for them: the villagers mark out a new store that keeps wood (a barn
/// holds the most of it) by the hut (owner, 2026-11-20: "if there are no
/// empty places, new storage is needed").
#[test]
fn full_stores_get_a_new_store() {
    let mut game = bare_game(31);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.plan_by_hall();
    for y in [160.0, 200.0, 310.0, 350.0] {
        game.place_built(pose(Kind::House, 120.0, y, 1.0, 0.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 290.0, 256.0, -1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 400);
    let cap = game.capacity(Cargo::Wood);
    game.set_stock(Cargo::Wood, cap);
    game.buildings[hut as usize].as_mut().unwrap().stored = 4 * SLOT_UNITS;
    // Barns and yards by the hut (the hall's own two yards stand by the hall).
    let yards = |g: &Game| g.buildings.iter().flatten().filter(|b| matches!(b.kind(), Kind::StorageYard | Kind::Warehouse) && (b.pose.x - 290.0).hypot(b.pose.y - 256.0) < 150.0).count();
    let before = yards(&game);
    game.settlers_due = -1000.0;
    game.autonomy = true;
    // (Kept full, hour by hour: the town spends wood on its own sites too.)
    for _ in 0..3 * 24 {
        let cap = game.capacity(Cargo::Wood);
        game.set_stock(Cargo::Wood, cap);
        game.buildings[hut as usize].as_mut().unwrap().stored = 4 * SLOT_UNITS;
        run(&mut game, DAY_TICKS / 24);
    }
    assert!(yards(&game) > before, "a new store for the wood: {} -> {}", before, yards(&game));
}

/// Free hands at the hall with no tree in its reach, and wood wanted: they
/// walk to a forester's hut with trees in reach and fell there - no cap on
/// how many (owner, 2026-11-20: "why do they not cut ... cutting down trees
/// if needed").
#[test]
fn free_hands_walk_to_trees_out_of_the_halls_reach() {
    let mut world = World::blank(2048);
    for y in (900..1150).step_by(6) {
        for x in (1750..1900).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 12);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 1024.0, 1.0, 0.0)).unwrap();
    for y in [940.0, 980.0, 1070.0, 1110.0] {
        game.place_built(pose(Kind::House, 80.0, y, 1.0, 0.0)).unwrap();
    }
    game.place_built(pose(Kind::Woodcutter, 1450.0, 1024.0, 1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(12);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Wood, 0);
    let mut most = 0;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        let felling = game.npcs.iter().filter(|n| n.job == NONE && matches!(n.state, State::ToSpot | State::Chop | State::Buck)).count();
        most = most.max(felling);
    }
    assert!(most >= 3, "free hands should fell by the hut: at most {most} at once");
}

/// A villager who cannot get to food starves like the rest, though the
/// stores are full (owner, 2026-11-21: stuck on a mountainside, they lived
/// on for ever, as hunger was counted only at a store): the days gone by
/// without a supper count wherever they are.
#[test]
fn a_villager_who_has_not_eaten_for_days_starves() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 160.0, 160.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::House, 100.0, 260.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(3);
    game.set_stock(Cargo::Food, 500);
    run(&mut game, 6 * DAY_TICKS);
    assert_eq!(game.starved, 0, "fed, none starved");
    // One cut off from food since day 1 (stuck where no way leads).
    let day = game.clock.day();
    let (cut_off, at) = (game.npcs[0].id, (game.npcs[0].x, game.npcs[0].y));
    game.npcs[0].fed_day = day - STARVE_DAYS as u32 - 1;
    run(&mut game, 10);
    assert!(!game.npcs.iter().any(|n| n.id == cut_off), "the one cut off starved");
    assert_eq!(game.starved, 1, "the others live");
    // The loss remembered, why and about where - what the player is shown
    // (the owner, 2026-11-26: "right now it is a black box").
    let lost = game.losses.last().expect("the loss remembered");
    assert_eq!(lost.cause, ashenfort::sim::remember::Loss::Starved);
    assert!((lost.x - at.0).hypot(lost.y - at.1) < 30.0, "where they starved: {:?} from {at:?}", (lost.x, lost.y));
}

/// Whether the food sees the town through winter (owner, 2026-11-21): the
/// stores and the pantries against a meal a day for everyone, less what the
/// food makers made a day on the winter days gone by - none before the first
/// winter; more made than eaten, it never runs out.
#[test]
fn the_food_outlook_reckons_against_winter() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 200.0, 320.0, 0.0, -1.0)).unwrap();
    let hunter = game.place_built(pose(Kind::Hunter, 330.0, 330.0, -1.0, 0.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 300);
    game.buildings[house as usize].as_mut().unwrap().goods[Cargo::Food as usize] = 20;
    let people = game.npcs.len() as u32;
    let o = game.food_outlook();
    assert_eq!((o.held, o.eaten, o.made), (game.edible() + 20, people, 0), "stores and pantry, a meal each, nothing made yet");
    assert_eq!(o.days, Some(o.held / people));
    assert_eq!(o.spring_in, YEAR_DAYS - game.clock.day() % YEAR_DAYS);
    // A year on: last winter the hunters brought in 4 a day.
    game.clock.tick = YEAR_DAYS as u64 * DAY_TICKS as u64;
    let b = game.buildings[hunter as usize].as_mut().unwrap();
    for k in 3 * SEASON_DAYS..4 * SEASON_DAYS {
        b.made_days[k as usize] = 4;
    }
    let o = game.food_outlook();
    assert_eq!(o.made, 4);
    assert_eq!(o.days, Some(o.held / (people - 4)), "the winter's catch eaten first");
    assert_eq!(o.spring_in, YEAR_DAYS);
    let b = game.buildings[hunter as usize].as_mut().unwrap();
    for k in 3 * SEASON_DAYS..4 * SEASON_DAYS {
        b.made_days[k as usize] = people;
    }
    assert_eq!(game.food_outlook().days, None, "as much made as eaten: it lasts");
}

/// A building the player places is built as its blueprint showed it (the
/// owner, 2026-11-21: a brewery's blueprint changed size as it was moved):
/// the first layout, though the ground would suit another better; villagers
/// founding one still fit it to the ground.
#[test]
fn a_placed_building_keeps_its_blueprints_layout() {
    let mut game = bare_game(8);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Wood, 2000);
    game.set_stock(Cargo::Stone, 2000);
    for kind in [Kind::Brewery, Kind::Smithy] {
        // A spot where the ground would choose the other layout.
        let spot = (0..40)
            .flat_map(|i| (0..40).map(move |j| (100.0 + i as f32 * 8.0 + 0.5, 360.0 + j as f32 * 3.0 + 0.5)))
            .map(|(x, y)| pose(kind, x, y, 0.0, -1.0))
            .find(|p| game.check_place(p).is_ok() && game.fit_layout(*p).span != 0)
            .expect("a spot where another layout fits better");
        game.locks_off = true;
        game.apply(Command::Place(spot)).unwrap();
        let b = game.buildings.iter().flatten().filter(|b| b.kind() == kind).last().unwrap();
        assert_eq!(b.pose.layout(), 0, "{kind:?} built as its blueprint");
        assert_eq!(b.pose.parts().len(), kind.parts().len());
    }
}

/// A barn keeps food and its makings - what is eaten and drunk, what that
/// is made of, hay, and the barrels food is kept in - and nothing else; a
/// yard whatever a barn does not; no good fits in both, and each has a
/// place (the owner, 2026-11-22: "it should only store food to make it
/// distinct from the yard storage"). The hall keeps nothing (since
/// 2026-11-29: a barn and a yard come with it).
#[test]
fn a_barn_keeps_food_and_a_yard_the_rest() {
    use Cargo::*;
    for c in Cargo::ALL.into_iter().filter(|&c| !matches!(c, Carts | HorseCarts)) {
        let food = matches!(c, Food | Meat | Fish | Bread | Potatoes | Grain | Flour | Honey | Ale | Hay | Barrels);
        assert_eq!((Kind::Warehouse.store_room(c as usize) > 0, Kind::StorageYard.store_room(c as usize) > 0), (food, !food), "{}", c.name());
        assert_eq!(Kind::TownHall.store_room(c as usize), 0, "the hall, {}", c.name());
    }
}

/// Horse carts are the haulers': anyone else carrying a load on from a
/// hauler's center - here the jobless, the center's own places closed -
/// takes a hand cart, never a horse cart, though horse carts and fed horses
/// stand there (the owner, 2026-11-22; until then they drove off with one).
#[test]
fn only_haulers_take_horse_carts() {
    let mut game = Game::with_world(World::blank(768), 32);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.5, 384.5, 1.0, 0.0)).unwrap();
    for y in [250.5, 280.5, 310.5, 460.5, 490.5, 520.5] {
        game.place_built(pose(Kind::House, 140.5, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 330.5, 480.5, 0.0, -1.0)).unwrap();
    // A fire brigade wants hay for its cart horse; the only hay is the
    // center's. (A tavern's for its guests' horses till 2026-12-02.)
    game.place_built(pose(Kind::FireBrigade, 560.5, 300.5, -1.0, 0.0)).unwrap();
    game.horses = 8;
    game.apply(Command::Staff(center, Some(0))).unwrap();
    game.npcs.clear();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 300);
    game.set_stock(Cargo::Hay, 0);
    game.put(center, Cargo::HorseCarts, 6);
    game.put(center, Cargo::Carts, 2);
    game.put(center, Cargo::Hay, 60);
    game.buildings[center as usize].as_mut().unwrap().horses = 8;
    let mut carts = [false; 3];
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        for n in game.npcs.iter().filter(|n| n.carry > 0 && n.cargo == Cargo::Hay) {
            carts[n.cart as usize] = true;
        }
    }
    assert!(carts[1], "hay carried from the center by hand cart");
    assert!(!carts[2], "and never by horse cart");
}

/// A yard and a barn hold one total, one to an item, shared by every good
/// in them (the owner, 2026-11-21: a yard's capacity read 75/15,320): a
/// yard YARD_HOLDS - all of it wood if it holds nothing else, half for each
/// of two goods - a barn BARN_HOLDS; carts in a few slots of their own,
/// outside the total.
#[test]
fn yards_and_barns_hold_one_total_shared_by_their_goods() {
    let mut game = bare_game(4);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let yard = game.place_built(pose(Kind::StorageYard, 330.0, 330.0, 0.0, 1.0)).unwrap();
    let barn = game.place_built(pose(Kind::Warehouse, 330.0, 180.0, 0.0, 1.0)).unwrap();
    let room = |game: &Game, i: u16, c: Cargo| game.buildings[i as usize].as_ref().unwrap().room(c as usize);
    assert_eq!(room(&game, yard, Cargo::Wood), YARD_HOLDS, "all wood, when it holds nothing else");
    assert_eq!(room(&game, barn, Cargo::Food), BARN_HOLDS);
    assert_eq!((room(&game, yard, Cargo::Carts), room(&game, yard, Cargo::HorseCarts)), CART_SLOTS[0]);
    assert_eq!((room(&game, barn, Cargo::Carts), room(&game, barn, Cargo::HorseCarts)), CART_SLOTS[1]);
    game.put(yard, Cargo::Carts, 2);
    // Half wood and half stone: the stone has the half the wood leaves.
    assert_eq!(game.put(yard, Cargo::Wood, YARD_HOLDS / 2), YARD_HOLDS / 2);
    assert_eq!(room(&game, yard, Cargo::Stone), YARD_HOLDS / 2);
    assert_eq!(game.put(yard, Cargo::Stone, YARD_HOLDS), YARD_HOLDS / 2, "no more than the yard holds");
    assert_eq!(room(&game, yard, Cargo::Tools), 0, "full");
    let b = game.buildings[yard as usize].as_ref().unwrap();
    assert_eq!((b.held(), b.goods[Cargo::Carts as usize]), (YARD_HOLDS, 2), "its carts besides");
    // A yard holds half of a large one's (the owner, 2026-12-03).
    let small = game.place_built(pose(Kind::Yard, 180.0, 330.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.put(small, Cargo::Wood, YARD_HOLDS), YARD_HOLDS / 2);
    assert_eq!(room(&game, small, Cargo::Food), 0, "and no food either");
}

/// The goods table's production and consumption (owner, 2026-11-21): what
/// came in and was used a day over the last FLOW_DAYS days, and which way
/// it goes - the latest half of those days against the half before.
#[test]
fn goods_flow_a_day_and_its_trend() {
    let mut game = bare_game(3);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 2_000);
    run(&mut game, (FLOW_DAYS as u32 + 2) * DAY_TICKS);
    assert_eq!(game.flow_days.len(), FLOW_DAYS, "only the last days kept");
    let eaten: u32 = game.flow_days.iter().map(|d| d[Cargo::Food as usize][1]).sum();
    assert!(eaten > 0, "food eaten");
    assert_eq!(game.flow_per_day(Cargo::Food, 1).0, eaten as f32 / FLOW_DAYS as f32);
    // Latest first: more of late is up, less is down, the same level.
    let days = |v: [u32; 4]| v.iter().map(|&n| { let mut d = vec![[0; 2]; GOODS]; d[Cargo::Wood as usize][0] = n; d }).collect::<Vec<_>>();
    game.flow_days = days([6, 6, 2, 2]);
    assert_eq!(game.flow_per_day(Cargo::Wood, 0), (4.0, 1));
    game.flow_days = days([1, 1, 3, 3]);
    assert_eq!(game.flow_per_day(Cargo::Wood, 0).1, -1);
    game.flow_days = days([2, 2, 2, 2]);
    assert_eq!(game.flow_per_day(Cargo::Wood, 0).1, 0);
}

/// A weaponsmith's and an arrowsmith's take orders as a carpenter's does
/// (owner, 2026-11-21): made whatever the garrisons want, one of each
/// ordered good in turn, each counting down; a carpenter's good is not made
/// there.
#[test]
fn a_smith_makes_its_order() {
    let mut game = bare_game(68);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let smith = game.place_built(pose(Kind::Weaponsmith, 256.0, 280.0, 0.0, -1.0)).unwrap();
    let fletcher = game.place_built(pose(Kind::Arrowsmith, 340.0, 280.0, 0.0, -1.0)).unwrap();
    // (Wooden spears at the woodwright's since 2026-11-26.)
    let wright = game.place_built(pose(Kind::Woodwright, 256.0, 400.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Iron, 40);
    game.set_stock(Cargo::Coal, 20);
    game.apply(Command::MakeOrder(smith, Cargo::Swords, 2)).unwrap();
    game.apply(Command::MakeOrder(smith, Cargo::Shields, 1)).unwrap();
    game.apply(Command::MakeOrder(wright, Cargo::WoodSpears, 1)).unwrap();
    assert!(game.apply(Command::MakeOrder(smith, Cargo::WoodSpears, 1)).is_err(), "no wooden spears at the weaponsmith's since 2026-11-26");
    game.apply(Command::MakeOrder(fletcher, Cargo::Bows, 2)).unwrap();
    assert!(game.apply(Command::MakeOrder(smith, Cargo::Barrels, 1)).is_err(), "a weaponsmith's makes no barrels");
    let orders = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().orders;
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        if orders(&game, smith) == [0; 4] && orders(&game, fletcher) == [0; 4] && orders(&game, wright) == [0; 4] {
            break;
        }
    }
    assert_eq!((orders(&game, smith), orders(&game, fletcher)), ([0; 4], [0; 4]), "both orders made");
    let made = |i: u16, c: Cargo| game.buildings[i as usize].as_ref().unwrap().made_week.iter().find(|(g, _)| *g == c).map_or(0, |(_, d)| d.iter().sum::<u32>());
    assert!(made(smith, Cargo::Swords) >= 2 && made(smith, Cargo::Shields) >= 1 && made(wright, Cargo::WoodSpears) >= 1 && made(fletcher, Cargo::Bows) >= 2, "the ordered arms made: {:?} {:?}", game.buildings[smith as usize].as_ref().unwrap().made_week, game.buildings[fletcher as usize].as_ref().unwrap().made_week);
}

/// A leatherworker's takes orders as a smith's does (the owner, 2026-12-16):
/// with no garrison wanting armour it makes the armour ordered, the order
/// counting down to none.
#[test]
fn a_leatherworker_makes_its_order() {
    let mut game = bare_game(69);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let shop = game.place_built(pose(Kind::Leatherworker, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Leather, 40);
    assert!(game.armament(Kind::Leatherworker).is_none(), "no garrison: no armour wanted");
    assert!(game.apply(Command::MakeOrder(shop, Cargo::Swords, 1)).is_err(), "a leatherworker's makes no swords");
    game.apply(Command::MakeOrder(shop, Cargo::LeatherArmour, 2)).unwrap();
    let orders = |game: &Game| game.buildings[shop as usize].as_ref().unwrap().orders;
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        if orders(&game) == [0; 4] {
            break;
        }
    }
    assert_eq!(orders(&game), [0; 4], "the order made");
    let made = game.buildings[shop as usize].as_ref().unwrap().made_week.iter().find(|(g, _)| *g == Cargo::LeatherArmour).map_or(0, |(_, d)| d.iter().sum::<u32>());
    assert!(made >= 2, "two armours made: {made}");
}

/// A garrison raises companies of up to GARRISON_SIZE each, however many
/// it has already (the owner, 2026-11-24: "I want to set 60"; from
/// 2026-11-21 it raised no more than it housed, sixty in all): a thirteenth
/// company of five is hired as the first was, and one asked for at a
/// hundred is sixty.
#[test]
fn a_garrison_raises_companies_of_up_to_sixty_each() {
    let mut game = bare_game(77);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 256.0, 330.0, 0.0, -1.0)).unwrap();
    for k in 0..=GARRISON_SIZE / 5 {
        assert!(game.apply(Command::Hire(g, 5, Arm::Sword)).is_ok(), "company {k} hired");
    }
    game.apply(Command::Hire(g, 100, Arm::Sword)).unwrap();
    assert_eq!(game.companies.last().unwrap().size as u32, GARRISON_SIZE, "a hundred asked: sixty");
}

/// A disbanded company hands in all its gear (owner, 2026-11-21): the kit
/// and the armour worn into its garrison; what that has no room for into
/// an armory; with none, into the garrison all the same, over its room.
#[test]
fn a_disbanded_company_hands_in_all_its_gear() {
    use ashenfort::sim::war::Duty;
    let setup = |armory: bool| {
        let mut game = bare_game(78);
        game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        for x in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, x, 120.0, 0.0, 1.0)).unwrap();
        }
        let g = game.place_built(pose(Kind::Garrison, 256.0, 330.0, 0.0, -1.0)).unwrap();
        let a = armory.then(|| game.place_built(pose(Kind::Armory, 400.0, 330.0, 0.0, -1.0)).unwrap());
        game.add_settlers(16);
        game.set_stock(Cargo::Food, 3_000);
        for (c, n) in [(Cargo::Swords, 4), (Cargo::Shields, 4), (Cargo::Mail, 4)] {
            game.put(g, c, n);
        }
        game.apply(Command::Hire(g, 4, Arm::Sword)).unwrap();
        let c = game.companies[0].id;
        run(&mut game, DAY_TICKS / 2);
        game.apply(Command::Home(c)).unwrap();
        for _ in 0..4_000 {
            game.tick();
            if game.soldiers.len() == 4 && game.soldiers.iter().all(|s| s.duty == Duty::Garrison && s.armour == 2) {
                break;
            }
        }
        assert!(game.soldiers.len() == 4 && game.soldiers.iter().all(|s| s.armour == 2), "four in mail at home");
        // The garrison's swords full to its room: no room for theirs.
        let room = game.buildings[g as usize].as_ref().unwrap().room(Cargo::Swords as usize);
        let have = game.buildings[g as usize].as_ref().unwrap().goods[Cargo::Swords as usize];
        game.put(g, Cargo::Swords, room - have);
        game.apply(Command::Disband(c)).unwrap();
        run(&mut game, 400);
        assert!(game.soldiers.is_empty(), "all let go");
        (game, g, a, room)
    };
    let held = |game: &Game, b: u16, c: Cargo| game.buildings[b as usize].as_ref().unwrap().goods[c as usize];
    let (game, g, a, room) = setup(true);
    assert_eq!((held(&game, g, Cargo::Shields), held(&game, g, Cargo::Mail)), (4, 4), "shields and mail back in the garrison");
    assert_eq!(held(&game, a.unwrap(), Cargo::Swords), 4, "the swords to the armory");
    assert_eq!(held(&game, g, Cargo::Swords), room, "the garrison's swords as they were");
    let (game, g, _, room) = setup(false);
    assert_eq!(held(&game, g, Cargo::Swords), room + 4, "no armory: the garrison over its room");
}

/// Free hands pave the busiest worn path with the day's road stone, PAVE_PX
/// pixels a stone, no more stone a day than its paving yard sets; a stone
/// road is walked at PAVED_PACE, and a yard set to 0 lays none. With no
/// paving yard nothing is paved (the owner, 2026-11-27: the stone roads the
/// yard's, the town plan's slider till then).
#[test]
fn free_hands_pave_the_busiest_path_with_the_days_road_stone() {
    let mut game = bare_game(13);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
    }
    game.place_built(pose(Kind::StorageYard, 260.0, 230.0, 1.0, 0.0)).unwrap();
    game.add_settlers(8 + AS_BEFORE);
    game.set_stock(Cargo::Food, 100_000);
    game.set_stock(Cargo::Wood, 300);
    // (None over what is kept from the roofs: ROOF_STONE_KEPT.)
    game.set_stock(Cargo::Stone, 100);
    // A well-worn path east of the hall, three pixels wide.
    for y in 278..281 {
        for x in 230..400 {
            let i = game.world.idx(x, y);
            game.world.wear[i] = 255;
            game.world.chunk_worn[(y / CHUNK) * (512 / CHUNK) + x / CHUNK] = true;
        }
    }
    let paved = |g: &Game| g.world.ground.iter().filter(|&&g| g == G_PAVED).count() as u32;
    // No paving yard: no road stone, nothing paved.
    assert_eq!(game.road_budget(), 0);
    run(&mut game, DAY_TICKS / 2);
    assert_eq!((paved(&game), game.stone), (0, 100), "no paving yard, no stone roads");
    let yard = game.place_built(pose(Kind::PavingYard, 300.0, 160.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.road_budget(), ROAD_BUDGET as u32, "a new yard's road stone");
    assert_eq!(game.apply(Command::Roads(game.hall.unwrap(), 10)), Err("NOT A PAVING YARD"));
    assert!(game.apply(Command::Roads(yard, 200)).is_ok());
    assert_eq!(game.road_budget(), ROAD_BUDGET_MAX as u32, "the budget goes no higher than its most");
    game.apply(Command::Roads(yard, 10)).unwrap();
    run(&mut game, DAY_TICKS);
    let day_one = paved(&game);
    assert!(day_one > 0, "the path should be paved");
    // (The day's run spans a dawn: two days' road stone.)
    let used = 100 - game.stone;
    assert!(used <= 2 * 10, "no more than the day's road stone is taken ({used})");
    // (A step lays its pixel and up to 8 packed ones beside it at once, so
    // a load's last stone may lay up to 8 more.)
    let loads = used.div_ceil(STONE_CARRY as u32) + 1;
    assert!(day_one <= used * PAVE_PX + 8 * loads, "a stone paves PAVE_PX pixels ({day_one} px of {used} stone)");
    // The yard's record of its stone used (the owner, 2026-12-01): every stone taken, by the day.
    let today = game.paved_by_yard()[0].1;
    assert_eq!(game.buildings[yard as usize].as_ref().unwrap().paved_days.iter().sum::<u32>() + today, used, "the yard's record holds the stone used");
    let i = game.world.ground.iter().position(|&g| g == G_PAVED).unwrap();
    assert_eq!(game.world.pace_at(i), PAVED_PACE);
    // No road stone: nothing more is paved.
    game.apply(Command::Roads(yard, 0)).unwrap();
    run(&mut game, 2 * DAY_TICKS);
    assert!(paved(&game) <= day_one + 2 * PAVE_PX * STONE_CARRY as u32, "with no road stone, paving stops ({} px)", paved(&game));
    // Two yards: the day's stone fills the first's slider, then the second's.
    game.apply(Command::Roads(yard, 10)).unwrap();
    let second = game.place_built(pose(Kind::PavingYard, 360.0, 160.0, 0.0, 1.0)).unwrap();
    game.paved_today = 15;
    assert_eq!(game.paved_by_yard(), vec![(yard, 10), (second, 5)]);
}

/// Soldiers better their kit from a store close by, while none of the dead
/// are near (owner, 2026-11-22): swordsmen posted by an armory walk over for
/// its mail - one in leather hands that in - and a tower's crew for leather
/// and for iron-headed arrows in place of their wooden ones. Not with the
/// dead in sight, and not from a store further off than KIT_REACH.
#[test]
fn soldiers_better_their_kit_from_a_store_close_by() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    use ashenfort::sim::war::{Duty, Order};
    let (mut game, id) = posted_company(81, |_| {});
    // (The swordsmen's garrison gathers no leather or arrows here, as before
    // 2026-11-26: one garrison for both since, it drew the armory's off
    // before the crew came for them.)
    let g = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Garrison)).unwrap() as u16;
    for c in [Cargo::LeatherArmour, Cargo::Arrows] {
        game.apply(Command::Flow(g, c, Flow::Keep)).unwrap();
    }
    let armory = game.place_built(pose(Kind::Armory, 1700.0, 1024.0, 0.0, 1.0)).unwrap();
    let tower = game.place_built(pose(Kind::Tower, 1700.0, 1200.0, 0.0, 1.0)).unwrap();
    game.put(tower, Cargo::Bows, 4);
    game.put(tower, Cargo::WoodArrows, 20);
    game.apply(Command::Hire(tower, 4, Arm::Bow)).unwrap();
    game.apply(Command::Order(id, Order::Hold)).unwrap();
    let post = (1700.0, 950.0);
    game.apply(Command::Move(id, post)).unwrap();
    // One of the dead stands in sight of the post, out of reach (held there).
    game.skeletons.push(Skeleton { id: 0, x: 1700.0, y: 690.0, hp: 200, wait: u16::MAX, prey: Prey::None, reached: false, aim: u16::MAX, look: (0.0, 0.0), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    let swordsmen = |game: &Game| game.soldiers.iter().filter(|s| s.company == id).map(|s| s.armour).collect::<Vec<u8>>();
    let at_post = |game: &Game, post: (f32, f32)| game.soldiers.iter().filter(|s| s.company == id).all(|s| (s.x - post.0).hypot(s.y - post.1) < 60.0);
    assert!((0..2 * DAY_TICKS).any(|_| {
        game.tick();
        at_post(&game, post) && game.soldiers.iter().filter(|s| s.garrison == tower && s.duty == Duty::Garrison).count() == 4
    }));
    // (Stocked only now, or they took it on the march out.)
    game.put(armory, Cargo::Mail, 40);
    game.put(armory, Cargo::LeatherArmour, 10);
    for _ in 0..2 * RECRUIT_TICKS {
        game.tick();
        (game.skeletons[0].x, game.skeletons[0].y) = (1700.0, 690.0);
    }
    assert_eq!(swordsmen(&game), [0; 10], "nobody goes for mail with the dead in sight");
    assert!(game.soldiers.iter().filter(|s| s.garrison == tower).all(|s| (s.arrows, s.iron_arrows) == (60, 0)), "the crew's quivers full of wooden arrows");
    // The dead gone: over to the armory, and back.
    game.skeletons.clear();
    game.put(armory, Cargo::Arrows, 40);
    game.soldiers.iter_mut().find(|s| s.company == id).unwrap().armour = 1;
    run(&mut game, 2 * RECRUIT_TICKS as u32);
    assert_eq!(swordsmen(&game), [2; 10], "all in mail from the armory beside their post");
    assert!(game.soldiers.iter().filter(|s| s.garrison == tower).all(|s| (s.armour, s.arrows, s.iron_arrows, s.duty) == (1, 60, 60, Duty::Garrison)), "the crew in leather, with iron-headed arrows, back on the tower");
    assert_eq!(game.stock(Cargo::LeatherArmour), 10 - 4 + 1, "four pieces of leather worn, one handed in");
    assert!(game.soldiers.iter().all(|s| s.duty != Duty::Refill), "and everyone back in their place");
    // Posted far from any store, they go for nothing.
    let far = (1700.0, 400.0);
    game.apply(Command::Move(id, far)).unwrap();
    assert!((0..DAY_TICKS).any(|_| {
        game.tick();
        at_post(&game, far)
    }));
    game.soldiers.iter_mut().filter(|s| s.company == id).for_each(|s| s.armour = 0);
    run(&mut game, 2 * RECRUIT_TICKS as u32);
    assert_eq!(swordsmen(&game), [0; 10], "none walks 600 px for mail");
}

/// Villagers found a hauler where the most industry jobs are, never within
/// LOGISTICS_SPACING of another hauler, and none at all where every spot
/// is that close (the owner, 2026-11-22: six went up a building apart).
#[test]
fn a_hauler_goes_by_the_most_industry_away_from_other_haulers() {
    let hall = (256.0, 470.0);
    let town = |clusters: &[((f32, f32), usize)]| {
        let mut game = bare_game(47);
        // (Nobody new comes: newcomers stream in every day since 2026-11-26.)
        game.settlers_due = -1_000.0;
        game.locks_off = true;
        game.place_built(pose(Kind::TownHall, hall.0, hall.1, 0.0, -1.0)).unwrap();
        game.plan_by_hall();
        // (Set for the 50 settlers a town hall brought till 2026-11-26.)
        game.add_settlers(50 - START_SETTLERS);
        for &((x, y), n) in clusters {
            for k in 0..n {
                game.place_built(pose(Kind::Carpenter, x - 45.0 + (k % 2) as f32 * 60.0, y - 25.0 + (k / 2) as f32 * 50.0, 0.0, 1.0)).unwrap();
            }
        }
        run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
        game
    };
    let haulers = |game: &Game| game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Logistics).map(|b| (b.pose.x, b.pose.y)).collect::<Vec<_>>();
    let (big, small) = ((125.0, 110.0), (400.0, 330.0));
    let mut game = town(&[(big, 4), (small, 2)]);
    assert!(game.found_logistics(hall), "a hauler founded");
    let first = haulers(&game)[0];
    assert!((first.0 - big.0).hypot(first.1 - big.1) < LOGISTICS_GATHER, "by the four workshops, not the two: {first:?}");
    assert!(game.found_logistics(hall), "a second hauler founded");
    let second = *haulers(&game).iter().find(|&&p| p != first).unwrap();
    assert!((second.0 - first.0).hypot(second.1 - first.1) >= LOGISTICS_SPACING, "away from the first: {first:?} {second:?}");
    assert!((second.0 - small.0).hypot(second.1 - small.1) < LOGISTICS_GATHER, "by the other workshops: {second:?}");
    assert!(!game.found_logistics(hall), "no spot far enough from both: none founded");
}

/// A hauler goes with a side along a road where it can (the owner,
/// 2026-11-24): by the same workshops, a worn road running past them, it is
/// set down with a side on the road.
#[test]
fn a_hauler_goes_beside_a_road() {
    let hall = (256.0, 470.0);
    let mut game = bare_game(47);
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, hall.0, hall.1, 0.0, -1.0)).unwrap();
    game.plan_by_hall();
    for k in 0..4 {
        game.place_built(pose(Kind::Carpenter, 80.0 + (k % 2) as f32 * 60.0, 85.0 + (k / 2) as f32 * 50.0, 0.0, 1.0)).unwrap();
    }
    // A road worn in, east to west below the workshops.
    let n = game.world.size;
    for y in 214..220 {
        for x in 20..400 {
            game.world.wear[y * n + x] = 255;
        }
    }
    run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) as u32);
    assert!(game.found_logistics(hall), "a hauler founded");
    let b = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Logistics).unwrap();
    assert!(game.road_sides(&b.pose) >= 1, "a side along the road: {:?}", (b.pose.x, b.pose.y, b.pose.dx, b.pose.dy));
}

/// A town for the planners' tests: a hall on open ground (its two yards
/// with it), a town planner beside it (`Game::plan_by_hall`) with its build
/// area as wide as said, people, food and wood - and nothing built by the
/// villagers yet. The planner.
fn planned_town(area: u8) -> (Game, u16) {
    let mut game = Game::with_world(World::blank(1024), 45);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 300.0, 512.0, 1.0, 0.0)).unwrap();
    let planner = game.plan_by_hall().unwrap();
    game.apply(Command::Zone(planner, 0, area)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 600);
    (game, planner)
}

/// Where a building stands.
fn at(game: &Game, i: u16) -> (f32, f32) {
    let b = game.buildings[i as usize].as_ref().unwrap();
    (b.pose.x, b.pose.y)
}

/// The villagers mark out buildings of their own only inside a town
/// planner's build area (the owner, 2026-11-23: they built across the
/// world and beyond the walls; since 2026-11-27 the hall has none): with
/// it drawn in to a tenth, nothing of theirs stands further out; with it
/// at nothing, or with no planner, they build nothing at all. The player
/// builds where the player likes.
#[test]
fn villagers_build_only_inside_the_build_area() {
    let (mut game, planner) = planned_town(10);
    let centre = at(&game, planner);
    let reach = PLAN_REACH / 10.0;
    let hall = game.hall.unwrap();
    assert!(game.apply(Command::Zone(hall, 0, 50)).is_err() && game.apply(Command::AutoBuild(hall, true)).is_err(), "the hall plans nothing");
    game.autonomy = true;
    run(&mut game, 6 * DAY_TICKS);
    // (The tents the homeless pitch are no buildings of the planners': they
    // go where they go, and come down again.)
    let planned = |game: &Game| game.buildings.iter().flatten().filter(|b| !matches!(b.kind(), Kind::Tent | Kind::CampFire)).map(|b| (b.kind(), b.pose.x, b.pose.y)).collect::<Vec<_>>();
    let out = |b: &(Kind, f32, f32)| (b.1 - centre.0).hypot(b.2 - centre.1);
    let built = planned(&game);
    assert!(built.len() >= 4 + 4, "the villagers build inside the area ({} buildings)", built.len());
    let furthest = built.iter().max_by(|a, b| out(a).total_cmp(&out(b))).unwrap();
    assert!(out(furthest) <= reach, "nothing outside the build area: a {} {:.0} px out, the area {reach} px", furthest.0.name(), out(furthest));
    // The player's own, far outside it.
    game.place(pose(Kind::Farm, 800.0, 512.0, 0.0, 1.0)).expect("the player builds anywhere");

    let (mut game, _) = planned_town(0);
    game.autonomy = true;
    run(&mut game, 6 * DAY_TICKS);
    assert_eq!(planned(&game).len(), 4, "with no build area the villagers mark out nothing: {:?}", planned(&game));
    // No planner at all: the hall alone plans nothing.
    let mut game = Game::with_world(World::blank(1024), 45);
    game.place_built(pose(Kind::TownHall, 300.0, 512.0, 1.0, 0.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 600);
    run(&mut game, 6 * DAY_TICKS);
    assert_eq!(planned(&game).len(), 3, "with the hall alone the villagers mark out nothing: {:?}", planned(&game));
}

/// A town planner has a build area of its own, a clerk, and zones: the
/// planners take turns at each zone as often as their weights say, and a
/// building of a zone goes only to the area of the one whose turn it is.
/// With homes at nothing round the first (by the hall), the houses go up
/// round the second.
#[test]
fn a_town_planner_takes_the_zones_it_is_given() {
    let (mut game, hall) = planned_town(10);
    let near = at(&game, hall);
    let planner = game.place_built(pose(Kind::TownPlanner, 700.0, 512.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Zone(planner, 0, 10)).unwrap();
    assert!(game.apply(Command::Zone(1, 0, 50)).is_err(), "only a planner has a build area to set");
    // Each area its own; the ground between them nobody's.
    assert_eq!(game.planner_at(near.0, near.1 + 10.0), Some(hall));
    assert_eq!(game.planner_at(690.0, 560.0), Some(planner));
    assert_eq!(game.planner_at(500.0, 512.0), None, "between the areas");
    let house = pose(Kind::House, 700.0, 580.0, 0.0, 1.0);
    let turns = |game: &mut Game| {
        let mut got = [0u32; 2];
        for tick in 0..1000 {
            game.clock.tick = 53 + tick * 100;
            let turn = game.zone_turn(ashenfort::sim::building::Zone::Homes);
            got[0] += (turn == Some(hall)) as u32;
            got[1] += (turn == Some(planner)) as u32;
            assert_eq!(game.zoned(&house), turn == Some(planner), "a house by the planner only on its turn");
        }
        game.clock.tick = 0;
        got
    };
    let even = turns(&mut game);
    assert!(even[0] + even[1] == 1000 && even[0].abs_diff(even[1]) < 150, "weights alike, turns alike: {even:?}");
    game.apply(Command::Zone(hall, 1, 25)).unwrap();
    let quarter = turns(&mut game);
    assert!((150..250).contains(&quarter[0]), "the first at a quarter of the second's weight: a fifth of the turns ({quarter:?})");
    game.apply(Command::Zone(hall, 1, 0)).unwrap();
    assert_eq!(turns(&mut game), [0, 1000], "homes at nothing round the first: every turn the second's");
    // (A tower is of no zone: anywhere inside an area, nowhere outside.)
    assert!(game.zoned(&pose(Kind::Tower, near.0, near.1 + 40.0, 0.0, 1.0)) && !game.zoned(&pose(Kind::Tower, 500.0, 512.0, 0.0, 1.0)));

    game.autonomy = true;
    run(&mut game, 6 * DAY_TICKS);
    // (But a farm's own house, which goes where the farm does.)
    let farms: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Farm).map(|b| (b.pose.x, b.pose.y)).collect();
    let by_farm = |h: &(f32, f32)| farms.iter().any(|f| (f.0 - h.0).hypot(f.1 - h.1) < 60.0);
    let houses: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x, b.pose.y)).filter(|h| !by_farm(h)).collect();
    assert!(houses.len() >= 2, "houses were built ({})", houses.len());
    assert!(houses.iter().all(|h| game.planner_at(h.0, h.1) == Some(planner)), "every house in the planner's area: {houses:?}");
    assert_eq!(game.buildings[planner as usize].as_ref().unwrap().workers, 1, "its one clerk");
    // (A town planner is the player's to build: the villagers found none.)
    assert_eq!(game.buildings.iter().flatten().filter(|b| b.kind() == Kind::TownPlanner).count(), 2);
}

/// The villagers mark out nothing more than PLAN_WALK of a planner's radii
/// away on foot (the owner, 2026-11-30): a spot just across a long strip
/// of water, inside the ring but a walk right round it, is refused; round
/// a short one, a bend, it is not; and on the planner's own side it is.
#[test]
fn a_planner_plans_nothing_a_long_walk_away() {
    let game_with = |water: std::ops::Range<usize>| {
        let mut world = World::blank(2048);
        for y in water {
            for x in 1100..1140 {
                world.ground[y * 2048 + x] = G_WATER;
            }
        }
        let mut game = Game::with_world(world, 7);
        game.place_built(pose(Kind::TownHall, 600.0, 1700.0, 1.0, 0.0)).unwrap();
        let planner = game.place_built(pose(Kind::TownPlanner, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
        (game, planner)
    };
    // (A tower is of no zone: only the area and the walk decide.)
    let across = pose(Kind::Tower, 1200.0, 1024.0, 0.0, 1.0);
    let near = pose(Kind::Tower, 900.0, 1024.0, 0.0, 1.0);
    let (game, planner) = game_with(200..1950);
    assert_eq!(game.planner_at(across.x, across.y), Some(planner), "across the water, inside the ring");
    assert!(!game.zoned(&across), "but some 1,700 px on foot round the water's end: refused");
    assert!(game.zoned(&near), "on the planner's own side");
    let (game, _) = game_with(700..1350);
    assert!(game.zoned(&across), "round a bend of water, some 700 px: planned");
}

/// Tools are kept at the workplace that uses them (the owner, 2026-11-23):
/// carried from the stores to a forester's, TOOLS_PER_JOB a place; the
/// work there goes faster for them; and each wears out with work there,
/// not in the store.
#[test]
fn tools_are_carried_to_the_forester_and_worn_out_there() {
    let mut world = World::blank(512);
    for y in (40..470).step_by(6) {
        for x in (360..480).step_by(6) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 8);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(200.0, 300.0), (230.0, 320.0), (280.0, 320.0), (310.0, 300.0)] {
        game.place_built(pose(Kind::House, x, y, 0.0, -1.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 330.0, 200.0, -1.0, 0.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Tools, 20);
    let keep = TOOLS_PER_JOB * game.buildings[hut as usize].as_ref().unwrap().jobs() as u32;
    let tools = |game: &Game| game.buildings[hut as usize].as_ref().unwrap().goods[Cargo::Tools as usize];
    assert_eq!(game.buildings[hut as usize].as_ref().unwrap().tool_pace(), 1.0, "no tools yet: no faster");
    assert!(!game.warns_out_of(Cargo::Tools) && game.warns_out_of(Cargo::Wood), "out of tools is not said before there is a smithy");
    game.place_built(pose(Kind::Smithy, 150.0, 200.0, 0.0, 1.0)).unwrap();
    assert!(game.warns_out_of(Cargo::Tools), "with one, it is");
    let mut ticks = 0;
    while tools(&game) < keep && ticks < DAY_TICKS {
        game.tick();
        ticks += 1;
    }
    assert_eq!(tools(&game), keep, "its tools carried to it");
    assert_eq!(game.stock(Cargo::Tools), 20 - keep, "out of the stores");
    assert!((game.buildings[hut as usize].as_ref().unwrap().tool_pace() - (1.0 + FORESTER_TOOL_BOOST)).abs() < 1e-6, "a tool a place: full pace");
    // Nearly worn: a little work wears one out, and it is gone for good.
    game.set_stock(Cargo::Tools, 0);
    let jobs = game.buildings[hut as usize].as_ref().unwrap().jobs() as u32;
    game.buildings[hut as usize].as_mut().unwrap().tool_wear = (TOOL_LIFE as f32 * WORK_SHARE * DAY_TICKS as f32) as u32 * jobs - 1;
    for _ in 0..DAY_TICKS {
        game.tick();
        if tools(&game) < keep {
            break;
        }
    }
    assert_eq!(tools(&game), keep - 1, "one worn out with work");
}

/// Tools at the workshops (the owner, 2026-11-30): at the black powder
/// maker's, cannon maker's, bomb forge, carpenter's, arrowsmith's,
/// weaponsmith's, woodwright's, smelter and brick kiln a tool for
/// every place makes the work WORKSHOP_TOOL_BOOST faster - a brick kiln with
/// its tools carried to it makes its first 20 sooner than one without.
/// The smithy makes its own; the weaver's, spinner's, leatherworker's,
/// tannery and the food trades use none; the farms keep TOOL_BOOST, the
/// mines and quarries MINE_TOOL_BOOST (2026-12-02), the foresters
/// FORESTER_TOOL_BOOST (the owner, 2026-12-01).
#[test]
fn a_workshops_tools_make_it_work_faster() {
    for kind in [Kind::Smithy, Kind::Weaver, Kind::Spinner, Kind::Leatherworker, Kind::Tannery, Kind::Bakery, Kind::Mill, Kind::Brewery] {
        assert_eq!(kind.tool_boost(), None, "{} uses no tools", kind.name());
    }
    assert_eq!(Kind::Farm.tool_boost(), Some(TOOL_BOOST), "a farm as before");
    for kind in [Kind::Mine, Kind::CoalMine, Kind::IronMine, Kind::SulphurMine, Kind::CrystalMine] {
        assert_eq!(kind.tool_boost(), Some(MINE_TOOL_BOOST), "{}'s 30%", kind.name());
    }
    assert_eq!(Kind::Woodcutter.tool_boost(), Some(FORESTER_TOOL_BOOST), "the foresters' 15%");
    for kind in [Kind::PowderMaker, Kind::CannonMaker, Kind::BombForge, Kind::Carpenter, Kind::Arrowsmith, Kind::Weaponsmith, Kind::Woodwright, Kind::Smelter, Kind::TileKiln] {
        assert_eq!(kind.tool_boost(), Some(WORKSHOP_TOOL_BOOST), "{} with tools", kind.name());
    }
    // (A brick kiln's: a potter's till it went on 2026-12-02.)
    let kiln = |tools: u32| {
        let mut game = bare_game(31);
        game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
        for x in [150.0, 180.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
        }
        let at = game.place_built(pose(Kind::TileKiln, 256.0, 330.0, 0.0, -1.0)).unwrap();
        game.add_settlers(8);
        game.set_stock(Cargo::Food, 2_000);
        // (Coal to fire with, not wood, since 2026-12-02 - kept in a yard,
        // as a town keeps it: in the hall it took the bricks' room.)
        game.place_built(pose(Kind::StorageYard, 256.0, 265.0, 0.0, 1.0)).unwrap();
        for (c, n) in [(Cargo::Clay, 300), (Cargo::Coal, 300), (Cargo::Tools, tools)] {
            game.set_stock(c, n);
        }
        // (The ticks to make 20 - short of the bricks kept in store,
        // BRICKS_LEAST, at which it stops.)
        let made = |game: &Game| game.buildings[at as usize].as_ref().unwrap().made[0];
        let mut ticks = 0;
        while made(&game) < 20 && ticks < 3 * DAY_TICKS {
            game.tick();
            ticks += 1;
        }
        (ticks, game.buildings[at as usize].as_ref().unwrap().tool_pace())
    };
    let ((plain, bare), (tooled, pace)) = (kiln(0), kiln(20));
    assert_eq!(bare, 1.0, "no tools: no faster");
    assert!((pace - (1.0 + WORKSHOP_TOOL_BOOST)).abs() < 1e-6, "a tool a place carried to it: {pace}");
    assert!((tooled as f32) < plain as f32 * 0.95, "20 made sooner with its tools: {tooled} ticks against {plain}");
}

/// A workshop keeps a day's work of what it works on (the owner,
/// 2026-11-23), and its own workers fetch it with the workshop's hand cart:
/// a cart's worth at a time, the cart brought back and parked.
#[test]
fn a_bakery_fetches_a_days_flour_with_its_own_cart() {
    let mut game = bare_game(21);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let bakery = game.place_built(pose(Kind::Bakery, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Flour, 400);
    game.set_stock(Cargo::Coal, 100);
    game.buildings[bakery as usize].as_mut().unwrap().goods[Cargo::Carts as usize] = 1;
    // Two bakers, 2 flour a batch of BAKE_TICKS, WORK_SHARE of a day.
    let day = (2 * 2 * (WORK_SHARE * DAY_TICKS as f32) as u32).div_ceil(BAKE_TICKS);
    assert_eq!(game.input_target(bakery), day.min(255), "a day's flour");
    let (mut carted, mut most) = (false, 0);
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
        carted |= game.npcs.iter().any(|n| n.job == bakery && n.cart == 1 && n.cargo == Cargo::Flour && n.carry as u32 > CARRY_MAX as u32);
        most = most.max(game.buildings[bakery as usize].as_ref().unwrap().input as u32);
    }
    assert!(carted, "a baker brings more than a load at once, with the cart");
    // (And what its two bakers had in hand as the haulers' loads came in.)
    assert!(most > CARRY_MAX as u32 && most <= day + 2 * CARRY_MAX as u32, "more than a load kept, about a day's: {most} of {day}");
    let b = game.buildings[bakery as usize].as_ref().unwrap();
    assert!(b.goods[Cargo::Carts as usize] == 1 || b.cart_away, "the cart is the bakery's still");
}

/// Scarce iron goes to tools first, and the smiths do not multiply on it
/// (the owner, 2026-11-23; `dokumentation/smiths-plan.md`, phase 2). Iron
/// the tools still want is not the weaponsmith's; a smith counts the metal
/// on its own shelf and in the stores, not another smith's; swords before
/// mail; an arrowsmith on wooden arrows is brought no iron; and another
/// weaponsmith or smelter is wanted only while those that stand have metal
/// or ore to work on.
#[test]
fn scarce_iron_goes_to_tools_first_and_smiths_do_not_multiply() {
    let mut game = bare_game(23);
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    // A forester's four places want eight tools; the smithy has no iron yet.
    game.place_built(pose(Kind::Woodcutter, 430.0, 200.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Smithy, 256.0, 330.0, 0.0, -1.0)).unwrap();
    let first = game.place_built(pose(Kind::Weaponsmith, 110.0, 330.0, 0.0, -1.0)).unwrap();
    let second = game.place_built(pose(Kind::Weaponsmith, 110.0, 430.0, 0.0, -1.0)).unwrap();
    let fletcher = game.place_built(pose(Kind::Arrowsmith, 400.0, 330.0, 0.0, -1.0)).unwrap();
    let smelter = game.place_built(pose(Kind::Smelter, 400.0, 440.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::Garrison, 110.0, 90.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Garrison, 400.0, 80.0, 0.0, 1.0)).unwrap();
    for i in [first, second, smelter] {
        let b = game.buildings[i as usize].as_mut().unwrap();
        b.workers = b.jobs();
    }
    // (Shields enough, and bows enough for armour to be made at all; and
    // leather, mail's since 2026-12-02, so the mail counts as short.)
    for (c, n) in [(Cargo::Wood, 400), (Cargo::Coal, 100), (Cargo::Shields, 30), (Cargo::Bows, 10), (Cargo::Leather, 4)] {
        game.set_stock(c, n);
    }
    // The reserve goes by the people: the floor in an empty town, a tenth
    // of them - of the garrison's 60 free places - in a town of some 250.
    game.tick();
    let swords = |game: &Game| game.arm_wants(Kind::Weaponsmith).iter().find(|w| w.0 == Cargo::Swords).unwrap().1;
    assert_eq!(swords(&game), ARMS_FLOOR, "the floor with nobody about");
    game.add_settlers(200);
    game.tick();
    let people = game.npcs.len() as u32;
    assert!((201..300).contains(&people) && swords(&game) == people / 10, "a sword kept for every tenth of {people} villagers: {}", swords(&game));
    let next = |game: &Game, i: u16| game.smithing_at(game.buildings[i as usize].as_ref().unwrap());
    // Tools first: of the ingots, an ingot for every two tools the places
    // want are the smithy's - the forester's eight, and since 2026-11-30
    // the smiths' and the smelter's - and one more is to spare.
    let tools: u32 = game.buildings.iter().flatten().filter(|b| b.kind().uses_tools()).map(|b| TOOLS_PER_JOB * b.jobs() as u32).sum();
    let kept = tools.div_ceil(2);
    game.set_stock(Cargo::Iron, kept + 1);
    assert_eq!((game.tools_iron(), game.iron_spare()), (kept, 1), "the iron kept for tools");
    assert_eq!(next(&game, first), None, "no sword of the iron kept for tools");
    game.set_stock(Cargo::Iron, 20);
    assert_eq!(next(&game, first), Some(Cargo::Swords), "a sword of iron to spare");
    // A smith's own shelf, not another's.
    game.set_stock(Cargo::Iron, 0);
    {
        let b = game.buildings[first as usize].as_mut().unwrap();
        (b.goods[Cargo::Iron as usize], b.goods[Cargo::Coal as usize]) = (4, 2);
    }
    assert_eq!((next(&game, first), next(&game, second)), (Some(Cargo::Swords), None), "only the smith with the iron has a sword to make");
    // Swords before mail, though the mail is further short.
    game.set_stock(Cargo::Swords, 15);
    assert_eq!(next(&game, first), Some(Cargo::Swords), "swords before mail");
    game.set_stock(Cargo::Swords, 0);
    // Iron is brought only for what is made.
    let brought = |game: &Game, i: u16| game.supplies_at(i, game.buildings[i as usize].as_ref().unwrap()).iter().any(|&(c, _)| c == Cargo::Iron);
    assert!(matches!(next(&game, fletcher), Some(Cargo::Bows | Cargo::WoodArrows)), "bows or wooden arrows with no iron to spare");
    assert!(brought(&game, first) && !brought(&game, fletcher) && !brought(&game, second), "iron for the swords, none for wooden arrows or a smith with nothing to make");
    // No iron to spare, no ore: neither another weaponsmith nor another smelter.
    let plan = game.plan_short();
    assert!(!plan.contains(&Kind::Weaponsmith) && !plan.contains(&Kind::Smelter), "none founded to stand by: {:?}", plan.iter().map(|k| k.name()).collect::<Vec<_>>());
    // Ore to smelt, and iron to spare: another of each.
    game.set_stock(Cargo::IronOre, 40);
    assert!(game.plan_short().contains(&Kind::Smelter), "another smelter with ore for all");
    game.set_stock(Cargo::Iron, 30);
    assert!(game.plan_short().contains(&Kind::Weaponsmith), "another weaponsmith with iron for all");
    // But no more than one for every PEOPLE_PER_WEAPONSMITH: a third is the last.
    let third = game.place_built(pose(Kind::Weaponsmith, 110.0, 230.0, 0.0, -1.0)).unwrap();
    let b = game.buildings[third as usize].as_mut().unwrap();
    b.workers = b.jobs();
    game.tick();
    assert!(!game.plan_short().contains(&Kind::Weaponsmith), "three weaponsmiths are enough for {people} people");
}

/// With every store full of what a workshop made, it waits on the shelf -
/// none is carried to the hall and lost (the owner, 2026-11-23).
#[test]
fn made_goods_wait_on_the_shelf_while_no_store_has_room() {
    let mut game = bare_game(22);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let smith = game.place_built(pose(Kind::Weaponsmith, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 1_000);
    let stores: Vec<u16> = (0..game.buildings.len() as u16).filter(|&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.kind().is_store())).collect();
    for &s in &stores {
        game.put(s, Cargo::Swords, 100_000);
    }
    let full = game.stock(Cargo::Swords);
    assert!(full > 0, "the stores keep swords");
    {
        let b = game.buildings[smith as usize].as_mut().unwrap();
        (b.making, b.stored) = (Cargo::Swords, 15);
    }
    for _ in 0..DAY_TICKS {
        game.tick();
    }
    assert_eq!(game.buildings[smith as usize].as_ref().unwrap().stored, 15, "the swords wait on the shelf");
    assert_eq!(game.stock(Cargo::Swords), full, "none lost or squeezed in");
    assert!(game.npcs.iter().all(|n| n.cargo != Cargo::Swords || n.carry == 0), "nobody carries them about");
}

/// The dead spread out (the owner, 2026-11-23: so the player sees how many
/// are coming): sixteen risen on one spot walk in on the town hall apart
/// from one another, a band wide; and their steps wear the ground where
/// they went, a band of it, not a line.
#[test]
fn the_dead_spread_out_and_wear_a_wide_way() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = bare_game(81);
    game.place_built(pose(Kind::TownHall, 256.0, 440.0, 0.0, -1.0)).unwrap();
    // On until the dead's way in is known.
    run(&mut game, FAR_REFRESH_TICKS as u32 + FAR_INSTALL_DELAY as u32 + 20);
    assert!(game.dead_far.is_some());
    for k in 0..16 {
        game.skeletons.push(Skeleton::new(k, 256.0, 80.0, DeadKind::Skeleton));
    }
    let at = |game: &Game| game.skeletons.iter().map(|s| (s.x, s.y)).collect::<Vec<(f32, f32)>>();
    let closest = |at: &[(f32, f32)]| at.iter().enumerate().flat_map(|(i, a)| at[i + 1..].iter().map(move |b| (a.0 - b.0).hypot(a.1 - b.1))).fold(f32::MAX, f32::min);
    // On the way in.
    run(&mut game, 250);
    let on_way = at(&game);
    assert_eq!(on_way.len(), 16);
    assert!(on_way.iter().all(|p| p.1 < 360.0), "still on the way: {on_way:?}");
    assert!(closest(&on_way) > 3.0, "none on top of another on the way: the closest two {:.1} px apart", closest(&on_way));
    let (lo, hi) = on_way.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
    // (Wider than they keep apart: a band. 15 px when they kept 12 apart.)
    assert!(hi - lo > DEAD_SPREAD, "a band {:.0} px wide, not single file", hi - lo);
    // Come up against the town hall, round it, apart.
    run(&mut game, 400);
    assert!(closest(&at(&game)) > 2.0, "none on top of another at the hall: {:?}", at(&game));
    // Across their way, half way in: worn ground a band wide.
    let w = &game.world;
    let worn = (150..362).filter(|&x| (150..170).any(|y| w.wear[w.idx(x, y)] > 0)).count();
    assert!(worn >= 10, "the ground worn {worn} px across");
}

/// A giant tramples every tree in its way (the owner, 2026-11-23): walking
/// in through a band of forest it leaves a cut - each tree whose crown came
/// within GIANT_TRAMPLE of its feet down, its trunk lying - while the trees
/// off its way stand.
#[test]
fn a_giant_tramples_the_trees_in_its_way() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut world = World::blank(512);
    let mut planted = Vec::new();
    // (A tree to each square of the tree map: one planted in a square
    // takes the place of the one there.)
    for y in (180 / TREE_CELL..230 / TREE_CELL).map(|c| c * TREE_CELL + TREE_CELL / 2) {
        for x in (0..512 / TREE_CELL).map(|c| c * TREE_CELL + TREE_CELL / 2) {
            world.plant(x as f32, y as f32, 3.0);
            planted.push((x, y));
        }
    }
    let mut game = Game::with_world(world, 82);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 440.0, 0.0, -1.0)).unwrap();
    run(&mut game, FAR_REFRESH_TICKS as u32 + FAR_INSTALL_DELAY as u32 + 20);
    let cols = 512usize.div_ceil(TREE_CELL);
    // (Those standing when the giant comes: not every one planted is.)
    let planted: Vec<(usize, usize)> = planted.into_iter().filter(|&(x, y)| game.world.standing((y / TREE_CELL) * cols + x / TREE_CELL).is_some()).collect();
    let before = planted.len();
    assert!(before > 900, "a forest planted ({before} trees)");
    game.skeletons.push(Skeleton::new(0, 256.0, 100.0, DeadKind::Giant));
    let mut walked = Vec::new();
    for _ in 0..3000 {
        game.tick();
        let Some(g) = game.skeletons.first() else { break };
        walked.push((g.x, g.y));
        if g.y > 250.0 {
            break;
        }
    }
    assert!(walked.last().is_some_and(|p| p.1 > 250.0), "through the forest: at {:?}", walked.last());
    let w = &game.world;
    let near_way = |x: f32, y: f32, r: f32| walked.iter().any(|p| (p.0 - x).hypot(p.1 - y) < r);
    let cols = w.size.div_ceil(TREE_CELL);
    let cell = |x: usize, y: usize| (y / TREE_CELL) * cols + x / TREE_CELL;
    let (mut down, mut off, mut off_standing) = (0, 0, 0);
    for &(x, y) in &planted {
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        if near_way(cx, cy, 3.0 + GIANT_TRAMPLE - 0.5) {
            assert!(w.standing(cell(x, y)).is_none(), "the tree at {x},{y} by its way is down");
            assert!(w.trunk(cell(x, y)).is_some(), "its trunk lying at {x},{y}");
            down += 1;
        } else if !near_way(cx, cy, 3.0 + GIANT_TRAMPLE + 12.0) {
            off += 1;
            off_standing += w.standing(cell(x, y)).is_some() as u32;
        }
    }
    assert!(down >= 5, "a cut through the forest: {down} trees down");
    // (The forest lives its own life meanwhile: a tree here and there may
    // die of itself.)
    assert!(off_standing * 100 >= off * 98, "the trees off its way stand: {off_standing} of {off}");
    assert!(walked.iter().filter(|p| (180.0..230.0).contains(&p.1)).all(|p| w.canopy[w.idx(p.0 as usize, p.1 as usize)] == 0), "no leaves left under its feet");
}

/// A company that comes back near a camp it left moves into it again (the
/// owner, 2026-11-23): the same kitchen tent, what it held still in it, the
/// tents pitched again where they stood. Left for a camp elsewhere, the old
/// kitchen tent's goods go to the new camp's.
#[test]
fn a_company_moves_back_into_its_old_camp() {
    let (mut game, c) = posted_company(98, |_| {});
    to_midnight(&mut game);
    let centre = game.war_camps[0].centre;
    let kitchen = game.war_camps[0].built(Kind::FieldCamp).next().expect("a kitchen tent");
    game.put(kitchen, Cargo::Arrows, CAMP_ARROWS);
    // Called home, then out to the same post again.
    game.apply(Command::Home(c)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    assert!(game.camp_of(c).is_none(), "left behind");
    assert!(game.buildings[kitchen as usize].is_some(), "its kitchen tent still stands");
    let held = game.buildings[kitchen as usize].as_ref().unwrap().goods[Cargo::Arrows as usize];
    assert_eq!(held, CAMP_ARROWS, "with what it held");
    game.apply(Command::Move(c, (900.0, 1024.0))).unwrap();
    to_midnight(&mut game);
    let ci = game.camp_of(c).expect("in camp again");
    assert_eq!(game.war_camps[ci].centre, centre, "the old camp, not a new one");
    assert_eq!(game.war_camps.len(), 1, "no second camp");
    assert_eq!(game.war_camps[ci].built(Kind::FieldCamp).next(), Some(kitchen), "the same kitchen tent");
    assert!(game.war_camps[ci].pitched() && game.war_camps[ci].standing(), "its tents up again");
    // Off to a post far away: a new camp there, the old one's arrows carried to it.
    game.apply(Command::Move(c, (900.0, 1500.0))).unwrap();
    for _ in 0..4 {
        to_midnight(&mut game);
    }
    let ci = game.camp_of(c).expect("a camp at the new post");
    assert!(game.war_camps[ci].centre != centre, "a new camp");
    assert_eq!(game.buildings[kitchen as usize].as_ref().map_or(0, |b| b.goods[Cargo::Arrows as usize]), 0, "the old kitchen tent's arrows gone from it");
    let new = game.war_camps[ci].built(Kind::FieldCamp).next().expect("its kitchen tent");
    assert!(game.buildings[new as usize].as_ref().unwrap().goods[Cargo::Arrows as usize] > 0, "the arrows carried to the new camp");
}

/// A town for the villagers' bows: a hall, houses, an armory with bows and
/// sheaves of arrows in it, and grown villagers - with a bowmen's garrison
/// or not.
fn bow_town(seed: u64, bows: u32, sheaves: u32, garrison: bool) -> (Game, u16) {
    let mut game = bare_game(seed);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 300.0, 0.0, -1.0)).unwrap();
    }
    let armory = game.place_built(pose(Kind::Armory, 256.0, 330.0, 0.0, -1.0)).unwrap();
    if garrison {
        game.place_built(pose(Kind::Garrison, 420.0, 200.0, -1.0, 0.0)).unwrap();
    }
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 2_000);
    game.put(armory, Cargo::Bows, bows);
    game.put(armory, Cargo::Arrows, sheaves);
    (game, armory)
}

/// Villagers take up bows (the owner, 2026-11-23): with bows to spare -
/// more than the garrisons' reserve wants, and the town hall's (ten for a
/// company of its bowmen, since 2026-12-07) - grown villagers each fetch one
/// and VILLAGER_ARROWS arrows from the armory, a sheaf arming two; with
/// none to spare, the garrison's reserve wanting them all, they take none.
#[test]
fn villagers_fetch_spare_bows_and_arrows() {
    let (mut game, _) = bow_town(91, 14, 4, false);
    assert_eq!(game.spare_bows(), 4, "no garrison: every bow over the hall's ten spare");
    run(&mut game, 2 * DAY_TICKS);
    let armed: Vec<(u8, u8)> = game.npcs.iter().filter(|n| n.bow).map(|n| (n.arrows, n.iron_arrows)).collect();
    assert_eq!(armed.len(), 4, "a bow each for four of them: {armed:?}");
    assert!(armed.iter().all(|&a| a == (VILLAGER_ARROWS, VILLAGER_ARROWS)), "each with ten iron-headed arrows: {armed:?}");
    assert_eq!(game.stock(Cargo::Bows), 10, "the four spare bows taken, the hall's ten left");
    assert_eq!(game.stock(Cargo::Arrows), 2, "two sheaves opened, each arming two");
    assert!(game.half_sheaves.is_empty(), "no half sheaf left over");
    assert!(game.npcs.iter().filter(|n| n.bow).all(|n| n.job != game.hall.unwrap()), "none of the town's guard");

    // A bowmen's garrison wants a reserve of ten: four bows are none to spare.
    let (mut game, _) = bow_town(92, 4, 4, true);
    assert_eq!(game.spare_bows(), 0, "the garrison's reserve wants them");
    run(&mut game, 2 * DAY_TICKS);
    assert!(game.npcs.iter().all(|n| !n.bow), "no villager takes one");
}

/// A villager with a bow stands and shoots at one of the dead within
/// BOW_RANGE till it is down, then goes on; out of arrows with the dead
/// still coming, runs for shelter as anyone does; and with arrows left but
/// one of the dead come within VILLAGER_RUN, runs too (the owner,
/// 2026-11-23) - and is not struck down where they stood.
#[test]
fn a_villager_shoots_the_dead_then_goes_on() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::npc::State;
    // (arrows, the skeleton's blows to fell, how far off it rises: the last
    // within its sight of them, so it comes straight on)
    // (Seed 97 for the two arrows since 2026-11-29: 94 picked one on the
    // hall's new barn's doorstep, shooting at the dead while it was still
    // rising - both arrows landed where it had been.)
    for (seed, arrows, hp, off) in [(93u64, VILLAGER_ARROWS, 1u8, 80.0), (97, 2, 50, 80.0), (96, VILLAGER_ARROWS, 200, 44.0)] {
        let (mut game, _) = bow_town(seed, 0, 0, false);
        game.clock.tick = DAY_TICKS as u64 * 2 / 5;
        run(&mut game, 50);
        let i = game.npcs.iter().position(|n| n.visible() && n.adult(game.clock.day()) && n.job != game.hall.unwrap()).expect("a villager about");
        let id = game.npcs[i].id;
        let (x, y) = (game.npcs[i].x, game.npcs[i].y);
        (game.npcs[i].bow, game.npcs[i].arrows, game.npcs[i].iron_arrows) = (true, arrows, arrows);
        let mut dead = Skeleton::new(0, x + off, y - off / 4.0, DeadKind::Skeleton);
        dead.hp = hp;
        game.skeletons.push(dead);
        let me = |game: &Game| game.npcs.iter().find(|n| n.id == id).map(|n| (n.state, n.arrows));
        let shot = (0..60).any(|_| {
            game.tick();
            me(&game).is_some_and(|(s, _)| s == State::Shoot)
        });
        assert!(shot, "stands to shoot");
        let (mut fled, mut closest) = (false, f32::MAX);
        for _ in 0..1500 {
            game.tick();
            let Some((state, _)) = me(&game) else { break };
            if state == State::Shoot {
                let n = game.npcs.iter().find(|n| n.id == id).unwrap();
                closest = closest.min(game.skeletons.iter().map(|d| (d.x - n.x).hypot(d.y - n.y)).fold(f32::MAX, f32::min));
            }
            fled |= matches!(state, State::Flee | State::Hide);
            if game.skeletons.is_empty() || fled {
                break;
            }
        }
        assert!(closest >= VILLAGER_RUN - 1.0, "never shooting with one of the dead closer than VILLAGER_RUN: {closest:.1}");
        let (state, left) = me(&game).expect("still alive");
        if hp == 1 {
            assert!(game.skeletons.is_empty() && game.slain == 1, "the one brought down");
            assert!(left < arrows && left > 0, "with some of the arrows: {left} left");
            game.tick();
            assert!(me(&game).is_some_and(|(s, _)| s != State::Shoot), "and back to what they were doing: {state:?}");
        } else if arrows == 2 {
            assert_eq!(left, 0, "both arrows shot");
            // (The last arrow may still be in the air as they run.)
            for _ in 0..60 {
                if game.arrows_flying.is_empty() {
                    break;
                }
                game.tick();
            }
            // (Off to shelter as it comes on - or it has turned to a
            // building near it and tears at that, since 2026-11-29.)
            assert!((fled || game.skeletons[0].lured.is_some()) && game.skeletons[0].hp < hp, "the dead struck, then off to shelter as it comes on");
        } else {
            assert!(fled && left > 0 && left < arrows, "shot at it, then off to shelter with {left} arrows left as it came close");
        }
    }
}

/// Bows made for the villagers (the owner, 2026-11-23: after the
/// garrisons): with no garrison wanting any, an arrowsmith's makes a bow for
/// every grown villager and wooden arrows for them (no iron in store), and
/// they fetch them from its shelf.
#[test]
fn an_arrowsmith_arms_the_villagers() {
    let (mut game, _) = bow_town(95, 0, 0, false);
    let fletcher = game.place_built(pose(Kind::Arrowsmith, 256.0, 120.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Wood, 400);
    run(&mut game, 6 * DAY_TICKS);
    let day = game.clock.day();
    let hall = game.hall.unwrap();
    let due: Vec<_> = game.npcs.iter().filter(|n| n.adult(day) && !n.guest && n.home != ashenfort::sim::building::NONE && n.job != hall).collect();
    let armed = due.iter().filter(|n| n.bow && n.arrows == VILLAGER_ARROWS).count();
    assert!(due.len() >= 6 && armed * 4 >= due.len() * 3, "most grown villagers armed: {armed} of {}", due.len());
    assert!(game.buildings[fletcher as usize].as_ref().unwrap().made[0] > 0, "made at the arrowsmith's");
}

/// A villager with a bow of their own is raised a bowman with it, though no
/// store has one; raised a swordsman, hands it in; and a bowman let go keeps
/// the bow and a villager's arrows (the owner, 2026-12-03).
#[test]
fn a_villagers_own_bow_goes_with_them() {
    let town = |arm: Arm| {
        let (mut game, _) = bow_town(101, 0, 0, true);
        let g = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Garrison)).unwrap() as u16;
        for n in game.npcs.iter_mut() {
            (n.bow, n.arrows, n.iron_arrows) = (true, VILLAGER_ARROWS, 0);
        }
        for (c, n) in [(Cargo::Arrows, 20), (Cargo::Swords, 2), (Cargo::Shields, 2)] {
            game.put(g, c, n);
        }
        game.apply(Command::Hire(g, 2, arm)).unwrap();
        run(&mut game, DAY_TICKS / 2);
        assert_eq!(game.soldiers.len(), 2, "both raised");
        (game, g)
    };
    let (mut game, g) = town(Arm::Bow);
    assert_eq!(game.stock(Cargo::Bows), 0, "no bow taken from a store, none left over");
    assert!(game.soldiers.iter().all(|s| s.kit_due.is_empty() && s.iron_arrows as u32 == ARROWS_CARRIED), "bows in hand, quivers of iron-headed arrows");
    let ids: Vec<u32> = game.soldiers.iter().map(|s| s.id).collect();
    let company = game.companies[0].id;
    game.apply(Command::Disband(company)).unwrap();
    for _ in 0..DAY_TICKS {
        game.tick();
        if game.soldiers.is_empty() {
            break;
        }
    }
    let kept: Vec<_> = game.npcs.iter().filter(|n| ids.contains(&n.id)).map(|n| (n.bow, n.arrows, n.iron_arrows)).collect();
    assert_eq!(kept, vec![(true, VILLAGER_ARROWS, VILLAGER_ARROWS); 2], "villagers again, their bows with them");
    assert_eq!(game.buildings[g as usize].as_ref().unwrap().goods[Cargo::Bows as usize], 0, "no bow handed in");
    let (game, _) = town(Arm::Sword);
    assert_eq!(game.stock(Cargo::Bows), 2, "the swordsmen's bows handed in");
}

/// An arrowsmith with iron makes no wooden arrows, swords wanted or not, and
/// gives those in store iron heads, with no fresh wood (the owner, 2026-12-03).
#[test]
fn wooden_arrows_are_given_iron_heads() {
    let (mut game, armory) = bow_town(102, 0, 0, true);
    let fletcher = game.place_built(pose(Kind::Arrowsmith, 256.0, 120.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Wood, 400);
    game.set_stock(Cargo::Iron, 200);
    game.put(armory, Cargo::WoodArrows, 8);
    run(&mut game, 10);
    assert!(game.arm_wants(Kind::Weaponsmith).iter().any(|&(c, n)| c == Cargo::Swords && n > 0), "swords wanted too");
    assert!(game.arm_wants(Kind::Arrowsmith).iter().all(|w| w.0 != Cargo::WoodArrows), "no wooden arrows wanted with iron there");
    let mut most = 0;
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        let b = game.buildings[fletcher as usize].as_ref().unwrap();
        assert!(b.stored == 0 || b.making != Cargo::WoodArrows, "a wooden sheaf made with iron there");
        most = most.max(b.goods[Cargo::WoodArrows as usize]);
    }
    assert!((1..=WOOD_ARROWS_HELD).contains(&most), "wooden sheaves brought to be headed: {most}");
    assert!(game.stock(Cargo::WoodArrows) < 8 && game.count(Cargo::Arrows) > 0, "wooden {} iron-headed {}", game.stock(Cargo::WoodArrows), game.count(Cargo::Arrows));
}

/// A villager with wooden arrows changes them for iron-headed ones at a
/// store that has them; the wooden ones stay there (the owner, 2026-12-03).
#[test]
fn villagers_change_wooden_arrows_for_iron() {
    let (mut game, _) = bow_town(103, 0, 0, false);
    for n in game.npcs.iter_mut() {
        (n.bow, n.arrows, n.iron_arrows) = (true, VILLAGER_ARROWS, 0);
    }
    // (In every store that takes them, so some lie where villagers go.)
    for i in 0..game.buildings.len() as u16 {
        if game.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind().is_store()) {
            game.put(i, Cargo::Arrows, 10);
        }
    }
    run(&mut game, 2 * DAY_TICKS);
    let iron = game.npcs.iter().filter(|n| n.iron_arrows == VILLAGER_ARROWS).count() as u32;
    let wooden = game.stock(Cargo::WoodArrows) * 2 + game.half_sheaves.iter().filter(|h| !h.1).count() as u32;
    assert!(iron > 0 && wooden == iron, "{iron} changed, {wooden} half sheaves of wooden arrows left for them");
}

/// A wall crosses a river up to WALL_WATER_SPAN wide (the owner,
/// 2026-11-23), standing in it; wider water and the sea it leaves out.
#[test]
fn a_wall_crosses_a_river_but_not_wider_water() {
    let mut world = World::blank(512);
    let mut wet = |x0: usize, x1: usize, y0: usize, y1: usize, g: u8| {
        for y in y0..y1 {
            for x in x0..x1 {
                let i = world.idx(x, y);
                world.ground[i] = g;
            }
        }
    };
    wet(250, 290, 0, 160, G_WATER);
    wet(150, 250, 200, 300, G_WATER);
    wet(150, 190, 340, 440, G_SEA);
    let mut game = Game::with_world(world, 7);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 400.0, 450.0, 0.0, -1.0)).unwrap();
    let river = game.plan_line(Kind::StoneWall, (210.0, 100.0), None, (330.0, 100.0), false);
    assert_eq!(river.error, None, "across a river 40 px wide");
    game.place_line(river, true).unwrap();
    let i = game.world.idx(270, 100);
    assert!(is_wall(game.world.cover[i]), "the wall stands in the river");
    // Wider water and the sea: drawn across, it is laid on either bank and
    // not in the water (the owner, 2026-11-25: refused until then).
    for (a, b, water) in [((120.0, 250.0), (280.0, 250.0), 150..250), ((120.0, 390.0), (220.0, 390.0), 150..190)] {
        let plan = game.plan_line(Kind::StoneWall, a, None, b, false);
        assert_eq!(plan.error, None, "drawn across {water:?}");
        let px: Vec<(u16, u16)> = plan.pixels().collect();
        assert!(px.iter().any(|p| (p.0 as usize) < water.start) && px.iter().any(|p| (p.0 as usize) >= water.end), "on both banks");
        assert!(!px.iter().any(|p| water.contains(&(p.0 as usize))), "nothing in the water across {water:?}");
    }
}

#[test]
fn one_strayed_onto_a_mountain_walks_off_it() {
    // A pixel of mountain in open ground, and of the sea: whoever stands
    // on it walks on, slowly, where at no pace they stood there for good.
    for ground in [G_MOUNTAIN, G_SEA] {
        let mut world = World::blank(512);
        world.ground[200 * 512 + 200] = ground;
        let mut game = Game::with_world(world, 73);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 256.0, 420.0, 0.0, -1.0)).unwrap();
        game.add_settlers(1);
        let mut n = game.npcs.pop().unwrap();
        (n.x, n.y, n.path, n.next) = (200.5, 200.5, vec![(206.5, 200.5)], 0);
        let there = (0..60).any(|_| game.walk(&mut n, false));
        assert!(there, "off the pixel and at the end of the way: at ({:.1}, {:.1})", n.x, n.y);
    }
}

/// A forester's hut (or any hut of the country trades) the villagers found
/// about a town planner stands out of its town, never beside a home (the
/// owner, 2026-11-23: one went up beside a house in the town).
#[test]
fn a_foresters_hut_by_a_planner_stands_out_of_its_town() {
    let (mut game, hall) = planned_town(10);
    let planner = game.place_built(pose(Kind::TownPlanner, 700.0, 512.0, 0.0, 1.0)).unwrap();
    game.apply(Command::Zone(planner, 0, 30)).unwrap();
    // Every turn at the workshops' zone the planner's.
    game.apply(Command::Zone(hall, 3, 0)).unwrap();
    // A town of houses all round it, 90 px out every way.
    for gy in -3..=3 {
        for gx in -3..=3 {
            if gx != 0 || gy != 0 {
                let _ = game.place_built(pose(Kind::House, 700.0 + gx as f32 * 30.0, 512.0 + gy as f32 * 30.0, 0.0, 1.0));
            }
        }
    }
    // Short of wood: a forester's hut is wanted.
    game.set_stock(Cargo::Wood, 0);
    game.autonomy = true;
    let homes = |game: &Game| game.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x, b.pose.y)).collect::<Vec<_>>();
    let mut huts = 0;
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        let h = homes(&game);
        for b in game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Woodcutter) {
            let near = h.iter().map(|p| (p.0 - b.pose.x).hypot(p.1 - b.pose.y)).fold(f32::MAX, f32::min);
            assert!(near >= LODGE_FROM_HOMES, "a forester's hut {near:.0} px from a home, at ({:.0}, {:.0})", b.pose.x, b.pose.y);
        }
        huts = huts.max(game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Woodcutter).count());
    }
    assert!(huts >= 1, "a forester's hut was founded");
}

/// Swordsmen do not fight in their line (the owner, 2026-11-24): with the
/// dead close, each breaks from his place for the nearest and fights on his
/// own, the line neither moving on them nor wheeling about; with the dead
/// gone, all are back in their places.
#[test]
fn swordsmen_break_the_line_to_fight() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let (mut game, _) = posted_company(99, |_| {});
    game.camping = false;
    let k = 0;
    let n = game.companies[k].members.len();
    // (Its own men only: one fallen, or not out yet, has no place.)
    let place = |game: &Game, id: u32| game.companies[k].members.iter().position(|&m| m == id).map(|p| game.place_in(k, p));
    let (anchor, facing) = (game.companies[k].anchor, game.companies[k].facing);
    // Three of the dead come up close in front of the line.
    for (i, side) in [-14.0f32, 0.0, 14.0].into_iter().enumerate() {
        let (x, y) = (anchor.0 + facing.0 * 30.0 - facing.1 * side, anchor.1 + facing.1 * 30.0 + facing.0 * side);
        game.skeletons.push(Skeleton { id: 900 + i as u32, x, y, hp: 40, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (x, y), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    }
    let (mut broke, mut wheeled) = (0usize, 0.0f32);
    for _ in 0..3000 {
        if game.skeletons.is_empty() {
            break;
        }
        game.tick();
        let out = game.soldiers.iter().filter(|s| place(&game, s.id).is_some_and(|p| (s.x - p.0).hypot(s.y - p.1) > 8.0));
        broke = broke.max(out.count());
        let f = game.companies[k].facing;
        wheeled = wheeled.max(1.0 - (f.0 * facing.0 + f.1 * facing.1));
    }
    assert!(game.skeletons.is_empty(), "the dead cut down");
    assert!(broke >= 2, "swordsmen left their places to fight: {broke} of {n}");
    assert!(wheeled < 0.05, "the line did not wheel about: {wheeled}");
    run(&mut game, 600);
    for s in &game.soldiers {
        if let Some(p) = place(&game, s.id) {
            assert!((s.x - p.0).hypot(s.y - p.1) < 4.0, "soldier {} back in his place", s.id);
        }
    }
}

/// A fishery is no way over a river (the owner, 2026-11-24: villagers
/// crossed on its planks): where the river narrows near it, its deck stops
/// short of the far bank; and none goes on water so narrow its pier nearly
/// spans it.
#[test]
fn a_fishery_is_no_way_across_the_river() {
    for (wide, neck) in [(20usize, 4usize), (20, 2)] {
        let mut world = World::blank(512);
        for y in 0..512 {
            let w = if (270..290).contains(&y) { neck } else { wide };
            for x in 260..260 + w {
                world.ground[y * 512 + x] = G_WATER;
            }
        }
        let mut game = Game::with_world(world, 3);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 150.0, 256.0, 0.0, 1.0)).unwrap();
        game.place_built(pose(Kind::Dock, 251.5, 256.5, -1.0, 0.0)).expect("a fishery by the river");
        run(&mut game, (FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 40) as u32);
        assert!(!game.far.as_ref().unwrap().reaches(300.0, 256.0), "the far bank out of reach (neck {neck} px)");
    }
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 260..272 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 3);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.check_place(&pose(Kind::Dock, 251.5, 256.5, -1.0, 0.0)).err(), Some("THE WATER IS TOO NARROW FOR A PIER"));
}

/// Villagers hiding from the dead do not starve in hiding (the owner,
/// 2026-11-24): with one of the dead standing 50 px from the hall's door
/// for a week - on an islet, out of reach - those hiding there slip out to
/// eat once they have gone a day without food, and nobody starves.
#[test]
fn the_hungry_slip_out_of_hiding_to_eat() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut world = World::blank(512);
    // An islet before the hall's door, water all round it.
    let (ix, iy) = (258.0f32, 276.0f32);
    for y in 256..296 {
        for x in 238..278 {
            let d = (x as f32 + 0.5 - ix).hypot(y as f32 + 0.5 - iy);
            if (4.0..12.0).contains(&d) {
                world.ground[y * 512 + x] = G_WATER;
            }
        }
    }
    let mut game = Game::with_world(world, 12);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 330.0, 0.0, -1.0)).unwrap();
    }
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 2_000);
    run(&mut game, DAY_TICKS);
    game.skeletons.push(Skeleton::new(1, ix, iy, DeadKind::Skeleton));
    let (mut hid, mut hungriest) = (0usize, 0u8);
    for _ in 0..7 * DAY_TICKS {
        game.tick();
        // (It stays on its islet.)
        if let Some(d) = game.skeletons.first_mut() {
            (d.x, d.y, d.hp) = (ix, iy, 3);
        }
        hid = hid.max(game.npcs.iter().filter(|n| n.state == State::Hide).count());
        hungriest = hungriest.max(game.npcs.iter().map(|n| n.hunger).max().unwrap_or(0));
    }
    assert!(hid >= 2, "villagers hid from it: {hid}");
    assert_eq!(game.starved, 0, "nobody starved in hiding (the hungriest went {hungriest} days without)");
    assert!(hungriest < STARVE_DAYS, "the hungriest went {hungriest} days without food");
}

/// A workshop pulled down while one of its workers is out with its hand
/// cart: the cart is nobody's own any more and goes into a store, soon
/// (the audit, 2026-11-24: the baker stood with it for most of a day, and
/// then it was gone).
#[test]
fn a_gone_workshops_cart_goes_to_a_store() {
    let mut game = bare_game(21);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let bakery = game.place_built(pose(Kind::Bakery, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Flour, 400);
    game.set_stock(Cargo::Coal, 100);
    game.buildings[bakery as usize].as_mut().unwrap().goods[Cargo::Carts as usize] = 1;
    let mut carter = None;
    for _ in 0..DAY_TICKS {
        game.tick();
        if let Some(n) = game.npcs.iter().find(|n| n.cart == 1 && n.mine_cart == bakery) {
            carter = Some(n.id);
            break;
        }
    }
    let id = carter.expect("a baker sets off with the bakery's cart");
    game.bulldoze(256.0, 330.0).expect("the bakery pulled down");
    let mut stood = 0;
    for _ in 0..DAY_TICKS {
        game.tick();
        let n = game.npcs.iter().find(|n| n.id == id).expect("the baker");
        stood += (n.cart == 1 && n.state == State::Wait) as u32;
        if n.cart == 0 {
            break;
        }
    }
    let n = game.npcs.iter().find(|n| n.id == id).unwrap();
    assert_eq!(n.cart, 0, "the cart put down within the day (stood waiting with it {stood} ticks)");
    assert!(stood < 600, "not left standing with it: {stood} ticks");
    assert_eq!(game.stock(Cargo::Carts), 1, "in a store, not lost");
}

/// What a store holds with no room for it - the wood left over from
/// building a barn - is carried to a store that keeps it (the audit,
/// 2026-11-24: 8 to 60 wood sat in barns and garrisons for good).
#[test]
fn wood_left_in_a_barn_is_carried_to_a_store_that_keeps_wood() {
    let mut game = bare_game(23);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let barn = game.place_built(pose(Kind::Warehouse, 256.0, 340.0, 0.0, -1.0)).unwrap();
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 1_000);
    assert_eq!(game.buildings[barn as usize].as_ref().unwrap().room(Cargo::Wood as usize), 0, "a barn keeps no wood");
    // (As a finished site leaves it: in the barn, and in the town's count.)
    game.buildings[barn as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = 8;
    game.wood += 8;
    let before = game.stock(Cargo::Wood);
    run(&mut game, DAY_TICKS);
    assert_eq!(game.buildings[barn as usize].as_ref().unwrap().goods[Cargo::Wood as usize], 0, "the wood gone from the barn");
    let yards: u32 = hall_yards(&game, hall).iter().map(|&y| game.buildings[y as usize].as_ref().unwrap().goods[Cargo::Wood as usize]).sum();
    let held = game.buildings[hall as usize].as_ref().unwrap().goods[Cargo::Wood as usize] + yards;
    assert!(held >= 8, "and in the hall's yards: {held}");
    assert!(game.stock(Cargo::Wood) + 8 >= before, "none of it lost: {} of {before}", game.stock(Cargo::Wood));
}

/// With no food in any store and plenty on a market's stalls, people eat
/// at the market - however far from their homes it stands (the audit,
/// 2026-11-24: out of its 250 px they walked to the hall for supper, found
/// none, were counted fed and a day hungrier, and starved beside 800 meals).
#[test]
fn with_the_stores_empty_people_eat_at_a_market_however_far() {
    let mut game = Game::with_world(World::blank(1024), 31);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 512.0, 0.0, 1.0)).unwrap();
    for y in [430.0, 460.0, 560.0, 590.0] {
        game.place_built(pose(Kind::House, 140.0, y, 1.0, 0.0)).unwrap();
    }
    // A market 500 px from the houses: out of its reach.
    let market = game.place_built(Pose { span: 1, ..pose(Kind::Market, 640.0, 512.0, 0.0, 1.0) }).unwrap();
    // (And a farm and a house by it: a stall is minded by a farming family.)
    game.place_built(pose(Kind::Farm, 780.0, 512.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::House, 640.0, 580.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    let (mut hungriest, mut kept) = (0, false);
    for _ in 0..7 * DAY_TICKS {
        // (Its stalls kept stocked, the stores empty.)
        let m = game.buildings[market as usize].as_mut().unwrap();
        m.goods[Cargo::Food as usize] = m.goods[Cargo::Food as usize].max(40);
        kept |= m.workers > 0;
        for c in Cargo::EDIBLE {
            game.set_stock(c, 0);
        }
        game.tick();
        hungriest = hungriest.max(game.npcs.iter().map(|n| n.hunger).max().unwrap_or(0));
    }
    assert!(kept, "a keeper minds the stall");
    assert_eq!(game.starved, 0, "nobody starved beside the market's food (the hungriest went {hungriest} days)");
    assert!(hungriest < STARVE_DAYS - 1, "nobody near it: the hungriest went {hungriest} days without");
}

/// One kept out past their evening comes home to a full pantry and eats
/// (the audit, 2026-11-24: supper was had in the evening hours only, and a
/// hauler or a hunter far off went to bed unfed beside 23 meals, day after
/// day).
#[test]
fn one_home_late_still_has_supper() {
    let mut game = Game::with_world(World::blank(1024), 32);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.0, 512.0, 0.0, 1.0)).unwrap();
    let home = game.place_built(pose(Kind::House, 140.0, 460.0, 1.0, 0.0)).unwrap();
    game.add_settlers(2);
    game.set_stock(Cargo::Food, 50);
    run(&mut game, DAY_TICKS);
    game.set_stock(Cargo::Food, 0);
    let id = game.npcs.iter().find(|n| n.home == home && n.adult(game.clock.day())).expect("someone lives there").id;
    let (_, evening, sleep) = game.clock.schedule();
    let mut worst = 0;
    for _ in 0..5 * DAY_TICKS {
        // (The pantry kept full; nothing in the stores.)
        game.buildings[home as usize].as_mut().unwrap().goods[Cargo::Food as usize] = 10;
        let t = game.clock.day_frac();
        // Kept 600 px off through the evening and the first of the night.
        if t > evening - 0.02 && t < (sleep + 0.03).min(0.99) {
            let Some(n) = game.npcs.iter_mut().find(|n| n.id == id) else { break };
            (n.x, n.y, n.state) = (800.0, 512.0, State::Wait);
            n.path.clear();
        }
        game.tick();
        worst = worst.max(game.npcs.iter().find(|n| n.id == id).map_or(0, |n| n.hunger));
    }
    assert!(game.npcs.iter().any(|n| n.id == id), "still alive: starved {} moved away {} day {}", game.starved, game.moved_away, game.clock.day());
    assert!(worst <= 1, "never two days without a meal with a full pantry at home: {worst}");
}

/// A site whose tree its builders cannot walk to is built all the same
/// (the audit, 2026-11-24: a second bridge marked out beside a first; its
/// builders set off for a tree at its far end, were stopped where the
/// first bridge claims the ground, and walked back to the hall - four of
/// them, 800 px each way, every day for as long as the game ran).
#[test]
fn a_site_whose_tree_cannot_be_walked_to_is_built() {
    let mut world = World::blank(512);
    for y in 0..512 {
        for x in 240..258 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 2);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 120.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [200.0, 230.0, 350.0, 380.0] {
        game.place_built(pose(Kind::House, 170.0, y, 1.0, 0.0)).unwrap();
    }
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    // A bridge, and a second marked out half over it, its door on the hall's bank.
    game.place_built(pose(Kind::Bridge, 249.0, 300.5, -1.0, 0.0)).unwrap();
    // A tree at the far end of where the second one will lie.
    game.world.plant(276.0, 311.0, 3.0);
    let second = game.place(pose(Kind::Bridge, 249.0, 302.5, -1.0, 0.0)).unwrap();
    let site = game.buildings[second as usize].as_ref().unwrap();
    assert!(site.trees && site.door.0 < 240, "a tree on the site, the door on the near bank: {:?}", site.door);
    run(&mut game, 8 * DAY_TICKS);
    let b = game.buildings[second as usize].as_ref().unwrap();
    assert!(b.built, "the second bridge is built: {} of {} after eight days", b.progress, b.pose.build_work());
}

/// A hound in the town with nobody in sight does not stand at one
/// building: it sets nothing alight, so it goes on from one to another
/// (the audit, 2026-11-24: one stood on a fire brigade for nine days, eight
/// villagers hiding inside; two starved).
#[test]
fn a_hound_in_the_town_roams_from_building_to_building() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = Game::with_world(World::blank(512), 36);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 256.0, 150.0, 0.0, 1.0)).unwrap();
    for (x, y) in [(150.0, 300.0), (256.0, 330.0), (360.0, 300.0)] {
        game.place_built(pose(Kind::Warehouse, x, y, 0.0, -1.0)).unwrap();
    }
    let mut hound = Skeleton::new(1, 256.0, 250.0, DeadKind::Hound);
    hound.reached = true;
    game.skeletons.push(hound);
    // (Where it stood 400 ticks ago; the longest it stayed within 12 px of that.)
    let (mut marks, mut still, mut longest) = (Vec::new(), 0u32, 0u32);
    for t in 0..DAY_TICKS {
        game.tick();
        let Some(s) = game.skeletons.first() else { break };
        if t % 400 == 0 {
            still = if marks.last().is_some_and(|&(x, y): &(f32, f32)| (x - s.x).hypot(y - s.y) < 12.0) { still + 400 } else { 0 };
            longest = longest.max(still);
            marks.push((s.x, s.y));
        }
    }
    assert!(!game.skeletons.is_empty(), "the hound is still about");
    assert!(longest <= HOUND_ROAM as u32 * 2, "it moves on: it stood {longest} ticks in one place");
}

/// Newcomers a night on the road are not a day hungry when they walk in:
/// on the way they eat what they brought, and their days without count
/// from the day they arrive (the audit, 2026-11-24: groups two nights out
/// in winter stood in their camp two days without food, 39 samples).
#[test]
fn newcomers_on_the_road_do_not_go_hungry() {
    let mut game = Game::with_world(World::blank(2048), 23);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 3000);
    run(&mut game, DAY_TICKS);
    // Shortly before bedtime, a group sets out from a long way off: a night in camp.
    while game.clock.day_frac() < game.clock.schedule().2 - 0.03 {
        game.tick();
    }
    assert_eq!(game.spawn_group(60.0, 1024.0, 6), 6);
    let (mut camped, mut hungriest) = (false, 0);
    for _ in 0..DAY_TICKS {
        game.tick();
        camped |= !game.camps.is_empty();
        hungriest = hungriest.max(game.npcs.iter().filter(|n| n.party > 0 && n.on_the_way()).map(|n| n.hunger).max().unwrap_or(0));
    }
    assert!(camped && game.arriving() == 0, "a night in camp, and in by day: {} still on the way", game.arriving());
    assert_eq!(hungriest, 0, "nobody a day without food on the road");
}

/// Newcomers waiting to come set out whatever the stores hold (the owner,
/// 2026-11-26: "why is no immigrants joining during the winter?" - from
/// 2026-11-24 they waited while the stores held less than `lean_days` of
/// food a head, and 205 waited out his first winter).
#[test]
fn those_waiting_to_come_come_whatever_the_stores_hold() {
    let mut game = Game::with_world(World::blank(2048), 37);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    game.add_settlers(AS_BEFORE);
    for x in [940.0, 970.0, 1080.0, 1110.0] {
        game.place_built(pose(Kind::House, x, 1100.0, 0.0, -1.0)).unwrap();
    }
    // (Only as many as the four houses sleep, nobody on their way yet.)
    only_the_housed(&mut game);
    game.set_stock(Cargo::Food, 200);
    run(&mut game, DAY_TICKS);
    assert_eq!(game.homeless(), 0, "everyone has a house");
    // Forty waiting, and a day of food a head: they come all the same.
    let people = |game: &Game| game.npcs.iter().filter(|n| !n.guest && n.adult(game.clock.day())).count();
    let before = people(&game);
    for _ in 0..2 * DAY_TICKS {
        game.settlers_due = 40.0;
        game.set_stock(Cargo::Food, game.npcs.len() as u32);
        game.tick();
    }
    assert!(people(&game) >= before + GROUP_MIN as usize, "with a day of food a head they come: {} grown, {before} before", people(&game));
}

/// Immigration rises after the first year (the owner, 2026-12-16): the
/// day's newcomers 10% more in Y2's first half, 20% in its second, 30% from
/// Y3 on - each against what came before, the same town on the same day of
/// its season.
#[test]
fn immigration_rises_after_the_first_year() {
    let due_on = |day: u32| {
        let mut game = Game::with_world(World::blank(1024), 37);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
        game.add_settlers(AS_BEFORE);
        game.clock.tick = day as u64 * DAY_TICKS as u64;
        let mut most = 0.0f32;
        for _ in 0..DAY_TICKS {
            game.tick();
            most = most.max(game.settlers_due);
        }
        most
    };
    let first = due_on(2);
    assert!(first > 0.0, "newcomers in Y1");
    assert_eq!(due_on(YEAR_DAYS / 2 + 2), first, "the same all Y1");
    for (day, more) in [(YEAR_DAYS + 2, 1.1), (YEAR_DAYS * 3 / 2 + 2, 1.2), (YEAR_DAYS * 2 + 2, 1.3), (YEAR_DAYS * 6 + 2, 1.3)] {
        let due = due_on(day);
        assert!((due / first - more).abs() < 1e-3, "day {day}: {due} against {first}, not {more} times");
    }
}

/// THE COUNT (the owner, 2026-11-24, a corner stone of the game): what is
/// made is counted from the moment it is made - on the maker's shelf, in a
/// hauler's hands, in a store - and stays counted until its user has it.
/// A town with a fletcher and a weaponsmith and no garrison or armory:
/// tick by tick, each kind of arms in the count is the stores', the
/// shelves' and the carriers' added up; the count and what is in use never
/// fall; and what was made was seen on a shelf and in someone's hands.
#[test]
fn what_is_made_is_counted_until_its_user_has_it() {
    let mut game = Game::with_world(World::blank(1024), 41);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    for x in [420.0, 450.0, 574.0, 604.0] {
        game.place_built(pose(Kind::House, x, 600.0, 0.0, -1.0)).unwrap();
    }
    game.place_built(pose(Kind::StorageYard, 620.0, 470.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Arrowsmith, 400.0, 470.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Weaponsmith, 340.0, 470.0, 0.0, 1.0)).unwrap();
    game.settlers_due = -1_000.0;
    for (c, n) in [(Cargo::Food, 900), (Cargo::Wood, 150), (Cargo::Iron, 60), (Cargo::Coal, 40)] {
        game.set_stock(c, n);
    }
    let arms = [Cargo::Bows, Cargo::Swords, Cargo::Shields, Cargo::Mail, Cargo::LeatherArmour];
    let (mut least, mut on_shelf, mut in_hand) = ([0u32; 5], 0u32, 0u32);
    for tick in 0..5 * DAY_TICKS {
        game.tick();
        for (k, &c) in arms.iter().enumerate() {
            // (Counted here by hand, building by building and villager by villager.)
            let stores: u32 = game.buildings.iter().flatten().filter(|b| b.kind().is_store()).map(|b| b.goods[c as usize]).sum();
            let shelves: u32 = game.buildings.iter().flatten().flat_map(|b| game.held(b)).filter(|&(made, _)| made == c).map(|(_, n)| n as u32).sum();
            let hands: u32 = game.npcs.iter().filter(|n| n.cargo == c && !n.guest && !n.home_load).map(|n| n.carry as u32).sum();
            // (The count is taken at the start of a tick: a tick behind what the tick then did.)
            if tick % 50 == 0 {
                let parts = game.count_parts(c);
                assert!((parts.iter().sum::<u32>() as i64 - (stores + shelves + hands) as i64).abs() <= 2, "{c:?}: the count {parts:?} is the stores' {stores}, the shelves' {shelves} and the carriers' {hands}");
            }
            let all = stores + shelves + hands + game.in_use(c);
            assert!(all >= least[k], "{c:?} on day {}: {all} where there were {} - made, and gone with no user", game.clock.day(), least[k]);
            least[k] = all;
            (on_shelf, in_hand) = (on_shelf.max(shelves), in_hand.max(hands));
        }
    }
    let made: u32 = least.iter().sum();
    assert!(made >= 4, "arms were made with no garrison or armory to make them for: {made}");
    assert!(on_shelf > 0 && in_hand > 0, "and were counted on a shelf ({on_shelf}) and in someone's hands ({in_hand})");
}

/// A load no store has room for is not lost: it is carried on to a store
/// that has room, and what none has room for is set down over the room
/// (the owner, 2026-11-24: till then it was gone on arrival - 116 carts in
/// 25 days of one game). Twelve villagers each bring ten hides (which
/// nobody here uses) to a town whose one yard has room for five more:
/// every hide is in the count after, the stores over their room.
#[test]
fn a_load_no_store_has_room_for_is_not_lost() {
    let mut game = Game::with_world(World::blank(1024), 42);
    game.autonomy = false;
    let hall = game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 620.0, 470.0, 0.0, 1.0)).unwrap();
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Food, 900);
    run(&mut game, 20);
    let room = game.capacity(Cargo::Hides);
    assert!(room > 5, "the yard keeps hides: {room}");
    game.set_stock(Cargo::Hides, room - 5);
    for n in game.npcs.iter_mut().filter(|n| n.adult(0)).take(12) {
        n.take_load(Cargo::Hides, 10);
        (n.at, n.state) = (hall, State::Wait);
    }
    run(&mut game, DAY_TICKS / 2);
    assert_eq!(game.count(Cargo::Hides), room - 5 + 120, "every hide brought is in the count: {:?}", game.count_parts(Cargo::Hides));
    assert_eq!(game.stock(Cargo::Hides), room + 115, "all of it set down, the yard over its room");
}

/// One who takes up something else with a load in hand does not turn the
/// load into it, nor lose it: it goes into the stores (2026-11-24: a hunter
/// put to foraging with six of meat in hand had six of forage).
#[test]
fn a_load_in_hand_is_not_turned_into_another() {
    let mut game = Game::with_world(World::blank(1024), 43);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.settlers_due = -1_000.0;
    game.set_stock(Cargo::Barrels, 40);
    run(&mut game, 20);
    let (meat, food) = (game.stock(Cargo::Meat), game.count(Cargo::Food));
    let id = {
        let n = game.npcs.iter_mut().find(|n| n.adult(0) && n.carry == 0).unwrap();
        n.take_load(Cargo::Meat, 6);
        n.take_up(Cargo::Food, 1);
        assert_eq!((n.cargo, n.carry), (Cargo::Food, 1), "one of forage in hand, not seven");
        n.id
    };
    run(&mut game, 50);
    assert!(game.npcs.iter().any(|n| n.id == id));
    assert_eq!(game.stock(Cargo::Meat), meat + 6, "the six of meat are in the stores");
    assert!(game.count(Cargo::Food) <= food + 1 + 60, "and no forage came of them");
}

/// One who dies with a load in hand and a store's cart behind them takes
/// neither out of the world: both are in the stores after (2026-11-24: a
/// hauler made a soldier, or dead, took cart and load with them).
#[test]
fn a_carriers_load_and_cart_outlive_them() {
    let mut game = Game::with_world(World::blank(1024), 44);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 620.0, 470.0, 0.0, 1.0)).unwrap();
    game.settlers_due = -1_000.0;
    run(&mut game, 20);
    let (wood, carts) = (game.count(Cargo::Wood), game.stock(Cargo::Carts));
    let id = {
        let n = game.npcs.iter_mut().find(|n| n.adult(0) && n.carry == 0 && n.cart == 0).unwrap();
        n.take_load(Cargo::Wood, 9);
        (n.cart, n.hunger) = (1, STARVE_DAYS);
        n.id
    };
    game.carts_out[0] += 1;
    run(&mut game, 5);
    assert!(!game.npcs.iter().any(|n| n.id == id), "they are dead");
    assert_eq!(game.stock(Cargo::Carts), carts + 1, "their cart is in a store");
    assert!(game.count(Cargo::Wood) >= wood + 9 - 3, "and their nine of wood in the count: {} of {wood} before (a fire may have burnt a log or two)", game.count(Cargo::Wood));
}

/// Meat brought to a store with no barrels: a third of the load spoils -
/// and is counted: come in and used, and named as spoiled (the owner,
/// 2026-11-24: it was simply gone).
#[test]
fn what_spoils_is_counted() {
    let mut game = Game::with_world(World::blank(1024), 45);
    game.autonomy = false;
    let hall = game.place_built(pose(Kind::TownHall, 512.0, 512.0, 0.0, 1.0)).unwrap();
    game.settlers_due = -1_000.0;
    run(&mut game, 20);
    game.set_stock(Cargo::Barrels, 0);
    game.set_stock(Cargo::Meat, 0);
    game.set_stock(Cargo::Fish, 0);
    let used = game.flow[Cargo::Meat as usize][1];
    {
        let n = game.npcs.iter_mut().find(|n| n.adult(0) && n.carry == 0).unwrap();
        n.take_load(Cargo::Meat, 9);
        (n.at, n.state) = (hall, State::Wait);
    }
    // (Handed in at the hall, which keeps nothing: carried on to the barn,
    // over its room - the owner, 2026-11-30.)
    run(&mut game, 600);
    assert_eq!(game.stock(Cargo::Meat), 6, "six of nine kept");
    assert_eq!(game.buildings[hall as usize].as_ref().unwrap().goods[Cargo::Meat as usize], 0, "none in the hall");
    assert_eq!(game.spoiled[0], 3, "three spoiled, and said so");
    assert!(game.flow[Cargo::Meat as usize][1] >= used + 3, "and counted as used");
}

/// A company's reach, for the player to see (the owner, 2026-11-24: "the
/// attack range and engage range of bowmen, just to have all the
/// information"): its bowmen shoot BOW_RANGE from where they stand; on
/// guard it goes out over GUARD_REACH round its post, on hold over
/// nothing, on attack anywhere; in its garrison, GUARD_REACH round that.
#[test]
fn a_bow_companys_reach_is_told() {
    use ashenfort::sim::war::Order;
    let mut game = Game::with_world(World::blank(2048), 48);
    game.autonomy = false;
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 600.0, 1024.0, 0.0, 1.0)).unwrap();
    for y in [960.0, 990.0, 1060.0, 1090.0] {
        game.place_built(pose(Kind::House, 540.0, y, 1.0, 0.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 700.0, 1024.0, -1.0, 0.0)).unwrap();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    game.put(g, Cargo::Bows, 20);
    game.put(g, Cargo::WoodArrows, 20);
    game.apply(Command::Rally(g, Some((900.0, 1024.0)))).unwrap();
    game.apply(Command::Hire(g, 6, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS / 2);
    let c = game.companies[0].id;
    assert_eq!(game.soldiers.len(), 6, "six bowmen out");
    // On guard at its post: both.
    game.apply(Command::Order(c, Order::Guard)).unwrap();
    run(&mut game, 50);
    let reach = game.company_reach(c).expect("the company");
    let (at, far) = reach.shoots.expect("bowmen out: they shoot");
    assert_eq!(far, BOW_RANGE, "from the ground, BOW_RANGE");
    assert!((at.0 - 900.0).hypot(at.1 - 1024.0) < 30.0, "from where the bowmen stand: {at:?}");
    // (Round its formation, formed up out of doors - a straggler far off
    // does not drag it away: the owner, 2026-11-26.)
    assert_eq!(at, game.companies[0].anchor, "round its formation");
    if let Some(s) = game.soldiers.iter_mut().find(|s| s.company == c) {
        (s.x, s.y) = (1300.0, 1024.0);
    }
    assert_eq!(game.company_reach(c).unwrap().shoots.unwrap().0, game.companies[0].anchor, "a straggler does not move it");
    assert_eq!(reach.engages, Some((game.companies[0].post, GUARD_REACH)), "on guard: GUARD_REACH round its post");
    assert!(!reach.anywhere);
    // On hold: it goes out over nothing; it still shoots.
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    let reach = game.company_reach(c).unwrap();
    assert!(reach.engages.is_none() && !reach.anywhere && reach.shoots.is_some(), "on hold: {reach:?}");
    // On attack: anywhere.
    game.apply(Command::Order(c, Order::Attack)).unwrap();
    let reach = game.company_reach(c).unwrap();
    assert!(reach.engages.is_none() && reach.anywhere, "on attack: {reach:?}");
    // Home in its garrison: nobody in sight to shoot; it comes out against
    // the dead within GUARD_REACH of its door.
    game.apply(Command::Home(c)).unwrap();
    run(&mut game, DAY_TICKS / 4);
    let reach = game.company_reach(c).unwrap();
    let door = game.buildings[g as usize].as_ref().unwrap().door_px();
    assert_eq!(reach.engages, Some((door, GUARD_REACH)), "at home: round its garrison");
    assert!(reach.shoots.is_none(), "nobody out to shoot: {reach:?}");
}

/// A stone wall's gatehouse is stone: one of the dead at it does not set
/// it alight but batters it, as a section going up (the owner, 2026-11-26:
/// "gatehouses of stone" - it burned like a cottage, and the walled towns
/// fell through their gates); and a breach is raised again with the dead
/// near, unless one stands at its very gap ("breaches repaired at once").
#[test]
fn a_gatehouse_is_battered_not_burnt_and_a_breach_is_mended() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let mut game = bare_game(50);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 450.0, 0.0, -1.0)).unwrap();
    // (Nothing else to burn: the skeleton stays at the wall.)
    for y in hall_yards(&game, hall) {
        let p = game.buildings[y as usize].as_ref().unwrap().pose;
        game.bulldoze(p.x, p.y).unwrap();
    }
    for y in 0..512 {
        for x in 397..404 {
            game.world.ground[y * 512 + x] = G_ROAD;
        }
    }
    let plan = game.plan_line(Kind::StoneWall, (300.0, 200.0), None, (470.0, 230.0), false);
    let line = game.place_line(plan, true).unwrap();
    let l = game.lines[line as usize].as_ref().unwrap();
    let gate = l.gates[0];
    let g = game.buildings[gate as usize].as_ref().unwrap();
    assert!(g.built, "the gatehouse stands");
    // A skeleton at the gatehouse, on the road outside it: away from its
    // door, which is on the town's side.
    let (gx, gy) = (g.pose.x, g.pose.y);
    let (ox, oy) = (gx - g.door.0 as f32, gy - g.door.1 as f32);
    let (nx, ny) = (ox / ox.hypot(oy), oy / ox.hypot(oy));
    let at = (gx + nx * (WALL_WIDTH / 2.0 + 3.0), gy + ny * (WALL_WIDTH / 2.0 + 3.0));
    game.skeletons.push(Skeleton { id: 0, x: at.0, y: at.1, hp: 200, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (gx, gy), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
    let (mut burnt, mut struck) = (false, false);
    let work = Kind::Gate.build_work();
    for _ in 0..40 * STRIKE_TICKS as u32 {
        game.tick();
        if let Some(d) = game.skeletons.first_mut() {
            (d.x, d.y, d.hp) = (at.0, at.1, 200);
        }
        let g = game.buildings[gate as usize].as_ref().unwrap();
        burnt |= g.burning > 0;
        struck |= g.progress < work;
    }
    assert!(!burnt, "a stone gatehouse does not burn");
    assert!(struck, "it is battered: {} of {work}", game.buildings[gate as usize].as_ref().unwrap().progress);
    // Knocked down, and the skeleton 40 px out on the road: the builders
    // raise it again.
    while game.buildings[gate as usize].as_ref().unwrap().built {
        game.tick();
        if let Some(d) = game.skeletons.first_mut() {
            (d.x, d.y, d.hp) = (at.0, at.1, 200);
        }
    }
    let far = (gx + nx * 40.0, gy + ny * 40.0);
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Stone, 500);
    game.set_stock(Cargo::Wood, 500);
    let before = game.buildings[gate as usize].as_ref().unwrap().progress;
    for _ in 0..DAY_TICKS {
        game.tick();
        if let Some(d) = game.skeletons.first_mut() {
            (d.x, d.y, d.hp, d.wait) = (far.0, far.1, 200, u16::MAX);
        }
    }
    let g = game.buildings[gate as usize].as_ref().unwrap();
    assert!(g.progress > before, "the breach is mended with the dead 40 px off: {} of {work}, {before} before", g.progress);
}

/// A crow near a tower: the villagers nearest it fill its places, out of
/// their houses too, and come down once it is gone (the owner, 2026-11-26).
#[test]
fn villagers_near_a_tower_go_up_it_against_flyers() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let mut game = bare_game(43);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 90.0, 0.0, 1.0)).unwrap();
    for x in [200.0, 240.0, 280.0, 320.0] {
        game.place_built(pose(Kind::House, x, 270.0, 0.0, -1.0)).unwrap();
    }
    let t = game.place_built(pose(Kind::Tower, 256.0, 330.0, 0.0, -1.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    // (No guards: only the villagers called up.)
    for n in game.npcs.iter_mut().filter(|n| n.job == hall) {
        n.job = NONE;
    }
    let mut called = 0;
    for _ in 0..DAY_TICKS / 4 {
        let mut crow = Skeleton::new(0, 256.0, 430.0, DeadKind::Crow);
        crow.hp = 200;
        crow.wait = u16::MAX;
        game.skeletons = vec![crow];
        game.tick();
        called = called.max(game.npcs.iter().filter(|n| n.job != hall && game.on_tower(n) == Some(t)).count());
    }
    assert!(called >= 2, "villagers near by go up the tower: {called}");
    game.skeletons.clear();
    run(&mut game, 100);
    assert!(game.npcs.iter().all(|n| n.up.is_none()), "and come down once the crow is gone");
}

/// From the first winter the villagers found an arrow tower where the
/// houses stand thickest, not before (the owner, 2026-11-26).
#[test]
fn from_the_first_winter_villagers_found_a_tower_among_the_houses() {
    let towers = |g: &Game| g.buildings.iter().flatten().filter(|b| b.kind() == Kind::Tower).count();
    for (at, want) in [(0.5, false), (0.8, true)] {
        let mut game = bare_game(43);
        game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
        game.plan_by_hall();
        let mut houses = 0;
        'all: for y in (120..400).step_by(28) {
            for x in (100..420).step_by(28) {
                if game.place_built(pose(Kind::House, x as f32, y as f32, 0.0, 1.0)).is_ok() {
                    houses += 1;
                    if houses == TOWER_HOUSES {
                        break 'all;
                    }
                }
            }
        }
        assert_eq!(houses, TOWER_HOUSES);
        // (In the morning: sites are founded in working hours.)
        game.clock.tick = (YEAR_DAYS as f32 * at) as u64 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
        game.set_stock(Cargo::Wood, 2_000);
        game.set_stock(Cargo::Food, 5_000);
        game.add_settlers(20);
        game.autonomy = true;
        run(&mut game, DAY_TICKS / 2);
        assert_eq!(towers(&game) > 0, want, "a tower at {at} of the year");
    }
}

/// Nothing flies before the third year: no raid in Y2 brings crows, the
/// first raids of Y3 do (the owner, 2026-11-27; Y2's summer since
/// 2026-11-26).
#[test]
fn no_crows_before_the_third_year() {
    use ashenfort::sim::dead::DeadKind;
    let mut game = bare_game(35);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 100_000);
    game.raids = true;
    run(&mut game, 100);
    // Raid by raid (each on its morning, the field cleared after) to late
    // in Y3's spring: the days crows came.
    let y3 = 2 * YEAR_DAYS;
    let mut crows = Vec::new();
    while game.raid_day(game.raids_sent) < y3 + SEASON_DAYS {
        game.clock.tick = game.raid_day(game.raids_sent) as u64 * DAY_TICKS as u64;
        let sent = game.raids_sent;
        while game.raids_sent == sent {
            game.tick();
        }
        if game.skeletons.iter().any(|s| s.kind == DeadKind::Crow) {
            crows.push(game.clock.day());
        }
        game.skeletons.clear();
    }
    assert!(crows.iter().all(|&d| d >= y3), "none before Y3 (day {y3}): {crows:?}");
    assert!(!crows.is_empty(), "a flock in it");
}


/// A tree on a site comes down as a forester fells one: first it lies on
/// the ground, felled, and is cut up where it lies before its wood counts
/// (the owner, 2026-11-26: "any one working on a site will fell the tree
/// the same way as a forester, and then chop up the wood").
#[test]
fn a_sites_tree_falls_and_is_cut_up_where_it_lies() {
    let mut world = World::blank(512);
    world.plant(300.0, 256.0, 4.0);
    let mut game = Game::with_world(world, 2);
    game.autonomy = false;
    game.settlers_due = -1_000.0;
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    let site = game.place(pose(Kind::House, 300.0, 256.0, 1.0, 0.0)).unwrap();
    assert!(game.buildings[site as usize].as_ref().unwrap().trees, "a tree on the site");
    let (mut lay, mut cut) = (false, false);
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        let b = game.buildings[site as usize].as_ref().unwrap();
        let lying = game.world.felled_at(300.0, 256.0).is_some();
        lay |= lying;
        if lay && !lying {
            cut = true;
        }
        assert!(lay || b.felled == 0, "no wood before it lies felled");
        if cut && !b.trees {
            break;
        }
    }
    assert!(lay, "the tree lay felled on the ground");
    assert!(cut, "and was cut up where it lay");
}

/// A wave is never smaller than the last, all kinds counted - not when the
/// town shrinks, nor when the field still holds giants (the owner,
/// 2026-11-26: "enemy wave should never decrease in size").
#[test]
fn a_wave_is_never_smaller_than_the_last() {
    let mut game = bare_game(35);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.set_stock(Cargo::Food, 100_000);
    game.raids = true;
    run(&mut game, 100);
    // A first raid on a small town, said to follow one of 300.
    game.last_wave = 300;
    game.clock.tick = game.raid_day(game.raids_sent) as u64 * DAY_TICKS as u64;
    let (sent, before) = (game.raids_sent, game.next_skeleton);
    while game.raids_sent == sent {
        game.tick();
    }
    let came = game.skeletons.iter().filter(|s| s.id >= before).count();
    assert!(came >= 300, "no smaller than the last: {came} (the rule alone {})", game.raid_size(game.raids_sent));
    assert_eq!(game.last_wave as usize, came, "and the next measured by it");
}

/// The woodwright opens with a forester and makes the militia's wooden arms;
/// the weaponsmith, the iron arms, waits for a woodwright and a brick kiln
/// (and since 2026-11-29 a smelter built), and it and the smelter take ARMS_BRICKS bricks, the fletcher is the
/// arrowsmith by name (the owner, 2026-11-26).
#[test]
fn a_woodwright_before_the_weaponsmith() {
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::Woodwright), None, "a woodwright with a forester alone");
    assert_eq!(game.locked(Kind::Weaponsmith), Some("BUILD A WOODWRIGHT BEFORE A WEAPONSMITH"));
    game.place_built(pose(Kind::Woodwright, 380.0, 300.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::Weaponsmith), Some("BUILD A BRICK KILN BEFORE A WEAPONSMITH"));
    game.place_built(pose(Kind::TileKiln, 120.0, 330.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::Weaponsmith), Some("BUILD A SMELTER BEFORE A WEAPONSMITH"));
    game.place_built(pose(Kind::Smelter, 400.0, 120.0, 0.0, 1.0)).unwrap();
    assert_eq!(game.locked(Kind::Weaponsmith), None);
    let bricks = ((ARMS_BRICKS as f32 * COST_RAISE / 5.0).ceil() as u32) * 5;
    assert_eq!((Kind::Weaponsmith.brick_cost(), Kind::Smelter.brick_cost()), (bricks, bricks));
    assert_eq!(ashenfort::sim::order_goods(Kind::Woodwright), &[Cargo::WoodSpears, Cargo::WoodShields]);
    assert!(!ashenfort::sim::order_goods(Kind::Weaponsmith).contains(&Cargo::WoodSpears));
    assert_eq!(Kind::Arrowsmith.name(), "FLETCHER");
}

/// An alehouse keeps its drinking yard, before it and down its free side:
/// no house goes up on it, though one may stand just beyond (the owner,
/// 2026-11-20, a tavern's then; the side since 2026-12-02).
#[test]
fn an_alehouse_keeps_its_ground() {
    let mut game = bare_game(9);
    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
    // (Its tower on its -u side: the yard on +u.)
    let inn = Pose { mirror: false, span: 0, kind: Kind::Alehouse, x: 250.5, y: 150.5, dx: 0.0, dy: 1.0 };
    game.place_built(inn).unwrap();
    // A house's edge two pixels into the yard, then two beyond it.
    let house = |u: f32, v: f32| {
        let (x, y) = inn.world(u, v);
        Pose { mirror: false, span: 0, kind: Kind::House, x, y, dx: 0.0, dy: 1.0 }
    };
    assert!(game.check_place(&house(0.0, inn.front() + 8.0 + 9.5 - 2.0)).is_err(), "not on the tables before it");
    assert!(game.check_place(&house(0.0, inn.front() + 8.0 + 9.5 + 2.0)).is_ok(), "beyond them");
    assert!(game.check_place(&house(22.5 + 9.5 - 2.0, 0.0)).is_err(), "not on the tables down its side");
    assert!(game.check_place(&house(22.5 + 9.5 + 2.0, 0.0)).is_ok(), "beyond them");
}

/// The training ground (the owner, 2026-11-27): by day the soldiers of a
/// garrison within a walk of one go out to it and drill there, a day's
/// drill a day of training, and come home at evening - nobody left on it
/// at night. What it is worth goes in step: a tenth of TRAIN_DAYS a
/// twentieth more damage and defence, all of it TRAIN_MOST, and no more.
#[test]
fn soldiers_drill_at_a_training_ground_by_day() {
    use ashenfort::sim::war::Duty;
    let mut game = bare_game(33);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let ground = game.place_built(pose(Kind::TrainingGround, 400.0, 320.0, -1.0, 0.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 1_000);
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Mail] {
        game.put(g, c, 20);
    }
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    // A day for the company to fill, sent home (only those at home drill);
    // then to the next dawn.
    run(&mut game, DAY_TICKS);
    assert_eq!(game.soldiers.len(), 10, "the company raised");
    game.apply(Command::Home(game.companies[0].id)).unwrap();
    let day = game.clock.day();
    while game.clock.day() == day {
        game.tick();
    }
    let before: f32 = game.soldiers.iter().map(|s| s.trained).sum();
    let (mut most, mut left_out) = (0, 0);
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        let on = game.soldiers.iter().filter(|s| s.duty == Duty::Train && s.store == ground).count();
        most = most.max(on);
        let (wake, evening, _) = game.clock.schedule();
        let t = game.clock.day_frac();
        // (Past the evening by an hour's walk home, or before waking.)
        if t > evening + 1.0 / 24.0 || t < wake {
            left_out = left_out.max(on);
        }
    }
    let days = (game.soldiers.iter().map(|s| s.trained).sum::<f32>() - before) / game.soldiers.len() as f32;
    assert_eq!(most, 10, "all ten out drilling on the ground by day");
    assert_eq!(left_out, 0, "none of them left on it at night");
    assert!((1.5..=2.0).contains(&days), "two days' drill, less the walks there and back: {days:.2} days of training each");
    // What it is worth: in step, up to TRAIN_MOST.
    let s = &mut game.soldiers[0];
    for (trained, more) in [(0.0, 0.0), (TRAIN_DAYS / 10.0, 0.05), (TRAIN_DAYS / 2.0, 0.25), (TRAIN_DAYS, TRAIN_MOST), (2.0 * TRAIN_DAYS, TRAIN_MOST)] {
        s.trained = trained;
        assert!((s.drill() - more).abs() < 1e-4, "{trained} days trained: {more} more, not {}", s.drill());
    }
}

/// Soldiers' ale (the owner, 2026-12-03). Those at home go to the alehouse of
/// an evening, a third at a time, back for the night - not with the dead near;
/// a tower's crew is brought its own. Who had ale hits TAVERN_FIGHT harder.
#[test]
fn soldiers_have_ale_at_the_alehouse_and_at_their_tower() {
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::war::Duty;
    let mut game = bare_game(33);
    game.camping = false;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    for x in [120.0, 150.0, 180.0, 330.0, 360.0, 390.0] {
        game.place_built(pose(Kind::House, x, 150.0, 0.0, 1.0)).unwrap();
    }
    let g = game.place_built(pose(Kind::Garrison, 256.0, 400.0, 0.0, -1.0)).unwrap();
    let inn = game.place_built(pose(Kind::Alehouse, 400.0, 320.0, -1.0, 0.0)).unwrap();
    let tower = game.place_built(pose(Kind::Tower, 130.0, 320.0, 0.0, 1.0)).unwrap();
    game.add_settlers(30);
    game.set_stock(Cargo::Food, 2_000);
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Mail] {
        game.put(g, c, 20);
    }
    game.put(tower, Cargo::Bows, 2);
    game.put(tower, Cargo::WoodArrows, 20);
    // (In the hall: the tower's is brought there.)
    game.set_stock(Cargo::Ale, 100);
    game.apply(Command::Hire(g, 9, Arm::Sword)).unwrap();
    game.apply(Command::Hire(tower, 2, Arm::Bow)).unwrap();
    run(&mut game, DAY_TICKS);
    for id in game.companies.iter().map(|c| c.id).collect::<Vec<_>>() {
        game.apply(Command::Home(id)).unwrap();
    }
    let (mut most, mut late) = (0, 0);
    for _ in 0..4 * DAY_TICKS {
        game.buildings[inn as usize].as_mut().unwrap().goods[Cargo::Ale as usize] = 40;
        game.tick();
        let out = game.soldiers.iter().filter(|s| s.duty == Duty::Ale).count();
        most = most.max(out);
        if game.clock.day_frac() < game.clock.schedule().0 {
            late = late.max(out);
        }
    }
    let day = game.clock.day();
    assert!((1..=5).contains(&most) && late == 0, "a few at a time, of an evening: {most}, {late} in the night");
    assert!(game.soldiers.len() >= 10 && game.soldiers.iter().all(|s| s.had_ale(day)), "all of them have had ale: {:?}", game.soldiers.iter().map(|s| (s.garrison, s.ale_day)).collect::<Vec<_>>());
    let with = game.fights_harder(&game.soldiers[0]);
    game.soldiers[0].ale_day = None;
    assert!((with - game.fights_harder(&game.soldiers[0]) - TAVERN_FIGHT).abs() < 1e-4, "a tenth harder with ale");
    // The dead near the town: nobody goes.
    for s in &mut game.soldiers {
        s.ale_day = None;
    }
    game.skeletons.push(Skeleton::new(9_000, 256.0, 250.0, DeadKind::Skeleton));
    game.clock.tick = (game.clock.tick / DAY_TICKS as u64) * DAY_TICKS as u64 + (game.clock.schedule().1 * DAY_TICKS as f32) as u64 + 10;
    game.tick();
    assert!(game.soldiers.iter().all(|s| s.duty != Duty::Ale), "not with the dead near");
}

/// An alehouse within TAVERN_WALK_SECS of a garrison's door marks it, day by
/// day: where its soldiers go (`Game::tend_inns`; the owner, 2026-11-25). A garrison out of that walk is not marked; the
/// houses by it are, as before.
#[test]
fn an_alehouse_marks_the_garrisons_within_a_walk() {
    // (A 20 s walk is some 560 px over open ground: a map wider than that.)
    let mut game = Game::with_world(World::blank(2048), 61);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 1024.0, 1024.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 1068.0, 1100.0, 0.0, -1.0)).unwrap();
    game.place_built(pose(Kind::Alehouse, 1110.0, 1100.0, 0.0, -1.0)).unwrap();
    let near = game.place_built(pose(Kind::Garrison, 1180.0, 1020.0, -1.0, 0.0)).unwrap();
    let far = game.place_built(pose(Kind::Garrison, 1900.0, 1100.0, -1.0, 0.0)).unwrap();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    run(&mut game, DAY_TICKS + DAY_TICKS / 4);
    let marked = |i: u16| game.buildings[i as usize].as_ref().unwrap().inn != NONE;
    assert!(marked(near), "the garrison by the alehouse has its inn");
    assert!(!marked(far), "the garrison out of its walk not");
    assert!(marked(house), "the house by it has its inn");
}

/// An iron mine waits for a coal mine built - its site is not enough
/// (since 2026-11-29, the owner's; it was from 2026-11-27); a
/// spinner for a sheep farm, not a farm (the owner, 2026-11-27, of the
/// weaver then), and a weaver for a spinner (2026-11-29).
#[test]
fn an_iron_mine_after_a_coal_mine_and_a_weaver_after_sheep() {
    assert!(Kind::IronMine.requires().iter().any(|any| any == &[Kind::CoalMine]), "a coal mine, no other, before an iron mine");
    assert!(Kind::IronMine.built_first().contains(&Kind::CoalMine), "its site is not enough");
    assert_eq!(Kind::Spinner.requires(), &[&[Kind::Woodcutter][..], &[Kind::SheepFarm][..]], "a sheep farm, not a farm");
    assert_eq!(Kind::Weaver.requires(), &[&[Kind::Woodcutter][..], &[Kind::Spinner][..]], "a spinner for its yarn");
    let mut game = bare_game(43);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::Farm, 400.0, 400.0, 0.0, -1.0)).unwrap();
    assert_eq!(game.locked(Kind::Spinner), Some("BUILD A SHEEP FARM BEFORE A SPINNER"), "a farm is not enough");
    assert_eq!(game.locked(Kind::Weaver), Some("BUILD A SPINNER BEFORE A WEAVER"));
}

/// The town's haulers carry stone to a wall going up, though they never
/// build it (the owner, 2026-11-27: "haulers can drag resources to the
/// walls, even if they are not the builders"): the stone in a yard far
/// out, the wall across the way, a logistics center's crew - who only
/// carry - bringing it while others build, and the wall rising.
#[test]
fn haulers_bring_stone_to_a_wall_they_do_not_build() {
    let mut game = Game::with_world(World::blank(1024), 41);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 200.5, 512.5, 1.0, 0.0)).unwrap();
    for y in [380.5, 410.5, 440.5, 590.5, 620.5, 650.5] {
        game.place_built(pose(Kind::House, 140.5, y, 1.0, 0.0)).unwrap();
    }
    let center = game.place_built(pose(Kind::Logistics, 330.5, 600.5, 0.0, -1.0)).unwrap();
    let yard = game.place_built(pose(Kind::StorageYard, 800.5, 300.5, -1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(16);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Stone, 0);
    game.put(yard, Cargo::Stone, 300);
    let plan = game.plan_line(Kind::StoneWall, (300.0, 820.0), None, (600.0, 820.0), false);
    let line = game.place_line(plan, false).unwrap();
    let sections = game.lines[line as usize].as_ref().unwrap().sections.clone();
    let stone_at = |game: &Game| sections.iter().map(|&s| game.buildings[s as usize].as_ref().map_or(0, |b| b.goods[Cargo::Stone as usize] + b.progress)).sum::<u32>();
    // Each delivery to a section: who brought it, and whether they ever
    // built at the wall.
    let (mut by_haulers, mut by_others, mut haulers_built) = (0u32, 0u32, false);
    let mut was: std::collections::HashMap<u32, (u8, u16)> = Default::default();
    for _ in 0..DAY_TICKS {
        game.tick();
        for n in &game.npcs {
            let hauler = n.job == center;
            haulers_built |= hauler && sections.contains(&n.site) && n.carry == 0;
            let before = was.insert(n.id, (if n.cargo == Cargo::Stone { n.carry } else { 0 }, n.drop));
            if let Some((carried, drop)) = before {
                let now = if n.cargo == Cargo::Stone { n.carry } else { 0 };
                if carried > now && sections.contains(&drop) {
                    *(if hauler { &mut by_haulers } else { &mut by_others }) += (carried - now) as u32;
                }
            }
        }
    }
    let crew = game.npcs.iter().filter(|n| n.job == center).count();
    assert!(crew > 0, "the center has its haulers");
    assert!(by_haulers > 0, "the center's haulers brought stone to the wall: {by_haulers} (others {by_others}), crew {crew}");
    assert!(!haulers_built, "the haulers only carried");
    assert!(stone_at(&game) > 0 && sections.iter().any(|&s| game.buildings[s as usize].as_ref().is_some_and(|b| b.progress > 0 || b.built)), "the wall going up");
}

/// A wall's star is its whole line's (the owner, 2026-11-27: priority on
/// walls while they go up): starring one section stars every piece of that
/// wall still going up - the far one of two walls - and its builders go to
/// it, none to the near one; starring again takes the star off all of it.
#[test]
fn a_walls_star_is_its_whole_lines() {
    let mut game = bare_game(64);
    game.place_built(pose(Kind::TownHall, 256.0, 300.0, 0.0, 1.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    for (c, n) in [(Cargo::Food, 3_000), (Cargo::Wood, 500), (Cargo::Stone, 500)] {
        game.set_stock(c, n);
    }
    let mut wall = |game: &mut Game, y: f32| {
        let plan = game.plan_line(Kind::StoneWall, (150.0, y), None, (360.0, y), false);
        let line = game.place_line(plan, false).unwrap();
        game.lines[line as usize].as_ref().unwrap().sections.clone()
    };
    let (near, far) = (wall(&mut game, 200.0), wall(&mut game, 90.0));
    assert!(far.len() > 1, "a wall of several sections: {far:?}");
    game.apply(Command::Star(far[1])).unwrap();
    assert!(far.iter().all(|s| game.starred.contains(s)) && near.iter().all(|s| !game.starred.contains(s)), "the far wall starred, all of it, the near one not");
    let at = |game: &Game, line: &[u16]| game.npcs.iter().filter(|n| line.contains(&n.site) && matches!(n.state, State::Build | State::ToBuild)).count();
    run(&mut game, 900);
    assert!(at(&game, &far) > 0 && at(&game, &near) == 0, "the starred wall's builders: {} at it, {} at the other", at(&game, &far), at(&game, &near));
    game.apply(Command::Star(far[0])).unwrap();
    assert!(far.iter().all(|s| !game.starred.contains(s)), "starred again: the star off all of it");
}

/// A carpenter's first cart, with none of its own, is its own hand cart:
/// it stays at the carpenter's; the next goes to the town (the owner,
/// 2026-11-27).
#[test]
fn a_carpenter_keeps_its_first_cart() {
    let mut game = bare_game(67);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let carpenter = game.place_built(pose(Kind::Carpenter, 256.0, 280.0, 0.0, -1.0)).unwrap();
    game.add_settlers(10);
    game.set_stock(Cargo::Food, 1_000);
    game.set_stock(Cargo::Wood, 300);
    game.set_stock(Cargo::Carts, 0);
    game.apply(Command::MakeOrder(carpenter, Cargo::Carts, 2)).unwrap();
    let own = |g: &Game| g.buildings[carpenter as usize].as_ref().unwrap().goods[Cargo::Carts as usize];
    let made = |g: &Game| g.buildings[carpenter as usize].as_ref().unwrap().made_week.iter().find(|(c, _)| *c == Cargo::Carts).map_or(0, |(_, d)| d.iter().sum::<u32>());
    // The first: its own, at once, nothing on the shelf.
    let first = (0..4 * DAY_TICKS).find(|_| {
        game.tick();
        made(&game) >= 1
    });
    assert!(first.is_some(), "a cart made");
    let b = game.buildings[carpenter as usize].as_ref().unwrap();
    assert!(own(&game) == 1 || b.cart_away, "the first its own: {} at it, away {}", own(&game), b.cart_away);
    assert_eq!(b.stored, 0, "none of it on the shelf for the stores");
    // The second goes to the town.
    for _ in 0..4 * DAY_TICKS {
        game.tick();
        if made(&game) >= 2 {
            break;
        }
    }
    assert!(made(&game) >= 2, "a second cart");
    let b = game.buildings[carpenter as usize].as_ref().unwrap();
    assert!(own(&game) + b.cart_away as u32 <= 1, "one of its own, no more");
}

/// Crows gravitate to grouped soldiers (the owner, 2026-11-27: "to make
/// them feel fair" - they fly into the bows): with no one in sight one
/// flies to the company far out, not round the town; in sight, the company 60 px
/// off goes before a lone villager 20 px off.
#[test]
fn crows_go_for_grouped_soldiers() {
    use ashenfort::sim::dead::{DeadKind, Prey, Skeleton};
    let (mut game, _, company) = walled_company(79);
    // The company out in the south-east corner, far from the town the
    // crows wheel round; the crow comes in from the south-west.
    game.apply(Command::Move(company, (850.0, 900.0))).unwrap();
    run(&mut game, 2000);
    let mut crow = Skeleton::new(0, 100.0, 900.0, DeadKind::Crow);
    crow.hp = 200;
    game.skeletons.push(crow);
    let reached = (0..900).find(|_| {
        game.tick();
        let c = &game.skeletons[0];
        game.soldiers.iter().any(|m| (m.x - c.x).hypot(m.y - c.y) < 10.0)
    });
    assert!(reached.is_some(), "flew 750 px to the company, not round the town");
    game.skeletons.clear();
    // (From the company as it stands now: its bowmen went after the crow.)
    let n = game.soldiers.len() as f32;
    let mid = game.soldiers.iter().fold((0.0, 0.0), |a, m| (a.0 + m.x / n, a.1 + m.y / n));
    let from = (mid.0 + 60.0, mid.1);
    // (A villager brought out there: all are hidden from the crow - a guard
    // on its rounds was the one out till 2026-12-09.)
    let v = 0;
    (game.npcs[v].x, game.npcs[v].y, game.npcs[v].state) = (from.0 + 20.0, from.1, State::Wait);
    let lone = game.npcs[v].id;
    assert!(matches!(game.crow_prey(from.0, from.1), Prey::Soldier(_)), "the company before the villager");
    // (With no soldier out, the villager.)
    game.soldiers.clear();
    assert_eq!(game.crow_prey(from.0, from.1), Prey::Villager(lone));
}

/// In winter the fishers fish through the ice: a catch, but about a
/// quarter of a summer's (the owner, 2026-11-28: nothing in winter before).
#[test]
fn fishers_fish_through_the_ice_in_winter() {
    let catch = |season_frac: f32| {
        let mut world = World::blank(512);
        for y in 150..300usize {
            for x in 180..340usize {
                world.ground[y * 512 + x] = G_WATER;
            }
        }
        let mut game = Game::with_world(world, 5);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 256.5, 420.5, 0.0, 1.0)).unwrap();
        let dock = game.place_built(Pose { mirror: false, span: 3, kind: Kind::Dock, x: 260.5, y: 314.5, dx: 0.0, dy: 1.0 }).unwrap();
        // (The clock set first: turned forward under them, settlers starve.)
        game.clock.tick = (YEAR_TICKS as f32 * season_frac) as u64 + DAY_TICKS as u64 * 3 / 10;
        game.npcs.clear();
        game.add_settlers(4);
        game.set_stock(Cargo::Food, 0);
        for n in game.npcs.iter_mut().take(2) {
            n.job = dock;
        }
        run(&mut game, DAY_TICKS / 2);
        game.buildings[dock as usize].as_ref().unwrap().made[0]
    };
    // (Early summer, before the salmon run; and mid-winter.)
    let (summer, winter) = (catch(0.3), catch(0.85));
    assert!(winter > 0, "fishers should catch something through the ice (summer {summer})");
    assert!(winter * 2 < summer, "a winter's catch is about a quarter of a summer's: winter {winter}, summer {summer}");
}

/// Foresters clear the loose stones round their hut (the owner,
/// 2026-11-29): after every eighth tree felled the next one out mines the
/// nearest stone within FORESTER_STONE_REACH of the hut, till none is left
/// there; one further out is not theirs. The stone goes to the stores.
#[test]
fn foresters_clear_the_stones_round_the_hut() {
    let mut world = World::blank(512);
    for y in (60..460).step_by(5) {
        for x in (300..500).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, 9);
    game.settlers_due = -1_000.0;
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    let hut = game.place_built(pose(Kind::Woodcutter, 280.0, 256.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::StorageYard, 200.0, 120.0, 0.0, 1.0)).unwrap();
    let near = [(250.5, 210.5), (255.5, 320.5), (320.5, 200.5)];
    let far = (280.5, 470.5);
    for &(x, y) in near.iter().chain([&far]) {
        assert!(game.world.lay_stone(x, y, 3));
    }
    let cells: Vec<usize> = near.iter().chain([&far]).map(|&(x, y)| game.world.stone_at(x as i32, y as i32).unwrap()).collect();
    let gives: u32 = cells[..3].iter().map(|&c| game.world.stone(c).unwrap().size as u32).sum();
    game.npcs.clear();
    game.add_settlers(6);
    game.set_stock(Cargo::Food, 1_000);
    // (Plenty of stone, so nobody else goes for it.)
    game.set_stock(Cargo::Stone, 100);
    let made = |game: &Game| game.buildings[hut as usize].as_ref().map_or(0, |b| b.made[0]);
    let mut first_trip_after = None;
    for _ in 0..16 * DAY_TICKS {
        game.tick();
        let out = game.npcs.iter().any(|n| n.job == hut && matches!(n.state, State::ToStones | State::Stones));
        if out && first_trip_after.is_none() {
            first_trip_after = Some(made(&game));
        }
        if cells[..3].iter().all(|&c| game.world.stone(c).is_none()) && game.npcs.iter().all(|n| n.carry == 0 || n.cargo != Cargo::Stone) {
            break;
        }
    }
    // (The count's carried part is taken once a tick: one more.)
    game.tick();
    assert!(first_trip_after.is_some_and(|m| m > 0), "a stone only after trees are felled: {first_trip_after:?}");
    assert!(cells[..3].iter().all(|&c| game.world.stone(c).is_none()), "the stones round the hut are mined");
    assert!(game.world.stone(cells[3]).is_some(), "the one beyond the reach is left");
    assert_eq!(game.count(Cargo::Stone), 100 + gives, "all of it in the count");
    assert_eq!(game.stock(Cargo::Stone), 100 + gives, "in the stores");
}

/// A forester with a stone no store has room for sets it on the hut's
/// pile, for the haulers - still in the count (the owner, 2026-11-29).
#[test]
fn a_foresters_stone_waits_at_the_hut_when_the_stores_are_full() {
    let mut game = bare_game(9);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    let hut = game.place_built(pose(Kind::Woodcutter, 280.0, 256.0, 1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(1);
    game.set_stock(Cargo::Food, 1_000);
    // (Every store full of stone - a yard's room is shared, so no wood.)
    game.set_stock(Cargo::Wood, 0);
    game.set_stock(Cargo::Stone, 0);
    let mut all = 0;
    for b in game.buildings.iter_mut().flatten().filter(|b| b.built && b.kind().is_store()) {
        b.goods[Cargo::Stone as usize] = b.room(Cargo::Stone as usize);
        all += b.goods[Cargo::Stone as usize];
    }
    game.stone = all;
    let n = &mut game.npcs[0];
    n.job = hut;
    // (Out at a stone, not standing at a store: `at` none.)
    (n.x, n.y, n.at, n.dest) = (250.5, 210.5, NONE, NONE);
    n.take_up(Cargo::Stone, 4);
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
        if game.buildings[hut as usize].as_ref().unwrap().stone_pile > 0 {
            break;
        }
    }
    game.tick();
    assert_eq!(game.buildings[hut as usize].as_ref().unwrap().stone_pile, 4, "the stone on the hut's pile");
    assert_eq!(game.count(Cargo::Stone), all + 4, "and in the count");
}

/// An animal farm's rings come true (the owner, 2026-11-29): a fed pig
/// farm's slaughter falls on the night `pig_nights` says, its ring full
/// just before; a sheep farm's cull on the first night of autumn.
#[test]
fn an_animal_farms_rings_come_true() {
    use ashenfort::sim::herd::pig_nights;
    let mut game = bare_game(9);
    game.place_built(pose(Kind::TownHall, 150.5, 256.5, 1.0, 0.0)).unwrap();
    let pigs = game.place_built(pose(Kind::PigFarm, 300.5, 150.5, 0.0, 1.0)).unwrap();
    let sheep = game.place_built(pose(Kind::SheepFarm, 300.5, 380.5, 0.0, 1.0)).unwrap();
    for (i, flock) in [(pigs, 5), (sheep, 14)] {
        let b = game.buildings[i as usize].as_mut().unwrap();
        (b.workers, b.yard_clear, b.flock) = (1, true, flock);
    }
    // (To just after a midnight, in spring.)
    while game.clock.day_frac() > 0.0 {
        game.tick();
    }
    game.tick();
    let ring = |game: &Game, i: u16, label: &str| game.herd_rows(i).into_iter().find(|r| r.label == label).and_then(|r| r.progress);
    // (From the herd as it is now: it may have grown on the way here.)
    let nights = pig_nights(game.buildings[pigs as usize].as_ref().unwrap().flock);
    let mut slaughtered_on = None;
    let cull_day = 2 * SEASON_DAYS;
    let mut culled_on = None;
    for night in 1..=YEAR_DAYS {
        // (Fed every day, the keepers kept on.)
        for i in [pigs, sheep] {
            let b = game.buildings[i as usize].as_mut().unwrap();
            b.workers = 1;
            b.goods[Cargo::Grain as usize] = 20;
        }
        run(&mut game, DAY_TICKS - 2);
        if night == nights {
            assert!(ring(&game, pigs, "SLAUGHTER").is_some_and(|p| p > 0.99), "the slaughter ring full on its night: {:?}", ring(&game, pigs, "SLAUGHTER"));
        }
        let meat = |game: &Game, i: u16| game.buildings[i as usize].as_ref().unwrap().yard[0];
        let (pig_meat, sheep_meat) = (meat(&game, pigs), meat(&game, sheep));
        run(&mut game, 2);
        if slaughtered_on.is_none() && meat(&game, pigs) > pig_meat {
            slaughtered_on = Some(night);
        }
        if culled_on.is_none() && meat(&game, sheep) > sheep_meat {
            culled_on = Some(game.clock.day() % YEAR_DAYS);
        }
        // (Its yards emptied: nobody hauls here.)
        for i in [pigs, sheep] {
            game.buildings[i as usize].as_mut().unwrap().yard = [0; 5];
        }
    }
    assert_eq!(slaughtered_on, Some(nights), "the slaughter on the night foretold");
    assert_eq!(culled_on, Some(cull_day), "the cull on the first night of autumn");
}

/// No farm sows on ground an animal farm keeps (the owner, 2026-11-30):
/// a sheep farm's, a pig farm's and a horse farm's pen and the lane to its
/// gate - built, and still sites with no fence up.
#[test]
fn no_field_is_sown_in_a_pen() {
    for built in [true, false] {
        let mut game = bare_game(21);
        game.locks_off = true;
        game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
        for y in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
            game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
        }
        only_the_housed(&mut game);
        while game.clock.day() < SEASON_DAYS / 2 {
            game.tick();
        }
        let farm = game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
        // Round the barn, each with its pen toward it, inside the field.
        let mut pens = Vec::new();
        for (kind, x, y, dx, dy) in [(Kind::SheepFarm, 330.5, 175.5, 0.0, -1.0), (Kind::PigFarm, 330.5, 336.5, 0.0, 1.0), (Kind::Stable, 420.5, 256.5, 1.0, 0.0)] {
            let p = (0..40).map(|k| pose(kind, x + (k % 7) as f32 * 3.0 - 9.0, y + (k / 7) as f32 * 3.0 - 9.0, dx, dy)).find(|p| game.check_place(p).is_ok()).unwrap_or_else(|| panic!("room for a {kind:?}"));
            let i = if built { game.place_built(p) } else { game.place(p) }.unwrap();
            pens.push((kind, i));
        }
        game.add_settlers(12);
        only_the_housed(&mut game);
        game.set_stock(Cargo::Food, 3000);
        // (With no wood the sites stay sites: no fence round their pens.)
        game.set_stock(Cargo::Wood, if built { 100 } else { 0 });
        game.set_stock(Cargo::Stone, 0);
        run(&mut game, 2 * DAY_TICKS);
        let sown = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap().sown;
        assert!(sown >= FIELD_CAP * 9 / 10, "the field sown round the pens ({sown})");
        for (kind, i) in pens {
            let b = game.buildings[i as usize].as_ref().unwrap();
            assert_eq!(b.built, built);
            // (Its pen within the field's reach: else the test tells nothing.)
            let field = game.buildings[farm as usize].as_ref().unwrap().pose;
            let r = b.pose.reach_all() as i32 + 2;
            let (mut near, mut crops) = (0, 0);
            for y in b.pose.y as i32 - r..=b.pose.y as i32 + r {
                for x in b.pose.x as i32 - r..=b.pose.x as i32 + r {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    if b.pose.owns(px, py) {
                        near += ((px - field.x).hypot(py - field.y) < FIELD_RADIUS as f32 * 0.8) as u32;
                        crops += is_crop(game.world.cover[game.world.idx(x as usize, y as usize)]) as u32;
                    }
                }
            }
            assert!(near > 100, "the {kind:?}'s pen in the field's reach ({near} px)");
            assert_eq!(crops, 0, "nothing sown on the {kind:?}'s pen and lane (built {built})");
        }
    }
}

/// A farmer stopped by something in the field other than their own barn - a
/// house, a market, a stable - walks round it (`Game::drift_round`, a way
/// from `Nav::search`), or else works from where they stand: never stands
/// an hour idle against it. (Till 2026-11-30 they stepped to and fro a
/// pixel there all day: the owner's town simulations, `tests/farm_stuck.rs`,
/// a farm's hands stood so a whole spring.)
#[test]
fn a_farmer_walks_round_a_house_in_the_field() {
    let mut game = bare_game(21);
    game.locks_off = true;
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    for y in [150.0, 180.0, 210.0, 300.0, 330.0, 360.0] {
        game.place_built(pose(Kind::House, 90.0, y, 1.0, 0.0)).unwrap();
    }
    only_the_housed(&mut game);
    while game.clock.day() < SEASON_DAYS / 2 {
        game.tick();
    }
    let farm = game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
    // Houses close round the barn, inside its field.
    for (x, y) in [(296.5, 226.5), (296.5, 288.5), (366.5, 222.5), (366.5, 292.5), (330.5, 206.5), (330.5, 308.5)] {
        let p = (0..40).map(|k| pose(Kind::House, x + (k % 7) as f32 * 3.0 - 9.0, y + (k / 7) as f32 * 3.0 - 9.0, 1.0, 0.0)).find(|p| game.check_place(p).is_ok()).expect("room for a house");
        game.place_built(p).unwrap();
    }
    game.add_settlers(12);
    only_the_housed(&mut game);
    game.set_stock(Cargo::Food, 3000);
    // id -> (where, since, work ticks then)
    let mut still: std::collections::HashMap<u32, ((f32, f32), u64, u32)> = Default::default();
    let hour = DAY_TICKS as u64 / 24;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        let tick = game.clock.tick;
        for n in game.npcs.iter().filter(|n| n.job == farm && n.state == State::Work) {
            let e = still.entry(n.id).or_insert(((n.x, n.y), tick, n.work));
            if (n.x - e.0 .0).hypot(n.y - e.0 .1) > 1.5 || (n.tx - n.x).hypot(n.ty - n.y) <= 3.0 || n.work != e.2 {
                *e = ((n.x, n.y), tick, n.work);
            }
            assert!(tick - e.1 < hour, "farmer {} stood idle an hour at ({:.0},{:.0}), making for ({:.0},{:.0})", n.id, n.x, n.y, n.tx, n.ty);
        }
        still.retain(|id, _| game.npcs.iter().any(|n| n.id == *id && n.job == farm && n.state == State::Work));
    }
    let sown = game.buildings[farm as usize].as_ref().unwrap().sweep.as_ref().unwrap().sown;
    assert!(sown >= FIELD_CAP * 9 / 10, "the field sown round the houses ({sown})");
}

/// The villagers' sites do not block the player's (the owner, 2026-11-30:
/// "we dont want auto geneated things to block buildings"): what `settle`
/// marks is known as theirs (`Building::founded`), the player's never; a
/// site of theirs nobody has begun gives way to a building the player
/// places over it - taken away, what was carried to it left there in a
/// stack, the new one marked there - while one with work done on it, and
/// the player's own site, still stand in the way.
#[test]
fn a_villagers_site_not_begun_gives_way_to_the_players() {
    // What the villagers mark is theirs: a new game's town left to them
    // (as the peaceful town, `headless::peaceful`).
    let mut game = Game::start(&Setup::plain(1024, 3));
    game.raids = false;
    let (sx, sy) = game.world.start();
    game.apply(Command::Place(pose(Kind::TownHall, sx, sy, 0.0, 1.0))).unwrap();
    game.plan_by_hall();
    let players: Vec<u32> = game.buildings.iter().flatten().map(|b| b.serial).collect();
    let mut seen = std::collections::HashMap::new();
    for _ in 0..6 * DAY_TICKS {
        game.tick();
        for b in game.buildings.iter().flatten().filter(|b| !b.built && !players.contains(&b.serial)) {
            seen.entry(b.serial).or_insert((b.kind(), b.founded));
        }
    }
    // (The tents and camp fires of those without a roof stand at once, `tents.rs`: no sites.)
    assert!(seen.len() >= 3 && seen.values().all(|s| s.1), "the villagers' sites are known as theirs: {seen:?}");
    assert!(game.buildings.iter().flatten().filter(|b| players.contains(&b.serial)).all(|b| !b.founded), "the hall and its stores are not");
    // A site of theirs, not begun, under the player's building.
    let mut game = bare_game(3);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let theirs = game.place(pose(Kind::House, 120.0, 400.0, 0.0, 1.0)).unwrap();
    let woodcutter = pose(Kind::Woodcutter, 124.0, 404.0, 0.0, 1.0);
    assert!(game.check_place(&woodcutter).is_err(), "the site is in the way");
    assert!(game.check_place_player(&woodcutter).is_err(), "the player's own site stays in the way");
    game.buildings[theirs as usize].as_mut().unwrap().founded = true;
    assert_eq!(game.give_way(&woodcutter), vec![theirs]);
    game.buildings[theirs as usize].as_mut().unwrap().progress = 1;
    assert!(game.check_place_player(&woodcutter).is_err(), "work done on it: it stays");
    assert!(game.apply(Command::Place(woodcutter)).is_err());
    game.buildings[theirs as usize].as_mut().unwrap().progress = 0;
    assert!(game.check_place_player(&woodcutter).is_ok(), "not begun: it gives way");
    game.buildings[theirs as usize].as_mut().unwrap().goods[Cargo::Wood as usize] = 7;
    game.apply(Command::Place(woodcutter)).unwrap();
    let left: u32 = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Stack).map(|b| b.goods[Cargo::Wood as usize]).sum();
    assert_eq!(left, 7, "the wood carried to it lies on the ground");
    assert!(game.buildings[theirs as usize].as_ref().is_none_or(|b| b.kind() != Kind::House || b.pose.x != 120.0), "the villagers' site is gone");
    let new = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Woodcutter).expect("the player's woodcutter is marked");
    assert!(!new.founded && !new.built);
    assert!(game.check_place(&woodcutter).is_err(), "its ground is the woodcutter's now");
}

/// Ctrl+click on a site's star stars every site of its kind still going up
/// (`Command::StarKind`, the owner, 2026-11-30), in the order they were
/// marked, after those starred before; again, all starred, it takes their
/// stars away - another kind's site keeps its own.
#[test]
fn ctrl_click_stars_every_site_of_a_kind() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 150.0, 256.0, 1.0, 0.0)).unwrap();
    let houses: Vec<u16> = [100.0, 140.0, 380.0].iter().map(|&y| game.place(pose(Kind::House, 260.0, y, 1.0, 0.0)).unwrap()).collect();
    let pit = game.place(pose(Kind::FirePit, 330.0, 256.0, 1.0, 0.0)).unwrap();
    game.apply(Command::Star(pit)).unwrap();
    game.apply(Command::Star(houses[1])).unwrap();
    game.apply(Command::StarKind(houses[2])).unwrap();
    assert_eq!(game.starred, vec![pit, houses[1], houses[0], houses[2]], "every house site, after those starred before");
    game.apply(Command::StarKind(houses[0])).unwrap();
    assert_eq!(game.starred, vec![pit], "all starred: every house's star taken away, the fire pit's kept");
    let hall = game.hall.unwrap();
    assert!(game.apply(Command::StarKind(hall)).is_err(), "only a site");
}

/// The town hall keeps nothing (since 2026-11-29), and nothing is put in
/// it (the owner, 2026-11-30): a yard full of stone pulled down, the other
/// yards full too, its stone goes over their room into the nearest - none
/// into the hall, and none lost.
#[test]
fn the_town_hall_takes_in_nothing() {
    let mut game = bare_game(3);
    let hall = game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let yards = hall_yards(&game, hall);
    let extra = game.place_built(pose(Kind::StorageYard, 330.0, 330.0, 0.0, 1.0)).unwrap();
    // (Every yard over full: `set_stock` puts it in the one nearest the hall.)
    game.set_stock(Cargo::Stone, 5000);
    for &y in yards.iter().chain([&extra]) {
        let room = game.buildings[y as usize].as_ref().unwrap().room(Cargo::Stone as usize);
        let b = game.buildings[y as usize].as_mut().unwrap();
        b.goods[Cargo::Stone as usize] = b.goods[Cargo::Stone as usize].max(room);
    }
    let stone = |game: &Game| game.buildings.iter().flatten().map(|b| b.goods[Cargo::Stone as usize]).sum::<u32>();
    let full = game.buildings[yards[0] as usize].as_ref().unwrap().goods[Cargo::Stone as usize];
    let before = stone(&game);
    let at = game.buildings[yards[0] as usize].as_ref().unwrap().pose;
    game.bulldoze(at.x, at.y).unwrap();
    assert_eq!(game.buildings[hall as usize].as_ref().unwrap().goods[Cargo::Stone as usize], 0, "none of it in the hall");
    assert_eq!(stone(&game), before, "none of it lost: {full} from the yard pulled down");
}

/// A company let go far out walks home round a mountain, never over it
/// (the owner, 2026-12-01: "disbanded troops walks over mountins to go
/// hom"): beyond its garrison's field a soldier goes by way of the hall on
/// its map-wide field, as a horse does, not straight to the door.
#[test]
fn soldiers_let_go_far_out_walk_round_a_mountain() {
    let mut world = World::blank(2048);
    // A ridge across the map between the town and the company, open at
    // both ends.
    for y in 1000..1040 {
        for x in 300..1748 {
            world.ground[y * 2048 + x] = G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, 61);
    game.autonomy = false;
    game.place_built(pose(Kind::TownHall, 1024.0, 600.0, 0.0, 1.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 1024.0, 780.0, 0.0, 1.0)).unwrap();
    game.debug.instant_garrison = true;
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    for _ in 0..DAY_TICKS {
        if game.far.is_some() {
            break;
        }
        game.tick();
    }
    assert!(game.far.is_some(), "the hall's map-wide field made");
    // Out beyond the ridge, 600 px and more from the garrison's door.
    for (k, s) in game.soldiers.iter_mut().enumerate() {
        (s.x, s.y) = (1000.0 + k as f32 * 5.0, 1400.0);
    }
    let c = game.companies[0].id;
    game.apply(Command::Disband(c)).unwrap();
    // (Inside the ridge: a way round may graze its corner by a pixel - the
    // way-finding's cells are 4 px - but never crosses it.)
    let on_rock = |game: &Game| game.soldiers.iter().find(|s| (1004.0..1036.0).contains(&s.y) && (304.0..1744.0).contains(&s.x)).map(|s| (s.x, s.y));
    for t in 0..DAY_TICKS {
        game.tick();
        assert_eq!(on_rock(&game), None, "a soldier on the mountain at tick {t}");
        if game.soldiers.is_empty() {
            break;
        }
    }
    assert!(game.soldiers.is_empty(), "all home round the ridge and let go: {} still out", game.soldiers.len());
}

/// A tool lasts TOOL_LIFE days of a worker's work where it makes the work
/// TOOL_LIFE_BOOST faster, and as much less where it does more - a farm's
/// (50%) 15/50 as long as a forester's (the owner, 2026-12-02).
#[test]
fn a_bigger_tool_boost_wears_the_tool_out_sooner() {
    let mut game = bare_game(5);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let hut = game.place_built(pose(Kind::Woodcutter, 120.0, 120.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Farm, 380.0, 380.0, 0.0, -1.0)).unwrap();
    let per_worker = |i: u16| {
        let b = game.buildings[i as usize].as_ref().unwrap();
        b.tool_life() as f32 / b.jobs() as f32
    };
    let days = |life: f32| life / (WORK_SHARE * DAY_TICKS as f32);
    assert!((days(per_worker(hut)) - TOOL_LIFE as f32).abs() < 0.01, "a forester's: TOOL_LIFE days, {}", days(per_worker(hut)));
    let farm_days = TOOL_LIFE as f32 * TOOL_LIFE_BOOST / TOOL_BOOST;
    assert!((days(per_worker(farm)) - farm_days).abs() < 0.01, "a farm's: {farm_days} days, {}", days(per_worker(farm)));
    assert!((MINE_TOOL_BOOST / TOOL_LIFE_BOOST - 2.0).abs() < 1e-6, "a mine's wear out twice as fast");
}

/// A horse farm's card shows its next foal as a pig farm's shows its
/// piglets (the owner, 2026-12-02: "you know when the next horse is gonna
/// be produced"): hay > +1, the ring the breeders' work toward the foal,
/// the tip when it comes - or why it does not.
#[test]
fn a_horse_farms_card_says_when_the_next_foal_comes() {
    let mut game = bare_game(7);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Stable, 300.5, 420.5, 0.0, 1.0)).unwrap();
    {
        let b = game.buildings[farm as usize].as_mut().unwrap();
        (b.workers, b.yard_clear, b.horsed) = (2, true, true);
        b.stored = (HORSE_TICKS / 120) as u8;
    }
    game.horse_carts = 2;
    let foal = |game: &Game| game.herd_rows(farm).into_iter().find(|r| r.label == "FOAL").expect("a FOAL row");
    // Half raised by two breeders: some 1.3 hours of work left - in the
    // morning, today; after the day's work, tomorrow.
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    let r = foal(&game);
    assert_eq!((r.figure.as_str(), r.progress), ("+1", Some(0.5)), "+1, half the ring");
    assert!(r.feed.is_some_and(|f| f.0 == Cargo::Hay), "hay goes in");
    assert_eq!(r.tip[1], "NEXT FOAL TODAY - 2 BREEDERS AT WORK");
    game.clock.tick = (DAY_TICKS as f32 * 0.9) as u64;
    assert_eq!(foal(&game).tip[1], "NEXT FOAL TOMORROW - 2 BREEDERS AT WORK");
    // Just begun, by one breeder: more than a working day.
    {
        let b = game.buildings[farm as usize].as_mut().unwrap();
        (b.workers, b.stored) = (1, 0);
    }
    assert!(foal(&game).tip[1].starts_with("NEXT FOAL IN 2 DAYS"), "{}", foal(&game).tip[1]);
    // Unfed, or no horse wanted: no ring, and the reason.
    game.buildings[farm as usize].as_mut().unwrap().horsed = false;
    assert_eq!((foal(&game).progress, foal(&game).tip[1].as_str()), (None, "THE HORSES ARE NOT FED: NO FOAL TILL THEY HAVE HAY"));
    game.buildings[farm as usize].as_mut().unwrap().horsed = true;
    game.horse_carts = 0;
    assert_eq!(foal(&game).progress, None, "no horse wanted, no ring");
    assert!(foal(&game).tip[1].starts_with("NO HORSE WANTED"));
}

/// The head count of the top bar and the people's card (the owner,
/// 2026-12-03): grown-ups in the town, the soldiers among them - no child, and
/// nobody still on the road; the free hands with a hauler's temporary ones;
/// and those whose workplace has nothing for them to do.
#[test]
fn the_head_count_tells_free_hands_from_idle_workers() {
    let mut game = bare_game(27);
    game.place_built(pose(Kind::TownHall, 256.0, 256.0, 0.0, 1.0)).unwrap();
    let mill = game.place_built(pose(Kind::Mill, 256.0, 380.0, 0.0, -1.0)).unwrap();
    let center = game.place_built(pose(Kind::Logistics, 380.0, 256.0, -1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Warehouse, 140.0, 256.0, 1.0, 0.0)).unwrap();
    game.npcs.clear();
    game.add_settlers(6);
    let day = game.clock.day();
    for n in game.npcs.iter_mut() {
        (n.job, n.temp) = (NONE, false);
    }
    // A miller with no grain, a temporary hauler, a child and a newcomer.
    game.npcs[0].job = mill;
    game.buildings[mill as usize].as_mut().unwrap().workers = 1;
    (game.npcs[1].job, game.npcs[1].temp) = (center, true);
    game.npcs[2].born = day as i32;
    game.npcs[3].state = State::Arrive;
    let c = game.census();
    assert_eq!((c.adults, c.free, c.children, game.workless()), (4, 3, 1, 1));
    assert_eq!(game.adults(), 4, "no soldiers yet");
    // With grain to grind the miller works.
    game.buildings[mill as usize].as_mut().unwrap().input = 40;
    assert_eq!((game.workless(), game.census().free), (0, 3));
}

/// Painted, a villager and a plain skeleton at the nearest
/// view are left for the window to paint (`Renderer::figures`,
/// `Painted::people`): the frame is as it is without them. With it off, the
/// frame draws them.
#[test]
fn painted_people_are_left_to_the_window() {
    use ashenfort::render::{Camera, Frame, Renderer};
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    use ashenfort::sim::npc::Npc;
    let empty = Game::with_world(World::blank(256), 1);
    let mut game = Game::with_world(World::blank(256), 1);
    game.npcs.push(Npc::new(1, 120.0, 128.0, -(CHILD_DAYS as i32) - 1, 1_000_000));
    game.skeletons.push(Skeleton::new(2, 136.0, 128.0, DeadKind::Skeleton));
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    let draw = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        (frame.px, r.figures.len())
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let ((bare, _), (drawn, none)) = (draw(&empty, false), draw(&game, false));
    assert!(differ(&bare, &drawn) >= 16 && none == 0, "unpainted, the frame drew {} pixels of them and left {none} to the window", differ(&bare, &drawn));
    let ((bare, _), (left, figures)) = (draw(&empty, true), draw(&game, true));
    assert_eq!(figures, 2, "painted, the window was given {figures} figures");
    assert_eq!(differ(&bare, &left), 0, "painted, the frame still drew them");
}

/// Painted, a quarryman cutting at the face is handed to
/// the window swinging a pick (`figure::Kit::Pick`), not a woodcutter's axe,
/// and a villager carrying stone holds a block of it (`figure::STONE_LOAD`;
/// the owner, 2026-12-07: the villagers' tools and loads painted).
#[test]
fn painted_quarrymen_swing_a_pick() {
    use ashenfort::render::figure::{self, Act, Kit};
    use ashenfort::render::{Camera, Frame, Renderer};
    use ashenfort::sim::building::QUARRY_SPOTS;
    use ashenfort::sim::npc::{Cargo, Npc, State};
    let mut game = Game::with_world(World::blank(256), 1);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 40.5, y: 40.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.world.nodes.push((128.5, 128.5, Kind::Mine.quarries().unwrap()));
    let q = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Mine, x: 128.5, y: 128.5, dx: 0.0, dy: 1.0 }).unwrap();
    let (x, y) = game.buildings[q as usize].as_ref().unwrap().pose.yard_point(QUARRY_SPOTS[0].stand);
    let grown = -(CHILD_DAYS as i32) - 1;
    let mut cutter = Npc::new(1, x, y, grown, 1_000_000);
    (cutter.job, cutter.state, cutter.tx, cutter.ty) = (q, State::Work, x, y);
    let mut carrier = Npc::new(2, 128.0, 150.0, grown, 1_000_000);
    (carrier.cargo, carrier.carry) = (Cargo::Stone, 1);
    game.npcs.extend([cutter, carrier]);
    let mut r = Renderer::new();
    r.painted = true;
    r.render(&game, &Camera { x: 128.0, y: 136.0, zoom: 1 }, &mut Frame::new(96, 96), 0.0);
    let figs: Vec<_> = r.figures.iter().map(|p| (p.fig.act == Act::Chop, p.fig.kit, p.fig.load)).collect();
    assert!(figs.contains(&(true, Kit::Pick, None)), "no quarryman swinging a pick among {figs:?}");
    assert!(figs.iter().any(|f| f.2 == Some(figure::STONE_LOAD)), "no one carrying stone among {figs:?}");
}

/// Painted, a dock's boats and its nets drying on their
/// poles are left for the window to paint (`figure::BOAT`, `figure::NETS`;
/// the owner, 2026-12-07); in winter its boats upturned on the shore
/// (`figure::UPTURNED`). A moored boat lies off the fishery's deck, clear
/// of it (the frame's under it).
#[test]
fn painted_boats_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    let make = |dock: bool, winter: bool| {
        let mut world = World::blank(512);
        for y in 150..300usize {
            for x in 180..340usize {
                world.ground[y * 512 + x] = ashenfort::world::G_WATER;
            }
        }
        let mut game = Game::with_world(world, 1);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 420.5, dx: 0.0, dy: 1.0 }).unwrap();
        if dock {
            game.place_built(Pose { mirror: false, span: 3, kind: Kind::Dock, x: 260.5, y: 314.5, dx: 0.0, dy: 1.0 }).unwrap();
        }
        game.clock.tick = (YEAR_TICKS as f32 * if winter { 0.85 } else { 0.3 }) as u64 + DAY_TICKS as u64 / 2;
        game
    };
    let draw = |game: &Game| {
        let mut r = Renderer::new();
        r.painted = true;
        r.render(game, &Camera { x: 260.0, y: 316.0, zoom: 1 }, &mut Frame::new(160, 90), 0.0);
        r.beasts.iter().map(|b| (b.kind, b.x, b.y)).collect::<Vec<_>>()
    };
    let game = make(true, false);
    let summer = draw(&game);
    let of = |k: u8, all: &[(u8, f32, f32)]| all.iter().filter(|b| b.0 == k).map(|b| (b.1, b.2)).collect::<Vec<_>>();
    let (boats, nets) = (of(figure::BOAT, &summer), of(figure::NETS, &summer));
    assert_eq!((boats.len(), nets.len()), (2, 1), "summer: the window was given {summer:?}");
    let w = &game.world;
    for (x, y) in boats {
        let under = (-5..=5).any(|k| ashenfort::world::is_bridge(w.cover[w.idx(x as usize, (y + k as f32) as usize)]));
        assert!(!under, "a moored boat at ({x}, {y}) lies under the deck");
    }
    let winter = draw(&make(true, true));
    assert_eq!((of(figure::UPTURNED, &winter).len(), of(figure::BOAT, &winter).len()), (2, 0), "winter: the window was given {winter:?}");
}

/// Painted, the goods in a storage yard are left for the
/// window to paint (`figure::GOOD`; the owner, 2026-12-07): its coal tipped
/// out in a loose heap, its tools in open crates. The frame is as it is
/// with the yard empty; with the painting off it draws them.
#[test]
fn painted_goods_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    use ashenfort::sim::npc::Cargo;
    let make = |stocked: bool| {
        let mut game = Game::with_world(World::blank(256), 1);
        game.place_built(pose(Kind::TownHall, 40.0, 40.0, 0.0, 1.0)).unwrap();
        let yard = game.place_built(pose(Kind::StorageYard, 128.0, 128.0, 0.0, -1.0)).unwrap();
        if stocked {
            let b = game.buildings[yard as usize].as_mut().unwrap();
            (b.goods[Cargo::Coal as usize], b.goods[Cargo::Tools as usize]) = (20, 10);
        }
        game
    };
    let draw = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &Camera { x: 128.0, y: 128.0, zoom: 1 }, &mut frame, 0.0);
        (frame.px, r.beasts.iter().filter(|b| b.kind == figure::GOOD).map(|b| b.pick).collect::<Vec<_>>())
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let (empty, stocked) = (make(false), make(true));
    let ((bare, _), (drawn, none)) = (draw(&empty, false), draw(&stocked, false));
    assert!(differ(&bare, &drawn) >= 10 && none.is_empty(), "unpainted, the frame drew {} pixels of goods and left {none:?} to the window", differ(&bare, &drawn));
    let ((bare, _), (left, looks)) = (draw(&empty, true), draw(&stocked, true));
    assert!(looks.contains(&figure::GOOD_HEAP) && looks.contains(&figure::GOOD_OPEN_CRATE), "painted, the window was given {looks:?}");
    assert_eq!(differ(&bare, &left), 0, "painted, the frame still drew the goods");
}

/// Painted, the things by the doors are left for the
/// window to paint at the nearest view (`figure::THING`; the owner,
/// 2026-12-07): each kind's own - a woodpile, a
/// forager's baskets, a smoking rack, an anvil, a fire pit's seats, an
/// alehouse's tables, troughs and hay, barrels and crates - and the frame
/// leaves their pixels open. With the painting off it draws them.
#[test]
fn painted_yard_things_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    let cases = [
        (Kind::Woodcutter, vec![figure::THING_WOODPILE]),
        (Kind::Forager, vec![figure::GOOD_BASKET]),
        (Kind::Hunter, vec![figure::THING_RACK]),
        (Kind::Smithy, vec![figure::THING_ANVIL]),
        (Kind::FirePit, vec![figure::THING_SEAT]),
        (Kind::Alehouse, vec![figure::THING_TABLE]),
        (Kind::Stable, vec![figure::THING_TROUGH, figure::THING_HAY]),
        (Kind::Farm, vec![figure::THING_HAY, figure::GOOD_BARREL]),
        (Kind::Warehouse, vec![figure::GOOD_CRATE, figure::GOOD_BARREL]),
        (Kind::MushroomFarm, vec![figure::THING_MUSHROOM_RACKS]),
    ];
    for (kind, want) in cases {
        let mut game = Game::with_world(World::blank(256), 1);
        game.place_built(pose(Kind::TownHall, 40.0, 40.0, 0.0, 1.0)).unwrap();
        // (At a half pixel, as the game sets them down: at a whole one a
        // farm's bales' first row lies under its barn, not stamped. A
        // smithy at a whole one: at a half its floor's middle rounds past
        // the anvil's cells, none stamped.)
        let c = if kind == Kind::Smithy { 128.0 } else { 128.5 };
        let at = game.place_built(pose(kind, c, c, 0.0, -1.0)).unwrap();
        let draw = |painted: bool| {
            let mut r = Renderer::new();
            r.painted = painted;
            let mut frame = Frame::new(128, 128);
            r.render(&game, &Camera { x: 128.0, y: 128.0, zoom: 1 }, &mut frame, 0.0);
            (frame.px, r.beasts.iter().filter(|b| b.kind == figure::THING).map(|b| b.pick).collect::<Vec<_>>())
        };
        // (The pixels of each thing stamped whole, in the frame; a smithy's anvil.)
        let p = game.buildings[at as usize].as_ref().unwrap().pose;
        let mut pieces: Vec<(u16, Vec<usize>, bool)> = Vec::new();
        p.yard_things(|x, y, m, piece| {
            let Some(piece) = piece else { return };
            if pieces.last().is_none_or(|l| l.0 != piece.n) {
                pieces.push((piece.n, Vec::new(), true));
            }
            let l = pieces.last_mut().unwrap();
            l.2 &= game.world.cover[game.world.idx(x as usize, y as usize)] == m;
            let (fx, fy) = (x - 64, y - 64);
            if (0..128).contains(&fx) && (0..128).contains(&fy) {
                l.1.push(fy as usize * 128 + fx as usize);
            }
        });
        pieces.push((0, Vec::new(), true));
        p.anvil(|x, y| pieces.last_mut().unwrap().1.push((y - 64) as usize * 128 + (x - 64) as usize));
        p.mushroom_racks(|x, y| pieces.last_mut().unwrap().1.push((y - 64) as usize * 128 + (x - 64) as usize));
        let open: Vec<usize> = pieces.iter().filter(|l| l.2).flat_map(|l| l.1.iter().copied()).collect();
        let ((plain, none), (left, looks)) = (draw(false), draw(true));
        assert!(none.is_empty(), "{kind:?}: unpainted, {none:?} were left to the window");
        assert!(want.iter().all(|w| looks.contains(w)), "{kind:?}: painted, the window was given {looks:?}, not all of {want:?}");
        // (Open: a hole, or one with a shade blended onto it - a mushroom
        // farm's hut casts its shadow on a rack's corner - never solid.)
        let shut: Vec<_> = open.iter().filter(|&&i| !(plain[i][3] == 255 && left[i][3] < 200)).map(|&i| (i % 128, i / 128, plain[i][3], left[i][3])).collect();
        assert!(!open.is_empty() && shut.is_empty(), "{kind:?}: the frame did not leave its things' {} pixels open: {shut:?}", open.len());
    }
}

/// Painted, soldiers at the nearest view are left for the
/// window to paint (`Renderer::figures`, `figure::Look::Soldier`; the owner,
/// 2026-12-07), each with its own head and armour: a swordsman under an iron
/// cap in mail, a bowman hooded with none, a militiaman bare-headed in
/// leather. The frame is as it is without them; with the painting off it
/// draws them.
#[test]
fn painted_soldiers_are_left_to_the_window() {
    use ashenfort::render::figure::{Head, Look};
    use ashenfort::render::{Camera, Frame, Renderer};
    use ashenfort::sim::war::Duty;
    let make = |soldiers: bool| {
        let mut game = Game::with_world(World::blank(256), 1);
        game.debug.instant_garrison = true;
        let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 64.5, y: 64.5, dx: 0.0, dy: 1.0 }).unwrap();
        game.apply(Command::Hire(hall, 3, Arm::Militia)).unwrap();
        for (k, (s, (arm, armour))) in game.soldiers.iter_mut().zip([(Arm::Sword, 2), (Arm::Bow, 0), (Arm::Militia, 1)]).enumerate() {
            (s.x, s.y, s.arm, s.armour, s.duty) = (176.0 + 12.0 * k as f32, 190.0, arm, armour, Duty::Line);
            s.kit_due.clear();
        }
        if !soldiers {
            game.soldiers.clear();
        }
        game
    };
    let (empty, game) = (make(false), make(true));
    assert_eq!(game.soldiers.len(), 3);
    let cam = Camera { x: 190.0, y: 190.0, zoom: 1 };
    let draw = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        (frame.px, r.figures.iter().map(|f| f.look).collect::<Vec<_>>())
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let ((bare, _), (drawn, none)) = (draw(&empty, false), draw(&game, false));
    assert!(differ(&bare, &drawn) >= 24 && none.is_empty(), "unpainted, the frame drew {} pixels of them and left {} to the window", differ(&bare, &drawn), none.len());
    let ((bare, _), (left, looks)) = (draw(&empty, true), draw(&game, true));
    let want = [Look::Soldier { head: Head::Helm, armour: 2 }, Look::Soldier { head: Head::Hood, armour: 0 }, Look::Soldier { head: Head::Hair, armour: 1 }];
    assert_eq!(looks, want, "painted, the window was given {looks:?}");
    assert_eq!(differ(&bare, &left), 0, "painted, the frame still drew them");
}

/// Painted, the dead at the nearest view are left for the
/// window to paint, each its own parts (`figure::Look`; the owner,
/// 2026-12-07): a plain skeleton, one of the armoured dead and the
/// necromancer - its staff and its light too, which the frame draws without
/// the painting. The frame is as it is without them.
#[test]
fn painted_dead_are_left_to_the_window() {
    use ashenfort::render::figure::Look;
    use ashenfort::render::{Camera, Frame, Renderer};
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let empty = Game::with_world(World::blank(256), 1);
    let mut game = Game::with_world(World::blank(256), 1);
    for (id, kind) in [DeadKind::Skeleton, DeadKind::Armoured, DeadKind::Necromancer].into_iter().enumerate() {
        game.skeletons.push(Skeleton::new(id as u32 + 1, 116.0 + 12.0 * id as f32, 128.0, kind));
    }
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    let draw = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        (frame.px, r.figures.iter().map(|f| f.look).collect::<Vec<_>>())
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let ((bare, _), (drawn, none)) = (draw(&empty, false), draw(&game, false));
    assert!(differ(&bare, &drawn) >= 24 && none.is_empty(), "unpainted, the frame drew {} pixels of them and left {} to the window", differ(&bare, &drawn), none.len());
    let ((bare, _), (left, looks)) = (draw(&empty, true), draw(&game, true));
    assert_eq!(looks, [Look::Skeleton, Look::Armoured, Look::Necromancer], "painted, the window was given {looks:?}");
    assert_eq!(differ(&bare, &left), 0, "painted, the frame still drew them");
}

/// Painted, the dead's beasts at the nearest view are
/// left for the window to paint, each its picture (`figure::Beast`; the
/// owner, 2026-12-07): a hound, one of the bloated dead, a crow over its
/// shadow and a giant with its club. The frame is as it is without them;
/// with the painting off it draws them.
#[test]
fn painted_beasts_of_the_dead_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    use ashenfort::sim::dead::{DeadKind, Skeleton};
    let empty = Game::with_world(World::blank(256), 1);
    let mut game = Game::with_world(World::blank(256), 1);
    for (id, (kind, x)) in [(DeadKind::Hound, 100.0), (DeadKind::Bloated, 112.0), (DeadKind::Crow, 124.0), (DeadKind::Giant, 146.0)].into_iter().enumerate() {
        game.skeletons.push(Skeleton::new(id as u32 + 1, x, 128.0, kind));
    }
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    let draw = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        (frame.px, r.beasts.iter().map(|b| b.kind).collect::<Vec<_>>())
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let ((bare, _), (drawn, none)) = (draw(&empty, false), draw(&game, false));
    assert!(differ(&bare, &drawn) >= 60 && none.is_empty(), "unpainted, the frame drew {} pixels of them and left {} to the window", differ(&bare, &drawn), none.len());
    let ((bare, _), (left, kinds)) = (draw(&empty, true), draw(&game, true));
    assert_eq!(kinds, [figure::HOUND, figure::BLOATED, figure::CROW, figure::GIANT], "painted, the window was given {kinds:?}");
    assert_eq!(differ(&bare, &left), 0, "painted, the frame still drew them");
}

/// Painted, a hauler's horse cart and hand cart at the
/// nearest view are left for the window to paint (`Renderer::beasts`,
/// `render::cart`; the owner, 2026-12-06), each with what it carries - logs,
/// or a heap in the good's colour - and the horse cart's horse: the frame is
/// as it is without them. With it off, the frame draws them.
#[test]
fn painted_carts_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    use ashenfort::sim::npc::{Cargo, Npc};
    let empty = Game::with_world(World::blank(256), 1);
    let mut game = Game::with_world(World::blank(256), 1);
    for (id, y, cart, cargo) in [(1, 120.0, 2, Cargo::Wood), (2, 136.0, 1, Cargo::Food)] {
        let mut n = Npc::new(id, 140.0, y, -(CHILD_DAYS as i32) - 1, 1_000_000);
        (n.cart, n.cargo, n.carry) = (cart, cargo, 4);
        game.npcs.push(n);
    }
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    let draw = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        (frame.px, r.beasts.iter().map(|b| (b.kind, b.load)).collect::<Vec<_>>())
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let ((bare, _), (drawn, none)) = (draw(&empty, false), draw(&game, false));
    assert!(differ(&bare, &drawn) >= 60 && none.is_empty(), "unpainted, the frame drew {} pixels of them and left {none:?} to the window", differ(&bare, &drawn));
    let ((bare, _), (left, beasts)) = (draw(&empty, true), draw(&game, true));
    assert!(beasts.contains(&(figure::WAGON, Some(figure::WOOD_LOAD))) && beasts.contains(&(figure::HORSE, None)), "painted, the window was given {beasts:?}");
    assert!(beasts.iter().any(|&(k, load)| k == figure::HAND_CART && load.is_some_and(|c| c != figure::WOOD_LOAD)), "painted, the window was given {beasts:?}");
    assert_eq!(differ(&bare, &left), 0, "painted, the frame still drew them");
}

/// Painted, a coal seam and an iron vein are holes in the
/// frame as the rock beside them is, marked for the window to paint as the
/// rock with its veins through it (`Renderer::land` 21 and 22, the rock 1).
/// With it off, the frame draws all three.
#[test]
fn painted_coal_and_iron_are_left_to_the_window() {
    use ashenfort::render::{Camera, Frame, Renderer};
    let mut game = Game::with_world(World::blank(256), 1);
    for (x, g) in [(120, G_COAL), (128, G_ROCK), (136, G_IRON)] {
        let i = game.world.idx(x, 128);
        game.world.ground[i] = g;
    }
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    let draw = |painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(&game, &cam, &mut frame, 0.0);
        let (ox, oy) = cam.origin(96, 96);
        let at = |x: i32| ((128 - oy) * 96 + x - ox) as usize;
        [120, 128, 136].map(|x| (frame.px[at(x)][3], r.land.get(at(x)).copied().unwrap_or(0)))
    };
    assert_eq!(draw(true), [(0, 21), (0, 1), (0, 22)], "painted");
    assert!(draw(false).iter().all(|&(alpha, _)| alpha != 0), "unpainted: {:?}", draw(false));
}

/// Painted, near, a field's crop is tilled soil for the
/// window to paint, whatever the crop and however grown (`Renderer::land`
/// 9): its plants are the window's, one by one. From `FIELD_ZOOM` out it is
/// its own tiled picture (ripe wheat 11, growing potatoes 14); stubble is
/// 12 at every zoom.
#[test]
fn painted_crops_near_are_tilled_soil_for_the_window() {
    use ashenfort::render::{Camera, Frame, Renderer};
    let mut game = Game::with_world(World::blank(256), 1);
    // (Each a patch larger than a far frame pixel.)
    for (x0, cover) in [(96, WHEAT * 8 + 7), (120, POTATO * 8 + 4), (144, C_STUBBLE)] {
        for y in 120..136 {
            for x in x0..x0 + 16 {
                game.world.set_field(x, y, cover);
            }
        }
    }
    let draw = |zoom: i32| {
        let cam = Camera { x: 128.0, y: 128.0, zoom };
        let mut r = Renderer::new();
        r.painted = true;
        let mut frame = Frame::new(96, 96);
        r.render(&game, &cam, &mut frame, 0.0);
        let (ox, oy) = cam.origin(96, 96);
        let at = |x: i32| (((128 - oy) / zoom) * 96 + (x - ox) / zoom) as usize;
        [104, 128, 152].map(|x| (frame.px[at(x)][3], r.land[at(x)]))
    };
    assert_eq!(draw(1), [(0, 9), (0, 9), (0, 12)], "near");
    assert_eq!(draw(2), [(0, 9), (0, 9), (0, 12)], "a step out");
    assert_eq!(draw(FIELD_ZOOM), [(0, 11), (0, 14), (0, 12)], "from afar");
}

/// Painted, a site going up is its building's picture as
/// far as the work has come (`Placed::built`), over bare earth: the frame
/// leaves the whole site open and marks it bare. Finished, it is the whole
/// picture, its footprint open as before.
#[test]
fn a_painted_site_rises_with_its_work() {
    use ashenfort::render::{Camera, Frame, Renderer};
    let mut game = Game::with_world(World::blank(256), 1);
    (game.autonomy, game.locks_off) = (false, true);
    let pose = Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 128.5, y: 128.5, dx: 0.0, dy: 1.0 };
    let id = game.place(pose).unwrap() as usize;
    let work = Kind::TownHall.build_work();
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    let draw = |game: &Game| {
        let mut r = Renderer::new();
        r.painted = true;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        let at = (48 * 96 + 48) as usize;
        (r.placed.first().map(|p| p.built), frame.px[at][3], r.dirt[at])
    };
    let b = game.buildings[id].as_mut().unwrap();
    b.progress = work / 4;
    assert_eq!(draw(&game), (Some(0.25), 0, 255), "a quarter built: a quarter of its picture, over bare earth");
    game.buildings[id].as_mut().unwrap().built = true;
    game.buildings[id].as_mut().unwrap().progress = work;
    assert_eq!(draw(&game).0, Some(1.0), "finished");
}

/// The line between two farms' land is no ruler's (the owner, 2026-12-06:
/// "none straight lines close to straight but it it is manual work not
/// industry"): it wanders, up to the bend either way - and still splits the
/// land: no pixel two farms', each farm's land in one piece, and the same
/// asked the short way (`owns`) as the long (`owns_bent`).
#[test]
fn the_line_between_two_farms_land_wanders_and_still_splits_it() {
    use ashenfort::sim::land::owns_bent;
    let (a, b, c) = ((200.5, 256.5), (290.5, 256.5), (245.5, 330.5));
    // (A point is moved less than BORDER_BEND along each axis.)
    let (ruled, reach) = (245.5, BORDER_BEND * 1.42 + 1.0);
    let (mut least, mut most) = (f32::MAX, f32::MIN);
    for y in 150..360 {
        let (mut turns, mut was) = (0, true);
        for x in 120..370 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let (mine, theirs) = (owns(a.0, a.1, &[b], px, py), owns(b.0, b.1, &[a], px, py));
            assert!(!(mine && theirs), "({x}, {y}) is both farms'");
            assert_eq!(mine, owns_bent(a.0, a.1, &[b], px, py), "the short way and the long at ({x}, {y})");
            assert_eq!(theirs, owns_bent(b.0, b.1, &[a], px, py), "the short way and the long at ({x}, {y})");
            assert!(if mine { px < ruled + reach } else { px > ruled - reach }, "({x}, {y}): further past the ruler's line than the bend");
            if mine != was {
                (turns, was) = (turns + 1, mine);
                (least, most) = (least.min(px), most.max(px));
            }
        }
        assert_eq!(turns, 1, "row {y}: one farm's land, then the other's - no island of either in the other's");
    }
    assert!(most - least >= 4.0, "the line wanders: it crosses the rows between {least} and {most}");
    // Three farms: still no pixel two farms', and hardly one nobody's.
    let (farms, mut nobodys) = ([a, b, c], 0);
    for y in 150..420 {
        for x in 120..370 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let owners = (0..3).filter(|&k| owns(farms[k].0, farms[k].1, &[farms[(k + 1) % 3], farms[(k + 2) % 3]], px, py)).count();
            assert!(owners <= 1, "({x}, {y}) is {owners} farms'");
            nobodys += (owners == 0) as u32;
        }
    }
    assert!(nobodys <= 4, "{nobodys} pixels as near two barns as each other");
    // A farm alone owns all it is asked about.
    assert!(owns(a.0, a.1, &[], 900.5, 12.5));
}

/// A wheat farm's potatoes are sown on one side of its barn, and the line
/// where its two crops meet wanders as the line between two farms' land
/// does (`land::bent`): no ruler's, and never further from it than the bend.
#[test]
fn a_farms_two_crops_meet_along_a_line_that_wanders() {
    let mut game = bare_game(2);
    game.place_built(pose(Kind::TownHall, 200.0, 256.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::House, 250.0, 220.0, 0.0, 1.0)).unwrap();
    game.place_built(pose(Kind::House, 250.0, 290.0, 0.0, -1.0)).unwrap();
    let farm = game.place_built(pose(Kind::Farm, 330.0, 256.0, -1.0, 0.0)).unwrap();
    // Wheat, and potatoes on the side below the barn - chosen for it.
    let sweep = game.buildings[farm as usize].as_mut().unwrap().sweep.as_mut().unwrap();
    (sweep.crop, sweep.second) = (WHEAT, Some((POTATO, 0.0, 1.0)));
    sweep.chosen(0);
    run(&mut game, 5 * DAY_TICKS);
    let w = &game.world;
    let (mut sown, mut over) = ([0u32; 2], 0);
    for y in 0..w.size {
        for x in 0..w.size {
            let cover = w.cover[w.idx(x, y)];
            if !is_crop(cover) {
                continue;
            }
            let below = ashenfort::sim::land::bent(x as f32, y as f32).1 > 256.0;
            assert_eq!(crop_of(cover), if below { POTATO } else { WHEAT }, "at ({x}, {y})");
            sown[below as usize] += 1;
            // (On the other side of the ruler's line: no further than the bend.)
            if below != (y as f32 > 256.0) {
                over += 1;
                assert!((y as f32 - 256.0).abs() <= BORDER_BEND + 1.0, "({x}, {y}) is further past the ruler's line than the bend");
            }
        }
    }
    assert!(sown[0] > 150 && sown[1] > 150, "both crops sown: {sown:?}");
    assert!(over >= 20, "the line wanders: {over} pixels sown on the other side of the ruler's");
}

/// A site is staked out (the owner, 2026-12-06: a building going up had no
/// edge to see): a dashed cord round its footprint, a pixel outside it, in
/// both looks - painted, smooth lines and stakes handed to the window
/// (`render::Smooth`, since 2026-12-08), none of it in the frame - and none
/// once it stands.
#[test]
fn a_site_is_staked_out_till_it_stands() {
    use ashenfort::render::{Camera, Frame, Renderer};
    let mut game = Game::with_world(World::blank(256), 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 60.5, y: 60.5, dx: 0.0, dy: 1.0 }).unwrap();
    let pose = Pose { mirror: false, span: 0, kind: Kind::Warehouse, x: 128.5, y: 128.5, dx: 0.0, dy: 1.0 };
    let id = game.place(pose).unwrap() as usize;
    let cam = Camera { x: 128.0, y: 128.0, zoom: 1 };
    // (The frame, and painted, how long the cord handed to the window is
    // in frame pixels and how many pieces its stakes are.)
    let draws = |game: &Game, painted: bool| {
        let mut r = Renderer::new();
        r.painted = painted;
        let mut frame = Frame::new(96, 96);
        r.render(game, &cam, &mut frame, 0.0);
        let cord: f32 = r.smooth.edges.iter().map(|(l, ..)| (l[2] - l[0]).hypot(l[3] - l[1])).sum();
        (frame, cord, r.smooth.fills.len())
    };
    let draw = |game: &Game, painted: bool| draws(game, painted).0;
    // The ring a pixel outside the footprint, as the frame has it.
    let ring = |f: &Frame| {
        let mut px = Vec::new();
        pose.pixels(1.0, |x, y, _, _| {
            if !pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0) {
                px.push(f.px[((y - 80) * 96 + x - 80) as usize]);
            }
        });
        px
    };
    // Painted, the cord is the window's, smooth: none of it in the frame,
    // and dashed round the ring - two pixels in three - with a stake (two
    // triangles) at each of its corners.
    let cord = |f: &Frame| ring(f).iter().filter(|p| p[3] == 200).count();
    let ((painted, length, stakes), all) = (draws(&game, true), ring(&draw(&game, true)).len());
    assert_eq!(cord(&painted), 0, "painted, no cord in the frame");
    assert!(length * 2.0 >= all as f32 && length < all as f32, "a dashed cord round the site, painted: {length:.0} pixels long, the ring {all}");
    assert!(stakes >= 8, "a stake at each corner, painted: {stakes} pieces");
    // The pixel look: the same pixels changed, against the frame with it built.
    let site = draw(&game, false);
    game.buildings[id].as_mut().unwrap().built = true;
    assert_eq!(draws(&game, true).1, 0.0, "none once it stands");
    let built = draw(&game, false);
    let changed = ring(&site).iter().zip(ring(&built)).filter(|(a, b)| **a != *b).count();
    assert!(changed * 2 >= all, "a cord round the site in the pixel look: {changed} of {all} pixels of the ring differ");
}

/// Painted, a painted building's fire - a fire pit's, a
/// forge's, a smelter's, an oven's - is its picture's own: the frame leaves
/// its embers and the ash of its plan (a fire's bed, a forge's soot) open,
/// where it drew them as pixels before 2026-12-08. Ash a fire has charred a
/// building to stays the frame's. With the painting off it draws them all.
#[test]
fn painted_fires_are_the_pictures_own() {
    use ashenfort::render::{Camera, Frame, Renderer};
    use ashenfort::world::{M_ASH, M_EMBER};
    for kind in [Kind::FirePit, Kind::Smithy, Kind::Smelter, Kind::Bakery] {
        let mut game = Game::with_world(World::blank(256), 1);
        game.place_built(pose(Kind::TownHall, 40.0, 40.0, 0.0, 1.0)).unwrap();
        let at = game.place_built(pose(kind, 128.5, 128.5, 0.0, -1.0)).unwrap();
        let draw = |game: &Game, painted: bool| {
            let mut r = Renderer::new();
            r.painted = painted;
            let mut frame = Frame::new(128, 128);
            r.render(game, &Camera { x: 128.0, y: 128.0, zoom: 1 }, &mut frame, 0.0);
            frame.px
        };
        let p = game.buildings[at as usize].as_ref().unwrap().pose;
        // (Not its work floor's: a smithy's coal by the forge is the yard's.)
        let floor = p.floor_part().map(|k| p.parts()[k]);
        let mut fire = Vec::new();
        p.pixels(0.0, |x, y, u, v| {
            let m = game.world.cover[game.world.idx(x as usize, y as usize)];
            if (m == M_EMBER || m == M_ASH) && !floor.is_some_and(|f| f.holds(u, v, 0.0)) {
                fire.push(((y - 64) as usize * 128 + (x - 64) as usize, (x, y)));
            }
        });
        assert!(!fire.is_empty(), "{kind:?}: no embers or ash in its plan");
        let (plain, left) = (draw(&game, false), draw(&game, true));
        // (Open: a hole, or one with a shade blended onto it - never solid.)
        let shut: Vec<_> = fire.iter().filter(|&&(i, _)| !(plain[i][3] == 255 && left[i][3] < 200)).map(|&(i, (x, y))| (x, y, game.world.cover[game.world.idx(x as usize, y as usize)], plain[i][3], left[i][3])).collect();
        assert!(shut.is_empty(), "{kind:?}: the frame did not leave its fire open: {shut:?} of {}", fire.len());
        // (Charred: a pixel of its roof turned to ash stays the frame's.)
        let mut roof = None;
        p.pixels(0.0, |x, y, _, _| {
            let i = game.world.idx(x as usize, y as usize);
            if roof.is_none() && game.world.cover[i] != M_EMBER && game.world.cover[i] != M_ASH && ashenfort::world::stands_up(game.world.cover[i]) {
                roof = Some((x, y));
            }
        });
        let (x, y) = roof.unwrap();
        let i = game.world.idx(x as usize, y as usize);
        game.world.cover[i] = M_ASH;
        let charred = draw(&game, true);
        assert_ne!(charred[(y - 64) as usize * 128 + (x - 64) as usize][3], 0, "{kind:?}: charred ash left open");
    }
}

/// Painted, at the nearest view, a charcoal kiln is left
/// to the window (2026-12-08): its wood stacked, earthed over and burning,
/// and its coal a loose heap tinted to it - none of it the frame's pixels;
/// with the painting off the frame draws it.
#[test]
fn painted_kilns_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    for (state, want) in [(0, figure::THING_KILN_WOOD), (1, figure::THING_KILN_MOUND), (2, figure::GOOD_HEAP)] {
        let mut game = Game::with_world(World::blank(256), 1);
        game.place_built(pose(Kind::TownHall, 40.0, 40.0, 0.0, 1.0)).unwrap();
        let at = game.place_built(pose(Kind::CharcoalBurner, 128.5, 140.5, 0.0, 1.0)).unwrap();
        let b = game.buildings[at as usize].as_mut().unwrap();
        match state {
            0 => b.input = KILN_WOOD as u8,
            1 => b.kiln = 500,
            _ => b.stored = KILN_COAL as u8,
        }
        let (kx, ky) = b.pose.world(0.0, -17.0);
        let draw = |painted: bool| {
            let mut r = Renderer::new();
            r.painted = painted;
            let mut frame = Frame::new(128, 128);
            r.render(&game, &Camera { x: 128.0, y: 128.0, zoom: 1 }, &mut frame, 0.0);
            (frame.px, r.beasts.iter().filter(|b| b.kind == figure::GOOD).map(|b| (b.pick, b.x, b.y)).collect::<Vec<_>>())
        };
        let ((plain, none), (left, given)) = (draw(false), draw(true));
        assert!(none.is_empty(), "{state}: unpainted, {none:?} were given the window");
        assert!(given.iter().any(|&(p, x, y)| p == want && (x - kx).abs() < 0.5 && (y - ky).abs() < 0.5), "{state}: painted, the window was given {given:?}");
        // (Its middle: the frame's pixel unpainted, left as it lies painted.)
        let i = (ky as usize - 64) * 128 + (kx as usize - 64);
        assert_ne!(plain[i], left[i], "{state}: the frame drew the kiln over the painting");
    }
}

/// Painted, at the nearest view, a yard's rail of planks
/// and a work floor's split rail are left to the window side by side
/// (`figure::RAIL`), and what stands on a smithy's, a weaponsmith's and a
/// smelter's work floor (`figure::THING`; 2026-12-08): the frame leaves
/// their pixels open. With the painting off it draws them.
#[test]
fn painted_rails_and_work_floors_are_left_to_the_window() {
    use ashenfort::render::{figure, Camera, Frame, Renderer};
    let cases = [
        (Kind::Yard, 4, false, vec![]),
        (Kind::StorageYard, 4, false, vec![]),
        (Kind::Smithy, 2, true, vec![figure::THING_TROUGH, figure::THING_TOOL_RACK, figure::GOOD_HEAP]),
        (Kind::Weaponsmith, 2, true, vec![figure::THING_TROUGH, figure::THING_GRINDSTONE, figure::THING_MAIL_STAND]),
        (Kind::Smelter, 2, true, vec![figure::GOOD_HEAP]),
        (Kind::Carpenter, 2, true, vec![]),
    ];
    for (kind, sides, split, want) in cases {
        let mut game = Game::with_world(World::blank(256), 1);
        game.place_built(pose(Kind::TownHall, 40.0, 40.0, 0.0, 1.0)).unwrap();
        let at = game.place_built(pose(kind, 128.5, 128.5, 0.0, 1.0)).unwrap();
        let draw = |painted: bool| {
            let mut r = Renderer::new();
            r.painted = painted;
            let mut frame = Frame::new(128, 128);
            r.render(&game, &Camera { x: 128.0, y: 128.0, zoom: 1 }, &mut frame, 0.0);
            (frame.px, r.beasts.clone())
        };
        let ((plain, none), (left, given)) = (draw(false), draw(true));
        assert!(none.is_empty(), "{kind:?}: unpainted, the window was given some");
        let rails: Vec<_> = given.iter().filter(|b| b.kind == figure::RAIL).collect();
        assert_eq!(rails.len(), sides, "{kind:?}: its rail's sides");
        assert!(rails.iter().all(|b| (b.pick == 1) == split && b.lift > 3.0), "{kind:?}: a rail the wrong kind or short");
        let things: Vec<u8> = given.iter().filter(|b| b.kind == figure::THING).map(|b| b.pick).collect();
        assert!(want.iter().all(|w| things.contains(w)), "{kind:?}: the window was given {things:?}, not all of {want:?}");
        let p = game.buildings[at as usize].as_ref().unwrap().pose;
        let mut shut = Vec::new();
        p.rails(|x, y, _, _, _, _| {
            let i = (y - 64) as usize * 128 + (x - 64) as usize;
            if !(plain[i][3] == 255 && left[i][3] < 200) {
                shut.push((x, y));
            }
        });
        assert!(shut.is_empty(), "{kind:?}: the frame did not leave its rail open at {shut:?}");
    }
}

/// Fuel for the house still carried by day - the evening's walk home cut
/// short - goes home and into the house; before (the owner's save,
/// 2026-12-10) a store would not take it and the villager was sent to one
/// with it over and over, turning round at its door all day.
#[test]
fn a_home_load_carried_by_day_goes_home() {
    let mut game = bare_game(91);
    game.clock.tick = (DAY_TICKS as f32 * 0.45) as u64;
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let yard = game.place_built(pose(Kind::StorageYard, 330.0, 300.0, 0.0, -1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 160.0, 320.0, 0.0, -1.0)).unwrap();
    game.add_settlers(2);
    game.set_stock(Cargo::Food, 200);
    run(&mut game, 1);
    let door = game.buildings[yard as usize].as_ref().unwrap().door_px();
    let k = game.npcs.iter().position(|n| n.adult(game.clock.day())).expect("a grown-up");
    game.npcs[k].home = house;
    game.buildings[house as usize].as_mut().unwrap().input = 0;
    let n = &mut game.npcs[k];
    (n.x, n.y, n.at, n.dest, n.state, n.timer) = (door.0, door.1, yard, yard, ashenfort::sim::npc::State::Wait, 0);
    (n.cargo, n.carry, n.home_load, n.drop) = (Cargo::Wood, 10, true, u16::MAX);
    n.path.clear();
    run(&mut game, DAY_TICKS / 6);
    let n = &game.npcs[k];
    assert!(n.carry == 0 && !n.home_load, "still carrying {} {:?} home ({:?})", n.carry, n.cargo, n.state);
    assert!(game.buildings[house as usize].as_ref().unwrap().input > 0, "the wood in the house");
}

/// A neighbour's loose things - its barrels, crates and stacks - are built
/// over, not in the way (the owner, 2026-12-10: "boxes should be buildable
/// areas still"); its body never is. Pulled down again, the new building
/// gives the things back; the old one pulled down leaves no hole in the
/// new.
#[test]
fn loose_things_are_built_over_and_given_back() {
    let mut game = bare_game(92);
    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
    let mut found = None;
    'kinds: for kind in [Kind::Carpenter, Kind::Bakery, Kind::Brewery, Kind::Tannery, Kind::Smithy, Kind::Weaver] {
        let mut g = bare_game(92);
        g.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
        let old = g.place_built(pose(kind, 300.5, 300.5, 0.0, 1.0)).unwrap();
        let body = g.buildings[old as usize].as_ref().unwrap().pose;
        for dy in -50..=50 {
            for dx in -50..=50 {
                for (ux, uy) in [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)] {
                    let p = pose(Kind::Market, 300.5 + dx as f32, 300.5 + dy as f32, ux, uy);
                    let loose = p.clutter_round(&g.world, &g.buildings);
                    let mut on_loose = None;
                    let mut on_body = false;
                    p.pixels(0.0, |x, y, _, _| {
                        on_body |= body.contains(x as f32 + 0.5, y as f32 + 0.5, 1.0);
                        if loose.contains(&(x, y)) {
                            on_loose = Some((x, y));
                        }
                    });
                    if let (Some(px), false) = (on_loose, on_body) {
                        if g.check_place(&p).is_ok() {
                            found = Some((kind, p, px));
                            game = g;
                            break 'kinds;
                        }
                    }
                }
            }
        }
    }
    let (kind, p, (x, y)) = found.expect("a market fits over some building's loose things");
    let i = game.world.idx(x as usize, y as usize);
    let thing = game.world.cover[i];
    let new = game.place_built(p).unwrap();
    assert!(game.world.cover[i] >= C_BUILDING && game.world.cover[i] != thing || p.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0), "{kind:?}'s thing built over");
    let held: Vec<(i32, i32)> = {
        let mut v = Vec::new();
        p.pixels(0.0, |x, y, _, _| if game.world.cover[game.world.idx(x as usize, y as usize)] >= C_BUILDING { v.push((x, y)) });
        v
    };
    // The market pulled down: the thing back.
    game.apply(Command::Bulldoze(p.x, p.y)).unwrap();
    run(&mut game, 1);
    assert!(game.buildings[new as usize].as_ref().is_none_or(|b| b.kind() != Kind::Market), "pulled down");
    assert_eq!(game.world.cover[i], thing, "{kind:?}'s thing given back");
    // Built over again, and the old one pulled down: the market whole.
    game.place_built(p).unwrap();
    let old = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == kind)).unwrap();
    let at = game.buildings[old].as_ref().unwrap().pose;
    game.apply(Command::Bulldoze(at.x, at.y)).unwrap();
    run(&mut game, 1);
    let holes: Vec<_> = held.iter().filter(|&&(x, y)| game.world.cover[game.world.idx(x as usize, y as usize)] < C_BUILDING).collect();
    assert!(holes.is_empty(), "the market holed at {holes:?}");
}

/// A building may stand on part of a neighbour's door cell, so long as the
/// door's step stays open and the cell walkable (the owner, 2026-12-10);
/// on the step itself it may not.
#[test]
fn a_building_may_come_up_to_a_door_but_not_onto_its_step() {
    let mut game = bare_game(93);
    game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
    let h = game.place_built(pose(Kind::House, 300.5, 300.5, 0.0, 1.0)).unwrap();
    let door = game.buildings[h as usize].as_ref().unwrap().door;
    let (dx, dy) = (door.0 as f32, door.1 as f32);
    let cell = |x: f32| (x as i32 / CELL as i32 * CELL as i32) as f32;
    // A fire pit (round, 7 px across) to the door's side: its edge on the
    // door cell's far column, then on the step.
    let r = pose(Kind::FirePit, 0.0, 0.0, 0.0, 1.0).radius();
    let near = pose(Kind::FirePit, cell(dx) + CELL as f32 - 0.5 + r, dy, 0.0, 1.0);
    assert!(near.contains(cell(dx) + CELL as f32 - 0.5, dy, 0.0) || near.contains(cell(dx) + CELL as f32 - 0.5, dy + 1.0, 0.0), "the pit reaches onto the door cell");
    assert_ne!(game.check_place(&near), Err("BLOCKS A DOOR"), "on the cell's far column: allowed");
    let onto = pose(Kind::FirePit, dx, dy + r - 0.5, 0.0, 1.0);
    assert_eq!(game.check_place(&onto), Err("BLOCKS A DOOR"), "on its step: refused");
}
