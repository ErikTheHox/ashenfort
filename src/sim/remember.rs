//! What the village remembers: the dead lie a day where they died; bones
//! and blood lie where the dead were fought; a building that burned down
//! leaves its charred shell.

use super::building::Pose;
use super::Game;
use crate::config::*;

/// Someone who has died, lying where they died - laid out at the door, if
/// they died at home - for BONES_TICKS from the tick they died, as the
/// enemy's bones do, and gone (a necromancer may raise them meanwhile).
/// Nobody buries them since 2026-12-02 (the owner: the graveyard "does not
/// rely carry a purpose any more"). In a save from before, the tick is
/// nought: those dead are gone at once.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub at: u64,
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
        self.bodies.push(Body { x, y, at: self.clock.tick });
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

    /// Now and then: the fallen dead, and the town's own, that have lain
    /// BONES_TICKS are gone.
    pub(super) fn fade_bones(&mut self) {
        let tick = self.clock.tick;
        self.foes.retain(|f| tick < f.at + BONES_TICKS);
        self.bodies.retain(|b| tick < b.at + BONES_TICKS);
    }

    /// Something left where someone fell.
    pub(super) fn leave_remains(&mut self, x: f32, y: f32, bones: bool) {
        self.remains.push(Remains { x, y, day: self.clock.day(), bones });
    }

    /// Daily: old remains and ruins are gone.
    pub(super) fn remember(&mut self) {
        let day = self.clock.day();
        self.remains.retain(|r| day - r.day < REMAINS_DAYS);
        self.stains.retain(|s| day.saturating_sub(s.2) < STAIN_DAYS);
        self.logs_lying.retain(|l| day - l.day < LOGS_DAYS);
        self.ruins.retain(|r| day - r.1 < RUIN_DAYS);
    }

    /// A building burned down leaves its charred shell for a while.
    pub(super) fn leave_ruin(&mut self, pose: Pose) {
        self.ruins.push((pose, self.clock.day()));
    }
}
