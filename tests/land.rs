//! The land as generated: the old roads lead from the start out to the map's
//! edges, and the mountains wall off little of it.

use ashenfort::config::{RAID_SMALL_WAY, RAID_WAYS_APART};
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::world::*;

/// The 4 px cells reachable from the start, a cell open where `open` says of
/// its middle pixel.
fn reach(w: &World, open: impl Fn(usize) -> bool) -> Vec<bool> {
    const CELL: usize = 4;
    let n = w.size / CELL;
    let mid = |c: usize| w.idx((c % n) * CELL + CELL / 2, (c / n) * CELL + CELL / 2);
    let start = (w.start().1 as usize / CELL) * n + w.start().0 as usize / CELL;
    let mut seen = vec![false; n * n];
    let mut queue = std::collections::VecDeque::from([start]);
    seen[start] = true;
    while let Some(c) = queue.pop_front() {
        let (x, y) = (c % n, c / n);
        for k in [(x > 0).then(|| c - 1), (x + 1 < n).then(|| c + 1), (y > 0).then(|| c - n), (y + 1 < n).then(|| c + n)].into_iter().flatten() {
            if !seen[k] && open(mid(k)) {
                seen[k] = true;
                queue.push_back(k);
            }
        }
    }
    seen
}

/// On every kind of map, every old road's gate can be walked to from the
/// start (over its old bridges); and were all water crossed, the mountains
/// would cut off under 5 % of the land - they break into ranges with passes.
#[test]
fn the_land_hangs_together() {
    for (seed, kind) in MAP_KINDS.iter().enumerate() {
        let seed = seed as u64 + 1;
        let w = World::generate_as(8192, seed, kind);
        let walk = reach(&w, |i| passable(w.ground[i]) || is_bridge(w.cover[i]));
        for road in 0..w.roads() {
            let (gx, gy) = w.gate(road);
            let near = (-3i32..=3).flat_map(|dy| (-3i32..=3).map(move |dx| (dx, dy))).any(|(dx, dy)| {
                let (cx, cy) = (gx as i32 / 4 + dx, gy as i32 / 4 + dy);
                cx >= 0 && cy >= 0 && (cx as usize) < w.size / 4 && (cy as usize) < w.size / 4 && walk[cy as usize * (w.size / 4) + cx as usize]
            });
            assert!(near, "seed {seed}: the gate of old road {road} at ({gx:.0}, {gy:.0}) cannot be walked to from the start");
        }
        let land = |i: usize| w.ground[i] != G_MOUNTAIN && w.ground[i] != G_SEA;
        let dry = reach(&w, land);
        let cells = w.size / 4;
        let all = (0..cells * cells).filter(|&c| land(w.idx((c % cells) * 4 + 2, (c / cells) * 4 + 2))).count();
        let cut_off = 1.0 - dry.iter().filter(|&&s| s).count() as f32 / all as f32;
        let mountain = w.ground.iter().filter(|&&g| g == G_MOUNTAIN).count() as f32 / w.ground.len() as f32;
        eprintln!("{} (seed {seed}): mountains {:.1}% of the map, {:.2}% of the land cut off by them", kind.name, mountain * 100.0, cut_off * 100.0);
        assert!(cut_off < 0.05, "seed {seed}: {:.1}% of the land is walled off by mountains", cut_off * 100.0);
        assert!(mountain < 0.20, "seed {seed}: mountains cover {:.1}% of the map", mountain * 100.0);
    }
}

/// The fjord coast (on the kinds of map with a sea): the sea along the south
/// or west edge, its fjords ending in a point well away from the start, and
/// the sea a small part of the map.
#[test]
fn the_fjords_end_away_from_the_start() {
    for (seed, kind) in MAP_KINDS.iter().filter(|k| k.fjords.is_some()).flat_map(|k| [(1, k), (2, k)]) {
        let w = World::generate_as(8192, seed, kind);
        assert!(!w.fjord_heads.is_empty(), "seed {seed}: no fjord");
        let half = w.size as f32 / 2.0;
        let (mut sea, mut nearest) = (0usize, f32::MAX);
        for y in (0..w.size).step_by(2) {
            for x in (0..w.size).step_by(2) {
                if w.ground[w.idx(x, y)] == G_SEA {
                    sea += 1;
                    nearest = nearest.min((x as f32 - half).hypot(y as f32 - half));
                }
            }
        }
        let share = sea as f32 / ((w.size / 2) * (w.size / 2)) as f32;
        eprintln!("seed {seed}: {} fjords, sea {:.1}% of the map, nearest {nearest:.0} px from the start", w.fjord_heads.len(), share * 100.0);
        assert!(share < 0.15, "seed {seed}: the sea is {:.1}% of the map", share * 100.0);
        assert!(nearest > 1000.0, "seed {seed}: the sea comes within {nearest:.0} px of the start");
        assert_eq!(w.roads(), 3, "seed {seed}: no old road from the sea");
    }
}

