//! The menus' rules that do not need a window: Esc closes what is open
//! before it asks for the game menu, and key bindings are rebound, swapped
//! and kept in `settings.txt`.

use ashenfort::config::UI_DETAIL;
use ashenfort::render::{Camera, Frame};
use ashenfort::settings::{Action, Settings};
use ashenfort::sim::building::Kind;
use ashenfort::sim::Game;
use ashenfort::ui::menu::{KeyHit, KeyList, SetHit, SettingsPage, SetupHit, SetupPage, NUMBER_DIGITS, SETUP_FIRST};
use ashenfort::ui::scroll::Hit;
use ashenfort::ui::{raid_left, wave_in, Input, Key, Session, Tool};
use ashenfort::world::{Layout, World};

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

/// Each action has two keys, a main and a second: W and the up arrow move
/// the view up. A key rebound takes the place of the old one; whatever had
/// the new key takes the old one (none, for an empty slot); a right click
/// clears a key; and all of it is kept across a restart (written to
/// `settings.txt`'s text and read back). Lines it does not know leave the
/// game's own keys; a one-key line keeps the game's second. Keys written
/// before the build menu's tabs had the bottom row as they stand now (no
/// `key layout = 4`: the bottom row since 2026-11-24, the food two tabs
/// since 2026-12-02) are left, so the game's own come back.
#[test]
fn a_rebound_key_is_swapped_and_kept() {
    let homes = Action::Game(Key::Category(0));
    let war = Action::Game(Key::WarMap);
    let clear = Action::Game(Key::Tool(Tool::Bulldoze));
    let mut s = Settings::default();
    let keys = |s: &Settings, a: Action| s.keys_of(a).map(str::to_string).collect::<Vec<_>>();
    assert_eq!(keys(&s, clear), ["DELETE", "G"], "Delete and G remove a building");
    assert_eq!(keys(&s, Action::Pan(0)), ["W", "UP"], "W and the up arrow move the view");
    assert_eq!((s.key(homes), s.key(war)), (Some("LESS"), Some("T")), "the homes the key left of Z");
    let row = |s: &Settings, a: Action| s.keys.iter().position(|(b, _)| *b == a).unwrap();
    s.rebind(row(&s, homes), 0, "T");
    assert_eq!((s.key(homes), s.key(war)), (Some("T"), Some("LESS")), "swapped");
    // A second key for the homes: the war map's < goes to it, and the war
    // map is left with the homes' empty second.
    s.rebind(row(&s, homes), 1, "LESS");
    assert_eq!((keys(&s, homes), keys(&s, war)), (vec!["T".to_string(), "LESS".to_string()], vec![]));
    s.clear(row(&s, Action::Pan(0)), 0);
    assert_eq!(keys(&s, Action::Pan(0)), ["UP"], "W taken away, the arrow kept");
    s.rebind(row(&s, homes), 0, "SHIFT+KP1");
    assert!(s.game_keys().contains(&(Key::Category(0), "SHIFT+NUM 1".to_string())), "with Shift held, as the menus show it");
    s.autosave = false;
    s.master = 4;
    s.minimap = 120;
    let back = Settings::from_text(&s.to_text());
    assert!(back == s, "read back as written:\n{}", s.to_text());
    // (A pixel size and its key, from before 2026-12-06, and the painted
    // world's switch and key, from before 2026-12-10, passed over.)
    let odd = Settings::from_text("key layout = 4\nkey BUILD NOTHING = Q\npixel size = 2\nkey PIXEL SIZE = F3\npainted world = off\nkey PAINTED WORLD (TEST) = F3\nnonsense\nkey PAUSE =\n");
    assert!(odd == Settings::default());
    assert!(!s.to_text().contains("pixel") && !s.to_text().contains("painted"), "no pixel size nor painted switch kept:\n{}", s.to_text());
    let one = Settings::from_text("key layout = 4\nkey MOVE THE VIEW UP = I\n");
    assert_eq!(keys(&one, Action::Pan(0)), ["I", "UP"], "a one-key line keeps the second");
    let old = Settings::from_text("key layout = 2\nmusic volume = 3\nkey REMOVE A BUILDING = X, DELETE\nkey WAR MAP = M\n");
    assert_eq!((keys(&old, clear), old.key(war), old.music), (vec!["DELETE".to_string(), "G".to_string()], Some("T"), 3), "an old layout's keys are left, the rest kept");
}

/// A key pressed in a frame of the session: the actions bound to it and
/// the character it types.
fn press(s: &mut Session, frames: &mut (Frame, Frame), keys: Vec<Key>, typed: Vec<char>) {
    s.frame(&Input { mx: 0, my: 100, keys, typed, ..Default::default() }, 0.0, &mut frames.0, &mut frames.1);
}

/// A build menu tab's letter (`Key::Category`).
fn tab(s: &mut Session, frames: &mut (Frame, Frame), c: usize) {
    press(s, frames, vec![Key::Category(c)], Vec::new());
}

/// A digit: the speed bound to it (1 to 4), and the character.
fn digit(s: &mut Session, frames: &mut (Frame, Frame), d: usize) {
    press(s, frames, (1..=4).contains(&d).then_some(Key::Speed(d - 1)).into_iter().collect(), vec![char::from_digit(d as u32 % 10, 10).unwrap()]);
}

