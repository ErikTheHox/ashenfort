//! The standing world kept from frame to frame (painted, in the window:
//! `Renderer::kept`; `dokumentation/painted-far-plan.md`, phase B step 2).
//!
//! `world_pass` works out every pixel of the frame every frame - the ground,
//! what stands on it, the light on the painting's holes, the masks the
//! window paints by - though next to nothing of it changes from one frame to
//! the next. Here it is worked out in tiles of `KEPT_TILE` frame pixels, each
//! a square of the map at the view's own step (`Camera::zoom` world pixels
//! to a frame pixel), and kept: a frame copies the tiles in view into itself
//! and makes anew only
//! - those not kept yet (the view glided onto them, or stepped in or out);
//! - those a building in them changed in (placed, finished, pulled down,
//!   set alight: `Kept::seen`) - at once, so what the player does shows on
//!   the frame it is done;
//! - those with something glowing in them (embers, lit windows), when the
//!   fires' flicker steps;
//! - and the rest in turn, a `KEPT_ROUND`th of the view a frame: wear, crops,
//!   felled trees, snow, the hour's shadows and colours all come within
//!   that many frames ("lie wherever it cannot be seen": a road wears in
//!   half a second late).
//!
//! The tiles lie in buffers a little larger than the frame, each at its
//! place on the map modulo the buffer's size - so a tile keeps its place
//! while the view glides, and the window's textures of the same layout
//! (`painted/ground.rs`) take only the tiles made anew.

use super::palette::Pal;
use super::{painted_buildings, painted_strips, world_pass, Camera, Frame};
use crate::world::M_EMBER;
use crate::config::{IN_BROWSER, KEPT_ROUND, KEPT_TILE};
use crate::sim::Game;
use rayon::prelude::*;

/// How many tiles round the view are kept made ahead. None in a browser:
/// its buffers are a power of two across, and two tiles more would double
/// them (a 4K frame's 4096 to 8192, past many a card's largest texture).
const RING: i32 = if IN_BROWSER { 0 } else { 1 };
const T: usize = KEPT_TILE;

/// What a tile's place in the buffers holds.
#[derive(Clone, Copy, Default)]
struct Slot {
    /// Which tile of the map (its place across and down, in tiles), if any.
    key: Option<(i32, i32)>,
    /// Something in it changed: made again this frame.
    urgent: bool,
    /// Something in it glows by the fires' flicker.
    lively: bool,
    /// Which of the land's codes it bears (`Renderer::land`: bit c).
    shown: u32,
    /// Which making of a tile this was, of all (`Kept::made`).
    stamp: u32,
}

/// A tile made this frame, for the window: its place on the map in tiles,
/// and whether its place in the buffers held another till now (or none).
#[derive(Clone, Copy)]
pub struct Fresh {
    pub tile: (i32, i32),
    pub new: bool,
}

#[derive(Default)]
pub struct Kept {
    /// World pixels to a pixel of the tiles, and the buffers' size in tiles.
    zoom: i32,
    tiles: (usize, usize),
    /// The frame's pixels as `world_pass` leaves them, the bare ground and
    /// the land's codes (`Renderer::dirt`, `Renderer::land`): `size()`
    /// pixels, each at its place on the map modulo that.
    pub px: Vec<[u8; 4]>,
    pub dirt: Vec<u8>,
    pub land: Vec<u8>,
    slots: Vec<Slot>,
    /// Where the round has come to, among the view's tiles.
    turn: usize,
    flicker: u32,
    /// How many tiles have been made in all.
    made: u32,
    /// Each building as last seen: what of it shows in a tile, and the
    /// square of the map it may show in (its middle, its reach).
    seen: Vec<Option<(u64, (f32, f32, f32))>>,
    /// The tiles made this frame.
    pub fresh: Vec<Fresh>,
    /// The frame's place in the buffers: its first pixel's on the map, in
    /// frame pixels; and its size.
    pub at: (i32, i32),
    pub frame: (usize, usize),
}

/// The buffers of one tile being made.
struct Made {
    frame: Frame,
    dirt: Vec<u8>,
    woods: Vec<u8>,
    land: Vec<u8>,
}

/// A pointer to the buffers, for tiles written each by a thread of its own
/// (no two tiles share a pixel).
#[derive(Clone, Copy)]
struct Raw<X>(*mut X);
unsafe impl<X> Send for Raw<X> {}
unsafe impl<X> Sync for Raw<X> {}

