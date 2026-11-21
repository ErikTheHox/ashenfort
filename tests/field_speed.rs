//! How long a map-wide flow field takes on a 4,096-cell grid (the 16,384 px
//! map's) - run by hand: `cargo test --release --test field_speed -- --ignored --nocapture`.
//! Also checks a field against a copy of the plain Dijkstra kept here, so a
//! faster build never changes a single direction.

use final_defense::sim::nav::{build_field, DIRS, DIR_GOAL, DIR_NONE};

fn grid(n: usize) -> Vec<u8> {
    // Costs 4 to 40, a road or two, lakes and walls of 0.
    let mut s = 0x9E37_79B9u32;
    let mut cost = vec![0u8; n * n];
    for y in 0..n {
        for x in 0..n {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let lake = ((x / 97) * 31 + (y / 89) * 17) % 23 == 0;
            let wall = x % 211 == 0 && y % 13 != 0;
            cost[y * n + x] = if lake || wall { 0 } else if y % 300 == 7 { 4 } else { 4 + (s % 37) as u8 };
        }
    }
    cost
}

/// The field as built before 2026-11-21: Dijkstra with a bucket queue, the
/// cell's place worked out by division.
fn reference(cost: &[u8], n: usize, goal: (usize, usize), radius: Option<usize>) -> Vec<u8> {
    let (x0, y0, x1, y1) = match radius {
        Some(r) => (goal.0.saturating_sub(r), goal.1.saturating_sub(r), (goal.0 + r + 1).min(n), (goal.1 + r + 1).min(n)),
        None => (0, 0, n, n),
    };
    let (w, h) = (x1 - x0, y1 - y0);
    let mut dir = vec![DIR_NONE; w * h];
    if cost[goal.1 * n + goal.0] == 0 {
        return dir;
    }
    const BUCKETS: usize = 4096;
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); BUCKETS];
    let mut dist = vec![u32::MAX; w * h];
    let g = (goal.1 - y0) * w + (goal.0 - x0);
    dist[g] = 0;
    dir[g] = DIR_GOAL;
    buckets[0].push(g as u32);
    let (mut queued, mut d) = (1usize, 0u32);
    while queued > 0 {
        let slot = d as usize & (BUCKETS - 1);
        let mut items = std::mem::take(&mut buckets[slot]);
        for &item in &items {
            queued -= 1;
            let i = item as usize;
            if dist[i] != d {
                continue;
            }
            let (lx, ly) = (i % w, i / w);
            let (gx, gy) = (lx + x0, ly + y0);
            let c0 = cost[gy * n + gx] as u32;
            for (k, &(dx, dy)) in DIRS.iter().enumerate() {
                let (nx, ny) = (lx as i32 + dx, ly as i32 + dy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let (ngx, ngy) = (nx as usize + x0, ny as usize + y0);
                let c1 = cost[ngy * n + ngx] as u32;
                if c1 == 0 {
                    continue;
                }
                let diagonal = dx != 0 && dy != 0;
                if diagonal && (cost[gy * n + ngx] == 0 || cost[ngy * n + gx] == 0) {
                    continue;
                }
                let nd = d + (c0 + c1) * if diagonal { 7 } else { 5 };
                let j = ny as usize * w + nx as usize;
                if nd < dist[j] {
                    dist[j] = nd;
                    dir[j] = ((k + 4) % 8) as u8;
                    buckets[nd as usize & (BUCKETS - 1)].push(j as u32);
                    queued += 1;
                }
            }
        }
        items.clear();
        buckets[slot] = items;
        d += 1;
    }
    dir
}

/// A field is the same, direction for direction, as the plain build: map-wide,
/// and in windows at the edge and in the middle.
#[test]
fn a_field_is_the_same_as_the_plain_build() {
    let n = 600;
    let cost = grid(n);
    for (goal, radius) in [((300, 301), None), ((5, 590), Some(144)), ((300, 300), Some(144)), ((420, 100), Some(50))] {
        let f = build_field(&cost, n, goal, radius);
        let want = reference(&cost, n, goal, radius);
        let off = f.dir.iter().zip(&want).filter(|(a, b)| a != b).count();
        assert!(f.dir.len() == want.len() && off == 0, "goal {goal:?} radius {radius:?}: {off} cells differ");
    }
}

#[test]
#[ignore]
fn map_wide_field_speed() {
    let n = 4096;
    let cost = grid(n);
    let goal = (2048, 2049);
    let t = std::time::Instant::now();
    let old = reference(&cost, n, goal, None);
    let before = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let new = build_field(&cost, n, goal, None);
    let after = t.elapsed().as_secs_f64();
    println!("map-wide field on {n}x{n}: plain {before:.2} s, build_field {after:.2} s");
    assert!(new.dir == old, "the same field");
}
