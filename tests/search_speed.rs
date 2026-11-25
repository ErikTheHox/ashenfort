//! How long a soldier's or the dead's way round takes (`Nav::search`, A*
//! over the cost grid) - run by hand: `cargo test --release --test
//! search_speed -- --ignored --nocapture`. Also checks the search against a
//! copy of the one kept before 2026-11-25 (a hash map of the cells reached),
//! so a faster search never finds another way.

use final_defense::config::{COST_BRIDGE, COST_GRASS};
use final_defense::sim::nav::{Nav, Search, DIRS};
use final_defense::world::World;
use std::time::Instant;

/// A grid of the game's size per cell (1,024 cells: a 4,096 px map): costs
/// 4 to 40, roads, lakes, and long walls with a gap every so often - ways
/// round that run far.
fn nav() -> Nav {
    let mut nav = Nav::new(&World::blank(4096));
    let n = nav.n;
    let mut s = 0x9E37_79B9u32;
    for y in 0..n {
        for x in 0..n {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let lake = ((x / 97) * 31 + (y / 89) * 17) % 23 == 0;
            let wall = (x % 160 == 0 && y % 400 > 6) || (y % 250 == 0 && x % 300 > 6);
            // A walled yard no way leads into.
            let shut = (500..520).contains(&x) && (500..520).contains(&y) && (x == 500 || x == 519 || y == 500 || y == 519);
            nav.cost[y * n + x] = if lake || wall || shut { 0 } else if y % 300 == 7 { 4 } else { 4 + (s % 37) as u8 };
        }
    }
    nav.reblock_all();
    nav
}

/// What a way costs, as the search counts it.
fn way_cost(nav: &Nav, from: (i32, i32), way: &[(i32, i32)]) -> u32 {
    let cost = |(x, y): (i32, i32)| match nav.cost_at(x, y) as u32 {
        COST_BRIDGE => COST_GRASS,
        c => c,
    };
    let mut at = from;
    let mut total = 0;
    for &c in way {
        let diagonal = c.0 != at.0 && c.1 != at.1;
        total += (cost(at) + cost(c)) * if diagonal { 7 } else { 5 };
        at = c;
    }
    total
}

/// The search as it was until 2026-11-25: the cells reached in a hash map.
fn reference(nav: &Nav, from: (i32, i32), to: (i32, i32), cap: usize, out: &mut Vec<(i32, i32)>) -> Search {
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashMap};
    out.clear();
    let n = nav.n as i32;
    let cost = |x: i32, y: i32| match nav.cost_at(x, y) as u32 {
        COST_BRIDGE => COST_GRASS,
        c => c,
    };
    if cost(from.0, from.1) == 0 || cost(to.0, to.1) == 0 {
        return Search::Nowhere;
    }
    let floor = 2 * COST_GRASS;
    let guess = |x: i32, y: i32| {
        let (dx, dy) = ((x - to.0).unsigned_abs(), (y - to.1).unsigned_abs());
        let (lo, hi) = (dx.min(dy), dx.max(dy));
        floor * (7 * lo + 5 * (hi - lo))
    };
    let key = |x: i32, y: i32| (y * n + x) as u32;
    let start = key(from.0, from.1);
    let mut reached: HashMap<u32, (u32, u32)> = HashMap::default();
    let mut open = BinaryHeap::new();
    reached.insert(start, (0, u32::MAX));
    open.push(Reverse((guess(from.0, from.1), 0u32, start)));
    let mut looked = 0;
    while let Some(Reverse((_, g, k))) = open.pop() {
        if reached[&k].0 != g {
            continue;
        }
        let (x, y) = (k as i32 % n, k as i32 / n);
        if (x, y) == to {
            let mut c = k;
            while c != start {
                out.push((c as i32 % n, c as i32 / n));
                c = reached[&c].1;
            }
            out.reverse();
            return Search::Found;
        }
        looked += 1;
        if looked > cap {
            return Search::TooFar;
        }
        let c0 = cost(x, y);
        for (d, &(dx, dy)) in DIRS.iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            let c1 = cost(nx, ny);
            let diagonal = d & 1 == 1;
            if c1 == 0 || diagonal && (cost(x + dx, y) == 0 || cost(x, y + dy) == 0) {
                continue;
            }
            let ng = g + (c0 + c1) * if diagonal { 7 } else { 5 };
            let nk = key(nx, ny);
            if reached.get(&nk).is_none_or(|&(was, _)| ng < was) {
                reached.insert(nk, (ng, k));
                open.push(Reverse((ng + guess(nx, ny), ng, nk)));
            }
        }
    }
    Search::Nowhere
}

