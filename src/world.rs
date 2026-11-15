//! The world: four byte layers over a square pixel map, plus map generation.

use crate::config::*;
use crate::rng::{fbm, hash01, hash2};
use rayon::prelude::*;

// Ground types.
pub const G_GRASS: u8 = 0;
pub const G_GRASS_DRY: u8 = 1;
pub const G_DIRT: u8 = 2;
pub const G_ROCK: u8 = 3;
pub const G_SAND: u8 = 4;
pub const G_WATER: u8 = 5;
pub const G_DEEP: u8 = 6;
pub const GROUND_KINDS: usize = 7;

// Cover: fields, then building materials.
pub const C_NONE: u8 = 0;
pub const C_SOWN: u8 = 1;
pub const C_STUBBLE: u8 = 2;
/// Everything from here up is part of a building and blocks movement.
pub const C_BUILDING: u8 = 16;
pub const M_EDGE: u8 = 16;
/// Four roof styles, three shades each (lit, mid, dark): M_ROOF + style * 3 + shade.
pub const M_ROOF: u8 = 17;
pub const M_ROOF_END: u8 = 29;
pub const M_RIDGE: u8 = 29;
pub const M_CHIMNEY: u8 = 30;
pub const M_DOOR: u8 = 31;
pub const M_STONE: u8 = 32;
pub const M_EMBER: u8 = 33;
pub const M_HAY: u8 = 34;
pub const M_BANNER: u8 = 35;
pub const M_ASH: u8 = 36;
/// A building site: bare earth inside a timber frame.
pub const M_SITE: u8 = 37;
pub const M_FRAME: u8 = 38;
pub const MATERIALS: usize = 40;

// Canopy: 0 = none, then three shades (lit, mid, dark) each of two deciduous
// species (1-3, 4-6) and conifers (7-9).
pub const CANOPY_KINDS: usize = 10;

pub struct World {
    pub size: usize,
    pub ground: Vec<u8>,
    pub cover: Vec<u8>,
    pub wear: Vec<u8>,
    pub canopy: Vec<u8>,
    /// One flag per CHUNK x CHUNK block: true if any pixel in it may have wear.
    pub chunk_worn: Vec<bool>,
    /// True if something that affects walking cost changed in the chunk since
    /// navigation last looked at it.
    pub chunk_dirty: Vec<bool>,
}

#[inline]
pub fn is_water(g: u8) -> bool {
    g >= G_WATER
}

#[inline]
pub fn is_arable(g: u8) -> bool {
    g <= G_DIRT
}

impl World {
    /// A flat grass world, for tests.
    pub fn blank(size: usize) -> World {
        assert!(size.is_multiple_of(CHUNK));
        let n = size * size;
        let chunks = (size / CHUNK) * (size / CHUNK);
        World {
            size,
            ground: vec![G_GRASS; n],
            cover: vec![C_NONE; n],
            wear: vec![0; n],
            canopy: vec![0; n],
            chunk_worn: vec![false; chunks],
            chunk_dirty: vec![false; chunks],
        }
    }