/// The build menu by the bottom row (the owner, 2026-11-24): < Z X C V B N
/// M open the tabs as they stand, the same again shuts it; with a list open
/// a digit picks from it, 1 the top, and the list shuts; with none, 1 to 4
/// are the speeds. Before the town hall the hall alone is listed, as 1. Esc
/// puts the building away, then shuts the list; a building still locked is
/// refused and its list left open.
#[test]
fn letters_pick_a_tab_and_digits_a_building() {
    let mut s = Session::with_game(Game::with_world(World::blank(512), 3), Camera { x: 256.0, y: 256.0, zoom: 1 });
    s.game.autonomy = false;
    let f = &mut (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    s.speed = 0;
    digit(&mut s, f, 1);
    assert!(s.tool == Tool::Build(Kind::TownHall) && s.speed == 0, "before the hall, 1 is the hall, not a speed");
    s.tool = Tool::None;
    s.game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    digit(&mut s, f, 3);
    assert_eq!((s.speed, s.menu), (2, None), "no list open: 3 is the third speed");
    tab(&mut s, f, 0);
    assert_eq!(s.menu, Some(0), "< opens the homes");
    digit(&mut s, f, 2);
    assert!(s.tool == Tool::Build(Kind::TownHouse) && s.menu.is_none() && s.speed == 2, "2: the second of the homes in hand, the list shut, the speed as it was");
    tab(&mut s, f, 1);
    assert_eq!(s.menu, Some(1), "then Z opens the harvest");
    tab(&mut s, f, 1);
    assert_eq!(s.menu, None, "and Z again shuts it");
    tab(&mut s, f, 1);
    press(&mut s, f, vec![Key::Cancel], Vec::new());
    press(&mut s, f, vec![Key::Cancel], Vec::new());
    assert!(s.menu.is_none() && s.tool == Tool::None && !s.game_menu, "Esc puts the building away, and again shuts the list");
    // The alehouse, the homes' fourth, wants a brewery first.
    tab(&mut s, f, 0);
    digit(&mut s, f, 4);
    assert!(s.game.locked(Kind::Alehouse).is_some() && s.tool == Tool::None && s.menu == Some(0) && s.speed == 2, "a locked building refused, its list open, no speed change");
}


/// The status overlay (R held): its strip counts each trouble, and a click
/// on a count takes the view to the next building with it, one after
/// another; a click on a building's sign opens its card.
#[test]
fn the_status_overlay_counts_and_goes_to_trouble() {
    let mut game = Game::with_world(World::blank(512), 2);
    game.autonomy = false;
    let pose = |x: f32, y: f32| ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::House, x, y, dx: 0.0, dy: 1.0 };
    game.place_built(ashenfort::sim::building::Pose { kind: Kind::TownHall, ..pose(256.0, 256.0) }).unwrap();
    let houses = [game.place_built(pose(120.0, 120.0)).unwrap(), game.place_built(pose(380.0, 380.0)).unwrap()];
    for &h in &houses {
        game.buildings[h as usize].as_mut().unwrap().burning = 1;
    }
    let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
    let (mut world, mut ui) = (Frame::new(320, 180), Frame::layer(320, 180, UI_DETAIL));
    let click = |mx: i32, my: i32| Input { status: true, mx, my, left_pressed: true, ..Default::default() };
    let mut seen = Vec::new();
    for _ in 0..2 {
        s.frame(&click(12, 26), 0.0, &mut world, &mut ui);
        seen.push((s.cam.x, s.cam.y));
    }
    let at = |h: u16| s.game.buildings[h as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap();
    assert!(seen.contains(&at(houses[0])) && seen.contains(&at(houses[1])), "the two on fire, one after the other: {seen:?}");
    // On one now, the view on it: a click on its sign opens its card.
    let (mx, my) = (ui.w as i32 / 2, ui.h as i32 / 2);
    s.frame(&click(mx, my), 0.0, &mut world, &mut ui);
    assert!(s.pinned.is_some_and(|p| houses.contains(&p)), "its card opened: {:?}", s.pinned);
}

/// With R held, Tab goes through the overlay's layers (trouble, hauling,
/// work, and round again); without it, Tab opens the town
/// screen as ever.
#[test]
fn tab_with_r_held_goes_through_the_overlays_layers() {
    let mut s = Session::with_game(Game::with_world(World::blank(512), 3), Camera { x: 256.0, y: 256.0, zoom: 1 });
    let (mut world, mut ui) = (Frame::new(160, 90), Frame::layer(160, 90, UI_DETAIL));
    let tab = |status: bool| Input { keys: vec![Key::People], status, ..Default::default() };
    let people = s.people;
    for k in 1..=3u8 {
        s.frame(&tab(true), 0.0, &mut world, &mut ui);
        assert_eq!(s.status_layer, k % 3, "the next layer");
    }
    assert_eq!(s.people, people, "the town screen left alone");
    s.frame(&tab(false), 0.0, &mut world, &mut ui);
    assert_ne!(s.people, people, "without R, Tab opens the town screen");
}

/// A house is turned only by Q/E or by a deliberate drag: a click whose
/// mouse slips a few pixels, or the view moved (W held) while the button
/// is down, places it as it was held and leaves the next one so too
/// (2026-11-20: houses turned by a quarter by themselves). A drag of
/// DRAG_AIM screen pixels and more still aims it, and the next keeps that.
#[test]
fn a_click_does_not_turn_the_house() {
    use ashenfort::config::{DRAG_AIM, UI_SCALE};
    use ashenfort::sim::building::Pose;
    let session = || {
        let mut g = Game::with_world(World::blank(1024), 1);
        g.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(g, Camera { x: 600.0, y: 600.0, zoom: 1 });
        s.tool = Tool::Build(Kind::House);
        s
    };
    let at = |mx, my, pressed, down| Input { mx, my, left_pressed: pressed, left_down: down, ..Default::default() };
    let click = |s: &mut Session, held: Input, up: Input| {
        let (mut world, mut ui) = (Frame::new(320, 180), Frame::layer(320, 180, UI_DETAIL));
        for f in [at(160, 90, false, false), at(160, 90, true, true), held, up] {
            s.frame(&f, 0.05, &mut world, &mut ui);
        }
        let b = s.game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House).last().expect("a house placed");
        (b.pose.dx.round(), b.pose.dy.round())
    };
    let down = (0.0, 1.0);
    // A clean click.
    let mut s = session();
    assert_eq!(click(&mut s, at(160, 90, false, true), at(160, 90, false, false)), down);
    // The mouse slipping - off toward the next spot as the button comes up -
    // just short of DRAG_AIM.
    let slip = ((DRAG_AIM / UI_SCALE as f32) as i32 - 1).max(0);
    let mut s = session();
    assert_eq!(click(&mut s, at(160 + slip, 90, false, true), at(160 + slip, 90, false, false)), down, "a slip turns nothing");
    // The view moving up while the button is down.
    let mut s = session();
    let panning = Input { pan: (0.0, -1.0), ..at(160, 90, false, true) };
    assert_eq!(click(&mut s, panning, at(160, 90, false, false)), down, "the view moving turns nothing");
    // A drag to the right aims it right; the next house keeps that.
    let mut s = session();
    let drag = 160 + (DRAG_AIM / UI_SCALE as f32) as i32 + 5;
    assert_eq!(click(&mut s, at(drag, 90, false, true), at(drag, 90, false, false)), (1.0, 0.0), "a drag aims");
    let (mut world, mut ui) = (Frame::new(320, 180), Frame::layer(320, 180, UI_DETAIL));
    s.frame(&at(240, 90, false, false), 0.05, &mut world, &mut ui);
    s.frame(&at(240, 90, true, true), 0.05, &mut world, &mut ui);
    s.frame(&at(240, 90, false, false), 0.05, &mut world, &mut ui);
    let last = s.game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House).last().unwrap();
    assert_eq!((last.pose.dx.round(), last.pose.dy.round()), (1.0, 0.0), "and the next keeps it");
}

