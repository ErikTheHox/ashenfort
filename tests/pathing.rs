//! Soldiers and the dead over hard ground (the owner, 2026-11-26: "simulate
//! the pathing for soldiers and enemies over mountains, water, small rivers,
//! and check that it behaves as expected, does not get stuck, or the army
//! split"). Each scene is a map painted by hand - a ridge with a pass, a
//! lake, a stream to wade, a river with a bridge - with a town on its west
//! side; a company is marched over it to the east and back, and a raid of
//! the dead comes over it from the east to the town. What is checked:
//! everyone gets there, nobody stands still short of their place, a
//! company keeps together and goes by one way, and nobody stands on ground
//! nobody crosses (a mountain, deep water, a river too wide to wade).
use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose};
use final_defense::sim::dead::{DeadKind, Skeleton};
use final_defense::sim::npc::Cargo;
use final_defense::sim::war::{Arm, Duty};
use final_defense::sim::{Command, Game};
use final_defense::world::*;

fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x, y, dx, dy }
}

const SIZE: usize = 1024;

/// The ground painted on a blank map.
#[derive(Clone, Copy, Debug)]
enum Scene {
    /// A mountain ridge from top to bottom, x 470-540, a pass 50 px wide
    /// through it at y 760-810.
    Ridge,
    /// A deep lake in the middle, 320 px across and 560 high.
    Lake,
    /// A stream from top to bottom, 4 px of water: waded.
    Stream,
    /// A stream's thin top (ditch) from top to bottom, 6 px: waded.
    Ditch,
    /// A river from top to bottom, 24 px of water, bridged at y 250.
    River,
    /// The river with no bridge: no way over.
    Wide,
    /// The ridge, a stream through its pass and on down the map, and a
    /// lake beyond the pass.
    All,
}

fn paint(scene: Scene, world: &mut World) {
    let n = world.size;
    let mut set = |x: usize, y: usize, g: u8| world.ground[y * n + x] = g;
    let ridge = |set: &mut dyn FnMut(usize, usize, u8)| {
        for y in 0..n {
            if (760..810).contains(&y) {
                continue;
            }
            for x in 470..540 {
                set(x, y, G_MOUNTAIN);
            }
        }
    };
    let lake = |set: &mut dyn FnMut(usize, usize, u8), (cx, cy): (f32, f32), (rx, ry): (f32, f32)| {
        for y in 0..n {
            for x in 0..n {
                let (u, v) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                let d = u * u + v * v;
                if d < 1.0 {
                    set(x, y, if d < 0.7 { G_DEEP } else { G_WATER });
                }
            }
        }
    };
    match scene {
        Scene::Ridge => ridge(&mut set),
        Scene::Lake => lake(&mut set, (512.0, 512.0), (160.0, 280.0)),
        Scene::Stream => {
            for y in 0..n {
                for x in 510..514 {
                    set(x, y, G_WATER);
                }
            }
        }
        Scene::Ditch => {
            for y in 0..n {
                for x in 510..516 {
                    set(x, y, G_DITCH);
                }
            }
        }
        Scene::River | Scene::Wide => {
            for y in 0..n {
                for x in 500..524 {
                    set(x, y, G_WATER);
                }
            }
        }
        Scene::All => {
            ridge(&mut set);
            // A stream down the pass and on south, wandering a little.
            for y in 700..n {
                let x0 = 505 + ((y as f32 / 40.0).sin() * 8.0) as usize;
                for x in x0..x0 + 4 {
                    set(x, y, G_WATER);
                }
            }
            lake(&mut set, (700.0, 760.0), (70.0, 90.0));
        }
    }
}

