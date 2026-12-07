//! The kept ground's masks on the graphics card (`render::kept`,
//! `dokumentation/painted-far-plan.md`, phase B step 2): how bare the
//! ground is and how much of each pixel is each of the land's textures
//! (`shares`), softened - as `Painted::draw` made them of the whole frame,
//! every frame the view moved or the land changed, but a tile at a time,
//! and only the tiles `Kept` made anew. The textures are laid out as its
//! buffers are - each tile at its place on the map modulo their size - and
//! repeat, so the shaders read them at the frame's place on the map
//! (`Ground::at`) straight across their edges.

use super::{shares, Veins, LANDS};
#[cfg(test)]
use super::{COAL, IRON, ORES};
use ashenfort::render::kept::Kept;
use macroquad::miniquad::TextureWrap;
use macroquad::prelude::*;
use rayon::prelude::*;

const T: usize = ashenfort::config::KEPT_TILE;

/// What the textures hold of a tile's place: which tile, as made when
/// (`Kept::made`), and which of the land's textures have anything of it.
#[derive(Clone, Copy, Default, PartialEq)]
struct Have {
    tile: Option<(i32, i32)>,
    stamp: u32,
    used: u8,
}

#[derive(Default)]
pub struct Ground {
    size: (usize, usize),
    zoom: i32,
    reach: usize,
    /// The land's textures (`shares`), each made when a tile first bears
    /// one of its codes.
    pub lands: [Option<Texture2D>; LANDS],
    /// The light that falls on the land - a hole's of the tiles (`Kept::px`:
    /// the slopes' shading, the shadows; not the hour's, the clouds' or a
    /// fire's, which the card adds, `lit`), a solid pixel's that of the
    /// nearest hole to its left in its tile, so the light shades smoothly
    /// up to it - and in its alpha how bare the ground is, softened: laid
    /// out as `Kept`'s buffers, here (`lit`) and on the card (`light`).
    pub light: Option<Texture2D>,
    pub lit: Vec<u8>,
    /// The tiles' pixels (`Kept::px`) on the card, laid out as they are:
    /// the standing world's solid pixels, which the card draws over the
    /// painting (`SOLID`), not smoothed.
    pub base: Option<Texture2D>,
    have: Vec<Have>,
    /// A tile of nothing.
    zero: Vec<u8>,
    /// A tile's pixels while they are handed over.
    tile: Vec<u8>,
}

/// One tile's buffers while it is made.
#[derive(Default)]
struct Scratch {
    codes: Vec<u8>,
    out: [Vec<u8>; LANDS],
    veins: Veins,
}

/// A tile made: its place in the textures, which textures have anything of
/// it and their pixels, and its bare ground softened.
struct Made {
    slot: usize,
    have: Have,
    lands: Vec<(usize, Vec<u8>)>,
    light: Vec<u8>,
}

/// One tile's masks, from `kept`'s buffers: each of the land's textures that
/// has anything of it (which, and its T x T pixels), and its bare ground
/// softened. A pixel beside the tile is its neighbour's if that is kept,
/// else the tile's own nearest (as at a frame's edge).
fn masks(kept: &Kept, tile: (i32, i32), reach: usize, s: &mut Scratch) -> (Vec<(usize, Vec<u8>)>, Vec<u8>) {
    // (The pixels round a tile that its softening reads.)
    let r = reach.max(1);
    let side = T + 2 * r;
    let (gx0, gy0) = (tile.0 * T as i32, tile.1 * T as i32);
    // A pixel round the tile is its neighbour's if that is
    // kept, else the tile's own nearest (as at a frame's edge).
    let near = |v: i32| v.clamp(0, T as i32 - 1);
    let at = |x: i32, y: i32| {
        let beside = (tile.0 + x.div_euclid(T as i32), tile.1 + y.div_euclid(T as i32));
        if beside == tile || kept.holds(beside) { kept.idx(gx0 + x, gy0 + y) } else { kept.idx(gx0 + near(x), gy0 + near(y)) }
    };
    s.codes.resize(side * side, 0);
    for (k, code) in s.codes.iter_mut().enumerate() {
        *code = kept.land[at((k % side) as i32 - r as i32, (k / side) as i32 - r as i32)];
    }
    let shown = shares(&s.codes, side, side, reach, &mut s.out, &mut s.veins);
    let lands = (0..LANDS)
        .filter(|t| (shown >> (1 + 4 * t)) & 15 != 0)
        .map(|t| {
            let mut bytes = vec![0; T * T * 4];
            for (y, row) in bytes.chunks_exact_mut(T * 4).enumerate() {
                row.copy_from_slice(&s.out[t][((y + r) * side + r) * 4..][..T * 4]);
            }
            (t, bytes)
        })
        .collect::<Vec<_>>();
    let dirt = |x: i32, y: i32| kept.dirt[at(x, y)] as u32;
    let mut light = vec![0; T * T * 4];
    for (y, row) in light.chunks_exact_mut(T * 4).enumerate() {
        let y = y as i32;
        let px = |x: usize| kept.px[kept.idx(gx0 + x as i32, gy0 + y)];
        // (Left of the row's first hole, that hole's light.)
        let first = (0..T).map(px).find(|p| p[3] == 0).unwrap_or([255; 4]);
        let mut last = [first[0], first[1], first[2]];
        for (x, out) in row.chunks_exact_mut(4).enumerate() {
            let p = px(x);
            if p[3] == 0 {
                last = [p[0], p[1], p[2]];
            }
            let x = x as i32;
            let sum = 4 * dirt(x, y) + 2 * (dirt(x - 1, y) + dirt(x + 1, y) + dirt(x, y - 1) + dirt(x, y + 1)) + dirt(x - 1, y - 1) + dirt(x + 1, y - 1) + dirt(x - 1, y + 1) + dirt(x + 1, y + 1);
            out.copy_from_slice(&[last[0], last[1], last[2], (sum / 16) as u8]);
        }
    }
    (lands, light)
}

