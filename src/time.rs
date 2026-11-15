//! Calendar derived from the tick counter.

use crate::config::*;
use crate::rng::{smoothstep, vnoise};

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

    /// Sunrise and sunset as fractions of the day: light for nine tenths of a
    /// midsummer day and four tenths of a midwinter one, in between in spring
    /// and autumn, changing smoothly through the year.
    pub fn sun(&self) -> (f32, f32) {
        let (a, b, t) = season_pos(self.year_frac());
        let mix = |k: [f32; 4]| k[a] + (k[b] - k[a]) * t;
        (mix([0.175, 0.05, 0.175, 0.30]), mix([0.825, 0.95, 0.825, 0.70]))
    }

    /// When people rise, stop work for the evening, and go home, as fractions
    /// of the day. They follow the light, but even on the longest day they do
    /// not rise before WORK_EARLIEST, work past WORK_LATEST or stay up past
    /// SLEEP_LATEST.
    pub fn schedule(&self) -> (f32, f32, f32) {
        let (rise, set) = self.sun();
        (
            (rise - WAKE_BEFORE_SUNRISE).max(WORK_EARLIEST),
            (set - EVENING_BEFORE_SUNSET).min(WORK_LATEST),
            (set + SLEEP_AFTER_SUNSET).min(SLEEP_LATEST),
        )
    }

    /// How much snow lies, 0..=1: it builds up at the start of winter and is
    /// gone by spring.
    pub fn snow(&self) -> f32 {
        let yf = self.year_frac();
        if yf > 0.5 { smoothstep(0.755, 0.86, yf) * (1.0 - smoothstep(0.90, 0.995, yf)) } else { 0.0 }
    }

    /// The wind: how hard it blows (0 = calm, 1 = a gale) and which way it
    /// blows toward, as a fraction of a full turn. Both drift slowly and are
    /// the same for every game at the same tick.
    pub fn wind(&self) -> (f32, f32) {
        let t = self.tick as f32 / WIND_TICKS;
        let strength = smoothstep(0.2, 0.8, vnoise(t, 0.5, 0x51));
        let toward = vnoise(t * 0.3, 1.5, 0x52) * 2.0;
        (strength, toward.fract())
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
