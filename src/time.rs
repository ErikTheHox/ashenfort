//! Calendar derived from the tick counter.

use crate::config::*;
use crate::rng::{hash01, hash2, smoothstep, vnoise};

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

/// How much snow lies at `year_frac`, 0..=1 (`Clock::snow`): none before
/// winter, building up over its first days, gone by spring.
pub fn snow_at(year_frac: f32) -> f32 {
    let yf = year_frac;
    if yf > 0.5 { smoothstep(0.755, 0.86, yf) * (1.0 - smoothstep(0.90, 0.995, yf)) } else { 0.0 }
}

/// One plant of a kitchen garden at the gardens' `grown` (`Clock::garden`),
/// at its own moment (`roll`, 0 to 1): 0 not there, 1 full. Each comes up
/// (and dies back) over half the season, the first at its start, the last
/// at its end.
pub fn garden_plant(grown: f32, roll: f32) -> f32 {
    ((grown - 0.5 * roll) * 2.0).clamp(0.0, 1.0)
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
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

    /// The first day of the next spring (the year begins with spring).
    pub fn next_spring(&self) -> i32 {
        ((self.day() / (4 * SEASON_DAYS) + 1) * 4 * SEASON_DAYS) as i32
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
        // The same all year (the owner, 2026-11-20): with summer's long days
        // the sun stood high while everyone slept, and the evening's rest
        // looked like a town stopped dead.
        (SUNRISE, SUNSET)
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
        snow_at(self.year_frac())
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

    /// How much of winter's cold there is: all of it in winter, CHILL_SHARE
    /// in the CHILL_DAYS before and after it - not in the first spring.
    pub fn cold(&self) -> f32 {
        let d = self.day_of_season();
        match self.season() {
            WINTER => 1.0,
            AUTUMN if d >= SEASON_DAYS - CHILL_DAYS => CHILL_SHARE,
            SPRING if d < CHILL_DAYS && self.year() > 0 => CHILL_SHARE,
            _ => 0.0,
        }
    }

    /// How far the kitchen gardens stand, 0 (bare beds) to 1 (full), and
    /// whether they are dying back (the owner, 2026-12-08: "slowly die
    /// during the fall and completely be gone during winter as nothing
    /// grows"): they come up through spring, stand full all summer, die
    /// back through autumn and lie bare all winter. Only their look: the
    /// food they give is `GARDEN_DAYS`'.
    pub fn garden(&self) -> (f32, bool) {
        let s = self.year_frac() * 4.0;
        match s as usize {
            0 => (s, false),
            1 => (1.0, false),
            2 => (3.0 - s, true),
            _ => (0.0, true),
        }
    }

    pub fn day_of_season(&self) -> u32 {
        self.day() % SEASON_DAYS
    }

    /// The day's shower, if it has one: when it starts and ends (fractions
    /// of that day; it may run on past midnight) and whether it brings
    /// thunder. Showers are likeliest in autumn, rarer in summer but stormy;
    /// winter brings snow instead. The same for every game, like the wind.
    fn shower(day: u32) -> Option<(f32, f32, bool)> {
        let season = ((day / SEASON_DAYS) % 4) as usize;
        let (odds, storms) = [(0.4, 0.2), (0.3, 0.55), (0.5, 0.1), (0.0, 0.0)][season];
        if hash01(day, 1, 0xA1) >= odds {
            return None;
        }
        let start = hash01(day, 2, 0xA1) * 0.85;
        let length = 0.06 + hash01(day, 3, 0xA1) * 0.24;
        Some((start, start + length, hash01(day, 4, 0xA1) < storms))
    }

    /// The weather now: how hard it rains, how wet the ground still is (it
    /// dries over a third of a day once the rain stops), how much cloud there
    /// is, and whether a storm is overhead.
    pub fn weather(&self) -> Weather {
        let (day, t) = (self.day(), self.day_frac());
        let mut w = Weather { rain: 0.0, wet: 0.0, cloud: smoothstep(0.35, 0.75, vnoise(self.tick as f32 / 9000.0, 3.5, 0x53)) * 0.7, storm: false };
        // Today's shower, and yesterday's if it ran on past midnight.
        for (d, at) in [(day, t), (day.wrapping_sub(1), t + 1.0)] {
            let Some((start, end, storm)) = (day > 0 || d == day).then(|| Clock::shower(d)).flatten() else { continue };
            let rain = smoothstep(start, start + 0.02, at) * (1.0 - smoothstep(end - 0.02, end, at));
            let wet = if at < start { 0.0 } else if at < end { smoothstep(start, start + 0.04, at) } else { 1.0 - smoothstep(end, end + DRY_DAYS, at) };
            w.rain = w.rain.max(rain);
            w.wet = w.wet.max(wet);
            // The sky clouds over a little before and clears a little after.
            w.cloud = w.cloud.max(smoothstep(start - 0.05, start, at) * (1.0 - smoothstep(end, end + 0.05, at)));
            w.storm |= storm && rain > 0.3;
        }
        w
    }

    /// The tick lightning strikes the ground near the village, from the
    /// day's thunderstorm: in LIGHTNING_ODDS of them, about a third of the way
    /// through.
    pub fn strike_tick(day: u32) -> Option<u64> {
        let (start, end, storm) = Clock::shower(day)?;
        if !storm || hash01(day, 5, 0xA1) >= LIGHTNING_ODDS {
            return None;
        }
        let at = start + (end - start) * (0.3 + 0.4 * hash01(day, 6, 0xA1));
        Some(day as u64 * DAY_TICKS as u64 + (at * DAY_TICKS as f32) as u64)
    }

    /// Lightning, in a storm: how bright the flash is now (0..1) and a number
    /// to place its bolt by. A flash comes now and then, flickering twice -
    /// and at the moment of a strike on the ground.
    pub fn flash(&self) -> (f32, u32) {
        let day = self.day();
        let struck = [day, day.wrapping_sub(1)].into_iter().filter_map(Clock::strike_tick).find(|&t| self.tick >= t && self.tick - t < 12);
        if !self.weather().storm && struck.is_none() {
            return (0.0, 0);
        }
        let bucket = (self.tick / LIGHTNING_TICKS) as u32;
        let h = hash2(bucket, 7, 0xB0);
        if h % 3 == 0 && struck.is_none() {
            return (0.0, 0);
        }
        let at = struck.unwrap_or(bucket as u64 * LIGHTNING_TICKS + (h >> 8) as u64 % (LIGHTNING_TICKS - 12));
        let since = self.tick.wrapping_sub(at);
        let bright = match since {
            0..=2 => 1.0,
            3..=4 => 0.25,
            5..=6 => 0.8,
            7..=11 => 0.5 - (since - 7) as f32 * 0.1,
            _ => 0.0,
        };
        (bright, h)
    }
}

/// See `Clock::weather`.
#[derive(Clone, Copy, Debug)]
pub struct Weather {
    /// How hard it is raining, 0..=1.
    pub rain: f32,
    /// How wet the ground is, 0..=1: puddles stand while it is.
    pub wet: f32,
    /// How much of the sky is cloud, 0..=1.
    pub cloud: f32,
    /// Thunder and lightning.
    pub storm: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
