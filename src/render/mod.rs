//! CPU renderer: composes the visible part of the world into a small framebuffer.

pub mod figure;
pub mod font;
mod bubbles;
mod light;
pub mod palette;
mod particles;

use crate::config::{HORSES_PER_MINE, WEAR_DIRT, WEAR_TRAMPLED};
use crate::rng::{hash2, tile_noise};
use crate::sim::building::Kind;
use crate::sim::npc::{Cargo, State};
use crate::sim::Game;
use crate::world::*;
use figure::{Act, Figure, Kit};
use palette::{Pal, Rgb};
use rayon::prelude::*;

/// Alpha value marking a pixel that glows on its own and ignores darkness.
pub(crate) const EMISSIVE: u8 = 254;

pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

impl Frame {
    pub fn new(w: usize, h: usize) -> Frame {
        Frame { w, h, px: vec![[0, 0, 0, 255]; w * h] }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        if w != self.w || h != self.h {
            *self = Frame::new(w, h);
        }
    }

    /// RGBA8 bytes, row-major, ready for a texture upload or a PNG.
    pub fn bytes(&self) -> &[u8] {
        self.px.as_flattened()
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = [c[0], c[1], c[2], 255];
        }
    }

    /// Alpha blend, `a` in 0..=256.
    /// A pixel that shines by its own light: night does not darken it.
    #[inline]
    pub fn glow(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = [c[0], c[1], c[2], EMISSIVE];
        }
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let p = &mut self.px[y as usize * self.w + x as usize];
            for k in 0..3 {
                p[k] = ((p[k] as u32 * (256 - a) + c[k] as u32 * a) >> 8) as u8;
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y.max(0)..(y + h).min(self.h as i32) {
            for xx in x.max(0)..(x + w).min(self.w as i32) {
                self.px[yy as usize * self.w + xx as usize] = [c[0], c[1], c[2], 255];
            }
        }
    }

    pub fn rect_blend(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, c, a);
            }
        }
    }

    pub fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
}

/// Where the view is centred, and how many world pixels one framebuffer pixel covers.
#[derive(Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: i32,
}

impl Camera {
    /// World coordinate of framebuffer pixel (0, 0), snapped to the zoom grid so
    /// that zoomed-out sampling does not shimmer while panning.
    pub fn origin(&self, fw: usize, fh: usize) -> (i32, i32) {
        let z = self.zoom;
        let ox = (self.x - (fw as i32 * z) as f32 / 2.0).floor() as i32;
        let oy = (self.y - (fh as i32 * z) as f32 / 2.0).floor() as i32;
        (ox.div_euclid(z) * z, oy.div_euclid(z) * z)
    }

    pub fn to_world(&self, fw: usize, fh: usize, fx: i32, fy: i32) -> (f32, f32) {
        let (ox, oy) = self.origin(fw, fh);
        let z = self.zoom as f32;
        (ox as f32 + (fx as f32 + 0.5) * z, oy as f32 + (fy as f32 + 0.5) * z)
    }

    pub fn to_frame(&self, fw: usize, fh: usize, wx: f32, wy: f32) -> (i32, i32) {
        let (ox, oy) = self.origin(fw, fh);
        (((wx - ox as f32) / self.zoom as f32).floor() as i32, ((wy - oy as f32) / self.zoom as f32).floor() as i32)
    }
}

/// Edge of the tiling noise texture; a power of two.
const NOISE: usize = 256;

