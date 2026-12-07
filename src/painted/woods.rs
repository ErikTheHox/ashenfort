//! The trees kept on the graphics card (`dokumentation/painted-far-plan.md`,
//! phase B): the map in pieces, each a texture the card painted itself with
//! every tree that stands on it - its picture, turned - at the density of
//! one step of the zoom ladder. A frame lays the pieces in view, a quad
//! each; the processor draws a tree only when its piece is painted: when
//! it first comes into view, and again when its trees, the season or the
//! snow have changed - a few pieces a frame, the stale ones shown
//! meanwhile. So a tree is the same picture at every step out, and what a
//! frame costs does not grow with the trees in view (single pictures each
//! frame: 186,848 at 1x on a 4K screen, 411,601 a step out, 0.2 to 0.3
//! microseconds each).
//!
//! **The shadows** turn with the hour, so they are not painted into the
//! pieces (all in view would be painted again each time the sun moved: at
//! 1:2 it never rested). A near piece has a second texture, its trees'
//! shapes as dark as their shadows are, the trees sorted by size into its
//! four channels (`SIZES`); laid, each channel is read a tree's shadow's
//! length back toward the sun (`SHADOW`) - a tree's shadow lies its own
//! radius times the sun's lowness away. A shadow is then up to 0.6 world
//! pixels times that lowness off where a tree of exactly its size would
//! cast it.

use super::{pictured, CELL, MARGIN, TREE, VERTEX};
use ashenfort::config::{FOREST_ZOOM, PAINTED_CROWN, TREE_CELL, TREE_R_STEP, WOODS_BARE, WOODS_KEPT, WOODS_LOOKED, WOODS_PICTURES, WOODS_PIECE, ZOOMS};
use ashenfort::time::Clock;
use ashenfort::sim::Game;
use ashenfort::world::World;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;
use std::collections::HashMap;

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

impl View {
    fn level(&self) -> (u32, i32) {
        (self.dots, self.zoom)
    }

    /// The world it shows: from x, y, so wide and high.
    fn world(&self) -> (i32, i32, i32, i32) {
        (self.origin.0, self.origin.1, self.size.0 as i32 * self.zoom, self.size.1 as i32 * self.zoom)
    }

    /// The world whose pieces it shows: its own and as far round it as a
    /// tree's shadow falls.
    fn seen(&self) -> (i32, i32, i32, i32) {
        let (x, y, w, h) = self.world();
        (x - REACH, y - REACH, w + 2 * REACH, h + 2 * REACH)
    }

    /// The level a step of the zoom out and the world shown from there,
    /// as much more each way round the same middle as the level is coarser
    /// (`render::view_ladder`: the frame's pixels shrink first, then stand
    /// for more of the world) - none beyond the furthest step.
    fn out(&self) -> Option<((u32, i32), (i32, i32, i32, i32))> {
        let level = if self.dots >= 2 { (self.dots / 2, self.zoom) } else { (1, self.zoom * 2) };
        let (x, y, w, h) = self.world();
        // (Twice, but from three screen pixels to one: three times.)
        let (more, by) = ((self.dots as i32 * level.1), (level.0 as i32 * self.zoom));
        let (ow, oh) = (w * more / by, h * more / by);
        (level.1 <= ZOOMS[ZOOMS.len() - 1]).then_some((level, (x + w / 2 - ow / 2, y + h / 2 - oh / 2, ow, oh)))
    }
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
        (WOODS_PIECE / self.dots).max(1) as i32 * self.zoom
    }

    fn texels(&self) -> u32 {
        (WOODS_PIECE / self.dots).max(1) * self.dots
    }

    /// The world it covers: x, y, and its span.
    fn rect(&self) -> (i32, i32, i32) {
        let s = self.span();
        (self.x * s, self.y * s, s)
    }

    /// Near enough for shadows (`Painted::draw` drew none from
    /// `FOREST_ZOOM` out either): its pieces keep their trees' shapes too.
    fn shaded(&self) -> bool {
        self.zoom < FOREST_ZOOM
    }

    /// The tree map's squares whose tree may reach into it by its picture:
    /// columns and rows, first and last.
    fn cells(&self, w: &World) -> ((usize, usize), (usize, usize)) {
        let cols = w.size.div_ceil(TREE_CELL);
        let reach = (1.0 + 15.0 * TREE_R_STEP) * PAINTED_CROWN * CELL as f32 / (CELL - 2 * MARGIN) as f32 / 2.0 + 1.0;
        let cell = |v: f32| ((v / TREE_CELL as f32).floor().max(0.0) as usize).min(cols - 1);
        let (x, y, s) = self.rect();
        ((cell(x as f32 - reach), cell((x + s) as f32 + reach)), (cell(y as f32 - reach), cell((y + s) as f32 + reach)))
    }
}

