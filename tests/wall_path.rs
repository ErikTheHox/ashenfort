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

/// A company sent onto a wall beyond a corner, the only stair before it,
/// goes up there and walks the walkway round the corner, through its
/// turret: every step a walked one, no longer than their pace.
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
    // (Stairs before the corner only.)
    game.lines[id as usize].as_mut().unwrap().stairs.retain(|&st| st < corner.s - 60.0);
    assert!(!game.lines[id as usize].as_ref().unwrap().stairs.is_empty());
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