pub struct Renderer {
    time: f32,
    noise: Vec<u8>,
    light: Vec<f32>,
    particles: particles::Particles,
    /// For each mine, how far its horses have walked from the pen to the gin
    /// (0 in the pen, 1 at the gin): they walk over, not jump.
    gin: Vec<f32>,
    /// The war map: the world greyed, our soldiers blue and the dead red.
    pub war_map: bool,
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer { time: 0.0, noise: tile_noise(NOISE, 77), light: Vec::new(), particles: particles::Particles::new(), gin: Vec::new(), war_map: false }
    }

    /// Draws the world as seen by `cam`. `dt` is the visual time step in
    /// seconds: it moves smoke and flicker, and is zero while paused.
    pub fn render(&mut self, game: &Game, cam: &Camera, frame: &mut Frame, dt: f32) {
        self.time += dt;
        let flicker = (self.time * 9.0) as u32;
        let pal = Pal::new(&game.clock);
        world_pass(&game.world, cam, &pal, &self.noise, flicker, shadow_steps(&game.clock, cam.zoom), frame);
        animals_pass(game, cam, self.time, frame);
        horses_pass(game, cam, self.time, dt, &mut self.gin, frame);
        camps_pass(game, cam, flicker, frame);
        carts_pass(game, cam, frame);
        sails_pass(game, cam, self.time, frame);
        stalls_pass(game, cam, frame);
        yards_pass(game, cam, frame);
        boats_pass(game, cam, self.time, frame);
        flags_pass(game, cam, self.time, frame);
        people_pass(game, cam, self.time, frame);
        soldiers_pass(game, cam, self.time, frame);
        dead_pass(game, cam, self.time, frame);
        arrows_pass(game, cam, frame);
        flames_pass(game, cam, self.time, frame);
        self.particles.update(game, cam, frame.w, frame.h, dt);
        self.particles.draw(game, cam, frame);
        light::light_pass(game, cam, &pal, flicker, &mut self.light, frame);
        if self.war_map {
            war_map_pass(game, cam, frame);
            return;
        }
        bubbles::bubbles_pass(game, cam, self.time, frame);
    }

    /// Lets smoke build up before a still picture is taken.
    pub fn warm_up(&mut self, game: &Game, cam: &Camera, frame: &Frame) {
        for _ in 0..360 {
            self.particles.update(game, cam, frame.w, frame.h, 1.0 / 30.0);
        }
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Colour of one world pixel. `wear` is passed in because zoomed-out views use
/// the maximum over the block they cover.
#[inline]
fn world_pixel(scene: &Scene, x: usize, y: usize, wear: u8) -> [u8; 4] {
    let Scene { w, pal, noise, flicker, shadow } = *scene;
    let i = y * w.size + x;
    let h = hash2(x as u32, y as u32, 7);
    let roll = (h >> 8) & 255;
    // Smooth noise, so that snow, ripening and ground tone come in patches.
    let patch = noise[(y & (NOISE - 1)) * NOISE + (x & (NOISE - 1))] as u32;
    // The lie of the land: snow comes first to the heights and leaves them last.
    let hill = w.height(x as f32, y as f32);
    let snow_roll = if pal.snow_ground.max(pal.snow_wall) > 0 { (((patch * 3 + roll) >> 2) as f32 * (1.3 - 0.6 * hill)) as u32 } else { 256 };
    let field_roll = (patch * 3 + roll) >> 2;
    let snow = pal.snow[((h >> 3) & 1) as usize];
    let mut alpha = 255;
    // Per-pixel grain on top of a slow drift in tone.
    let mut f = 222 + ((h >> 24) & 31) + (patch >> 3);
    let can = w.canopy[i];
    let c: Rgb = if can != 0 {
        if roll < pal.snow_canopy[can as usize] { snow } else { pal.canopy[can as usize] }
    } else {
        let cov = w.cover[i];
        if stands_up(cov) {
            if cov == M_EMBER {
                // A fire with no wood is cold ash.
                if w.wear[i] == 0 {
                    pal.mat[M_ASH as usize]
                } else {
                    alpha = EMISSIVE;
                    pal.ember[((h >> 5).wrapping_add(flicker) % 3) as usize]
                }
            } else if (cov == M_DOOR || cov == M_WINDOW) && pal.daylight < 0.5 {
                alpha = EMISSIVE;
                pal.mat[cov as usize]
            } else if takes_snow(cov) && snow_roll < pal.snow_roof * (255 - w.wear[i] as u32) / 255 {
                // Under a building the wear layer holds its warmth: a heated
                // roof stays clear while a cold one is dusted white. The roof
                // and the shading of its faces always show through.
                palette::mix(pal.mat[cov as usize], snow, 0.28)
            } else {
                pal.mat[cov as usize]
            }
        } else if is_crop(cov) {
            // Each crop is laid out its own way, so fields can be told apart:
            // wheat in close furrows, potatoes in ridged rows with bare earth
            // between, hemp in tall lines up and down, hops on a grid of poles.
            let (crop, stage) = (crop_of(cov), (cov & 7) as usize);
            let color = pal.crop[crop as usize][stage];
            let up = stage > 2;
            match crop {
                POTATO if up && y.is_multiple_of(3) => pal.soil,
                HEMP if up && x & 1 == 0 => {
                    f = (f * 200) >> 8;
                    color
                }
                HOPS if up && x.is_multiple_of(3) && y.is_multiple_of(3) => pal.mat[M_RIDGE as usize],
                HOPS if up && (x.is_multiple_of(3) || y.is_multiple_of(3)) => pal.soil,
                WHEAT if y & 1 == 0 => {
                    f = (f * 232) >> 8;
                    color
                }
                _ => color,
            }
        } else if cov == C_FIELD_FENCE {
            // Split rails: a post every few pixels, pale wood between.
            if (x + y).is_multiple_of(4) { pal.mat[M_RIDGE as usize] } else { pal.mat[M_LOGS as usize] }
        } else if cov == C_FENCE {
            // Posts, a little lighter where the rail catches the light.
            if (x + y) & 1 == 0 { pal.mat[M_FRAME as usize] } else { pal.mat[M_RIDGE as usize] }
        } else if is_bridge(cov) {
            // Planks across the deck, rails along its sides.
            if cov == C_RAIL {
                pal.mat[M_RIDGE as usize]
            } else {
                if ((x + y) / 2).is_multiple_of(3) {
                    f = (f * 214) >> 8;
                }
                pal.mat[M_FRAME as usize]
            }
        } else if cov == C_PORCH {
            // Planks.
            if (x + y) & 1 == 0 {
                f = (f * 226) >> 8;
            }
            pal.mat[M_FRAME as usize]
        } else if cov == C_GARDEN || cov == M_GARDEN {
            // Rows of green on dark earth, with something red or yellow
            // ripening here and there; bare under the snow.
            if snow_roll < pal.snow_wall {
                snow
            } else if (x + y).is_multiple_of(3) {
                pal.soil
            } else if h & 7 == 0 {
                [[190, 60, 44], [214, 178, 84]][((h >> 4) & 1) as usize]
            } else {
                pal.crop[POTATO as usize][5]
            }
        } else if cov == C_STUBBLE {
            pal.stubble[(field_roll < pal.stubble_thr) as usize]
        } else if cov == C_STONES {
            // Loose stones, lit on one side; snow settles on them.
            if snow_roll < pal.snow_ground {
                snow
            } else if h & 1 == 0 {
                pal.mat[M_SPOIL as usize]
            } else {
                pal.mat[M_SPOIL as usize + 1]
            }
        } else {
            let g = w.ground[i];
            // An old road looks as worn as roads get, whatever the traffic.
            let wear = if g == G_ROAD { wear.max(crate::config::WEAR_PACKED) } else { wear };
            if wear < WEAR_DIRT && !is_water(g) && snow_lies(w, pal, x, y, snow_roll) {
                // Paths stay dark through the snow; light traffic only packs it down.
                if wear >= WEAR_TRAMPLED { pal.snow_trodden } else { snow }
            } else {
                if wear < 24 && !is_water(g) {
                    // Tufts and pebbles.
                    if h & 63 == 0 {
                        f = (f * 200) >> 8;
                    } else if h & 127 == 3 {
                        f = (f * 284) >> 8;
                    }
                }
                // Dither between wear levels.
                let lvl = ((wear as u32 + (h & 15)) >> 4).min(15);
                if g == G_ROCK && wear < 24 && (h >> 16) & 63 == 0 {
                    // Now and then a tuft in a crack of the rock.
                    pal.scrub
                } else if g == G_MARSH && (h >> 16) & 31 < 3 {
                    // Standing water.
                    pal.ground[G_WATER as usize][0]
                } else {
                    pal.ground[g as usize][lvl as usize]
                }
            }
        }
    };
    // Faint shading of the slopes, lit from the north-west, to give the land shape.
    let slope = w.height(x as f32 - 12.0, y as f32 - 12.0) - w.height(x as f32 + 12.0, y as f32 + 12.0);
    f = (f as f32 * (1.0 + (slope * 2.5).clamp(-0.12, 0.12))) as u32;
    // Whatever stands up from the ground throws a shadow the way the clock's
    // hour hand points: the pixels toward the light, a step or a few away,
    // are the ones that can shade this one. Trees cast only a short one.
    if can == 0 && !stands_up(w.cover[i]) {
        let shaded = shadow.iter().take_while(|s| s.0 != 0 || s.1 != 0).enumerate().any(|(k, &(dx, dy))| {
            let (sx, sy) = (x as i32 + dx, y as i32 + dy);
            w.inside(sx, sy) && {
                let j = sy as usize * w.size + sx as usize;
                // (A site's bare earth lies flat.)
                (stands_up(w.cover[j]) && !matches!(w.cover[j], M_SITE | M_MOAT)) || (k == 0 && w.canopy[j] != 0)
            }
        });
        if shaded {
            f = (f * pal.shadow) >> 8;
        }
    }
    [
        ((c[0] as u32 * f) >> 8).min(255) as u8,
        ((c[1] as u32 * f) >> 8).min(255) as u8,
        ((c[2] as u32 * f) >> 8).min(255) as u8,
        alpha,
    ]
}

/// Does snow lie on this pixel of open ground? Out in the open it comes
/// first; near a worn road or a building it comes late.
#[inline]
fn snow_lies(w: &World, pal: &Pal, x: usize, y: usize, roll: u32) -> bool {
    let (ground, road, wall) = (pal.snow_ground, pal.snow_road, pal.snow_wall);
    // Most of the time the answer is the same wherever the pixel is.
    if roll >= ground.max(wall) {
        return false;
    }
    if roll < road.min(wall) {
        return true;
    }
    // The heaviest wear close by (the further ring counts half), and whether
    // a building stands within a few pixels.
    const RING: [(i32, i32); 16] =
        [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2), (7, 0), (-7, 0), (0, 7), (0, -7), (5, 5), (-5, 5), (5, -5), (-5, -5)];
    let (mut worn, mut built) = (w.wear[y * w.size + x] as u32, false);
    for (k, (dx, dy)) in RING.iter().enumerate() {
        let (px, py) = (x as i32 + dx, y as i32 + dy);
        if w.inside(px, py) {
            let j = py as usize * w.size + px as usize;
            if stands_up(w.cover[j]) {
                built = true;
            } else {
                worn = worn.max(w.wear[j] as u32 >> (k / 8));
            }
        }
    }
    let sheltered = (worn * 2).min(255);
    roll < if built { wall } else { (ground * (255 - sheltered) + road * sheltered) / 255 }
}

/// What every pixel of the world pass needs to know.
#[derive(Clone, Copy)]
struct Scene<'a> {
    w: &'a World,
    pal: &'a Pal,
    noise: &'a [u8],
    flicker: u32,
    /// Where to look for whatever casts a shadow onto a pixel: offsets toward
    /// the light, nearest first, ending at the first (0, 0). All (0, 0) at
    /// night and from far out, where a shadow a few pixels long is only noise.
    shadow: [(i32, i32); 8],
}

