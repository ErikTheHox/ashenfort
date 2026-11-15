//! Calendar derived from the tick counter.

use crate::config::*;

pub const SEASON_NAMES: [&str; 4] = ["SPRING", "SUMMER", "AUTUMN", "WINTER"];
pub const SPRING: usize = 0;
pub const SUMMER: usize = 1;
pub const AUTUMN: usize = 2;
pub const WINTER: usize = 3;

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

    pub fn day_of_season(&self) -> u32 {
        self.day() % SEASON_DAYS
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
