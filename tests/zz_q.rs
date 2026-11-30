// Throwaway (not committed).
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::Game;
#[test]
#[ignore]
fn quarry() {
    let mut game = Game::new(2048, 2);
    game.stand_in = true;
    game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1024.0, y: 1024.0, dx: 0.0, dy: 1.0 }).unwrap();
    game.plan_by_hall();
    let mut day = 99;
    while game.clock.day() < SEASON_DAYS + SEASON_DAYS / 2 {
        game.tick();
        if game.clock.day() != day && game.clock.day_frac() > 0.5 {
            day = game.clock.day();
            let q = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Mine).map(|b| (b.progress, b.builders, (b.pose.x - 1024.0).hypot(b.pose.y - 1024.0) as u32));
            let sites: Vec<String> = game.buildings.iter().flatten().filter(|b| !b.built).map(|b| format!("{:?}{}", b.kind(), b.builders)).collect();
            let building = game.npcs.iter().filter(|n| format!("{:?}", n.state) == "Build").count();
            use ashenfort::sim::npc::Cargo;
            let qg = game.buildings.iter().flatten().find(|b| b.kind() == Kind::Mine).map(|b| (b.goods[Cargo::Wood as usize], b.goods[Cargo::Stone as usize], Kind::Mine.build_costs()));
            println!("day {day} noon: quarry {q:?} goods {qg:?} | wood {} stone {} spears {} wshields {} | builders at work {building} | sites {}", game.count(Cargo::Wood), game.count(Cargo::Stone), game.count(Cargo::WoodSpears), game.count(Cargo::WoodShields), sites.join(" "));
        }
    }
}
