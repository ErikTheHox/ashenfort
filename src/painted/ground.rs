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
    /// Whether any of its pixels is solid (`base`).
    solid: bool,
    /// Which of the eight tiles round it were kept when its masks were
    /// made (a bit each): its edge is softened into them.
    near: u8,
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
    /// The textures of buffers of other sizes, put by (`keep`).
    spare: Vec<Set>,
    /// A run of tiles' pixels while they are handed over.
    run: Vec<u8>,
}

/// The textures of buffers of one size, and what they hold.
struct Set {
    size: (usize, usize),
    lands: [Option<Texture2D>; LANDS],
    light: Option<Texture2D>,
    lit: Vec<u8>,
    base: Option<Texture2D>,
    have: Vec<Have>,
}

/// One tile's buffers while it is made.
#[derive(Default)]
struct Scratch {
    codes: Vec<u8>,
    dirt: Vec<u8>,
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
    /// Its pixels, if any is solid.
    base: Option<Vec<u8>>,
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
    // A pixel round the tile is its neighbour's if that is kept, else the
    // tile's own nearest (as at a frame's edge). Row by row, in the three
    // stretches that lie in one tile each: a tile's row is unbroken in
    // `kept`'s buffers.
    let (t, edge) = (T as i32, r as i32);
    debug_assert!(r <= T);
    s.codes.resize(side * side, 0);
    s.dirt.resize(side * side, 0);
    for py in 0..side {
        let y = py as i32 - edge;
        let ty = y.div_euclid(t);
        for (x0, x1) in [(-edge, 0), (0, t), (t, t + edge)] {
            let (tx, n) = (x0.div_euclid(t), (x1 - x0) as usize);
            let out = py * side + (x0 + edge) as usize;
            if (tx, ty) == (0, 0) || kept.holds((tile.0 + tx, tile.1 + ty)) {
                let i = kept.idx(gx0 + x0, gy0 + y);
                s.codes[out..out + n].copy_from_slice(&kept.land[i..i + n]);
                s.dirt[out..out + n].copy_from_slice(&kept.dirt[i..i + n]);
            } else if tx == 0 {
                let i = kept.idx(gx0, gy0 + y.clamp(0, t - 1));
                s.codes[out..out + n].copy_from_slice(&kept.land[i..i + n]);
                s.dirt[out..out + n].copy_from_slice(&kept.dirt[i..i + n]);
            } else {
                let i = kept.idx(gx0 + x0.clamp(0, t - 1), gy0 + y.clamp(0, t - 1));
                s.codes[out..out + n].fill(kept.land[i]);
                s.dirt[out..out + n].fill(kept.dirt[i]);
            }
        }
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
    let patch = &s.dirt;
    let dirt = |x: i32, y: i32| patch[((y + edge) * side as i32 + x + edge) as usize] as u32;
    let mut light = vec![0; T * T * 4];
    for (y, row) in light.chunks_exact_mut(T * 4).enumerate() {
        let y = y as i32;
        let own = &kept.px[kept.idx(gx0, gy0 + y)..][..T];
        let px = |x: usize| own[x];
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
        if size != self.size {
            // Buffers of another size - the nearer steps of the zoom have
            // smaller frames: this size's textures put by and the other's
            // taken out again, if there are any. (Seven of a 4K screen's
            // size are 260 MB to make and hand over: 110 ms of a step.)
            let old = Set { size: self.size, lands: std::mem::take(&mut self.lands), light: self.light.take(), lit: std::mem::take(&mut self.lit), base: self.base.take(), have: std::mem::take(&mut self.have) };
            if old.size != (0, 0) {
                self.spare.truncate(2);
                self.spare.insert(0, old);
            }
            match self.spare.iter().position(|s| s.size == size) {
                Some(k) => {
                    let set = self.spare.remove(k);
                    (self.lands, self.light, self.lit, self.base, self.have) = (set.lands, set.light, set.lit, set.base, set.have);
                }
                None => {
                    self.lit = vec![0; size.0 * size.1 * 4];
                    self.have = vec![Have::default(); (size.0 / T) * (size.1 / T)];
                }
            }
            (self.size, self.zoom, self.reach) = (size, 0, 0);
            self.zero = vec![0; T * T * 4];
        }
        if (kept.zoom(), reach) != (self.zoom, self.reach) {
            // (Another step of the zoom: every tile is made anew over what
            // the textures hold.)
            (self.zoom, self.reach) = (kept.zoom(), reach);
            for have in &mut self.have {
                have.tile = None;
            }
        }
        let across = size.0 / T;
        let slot_of = |(tx, ty): (i32, i32)| ty.rem_euclid((size.1 / T) as i32) as usize * across + tx.rem_euclid(across as i32) as usize;
        let view = kept.view_tiles();
        // (Those made since, and those with another tile kept beside them.)
        let near_of = |tile: (i32, i32)| (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&d| d != (0, 0)).enumerate().fold(0u8, |a, (k, (dx, dy))| a | (kept.holds((tile.0 + dx, tile.1 + dy)) as u8) << k);
        // At once, those in view made since; a few a frame, those round the
        // view and those whose edge alone is to soften into another tile.
        let (mut todo, mut later): (Vec<((i32, i32), u32)>, Vec<((i32, i32), u32)>) = (Vec::new(), Vec::new());
        for &(tile, stamp) in &view {
            let have = self.have[slot_of(tile)];
            if (have.tile, have.stamp) != (Some(tile), stamp) && kept.shows(tile) {
                todo.push((tile, stamp));
            } else if (have.tile, have.stamp, have.near) != (Some(tile), stamp, near_of(tile)) {
                later.push((tile, stamp));
            }
        }
        todo.extend(later.into_iter().take(ashenfort::config::KEPT_AHEAD));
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
                let slot = slot_of(tile);
                let first = (slot / across) * T * size.0 + (slot % across) * T;
                let rows = || (0..T).map(|row| &kept.px[first + row * size.0..][..T]);
                let solid = rows().any(|row| row.iter().any(|p| p[3] != 0));
                let base = solid.then(|| rows().flat_map(|row| row.as_flattened()).copied().collect());
                Made { slot, have: Have { tile: Some(tile), stamp, used, solid, near: near_of(tile) }, lands, light, base }
            })
            .collect();
        drop(span);
        let _span = ashenfort::probe::span("ground: masks handed to the card");
        let ctx = unsafe { get_internal_gl() }.quad_context;
        for m in &made {
            let (x, y) = ((m.slot % across) * T, (m.slot / across) * T);
            for (row, line) in m.light.chunks_exact(T * 4).enumerate() {
                self.lit[((y + row) * size.0 + x) * 4..][..T * 4].copy_from_slice(line);
            }
        }
        // Each texture's tiles, a run of them side by side in one piece:
        // six hundred tiles one by one - a step of the zoom - took 110 ms.
        let mut tiles: Vec<(usize, &[u8])> = made.iter().map(|m| (m.slot, &m.light[..])).collect();
        let light = self.light.get_or_insert_with(|| whole(ctx, size, FilterMode::Linear));
        hand_over(ctx, light, across, &mut tiles, &mut self.run);
        // (A texture that had something of the tile before and has nothing
        // now: nothing written there.)
        tiles.clear();
        tiles.extend(made.iter().filter_map(|m| match &m.base {
            Some(base) => Some((m.slot, &base[..])),
            None => self.have[m.slot].solid.then_some((m.slot, &self.zero[..])),
        }));
        if !tiles.is_empty() {
            let base = self.base.get_or_insert_with(|| whole(ctx, size, FilterMode::Nearest));
            hand_over(ctx, base, across, &mut tiles, &mut self.run);
        }
        for t in 0..LANDS {
            tiles.clear();
            tiles.extend(made.iter().filter_map(|m| match m.lands.iter().find(|l| l.0 == t) {
                Some(l) => Some((m.slot, &l.1[..])),
                None => (self.have[m.slot].used & 1 << t != 0).then_some((m.slot, &self.zero[..])),
            }));
            if !tiles.is_empty() {
                let texture = self.lands[t].get_or_insert_with(|| whole(ctx, size, FilterMode::Linear));
                hand_over(ctx, texture, across, &mut tiles, &mut self.run);
            }
        }
        for m in &made {
            self.have[m.slot] = m.have;
        }
    }
}

/// Hands `texture` its tiles (each its slot and its T x T pixels), `across`
/// slots to a row of them: every run of tiles side by side as one piece.
fn hand_over(ctx: &mut dyn miniquad::RenderingBackend, texture: &Texture2D, across: usize, tiles: &mut [(usize, &[u8])], run: &mut Vec<u8>) {
    tiles.sort_by_key(|t| t.0);
    let mut k = 0;
    while k < tiles.len() {
        let mut n = 1;
        while k + n < tiles.len() && tiles[k + n].0 == tiles[k].0 + n && tiles[k + n].0 / across == tiles[k].0 / across {
            n += 1;
        }
        run.clear();
        for row in 0..T {
            for tile in &tiles[k..k + n] {
                run.extend_from_slice(&tile.1[row * T * 4..][..T * 4]);
            }
        }
        let (x, y) = ((tiles[k].0 % across) * T, (tiles[k].0 / across) * T);
        ctx.texture_update_part(texture.raw_miniquad_id(), x as i32, y as i32, (n * T) as i32, T as i32, run);
        k += n;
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