/// The shadow offsets for this moment. Shadows fall the way the hour hand
/// points - north at noon, south at six in the morning, west at nine, east at
/// three - long when the sun is low and short at midday.
fn shadow_steps(clock: &crate::time::Clock, zoom: i32) -> [(i32, i32); 8] {
    let mut steps = [(0, 0); 8];
    let (rise, set) = clock.sun();
    let t = clock.day_frac();
    if zoom > 2 || t <= rise || t >= set {
        return steps;
    }
    let hour = (t * 24.0) % 12.0;
    let a = hour / 12.0 * std::f32::consts::TAU;
    let (fall_x, fall_y) = (a.sin(), -a.cos());
    let height = ((t - rise) / (set - rise) * std::f32::consts::PI).sin();
    let length = (8.0 - 6.0 * height).round() as usize;
    for (k, step) in steps.iter_mut().enumerate().take(length.clamp(2, 8)) {
        let r = (k + 1) as f32;
        *step = ((-fall_x * r).round() as i32, (-fall_y * r).round() as i32);
    }
    steps
}

fn world_pass(w: &World, cam: &Camera, pal: &Pal, noise: &[u8], flicker: u32, shadow: [(i32, i32); 8], frame: &mut Frame) {
    let scene = Scene { w, pal, noise, flicker, shadow };
    let (ox, oy) = cam.origin(frame.w, frame.h);
    let z = cam.zoom;
    let size = w.size as i32;
    let fw = frame.w;
    frame.px.par_chunks_mut(fw).enumerate().for_each(|(fy, row)| {
        let wy = oy + fy as i32 * z;
        for (fx, px) in row.iter_mut().enumerate() {
            let wx = ox + fx as i32 * z;
            // Sample the middle of the block this framebuffer pixel covers.
            let (sx, sy) = (wx + z / 2, wy + z / 2);
            if sx < 0 || sy < 0 || sx >= size || sy >= size {
                let v = 14 + (hash2(fx as u32, fy as u32, 3) & 3) as u8;
                *px = [v, v - 2, v, 255];
                continue;
            }
            let wear = if z == 1 {
                w.wear[sy as usize * w.size + sx as usize]
            } else {
                // Thin paths must not vanish when zoomed out: take the block maximum.
                // From very far out every other row (or every fourth) is enough.
                let (x0, x1) = (wx.max(0) as usize, (wx + z).min(size) as usize);
                let mut m = 0u8;
                for yy in (wy.max(0)..(wy + z).min(size)).step_by((z as usize / 8).max(1)) {
                    let r = yy as usize * w.size + x0..yy as usize * w.size + x1;
                    m = m.max(*w.wear[r.clone()].iter().max().unwrap_or(&0));
                    // An old road shows from afar like a worn one.
                    if w.ground[r].contains(&G_ROAD) {
                        m = m.max(crate::config::WEAR_PACKED);
                    }
                }
                m
            };
            *px = world_pixel(&scene, sx as usize, sy as usize, wear);
        }
    });
}

/// A storage yard's piles: logs, stone, coal and iron in four bays, each as
/// high as the yard is full of it.
fn yards_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let piles = [(Cargo::Wood, [126, 92, 58], [96, 70, 44]), (Cargo::Stone, [158, 154, 146], [108, 104, 100]), (Cargo::Coal, [44, 42, 46], [28, 26, 30]), (Cargo::Iron, [150, 92, 64], [110, 66, 48])];
    // Felled wood lying at a building, waiting to be fetched (or for its
    // builders): logs stacked beside the door, a row for every three.
    for b in game.buildings.iter().flatten().filter(|b| b.felled > 0) {
        let rows = (b.felled as u32).div_ceil(3).min(6) as i32;
        let front = b.kind().front();
        for row in 0..rows {
            for col in 0..4 {
                let (x, y) = b.pose.world(-6.0 - col as f32, front + 2.0 + row as f32);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, if col == 0 || col == 3 { [96, 70, 44] } else { [126, 92, 58] });
            }
        }
    }
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::StorageYard) {
        for (k, &(cargo, top, side)) in piles.iter().enumerate() {
            let full = b.goods[cargo as usize] as f32 / b.room(cargo as usize).max(1) as f32;
            // A bay of 4 x 12 pixels, filled from the back as the stock grows.
            let rows = (full.min(1.0) * 12.0).round() as i32;
            let u0 = -10.0 + k as f32 * 5.5;
            for row in 0..rows {
                for col in 0..4 {
                    let (x, y) = b.pose.world(u0 + col as f32, -6.5 + row as f32);
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                    frame.put(fx, fy, if (row + col) % 3 == 0 { side } else { top });
                }
            }
        }
    }
}

/// The war map, over the picture: the world greyed toward a middle tone -
/// so snow, summer green and night all come out alike - and over it our
/// garrisons and towers as blue squares, our soldiers as blue dots and the
/// dead as red ones, each ringed dark so it stands out on any ground.
fn war_map_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    for p in frame.px.iter_mut() {
        let luma = (p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) >> 8;
        // (A narrow band: snow and bare ground, day and night, all near alike.)
        let grey = 92 + luma * 56 / 255;
        for c in 0..3 {
            p[c] = ((p[c] as u32 + grey * 7) / 8) as u8;
        }
    }
    let big = if cam.zoom >= 4 { 1 } else { 2 };
    const OURS: Rgb = [70, 150, 255];
    const THEIRS: Rgb = [240, 48, 40];
    let mut marks: Vec<(f32, f32, i32, Rgb)> = Vec::new();
    for b in game.buildings.iter().flatten().filter(|b| b.built && (crate::sim::war::is_garrison(b.kind()) || b.kind() == Kind::Tower)) {
        marks.push((b.pose.x, b.pose.y, big + 1, [40, 90, 190]));
    }
    marks.extend(game.soldiers.iter().filter(|s| s.visible()).map(|s| (s.x, s.y, big - 1, OURS)));
    marks.extend(game.skeletons.iter().map(|d| (d.x, d.y, big - 1, THEIRS)));
    // Every ring first, then every middle: a crowd reads as one patch of
    // colour with a dark edge, not as a dark blot.
    for ring in [true, false] {
        for &(x, y, r, c) in &marks {
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
            let r = r.max(1) + ring as i32;
            for dy in -r..=r {
                for dx in -r..=r {
                    frame.put(fx + dx, fy + dy, if ring { [16, 16, 24] } else { c });
                }
            }
        }
    }
}

/// Villagers: a figure with hands and tools at full zoom (`figure`), a head
/// and a body further out, a single pixel from afar. Anyone under the trees
/// is hidden by the canopy.
/// The dead: bare bone, a rusted blade swung at whatever they strike.
fn dead_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    let w = &game.world;
    let z = cam.zoom;
    for s in game.skeletons.iter().filter(|s| w.inside(s.x as i32, s.y as i32)) {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, s.x, s.y);
        if fx < -8 || fy < -8 || fx > frame.w as i32 + 7 || fy > frame.h as i32 + 7 {
            continue;
        }
        let (head, body): (Rgb, Rgb) = ([232, 228, 212], [196, 190, 172]);
        if 4 / z >= 4 {
            let (dx, dy) = (s.look.0 - s.x, s.look.1 - s.y);
            let face = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy > 0.0 { 0 } else { 2 };
            let act = if s.striking { Act::Slash } else { Act::Walk };
            let (frames, fps) = act.frames();
            let step = ((time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * fps * 0.6) as u32 % frames;
            figure::draw(frame, fx, fy, &Figure { face, act, step, head, body, load: None, lamp: false, kit: Kit::None });
        } else {
            // Pale against the forest even far off.
            frame.put(fx, fy - 1, head);
            frame.put(fx, fy, body);
            if z <= 4 {
                frame.put(fx + 1, fy, head);
            }
        }
    }
}