/// The map of a scene, its town hall at (150, 512), the reach of the
/// dead's way to the town worked out.
fn scene_game(scene: Scene, seed: u64) -> Game {
    let mut world = World::blank(SIZE);
    paint(scene, &mut world);
    let mut game = Game::with_world(world, seed);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 150.5, 512.5, 1.0, 0.0)).unwrap();
    if matches!(scene, Scene::River) {
        game.place_built(pose(Kind::Bridge, 512.0, 250.5, 1.0, 0.0)).unwrap();
    }
    game
}

/// Each step begun in the morning: no camp in the way.
fn morning(game: &mut Game) {
    game.clock.tick = (game.clock.tick / DAY_TICKS as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 * 3 / 10;
}

/// A company of `swords` swordsmen and one of `bows` bowmen raised at a
/// garrison by the hall and formed up at (260, 512): their ids.
fn army(game: &mut Game, swords: u8, bows: u8) -> Vec<u32> {
    let g = game.place_built(pose(Kind::Garrison, 200.5, 650.5, 0.0, -1.0)).unwrap();
    // (Settlers come with children: plenty, so the companies fill.)
    game.add_settlers(swords as u32 + bows as u32 + 40);
    game.set_stock(Cargo::Food, 5_000);
    // (A garrison holds GARRISON_KIT of each; more swords in an armory by
    // it - the bowmen take swords too.)
    for c in [Cargo::Swords, Cargo::Shields, Cargo::Bows, Cargo::Arrows] {
        game.put(g, c, GARRISON_KIT);
    }
    let armory = game.place_built(pose(Kind::Armory, 120.5, 650.5, 0.0, -1.0)).unwrap();
    for c in [Cargo::Swords, Cargo::Shields] {
        assert_eq!(game.put(armory, c, GARRISON_KIT), GARRISON_KIT, "room in the armory");
    }
    game.apply(Command::Rally(g, Some((260.0, 512.0)))).unwrap();
    let mut ids = Vec::new();
    for (arm, n) in [(Arm::Sword, swords), (Arm::Bow, bows)] {
        if n > 0 {
            game.apply(Command::Hire(g, n, arm)).unwrap();
            ids.push(game.companies.last().unwrap().id);
        }
    }
    // Raised, kitted and every one in their place.
    let full = |game: &Game| {
        ids.iter().all(|&id| {
            game.company(id).is_some_and(|c| c.members.len() == c.size as usize)
                && game.soldiers.iter().filter(|s| s.company == id).all(|s| s.duty == Duty::Line)
                && out_of_place(game, id).is_empty()
        })
    };
    for _ in 0..2 * DAY_TICKS {
        if full(game) {
            break;
        }
        game.tick();
    }
    for &id in &ids {
        let c = game.company(id).unwrap();
        assert_eq!(c.members.len(), c.size as usize, "company {id} raised");
    }
    assert!(full(game), "every one in their place");
    ids
}

/// What was seen of a company on its march.
#[derive(Debug, Default)]
struct March {
    /// Ticks till every soldier stood in their place (None: never).
    arrived: Option<u32>,
    /// The furthest any soldier was from the company's middle.
    spread: f32,
    /// Soldiers who stood still, out of their place, for 600 ticks: (id, x, y, tick).
    stuck: Vec<(u32, i32, i32, u32)>,
    /// Soldiers seen on a mountain, deep water or water too wide to wade.
    on_shut: Vec<(u32, i32, i32, u8)>,
    /// Soldiers out of their place at the end: (id, x, y, place).
    off: Vec<(u32, i32, i32, (i32, i32))>,
    /// Crossing x = 512 (the middle), the y each soldier crossed at.
    crossed: Vec<f32>,
}

/// The soldiers of company `id` in its line but out of their places (at
/// work on its camp at dusk is no fault).
fn out_of_place(game: &Game, id: u32) -> Vec<(u32, f32, f32, (f32, f32))> {
    let k = game.companies.iter().position(|c| c.id == id).unwrap();
    game.soldiers
        .iter()
        .filter(|s| s.company == id && s.duty == Duty::Line && s.work.is_none())
        .filter_map(|s| {
            let at = game.place_in(k, game.companies[k].members.iter().position(|&m| m == s.id)?);
            ((s.x - at.0).hypot(s.y - at.1) > 3.0).then_some((s.id, s.x, s.y, at))
        })
        .collect()
}

/// Ground nobody stands on: a mountain, deep water, the sea, or water
/// wider than a stream (no wading there: not in a stream's cell or beside
/// one, as `Game::wades`) - more than its outermost pixel.
/// (The walking grid is in cells of 4 px, and a cell with a few such
/// pixels in it is open: one going by treads the edge, as
/// `one_strayed_onto_a_mountain_walks_off_it` allows. Further in is a fault.)
fn shut_ground(game: &Game, x: f32, y: f32) -> Option<u8> {
    let w = &game.world;
    let (px, py) = (x as i32, y as i32);
    let g = w.ground[w.idx(px as usize, py as usize)];
    let c = CELL as i32;
    let by_stream = (-1..=1).any(|dy| (-1..=1).any(|dx| game.nav.stream_at(px / c + dx, py / c + dy)));
    let wide_water = g == G_WATER && !by_stream && game.nav.cost_at(px / c, py / c) == 0;
    let edge = (-1..=1).any(|dy| (-1..=1).any(|dx| w.inside(px + dx, py + dy) && passable(w.ground[w.idx((px + dx) as usize, (py + dy) as usize)])));
    ((matches!(g, G_MOUNTAIN | G_DEEP | G_SEA) || wide_water) && !edge).then_some(g)
}

/// Company `id` ordered to `to`, followed for `ticks`.
fn march(game: &mut Game, id: u32, to: (f32, f32), ticks: u32) -> March {
    morning(game);
    game.apply(Command::Move(id, to)).unwrap();
    let mut m = March::default();
    let mut last: std::collections::HashMap<u32, ((f32, f32), u32)> = Default::default();
    let mut side: std::collections::HashMap<u32, f32> = Default::default();
    let mut seen_shut = std::collections::HashSet::new();
    for t in 0..ticks {
        let before: Vec<(u32, f32, f32)> = game.soldiers.iter().filter(|s| s.company == id).map(|s| (s.id, s.x, s.y)).collect();
        game.tick();
        let Some(c) = game.company(id) else { break };
        let anchor = c.anchor;
        let off = out_of_place(game, id);
        if m.arrived.is_none() && off.is_empty() && (anchor.0 - to.0).hypot(anchor.1 - to.1) < 8.0 {
            m.arrived = Some(t);
        }
        for s in game.soldiers.iter().filter(|s| s.company == id) {
            m.spread = m.spread.max((s.x - anchor.0).hypot(s.y - anchor.1));
            if let Some(g) = shut_ground(game, s.x, s.y) {
                if seen_shut.insert(s.id) {
                    m.on_shut.push((s.id, s.x as i32, s.y as i32, g));
                }
            }
            if let Some(&(_, bx, by)) = before.iter().find(|b| b.0 == s.id) {
                if (bx < 512.0) != (s.x < 512.0) {
                    side.entry(s.id).or_insert((by + s.y) / 2.0);
                }
            }
            let out = off.iter().any(|o| o.0 == s.id);
            let e = last.entry(s.id).or_insert(((s.x, s.y), t));
            if !out || (s.x - e.0 .0).hypot(s.y - e.0 .1) > 1.0 {
                *e = ((s.x, s.y), t);
            } else if t - e.1 == 600 {
                m.stuck.push((s.id, s.x as i32, s.y as i32, t));
            }
        }
    }
    m.crossed = side.into_values().collect();
    m.off = out_of_place(game, id).into_iter().map(|(i, x, y, at)| (i, x as i32, y as i32, (at.0 as i32, at.1 as i32))).collect();
    m
}

/// What was seen of a raid on its way in.
#[derive(Debug, Default)]
struct Raid {
    /// The dead who stood still for STILL ticks out of the town (over 200
    /// px from the hall): (id, x, y).
    stuck: Vec<(u32, i32, i32)>,
    /// The dead seen on ground nobody crosses.
    on_shut: Vec<(u32, i32, i32, u8)>,
    /// How far from the hall each one was at the end.
    away: Vec<i32>,
    /// Ticks till the first came within 150 px of the hall.
    first_in: Option<u32>,
}

/// Standing still this long is stuck (as `tests/dead_stuck.rs`).
const STILL: u32 = (RAID_MUSTER_TICKS + RAID_STORM_WAIT + 600) as u32;

/// A raid of so many of each kind raised at `from` and followed for
/// `ticks` as it comes to the town (no soldiers out against it).
fn raid(game: &mut Game, from: (f32, f32), kinds: &[(DeadKind, u32)], ticks: u32) -> Raid {
    // (The dead's way to the town worked out first.)
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 40 {
        game.tick();
    }
    let mut id = 1000;
    for &(kind, n) in kinds {
        for k in 0..n {
            let mut s = Skeleton::new(id, from.0 + (k % 6) as f32 * 8.0, from.1 + (k / 6) as f32 * 8.0, kind);
            s.look = from;
            game.skeletons.push(s);
            id += 1;
        }
    }
    let hall = (150.5f32, 512.5f32);
    let mut r = Raid::default();
    let mut last: std::collections::HashMap<u32, ((f32, f32), u32)> = Default::default();
    let mut seen_shut = std::collections::HashSet::new();
    for t in 0..ticks {
        game.tick();
        for d in &game.skeletons {
            if r.first_in.is_none() && (d.x - hall.0).hypot(d.y - hall.1) < 150.0 {
                r.first_in = Some(t);
            }
            if let Some(g) = shut_ground(game, d.x, d.y) {
                if seen_shut.insert(d.id) {
                    r.on_shut.push((d.id, d.x as i32, d.y as i32, g));
                }
            }
            let e = last.entry(d.id).or_insert(((d.x, d.y), t));
            if (d.x - e.0 .0).hypot(d.y - e.0 .1) > 2.0 || d.striking {
                *e = ((d.x, d.y), t);
            } else if t - e.1 == STILL && (d.x - hall.0).hypot(d.y - hall.1) > 200.0 {
                r.stuck.push((d.id, d.x as i32, d.y as i32));
            }
        }
    }
    r.away = game.skeletons.iter().map(|d| (d.x - hall.0).hypot(d.y - hall.1) as i32).collect();
    r
}

/// Every scene's march, raid and attack, as `check` sees them.
fn scene_checks(scene: Scene) -> Vec<String> {
    let mut bad = Vec::new();
    // A company of swordsmen over to the east and back, and one of bowmen east.
    let mut game = scene_game(scene, 5);
    let ids = army(&mut game, 15, 10);
    for (what, id, to) in [("swordsmen east", ids[0], (850.0, 512.0)), ("bowmen east", ids[1], (820.0, 560.0)), ("swordsmen back", ids[0], (300.0, 400.0))] {
        let m = march(&mut game, id, to, 2_500);
        bad.extend(check_march(&format!("{scene:?} {what}"), &m, 60.0));
        // (One way over: every soldier crossed the middle within 60 px of the rest.)
        let (lo, hi) = m.crossed.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &y| (lo.min(y), hi.max(y)));
        if m.crossed.len() < game.company(id).unwrap().members.len() || hi - lo > 60.0 {
            bad.push(format!("{scene:?} {what}: crossed the middle at {:?}", m.crossed));
        }
    }
    // A raid comes over it to the town.
    let mut game = scene_game(scene, 6);
    let r = raid(&mut game, (960.0, 512.0), &[(DeadKind::Skeleton, 12)], 2 * DAY_TICKS);
    bad.extend(check_raid(&format!("{scene:?} raid"), &r));
    // A company of each on attack goes over it after the dead held to the east.
    bad.extend(attack(scene).err());
    bad
}

