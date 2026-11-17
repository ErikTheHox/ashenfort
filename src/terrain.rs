//! The land's height on a coarse grid, and what water does on it.

/// Values on a square grid of `cell`-pixel squares, read smoothly between
/// the squares' middles.
pub struct Grid {
    pub n: usize,
    pub cell: f32,
    pub v: Vec<f32>,
}

impl Grid {
    /// A grid of `n` x `n` squares, each filled by `f` at the square's middle (in pixels).
    pub fn build(n: usize, cell: usize, f: impl Fn(f32, f32) -> f32 + Sync) -> Grid {
        use rayon::prelude::*;
        let mut v = vec![0.0f32; n * n];
        v.par_chunks_mut(n).enumerate().for_each(|(cy, row)| {
            for (cx, h) in row.iter_mut().enumerate() {
                *h = f((cx as f32 + 0.5) * cell as f32, (cy as f32 + 0.5) * cell as f32);
            }
        });
        Grid { n, cell: cell as f32, v }
    }

    /// The value at a pixel, smoothly between the squares' middles.
    #[inline]
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let n = self.n;
        let (gx, gy) = ((x / self.cell - 0.5).max(0.0), (y / self.cell - 0.5).max(0.0));
        let (x0, y0) = ((gx as usize).min(n - 1), (gy as usize).min(n - 1));
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (tx, ty) = ((gx - x0 as f32).min(1.0), (gy - y0 as f32).min(1.0));
        let at = |cx: usize, cy: usize| self.v[cy * n + cx];
        let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
        let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
        top + (bottom - top) * ty
    }
}
