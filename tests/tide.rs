//! The tide (the owner, 2026-11-29: the dead should "swarm the walls like a
//! flow of water", "engage the entire defense system at the same time like a
//! tidal wave" - `dokumentation/horde-plan.md`, `sim::tide`): a wave risen
//! at the east edge against a town hall inside a square of stone wall 640 px
//! a side on flat open ground, as the `assault` headless scenario measures
//! it. Each figure held to here was a fraction of it before: a wave met a
//! sealed wall on 15% of its face, nine in ten of it 483 ticks behind the
//! first, and with a gatehouse went through it in one file.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Prey, RaidMix, Skeleton};
use ashenfort::sim::npc::{Cargo, State};
use ashenfort::sim::war::Arm;
use ashenfort::sim::debug::Side;
use ashenfort::sim::{Command, Game};
use ashenfort::world::{World, M_MOAT};
use std::collections::{HashMap, HashSet};

const SIZE: usize = 2048;
const C: f32 = SIZE as f32 / 2.0;
const R: f32 = 320.0;

/// How the town is walled.
#[derive(Clone, Copy, PartialEq)]
enum Works {
    /// The whole square, sealed.
    Ring,
    /// The square, a gatehouse in the middle of its east side.
    Gated,
    /// The middle half of the east side alone, 320 px, before two rows of
    /// houses 960 px from end to end.
    Stretch,
}

/// The town, its works standing and the ways mapped; dawn.
fn town(works: Works) -> Game {
    town_with(works, 0)
}

/// `town`, with so many swordsmen sent up on the east side's wall, 100 px
/// north of its middle.
fn town_with(works: Works, swords: u8) -> Game {
    let mut game = Game::with_world(World::blank(SIZE), 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: C + 0.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_build = true;
    let corners = [(C - R, C - R), (C + R, C - R), (C + R, C + R), (C - R, C + R)];
    if works == Works::Stretch {
        game.apply(Command::PlaceLine(Kind::StoneWall, (C + R, C - R / 2.0), None, (C + R, C + R / 2.0), false)).unwrap();
        for k in 0..13 {
            for x in [C - 60.5, C + 60.5] {
                game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: C - 480.0 + 80.0 * k as f32 + 0.5, dx: 1.0, dy: 0.0 }).unwrap();
            }
        }
    } else {
        for k in 0..4 {
            game.apply(Command::PlaceLine(Kind::StoneWall, corners[k], None, corners[(k + 1) % 4], false)).unwrap();
        }
    }
    if works == Works::Gated {
        game.apply(Command::CutGate(C + R, C)).unwrap();
    }
    // (A wall is laid with no way up: wall stairs along each.)
    for l in 0..game.lines.len() as u16 {
        game.stairs_along(l, 96.0);
    }
    if swords > 0 {
        game.debug.instant_garrison = true;
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: C + 150.0, y: C + 120.5, dx: 0.0, dy: -1.0 }).unwrap();
        game.apply(Command::Hire(g, swords, Arm::Sword)).unwrap();
        let company = game.companies.last().unwrap().id;
        game.apply(Command::Move(company, (C + R, C - 100.0))).unwrap();
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    game
}

/// What a wave did at the east side's wall.
#[derive(Default, Debug)]
struct Storm {
    /// The most of the east face's forty 16 px stretches with one of the
    /// dead at it (within 12 px of its outer face, or on it) at one time.
    face: usize,
    /// The largest share of those at the wall who were within 48 px of the
    /// east side's middle - where the gatehouse stands, if there is one.
    by_gate: f32,
    /// The tick each walker first came to the wall, sorted.
    came: Vec<u64>,
    /// When each giant did, and how far down the wall it came to it.
    giants: Vec<u64>,
    giants_at: Vec<f32>,
    /// Those who were up on the east wall, went through the gap knocked in
    /// it (`breach`), or came west of its line beyond its ends.
    over: usize,
    through: usize,
    past: usize,
    /// The most at the east wall at one time within 96 px of the spot
    /// 100 px north of its middle - where `town_with` posts its soldiers -
    /// and of the spot as far south of it.
    by_post: u32,
    by_mirror: u32,
}

