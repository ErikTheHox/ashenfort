//! The title screen's scene (the owner, 2026-11-24): a little town at dusk
//! behind the menu - not a game. Dry or in a thunderstorm as asked; for three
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
