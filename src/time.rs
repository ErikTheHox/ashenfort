//! Calendar derived from the tick counter.

use crate::config::*;
use crate::rng::smoothstep;

pub const SEASON_NAMES: [&str; 4] = ["SPRING", "SUMMER", "AUTUMN", "WINTER"];
pub const SPRING: usize = 0;
pub const SUMMER: usize = 1;
pub const AUTUMN: usize = 2;
pub const WINTER: usize = 3;

/// Position between the four mid-season points: (from, to, blend). Anything
/// seasonal is defined at mid-season and blended in between.
pub fn season_pos(year_frac: f32) -> (usize, usize, f32) {
    let s = (year_frac * 4.0 - 0.5).rem_euclid(4.0);
    let i = (s as usize) % 4;
    (i, (i + 1) % 4, smoothstep(0.15, 0.85, s - s.floor()))
}

#[derive(Clone, Copy)]
pub struct Clock {
    pub tick: u64,
}

impl Clock {
    /// The game starts at dawn on the first day of spring.
    pub fn new() -> Self {
        Clock { tick: DAY_TICKS as u64 / 4 }
    }

    pub fn day(&self) -> u32 {
        (self.tick / DAY_TICKS as u64) as u32
    }

    /// 0 = midnight, 0.5 = noon.
    pub fn day_frac(&self) -> f32 {
        (self.tick % DAY_TICKS as u64) as f32 / DAY_TICKS as f32
    }

    pub fn season(&self) -> usize {
        ((self.day() / SEASON_DAYS) % 4) as usize
    }

    pub fn year(&self) -> u32 {
        self.day() / YEAR_DAYS
    }

    /// 0 = first moment of spring, 1 = last moment of winter.
    pub fn year_frac(&self) -> f32 {
        (self.tick % YEAR_TICKS as u64) as f32 / YEAR_TICKS as f32
    }

    /// Sunrise and sunset as fractions of the day. Summer days are long,
    /// winter days short; work follows the light.
    pub fn sun(&self) -> (f32, f32) {
        let (a, b, t) = season_pos(self.year_frac());
        let mix = |k: [f32; 4]| k[a] + (k[b] - k[a]) * t;
        (mix([0.25, 0.215, 0.25, 0.295]), mix([0.75, 0.80, 0.745, 0.695]))
    }

    /// How much snow lies, 0..=1: it builds up at the start of winter and is
    /// gone by spring.
    pub fn snow(&self) -> f32 {
        let yf = self.year_frac();
        if yf > 0.5 { smoothstep(0.755, 0.83, yf) * (1.0 - smoothstep(0.93, 0.995, yf)) } else { 0.0 }
    }

    pub fn day_of_season(&self) -> u32 {
        self.day() % SEASON_DAYS
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