/// Streams: the thin tops below the mountains can be waded - everyone can
/// walk a stream's shallow stretch - and each wadeable stretch is short (two
/// may meet where streams join, so up to about twice the 150 px cap).
#[test]
fn streams_are_wadeable_only_at_their_thin_tops() {
    assert!(passable(G_DITCH) && pace(G_DITCH) > 0.0, "a shallow stream can be waded");
    let mut stretches = 0;
    for kind in MAP_KINDS.iter().filter(|k| k.fjords.is_none()) {
        let (seed, w) = (1, World::generate_as(8192, 1, kind));
        let n = w.size;
        let mut seen = vec![false; n * n];
        for start in 0..n * n {
            if seen[start] || w.ground[start] != G_DITCH {
                continue;
            }
            seen[start] = true;
            let (mut queue, mut k) = (vec![start], 0);
            let (mut lo, mut hi) = ((start % n, start / n), (start % n, start / n));
            while k < queue.len() {
                let i = queue[k];
                k += 1;
                let (x, y) = (i % n, i / n);
                lo = (lo.0.min(x), lo.1.min(y));
                hi = (hi.0.max(x), hi.1.max(y));
                for j in [(x > 0).then(|| i - 1), (x + 1 < n).then(|| i + 1), (y > 0).then(|| i - n), (y + 1 < n).then(|| i + n)].into_iter().flatten() {
                    if !seen[j] && w.ground[j] == G_DITCH {
                        seen[j] = true;
                        queue.push(j);
                    }
                }
            }
            let span = ((hi.0 - lo.0) as f32).hypot((hi.1 - lo.1) as f32);
            assert!(span < 340.0, "seed {seed}: a wadeable stretch {span:.0} px across at ({}, {})", lo.0, lo.1);
            stretches += 1;
        }
    }
    eprintln!("{stretches} wadeable stretches on two maps");
    assert!(stretches > 0, "no stream can be waded anywhere");
}

