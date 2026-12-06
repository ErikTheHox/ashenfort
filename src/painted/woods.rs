//! The trees kept on the graphics card (`dokumentation/painted-far-plan.md`,
//! phase B): the map in pieces, each a texture the card painted itself with
//! every tree that stands on it - its picture, turned, and by day its
//! shadow under the crowns - at the density of one step of the zoom ladder.
//! A frame lays the pieces in view, a quad each; the processor draws a
//! tree only when its piece is painted: when it first comes into view, and
//! again when its trees, the sun, the season or the snow have changed - a
//! few pieces a frame, the stale ones shown meanwhile. So a tree is the
//! same picture at every step out, and what a frame costs does not grow
//! with the trees in view (single pictures each frame: 186,848 at 1x on a
//! 4K screen, 411,601 a step out, 0.2 to 0.3 microseconds each).

use super::{pictured, CELL, MARGIN, TREE, VERTEX};
use ashenfort::config::{DAY_TICKS, FOREST_ZOOM, IN_BROWSER, PAINTED_CROWN, TREE_CELL, TREE_R_STEP};
use ashenfort::sim::Game;
use ashenfort::world::World;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use std::collections::HashMap;

/// A piece's texels across, at most (fewer where the screen's pixels to a
/// world pixel do not divide it: a piece is a whole number of world pixels).
const PIECE: u32 = 256;
/// The pieces kept at most (a quarter of a megabyte each on the card); the
/// longest unseen are dropped first.
const KEPT: usize = if IN_BROWSER { 256 } else { 1024 };
/// The pictures drawn into pieces in a frame, about: the pieces a frame
/// cannot do without are painted whatever they take.
const PICTURES: usize = 24_000;
/// The squares of the tree map looked over in a frame for trees felled,
/// grown or built over since their piece was painted.
const LOOKED: usize = 120_000;
/// A tree's shadow turns with the hour: a piece's is painted again when its
/// tip has moved about half a screen pixel - every this many ticks at one
/// screen pixel to a world pixel, sooner nearer in.
const SUN_TICKS: f32 = 43.0;

/// The view a frame shows: the world under its first pixel, world pixels
/// to a frame pixel, the frame's size, and how many of the screen's own
/// pixels a frame pixel is across.
#[derive(Clone, Copy)]
pub struct View {
    pub origin: (i32, i32),
    pub zoom: i32,
    pub size: (usize, usize),
    pub dots: u32,
}

/// A piece: its level - `dots` screen pixels to `zoom` world pixels - and
/// where in the map at that level.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Key {
    dots: u32,
    zoom: i32,
    x: i32,
    y: i32,
}

impl Key {
    /// World pixels across a piece of this level.
    fn span(&self) -> i32 {
        (PIECE / self.dots).max(1) as i32 * self.zoom
    }

    fn texels(&self) -> u32 {
        (PIECE / self.dots).max(1) * self.dots
    }

    /// The world it covers: x, y, and its span.
    fn rect(&self) -> (i32, i32, i32) {
        let s = self.span();
        (self.x * s, self.y * s, s)
    }

    /// The tree map's squares whose tree may reach into it, by its picture
    /// or its shadow: columns and rows, first and last.
    fn cells(&self, w: &World) -> ((usize, usize), (usize, usize)) {
        let cols = w.size.div_ceil(TREE_CELL);
        let reach = (1.0 + 15.0 * TREE_R_STEP) * (PAINTED_CROWN * CELL as f32 / (CELL - 2 * MARGIN) as f32 / 2.0 + 0.95) + 1.0;
        let cell = |v: f32| ((v / TREE_CELL as f32).floor().max(0.0) as usize).min(cols - 1);
        let (x, y, s) = self.rect();
        ((cell(x as f32 - reach), cell((x + s) as f32 + reach)), (cell(y as f32 - reach), cell((y + s) as f32 + reach)))
    }
}

/// What a piece was painted for, besides its trees: the sun's step (-1:
/// no shadows - night, or from afar), the season's turn (the looks before
/// and after and the 64th of a day from its first moment) and the snow.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    sun: i64,
    turn: (usize, usize, i32),
    snow: u8,
}

