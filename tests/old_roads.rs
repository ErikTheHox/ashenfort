//! The old roads laid with the map: in the valley three of them, one through
//! each way in, crossing water as seldom as they can - going round where it
//! is not far - and where they must, by a short bridge at a narrow place.

use final_defense::config::OLD_ROADS;
use final_defense::world::*;

/// The water each of a map's old bridges spans, a pixel at a time.
fn spans(w: &World) -> Vec<usize> {
    w.old_bridges
        .iter()
        .map(|&((ax, ay), (bx, by))| {
            let len = (bx - ax).hypot(by - ay).max(1.0);
            (0..=len as usize)
                .filter(|&k| {
                    let (x, y) = (ax + (bx - ax) * k as f32 / len, ay + (by - ay) * k as f32 / len);
                    is_water(w.ground[w.idx(x as usize, y as usize)])
                })
                .count()
        })
        .collect()
}

/// On the maps of seeds 1 and 2 the six roads there were bridged 63 times,
/// over 5,177 px of water, up to 293 px at once (before 2026-11-16). Roads
/// that go round where they can, and bridge at the narrows, need well under
/// a third - also now that the lakes are larger, and in the valley.
#[test]
fn old_roads_bridge_seldom_and_short() {
    assert_eq!(OLD_ROADS, 4);
    let (mut count, mut total, mut longest) = (0, 0, 0);
    for seed in 1..=2 {
        let w = World::generate(16384, seed);
        assert_eq!(w.roads(), 3, "in a valley, one old road through each way in");
        let s = spans(&w);
        count += s.len();
        total += s.iter().sum::<usize>();
        longest = longest.max(s.iter().copied().max().unwrap_or(0));
    }
    eprintln!("old roads on 2 maps: {count} bridges, {total} px of water, longest {longest} px");
    assert!(count <= 20, "{count} bridges on two maps");
    assert!(total <= 1000, "{total} px of water bridged on two maps");
    assert!(longest <= 250, "a bridge {longest} px long");
}
