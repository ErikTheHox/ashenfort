//! How a raid comes on (the owner, 2026-11-29, of 99 dead in one rank
//! 1,552 px long, laid across a river and up against a mountain: "i want a
//! nice flow of the enemy trops ... when they run over a bridge they should
//! all continue straight toward the wall and then spread out, still bunched
//! and not individuals on a long line. more like a shape of a drop that
//! expands toward the wall, maybe some groupings"): bunched on the march,
//! opening like a drop before the town, deep before broad, and no broader
//! than the open ground where it halts (`sim::dead::Muster::fronted`,
//! `Fold`, `Game::room_before`). A town hall inside a square of stone wall
//! 640 px a side in the middle of a map 4,096 px across, the wave risen at
//! the east edge, 1,700 px from the wall.

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Muster, RaidMix};
use ashenfort::sim::debug::Side;
use ashenfort::sim::{Command, Game};
use ashenfort::world::*;

const SIZE: usize = 4096;
const C: f32 = SIZE as f32 / 2.0;
const R: f32 = 320.0;

/// The walled town, the ways mapped; dawn. `rock`: mountain to the north
/// and to the south of a strip of open ground `rock` px broad before the
/// east wall, from 40 px outside it to the map's edge.
fn town(rock: Option<f32>) -> Game {
    let mut world = World::blank(SIZE);
    if let Some(open) = rock {
        for y in 0..SIZE {
            if (y as f32 - C).abs() > open / 2.0 {
                for x in (C + R + 40.0) as usize..SIZE {
                    world.ground[y * SIZE + x] = G_MOUNTAIN;
                }
            }
        }
    }
    town_on(world)
}