/// `dead` skeletons and `giants` giants risen in the east, followed till
/// `ticks` after the first is at the wall (or 9,000 in all). With `breach`
/// the section 160 px north of the east side's middle is knocked down as
/// the first comes to the wall. `half`: the wall's length either way of
/// the east side's middle.
fn storm(game: &mut Game, dead: u32, giants: u32, ticks: u64, breach: bool, half: f32) -> Storm {
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (dead, giants);
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    // How far outside the ring's outer face a point is; under 0 on or inside it.
    let out = |x: f32, y: f32| {
        let (dx, dy) = ((x - C).abs() - (R + 8.0), (y - C).abs() - (R + 8.0));
        if dx <= 0.0 && dy <= 0.0 { dx.max(dy) } else { dx.max(0.0).hypot(dy.max(0.0)) }
    };
    let gap = (C + R, C - 160.0);
    let mut s = Storm::default();
    let (mut came, mut giant_came): (HashMap<u32, u64>, HashMap<u32, u64>) = Default::default();
    let mut giant_at: HashMap<u32, f32> = Default::default();
    let (mut over, mut through, mut past, mut west): (HashSet<u32>, HashSet<u32>, HashSet<u32>, HashSet<u32>) = Default::default();
    let (mut first, mut fallen) = (None, false);
    for tick in 0..9_000u64 {
        game.tick();
        let mut bins = [false; 40];
        let (mut at, mut by_gate) = (0u32, 0u32);
        let (mut post, mut mirror) = (0u32, 0u32);
        for d in &game.skeletons {
            if (d.x - (C + R)).abs() <= 8.0 && (d.y - C).abs() <= half + 8.0 {
                if fallen && (d.y - gap.1).abs() < 20.0 {
                    through.insert(d.id);
                } else {
                    over.insert(d.id);
                }
            }
            if d.x < C + R - 8.0 && !over.contains(&d.id) && !through.contains(&d.id) && west.insert(d.id) && (d.y - C).abs() > half + 8.0 {
                past.insert(d.id);
            }
            // (At the east side: within 12 px of its outer face, or on it.)
            if d.x - C < R - 8.0 || out(d.x, d.y) > 12.0 || (d.y - C).abs() > R + 8.0 {
                continue;
            }
            if d.giant() { &mut giant_came } else { &mut came }.entry(d.id).or_insert(tick);
            if d.giant() {
                giant_at.entry(d.id).or_insert(d.y);
            }
            first.get_or_insert(tick);
            at += 1;
            (post, mirror) = (post + ((d.y - (C - 100.0)).abs() < 96.0) as u32, mirror + ((d.y - (C + 100.0)).abs() < 96.0) as u32);
            bins[(((d.y - C + R) / 16.0) as usize).min(39)] = true;
            by_gate += ((d.y - C).abs() < 48.0) as u32;
        }
        s.face = s.face.max(bins.iter().filter(|&&b| b).count());
        (s.by_post, s.by_mirror) = (s.by_post.max(post), s.by_mirror.max(mirror));
        if at >= 40 {
            s.by_gate = s.by_gate.max(by_gate as f32 / at as f32);
        }
        if breach && !fallen && first.is_some() {
            let b = game.building_at(gap.0, gap.1).expect("a section there");
            for _ in 0..8 {
                game.batter(b, GIANT_BLOW);
            }
            fallen = true;
        }
        if first.is_some_and(|f| tick >= f + ticks) {
            break;
        }
    }
    s.came = came.into_values().collect();
    s.came.sort_unstable();
    s.giants = giant_came.into_values().collect();
    s.giants_at = giant_at.into_values().collect();
    (s.over, s.through, s.past) = (over.difference(&through).count(), through.len(), past.len());
    s
}

/// How long after the first the `share` of `all` had come to the wall.
fn after(s: &Storm, all: u32, share: f32) -> u64 {
    s.came.get(((all as f32 * share) as usize).saturating_sub(1)).map_or(u64::MAX, |t| t - s.came[0])
}

