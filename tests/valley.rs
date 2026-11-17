//! The valley the game starts in: mountains round three sides, the sea along
//! the fourth, and only its three ways in to wall.

use final_defense::world::*;

/// Can one walk from the start to land well out beyond the range, with the
/// ways in walled where `walled` says? Over 4 px cells, a cell open if its
/// middle can be walked (or bridged).
fn way_out(w: &World, walled: &[bool]) -> bool {
    const CELL: usize = 4;
    let n = w.size / CELL;
    let centre = w.size as f32 / 2.0;
    let open = |c: usize| {
        let (x, y) = ((c % n) * CELL + CELL / 2, (c / n) * CELL + CELL / 2);
        let i = w.idx(x, y);
        let shut = w.ways_in.iter().zip(walled).any(|(&((mx, my), _), &wall)| wall && (mx - x as f32).hypot(my - y as f32) < 250.0);
        !shut && (passable(w.ground[i]) || is_bridge(w.cover[i]))
    };
    let start = (n / 2) * n + n / 2;
    let mut seen = vec![false; n * n];
    let mut queue = std::collections::VecDeque::from([start]);
    seen[start] = true;
    while let Some(c) = queue.pop_front() {
        let (x, y) = ((c % n) as i32, (c / n) as i32);
        if ((x as f32 + 0.5) * CELL as f32 - centre).hypot((y as f32 + 0.5) * CELL as f32 - centre) > 2600.0 {
            return true;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= n as i32 || ny >= n as i32 {
                continue;
            }
            let k = ny as usize * n + nx as usize;
            if !seen[k] && open(k) {
                seen[k] = true;
                queue.push_back(k);
            }
        }
    }
    false
}

/// Wall the three ways in and the valley is shut; leave any one open and
/// there is a way out. The mountains take little of the map.
#[test]
fn the_valley_has_three_ways_in() {
    for seed in 1..=3 {
        let w = World::generate(8192, seed);
        assert_eq!(w.ways_in.len(), 3, "seed {seed}: three ways in");
        assert!(!way_out(&w, &[true; 3]), "seed {seed}: walled at its three ways in, the valley should be shut");
        for k in 0..3 {
            let mut walled = [true; 3];
            walled[k] = false;
            assert!(way_out(&w, &walled), "seed {seed}: way in {k} should be open");
        }
        let mountain = w.ground.iter().filter(|&&g| g == G_MOUNTAIN).count() as f32 / w.ground.len() as f32;
        // (The range is the same size on any map: on the full 16384 map this is about 1.3%.)
        assert!(mountain < 0.08, "seed {seed}: mountains cover {:.1}% of the map", mountain * 100.0);
    }
}
