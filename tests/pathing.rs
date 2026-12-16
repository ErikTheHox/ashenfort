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
use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::npc::Cargo;
use ashenfort::sim::war::{Arm, Duty};
use ashenfort::sim::{Command, Game};
use ashenfort::world::*;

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
    /// A stream a pixel across, from top to bottom through a band of rock
    /// (x 440-584): too thin to shut the walking grid's cells, waded all
    /// the same (till 2026-12-07 the dead and soldiers were led over it
    /// and stood on its bank - the owner's save, a lair's dead chasing
    /// bowmen over such a stream).
    Rill,
    /// A river from top to bottom, 24 px of water, bridged at y 250.
    River,
    /// The river with no bridge: waded (soldiers since 2026-12-05).
    Wide,
    /// A lake from top to bottom, 160 px across, deep in its middle: no
    /// way over for anyone (since 2026-12-05, when the river with no bridge
    /// stopped being one: soldiers ford it).
    Mere,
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
        Scene::Rill => {
            for y in 0..n {
                for x in 440..584 {
                    set(x, y, if x == 512 { G_WATER } else { G_ROCK });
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
        Scene::Mere => {
            for y in 0..n {
                for x in 432..592 {
                    set(x, y, if (452..572).contains(&x) { G_DEEP } else { G_WATER });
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
    /// Soldiers on hard ground longer than LINGER at a time.
    lingered: Vec<(u32, i32, i32)>,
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
/// one, as `Game::wades`) - more than its outermost pixel. A river is not
/// such ground, shallow or deep: the dead wade water no wider than
/// RIVER_WIDEST since 2026-11-29, soldiers since 2026-12-05; a lake stops
/// them still. (`dead` is kept for `hard_ground`'s sake.)
/// (The walking grid is in cells of 4 px, and a cell with a few such
/// pixels in it is open: one going by treads the edge, as
/// `one_strayed_onto_a_mountain_walks_off_it` allows. Further in is a fault.)
fn shut_ground(game: &Game, x: f32, y: f32, dead: bool) -> Option<u8> {
    let w = &game.world;
    let (px, py) = (x as i32, y as i32);
    let g = w.ground[w.idx(px as usize, py as usize)];
    let c = CELL as i32;
    let _ = dead;
    if by_river(game, x, y) && matches!(g, G_WATER | G_DEEP) {
        return None;
    }
    let by_stream = (-1..=1).any(|dy| (-1..=1).any(|dx| game.nav.stream_at(px / c + dx, py / c + dy)));
    let wide_water = g == G_WATER && !by_stream && game.nav.cost_at(px / c, py / c) == 0;
    let edge = (-1..=1).any(|dy| (-1..=1).any(|dx| w.inside(px + dx, py + dy) && passable(w.ground[w.idx((px + dx) as usize, (py + dy) as usize)])));
    ((matches!(g, G_MOUNTAIN | G_DEEP | G_SEA) || wide_water) && !edge).then_some(g)
}

/// In a river's cell or beside one (`Nav::river_at`).
fn by_river(game: &Game, x: f32, y: f32) -> bool {
    let c = CELL as i32;
    (-1..=1).any(|dy| (-1..=1).any(|dx| game.nav.river_at(x as i32 / c + dx, y as i32 / c + dy)))
}

/// Ground no one stands on for long: not open to walking (a mountain, any
/// water) and no bridge over it - its edge trodden, or a stream waded, only
/// in passing. (Not a river to one of the `dead`: 48 px of it at a third
/// of a giant's pace is 900 ticks.)
fn hard_ground(game: &Game, x: f32, y: f32, dead: bool) -> bool {
    let w = &game.world;
    let i = w.idx(x as usize, y as usize);
    !passable(w.ground[i]) && !is_bridge(w.cover[i]) && !(dead && by_river(game, x, y))
}

/// How long one may be on hard ground at a time: a stream of 6 px waded
/// on the slant by the slowest of the dead, with time to spare. Longer is
/// standing there - on a mountain's edge, in a river - which is a fault.
const LINGER: u32 = 400;

/// Who has been on hard ground how long, and who stayed past LINGER.
#[derive(Default)]
struct Lingering {
    on: std::collections::HashMap<u32, u32>,
    over: Vec<(u32, i32, i32)>,
}

impl Lingering {
    fn see(&mut self, game: &Game, id: u32, x: f32, y: f32, dead: bool) {
        let n = self.on.entry(id).or_insert(0);
        *n = if hard_ground(game, x, y, dead) { *n + 1 } else { 0 };
        if *n == LINGER {
            self.over.push((id, x as i32, y as i32));
        }
    }
}

/// Company `id` ordered to `to`, followed for `ticks`.
fn march(game: &mut Game, id: u32, to: (f32, f32), ticks: u32) -> March {
    morning(game);
    game.apply(Command::Move(id, to)).unwrap();
    let mut m = March::default();
    let mut last: std::collections::HashMap<u32, ((f32, f32), u32)> = Default::default();
    let mut side: std::collections::HashMap<u32, f32> = Default::default();
    let mut seen_shut = std::collections::HashSet::new();
    let mut linger = Lingering::default();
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
            linger.see(game, s.id, s.x, s.y, false);
            m.spread = m.spread.max((s.x - anchor.0).hypot(s.y - anchor.1));
            if let Some(g) = shut_ground(game, s.x, s.y, false) {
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
    m.lingered = linger.over;
    m.off = out_of_place(game, id).into_iter().map(|(i, x, y, at)| (i, x as i32, y as i32, (at.0 as i32, at.1 as i32))).collect();
    m
}

/// What was seen of a raid on its way in.
#[derive(Debug, Default)]
struct Raid {
    /// The dead who stood still for STILL ticks out of the town (over 200
    /// px from the hall): (id, x, y).
    stuck: Vec<(u32, i32, i32)>,
    /// The dead seen on ground nobody crosses (crows fly over it).
    on_shut: Vec<(u32, i32, i32, u8)>,
    /// How far from the hall each one was at the end.
    away: Vec<i32>,
    /// Ticks till the first came within 150 px of the hall.
    first_in: Option<u32>,
    /// The dead (but those that fly) on hard ground longer than LINGER at a time.
    lingered: Vec<(u32, i32, i32)>,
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
    raise(game, from, kinds);
    follow(game, ticks)
}

/// So many of each kind of the dead put down at `from`, looking that way.
fn raise(game: &mut Game, from: (f32, f32), kinds: &[(DeadKind, u32)]) {
    let mut id = 1000;
    for &(kind, n) in kinds {
        for k in 0..n {
            let mut s = Skeleton::new(id, from.0 + (k % 6) as f32 * 8.0, from.1 + (k / 6) as f32 * 8.0, kind);
            s.look = from;
            game.skeletons.push(s);
            id += 1;
        }
    }
}

/// The dead on the map followed for `ticks` as they come to the town; at
/// the end, how far from the hall those on the map at the start are (with
/// none at the start, every one: a raid the game raises). (Not those a
/// necromancer raises from the fallen meanwhile: they rise on the map's
/// edge and may still be walking in.)
fn follow(game: &mut Game, ticks: u32) -> Raid {
    let hall = (150.5f32, 512.5f32);
    let at_start: std::collections::HashSet<u32> = game.skeletons.iter().map(|d| d.id).collect();
    let mut r = Raid::default();
    let mut last: std::collections::HashMap<u32, ((f32, f32), u32)> = Default::default();
    let mut seen_shut = std::collections::HashSet::new();
    let mut linger = Lingering::default();
    for t in 0..ticks {
        game.tick();
        for d in &game.skeletons {
            // (Crows fly over anything.)
            if d.kind.flies() {
                continue;
            }
            linger.see(game, d.id, d.x, d.y, true);
            if r.first_in.is_none() && (d.x - hall.0).hypot(d.y - hall.1) < 150.0 {
                r.first_in = Some(t);
            }
            if let Some(g) = shut_ground(game, d.x, d.y, true) {
                if seen_shut.insert(d.id) {
                    r.on_shut.push((d.id, d.x as i32, d.y as i32, g));
                }
            }
            // (A necromancer stands by the fallen as long as it has them to
            // raise, one each NECRO_RAISE ticks: no fault.)
            let e = last.entry(d.id).or_insert(((d.x, d.y), t));
            if (d.x - e.0 .0).hypot(d.y - e.0 .1) > 2.0 || d.striking || d.kind == DeadKind::Necromancer {
                *e = ((d.x, d.y), t);
            } else if t - e.1 == STILL && (d.x - hall.0).hypot(d.y - hall.1) > 200.0 {
                r.stuck.push((d.id, d.x as i32, d.y as i32));
            }
        }
    }
    // (Nor a necromancer still by the fallen it has to raise - villagers
    // cut down in the fields, wherever they ran to: it stays with them.)
    let raising = |d: &Skeleton| d.kind == DeadKind::Necromancer && game.bodies.iter().map(|b| (b.x, b.y)).chain(game.foes.iter().map(|f| (f.x, f.y))).any(|b| (b.0 - d.x).hypot(b.1 - d.y) < NECRO_SEEK);
    r.away = game.skeletons.iter().filter(|d| (at_start.is_empty() || at_start.contains(&d.id)) && !raising(d)).map(|d| (d.x - hall.0).hypot(d.y - hall.1) as i32).collect();
    r.lingered = linger.over;
    r
}

/// A raid of every kind of the dead.
const EVERY_KIND: [(DeadKind, u32); 7] = [(DeadKind::Skeleton, 10), (DeadKind::Armoured, 4), (DeadKind::Giant, 1), (DeadKind::Hound, 3), (DeadKind::Bloated, 2), (DeadKind::Necromancer, 1), (DeadKind::Crow, 3)];

/// The game's own first raid on a scene, followed for three days.
fn games_raid(scene: Scene) -> Raid {
    let mut game = scene_game(scene, 7);
    game.raids = true;
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 40 {
        game.tick();
    }
    game.clock.tick = (game.first_raid() as u64) * DAY_TICKS as u64 - 10;
    let r = follow(&mut game, 3 * DAY_TICKS);
    assert!(game.raids_sent >= 1, "{scene:?}: the raid came");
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
    // A raid of every kind comes over it to the town: the ground's dead
    // each by their own rules (hounds run on, giants and the armoured
    // plod, the bloated burst at the first building, the necromancer
    // walks behind), crows over it all.
    let mut game = scene_game(scene, 6);
    let r = raid(&mut game, (960.0, 512.0), &EVERY_KIND, 2 * DAY_TICKS);
    bad.extend(check_raid(&format!("{scene:?} raid"), &r));
    // And the game's own first raid, raised in the east as on any blank
    // map, mustered before the town and sent in.
    bad.extend(check_raid(&format!("{scene:?} the game's raid"), &games_raid(scene)));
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
    if !m.stuck.is_empty() || !m.on_shut.is_empty() || !m.lingered.is_empty() {
        bad.push(format!("{what}: stuck {:?}, on shut ground {:?}, standing on hard ground {:?}", m.stuck, m.on_shut, m.lingered));
    }
    bad
}

/// What is wrong with a raid: any of the dead stuck on the way, on shut
/// ground, or not in the town (within 200 px of the hall) at the end.
fn check_raid(what: &str, r: &Raid) -> Vec<String> {
    let mut bad = Vec::new();
    if !r.stuck.is_empty() || !r.on_shut.is_empty() || !r.lingered.is_empty() {
        bad.push(format!("{what}: stuck {:?}, on shut ground {:?}, standing on hard ground {:?}", r.stuck, r.on_shut, r.lingered));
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
    use ashenfort::sim::war::Order;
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
    let mut linger = Lingering::default();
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
            linger.see(&game, s.id, s.x, s.y, false);
            if let Some(g) = shut_ground(&game, s.x, s.y, false) {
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
    if !on_shut.is_empty() || !linger.over.is_empty() {
        return Err(format!("{scene:?} attack: on shut ground {on_shut:?}, standing on hard ground {:?}", linger.over));
    }
    if matches!(scene, Scene::Mere) {
        let over = game.soldiers.iter().filter(|s| ids.contains(&s.company) && s.x >= 432.0).count();
        let anchors: Vec<_> = ids.iter().filter_map(|&id| game.company(id)).map(|c| c.anchor).collect();
        return if over == 0 && anchors.iter().all(|a| a.0 < 432.0) { Ok(()) } else { Err(format!("{scene:?} attack: no way over, yet {over} soldiers and the companies at {anchors:?}")) };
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
    let bad: Vec<String> = [Scene::Ridge, Scene::Lake, Scene::Stream, Scene::Ditch, Scene::Rill, Scene::River, Scene::All].into_iter().flat_map(scene_checks).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The dead chase soldiers over a stream a pixel across (`Scene::Rill`):
/// swordsmen holding west of it, a giant and skeletons raised east of it,
/// 50 px off - they come over to them and strike. (Till 2026-12-07 the
/// way straight at their prey stopped on its bank: the water was waded only
/// in a cell the stream shut, and one pixel of it shuts none. The owner's
/// save: a lair's giants and skeletons in a heap on such a stream, shot
/// at by bowmen they could not reach.)
#[test]
fn the_dead_chase_soldiers_over_a_stream_a_pixel_across() {
    use ashenfort::sim::war::Order;
    let mut game = scene_game(Scene::Rill, 11);
    let ids = army(&mut game, 15, 0);
    morning(&mut game);
    march(&mut game, ids[0], (470.0, 512.0), 2_500);
    game.apply(Command::Order(ids[0], Order::Hold)).unwrap();
    raise(&mut game, (560.0, 500.0), &[(DeadKind::Giant, 1), (DeadKind::Skeleton, 6)]);
    let (mut over, mut struck) = (0, false);
    for _ in 0..900 {
        game.tick();
        over = over.max(game.skeletons.iter().filter(|d| d.x < 510.0).count());
        struck |= game.skeletons.iter().any(|d| d.striking && d.x < 512.0);
    }
    let at: Vec<(i32, i32)> = game.skeletons.iter().map(|d| (d.x as i32, d.y as i32)).collect();
    assert!(over >= 5 && struck, "the dead came over the stream to the swordsmen: {over} over at the most, striking {struck}; still standing at {at:?}");
}

/// The dead and soldiers wade a river, but not a lake (the owner,
/// 2026-11-29: "we make the enemy be able to walk rivers, but not lakes,
/// they will just be slow like in the moats"; 2026-12-05: "lets make
/// rivers fordable for soldiers like the enmy can" - "but lakes is not
/// fordable, or passable"). With no bridge over a river 24 px across, a
/// raid of every kind from beyond it comes to the town all the same, and
/// a company marched over wades it in order - none stuck, none on ground
/// they do not cross. A river's cells are theirs to wade and not the
/// villagers'; a lake's are nobody's - its rim and its ends neither (a
/// company halts at one: `with_no_way_over_a_company_halts_on_its_own_bank`).
#[test]
fn soldiers_and_the_dead_wade_a_river_but_not_a_lake() {
    let mut game = scene_game(Scene::Wide, 6);
    let r = raid(&mut game, (960.0, 512.0), &EVERY_KIND, 2 * DAY_TICKS);
    let bad = check_raid("over a river with no bridge", &r);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(r.first_in.is_some(), "the first of them at the town");
    let c = CELL as i32;
    assert!(game.nav.river_at(512 / c, 512 / c) && !game.nav.stream_at(512 / c, 512 / c), "a river's cell, not a stream's");
    assert!(game.nav.cost_at(512 / c, 512 / c) == 0 && game.nav.wade_at(512 / c, 512 / c) as u32 == COST_RIVER, "shut to villagers, waded by soldiers at COST_RIVER");
    let mut over = scene_game(Scene::Wide, 5);
    let ids = army(&mut over, 15, 10);
    let m = march(&mut over, ids[0], (850.0, 512.0), 2_500);
    let bad = check_march("swordsmen over a river with no bridge", &m, 60.0);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(over.company(ids[0]).unwrap().anchor.0 > 800.0, "the company over the river: at {:?}", over.company(ids[0]).unwrap().anchor);
    let lake = scene_game(Scene::Lake, 6);
    assert!(!lake.nav.river_at(512 / c, 512 / c) && !lake.nav.river_at(400 / c, 512 / c) && !lake.nav.river_at(512 / c, 300 / c), "a lake 320 px across is no river, in its middle or toward its shores");
    // (Nor its rim or its end, however short a run through them: a river is a channel, RIVER_COURSE.)
    let rim = (0..SIZE as i32 / c).flat_map(|cy| (0..SIZE as i32 / c).map(move |cx| (cx, cy))).filter(|&(cx, cy)| lake.nav.river_at(cx, cy)).count();
    assert_eq!(rim, 0, "no cell of the lake is a river's, its rim and its ends neither");
}

/// With no way over a lake, a company sent to the far side halts in order
/// on its own bank - its march over there, under its order again - and so
/// does one on attack against the dead over it (before 2026-11-26 its
/// middle went on over the water, its soldiers left on the bank out of
/// their places).
#[test]
fn with_no_way_over_a_company_halts_on_its_own_bank() {
    let mut game = scene_game(Scene::Mere, 5);
    let ids = army(&mut game, 15, 10);
    let m = march(&mut game, ids[0], (850.0, 512.0), 2_500);
    let c = game.company(ids[0]).unwrap();
    assert!(c.anchor.0 < 500.0 && m.off.is_empty() && m.stuck.is_empty() && m.on_shut.is_empty(), "on its bank in order: at {:?}, out of place {:?}, stuck {:?}, on shut ground {:?}", c.anchor, m.off, m.stuck, m.on_shut);
    // (Halted there, its march is over: it meets the dead under its order again.)
    assert!(!c.marching && (c.post.0 - c.anchor.0).hypot(c.post.1 - c.anchor.1) < 3.0, "its march over where it stands: post {:?}", c.post);
    attack(Scene::Mere).unwrap();
}

/// A long lake down a big map, 60 px across - wider than RIVER_WIDEST, so
/// no river: nobody wades it -
/// with land 400 px deep past its north end: a company sent over goes round
/// it in order (before 2026-11-26 its field did not reach that far round:
/// its middle went straight on over the water and its soldiers trailed
/// round by the bridge one by one, 1,800 px from it - a river then; since
/// 2026-12-05 soldiers ford a river).
#[test]
fn a_company_goes_round_far_in_order() {
    let n = 4096;
    let mut world = World::blank(n);
    for y in 400..n {
        for x in 2000..2060 {
            world.ground[y * n + x] = if (2012..2048).contains(&x) { G_DEEP } else { G_WATER };
        }
    }
    let mut game = Game::with_world(world, 9);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 1500.5, 2048.5, 1.0, 0.0)).unwrap();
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
    // (Round the lake's end, about 3,800 px: there before dusk - past it,
    // soldiers leave their places for the night.)
    let m = march(&mut game, id, (2600.0, 2048.0), 3_600);
    let bad = check_march("round far", &m, 150.0);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A road from the company's ground round to where it is sent - up 312 px,
/// across and down again, `wide` px wide - on a map `size` across, the
/// march `far` px:
/// how far off the straight line the company's middle and any of its
/// soldiers went, and whether it got there.
fn march_by_a_road(size: usize, far: f32, wide: usize) -> (f32, f32, bool) {
    let mut world = World::blank(size);
    let end = 260 + far as usize;
    let mut road = |x0: usize, x1: usize, y0: usize, y1: usize| {
        for y in y0..y1 {
            for x in x0..x1 {
                world.ground[y * size + x] = G_ROAD;
            }
        }
    };
    road(280 - wide / 2, 280 + wide / 2, 200, 520);
    road(280 - wide / 2, end + wide / 2, 200, 200 + wide);
    road(end - wide / 2, end + wide / 2, 200, 520);
    let mut game = Game::with_world(world, 3);
    game.autonomy = false;
    game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
    game.place_built(pose(Kind::TownHall, 150.5, 512.5, 1.0, 0.0)).unwrap();
    let id = army(&mut game, 15, 0)[0];
    morning(&mut game);
    let to = (end as f32, 512.0);
    game.apply(Command::Move(id, to)).unwrap();
    let (mut middle, mut soldier) = (0.0f32, 0.0f32);
    for _ in 0..(far * 2.0) as u32 + 1_000 {
        game.tick();
        let a = game.company(id).unwrap().anchor;
        middle = middle.max((a.1 - 512.0).abs());
        soldier = game.soldiers.iter().filter(|s| s.company == id).map(|s| (s.y - 512.0).abs()).fold(soldier, f32::max);
        if (a.0 - to.0).hypot(a.1 - to.1) < 8.0 {
            break;
        }
    }
    let a = game.company(id).unwrap().anchor;
    (middle, soldier, (a.0 - to.0).hypot(a.1 - to.1) < 8.0)
}

/// A company marches straight over the grass, not round by a road twice
/// as long, as the player expects (the owner, 2026-12-16: "troops should
/// prefer to take a straightest route"; it marches no faster on a road) -
/// by its field (570 px), and beyond its field's reach by the search
/// (`Game::way_on`, 3,000 px, the road 40 px wide, as wide as the search's
/// blocks: its guess counts each step as grass, so it heads for the goal
/// over the grass as it is). Its soldiers with it.
#[test]
fn a_company_marches_straight_not_round_by_a_road() {
    for (size, far, wide) in [(SIZE, 570.0, 8), (4096, 3_000.0, 40)] {
        let (middle, soldier, there) = march_by_a_road(size, far, wide);
        assert!(there, "{far} px: there");
        assert!(middle < 60.0 && soldier < 90.0, "{far} px: straight over the grass, the road 312 px off the line: its middle {middle} px off, a soldier {soldier}");
    }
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
    use ashenfort::sim::Setup;
    use ashenfort::ui::Session;
    let mut bad = Vec::new();
    for layout in [Layout::Valley, Layout::Passes, Layout::Open] {
        for &seed in seeds {
            let mut sess = Session::start(&Setup { layout, size: 2048, seed, wave_later: 0 });
            let game = &mut sess.game;
            // (The march alone: no lair woken on the way.)
            game.lairs.clear();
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
