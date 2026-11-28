//! A whole town on a generated map, nobody playing (`dokumentation/testing-plan.md`,
//! phase 5): run for a season, it must not stall. Each working hour the
//! test asks every workplace and site why it is not working (`sim::why`);
//! what holds for a whole working day is a stall.

use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::npc::Cargo;
use final_defense::sim::why::Why;
use final_defense::sim::Game;
use std::collections::BTreeMap;

#[test]
fn a_town_of_its_own_runs_a_season_without_stalling() {
    let mut game = Game::new(2048, 1);
    game.stand_in = true;
    let c = 1024.0;
    game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 }).expect("the town hall");
    game.plan_by_hall();
    // Per building, for the day so far: whether every working-hour look
    // found it so (workers idle; a site with its material and no builder; a
    // site short of wood with wood in store).
    let mut today: BTreeMap<u16, [bool; 3]> = BTreeMap::new();
    let mut looks = 0;
    let mut stalls: Vec<String> = Vec::new();
    let mut day = game.clock.day();
    // (No iron mine before a coal mine: the owner, 2026-11-20.)
    let mut iron_before_coal = false;
    for _ in 0..SEASON_DAYS as usize * DAY_TICKS as usize {
        game.tick();
        let has = |k: Kind| game.buildings.iter().flatten().any(|b| b.kind() == k);
        iron_before_coal |= has(Kind::IronMine) && !has(Kind::CoalMine);
        if game.clock.day() != day {
            // The day is over: what held all day long is a stall.
            if looks >= 6 {
                for (&i, flags) in &today {
                    let name = game.buildings.get(i as usize).and_then(|b| b.as_ref()).map_or("GONE", |b| b.kind().name());
                    for (k, what) in ["workers with nothing to do", "a site with its material and no builder", "a site short of wood with wood in store"].iter().enumerate() {
                        if flags[k] {
                            stalls.push(format!("day {day}: {name} {i}: {what}"));
                        }
                    }
                }
            }
            (day, looks) = (game.clock.day(), 0);
            today.clear();
            continue;
        }
        if !game.clock.tick.is_multiple_of(DAY_TICKS as u64 / 24) || game.at_rest() {
            continue;
        }
        let wood = game.stock(Cargo::Wood);
        let first = looks == 0;
        looks += 1;
        for i in 0..game.buildings.len() as u16 {
            // (No reason - finished, or gone: no stall.)
            let why = game.why(i);
            let now = [why == Some(Why::Idle), why == Some(Why::NoBuilder), why == Some(Why::NoMaterial(Cargo::Wood)) && wood >= 50];
            // (One first seen after the day's first look has not held it all day.)
            let flags = today.entry(i).or_insert([first; 3]);
            for k in 0..3 {
                flags[k] &= now[k];
            }
        }
    }
    assert!(game.villagers() > 40, "the town lived: {} villagers", game.villagers());
    assert!(stalls.is_empty(), "stalls:\n{}", stalls.join("\n"));
    assert!(!iron_before_coal, "an iron mine was marked before any coal mine");
}
