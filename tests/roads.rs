//! Stone roads in a town of the villagers' own (the owner, 2026-11-24:
//! the first by midsummer).

use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::Game;
use final_defense::world::G_PAVED;

#[test]
fn the_first_stone_roads_are_laid_by_midsummer() {
    // (Of six towns tried, the one slowest to stone.)
    let mut game = Game::new(2048, 2);
    game.stand_in = true;
    game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1024.0, y: 1024.0, dx: 0.0, dy: 1.0 }).expect("the town hall");
    game.plan_by_hall();
    while game.clock.day() < SEASON_DAYS + SEASON_DAYS / 2 {
        game.tick();
    }
    let paved = game.world.ground.iter().filter(|&&g| g == G_PAVED).count();
    assert!(game.buildings.iter().flatten().any(|b| b.kind() == Kind::Mine && b.built), "a stone mine by midsummer");
    // (300 until 2026-11-25, when a fifth less stone was mined: 288.)
    assert!(paved >= 250, "stone roads by midsummer: {paved} px");
}
