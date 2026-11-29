//! Points by square (2026-11-29, for the dead by the thousand:
//! `dokumentation/horde-plan.md`, phase 5): a list of points put into
//! squares of a side, so "who is near here" asks the few squares round a
//! place and not the whole list. Made in one pass over the points and one
//! over the squares they fill; looked up without a `HashMap`'s hashing of a
//! pair and a list of its own for each square (the dead's push apart, by
//! such a map, was half of a raid's cost). A square's points come out in
//! the order they were given, so what is worked out from them is the same
//! every time.

/// A slot of the table: a filled square - its place, and where its points
/// start in `order` and how many they are - or, not `used`, an empty one.
#[derive(Clone, Copy, Default)]
struct Slot {
    used: bool,
    sx: i32,
    sy: i32,
    start: u32,
    n: u32,
}

#[derive(Default)]
pub struct Squares {
    side: f32,
    slots: Vec<Slot>,
    mask: usize,
    /// The points' numbers (as they were given, from 0), square by square.
    order: Vec<u32>,
}

impl Squares {
    /// The points at `at`, numbered as they come, in squares `side` px a
    /// side.
    pub fn of(side: f32, at: impl Iterator<Item = (f32, f32)> + Clone) -> Squares {
        let count = at.clone().count();
        let mask = (count.max(8) * 2).next_power_of_two() - 1;
        let mut s = Squares { side, slots: vec![Slot::default(); mask + 1], mask, order: vec![0; count] };
        // How many in each square; then where each square's start; then
        // each point to its place.
        for (x, y) in at.clone() {
            let (sx, sy) = s.square(x, y);
            let k = s.slot(sx, sy);
            s.slots[k] = Slot { used: true, sx, sy, start: 0, n: s.slots[k].n + 1 };
        }
        let mut from = 0;
        for slot in s.slots.iter_mut().filter(|slot| slot.used) {
            (slot.start, from) = (from, from + slot.n);
            slot.n = 0;
        }
        for (i, (x, y)) in at.enumerate() {
            let (sx, sy) = s.square(x, y);
            let k = s.slot(sx, sy);
            s.order[(s.slots[k].start + s.slots[k].n) as usize] = i as u32;
            s.slots[k].n += 1;
        }
        s
    }

    /// The square a pixel lies in.
    #[inline]
    pub fn square(&self, x: f32, y: f32) -> (i32, i32) {
        ((x / self.side).floor() as i32, (y / self.side).floor() as i32)
    }

    /// The table's slot for a square: the one that holds it, or the empty
    /// one it would go in.
    #[inline]
    fn slot(&self, sx: i32, sy: i32) -> usize {
        let mut k = ((sx as u32).wrapping_mul(0x9E37_79B1) ^ (sy as u32).wrapping_mul(0x85EB_CA6B)).rotate_left(15) as usize & self.mask;
        while self.slots[k].used && (self.slots[k].sx, self.slots[k].sy) != (sx, sy) {
            k = (k + 1) & self.mask;
        }
        k
    }

    /// The numbers of the points in a square, in the order they were given.
    #[inline]
    pub fn in_square(&self, sx: i32, sy: i32) -> &[u32] {
        if self.order.is_empty() {
            return &[];
        }
        let slot = self.slots[self.slot(sx, sy)];
        &self.order[slot.start as usize..(slot.start + slot.n) as usize]
    }

    /// Those in the squares within `reach` squares of the one a pixel lies
    /// in, row by row.
    pub fn round(&self, x: f32, y: f32, reach: i32) -> impl Iterator<Item = u32> + '_ {
        let (sx, sy) = self.square(x, y);
        (-reach..=reach).flat_map(move |dy| (-reach..=reach).map(move |dx| (sx + dx, sy + dy))).flat_map(|(x, y)| self.in_square(x, y).iter().copied())
    }

    /// Is any point within `r` px of a pixel? `at` gives a point's place by
    /// its number.
    pub fn any_within(&self, x: f32, y: f32, r: f32, at: impl Fn(u32) -> (f32, f32)) -> bool {
        let reach = (r / self.side).ceil() as i32;
        self.round(x, y, reach).any(|i| {
            let (px, py) = at(i);
            (px - x) * (px - x) + (py - y) * (py - y) < r * r
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every point is found in its own square, in the order given, and
    /// those near a place are those a pass over the whole list finds.
    #[test]
    fn points_by_square_are_those_a_whole_pass_finds() {
        let pick = |i: u32, salt: u32| crate::rng::hash2(i, salt, 0x51) % 2_000;
        let points: Vec<(f32, f32)> = (0..3_000).map(|i| (pick(i, 1) as f32 * 0.7 - 300.0, pick(i, 2) as f32 * 0.9 - 100.0)).collect();
        let s = Squares::of(8.0, points.iter().copied());
        for (i, &(x, y)) in points.iter().enumerate() {
            let (sx, sy) = s.square(x, y);
            let here = s.in_square(sx, sy);
            assert!(here.contains(&(i as u32)) && here.windows(2).all(|w| w[0] < w[1]), "point {i} in its square, in order");
        }
        for &(x, y) in points.iter().step_by(97) {
            let mut near: Vec<u32> = s.round(x, y, 1).filter(|&i| (points[i as usize].0 - x).hypot(points[i as usize].1 - y) < 8.0).collect();
            near.sort_unstable();
            let all: Vec<u32> = (0..points.len() as u32).filter(|&i| (points[i as usize].0 - x).hypot(points[i as usize].1 - y) < 8.0).collect();
            assert_eq!(near, all);
            assert_eq!(s.any_within(x + 40.0, y, 24.0, |i| points[i as usize]), points.iter().any(|p| (p.0 - x - 40.0).hypot(p.1 - y) < 24.0));
        }
        assert!(Squares::default().in_square(0, 0).is_empty() && Squares::of(8.0, std::iter::empty()).round(0.0, 0.0, 2).next().is_none());
    }
}
