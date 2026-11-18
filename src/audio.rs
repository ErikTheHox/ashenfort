//! The window's sound (`kira`): the effects of what the sim notes
//! (`Game::sounds`), heard where the camera is - those on screen only, quieter
//! the further out it is zoomed and toward the edges, panned to their side,
//! each a little varied. A sound with several takes (`horn`, `bow_1`,
//! `bow_2` ...) plays one of them in turn. With no sound device the game runs
//! silent.

use final_defense::render::figure::Act;
use final_defense::render::Camera;
use final_defense::sim::building::Kind;
use final_defense::sim::Game;
use final_defense::world::{is_water, CATTLE, SHEEP};
use kira::sound::static_sound::StaticSoundHandle;
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::sound::{FromFileError, PlaybackState};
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

/// The ambience beds, looped all the time and faded to what is on screen.
const BEDS: [&str; 5] = ["amb_town_day", "amb_town_night", "amb_forest_day", "amb_forest_night", "amb_river"];
/// Seconds of quiet after a tune before it plays again, and of a fade
/// from one tune to the other when the hour turns.
const MUSIC_QUIET: f32 = 25.0;
const MUSIC_FADE: f32 = 6.0;
/// Of the strokes of work drawn in a frame, at most this many are heard.
const BEATS_AT_ONCE: usize = 3;

pub struct Audio {
    /// Kept while the game runs: the sound stops when it goes.
    _manager: Option<AudioManager<DefaultBackend>>,
    effects: Option<TrackHandle>,
    /// The town's life: the beds, work and animals, on a track of their own.
    ambience: Option<TrackHandle>,
    /// Each bed playing, and the level (0 to 1) it was last faded to.
    beds: Vec<(StaticSoundHandle, f32)>,
    /// Seconds to the next animal heard.
    animal_in: f32,
    /// The music: its track, the tune playing (its place in MUSIC) and
    /// seconds of quiet left before the next.
    music_track: Option<TrackHandle>,
    tune: Option<(usize, StreamingSoundHandle<FromFileError>)>,
    quiet: f32,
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
        let mut ambience = manager.as_mut().and_then(|m| m.add_sub_track(TrackBuilder::new()).ok());
        let music_track = manager.as_mut().and_then(|m| m.add_sub_track(TrackBuilder::new()).ok());
        let sounds: Vec<(&'static str, StaticSoundData)> = SFX.iter().filter_map(|&(name, bytes)| Some((name, StaticSoundData::from_cursor(Cursor::new(bytes)).ok()?))).collect();
        // The beds start at once, silent, looped, each at its own point so they never line up.
        let mut beds = Vec::new();
        if let Some(track) = ambience.as_mut() {
            for (k, name) in BEDS.iter().enumerate() {
                let Some((_, data)) = sounds.iter().find(|(n, _)| n == name) else { continue };
                let start = data.duration().as_secs_f64() * k as f64 / BEDS.len() as f64;
                if let Ok(h) = track.play(data.clone().loop_region(..).start_position(start).volume(Decibels::SILENCE)) {
                    beds.push((h, 0.0));
                }
            }
        }
        let mut audio = Audio { _manager: manager, effects, ambience, beds, animal_in: 4.0, music_track, tune: None, quiet: 3.0, sounds, turn: 0, seed: 0x9E37_79B9 };
        audio.set_volumes(settings);
        audio
    }

    /// The tracks' volumes from the settings (0 to 10; 0 is silence).
    pub fn set_volumes(&mut self, settings: &Settings) {
        let db = |v: u8| if v == 0 { Decibels::SILENCE } else { Decibels(-30.0 * (1.0 - v as f32 / 10.0)) };
        if let Some(t) = self.effects.as_mut() {
            t.set_volume(db(settings.effects), Tween::default());
        }
        if let Some(t) = self.ambience.as_mut() {
            t.set_volume(db(settings.ambience), Tween::default());
        }
        if let Some(t) = self.music_track.as_mut() {
            t.set_volume(db(settings.music), Tween::default());
        }
    }