impl<X> Raw<X> {
    fn get(self) -> *mut X {
        self.0
    }
}

/// How many tiles have been made, by every `Kept` there has been: a tile's stamp.
static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

impl Kept {
    /// The buffers' size in pixels, across and down.
    pub fn size(&self) -> (usize, usize) {
        (self.tiles.0 * T, self.tiles.1 * T)
    }

    /// World pixels to a pixel of the tiles.
    pub fn zoom(&self) -> i32 {
        self.zoom
    }

    /// Where pixel (gx, gy) of the map at this step lies in the buffers.
    #[inline]
    pub fn idx(&self, gx: i32, gy: i32) -> usize {
        let (w, h) = self.size();
        gy.rem_euclid(h as i32) as usize * w + gx.rem_euclid(w as i32) as usize
    }

    fn slot(&self, (tx, ty): (i32, i32)) -> usize {
        ty.rem_euclid(self.tiles.1 as i32) as usize * self.tiles.0 + tx.rem_euclid(self.tiles.0 as i32) as usize
    }

    /// Whether tile `tile` of the map is kept (made at some time, and its
    /// place not taken by another since).
    pub fn holds(&self, tile: (i32, i32)) -> bool {
        self.slots.get(self.slot(tile)).is_some_and(|s| s.key == Some(tile))
    }

    /// The tiles of the map a frame at `at` (`Kept::at`) of `frame` pixels
    /// shows: first and last across, first and last down.
    fn view(at: (i32, i32), frame: (usize, usize)) -> ((i32, i32), (i32, i32)) {
        let t = T as i32;
        ((at.0.div_euclid(t), (at.0 + frame.0 as i32 - 1).div_euclid(t)), (at.1.div_euclid(t), (at.1 + frame.1 as i32 - 1).div_euclid(t)))
    }

    /// Whether the frame shows tile `tile` of the map.
    pub fn shows(&self, (tx, ty): (i32, i32)) -> bool {
        let ((x0, x1), (y0, y1)) = Self::view(self.at, self.frame);
        tx >= x0 && tx <= x1 && ty >= y0 && ty <= y1
    }

    /// The tiles of the map the frame shows, and which making each is of
    /// (another number each time a tile is made).
    /// With them, the tiles of the ring round the view made ahead.
    pub fn view_tiles(&self) -> Vec<((i32, i32), u32)> {
        let ((x0, x1), (y0, y1)) = Self::view(self.at, self.frame);
        let seen = move |(tx, ty): (i32, i32)| tx >= x0 && tx <= x1 && ty >= y0 && ty <= y1;
        (y0 - RING..=y1 + RING).flat_map(|ty| (x0 - RING..=x1 + RING).map(move |tx| (tx, ty))).filter(|&tile| seen(tile) || self.holds(tile)).map(|tile| (tile, self.slots[self.slot(tile)].stamp)).collect()
    }

    /// Which of the land's codes the frame's tiles bear (bit c).
    pub fn shown(&self) -> u32 {
        let ((x0, x1), (y0, y1)) = Self::view(self.at, self.frame);
        (y0..=y1).flat_map(|ty| (x0..=x1).map(move |tx| (tx, ty))).fold(0, |a, tile| a | self.slots[self.slot(tile)].shown)
    }

    /// What of a building shows in a tile's pixels (not how far a site has
    /// come: its picture is the window's), and where.
    fn seen_of(game: &Game) -> Vec<Option<(u64, (f32, f32, f32))>> {
        game.buildings
            .iter()
            .map(|b| {
                let b = b.as_ref()?;
                let p = b.pose;
                let what = (p.kind as u64) | (b.built as u64) << 16 | ((b.burning > 0) as u64) << 17 | (b.style as u64) << 18 | (p.span as u64) << 26 | (p.mirror as u64) << 34;
                let place = (p.x.to_bits() as u64) << 32 | p.y.to_bits() as u64;
                // (Its shadow and the ground cleared round it reach a little further.)
                Some((what ^ place.rotate_left(13) ^ ((p.dx.to_bits() as u64) << 7 | p.dy.to_bits() as u64).rotate_left(29), (p.x, p.y, p.radius() + 16.0)))
            })
            .collect()
    }

