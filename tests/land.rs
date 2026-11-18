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

/// Every old road's gate can be walked to from the start (over its old
/// bridges); and were all water crossed, the mountains would cut off
/// under 5 % of the land - they break into ranges with passes.
#[test]
fn the_land_hangs_together() {
    for seed in 1..=3 {
        let w = World::generate(8192, seed);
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
        eprintln!("seed {seed}: mountains {:.1}% of the map, {:.2}% of the land cut off by them", mountain * 100.0, cut_off * 100.0);
        assert!(cut_off < 0.05, "seed {seed}: {:.1}% of the land is walled off by mountains", cut_off * 100.0);
        assert!(mountain < 0.10, "seed {seed}: mountains cover {:.1}% of the map", mountain * 100.0);
    }
}