/// What is wrong with a march: not there in time, strung out over more
/// than `spread`, anyone stuck, on shut ground, or out of their place.
fn check_march(what: &str, m: &March, spread: f32) -> Vec<String> {
    let mut bad = Vec::new();
    if m.arrived.is_none() || !m.off.is_empty() {
        bad.push(format!("{what}: not there in order: arrived {:?}, out of their places {:?}", m.arrived, m.off));
    }
    if m.spread > spread {
        bad.push(format!("{what}: strung out {:.0} px from its middle", m.spread));
    }
    if !m.stuck.is_empty() || !m.on_shut.is_empty() {
        bad.push(format!("{what}: stuck {:?}, on shut ground {:?}", m.stuck, m.on_shut));
    }
    bad
}

/// What is wrong with a raid: any of the dead stuck on the way, on shut
/// ground, or not in the town (within 200 px of the hall) at the end.
fn check_raid(what: &str, r: &Raid) -> Vec<String> {
    let mut bad = Vec::new();
    if !r.stuck.is_empty() || !r.on_shut.is_empty() {
        bad.push(format!("{what}: stuck {:?}, on shut ground {:?}", r.stuck, r.on_shut));
    }
    if r.away.iter().any(|&d| d > 200) {
        bad.push(format!("{what}: not all in the town, px from the hall: {:?}", r.away));
    }
    bad
}

