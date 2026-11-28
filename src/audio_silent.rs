//! The window's sound in a browser: none yet (`dokumentation/website-plan.md`,
//! *The game in a browser*). Stands in for `audio.rs` there, with what the
//! window asks of it and nothing behind: `kira` has no streamed sound in a
//! browser, and the 33 MB of sound are not for a page to fetch.

use ashenfort::render::figure::Act;
use ashenfort::render::Camera;
use ashenfort::settings::Settings;
use ashenfort::sim::building::Kind;
use ashenfort::sim::noise::Heard;
use ashenfort::sim::Game;
use ashenfort::ui::sounds::{Played, Voice};

pub struct Audio {
    pub notes: Vec<Played>,
}

impl Audio {
    pub fn new(_: &Settings) -> Audio {
        Audio { notes: Vec::new() }
    }

    pub fn set_volumes(&mut self, _: &Settings) {}

    pub fn hush(&mut self) {}

    #[allow(clippy::too_many_arguments)]
    pub fn life(&mut self, _: &Game, _: &[(Act, Option<Kind>, f32, f32)], _: &Camera, _: usize, _: usize, _: f32, _: f32, _: Option<&'static str>) {}

    /// What the sim noted since the last frame is forgotten, unheard.
    pub fn hear(&mut self, sounds: &mut Vec<Heard>, _: &Camera, _: usize, _: usize, _: f32) {
        sounds.clear();
    }

    pub fn files() -> Vec<(&'static str, Voice)> {
        Vec::new()
    }

    pub fn playing(&self) -> Vec<Played> {
        Vec::new()
    }

    pub fn audition(&mut self, _: &str) {}
}