/// The walled maps: every way in - each old road's gate, and each of the
/// dead's ways - can be walked to from the start, and the ranges cut off
/// under 5 % of the land. The valley has its ranges along the north and the
/// south, one old road from the west and the dead's way from the east; the
/// passes have three or four ways in, an old road and the dead by each, and
/// ranges along more than half of the map's edge.
#[test]
fn walled_maps_keep_their_ways_in() {
    for (layout, size, seed) in [(Layout::Valley, 4096, 1), (Layout::Valley, 4096, 2), (Layout::Valley, 8192, 3), (Layout::Passes, 4096, 1), (Layout::Passes, 4096, 5), (Layout::Passes, 4096, 6), (Layout::Passes, 8192, 3)] {
        let w = World::generate_laid(size, seed, MapKind::of(seed), layout);
        let what = format!("{} {size}, seed {seed}", layout.name());
        let n = w.size as f32;
        assert!(w.fjord_heads.is_empty() && !w.ground.contains(&G_SEA), "{what}: no sea on a walled map");
        let walk = reach(&w, |i| passable(w.ground[i]) || is_bridge(w.cover[i]));
        let near = |(gx, gy): (f32, f32)| {
            (-3i32..=3).flat_map(|dy| (-3i32..=3).map(move |dx| (dx, dy))).any(|(dx, dy)| {
                let (cx, cy) = (gx as i32 / 4 + dx, gy as i32 / 4 + dy);
                cx >= 0 && cy >= 0 && (cx as usize) < w.size / 4 && (cy as usize) < w.size / 4 && walk[cy as usize * (w.size / 4) + cx as usize]
            })
        };
        // (A valley's side gorges often hold a stream the living cannot
        // cross: `a_valley_has_side_gorges_beside_its_mouth` walks them as the dead.)
        let gorge = |k: usize| w.raid_gorge.get(k).copied().unwrap_or(false);
        for &way in w.gates.iter().chain(w.raid_ways.iter().enumerate().filter(|&(k, _)| !gorge(k)).map(|(_, way)| way)) {
            assert!(near(way), "{what}: the way in at {way:?} cannot be walked to from the start");
        }
        let land = |i: usize| w.ground[i] != G_MOUNTAIN;
        let dry = reach(&w, land);
        let cells = w.size / 4;
        let all = (0..cells * cells).filter(|&c| land(w.idx((c % cells) * 4 + 2, (c / cells) * 4 + 2))).count();
        let cut_off = 1.0 - dry.iter().filter(|&&s| s).count() as f32 / all as f32;
        // How much of each side of the map a range stands along, a little way in.
        let in_from = (n * 0.03) as usize;
        let closed: Vec<f32> = (0..4)
            .map(|side| {
                let at = |a: usize| match side {
                    0 => (a, in_from),
                    1 => (a, w.size - 1 - in_from),
                    2 => (in_from, a),
                    _ => (w.size - 1 - in_from, a),
                };
                (0..w.size).filter(|&a| w.ground[w.idx(at(a).0, at(a).1)] == G_MOUNTAIN).count() as f32 / n
            })
            .collect();
        let round = closed.iter().sum::<f32>() / 4.0;
        let mountain = w.ground.iter().filter(|&&g| g == G_MOUNTAIN).count() as f32 / w.ground.len() as f32;
        eprintln!("{what} ({}): mountains {:.1}% of the map, {} roads, {} ways for the dead, {:.2}% cut off, closed north {:.0}% south {:.0}% west {:.0}% east {:.0}%, {:.0}% all round", w.kind, mountain * 100.0, w.gates.len(), w.raid_ways.len(), cut_off * 100.0, closed[0] * 100.0, closed[1] * 100.0, closed[2] * 100.0, closed[3] * 100.0, round * 100.0);
        // (A valley's ranges hold bays shut in on every side, as the owner's picture has them.)
        assert!(cut_off < if layout == Layout::Valley { 0.15 } else { 0.05 }, "{what}: {:.1}% of the land is walled off by mountains", cut_off * 100.0);
        match layout {
            Layout::Valley => {
                assert_eq!(w.gates.len(), 1, "{what}: one old road");
                assert!((3..=4).contains(&w.raid_ways.len()), "{what}: the mouth and two or three gorges for the dead, not {}", w.raid_ways.len());
                assert!(w.gates[0].0 < 10.0, "{what}: the old road comes in from the west");
                assert!(w.raid_ways.iter().all(|way| way.0 > n * 0.75), "{what}: the dead come in from the east only");
                assert!(closed[0].max(closed[1]) > 0.9 && closed[0].min(closed[1]) > 0.8, "{what}: ranges along the north and the south, one with a gorge through it");
                assert!(closed[2] < 0.7, "{what}: open to the west");
                // (The side gorges cut the east range and the ranges behind
                // it: seed 1's two took it from 61% to 41% closed, 48% to 39%
                // mountain - dokumentation/valley-ways-plan.md.)
                assert!((0.3..0.95).contains(&closed[3]), "{what}: a range along the east, open for half the valley's breadth and the gorges at most");
                assert!((0.35..0.7).contains(&mountain), "{what}: the ranges fill {:.0}% of the map", mountain * 100.0);
                assert!((w.start().0 - n * 0.35).abs() < 1.0, "{what}: the start lies west of the middle");
            }
            Layout::Passes => {
                assert!((3..=4).contains(&w.gates.len()), "{what}: three or four ways in, not {}", w.gates.len());
                assert_eq!(w.gates, w.raid_ways, "{what}: an old road and the dead by every way in");
                assert!(w.raid_ways.windows(2).all(|p| p[0].0 >= p[1].0), "{what}: the dead's first way is the eastmost");
                assert!((0.5..=0.7).contains(&round), "{what}: ranges along {:.0}% of the map's edge", round * 100.0);
            }
            Layout::Open => {}
        }
    }
}

/// Round the start a steppe, room for a small town (the owner, 2026-11-26):
/// on open land and in a valley, no tree's crown within 160 px of the start
/// (200 px, its edge ragged by up to 40), and forest again further out.
#[test]
fn the_start_is_a_steppe() {
    for layout in [Layout::Open, Layout::Valley] {
        let w = World::generate_laid(2048, 1, &MAP_KINDS[0], layout);
        let (sx, sy) = w.start();
        let crowns = |from: f32, to: f32| {
            let mut n = 0;
            for y in (sy - to) as i32..(sy + to) as i32 {
                for x in (sx - to) as i32..(sx + to) as i32 {
                    let d = (x as f32 + 0.5 - sx).hypot(y as f32 + 0.5 - sy);
                    if d >= from && d < to && w.inside(x, y) && w.canopy[w.idx(x as usize, y as usize)] > 0 {
                        n += 1;
                    }
                }
            }
            n
        };
        assert_eq!(crowns(0.0, 160.0), 0, "{layout:?}: no tree within 160 px of the start");
        assert!(crowns(300.0, 600.0) > 0, "{layout:?}: forest further out");
    }
}

