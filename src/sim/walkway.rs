//! The walkway along the top of a wall. Soldiers go up by its stairs (on
//! the inside), walk along it and stand on it; a soldier up there is at
//! (line, s, d) - how far along the wall and how far across from its middle
//! - and every step they take is a walked step of that. Only standing wall
//! is walked: a site or a burnt section splits the walkway. A company is
//! put up there by being moved onto a wall; it holds there whatever its
//! order, the front line on the outer half, bowmen on the inner.

use super::wall::{Line, at_s};
use super::war::Soldier;
use super::Game;
use crate::config::*;
use crate::world::*;

/// A soldier up on a wall: on which line, how far along it and across it
/// (+ to the left of the way it runs), and whether they are on the move.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Up {
    pub line: u16,
    pub s: f32,
    pub d: f32,
    pub moving: bool,
}

/// A company's post on a wall: the line, how far along it, the stair it
/// goes up by, and the stretch of standing walkway it may stand on.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WallPost {
    pub line: u16,
    pub s: f32,
    pub stair: f32,
    pub lo: f32,
    pub hi: f32,
}

impl Line {
    /// The point `s` along the wall and `d` across it.
    pub fn point(&self, s: f32, d: f32) -> (f32, f32) {
        let p = at_s(&self.samples, s);
        let (nx, ny) = p.normal();
        (p.x + nx * d, p.y + ny * d)
    }

    /// Which way the stair at `st` rises along the wall (±1: wall stairs,
    /// lying along it) - or 0: one of the timber stairs of a save from
    /// before 2026-12-07, straight out from the wall.
    pub fn rise(&self, st: f32) -> f32 {
        self.flights.iter().find(|f| f.0 == st).map_or(0.0, |f| f.1)
    }

    /// How far across the wall the steps of the stair at `st` are walked:
    /// along the middle of a flight; an old stair's, its middle.
    pub fn lane(&self, st: f32) -> f32 {
        -self.outside * (WALL_WIDTH / 2.0 + if self.rise(st) == 0.0 { STAIR_DEPTH } else { FLIGHT_DEPTH } / 2.0)
    }

    /// The foot of the stair at `st`, on the ground: how far along the
    /// wall and across it - STAIR_FOOT out from the wall's face; a
    /// flight's, FLIGHT_FOOT before its lowest step (from there a soldier
    /// steps in to the wall, into line with the steps, and goes up them);
    /// an old stair's, straight out from it.
    pub fn foot(&self, st: f32) -> (f32, f32) {
        (st - self.rise(st) * (FLIGHT_LEN / 2.0 + FLIGHT_FOOT), -self.outside * (WALL_WIDTH / 2.0 + STAIR_FOOT))
    }

    /// Where along the wall the stair at `st` meets the walkway: a flight's
    /// landing, at its head; an old stair's, where it stands.
    pub fn head(&self, st: f32) -> f32 {
        st + self.rise(st) * (FLIGHT_LEN / 2.0 - 1.5)
    }

    /// The stair whose steps, or whose foot, are `s` along the wall.
    pub fn stair_by(&self, s: f32) -> Option<f32> {
        self.stairs.iter().copied().find(|&st| {
            let (a, b) = (self.foot(st).0, self.head(st));
            s >= a.min(b) - 0.5 && s <= a.max(b) + 0.5
        })
    }

    /// The way the wall faces the dead at `s`.
    pub fn facing(&self, s: f32) -> (f32, f32) {
        let (nx, ny) = at_s(&self.samples, s).normal();
        (nx * self.outside, ny * self.outside)
    }
}

impl Game {
    fn wall_line(&self, line: u16) -> Option<&Line> {
        self.lines.get(line as usize)?.as_ref().filter(|l| l.kind.wall_line())
    }