/// A look for a level now, and what to paint it by: the way and length of
/// the shadows, the days from the season's turn, the snow.
struct Now {
    look: Look,
    shadow: Option<(f32, f32)>,
    days: f32,
    snow: f32,
}

fn now(game: &Game, dots: u32, zoom: i32) -> Now {
    let clock = &game.clock;
    // The sun, at the last step of its turning for this level.
    let step = ((SUN_TICKS * zoom as f32 / dots as f32) as u64).max(1);
    let t = clock.day_frac() - (clock.tick % step) as f32 / DAY_TICKS as f32;
    let (rise, set) = clock.sun();
    // (As `Painted::draw` drew them each frame: the way the hour hand
    // points, longer when the sun is low; none from `FOREST_ZOOM` out.)
    let shadow = (zoom < FOREST_ZOOM && t > rise && t < set).then(|| {
        let a = (t * 24.0) % 12.0 / 12.0 * std::f32::consts::TAU;
        let height = ((t - rise) / (set - rise) * std::f32::consts::PI).sin();
        (a, 0.35 + 0.6 * (1.0 - height))
    });
    // (Every tree has turned half a day either side of the season's first
    // moment: `fade`.)
    let (before, after, days) = super::turning(clock);
    let days = (days.clamp(-0.6, 0.6) * 64.0).round() as i32;
    let snow = (clock.snow() * 32.0).round() as u8;
    Now { look: Look { sun: if shadow.is_some() { (clock.tick / step) as i64 } else { -1 }, turn: (before, after, days), snow }, shadow, days: days as f32 / 64.0, snow: snow as f32 / 32.0 }
}

struct Piece {
    target: RenderTarget,
    look: Look,
    /// Its trees when it was painted, summed (`sum`).
    trees: u64,
    /// The frame it was last wanted in.
    used: u64,
    /// Its trees being summed again, a few rows a frame: the next row and
    /// the sum so far.
    looked: (usize, u64),
    /// Found changed: to be painted again.
    stale: bool,
}

/// A piece being painted, over as many frames as it takes: the shadows of
/// all its trees first (`pass` 0), then the trees, a row of the tree map
/// after another.
struct Job {
    key: Key,
    target: RenderTarget,
    now: Now,
    pass: u8,
    row: usize,
    trees: u64,
    begun: bool,
}

/// A square's standing tree as the tree map packs it, 0 with none: what a
/// piece's trees are summed from.
fn packed(w: &World, cell: usize) -> u16 {
    if w.standing(cell).is_some() { w.trees[cell] } else { 0 }
}

fn sum(h: u64, v: u16) -> u64 {
    (h ^ v as u64).wrapping_mul(0x100_0000_01b3)
}

pub struct Woods {
    paint: Material,
    lay: Material,
    pieces: HashMap<Key, Piece>,
    jobs: Vec<Job>,
    frame: u64,
    /// The game the pieces are of: its seed, its map's size and its tick.
    game: (u64, usize, u64),
    /// Painted this frame and drawn into pieces: for `Painted::figures`.
    pub painted: (usize, usize),
}

impl Woods {
    pub fn new() -> Woods {
        let material = |fragment: &str, textures: &[&str], uniforms: Vec<UniformDesc>, color: BlendState, alpha: BlendState| {
            let pipeline_params = PipelineParams { color_blend: Some(color), alpha_blend: Some(alpha), ..Default::default() };
            let params = MaterialParams { pipeline_params, uniforms, textures: textures.iter().map(|t| t.to_string()).collect() };
            load_material(ShaderSource::Glsl { vertex: VERTEX, fragment }, params).expect("the kept woods' shader")
        };
        let over = |from: BlendFactor| BlendState::new(Equation::Add, from, BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        Woods {
            // Into a piece: each picture over what is there, the piece's
            // own alpha added up as it is covered (its colours then hold
            // their alpha: laid as such).
            paint: material(TREE, &["tone"], vec![UniformDesc::new("snow", UniformType::Float1)], over(BlendFactor::Value(BlendValue::SourceAlpha)), over(BlendFactor::One)),
            lay: material(super::OVER, &[], Vec::new(), over(BlendFactor::One), BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
            pieces: HashMap::new(),
            jobs: Vec::new(),
            frame: 0,
            game: (0, 0, 0),
            painted: (0, 0),
        }
    }

    /// The pieces a view shows (`ring` 0) or, a piece further out all
    /// round, those a step of the view will show: on the map only.
    fn keys(view: &View, size: usize, ring: i32) -> impl Iterator<Item = Key> {
        let key = Key { dots: view.dots, zoom: view.zoom, x: 0, y: 0 };
        let s = key.span();
        let last = (size as i32 - 1) / s;
        let along = |o: i32, n: usize| ((o.div_euclid(s) - ring).max(0), ((o + n as i32 * view.zoom - 1).div_euclid(s) + ring).min(last));
        let ((x0, x1), (y0, y1)) = (along(view.origin.0, view.size.0), along(view.origin.1, view.size.1));
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| Key { x, y, ..key }))
    }