/// Arrows in flight: a dark shaft and a pale head, along the way they fly.
fn arrows_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    for a in &game.arrows_flying {
        let d = a.vx.hypot(a.vy).max(0.01);
        let (ux, uy) = (a.vx / d, a.vy / d);
        for k in 0..3 {
            let (fx, fy) = cam.to_frame(frame.w, frame.h, a.x - ux * k as f32, a.y - uy * k as f32);
            frame.put(fx, fy, if k == 0 { [200, 200, 210] } else { [96, 70, 44] });
        }
    }
}

/// Flames dancing over the roof of every building on fire.
fn flames_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    const FLAME: [Rgb; 3] = [[255, 214, 96], [244, 132, 44], [196, 62, 30]];
    let beat = (time * 8.0) as u32;
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.burning > 0) else { continue };
        let r = b.kind().radius();
        let (cx, cy) = cam.to_frame(frame.w, frame.h, b.pose.x, b.pose.y);
        let rf = (r / cam.zoom as f32) as i32 + 2;
        if cx < -rf || cy < -rf || cx > frame.w as i32 + rf || cy > frame.h as i32 + rf {
            continue;
        }
        // More flame as the fire takes hold, then less as it burns out.
        let t = b.burning as f32 / crate::config::BURN_TICKS as f32;
        let tongues = (r * r * 0.25 * (t * 4.0).min(1.0).min((1.0 - t) * 3.0 + 0.2)) as u32;
        for k in 0..tongues {
            let h = hash2(i as u32, k, beat + k % 3);
            let (u, v) = (((h & 255) as f32 / 255.0 - 0.5) * 2.0 * r, (((h >> 8) & 255) as f32 / 255.0 - 0.5) * 2.0 * r);
            let (x, y) = b.pose.world(u, v);
            if !b.pose.contains(x, y, 0.0) {
                continue;
            }
            let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
            let c = FLAME[((h >> 16) % 3) as usize];
            frame.put(fx, fy, c);
            frame.put(fx, fy - 1, FLAME[0]);
        }
    }
}

/// The soldiers out of doors: spearmen in iron caps and blue-grey, with
/// spear and shield; bowmen hooded in green, with the bow.
fn soldiers_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    use crate::sim::war::Arm;
    let w = &game.world;
    let z = cam.zoom;
    for s in game.soldiers.iter().filter(|s| s.visible() && w.inside(s.x as i32, s.y as i32)) {
        if w.canopy[w.idx(s.x as usize, s.y as usize)] != 0 {
            continue;
        }
        let (fx, fy) = cam.to_frame(frame.w, frame.h, s.x, s.y);
        if fx < -8 || fy < -8 || fx > frame.w as i32 + 7 || fy > frame.h as i32 + 7 {
            continue;
        }
        let tint = (hash2(s.id, 0, 17) & 7) as u8;
        let (mut head, mut body, kit): (Rgb, Rgb, Kit) = match s.arm {
            Arm::Spear => ([150, 152, 160], [70 + tint, 80 + tint, 120], Kit::Spear),
            Arm::Bow => ([70, 96, 58], [62 + tint, 92 + tint, 58], Kit::Bow),
            Arm::Sword => ([150, 152, 160], [128 + tint, 50 + tint, 46], Kit::Sword),
            // Riders: raiders in a brown jerkin and bare-headed, cavalry in
            // iron and deep blue, horse archers hooded in green.
            Arm::Raider => ([104, 70, 42], [124 + tint, 92 + tint, 56], Kit::Sword),
            Arm::Cavalry => ([150, 152, 160], [52 + tint, 62 + tint, 116], Kit::Spear),
            Arm::HorseArcher => ([70, 96, 58], [140 + tint, 118 + tint, 80], Kit::Bow),
        };
        // Armour over it: mail grey, leather brown. A hired sword keeps the
        // traveller's hood.
        match s.armour {
            2 => body = [128 + tint, 130 + tint, 138],
            1 => body = [118 + tint, 82 + tint, 50],
            _ => {}
        }
        if s.merc {
            head = [176, 150, 116];
        }
        if 4 / z >= 4 {
            let walking = s.path.get(s.next).filter(|_| !s.drilling);
            let toward = walking.copied().unwrap_or(s.look);
            let (dx, dy) = (toward.0 - s.x, toward.1 - s.y);
            let face = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy > 0.0 { 0 } else { 2 };
            let fighting = s.fought < 16;
            let act = if fighting || s.drilling {
                match kit {
                    Kit::Bow => Act::Shoot,
                    Kit::Sword => Act::Slash,
                    _ => Act::Thrust,
                }
            } else if walking.is_some() {
                Act::Walk
            } else {
                Act::Stand
            };
            let (frames, fps) = act.frames();
            // In a fight the blow lands on the beat: the thrust out, the arrow loosed.
            let step = if fighting { 1 } else { ((time + (hash2(s.id, 0, 29) & 255) as f32 / 64.0) * fps) as u32 % frames };
            figure::draw(frame, fx, fy, &Figure { face, act, step, head, body, load: None, lamp: false, kit });
        } else {
            frame.put(fx, fy - 1, head);
            frame.put(fx, fy, body);
        }
    }
}