/// The house at the top of the left-hand buttons opens the town screen
/// clicked, beside the buttons, not over them - pointed at, nothing (the
/// owner, 2026-11-30: "only opens if clicked not hover"); clicked again,
/// closes it (the owner, 2026-11-29: the hall's card and the town plan till
/// then - the plan is the hall's own, clicked on the map).
#[test]
fn the_house_button_shows_the_town_screen() {
    let mut game = Game::with_world(World::blank(512), 3);
    game.autonomy = false;
    game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 1 });
    let (w, h) = (480, 270);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    // (Four buttons of 22 px, 2 apart, centred on the left edge's middle.)
    let (mx, my) = (3 + 11, h as i32 / 2 - 4 * 24 / 2 + 11);
    let point = Input { mx, my, ..Default::default() };
    let click = Input { mx, my, left_pressed: true, ..Default::default() };
    s.frame(&point, 0.0, &mut world, &mut ui);
    assert!(s.close_spots().is_empty() && !s.people, "pointed at: nothing opens (the owner, 2026-11-30)");
    s.frame(&click, 0.0, &mut world, &mut ui);
    s.frame(&point, 0.0, &mut world, &mut ui);
    let spots = s.close_spots();
    assert!(s.people && s.pinned.is_none() && spots.len() == 1 && spots[0].0 > 3 + 22, "clicked: open beside the buttons, nothing pinned: {spots:?}");
    s.frame(&Input { mx: 300, my: 135, ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!(s.people, "and with the mouse gone");
    s.frame(&click, 0.0, &mut world, &mut ui);
    assert!(!s.people, "closed again");
}

/// The available workers in the top bar, clicked, open the
/// work order's panel (owner, 2026-11-21); clicked again, close it.
#[test]
fn the_available_workers_open_the_work_order() {
    let mut game = Game::with_world(World::blank(512), 3);
    game.autonomy = false;
    game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
    let (w, h) = (480, 270);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    // (Along the middle of the top bar's first plaque, from the left.)
    let my = 2 + 7;
    let mut found = None;
    for mx in (4..200).step_by(2) {
        s.frame(&Input { mx, my, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx, my, left_pressed: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        if s.orders {
            found = Some(mx);
            break;
        }
    }
    let mx = found.expect("a click on the workers opens the work order");
    assert!(!s.work_order_arrows(w as i32, h as i32).is_empty(), "its panel, with the trades' arrows");
    s.frame(&Input { mx, my, ..Default::default() }, 0.0, &mut world, &mut ui);
    s.frame(&Input { mx, my, left_pressed: true, ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!(!s.orders, "closed again");
}

/// The work order is a panel of its own (the owner, 2026-11-21), opened
/// from the town screen's line: each trade's down arrow moves it a place
/// down, its up arrow a place up; the top trade has no up arrow. Its X
/// closes it; the town screen's line opens it again.
#[test]
fn the_work_order_moves_by_its_arrows() {
    use ashenfort::sim::building::Pose;
    let mut g = Game::with_world(World::blank(1024), 1);
    g.autonomy = false;
    g.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
    let mut s = Session::with_game(g, Camera { x: 600.0, y: 600.0, zoom: 1 });
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    let (fw, fh) = (480, 270);
    let mut click = |s: &mut Session, (x, y): (i32, i32)| {
        for (pressed, down) in [(false, false), (true, true), (false, false)] {
            s.frame(&Input { mx: x + 3, my: y + 3, left_pressed: pressed, left_down: down, ..Default::default() }, 0.05, &mut world, &mut ui);
        }
    };
    assert!(s.work_order_arrows(fw, fh).is_empty(), "closed at first");
    s.orders = true;
    let first = s.game.order[..2].to_vec();
    let arrows = s.work_order_arrows(fw, fh);
    assert_eq!(arrows.len(), s.game.order.len(), "an arrow pair a trade");
    assert!(arrows.iter().flatten().all(|&(x, y)| x >= 0 && y >= 0 && x + 7 <= fw && y + 7 <= fh - 30), "every arrow on the screen, above the build menu: {arrows:?}");
    click(&mut s, arrows[0][0]);
    assert_eq!(s.game.order[..2], first[..], "the top trade has no up arrow");
    click(&mut s, arrows[0][1]);
    assert_eq!(s.game.order[..2], [first[1], first[0]], "down a place");
    click(&mut s, arrows[1][0]);
    assert_eq!(s.game.order[..2], first[..], "and up again");
    // Its X closes it (the newest of the X's drawn).
    let (x, y, bw, bh) = *s.close_spots().last().expect("its X");
    click(&mut s, (x + bw / 2 - 3, y + bh / 2 - 3));
    assert!(!s.orders, "closed by its X");
}

/// A panel pinned by the pin beside its X (the owner, 2026-11-24) closes
/// only by its X: Esc and its own button leave it open; unpinned, Esc
/// closes it as before. Its X unpins it too.
#[test]
fn a_pinned_panel_closes_only_by_its_x() {
    let mut game = Game::with_world(World::blank(512), 3);
    game.autonomy = false;
    game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
    let (w, h) = (480, 270);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    let at = |mx, my, pressed| Input { mx, my, left_pressed: pressed, left_down: pressed, ..Default::default() };
    let esc = Input { mx: 240, my: 200, keys: vec![Key::Cancel], ..Default::default() };
    let mid = |(x, y, w, h): (i32, i32, i32, i32)| (x + w / 2, y + h / 2);
    // The statistics: its pin pressed, then Esc and its own key - still open.
    s.stats = true;
    s.frame(&at(0, 100, false), 0.0, &mut world, &mut ui);
    assert_eq!(s.pin_spots().len(), 1, "the statistics' pin");
    let (px, py) = mid(s.pin_spots()[0]);
    s.frame(&at(px, py, true), 0.0, &mut world, &mut ui);
    assert!(s.stats, "the pin does not close it");
    s.frame(&esc, 0.0, &mut world, &mut ui);
    assert!(s.stats, "pinned: Esc leaves it open");
    assert!(s.game_menu, "and goes on to the game menu, nothing else being open");
    s.game_menu = false;
    // Its X closes it, and unpins it.
    let (cx, cy) = mid(s.close_spots()[0]);
    s.frame(&at(cx, cy, true), 0.0, &mut world, &mut ui);
    assert!(!s.stats, "its X closes it");
    // The town screen, unpinned, closes on Esc; pinned, it stays.
    s.people = true;
    s.frame(&at(0, 100, false), 0.0, &mut world, &mut ui);
    s.frame(&esc, 0.0, &mut world, &mut ui);
    assert!(!s.people, "unpinned: Esc closes it");
    s.people = true;
    s.frame(&at(0, 100, false), 0.0, &mut world, &mut ui);
    let (px, py) = mid(s.pin_spots()[0]);
    s.frame(&at(px, py, true), 0.0, &mut world, &mut ui);
    s.frame(&esc, 0.0, &mut world, &mut ui);
    s.frame(&Input { mx: 240, my: 200, keys: vec![Key::People], ..Default::default() }, 0.0, &mut world, &mut ui);
    assert!(s.people, "pinned: neither Esc nor Tab closes it");
}

/// Every panel has an X at its top right (the owner, 2026-11-22): the town
/// plan's closes it and lets the hall go; the press goes no further. The
/// plan is dragged by its frame.
#[test]
fn panels_close_on_their_x_and_the_plan_drags() {
    let mut game = Game::with_world(World::blank(512), 3);
    game.autonomy = false;
    let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 1 });
    let (w, h) = (480, 270);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    let at = |mx, my, pressed, down| Input { mx, my, left_pressed: pressed, left_down: down, ..Default::default() };
    let mid = |(x, y, w, h): (i32, i32, i32, i32)| (x + w / 2, y + h / 2);
    s.game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    let open_hall = |s: &mut Session, world: &mut Frame, ui: &mut Frame| {
        s.pinned = s.game.hall;
        s.frame(&at(0, 100, false, false), 0.0, world, ui);
        s.close_spots()
    };
    // The hall pinned: its town plan alone, its X closing it and letting
    // the hall go (the hall has no card since 2026-11-29).
    let spots = open_hall(&mut s, &mut world, &mut ui);
    assert_eq!(spots.len(), 1, "the town plan's X: {spots:?}");
    let plan_x = spots[0];
    let (px, py) = mid(plan_x);
    s.frame(&at(px, py, true, true), 0.0, &mut world, &mut ui);
    s.frame(&at(px, py, false, false), 0.0, &mut world, &mut ui);
    assert!(s.pinned.is_none() && s.army_button(w as i32, h as i32, "PEACE").is_none(), "the plan closed, the hall let go");
    // The plan taken by its frame, left of its X and pin, and dragged: its X goes along.
    open_hall(&mut s, &mut world, &mut ui);
    let (gx, gy) = (plan_x.0 - 30, plan_x.1);
    s.frame(&at(gx, gy, true, true), 0.0, &mut world, &mut ui);
    s.frame(&at(gx - 40, gy + 20, false, true), 0.0, &mut world, &mut ui);
    s.frame(&at(gx - 40, gy + 20, false, false), 0.0, &mut world, &mut ui);
    let moved = s.close_spots()[0];
    assert_eq!((moved.0, moved.1), (plan_x.0 - 40, plan_x.1 + 20), "the plan dragged");
}

/// A town planner's build area, on its panel (the town plan's, under the
/// work, till 2026-11-27, when the hall stopped planning): a click on the
/// build area's slider sets it, and held and dragged the slider follows the
/// mouse (the owner's town planner, 2026-11-23).
#[test]
fn the_build_area_slider_is_clicked_and_dragged() {
    let mut game = Game::with_world(World::blank(512), 3);
    game.autonomy = false;
    game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    let planner = game.plan_by_hall().unwrap();
    let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 1 });
    let (w, h) = (480, 270);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    let at = |mx, my, pressed, down| Input { mx, my, left_pressed: pressed, left_down: down, ..Default::default() };
    let area = |s: &Session| s.game.buildings[planner as usize].as_ref().unwrap().zone[0];
    s.pinned = Some(planner);
    s.frame(&at(0, 100, false, false), 0.0, &mut world, &mut ui);
    assert_eq!(area(&s), 100, "the whole area to begin with");
    // The build area's slider: found by clicking down the panel near its right.
    let (px, py, pw, ph) = s.planner_rect(w as i32, h as i32).expect("the planner's panel");
    // (Half way along: a slider at 100% already ends at the panel's right.)
    let x = px + pw / 2 + 12;
    let y = (py..py + ph).step_by(2).find(|&y| {
        s.frame(&at(x, y, true, true), 0.0, &mut world, &mut ui);
        s.frame(&at(x, y, false, false), 0.0, &mut world, &mut ui);
        area(&s) != 100
    });
    let set = area(&s);
    assert!(y.is_some() && (1..100).contains(&set), "a click on the slider sets the build area: {set}%");
    let y = y.unwrap();
    s.frame(&at(x, y, true, true), 0.0, &mut world, &mut ui);
    s.frame(&at(x - 30, y, false, true), 0.0, &mut world, &mut ui);
    assert!(area(&s) < set, "held and dragged left, it follows: {}% from {set}%", area(&s));
    assert_eq!(s.game.buildings[planner as usize].as_ref().unwrap().zone[1..], [100; 4], "the zones untouched");
}

/// The new game page opens on a valley of the normal size, the first wave
/// at its default day; each plank and both buttons are found where they are
/// drawn, on a window as small as 1280 x 720; and what is picked is the game
/// it sets up.
#[test]
fn the_new_game_page_picks_the_map_its_size_and_the_dead() {
    let ui = Frame::layer(320, 180, UI_DETAIL);
    let mut page = SetupPage { pick: SETUP_FIRST, number: String::new() };
    let first = page.setup(7);
    assert_eq!((first.layout, first.size, first.seed, first.wave_later), (Layout::Valley, 4096, 7, 0));
    for (row, k) in [(0, 2), (1, 0), (2, 2)] {
        let (x, y) = page.spot(&ui, SetupHit::Pick(row, k));
        assert!((0..320).contains(&x) && (0..180).contains(&y), "the plank is on the screen: {x}, {y}");
        assert_eq!(page.hit(&ui, x, y), Some(SetupHit::Pick(row, k)));
        page.pick[row] = k;
    }
    let picked = page.setup(7);
    assert_eq!((picked.layout, picked.size, picked.wave_later), (Layout::Open, 3072, 12));
    for button in [SetupHit::Start, SetupHit::Back] {
        let (x, y) = page.spot(&ui, button);
        assert!((0..320).contains(&x) && (0..180).contains(&y), "the button is on the screen: {x}, {y}");
        assert_eq!(page.hit(&ui, x, y), Some(button));
    }
    assert_eq!(page.hit(&ui, 1, 1), None, "nothing off the panel");
}

/// The map's number on the new game page: digits typed go into it, other
/// keys do not, Backspace takes the last off, and no more than its nine
/// digits are taken; typed, the game is set up on that map, and emptied
/// again on the new map it was given.
#[test]
fn the_new_game_page_takes_a_map_number() {
    let mut page = SetupPage { pick: SETUP_FIRST, number: String::new() };
    page.type_number(&['4', '0', '4', '1', '8', '\u{8}', '7']);
    assert_eq!(page.number, "40417");
    assert_eq!(page.setup(7).seed, 40417, "the map of the number typed");
    page.type_number(&['1'; 10]);
    assert_eq!(page.number.len(), NUMBER_DIGITS, "nine digits at most");
    page.type_number(&['\u{8}'; 12]);
    assert_eq!(page.number, "");
    assert_eq!(page.setup(7).seed, 7, "with no number, the new map");
}

/// The key list in the window as it opens (1280 x 720, 320 x 180 UI
/// pixels) has more rows than room (the owner, 2026-11-23): a scrollbar at
/// their right, its thumb at the top; a press on the thumb moves nothing
/// wherever the list stands, the thumb dragged to the bottom shows the last
/// rows, and a press under it goes a page down.
#[test]
fn the_key_list_scrolls_by_its_bar() {
    let ui = Frame::layer(320, 180, UI_DETAIL);
    let settings = Settings::default();
    let list = KeyList::new(&settings, 0, None);
    let (rows, shown) = (list.rows.len(), list.shown(180));
    assert!(shown < rows, "{shown} of {rows} rows show");
    let bar = list.bar(&ui).expect("a scrollbar when the rows do not fit");
    let (x, y, w, h) = bar.thumb();
    assert!(x + w <= 320 && y + h <= 180 && y == bar.y + 1, "the thumb at the top, on the screen: {x}, {y}");
    assert_eq!(list.hit(&ui, x + 2, y + 3), Some(KeyHit::Bar(Hit::Thumb(3))));
    assert_eq!(list.hit(&ui, x + 2, y + h + 2), Some(KeyHit::Bar(Hit::Page(true))));
    assert_eq!(bar.paged(true), shown);
    for first in 0..=rows - shown {
        let bar = KeyList::new(&settings, first, None).bar(&ui).unwrap();
        assert_eq!(bar.dragged(bar.thumb().1), first, "pressed at {first}");
    }
    assert_eq!(bar.dragged(bar.y + bar.h), rows - shown, "dragged to the bottom");
    let end = KeyList::new(&settings, rows - shown, None).bar(&ui).unwrap().thumb();
    assert_eq!(end.1 + end.3, bar.y + bar.h - 1, "at the end the thumb at the bottom");
    assert_eq!(KeyList::new(&settings, 0, None).bar(&Frame::layer(480, 600, UI_DETAIL)), None, "no bar when every row fits");
    // The last rows, the keys that cannot be changed, take no click.
    let list = KeyList::new(&settings, settings.keys.len() - 1, None);
    let slots: Vec<usize> = (0..180).flat_map(|y| (0..320).map(move |x| (x, y))).filter_map(|(x, y)| if let Some(KeyHit::Slot(r, _)) = list.hit(&ui, x, y) { Some(r) } else { None }).collect();
    assert_eq!(slots.iter().max(), Some(&(settings.keys.len() - 1)), "only the keys that can be bound");
}

/// The sound list (the owner, 2026-11-23): the sounds heard in the order
/// they were played, the newest first, one played over and over on one row;
/// a sound locked stays at the top however many are heard after it; a play
/// button asks for its file, and a tune has none; ALL lists every file. The
/// rows hold still while the mouse is over the list, a press on it goes no
/// further, and it fits the smallest screen.
#[test]
fn the_sound_list_keeps_what_was_heard_and_what_is_locked() {
    use ashenfort::ui::sounds::{Played, SoundHit, SoundList, Voice};
    let (fw, fh) = (320, 180);
    let files = vec![("axe_1", Voice::Effect), ("bow_1", Voice::Effect), ("bow_2", Voice::Effect), ("hammer_1", Voice::Effect), ("horn", Voice::Effect), ("town_day", Voice::Music)];
    let mut list = SoundList::new(files.clone());
    list.open = true;
    let played = |name| Played { name, voice: Voice::Effect, db: -6.0, secs: 1.0 };
    for (t, name) in ["horn", "bow_1", "hammer_1", "hammer_1", "hammer_1", "axe_1"].into_iter().enumerate() {
        list.heard(played(name), t as f64);
    }
    assert_eq!(list.names(fw, fh, 6.0), ["axe_1", "hammer_1", "bow_1", "horn"], "the newest first, a sound repeated on one row");
    let press = |list: &mut SoundList, hit: SoundHit, now: f64| {
        let (mx, my) = list.spot(fw, fh, hit, now).unwrap_or_else(|| panic!("{hit:?} is in the list"));
        assert!((0..fw).contains(&mx) && (0..fh).contains(&my), "{hit:?} is on the screen: {mx}, {my}");
        list.take(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, fw, fh, now)
    };
    let away = |list: &mut SoundList, now: f64| _ = list.take(&Input { mx: 0, my: 100, ..Default::default() }, fw, fh, now);
    assert!(!press(&mut list, SoundHit::Lock("horn"), 6.0).left_pressed, "a press on the list goes no further");
    assert_eq!(list.locked, ["horn"]);
    // Under the mouse the rows stand as they stood, whatever is heard.
    list.heard(played("bow_2"), 6.5);
    assert_eq!(list.names(fw, fh, 7.0), ["axe_1", "hammer_1", "bow_1", "horn"], "the rows hold still under the mouse");
    away(&mut list, 7.0);
    assert_eq!(list.names(fw, fh, 7.0), ["horn", "bow_2", "axe_1", "hammer_1", "bow_1"], "the locked sound at the top");
    // Past what the list keeps, the locked sound is still there.
    for k in 0..100 {
        list.heard(played(["bow_1", "bow_2", "axe_1"][k % 3]), 8.0 + k as f64);
    }
    assert_eq!(list.names(fw, fh, 200.0)[..2], ["horn", "bow_1"]);
    press(&mut list, SoundHit::Play("horn"), 200.0);
    assert_eq!(list.asks, ["horn"], "the play button asks for the file");
    away(&mut list, 200.0);
    // The tune playing is listed, with a lock and no play button.
    list.playing = vec![Played { name: "town_day", voice: Voice::Music, db: 0.0, secs: 0.0 }];
    assert_eq!(list.names(fw, fh, 200.0)[..2], ["horn", "town_day"]);
    let (mx, my) = list.spot(fw, fh, SoundHit::Play("town_day"), 200.0).unwrap();
    assert_eq!(list.hit(fw, fh, mx, my, 200.0), None, "a tune has no play button");
    press(&mut list, SoundHit::Lock("town_day"), 200.0);
    assert_eq!(list.locked, ["horn", "town_day"]);
    press(&mut list, SoundHit::Lock("town_day"), 200.0);
    assert_eq!(list.locked, ["horn"], "pressed again, the lock is off");
    press(&mut list, SoundHit::Tab(true), 200.0);
    assert_eq!(list.names(fw, fh, 200.0), files.iter().map(|f| f.0).collect::<Vec<_>>(), "ALL: every file");
    press(&mut list, SoundHit::Close, 200.0);
    assert!(!list.open);
}

/// The peaceful town (the owner, 2026-11-29): a third row of the load
/// list while its file lies in the save folder, loaded from its own slot;
/// CONTINUE never takes it for the game left off.
#[test]
fn the_load_list_offers_the_peaceful_town_when_it_is_there() {
    use ashenfort::save::{Header, Slot, MAP_TURN};
    use ashenfort::ui::menu::{load_menu, load_slots, newest, title_menu, CONTINUE, LOAD};
    let header = |label: &str, written| Some(Header { label: label.to_string(), written, map: MAP_TURN, build: String::new(), old: false });
    let without = [header("Y1 SUMMER 4, 42 PEOPLE", 5), None, None];
    let names = |m: &ashenfort::ui::menu::Menu| m.items.iter().map(|i| i.0.clone()).collect::<Vec<_>>();
    assert_eq!(names(&load_menu(&without)), ["SAVE: Y1 SUMMER 4, 42 PEOPLE", "AUTOSAVE: NONE", "BACK"]);
    assert_eq!(load_slots(&without), [Slot::Save, Slot::Autosave]);
    let with = [header("Y1 SUMMER 4, 42 PEOPLE", 5), None, header("Y3 SPRING 1, 767 PEOPLE", 9)];
    assert_eq!(names(&load_menu(&with)), ["SAVE: Y1 SUMMER 4, 42 PEOPLE", "AUTOSAVE: NONE", "PEACEFUL TOWN: Y3 SPRING 1, 767 PEOPLE", "BACK"]);
    assert_eq!(load_slots(&with), [Slot::Save, Slot::Autosave, Slot::Peaceful]);
    assert_eq!(newest(&with), Some(Slot::Save), "CONTINUE loads the player's own, though the peaceful town is newer");
    // With the peaceful town alone there is something to LOAD, nothing to CONTINUE.
    let alone = [None, None, header("Y3 SPRING 1, 767 PEOPLE", 9)];
    let title = title_menu(&alone, "", None);
    assert!(title.items[LOAD].1 && !title.items[CONTINUE].1 && newest(&alone).is_none());
    assert!(Slot::Peaceful.path().ends_with("peaceful.fd"));
}

/// The debug tools' window (the owner, 2026-11-29; F8): three tabs, the
/// sound list the first of them, still pressed as before. COMMANDS'
/// switches set the game's; ENEMIES spawns a default wave or the player's
/// own, whose figures are typed into its fields - the keys the window's
/// while one is - from the side picked. A press on it goes no further, and
/// it fits the smallest screen.
#[test]
fn the_debug_tools_switch_and_spawn() {
    use ashenfort::sim::debug::Side;
    use ashenfort::ui::sounds::{Played, SoundHit, SoundList, Voice};
    use ashenfort::ui::tools::{Tab, ToolHit, Tools};
    let (fw, fh) = (320, 180);
    let mut game = Game::with_world(World::blank(1024), 3);
    game.autonomy = false;
    game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.0, y: 512.0, dx: 0.0, dy: 1.0 }).unwrap();
    while game.dead_far.is_none() {
        game.tick();
    }
    let mut tools = Tools::new(SoundList::new(vec![("horn", Voice::Effect), ("axe_1", Voice::Effect)]));
    // Shut, it takes nothing.
    let click = Input { mx: fw - 40, my: 60, left_pressed: true, left_down: true, ..Default::default() };
    assert!(tools.take(&click, &mut game, fw, fh, 0.0).left_pressed, "shut, a press goes through");
    tools.open = true;
    let press = |tools: &mut Tools, game: &mut Game, hit: ToolHit| {
        let (mx, my) = tools.spot(fw, fh, hit).unwrap_or_else(|| panic!("{hit:?} is on the window"));
        assert!((0..fw).contains(&mx) && (0..fh).contains(&my), "{hit:?} is on the screen: {mx}, {my}");
        assert_eq!(tools.hit(fw, fh, mx, my), Some(hit), "{hit:?} is what is pressed there");
        tools.take(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, game, fw, fh, 1.0)
    };
    // STATS first, the window's figures; then AUDIO: the sound list, pressed through the window.
    assert_eq!(tools.tab, Tab::Stats, "it opens on STATS");
    press(&mut tools, &mut game, ToolHit::Tab(Tab::Audio));
    tools.sounds.heard(Played { name: "horn", voice: Voice::Effect, db: -6.0, secs: 1.0 }, 0.5);
    tools.take(&Input { mx: 0, my: 100, ..Default::default() }, &mut game, fw, fh, 1.0);
    let (mx, my) = tools.sounds.spot(fw, fh, SoundHit::Lock("horn"), 1.0).unwrap();
    assert!(!tools.take(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, &mut game, fw, fh, 1.0).left_pressed);
    assert_eq!(tools.sounds.locked, ["horn"], "the list's lock, under the window's tabs");
    // COMMANDS: the switches.
    assert!(!press(&mut tools, &mut game, ToolHit::Tab(Tab::Commands)).left_pressed, "a press on the window goes no further");
    assert_eq!(tools.tab, Tab::Commands);
    assert!(!game.debug.used);
    press(&mut tools, &mut game, ToolHit::Switch(0));
    press(&mut tools, &mut game, ToolHit::Switch(1));
    assert!(game.debug.instant_build && game.debug.instant_garrison && game.debug.used);
    press(&mut tools, &mut game, ToolHit::Switch(0));
    assert!(!game.debug.instant_build && game.debug.instant_garrison, "pressed again, off");
    let raids = game.raids;
    press(&mut tools, &mut game, ToolHit::Switch(2));
    assert_eq!(game.raids, !raids, "the dead come on their own, or not");
    press(&mut tools, &mut game, ToolHit::Switch(3));
    assert!(game.debug.no_fog, "the fog of war off");
    // REBUILD ALL: a site stands at once.
    game.place(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::House, x: 400.0, y: 400.0, dx: 0.0, dy: 1.0 }).unwrap();
    press(&mut tools, &mut game, ToolHit::Rebuild);
    assert!(game.sites.is_empty(), "the site stands");
    // ENEMIES: the player's own wave, typed.
    press(&mut tools, &mut game, ToolHit::Tab(Tab::Enemies));
    press(&mut tools, &mut game, ToolHit::Figure(0));
    assert_eq!(tools.typing(), Some(0));
    let typed = tools.take(&Input { mx: 0, my: 100, typed: vec!['7', '5'], keys: vec![Key::Speed(1)], ..Default::default() }, &mut game, fw, fh, 1.0);
    assert!(typed.keys.is_empty() && typed.typed.is_empty(), "the keys are the figure's while it is typed");
    assert_eq!(tools.own[0], 75);
    tools.take(&Input { mx: 0, my: 100, typed: vec!['\u{8}'], ..Default::default() }, &mut game, fw, fh, 1.0);
    assert_eq!(tools.own[0], 7, "Backspace takes a digit away");
    let entered = tools.take(&Input { mx: 0, my: 100, keys: vec![Key::Confirm], ..Default::default() }, &mut game, fw, fh, 1.0);
    assert!(tools.typing().is_none() && entered.keys.is_empty(), "Enter leaves the figure, and is not the game's");
    assert!(!tools.take(&Input { mx: 0, my: 100, keys: vec![Key::Pause], ..Default::default() }, &mut game, fw, fh, 1.0).keys.is_empty(), "then the keys are the game's again");
    press(&mut tools, &mut game, ToolHit::Figure(2));
    tools.take(&Input { mx: 0, my: 100, typed: vec!['2'], ..Default::default() }, &mut game, fw, fh, 1.0);
    press(&mut tools, &mut game, ToolHit::Side(Side::West));
    assert!(tools.typing().is_none() && tools.side == Side::West, "a press elsewhere on the window leaves the figure");
    assert_eq!(tools.own, [7, 0, 2, 0, 0, 0, 0]);
    press(&mut tools, &mut game, ToolHit::Own);
    assert_eq!(game.skeletons.len(), 9, "seven skeletons and two giants: {}", tools.note);
    assert!(game.skeletons.iter().all(|s| s.x < 120.0), "in the west");
    // A default wave, as it would come.
    let first = game.wave_as_due(1).total() as usize;
    press(&mut tools, &mut game, ToolHit::Wave(1));
    assert_eq!(game.skeletons.len(), 9 + first, "{}", tools.note);
    // The list's pages, round.
    let page = |tools: &Tools| (1..=ashenfort::ui::tools::WAVES).find(|&w| tools.spot(fw, fh, ToolHit::Wave(w)).is_some()).unwrap();
    assert_eq!(page(&tools), 1);
    press(&mut tools, &mut game, ToolHit::Page(1));
    assert!(page(&tools) > 1, "the next page lists later waves");
    press(&mut tools, &mut game, ToolHit::Page(-1));
    assert_eq!(page(&tools), 1);
    // Each tab fits the screen; the X closes the window.
    for tab in [Tab::Commands, Tab::Enemies, Tab::Audio, Tab::Stats] {
        press(&mut tools, &mut game, ToolHit::Tab(tab));
        for hit in [ToolHit::Tab(Tab::Stats), ToolHit::Tab(Tab::Audio), ToolHit::Tab(Tab::Enemies)] {
            let (mx, my) = tools.spot(fw, fh, hit).unwrap();
            assert!((0..fw).contains(&mx) && (0..fh).contains(&my), "{tab:?}: its tabs are on the screen");
        }
    }
    press(&mut tools, &mut game, ToolHit::Tab(Tab::Commands));
    press(&mut tools, &mut game, ToolHit::Close);
    assert!(!tools.open);
}