/// A stone wall is climbed at its foot (the owner, 2026-11-29: "20s before
/// the first blow, on the wall they will move normal speed again"): each
/// of the dead stands WALL_CLIMB_TICKS before the wall - none is on it
/// sooner, so out of reach of the blades up there as the soldiers are of
/// its own - and is then
/// over it at its walking pace, 16 px in under 80 ticks (some 760 at a
/// crawl, till then). (Five in six up no later than 40 ticks after the
/// climb's time - nine in ten, 57 of the 60, while every rank came to the
/// wall at the same tick: since the skeletons go in rank behind rank, later
/// that day, those coming up behind shove a few of the ones counting at
/// the foot along the wall, and seven of the 60 take 40 to 200 ticks
/// longer.)
#[test]
fn a_stone_wall_is_climbed_at_its_foot_and_walked_over() {
    let mut game = town(Works::Ring);
    let mut mix = [0u32; 7];
    mix[0] = 60;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    let (mut foot, mut up, mut inside): (HashMap<u32, u64>, HashMap<u32, u64>, HashMap<u32, u64>) = Default::default();
    for tick in 0..9_000u64 {
        game.tick();
        for d in &game.skeletons {
            // (How far from the middle, the further way: the wall is R - 8 to R + 8 of it.)
            let out = (d.x - C).abs().max((d.y - C).abs());
            let (on, within) = (out >= R - 8.0 && out < R + 8.0, out < R - 8.0);
            if d.climb > 0 && !on && !within {
                foot.entry(d.id).or_insert(tick);
            }
            if on {
                up.entry(d.id).or_insert(tick);
            }
            if within {
                inside.entry(d.id).or_insert(tick);
            }
        }
        if inside.len() == 60 {
            break;
        }
    }
    assert_eq!(inside.len(), 60, "all of them over the wall");
    let climbs: Vec<u64> = up.iter().map(|(id, t)| t - foot[id]).collect();
    let overs: Vec<u64> = inside.iter().map(|(id, t)| t - up[id]).collect();
    let most = |v: &[u64], top: u64| v.iter().filter(|&&t| t <= top).count();
    assert!(climbs.iter().all(|&t| t + 1 >= WALL_CLIMB_TICKS as u64), "none up sooner than the climb takes: {climbs:?}");
    assert!(most(&climbs, WALL_CLIMB_TICKS as u64 + 40) >= 50, "and five in six no later than 40 ticks after: {climbs:?}");
    assert!(most(&overs, 80) >= 54, "over the wall at a walk: {overs:?}");
}

/// A wave meets a sealed wall along its whole face, and all at once: four
/// fifths of the face's stretches with one of the dead at them (a sixth
/// before), nine in ten of the wave at the wall within 250 ticks of the
/// first (483 before) - and every one of them over it, each where it came.
#[test]
fn a_wave_meets_a_sealed_wall_along_its_whole_face_at_once() {
    let mut game = town(Works::Ring);
    let s = storm(&mut game, 300, 0, 1_500, false, R);
    assert!(s.face >= 32, "of the east face's 40 stretches, {} with one of the dead at them", s.face);
    assert!(after(&s, 300, 0.9) <= 250, "nine in ten at the wall {} ticks after the first (half {})", after(&s, 300, 0.9), after(&s, 300, 0.5));
    assert!(s.over >= 290, "over the wall where they came to it: {}", s.over);
    assert!(game.skeletons.iter().filter(|d| (d.x - C).abs() < R - 16.0 && (d.y - C).abs() < R - 16.0).count() >= 290, "and in the town 1,500 ticks on");
}

/// A gatehouse is one more stretch of the wall (the owner, 2026-11-29):
/// the wave takes the whole face, no more than a quarter of those at the
/// wall before the gatehouse (a third to nearly half before, the rest in a
/// file along the wall to it).
#[test]
fn a_gatehouse_is_one_more_stretch_of_the_wall() {
    let mut game = town(Works::Gated);
    let s = storm(&mut game, 600, 0, 400, false, R);
    assert!(s.face >= 32, "of the east face's 40 stretches, {} with one of the dead at them", s.face);
    assert!(s.by_gate <= 0.25, "{:.0}% of those at the wall before the gatehouse", s.by_gate * 100.0);
    assert!(after(&s, 600, 0.9) <= 300, "nine in ten at the wall {} ticks after the first", after(&s, 600, 0.9));
}

