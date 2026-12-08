//! A wall drawn through several points is one wall (the owner, 2026-12-07,
//! walls-plan.md section 10): one line for all its stops, one side of it
//! facing the dead all along, each point rounded or - where it turns sharply
//! - a corner with a turret; the walkway walked round every corner.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::wall::{self, End};
use ashenfort::sim::war::{Arm, Duty};
use ashenfort::sim::{Command, Game};
use ashenfort::world::*;

type P = (f32, f32);

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

/// A blank map with a town hall south of its middle.
fn town(seed: u64) -> Game {
    let mut game = Game::with_world(World::blank(1024), seed);
    (game.autonomy, game.camping, game.debug.no_fog) = (false, false, true);
    game.place_built(pose(Kind::TownHall, 512.0, 800.0, 0.0, 1.0)).unwrap();
    game
}

/// Lays a wall through `pts`, built, by the player's command.
fn lay(game: &mut Game, pts: &[P], side: f32) -> u16 {
    let before = game.lines.len();
    game.apply(Command::PlaceWall(Kind::StoneWall, pts.to_vec(), side)).unwrap();
    let id = (0..game.lines.len()).rev().find(|&i| game.lines[i].is_some() && i >= before.saturating_sub(1)).unwrap() as u16;
    let parts: Vec<u16> = game.lines[id as usize].as_ref().map(|l| l.sections.iter().chain(&l.gates).copied().collect()).unwrap();
    for i in parts {
        game.finish(i);
    }
    id
}

const ZIGZAG: [P; 6] = [(140.0, 220.0), (210.0, 160.0), (250.0, 240.0), (320.0, 150.0), (350.0, 250.0), (430.0, 210.0)];

/// The owner's star of walls: drawn at every strange angle, a wall is one
/// line and shows the dead one face - its battlements on one side from end
/// to end, a turret on each sharp corner - where the same clicks laid length
/// by length turn their faces this way and that.
#[test]
fn a_wall_drawn_through_many_points_is_one_wall_with_one_face() {
    let mut game = town(1);
    // (What it was: a wall to each length, each choosing its own outside.)
    // (North-west of the village, near it, where some lengths point at it and some past it.)
    let east: Vec<P> = ZIGZAG.iter().map(|p| (p.0, p.1 + 350.0)).collect();
    let each: Vec<f32> = east.windows(2).map(|w| game.plan_line(Kind::StoneWall, w[0], None, w[1], false).outside).collect();
    assert!(each.iter().any(|&o| o != each[0]), "length by length the faces turn: {each:?}");
    for side in [1.0f32, -1.0] {
        let pts: Vec<P> = ZIGZAG.iter().map(|p| (p.0 + if side > 0.0 { 0.0 } else { 400.0 }, p.1)).collect();
        let lines = game.lines.iter().flatten().count();
        let id = lay(&mut game, &pts, side);
        assert_eq!(game.lines.iter().flatten().count(), lines + 1, "one wall for all its stops");
        let l = game.lines[id as usize].as_ref().unwrap();
        assert_eq!((l.outside, l.corners.len()), (side, 4), "the side asked for; a turret at each of its four sharp turns");
        for (c, p) in l.corners.iter().zip(&pts[1..5]) {
            assert_eq!((c.x, c.y), *p, "the turret on the point clicked");
        }
        for p in pts.first().into_iter().chain(pts.last()).chain(&pts[1..5]) {
            assert!(game.wall_node_near(*p, 1.0).is_some(), "its ends and corners remembered to snap to: {p:?}");
        }
        // Battlements (their merlons the lit masonry) along the outer face
        // and nowhere along the inner, clear of the corners.
        let half = WALL_WIDTH / 2.0;
        let (mut merlons, mut looked) = (0, 0);
        let mut s = 2.0;
        while s < l.len - 2.0 {
            // (And of the inside of each corner, where the two lengths' inner
            // faces run into each other's walkway.)
            if l.corners.iter().all(|c| (s - c.s).abs() > c.reach() + 14.0) {
                let (out, inn) = (l.point(s, side * (half - 1.0)), l.point(s, -side * (half - 0.5)));
                let at = |p: P| game.world.cover[game.world.idx(p.0 as usize, p.1 as usize)];
                assert!(at(out) == M_MASONRY || at(out) == M_MASONRY + 1, "the outer face at {s}: {}", at(out));
                assert_eq!(at(inn), M_MASONRY, "the inner face plain at {s}");
                merlons += (at(out) == M_MASONRY + 1) as u32;
                looked += 1;
            }
            s += 1.0;
        }
        assert!(looked > 200 && merlons * 3 > looked, "merlons all along the outer face: {merlons} of {looked}");
    }
}