/// The wave timer under the clock: whole days rounded up, under a day the
/// hours (amber), and the raid's own moment.
#[test]
fn the_wave_timer_counts_days_then_hours() {
    assert_eq!(wave_in(19.2), ("20D".to_string(), false));
    assert_eq!(wave_in(1.0), ("1D".to_string(), false));
    assert_eq!(wave_in(0.55), ("14H".to_string(), true));
    assert_eq!(wave_in(0.0), ("NOW".to_string(), true));
    // To the raid's rising at dawn, not its day's midnight (the owner,
    // 2026-11-30: NOW six hours before the dead came).
    let mut game = Game::with_world(World::blank(512), 3);
    game.raids = true;
    game.place_built(ashenfort::sim::building::Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
    let (raid, _) = game.next_raid().expect("a raid to come");
    let day = ashenfort::config::DAY_TICKS as u64;
    game.clock.tick = raid as u64 * day;
    assert_eq!(wave_in(raid_left(&game, raid)), ("6H".to_string(), true), "its day's midnight: six hours to go");
    game.clock.tick = (raid as u64 - 1) * day + day / 2;
    assert_eq!(wave_in(raid_left(&game, raid)), ("18H".to_string(), true), "the noon before");
    game.clock.tick = raid as u64 * day + (day as f32 * ashenfort::config::RAID_RISES) as u64;
    assert_eq!(wave_in(raid_left(&game, raid)), ("NOW".to_string(), true), "at its dawn, when it rises");
}

/// A smithy clicked opens its card and marks its people: one Esc closes
/// both (it took two), and so does a right click on the map - which never
/// asks for the game menu (the owner, 2026-11-26).
#[test]
fn one_esc_or_a_right_click_closes_a_building_clicked() {
    use ashenfort::sim::building::Pose;
    let session = || {
        let mut g = Game::with_world(World::blank(1024), 1);
        g.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        g.place_built(Pose { mirror: false, span: 0, kind: Kind::Smithy, x: 600.0, y: 600.0, dx: 0.0, dy: 1.0 }).unwrap();
        Session::with_game(g, Camera { x: 600.0, y: 600.0, zoom: 1 })
    };
    let (mut world, mut ui) = (Frame::new(320, 180), Frame::layer(320, 180, UI_DETAIL));
    let mut go = |s: &mut Session, i: Input| s.frame(&i, 0.05, &mut world, &mut ui);
    let at = |left: bool, right: bool, keys: Vec<Key>| Input { mx: 160, my: 90, left_pressed: left, left_down: left, right_down: right, keys, ..Default::default() };
    let click = |go: &mut dyn FnMut(&mut Session, Input), s: &mut Session| {
        go(s, at(false, false, vec![]));
        go(s, at(true, false, vec![]));
        go(s, at(false, false, vec![]));
        assert!(s.pinned.is_some() && s.linked.is_some(), "the smithy's card open and its people marked");
    };
    let mut s = session();
    click(&mut go, &mut s);
    go(&mut s, at(false, false, vec![Key::Cancel]));
    assert!(s.pinned.is_none() && s.linked.is_none() && !s.game_menu, "one Esc closes it");
    click(&mut go, &mut s);
    go(&mut s, at(false, true, vec![]));
    go(&mut s, at(false, false, vec![]));
    assert!(s.pinned.is_none() && s.linked.is_none(), "a right click closes it");
    go(&mut s, at(false, true, vec![]));
    go(&mut s, at(false, false, vec![]));
    assert!(!s.game_menu, "nor does a right click ask for the game menu");
}

/// The settings page has DEFAULTS beside BACK (the owner, 2026-11-27).
#[test]
fn the_settings_page_has_defaults_beside_back() {
    let s = Settings::default();
    let page = SettingsPage { s: &s };
    let ui = Frame::layer(480, 270, UI_DETAIL);
    let (w, h) = (ui.w as i32, ui.h as i32);
    let at = |want: SetHit| (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).find(|&(x, y)| page.hit(&ui, x, y) == Some(want));
    let (d, b) = (at(SetHit::Defaults).expect("a DEFAULTS button"), at(SetHit::Back).expect("a BACK button"));
    assert!(d.0 < b.0 && (d.1 - b.1).abs() < 4, "side by side, DEFAULTS first: {d:?} {b:?}");
}

/// A menu's button acts when the mouse button is let go, and a page knows
/// only of a press begun on it: SETTINGS pressed and held, the settings
/// page that opens neither drags its slider nor clicks when it is let go
/// (the owner, 2026-11-29).
#[test]
fn a_menu_button_acts_on_letting_go_and_a_held_press_stays_on_its_page() {
    use ashenfort::ui::menu::Clicks;
    let mouse = |pressed: bool, down: bool, released: bool| Input { left_pressed: pressed, left_down: down, left_released: released, ..Default::default() };
    let seen = |i: Input| (i.left_pressed, i.left_down, i.left_released);
    let mut clicks = Clicks::default();
    // Down and up on one page: the click is the letting go.
    assert_eq!(seen(clicks.take(&mouse(true, true, false), 1)), (true, true, false));
    assert_eq!(seen(clicks.take(&mouse(false, true, false), 1)), (false, true, false));
    assert_eq!(seen(clicks.take(&mouse(false, false, true), 1)), (false, false, true));
    // Down on one page, held into the next (Esc, say): nothing held there, no click.
    clicks.take(&mouse(true, true, false), 1);
    assert_eq!(seen(clicks.take(&mouse(false, true, false), 2)), (false, false, false));
    assert_eq!(seen(clicks.take(&mouse(false, false, true), 2)), (false, false, false));
    // And pressed anew there, it is that page's.
    assert_eq!(seen(clicks.take(&mouse(true, true, false), 2)), (true, true, false));
    assert_eq!(seen(clicks.take(&mouse(false, false, true), 2)), (false, false, true));
}
