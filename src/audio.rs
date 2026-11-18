//! The window's sound (`kira`): the effects of what the sim notes
//! (`Game::sounds`), heard where the camera is - those on screen only, quieter
//! the further out it is zoomed and toward the edges, panned to their side,
//! each a little varied. A sound with several takes (`horn`, `bow_1`,
//! `bow_2` ...) plays one of them in turn. With no sound device the game runs
//! silent.

use final_defense::render::Camera;
use final_defense::settings::Settings;
use final_defense::sim::noise::{Heard, Noise};
use kira::sound::static_sound::StaticSoundData;
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, PlaybackRate, Tween};
use std::io::Cursor;

include!(concat!(env!("OUT_DIR"), "/sounds.rs"));

/// The file name (before any `_1`, `_2`) each noise is played from.
fn file_of(noise: Noise) -> &'static str {
    match noise {
        Noise::Horn => "horn",
        Noise::Blade => "blade",
        Noise::Club => "club",
        Noise::Bow => "bow",
        Noise::ArrowHit => "arrow_hit",
        Noise::Ballista => "ballista",
        Noise::BoltHit => "bolt_hit",
        Noise::Sword => "sword",
        Noise::Spear => "spear",
        Noise::Bones => "bones",
        Noise::GiantFalls => "giant_falls",
        Noise::Falls => "falls",
        Noise::WallFalls => "wall_falls",
        Noise::Smash => "smash",
        Noise::Alight => "alight",
        Noise::Finished => "finished",
    }
}

/// Of one noise, at most this many at once in a frame (a volley is heard as a volley, not as forty).
const SAME_AT_ONCE: usize = 3;
/// And at most this many sounds started in a frame.
const AT_ONCE: usize = 8;

/// How a sound noted at (x, y) is heard with the camera where it is: its
/// loudness in decibels and its panning (-1 left to 1 right), or None off
/// screen. `fw`, `fh`: the world frame's size; `zoom`: world pixels a frame
/// pixel.
pub fn heard_as(h: &Heard, cam: &Camera, fw: usize, fh: usize) -> Option<(f32, f32)> {
    if h.everywhere {
        return Some((0.0, 0.0));
    }
    let (fx, fy) = cam.to_frame(fw, fh, h.x, h.y);
    let (hw, hh) = (fw as f32 / 2.0, fh as f32 / 2.0);
    // How far toward the edge of the screen, 0 in the middle, 1 at the edge.
    let (ex, ey) = ((fx as f32 - hw) / hw, (fy as f32 - hh) / hh);
    if ex.abs() > 1.1 || ey.abs() > 1.1 {
        return None;
    }
    // Zoomed out, the world is far away: 4 dB down each step out.
    let far = -4.0 * (cam.zoom.max(1) as f32).log2();
    let edge = -6.0 * ex.abs().max(ey.abs()).min(1.0);
    Some((far + edge, (ex * 0.8).clamp(-1.0, 1.0)))
}

pub struct Audio {
    /// Kept while the game runs: the sound stops when it goes.
    _manager: Option<AudioManager<DefaultBackend>>,
    effects: Option<TrackHandle>,
    /// Every sound effect built in, by name.
    sounds: Vec<(&'static str, StaticSoundData)>,
    /// Which take of each comes next, and a little randomness.
    turn: u32,
    seed: u32,
}

impl Audio {
    /// The sound device and the effects, at the settings' volume; silent if there is no device.
    pub fn new(settings: &Settings) -> Audio {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok();
        let effects = manager.as_mut().and_then(|m| m.add_sub_track(TrackBuilder::new()).ok());
        let sounds = SFX.iter().filter_map(|&(name, bytes)| Some((name, StaticSoundData::from_cursor(Cursor::new(bytes)).ok()?))).collect();
        let mut audio = Audio { _manager: manager, effects, sounds, turn: 0, seed: 0x9E37_79B9 };
        audio.set_volumes(settings);
        audio
    }