/// A wall before a part of the town is stormed by those it lies before,
/// and passed by the rest, who have a straight way to the town (the owner,
/// 2026-11-29: "part of the horde yes, but not all"): of a wave some 630 px
/// broad against 320 px of wall, a good share each way - none walks round
/// the wall's end to get in behind it, none along it to climb it.
#[test]
fn a_wall_before_part_of_the_town_is_stormed_by_those_it_faces() {
    let mut game = town(Works::Stretch);
    let s = storm(&mut game, 300, 0, 1_500, false, R / 2.0);
    assert!(s.over >= 75 && s.past >= 75, "{} over the wall, {} past it", s.over, s.past);
    assert!(s.over + s.past >= 290, "and hardly one neither: {} over, {} past, of 300", s.over, s.past);
}

/// A section knocked out as the wave comes to the wall is a hole in the
/// dam: those near it go through, the rest still over the wall where they
/// stand.
#[test]
fn a_breach_draws_those_near_it_and_the_rest_keep_to_the_wall() {
    let mut game = town(Works::Ring);
    let s = storm(&mut game, 300, 0, 1_500, true, R);
    assert!(s.through >= 25, "through the gap: {}", s.through);
    assert!(s.over >= 150, "over the wall all the same: {}", s.over);
    assert!(s.face >= 32, "and the face still taken: {} of 40 stretches", s.face);
}

/// Giants come up behind the wave, each to its own stretch of the wall
/// (till 2026-11-29 the skeletons of a raid shut out by a wall crowded
/// before the nearest giant): the face is taken as without them, and the
/// four giants come to it far apart - after half the skeletons (the owner,
/// later that day: "high end units should not go first ... make the base
/// skeleton hit the meat grinder first"; till then no later than 300 ticks
/// after them, set off first so as to come up together), and no more than
/// 1,500 ticks behind them.
#[test]
fn giants_come_up_with_the_wave_each_to_its_own_stretch() {
    let mut game = town(Works::Ring);
    let s = storm(&mut game, 300, 4, 1_800, false, R);
    assert!(s.face >= 32, "of the east face's 40 stretches, {} with one of the dead at them", s.face);
    assert_eq!(s.giants.len(), 4, "every giant at the wall");
    let half = s.came[149];
    assert!(s.giants.iter().all(|&g| g > half && g <= half + 1_500), "the giants at the wall behind the wave: {:?}, half the skeletons by {half}", s.giants);
    let mut ys = s.giants_at.clone();
    ys.sort_by(f32::total_cmp);
    assert!(ys.windows(2).all(|w| w[1] - w[0] > 80.0), "each its own stretch: at y {ys:?}");
}

