//! The menus' rules that do not need a window: Esc closes what is open
//! before it asks for the game menu, and key bindings are rebound, swapped
//! and kept in `settings.txt`.

use final_defense::config::UI_DETAIL;
use final_defense::render::{Camera, Frame};
use final_defense::settings::{Action, Settings};
use final_defense::sim::building::Kind;
use final_defense::sim::Game;
use final_defense::ui::{Input, Key, Session, Tool};
use final_defense::world::World;

/// Esc puts the tool away, then closes the help, then the build list; only
/// when nothing is left to close does it ask for the game menu.
#[test]
fn esc_closes_what_is_open_before_the_game_menu() {
    let mut s = Session::with_game(Game::with_world(World::blank(512), 1), Camera { x: 256.0, y: 256.0, zoom: 1 });
    let (mut world, mut ui) = (Frame::new(160, 90), Frame::layer(160, 90, UI_DETAIL));
    let esc = Input { keys: vec![Key::Cancel], ..Default::default() };
    s.tool = Tool::Build(Kind::House);
    s.help = true;
    s.menu = Some(0);
    let mut press = |s: &mut Session| s.frame(&esc, 0.0, &mut world, &mut ui);
    press(&mut s);
    assert!(!s.help && s.tool != Tool::None && !s.game_menu, "the help first");
    press(&mut s);
    assert!(s.tool == Tool::None && s.menu.is_some() && !s.game_menu, "then the tool");
    press(&mut s);
    assert!(s.menu.is_none() && !s.game_menu, "then the build list");
    press(&mut s);
    assert!(s.game_menu, "and then the game menu");
}

/// A key rebound takes the place of the old one; an action that had the new
/// key takes the old one; and both are kept across a restart (written to
/// `settings.txt`'s text and read back). Lines it does not know leave the
/// game's own keys.
#[test]
fn a_rebound_key_is_swapped_and_kept() {
    let house = Action::Game(Key::Tool(Tool::Build(Kind::House)));
    let well = Action::Game(Key::Tool(Tool::Build(Kind::Well)));
    let mut s = Settings::default();
    assert_eq!((s.key(house), s.key(well)), (Some("H"), Some("V")));
    let row = s.keys.iter().position(|(a, _)| *a == house).unwrap();
    s.rebind(row, "V");
    assert_eq!((s.key(house), s.key(well)), (Some("V"), Some("H")));
    s.autosave = false;
    s.pixel = 2;
    let back = Settings::from_text(&s.to_text());
    assert!(back == s, "read back as written:\n{}", s.to_text());
    let odd = Settings::from_text("key BUILD NOTHING = Q\npixel size = 99\nnonsense\nkey PAUSE =\n");
    assert!(odd == Settings::default());
}