/// With no side asked for, a wall faces away from the village along most
/// of its length whichever way it is drawn; one run on from the end of
/// another carries on that wall's face, whatever the village says; and a
/// ring faces outward wherever it stands.
#[test]
fn a_wall_chooses_one_side_by_itself() {
    let mut game = town(2);
    let back: Vec<P> = ZIGZAG.iter().rev().copied().collect();
    let (there, here) = (game.plan_path(Kind::StoneWall, &ZIGZAG, None), game.plan_path(Kind::StoneWall, &back, None));
    assert_eq!(there.outside, -here.outside, "the same side of the ground, drawn either way");
    let m = there.samples[there.samples.len() / 2];
    let (nx, ny) = m.normal();
    assert!((nx * (m.x - 512.0) + ny * (m.y - 800.0)) * there.outside > 0.0, "away from the village");
    // A wall facing the village (the player's choice), and one run on from
    // its east end: the same face.
    let first = lay(&mut game, &[(600.0, 300.0), (760.0, 300.0)], 1.0);
    let f = game.lines[first as usize].as_ref().unwrap().facing(150.0);
    assert!(f.1 > 0.9, "the first faces south, to the village: {f:?}");
    let plan = game.plan_path(Kind::StoneWall, &[(763.0, 302.0), (860.0, 320.0), (900.0, 420.0)], None);
    assert_eq!(plan.ends[0], End::Line(first), "joined to its end");
    let (nx, ny) = wall::at_s(&plan.samples, 20.0).normal();
    assert!(ny * plan.outside > 0.5, "carrying on its face: {:?}", (nx * plan.outside, ny * plan.outside));
    // A ring out in the field: every length faces away from its middle.
    let ring = [(150.0, 500.0), (300.0, 480.0), (330.0, 620.0), (160.0, 640.0), (150.0, 500.0)];
    for pts in [ring.to_vec(), ring.iter().rev().copied().collect::<Vec<P>>()] {
        let plan = game.plan_path(Kind::StoneWall, &pts, None);
        assert!(plan.error.is_none() && plan.corners.len() == 4, "a ring: its first point a corner as the others ({} corners)", plan.corners.len());
        for p in plan.samples.iter().step_by(40) {
            let (nx, ny) = p.normal();
            let out = (nx * (p.x - 235.0) + ny * (p.y - 560.0)) * plan.outside;
            assert!(out > 0.0 || plan.corners.iter().any(|c| (c.x - p.x).hypot(c.y - p.y) < 1.0), "outward at {:?}", (p.x, p.y));
        }
    }
}

/// What the tool shows is what is built: the plan's pixels are the wall's,
/// every pixel of a turret among them, and nothing else is laid.
#[test]
fn the_plan_is_the_wall_turrets_and_all() {
    let mut game = town(3);
    let plan = game.plan_path(Kind::StoneWall, &ZIGZAG, Some(1.0));
    let want: std::collections::HashSet<(u16, u16)> = plan.pixels().collect();
    let corners = plan.corners.clone();
    assert_eq!(want.len(), plan.pixels().count(), "no pixel in two sections");
    for c in &corners {
        let r = TURRET_R as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                if (dx as f32).hypot(dy as f32) < TURRET_R - 1.0 {
                    assert!(want.contains(&((c.x as i32 + dx) as u16, (c.y as i32 + dy) as u16)), "the turret whole at {dx},{dy}");
                }
            }
        }
    }
    lay(&mut game, &ZIGZAG, 1.0);
    let w = &game.world;
    let stood: std::collections::HashSet<(u16, u16)> = (0..w.size * w.size).filter(|&i| is_wall(w.cover[i])).map(|i| ((i % w.size) as u16, (i / w.size) as u16)).collect();
    assert_eq!(stood, want, "built as planned");
}

/// A road crossing the wall at a corner gets its gatehouse beside the
/// turret, not on it.
#[test]
fn a_gatehouse_stands_clear_of_a_turret() {
    let mut game = town(4);
    for y in 100..400usize {
        for x in 297..303usize {
            let i = game.world.idx(x, y);
            game.world.ground[i] = G_ROAD;
        }
    }
    let plan = game.plan_path(Kind::StoneWall, &[(150.0, 300.0), (300.0, 250.0), (450.0, 300.0)], Some(-1.0));
    assert_eq!((plan.corners.len(), plan.gates.len()), (0, 1), "a gentle bend over the road: a gatehouse in it");
    let plan = game.plan_path(Kind::StoneWall, &[(150.0, 380.0), (300.0, 250.0), (450.0, 380.0)], Some(-1.0));
    assert_eq!((plan.corners.len(), plan.gates.len()), (1, 1), "a corner on the road: a turret, and the gatehouse");
    let (c, g) = (plan.corners[0], &plan.gates[0]);
    assert!((g.1 - c.s).abs() >= GATEHOUSE_LEN / 2.0 + c.reach(), "beside the turret: gate at {}, corner at {}", g.1, c.s);
    assert!((g.0.x - c.x).hypot(g.0.y - c.y) >= GATEHOUSE_LEN / 2.0 + TURRET_R - 1.0);
}