/// The dead wade a moat and storm the wall beyond it (the owner,
/// 2026-11-29: "make sure that moat works, that they can traverse them"):
/// with a moat dug along every side of the sealed wall, a wave of 300 and
/// four giants comes to the wall all the same - through the water, many of
/// them in it at once - and the skeletons go over the wall beyond it: into
/// the ring, over the east face or, the moat 15 px across (since
/// 2026-11-30), as many as a third over the north and south faces near
/// their east corners.
#[test]
fn a_moat_is_waded_and_the_wall_beyond_it_stormed() {
    let mut game = town(Works::Ring);
    let walls: Vec<u16> = game.lines.iter().enumerate().filter(|(_, l)| l.as_ref().is_some_and(|l| l.kind == Kind::StoneWall)).map(|(i, _)| i as u16).collect();
    assert_eq!(walls.len(), 4, "the ring's four walls");
    for wall in walls {
        game.apply(Command::Along(Kind::Moat, wall)).unwrap();
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    let moat = |game: &Game, x: f32, y: f32| game.world.cover[game.world.idx(x as usize, y as usize)] == M_MOAT;
    // (East of the east wall, all along it: 2 px out from its face, MOAT_DEPTH across.)
    let dug = (0..(2.0 * R) as usize).filter(|&k| moat(&game, C + R + 8.0 + MOAT_GAP + MOAT_DEPTH / 2.0, C - R + k as f32)).count();
    assert!(dug > 600, "the moat dug along the east wall: {dug} px of its 640");
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (300, 4);
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    let (mut waded, mut over): (HashSet<u32>, HashSet<u32>) = Default::default();
    let (mut most, mut giants) = (0, HashSet::new());
    for _ in 0..9_000 {
        game.tick();
        let mut in_it = 0;
        for d in &game.skeletons {
            if moat(&game, d.x, d.y) {
                in_it += 1;
                waded.insert(d.id);
                if d.giant() {
                    giants.insert(d.id);
                }
            }
            if !d.giant() && (d.x - C).abs() < R - 10.0 && (d.y - C).abs() < R - 10.0 {
                over.insert(d.id);
            }
        }
        most = most.max(in_it);
        // (The giants come behind the skeletons: till they are in it too.)
        if over.len() >= 290 && giants.len() == 4 {
            break;
        }
    }
    // (260: since 2026-11-30 the giants walk at a skeleton's pace, come to
    // the wall with the wave and break it at the ring's corners, where some
    // twenty skeletons go in without wading - 295 waded before, 270 since.)
    assert!(waded.len() >= 260 && most >= 30, "the wave through the moat: {} of 304 waded it, {most} in it at once at the most", waded.len());
    assert_eq!(giants.len(), 4, "the giants through it too");
    assert!(over.len() >= 290, "and the skeletons over the wall beyond it, into the ring: {} of 300", over.len());
}

/// The dead are drawn a little toward where the soldiers stand thickest
/// (the owner, 2026-11-29: "aim for large concentrations of military might"
/// - but "just a slight pull"): with forty swordsmen up on one stretch of
/// the wall, more of the wave comes to that stretch than to the one as far
/// the other side of the middle - a tenth more at the least, not half as
/// many again - and the whole face is taken all the same.
#[test]
fn the_dead_are_drawn_a_little_toward_the_soldiers() {
    let mut game = town_with(Works::Ring, 40);
    assert!(game.soldiers.iter().filter(|m| m.up.is_some()).count() >= 15, "the swordsmen up on the wall");
    let s = storm(&mut game, 300, 0, 300, false, R);
    assert!(s.face >= 32, "of the east face's 40 stretches, {} with one of the dead at them", s.face);
    let (post, mirror) = (s.by_post as f32, s.by_mirror as f32);
    assert!(post >= mirror * 1.1 && post <= mirror * 1.5, "before the soldiers {post}, before the stretch opposite {mirror}");
}

/// A soldier in sight goes before a villager (the owner, 2026-11-29: they
/// go for villagers and buildings "if no real threat to them are close";
/// till then the nearest of either): one of the dead with a villager a
/// dozen pixels off and swordsmen thirty and more away goes for a soldier.
#[test]
fn a_soldier_in_sight_goes_before_a_villager() {
    let mut game = Game::with_world(World::blank(1024), 3);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.5, y: 700.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 600.5, y: 700.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.apply(Command::Hire(g, 10, Arm::Sword)).unwrap();
    let company = game.companies.last().unwrap().id;
    game.apply(Command::Move(company, (512.0, 300.0))).unwrap();
    // (Till they stand there.)
    let there = |g: &Game| g.soldiers.len() == 10 && g.soldiers.iter().all(|m| (m.x - 512.0).hypot(m.y - 300.0) < 40.0);
    for _ in 0..6_000 {
        if there(&game) {
            break;
        }
        game.tick();
    }
    assert!(there(&game), "the swordsmen at their place");
    let nearest = game.soldiers.iter().map(|m| (m.x, m.y)).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
    // One of the dead 30 px north of the foremost of them - one that takes
    // many blows - and a villager set down 12 px from it, on its other side.
    let at = (nearest.0, nearest.1 - 30.0);
    let mut dead = Skeleton::new(7, at.0, at.1, DeadKind::Skeleton);
    dead.hp = 200;
    game.skeletons.push(dead);
    let villager = game.npcs.iter().position(|n| n.visible()).expect("a villager out of doors");
    for _ in 0..12 {
        (game.npcs[villager].x, game.npcs[villager].y, game.npcs[villager].state) = (at.0, at.1 - 12.0, State::Loiter);
        game.tick();
    }
    let d = game.skeletons.iter().find(|d| d.id == 7).expect("still there");
    assert!(matches!(d.prey, Prey::Soldier(_)), "it goes for {:?}", d.prey);
}

/// A tower before the town is passed by (the owner, 2026-11-30: "make sure
/// that skeletons dont attack tower"): with a tower 260 px east of the hall
/// and 120 px aside of the straight way in, a raid of skeletons from the
/// east comes to the hall and leaves the tower whole. (2026-11-29 till then
/// a tower was as good a prize as a house, and set upon first.)
#[test]
fn a_tower_before_the_town_is_passed_by() {
    let mut game = Game::with_world(World::blank(SIZE), 5);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: C + 0.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    let tower = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tower, x: C + 260.5, y: C - 120.5, dx: 1.0, dy: 0.0 }).unwrap();
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    let mut mix = [0u32; 7];
    mix[0] = 40;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    let (mut alight, mut at_hall) = (None, None);
    for tick in 0..9_000u64 {
        game.tick();
        if alight.is_none() && game.buildings[tower as usize].as_ref().is_none_or(|b| b.burning > 0 || b.progress < b.kind().build_work()) {
            alight = Some(tick);
        }
        if at_hall.is_none() && game.skeletons.iter().any(|d| (d.x - C).hypot(d.y - C) < 100.0) {
            at_hall = Some(tick);
        }
        if alight.is_some() && at_hall.is_some() {
            break;
        }
    }
    assert!(at_hall.is_some() && alight.is_none(), "the tower set upon at {alight:?}, the first by the hall at {at_hall:?}");
}