    /// A clearing in the middle, forest thickening toward the edges, lakes and rock.
    pub fn generate(size: usize, seed: u64) -> World {
        let mut w = World::blank(size);
        let s = seed as u32 ^ (seed >> 32) as u32;
        let half = size as f32 / 2.0;

        w.ground.par_chunks_mut(size).enumerate().for_each(|(y, row)| {
            for (x, g) in row.iter_mut().enumerate() {
                let (fx, fy) = (x as f32, y as f32);
                let d = ((fx - half).powi(2) + (fy - half).powi(2)).sqrt() / half;
                // Per-pixel jitter turns hard patch borders into dithered ones.
                let j = (hash01(x as u32, y as u32, s ^ 0xCC) - 0.5) * 0.045;
                // Keep the starting area dry.
                let dry = (0.30 - d).max(0.0) * 0.5;
                let lake = fbm(fx / 420.0, fy / 420.0, 4, s ^ 0x11) + dry;
                *g = if lake < 0.275 {
                    G_DEEP
                } else if lake < 0.305 {
                    G_WATER
                } else if lake + j * 0.3 < 0.32 {
                    G_SAND
                } else {
                    let rock = fbm(fx / 150.0, fy / 150.0, 4, s ^ 0x22) + j;
                    let patch = fbm(fx / 60.0, fy / 60.0, 3, s ^ 0x33) + j;
                    if rock > 0.715 {
                        G_ROCK
                    } else if patch > 0.70 {
                        G_DIRT
                    } else if patch < 0.40 {
                        G_GRASS_DRY
                    } else {
                        G_GRASS
                    }
                };
            }
        });

        // Trees on a jittered grid; later trees overlap earlier ones.
        const STEP: usize = 6;
        for gy in 0..size / STEP {
            for gx in 0..size / STEP {
                let (ux, uy) = (gx as u32, gy as u32);
                let tx = (gx * STEP) as f32 + hash01(ux, uy, s ^ 0x44) * STEP as f32;
                let ty = (gy * STEP) as f32 + hash01(ux, uy, s ^ 0x55) * STEP as f32;
                let g = w.ground[(ty as usize).min(size - 1) * size + (tx as usize).min(size - 1)];
                if is_water(g) || g == G_SAND {
                    continue;
                }
                let mut p = forest_density(tx, ty, half, s);
                if g == G_ROCK {
                    p *= 0.15;
                }
                if hash01(ux, uy, s ^ 0x66) >= p {
                    continue;
                }
                let r = 2.6 + hash01(ux, uy, s ^ 0x77) * 3.2;
                let conifer = hash01(ux, uy, s ^ 0x88) < fbm(tx / 300.0, ty / 300.0, 2, s ^ 0x99) * 1.3 - 0.35;
                let species = if conifer { 2 } else { (hash2(ux, uy, s ^ 0xDD) % 5 < 2) as u8 };
                w.stamp_tree(tx, ty, r, species);
            }
        }
        w
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.size + x
    }

    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.size && (y as usize) < self.size
    }

    fn stamp_tree(&mut self, cx: f32, cy: f32, r: f32, species: u8) {
        let base = 1 + species * 3;
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                if !self.inside(x, y) {
                    continue;
                }
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d2 = dx * dx + dy * dy;
                if d2 > r * r {
                    continue;
                }
                let i = self.idx(x as usize, y as usize);
                if is_water(self.ground[i]) {
                    continue;
                }
                // Lit from the north-west, dark rim on the far side.
                let lit = (-dx - dy) / (r * 1.414);
                let rim = d2 > (r - 1.1) * (r - 1.1);
                let shade = if lit > 0.28 {
                    0
                } else if lit < -0.30 || (rim && lit < 0.05) {
                    2
                } else {
                    1
                };
                self.canopy[i] = base + shade;
            }
        }
    }

    /// Adds wear to one pixel, with its side effects: crops are trampled and
    /// canopy over a busy trail is worn away.
    #[inline]
    pub fn add_wear(&mut self, x: usize, y: usize, amount: u8) {
        let i = y * self.size + x;
        let w = self.wear[i].saturating_add(amount);
        self.wear[i] = w;
        let c = (y / CHUNK) * (self.size / CHUNK) + x / CHUNK;
        self.chunk_worn[c] = true;
        self.chunk_dirty[c] = true;
        if w > WEAR_KILLS_CROP && (self.cover[i] == C_SOWN || self.cover[i] == C_STUBBLE) {
            self.cover[i] = C_NONE;
        }
        if w > WEAR_KILLS_CANOPY && self.canopy[i] != 0 {
            self.canopy[i] = 0;
        }
    }

    /// Notes that the cover at a pixel changed (a field was sown or cut).
    #[inline]
    pub fn touch(&mut self, x: usize, y: usize) {
        self.chunk_dirty[(y / CHUNK) * (self.size / CHUNK) + x / CHUNK] = true;
    }

    /// Wear left by one footstep: the pixel itself and a little on its neighbours.
    pub fn footstep(&mut self, x: i32, y: i32) {
        if x < 1 || y < 1 || x as usize >= self.size - 1 || y as usize >= self.size - 1 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        self.add_wear(x, y, WEAR_STEP);
        self.add_wear(x + 1, y, WEAR_SPILL);
        self.add_wear(x - 1, y, WEAR_SPILL);
        self.add_wear(x, y + 1, WEAR_SPILL);
        self.add_wear(x, y - 1, WEAR_SPILL);
    }

    /// Decays a slice of the worn chunks; every chunk gets its turn once per
    /// WEAR_DECAY_TICKS. Decay is proportional, so wear settles at a level that
    /// reflects traffic instead of being all or nothing.
    pub fn decay_wear(&mut self, tick: u64) {
        let per_row = self.size / CHUNK;
        let chunks = per_row * per_row;
        let phase = (tick % WEAR_DECAY_TICKS as u64) as usize;
        let mut c = phase;
        while c < chunks {
            if self.chunk_worn[c] {
                let (cx, cy) = (c % per_row, c / per_row);
                let mut any = false;
                for y in cy * CHUNK..(cy + 1) * CHUNK {
                    let row = &mut self.wear[y * self.size + cx * CHUNK..y * self.size + (cx + 1) * CHUNK];
                    for w in row.iter_mut() {
                        if *w > 0 {
                            *w -= (*w >> 5).max(1);
                            any |= *w > 0;
                        }
                    }
                }
                self.chunk_worn[c] = any;
                self.chunk_dirty[c] = true;
            }
            c += WEAR_DECAY_TICKS as usize;
        }
    }

    /// Digest of the whole world, for the determinism test. Blocks are hashed
    /// with their index and summed, so the parallel reduction order cannot matter.
    pub fn checksum(&self) -> u64 {
        let fold = |v: &Vec<u8>| -> u64 {
            v.par_chunks(4096)
                .enumerate()
                .map(|(i, c)| {
                    let mut h = 0xCBF2_9CE4_8422_2325u64 ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    for &b in c {
                        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01B3);
                    }
                    h
                })
                .reduce(|| 0, |a, b| a.wrapping_add(b))
        };
        fold(&self.ground) ^ fold(&self.cover).rotate_left(13) ^ fold(&self.wear).rotate_left(29) ^ fold(&self.canopy).rotate_left(43)
    }
}

/// Chance of a tree at a point: ~0 in the central clearing, ~1 near the edges,
/// with glades cut by low-frequency noise.
fn forest_density(x: f32, y: f32, half: f32, seed: u32) -> f32 {
    let d = ((x - half).powi(2) + (y - half).powi(2)).sqrt() / half;
    let f = fbm(x / 380.0, y / 380.0, 4, seed ^ 0xAA);
    let v = f + (d - 0.46) * 0.85 - 0.5;
    // A few lone trees everywhere.
    let lone = if hash2(x as u32 / 24, y as u32 / 24, seed ^ 0xBB).is_multiple_of(7) { 0.035 } else { 0.004 };
    (v * 7.0).clamp(lone, 0.93)
}