/// No stone node in the opening the first town stands in (the owner,
/// 2026-11-29: the coal and iron outcrops by the start, plain rock where
/// they are no node of their own, had put a quarry's spot in it on 8 maps
/// of 18) - and stone still within the villagers' reach of the start.
#[test]
fn no_quarry_in_the_starting_opening() {
    for layout in LAYOUTS {
        for seed in 1..=3u64 {
            let mut w = World::generate_laid(4096, seed, MapKind::of(seed), layout);
            w.find_nodes();
            let (sx, sy) = w.start();
            let nearest = w.nodes.iter().filter(|n| n.2 == G_ROCK).map(|n| (n.0 - sx).hypot(n.1 - sy)).fold(f32::MAX, f32::min);
            assert!(nearest > START_OPENING, "{} seed {seed}: a stone node {nearest:.0} px from the start, in the opening", layout.name());
            assert!(nearest < ashenfort::config::MINE_SEARCH, "{} seed {seed}: the nearest stone node is {nearest:.0} px from the start, out of reach", layout.name());
            // Sulphur pits (black powder; the owner, 2026-11-30: "fewer,
            // like half or a third of coal sites"): two fifths as many as
            // the coal nodes, and one at least - none on another node.
            let count = |ore: u8| w.nodes.iter().filter(|n| n.2 == ore).count();
            let (coal, pits) = (count(ashenfort::world::G_COAL), count(ashenfort::world::ORE_SULPHUR));
            assert!(!ashenfort::config::BLACK_POWDER || pits >= 1 && pits * 3 >= coal.max(3) - 2 && pits * 2 <= coal.max(2) + 1, "{} seed {seed}: {pits} sulphur pits to {coal} coal nodes", layout.name());
            for &(x, y, _) in w.nodes.iter().filter(|n| n.2 == ashenfort::world::ORE_SULPHUR) {
                let near = w.nodes.iter().filter(|n| n.2 != ashenfort::world::ORE_SULPHUR).map(|n| (n.0 - x).hypot(n.1 - y)).fold(f32::MAX, f32::min);
                assert!(near >= ashenfort::config::SULPHUR_CLEAR, "{} seed {seed}: a sulphur pit {near:.0} px from another node", layout.name());
            }
            // Crystal veins (magic; magic-plan.md): a quarter as many as the
            // iron nodes, one at least, none on another node nor in the
            // opening.
            let (iron, veins) = (count(ashenfort::world::G_IRON), count(ashenfort::world::ORE_CRYSTAL));
            assert!(!ashenfort::config::MAGIC || veins >= 1 && veins <= (iron as f32 * ashenfort::config::CRYSTAL_SHARE).round().max(1.0) as usize, "{} seed {seed}: {veins} crystal veins to {iron} iron nodes", layout.name());
            for &(x, y, _) in w.nodes.iter().filter(|n| n.2 == ashenfort::world::ORE_CRYSTAL) {
                let near = w.nodes.iter().filter(|n| n.2 != ashenfort::world::ORE_CRYSTAL).map(|n| (n.0 - x).hypot(n.1 - y)).fold(f32::MAX, f32::min);
                assert!(near >= ashenfort::config::SULPHUR_CLEAR, "{} seed {seed}: a crystal vein {near:.0} px from another node", layout.name());
                assert!((x - sx).hypot(y - sy) > START_OPENING, "{} seed {seed}: a crystal vein in the opening", layout.name());
            }
            // Every pit and vein takes its quarry, turned any way and
            // flipped or not (the owner, 2026-12-01: two crystal veins of
            // seven on mountain and a stream, never to be built on).
            for &(x, y, ore) in w.nodes.iter().filter(|n| n.2 == ORE_SULPHUR || n.2 == ORE_CRYSTAL) {
                let kind = if ore == ORE_CRYSTAL { Kind::CrystalMine } else { Kind::SulphurMine };
                for (dx, dy) in [(1.0, 0.0), (0.6, 0.8), (0.0, 1.0), (-0.8, 0.6), (-1.0, 0.0), (-0.6, -0.8), (0.0, -1.0), (0.8, -0.6)] {
                    for mirror in [false, true] {
                        let fits = Pose { mirror, span: 0, kind, x, y, dx, dy }.can_place_over(&w, &[], false, &[]);
                        assert!(fits.is_ok(), "{} seed {seed}: a {kind:?} at ({x:.0}, {y:.0}) turned ({dx}, {dy}): {fits:?}", layout.name());
                    }
                }
            }
        }
    }
}