    /// Makes the tiles the frame needs (see the module's words), for a frame
    /// of `frame` pixels seen by `cam`; `fresh` lists them after.
    #[allow(clippy::too_many_arguments)]
    pub fn keep(&mut self, game: &Game, cam: &Camera, pal: &Pal, noise: &[u8], flicker: u32, gust: (f32, f32), shadow: [(i32, i32); 8], frame: (usize, usize)) {
        let z = cam.zoom;
        // (A tile more than the frame is across: it does not begin on one.)
        let fit = |n: usize| {
            // (And one more on either side, made ahead: `RING`.)
            let tiles = n.div_ceil(T) + 1 + 2 * RING as usize;
            // (A browser's textures repeat only at a power of two.)
            if IN_BROWSER { tiles.next_power_of_two() } else { tiles }
        };
        let tiles = (fit(frame.0), fit(frame.1));
        if (z, tiles) != (self.zoom, self.tiles) {
            (self.zoom, self.tiles) = (z, tiles);
            let n = tiles.0 * T * tiles.1 * T;
            self.px = vec![[0; 4]; n];
            self.dirt = vec![0; n];
            self.land = vec![0; n];
            self.slots = vec![Slot::default(); tiles.0 * tiles.1];
        }
        let (ox, oy) = cam.origin(frame.0, frame.1);
        (self.at, self.frame) = ((ox / z, oy / z), frame);
        let ((x0, x1), (y0, y1)) = Self::view(self.at, frame);
        // The buildings that changed since the last frame: their tiles at once.
        let seen = Self::seen_of(game);
        for i in 0..seen.len().max(self.seen.len()) {
            let (was, is) = (self.seen.get(i).copied().flatten(), seen.get(i).copied().flatten());
            if was.map(|s| s.0) == is.map(|s| s.0) {
                continue;
            }
            for (x, y, r) in [was, is].into_iter().flatten().map(|s| s.1) {
                let span = (T as i32 * z) as f32;
                let tile = |v: f32| (v / span).floor() as i32;
                for ty in tile(y - r).max(y0 - RING)..=tile(y + r).min(y1 + RING) {
                    for tx in tile(x - r).max(x0 - RING)..=tile(x + r).min(x1 + RING) {
                        let slot = self.slot((tx, ty));
                        self.slots[slot].urgent = true;
                    }
                }
            }
        }
        self.seen = seen;
        // Which to make: the missing, the changed, the glowing as the
        // flicker steps - and a share of the others, in turn.
        let flickered = std::mem::replace(&mut self.flicker, flicker) != flicker;
        let view: Vec<(i32, i32)> = (y0..=y1).flat_map(|ty| (x0..=x1).map(move |tx| (tx, ty))).collect();
        let mut todo: Vec<(i32, i32)> = Vec::new();
        let mut rest: Vec<(i32, i32)> = Vec::new();
        self.fresh.clear();
        for &tile in &view {
            let s = self.slots[self.slot(tile)];
            if s.key != Some(tile) {
                self.fresh.push(Fresh { tile, new: true });
                todo.push(tile);
            } else if s.urgent || (s.lively && flickered) {
                self.fresh.push(Fresh { tile, new: false });
                todo.push(tile);
            } else {
                rest.push(tile);
            }
        }
        // And ahead of the view, the ring of tiles round it, a few a frame:
        // gliding, a row of them comes into view made already - made as it
        // came, thirty at once, it was a frame twice as long every time.
        let ring = (y0 - RING..=y1 + RING).flat_map(|ty| (x0 - RING..=x1 + RING).map(move |tx| (tx, ty))).filter(|&(tx, ty)| tx < x0 || tx > x1 || ty < y0 || ty > y1);
        let ahead: Vec<(i32, i32)> = ring
            .filter(|&tile| {
                let s = self.slots[self.slot(tile)];
                s.key != Some(tile) || s.urgent
            })
            .take(crate::config::KEPT_AHEAD)
            .collect();
        crate::probe::add("kept: of them ahead", ahead.len() as f64);
        todo.extend(ahead);
        let share = view.len().div_ceil(KEPT_ROUND);
        for k in 0..share.min(rest.len()) {
            let tile = rest[(self.turn + k) % rest.len()];
            self.fresh.push(Fresh { tile, new: false });
            todo.push(tile);
        }
        self.turn = if rest.is_empty() { 0 } else { (self.turn + share) % rest.len() };
        crate::probe::add("kept: tiles made (a frame)", todo.len() as f64);
        crate::probe::add("kept: of them new", self.fresh.iter().filter(|f| f.new).count() as f64);
        crate::probe::add("kept: of them in turn", share.min(rest.len()) as f64);
        let _span = crate::probe::span("kept: making tiles");
        // Made, each on a thread of its own, straight into its place.
        let (w, _) = self.size();
        let (px, dirt, land) = (Raw(self.px.as_mut_ptr()), Raw(self.dirt.as_mut_ptr()), Raw(self.land.as_mut_ptr()));
        let places: Vec<usize> = todo.iter().map(|&tile| self.slot(tile)).collect();
        let tiles_across = self.tiles.0;
        let held: Vec<Option<(i32, i32)>> = self.slots.iter().map(|s| s.key).collect();
        let began = crate::clock::seconds();
        // (A view of one tile alone: its first pixel the tile's.)
        let span = T as i32 * z;
        let cam_of = |(tx, ty): (i32, i32)| Camera { x: (tx * span + span / 2) as f32, y: (ty * span + span / 2) as f32, zoom: z };
        // (Where the buildings' pictures and the strips lie in each: the
        // game is not for many threads to read at once.)
        let cuts: Vec<Vec<u8>> = todo
            .iter()
            .map(|&tile| {
                let mut cut = vec![0; T * T];
                let (mut placed, mut strips) = (Vec::new(), Vec::new());
                painted_buildings(game, &cam_of(tile), (T, T), &mut cut, &mut placed);
                painted_strips(game, &cam_of(tile), (T, T), &mut cut, &mut strips);
                cut
            })
            .collect();
        let world = &game.world;
        crate::probe::add("kept: the tiles' buildings and strips", (crate::clock::seconds() - began) * 1000.0);
        let made: Vec<(bool, u32, bool)> = todo
            .par_iter()
            .zip(places.par_iter())
            .zip(cuts.par_iter())
            .map_init(
                || Made { frame: Frame::new(T, T), dirt: vec![0; T * T], woods: vec![0; T * T], land: vec![0; T * T] },
                |m, ((&tile, &place), cut)| {
                    m.frame.hollow = true;
                    world_pass(world, &cam_of(tile), pal, noise, flicker, gust, shadow, (true, [&mut m.dirt, &mut m.woods, &mut m.land], cut), &mut m.frame);
                    let first = (place / tiles_across) * T * w + (place % tiles_across) * T;
                    // (Made the same as it was - most are, made again in
                    // their turn: nothing of it for the window to make anew.)
                    let same = held[place] == Some(tile)
                        && (0..T).all(|y| unsafe {
                            m.frame.px[y * T..][..T] == *std::slice::from_raw_parts(px.get().add(first + y * w), T)
                                && m.dirt[y * T..][..T] == *std::slice::from_raw_parts(dirt.get().add(first + y * w), T)
                                && m.land[y * T..][..T] == *std::slice::from_raw_parts(land.get().add(first + y * w), T)
                        });
                    for y in (0..T).filter(|_| !same) {
                        // (No two tiles share a place: `places` are the slots
                        // of different tiles of one view, fewer across and
                        // down than the buffers hold.)
                        unsafe {
                            std::ptr::copy_nonoverlapping(m.frame.px[y * T..].as_ptr(), px.get().add(first + y * w), T);
                            std::ptr::copy_nonoverlapping(m.dirt[y * T..].as_ptr(), dirt.get().add(first + y * w), T);
                            std::ptr::copy_nonoverlapping(m.land[y * T..].as_ptr(), land.get().add(first + y * w), T);
                        }
                    }
                    // (What glows by the flicker: embers alight - the frame's,
                    // or a painted fire's light, a hole. A lit window glows
                    // too, but steadily.)
                    let (ox, oy) = (tile.0 * span + z / 2, tile.1 * span + z / 2);
                    let lively = (0..m.frame.px.len()).any(|k| {
                        let (x, y) = (ox + (k % T) as i32 * z, oy + (k / T) as i32 * z);
                        world.inside(x, y) && {
                            let i = world.idx(x as usize, y as usize);
                            world.cover[i] == M_EMBER && world.wear[i] != 0
                        }
                    });
                    (lively, m.land.iter().fold(0u32, |a, &c| a | 1 << c) & !1, same)
                },
            )
            .collect();
        let mut changed = 0;
        for ((&tile, &place), (lively, shown, same)) in todo.iter().zip(&places).zip(made) {
            if !same {
                // (Counted for all of the program: the window's textures
                // outlive a game, and must not take another's tile for theirs.)
                self.made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed).wrapping_add(1);
                changed += 1;
            }
            let stamp = if same { self.slots[place].stamp } else { self.made };
            self.slots[place] = Slot { key: Some(tile), urgent: false, lively, shown, stamp };
        }
        crate::probe::add("kept: of them not as they were", changed as f64);
    }

    /// The tiles in view copied into `frame` (of the size `keep` was told),
    /// as `world_pass` would have left it.
    pub fn fill(&self, frame: &mut Frame) {
        let _span = crate::probe::span("kept: the frame filled");
        let (w, h) = self.size();
        let (gx, gy) = self.at;
        let fw = frame.w;
        let x0 = gx.rem_euclid(w as i32) as usize;
        // (A row of the frame is one stretch of the buffers' row, or two:
        // to its end, and on from its start.)
        let first = fw.min(w - x0);
        frame.px.par_chunks_mut(fw).enumerate().with_min_len(super::rows_at_once(fw)).for_each(|(fy, row)| {
            let line = &self.px[(gy + fy as i32).rem_euclid(h as i32) as usize * w..][..w];
            row[..first].copy_from_slice(&line[x0..x0 + first]);
            row[first..].copy_from_slice(&line[..fw - first]);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Setup;
    use crate::world::Layout;

    /// A frame filled from the kept tiles is the frame `world_pass` draws,
    /// pixel for pixel, wherever the view stands - also after it has glided
    /// on, the tiles already kept staying where they were.
    #[test]
    fn a_frame_from_kept_tiles_is_the_world_pass_frame() {
        let game = Game::start(&Setup { layout: Layout::Open, size: 1024, seed: 3, wave_later: 0 });
        let pal = Pal::new(&game.clock);
        let noise = super::super::tile_noise(super::super::NOISE, 77);
        let mut kept = Kept::default();
        let (fw, fh) = (300, 200);
        for zoom in [1, 2] {
            for (x, y) in [(500.0, 480.0), (537.0, 455.0), (90.0, 60.0), (1000.0, 990.0)] {
                let cam = Camera { x, y, zoom };
                let shadow = super::super::shadow_steps(&game.clock, zoom);
                kept.keep(&game, &cam, &pal, &noise, 0, (0.0, 0.0), shadow, (fw, fh));
                let mut frame = Frame::new(fw, fh);
                kept.fill(&mut frame);
                let mut plain = Frame::new(fw, fh);
                plain.hollow = true;
                let (mut dirt, mut woods, mut land, mut cut) = (vec![0; fw * fh], vec![0; fw * fh], vec![0; fw * fh], vec![0; fw * fh]);
                let (mut placed, mut strips) = (Vec::new(), Vec::new());
                painted_buildings(&game, &cam, (fw, fh), &mut cut, &mut placed);
                painted_strips(&game, &cam, (fw, fh), &mut cut, &mut strips);
                world_pass(&game.world, &cam, &pal, &noise, 0, (0.0, 0.0), shadow, (true, [&mut dirt, &mut woods, &mut land], &cut), &mut plain);
                let (ox, oy) = cam.origin(fw, fh);
                let on_map = |fx: usize, fy: usize| {
                    let (wx, wy) = (ox + fx as i32 * zoom + zoom / 2, oy + fy as i32 * zoom + zoom / 2);
                    wx >= 0 && wy >= 0 && wx < 1024 && wy < 1024
                };
                for fy in 0..fh {
                    for fx in 0..fw {
                        // (Beyond the map's edge the dark's grain is laid by
                        // the tile, not by the frame: near-black either way.)
                        if on_map(fx, fy) {
                            assert_eq!(frame.px[fy * fw + fx], plain.px[fy * fw + fx], "zoom {zoom}, the view at {x}, {y}: pixel {fx}, {fy}");
                            let i = kept.idx(ox / zoom + fx as i32, oy / zoom + fy as i32);
                            assert_eq!((kept.dirt[i], kept.land[i]), (dirt[fy * fw + fx], land[fy * fw + fx]), "zoom {zoom}, the view at {x}, {y}: the masks at {fx}, {fy}");
                        }
                    }
                }
            }
        }
    }
}
