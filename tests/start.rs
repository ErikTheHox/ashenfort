//! A new game as it is played: the town hall stands from the first moment,
//! with two of the militia and two bowmen to explore with, and arms for
//! four more of each in its stores (the owner, 2026-12-07; four of the
//! militia from 2026-12-04 till then).

use ashenfort::config::{ARROWS_CARRIED, ARROW_SHEAF, START_BOWMEN, START_KIT, START_MILITIA};
use ashenfort::save;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::Arm;
use ashenfort::sim::{Command, Setup};
use ashenfort::ui::Session;
use ashenfort::world::Layout;

/// The settlers' arms for the hall's companies: spears, wooden shields,
/// bows and wooden arrows (by the sheaf).
fn arms(g: &ashenfort::sim::Game) -> [u32; 4] {
    [Cargo::WoodSpears, Cargo::WoodShields, Cargo::Bows, Cargo::WoodArrows].map(|c| g.count(c))
}

#[test]
fn a_new_game_starts_with_its_hall_two_militia_and_two_bowmen() {
    for (layout, seed) in [(Layout::Open, 3), (Layout::Open, 11), (Layout::Valley, 5), (Layout::Valley, 8)] {
        let mut s = Session::new_game(&Setup { layout, ..Setup::plain(2048, seed) });
        let g = &mut s.game;
        let built = |g: &ashenfort::sim::Game, k: Kind| g.buildings.iter().flatten().filter(|b| b.built && b.kind() == k).count();
        println!("{layout:?} {seed}: start {:?}, hall {:?}", g.world.start(), (s.cam.x, s.cam.y));
        assert_eq!((built(g, Kind::TownHall), built(g, Kind::Warehouse), built(g, Kind::StorageYard)), (1, 1, 1), "{seed}: the hall, its barn and its yard");
        let of = |g: &ashenfort::sim::Game, arm: Arm| g.soldiers.iter().filter(|s| s.arm == arm).count();
        assert_eq!((of(g, Arm::Militia), of(g, Arm::Bow), g.companies.len()), (START_MILITIA as usize, START_BOWMEN as usize, 2));
        assert!(g.soldiers.iter().filter(|s| s.arm == Arm::Bow).all(|s| s.arrows as u32 == ARROWS_CARRIED), "{seed}: full quivers");
        let kit = [START_KIT, START_KIT, START_KIT, START_KIT * ARROWS_CARRIED / ARROW_SHEAF];
        assert_eq!(arms(g), kit, "{seed}: arms for four more of each in store");
        assert!(!g.debug.used);
        for _ in 0..2_000 {
            g.tick();
        }
        assert!(g.companies.iter().all(|c| c.out), "{seed}: both out");
        assert!(g.soldiers.iter().all(|s| (s.shield || s.arm == Arm::Bow) && s.visible()), "{seed}: out of doors, armed");
        assert_eq!(arms(g)[..3], kit[..3], "{seed}: the villagers leave the hall's bows be");
    }
}

/// Bowmen are hired at the town hall as the militia are (the owner,
/// 2026-12-07): four take the bows in store, and their arrows from the
/// yard once out, the hall keeping nothing.
#[test]
fn bowmen_are_hired_at_the_town_hall() {
    let mut s = Session::new_game(&Setup::plain(2048, 3));
    let g = &mut s.game;
    let hall = g.hall.unwrap();
    g.apply(Command::Hire(hall, START_KIT as u8, Arm::Bow)).unwrap();
    let ready = |g: &ashenfort::sim::Game| g.soldiers.iter().filter(|s| s.arm == Arm::Bow && s.kit_due.is_empty() && s.arrows > 0).count();
    let done = (0..20_000).any(|_| {
        g.tick();
        ready(g) == (START_BOWMEN as u32 + START_KIT) as usize
    });
    assert!(done, "four more bowmen, armed, with arrows: {} of {}; bows left {}, arrows {}", ready(g), START_BOWMEN as u32 + START_KIT, g.count(Cargo::Bows), g.count(Cargo::WoodArrows));
    assert_eq!(g.count(Cargo::Bows), 0, "the bows taken from the store");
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