/// Three companies of bowmen side by side 30 px behind the east wall, the
/// middle one just inside its gatehouse, and a wave of 300 at the whole
/// face - at 12 and more of its sixteen 40 px stretches at once - (the
/// owner, 2026-11-30: "If bowmen garison is on gueard behind our
/// wall, they will not path threw the gate ... if the enemy is pathing into
/// there range then just hold where they stand ... make sure they dont
/// clump up in on spot, make the enemy attack all the wall and they should
/// stand still and start shooting from there positions"): on guard and
/// again on hold, not one of them goes past the middle of the wall - out
/// by the gatehouse, or to a night watch's post beyond it - each company
/// stands where it was put while the dead are all outside, none drawn to
/// another (none within COMPANY_ROOM of another even after, inside, about
/// those who came over), and every one of them shoots.
#[test]
fn bowmen_behind_the_wall_stand_and_shoot() {
    use ashenfort::sim::war::Order;
    for order in [Order::Guard, Order::Hold] {
        let mut game = town(Works::Gated);
        game.debug.instant_garrison = true;
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: C + 150.0, y: C + 120.5, dx: 0.0, dy: -1.0 }).unwrap();
        let posts = [(C + R - 30.0, C - 120.0), (C + R - 30.0, C), (C + R - 30.0, C + 120.0)];
        let mut ids = Vec::new();
        for &p in &posts {
            game.apply(Command::Hire(g, 20, Arm::Bow)).unwrap();
            let c = game.companies.last().unwrap().id;
            game.apply(Command::Order(c, order)).unwrap();
            game.apply(Command::Move(c, p)).unwrap();
            ids.push(c);
        }
        let at_posts = |game: &Game| ids.iter().zip(&posts).all(|(&c, p)| game.company(c).is_some_and(|c| (c.anchor.0 - p.0).hypot(c.anchor.1 - p.1) < 2.0));
        for _ in 0..4_000 {
            if at_posts(&game) {
                break;
            }
            game.tick();
        }
        assert!(at_posts(&game), "{order:?}: the three at their posts");
        let arrows = |game: &Game, c: u32| game.soldiers.iter().filter(|s| s.company == c).map(|s| s.arrows as u32).sum::<u32>();
        let before: Vec<u32> = ids.iter().map(|&c| arrows(&game, c)).collect();
        let mut mix = [0u32; 7];
        mix[0] = 300;
        game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
        // (Past the middle of the wall; the dead all still outside it, and
        // how close any two companies came then and at all.)
        let (mut out, mut moved, mut apart, mut nearest, mut outside, mut face) = (0, 0.0f32, f32::MAX, f32::MAX, 0, 0);
        for _ in 0..6_000 {
            game.tick();
            out += game.soldiers.iter().filter(|s| ids.contains(&s.company) && s.x > C + R).count();
            let all_outside = !game.skeletons.is_empty() && game.skeletons.iter().all(|d| d.x > C + R - 8.0);
            // (The east face's sixteen 40 px stretches with one of the dead at it.)
            let at: HashSet<i32> = game.skeletons.iter().filter(|d| (d.x - (C + R)).abs() < 20.0 && (d.y - C).abs() < R).map(|d| ((d.y - C + R) / 40.0) as i32).collect();
            face = face.max(at.len());
            outside += all_outside as u32;
            let anchors: Vec<(f32, f32)> = ids.iter().filter_map(|&c| game.company(c).map(|c| c.anchor)).collect();
            for (k, a) in anchors.iter().enumerate() {
                if all_outside {
                    moved = moved.max((a.0 - posts[k].0).hypot(a.1 - posts[k].1));
                }
                for b in &anchors[k + 1..] {
                    let d = (a.0 - b.0).hypot(a.1 - b.1);
                    nearest = nearest.min(d);
                    if all_outside {
                        apart = apart.min(d);
                    }
                }
            }
        }
        let spent: Vec<u32> = ids.iter().zip(&before).map(|(&c, &b)| b.saturating_sub(arrows(&game, c))).collect();
        eprintln!("{order:?}: the dead at {face} of the face's 16 stretches at once; out {out}, moved {moved:.1} px at most and {apart:.0} px apart while the dead were all outside ({outside} ticks), {nearest:.0} px at the nearest, arrows spent {spent:?}");
        assert!(face >= 12, "{order:?}: the dead at the whole face: {face} of its 16 stretches");
        assert_eq!(out, 0, "{order:?}: none of them past the middle of the wall");
        assert!(outside > 1_000 && moved < 10.0, "{order:?}: each where it was put while the dead were outside ({outside} ticks): {moved:.1} px off at most");
        assert!(apart > 100.0 && nearest >= COMPANY_ROOM - 1.0, "{order:?}: not drawn together: {apart:.0} px apart, {nearest:.0} at the nearest");
        assert!(spent.iter().all(|&n| n > 0), "{order:?}: every company shoots: {spent:?}");
    }
}