/// Pairs of open cells 40 to 400 cells apart, and a few into the shut yard.
fn pairs(nav: &Nav, count: usize) -> Vec<((i32, i32), (i32, i32))> {
    let mut s = 12345u32;
    let mut next = |m: u32| {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s % m
    };
    let n = nav.n as u32;
    let mut out = Vec::new();
    while out.len() < count {
        let a = (next(n) as i32, next(n) as i32);
        let into_yard = out.len() % 10 == 9;
        let b = if into_yard { (510, 510) } else { (a.0 + next(800) as i32 - 400, a.1 + next(800) as i32 - 400) };
        if nav.cost_at(a.0, a.1) == 0 || nav.cost_at(b.0, b.1) == 0 || (a.0 - b.0).abs().max((a.1 - b.1).abs()) < 40 {
            continue;
        }
        out.push((a, b));
    }
    out
}

/// Wherever the search as it was found a way (the cheapest), the search
/// now finds one too, costing no more than a quarter over; where there was
/// none at all, there is none now. (Now it may find a way where the old one
/// gave up: its rough way first keeps it from combing the ground.)
#[test]
fn the_search_finds_what_it_did() {
    let nav = nav();
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for (from, to) in pairs(&nav, 120) {
        let (old, new) = (reference(&nav, from, to, 200_000, &mut a), nav.search(from, to, 200_000, &mut b));
        match old {
            Search::Found => {
                assert_eq!(new, Search::Found, "{from:?} to {to:?}: found before");
                assert_eq!(b.last(), Some(&to));
                let (was, now) = (way_cost(&nav, from, &a), way_cost(&nav, from, &b));
                assert!(now * 4 <= was * 5, "{from:?} to {to:?}: costs {now}, the cheapest {was}");
            }
            Search::Nowhere => assert_eq!(new, Search::Nowhere, "{from:?} to {to:?}: no way"),
            Search::TooFar => {}
        }
    }
}

#[test]
#[ignore]
fn search_speed() {
    let nav = nav();
    let pairs = pairs(&nav, 400);
    let mut out = Vec::new();
    for cap in [20_000, 200_000] {
        for (name, new) in [("before", false), ("now", true)] {
            let t = Instant::now();
            let mut counts = [0usize; 3];
            for &(from, to) in &pairs {
                let r = if new { nav.search(from, to, cap, &mut out) } else { reference(&nav, from, to, cap, &mut out) };
                counts[r as usize] += 1;
            }
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            println!("cap {cap:>7} {name:>6}: {:>7.1} ms for {} searches ({:.3} ms each) - found {} too far {} none {}", ms, pairs.len(), ms / pairs.len() as f64, counts[0], counts[2], counts[1]);
        }
    }
}

/// The same on a map as the game makes it (4,096 px, seed 3): rivers,
/// lakes, mountains - ways from the middle to anywhere 50 to 400 cells off.
#[test]
#[ignore]
fn search_speed_on_a_map() {
    let game = final_defense::sim::Game::start(&final_defense::sim::Setup::plain(4096, 3));
    let nav = &game.nav;
    let mut pairs = Vec::new();
    let mut s = 777u32;
    let mut next = |m: u32| {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s % m
    };
    let n = nav.n as i32;
    while pairs.len() < 400 {
        let a = (n / 2 + next(200) as i32 - 100, n / 2 + next(200) as i32 - 100);
        let b = (a.0 + next(800) as i32 - 400, a.1 + next(800) as i32 - 400);
        if nav.cost_at(a.0, a.1) == 0 || nav.cost_at(b.0, b.1) == 0 || (a.0 - b.0).abs().max((a.1 - b.1).abs()) < 50 {
            continue;
        }
        pairs.push((a, b));
    }
    let mut out = Vec::new();
    for cap in [20_000, 200_000] {
        for (name, new) in [("before", false), ("now", true)] {
            let t = Instant::now();
            let mut counts = [0usize; 3];
            for &(from, to) in &pairs {
                let r = if new { nav.search(from, to, cap, &mut out) } else { reference(nav, from, to, cap, &mut out) };
                counts[r as usize] += 1;
            }
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            println!("map cap {cap:>7} {name:>6}: {:.3} ms each - found {} too far {} none {}", ms / pairs.len() as f64, counts[0], counts[2], counts[1]);
        }
    }
}