/// A tree's shadow at its longest, in its own radii (the sun at the
/// skyline: `sun`), and so how far beyond a piece's edge the largest
/// tree's falls, in world pixels.
const LONGEST: f32 = 0.95;
const REACH: i32 = 7;
/// The shadows' sizes: a tree's shape goes into the channel of its size
/// (`Tree::step`, 16 of them: four to a channel), and a channel's shadows
/// are cast as from a tree of its middle size.
const SIZES: usize = 4;

fn size_of(step: u8) -> usize {
    (step as usize * SIZES / 16).min(SIZES - 1)
}

/// The radius a channel's shadows are cast by: the middle of its sizes'.
fn radius_of(size: usize) -> f32 {
    let per = 16 / SIZES;
    1.0 + ((size * per) as f32 + (per - 1) as f32 / 2.0) * TREE_R_STEP
}

/// The shadows by day: the way they point (the way the hour hand does, as
/// the frame's: `render::shadow_steps`) and how long they are in their
/// tree's radii - longer when the sun is low. None by night.
pub fn sun(clock: &Clock) -> Option<(f32, f32)> {
    let t = clock.day_frac();
    let (rise, set) = clock.sun();
    (t > rise && t < set).then(|| {
        let a = (t * 24.0) % 12.0 / 12.0 * std::f32::consts::TAU;
        let height = ((t - rise) / (set - rise) * std::f32::consts::PI).sin();
        (a, LONGEST - 0.6 + 0.6 * (1.0 - height))
    })
}

/// What a piece was painted for, besides its trees: the season's turn (the
/// looks before and after and the 64th of a day from its first moment) and
/// the snow, in 32 steps.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    turn: (usize, usize, i32),
    snow: u8,
}

impl Look {
    /// The look now for a level `zoom` world pixels to a frame pixel.
    fn now(clock: &Clock, zoom: i32) -> Look {
        // (Every tree has turned half a day either side of the season's
        // first moment, `fade`: 112 ticks a step while they turn, one day
        // in a season's eight - a step in two at two world pixels to a
        // frame pixel and in four from four out, where a tree is ever
        // fewer pixels and a screen ever more trees. And nothing turns
        // between two looks the same - the first spring.)
        let (before, after, days) = super::turning(clock);
        let coarse = zoom.clamp(1, 4);
        let step = if before == after { 0 } else { (days.clamp(-0.5, 0.5) * 64.0 / coarse as f32).round() as i32 * coarse };
        Look { turn: (before, after, step), snow: (clock.snow() * 32.0).round() as u8 }
    }

    fn days(&self) -> f32 {
        self.turn.2 as f32 / 64.0
    }

    fn snow(&self) -> f32 {
        self.snow as f32 / 32.0
    }
}

struct Piece {
    target: RenderTarget,
    /// Its trees' shapes for their shadows, a near piece's (`Key::shaded`).
    shade: Option<RenderTarget>,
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

/// A piece being painted, over as many frames as it takes: its trees'
/// shapes first (`pass` 0, a near piece's), then the trees, a row of the
/// tree map after another.
struct Job {
    key: Key,
    /// Made when the painting begins (a screen of pieces queued at once is
    /// hundreds of targets).
    target: Option<RenderTarget>,
    shade: Option<RenderTarget>,
    look: Look,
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

/// Each of `n` things in turn, on from `next`, until one is not done with
/// (`one` false: out of time) - the next call goes on with that one - or
/// all have had their turn.
fn in_turn(n: usize, next: &mut usize, mut one: impl FnMut(usize) -> bool) {
    for i in (0..n).cycle().skip(*next % n.max(1)).take(n) {
        if !one(i) {
            *next = i;
            return;
        }
        *next = i + 1;
    }
}

fn sum(h: u64, v: u16) -> u64 {
    (h ^ v as u64).wrapping_mul(0x100_0000_01b3)
}

/// A tree's shape into a piece's shadows: its picture's alpha, as dark as
/// its shadow is, in the channel of its size (the colour it is drawn in).
const SHAPE: &str = "#version 100
precision mediump float;
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv).a;
}";