    /// The music for the hour: the day's tune by day, the night's by night,
    /// each played through, then MUSIC_QUIET seconds of quiet, then again;
    /// when the hour turns, the tune playing fades out over MUSIC_FADE and
    /// the other comes in. None wanted: whatever plays fades out.
    fn music(&mut self, want: Option<&str>, dt: f32) {
        let fade = |s: f32| Tween { duration: std::time::Duration::from_secs_f32(s), ..Default::default() };
        let want = want.and_then(|w| MUSIC.iter().position(|&(n, _)| n == w));
        if let Some((k, h)) = self.tune.as_mut() {
            if h.state() == PlaybackState::Stopped {
                self.tune = None;
                self.quiet = MUSIC_QUIET;
            } else if want != Some(*k) {
                h.stop(fade(MUSIC_FADE));
                self.tune = None;
                self.quiet = MUSIC_FADE * 0.6;
            }
        }
        if self.tune.is_some() {
            return;
        }
        self.quiet -= dt;
        let (Some(k), true, Some(track)) = (want, self.quiet <= 0.0, self.music_track.as_mut()) else { return };
        let Ok(data) = StreamingSoundData::from_cursor(Cursor::new(MUSIC[k].1)) else { return };
        if let Ok(h) = track.play(data.fade_in_tween(Some(fade(4.0)))) {
            self.tune = Some((k, h));
        }
    }

    /// Out of a game: the beds fade out.
    pub fn hush(&mut self) {
        self.fade(&[0.0; BEDS.len()]);
        self.music(None, 0.0);
    }

    /// Fades each bed toward its level (0 to 1) over a second, if it has moved.
    fn fade(&mut self, levels: &[f32; BEDS.len()]) {
        for ((h, was), &to) in self.beds.iter_mut().zip(levels) {
            if (to - *was).abs() > 0.03 || (to == 0.0 && *was != 0.0) {
                let db = if to <= 0.01 { Decibels::SILENCE } else { Decibels(-36.0 * (1.0 - to.min(1.0))) };
                h.set_volume(db, Tween { duration: std::time::Duration::from_secs(1), ..Default::default() });
                *was = to;
            }
        }
    }