/// The walled town on a world as it is given, the ways mapped; dawn.
fn town_on(world: World) -> Game {
    let mut game = Game::with_world(world, 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: C + 0.5, y: C + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_build = true;
    let corners = [(C - R, C - R), (C + R, C - R), (C + R, C + R), (C - R, C + R)];
    for k in 0..4 {
        game.apply(Command::PlaceLine(Kind::StoneWall, corners[k], None, corners[(k + 1) % 4], false)).unwrap();
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    game
}

/// Of the raid's skeletons: how far their middle is from the east wall's
/// face, and how broad (north to south) and how deep (east to west) they
/// stand - all but the outermost twentieth each way; and how broad the
/// third of them nearest the wall, and the third furthest.
fn shape(game: &Game) -> (f32, f32, f32, f32, f32) {
    let mut at: Vec<(f32, f32)> = game.skeletons.iter().filter(|s| s.kind == DeadKind::Skeleton).map(|s| (s.x, s.y)).collect();
    let span = |v: &mut Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v[v.len() * 19 / 20] - v[v.len() / 20]
    };
    let far = at.iter().map(|p| p.0).sum::<f32>() / at.len() as f32 - (C + R + 8.0);
    let (broad, deep) = (span(&mut at.iter().map(|p| p.1).collect()), span(&mut at.iter().map(|p| p.0).collect()));
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    let third = at.len() / 3;
    (far, broad, deep, span(&mut at[..third].iter().map(|p| p.1).collect()), span(&mut at[at.len() - third..].iter().map(|p| p.1).collect()))
}

/// `dead` skeletons risen in the east and followed to the wall: the raid's
/// shape (`shape`) each tick, and the ticks it halted and the horn blew.
fn march(game: &mut Game, dead: u32) -> (Vec<(f32, f32, f32, f32, f32)>, usize, usize) {
    march_with(game, dead, 0)
}

/// `march`, with so many giants in the raid.
fn march_with(game: &mut Game, dead: u32, giants: u32) -> (Vec<(f32, f32, f32, f32, f32)>, usize, usize) {
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (dead, giants);
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    let (mut shapes, mut halted, mut horn) = (Vec::new(), None, None);
    for t in 0..9_000 {
        game.tick();
        shapes.push(shape(game));
        let muster = game.musters.first();
        if halted.is_none() && muster.is_some_and(|m| m.halted.is_some()) {
            halted = Some(t);
        }
        if horn.is_none() && muster.is_some_and(|m| m.storm.is_some()) {
            horn = Some(t);
        }
        if horn.is_some() && shapes[t].0 < 40.0 {
            break;
        }
    }
    (shapes, halted.expect("the raid halted before the town"), horn.expect("the horn blew"))
}

/// A raid marches bunched - a body about as deep as it is broad, a third of
/// its front's breadth - and opens like a drop over the last stretch before
/// the halt, its head before its tail, to a front some 480 px broad and
/// still ranks deep when the horn blows. (Till 2026-11-29 it was that broad
/// from where it rose, and all in one line once it stood.)
#[test]
fn a_raid_marches_bunched_and_opens_like_a_drop_before_the_town() {
    let mut game = town(None);
    let (shapes, halted, horn) = march(&mut game, 300);
    let on_the_way: Vec<_> = shapes.iter().filter(|s| s.0 < 1_300.0 && s.0 > 800.0).collect();
    assert!(on_the_way.len() > 500, "followed on its way: {} ticks", on_the_way.len());
    let (broad, deep) = (on_the_way.iter().map(|s| s.1).fold(0.0, f32::max), on_the_way.iter().map(|s| s.2).fold(0.0, f32::max));
    let narrow = on_the_way.iter().map(|s| s.1).fold(f32::MAX, f32::min);
    assert!(broad <= 160.0 && deep <= 160.0, "bunched on the march: {broad:.0} px broad, {deep:.0} deep");
    assert!(narrow >= 60.0, "a body, not a file: never under {narrow:.0} px broad");
    // (The drop: while it opens, those nearest the town stand broader than those behind.)
    let drop = shapes[..halted].iter().filter(|s| s.0 < 620.0 && s.0 > 450.0).map(|s| s.3 / s.4).fold(0.0, f32::max);
    assert!(drop >= 1.4, "opening, its head is broader than its tail: {drop:.2} times at the most");
    let (_, front, ranks, ..) = shapes[horn];
    assert!(front >= 400.0 && front >= 3.0 * broad, "open before the town: {front:.0} px broad at the horn, {broad:.0} on the march");
    assert!(ranks >= 30.0, "and still in ranks, not all on one line: {ranks:.0} px deep at the horn");
}

/// A small raid is a bunch before a part of the wall, not a line along all
/// of it: 99 dead before a wall 640 px long stand under 200 px broad and
/// ranks deep at the horn (one rank 672 px long, till 2026-11-29), and came
/// there half as broad.
#[test]
fn a_small_raid_is_a_bunch_not_a_long_line() {
    let mut game = town(None);
    let (shapes, _, horn) = march(&mut game, 99);
    let broad = shapes.iter().filter(|s| s.0 < 1_300.0 && s.0 > 800.0).map(|s| s.1).fold(0.0, f32::max);
    assert!(broad <= 100.0, "bunched on the march: {broad:.0} px broad");
    let (_, front, ranks, ..) = shapes[horn];
    assert!(front <= 200.0 && front >= 120.0, "a bunch at the horn: {front:.0} px broad");
    assert!(ranks >= 30.0, "ranks deep: {ranks:.0} px");
}

/// Before a wall with rock close on both sides - 400 px of open ground - a
/// raid of a thousand stands as broad as the ground and so much the deeper,
/// not out on the rock: its front made anew for the room there is as soon
/// as that is known, and all of it comes to the wall.
#[test]
fn a_raid_is_no_broader_than_the_ground_before_the_wall() {
    let mut game = town(Some(400.0));
    let (shapes, _, horn) = march(&mut game, 1_000);
    let slots = &game.musters[0].slots;
    let (lo, hi) = slots.iter().fold((f32::MAX, f32::MIN), |a, s| (a.0.min(s.1), a.1.max(s.1)));
    assert!(hi - lo <= 520.0, "its front made for the ground between the rock: {:.0} px broad", hi - lo);
    let (_, front, ranks, ..) = shapes[horn];
    assert!(front <= 430.0, "as broad as the ground at the horn: {front:.0} px");
    assert!(ranks >= 100.0, "and deep: {ranks:.0} px");
    assert!(shapes.last().unwrap().0 < 40.0, "it comes to the wall: its middle {:.0} px out at the last", shapes.last().unwrap().0);
}

/// A raid keeps to its slowest: with giants in it - half as fast as the
/// skeletons, and 1,700 px to go - the giants walk at its head and all of
/// it comes before the town together: every giant no more than 150 px
/// short of the halt's line as the first of the raid halts, and the horn
/// within 700 ticks of that. (Till 2026-11-29 the skeletons were there
/// 1,500 ticks and more before a giant, waited out their time for it and
/// stormed without it; it came on alone.)
#[test]
fn a_raid_keeps_to_its_slowest() {
    let mut game = town(None);
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (300, 4);
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    let (mut halted, mut horn) = (None, None);
    let mut short = Vec::new();
    for t in 0..12_000u32 {
        game.tick();
        let muster = &game.musters[0];
        if halted.is_none() && muster.halted.is_some() {
            halted = Some(t);
            // (How far out of the halt's line each giant is: the line is RAID_MUSTER from the wall's face.)
            short = game.skeletons.iter().filter(|s| s.giant()).map(|s| s.x - (C + R + 8.0) - RAID_MUSTER).collect();
        }
        if muster.storm.is_some() {
            horn = Some(t);
            break;
        }
    }
    let (halted, horn) = (halted.expect("the raid halted"), horn.expect("the horn blew"));
    assert_eq!(short.len(), 4, "its giants with it");
    assert!(short.iter().all(|&d| d < 150.0), "each giant up with the first to halt: {short:?} px short of the line");
    assert!(horn - halted <= 700, "gathered soon: the horn {} ticks after the first halted", horn - halted);
}

/// The skeletons go in first (the owner, 2026-11-29: "high end units should
/// not go first ... make the base skeleton hit the meat grinder first"):
/// of 300 skeletons, 60 armoured and four giants, the skeletons stand
/// nearest the wall as the horn blows, the armoured and the giants behind
/// them (the giants behind the armoured too till 2026-11-30, when they
/// were slower: since then every kind walks at least a skeleton's pace,
/// the owner's); and when the first of the armoured or the giants
/// comes to the wall, four in five of the skeletons have been there
/// already. (Till then the slowest set off first so that all came up
/// together, and a giant walked the 300 px before everyone.)
#[test]
fn the_skeletons_go_in_first() {
    let mut game = town(None);
    let mut mix = [0u32; 7];
    (mix[0], mix[1], mix[2]) = (300, 60, 4);
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    // (How far from the wall's face one stands.)
    let out = |x: f32| x - (C + R + 8.0);
    let mean = |game: &Game, kind: DeadKind| {
        let of: Vec<f32> = game.skeletons.iter().filter(|s| s.kind == kind).map(|s| out(s.x)).collect();
        of.iter().sum::<f32>() / of.len().max(1) as f32
    };
    let (mut horn, mut stood) = (false, (0.0, 0.0, 0.0));
    let mut came: std::collections::HashSet<u32> = Default::default();
    let mut before = None;
    for _ in 0..14_000 {
        game.tick();
        if !horn && game.musters[0].storm.is_some() {
            horn = true;
            stood = (mean(&game, DeadKind::Skeleton), mean(&game, DeadKind::Armoured), mean(&game, DeadKind::Giant));
        }
        for s in game.skeletons.iter().filter(|s| out(s.x) < 24.0) {
            if s.kind == DeadKind::Skeleton {
                came.insert(s.id);
            } else if before.is_none() {
                before = Some(came.len());
            }
        }
        if before.is_some() {
            break;
        }
    }
    assert!(horn, "the horn blew");
    assert!(stood.0 + 8.0 < stood.1.min(stood.2), "at the horn the skeletons stand nearest the wall, the armoured and the giants behind them: {stood:?} px out");
    let before = before.expect("one of the armoured or the giants at the wall");
    assert!(before >= 240, "the skeletons at the wall first: {before} of 300 there before any of the rest");
}

/// After the horn the raid comes on at the pace of its slowest (the owner,
/// 2026-11-29: "the skeletons can keep the same speed as the giants stay
/// with them while getting closer"): of 300 skeletons and four giants, the
/// first skeleton takes as long from the horn to the wall as a giant would
/// (no less than four fifths of it; at its own pace half that), and as it
/// gets there the giants are close behind - their middle no more than
/// 150 px from the wall - and all of them at it within 900 ticks. Without
/// giants the skeletons run in at their own pace as before.
#[test]
fn after_the_horn_the_raid_keeps_to_its_giants() {
    // (From the horn: when the first skeleton is within 24 px of the wall's
    // face, how far it had to go, and where the giants' middle is then; and
    // when the last giant is there.)
    let storm = |giants: u32| {
        let mut game = town(None);
        let mut mix = [0u32; 7];
        (mix[0], mix[2]) = (300, giants);
        game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
        let out = |x: f32| x - (C + R + 8.0);
        let (mut horn, mut first, mut last_giant) = (None, None, None);
        for t in 0..16_000u32 {
            game.tick();
            if horn.is_none() && game.musters.first().is_some_and(|m| m.storm.is_some()) {
                let nearest = game.skeletons.iter().filter(|s| s.kind == DeadKind::Skeleton).map(|s| out(s.x)).fold(f32::MAX, f32::min);
                horn = Some((t, nearest));
            }
            if horn.is_some() && first.is_none() && game.skeletons.iter().any(|s| s.kind == DeadKind::Skeleton && out(s.x) < 24.0) {
                let of: Vec<f32> = game.skeletons.iter().filter(|s| s.giant()).map(|s| out(s.x)).collect();
                first = Some((t, of.iter().sum::<f32>() / of.len().max(1) as f32));
            }
            if first.is_some() && last_giant.is_none() && game.skeletons.iter().filter(|s| s.giant()).all(|s| out(s.x) < 24.0) {
                last_giant = Some(t);
                break;
            }
        }
        let ((horn, far), (first, giants_at)) = (horn.expect("the horn"), first.expect("a skeleton at the wall"));
        (first - horn, far - 24.0, giants_at, last_giant.expect("the giants at the wall") - first)
    };
    let (took, far, giants_at, after) = storm(4);
    let at_giants_pace = far / GIANT_SPEED;
    assert!(took as f32 > 0.8 * at_giants_pace, "the skeletons at their giants' pace: {took} ticks for {far:.0} px, {at_giants_pace:.0} at a giant's pace");
    assert!(giants_at < 150.0, "the giants close behind as the first skeleton comes to the wall: {giants_at:.0} px out");
    assert!(after < 900, "and at the wall {after} ticks after it");
    let (took, far, ..) = storm(0);
    assert!((took as f32) < 1.25 * far / SKELETON_SPEED, "with no giants the skeletons run in at their own pace: {took} ticks for {far:.0} px");
}

/// The front a raid is given: deep before broad, in groups, no broader than
/// the breadth it is made for and no fewer abreast than twice the square
/// root of its number.
#[test]
fn a_front_is_deep_before_it_is_broad() {
    let front = |n: u32, breadth: f32, room: f32| {
        let walkers: Vec<(u32, DeadKind)> = (0..n).map(|id| (id, DeadKind::Skeleton)).collect();
        let slots = Muster::fronted(1, &walkers, breadth, room, 0).slots;
        let (lo, hi) = slots.iter().fold((f32::MAX, f32::MIN), |a, s| (a.0.min(s.1), a.1.max(s.1)));
        let ranks = (slots.iter().map(|s| s.2).fold(0.0, f32::max) / RAID_RANK).round() as usize + 1;
        let mut first: Vec<f32> = slots.iter().filter(|s| s.2 == 0.0).map(|s| s.1).collect();
        first.sort_by(f32::total_cmp);
        let gaps = first.windows(2).filter(|w| w[1] - w[0] > RAID_FILE + 1.0).count();
        (hi - lo + RAID_FILE, ranks, first.len(), gaps)
    };
    let (width, ranks, files, gaps) = front(99, 1_552.0, f32::MAX);
    assert!(width <= 200.0 && ranks == RAID_DEEP && files == 20, "99 before a long wall: {width:.0} px broad, {ranks} ranks of {files}");
    assert!(gaps >= 1, "in groups: {gaps} gaps");
    let (width, ranks, ..) = front(1_000, 1_552.0, f32::MAX);
    assert!(width > 1_400.0 && width <= 1_560.0 && ranks >= RAID_DEEP, "a thousand fill it: {width:.0} px broad, {ranks} ranks");
    let (width, ranks, ..) = front(1_000, 1_552.0, 400.0);
    assert!(width <= 408.0 && ranks >= 20, "and stand deep where the ground is narrow: {width:.0} px broad, {ranks} ranks");
    let (width, ranks, files, _) = front(30, 1_000.0, f32::MAX);
    assert!(files == 11 && ranks == 3 && width <= 120.0, "thirty: {files} abreast, {ranks} ranks, {width:.0} px broad");
    let (width, _, files, _) = front(100, 40.0, f32::MAX);
    assert!(files == 20 && width > 150.0, "before a town of one house, still a band and no file: {files} abreast, {width:.0} px");
}

/// The dead keep clear of rock on their way (a play tester, 2026-11-29:
/// "they will no longer hug the walls making them look stupid";
/// siege-plan.md, R1). A crag 200 px long lies across the straight way from
/// the east, 40 px of it south of the line: the way round its south side
/// was a taut string along its face (of a raid of twelve the middle one
/// 5.4 px off the rock and the nearest on it, measured before); now the
/// middle one passes 20 px out and the nearest 9.8.
#[test]
fn a_raid_passes_a_crag_well_clear_of_its_rock() {
    let (west, east, south) = ((C + 900.0) as usize, (C + 1100.0) as usize, (C + 40.0) as usize);
    let mut world = World::blank(SIZE);
    for y in (C - 200.0) as usize..south {
        for x in west..east {
            world.ground[y * SIZE + x] = G_MOUNTAIN;
        }
    }
    let mut game = town_on(world);
    let mut mix = [0u32; 7];
    mix[0] = 12;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    // How far south of the crag's face each stood, each tick it was abreast of it.
    let mut off: Vec<f32> = Vec::new();
    for _ in 0..9_000 {
        game.tick();
        off.extend(game.skeletons.iter().filter(|s| s.x >= west as f32 && s.x < east as f32).map(|s| s.y - south as f32));
        if game.skeletons.iter().all(|s| s.x < west as f32) {
            break;
        }
    }
    assert!(off.len() > 100 && game.skeletons.len() == 12, "all twelve passed the crag: {} sightings", off.len());
    off.sort_by(f32::total_cmp);
    let (nearest, middle) = (off[0], off[off.len() / 2]);
    println!("past the crag: the nearest {nearest:.1} px off its face, the middle one {middle:.1}");
    assert!(middle >= 12.0, "the raid's middle {middle:.1} px off the rock");
    assert!(nearest >= 4.0, "its nearest {nearest:.1} px off the rock");
}

/// A wave of `dead` skeletons risen in the east as raid `raid` and followed
/// till all of them are at the wall or 12,000 ticks are up: where each
/// stood, north to south, when the horn blew (sorted), and how many came
/// to the wall.
fn stood_at_the_horn(game: &mut Game, dead: u32, raid: u32) -> (Vec<f32>, usize) {
    let mut mix = [0u32; 7];
    mix[0] = dead;
    game.raids_sent = raid;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    assert_eq!(game.musters.len(), 1, "one body");
    let mut stood = Vec::new();
    let mut came = std::collections::HashSet::new();
    for _ in 0..12_000 {
        game.tick();
        if stood.is_empty() && game.musters.iter().any(|m| m.storm.is_some()) {
            stood = game.skeletons.iter().map(|s| s.y).collect();
            stood.sort_by(f32::total_cmp);
        }
        came.extend(game.skeletons.iter().filter(|s| s.x < C + R + 16.0).map(|s| s.id));
        if came.len() == dead as usize {
            break;
        }
    }
    assert!(!stood.is_empty(), "the horn blew");
    (stood, came.len())
}

/// The gaps of 28 px and more between neighbours in a sorted row of places.
fn gaps(row: &[f32]) -> Vec<f32> {
    row.windows(2).map(|w| w[1] - w[0]).filter(|&g| g >= 28.0).collect()
}

/// From the fourth raid a front stands in packs (the owner, 2026-11-29: "if
/// it is the same valley spreading them out when the pathts are close would
/// look realy good, from wave 4"; the play tester: "many many atack paths
/// maybe 20-30px apart"; siege-plan.md, R3): `Muster::fronted` with dice
/// lays 300 out as six packs of uneven breadth, two files and more each,
/// with five gaps of 24 to 72 px between them - 60 files and the gaps
/// broad; other dice, another layout; where the ground is 400 px broad
/// the gaps are a third of it at the most and the front fits it; without
/// dice, and with too few for packs, the front is as it ever was.
#[test]
fn a_front_stands_in_packs_with_gaps_between() {
    let walkers: Vec<(u32, DeadKind)> = (0..300).map(|id| (id, DeadKind::Skeleton)).collect();
    // The first rank's places, left to right, and where a new pack begins.
    let front = |n: usize, room: f32, dice: u32| {
        let mut row: Vec<f32> = Muster::fronted(1, &walkers[..n], 1552.0, room, dice).slots.iter().filter(|s| s.2 == 0.0).map(|s| s.1).collect();
        row.sort_by(f32::total_cmp);
        let breaks: Vec<(usize, f32)> = row.windows(2).enumerate().filter(|(_, w)| w[1] - w[0] > RAID_FILE + 0.5).map(|(k, w)| (k + 1, w[1] - w[0] - RAID_FILE)).collect();
        (row, breaks)
    };
    let (row, breaks) = front(300, f32::MAX, 7);
    assert_eq!((row.len(), breaks.len()), (60, 5), "60 abreast in six packs: {breaks:?}");
    assert!(breaks.iter().all(|b| (RAID_PACK_GAP - 0.01..=3.0 * RAID_PACK_GAP + 0.01).contains(&b.1)), "gaps of 24 to 72 px: {breaks:?}");
    let ends: Vec<usize> = std::iter::once(0).chain(breaks.iter().map(|b| b.0)).chain([60]).collect();
    let files: Vec<usize> = ends.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(files.iter().all(|&f| f >= 2) && files.iter().max() > files.iter().min(), "packs of uneven breadth: {files:?}");
    assert_ne!(front(300, f32::MAX, 9).1, breaks, "other dice, another layout");
    // On 400 px of ground: the gaps a third of it at the most, the front on it.
    let (row, breaks) = front(300, 400.0, 7);
    assert!(breaks.len() == 5 && breaks.iter().map(|b| b.1).sum::<f32>() <= 400.0 / 3.0 + 0.5, "the gaps drawn in: {breaks:?}");
    assert!(row[row.len() - 1] - row[0] + RAID_FILE <= 400.0 + RAID_FILE, "the front fits the ground: {:.0} px", row[row.len() - 1] - row[0] + RAID_FILE);
    // No dice, no packs; and thirty are too few for them.
    assert_eq!(front(300, f32::MAX, 0).0, Muster::fronted(1, &walkers, 1552.0, f32::MAX, 0).slots.iter().filter(|s| s.2 == 0.0).map(|s| s.1).collect::<Vec<f32>>());
    assert!(front(300, f32::MAX, 0).1.iter().all(|b| b.1 <= RAID_GROUP_GAP + 0.01), "without dice: the groups' gaps alone");
    assert_eq!(front(30, f32::MAX, 7).0, front(30, f32::MAX, 0).0, "thirty: one bunch");
}

/// And so they stand before the town: 160 as the fourth raid stand at the
/// horn with ground between their packs - a gap of 28 px and more in the
/// row, north to south - and 40 px and more broader than the third
/// raid's 160, which stand with none; every one of them comes to the wall.
#[test]
fn from_the_fourth_raid_a_wave_stands_in_packs_before_the_town() {
    let mut game = town(None);
    let (third, came) = stood_at_the_horn(&mut game, 160, 3);
    assert_eq!((gaps(&third).len(), came), (0, 160), "the third raid: one front, all at the wall");
    let mut game = town(None);
    let (fourth, came) = stood_at_the_horn(&mut game, 160, 4);
    let broad = |row: &[f32]| row[row.len() * 19 / 20] - row[row.len() / 20];
    println!("at the horn: the third raid {:.0} px broad; the fourth {:.0} px, gaps {:?}", broad(&third), broad(&fourth), gaps(&fourth));
    // (Seen north to south only the widest gaps show: the ranks behind a
    // pack stand a little aside of it.)
    assert!(!gaps(&fourth).is_empty(), "ground between the packs: {:?}", gaps(&fourth));
    assert!(broad(&fourth) >= broad(&third) + 40.0, "broader by its gaps: {:.0} px against {:.0}", broad(&fourth), broad(&third));
    assert_eq!(came, 160, "all of them came to the wall");
}

/// Packs between rock: with 400 px of open ground before the wall 300 as
/// the fourth raid stand on it - none on the rock - and all come to the
/// wall.
#[test]
fn packs_between_rock_keep_to_the_ground_there_is() {
    let mut game = town(Some(400.0));
    let (stood, came) = stood_at_the_horn(&mut game, 300, 4);
    println!("between rock 400 px apart: from {:.0} to {:.0}, gaps {:?}", stood[0], stood[stood.len() - 1], gaps(&stood));
    assert!(stood.iter().all(|y| (y - C).abs() <= 200.0 + RAID_FILE), "on the open ground: {:.0} to {:.0}", stood[0], stood[stood.len() - 1]);
    assert_eq!(came, 300, "all of them came to the wall");
}

/// Ragged, not drilled (siege-plan.md, F): gathered before the town a raid
/// stands in ranks but not on a ruler - of 300 at the horn, the sixty
/// nearest the wall (its first rank) are not all the same distance from
/// it: 1.5 px and more from their own middle, in the mean (0.6 on the
/// ruler it was, measured before). It is as broad as it was.
#[test]
fn a_raid_gathered_is_ragged_not_on_a_ruler() {
    let mut game = town(None);
    let mut mix = [0u32; 7];
    mix[0] = 300;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    for _ in 0..9_000 {
        game.tick();
        if game.musters.first().is_some_and(|m| m.storm.is_some()) {
            break;
        }
    }
    assert!(game.musters.first().is_some_and(|m| m.storm.is_some()), "the horn blew");
    let mut first: Vec<f32> = game.skeletons.iter().map(|s| s.x).collect();
    first.sort_by(f32::total_cmp);
    first.truncate(60);
    let middle = first.iter().sum::<f32>() / first.len() as f32;
    let uneven = first.iter().map(|x| (x - middle).abs()).sum::<f32>() / first.len() as f32;
    let (_, broad, ..) = shape(&game);
    println!("at the horn: the first rank {uneven:.2} px uneven, the raid {broad:.0} px broad");
    assert!(uneven >= 1.5, "not on a ruler: {uneven:.2} px");
    assert!((420.0..=560.0).contains(&broad), "as broad as it was: {broad:.0} px");
}

/// On the march the dead keep a wide berth from rock and lakes (the owner,
/// 2026-12-01: "it would be better if they walked in the forest, even if it
/// is slower, keeping away from the mountain should be promoted ... so the
/// army does not scrape the walls"; `nav::wide`): on the S valley
/// (`headless::s_valley_town` - one whole S, two lakes against its north
/// wall and one against its south, an 80 px gorge near the way in) a raid
/// of 300 marches from the east edge to the town, the whole map in sight.
/// Of those that walked the valley out of the gorge, at most a few ever
/// stood within 6 px of rock or a lake (none; 207 of 300 before); and
/// every one came through the gorge.
#[test]
fn a_raid_keeps_a_wide_berth_from_rock_and_lakes() {
    let mut game = ashenfort::headless::s_valley_town(false);
    let size = game.world.size as f32;
    (game.view, game.lod) = (Some(ashenfort::sim::View::of(size / 2.0, size / 2.0, size, size, 1)), true);
    let mut mix = [0u32; 7];
    mix[0] = 300;
    game.spawn_wave(RaidMix::of(mix), Side::East).unwrap();
    // (Rock or deep water within 6 px, any way round.)
    let near = |game: &Game, x: f32, y: f32| {
        (-6i32..=6).flat_map(|dy| (-6i32..=6).map(move |dx| (dx, dy))).filter(|&(dx, dy)| dx * dx + dy * dy <= 36).any(|(dx, dy)| {
            let (px, py) = (x as i32 + dx, y as i32 + dy);
            game.world.inside(px, py) && matches!(game.world.ground[game.world.idx(px as usize, py as usize)], G_MOUNTAIN | G_DEEP)
        })
    };
    let mut touched = std::collections::HashSet::new();
    for _ in 0..14_000 {
        game.tick();
        // (In the valley between the basin and the gorge's mouth.)
        for s in game.skeletons.iter().filter(|s| s.x > 2_150.0 && s.x < 3_700.0) {
            if near(&game, s.x, s.y) {
                touched.insert(s.id);
            }
        }
        if game.musters.iter().any(|m| m.halted.is_some()) {
            break;
        }
    }
    let behind = game.skeletons.iter().filter(|s| s.x > 3_700.0).count();
    println!("{} of 300 touched rock or a lake; {behind} still east of the gorge", touched.len());
    assert!(game.musters.iter().any(|m| m.halted.is_some()), "the raid came to the town and halted");
    assert_eq!(behind, 0, "all came through the gorge");
    assert!(touched.len() <= 6, "{} of 300 touched rock or a lake on the march", touched.len());
}