fn people_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    let w = &game.world;
    let z = cam.zoom;
    let day = game.clock.day();
    for n in &game.npcs {
        if !n.visible() || !w.inside(n.x as i32, n.y as i32) {
            continue;
        }
        // A fisher at work is out in a boat, drawn with the boats (close enough to see one).
        let fishing = z <= 2 && n.state == State::Work && game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::Dock);
        // At a tree, a woodcutter stands back from the trunk, facing it, and
        // is drawn even under the crown so the axe can be seen.
        let chopping = n.state == State::Chop && (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6;
        if fishing || (!chopping && w.canopy[w.idx(n.x as usize, n.y as usize)] != 0) {
            continue;
        }
        let (fx, fy) = cam.to_frame(frame.w, frame.h, n.x, n.y);
        if fx < -6 || fy < -6 || fx > frame.w as i32 + 5 || fy > frame.h as i32 + 5 {
            continue;
        }
        let tint = (hash2(n.id, 0, 17) & 15) as u8;
        // Seen from above, a bare head is hair: dark, brown, fair or grey.
        let hair: Rgb = [[62, 46, 34], [104, 70, 42], [168, 136, 82], [140, 136, 130]][(hash2(n.id, 0, 31) % 4) as usize];
        let trade = game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map(|b| b.kind());
        let watch = game.hall == Some(n.job);
        let (head, body): (Rgb, Rgb) = match n.state {
            // Travellers: a grey-green cloak. Guards: a red tabard.
            _ if n.guest => ([176, 150, 116], [84 + tint, 100 + tint, 84]),
            _ if watch => ([150, 150, 160], [140 + tint, 40 + tint, 36]),
            State::Arrive => ([150, 124, 100], [74 + tint, 66 + tint, 62]),
            State::Build | State::ToBuild => (hair, [128 + tint, 104 + tint, 70]),
            State::Work | State::ToWork | State::ToSpot | State::ToForage | State::Chop | State::Forage => match trade {
                // Straw hats in the fields, red for the axe, green for the bow, grey dust for the mines.
                Some(Kind::Woodcutter) => (hair, [132 + tint, 62 + tint, 50]),
                Some(Kind::Hunter) => (hair, [62 + tint, 92 + tint, 58]),
                Some(Kind::Mine | Kind::CoalMine | Kind::IronMine) => ([120, 116, 112], [84 + tint, 82 + tint, 86]),
                // Floury aprons, a fisher's blue, a stall-keeper's red.
                Some(Kind::Mill | Kind::Bakery) => (hair, [214 + tint, 208 + tint, 196]),
                Some(Kind::Dock) => (hair, [62 + tint, 96 + tint, 124]),
                Some(Kind::Smithy) => (hair, [70 + tint, 54 + tint, 44]),
                Some(Kind::Market) => (hair, [150 + tint, 70 + tint, 60]),
                _ => ([196, 170, 104], [118 + tint, 86 + tint, 54]),
            },
            _ => (hair, [86 + tint, 92 + tint, 112 + tint]),
        };
        // Pixels across: a grown villager is 4 at full zoom, a child 2, and
        // both shrink with the world as the view zooms out.
        let size = (if n.adult(day) { 4 } else { 2 }) / z;
        if size >= 4 {
            let (act, toward) = if let Some(&p) = n.path.get(n.next).filter(|_| walking(n.state)) {
                (Act::Walk, Some(p))
            } else if chopping {
                (Act::Chop, None)
            } else if n.state == State::Build && (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6 {
                (Act::Hammer, game.buildings.get(n.site as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y)))
            } else if matches!(n.state, State::Chat | State::Cheer) || (matches!(n.state, State::Loiter | State::Rest) && (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6) {
                // Turned to whoever they are talking with, or the building
                // just finished; or, in their place, to the fire, the table,
                // the street or the work they are watching.
                (Act::Stand, Some(n.look))
            } else {
                (Act::Stand, Some((n.tx, n.ty)))
            };
            let face = match toward.map(|(x, y)| (x - n.x, y - n.y)) {
                Some((dx, dy)) if dx.abs().max(dy.abs()) > 0.3 => {
                    if dx.abs() > dy.abs() {
                        if dx > 0.0 { 1 } else { 3 }
                    } else if dy > 0.0 {
                        0
                    } else {
                        2
                    }
                }
                _ => (hash2(n.id, 0, 23) % 4) as u8,
            };
            let (frames, fps) = act.frames();
            let step = ((time + (hash2(n.id, 0, 29) & 255) as f32 / 64.0) * fps) as u32 % frames;
            // Logs, a basket of mushrooms and berries, meat, fish, stone; else a
            // sack. Or all they own in a bundle, on the way to a new house.
            let load = if n.bundle && n.carry == 0 { Some([198, 170, 120]) } else { None };
            let load = load.or((n.carry > 0).then_some(match n.cargo {
                Cargo::Wood => [126, 92, 58],
                Cargo::Food => [176, 128, 74],
                Cargo::Meat => [150, 62, 52],
                Cargo::Fish => [170, 184, 192],
                Cargo::Stone => [140, 138, 132],
                _ => [222, 200, 140],
            }));
            let (ox, oy) = if chopping { figure::forward(face) } else { (0, 0) };
            // The watch carry spears; up on a tower, the tower's bows.
            let up = game.on_tower(n).is_some();
            let kit = if up { Kit::Bow } else if watch && n.adult(day) { Kit::Spear } else { Kit::None };
            let act = if up && game.skeletons.iter().any(|d| (d.x - n.x).hypot(d.y - n.y) < crate::config::BOW_RANGE * crate::config::TOWER_REACH) { Act::Shoot } else { act };
            let face = if up { face_toward(n.look.0 - n.x, n.look.1 - n.y).unwrap_or(face) } else { face };
            let fig = Figure { face, act, step, head, body, load, lamp: watch && !up, kit };
            figure::draw(frame, fx - ox * 4, fy - oy * 4, &fig);
        } else if size == 2 {
            // 2 x 2 with a shadow pixel to the south-east.
            frame.blend(fx + 1, fy + 1, [0, 0, 0], 90);
            frame.put(fx - 1, fy - 1, head);
            frame.put(fx, fy - 1, head);
            frame.put(fx - 1, fy, body);
            frame.put(fx, fy, body);
            if n.carry > 0 {
                frame.put(fx + 1, fy, [222, 200, 140]);
            }
            if watch {
                frame.glow(fx + 1, fy - 1, [255, 214, 120]);
            }
        } else if size == 1 {
            frame.put(fx, fy - 1, head);
            frame.put(fx, fy, body);
        } else {
            frame.put(fx, fy, head);
        }
    }
}

/// States in which a villager is walking a path.
/// The way a figure faces to look along (dx, dy), if that is any way at all.
fn face_toward(dx: f32, dy: f32) -> Option<u8> {
    if dx.abs().max(dy.abs()) < 0.3 {
        None
    } else if dx.abs() > dy.abs() {
        Some(if dx > 0.0 { 1 } else { 3 })
    } else {
        Some(if dy > 0.0 { 0 } else { 2 })
    }
}

fn walking(s: State) -> bool {
    matches!(
        s,
        State::ToWork | State::ToSpot | State::ToForage | State::ToStones | State::ToStore | State::ToFetch | State::ToPier | State::ToLoiter | State::ToHome | State::ToBuild | State::Arrive | State::Leave | State::Flee
    )
}

/// Windmill sails: four arms turning over the tower, the cap turned into the
/// wind, faster the harder it blows. A watermill's wheel needs no sails.
fn sails_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let (strength, toward) = game.clock.wind();
    // How far round the sails have gone: they creep in a calm and race in a gale.
    let turn = time * (0.3 + strength * 3.0);
    let z = cam.zoom as f32;
    let w = &game.world;
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && matches!(b.kind(), Kind::Mill | Kind::DrainMill)) else { continue };
        // (A drain mill pumps by the wind: sails, though it stands by the water.)
        if b.kind() == Kind::Mill && b.water <= crate::config::MILL_WATER {
            // A watermill: its wheel stands across the water's edge on the
            // side nearest the water, on an axle from the tower wall. From
            // above a wheel is a rectangle - its width along the axle, its
            // round along the bank - with the paddles running across it.
            let wet = |x: f32, y: f32| w.inside(x as i32, y as i32) && is_water(w.ground[w.idx(x as usize, y as usize)]);
            let nearest = (0..32)
                .filter_map(|k| {
                    let (uy, ux) = (k as f32 * std::f32::consts::TAU / 32.0).sin_cos();
                    (10..40).find(|&r| wet(b.pose.x + ux * r as f32, b.pose.y + uy * r as f32)).map(|r| (r, ux, uy))
                })
                .min_by_key(|t| t.0);
            let Some((near, ux, uy)) = nearest else { continue };
            let (vx, vy) = (-uy, ux);
            let at = near as f32 + 1.0;
            let put = |frame: &mut Frame, along: f32, round: f32, colour: Rgb| {
                let (x, y) = (b.pose.x + ux * along + vx * round, b.pose.y + uy * along + vy * round);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, colour);
            };
            // The axle, from the wall out to the wheel.
            for k in 0..((at - 10.0) * 2.0) as i32 {
                put(frame, 10.0 + k as f32 * 0.5, 0.0, [70, 54, 40]);
            }
            // The wheel: 16 across, 5 wide; a paddle every 4, moving along.
            let spin = time * 6.0 + i as f32;
            for t in -16..=16 {
                let round = t as f32 * 0.5;
                let paddle = (round + spin).rem_euclid(4.0) < 1.2;
                for s in -5i32..=5 {
                    let along = at + s as f32 * 0.5;
                    let rim = s.abs() >= 4;
                    let colour = if rim { [86, 62, 40] } else if paddle { [150, 112, 66] } else { [62, 46, 32] };
                    put(frame, along, round, colour);
                }
            }
            // White water churned up at the wheel's ends, where it is wet.
            for k in 0..14u32 {
                let h = crate::rng::hash2(i as u32, k, (time * 6.0) as u32);
                let end = if h & 1 == 0 { 1.0 } else { -1.0 };
                let (along, round) = (at + ((h >> 1) & 7) as f32 * 0.5 - 1.0, end * (8.5 + ((h >> 4) & 7) as f32 * 0.5));
                if wet(b.pose.x + ux * along + vx * round, b.pose.y + uy * along + vy * round) {
                    put(frame, along, round, [210, 228, 240]);
                }
            }
            continue;
        }
        // A windmill: its sails on the cap, at the edge of the tower facing
        // into the wind, standing across it - seen from above, a turning
        // white cross, foreshortened.
        let into = toward * std::f32::consts::TAU;
        let (hx, hy) = (b.pose.x - into.cos() * 11.0, b.pose.y - into.sin() * 11.0);
        let across = (toward + 0.25) * std::f32::consts::TAU;
        let (ax, ay) = (across.cos(), across.sin());
        let (wx, wy) = (-ay, ax);
        for arm in 0..4 {
            let a = turn + i as f32 + arm as f32 * std::f32::consts::FRAC_PI_2;
            let (s, c) = a.sin_cos();
            // The cloth of each sail lies to one side of its arm, a pixel wide.
            let (px, py) = (-ax * s + wx * c * 0.35, -ay * s + wy * c * 0.35);
            let len = (px * px + py * py).sqrt().max(0.01);
            for k in 1..17 {
                let r = k as f32;
                let (x, y) = (hx + ax * c * r + wx * s * r * 0.35, hy + ay * c * r + wy * s * r * 0.35);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, if k < 3 { [70, 54, 40] } else if (k as f32 * z) as i32 % 3 == 0 { [196, 190, 176] } else { [238, 234, 226] });
                if k >= 4 {
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x + px / len, y + py / len);
                    frame.put(fx, fy, [214, 208, 194]);
                }
            }
        }
    }
}

