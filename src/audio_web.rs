//! The sound device in a browser: the page's own (`web/ashenfort.js`, Web
//! Audio), asked through the functions it adds to macroquad's loader. The
//! sound is not in the program there - 37 MB a page should not fetch before
//! it shows anything - but files beside it (`audio/sfx/NAME.ogg`,
//! `audio/music/NAME.ogg`), which the page fetches one after another once
//! the game runs: the effects all of them, a tune when it is to play. Till
//! an effect has come it is not heard (`secs` says None). And a page may
//! not sound before it has been clicked or a key pressed in it: till then
//! `ready` says no, and nothing is started.
//!
//! The same is asked of this device as of the desktop's (`audio_kira.rs`);
//! what is decided - which sound, how loud, when - is `audio.rs`, the same
//! everywhere. A page with no such functions (an older `ashenfort.js`)
//! answers 0 to everything: silent.

use super::{MUSIC, SFX};

// (Functions of the page's: the loader hands them over as it does its own, as `env`.)
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// The files there are, as text at `at`: the build's version, then
    /// `sfx/NAME` for each effect and `music/NAME` for each tune, one to a
    /// line, in the order they are numbered by below.
    fn af_sound_start(at: *const u8, len: u32);
    fn af_sound_ready() -> u32;
    /// The three tracks' levels (1 is full, 0 silence).
    fn af_sound_volumes(effects: f32, ambience: f32, music: f32);
    /// Effect `k`'s length in seconds; below 0 while it is not there.
    fn af_sound_secs(k: u32) -> f32;
    fn af_sound_play(ambience: u32, k: u32, level: f32, pan: f32, rate: f32) -> u32;
    fn af_sound_bed(bed: u32, k: u32, from: f32);
    fn af_sound_bed_level(bed: u32, level: f32, secs: f32);
    fn af_sound_tune(k: u32, fade_in: f32) -> u32;
    fn af_sound_tune_stop(fade: f32);
    fn af_sound_tune_over() -> u32;
    fn af_sound_audition(k: u32) -> u32;
    fn af_sound_audition_stop() -> u32;
}

pub struct Device {
    /// How many beds have been started.
    beds: u32,
}

/// A loudness in decibels (None: silence) as a level, 1 full: silent from
/// -60 dB down, as the desktop's sound has it.
fn level(db: Option<f32>) -> f32 {
    match db {
        Some(db) if db > -60.0 => 10f32.powf(db / 20.0),
        _ => 0.0,
    }
}

impl Device {
    /// Tells the page which files there are; it begins to fetch them.
    pub fn new() -> Device {
        let mut list = String::from(env!("CARGO_PKG_VERSION"));
        for (name, _) in SFX {
            list += &format!("\nsfx/{name}");
        }
        for (name, _) in MUSIC {
            list += &format!("\nmusic/{name}");
        }
        unsafe { af_sound_start(list.as_ptr(), list.len() as u32) };
        Device { beds: 0 }
    }

    /// Can anything be heard? Not before the page has been clicked or a key
    /// pressed in it (a browser's rule), nor while it is hidden.
    pub fn ready(&self) -> bool {
        unsafe { af_sound_ready() != 0 }
    }

    pub fn volumes(&mut self, effects: Option<f32>, ambience: Option<f32>, music: Option<f32>) {
        unsafe { af_sound_volumes(level(effects), level(ambience), level(music)) };
    }

    pub fn secs(&self, k: usize) -> Option<f32> {
        let secs = unsafe { af_sound_secs(k as u32) };
        (secs > 0.0).then_some(secs)
    }

    pub fn play(&mut self, ambience: bool, k: usize, db: f32, pan: f32, rate: f64) -> bool {
        unsafe { af_sound_play(ambience as u32, k as u32, level(Some(db)), pan, rate as f32) != 0 }
    }

    /// Names effect `k` as the next bed. The page starts it - looped, from
    /// `from` of its length on - when it is first to be heard: a bed is
    /// 20 s of sound, 7 MB once it is unpacked, and most games never hear
    /// them all.
    pub fn bed(&mut self, k: usize, from: f64) {
        unsafe { af_sound_bed(self.beds, k as u32, from as f32) };
        self.beds += 1;
    }

    pub fn bed_volume(&mut self, bed: usize, db: Option<f32>, secs: f32) {
        unsafe { af_sound_bed_level(bed as u32, level(db), secs) };
    }

    pub fn tune(&mut self, k: usize, fade_in: f32) -> bool {
        unsafe { af_sound_tune(k as u32, fade_in) != 0 }
    }

    pub fn tune_stop(&mut self, fade: f32) {
        unsafe { af_sound_tune_stop(fade) };
    }

    pub fn tune_over(&self) -> bool {
        unsafe { af_sound_tune_over() != 0 }
    }

    pub fn audition(&mut self, k: usize) -> bool {
        unsafe { af_sound_audition(k as u32) != 0 }
    }

    pub fn audition_stop(&mut self) -> bool {
        unsafe { af_sound_audition_stop() != 0 }
    }
}
