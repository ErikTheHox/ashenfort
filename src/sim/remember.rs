//! What the village remembers: the dead lie where they died until the
//! gravedigger fetches them and buries them in a graveyard; bones and blood
//! lie where the dead were fought; a building that burned down leaves its
//! charred shell.

use super::building::{Building, Pose, GRAVE};
use super::Game;
use crate::config::*;
use crate::world::*;

/// Someone who has died, lying where they died - laid out at the door, if
/// they died at home - till someone takes them to a graveyard.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub day: u32,
}

/// One of the dead (the enemy), fallen: its bones lie where it was cut
/// down for BONES_TICKS from the tick it fell - a necromancer may raise it
/// meanwhile - and are gone. (In a save from before 2026-11-29 the tick
/// is nought: those bones are gone at once.)
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Fallen {
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub at: u64,
}

/// Why someone was lost to the town (`Game::losses`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Loss {
    Starved,
    Froze,
    OldAge,
    Killed,
    Fell,
    MovedAway,
}

impl Loss {
    pub const ALL: [Loss; 6] = [Loss::Starved, Loss::Froze, Loss::OldAge, Loss::Killed, Loss::Fell, Loss::MovedAway];

    pub fn name(self) -> &'static str {
        match self {
            Loss::Starved => "STARVED",
            Loss::Froze => "FROZE TO DEATH",
            Loss::OldAge => "DIED OF OLD AGE",
            Loss::Killed => "KILLED BY THE DEAD",
            Loss::Fell => "A SOLDIER FELL",
            Loss::MovedAway => "MOVED AWAY, UNHAPPY",
        }
    }
}

/// Someone lost to the town, when and where: what the people's tip lists
/// and a click on the people takes the view to (the owner, 2026-11-26:
/// "right now it is a black box").
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Lost {
    pub cause: Loss,
    pub tick: u64,
    pub x: f32,
    pub y: f32,
}

/// How far gone a grave is: fresh earth and its cross; grown over; in its
/// last season its cross fallen and the mound sunk to a strip; gone.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Fresh,
    Grown,
    Sunken,
    Gone,
}

/// Left on the ground where someone fell: the bones of one of the dead, or
/// a villager's or a soldier's blood. Gone after REMAINS_DAYS.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Remains {
    pub x: f32,
    pub y: f32,
    pub day: u32,
    pub bones: bool,
}

/// Logs left lying where a group on the road felled trees to camp.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Logs {
    pub x: f32,
    pub y: f32,
    pub day: u32,
    pub count: u8,
}

impl Game {
    /// Someone lost to the town, and why: kept, the last LOSSES_KEPT.
    pub(super) fn lose(&mut self, cause: Loss, x: f32, y: f32) {
        self.losses.push(Lost { cause, tick: self.clock.tick, x, y });
        if self.losses.len() > LOSSES_KEPT {
            self.losses.remove(0);
        }
    }

    /// Someone has died here.
    pub(super) fn lay_out(&mut self, x: f32, y: f32) {
        self.bodies.push(Body { x, y, day: self.clock.day() });
    }

    /// One of the dead (the enemy) has fallen here: its bones lie a day
    /// (`fade_bones`), and the ground it fell on is stained dark - the
    /// square of STAIN_SQUARE px it lies in, as from today (one stain to a
    /// square: a field of the fallen is as many stains as its ground).
    pub(super) fn fall(&mut self, x: f32, y: f32) {
        self.foes.push(Fallen { x, y, at: self.clock.tick });
        let (sx, sy, day) = ((x / STAIN_SQUARE) as i16, (y / STAIN_SQUARE) as i16, self.clock.day());
        match self.stains.iter_mut().find(|s| (s.0, s.1) == (sx, sy)) {
            Some(s) => s.2 = day,
            None => self.stains.push((sx, sy, day)),
        }
    }

    /// Now and then: the fallen dead that have lain BONES_TICKS are gone.
    pub(super) fn fade_bones(&mut self) {
        let tick = self.clock.tick;
        self.foes.retain(|f| tick < f.at + BONES_TICKS);
    }

    /// Something left where someone fell.
    pub(super) fn leave_remains(&mut self, x: f32, y: f32, bones: bool) {
        self.remains.push(Remains { x, y, day: self.clock.day(), bones });
    }

    /// Daily: fresh graves grow over after a season, sink in their last
    /// season and are gone after GRAVE_DAYS, their plots free again; old
    /// remains and ruins are gone.
    pub(super) fn remember(&mut self) {
        let day = self.clock.day();
        self.remains.retain(|r| day - r.day < REMAINS_DAYS);
        self.stains.retain(|s| day.saturating_sub(s.2) < STAIN_DAYS);
        self.logs_lying.retain(|l| day - l.day < LOGS_DAYS);
        self.ruins.retain(|r| day - r.1 < RUIN_DAYS);
        for k in 0..self.graves.len() {
            let (pose, plot, dug) = self.graves[k];
            let stage = match day - dug {
                age if age >= GRAVE_DAYS => Stage::Gone,
                age if age == GRAVE_DAYS - SEASON_DAYS => Stage::Sunken,
                GRAVE_GREEN_DAYS => Stage::Grown,
                _ => continue,
            };
            self.stamp_grave(&pose, plot, stage);
        }
        self.graves.retain(|g| day - g.2 < GRAVE_DAYS);
    }

