//! Proofs of the bugs the audit of 2026-11-24 found
//! (`dokumentation/audit-2026-11-24.md`): each says what should be, and
//! failed till its bug was fixed.

use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::dead::{DeadKind, Skeleton};
use final_defense::sim::npc::Cargo;
use final_defense::sim::Game;
use final_defense::world::*;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

fn bare_game(world: World, seed: u64) -> Game {
    let mut game = Game::with_world(world, seed);
    game.autonomy = false;
    game.trader_day = u32::MAX;
    game
}

/// Two cottages joined into a town house: the second's household lives in
/// the town house after. (Fixed 2026-11-24, `content::finish_joins`: till
/// then they kept the cottage that was gone as their home -
/// `join_houses` looked for them in `Game::npcs` while `step_npcs` had
/// taken the villagers out of it.)
#[test]
fn the_joined_cottages_household_lives_in_the_town_house() {
    let mut game = bare_game(World::blank(512), 5);
    game.place_built(pose(Kind::TownHall, 256.0, 200.0, 0.0, 1.0)).unwrap();
    let a = game.place_built(pose(Kind::House, 200.5, 300.5, 0.0, 1.0)).unwrap();
    let b = game.place_built(pose(Kind::House, 200.5 - ROW_PLOT, 300.5, 0.0, 1.0)).unwrap();
    game.add_settlers(TOWN_HOUSE_PEOPLE as _);
    game.set_stock(Cargo::Food, 5_000);
    game.set_stock(Cargo::Wood, 500);
    let mut joined = false;
    for _ in 0..7 * DAY_TICKS {
        game.tick();
        if game.buildings[a as usize].as_ref().is_some_and(|h| h.kind() == Kind::TownHouse) {
            joined = true;
            break;
        }
    }
    assert!(joined, "the two cottages joined");
    let residents = game.buildings[a as usize].as_ref().unwrap().residents as usize;
    let living = game.npcs.iter().filter(|n| n.home == a).count();
    let left = game.npcs.iter().filter(|n| n.home == b).count();
    assert_eq!(left, 0, "villagers whose home is still the cottage that is gone");
    assert_eq!(residents, living, "the town house's residents are the villagers living in it");
}

/// One of the dead in the town, a pond between it and the nearest house
/// that would burn: it finds its way round and sets the house alight.
/// (Fixed 2026-11-24, `dead::by_its_way` and `by_a_way_round`: till then
/// it walked straight at the house, `dead::shamble`, and stood at the pond
/// for good - as at a mountain's spur or a building already burning.)
#[test]
fn the_dead_find_their_way_round_a_pond() {
    let mut world = World::blank(512);
    for y in 220..290 {
        for x in 220..250 {
            world.ground[y * 512 + x] = G_WATER;
        }
    }
    let mut game = bare_game(world, 4);
    game.place_built(pose(Kind::TownHall, 420.0, 256.0, 0.0, 1.0)).unwrap();
    let house = game.place_built(pose(Kind::House, 300.0, 256.0, 1.0, 0.0)).unwrap();
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 40 {
        game.tick();
    }
    let mut s = Skeleton::new(1, 200.0, 240.0, DeadKind::Skeleton);
    s.reached = true;
    game.skeletons.push(s);
    // (Alight at some time in the two days: once it is burnt down its
    // place may be another building's.)
    let mut burnt = false;
    for _ in 0..2 * DAY_TICKS {
        game.tick();
        burnt |= game.buildings[house as usize].as_ref().is_none_or(|b| b.burning > 0);
    }
    let at = game.skeletons.first().map(|d| (d.x, d.y));
    assert!(burnt, "two days on the house 60 px beyond the pond stands untouched; the skeleton at {at:?}");
}

