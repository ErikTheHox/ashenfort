//! The land as generated: the old roads lead from the start out to the map's
//! edges, and the mountains wall off little of it.

use final_defense::world::*;

/// The 4 px cells reachable from the start, a cell open where `open` says of
/// its middle pixel.
fn reach(w: &World, open: impl Fn(usize) -> bool) -> Vec<bool> {
    const CELL: usize = 4;
    let n = w.size / CELL;
    let mid = |c: usize| w.idx((c % n) * CELL + CELL / 2, (c / n) * CELL + CELL / 2);
    let start = (n / 2) * n + n / 2;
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
        assert!(mountain < 0.10, "seed {seed}: mountains cover {:.1}% of the map", mountain * 100.0);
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
