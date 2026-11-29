//! The sound device of the Windows and Linux builds: `kira` over the
//! system's sound, with the sound files built into the program. What
//! `audio.rs` asks of a device - the same of the browser's
//! (`audio_web.rs`): effects played once, the beds looped and faded, a
//! tune streamed, three volumes. With no sound device everything here does
//! nothing, and the game runs silent.

use super::{MUSIC, SFX};
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::sound::{FromFileError, PlaybackState};
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, PlaybackRate, Tween};
use std::io::Cursor;
use std::time::Duration;

pub struct Device {
    /// Kept while the game runs: the sound stops when it goes.
    _manager: Option<AudioManager<DefaultBackend>>,
    effects: Option<TrackHandle>,
    /// The town's life: the beds, work and animals, on a track of their own.
    ambience: Option<TrackHandle>,
    music: Option<TrackHandle>,
    /// Every effect by its place in SFX, read (None: it did not).
    sounds: Vec<Option<StaticSoundData>>,
    /// The beds playing, by the number each was started as.
    beds: Vec<Option<StaticSoundHandle>>,
    tune: Option<StreamingSoundHandle<FromFileError>>,
    /// The sound list's file, to stop it for the next.
    audition: Option<StaticSoundHandle>,
}

/// A loudness in decibels, or silence.
fn level(db: Option<f32>) -> Decibels {
    db.map_or(Decibels::SILENCE, Decibels)
}

fn over(secs: f32) -> Tween {
    Tween { duration: Duration::from_secs_f32(secs), ..Default::default() }
}

impl Device {
    /// The system's sound and the effects read; silent if there is no device.
    pub fn new() -> Device {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok();
        let effects = manager.as_mut().and_then(|m| m.add_sub_track(TrackBuilder::new()).ok());
        let ambience = manager.as_mut().and_then(|m| m.add_sub_track(TrackBuilder::new()).ok());
        let music = manager.as_mut().and_then(|m| m.add_sub_track(TrackBuilder::new()).ok());
        let sounds = SFX.iter().map(|&(_, bytes)| StaticSoundData::from_cursor(Cursor::new(bytes)).ok()).collect();
        Device { _manager: manager, effects, ambience, music, sounds, beds: Vec::new(), tune: None, audition: None }
    }

    /// Can anything be heard? (A device there is; in a browser, a page let to sound.)
    pub fn ready(&self) -> bool {
        self.effects.is_some()
    }

    /// The three tracks' loudness in dB; None is silence.
    pub fn volumes(&mut self, effects: Option<f32>, ambience: Option<f32>, music: Option<f32>) {
        for (track, db) in [(&mut self.effects, effects), (&mut self.ambience, ambience), (&mut self.music, music)] {
            if let Some(t) = track.as_mut() {
                t.set_volume(level(db), Tween::default());
            }
        }
    }

    /// How long effect `k` is, in seconds; None while it cannot be played
    /// (it did not read; in a browser, it is not fetched yet).
    pub fn secs(&self, k: usize) -> Option<f32> {
        Some(self.sounds.get(k)?.as_ref()?.duration().as_secs_f32())
    }

    /// Effect `k` once, on the ambience's track or the effects', at `db`,
    /// panned (-1 left to 1 right) and at `rate` of its speed.
    pub fn play(&mut self, ambience: bool, k: usize, db: f32, pan: f32, rate: f64) -> bool {
        let track = if ambience { self.ambience.as_mut() } else { self.effects.as_mut() };
        let (Some(track), Some(Some(data))) = (track, self.sounds.get(k)) else { return false };
        track.play(data.volume(Decibels(db)).panning(Panning(pan)).playback_rate(PlaybackRate(rate))).is_ok()
    }

    /// Starts effect `k` as the next bed: looped, silent, from `from` (0 to
    /// 1) of its length on - each from a point of its own, so they never
    /// line up.
    pub fn bed(&mut self, k: usize, from: f64) {
        let handle = match (self.ambience.as_mut(), self.sounds.get(k)) {
            (Some(track), Some(Some(data))) => track.play(data.clone().loop_region(..).start_position(data.duration().as_secs_f64() * from).volume(Decibels::SILENCE)).ok(),
            _ => None,
        };
        self.beds.push(handle);
    }

    /// Fades bed number `bed` to `db` (None: silence) over `secs`.
    pub fn bed_volume(&mut self, bed: usize, db: Option<f32>, secs: f32) {
        if let Some(Some(h)) = self.beds.get_mut(bed) {
            h.set_volume(level(db), over(secs));
        }
    }

    /// Starts tune `k` (its place in MUSIC), streamed, fading in over `fade_in` seconds.
    pub fn tune(&mut self, k: usize, fade_in: f32) -> bool {
        let Some(track) = self.music.as_mut() else { return false };
        let Ok(data) = StreamingSoundData::from_cursor(Cursor::new(MUSIC[k].1)) else { return false };
        self.tune = track.play(data.fade_in_tween(Some(over(fade_in)))).ok();
        self.tune.is_some()
    }

    /// The tune playing fades out over `fade` seconds and is let go.
    pub fn tune_stop(&mut self, fade: f32) {
        if let Some(mut h) = self.tune.take() {
            h.stop(over(fade));
        }
    }

    /// Has the tune played to its end (or is there none)?
    pub fn tune_over(&self) -> bool {
        self.tune.as_ref().is_none_or(|h| h.state() == PlaybackState::Stopped)
    }

    /// The sound list's play button: effect `k` as it is - full, in the middle, unvaried.
    pub fn audition(&mut self, k: usize) -> bool {
        let (Some(track), Some(Some(data))) = (self.effects.as_mut(), self.sounds.get(k)) else { return false };
        self.audition = track.play(data.clone()).ok();
        self.audition.is_some()
    }

    /// Stops the file the sound list played. Was it still sounding?
    pub fn audition_stop(&mut self) -> bool {
        self.audition.take().is_some_and(|mut h| {
            let sounding = h.state() == PlaybackState::Playing;
            h.stop(Tween::default());
            sounding
        })
    }
}