    /// The kept pieces of another level that lie over a piece's ground, of
    /// the level nearest its own that has any: shown in its place until it
    /// is painted (a step of the zoom: the last step's pieces, shrunk or
    /// stretched for a few frames).
    fn stand_ins(&self, key: &Key) -> Vec<Key> {
        let (x, y, s) = key.rect();
        // (Other levels, no more than two steps away either way.)
        let mut levels: Vec<(u32, i32)> = self.pieces.keys().map(|k| (k.dots, k.zoom)).filter(|&l| l != (key.dots, key.zoom)).collect();
        levels.sort();
        levels.dedup();
        let dense = |(dots, zoom): (u32, i32)| (dots as f32 / zoom as f32).log2();
        let own = dense((key.dots, key.zoom));
        levels.retain(|&l| (dense(l) - own).abs() <= 2.01);
        levels.sort_by(|&a, &b| (dense(a) - own).abs().total_cmp(&(dense(b) - own).abs()));
        for (dots, zoom) in levels {
            let other = Key { dots, zoom, x: 0, y: 0 };
            let os = other.span();
            let found: Vec<Key> = (y.div_euclid(os)..=(y + s - 1).div_euclid(os))
                .flat_map(|oy| (x.div_euclid(os)..=(x + s - 1).div_euclid(os)).map(move |ox| Key { x: ox, y: oy, ..other }))
                .filter(|k| self.pieces.contains_key(k))
                .collect();
            if !found.is_empty() {
                return found;
            }
        }
        Vec::new()
    }

