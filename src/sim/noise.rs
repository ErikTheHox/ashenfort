//! What the player may hear: the sim notes each moment that makes a sound
//! (`Game::sounds`), where it happened, and the window plays those on screen
//! (`app.rs`). Not saved; the window empties it each frame, and with no window
//! only the last few hundred are kept.

use super::Game;

/// A sound a moment makes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Noise {
    /// A raid sets out: a horn, heard everywhere.
    Horn,
    /// A skeleton's blade, and a giant's club, on whoever they strike.
    Blade,
    Club,
    /// A bow loosed, an arrow striking one of the dead.
    Bow,
    ArrowHit,
    /// A ballista loosed, its bolt striking.
    Ballista,
    BoltHit,
    /// A cannon tower's cannon shot, its fire shell bursting.
    Cannon,
    Blast,
    /// A sword on bone.
    Sword,
    /// One of the dead brought down, and a giant.
    Bones,
    GiantFalls,
    /// A soldier or a villager falls.
    Falls,
    /// A wall section clubbed down; a building smashed to a ruin.
    WallFalls,
    Smash,
    /// A building catching fire.
    Alight,
    /// A building finished: the builders' cheer.
    Finished,
    /// Thunder rolling after a storm's flash, and the crack of lightning
    /// striking the ground near the village: both heard everywhere.
    Thunder,
    Strike,
    /// A crystal mine's blast: black powder going off in the rock.
    MineBlast,
    /// A mage tower's bolt of lightning.
    Zap,
    /// A thunder mortar's shot.
    Mortar,
    /// Companies given an order.
    Order,
}

impl Noise {
    pub const ALL: [Noise; 23] = [
        Noise::Horn,
        Noise::Blade,
        Noise::Club,
        Noise::Bow,
        Noise::ArrowHit,
        Noise::Ballista,
        Noise::BoltHit,
        Noise::Cannon,
        Noise::Blast,
        Noise::Sword,
        Noise::Bones,
        Noise::GiantFalls,
        Noise::Falls,
        Noise::WallFalls,
        Noise::Smash,
        Noise::Alight,
        Noise::Finished,
        Noise::Thunder,
        Noise::Strike,
        Noise::MineBlast,
        Noise::Zap,
        Noise::Mortar,
        Noise::Order,
    ];
}

/// A sound heard at (x, y) on the map - or everywhere.
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    pub noise: Noise,
    pub x: f32,
    pub y: f32,
    pub everywhere: bool,
}

/// With no window to empty it, only the latest are kept.
const KEPT: usize = 512;

impl Game {
    /// Notes a sound at (x, y).
    pub(crate) fn hear(&mut self, noise: Noise, x: f32, y: f32) {
        // (A shot riles the lairs near: `Game::keep_lairs`.)
        if matches!(noise, Noise::Cannon | Noise::Blast | Noise::MineBlast | Noise::Mortar) && self.shots.len() < KEPT {
            self.shots.push((x, y));
        }
        self.note(Heard { noise, x, y, everywhere: false });
    }

    /// Notes a sound heard everywhere.
    pub(crate) fn hear_all(&mut self, noise: Noise) {
        self.note(Heard { noise, x: 0.0, y: 0.0, everywhere: true });
    }

    fn note(&mut self, heard: Heard) {
        if self.sounds.len() >= KEPT {
            self.sounds.drain(..KEPT / 2);
        }
        self.sounds.push(heard);
    }
}
