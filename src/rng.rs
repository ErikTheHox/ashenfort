//! Deterministic randomness: a small PRNG, an integer hash and value noise.

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0xD1B5_4A32_D192_ED03)
    }

    /// splitmix64
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }

    /// Uniform integer in [0, n).
    pub fn below(&mut self, n: u32) -> u32 {
        (((self.next_u64() >> 32) * n as u64) >> 32) as u32
    }

    pub fn state(&self) -> u64 {
        self.0
    }
}

#[inline]
pub fn hash2(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x85EB_CA6B) ^ y.wrapping_mul(0xC2B2_AE35) ^ seed.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Hash mapped to [0, 1).
#[inline]
pub fn hash01(x: u32, y: u32, seed: u32) -> f32 {
    (hash2(x, y, seed) >> 8) as f32 / 16_777_216.0
}

/// Smooth value noise in [0, 1).
pub fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor());
    let (ix, iy) = (xf as i32 as u32, yf as i32 as u32);
    let (tx, ty) = (x - xf, y - yf);
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let a = hash01(ix, iy, seed);
    let b = hash01(ix.wrapping_add(1), iy, seed);
    let c = hash01(ix, iy.wrapping_add(1), seed);
    let d = hash01(ix.wrapping_add(1), iy.wrapping_add(1), seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

/// Fractal value noise in [0, 1), centred on 0.5.
pub fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut amp, mut freq, mut sum, mut norm) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    for o in 0..octaves {
        sum += vnoise(x * freq, y * freq, seed.wrapping_add(o * 1013)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A square of smooth fractal noise that tiles seamlessly, as bytes. Used by
/// the renderer for anything that should come in patches rather than specks.
pub fn tile_noise(size: usize, seed: u32) -> Vec<u8> {
    let lattice = |x: i32, y: i32, period: i32, s: u32| hash01(x.rem_euclid(period) as u32, y.rem_euclid(period) as u32, s);
    let mut out = vec![0u8; size * size];
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut norm, mut amp) = (0.0f32, 0.0f32, 1.0f32);
            // Octaves with 8, 16 and 32 cells across the tile.
            for (o, cells) in [8i32, 16, 32].iter().enumerate() {
                let (fx, fy) = (x as f32 * *cells as f32 / size as f32, y as f32 * *cells as f32 / size as f32);
                let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
                let (tx, ty) = (fx - ix as f32, fy - iy as f32);
                let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
                let s = seed.wrapping_add(o as u32 * 977);
                let top = lattice(ix, iy, *cells, s) + (lattice(ix + 1, iy, *cells, s) - lattice(ix, iy, *cells, s)) * sx;
                let bot = lattice(ix, iy + 1, *cells, s) + (lattice(ix + 1, iy + 1, *cells, s) - lattice(ix, iy + 1, *cells, s)) * sx;
                sum += (top + (bot - top) * sy) * amp;
                norm += amp;
                amp *= 0.5;
            }
            // Stretch the middle of the range so the bytes use most of 0..255.
            out[y * size + x] = (((sum / norm - 0.5) * 2.2 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    out
}