/// A company of swordsmen and one of bowmen on attack against eight of the
/// dead held to the east (at 850, 512): all put down within 1,500 ticks,
/// nobody standing still out of reach of them meanwhile, nobody on shut
/// ground; with no way over (the wide river), every one on their own bank.
fn attack(scene: Scene) -> Result<(), String> {
    use final_defense::sim::war::Order;
    let mut game = scene_game(scene, 11);
    let ids = army(&mut game, 15, 10);
    morning(&mut game);
    let held: Vec<(u32, (f32, f32))> = (0..8u32).map(|k| (3000 + k, (850.0 + (k % 4) as f32 * 8.0, 500.0 + (k / 4) as f32 * 10.0))).collect();
    for &(id, (x, y)) in &held {
        game.skeletons.push(Skeleton::new(id, x, y, DeadKind::Skeleton));
    }
    for &id in &ids {
        game.apply(Command::Order(id, Order::Attack)).unwrap();
    }
    let mut last: std::collections::HashMap<u32, ((f32, f32), u32)> = Default::default();
    let (mut stuck, mut on_shut, mut done) = (Vec::new(), Vec::new(), None);
    for t in 0..1_500u32 {
        game.tick();
        for d in game.skeletons.iter_mut() {
            if let Some(&(_, at)) = held.iter().find(|h| h.0 == d.id) {
                (d.x, d.y) = at;
            }
        }
        if done.is_none() && game.skeletons.is_empty() {
            done = Some(t);
        }
        for s in game.soldiers.iter().filter(|s| ids.contains(&s.company)) {
            if let Some(g) = shut_ground(&game, s.x, s.y) {
                on_shut.push((s.id, s.x as i32, s.y as i32, g));
            }
            let e = last.entry(s.id).or_insert(((s.x, s.y), t));
            if (s.x - e.0 .0).hypot(s.y - e.0 .1) > 1.0 {
                *e = ((s.x, s.y), t);
            } else if t - e.1 == 600 && !game.skeletons.is_empty() && game.skeletons.iter().all(|d| (d.x - s.x).hypot(d.y - s.y) > 200.0) {
                stuck.push((s.id, s.x as i32, s.y as i32));
            }
        }
    }
    if !on_shut.is_empty() {
        return Err(format!("{scene:?} attack: on shut ground {on_shut:?}"));
    }
    if matches!(scene, Scene::Wide) {
        let over = game.soldiers.iter().filter(|s| ids.contains(&s.company) && s.x >= 500.0).count();
        let anchors: Vec<_> = ids.iter().filter_map(|&id| game.company(id)).map(|c| c.anchor).collect();
        return if over == 0 && anchors.iter().all(|a| a.0 < 500.0) { Ok(()) } else { Err(format!("{scene:?} attack: no way over, yet {over} soldiers and the companies at {anchors:?}")) };
    }
    if done.is_none() || !stuck.is_empty() {
        return Err(format!("{scene:?} attack: the dead put down at {done:?}, {} left; stuck {stuck:?}", game.skeletons.len()));
    }
    Ok(())
}