/// A piece's shadows laid: `Texture` its trees' shapes by size, `uv` over
/// the piece and a shadow's reach round it (0 to 1 on the piece, the world
/// the right way up - the texture holds it upside down), `fall` the way
/// the shadows fall times their length, in pieces to a world pixel of
/// radius, `radii` the four sizes' radii. Each channel is read its
/// shadow's length back toward the sun; one over the other they darken as
/// black pictures drawn one over the other did.
const SHADOW: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform vec2 fall;
uniform vec4 radii;
float dark(vec2 q, vec4 size) {
    vec2 on = step(vec2(0.0), q) * step(q, vec2(1.0));
    return dot(texture2D(Texture, vec2(q.x, 1.0 - q.y)), size) * on.x * on.y;
}
void main() {
    float light = (1.0 - dark(uv - fall * radii.x, vec4(1.0, 0.0, 0.0, 0.0)))
        * (1.0 - dark(uv - fall * radii.y, vec4(0.0, 1.0, 0.0, 0.0)))
        * (1.0 - dark(uv - fall * radii.z, vec4(0.0, 0.0, 1.0, 0.0)))
        * (1.0 - dark(uv - fall * radii.w, vec4(0.0, 0.0, 0.0, 1.0)));
    gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0 - light);
}";

pub struct Woods {
    paint: Material,
    shape: Material,
    lay: Material,
    shadow: Material,
    pieces: HashMap<Key, Piece>,
    jobs: Vec<Job>,
    frame: u64,
    /// The piece in view whose trees are looked over next (`in_turn`).
    next: usize,
    /// The game the pieces are of: its seed, its map's size and its tick.
    game: (u64, usize, u64),
    /// This frame: pictures drawn into pieces, pieces done, and pieces
    /// begun because missing, of another look, or with other trees.
    pub painted: [usize; 5],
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
            // Into a piece's shadows: each channel darkened by what is
            // drawn in it, as black over black.
            shape: material(SHAPE, &[], Vec::new(), BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceColor)), over(BlendFactor::One)),
            lay: material(super::OVER, &[], Vec::new(), over(BlendFactor::One), BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
            shadow: material(SHADOW, &[], vec![UniformDesc::new("fall", UniformType::Float2), UniformDesc::new("radii", UniformType::Float4)], over(BlendFactor::One), BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
            pieces: HashMap::new(),
            jobs: Vec::new(),
            frame: 0,
            next: 0,
            game: (0, 0, 0),
            painted: [0; 5],
        }
    }

    /// The pieces of a level over a stretch of the world (from `x`, `y`,
    /// `w` by `h`) - and, with `ring`, so many pieces further out all
    /// round: on the map only.
    fn keys(level: (u32, i32), (x, y, w, h): (i32, i32, i32, i32), size: usize, ring: i32) -> impl Iterator<Item = Key> {
        let key = Key { dots: level.0, zoom: level.1, x: 0, y: 0 };
        let s = key.span();
        let last = (size as i32 - 1) / s;
        let along = |o: i32, n: i32| ((o.div_euclid(s) - ring).max(0), ((o + n - 1).div_euclid(s) + ring).min(last));
        let ((x0, x1), (y0, y1)) = (along(x, w), along(y, h));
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
        let onto = |target: &RenderTarget| set_camera(&Camera2D { render_target: Some(target.clone()), ..Camera2D::from_display_rect(Rect::new(x as f32, y as f32, s as f32, s as f32)) });
        if !job.begun {
            let target = || {
                let target = render_target(job.key.texels(), job.key.texels());
                target.texture.set_filter(FilterMode::Linear);
                onto(&target);
                clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
                target
            };
            (job.shade, job.target) = (job.key.shaded().then(target), Some(target()));
            (job.begun, job.pass, job.row) = (true, if job.shade.is_some() { 0 } else { 1 }, cy0);
        }
        let Some(into) = job.target.clone() else { return false };
        let (before, after, _) = job.look.turn;
        let cell_px = CELL as f32;
        let drawn = std::cell::Cell::new(0i64);
        let picture = |t: &ashenfort::world::Tree, (col, row): (usize, usize), turn: f32, colour: Color| {
            // (The cell's margin drawn too: the picture is the crown's size.)
            let d = t.r() * PAINTED_CROWN * CELL as f32 / (CELL - 2 * MARGIN) as f32;
            let source = Rect::new(col as f32 * cell_px, row as f32 * cell_px, cell_px, cell_px);
            draw_texture_ex(atlas, t.cx() - d / 2.0, t.cy() - d / 2.0, colour, DrawTextureParams { dest_size: Some(vec2(d, d)), source: Some(source), rotation: turn, ..Default::default() });
            drawn.set(drawn.get() + 1);
        };
        while job.pass <= 1 && *left > 0 {
            match (job.pass, &job.shade) {
                (0, Some(shade)) => {
                    onto(shade);
                    gl_use_material(&self.shape);
                }
                _ => {
                    onto(&into);
                    gl_use_material(&self.paint);
                    self.paint.set_texture("tone", tone.clone());
                    self.paint.set_uniform("snow", job.look.snow());
                }
            }
            let pass = job.pass;
            while job.pass == pass && *left > 0 {
                let before_row = drawn.get();
                for cx in cx0..=cx1 {
                    let cell = job.row * cols + cx;
                    let Some(t) = w.standing(cell) else {
                        if pass == 1 {
                            job.trees = sum(job.trees, 0);
                        }
                        continue;
                    };
                    let (base, top, turn) = pictured(&t, before, after, job.look.days());
                    let k = top.map_or(0.0, |(_, k)| k);
                    if pass == 0 {
                        // Its shape, as dark as its shadow (while it fades,
                        // each look's as much as it shows), in its size's
                        // channel.
                        let dark = |k: f32| {
                            let mut c = [0.0; SIZES];
                            c[size_of(t.step)] = 0.38 * k;
                            Color::new(c[0], c[1], c[2], c[3])
                        };
                        picture(&t, base, turn, dark(1.0 - k));
                        if let Some((cell, k)) = top {
                            picture(&t, cell, turn, dark(k));
                        }
                    } else {
                        job.trees = sum(job.trees, w.trees[cell]);
                        picture(&t, base, turn, WHITE);
                        if let Some((cell, k)) = top {
                            picture(&t, cell, turn, Color::new(1.0, 1.0, 1.0, k));
                        }
                    }
                }
                *left -= drawn.get() - before_row;
                job.row += 1;
                if job.row > cy1 {
                    (job.pass, job.row) = (job.pass + 1, cy0);
                }
            }
        }
        job.pass > 1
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
        self.painted = [0; 5];
        let look = Look::now(&game.clock, view.zoom);
        let shown: Vec<Key> = Self::keys(view.level(), view.seen(), w.size, 0).collect();
        // Wanted besides: the pieces a step of the view to any side will
        // show, and those of the level a step of the zoom out - painted
        // when there is nothing else to paint, so that neither step waits.
        let mut near: Vec<Key> = Self::keys(view.level(), view.seen(), w.size, 1).collect();
        near.extend(view.out().into_iter().flat_map(|(level, world)| Self::keys(level, world, w.size, 0)));

        // The trees of the pieces in view summed again, a share of them a
        // frame, on from the piece the last frame stopped in.
        let mut looked = WOODS_LOOKED as i64;
        let cols = w.size.div_ceil(TREE_CELL);
        let pieces = &mut self.pieces;
        in_turn(shown.len(), &mut self.next, |i| {
            let Some(p) = pieces.get_mut(&shown[i]).filter(|p| !p.stale) else { return true };
            let ((cx0, cx1), (cy0, cy1)) = shown[i].cells(w);
            let (mut row, mut h) = p.looked;
            row = row.max(cy0);
            while row <= cy1 && looked > 0 {
                for cx in cx0..=cx1 {
                    h = sum(h, packed(w, row * cols + cx));
                }
                looked -= (cx1 - cx0 + 1) as i64;
                row += 1;
            }
            let all = row > cy1;
            if all {
                p.stale = h != p.trees;
            }
            p.looked = if all { (cy0, 0) } else { (row, h) };
            all
        });

        // What is to be painted: jobs for no piece wanted any more are
        // dropped; a wanted piece missing, stale or of another look gets one.
        self.jobs.retain(|j| near.contains(&j.key));
        for key in &near {
            // (Round the view, any piece will do till it is in it.)
            let why = match self.pieces.get_mut(key) {
                Some(p) => {
                    p.used = self.frame;
                    match (shown.contains(key), p.look != look, p.stale) {
                        (false, ..) | (true, false, false) => None,
                        (true, true, _) => Some(3),
                        (true, false, true) => Some(4),
                    }
                }
                None => Some(2),
            };
            if let Some(why) = why.filter(|_| !self.jobs.iter().any(|j| j.key == *key)) {
                self.jobs.push(Job { key: *key, target: None, shade: None, look: Look::now(&game.clock, key.zoom), pass: 0, row: 0, trees: 0, begun: false });
                self.painted[why] += 1;
            }
        }
        // In turn: those in view with nothing to show in their place (painted
        // whatever they take), those in view with a stand-in, those round
        // the view not painted yet, those in view only stale, then the next
        // level out. (Round the view before the stale since 2026-12-07:
        // while the season turns there is always a stale piece in view, the
        // pieces ahead were never reached, and gliding, each row of them
        // came into view bare - painted at once, 11 to 39 ms of a frame.)
        let mut jobs = std::mem::take(&mut self.jobs);
        let rank = |key: &Key| match (shown.contains(key), self.pieces.contains_key(key)) {
            (true, false) if self.stand_ins(key).is_empty() => 0,
            (true, false) => 1,
            (false, false) if (key.dots, key.zoom) == view.level() => 2,
            (true, true) => 3,
            (false, _) => 4,
        };
        // (Of one rank, from the view's middle out.)
        let (vx, vy, vw, vh) = view.world();
        let off = |key: &Key| {
            let (x, y, s) = key.rect();
            (x + s / 2 - vx - vw / 2).abs().max((y + s / 2 - vy - vh / 2).abs())
        };
        let mut order: Vec<(u8, i32, usize)> = jobs.iter().enumerate().map(|(i, j)| (rank(&j.key), off(&j.key), i)).collect();
        order.sort();
        // A frame's share - or, while a piece in view has nothing to show,
        // the larger share of a frame that cannot do without it.
        let bare = order.first().is_some_and(|&(rank, ..)| rank == 0);
        let mut left = if bare { WOODS_BARE } else { WOODS_PICTURES } as i64;
        let mut done = vec![false; jobs.len()];
        for (rank, _, i) in order {
            // (What is not in view yet - round it, the next level out - only
            // with a quarter of the share: no frame is the slower for it.)
            let ahead = matches!(rank, 2 | 4) && left <= (WOODS_PICTURES - WOODS_PICTURES / 4) as i64;
            if left <= 0 || (bare && rank > 0) {
                break;
            }
            // (Their quarter spent, the stale ones in view still have theirs.)
            if ahead {
                continue;
            }
            let job = &mut jobs[i];
            let before = left;
            done[i] = self.paint(job, w, atlas, tone, &mut left);
            self.painted[0] += (before - left) as usize;
            if let Some(target) = job.target.clone().filter(|_| done[i]) {
                self.painted[1] += 1;
                let (_, (cy0, _)) = job.key.cells(w);
                self.pieces.insert(job.key, Piece { target, shade: job.shade.clone(), look: job.look, trees: job.trees, used: self.frame, looked: (cy0, 0), stale: false });
            }
        }
        let mut at = 0;
        jobs.retain(|_| {
            at += 1;
            !done[at - 1]
        });
        self.jobs = jobs;
        if self.painted[0] > 0 {
            gl_use_default_material();
        }

        // No more kept than `WOODS_KEPT`: the longest unseen go.
        if self.pieces.len() > WOODS_KEPT {
            let mut old: Vec<(u64, Key)> = self.pieces.iter().filter(|(_, p)| p.used < self.frame).map(|(k, p)| (p.used, *k)).collect();
            old.sort_by_key(|&(used, _)| used);
            for (_, key) in old.into_iter().take(self.pieces.len() - WOODS_KEPT) {
                self.pieces.remove(&key);
            }
        }
    }

    /// Into the painting, under its camera (a frame pixel `px` across):
    /// the pieces in view - or, for one not painted yet, what another
    /// level has of its ground - and under them all, by day, the shadows of
    /// those painted (`sun`).
    pub fn lay(&self, view: &View, size: usize, px: f32, sun: Option<(f32, f32)>) {
        let to_screen = |v: i32, o: i32| (v - o) as f32 / view.zoom as f32 * px;
        let long = |v: i32| v as f32 / view.zoom as f32 * px;
        // The shadows first, each piece's a shadow's reach beyond its edge:
        // over the ground and the next piece's too, under every crown.
        if let Some((a, length)) = sun.filter(|_| view.zoom < FOREST_ZOOM) {
            gl_use_material(&self.shadow);
            self.shadow.set_uniform("radii", std::array::from_fn::<f32, SIZES, _>(radius_of));
            for key in Self::keys(view.level(), view.seen(), size, 0) {
                let Some(shade) = self.pieces.get(&key).and_then(|p| p.shade.as_ref()) else { continue };
                let (x, y, s) = key.rect();
                self.shadow.set_uniform("fall", [a.sin() * length / s as f32, -a.cos() * length / s as f32]);
                // (The texture's own pixels and `REACH` world pixels' worth
                // of nothing round them: the shader reads no further.)
                let (t, round) = (key.texels() as f32, REACH as f32 * key.dots as f32 / key.zoom as f32);
                let source = Rect::new(-round, -round, t + 2.0 * round, t + 2.0 * round);
                let dest = vec2(long(s + 2 * REACH), long(s + 2 * REACH));
                draw_texture_ex(&shade.texture, to_screen(x - REACH, view.origin.0), to_screen(y - REACH, view.origin.1), WHITE, DrawTextureParams { dest_size: Some(dest), source: Some(source), ..Default::default() });
            }
        }
        gl_use_material(&self.lay);
        for key in Self::keys(view.level(), view.seen(), size, 0) {
            let (x, y, s) = key.rect();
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
                let (x0, y0, x1, y1) = (x.max(kx), y.max(ky), (x + s).min(kx + ks), (y + s).min(ky + ks));
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let dense = k.dots as f32 / k.zoom as f32;
                let t = k.texels() as f32;
                // (A target's picture lies upside down in its texture.)
                let source = Rect::new((x0 - kx) as f32 * dense, t - (y1 - ky) as f32 * dense, (x1 - x0) as f32 * dense, (y1 - y0) as f32 * dense);
                draw_texture_ex(&p.target.texture, to_screen(x0, view.origin.0), to_screen(y0, view.origin.1), WHITE, DrawTextureParams { dest_size: Some(vec2(long(x1 - x0), long(y1 - y0))), source: Some(source), flip_y: true, ..Default::default() });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At every step of the zoom ladder a piece is a whole number of world
    /// pixels and of texels, and a view's pieces lie edge to edge over all
    /// of it that is on the map, none beyond it.
    #[test]
    fn a_views_pieces_cover_it_edge_to_edge_on_the_map() {
        let size = 4096;
        for (dots, zoom) in [(4, 1), (3, 1), (2, 1), (1, 1), (1, 2), (1, 4), (1, 8), (1, 32)] {
            let view = View { origin: (-96 * zoom, 2048 - 64 * zoom), zoom, size: (1920 / dots as usize, 1080 / dots as usize), dots };
            let key = Key { dots, zoom, x: 0, y: 0 };
            assert_eq!(key.span() * dots as i32, key.texels() as i32 * zoom, "{dots}:{zoom}: texels to world pixels");
            assert!(key.texels() <= WOODS_PIECE && key.span() % zoom == 0);
            let keys: Vec<Key> = Woods::keys(view.level(), view.world(), size, 0).collect();
            let (x, y, w, h) = view.world();
            let on = |v: i32, n: i32| (v.max(0), (v + n).min(size as i32));
            let ((x0, x1), (y0, y1)) = (on(x, w), on(y, h));
            // (Every world pixel in view and on the map in one piece, no piece clear of both.)
            let covered: i64 = keys.iter().map(|k| {
                let (kx, ky, s) = k.rect();
                assert!(kx < x1 && kx + s > x0 && ky < y1 && ky + s > y0 && kx >= 0 && ky >= 0 && kx < size as i32 && ky < size as i32, "{k:?} off the view or the map");
                ((kx + s).min(x1) - kx.max(x0)) as i64 * ((ky + s).min(y1) - ky.max(y0)) as i64
            }).sum();
            assert_eq!(covered, (x1 - x0) as i64 * (y1 - y0) as i64, "{dots}:{zoom}");
            // (A step of the zoom out: as much more of the world round the
            // same middle as the level is coarser.)
            if let Some((level, (ox, oy, ow, oh))) = view.out() {
                let by = dots as i32 * level.1 / (level.0 as i32 * zoom);
                assert!(by == 2 || (dots, by) == (3, 3), "{dots}:{zoom} to {level:?}");
                assert_eq!((ow, oh), (w * by, h * by));
                assert!((ox * 2 + ow - (x * 2 + w)).abs() <= 1 && (oy * 2 + oh - (y * 2 + h)).abs() <= 1);
            } else {
                assert_eq!(zoom, 32);
            }
        }
    }

    /// A piece's look is the season's and the snow's, not the hour's: the
    /// sun turns the shadows without a piece painted again.
    #[test]
    fn the_hour_turns_the_shadows_not_a_pieces_look() {
        use ashenfort::config::DAY_TICKS;
        let mut clock = Game::with_world(World::blank(256), 1).clock;
        let day = DAY_TICKS as u64;
        // (A day in the middle of a season: no tree turning.)
        let start = (0..400).map(|d| d * day).find(|&t| {
            clock.tick = t;
            super::super::turning(&clock).2.abs() > 2.0 && clock.snow() == 0.0
        }).expect("a day of no turning");
        let mut at = |part: u64| {
            clock.tick = start + day * part / 24;
            (Look::now(&clock, 1), sun(&clock))
        };
        let (night, noon, evening) = (at(0), at(12), at(17));
        assert_eq!(night.0, noon.0);
        assert_eq!(noon.0, evening.0);
        assert!(night.1.is_none(), "no shadows at midnight");
        let ((a, short), (_, long)) = (noon.1.expect("shadows at noon"), evening.1.expect("and in the evening"));
        assert!(short < 0.4 && a.sin().abs() < 0.1 && a.cos() > 0.9, "short and straight up the map at noon: {a} {short}");
        assert!(long > short && long <= LONGEST);
    }

    /// While the trees turn a near piece's look changes 64 times a day,
    /// one a step out 32 times, from afar 16 times; the first spring, with
    /// no winter before it, not at all.
    #[test]
    fn a_pieces_look_steps_with_the_seasons_turn() {
        use ashenfort::config::{DAY_TICKS, SEASON_DAYS};
        let mut clock = Game::with_world(World::blank(256), 1).clock;
        let day = DAY_TICKS as u64;
        let mut looks = |from: u64, zoom: i32| {
            let mut seen = Vec::new();
            for tick in (from..from + day).step_by(10) {
                clock.tick = tick;
                let look = Look::now(&clock, zoom);
                if seen.last() != Some(&look) {
                    seen.push(look);
                }
            }
            seen.len()
        };
        // (Half a day either side of autumn's first moment, the third season's.)
        let autumn = 2 * SEASON_DAYS as u64 * day - day / 2;
        assert_eq!(looks(autumn, 1), 65);
        assert_eq!(looks(autumn, 2), 33);
        assert_eq!(looks(autumn, 8), 17);
        assert_eq!(looks(autumn + 2 * day, 1), 1, "none once turned");
        assert_eq!(looks(0, 1), 1, "none in the first spring's first half day");
    }

    /// The pieces' trees are looked over in turn whatever their number: 14
    /// pieces of 44 rows at 120 rows a frame all done in six frames (from
    /// every seventh piece each frame, 2026-12-06, the four after the
    /// first three of each seven never were: felled woods left standing).
    #[test]
    fn every_piece_is_looked_over_in_turn() {
        let (mut left, mut done, mut next) = ([44i64; 14], [0; 14], 0);
        for _ in 0..6 {
            let mut time = 120;
            in_turn(14, &mut next, |i| {
                let take = left[i].min(time);
                (left[i], time) = (left[i] - take, time - take);
                if left[i] > 0 {
                    return false;
                }
                (left[i], done[i]) = (44, done[i] + 1);
                true
            });
        }
        assert!(done.iter().all(|&d| d >= 1), "{done:?}");
        in_turn(0, &mut next, |_| panic!("nothing to look over"));
    }

    /// Every size of tree casts its shadow by a radius within 0.6 world
    /// pixels of its own, and none falls further than a piece's shadows
    /// are laid beyond its edge.
    #[test]
    fn a_trees_shadow_is_cast_by_nearly_its_own_radius() {
        for step in 0..16u8 {
            let r = 1.0 + step as f32 * TREE_R_STEP;
            let by = radius_of(size_of(step));
            assert!((r - by).abs() <= 0.6 + 1e-4, "size {step}: {r} cast by {by}");
            assert!(by * LONGEST <= REACH as f32);
        }
        assert_eq!((0..16u8).map(size_of).max(), Some(SIZES - 1));
    }
}