    /// The tracks' volumes from the settings (0 to 10; 0 is silence).
    pub fn set_volumes(&mut self, settings: &Settings) {
        let db = |v: u8| if v == 0 { Decibels::SILENCE } else { Decibels(-30.0 * (1.0 - v as f32 / 10.0)) };
        if let Some(t) = self.effects.as_mut() {
            t.set_volume(db(settings.effects), Tween::default());
        }
    }

    /// Plays what the sim noted since the last frame, as heard from the camera; and forgets it.
    pub fn hear(&mut self, sounds: &mut Vec<Heard>, cam: &Camera, fw: usize, fh: usize) {
        let mut started: Vec<Noise> = Vec::new();
        for h in sounds.drain(..) {
            if started.len() >= AT_ONCE || started.iter().filter(|&&n| n == h.noise).count() >= SAME_AT_ONCE {
                continue;
            }
            let Some((db, pan)) = heard_as(&h, cam, fw, fh) else { continue };
            if self.play(file_of(h.noise), db, pan) {
                started.push(h.noise);
            }
        }
    }

    /// Plays a take of `name` at `db` and `pan`, a little varied in loudness
    /// and pitch. False if there is none, or no device.
    fn play(&mut self, name: &str, db: f32, pan: f32) -> bool {
        let takes: Vec<&StaticSoundData> = self.sounds.iter().filter(|(n, _)| *n == name || n.strip_prefix(name).is_some_and(|r| r.starts_with('_') && r[1..].bytes().all(|b| b.is_ascii_digit()))).map(|(_, s)| s).collect();
        let (Some(track), false) = (self.effects.as_mut(), takes.is_empty()) else { return false };
        self.turn = self.turn.wrapping_add(1);
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let wobble = |k: u32| ((self.seed >> k) & 255) as f32 / 255.0 - 0.5;
        let sound = takes[self.turn as usize % takes.len()].volume(Decibels(db + 2.0 * wobble(8))).panning(Panning(pan)).playback_rate(PlaybackRate(1.0 + 0.08 * wobble(16) as f64));
        track.play(sound).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sound built in reads as Ogg, and every noise has a take to play.
    #[test]
    fn every_noise_has_a_sound() {
        for &(name, bytes) in SFX {
            assert!(StaticSoundData::from_cursor(Cursor::new(bytes)).is_ok(), "{name}.ogg does not read");
        }
        let takes = |n: Noise| SFX.iter().filter(|(f, _)| *f == file_of(n) || f.strip_prefix(file_of(n)).is_some_and(|r| r.starts_with('_'))).count();
        for n in Noise::ALL {
            assert!(takes(n) > 0, "no sound for {n:?} ({}.ogg)", file_of(n));
        }
    }

    /// A sound in the middle of the screen is heard at full loudness and
    /// centred; one at the right edge quieter and to the right; one off screen
    /// not at all; zoomed out, quieter; a horn everywhere, at full loudness.
    #[test]
    fn sounds_are_heard_where_the_camera_is() {
        let cam = Camera { x: 500.0, y: 500.0, zoom: 1 };
        let at = |x: f32, y: f32| Heard { noise: Noise::Bow, x, y, everywhere: false };
        let (db, pan) = heard_as(&at(500.0, 500.0), &cam, 200, 100).unwrap();
        assert!(db.abs() < 0.01 && pan.abs() < 0.01);
        let (db, pan) = heard_as(&at(598.0, 500.0), &cam, 200, 100).unwrap();
        assert!(db < -5.0 && pan > 0.7, "at the right edge: {db} dB, pan {pan}");
        assert!(heard_as(&at(800.0, 500.0), &cam, 200, 100).is_none(), "off screen");
        let far = Camera { zoom: 4, ..cam };
        assert!(heard_as(&at(500.0, 500.0), &far, 200, 100).unwrap().0 < -7.0, "zoomed out");
        let horn = Heard { noise: Noise::Horn, x: 0.0, y: 0.0, everywhere: true };
        assert_eq!(heard_as(&horn, &far, 200, 100), Some((0.0, 0.0)));
    }
}