/// A node shows as cracks in the ground with nothing in hand, the same
/// every time; a building over it hides them.
#[test]
fn a_node_cracks_the_ground() {
    use ashenfort::render::{Camera, Frame, Renderer};
    let mut game = ashenfort::sim::Game::with_world(World::blank(256), 1);
    let picture = |game: &ashenfort::sim::Game| {
        let mut frame = Frame::new(96, 96);
        Renderer::new().render(game, &Camera { x: 128.0, y: 128.0, zoom: 1 }, &mut frame, 0.0);
        frame.px
    };
    let differ = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    let bare = picture(&game);
    assert_eq!(differ(&bare, &picture(&game)), 0, "the same land drawn twice differs");
    game.world.nodes.push((128.0, 128.0, G_ROCK));
    let cracked = picture(&game);
    assert!(differ(&bare, &cracked) > 60, "a node left {} pixels of cracks", differ(&bare, &cracked));
    assert_eq!(differ(&cracked, &picture(&game)), 0, "a node's cracks differ from one frame to the next");
    // Under a building's floor: nothing of them.
    for y in 90..166 {
        for x in 90..166 {
            let i = game.world.idx(x, y);
            game.world.cover[i] = C_BUILDING;
        }
    }
    let built = picture(&game);
    game.world.nodes.clear();
    assert_eq!(differ(&built, &picture(&game)), 0, "cracks show through a building");
}

/// A valley's side gorges (dokumentation/valley-ways-plan.md; the owner,
/// 2026-11-30): one or two beside the mouth, on the east edge, the mouth
/// first among the dead's ways; each opening apart from the mouth's, with
/// mountain between them at the edge; each walked to from the start; and
/// each as narrow as a small way (`RAID_SMALL_WAY`). The last of them through
/// the north or the south edge, at its east end (the owner, 2026-12-03):
/// both among these maps.
#[test]
fn a_valley_has_side_gorges_beside_its_mouth() {
    let mut sides = [0, 0];
    for (size, seed) in [(4096, 1), (4096, 2), (4096, 3), (4096, 4), (4096, 5), (8192, 3)] {
        let w = World::generate_laid(size, seed, MapKind::of(seed), Layout::Valley);
        let what = format!("valley {size}, seed {seed}");
        let n = w.size as f32;
        let last = w.raid_ways.len() - 1;
        assert_eq!(w.raid_gorge.len(), w.raid_ways.len(), "{what}");
        assert!(!w.raid_gorge[0] && w.raid_gorge[1..].iter().all(|&g| g), "{what}: the mouth first, then the gorges: {:?}", w.raid_gorge);
        let all: f32 = w.raid_sizes.iter().sum();
        // (As the dead go: they wade the stream a gorge often holds.)
        let walk = reach(&w, |i| passable(w.ground[i]) || w.ground[i] == G_WATER || is_bridge(w.cover[i]));
        let walked = |x: f32, y: f32| walk[(y as usize / 4) * (w.size / 4) + x as usize / 4];
        let mouth = w.raid_ways[0];
        for (k, &way) in w.raid_ways.iter().enumerate().skip(1) {
            assert!(w.raid_sizes[k] < RAID_SMALL_WAY * all, "{what}: gorge {k} is {:.0} px of {all:.0}", w.raid_sizes[k]);
            let half = w.raid_sizes[k] / 2.0;
            let across = |j: usize| -half + 8.0 * j as f32;
            let steps = 0..=(2.0 * half / 8.0) as usize;
            if k == last {
                let north = way.1 < n / 2.0;
                sides[north as usize] += 1;
                assert!(way.0 > n * 0.75 && way.1.min(n - way.1) < 10.0, "{what}: the last gorge at {way:?}, not through the north or south edge in the east");
                let y = if north { 40.0 } else { n - 40.0 };
                assert!(steps.clone().any(|j| walked(way.0 + across(j), y)), "{what}: the gorge at {way:?} cannot be walked to from the start");
                continue;
            }
            assert!((way.1 - mouth.1).abs() >= RAID_WAYS_APART, "{what}: gorge {k} at {way:?}, the mouth at {mouth:?}");
            // Along the edge, 40 px in, from the mouth's middle to the gorge's.
            let x = n - 40.0;
            let (lo, hi) = (mouth.1.min(way.1) as usize, mouth.1.max(way.1) as usize);
            let rock = (lo..hi).step_by(4).any(|y| w.ground[w.idx(x as usize, y)] == G_MOUNTAIN);
            assert!(rock, "{what}: no mountain between the mouth and gorge {k} at the edge");
            let open = steps.clone().any(|j| walked(x, way.1 + across(j)));
            assert!(open, "{what}: gorge {k}'s opening at {way:?} cannot be walked to from the start");
        }
    }
    assert!(sides[0] > 0 && sides[1] > 0, "south {}, north {}: both sides", sides[0], sides[1]);
}

