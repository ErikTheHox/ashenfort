//! The pens' and pastures' sheep and pigs on the move (the owner,
//! 2026-12-06: "lets make pigs and sheep move, sheep can stay close to
//! eachother like a flock"). Purely for the eye, and kept by nothing: where
//! an animal is follows from the time alone, as the horse farms' pairs do.
//! A pig goes from one spot of its fence to the next, now and then, and
//! roots about between; a flock walks together, each sheep at its own place
//! in it a little behind or ahead, and grazes spread out when it stops.

use crate::rng::{hash2, smoothstep};
use std::f32::consts::{PI, TAU};

/// Where an animal is (world pixels) and which way it faces (radians, 0
/// east, y down).
pub struct At {
    pub x: f32,
    pub y: f32,
    pub heading: f32,
}

/// A walk from one spot to the next every `spell` seconds at `pace` world
/// pixels a second, and a stand there for the rest of it. `spot(h, margin)`
/// is a spot `margin` pixels inside the fence for the hash `h`. Also how
/// settled the walker is, 0 to 1: none while it walks, nor about to.
fn roam(h: u32, time: f32, spell: f32, pace: f32, margin: f32, spot: &impl Fn(u32, f32) -> (f32, f32)) -> (At, f32) {
    let phase = time / spell + (h >> 12 & 1023) as f32 / 1023.0;
    let step = phase.floor() as i64;
    let at = |s: i64| spot(hash2(h, s as u32, 0x51), margin);
    let (back, from, to) = (at(step - 2), at(step - 1), at(step));
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let secs = (phase - phase.floor()) * spell;
    let walk = (dx.hypot(dy) / pace).min(spell * 0.6);
    let e = smoothstep(0.0, 1.0, secs / walk.max(0.01));
    // Turned to the new way over its first steps, from the last.
    let before = (from.1 - back.1).atan2(from.0 - back.0);
    let leg = if dx.hypot(dy) > 0.5 { dy.atan2(dx) } else { before };
    let heading = before + turn(before, leg) * smoothstep(0.0, 1.5, secs);
    let settled = smoothstep(0.0, 2.0, secs - walk) * smoothstep(0.0, 1.5, spell - secs);
    (At { x: from.0 + dx * e, y: from.1 + dy * e, heading }, settled)
}

/// The shorter turn from `a` to `b`.
fn turn(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}

/// A pig: from spot to spot of its fence, rooting about at each.
pub fn pig(h: u32, time: f32, spot: impl Fn(u32, f32) -> (f32, f32)) -> At {
    let (mut at, settled) = roam(h, time, 9.0, 5.0, 3.0, &spot);
    at.heading += 0.35 * (time * 0.9 + (h & 255) as f32).sin() * settled;
    at
}

/// The `k`th of a flock of `n` sheep: the flock walks together (its spot
/// kept far enough inside the fence that all of it is), each sheep at its
/// own place in it on a spiral, so that none stand on another, and the ones
/// further back a little behind; stopped, each turns its own way to graze.
pub fn sheep(flock: u32, k: u32, n: u32, time: f32, spot: impl Fn(u32, f32) -> (f32, f32)) -> At {
    let h = hash2(flock, k, 0x5e);
    let r = SPACING * (k as f32 + 0.5).sqrt();
    let (c, settled) = roam(flock, time - r * 0.25, 22.0, 4.0, flock_reach(n) + 1.0, &spot);
    let a = k as f32 * 2.399_963 + (flock & 255) as f32;
    let graze = (h & 1023) as f32 / 1023.0 * 2.6 - 1.3;
    let drift = 0.5 * settled;
    let t = time * 0.3 + (h >> 10 & 255) as f32;
    At {
        x: c.x + r * a.cos() + drift * t.cos(),
        y: c.y + r * a.sin() + drift * (t * 0.8).sin(),
        heading: c.heading + graze * settled + 0.15 * (time * 0.5 + k as f32).sin(),
    }
}

/// How far apart a flock's sheep stand: the `k`th is `SPACING * sqrt(k + 0.5)`
/// from its middle.
const SPACING: f32 = 2.7;

/// How far a flock of `n` reaches from its middle.
pub fn flock_reach(n: u32) -> f32 {
    SPACING * (n.max(1) as f32 - 0.5).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::building::{Kind, Pose, SHEEP_PEN_BOX};

    /// A pen's flock and pigs stay inside its fence, none of them jumps or
    /// turns at once from one frame to the next, walking or grazing, and the
    /// flock does go about the pen.
    #[test]
    fn sheep_flock_and_pigs_wander_inside_the_pen_smoothly() {
        // (In the pen's own terms.)
        let farm = Pose { kind: Kind::SheepFarm, span: 0, x: 0.0, y: 0.0, dx: 1.0, dy: 0.0, mirror: false };
        let (pen, spot) = (SHEEP_PEN_BOX, |h: u32, m: f32| farm.pen_spot(h, m));
        let n = crate::config::FLOCK_SIZE as u32;
        let mut moved = 0.0;
        for k in 0..n {
            let mut was: Option<(At, At)> = None;
            for f in 0..6000 {
                let time = f as f32 * 0.05;
                let (s, p) = (sheep(7, k, n, time, spot), pig(k, time, spot));
                for a in [&s, &p] {
                    assert!(pen.holds(a.x, a.y, 0.0), "{k} at {time}: ({}, {}) outside the pen", a.x, a.y);
                }
                if let Some((s0, p0)) = &was {
                    for (a, b) in [(s0, &s), (p0, &p)] {
                        assert!((b.x - a.x).hypot(b.y - a.y) < 1.0, "{k} jumped at {time}: ({}, {}) to ({}, {})", a.x, a.y, b.x, b.y);
                        assert!(turn(a.heading, b.heading).abs() < 0.2, "{k} turned at once at {time}");
                    }
                    moved += (s.x - s0.x).hypot(s.y - s0.y);
                }
                was = Some((s, p));
            }
        }
        assert!(moved / n as f32 > 20.0, "the flock hardly moves: {} px a sheep in 5 minutes", moved / n as f32);
    }
}