    /// Paints on at a job, a row of the tree map after another, until it
    /// is done (true) or `left` pictures have been drawn.
    fn paint(&self, job: &mut Job, w: &World, atlas: &Texture2D, tone: &Texture2D, left: &mut i64) -> bool {
        let (x, y, s) = job.key.rect();
        let ((cx0, cx1), (cy0, cy1)) = job.key.cells(w);
        let cols = w.size.div_ceil(TREE_CELL);
        set_camera(&Camera2D { render_target: Some(job.target.clone()), ..Camera2D::from_display_rect(Rect::new(x as f32, y as f32, s as f32, s as f32)) });
        if !job.begun {
            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
            (job.begun, job.pass, job.row) = (true, if job.now.shadow.is_some() { 0 } else { 1 }, cy0);
        }
        gl_use_material(&self.paint);
        self.paint.set_texture("tone", tone.clone());
        self.paint.set_uniform("snow", job.now.snow);
        let (before, after, _) = job.now.look.turn;
        let cell_px = CELL as f32;
        let drawn = std::cell::Cell::new(0i64);
        let picture = |x: f32, y: f32, r: f32, (col, row): (usize, usize), turn: f32, colour: Color| {
            // (The cell's margin drawn too: the picture is the crown's size.)
            let d = r * PAINTED_CROWN * CELL as f32 / (CELL - 2 * MARGIN) as f32;
            let source = Rect::new(col as f32 * cell_px, row as f32 * cell_px, cell_px, cell_px);
            draw_texture_ex(atlas, x - d / 2.0, y - d / 2.0, colour, DrawTextureParams { dest_size: Some(vec2(d, d)), source: Some(source), rotation: turn, ..Default::default() });
            drawn.set(drawn.get() + 1);
        };
        let mut done = false;
        while !done && *left > 0 {
            let before_row = drawn.get();
            for cx in cx0..=cx1 {
                let cell = job.row * cols + cx;
                let Some(t) = w.standing(cell) else {
                    if job.pass == 1 {
                        job.trees = sum(job.trees, 0);
                    }
                    continue;
                };
                let (base, top, turn) = pictured(&t, before, after, job.now.days);
                let k = top.map_or(0.0, |(_, k)| k);
                match (job.pass, job.now.shadow) {
                    // Its shadow: black, as deep as each look shows.
                    (0, Some((a, long))) => {
                        let (sx, sy) = (t.cx() + a.sin() * t.r() * long, t.cy() - a.cos() * t.r() * long);
                        picture(sx, sy, t.r(), base, turn, Color::new(0.0, 0.0, 0.0, 0.38 * (1.0 - k)));
                        if let Some((cell, k)) = top {
                            picture(sx, sy, t.r(), cell, turn, Color::new(0.0, 0.0, 0.0, 0.38 * k));
                        }
                    }
                    _ => {
                        job.trees = sum(job.trees, w.trees[cell]);
                        picture(t.cx(), t.cy(), t.r(), base, turn, WHITE);
                        if let Some((cell, k)) = top {
                            picture(t.cx(), t.cy(), t.r(), cell, turn, Color::new(1.0, 1.0, 1.0, k));
                        }
                    }
                }
            }
            *left -= drawn.get() - before_row;
            job.row += 1;
            if job.row > cy1 {
                (job.pass, job.row) = (job.pass + 1, cy0);
                done = job.pass > 1;
            }
        }
        done
    }

    /// Before the painting is drawn: the pieces `view` needs painted that
    /// are not, the stale ones painted again as far as a frame's share
    /// goes, and the longest unseen dropped.
    pub fn keep(&mut self, game: &Game, view: &View, atlas: &Texture2D, tone: &Texture2D) {
        let w = &game.world;
        // Another game, or this one loaded from another day: none of it kept.
        let (seed, size, tick) = self.game;
        if (seed, size) != (game.world.seed as u64, w.size) || game.clock.tick < tick || game.clock.tick > tick + 600 {
            self.pieces.clear();
            self.jobs.clear();
        }
        self.game = (game.world.seed as u64, w.size, game.clock.tick);
        self.frame += 1;
        self.painted = (0, 0);
        let now_look = now(game, view.dots, view.zoom).look;
        let shown: Vec<Key> = Self::keys(view, w.size, 0).collect();
        let near: Vec<Key> = Self::keys(view, w.size, 1).collect();

        // The trees of the pieces in view summed again, a share of them a
        // frame, from where the last frame left off.
        let mut looked = LOOKED as i64;
        let from = (self.frame as usize * 7) % shown.len().max(1);
        for key in shown.iter().cycle().skip(from).take(shown.len()) {
            let Some(p) = self.pieces.get_mut(key).filter(|p| !p.stale) else { continue };
            let ((cx0, cx1), (cy0, cy1)) = key.cells(w);
            let cols = w.size.div_ceil(TREE_CELL);
            let (mut row, mut h) = p.looked;
            row = row.max(cy0);
            while row <= cy1 && looked > 0 {
                for cx in cx0..=cx1 {
                    h = sum(h, packed(w, row * cols + cx));
                }
                looked -= (cx1 - cx0 + 1) as i64;
                row += 1;
            }
            if row > cy1 {
                p.stale = h != p.trees;
                p.looked = (cy0, 0);
            } else {
                p.looked = (row, h);
            }
            if looked <= 0 {
                break;
            }
        }

        // What is to be painted: jobs for no piece wanted any more are
        // dropped; a wanted piece missing, stale or of another look gets one.
        self.jobs.retain(|j| near.contains(&j.key));
        for key in &near {
            // (Round the view, any piece will do till it is in it.)
            let fresh = match self.pieces.get_mut(key) {
                Some(p) => {
                    p.used = self.frame;
                    (!p.stale && p.look == now_look) || !shown.contains(key)
                }
                None => false,
            };
            if !fresh && !self.jobs.iter().any(|j| j.key == *key) {
                let target = render_target(key.texels(), key.texels());
                target.texture.set_filter(FilterMode::Linear);
                self.jobs.push(Job { key: *key, target, now: now(game, key.dots, key.zoom), pass: 0, row: 0, trees: 0, begun: false });
            }
        }
        // In turn: those in view with nothing to show in their place (painted
        // whatever they take), those in view with a stand-in, those in view
        // only stale, then those round the view.
        let mut jobs = std::mem::take(&mut self.jobs);
        let rank = |key: &Key| match (shown.contains(key), self.pieces.contains_key(key)) {
            (true, false) if self.stand_ins(key).is_empty() => 0,
            (true, false) => 1,
            (true, true) => 2,
            (false, _) => 3,
        };
        let mut order: Vec<(u8, usize)> = jobs.iter().enumerate().map(|(i, j)| (rank(&j.key), i)).collect();
        order.sort();
        let mut left = PICTURES as i64;
        let mut done = vec![false; jobs.len()];
        for (rank, i) in order {
            if rank > 0 && left <= 0 {
                break;
            }
            let job = &mut jobs[i];
            let (before, mut all) = (left, i64::MAX);
            done[i] = self.paint(job, w, atlas, tone, if rank == 0 { &mut all } else { &mut left });
            left -= i64::MAX - all;
            self.painted.0 += (before - left) as usize;
            if done[i] {
                self.painted.1 += 1;
                let (_, (cy0, _)) = job.key.cells(w);
                self.pieces.insert(job.key, Piece { target: job.target.clone(), look: job.now.look, trees: job.trees, used: self.frame, looked: (cy0, 0), stale: false });
            }
        }
        let mut at = 0;
        jobs.retain(|_| {
            at += 1;
            !done[at - 1]
        });
        self.jobs = jobs;

        // No more kept than `KEPT`: the longest unseen go.
        if self.pieces.len() > KEPT {
            let mut old: Vec<(u64, Key)> = self.pieces.iter().filter(|(_, p)| p.used < self.frame).map(|(k, p)| (p.used, *k)).collect();
            old.sort_by_key(|&(used, _)| used);
            for (_, key) in old.into_iter().take(self.pieces.len() - KEPT) {
                self.pieces.remove(&key);
            }
        }
    }