/// The home hills (the owner, 2026-12-02: one of each mine "closer to the
/// player spawn area, but not directly in his spawn area", and no
/// resources within 100 px of the map's edge): on every layout and map
/// size a node of each of the five ores out of the opening and within the
/// villagers' mine search of the start, a mine of its kind placed on each;
/// and no node within NODE_EDGE of the edge. (One seed a size since
/// 2026-12-07, the owner's, for a quicker test run - seven till then: lake
/// land, plains and the fjord coast, as the seven had.)
#[test]
fn every_ore_on_the_home_hills() {
    use ashenfort::config::{HOME_ROCK, MAP_SIZES, MINE_SEARCH, NODE_EDGE};
    use ashenfort::sim::{Game, Setup};
    let mines = [(Kind::Mine, G_ROCK), (Kind::CoalMine, G_COAL), (Kind::IronMine, G_IRON), (Kind::SulphurMine, ORE_SULPHUR), (Kind::CrystalMine, ORE_CRYSTAL)];
    for (size, seeds) in [(MAP_SIZES[0], 1..=1u64), (MAP_SIZES[1], 5..=5), (MAP_SIZES[2], 7..=7)] {
        for layout in LAYOUTS {
            for seed in seeds.clone() {
                let mut game = Game::start(&Setup { layout, size, seed, wave_later: 0 });
                // (The iron's guard cleared: `tests/lairs.rs`.)
                game.lairs.clear();
                let (sx, sy) = game.world.start();
                let n = size as f32;
                let at = format!("{} {size} seed {seed}", layout.name());
                game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: sx, y: sy, dx: 0.0, dy: 1.0 }).unwrap_or_else(|e| panic!("{at}: no town hall at the start: {e}"));
                for &(x, y, _) in &game.world.nodes {
                    assert!(x.min(y).min(n - x).min(n - y) >= NODE_EDGE, "{at}: a node at ({x:.0}, {y:.0}), by the edge");
                    assert!((x - sx).hypot(y - sy) > START_OPENING, "{at}: a node at ({x:.0}, {y:.0}), in the opening");
                }
                // Nothing but their own nodes on the home hills' rock.
                let home = &game.world.home;
                assert_eq!(home.len(), 5, "{at}: the home hills");
                for q in game.world.nodes.iter().filter(|q| !home.contains(q)) {
                    assert!(home.iter().all(|h| (h.0 - q.0).hypot(h.1 - q.1) > HOME_ROCK), "{at}: a node at ({:.0}, {:.0}), on the home hills", q.0, q.1);
                }
                for (kind, ore) in mines {
                    let &(x, y, _) = game.world.nodes.iter().filter(|q| q.2 == ore).min_by(|a, b| (a.0 - sx).hypot(a.1 - sy).total_cmp(&(b.0 - sx).hypot(b.1 - sy))).unwrap_or_else(|| panic!("{at}: no {kind:?} node"));
                    let d = (x - sx).hypot(y - sy);
                    assert!(d < MINE_SEARCH, "{at}: the nearest {kind:?} node {d:.0} px from the start");
                    let tries: Vec<_> = [(1.0f32, 0.0f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)].into_iter().map(|(dx, dy)| game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx, dy })).collect();
                    let placed = tries.iter().any(|t| t.is_ok());
                    assert!(placed, "{at}: no {kind:?} placed on its node at ({x:.0}, {y:.0}), {d:.0} px out: {tries:?}");
                }
            }
        }
    }
}