/// Stakes before a wall (the owner, 2026-12-04): the dead see none of them
/// and come on as without, and each that goes through takes a
/// wound and wears them; none stands at them, tearing.
#[test]
fn the_dead_walk_into_stakes_and_are_wounded() {
    let mut game = town(Works::Ring);
    let walls: Vec<u16> = (0..game.lines.len() as u16).collect();
    for wall in walls {
        game.apply(Command::Along(Kind::Stakes, wall)).unwrap();
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    let whole = Kind::Stakes.build_work();
    let mut mix = [0u32; 7];
    mix[0] = 100;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    let mut over: HashSet<u32> = HashSet::new();
    let mut hurt: HashMap<u32, u8> = HashMap::new();
    for _ in 0..9_000 {
        game.tick();
        for d in &game.skeletons {
            hurt.insert(d.id, SKELETON_HP - d.hp);
            if (d.x - C).abs() < R - 10.0 && (d.y - C).abs() < R - 10.0 {
                over.insert(d.id);
            }
        }
        if over.len() >= 95 {
            break;
        }
    }
    let wounds: u32 = hurt.values().map(|&h| h as u32).sum();
    assert!(over.len() >= 95, "through the stakes and over the wall: {} of 100", over.len());
    assert!((90..=115).contains(&wounds), "a wound each: {wounds}");
    let worn = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Stakes && b.progress < whole).count();
    assert!(worn >= 5, "worn where they came (7 stretches of the wall, as without stakes): {worn}");
}

