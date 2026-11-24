use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::Game;
#[test]
fn dbg() {
    for seed in [1u64, 2, 3, 4, 5, 6] {
        let mut game = Game::new(2048, seed);
        game.stand_in = true;
        game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1024.0, y: 1024.0, dx: 0.0, dy: 1.0 }).unwrap();
        for _ in 0..12 * DAY_TICKS { game.tick(); }
        let homes: Vec<Pose> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House).map(|b| b.pose).collect();
        let (mut in_row, mut backs, mut street) = (0, 0, 0);
        for (i, a) in homes.iter().enumerate() {
            let near = |along_want: f32, across_want: f32, same: bool, tol: f32| homes.iter().enumerate().any(|(j, b)| {
                let (rx, ry) = (b.x - a.x, b.y - a.y);
                let (along, across) = (-rx * a.dy + ry * a.dx, rx * a.dx + ry * a.dy);
                let dot = a.dx * b.dx + a.dy * b.dy;
                j != i && (along.abs() - along_want).abs() < tol && (across - across_want).abs() < tol && if same { dot > 0.99 } else { dot < -0.9 }
            });
            in_row += near(20.0, 0.0, true, 1.5) as usize;
            backs += near(0.0, -44.0, false, 1.5) as usize;
            street += near(0.0, 32.0, false, 4.0) as usize;
        }
        eprintln!("seed {seed}: houses {} in a row {} back to back {} across a street {}", homes.len(), in_row, backs, street);
    }
}