    /// Is `(x, y)` on the standing wall of `line`: its built stakes, planks
    /// and stairs, or one of its gatehouses or towers, built?
    pub(super) fn on_wall(&self, line: u16, x: f32, y: f32) -> bool {
        let w = &self.world;
        if !w.inside(x as i32, y as i32) {
            return false;
        }
        is_wall(w.cover[w.idx(x as usize, y as usize)])
            || self.wall_line(line).is_some_and(|l| l.gates.iter().chain(&l.towers).any(|&g| self.buildings[g as usize].as_ref().is_some_and(|b| b.built && b.pose.contains(x, y, 0.0))))
    }

    /// Can the walkway be walked at `s`?
    pub(super) fn walkable(&self, line: u16, s: f32) -> bool {
        self.wall_line(line).is_some_and(|l| {
            let p = l.point(s, 0.0);
            self.on_wall(line, p.0, p.1)
        })
    }

    /// Is the walkway whole from `a` to `b`?
    pub(super) fn along_open(&self, line: u16, a: f32, b: f32) -> bool {
        let (lo, hi) = (a.min(b), a.max(b));
        let n = (hi - lo).ceil() as i32;
        (0..=n).all(|k| self.walkable(line, (lo + k as f32).min(hi)))
    }

    /// The stretch of standing walkway round `s`, from end to end or to a
    /// gap.
    pub fn stretch(&self, line: u16, s: f32) -> Option<(f32, f32)> {
        let l = self.wall_line(line)?;
        if !self.walkable(line, s) {
            return None;
        }
        let (mut lo, mut hi) = (s, s);
        while lo - 1.0 >= 0.0 && self.walkable(line, lo - 1.0) {
            lo -= 1.0;
        }
        while hi + 1.0 <= l.len && self.walkable(line, hi + 1.0) {
            hi += 1.0;
        }
        Some((lo, hi))
    }

    /// Does the stair at `st` stand - its steps, and the walkway at its
    /// head - with its foot on open ground?
    fn stair_open(&self, line: u16, st: f32) -> bool {
        let Some(l) = self.wall_line(line) else { return false };
        let step = l.point(st, l.lane(st));
        let (fs, fd) = l.foot(st);
        let foot = l.point(fs, fd);
        self.on_wall(line, step.0, step.1) && self.walkable(line, l.head(st)) && self.open_to_soldiers(foot.0, foot.1)
    }

    /// The standing stair nearest `s` on its stretch of walkway.
    pub(super) fn stair_for(&self, line: u16, s: f32) -> Option<f32> {
        let (lo, hi) = self.stretch(line, s)?;
        self.stair_on(line, s, lo, hi)
    }

    /// The standing stair nearest `s` between `lo` and `hi`.
    fn stair_on(&self, line: u16, s: f32, lo: f32, hi: f32) -> Option<f32> {
        let l = self.wall_line(line)?;
        l.stairs.iter().copied().filter(|&st| st >= lo && st <= hi && self.stair_open(line, st)).min_by(|a, b| (a - s).abs().total_cmp(&(b - s).abs()))
    }

    /// The foot of the stair at `st`.
    pub(super) fn stair_foot(&self, line: u16, st: f32) -> Option<(f32, f32)> {
        self.wall_line(line).map(|l| {
            let (fs, fd) = l.foot(st);
            l.point(fs, fd)
        })
    }

