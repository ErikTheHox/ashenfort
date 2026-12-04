//! A new game as it is played: the town hall stands from the first moment,
//! with four of the militia to explore with (the owner, 2026-12-04).

use ashenfort::save;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::{Command, Setup};
use ashenfort::ui::Session;
use ashenfort::world::Layout;

#[test]
fn a_new_game_starts_with_its_hall_and_four_militia() {
    for (layout, seed) in [(Layout::Open, 3), (Layout::Open, 11), (Layout::Valley, 5), (Layout::Valley, 8)] {
        let mut s = Session::new_game(&Setup { layout, ..Setup::plain(2048, seed) });
        let g = &mut s.game;
        let built = |g: &ashenfort::sim::Game, k: Kind| g.buildings.iter().flatten().filter(|b| b.built && b.kind() == k).count();
        println!("{layout:?} {seed}: start {:?}, hall {:?}", g.world.start(), (s.cam.x, s.cam.y));
        assert_eq!((built(g, Kind::TownHall), built(g, Kind::Warehouse), built(g, Kind::StorageYard)), (1, 1, 1), "{seed}: the hall, its barn and its yard");
        assert_eq!((g.soldiers.len(), g.companies.len()), (4, 1));
        assert!(!g.debug.used);
        for _ in 0..2_000 {
            g.tick();
        }
        let c = &g.companies[0];
        assert!(c.out && g.soldiers.iter().all(|s| s.shield && s.visible()), "{seed}: out of doors, armed");
    }
}

/// Nothing is built on land not explored; the militia's walk opens it, for
/// good, and a save keeps it. A newcomer on the road opens none.
#[test]
fn the_militia_explore_the_land_to_build_on() {
    let mut s = Session::new_game(&Setup::plain(2048, 3));
    let (hx, hy) = (s.cam.x, s.cam.y);
    let far = (hx - 640.0, hy);
    let check = |g: &ashenfort::sim::Game| g.known(far.0, far.1);
    assert!(s.game.known(hx + 200.0, hy) && !check(&s.game));
    let pose = Pose { mirror: false, span: 0, kind: Kind::House, x: far.0 + 0.5, y: far.1 + 0.5, dx: 0.0, dy: 1.0 };
    assert_eq!(s.game.check_place(&pose), Err("NOT EXPLORED YET"));
    let company = s.game.companies[0].id;
    s.game.apply(Command::Move(company, far)).unwrap();
    for _ in 0..3_000 {
        s.game.tick();
    }
    assert!(check(&s.game) && s.game.check_place(&pose) != Err("NOT EXPLORED YET"));
    s.game.apply(Command::Move(company, (hx, hy + 60.0))).unwrap();
    for _ in 0..3_000 {
        s.game.tick();
    }
    assert!(check(&s.game), "explored for good");
    let loaded = save::decode(&save::encode(&s)).unwrap();
    assert!(loaded.game.explored == s.game.explored && !loaded.game.known(hx + 900.0, hy + 900.0));
}