    /// The next plot of a graveyard still free, in its own terms: the far
    /// rows first, so the near ones stay open to walk over.
    pub fn free_plot(&self, b: &Building) -> Option<(f32, f32)> {
        b.pose.plots().into_iter().find(|&plot| self.plot_free(&b.pose, plot))
    }

    /// How many of a graveyard's plots are still free.
    pub fn free_plots(&self, b: &Building) -> usize {
        b.pose.plots().into_iter().filter(|&plot| self.plot_free(&b.pose, plot)).count()
    }

    /// Calls `f(x, y, column, row)` for every pixel of a grave at `plot` of
    /// the graveyard, a pixel `margin` round it included (column and row
    /// then run outside 0..3 and 0..7).
    fn grave_pixels(pose: &Pose, (u, v): (f32, f32), margin: f32, mut f: impl FnMut(i32, i32, i32, i32)) {
        let corners = [(u - margin, v - margin), (u + GRAVE.0 + margin, v - margin), (u - margin, v + GRAVE.1 + margin), (u + GRAVE.0 + margin, v + GRAVE.1 + margin)].map(|(cu, cv)| pose.world(cu, cv));
        let (x0, x1) = (corners.iter().map(|c| c.0).fold(f32::MAX, f32::min) as i32, corners.iter().map(|c| c.0).fold(f32::MIN, f32::max) as i32);
        let (y0, y1) = (corners.iter().map(|c| c.1).fold(f32::MAX, f32::min) as i32, corners.iter().map(|c| c.1).fold(f32::MIN, f32::max) as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (lu, lv) = pose.local(x as f32 + 0.5, y as f32 + 0.5);
                let (du, dv) = (lu - u, lv - v);
                if du >= -margin && du < GRAVE.0 + margin && dv >= -margin && dv < GRAVE.1 + margin {
                    f(x, y, du.floor() as i32, dv.floor() as i32);
                }
            }
        }
    }

    /// True if a grave fits in the plot: open ground with nothing on it.
    fn plot_free(&self, pose: &Pose, plot: (f32, f32)) -> bool {
        let w = &self.world;
        let mut free = true;
        Game::grave_pixels(pose, plot, 1.0, |x, y, _, _| {
            free &= w.inside(x, y) && {
                let i = w.idx(x as usize, y as usize);
                (w.cover[i] == C_NONE || is_field(w.cover[i])) && w.canopy[i] == 0 && !is_water(w.ground[i])
            };
        });
        free
    }

    /// Buries someone in the graveyard's next free plot.
    pub(super) fn dig_grave(&mut self, pose: &Pose, plot: (f32, f32)) {
        self.graves.push((*pose, plot, self.clock.day()));
        self.stamp_grave(pose, plot, Stage::Fresh);
    }

    /// A grave at its stage: a mound of earth and a wooden cross at its head,
    /// the mound grown over, then sunk, then gone. Graves are walked round,
    /// like anything else that stands up.
    fn stamp_grave(&mut self, pose: &Pose, plot: (f32, f32), stage: Stage) {
        let world = &mut self.world;
        let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
        Game::grave_pixels(pose, plot, 0.0, |x, y, col, row| {
            if !world.inside(x, y) {
                return;
            }
            let i = world.idx(x as usize, y as usize);
            let was = world.cover[i];
            // Once dug, only the grave's own pixels change.
            if stage != Stage::Fresh && !matches!(was, M_FRAME | M_GRAVE | M_GRAVE_OLD) {
                return;
            }
            world.cover[i] = match (stage, row) {
                (Stage::Fresh, 0..=2) if col == 1 || row == 1 => M_FRAME,
                (Stage::Fresh, 0..=2) => C_NONE,
                (Stage::Fresh, _) => M_GRAVE,
                (Stage::Grown, _) if was == M_GRAVE => M_GRAVE_OLD,
                (Stage::Grown, _) => was,
                (Stage::Sunken, 3..) if col == 1 => M_GRAVE_OLD,
                (Stage::Sunken | Stage::Gone, _) => C_NONE,
            };
            (lo, hi) = ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y)));
        });
        // Growing over changes nothing for walkers; the rest does.
        if lo.0 <= hi.0 && stage != Stage::Grown {
            self.nav.rebuild_rect(&self.world, lo.0 - 4, lo.1 - 4, hi.0 + 4, hi.1 + 4);
            self.nav_dirty = true;
        }
    }

    /// A building burned down leaves its charred shell for a while.
    pub(super) fn leave_ruin(&mut self, pose: Pose) {
        self.ruins.push((pose, self.clock.day()));
    }
}
