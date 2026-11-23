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
    let (mut in_row, mut backs) = (0, 0);
    for (i, a) in homes.iter().enumerate() {
        let near = |along_want: f32, across_want: f32, same: bool| {
            homes.iter().enumerate().any(|(j, b)| {
                let (rx, ry) = (b.x - a.x, b.y - a.y);
                let (along, across) = (-rx * a.dy + ry * a.dx, rx * a.dx + ry * a.dy);
                let dot = a.dx * b.dx + a.dy * b.dy;
                j != i && (along.abs() - along_want).abs() < 1.5 && (across - across_want).abs() < 1.5 && if same { dot > 0.99 } else { dot < -0.99 }
            })
        };
        // (Wall to wall: 19 wide, a pixel between.)
        in_row += near(20.0, 0.0, true) as usize;
        // (Back to back: the two gardens a pixel apart.)
        backs += near(0.0, -44.0, false) as usize;
    }
    let n = homes.len();
    assert!(n >= 20, "a town of houses: {n}");
    assert!(in_row * 3 >= n * 2, "most houses stand wall to wall in a row: {in_row} of {n}");
    assert!(backs >= 4, "rows stand back to back: {backs} of {n}");
    assert!(homes.iter().all(|h| h.span == 0), "every kitchen garden behind its house");
}