/// A market the villagers set up: more stalls set out about it, the more it
/// holds - a striped awning over a counter of goods, up to eight. Only to look at.
fn stalls_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    const AWNINGS: [Rgb; 4] = [[150, 40, 38], [214, 178, 84], [70, 110, 150], [100, 140, 70]];
    let z = cam.zoom;
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Market && b.pose.span == 1) {
        let held = b.goods.iter().sum::<u32>();
        let stalls = (1 + held / 12).min(8) as usize;
        // Its stalls where there was room, each turned its own way - an
        // awning over a counter, a striped half and a plank half.
        for (k, &(x, y, a)) in b.stalls.iter().enumerate().take(stalls) {
            let (c, s) = (a.cos(), a.sin());
            let (w, h) = if z == 1 { (6, 4) } else { (3, 2) };
            for j in -h..h {
                for i in -w..=w {
                    let (u, v) = (i as f32 * z as f32, j as f32 * z as f32);
                    let (px, py) = (x - u * s + v * c, y + u * c + v * s);
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, px, py);
                    let colour = if j < 0 { if (i >> 1) & 1 == 0 { AWNINGS[k % 4] } else { [226, 216, 196] } } else { [120, 84, 50] };
                    frame.put(fx, fy, colour);
                }
            }
        }
    }
}

/// The fishers' boats: one for each fisher out, rowing slowly about the
/// water off the pier. Only to look at.
fn boats_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let w = &game.world;
    // Each dock's fishers, in order of who came first: each has a boat of their own.
    let mut crews: Vec<Vec<&crate::sim::npc::Npc>> = vec![Vec::new(); game.buildings.len()];
    for n in game.npcs.iter() {
        if let Some(crew) = crews.get_mut(n.job as usize) {
            crew.push(n);
        }
    }
    for crew in crews.iter_mut() {
        crew.sort_by_key(|n| n.id);
    }
    // A boat nine pixels long along its heading, the fisher amidships if manned.
    let boat = |frame: &mut Frame, x: f32, y: f32, a: f32, manned: bool| {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
        let (hx, hy) = (a.cos(), a.sin());
        let (sx, sy) = (-hy, hx);
        for k in -4i32..=4 {
            let (bx, by) = (fx as f32 + hx * k as f32, fy as f32 + hy * k as f32);
            frame.put(bx.round() as i32, by.round() as i32, [110, 78, 48]);
            if k.abs() <= 3 {
                let fisher = manned && k.abs() <= 1;
                frame.put((bx + sx).round() as i32, (by + sy).round() as i32, [86, 62, 40]);
                frame.put((bx - sx).round() as i32, (by - sy).round() as i32, if fisher { [62, 96, 124] } else { [96, 70, 44] });
            }
        }
    };
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind() == Kind::Dock) else { continue };
        let wet = |x: f32, y: f32| w.inside(x as i32, y as i32) && is_water(w.ground[w.idx(x as usize, y as usize)]);
        // Each boat keeps to a spot of open water, drifting a little about it:
        // out where the dock last fished (the middle of a fish region, which
        // can be dry land), else off the pier's tip, else at the tip itself -
        // and always in water rowed to straight from the tip, not a lake beyond.
        let tip = b.pose.pier_tip();
        let reached = |x: f32, y: f32| {
            let steps = ((x - tip.0).hypot(y - tip.1) / 3.0) as i32 + 1;
            (0..=steps).all(|k| {
                let f = k as f32 / steps as f32;
                wet(tip.0 + (x - tip.0) * f, tip.1 + (y - tip.1) * f)
            })
        };
        let ring = |(tx, ty): (f32, f32)| -> Vec<(f32, f32)> {
            (0..24)
                .map(|j| {
                    let (a, r) = (j as f32 * 2.4, 12.0 + (j % 4) as f32 * 12.0);
                    (tx + a.cos() * r, ty + a.sin() * r)
                })
                .filter(|&(x, y)| (-6..=6).all(|d| wet(x + d as f32, y) && wet(x, y + d as f32)) && reached(x, y))
                .collect()
        };
        // Moored boats lie along the pier.
        let along = b.pose.dy.atan2(b.pose.dx);
        for k in 0..b.kind().jobs() as usize {
            let moor = b.pose.mooring(k);
            let Some(n) = crews[i].get(k).filter(|n| n.state == State::Work) else {
                boat(frame, moor.0, moor.1, along, false);
                continue;
            };
            // Out to the water the boat set out for.
            let mut spots = ring((n.tx, n.ty));
            if spots.is_empty() {
                spots = ring(tip);
            }
            if spots.is_empty() {
                spots.push(tip);
            }
            let sail = (((n.tx - tip.0).hypot(n.ty - tip.1) / crate::config::BOAT_PACE) as u32).max(1) as f32;
            let (sx, sy) = spots[(k * 7 + i) % spots.len()];
            // How far out: rowing out, fishing there, or rowing back.
            let t = if n.timer > 0 { n.timer as f32 / sail } else { (n.work as f32 / sail).min(1.0) };
            let drift = time * 0.3 + k as f32;
            let at = t >= 1.0;
            let (x, y) = (moor.0 + (sx - moor.0) * t + if at { drift.sin() * 1.5 } else { 0.0 }, moor.1 + (sy - moor.1) * t + if at { (drift * 0.7).cos() } else { 0.0 });
            let heading = if at { 0.0 } else { (sy - moor.1).atan2(sx - moor.0) };
            boat(frame, x, y, heading, true);
        }
    }
}

