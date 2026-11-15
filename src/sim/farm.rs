//! Farms: wheat spreads outward from the barn over any free ground it can reach.
//!
//! A sweep is a best-first flood from the barn ordered by distance, so the field
//! grows as a rough disc that flows around obstacles. Sowing claims free ground
//! up to a yearly cap; harvesting runs the same sweep over what was sown.

use super::building::Pose;
use crate::config::*;
use crate::rng::{hash2, vnoise};
use crate::time::{AUTUMN, SPRING, SUMMER};
use crate::world::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FarmMode {
    Idle,
    Sow,
    Harvest,
}

const SPAN: i32 = FIELD_RADIUS * 2 + 1;

pub struct Farm {
    pub mode: FarmMode,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
    seen: Vec<bool>,
    /// Pixels sown this year.
    pub sown: u32,
    /// Distance from the barn at which work is currently happening.
    pub front: f32,
    /// Year (+1) in which the last sowing / harvest sweep began: one of each per year.
    sow_year: u32,
    harvest_year: u32,
}

impl Farm {
    pub fn new() -> Farm {
        Farm { mode: FarmMode::Idle, heap: BinaryHeap::new(), seen: Vec::new(), sown: 0, front: 8.0, sow_year: 0, harvest_year: 0 }
    }

    /// Starts or stops sweeps as the seasons turn.
    pub fn season_tick(&mut self, pose: &Pose, world: &World, season: usize, year: u32, year_frac: f32) {
        let sowing_time = season == SPRING || (season == SUMMER && year_frac < 0.40);
        if sowing_time {
            if self.sow_year != year + 1 {
                self.sow_year = year + 1;
                self.sown = 0;
                self.begin(FarmMode::Sow, pose, world);
            }
        } else if season == AUTUMN {
            if self.harvest_year != year + 1 {
                self.harvest_year = year + 1;
                self.begin(FarmMode::Harvest, pose, world);
            }
        } else {
            self.mode = FarmMode::Idle;
        }
    }

    fn begin(&mut self, mode: FarmMode, pose: &Pose, world: &World) {
        self.mode = mode;
        self.heap.clear();
        self.seen.clear();
        self.seen.resize((SPAN * SPAN) as usize, false);
        self.front = 8.0;
        // Seed with the ring of pixels just outside the barn.
        pose.pixels(1.6, |x, y, _, _| {
            if !pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0) {
                self.push(pose.x, pose.y, x, y, world);
            }
        });
    }

    fn push(&mut self, cx: f32, cy: f32, x: i32, y: i32, world: &World) {
        if !world.inside(x, y) {
            return;
        }
        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let d2 = dx * dx + dy * dy;
        if d2 > ((FIELD_RADIUS - 1) * (FIELD_RADIUS - 1)) as f32 {
            return;
        }
        // Distance, bent by smooth noise so fields grow in lobes rather than
        // perfect discs, plus a little grain for a ragged edge.
        let lobes = 0.62 + 0.76 * vnoise(x as f32 / 17.0, y as f32 / 17.0, 31);
        let prio = (d2.sqrt() * lobes * 8.0) as u32 + hash2(x as u32, y as u32, 31) % 28;
        self.heap.push(Reverse((prio, (y as u32) << 16 | x as u32)));
    }

    /// Does one unit of work (one pixel sown or harvested). Returns false when
    /// there was nothing left to do.
    pub fn work(&mut self, cx: f32, cy: f32, world: &mut World) -> bool {
        let (ox, oy) = (cx as i32 - FIELD_RADIUS, cy as i32 - FIELD_RADIUS);
        while let Some(Reverse((_, packed))) = self.heap.pop() {
            let (x, y) = ((packed & 0xFFFF) as i32, (packed >> 16) as i32);
            // How far from the barn this pixel is: where the farmers gather.
            let here = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let (lx, ly) = (x - ox, y - oy);
            if lx < 0 || ly < 0 || lx >= SPAN || ly >= SPAN {
                continue;
            }
            let s = (ly * SPAN + lx) as usize;
            if self.seen[s] {
                continue;
            }
            self.seen[s] = true;
            let i = world.idx(x as usize, y as usize);
            let cov = world.cover[i];
            if !is_arable(world.ground[i]) || world.canopy[i] != 0 || cov >= C_BUILDING {
                continue;
            }
            match self.mode {
                FarmMode::Sow => {
                    // Worn ground is a path: fields stop at it.
                    if world.wear[i] >= WEAR_NO_SOW {
                        continue;
                    }
                    self.spread(cx, cy, x, y, world);
                    if cov == C_SOWN {
                        continue;
                    }
                    world.cover[i] = C_SOWN;
                    world.touch(x as usize, y as usize);
                    self.sown += 1;
                    self.front = here;
                    if self.sown >= FIELD_CAP {
                        self.mode = FarmMode::Idle;
                        self.heap.clear();
                    }
                    return true;
                }
                FarmMode::Harvest => {
                    if cov != C_SOWN && cov != C_STUBBLE {
                        continue;
                    }
                    self.spread(cx, cy, x, y, world);
                    if cov == C_STUBBLE {
                        continue;
                    }
                    world.cover[i] = C_STUBBLE;
                    world.touch(x as usize, y as usize);
                    self.front = here;
                    return true;
                }
                FarmMode::Idle => return false,
            }
        }
        self.mode = FarmMode::Idle;
        false
    }

    fn spread(&mut self, cx: f32, cy: f32, x: i32, y: i32, world: &World) {
        self.push(cx, cy, x + 1, y, world);
        self.push(cx, cy, x - 1, y, world);
        self.push(cx, cy, x, y + 1, world);
        self.push(cx, cy, x, y - 1, world);
    }
}

impl Default for Farm {
    fn default() -> Self {
        Self::new()
    }
}