/// Over a mountain ridge by its pass, round a lake, through a stream and
/// a stream's thin top, over a river by its bridge, and all of them at
/// once: a company marches over and back in order - there in time, never
/// strung out, every one by the one way, nobody stuck or on ground nobody
/// crosses; a raid of the dead comes to the town the same way; and
/// soldiers on attack go over to the dead and put them down.
#[test]
fn soldiers_and_the_dead_cross_every_ground() {
    let bad: Vec<String> = [Scene::Ridge, Scene::Lake, Scene::Stream, Scene::Ditch, Scene::River, Scene::All].into_iter().flat_map(scene_checks).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// With no way over a river, a company sent to the far side halts in order
/// on its own bank - its march over there, under its order again - and so
/// does one on attack against the dead over it (before 2026-11-26 its
/// middle went on over the water, its soldiers left on the bank out of
/// their places).
#[test]
fn with_no_way_over_a_company_halts_on_its_own_bank() {
    let mut game = scene_game(Scene::Wide, 5);
    let ids = army(&mut game, 15, 10);
    let m = march(&mut game, ids[0], (850.0, 512.0), 2_500);
    let c = game.company(ids[0]).unwrap();
    assert!(c.anchor.0 < 500.0 && m.off.is_empty() && m.stuck.is_empty() && m.on_shut.is_empty(), "on its bank in order: at {:?}, out of place {:?}, stuck {:?}, on shut ground {:?}", c.anchor, m.off, m.stuck, m.on_shut);
    // (Halted there, its march is over: it meets the dead under its order again.)
    assert!(!c.marching && (c.post.0 - c.anchor.0).hypot(c.post.1 - c.anchor.1) < 3.0, "its march over where it stands: post {:?}", c.post);
    attack(Scene::Wide).unwrap();
}

/// A wide river down a big map, its one bridge 1,700 px up from the straight
/// way over: a company sent over goes round by it in order (before
/// 2026-11-26 its field did not reach that far round: its middle went
/// straight on over the water and its soldiers trailed round by the bridge
/// one by one, 1,800 px from it).
#[test]
fn a_company_goes_round_by_a_far_bridge_in_order() {
    let n = 4096;
    let mut world = World::blank(n);
    for y in 0..n {
        for x in 2000..2024 {
            world.ground[y * n + x] = G_WATER;
        }
    }
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 1500.5, 2048.5, 1.0, 0.0)).unwrap();
    game.place_built(pose(Kind::Bridge, 2012.0, 350.5, 1.0, 0.0)).unwrap();
    let g = game.place_built(pose(Kind::Garrison, 1550.5, 2186.5, 0.0, -1.0)).unwrap();
    game.add_settlers(50);
    game.set_stock(Cargo::Food, 5_000);
    for c in [Cargo::Swords, Cargo::Shields] {
        game.put(g, c, GARRISON_KIT);
    }
    game.apply(Command::Rally(g, Some((1610.0, 2048.0)))).unwrap();
    game.apply(Command::Hire(g, 15, Arm::Sword)).unwrap();
    let id = game.companies[0].id;
    for _ in 0..2 * DAY_TICKS {
        if game.soldiers.iter().filter(|s| s.company == id && s.duty == Duty::Line).count() == 15 && out_of_place(&game, id).is_empty() {
            break;
        }
        game.tick();
    }
    // (Round by the bridge, 3,500 px: there before dusk.)
    let m = march(&mut game, id, (2600.0, 2048.0), 3_600);
    let bad = check_march("far bridge", &m, 150.0);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The dead crowd through the ridge's pass - forty, two giants, four