    /// The town's life as heard from the camera, each frame of a game: the
    /// beds faded to what is on screen and the hour, the strokes of work
    /// drawn (`Renderer::beats`), and now and then an animal by the town.
    pub fn life(&mut self, game: &Game, beats: &[(Act, Option<Kind>, f32, f32)], cam: &Camera, fw: usize, fh: usize, dt: f32) {
        let (town, forest, water) = view_of(game, cam, fw, fh);
        let (rise, set) = game.clock.sun();
        let t = game.clock.day_frac();
        // Day 1, night 0, with half an hour's dusk and dawn between.
        let edge = 0.02;
        let day = ((t - rise + edge) / (2.0 * edge)).clamp(0.0, 1.0).min(((set + edge - t) / (2.0 * edge)).clamp(0.0, 1.0));
        // Zoomed out, the world is far off: quieter, but never gone.
        let far = 1.0 / (cam.zoom.max(1) as f32).sqrt().max(1.0);
        let town = town * far;
        let wild = (forest * far).max(0.08 * (1.0 - town));
        self.fade(&[town * day, town * (1.0 - day), wild * day, wild * (1.0 - day), water * far]);
        self.music(Some(if day >= 0.5 { "town_day" } else { "town_night" }), dt);
        // The strokes of work: those nearest the middle of the screen first.
        let centre = (cam.x, cam.y);
        let mut near: Vec<&(Act, Option<Kind>, f32, f32)> = beats.iter().collect();
        near.sort_by(|a, b| (a.2 - centre.0).hypot(a.3 - centre.1).total_cmp(&(b.2 - centre.0).hypot(b.3 - centre.1)));
        for &&(act, trade, x, y) in near.iter().take(BEATS_AT_ONCE) {
            let name = match act {
                Act::Chop => "axe",
                Act::Hammer if matches!(trade, Some(Kind::Smithy | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Smelter)) => "anvil",
                Act::Hammer => "hammer",
                Act::Saw => "saw",
                Act::Mow => "scythe",
                Act::Dig => "spade",
                Act::Pitch => "fork",
                _ => continue,
            };
            let h = Heard { noise: Noise::Finished, x, y, everywhere: false };
            if let Some((db, pan)) = heard_as(&h, cam, fw, fh) {
                self.play_on(true, name, db - 6.0, pan);
            }
        }
        // Now and then an animal: hens and a dog among the people on screen,
        // cattle or sheep by a farm that keeps them.
        self.animal_in -= dt;
        if self.animal_in <= 0.0 {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.animal_in = 5.0 + (self.seed >> 24) as f32 / 255.0 * 9.0;
            let on_screen = |x: f32, y: f32| heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh);
            let herd = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Farm).filter_map(|b| b.sweep.as_ref().filter(|s| s.fenced && s.herd > 0).map(|s| (s.animals, b.pose.x, b.pose.y))).find(|&(_, x, y)| on_screen(x, y).is_some());
            let villager = game.npcs.iter().filter(|n| n.visible()).nth(self.seed as usize % 7).map(|n| (n.x, n.y)).filter(|&(x, y)| on_screen(x, y).is_some());
            let pick = match (herd, villager) {
                (Some((CATTLE, x, y)), _) if self.seed & 1 == 0 => Some(("cow", x, y)),
                (Some((SHEEP, x, y)), _) if self.seed & 1 == 0 => Some(("sheep", x, y)),
                (_, Some((x, y))) => Some((if self.seed & 2 == 0 { "hen" } else { "dog" }, x, y)),
                _ => None,
            };
            if let Some((name, x, y)) = pick
                && let Some((db, pan)) = on_screen(x, y)
            {
                self.play_on(true, name, db - 8.0, pan);
            }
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
        self.play_on(false, name, db, pan)
    }

    /// As `play`, on the ambience's track or the effects'.
    fn play_on(&mut self, ambience: bool, name: &str, db: f32, pan: f32) -> bool {
        let takes: Vec<&StaticSoundData> = self.sounds.iter().filter(|(n, _)| *n == name || n.strip_prefix(name).is_some_and(|r| r.starts_with('_') && r[1..].bytes().all(|b| b.is_ascii_digit()))).map(|(_, s)| s).collect();
        let track = if ambience { self.ambience.as_mut() } else { self.effects.as_mut() };
        let (Some(track), false) = (track, takes.is_empty()) else { return false };
        self.turn = self.turn.wrapping_add(1);
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let wobble = |k: u32| ((self.seed >> k) & 255) as f32 / 255.0 - 0.5;
        let sound = takes[self.turn as usize % takes.len()].volume(Decibels(db + 2.0 * wobble(8))).panning(Panning(pan)).playback_rate(PlaybackRate(1.0 + 0.08 * wobble(16) as f64));
        track.play(sound).is_ok()
    }
}

/// What fills the screen, each 0 to 1: the town (its people, and its
/// buildings), the forest (trees) and water (rivers and lakes, the sea).
pub fn view_of(game: &Game, cam: &Camera, fw: usize, fh: usize) -> (f32, f32, f32) {
    let w = &game.world;
    let (mut trees, mut wet, mut built, mut n) = (0, 0, 0, 0);
    for j in 0..9 {
        for i in 0..9 {
            let (x, y) = cam.to_world(fw, fh, (fw * (2 * i + 1) / 18) as i32, (fh * (2 * j + 1) / 18) as i32);
            if !w.inside(x as i32, y as i32) {
                continue;
            }
            let k = w.idx(x as usize, y as usize);
            n += 1;
            trees += (w.canopy[k] != 0) as u32;
            wet += is_water(w.ground[k]) as u32;
            built += (w.cover[k] >= final_defense::world::C_BUILDING) as u32;
        }
    }
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    let people = game.npcs.iter().filter(|p| p.visible() && p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1).count();
    let share = |c: u32| if n == 0 { 0.0 } else { c as f32 / n as f32 };
    let town = (people as f32 / 25.0 + share(built) * 3.0).min(1.0);
    (town, (share(trees) * 1.6).min(1.0), (share(wet) * 3.0).min(1.0))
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

    /// The day's and the night's tunes are built in, and open as streams.
    #[test]
    fn the_town_has_its_tunes() {
        for name in ["town_day", "town_night"] {
            let (_, bytes) = MUSIC.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}.ogg"));
            assert!(StreamingSoundData::from_cursor(Cursor::new(*bytes)).is_ok(), "{name}.ogg does not open");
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
