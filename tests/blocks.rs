//! The villagers' own town, laid out in blocks (the owner, 2026-11-23):
//! cottages in rows a pixel apart, two rows back to back, their kitchen
//! gardens behind.

use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::Game;

#[test]
fn the_villagers_build_their_houses_in_blocks() {
    let mut game = Game::new(2048, 1);
    game.stand_in = true;
    let c = 1024.0;
    game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 }).expect("the town hall");
    for _ in 0..10 * DAY_TICKS {
        game.tick();
    }
    let homes: Vec<Pose> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House).map(|b| b.pose).collect();
    // Each house's neighbours in its own terms: along its front, and out of it.
    let (mut in_row, mut backs, mut in_block) = (0, 0, 0);
    for (i, a) in homes.iter().enumerate() {
        let near = |along_want: f32, across_want: f32, same: bool| {
            homes.iter().enumerate().any(|(j, b)| {
                let (rx, ry) = (b.x - a.x, b.y - a.y);
                let (along, across) = (-rx * a.dy + ry * a.dx, rx * a.dx + ry * a.dy);
                let dot = a.dx * b.dx + a.dy * b.dy;
                j != i && (along.abs() - along_want).abs() < 1.5 && (across - across_want).abs() < 1.5 && if same { dot > 0.99 } else { dot < -0.99 }
            })
        };
        // (Wall to wall: 19 wide, a pixel between. Back to back: the two
        // gardens a pixel apart.)
        let (row, back) = (near(20.0, 0.0, true), near(0.0, -44.0, false));
        in_row += row as usize;
        backs += back as usize;
        in_block += (row || back) as usize;
    }
    let n = homes.len();
    assert!(n >= 20, "a town of houses: {n}");
    assert!(in_block * 5 >= n * 4, "four houses in five stand in a block, wall to wall or back to back with another: {in_block} of {n}");
    // (Two in five: over six seeds it is 44 to 92 in a hundred, whatever
    // else in the game shifts the dice - measured 2026-11-24.)
    assert!(in_row * 5 >= n * 2, "two in five at least wall to wall in a row: {in_row} of {n}");
    assert!(backs * 4 >= n, "a quarter at least back to back with the block's other row: {backs} of {n}");
    // (A house marked on its own, on ground behind it that does not grow,
    // may have its garden beside it: no more than one in ten.)
    let beside = homes.iter().filter(|h| h.span != 0).count();
    assert!(beside * 10 <= n, "kitchen gardens behind their houses: {beside} of {n} beside");
    // Built tight, but nobody's door shut: no building on the lane before
    // another's door (its front wall out past the cell it opens onto).
    // (A war camp's kitchen tent is laid out with its tents round it, by
    // `camp.rs`, not founded: left out.)
    let doorless = |k: Kind| matches!(k, Kind::Bridge | Kind::StoneWall | Kind::Moat | Kind::FirePit | Kind::CampFire | Kind::Tent | Kind::StorageYard | Kind::FieldCamp);
    let all: Vec<Pose> = game.buildings.iter().flatten().map(|b| b.pose).collect();
    let mut shut = Vec::new();
    for (i, b) in all.iter().enumerate().filter(|(_, b)| !doorless(b.kind)) {
        let lane = (1..=(CELL as u32 + DOOR_LANE)).flat_map(|t| (-3..=3).map(move |s| b.world(s as f32, b.front() + t as f32)));
        for (x, y) in lane {
            if let Some((j, o)) = all.iter().enumerate().find(|&(j, o)| j != i && o.contains(x, y, 0.0)) {
                shut.push(format!("{:?} at ({:.0}, {:.0}) by {:?} ({j})", b.kind, b.x, b.y, o.kind));
                break;
            }
        }
    }
    shut.dedup();
    assert!(shut.is_empty(), "doors shut: {shut:?}");
}