    /// Which wall, and how far along it, `(x, y)` is on (within 2 px): a
    /// section's pixel, built or not.
    pub fn wall_at(&self, (x, y): (f32, f32)) -> Option<(u16, f32)> {
        let (xi, yi) = (x as i32, y as i32);
        for (i, l) in self.lines.iter().enumerate() {
            let Some(l) = l.as_ref().filter(|l| l.kind.wall_line()) else { continue };
            let on = l.sections.iter().any(|&b| {
                self.buildings[b as usize].as_ref().and_then(|b| b.line.as_ref()).is_some_and(|p| (-2..=2).any(|dy| (-2..=2).any(|dx| p.holds(xi + dx, yi + dy))))
            });
            if !on {
                continue;
            }
            let p = l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len).min_by(|a, b| (a.x - x).hypot(a.y - y).total_cmp(&(b.x - x).hypot(b.y - y)))?;
            return Some((i as u16, p.s));
        }
        None
    }

    /// A step for a soldier up on a wall toward `(ts, td)` on its walkway:
    /// up the stair they are on to its head and across onto the walkway
    /// first, then along it, then across to the place - no step longer than
    /// their pace, half that on a stair. True once there.
    pub(super) fn step_up(&self, s: &mut Soldier, ts: f32, td: f32) -> bool {
        let Some(mut u) = s.up else { return true };
        let Some(l) = self.wall_line(u.line) else { return true };
        let half = WALL_WIDTH / 2.0;
        let walk = half - WALL_FACE - 0.5;
        let pace = s.speed();
        let toward = |a: f32, b: f32, step: f32| if (b - a).abs() <= step { b } else { a + step * (b - a).signum() };
        let from = l.point(u.s, u.d);
        let mut there = false;
        // (At a flight lying along the wall, below its head: from its foot
        // in to the wall, into line with its steps, and up them.)
        let flight = l.stair_by(u.s).filter(|&st| l.rise(st) != 0.0 && u.d.abs() > half && (u.s - l.head(st)).abs() > 0.01);
        if let Some(st) = flight {
            if (u.d - l.lane(st)).abs() > 0.01 {
                u.d = toward(u.d, l.lane(st), pace);
            } else {
                u.s = toward(u.s, l.head(st), pace * STAIR_PACE);
            }
        } else if u.d.abs() > walk + 0.01 && ((u.s - ts).abs() > 0.01 || u.d.abs() > half) {
            let p = if u.d.abs() > half { pace * STAIR_PACE } else { pace };
            u.d = toward(u.d, walk * u.d.signum(), p);
        } else if (u.s - ts).abs() > 0.01 {
            let mut ns = toward(u.s, ts, pace);
            // (Round a bend the outer side is longer: still no faster than their pace.)
            let to = l.point(ns, u.d);
            let moved = (to.0 - from.0).hypot(to.1 - from.1);
            if moved > pace {
                ns = u.s + (ns - u.s) * pace / moved;
            }
            if self.walkable(u.line, ns) {
                u.s = ns;
            }
        } else {
            u.d = toward(u.d, td, pace);
            there = (u.d - td).abs() < 0.01;
        }
        u.moving = !there;
        s.up = Some(u);
        let at = l.point(u.s, u.d);
        if u.moving {
            s.look = (at.0 + (at.0 - from.0) * 8.0, at.1 + (at.1 - from.1) * 8.0);
        }
        (s.x, s.y) = at;
        there
    }

    /// A soldier wanted down off a wall: along to the head of the nearest
    /// standing stair, across onto it and down it to its foot - or, with
    /// none to be had, down the inner face where they stand. True once on
    /// the ground.
    pub(super) fn come_down(&self, s: &mut Soldier) -> bool {
        let Some(mut u) = s.up else { return true };
        let Some(l) = self.wall_line(u.line) else {
            s.up = None;
            return true;
        };
        let (half, pace) = (WALL_WIDTH / 2.0, s.speed());
        let walk = half - WALL_FACE - 0.5;
        let toward = |a: f32, b: f32, step: f32| if (b - a).abs() <= step { b } else { a + step * (b - a).signum() };
        // (On a stair already - on its steps, or crossing onto them - that
        // one; else the nearest on their stretch of walkway.)
        let stair = l.stair_by(u.s).filter(|_| u.d.abs() > walk + 0.01).or_else(|| self.stair_for(u.line, u.s));
        let inner = -l.outside * walk;
        let (head, lane, (fs, fd)) = match stair {
            Some(st) => (l.head(st), l.lane(st), l.foot(st)),
            None => (u.s, 0.0, (u.s, -l.outside * (half + 2.0))),
        };
        if u.d.abs() <= walk + 0.01 && ((u.s - head).abs() > 0.01 || (u.d - inner).abs() > 0.01) {
            // On the walkway: to the stair's head, at its inner edge.
            self.step_up(s, head, inner);
            return false;
        }
        // (At the foot: on the ground, from the next step on - the step
        // that brings them there is not followed by one across the ground
        // in the same tick.)
        if (u.s - fs).abs() < 0.01 && (u.d - fd).abs() < 0.01 {
            (s.up, s.next) = (None, 0);
            s.path.clear();
            return true;
        }
        let from = l.point(u.s, u.d);
        if (u.s - fs).abs() > 0.01 && (u.d - lane).abs() > 0.01 {
            // At a flight's head: across the face, onto its steps.
            u.d = toward(u.d, lane, pace * STAIR_PACE);
        } else if (u.s - fs).abs() > 0.01 {
            // Down them.
            u.s = toward(u.s, fs, pace * STAIR_PACE);
        } else {
            // Out to the foot (a stair straight out from the wall: down it).
            u.d = toward(u.d, fd, if u.d.abs() < half + FLIGHT_DEPTH { pace * STAIR_PACE } else { pace });
        }
        u.moving = true;
        let at = l.point(u.s, u.d);
        if at != from {
            s.look = (at.0 + (at.0 - from.0) * 8.0, at.1 + (at.1 - from.1) * 8.0);
        }
        (s.x, s.y) = at;
        s.up = Some(u);
        false
    }

    /// The section under a soldier up on a wall burnt or pulled down: they
    /// are on the ground where they stand. On the walkway it is the wall
    /// standing there - at its middle, as for every step along it - that
    /// holds them up, not the pixel under their feet: beside a tower on the
    /// wall the edge of the tower's logs is drawn over the walkway, neither
    /// wall nor inside the tower, and a soldier whose place lay there or
    /// beyond fell off it at every step, walked back to the stair and went
    /// up again, for ever (the owner's bowmen, 2026-11-29).
    pub(super) fn fall_off(&self, s: &mut Soldier) {
        let Some(u) = s.up else { return };
        // (At a stair's foot, on the ground before its lowest step: a
        // flight's lies along the wall, so by where along it they are.)
        let on_stair_foot = u.d.abs() > WALL_WIDTH / 2.0
            && self.wall_line(u.line).is_some_and(|l| {
                l.stair_by(u.s).is_some_and(|st| {
                    let step = l.point(st, l.lane(st));
                    self.on_wall(u.line, step.0, step.1)
                })
            });
        let on_walkway = u.d.abs() <= WALL_WIDTH / 2.0 && self.walkable(u.line, u.s);
        if self.wall_line(u.line).is_none() || !on_stair_foot && !on_walkway && !self.on_wall(u.line, s.x, s.y) {
            (s.up, s.next) = (None, 0);
            s.path.clear();
        }
    }

    /// Climbing a wall (on its stakes or planks, not in a gatehouse): one of
    /// the dead here can reach the soldiers up on it.
    pub(super) fn climbing(&self, x: f32, y: f32) -> bool {
        let w = &self.world;
        w.inside(x as i32, y as i32) && {
            let c = w.cover[w.idx(x as usize, y as usize)];
            is_wall(c) && c != M_GATE
        }
    }

    /// The post's stretch of walkway and its stair kept up to date as the
    /// wall burns and is built: a stair gone, the nearest other on the
    /// stretch; none, or the post itself gone, None.
    pub(super) fn keep_post(&self, post: WallPost) -> Option<WallPost> {
        let (lo, hi) = self.stretch(post.line, post.s)?;
        let stair = if post.stair >= lo && post.stair <= hi && self.stair_open(post.line, post.stair) { post.stair } else { self.stair_on(post.line, post.s, lo, hi)? };
        Some(WallPost { stair, lo, hi, ..post })
    }

    /// A company's post on the wall at `(line, s)`: refused for riders, or
    /// where no stair goes up to that stretch.
    pub(super) fn post_on_wall(&self, line: u16, s: f32) -> Result<WallPost, &'static str> {
        let (lo, hi) = self.stretch(line, s).ok_or("THAT PART OF THE WALL IS NOT BUILT")?;
        let stair = self.stair_on(line, s, lo, hi).ok_or("NO STAIRS UP TO THAT PART OF THE WALL - BUILD WALL STAIRS THERE")?;
        Ok(WallPost { line, s, stair, lo, hi })
    }
}