/// Horses: the spare ones in their paddock, and one walking the capstan
/// beside each horse-powered mine.
fn horses_pass(game: &Game, cam: &Camera, time: f32, dt: f32, gin: &mut Vec<f32>, frame: &mut Frame) {
    use crate::sim::building::{BALES, GIN, STABLE_PEN};
    use std::f32::consts::{PI, TAU};
    if cam.zoom > 2 {
        return;
    }
    let z = cam.zoom;
    // A horse seven pixels long from above, head and tail, the body three
    // wide; heading `a` (radians, in the world); half that size zoomed out.
    let horse = |frame: &mut Frame, x: f32, y: f32, a: f32| {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
        let (hx, hy) = (a.cos().round() as i32, a.sin().round() as i32);
        let (sx, sy) = (-hy, hx);
        let reach = if z == 1 { 3 } else { 1 };
        for k in -reach..=reach {
            let (bx, by) = (fx + k * hx, fy + k * hy);
            let colour = if k == reach { [70, 48, 34] } else if k == -reach { [52, 36, 28] } else { [128, 84, 52] };
            frame.put(bx, by, colour);
            if z == 1 && k.abs() < reach - 1 {
                frame.put(bx + sx, by + sy, [118, 76, 46]);
                frame.put(bx - sx, by - sy, [104, 68, 42]);
            }
        }
    };
    // Directions in a building's own frame, turned into the world's.
    let heading = |b: &crate::sim::building::Building, du: f32, dv: f32| (du * b.pose.dx + dv * b.pose.dy).atan2(-du * b.pose.dy + dv * b.pose.dx);
    // Riders' horses, under them, heading the way they go or face.
    for s in game.soldiers.iter().filter(|s| s.arm.mounted() && s.visible()) {
        if !game.world.inside(s.x as i32, s.y as i32) || game.world.canopy[game.world.idx(s.x as usize, s.y as usize)] != 0 {
            continue;
        }
        let to = s.path.get(s.next).filter(|_| !s.drilling).copied().unwrap_or(s.look);
        horse(frame, s.x, s.y, (to.1 - s.y).atan2(to.0 - s.x));
    }
    // Horses waiting at a war stable for their riders: at the hay rack, on
    // either side of it.
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::WarStable) {
        for k in 0..(b.horses as usize).min(8) {
            let u = (6.5 + (k / 2) as f32 * 3.5) * if k % 2 == 0 { -1.0 } else { 1.0 };
            let (x, y) = b.pose.world(u, -27.0);
            horse(frame, x, y, heading(b, 0.0, -1.0));
        }
    }
    let mut working = vec![false; game.buildings.len()];
    for n in game.npcs.iter().filter(|n| n.state == State::Work) {
        if let Some(w) = working.get_mut(n.job as usize) {
            *w = true;
        }
    }
    // Each mine's horses: walking the gin while its miners work and the
    // pair is fed, else resting in the pen by the hay - and walking over
    // between the two.
    gin.resize(game.buildings.len(), 0.0);
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind().quarries().is_some()) else { continue };
        let (gu, gv) = GIN;
        let at_work = working[i] && b.horsed;
        gin[i] = (gin[i] + if at_work { dt } else { -dt } * 0.4).clamp(0.0, 1.0);
        for k in 0..(b.horses as usize).min(HORSES_PER_MINE as usize) {
            let a = time * 0.6 + i as f32 + k as f32 * PI;
            let ring = (gu + a.cos() * 5.0, gv + a.sin() * 5.0);
            let pen = (gu - 2.0 + k as f32 * 4.0, gv + 17.0);
            if gin[i] >= 1.0 {
                let (x, y) = b.pose.world(ring.0, ring.1);
                horse(frame, x, y, heading(b, -a.sin(), a.cos()));
            } else {
                let t = gin[i];
                let (u, v) = (pen.0 + (ring.0 - pen.0) * t, pen.1 + (ring.1 - pen.1) * t);
                let (x, y) = b.pose.world(u, v);
                let face = if t > 0.0 && t < 1.0 { heading(b, ring.0 - pen.0, ring.1 - pen.1) } else { heading(b, 0.0, -1.0) };
                horse(frame, x, y, face);
            }
        }
    }
    // Horses on their way to where they are to be kept.
    for h in &game.led {
        let (tx, ty) = h.path.get(h.next).copied().unwrap_or((h.x + 1.0, h.y));
        horse(frame, h.x, h.y, (ty - h.y).atan2(tx - h.x));
    }
    // A traveller's horse, led behind them.
    for n in game.npcs.iter().filter(|n| n.horse == 1 && n.visible() && n.state != State::Home) {
        let (tx, ty) = n.path.get(n.next).copied().unwrap_or((n.x + 1.0, n.y));
        let d = (tx - n.x).hypot(ty - n.y).max(0.001);
        let (ux, uy) = ((tx - n.x) / d, (ty - n.y) / d);
        horse(frame, n.x - ux * 6.0, n.y - uy * 6.0, uy.atan2(ux));
    }
    // Horses kept at a logistics center stand at its rail, nose to the hay,
    // four at most (those out with a horse cart are drawn with it).
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Logistics) {
        let here = b.horses as u32;
        let tied = here.min(crate::sim::building::RAIL_SPOTS.len() as u32);
        for &u in &crate::sim::building::RAIL_SPOTS[..tied as usize] {
            let (x, y) = b.pose.world(u + 0.5, b.kind().front() + crate::sim::building::RAIL_OUT);
            horse(frame, x, y, heading(b, 0.0, -1.0));
        }
    }
    // Travellers' horses at a tavern's rail, nose to the hay.
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Tavern && b.tied > 0) {
        use crate::sim::building::{TAVERN_HORSES, TAVERN_HORSE_V};
        for &u in &TAVERN_HORSES[..(b.tied as usize).min(TAVERN_HORSES.len())] {
            let (x, y) = b.pose.world(u, TAVERN_HORSE_V);
            horse(frame, x, y, heading(b, 0.0, -1.0));
            for (du, dv) in [(0.0, -6.0), (1.0, -6.0), (0.0, -7.0), (1.0, -7.0)] {
                let (hx, hy) = b.pose.world(u + du - 0.5, TAVERN_HORSE_V + dv);
                let (fx, fy) = cam.to_frame(frame.w, frame.h, hx, hy);
                frame.put(fx, fy, [212, 178, 96]);
            }
        }
    }
    // Spare horses kept at a farm, in its pen by the barn.
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Farm && b.horses > 0) {
        // No pen yet: by the barn's side.
        let (px, py, r) = b.sweep.as_ref().map(|s| s.ring_at).filter(|r| r.2 > 0.0).unwrap_or_else(|| {
            let (x, y) = b.pose.world(-26.0, 0.0);
            (x, y, 10.0)
        });
        for k in 0..b.horses as usize {
            let a = time * 0.03 + k as f32 * 2.6 + b.pose.x;
            horse(frame, px + a.cos() * r * 0.4, py + a.sin() * r * 0.4, a + std::f32::consts::FRAC_PI_2);
        }
    }
    // The spare horses at the horse farms, in pairs: from a grazing spot
    // to one of the hay bales and back, now and then.
    let stables: Vec<&crate::sim::building::Building> = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Stable).collect();
    for (s, b) in stables.iter().enumerate() {
        // (Those away pulling horse carts are no longer counted here.)
        let share = b.horses as u32;
        let (pu, pv) = STABLE_PEN;
        let spot = |pair: u32, step: i64| -> (f32, f32) {
            if step.rem_euclid(2) == 1 {
                let (bu, bv) = BALES[((step / 2) as usize + pair as usize) % BALES.len()];
                (pu + bu - 2.5, pv + bv + 0.5)
            } else {
                let h = hash2(pair, step as u32, s as u32 + 77);
                let (a, r) = ((h & 1023) as f32 / 1023.0 * TAU, 3.0 + ((h >> 10) & 7) as f32);
                (pu + a.cos() * r, pv + a.sin() * r)
            }
        };
        for pair in 0..share.div_ceil(2) {
            let phase = time * 0.05 + pair as f32 * 0.37 + s as f32 * 0.21;
            let (step, frac) = (phase.floor() as i64, phase.fract());
            let (from, to) = (spot(pair, step - 1), spot(pair, step));
            // The first third of each spell is spent walking over.
            let t = (frac * 3.0).min(1.0);
            let (u, v) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let a = if t < 1.0 { heading(b, to.0 - from.0, to.1 - from.1) } else { heading(b, 1.0, 0.3) };
            for k in 0..(share - pair * 2).min(2) {
                let (x, y) = b.pose.world(u + k as f32 * 1.0, v + k as f32 * 3.0);
                horse(frame, x, y, a);
            }
        }
    }
    // A group of settlers' wagon, or a hauler's horse cart: the horse beside
    // its driver, drawing a wagon - under canvas, or with its load showing.
    for n in game.npcs.iter().filter(|n| (n.wagon || n.cart == 2) && n.visible()) {
        // Which way they are going: toward the next point on their way.
        let (tx, ty) = n.path.get(n.next).copied().unwrap_or((n.x + 1.0, n.y));
        let d = (tx - n.x).hypot(ty - n.y).max(0.001);
        let (ux, uy) = ((tx - n.x) / d, (ty - n.y) / d);
        let a = uy.atan2(ux);
        horse(frame, n.x - ux * 6.0, n.y - uy * 6.0, a);
        let (hx, hy) = (a.cos().round() as i32, a.sin().round() as i32);
        let (fx, fy) = cam.to_frame(frame.w, frame.h, n.x - ux * 14.0, n.y - uy * 14.0);
        let (long, wide): (i32, i32) = if z == 1 { (3, 1) } else { (1, 0) };
        for k in -long..=long {
            for s in -wide..=wide {
                let bed = if n.wagon { [214, 204, 176] } else if n.carry > 0 { [150, 120, 80] } else { [126, 92, 58] };
                let colour = if k.abs() == long { [112, 78, 46] } else if s == 0 { bed } else { [bed[0] - 28, bed[1] - 28, bed[2] - 26] };
                frame.put(fx + k * hx - s * hy, fy + k * hy + s * hx, colour);
            }
            // The wheels, fore and aft.
            if z == 1 && k.abs() == 2 {
                frame.put(fx + k * hx - 2 * hy, fy + k * hy + 2 * hx, [50, 38, 30]);
                frame.put(fx + k * hx + 2 * hy, fy + k * hy - 2 * hx, [50, 38, 30]);
            }
        }
    }
}