/// A company sent onto a wall beyond a corner, the only stairs before it,
/// goes up there and walks the walkway round the corner, through its
/// turret: every step a walked one, no longer than their pace. (No wall
/// stairs are set on the corner itself.)
#[test]
fn soldiers_walk_the_wall_round_a_corner() {
    let mut game = town(5);
    game.place_built(pose(Kind::House, 440.0, 740.0, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::House, 440.0, 770.0, 1.0, 0.0)).unwrap();
    let swords = game.place_built(pose(Kind::Garrison, 600.0, 760.0, -1.0, 0.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 3_000);
    game.put(swords, Cargo::Swords, 20);
    game.put(swords, Cargo::Shields, 20);
    // North of the town: west to east, a sharp corner, then south-east.
    let id = lay(&mut game, &[(300.0, 520.0), (560.0, 520.0), (600.0, 700.0)], -1.0);
    let corner = game.lines[id as usize].as_ref().unwrap().corners[0];
    // (Wall stairs before the corner only.)
    let l = game.lines[id as usize].clone().unwrap();
    let (by, on) = (l.point(corner.s - 6.0, 0.0), l.point(corner.s - 100.0, 0.0));
    assert_eq!(game.add_rampart(by.0, by.1, 1.0), Err("TOO NEAR A CORNER OF THE WALL"));
    let stairs = game.add_rampart(on.0, on.1, 1.0).unwrap();
    game.finish(stairs);
    game.apply(Command::Rally(swords, Some((420.0, 600.0)))).unwrap();
    game.apply(Command::Hire(swords, 6, Arm::Sword)).unwrap();
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    let c = game.companies[0].id;
    let post = game.lines[id as usize].as_ref().unwrap().point(corner.s + 90.0, 0.0);
    game.apply(Command::Move(c, post)).unwrap();
    let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut round = 0;
    for _ in 0..4000 {
        game.tick();
        for s in &game.soldiers {
            if let Some(&(px, py)) = last.get(&s.id) {
                let step = (s.x - px).hypot(s.y - py);
                assert!(step <= s.pace() + 0.01, "soldier {} jumped {step:.2} px at {:?}", s.id, s.up);
            }
            if s.duty == Duty::Line {
                last.insert(s.id, (s.x, s.y));
            } else {
                last.remove(&s.id);
            }
            round += s.up.is_some_and(|u| (u.s - corner.s).abs() < 1.0) as u32;
        }
    }
    assert!(round > 0, "they came by the corner");
    for s in &game.soldiers {
        let u = s.up.unwrap_or_else(|| panic!("soldier {} up on the wall ({:.0},{:.0})", s.id, s.x, s.y));
        assert!(u.line == id && u.s > corner.s + 40.0 && !u.moving, "stood beyond the corner: {u:?}");
    }
}

/// The wall tool's squares (the owner, 2026-12-07): a right click on a
/// length drawn out puts a square there, on the wall, and the wall is
/// shaped by dragging it - far enough, into a corner with its turret; a
/// right click on a square takes it away; FLIP in its window, or F, turns
/// the whole wall to face the other way, and so it is built.
#[test]
fn the_wall_tool_adds_and_takes_squares_and_flips() {
    use ashenfort::render::Frame;
    use ashenfort::ui::{Input, Key, Session, Tool};
    let mut session = Session::new(64, 6);
    session.game = town(6);
    (session.cam.x, session.cam.y, session.cam.zoom) = (400.0, 500.0, 1);
    let (w, h) = (480usize, 270usize);
    let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
    session.pick(Tool::Build(Kind::StoneWall));
    // (left pressed, left down, right down)
    let mut step = |s: &mut Session, (x, y): P, (pressed, down, right): (bool, bool, bool), keys: Vec<Key>| {
        // (Below zero: a place on the screen, not in the world - `button`.)
        let input = if x < 0.0 {
            Input { mx: -x as i32, my: -y as i32, left_pressed: pressed, left_down: down, ..Default::default() }
        } else {
            let (fx, fy) = s.cam.to_frame(w, h, x, y);
            Input { mx: fx * UI_DETAIL as i32, my: fy * UI_DETAIL as i32, world_mouse: Some((fx, fy)), left_pressed: pressed, left_down: down, right_down: right, keys, ..Default::default() }
        };
        s.frame(&input, 0.016, &mut world, &mut ui);
    };
    let (up, press, held, right) = ((false, false, false), (true, true, false), (false, true, false), (false, false, true));
    // (The cursor is at the middle of a pixel.)
    let (a, b) = ((300.5, 500.5), (500.5, 500.5));
    step(&mut session, a, press, vec![]);
    step(&mut session, (400.0, 500.0), held, vec![]);
    step(&mut session, b, held, vec![]);
    step(&mut session, b, up, vec![]);
    assert_eq!(session.wall_points().0, vec![a, b]);
    // A right click on the wall, a little off its middle line: a square
    // there, on the line.
    step(&mut session, (360.0, 503.0), right, vec![]);
    step(&mut session, (360.0, 503.0), up, vec![]);
    let pts = session.wall_points().0;
    assert!(pts.len() == 3 && (pts[1].0 - 360.5).abs() < 1.0 && (pts[1].1 - 500.5).abs() < 0.1, "a square on the wall where it was clicked: {pts:?}");
    // Off the wall a right click adds none (and keeps what is drawn).
    step(&mut session, (360.0, 440.0), right, vec![]);
    step(&mut session, (360.0, 440.0), up, vec![]);
    assert_eq!(session.wall_points().0.len(), 3);
    // On the square: it is taken away.
    step(&mut session, (360.0, 500.0), right, vec![]);
    step(&mut session, (360.0, 500.0), up, vec![]);
    assert_eq!(session.wall_points().0, vec![a, b], "the square taken away");
    // Put again, and dragged far out: a corner.
    step(&mut session, (400.0, 500.0), right, vec![]);
    step(&mut session, (400.0, 500.0), up, vec![]);
    let corner = (400.5, 400.5);
    step(&mut session, (400.0, 500.0), press, vec![]);
    step(&mut session, (400.0, 450.0), held, vec![]);
    step(&mut session, corner, held, vec![]);
    step(&mut session, corner, up, vec![]);
    assert_eq!(session.wall_points().0, vec![a, corner, b]);
    // FLIP turns it, F turns it back, FLIP again: built facing as shown.
    step(&mut session, (400.0, 560.0), up, vec![]);
    let was = session.wall_points().1;
    let spots = session.close_spots();
    assert_eq!(spots.len(), 3, "BUILD, FLIP and DROP");
    // (A click on a button of its window: where it was drawn, in UI pixels.)
    let button = |r: (i32, i32, i32, i32)| (-(r.0 + 4) as f32, -(r.1 + 4) as f32);
    step(&mut session, button(spots[1]), press, vec![]);
    step(&mut session, (400.0, 560.0), up, vec![]);
    assert_eq!(session.wall_points(), (vec![a, corner, b], -was), "FLIP turns the whole wall, and adds no length");
    step(&mut session, (400.0, 560.0), up, vec![Key::Flip]);
    step(&mut session, (400.0, 560.0), up, vec![]);
    assert_eq!(session.wall_points().1, was, "F turns it back");
    step(&mut session, button(spots[1]), press, vec![]);
    step(&mut session, (400.0, 560.0), up, vec![]);
    step(&mut session, button(spots[0]), press, vec![]);
    let lines: Vec<_> = session.game.lines.iter().flatten().collect();
    assert_eq!(lines.len(), 1, "built: one wall");
    let l = lines[0];
    assert_eq!((l.outside, l.corners.len()), (-was, 1), "facing as it was turned, a turret on its corner");
    assert_eq!((l.corners[0].x, l.corners[0].y), corner);
    assert!(session.wall_points().0.is_empty(), "nothing left drawn out");
}

/// A save from before 2026-12-07 keeps its timber stairs - those its walls
/// were laid with, straight out from the wall - and they are climbed as they
/// were: up and down by them, over the face nowhere else; Clear takes one
/// alone, and wall stairs keep clear of them.
#[test]
fn an_old_saves_timber_stairs_are_still_climbed() {
    let mut game = town(7);
    let swords = game.place_built(pose(Kind::Garrison, 600.0, 760.0, -1.0, 0.0)).unwrap();
    game.add_settlers(20);
    game.set_stock(Cargo::Food, 3_000);
    game.put(swords, Cargo::Swords, 20);
    game.put(swords, Cargo::Shields, 20);
    let id = lay(&mut game, &[(300.0, 520.0), (700.0, 520.0)], -1.0);
    // As such a save has them: the steps pixels of the wall's section
    // there, their place among the wall's stairs, and no flight to it.
    let st = 200.0;
    let l = game.lines[id as usize].clone().unwrap();
    let steps = wall::stair_pixels(&l.samples, st, -l.outside, WALL_WIDTH, 0.0);
    let at = l.point(st, 0.0);
    let section = *l.sections.iter().find(|&&b| game.buildings[b as usize].as_ref().unwrap().line.as_ref().unwrap().holds(at.0 as i32, at.1 as i32)).unwrap();
    let piece = game.buildings[section as usize].as_mut().unwrap().line.as_mut().unwrap();
    piece.px.extend(steps.iter().map(|&(x, y, m)| (x, y, m, 0)));
    piece.px.sort_by_key(|&(x, y, ..)| (y, x));
    let piece = piece.clone();
    piece.stamp(&mut game.world, 1.0);
    game.lines[id as usize].as_mut().unwrap().stairs.push(st);
    game.after_load(&[], false);
    let l = game.lines[id as usize].clone().unwrap();
    assert_eq!((l.rise(st), l.head(st), l.foot(st).0), (0.0, st, st), "a stair straight out from the wall");
    let by = l.point(st + 8.0, 0.0);
    assert_eq!(game.add_rampart(by.0, by.1, -1.0), Err("THE WALL HAS STAIRS THERE ALREADY"));
    game.apply(Command::Rally(swords, Some((500.0, 600.0)))).unwrap();
    game.apply(Command::Hire(swords, 6, Arm::Sword)).unwrap();
    for _ in 0..DAY_TICKS / 2 {
        game.tick();
    }
    let c = game.companies[0].id;
    let half = WALL_WIDTH / 2.0;
    let mut over = 0;
    for to in [l.point(st + 60.0, 0.0), (500.0, 600.0)] {
        game.apply(Command::Move(c, to)).unwrap();
        for _ in 0..2500 {
            game.tick();
            for s in &game.soldiers {
                if let Some(u) = s.up.filter(|u| u.d.abs() > half - WALL_FACE) {
                    assert!((u.s - st).abs() < 0.01, "soldier {} over the face away from the stair: {u:?}", s.id);
                    over += 1;
                }
            }
        }
        let up = game.soldiers.iter().filter(|s| s.up.is_some()).count();
        assert_eq!(up, if to.1 < 560.0 { game.soldiers.len() } else { 0 }, "all up by it, and all down again");
    }
    assert!(over > 100, "by the stair: {over} steps on it");
    // Clear on one of its steps: the stair alone.
    let sections = game.lines[id as usize].as_ref().unwrap().sections.len();
    let step = steps[steps.len() / 2];
    game.apply(Command::Bulldoze(step.0 as f32 + 0.5, step.1 as f32 + 0.5)).unwrap();
    let l = game.lines[id as usize].as_ref().unwrap();
    assert!(l.stairs.is_empty() && l.sections.len() == sections, "the stair gone, the wall whole");
    assert!(steps.iter().all(|&(x, y, _)| game.world.cover[game.world.idx(x as usize, y as usize)] < C_BUILDING), "its steps open ground");
}

/// Saved and loaded, a wall keeps its corners and its wall stairs, the
/// turned ones turned.
#[test]
fn a_saved_wall_keeps_its_turrets_and_its_stairs() {
    // (Only a map made from a seed can be saved.)
    let mut game = Game::new(1024, 3);
    (game.autonomy, game.locks_off, game.raids) = (false, true, false);
    let (sx, sy) = game.world.start();
    game.place_built(pose(Kind::TownHall, sx, sy, 0.0, 1.0)).unwrap();
    let id = lay(&mut game, &[(sx - 300.0, sy + 200.0), (sx, sy + 200.0), (sx + 60.0, sy + 110.0), (sx + 300.0, sy + 200.0)], 1.0);
    let wall = game.lines[id as usize].clone().unwrap();
    assert!(!wall.corners.is_empty());
    // One flight each way, clear of the corners.
    let mut turns = [1.0f32, -1.0].into_iter();
    let mut rise = turns.next();
    for k in 0..(wall.len / 4.0) as u32 {
        let Some(r) = rise else { break };
        let p = wall.point(k as f32 * 4.0, 0.0);
        if let Ok(i) = game.add_rampart(p.0, p.1, r) {
            game.finish(i);
            rise = turns.next();
        }
    }
    let seen = |g: &Game| g.lines[id as usize].as_ref().map(|l| (l.corners.iter().map(|c| (c.x, c.y, c.s)).collect::<Vec<_>>(), l.stairs.clone(), l.flights.clone(), l.stairs.iter().map(|&st| (l.rise(st), l.foot(st), l.head(st))).collect::<Vec<_>>())).unwrap();
    let before = seen(&game);
    assert_eq!(before.1.len(), 2, "both flights set: {:?}", before.1);
    assert_eq!(before.3.iter().map(|f| f.0).collect::<Vec<_>>(), [1.0, -1.0]);
    let loaded = ashenfort::save::decode(&ashenfort::save::encode(&ashenfort::ui::Session::with_game(game, ashenfort::render::Camera { x: 512.0, y: 512.0, zoom: 1 }))).unwrap();
    assert_eq!(seen(&loaded.game), before, "the wall as it was saved");
}

/// A tower in hand over a corner's turret goes exactly onto it (the owner,
/// 2026-12-07: "a tower can be placed exactly on top"), its door down the
/// middle of the corner's inside, whether the inside is the narrow side of
/// the corner or the wide one; beside the corner it stands on the wall as
/// ever. Its crew goes in by that door and up, every step a walked one, and
/// so do the bowmen of a company posted by it.
#[test]
fn a_tower_goes_exactly_onto_a_turret_and_is_manned() {
    for (k, (ux, uy)) in [(0.342f32, 0.940f32), (0.0, 1.0), (-0.5, 0.866), (0.342, -0.940), (0.0, -1.0), (-0.5, -0.866)].into_iter().enumerate() {
        let mut game = town(20 + k as u64);
        game.add_settlers(30);
        game.set_stock(Cargo::Food, 2_000);
        let id = lay(&mut game, &[(300.0, 500.0), (500.0, 500.0), (500.0 + ux * 150.0, 500.0 + uy * 150.0)], 1.0);
        let wall = game.lines[id as usize].clone().unwrap();
        assert_eq!(wall.corners.len(), 1, "case {k}: a corner with its turret");
        let c = wall.corners[0];
        let on = game.fit_tower(pose(Kind::Tower, c.x + 8.0, c.y - 6.0, 0.0, 1.0));
        assert_eq!((on.x, on.y), (c.x.floor() + 0.5, c.y.floor() + 0.5), "case {k}: exactly on the turret");
        // (Its door on the inside: away from the side that faces the dead.)
        let out = wall.facing(c.s - c.swing - 2.0);
        assert!(on.dx * out.0 + on.dy * out.1 < -0.2, "case {k}: its door on the inside: {:.2},{:.2}, the wall facing {out:?}", on.dx, on.dy);
        let beside = wall.point(c.s - c.reach() - 40.0, 0.0);
        let by = game.fit_tower(pose(Kind::Tower, beside.0, beside.1 + 3.0, 0.0, 1.0));
        assert!((by.x - beside.0).abs() < 2.0 && (by.y - beside.1).abs() < 2.0, "case {k}: beside the corner, on the wall there");
        let t = game.place_built(on).unwrap_or_else(|e| panic!("case {k}: the tower on the turret: {e}"));
        assert!(game.lines[id as usize].as_ref().unwrap().towers.contains(&t), "case {k}: the wall's tower");
        let tp = game.buildings[t as usize].as_ref().unwrap().pose;
        // No turret's stone left showing round it.
        for (x, y) in [(c.x + 9.0, c.y), (c.x - 9.0, c.y), (c.x, c.y + 9.0), (c.x, c.y - 9.0)] {
            assert!(tp.contains(x, y, 0.0), "case {k}: the tower over the whole turret");
        }
        let mut last: std::collections::HashMap<u32, (f32, f32)> = Default::default();
        let mut walk = |game: &mut Game, ticks: u32| {
            for _ in 0..ticks {
                game.tick();
                for s in game.soldiers.iter().filter(|s| s.duty == Duty::Line) {
                    if let Some(&(px, py)) = last.get(&s.id) {
                        let step = (s.x - px).hypot(s.y - py);
                        assert!(step <= s.pace() + 0.01, "case {k}: soldier {} jumped {step:.2} px at {:.1},{:.1}", s.id, s.x, s.y);
                    }
                    last.insert(s.id, (s.x, s.y));
                }
            }
        };
        // The bowmen of a company posted by it.
        let g = game.place_built(pose(Kind::Garrison, 420.0, 700.0, 0.0, -1.0)).unwrap();
        game.put(g, Cargo::Bows, 5);
        game.put(g, Cargo::Arrows, 20);
        game.apply(Command::Hire(g, 5, Arm::Bow)).unwrap();
        walk(&mut game, DAY_TICKS / 2);
        let company = game.companies[0].id;
        let door = game.buildings[t as usize].as_ref().unwrap().door_px();
        // (Sent to the ground before its door, clear of the wall.)
        let before = (tp.x + tp.dx * 34.0, tp.y + tp.dy * 34.0);
        game.apply(Command::Move(company, before)).unwrap_or_else(|e| panic!("case {k}: posted by the tower: {e}"));
        walk(&mut game, 2500);
        let up = game.soldiers.iter().filter(|s| tp.contains(s.x, s.y, 0.0)).count();
        assert_eq!(up, 5, "case {k}: the posted bowmen up on the tower (its door {door:?})");
        game.apply(Command::Move(company, (420.0, 740.0))).unwrap();
        walk(&mut game, 1500);
        // Its own crew.
        game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
        game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
        game.apply(Command::Hire(t, 10, Arm::Bow)).unwrap();
        walk(&mut game, DAY_TICKS / 2);
        let crew: Vec<_> = game.soldiers.iter().filter(|s| s.garrison == t).collect();
        assert_eq!(crew.len(), TOWER_ARCHERS, "case {k}: the crew raised");
        for s in crew {
            assert!(tp.contains(s.x, s.y, 0.0) && s.visible(), "case {k}: soldier {} up on the tower: {:.0},{:.0}", s.id, s.x, s.y);
        }
    }
}

/// Where a wall is run on from another's end at a sharp turn, a turret
/// rounds the corner; carried straight on, none.
#[test]
fn walls_joined_end_to_end_at_a_sharp_turn_get_a_turret() {
    let mut game = town(31);
    lay(&mut game, &[(300.0, 500.0), (500.0, 500.0)], 1.0);
    let corners = |g: &Game, id: u16| g.lines[id as usize].as_ref().unwrap().corners.clone();
    let stone = |g: &Game, x: f32, y: f32| is_stone_wall(g.world.cover[g.world.idx(x as usize, y as usize)]);
    // Before: the corner's outside is open ground.
    assert!(!stone(&game, 508.0, 505.0));
    let sharp = lay(&mut game, &[(500.0, 500.0), (470.0, 420.0)], 1.0);
    let c = corners(&game, sharp);
    assert_eq!(c.len(), 1, "a turret where it turns sharply out of the other's end");
    assert!((c[0].x - 500.0).abs() < 1.0 && (c[0].y - 500.0).abs() < 1.0 && c[0].s == 0.0);
    assert!(stone(&game, 508.0, 505.0), "its stones round the corner's outside");
    let on = game.fit_tower(pose(Kind::Tower, 505.0, 497.0, 0.0, 1.0));
    assert_eq!((on.x, on.y), (c[0].x.floor() + 0.5, c[0].y.floor() + 0.5), "a tower in hand goes onto it too");
    let straight = lay(&mut game, &[(300.0, 500.0), (200.0, 500.0)], -1.0);
    assert!(corners(&game, straight).is_empty(), "none carried straight on");
}

/// Every centre pixel of wall `id` from `a` to `b` along it that is not
/// standing stone.
fn gaps(game: &Game, id: u16, a: f32, b: f32) -> Vec<(u16, u16)> {
    let l = game.lines[id as usize].as_ref().unwrap();
    (0..=((b - a) as i32)).map(|k| l.point(a + k as f32, 0.0)).filter(|p| !is_stone_wall(game.world.cover[game.world.idx(p.0 as usize, p.1 as usize)])).map(|p| (p.0 as u16, p.1 as u16)).collect()
}

/// Is every pixel within `r` of `(x, y)` standing stone?
fn disc(game: &Game, (x, y): P, r: f32) -> bool {
    (-12..=12).all(|dy| (-12..=12).all(|dx| {
        let (px, py) = (x as i32 + dx, y as i32 + dy);
        (px as f32 + 0.5 - x).hypot(py as f32 + 0.5 - y) > r || is_stone_wall(game.world.cover[game.world.idx(px as usize, py as usize)])
    }))
}

/// A long wall, then a U added onto it (the owner, 2026-12-07: "small
/// towers on those overlaps"): a turret where each foot of the U sits on
/// the long wall, whole - the long wall's stones there laid as the
/// turret's, never taken up: while the U is only marked out the long wall
/// stands unbroken. A tower in hand goes exactly onto such a turret and can
/// be built there. Pulled down again, the U leaves the long wall as it was;
/// the long wall pulled down under a foot leaves the U standing.
#[test]
fn a_wall_added_onto_another_gets_a_small_tower_at_each_foot() {
    let cover = |g: &Game| -> Vec<u8> { (488..=512).flat_map(|y| (300..=600).map(move |x| (x, y))).map(|(x, y)| g.world.cover[g.world.idx(x, y)]).collect() };
    let feet = [(380.0, 500.0), (500.0, 500.0)];
    // The long wall, and the U marked out on it (`up`: on the side the long
    // wall faces; else on its inside).
    let marked = |up: bool| {
        let y = if up { 430.0 } else { 570.0 };
        let mut game = town(41);
        let long = lay(&mut game, &[(300.0, 500.0), (600.0, 500.0)], 1.0);
        let before = cover(&game);
        assert!(!disc(&game, feet[0], 10.0), "no turret yet");
        game.apply(Command::PlaceWall(Kind::StoneWall, vec![feet[0], (380.0, y), (500.0, y), feet[1]], 1.0)).unwrap();
        let u = game.lines.len() as u16 - 1;
        (game, long, u, before)
    };
    let pull = |game: &mut Game, i: u16| {
        let px = game.buildings[i as usize].as_ref().unwrap().line.as_ref().unwrap().px.clone();
        let (x, y, ..) = px[px.len() / 2];
        game.bulldoze(x as f32 + 0.5, y as f32 + 0.5).unwrap();
    };
    for up in [false, true] {
        // Marked out: the long wall unbroken, the turrets' stones in it.
        let (mut game, long, u, before) = marked(up);
        assert_eq!(gaps(&game, long, 0.0, 300.0), [], "up {up}: the long wall whole while the U goes up");
        assert!(cover(&game) != before, "up {up}: its stones under the turrets laid anew");
        let l = game.lines[u as usize].clone().unwrap();
        assert_eq!(l.corners.len(), 4, "up {up}: the U's two corners and its two feet: {:?}", l.corners);
        assert!(game.lines[long as usize].as_ref().unwrap().corners.is_empty());
        for i in l.sections.clone() {
            game.finish(i);
        }
        for f in feet {
            assert!(disc(&game, f, TURRET_R - 0.5), "up {up}: a whole turret at the foot {f:?}");
        }
        assert_eq!(gaps(&game, long, 0.0, 300.0), []);
        // A tower in hand exactly on a foot's turret, facing the long wall's inside.
        let on = game.fit_tower(pose(Kind::Tower, feet[0].0 + 5.0, feet[0].1 - 4.0, 0.0, 1.0));
        assert_eq!((on.x, on.y), (feet[0].0.floor() + 0.5, feet[0].1.floor() + 0.5), "up {up}: a tower in hand exactly on it");
        // (Its door on the long wall's inside: straight in, or - the U's
        // leg standing there - into the corner beside the leg.)
        let out = game.lines[long as usize].as_ref().unwrap().facing(80.0);
        assert!(on.dx * out.0 + on.dy * out.1 < -0.6, "up {up}: facing the long wall's inside: {:.2},{:.2}", on.dx, on.dy);
        // The U pulled down: the long wall as it was before it.
        for i in l.sections.clone() {
            pull(&mut game, i);
        }
        assert_eq!(gaps(&game, long, 0.0, 300.0), []);
        assert!(cover(&game) == before, "up {up}: the long wall's stones as they were");
        assert!(game.lines[u as usize].as_ref().is_none_or(|l| l.corners.iter().all(|c| c.swing > 0.0) && l.taken.is_empty()));

        // The long wall's section under a foot pulled down: the U stands.
        let (mut game, long, u, _) = marked(up);
        let l = game.lines[u as usize].clone().unwrap();
        for i in l.sections.clone() {
            game.finish(i);
        }
        let under = *game.lines[long as usize].as_ref().unwrap().sections.iter().find(|&&b| game.buildings[b as usize].as_ref().unwrap().line.as_ref().unwrap().holds(feet[1].0 as i32 + 14, feet[1].1 as i32)).unwrap();
        pull(&mut game, under);
        assert_eq!(gaps(&game, u, 14.0, l.len - 14.0), [], "up {up}: the U whole beyond the long wall");

        // And a tower built on a foot's turret.
        let (mut game, _, u, _) = marked(up);
        for i in game.lines[u as usize].clone().unwrap().sections {
            game.finish(i);
        }
        let on = game.fit_tower(pose(Kind::Tower, feet[0].0 + 5.0, feet[0].1 - 4.0, 0.0, 1.0));
        match game.place_built(on) {
            Ok(_) => {}
            // (Its door would be between the U's legs and the long wall:
            // there is ground there, 100 px of it.)
            Err(e) => panic!("up {up}: the tower on the foot's turret: {e}"),
        }
    }
}

/// A save from before 2026-12-07 has the long wall and its U as lengths
/// laid one by one, joined, with no turret: loaded, each end that sits on
/// another wall gets its turret - the U's feet, and its corners - and a
/// second load changes nothing. The stairs such a save's walls were laid
/// with keep their stones. Where one length carries straight on from
/// another, none.
#[test]
fn an_old_saves_joined_walls_get_their_small_towers_on_loading() {
    let mut game = town(43);
    let mut ids = Vec::new();
    for (a, b) in [((300.0, 500.0), (600.0, 500.0)), ((380.0, 500.0), (380.0, 430.0)), ((380.0, 430.0), (500.0, 430.0)), ((500.0, 430.0), (500.0, 500.0)), ((600.0, 500.0), (680.0, 500.0))] {
        game.apply(Command::PlaceLine(Kind::StoneWall, a, None, b, false)).unwrap();
        ids.push(game.lines.len() as u16 - 1);
    }
    let sections: Vec<u16> = game.lines.iter().flatten().flat_map(|l| l.sections.clone()).collect();
    for i in sections {
        game.finish(i);
    }
    // A stair of the old kind on the first leg, by its foot.
    let leg = game.lines[ids[1] as usize].clone().unwrap();
    let st = 12.0;
    let steps = wall::stair_pixels(&leg.samples, st, -leg.outside, WALL_WIDTH, 0.0);
    let at = leg.point(st, 0.0);
    let section = *leg.sections.iter().find(|&&b| game.buildings[b as usize].as_ref().unwrap().line.as_ref().unwrap().holds(at.0 as i32, at.1 as i32)).unwrap();
    let piece = game.buildings[section as usize].as_mut().unwrap().line.as_mut().unwrap();
    piece.px.retain(|&(x, y, ..)| !steps.iter().any(|s| (s.0, s.1) == (x, y)));
    piece.px.extend(steps.iter().map(|&(x, y, m)| (x, y, m, 0)));
    piece.px.sort_by_key(|&(x, y, ..)| (y, x));
    let piece = piece.clone();
    piece.stamp(&mut game.world, 1.0);
    game.lines[ids[1] as usize].as_mut().unwrap().stairs.push(st);
    assert!(game.lines.iter().flatten().all(|l| l.corners.is_empty()), "as the save has them: no turret");
    assert!(!disc(&game, (380.0, 500.0), 10.0));

    game.after_load(&[], false);
    let turrets: Vec<(f32, f32)> = game.lines.iter().flatten().flat_map(|l| l.corners.iter().map(|c| (c.x.round(), c.y.round()))).collect();
    for at in [(380.0, 500.0), (500.0, 500.0), (380.0, 430.0), (500.0, 430.0)] {
        assert!(turrets.contains(&at), "a turret at {at:?}: {turrets:?}");
    }
    assert_eq!(turrets.len(), 4, "and none where the last length carries straight on: {turrets:?}");
    for at in [(500.0, 500.0), (380.0, 430.0), (500.0, 430.0)] {
        assert!(disc(&game, at, TURRET_R - 0.5), "a whole turret at {at:?}");
    }
    assert_eq!(gaps(&game, ids[0], 0.0, 300.0), [], "the long wall whole");
    for &(x, y, m) in &steps {
        assert_eq!(game.world.cover[game.world.idx(x as usize, y as usize)], m, "the old stair's step at {x},{y} as it was");
    }
    // Loaded again: nothing more.
    let (cover, lines) = (game.world.cover.clone(), game.lines.iter().flatten().map(|l| (l.corners.clone(), l.taken.clone())).collect::<Vec<_>>());
    game.after_load(&[], false);
    assert!(game.world.cover == cover && game.lines.iter().flatten().map(|l| (l.corners.clone(), l.taken.clone())).collect::<Vec<_>>() == lines, "a second load changes nothing");
}

/// The same through a real save: the long wall and its U laid length by
/// length, saved, loaded - the turrets stand, the long wall is whole, and
/// saved and loaded once more it is the same.
#[test]
fn a_loaded_save_has_its_joined_walls_small_towers() {
    use ashenfort::render::Camera;
    use ashenfort::save;
    use ashenfort::ui::Session;
    let mut game = Game::new(1024, 3);
    (game.autonomy, game.locks_off, game.raids) = (false, true, false);
    let (sx, sy) = game.world.start();
    game.place_built(pose(Kind::TownHall, sx, sy, 0.0, 1.0)).unwrap();
    let (x, y) = (sx - 150.0, sy + 200.0);
    let mut ids = Vec::new();
    for (a, b) in [((x, y), (x + 300.0, y)), ((x + 80.0, y), (x + 80.0, y - 70.0)), ((x + 80.0, y - 70.0), (x + 200.0, y - 70.0)), ((x + 200.0, y - 70.0), (x + 200.0, y))] {
        game.apply(Command::PlaceLine(Kind::StoneWall, a, None, b, false)).unwrap();
        ids.push(game.lines.len() as u16 - 1);
    }
    let sections: Vec<u16> = game.lines.iter().flatten().flat_map(|l| l.sections.iter().chain(&l.gates).copied().collect::<Vec<_>>()).collect();
    // (The gatehouses the map's old roads asked for too: one stands by a foot.)
    for i in sections {
        game.finish(i);
    }
    assert!(game.lines.iter().flatten().all(|l| l.corners.is_empty()));
    let whole = gaps(&game, ids[0], 0.0, 300.0);
    let feet = [game.lines[ids[1] as usize].as_ref().unwrap().point(0.0, 0.0), game.lines[ids[3] as usize].as_ref().unwrap().point(70.0, 0.0)];
    let cam = Camera { x: 512.0, y: 512.0, zoom: 1 };
    let loaded = save::decode(&save::encode(&Session::with_game(game, cam))).unwrap();
    let seen = |g: &Game| g.lines.iter().flatten().map(|l| (l.corners.clone(), l.taken.len())).collect::<Vec<_>>();
    let turrets: usize = seen(&loaded.game).iter().map(|l| l.0.len()).sum();
    assert_eq!(turrets, 4, "the U's feet and its corners: {:?}", seen(&loaded.game));
    for f in feet {
        assert!(disc(&loaded.game, f, TURRET_R - 0.5), "a whole turret at the foot {f:?}");
    }
    assert_eq!(gaps(&loaded.game, ids[0], 0.0, 300.0), whole, "the long wall as whole as it was");
    let (first, cover) = (seen(&loaded.game), loaded.game.world.cover.clone());
    let again = save::decode(&save::encode(&loaded)).unwrap();
    assert!(seen(&again.game) == first && again.game.world.cover == cover, "saved and loaded again, the same");
}

/// The long wall and the U marked out together, neither built yet: the
/// joins are joins all the same, and built in either order the turrets
/// stand whole.
#[test]
fn walls_marked_out_together_get_their_small_towers_too() {
    for first in [0usize, 1] {
        let mut game = town(47);
        let mut ids = Vec::new();
        for pts in [vec![(300.0, 500.0), (600.0, 500.0)], vec![(380.0, 500.0), (380.0, 430.0), (500.0, 430.0), (500.0, 500.0)]] {
            game.apply(Command::PlaceWall(Kind::StoneWall, pts, 1.0)).unwrap();
            ids.push(game.lines.len() as u16 - 1);
        }
        assert_eq!(game.lines[ids[1] as usize].as_ref().unwrap().corners.len(), 4, "the U's corners and its feet on the wall going up");
        for k in [first, 1 - first] {
            for i in game.lines[ids[k] as usize].clone().unwrap().sections {
                game.finish(i);
            }
        }
        for f in [(380.0, 500.0), (500.0, 500.0), (380.0, 430.0), (500.0, 430.0)] {
            assert!(disc(&game, f, TURRET_R - 0.5), "built {first} first: a whole turret at {f:?}");
        }
        assert_eq!(gaps(&game, ids[0], 0.0, 300.0), []);
    }
}