/// No building's own yard - its barrels, racks, benches - stands on the cell
/// its door opens onto: at every heading the cell is open to walking.
/// (Fixed 2026-11-24, `Pose::stamp`: an alehouse's barrels and a forager's
/// racks shut their own doors at some headings.)
#[test]
fn no_building_shuts_its_own_door() {
    use final_defense::sim::building::NONE;
    // (Not a hauler's: its door is in its own cart yard.)
    let kinds = [
        Kind::Alehouse, Kind::Forager, Kind::Tavern, Kind::Bakery, Kind::Smithy, Kind::Brewery, Kind::Mill, Kind::Hunter, Kind::Woodcutter, Kind::Warehouse, Kind::Carpenter, Kind::Weaver, Kind::Tannery, Kind::Potter, Kind::TileKiln,
        Kind::Leatherworker, Kind::Weaponsmith, Kind::Arrowsmith, Kind::Stable, Kind::House, Kind::TownHouse, Kind::Archery, Kind::Swordsmen, Kind::Armory, Kind::HayCutter, Kind::CharcoalBurner, Kind::FireBrigade, Kind::Market,
    ];
    // Sixteen headings, and a few off the grid's lines.
    let headings: Vec<(f32, f32)> = (0..16).map(|k| (k as f32 / 16.0 * std::f32::consts::TAU).sin_cos()).chain([(0.3f32, 0.954), (-0.6, 0.8), (0.96, 0.28)]).collect();
    let mut shut = Vec::new();
    for kind in kinds {
        for &(dy, dx) in &headings {
            // (Each of its layouts, at four places against the grid of cells.)
            for span in 0..kind.layouts().max(1) {
                for (x, y) in [(300.5, 300.5), (301.5, 302.5), (303.5, 301.5), (302.5, 303.5)] {
                    let mut game = bare_game(World::blank(512), 1);
                    game.locks_off = true;
                    game.place_built(pose(Kind::TownHall, 120.0, 120.0, 0.0, 1.0)).unwrap();
                    let Ok(i) = game.place_built(Pose { span, ..pose(kind, x, y, dx, dy) }) else { continue };
                    assert!(i != NONE);
                    let door = game.buildings[i as usize].as_ref().unwrap().door;
                    // (The grid made whole from the map as it stands: the
                    // running game's is patched a little later.)
                    let nav = final_defense::sim::nav::Nav::new(&game.world);
                    let cell = (door.0 as i32 / CELL as i32, door.1 as i32 / CELL as i32);
                    // (And a way from it out into the open, far from the building.)
                    let mut way = Vec::new();
                    let out = nav.search(cell, (30, 100), 20_000, &mut way) == final_defense::sim::nav::Search::Found;
                    if nav.cost_at(cell.0, cell.1) == 0 || !out {
                        shut.push(format!("{kind:?} layout {span} at ({x},{y}) facing ({dx:.2},{dy:.2})"));
                    }
                }
            }
        }
    }
    assert!(shut.is_empty(), "{} doors shut by the building's own yard: {:?}", shut.len(), &shut[..shut.len().min(12)]);
}

/// No building shuts a neighbour's door, nor has its own shut by a
/// neighbour: a woodbox, a crate, a garden's posts or a pen's fence on the
/// cell a door opens onto is taken up (`Game::clear_doors`), and no door is
/// found on a fence (`Pose::find_door`). (The audit, 2026-11-24: a house
/// founded with its door on a stone mine's horse pen, a fire brigade's door
/// under a town house's woodbox, a farm's under a crate: built, and nobody
/// could walk in.)
#[test]
fn no_neighbour_shuts_a_door() {
    // (Four headings and one between; a second building every 12 px round the first.)
    let headings = [(0.0f32, 1.0f32), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (0.707, -0.707)];
    let (mut shut, mut placed) = (Vec::new(), 0);
    for first in [Kind::Mine, Kind::FireBrigade, Kind::Farm] {
        for second in [Kind::House, Kind::TownHouse] {
            for &(dy, dx) in &headings {
                for ox in (-60..=60).step_by(12) {
                    for oy in (-60..=60).step_by(12) {
                        // (A slab of rock for the mine to stand on.)
                        let mut world = World::blank(512);
                        if first == Kind::Mine {
                            for i in (270..331).flat_map(|y| (270..331).map(move |x| y * 512 + x)) {
                                world.ground[i] = G_ROCK;
                            }
                            world.find_nodes();
                        }
                        let mut game = bare_game(world, 1);
                        game.locks_off = true;
                        game.place_built(pose(Kind::TownHall, 100.0, 100.0, 0.0, 1.0)).unwrap();
                        let (cx, cy) = game.world.nodes.first().map_or((300.5, 300.5), |n| (n.0, n.1));
                        let a = game.place_built(pose(first, cx, cy, 0.0, 1.0)).unwrap();
                        let Ok(b) = game.place_built(pose(second, cx + ox as f32, cy + oy as f32, dx, dy)) else { continue };
                        placed += 1;
                        for _ in 0..120 {
                            game.tick();
                        }
                        let nav = final_defense::sim::nav::Nav::new(&game.world);
                        for i in [a, b] {
                            let door = game.buildings[i as usize].as_ref().unwrap().door;
                            if nav.cost_at(door.0 as i32 / CELL as i32, door.1 as i32 / CELL as i32) == 0 {
                                shut.push(format!("{first:?} with a {second:?} at ({ox},{oy}) facing ({dx:.2},{dy:.2}): the {:?}'s door", if i == a { first } else { second }));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(placed > 1_000, "the neighbours were placed: {placed}");
    assert!(shut.is_empty(), "{} doors shut of {placed} pairs: {:?}", shut.len(), &shut[..shut.len().min(12)]);
}