/// A flag flies for a while from a building the villagers have just
/// finished: a pole at its middle, the cloth streaming, never still.
fn flags_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let tick = game.clock.tick;
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.raised > 0 && tick < b.raised + crate::config::FLAG_TICKS) else { continue };
        let (fx, fy) = cam.to_frame(frame.w, frame.h, b.pose.x, b.pose.y);
        if fx < -8 || fy < -8 || fx > frame.w as i32 + 8 || fy > frame.h as i32 + 8 {
            continue;
        }
        for dy in 0..5 {
            frame.put(fx, fy - dy, [60, 46, 36]);
        }
        let wave = ((time * 4.0) as u32 + i as u32) % 2;
        for dx in 1..=4i32 {
            let lift = ((dx as u32 + wave) % 2) as i32;
            frame.put(fx + dx, fy - 4 + lift, [214, 60, 48]);
            frame.put(fx + dx, fy - 3 + lift, [236, 220, 190]);
        }
    }
}

/// Hand carts behind their haulers: a box on two wheels, the load in it.
fn carts_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 1 {
        return;
    }
    for n in game.npcs.iter().filter(|n| n.cart == 1 && n.visible()) {
        let (tx, ty) = n.path.get(n.next).copied().unwrap_or((n.x + 1.0, n.y));
        let d = (tx - n.x).hypot(ty - n.y).max(0.001);
        let (ux, uy) = ((tx - n.x) / d, (ty - n.y) / d);
        let (fx, fy) = cam.to_frame(frame.w, frame.h, n.x - ux * 5.0, n.y - uy * 5.0);
        let (hx, hy) = (ux.round() as i32, uy.round() as i32);
        let (sx, sy) = (-hy, hx);
        let load = if n.carry > 0 { [168, 136, 92] } else { [96, 70, 46] };
        for k in -1..=1 {
            frame.put(fx + k * hx, fy + k * hy, load);
            frame.put(fx + k * hx + sx, fy + k * hy + sy, [120, 86, 52]);
            frame.put(fx + k * hx - sx, fy + k * hy - sy, [120, 86, 52]);
        }
        frame.put(fx + 2 * sx, fy + 2 * sy, [50, 38, 30]);
        frame.put(fx - 2 * sx, fy - 2 * sy, [50, 38, 30]);
    }
}

/// Camps on the road: a fire in a ring of stones, and a tent for every two
/// who stopped there for the night.
fn camps_pass(game: &Game, cam: &Camera, flicker: u32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let z = cam.zoom;
    for (i, c) in game.camps.iter().enumerate() {
        let (fx, fy) = cam.to_frame(frame.w, frame.h, c.x, c.y);
        if fx < -30 || fy < -30 || fx > frame.w as i32 + 30 || fy > frame.h as i32 + 30 {
            continue;
        }
        let tents = (c.people.div_ceil(2) as i32).clamp(1, 6);
        for k in 0..tents {
            let a = k as f32 / tents as f32 * std::f32::consts::TAU + i as f32;
            let (tx, ty) = cam.to_frame(frame.w, frame.h, c.x + a.cos() * 16.0, c.y + a.sin() * 16.0);
            // Canvas over a ridge pole, the sunward side lighter, the door dark.
            let (half, tall) = if z == 1 { (3, 2) } else { (1, 1) };
            for dy in -tall..=tall {
                for dx in -half..=half {
                    let colour = if dy == 0 { [150, 138, 110] } else if dy < 0 { [222, 212, 184] } else { [188, 178, 150] };
                    frame.put(tx + dx, ty + dy, colour);
                }
            }
            frame.put(tx + half, ty, [40, 34, 30]);
        }
        // The fire: stones round it, and the flames never still.
        let glow = [[255, 196, 84], [255, 150, 60], [240, 110, 50]][(hash2(i as u32, flicker, 43) % 3) as usize];
        if z == 1 {
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                frame.put(fx + dx, fy + dy, [112, 108, 104]);
            }
        }
        frame.put(fx, fy, glow);
    }
}

/// Cattle, sheep and pigs inside their fences. Purely for the eye: each animal
/// ambles slowly around a spot of its own, inside the ring.
fn animals_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(sweep) = b.as_ref().filter(|b| b.built).and_then(|b| b.sweep.as_ref()).filter(|s| s.fenced) else { continue };
        let Some(b) = b else { continue };
        let (cx, cy, radius) = sweep.ring_at;
        // The fence wanders in and out; keep the animals well inside it.
        let reach = radius * 0.75 - 1.0;
        let (body, spot): (Rgb, Rgb) = match sweep.animals {
            CATTLE => ([104, 70, 48], [214, 206, 190]),
            SHEEP => ([222, 216, 200], [70, 64, 60]),
            _ => ([214, 150, 140], [170, 110, 104]),
        };
        for k in 0..sweep.herd as u32 {
            let h = hash2(i as u32, k, 71);
            // A home spot in the pasture, and a slow circle around it.
            let (a, r) = ((h & 1023) as f32 / 1023.0 * std::f32::consts::TAU, ((h >> 10) & 255) as f32 / 255.0 * (reach - 2.0));
            let t = time * 0.12 + (h >> 18) as f32;
            let (x, y) = (cx + a.cos() * r + t.cos() * 1.5, cy + a.sin() * r + (t * 0.7).sin() * 1.5);
            if !b.pose.contains(x, y, 2.0) {
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
                frame.put(fx, fy, body);
                if cam.zoom == 1 {
                    frame.put(fx + 1, fy, if sweep.animals == SHEEP { body } else { spot });
                    frame.put(fx + if t.cos() > 0.0 { 2 } else { -1 }, fy, spot);
                }
            }
        }
    }
}