/// A powder mine (the owner, 2026-12-04) goes off under three of the dead,
/// not under two; it fells them, harms nothing of the town's, and is marked
/// to be dug in anew.
#[test]
fn a_powder_mine_goes_off_under_three_of_the_dead() {
    let mut game = town(Works::Ring);
    let (x, y) = (C + R + 100.5, C + 0.5);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::PowderMine, x, y, dx: 0.0, dy: 1.0 }).unwrap();
    let stands = |game: &Game| game.buildings.iter().flatten().any(|b| b.kind() == Kind::PowderMine);
    let dead = |id: u32| Skeleton { id, x: x + id as f32, y, hp: SKELETON_HP, wait: 9_999, prey: Prey::None, reached: false, aim: u16::MAX, lured: None, look: (x, y), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, low: 0, hurt: 0 };
    game.skeletons.extend([dead(1), dead(2)]);
    game.tick();
    game.tick();
    assert!(stands(&game), "two do not set it off");
    game.skeletons.push(dead(3));
    for _ in 0..=MINE_LOOK {
        game.tick();
    }
    assert!(!stands(&game), "three do");
    assert!(game.skeletons.iter().all(|d| d.hp == 0), "and are felled: {:?}", game.skeletons.iter().map(|d| d.hp).collect::<Vec<_>>());
    // Marked out anew once the dead have gone, the town its own again.
    game.skeletons.clear();
    game.autonomy = true;
    for _ in 0..DAY_TICKS {
        game.tick();
        game.skeletons.clear();
        if stands(&game) {
            break;
        }
    }
    assert!(stands(&game), "marked out anew once they have gone");
}

/// A powder mine going off sets off those within its blast, one after
/// another, with none of the dead by them; not one further off.
#[test]
fn a_powder_mine_sets_off_those_within_its_blast() {
    let mut game = town(Works::Ring);
    let (x, y) = (C + R + 100.5, C + 0.5);
    // (Two in a line each way: no mine has a door another could block.)
    for (dx, dy) in [(0.0, 0.0), (8.0, 0.0), (16.0, 0.0), (0.0, 8.0), (0.0, 16.0), (16.0, 16.0)] {
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::PowderMine, x: x + dx, y: y + dy, dx: 0.0, dy: 1.0 }).unwrap();
    }
    for id in 1..=3 {
        game.skeletons.push(Skeleton { id, x: x - 6.0, y: y - id as f32, hp: SKELETON_HP, wait: 9_999, prey: Prey::None, reached: false, aim: u16::MAX, lured: None, look: (x, y), striking: false, kind: DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, low: 0, hurt: 0 });
    }
    for _ in 0..4 * MINE_LOOK {
        game.tick();
    }
    let left: Vec<_> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::PowderMine).map(|b| (b.pose.x - x, b.pose.y - y)).collect();
    assert_eq!(left, [(16.0, 16.0)], "only the one out of reach is left");
}

/// Stakes worn through are raised again by the town's people, who come to
/// them through the gatehouse; the stakes left standing let them by.
#[test]
fn worn_stakes_are_raised_again() {
    let mut game = town(Works::Gated);
    for wall in 0..game.lines.len() as u16 {
        let _ = game.apply(Command::Along(Kind::Stakes, wall));
    }
    let hall = game.hall.unwrap();
    game.put(hall, Cargo::Wood, 200);
    game.spawn_group(C, C + 60.0, 12);
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    // Forty of the dead, one after another, step onto one spot of the stakes.
    let (x, y) = (C + R + 8.0 + STAKES_GAP + MOAT_DEPTH / 2.0, C + 100.0);
    let worn = |game: &Game| game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Stakes && b.broken && !b.built).count();
    for k in 0..40 {
        game.skeletons.clear();
        game.skeletons.push(Skeleton { id: 900 + k, x, y, hp: SKELETON_HP, wait: 9_999, prey: Prey::None, reached: false, aim: u16::MAX, lured: None, look: (x, y), striking: false, kind: DeadKind::Skeleton, step: (MOAT_DEPTH, 0.0), climb: 0, low: 0, hurt: 0 });
        game.tick();
    }
    game.skeletons.clear();
    assert_eq!(worn(&game), 1, "the section they went through, and no other");
    let raised = (0..DAY_TICKS).any(|_| {
        game.tick();
        worn(&game) == 0
    });
    assert!(raised, "raised again within the day");
}