/// hounds and six in armour - and come on to the town, none stuck.
#[test]
fn a_crowd_of_the_dead_comes_through_a_pass() {
    let mut game = scene_game(Scene::Ridge, 8);
    let r = raid(&mut game, (900.0, 300.0), &[(DeadKind::Skeleton, 40), (DeadKind::Giant, 2), (DeadKind::Hound, 4), (DeadKind::Armoured, 6)], 2 * DAY_TICKS);
    let bad = check_raid("crowded pass", &r);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The town's company sent out eight ways, 700 px, over a generated map of
/// each layout (valleys, passes, open land): wherever it may stand it gets
/// there in order, nobody stuck or on shut ground. `SEEDS=1,2,3 cargo test
/// --release --test pathing -- --ignored --nocapture marches_on_maps` looks
/// at more.
fn marches_on_maps(seeds: &[u64]) -> Vec<String> {
    use final_defense::sim::Setup;
    use final_defense::ui::Session;
    let mut bad = Vec::new();
    for layout in [Layout::Valley, Layout::Passes, Layout::Open] {
        for &seed in seeds {
            let mut sess = Session::start(&Setup { layout, size: 2048, seed });
            let game = &mut sess.game;
            let (sx, sy) = game.world.start();
            game.place(pose(Kind::TownHall, sx.floor() + 0.5, sy.floor() + 0.5, 0.0, 1.0)).expect("hall");
            game.autonomy = false;
            let g = [(0.0, 90.0), (90.0, 0.0), (-90.0, 0.0), (0.0, -90.0), (90.0, 90.0), (-90.0, 90.0)]
                .iter()
                .find_map(|&(dx, dy)| game.place_built(pose(Kind::Garrison, (sx + dx).floor() + 0.5, (sy + dy).floor() + 0.5, 0.0, 1.0)).ok())
                .expect("room for a garrison");
            game.add_settlers(50);
            game.set_stock(Cargo::Food, 5_000);
            for c in [Cargo::Swords, Cargo::Shields] {
                game.put(g, c, GARRISON_KIT);
            }
            game.apply(Command::Hire(g, 15, Arm::Sword)).unwrap();
            let id = game.companies.last().unwrap().id;
            for _ in 0..2 * DAY_TICKS {
                if game.soldiers.iter().filter(|s| s.company == id && s.duty == Duty::Line).count() == 15 && out_of_place(game, id).is_empty() {
                    break;
                }
                game.tick();
            }
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                let to = (sx + a.cos() * 700.0, sy + a.sin() * 700.0);
                // (Where it may not stand - water, a mountain - it is not sent.)
                if !game.world.inside(to.0 as i32, to.1 as i32) || !passable(game.world.ground[game.world.idx(to.0 as usize, to.1 as usize)]) {
                    continue;
                }
                let m = march(game, id, to, 3_000);
                bad.extend(check_march(&format!("{layout:?} seed {seed} way {k} to ({:.0}, {:.0})", to.0, to.1), &m, 60.0));
            }
        }
    }
    bad
}

#[test]
fn a_company_marches_out_in_order_on_every_layout() {
    let bad = marches_on_maps(&[1]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[ignore = "a longer look: SEEDS=1,2,3"]
fn marches_on_more_maps() {
    let seeds: Vec<u64> = std::env::var("SEEDS").ok().map_or(vec![1, 2, 3], |v| v.split(',').filter_map(|s| s.parse().ok()).collect());
    let bad = marches_on_maps(&seeds);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}