/// A texture of nothing the size of `Kept`'s buffers, repeating.
fn whole(ctx: &mut dyn miniquad::RenderingBackend, size: (usize, usize), filter: FilterMode) -> Texture2D {
    let texture = Texture2D::from_rgba8(size.0 as u16, size.1 as u16, &vec![0; size.0 * size.1 * 4]);
    texture.set_filter(filter);
    ctx.texture_set_wrap(texture.raw_miniquad_id(), TextureWrap::Repeat, TextureWrap::Repeat);
    texture
}

impl Ground {
    /// Where the shaders find the frame in the textures: its first pixel's
    /// place and its size, as shares of theirs (the uniform `kept`).
    pub fn at(&self, kept: &Kept) -> Vec4 {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        vec4(kept.at.0.rem_euclid(self.size.0 as i32) as f32 / w, kept.at.1.rem_euclid(self.size.1 as i32) as f32 / h, kept.frame.0 as f32 / w, kept.frame.1 as f32 / h)
    }

    /// Where pixel (x, y) of the frame lies in `lit`, in pixels.
    #[inline]
    pub fn idx(&self, kept: &Kept, x: usize, y: usize) -> usize {
        kept.idx(kept.at.0 + x as i32, kept.at.1 + y as i32)
    }

    /// Brings the textures up to `kept`: the tiles in view it has made
    /// since they were last made here, and - a tile's edge is softened into
    /// its neighbours' - those beside a tile new in view. `reach`: how far
    /// coal and iron's veins thin out, in frame pixels (`shares`).
    pub fn keep(&mut self, kept: &Kept, reach: usize) {
        let size = kept.size();
        if (size, kept.zoom(), reach) != (self.size, self.zoom, self.reach) {
            (self.size, self.zoom, self.reach) = (size, kept.zoom(), reach);
            self.lands = Default::default();
            self.light = None;
            self.base = None;
            self.lit = vec![0; size.0 * size.1 * 4];
            self.have = vec![Have::default(); (size.0 / T) * (size.1 / T)];
            self.zero = vec![0; T * T * 4];
        }
        let across = size.0 / T;
        let slot_of = |(tx, ty): (i32, i32)| ty.rem_euclid((size.1 / T) as i32) as usize * across + tx.rem_euclid(across as i32) as usize;
        let view = kept.view_tiles();
        let mut todo: Vec<((i32, i32), u32)> = Vec::new();
        let mut beside: Vec<(i32, i32)> = Vec::new();
        for &(tile, stamp) in &view {
            let have = self.have[slot_of(tile)];
            if (have.tile, have.stamp) != (Some(tile), stamp) {
                todo.push((tile, stamp));
                if have.tile != Some(tile) {
                    beside.extend((-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (tile.0 + dx, tile.1 + dy))).filter(|&n| n != tile));
                }
            }
        }
        for &(tile, stamp) in &view {
            if beside.contains(&tile) && !todo.iter().any(|t| t.0 == tile) {
                todo.push((tile, stamp));
            }
        }
        if todo.is_empty() {
            return;
        }
        ashenfort::probe::add("ground: tiles' masks made (a frame)", todo.len() as f64);
        let span = ashenfort::probe::span("ground: masks worked out");
        let made: Vec<Made> = todo
            .par_iter()
            .map_init(Scratch::default, |s, &(tile, stamp)| {
                let (lands, light) = masks(kept, tile, reach, s);
                let used = lands.iter().fold(0u8, |a, l| a | 1 << l.0);
                Made { slot: slot_of(tile), have: Have { tile: Some(tile), stamp, used }, lands, light }
            })
            .collect();
        drop(span);
        let _span = ashenfort::probe::span("ground: masks handed to the card");
        let ctx = unsafe { get_internal_gl() }.quad_context;
        for m in made {
            let (x, y) = ((m.slot % across) * T, (m.slot / across) * T);
            for (row, line) in m.light.chunks_exact(T * 4).enumerate() {
                self.lit[((y + row) * size.0 + x) * 4..][..T * 4].copy_from_slice(line);
            }
            let light = self.light.get_or_insert_with(|| whole(ctx, size, FilterMode::Linear));
            ctx.texture_update_part(light.raw_miniquad_id(), x as i32, y as i32, T as i32, T as i32, &m.light);
            self.tile.clear();
            for row in y..y + T {
                self.tile.extend_from_slice(kept.px[row * size.0 + x..][..T].as_flattened());
            }
            let base = self.base.get_or_insert_with(|| whole(ctx, size, FilterMode::Nearest));
            ctx.texture_update_part(base.raw_miniquad_id(), x as i32, y as i32, T as i32, T as i32, &self.tile);
            // (A texture that had something of the tile before and has
            // nothing now: nothing written there.)
            let before = self.have[m.slot].used;
            for t in 0..LANDS {
                let bytes = match m.lands.iter().find(|l| l.0 == t) {
                    Some(l) => &l.1,
                    None if before & 1 << t != 0 => &self.zero,
                    None => continue,
                };
                let texture = self.lands[t].get_or_insert_with(|| whole(ctx, size, FilterMode::Linear));
                ctx.texture_update_part(texture.raw_miniquad_id(), x as i32, y as i32, T as i32, T as i32, bytes);
            }
            self.have[m.slot] = m.have;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ashenfort::render::{Camera, Frame, Renderer};
    use ashenfort::sim::{Game, Setup};
    use ashenfort::world::{Layout, G_COAL, G_IRON};

    /// The tiles' masks are the whole frame's (`shares`), pixel for pixel,
    /// over rock with coal or iron in it - whose veins spread furthest -
    /// away from the frame's own edge, where the frame's had nothing beside
    /// them and a tile's have the next tile.
    #[test]
    fn the_tiles_masks_are_the_whole_frames() {
        let game = (1..9)
            .map(|seed| Game::start(&Setup { layout: Layout::Open, size: 2048, seed, wave_later: 0 }))
            .find(|game| game.world.ground.iter().any(|&g| g == G_COAL || g == G_IRON))
            .expect("no ore on any of these maps");
        let w = &game.world;
        let ore = w.ground.iter().position(|&g| g == G_COAL || g == G_IRON).unwrap();
        let (fw, fh) = (400, 300);
        let cam = Camera { x: (ore % w.size) as f32 + 30.0, y: (ore / w.size) as f32 + 20.0, zoom: 1 };
        let mut renderer = Renderer::new();
        (renderer.painted, renderer.kept, renderer.gpu_fog) = (true, true, true);
        let mut frame = Frame::new(fw, fh);
        renderer.render(&game, &cam, &mut frame, 0.0);
        let kept = &renderer.ground;
        let reach = 12;
        // The frame's codes, a row to a row, and its masks made whole.
        let codes: Vec<u8> = (0..fw * fh).map(|k| kept.land[kept.idx(kept.at.0 + (k % fw) as i32, kept.at.1 + (k / fw) as i32)]).collect();
        let (mut whole, mut veins) = (Default::default(), Veins::default());
        let shown = shares(&codes, fw, fh, reach, &mut whole, &mut veins);
        assert!(shown & (1 << COAL | 1 << IRON) != 0, "no ore in view");
        let mut scratch = Scratch::default();
        let mut seen = 0;
        for (tile, _) in kept.view_tiles() {
            let (lands, _) = masks(kept, tile, reach, &mut scratch);
            for y in 0..T {
                for x in 0..T {
                    let (fx, fy) = (tile.0 * T as i32 + x as i32 - kept.at.0, tile.1 * T as i32 + y as i32 - kept.at.1);
                    let edge = reach as i32 + 1;
                    if fx < edge || fy < edge || fx >= fw as i32 - edge || fy >= fh as i32 - edge {
                        continue;
                    }
                    for t in (0..LANDS).filter(|t| (shown >> (1 + 4 * t)) & 15 != 0) {
                        let want = &whole[t][(fy as usize * fw + fx as usize) * 4..][..4];
                        let got = lands.iter().find(|l| l.0 == t).map_or([0u8; 4], |l| l.1[(y * T + x) * 4..][..4].try_into().unwrap());
                        // (The veins' texture's alpha is 255 wherever the frame has any ore.)
                        if t == ORES && got == [0; 4] && want[..2] == [0; 2] {
                            continue;
                        }
                        assert_eq!(got, want, "texture {t} at the frame's {fx}, {fy}");
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 10_000);
    }
}