    /// Into the painting, under its camera (a frame pixel `px` across):
    /// the pieces in view - or, for one not painted yet, what another
    /// level has of its ground.
    pub fn lay(&self, view: &View, size: usize, px: f32) {
        gl_use_material(&self.lay);
        let to_screen = |v: i32, o: i32| (v - o) as f32 / view.zoom as f32 * px;
        for key in Self::keys(view, size, 0) {
            let (x, y, s) = key.rect();
            let whole = (x, y, s, s);
            let (own, others);
            let from: &[Key] = if self.pieces.contains_key(&key) {
                own = [key];
                &own
            } else {
                others = self.stand_ins(&key);
                &others
            };
            for k in from {
                let p = &self.pieces[k];
                // (The part of it over this piece's ground: all of its own.)
                let (kx, ky, ks) = k.rect();
                let (x0, y0, x1, y1) = (whole.0.max(kx), whole.1.max(ky), (whole.0 + whole.2).min(kx + ks), (whole.1 + whole.3).min(ky + ks));
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let dense = k.dots as f32 / k.zoom as f32;
                let t = k.texels() as f32;
                // (A target's picture lies upside down in its texture.)
                let source = Rect::new((x0 - kx) as f32 * dense, t - (y1 - ky) as f32 * dense, (x1 - x0) as f32 * dense, (y1 - y0) as f32 * dense);
                let dest = vec2((x1 - x0) as f32 / view.zoom as f32 * px, (y1 - y0) as f32 / view.zoom as f32 * px);
                draw_texture_ex(&p.target.texture, to_screen(x0, view.origin.0), to_screen(y0, view.origin.1), WHITE, DrawTextureParams { dest_size: Some(dest), source: Some(source), flip_y: true, ..Default::default() });
            }
        }
    }
}
