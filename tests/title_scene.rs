//! The title screen's scene (the owner, 2026-11-24): a town at dusk behind
//! the menu, built out, its lanes and houses at every angle - not a game. Dry or in a thunderstorm as asked; for three
//! minutes it stays at dusk, nothing in it burns, nobody comes or goes, and
//! horse carts pass along its road.

use final_defense::scene::Scene;
use final_defense::sim::building::Kind;

#[test]
fn the_title_scene_is_a_quiet_town_at_dusk() {
    for rain in [false, true] {
        let mut s = Scene::new(rain);
        for kind in [Kind::Tavern, Kind::FirePit, Kind::Dock, Kind::House] {
            assert!(s.game.buildings.iter().flatten().any(|b| b.built && b.kind() == kind), "{kind:?} in the scene");
        }
        // Built out (the owner, 2026-11-24: "a lot more built out", "more
        // dynamic angles for buildings and roads"): a town of many houses,
        // its workshops, market and hall; its buildings turned every which
        // way, few of them square to the frame; its road no straight line.
        let built: Vec<_> = s.game.buildings.iter().flatten().filter(|b| b.built).collect();
        let houses = built.iter().filter(|b| b.kind().is_home()).count();
        assert!(houses >= 50, "a town of houses: {houses}");
        for kind in [Kind::TownHall, Kind::Market, Kind::Mill, Kind::Smithy, Kind::Bakery, Kind::Warehouse, Kind::StorageYard, Kind::Well, Kind::Alehouse, Kind::Tower] {
            assert!(built.iter().any(|b| b.kind() == kind), "{kind:?} in the scene");
        }
        let square = built.iter().filter(|b| b.pose.dx.abs() < 0.05 || b.pose.dy.abs() < 0.05).count();
        assert!(square * 5 <= built.len(), "few square to the frame: {square} of {}", built.len());
        let mut headings: Vec<i32> = built.iter().map(|b| (b.pose.dy.atan2(b.pose.dx).to_degrees() / 15.0).round() as i32).collect();
        headings.sort_unstable();
        headings.dedup();
        assert!(headings.len() >= 12, "turned many ways: {} headings", headings.len());
        let (west, east) = (final_defense::scene::road_y(s.cam.x - 220.0), final_defense::scene::road_y(s.cam.x + 220.0));
        assert!((east - west).abs() >= 40.0, "the road swings across the town: at {west} in the west, {east} in the east");
        assert_eq!(s.game.world.ground[west as usize * s.game.world.size + (s.cam.x - 220.0) as usize], final_defense::world::G_ROAD, "and is laid where it is said to run");
        assert!(s.game.villagers() >= 100, "and people enough to live in it: {}", s.game.villagers());
        let people = s.game.villagers();
        let mut carts = 0;
        for _ in 0..180 * 30 {
            s.step(1.0 / 30.0);
            let w = s.game.clock.weather();
            assert_eq!(w.rain > 0.5, rain, "rain as asked, at {:.3}", s.game.clock.day_frac());
            assert!(!rain || w.storm, "a thunderstorm");
            assert!((0.84..0.94).contains(&s.game.clock.day_frac()), "dusk: {:.3}", s.game.clock.day_frac());
            assert!(s.game.buildings.iter().flatten().all(|b| b.burning == 0), "nothing burns");
            carts = carts.max(s.renderer.passing.len());
        }
        assert_eq!(s.game.villagers(), people, "nobody comes or goes");
        assert!(carts > 0, "horse carts pass");
    }
}
