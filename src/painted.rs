//! The painted world (a test, F3; `dokumentation/painted-plan.md`): the
//! ground and the trees as real textures, drawn by the graphics card under
//! the world's frame, which leaves holes for them (`Frame::hollow`).
//!
//! In this order, before the frame: the ground - grass, and bare earth as
//! worn as `Renderer::dirt` says; the trees' shadows and the trees (from
//! `FOREST_ZOOM` out, the woods as a texture where `Renderer::woods` says);
//! then all of it - drawn to a texture of its own (`Painted::painting`) -
//! multiplied by the light the frame's holes carry (the shadows of what
//! stands on the ground, the slopes, night and firelight, the clouds'
//! shadows) and fogged as the frame is (`render::fog`). The frame is drawn
//! over it as it always is.

use ashenfort::config::{FIELD_TILE, FIELD_ZOOM, FOREST_TILE, FOREST_ZOOM, IN_BROWSER, LOGS_DAYS, ORE_FADE, ORE_TILE, PAINTED_CROWN, PAINTED_TILE, SEASON_DAYS, TREE_CELL, TREE_R_STEP};
use ashenfort::render::palette::Pal;
use ashenfort::render::pictures::PICTURES;
use ashenfort::render::{on_map, palette, rows_at_once, Camera, Frame, Renderer, Strip};
use ashenfort::sim::building::{Kind, Pose, BRIDGE_HALF_WIDE};
use ashenfort::sim::wall;
use ashenfort::rng::{hash2, smoothstep, vnoise};
use ashenfort::time::{garden_plant, Clock};
use ashenfort::sim::Game;
use ashenfort::sim::land::owns;
use ashenfort::world::{crop_of, is_crop, Tree, CATTLE, CROPS, C_GARDEN, C_STUBBLE, M_GARDEN, POTATO};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, MipmapFilterMode, TextureWrap};
use macroquad::prelude::*;
use rayon::prelude::*;

mod ground;
mod lit;
mod woods;

/// `--trees-each-frame`: each tree drawn each frame and the woods a
/// texture from afar, as before the trees were kept on the graphics card
/// in pieces (`woods`, 2026-12-06) - to compare the two.
pub static EACH_FRAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `--ground-each-frame`: the standing world worked out every frame, as
/// before 2026-12-07, not kept in tiles (`render::kept`): to compare.
pub static GROUND_EACH_FRAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The engine's quads, as its own shader takes them: the place on the
/// texture and the colour they are drawn in.
pub(crate) const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}";

/// The ground: `Texture` is the light (`Painted::light`), its alpha how bare
/// the ground is; the grass and the earth repeat every `tile` world pixels,
/// the earth set off from the grass so their seams do not meet; `tone` is
/// a soft noise that makes the grass come in lighter and darker patches and
/// gives a road its ragged edge; `grass_season` and `earth_season` turn
/// them as the frame's ground turns (`palette::turned`), and `*_keep` keeps
/// that much of each pixel's colour off the picture's own (`*_mean`, turned):
/// the frame's grass is near grey in winter (`palette::keeps`).
const GROUND: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D grass;
uniform sampler2D earth;
uniform sampler2D tone;
uniform vec2 origin;
uniform vec2 span;
uniform float tile;
uniform vec4 kept;
uniform vec3 grass_season;
uniform vec3 earth_season;
uniform vec3 grass_mean;
uniform vec3 earth_mean;
uniform float grass_keep;
uniform float earth_keep;
vec3 calm(vec3 c, vec3 m, float keep) {
    vec3 luma = vec3(0.3, 0.59, 0.11);
    return c - (1.0 - keep) * ((c - dot(c, luma)) - (m - dot(m, luma)));
}
void main() {
    vec2 w = origin + uv * span;
    vec3 g = calm(min(texture2D(grass, w / tile).rgb * grass_season, 1.0), grass_mean, grass_keep);
    vec3 d = calm(min(texture2D(earth, (w + vec2(37.0, 71.0)) / tile).rgb * earth_season, 1.0), earth_mean, earth_keep);
    float broad = texture2D(tone, w / (tile * 5.0)).r;
    float fine = texture2D(tone, w / (tile * 1.25) + vec2(0.31, 0.57)).r;
    float bare = texture2D(Texture, kept.xy + uv * kept.zw).a;
    float t = clamp((bare - 0.5 + (fine - 0.5) * 0.5) * 3.0 + 0.5, 0.0, 1.0);
    gl_FragColor = vec4(mix(g * (0.86 + 0.22 * broad + 0.08 * fine), d, t), 1.0);
}";

/// The woods from afar (`FOREST_ZOOM`), laid over the ground: `Texture`
/// holds how much of each frame pixel is a crown of each kind - oak (with
/// its maples), birch, spruce, `Renderer::woods` softened - and in its alpha
/// how lit those crowns are (`world::crown_shade`); each kind's wood
/// (`forest_*.png`) repeats every `tile` world pixels, set off one from
/// another.
const FOREST: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D oak;
uniform sampler2D birch;
uniform sampler2D spruce;
uniform sampler2D oak_next;
uniform sampler2D birch_next;
uniform sampler2D tone;
uniform vec2 origin;
uniform vec2 span;
uniform float tile;
uniform float turn;
uniform float snow;
void main() {
    vec2 w = origin + uv * span;
    vec4 k = texture2D(Texture, uv);
    float cover = k.r + k.g + k.b;
    vec2 wo = w / tile;
    vec2 wb = (w + vec2(91.0, 13.0)) / tile;
    vec3 f = mix(texture2D(oak, wo).rgb, texture2D(oak_next, wo).rgb, turn) * k.r + mix(texture2D(birch, wb).rgb, texture2D(birch_next, wb).rgb, turn) * k.g
        + texture2D(spruce, (w + vec2(17.0, 53.0)) / tile).rgb * k.b;
    float broad = texture2D(tone, w / (tile * 2.5)).r;
    // (Snow on the crowns, the lit the most, as `TREE`.)
    float fine = texture2D(tone, w / (tile * 0.06)).r;
    vec3 c = f / max(cover, 0.004);
    c = mix(c, vec3(0.86, 0.88, 0.91), snow * clamp(0.1 + 0.45 * k.a + (fine - 0.5) * 0.3, 0.0, 1.0));
    gl_FragColor = vec4(c * (0.6 + 0.35 * k.a) * (0.9 + 0.2 * broad), min(cover, 1.0));
}";

/// The land besides the grass and the earth, laid over them: `Texture`
/// holds how much of each frame pixel is each of four textures (`shares`:
/// rock, sand, gravel and paving; or a crop young, growing and ripe and
/// stubble or a garden), the edge made ragged as the earth's is. `keep`
/// says which of the four this pass lays (hemp's pass leaves the snow,
/// which shares its texture, to a pass of its own); `tint_a` to `tint_d`
/// turn each to the season and the wet (`palette::turned`, `soak`). `blur`
/// takes the pictures that many steps coarser than the view asks (a
/// field's from afar: its colour, none of its picture's rows).
const LAND: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D a;
uniform sampler2D b;
uniform sampler2D c;
uniform sampler2D d;
uniform sampler2D tone;
uniform vec2 origin;
uniform vec2 span;
uniform float tile;
uniform vec4 kept;
uniform float blur;
uniform vec4 keep;
uniform vec3 tint_a;
uniform vec3 tint_b;
uniform vec3 tint_c;
uniform vec3 tint_d;
void main() {
    vec2 w = origin + uv * span;
    vec4 k = texture2D(Texture, kept.xy + uv * kept.zw) * keep;
    float cover = k.r + k.g + k.b + k.a;
    vec3 f = texture2D(a, w / tile, blur).rgb * tint_a * k.r + texture2D(b, (w + vec2(53.0, 29.0)) / tile, blur).rgb * tint_b * k.g
        + texture2D(c, (w + vec2(19.0, 83.0)) / tile, blur).rgb * tint_c * k.b + texture2D(d, (w + vec2(71.0, 7.0)) / tile, blur).rgb * tint_d * k.a;
    float fine = texture2D(tone, w / (tile * 1.25) + vec2(0.31, 0.57)).r;
    gl_FragColor = vec4(f / max(cover, 0.004), clamp((cover - 0.5 + (fine - 0.5) * 0.5) * 3.0 + 0.5, 0.0, 1.0));
}";

/// The coal seams and the iron veins, laid over the rock (which lies under
/// them as well): `Texture` holds how much of the frame round each pixel is
/// coal (red) and iron (green), spread over `ORE_FADE` (`spread`), and how
/// much of the pixels next to it is rock (blue, the rock's own share). Each
/// of `coal` and `iron` is the rock's picture with its veins drawn through
/// (`veined`), its alpha how far a vein's texel holds on as the seam thins
/// out: deep in a seam every vein shows, toward its edge only the broadest
/// cores, past it - into the rock round it, never past the rock - none. A
/// texel of bare rock is the rock beneath, whatever it shows.
const ORE: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D coal;
uniform sampler2D iron;
uniform sampler2D tone;
uniform vec2 origin;
uniform vec2 span;
uniform float tile;
uniform vec4 kept;
uniform vec3 tint;
void main() {
    vec2 w = origin + uv * span;
    vec4 k = texture2D(Texture, kept.xy + uv * kept.zw);
    // (No ragged edge where no seam is near: on plain rock, no veins.)
    float rag = (texture2D(tone, w / 160.0 + vec2(0.31, 0.57)).r - 0.5) * 0.3 * min((k.r + k.g) * 8.0, 1.0);
    vec4 c = texture2D(coal, w / tile);
    vec4 i = texture2D(iron, w / tile);
    float ac = clamp((c.a - 1.0 + min(k.r + rag, k.b)) * 10.0, 0.0, 1.0);
    float ai = clamp((i.a - 1.0 + min(k.g + rag, k.b)) * 10.0, 0.0, 1.0);
    float a = ac + ai * (1.0 - ac);
    gl_FragColor = vec4(mix(c.rgb, i.rgb, ai * (1.0 - ac) / max(a, 0.004)) * tint, a);
}";

/// The water, laid over the ground: `Texture` holds how much of each frame
/// pixel is shallow and deep water and the sea's (`Renderer::land`,
/// softened); each is its texture twice, at two scales, drifting apart
/// (`drift`, by the world's own time), so the ripples move. The shallow and
/// the deep turn to `ice` as far as `frozen` (`palette::ice`); the sea, and
/// a moat, never freeze.
const WATER: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D water;
uniform sampler2D deep;
uniform sampler2D ice;
uniform sampler2D tone;
uniform vec2 origin;
uniform vec2 span;
uniform float tile;
uniform vec4 kept;
uniform vec2 drift;
uniform float frozen;
void main() {
    vec2 w = origin + uv * span;
    vec4 k = texture2D(Texture, kept.xy + uv * kept.zw);
    float cover = k.r + k.g + k.a;
    vec2 a = (w + drift) / tile;
    vec2 b = (w - drift.yx + vec2(41.0, 17.0)) / (tile * 1.25);
    vec3 d = (texture2D(deep, a).rgb + texture2D(deep, b).rgb) * 0.5;
    vec3 s = (texture2D(water, a).rgb + texture2D(water, b).rgb) * 0.5;
    vec3 i = texture2D(ice, w / tile).rgb;
    vec3 f = mix(s, i, frozen) * k.r + mix(d, i, frozen) * k.g + d * k.a;
    float fine = texture2D(tone, w / (tile * 1.25) + vec2(0.31, 0.57)).r;
    gl_FragColor = vec4(f / max(cover, 0.004), clamp((cover - 0.5 + (fine - 0.5) * 0.3) * 4.0 + 0.5, 0.0, 1.0));
}";

/// A strip laid along a wall, stakes or a bridge (`Renderer::strips`):
/// `uv` how far along it (in its picture's repeats) and across, `at` where
/// on the screen, for its mask: `Texture` of `WATER`, its blue the share
/// of each frame pixel where a strip stands finished (`render::strip_cover`).
const STRIP_VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec2 at;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec2 screen;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    at = position.xy / screen;
}";

const STRIP: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying vec2 at;
varying vec4 color;
uniform sampler2D Texture;
uniform sampler2D mask;
uniform vec4 kept;
void main() {
    vec4 c = texture2D(Texture, vec2(uv.x, clamp(uv.y, 0.004, 0.996))) * color;
    float k = texture2D(mask, kept.xy + at * kept.zw).b;
    gl_FragColor = vec4(c.rgb, c.a * clamp((k - 0.5) * 4.0 + 0.5, 0.0, 1.0));
}";

/// How far of a site's picture past what is built shows faintly, as a share
/// of the picture: where the work goes on next.
const SITE_AHEAD: f32 = 0.08;

/// The strips' pictures: how many world pixels along each repeats, its
/// width across the line's or the bridge's.
const STRIP_REPEAT: [f32; 3] = [35.4, 64.0, 64.0];

/// A picture drawn over the painting as usual, but leaving the window's
/// alpha whole (`Painted::over`): where it is partly see-through it would
/// else let through what lies behind the window - a browser page's
/// background, the black of a picture of the window.
const OVER: &str = "#version 100
precision mediump float;
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
void main() {
    gl_FragColor = texture2D(Texture, uv) * color;
}";

/// A tree's picture as `OVER`, whitened where snow lies on it (`snow`,
/// `Clock::snow`): its lit parts the most, as the frame's crowns
/// (`Pal::snow_canopy`), broken by `tone`, a texel of it to a texel of the
/// atlas. Its shadow (drawn black) stays black.
const TREE: &str = "#version 100
precision mediump float;
varying vec2 uv;
varying vec4 color;
uniform sampler2D Texture;
uniform sampler2D tone;
uniform float snow;
void main() {
    vec4 t = texture2D(Texture, uv);
    float lit = dot(t.rgb, vec3(0.3, 0.59, 0.11)) + (texture2D(tone, uv * 16.0).r - 0.5) * 0.4;
    float s = snow * smoothstep(0.2, 0.42, lit);
    gl_FragColor = vec4(mix(t.rgb, vec3(0.86, 0.88, 0.91), s * 0.9) * color.rgb, t.a * color.a);
}";

/// The painting (`painting`) onto the window: multiplied by the light
/// (`Texture`, `Painted::light`) and fogged as `render::fog::fogged` fogs the
/// frame, by `fog` - how well each sight square in view is seen (red) and
/// whether it is explored (green), at `fog_at + uv * fog_span` on it.
const SHADE: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D painting;
uniform sampler2D fog;
uniform vec2 fog_at;
uniform vec2 fog_span;
uniform float fog_light;
uniform vec4 kept;
uniform float by_card;
//LIGHT
void main() {
    vec3 l = texture2D(Texture, kept.xy + uv * kept.zw).rgb;
    if (by_card > 0.5) {
        l = lit(l, 0.0);
    }
    vec3 c = texture2D(painting, vec2(uv.x, 1.0 - uv.y)).rgb * l;
    vec2 f = texture2D(fog, fog_at + uv * fog_span).rg;
    vec3 dim = (c + dot(c, vec3(77.0, 150.0, 29.0) / 256.0)) * fog_light;
    gl_FragColor = vec4(mix(dim, c, f.r) * f.g, 1.0);
}";

/// What the card makes of the light at a pixel while the ground is kept
/// (`lit`; in `SHADE` and `SOLID` for `//LIGHT`), as `clouds_pass` and
/// `light_pass` make it for the frame: `l` - the land's own light there, or
/// a solid pixel's colour - under the clouds' shadows (`noise`, drifted;
/// `cloud` their edge and depth; none beyond the map), in the hour's light
/// (`ambient`) and the firelight (`glow`, 1.2 as 1), darker toward the
/// corners, and under the status overlay (`shown`). `banded`: the
/// firelight and the murk cut into the frame's dithered steps (`bayer`), for
/// a solid pixel; smooth for the painting. `view`: the world under the
/// frame's first pixel less the clouds' drift, and the world it spans;
/// `map`: the world under its first pixel, and the map's size; `frame`: its
/// size in pixels.
const LIGHT: &str = "uniform sampler2D glow;
uniform sampler2D noise;
uniform sampler2D bayer;
uniform vec3 ambient;
uniform vec4 view;
uniform vec3 map;
uniform vec2 cloud;
uniform vec2 frame;
uniform float shown;
vec3 lit(vec3 l, float banded) {
    vec2 at = floor(uv * frame);
    vec2 world = map.xy + uv * view.zw;
    bool on = world.x >= 0.0 && world.y >= 0.0 && world.x < map.z && world.y < map.z;
    if (cloud.y > 0.0 && on) {
        vec2 w = view.xy + uv * view.zw;
        vec2 a = w * 0.25;
        vec2 b = w * 0.1;
        float fine = texture2D(noise, (sign(a) * floor(abs(a)) + 0.5) / 256.0).r;
        float broad = texture2D(noise, (sign(b) * floor(abs(b)) + 0.5) / 256.0).r;
        float dither = fract(sin(dot(at, vec2(12.9898, 78.233))) * 43758.5453) * 15.0 - 7.5;
        l *= 1.0 - cloud.y * smoothstep(cloud.x - 14.0, cloud.x + 14.0, (fine * 0.6 + broad * 0.4) * 255.0 + dither);
    }
    float g = texture2D(glow, vec2(uv.x, 1.0 - uv.y)).r * 1.2;
    vec2 d = uv * 2.0 - 1.0;
    float murk = on ? max((dot(d, d) - 0.55) * 0.32, 0.0) : 0.0;
    if (banded > 0.5) {
        float rung = texture2D(bayer, (at + 0.5) / 4.0).r * 255.0 / 16.0;
        g = floor(g * 7.0 + rung) / 7.0;
        murk = min(floor(murk * 12.0 + rung), 6.0) / 12.0;
    }
    return min(l * (ambient + vec3(1.0, 0.62, 0.28) * g) * (1.0 - min(murk, 0.5)), 1.0) * shown;
}";

/// The standing world's solid pixels - what is not painted: a wall's
/// stones, a fire's embers, the dark beyond the map - by the card while
/// the ground is kept: `Texture` the tiles' pixels (`Ground::base`, at
/// `kept`), lit as the frame's (`LIGHT`, banded; a pixel that shines by its
/// own light, alpha 254, not) and fogged as `fog_shade`'s. A hole (alpha 0)
/// is left to the painting under it.
const SOLID: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D fog;
uniform vec2 fog_at;
uniform vec2 fog_span;
uniform float fog_light;
uniform vec4 kept;
//LIGHT
void main() {
    vec4 p = texture2D(Texture, kept.xy + uv * kept.zw);
    if (p.a < 0.002) {
        discard;
    }
    vec3 c = abs(p.a * 255.0 - 254.0) < 0.5 ? p.rgb * shown : lit(p.rgb, 1.0);
    vec2 f = texture2D(fog, fog_at + uv * fog_span).rg;
    vec3 dim = (c + dot(c, vec3(77.0, 150.0, 29.0) / 256.0)) * fog_light;
    gl_FragColor = vec4(mix(dim, c, f.r) * f.g, 1.0);
}";

/// The people's parts (PixelLab, 2026-12-05; `tools/people_plans.py` and
/// `tools/paint_parts.py`): 128-pixel cells, four to a row, each part seen
/// from straight above with its front up the picture. A villager's body,
/// head, hand, axe and log bundle; a skeleton's shoulders, skull, hand and
/// rusted blade; then the animals (2026-12-06), two pictures of each: a
/// sheep, a pig, a cow and a horse (`BEAST`); the carts (`CART`); the
/// soldiers' parts (`HELM` on).
const PEOPLE: &str = "people";
const PART: f32 = 128.0;
const BODY: usize = 0;
const HEAD: usize = 1;
const HAND: usize = 2;
const AXE: usize = 3;
const LOGS: usize = 4;
const BONES: usize = 5;
const SKULL: usize = 6;
const BONY_HAND: usize = 7;
const BLADE: usize = 8;
/// World pixels to a part's pixel: the body's shoulders, 96 across, are a
/// little over the frame figure's 4.
const PART_SCALE: f32 = 4.4 / 96.0;
/// The parts' own colours, each its average (`tools/people_atlas.py`): a
/// villager's trade, arm and hair are these tinted toward the frame figure's.
const LINEN: [f32; 3] = [142.0, 124.0, 98.0];
const HAIR: [f32; 3] = [62.0, 44.0, 30.0];
/// World pixels of a tool to a pixel of the frame figure's (`figure::swing`).
const TOOL_PX: f32 = 1.5;
/// The villagers' tools and loads (2026-12-07): a tool each its picture as
/// the axe is, its handle's foot at the hand - a miner's pick, the hammer,
/// the scythe, the saw, the stirring paddle, the tanner's scraper, the
/// knife, the baker's peel, the pitchfork - and the loads carried in the
/// arms, each its picture as the logs are (`figure::FOOD_LOAD` and on): a
/// sack (tinted to what is in it: `SACK_OWN`), a basket, meat, fish, a roll
/// of leather, a block of stone, a bucket, a bundle.
const PICK: usize = 42;
const HAMMER: usize = 43;
const SCYTHE: usize = 44;
const SAW: usize = 45;
const PADDLE: usize = 46;
const SCRAPER: usize = 47;
const KNIFE: usize = 48;
const PEEL: usize = 49;
const FORK: usize = 50;
const SACK: usize = 51;
const BASKET: usize = 52;
const MEAT: usize = 53;
const FISH: usize = 54;
const HIDE_ROLL: usize = 55;
const STONE: usize = 56;
const BUCKET: usize = 57;
const BUNDLE: usize = 58;
const SACK_OWN: [f32; 3] = [174.0, 153.0, 122.0];
/// The animals' first cell (`figure::Beast`: by kind, two pictures each),
/// and how many world pixels each kind's cell is drawn across (times the
/// beast's `scale`): a sheep or a pig some 5 from nose to tail, a cow 7, a
/// horse 7 as the frame's in a pen (9 in a cart's shafts).
const BEAST: usize = 9;
const BEAST_SIDE: [f32; 4] = [5.9, 5.6, 7.5, 7.1];
/// The carts' first cell (`figure::WAGON` on, in its order), and how many
/// world pixels each cart's cell is drawn across: a horse cart's 14 (its bed
/// nine long, its shafts ahead to 6.5), a hand cart's 8 (`render::wagon`,
/// `hand_cart`). Then the load heap's cell, and its own colour, which a
/// load's tints (`tools/people_atlas.py`).
const CART: usize = 17;
const CART_SIDE: [f32; 5] = [14.0, 14.0, 14.0, 8.0, 8.0];
const HEAP: usize = 22;
const HEAP_OWN: [f32; 3] = [176.0, 163.0, 142.0];
/// The soldiers' parts (2026-12-07, `figure::Look::Soldier`): an iron cap;
/// a hood of pale wool, tinted to the figure's head colour as the hair is
/// (`HOOD_OWN`, its own); a steel sword, laid out as the rusted blade; the
/// swordsman's red shield and the militia's of planks; a bow; a wooden
/// spear; a mage's staff; mail and leather over the shoulders, in the
/// body's shape.
const HELM: usize = 23;
const HOOD: usize = 24;
const SWORD: usize = 25;
const SHIELD: usize = 26;
const PLANK_SHIELD: usize = 27;
const BOW: usize = 28;
const SPEAR: usize = 29;
const STAFF: usize = 30;
const MAIL: usize = 31;
const LEATHER: usize = 32;
const HOOD_OWN: [f32; 3] = [182.0, 167.0, 142.0];
/// The dead's parts (2026-12-07, `figure::Look::Armoured` and
/// `Necromancer`): a rusted helm, rusted plate over a skeleton's shoulders,
/// and a ragged robe of pale wool, tinted to the figure's body colour as the
/// linen is (`ROBE_OWN`, its own).
const RUSTY_HELM: usize = 33;
const RUSTY_PLATE: usize = 34;
const ROBE: usize = 35;
const ROBE_OWN: [f32; 3] = [203.0, 190.0, 168.0];
/// The dead's beasts (2026-12-07, `figure::HOUND` on): a giant (its club
/// the next cell), a hound, one of the bloated dead, a crow with its wings
/// spread and folded; and how many world pixels each one's cell is drawn
/// across, to the frame's measures - a giant 15 across the shoulders and
/// its arms, a hound some 7 from skull to tail, the bloated dead 5 across,
/// a crow's wings 7.
const GIANT: usize = 36;
const CLUB: usize = 37;
const HOUND: usize = 38;
const BLOATED: usize = 39;
const CROW: usize = 40;
const GIANT_SIDE: f32 = 19.0;
const HOUND_SIDE: f32 = 8.0;
const BLOATED_SIDE: f32 = 7.0;
const CROW_SIDE: f32 = 8.0;
/// A giant's club, world pixels from its hand to its knob's end (the
/// picture's 116 rows), and where the hand is, to the giant's right.
const CLUB_LONG: f32 = 10.0;
const GIANT_HAND: f32 = 7.0;
/// The boats and the animals about the houses (2026-12-07, `figure::BOAT`
/// on): a rowing boat empty and one with a fisher at the oars, a boat
/// upturned, the nets on their poles, a hen and a dog standing and lying
/// curled (the hen and the dog tinted to their colours: `HEN_OWN`,
/// `DOG_OWN`); and how many world pixels each one's cell is drawn across,
/// to the frame's measures - a boat 9 long, the nets' rack 7, a hen some
/// 2.5 from beak to tail, a dog 5.5.
const BOAT: usize = 59;
const UPTURNED: usize = 61;
const NETS: usize = 62;
const HEN: usize = 63;
const DOG: usize = 64;
const BOAT_SIDE: f32 = 10.5;
const NETS_SIDE: f32 = 8.0;
const HEN_SIDE: f32 = 3.0;
const DOG_SIDE: f32 = 6.0;
const HEN_OWN: [f32; 3] = [220.0, 215.0, 203.0];
const DOG_OWN: [f32; 3] = [213.0, 195.0, 167.0];
/// The goods lying out (2026-12-07, `figure::GOOD`): an open crate (the good
/// laid in it), a closed one, a loose heap (tinted to the good: `LOOSE_OWN`),
/// a barrel from above, loaves, iron bars; the rest the loads' and the cart's
/// pictures.
const OPEN_CRATE: usize = 66;
const CRATE: usize = 67;
const LOOSE: usize = 68;
const BARREL: usize = 69;
const LOAVES: usize = 70;
const INGOTS: usize = 71;
const LOOSE_OWN: [f32; 3] = [144.0, 137.0, 125.0];
/// The things by the doors and a smithy's anvil (2026-12-07,
/// `figure::THING`): a bench (a dark one tinted: `BENCH_OWN`), a washing
/// line, a hay bale, a trough, a woodpile, a chopping block, a hive, an
/// alehouse's table and benches (warmer: `TABLE_OWN`), a fire pit's log seat, a smoking rack, an
/// anvil; barrels, crates and baskets the goods' pictures.
const BENCH: usize = 72;
const WASHING: usize = 73;
const HAY_BALE: usize = 74;
const TROUGH: usize = 75;
const WOODPILE: usize = 76;
const BLOCK: usize = 77;
const HIVE: usize = 78;
const ALE_TABLE: usize = 79;
const LOG_SEAT: usize = 80;
const RACK: usize = 81;
const ANVIL: usize = 82;
/// A charcoal kiln's wood stacked, and earthed over burning; a mushroom
/// farm's two racks of logs (2026-12-08).
const KILN_WOOD: usize = 83;
const KILN_MOUND: usize = 84;
const MUSHROOM_RACKS: usize = 85;
/// On the work floors a smith's rack of tools, a grindstone, a stand of
/// mail; a yard's rail of planks and a work floor's split rail, each a band
/// across its picture's middle (`RAILS`) laid end to end (2026-12-08).
const TOOL_RACK: usize = 86;
const GRINDSTONE: usize = 87;
const MAIL_STAND: usize = 88;
/// A rail's picture, the first of its band's rows and how many there are
/// (`tools/people_plans.py`: 8 world pixels along, 2 or 1 across).
const RAILS: [(usize, f32, f32); 2] = [(89, 48.0, 32.0), (90, 56.0, 16.0)];
/// A rail drawn this share as thick as the frame's pixels of it, its planks
/// and poles as long as ever (the owner, 2026-12-09: "the yards wooden
/// perimiter is to thick, make it 30% of the width").
const RAIL_THICK: f32 = 0.3;
const BENCH_OWN: [f32; 3] = [127.0, 105.0, 81.0];
const TABLE_OWN: [f32; 3] = [143.0, 127.0, 109.0];
/// The necromancer's light at its staff's head: its colour, and how many
/// world pixels across, flaring while it raises the fallen; a pale core a
/// world pixel and a bit across in its middle (the frame's bright pixel).
const NECRO_LIGHT: [f32; 3] = [150.0 / 255.0, 1.0, 160.0 / 255.0];
const NECRO_GLOW: f32 = 3.4;
const NECRO_FLARE: f32 = 5.6;

/// The trees' pictures (PixelLab, 2026-12-04): by kind - oak, birch, maple,
/// spruce - each a few of its own; as in summer (and spring). Autumn's and
/// winter's of the broadleaves are `TURNED`; a spruce is the same all year.
const TREES: [&[&str]; 4] = [
    &["oak_0", "oak_1"],
    &["birch_0", "birch_1", "birch_2"],
    &["maple_0", "maple_1"],
    &[
        "spruce_0",
        "spruce_1",
        "spruce_2",
        "spruce_3",
    ],
];
/// The broadleaves' pictures in autumn, turning, and in winter, bare
/// (PixelLab, 2026-12-05: each summer picture repainted): oak, birch, maple.
const TURNED: [[&[&str]; 3]; 2] = [
    [
        &["oak_0_autumn", "oak_1_autumn"],
        &["birch_0_autumn", "birch_1_autumn", "birch_2_autumn"],
        &["maple_0_autumn", "maple_1_autumn"],
    ],
    [
        &["oak_0_winter", "oak_1_winter"],
        &["birch_0_winter", "birch_1_winter", "birch_2_winter"],
        &["maple_0_winter", "maple_1_winter"],
    ],
];
/// Which look the trees have in each season: spring's and summer's 0,
/// autumn's 1, winter's 2 (bare) - each the whole season, changing over the
/// day round its first moment (`turning`).
const LOOK: [usize; 4] = [0, 0, 1, 2];

/// The trees turn to a season's look over a day round its first moment,
/// half a day before and half after (the owner, 2026-12-05: "fading
/// +-(1/2) days around fall"): the look before, the look after, and how
/// many days from that moment it is now (-4 to 4). Each tree fades at its
/// own moment within that day (`fade`); from afar the woods over the whole
/// of it. (The game starts at dawn on the first day of spring, with no
/// winter before it: green from the first.)
fn turning(clock: &Clock) -> (usize, usize, f32) {
    let s = clock.year_frac() * 4.0;
    let k = s.round() as i32;
    let after = LOOK[k.rem_euclid(4) as usize];
    let before = if k == 0 && clock.year() == 0 { after } else { LOOK[(k - 1).rem_euclid(4) as usize] };
    (before, after, (s - k as f32) * SEASON_DAYS as f32)
}

/// How far a tree has faded to the look after (`turning`), `days` from the
/// season's first moment: over a quarter of a day, at its own moment (`roll`,
/// 0 to 1) within the day round it.
fn fade(days: f32, roll: f32) -> f32 {
    let at = (roll - 0.5) * 0.75;
    smoothstep(at - 0.125, at + 0.125, days)
}
/// A standing tree's picture: its cell of the atlas - or two while it
/// fades from one season's look to the next (`fade`): the barer drawn
/// whole, the leafier over it as much as it shows, so the leaves fall from
/// the branches and come back on them - and how it is turned: the same
/// picture, the same way round, every time.
fn pictured(t: &ashenfort::world::Tree, before: usize, after: usize, days: f32) -> ((usize, usize), Option<((usize, usize), f32)>, f32) {
    let h = hash2(t.x as u32, t.y as u32, 4711);
    // Conifers are spruces; of the two broadleaves the rarer a birch, the
    // other an oak or, one in four, a maple.
    let kind = match t.species {
        2 => 3,
        1 => 1,
        _ if h % 4 == 0 => 2,
        _ => 0,
    };
    let pick = (h >> 8) as usize % TREES[kind].len();
    let turn = ((h >> 16) & 1023) as f32 / 1024.0 * std::f32::consts::TAU;
    let w = fade(days, (hash2(t.x as u32, t.y as u32, 4712) & 255) as f32 / 256.0);
    let (from, to) = (cell_of(kind, before, pick), cell_of(kind, after, pick));
    let (base, top) = if from == to || w >= 1.0 {
        (to, None)
    } else if w <= 0.0 {
        (from, None)
    } else if after == 2 {
        (to, Some((from, 1.0 - w)))
    } else {
        (from, Some((to, w)))
    };
    (base, top, turn)
}

/// A cell of the trees' atlas, each picture `CELL - 2 * MARGIN` across in
/// the middle of its cell, so that the smaller copies (the mipmaps) of one do
/// not take in the next: `cell_of`.
const CELL: usize = 128;
const MARGIN: usize = 8;

/// Where a tree's picture lies in the atlas, 8 cells each way: a kind to a
/// row, a picture to a column; summer's at the left of the top four rows,
/// autumn's at their right, winter's below summer's. (A spruce's is
/// summer's all year.)
fn cell_of(kind: usize, look: usize, pick: usize) -> (usize, usize) {
    let look = if kind == 3 { 0 } else { look };
    ((look % 2) * 4 + pick, kind + 4 * (look / 2))
}
/// The grass and the earth set off one from the other, and the tone's two
/// scales, all repeat over this many tiles: the view's corner is taken less
/// whole lots of them, to keep the numbers the shader works with small.
const REPEAT: i32 = 5;

/// Whether the standing world is kept in tiles (`render::kept`): unless
/// asked for each frame, its own way or the trees' (whose woods from afar
/// are painted by the frame's mask).
pub fn ground_kept() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    !GROUND_EACH_FRAME.load(Relaxed) && !EACH_FRAME.load(Relaxed)
}

pub struct Painted {
    ground: Material,
    /// `LAND` for the land, for each crop's fields and for the snow: one
    /// each, as a material's textures are its own, not each draw's.
    land: [Material; 5],
    water: Material,
    ore: Material,
    strip: Material,
    forest: Material,
    shade: Material,
    /// The standing world's solid pixels, kept (`SOLID`).
    solid: Material,
    over: Material,
    tree: Material,
    grass: Texture2D,
    earth: Texture2D,
    /// Their pictures' mean colours (`GROUND`'s `*_mean`).
    means: [Vec3; 2],
    tone: Texture2D,
    trees: Texture2D,
    /// Rock, sand, gravel and paving; shallow and deep water.
    stone: [Texture2D; 4],
    /// Shallow and deep water, ice.
    waters: [Texture2D; 3],
    /// The rock of a coal seam and of an iron vein (`veined`).
    ores: [Texture2D; 2],
    snow: Texture2D,
    /// Each crop young, growing and ripe, with stubble (wheat's) or nothing
    /// more (potatoes' and hemp's): `LANDS` 2 to 4.
    fields: [[Texture2D; 4]; 3],
    /// A stone wall's, stakes' and a bridge's strip (`STRIP_REPEAT`).
    strips: [Texture2D; 3],
    /// Each kind of wood from afar: oak (with its maples), birch, spruce.
    woods: [[Texture2D; 3]; 3],
    /// The buildings' pictures, by `PICTURES`, each trimmed to its footprint.
    buildings: Vec<Texture2D>,
    /// The people's parts (`PEOPLE`).
    people: Texture2D,
    /// A soft round light, white, fading to nothing at its edge: the
    /// necromancer's at its staff.
    glow: Texture2D,
    /// The kitchen gardens' plants (`garden_plants`, `tools/garden_plants.py`):
    /// a row of `PLANT_CELL` pictures each for cabbages, berry bushes, greens
    /// and tomato bushes, `PLANT_VARIANTS` of each.
    plants: Texture2D,
    /// The fields' plants (`field_plants`, `tools/field_plants.py`):
    /// `CROP_CELL` pictures, `CROP_VARIANTS` to a row - each crop young,
    /// growing and ripe, stubble's tufts, a piece of furrow.
    crops: Texture2D,
    /// Each farm in view's field as plants (`field_rows`), by its building.
    rows: std::collections::HashMap<u16, Rows>,
    /// Frames painted: the farms' turns to have their fields looked over.
    turn: u32,
    /// The felled trees' trunks and the log stacks (`felled`,
    /// `tools/felled.py`): `FELLED_TRUNKS`, `FELLED_STACK`.
    felled: Texture2D,
    /// The light on the painting: the frame's holes' colours, each solid
    /// pixel of the frame given the colour of the nearest hole to its left
    /// (so the light shades smoothly up to it); its alpha how bare the
    /// ground is there.
    light: Option<Texture2D>,
    bytes: Vec<u8>,
    /// The light by the graphics card, while the ground is kept (`lit`),
    /// and what of it the figures' light is worked out from here (`people`):
    /// the hour's light and the clouds (`render::clouds`).
    lit: Option<lit::Lit>,
    by_card: Option<([f32; 3], Option<[f32; 4]>)>,
    /// From afar, the woods in the frame (`FOREST`'s `Texture`).
    crowns: Option<Texture2D>,
    crown_bytes: Vec<u8>,
    /// The land, the water, the strips' mask and the fields in the frame
    /// (`LAND`'s, `WATER`'s and `STRIP`'s `mask`): `LANDS`.
    lands: [Option<Texture2D>; LANDS],
    /// Those, and the bare ground, of the standing world kept in tiles
    /// (`Renderer::kept`).
    tiles: ground::Ground,
    land_bytes: [Vec<u8>; LANDS],
    veins: Veins,
    /// What `lands` were last made from.
    made: Made,
    /// What is painted, before the light and the fog (`SHADE`), the
    /// window's size.
    painting: Option<RenderTarget>,
    /// The trees kept on the graphics card in pieces of the map (`woods`).
    pieces: woods::Woods,
    /// Each tree drawn each frame, and the woods a texture from afar, as
    /// before the pieces (`EACH_FRAME`).
    each_frame: bool,
}

/// A texture of the frame's size, made anew when the frame's size changes,
/// else written over; smoothed between its pixels.
pub(crate) fn upload(slot: &mut Option<Texture2D>, w: usize, h: usize, bytes: &[u8]) {
    match slot {
        Some(t) if t.width() as usize == w && t.height() as usize == h => t.update_from_bytes(w as u32, h as u32, bytes),
        _ => {
            let t = Texture2D::from_rgba8(w as u16, h as u16, bytes);
            t.set_filter(FilterMode::Linear);
            *slot = Some(t);
        }
    }
}

/// In the felled trees' atlas (`Painted::felled`): a broadleaf's trunk and
/// a spruce's, each lying up its cell, its sawn foot at the bottom, a
/// quarter as wide as it is long; and a stack of four logs across.
const FELLED_TRUNKS: [Rect; 2] = [Rect { x: 0.0, y: 0.0, w: 64.0, h: 256.0 }, Rect { x: 64.0, y: 0.0, w: 64.0, h: 256.0 }];
const FELLED_STACK: Rect = Rect { x: 128.0, y: 26.0, w: 256.0, h: 203.0 };

/// The kitchen gardens' plant pictures (`Painted::plants`): each one's
/// side in the atlas, and how many of each kind.
const PLANT_CELL: usize = 20;
const PLANT_VARIANTS: usize = 4;
/// Each row of plants from a cottage's back to its front, again and again:
/// its row in the atlas and its side in world pixels (a cabbage half the
/// old tiled picture's, which had 4 of its pixels to a world pixel; a bush
/// a little smaller than there, so the rows show the earth between).
const PLANTS: [(f32, f32); 4] = [(0.0, 2.5), (1.0, 3.6), (2.0, 3.6), (3.0, 3.6)];
/// World pixels from one row to the next; along a row, from one plant to
/// the next, as a share of its side; and how far from a cottage's middle
/// its beds reach.
const PLANT_ROW: f32 = 3.4;
const PLANT_STEP: f32 = 0.8;
const GARDEN_REACH: f32 = 24.0;
/// Planted by hand (the owner, 2026-12-06: "same goes for hoses farms"):
/// a bed's rows wander this far to either side (world pixels), together
/// with the rows beside them, over this long a stretch; the gaps between
/// rows are this uneven (a share of a gap); and a plant is this much larger
/// or smaller than the next (a share of its side).
const GARDEN_BEND: f32 = 1.6;
const GARDEN_WAVE: f32 = 9.0;
const GARDEN_SLACK: f32 = 0.35;
const GARDEN_SIZES: f32 = 0.3;
/// A garden plant just come up, or about to go, is this share of its full
/// side; withered, its picture's colour is multiplied by this (brown).
const GARDEN_SMALLEST: f32 = 0.35;
const GARDEN_WITHERED: [f32; 3] = [0.95, 0.66, 0.36];

/// The fields' plant pictures (`Painted::crops`): each one's side in the
/// atlas, how many of each, and the rows of stubble's tufts and of the
/// furrow's pieces (the crops' before them: three to a crop).
const CROP_CELL: f32 = 32.0;
const CROP_VARIANTS: u32 = 4;
const STUBBLE_ROW: u8 = 9;
const FURROW_ROW: u8 = 10;
const CROP_ROWS: f32 = 11.0;
/// Each crop's field, in world pixels: from one row to the next; along a
/// row, from one plant to the next; a plant's side young, growing and ripe
/// (its picture's: the clump in it is some three quarters of that). Wheat
/// stands close, its rows closing as it ripens; potatoes and hemp keep
/// earth between theirs.
const CROPS_LAID: [(f32, f32, [f32; 3]); CROPS] = [(4.0, 2.6, [6.0, 5.6, 6.2]), (5.0, 3.4, [6.0, 6.0, 6.4]), (4.8, 3.4, [6.0, 5.8, 6.6])];
/// A plant's picture is this much narrower across its row than along it:
/// the rows show as rows, a thin line of earth between two.
const CROP_SQUASH: f32 = 0.82;
/// A tuft of stubble's side.
const STUBBLE_SIDE: f32 = 7.0;
/// Near, the earth's picture is a field's ground, in these tints: tilled
/// soil under a crop, darker than a trodden path (the just-sown fields'
/// pictures' mean colour over the earth's); paler and yellower where the
/// crop is reaped or the grass mown (the stubble picture's).
const SOIL: [f32; 3] = [0.67, 0.72, 0.65];
const STRAW: [f32; 3] = [0.89, 1.01, 0.94];
/// Rows ploughed by hand (the owner, 2026-12-06: "none straight lines close
/// to straight but it it is manual work not industry"): how far a row
/// wanders to either side with the rows next to it (world pixels), over how
/// long a stretch; how far by itself; how far the whole field's rows bow
/// from end to end, at most; and how uneven the gaps between rows are (a
/// share of a gap).
const ROW_BEND: f32 = 3.2;
const ROW_WAVE: f32 = 42.0;
const ROW_WOBBLE: f32 = 0.9;
const ROW_BOW: f32 = 5.0;
const ROW_SLACK: f32 = 0.3;
/// From `FIELD_ZOOM` out a field's tiled picture is drawn this many steps
/// coarser than the view asks (`LAND`'s `blur`): two leave no rows.
const FIELD_BLUR: f32 = 2.0;
/// A farm's field is looked over again every this many frames: what has
/// grown, been reaped, sown or built over since.
const ROWS_EVERY: u32 = 24;

/// A plant of a field, or a piece of furrow, as it lies in the world: its
/// middle, half its picture along its row and across it, and its cell in
/// the atlas.
struct Sprite {
    at: (f32, f32),
    along: (f32, f32),
    across: (f32, f32),
    cell: (u8, u8),
}

/// A farm's field as plants: its pieces of furrow (so many), then its
/// plants.
struct Rows {
    sprites: Vec<Sprite>,
    furrows: usize,
}

/// What `field_rows` goes by: a farm's barn, its crop (round a pasture,
/// potatoes) and its second, the barns it shares its land with and how far
/// its land reaches (`Game::farm_land`).
struct Farm {
    pose: Pose,
    main: u8,
    second: Option<u8>,
    others: Vec<(f32, f32)>,
    reach: f32,
}

impl Farm {
    fn of(game: &Game, i: u16) -> Option<Farm> {
        let b = game.buildings.get(i as usize)?.as_ref()?;
        let sweep = b.sweep.as_ref()?;
        let (others, radius) = game.farm_land(b.pose.x, b.pose.y, Some(i));
        Some(Farm { pose: b.pose, main: if sweep.crop >= CATTLE { POTATO } else { sweep.crop }, second: sweep.second.map(|s| s.0), others, reach: radius as f32 })
    }
}

/// A farm's field plant by plant (the owner, 2026-12-06: "they look like
/// I-frame that the farm fields are not part of this world. can we go back
/// to handle more like individual plants"): rows along the way its barn
/// faces - as its sowers go (`Sweep::plan_field`) - one set for each crop it
/// grows, a plant at every step along a row wherever that crop stands on
/// the farm's own land (`land::owns`), as young, growing or ripe as the
/// pixel under it (a crop it does not grow itself, left on its land by a
/// neighbour, in the rows of its first); and where the land is reaped, a
/// tuft of stubble. No row
/// is a ruler's line: each wanders with its neighbours and a little by
/// itself, the whole field's rows bow one way, the gaps between rows and
/// between plants are uneven, each plant turned and flipped its own way.
/// Between the rows of what leaves earth bare, a furrow. The same every
/// time for the same farm.
fn field_rows(w: &ashenfort::world::World, farm: &Farm) -> (Vec<Sprite>, usize) {
    let Farm { pose: p, main, second, ref others, reach } = *farm;
    let seed = hash2(p.x as u32, p.y as u32, 0xF1E1D);
    let unit = |h: u32, shift: u32| ((h >> shift) & 255) as f32 / 255.0;
    let (fx, fy) = (p.dx, p.dy);
    let turn = fy.atan2(fx);
    let bow = (unit(seed, 0) - 0.5) * 2.0 * ROW_BOW;
    let (sx, sy) = (unit(seed, 8) * 64.0, unit(seed, 16) * 64.0);
    let (mut furrows, mut plants) = (Vec::new(), Vec::new());
    let second = second.filter(|&c| c != main);
    for crop in [Some(main), second].into_iter().flatten().filter(|&c| (c as usize) < CROPS) {
        let (gap, step, _) = CROPS_LAID[crop as usize];
        let rows = (reach / gap).ceil() as i32;
        for k in -rows..=rows {
            let hk = hash2(k as u32, crop as u32, seed);
            let v0 = (k as f32 + (unit(hk, 0) - 0.5) * ROW_SLACK) * gap;
            if v0.abs() >= reach {
                continue;
            }
            // (Each row's plants set off from the next row's.)
            let (n, start) = (((reach * reach - v0 * v0).sqrt() / step).ceil() as i32, unit(hk, 8) * step);
            for j in -n..=n {
                let h = hash2(j as u32, hk, seed ^ 0x51);
                let u = j as f32 * step + start + (unit(h, 0) - 0.5) * step * 0.5;
                let bend = ROW_BEND * (vnoise(u / ROW_WAVE + sx, v0 / (ROW_WAVE * 0.6) + sy, seed) - 0.5) * 2.0
                    + ROW_WOBBLE * (vnoise(u / 11.0 + sx, k as f32 * 3.7, seed ^ 7) - 0.5) * 2.0
                    + bow * (u / reach) * (u / reach);
                let v = v0 + bend + (unit(h, 8) - 0.5) * 0.6;
                let (x, y) = (p.x + fx * u - fy * v, p.y + fy * u + fx * v);
                if !w.inside(x as i32, y as i32) {
                    continue;
                }
                let c = w.cover[w.idx(x as usize, y as usize)];
                // (Its first crop's rows bear whatever else stands on its
                // land too - a neighbour's crop on a strip that came to it
                // when the land was split anew - as what it is.)
                let grown = Some(crop_of(c)).filter(|&g| is_crop(c) && (g as usize) < CROPS && (g == crop || (crop == main && Some(g) != second)));
                let (row, side) = if let Some(grown) = grown {
                    let stage = match c & 7 {
                        1 | 2 => 0,
                        3..=5 => 1,
                        _ => 2,
                    };
                    (grown * 3 + stage, CROPS_LAID[grown as usize].2[stage as usize])
                } else if c == C_STUBBLE && crop == main {
                    (STUBBLE_ROW, STUBBLE_SIDE)
                } else {
                    continue;
                };
                if !owns(p.x, p.y, others, x, y) {
                    continue;
                }
                // (A plant a little larger or smaller than the next, turned
                // its own way, either way round.)
                let half = side * (0.85 + 0.3 * unit(h, 16)) / 2.0;
                let a = turn + (unit(h, 24) - 0.5) * 0.7;
                let (flip, upside) = (if h & 1 << 28 != 0 { -1.0 } else { 1.0 }, if h & 1 << 29 != 0 { -1.0 } else { 1.0 });
                let (ca, sa) = (a.cos() * half, a.sin() * half);
                let squash = CROP_SQUASH * upside;
                plants.push(Sprite { at: (x, y), along: (ca * flip, sa * flip), across: (-sa * squash, ca * squash), cell: ((h >> 20 & 3) as u8, row) });
                // The furrow beside it, between this row and the next (none
                // left where the land is reaped).
                if row != STUBBLE_ROW {
                    let (half, fv) = (step * 1.5, v + gap / 2.0);
                    furrow(&mut furrows, (p.x + fx * u - fy * fv, p.y + fy * u + fx * fv), (fx * half, fy * half), h);
                }
            }
        }
    }
    let n = furrows.len();
    furrows.append(&mut plants);
    (furrows, n)
}

/// A piece of furrow along a row (`field_rows`), half as long as `along`.
fn furrow(furrows: &mut Vec<Sprite>, at: (f32, f32), along: (f32, f32), h: u32) {
    let flip = if h & 1 << 27 != 0 { -1.0 } else { 1.0 };
    furrows.push(Sprite { at, along: (along.0 * flip, along.1 * flip), across: (-along.1, along.0), cell: ((h >> 12 & 3) as u8, FURROW_ROW) });
}

/// The textures of `Renderer::land`'s codes, four codes to a texture
/// (`shares`): the land (1 to 4); the water (5, 6) and the strips' mask
/// (7); the fields: wheat and stubble (9 to 12), potatoes (13 to 15), hemp
/// (17 to 19); and the snow (20); coal and iron (21, 22: `ORE`).
const LANDS: usize = 6;
/// `Renderer::land`'s codes for coal and iron, and their texture.
const COAL: u8 = 21;
const IRON: u8 = 22;
const ORES: usize = 5;

/// Each frame pixel's share, 0 to 255, of the 3 x 3 round it (the middle
/// 4, its sides 2, its corners 1, as the bare ground is softened) bearing
/// each code of `codes` (`Renderer::land`, 1 to 20): code c in texture
/// (c - 1) / 4's channel (c - 1) % 4. Coal and iron count as rock as well,
/// which lies under their veins, and their own texture is `ORE`'s (`ORES`,
/// spread over `fade` frame pixels, in `veins`). Only the textures of the
/// codes in the frame are written (bit 1 + t of the second answer) - most
/// frames bear one or two of the six, and each is 4 bytes a pixel - and a
/// pixel whose 3 x 3 is all one code at once. And which codes the frame
/// bears (bit c).
fn shares(codes: &[u8], fw: usize, fh: usize, fade: usize, out: &mut [Vec<u8>; LANDS], veins: &mut Veins) -> u32 {
    let mut shown = codes.par_chunks(fw).map(|row| row.iter().fold(0u32, |a, &c| a | 1 << c)).reduce(|| 0, |p, q| p | q) & !1;
    let ore = |c: usize| c == COAL as usize || c == IRON as usize;
    if shown & (1 << COAL | 1 << IRON) != 0 {
        shown |= 1 << 1;
    }
    let used = (0..LANDS).filter(|t| (shown >> (1 + 4 * t)) & 15 != 0).fold(0u32, |a, t| a | 1 << t);
    if used == 0 {
        return 0;
    }
    for t in out.iter_mut() {
        t.resize(fw * fh * 4, 0);
    }
    // (What a pixel whose 3 x 3 is all one code is in each texture, worked
    // out once a code.)
    let mut whole = [[[0u8; 4]; LANDS]; LANDS * 4 + 1];
    for (c, bytes) in whole.iter_mut().enumerate() {
        let mut sum = [0u32; LANDS * 4 + 1];
        sum[c] = 16;
        sum[1] += 16 * ore(c) as u32;
        for (t, b) in bytes.iter_mut().enumerate() {
            *b = std::array::from_fn(|ch| (sum[1 + t * 4 + ch] * 255 / 16) as u8);
        }
    }
    let [a, b, c, d, e, f] = out;
    let row = fw * 4;
    a.par_chunks_mut(row)
        .zip(b.par_chunks_mut(row))
        .zip(c.par_chunks_mut(row))
        .zip(d.par_chunks_mut(row))
        .zip(e.par_chunks_mut(row))
        .enumerate()
        .with_min_len(rows_at_once(fw))
        .for_each(|(y, ((((ra, rb), rc), rd), re))| {
            let mut rows = [ra, rb, rc, rd, re];
            let line = |y: usize| &codes[y * fw..][..fw];
            let (up, mid, down) = (line(y.saturating_sub(1)), line(y), line((y + 1).min(fh - 1)));
            for x in 0..fw {
                let (l, r) = (x.saturating_sub(1), (x + 1).min(fw - 1));
                let m = mid[x];
                if [mid[l], mid[r], up[l], up[x], up[r], down[l], down[x], down[r]].iter().all(|&c| c == m) {
                    for (t, out) in rows.iter_mut().enumerate().filter(|(t, _)| used & 1 << t != 0) {
                        out[x * 4..x * 4 + 4].copy_from_slice(&whole[m as usize][t]);
                    }
                    continue;
                }
                let mut sum = [0u32; LANDS * 4 + 1];
                for (c, k) in [(m, 4), (mid[l], 2), (mid[r], 2), (up[x], 2), (down[x], 2), (up[l], 1), (up[r], 1), (down[l], 1), (down[r], 1)] {
                    sum[c as usize] += k;
                    sum[1] += k * ore(c as usize) as u32;
                }
                for (t, out) in rows.iter_mut().enumerate().filter(|(t, _)| used & 1 << t != 0) {
                    for ch in 0..4 {
                        out[x * 4 + ch] = (sum[1 + t * 4 + ch] * 255 / 16) as u8;
                    }
                }
            }
        });
    if used & 1 << ORES != 0 {
        spread(codes, fw, fh, fade, COAL, &mut veins.across, &mut veins.coal);
        spread(codes, fw, fh, fade, IRON, &mut veins.across, &mut veins.iron);
        let (coal, iron) = (&veins.coal, &veins.iron);
        f.par_chunks_mut(row).zip(a.par_chunks(row)).enumerate().with_min_len(rows_at_once(fw)).for_each(|(y, (out, rock))| {
            for x in 0..fw {
                out[x * 4..x * 4 + 4].copy_from_slice(&[coal[y * fw + x], iron[y * fw + x], rock[x * 4], 255]);
            }
        });
    }
    shown
}

/// What the land's textures were last made from (`shares`): the frame's
/// codes, its size and the veins' reach, and which codes it bore. The same
/// again - the view and the land in it unchanged, as while it stands still -
/// they are not made again.
#[derive(Default)]
struct Made {
    codes: Vec<u8>,
    size: (usize, usize),
    reach: usize,
    shown: u32,
}

/// `shares`' coal and iron (`spread`), and the sums across they are made
/// from: kept from frame to frame, not made anew each.
#[derive(Default)]
pub struct Veins {
    across: Vec<u16>,
    coal: Vec<u8>,
    iron: Vec<u8>,
}

/// Rows of the frame `spread` sums down at a time, each band on a core of
/// its own.
const SPREAD_BAND: usize = 32;

/// Each frame pixel's share, 0 to 255, of the square `2 r + 1` a side round
/// it bearing `code` (past the frame's edge, its edge pixels again, so a
/// seam does not thin out at the window's edge), into `out`. Summed across
/// each row (into `across`), then down each column, both as a window that
/// slides: the pixel coming in added, the one going out taken off. (A band
/// of rows with none of it near: none.)
fn spread(codes: &[u8], fw: usize, fh: usize, r: usize, code: u8, across: &mut Vec<u16>, out: &mut Vec<u8>) {
    let (fw_i, r_i) = (fw as isize, r as isize);
    across.resize(fw * fh, 0);
    let bears: Vec<bool> = across
        .par_chunks_mut(fw)
        .zip(codes.par_chunks(fw))
        .with_min_len(rows_at_once(fw))
        .map(|(out, line)| {
            if !line.contains(&code) {
                out.fill(0);
                return false;
            }
            let at = |x: isize| (line[x.clamp(0, fw_i - 1) as usize] == code) as u16;
            let mut sum: u16 = (-r_i..=r_i).map(at).sum();
            for (x, o) in out.iter_mut().enumerate() {
                *o = sum;
                sum = sum + at(x as isize + r_i + 1) - at(x as isize - r_i);
            }
            true
        })
        .collect();
    let whole = ((2 * r + 1) * (2 * r + 1)) as u32;
    let share: Vec<u8> = (0..=whole).map(|n| (n * 255 / whole) as u8).collect();
    let (across, clamp) = (&*across, |y: isize| y.clamp(0, fh as isize - 1) as usize);
    let line = |y: isize| &across[clamp(y) * fw..][..fw];
    out.resize(fw * fh, 0);
    out.par_chunks_mut(fw * SPREAD_BAND).enumerate().for_each_init(|| vec![0u32; fw], |sum, (band, rows)| {
        let y0 = (band * SPREAD_BAND) as isize;
        if !bears[clamp(y0 - r_i)..=clamp(y0 + (rows.len() / fw) as isize - 1 + r_i)].contains(&true) {
            rows.fill(0);
            return;
        }
        sum.fill(0);
        for y in y0 - r_i..=y0 + r_i {
            sum.iter_mut().zip(line(y)).for_each(|(s, &v)| *s += v as u32);
        }
        for (k, row) in rows.chunks_mut(fw).enumerate() {
            let y = y0 + k as isize;
            row.iter_mut().zip(sum.iter()).for_each(|(o, &s)| *o = share[s as usize]);
            sum.iter_mut().zip(line(y + r_i + 1)).zip(line(y - r_i)).for_each(|((s, &come), &go)| *s = *s + come as u32 - go as u32);
        }
    });
}

/// A texture smoothed when drawn smaller (its mipmaps), and repeating when asked.
fn smooth(t: Texture2D, repeat: bool) -> Texture2D {
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let id = t.raw_miniquad_id();
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    if repeat {
        ctx.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    }
    t
}

// (`PAINTED_FILES`: every picture's name and, but in a browser, its bytes: `build.rs`.)
include!(concat!(env!("OUT_DIR"), "/painted.rs"));

/// The pictures a browser has fetched (`fetch`), by name; set once, when all
/// have come.
static FETCHED: std::sync::OnceLock<std::collections::HashMap<&'static str, Vec<u8>>> = std::sync::OnceLock::new();

/// Whether the painted world can be drawn: its pictures are built in, or in
/// a browser, fetched (`fetch`). Till then the frame draws it all.
pub fn ready() -> bool {
    !IN_BROWSER || FETCHED.get().is_some()
}

/// A browser's pictures (`painted/NAME.png` beside the page, as
/// `tools/build.sh web` lays them), fetched one after another and kept
/// (`FETCHED`), the build's version on each so a new build's are fetched
/// anew. Started the first time the painted world is switched on, not
/// before: 16 MB a page should not fetch for a look most never turn on.
pub async fn fetch() {
    let mut got = std::collections::HashMap::new();
    for &(name, _) in PAINTED_FILES {
        match load_file(&format!("painted/{name}.png?v={}", env!("CARGO_PKG_VERSION"))).await {
            Ok(bytes) => {
                got.insert(name, bytes);
            }
            // (One missing, and the painted world never shows: the frame draws it.)
            Err(e) => {
                error!("the painted world's {name}.png: {e}");
                return;
            }
        }
    }
    let _ = FETCHED.set(got);
}

/// A picture's PNG by its name (`PAINTED_FILES`): built in, or fetched.
fn file(name: &str) -> &'static [u8] {
    let fetched = FETCHED.get().and_then(|f| f.get(name)).map(Vec::as_slice);
    fetched.or_else(|| PAINTED_FILES.iter().find(|(n, _)| *n == name).map(|(_, b)| *b).filter(|b| !b.is_empty())).unwrap_or_else(|| panic!("no painted picture {name}"))
}

fn png(bytes: &[u8]) -> image::RgbaImage {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Png).expect("a painted picture").to_rgba8()
}

/// A picture's mean colour, 0 to 1.
fn mean(img: &image::RgbaImage) -> Vec3 {
    let sum = img.pixels().fold(Vec3::ZERO, |s, p| s + vec3(p[0] as f32, p[1] as f32, p[2] as f32));
    sum / (img.pixels().len().max(1) as f32 * 255.0)
}

/// A building's picture (`PICTURES`) trimmed to its footprint as the
/// picture lies at the building's first pose (`render::pictures`), kept
/// whole a world pixel past it and at half the next for a soft edge. (What
/// lies outside - a cottage's kitchen garden, painted behind it - is the
/// frame's to draw, wherever it is.)
fn trimmed(n: usize) -> image::RgbaImage {
    let q = &PICTURES[n];
    let mut img = png(file(q.file));
    // (In its layout; a cottage's `span` is its garden's side, not its shape.)
    let span = if q.kind == Kind::House { 0 } else { q.form };
    let first = Pose { kind: q.kind, span, x: 0.0, y: 0.0, dx: 0.0, dy: 1.0, mirror: false };
    let (w, h) = (img.width(), img.height());
    let at = |k: u32, n: u32| -0.5 - q.side / 2.0 + (k as f32 + 0.5) * q.side / n as f32;
    for (i, j, p) in img.enumerate_pixels_mut() {
        let (sx, sy) = (at(i, w), at(j, h));
        let keep = if first.contains(sx, sy, 1.0) { 1.0 } else if first.contains(sx, sy, 2.0) { 0.5 } else { 0.0 };
        p[3] = (p[3] as f32 * keep) as u8;
    }
    bled(img)
}

/// A picture's see-through pixels given its own mean colour: smoothed, its
/// edge takes in theirs, which would else ring it in whatever they hold.
fn bled(mut img: image::RgbaImage) -> image::RgbaImage {
    let (mut sum, mut n) = ([0u64; 3], 0u64);
    for p in img.pixels().filter(|p| p[3] > 128) {
        (0..3).for_each(|k| sum[k] += p[k] as u64);
        n += 1;
    }
    let mean = sum.map(|v| (v / n.max(1)) as u8);
    for p in img.pixels_mut().filter(|p| p[3] == 0) {
        *p = image::Rgba([mean[0], mean[1], mean[2], 0]);
    }
    img
}

/// A smooth noise, 0 to 1, repeating every `p` of its squares across and
/// down; (x, y) in squares.
fn wrapped(x: f32, y: f32, p: u32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (i, j, p) = (fx as i64, fy as i64, p as i64);
    let (tx, ty) = (x - fx, y - fy);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let v = |di: i64, dj: i64| (hash2((i + di).rem_euclid(p) as u32, (j + dj).rem_euclid(p) as u32, seed) & 0xFFFF) as f32 / 65535.0;
    let top = v(0, 0) + (v(1, 0) - v(0, 0)) * sx;
    let bottom = v(0, 1) + (v(1, 1) - v(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// `wrapped` in `octaves` layers, the first `p` squares across a picture
/// (u, v from 0 to 1), each next twice as fine and half as strong: it
/// repeats with the picture.
fn layered(u: f32, v: f32, p: u32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut q) = (0.0, 1.0, 0.0, p);
    for o in 0..octaves {
        sum += wrapped(u * q as f32, v * q as f32, q, seed.wrapping_add(o * 7919)) * amp;
        norm += amp;
        amp *= 0.5;
        q *= 2;
    }
    sum / norm
}

/// The rock's picture twice across and twice down, the rock of a coal seam
/// or an iron vein (`ORE`, `ORE_TILE`), its seams drawn through it - not
/// painted, drawn here from noise when the painted world is made. Each
/// family of veins follows a line where a noise crosses its middle, as
/// wide as `veins` says there - swelling, thinning, pinching out - its
/// distance from the line taken from the noise's slope: broad seams
/// wandering across, narrower veins between them, and fine ones. Coal is
/// near black with the rock's grain in it and a glint here and there, the
/// rock darkened just round it; iron rust red, mottled, staining the rock
/// round it. The alpha: 1 on the rock, on a vein how far in from a seam's
/// edge it holds on (`ORE`) - a broad seam's core the furthest.
fn veined(rock: &image::RgbaImage, iron: bool) -> image::RgbaImage {
    let (rw, rh) = (rock.width(), rock.height());
    let side = 2 * rw as usize;
    let seed = if iron { 0x1A0F } else { 0xC0A1 };
    let lum = |p: &image::Rgba<u8>| 0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32;
    let mean = rock.pixels().map(lum).sum::<f32>() / (rw * rh) as f32;
    // Each family: how many squares its noise has across the picture, how
    // much the picture is bent under it, how wide it runs at most (in
    // texels, half of it, four to a world pixel), and how far in its core
    // and its edge hold on.
    struct Family {
        strata: (f32, f32),
        squares: u32,
        lines: f32,
        bend: f32,
        widest: f32,
        core: f32,
        edge: f32,
    }
    let families: [Family; 3] = if iron {
        [
            Family { strata: (4.0, -3.0), squares: 4, lines: 1.5, bend: 0.06, widest: 12.0, core: 1.0, edge: 0.55 },
            Family { strata: (8.0, -5.0), squares: 8, lines: 2.0, bend: 0.04, widest: 5.0, core: 0.8, edge: 0.45 },
            Family { strata: (0.0, 0.0), squares: 16, lines: 2.0, bend: 0.03, widest: 2.0, core: 0.45, edge: 0.4 },
        ]
    } else {
        [
            Family { strata: (7.0, 4.0), squares: 4, lines: 1.5, bend: 0.06, widest: 14.0, core: 1.0, edge: 0.55 },
            Family { strata: (12.0, 7.0), squares: 8, lines: 2.0, bend: 0.04, widest: 6.0, core: 0.8, edge: 0.45 },
            Family { strata: (0.0, 0.0), squares: 14, lines: 2.0, bend: 0.03, widest: 3.0, core: 0.45, edge: 0.4 },
        ]
    };
    let at = |k: usize| k as f32 / side as f32;
    // Each family's noise over the picture, and its width.
    let fields: Vec<(Vec<f32>, Vec<f32>)> = families
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let s = seed + 100 * n as u32;
            let mut noise = vec![0.0f32; side * side];
            let mut wide = vec![0.0f32; side * side];
            noise.par_chunks_mut(side).zip(wide.par_chunks_mut(side)).enumerate().for_each(|(y, (row, widths))| {
                for x in 0..side {
                    let (u, v) = (at(x), at(y));
                    let bu = u + f.bend * (layered(u, v, 3, 3, s + 1) - 0.5);
                    let bv = v + f.bend * (layered(u, v, 3, 3, s + 2) - 0.5);
                    row[x] = u * f.strata.0 + v * f.strata.1 + (layered(bu, bv, f.squares, 3, s + 3) - 0.5) * f.lines;
                    widths[x] = f.widest * smoothstep(0.2, 0.65, layered(u, v, f.squares + 1, 2, s + 4)) - 0.8;
                }
            });
            (noise, wide)
        })
        .collect();
    let mut out = image::RgbaImage::new(side as u32, side as u32);
    out.par_chunks_mut(side * 4).enumerate().for_each(|(y, row)| {
        for x in 0..side {
            let r = rock.get_pixel(x as u32 % rw, y as u32 % rh);
            let base = [r[0] as f32, r[1] as f32, r[2] as f32];
            let grain = lum(r) / mean.max(1.0);
            // (The nearest vein's cover of this texel, how far in it holds
            // on, and how near the texel is to a vein, in its widths.)
            let (mut cover, mut hold, mut near) = (0.0f32, 1.0f32, f32::MAX);
            for (f, (noise, wide)) in families.iter().zip(&fields) {
                let i = y * side + x;
                let n = |dx: isize, dy: isize| noise[((y as isize + dy).rem_euclid(side as isize) as usize) * side + (x as isize + dx).rem_euclid(side as isize) as usize];
                // (Across the picture's edge the strata's term jumps by a
                // whole number: the lines are the same, the slope is not.)
                let step = |a: f32, b: f32| (a - b) - (a - b).round();
                let slope = (step(n(1, 0), n(-1, 0)).powi(2) + step(n(0, 1), n(0, -1)).powi(2)).sqrt() / 2.0;
                let d = (noise[i] - noise[i].round()).abs() / slope.max(1e-6);
                let w = wide[i];
                if w <= 0.0 {
                    continue;
                }
                let c = (w - d + 0.5).clamp(0.0, 1.0);
                if c > cover {
                    cover = c;
                    hold = f.edge + (f.core - f.edge) * (1.0 - d / w).clamp(0.0, 1.0);
                }
                near = near.min(d / w.max(1.5));
            }
            // The vein's own colour, with the rock's grain in it.
            let h = hash2(x as u32 / 2, y as u32 / 2, seed + 9);
            let vein = if iron {
                let mottle = layered(at(x), at(y), 40, 2, seed + 7);
                let rust = [112.0 + 52.0 * mottle, 50.0 + 42.0 * mottle, 28.0 + 22.0 * mottle];
                rust.map(|c| c * (0.7 + 0.3 * grain))
            } else if h % 211 == 0 {
                [78.0, 82.0, 92.0]
            } else {
                [26.0, 25.0, 30.0].map(|c| c * (0.6 + 0.5 * grain))
            };
            // Round it, the rock darkened (coal) or stained (iron), fading
            // out over a width or two.
            let halo = (1.0 - (near - 1.0) / if iron { 2.0 } else { 0.5 }).clamp(0.0, 1.0);
            let round = if iron {
                let stain = [150.0, 96.0, 62.0];
                std::array::from_fn::<f32, 3, _>(|k| base[k] + (stain[k] * grain - base[k]) * 0.3 * halo)
            } else {
                base.map(|c| c * (1.0 - 0.15 * halo))
            };
            let c: [f32; 3] = std::array::from_fn(|k| round[k] + (vein[k] - round[k]) * cover);
            let a = if cover > 0.0 { hold } else if halo > 0.0 { 0.6 } else { 1.0 };
            row[x * 4..x * 4 + 4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, (a * 255.0) as u8]);
        }
    });
    out
}

impl Painted {
    pub fn new() -> Painted {
        let material = |vertex: &str, fragment: &str, textures: &[&str], uniforms: Vec<UniformDesc>, color_blend: BlendState, alpha_blend: Option<BlendState>| {
            let pipeline_params = PipelineParams { color_blend: Some(color_blend), alpha_blend, ..Default::default() };
            let params = MaterialParams { pipeline_params, uniforms, textures: textures.iter().map(|t| t.to_string()).collect() };
            load_material(ShaderSource::Glsl { vertex, fragment }, params).expect("a painted world's shader")
        };
        let ground = material(
            VERTEX,
            GROUND,
            &["grass", "earth", "tone"],
            vec![
                UniformDesc::new("origin", UniformType::Float2),
                UniformDesc::new("span", UniformType::Float2),
                UniformDesc::new("tile", UniformType::Float1),
                UniformDesc::new("kept", UniformType::Float4),
                UniformDesc::new("grass_season", UniformType::Float3),
                UniformDesc::new("earth_season", UniformType::Float3),
                UniformDesc::new("grass_mean", UniformType::Float3),
                UniformDesc::new("earth_mean", UniformType::Float3),
                UniformDesc::new("grass_keep", UniformType::Float1),
                UniformDesc::new("earth_keep", UniformType::Float1),
            ],
            BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::Zero),
            None,
        );
        let tiled = || vec![UniformDesc::new("origin", UniformType::Float2), UniformDesc::new("span", UniformType::Float2), UniformDesc::new("tile", UniformType::Float1), UniformDesc::new("kept", UniformType::Float4)];
        let laid = || BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let kept = || Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One));
        let land = [(); 5].map(|_| {
            let tints = ["tint_a", "tint_b", "tint_c", "tint_d"].map(|n| UniformDesc::new(n, UniformType::Float3));
            material(VERTEX, LAND, &["a", "b", "c", "d", "tone"], [tiled(), vec![UniformDesc::new("keep", UniformType::Float4), UniformDesc::new("blur", UniformType::Float1)], tints.to_vec()].concat(), laid(), kept())
        });
        let water = material(
            VERTEX,
            WATER,
            &["water", "deep", "ice", "tone"],
            [tiled(), vec![UniformDesc::new("drift", UniformType::Float2), UniformDesc::new("frozen", UniformType::Float1)]].concat(),
            laid(),
            kept(),
        );
        let ore = material(VERTEX, ORE, &["coal", "iron", "tone"], [tiled(), vec![UniformDesc::new("tint", UniformType::Float3)]].concat(), laid(), kept());
        let strip = material(STRIP_VERTEX, STRIP, &["mask"], vec![UniformDesc::new("screen", UniformType::Float2), UniformDesc::new("kept", UniformType::Float4)], laid(), kept());
        let forest = material(
            VERTEX,
            FOREST,
            &["oak", "birch", "spruce", "oak_next", "birch_next", "tone"],
            [tiled(), vec![UniformDesc::new("turn", UniformType::Float1), UniformDesc::new("snow", UniformType::Float1)]].concat(),
            laid(),
            kept(),
        );
        // (The light by the card: `LIGHT`'s textures and uniforms.)
        let lights = || {
            vec![
                UniformDesc::new("fog_at", UniformType::Float2),
                UniformDesc::new("fog_span", UniformType::Float2),
                UniformDesc::new("fog_light", UniformType::Float1),
                UniformDesc::new("kept", UniformType::Float4),
                UniformDesc::new("by_card", UniformType::Float1),
                UniformDesc::new("ambient", UniformType::Float3),
                UniformDesc::new("view", UniformType::Float4),
                UniformDesc::new("map", UniformType::Float3),
                UniformDesc::new("cloud", UniformType::Float2),
                UniformDesc::new("frame", UniformType::Float2),
                UniformDesc::new("shown", UniformType::Float1),
            ]
        };
        let shade = material(VERTEX, &SHADE.replace("//LIGHT", LIGHT), &["painting", "fog", "glow", "noise", "bayer"], lights(), BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::Zero), None);
        let solid = material(VERTEX, &SOLID.replace("//LIGHT", LIGHT), &["fog", "glow", "noise", "bayer"], lights(), BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::Zero), None);
        let over = material(
            VERTEX,
            OVER,
            &[],
            vec![],
            BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha)),
            Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
        );
        let tree = material(VERTEX, TREE, &["tone"], vec![UniformDesc::new("snow", UniformType::Float1)], laid(), kept());
        let texture = |bytes: &[u8]| {
            let img = png(bytes);
            Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw())
        };
        // A soft noise, 64 across, its values 0 to 255.
        let tone: Vec<u8> = (0..64 * 64).flat_map(|i| {
            let v = (hash2(i % 64, i / 64, 5150) & 255) as u8;
            [v, v, v, 255]
        }).collect();
        // The trees' atlas.
        let side = CELL * 8;
        let mut atlas = image::RgbaImage::new(side as u32, side as u32);
        // (Its empty cells and margins dark green, for the same reason as `bled`.)
        atlas.pixels_mut().for_each(|p| *p = image::Rgba([40, 60, 30, 0]));
        let inner = (CELL - 2 * MARGIN) as u32;
        let looks = TREES.iter().enumerate().map(|(kind, p)| (kind, 0, p)).chain(TURNED.iter().enumerate().flat_map(|(t, kinds)| kinds.iter().enumerate().map(move |(kind, p)| (kind, t + 1, p))));
        for (kind, look, pictures) in looks {
            for (k, name) in pictures.iter().enumerate() {
                let img = image::imageops::resize(&bled(png(file(name))), inner, inner, image::imageops::FilterType::Lanczos3);
                let (col, row) = cell_of(kind, look, k);
                image::imageops::replace(&mut atlas, &img, (col * CELL + MARGIN) as i64, (row * CELL + MARGIN) as i64);
            }
        }
        Painted {
            ground,
            land,
            water,
            ore,
            strip,
            forest,
            shade,
            solid,
            over,
            tree,
            means: [file("grass"), file("dirt")].map(|b| mean(&png(b))),
            grass: smooth(texture(file("grass")), true),
            earth: smooth(texture(file("dirt")), true),
            tone: smooth(Texture2D::from_rgba8(64, 64, &tone), true),
            trees: smooth(Texture2D::from_rgba8(side as u16, side as u16, atlas.as_raw()), false),
            stone: [
                file("rock"),
                file("sand"),
                file("gravel"),
                file("paving"),
            ]
            .map(|bytes| smooth(texture(bytes), true)),
            waters: [file("water"), file("deep"), file("ice")]
                .map(|bytes| smooth(texture(bytes), true)),
            ores: {
                let rock = png(file("rock"));
                [false, true].map(|iron| {
                    let img = veined(&rock, iron);
                    smooth(Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw()), true)
                })
            },
            snow: smooth(texture(file("snow")), true),
            fields: {
                let f = [
                    file("wheat_young"),
                    file("wheat_growing"),
                    file("wheat_ripe"),
                    file("potato_young"),
                    file("potato_growing"),
                    file("potato_ripe"),
                    file("hemp_young"),
                    file("hemp_growing"),
                    file("hemp_ripe"),
                    file("stubble"),
                ]
                .map(|bytes| smooth(texture(bytes), true));
                let set = |a: usize, b: usize, c: usize, d: usize| [f[a].clone(), f[b].clone(), f[c].clone(), f[d].clone()];
                [set(0, 1, 2, 9), set(3, 4, 5, 5), set(6, 7, 8, 8)]
            },
            strips: [
                file("wall"),
                file("stakes"),
                file("bridge"),
            ]
            .map(|bytes| smooth(texture(bytes), true)),
            woods: {
                let wood = |bytes: &[u8]| smooth(texture(bytes), true);
                let spruce = wood(file("forest_spruce"));
                [
                    [
                        wood(file("forest_oak")),
                        wood(file("forest_oak_autumn")),
                        wood(file("forest_oak_winter")),
                    ],
                    [
                        wood(file("forest_birch")),
                        wood(file("forest_birch_autumn")),
                        wood(file("forest_birch_winter")),
                    ],
                    [spruce.clone(), spruce.clone(), spruce],
                ]
            },
            buildings: (0..PICTURES.len())
                .map(|n| {
                    let img = trimmed(n);
                    smooth(Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw()), false)
                })
                .collect(),
            people: {
                let img = png(file(PEOPLE));
                smooth(Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw()), false)
            },
            glow: {
                const SIDE: usize = 32;
                let bytes: Vec<u8> = (0..SIDE * SIDE)
                    .flat_map(|i| {
                        let (x, y) = ((i % SIDE) as f32 + 0.5 - SIDE as f32 / 2.0, (i / SIDE) as f32 + 0.5 - SIDE as f32 / 2.0);
                        let d = (x.hypot(y) / (SIDE as f32 / 2.0)).min(1.0);
                        let a = (1.0 - d) * (1.0 - d);
                        [255, 255, 255, (a * 255.0) as u8]
                    })
                    .collect();
                smooth(Texture2D::from_rgba8(SIDE as u16, SIDE as u16, &bytes), false)
            },
            plants: {
                let img = bled(png(file("garden_plants")));
                smooth(Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw()), false)
            },
            crops: {
                let img = png(file("field_plants"));
                smooth(Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw()), false)
            },
            rows: Default::default(),
            turn: 0,
            felled: {
                let img = bled(png(file("felled")));
                smooth(Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw()), false)
            },
            light: None,
            bytes: Vec::new(),
            crowns: None,
            crown_bytes: Vec::new(),
            lands: Default::default(),
            tiles: Default::default(),
            land_bytes: Default::default(),
            pieces: woods::Woods::new(),
            each_frame: EACH_FRAME.load(std::sync::atomic::Ordering::Relaxed),
            veins: Veins::default(),
            made: Made::default(),
            painting: None,
            lit: None,
            by_card: None,
        }
    }

    /// Paints the world under `frame` (as the window lays it, `px` screen
    /// units to a frame pixel): the frame is drawn over it after. Magnified
    /// (`m` 2), the frame shows each pixel of the world's as m x m. Fogged
    /// by `fog`'s sight squares (`FogShade::look_out`, made for the view
    /// first).
    pub fn draw(&mut self, game: &Game, cam: &Camera, frame: &Frame, renderer: &Renderer, px: f32, m: usize, fog: &crate::fog_shade::FogShade) {
        let (fw, fh, px) = (frame.w / m, frame.h / m, px * m as f32);
        let dirt = &renderer.dirt;
        // (The standing world kept in tiles: its masks are `ground`'s.)
        let tiles = renderer.keeps();
        if if tiles { renderer.ground.frame != (fw, fh) } else { dirt.len() != fw * fh } {
            return;
        }
        // (Coal and iron's veins thin out over ORE_FADE world pixels.)
        let reach = (ORE_FADE / cam.zoom as f32).ceil().max(1.0) as usize;
        if tiles {
            let _span = ashenfort::probe::span("painted: the kept ground's masks");
            self.tiles.keep(&renderer.ground, reach);
        }
        let (ground, kept_ground) = (&self.tiles, &renderer.ground);
        // The light. (Where a row starts solid: the ambient light, no lamps.)
        let span = ashenfort::probe::span("painted: light bytes");
        let pal = Pal::new(&game.clock);
        // (Kept, the light is the tiles' and the card's: `lit`.)
        self.by_card = tiles.then(|| (pal.ambient, ashenfort::render::clouds(game, cam, &pal)));
        let glow = match self.by_card {
            Some(_) => Some(self.lit.get_or_insert_with(|| lit::Lit::new(&renderer.noise)).glow(&renderer.lamps, fw, fh)),
            None => None,
        };
        let fill = pal.ambient.map(|a| (a * 255.0).min(255.0) as u8);
        // (How bare the ground is, softened over the pixels round each, so
        // a road's edge wanders smoothly rather than in the frame's steps.)
        let line = |y: usize| &dirt[y.min(fh - 1) * fw..][..fw];
        // (Beyond the map's edges the frame is its solid dark, `Beyond`:
        // nothing to work out there but a pixel round the map, which the
        // softening and the card's smoothing read. From far out that is
        // most of a frame.)
        let (xs, ys) = if m == 1 { on_map(cam, game.world.size, fw, fh) } else { (0..fw, 0..fh) };
        let round = |r: std::ops::Range<usize>, n: usize| if r.is_empty() { r } else { r.start.saturating_sub(1)..(r.end + 1).min(n) };
        let (xs, ys) = (round(xs, fw), round(ys, fh));
        if tiles {
            drop(span);
        } else {
        self.bytes.resize(fw * fh * 4, 0);
        let beyond = [fill[0], fill[1], fill[2], 0];
        self.bytes.par_chunks_mut(fw * 4).enumerate().with_min_len(rows_at_once(fw)).for_each(|(y, out)| {
            let xs = if ys.contains(&y) { xs.clone() } else { 0..0 };
            for part in [0..xs.start, xs.end..fw] {
                out[part.start * 4..part.end * 4].chunks_exact_mut(4).for_each(|o| o.copy_from_slice(&beyond));
            }
            if xs.is_empty() {
                return;
            }
            let (up, mid, down) = if tiles { (&[][..], &[][..], &[][..]) } else { (line(y.saturating_sub(1)), line(y), line(y + 1)) };
            let row = &frame.px[y * m * frame.w..][..frame.w];
            let under = frame.under.get(y * m * frame.w..).and_then(|u| u.get(..frame.w));
            let mut last = fill;
            for x in xs {
                let p = row[x * m];
                // (Under smoke on a hole, the light kept there: `Frame::under`.)
                let q = under.map(|u| u[x * m]).filter(|q| q[3] != 0 && p[3] != 255);
                if p[3] == 0 {
                    last = [p[0], p[1], p[2]];
                } else if let Some(q) = q {
                    last = [q[0], q[1], q[2]];
                }
                out[x * 4..x * 4 + 3].copy_from_slice(&last);
                let (l, r) = (x.saturating_sub(1), (x + 1).min(fw - 1));
                let at = |row: &[u8], x: usize| row[x] as u32;
                let soft = 4 * at(mid, x) + 2 * (at(mid, l) + at(mid, r) + at(up, x) + at(down, x)) + at(up, l) + at(up, r) + at(down, l) + at(down, r);
                out[x * 4 + 3] = (soft / 16) as u8;
            }
        });
        drop(span);
        let span = ashenfort::probe::span("painted: light upload");
        upload(&mut self.light, fw, fh, &self.bytes);
        drop(span);
        }
        let span = ashenfort::probe::span("painted: land shares and uploads");
        // The land and the water besides the grass and the earth.
        let made = &mut self.made;
        if tiles {
            // (Coal and iron count as rock as well, as in `shares`.)
            let shown = kept_ground.shown();
            made.shown = shown | if shown & (1 << COAL | 1 << IRON) != 0 { 1 << 1 } else { 0 };
            made.codes.clear();
        } else if made.codes != renderer.land || (made.size, made.reach) != ((fw, fh), reach) {
            ashenfort::probe::add("painted: land remade (times a frame)", 1.0);
            made.shown = shares(&renderer.land, fw, fh, reach, &mut self.land_bytes, &mut self.veins);
            for t in (0..LANDS).filter(|&t| (made.shown >> (1 + 4 * t)) & 15 != 0) {
                upload(&mut self.lands[t], fw, fh, &self.land_bytes[t]);
            }
            made.codes.clone_from(&renderer.land);
            (made.size, made.reach) = ((fw, fh), reach);
        }
        let shown = made.shown;
        let lands = if tiles { &ground.lands } else { &self.lands };
        let kept_at = if tiles { ground.at(kept_ground) } else { vec4(0.0, 0.0, 1.0, 1.0) };
        drop(span);
        let has = |t: usize| (shown >> (1 + 4 * t)) & 15 != 0;
        // (Water 5, 6 and 8, the strips 7; hemp 17 to 19, the snow 20.)
        let (water, strips) = (shown & (0b1011 << 5) != 0, shown & (1 << 7) != 0);
        let (hemp, snow) = (shown & (7 << 17) != 0, shown & (1 << 20) != 0);
        // From afar, the woods: each kind's share of the pixels round each,
        // softened as the bare ground is, and how lit their crowns are.
        let kept = !self.each_frame;
        let far = cam.zoom >= FOREST_ZOOM;
        if far && !kept {
            let woods = &renderer.woods;
            let at = |x: usize, y: usize| woods[y.min(fh - 1) * fw + x.min(fw - 1)] as u32;
            self.crown_bytes.resize(fw * fh * 4, 0);
            self.crown_bytes.par_chunks_mut(fw * 4).enumerate().with_min_len(rows_at_once(fw)).for_each(|(y, out)| {
                // (No woods beyond the map, nor more than a pixel off it.)
                let xs = if ys.contains(&y) { xs.clone() } else { 0..0 };
                out[..xs.start * 4].fill(0);
                out[xs.end * 4..].fill(0);
                let (u, d) = (y.saturating_sub(1), y + 1);
                for x in xs {
                    let l = x.saturating_sub(1);
                    let (mut share, mut lit) = ([0u32; 4], 0u32);
                    for (cx, cy, k) in [(x, y, 4), (l, y, 2), (x + 1, y, 2), (x, u, 2), (x, d, 2), (l, u, 1), (x + 1, u, 1), (l, d, 1), (x + 1, d, 1)] {
                        // (`World::canopy`: 1 + the kind x 3 + the shade, 0 lit to 2 dark.)
                        match at(cx, cy) {
                            0 => share[3] += k,
                            c => {
                                share[(c as usize - 1) / 3] += k;
                                lit += k * (2 - (c - 1) % 3);
                            }
                        }
                    }
                    let crowns = 16 - share[3];
                    let lit = if crowns > 0 { lit * 255 / (2 * crowns) } else { 0 };
                    out[x * 4..x * 4 + 4].copy_from_slice(&[(share[0] * 255 / 16) as u8, (share[1] * 255 / 16) as u8, (share[2] * 255 / 16) as u8, lit as u8]);
                }
            });
            upload(&mut self.crowns, fw, fh, &self.crown_bytes);
        }
        let (ox, oy) = cam.origin(fw, fh);
        let z = cam.zoom as f32;
        let Some(light) = (if tiles { ground.light.as_ref() } else { self.light.as_ref() }) else { return };
        let whole = DrawTextureParams { dest_size: Some(vec2(fw as f32 * px, fh as f32 * px)), ..Default::default() };
        // All of it drawn to the painting, to be lit and fogged at the end.
        let (sw, sh) = (fw as f32 * px, fh as f32 * px);
        let dpi = miniquad::window::dpi_scale();
        let size = ((sw * dpi).round() as u32, (sh * dpi).round() as u32);
        if self.painting.as_ref().is_none_or(|p| (p.texture.width() as u32, p.texture.height() as u32) != size) {
            let p = render_target(size.0, size.1);
            p.texture.set_filter(FilterMode::Nearest);
            self.painting = Some(p);
        }
        // The trees' pieces painted that this view needs (`woods`), before
        // the painting itself is begun.
        let view = woods::View { origin: (ox, oy), zoom: cam.zoom, size: (fw, fh), dots: ((px * dpi).round() as u32).max(1) };
        if kept {
            let _span = ashenfort::probe::span("painted: woods keep");
            self.pieces.keep(game, &view, &self.trees, &self.tone);
        }
        let _span = ashenfort::probe::span("painted: laying it out");
        let painting = self.painting.clone();
        let span = ashenfort::probe::span("painted:   of it, what was drawn before handed over");
        set_camera(&Camera2D { render_target: painting.clone(), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, sw, sh)) });
        drop(span);
        clear_background(BLACK);

        // The ground.
        let lot = PAINTED_TILE as i32 * REPEAT;
        gl_use_material(&self.ground);
        self.ground.set_uniform("origin", vec2(ox.rem_euclid(lot) as f32, oy.rem_euclid(lot) as f32));
        self.ground.set_uniform("span", vec2(fw as f32 * z, fh as f32 * z));
        self.ground.set_uniform("tile", PAINTED_TILE);
        self.ground.set_uniform("kept", kept_at);
        // (The painted grass and earth are summer's; wet, darker.)
        let yf = game.clock.year_frac();
        let soak = palette::soak(game.clock.weather().wet);
        for (k, (name, keys)) in [("grass", palette::GRASS), ("earth", palette::DIRT)].into_iter().enumerate() {
            let season = Vec3::from(palette::turned(keys, 1, yf)) * soak;
            self.ground.set_uniform(&format!("{name}_season"), season);
            self.ground.set_uniform(&format!("{name}_mean"), (self.means[k] * season).min(Vec3::ONE));
            self.ground.set_uniform(&format!("{name}_keep"), palette::keeps(keys, 1, yf));
        }
        self.ground.set_texture("grass", self.grass.clone());
        self.ground.set_texture("earth", self.earth.clone());
        self.ground.set_texture("tone", self.tone.clone());
        draw_texture_ex(light, 0.0, 0.0, WHITE, whole.clone());
        let tiled = |m: &Material, tile: f32| {
            let lot = tile as i32 * REPEAT;
            gl_use_material(m);
            m.set_uniform("origin", vec2(ox.rem_euclid(lot) as f32, oy.rem_euclid(lot) as f32));
            m.set_uniform("span", vec2(fw as f32 * z, fh as f32 * z));
            m.set_uniform("tile", tile);
            m.set_uniform("kept", kept_at);
            m.set_texture("tone", self.tone.clone());
        };
        // (Near, a field is the earth's own picture - tilled soil under a
        // crop, 9, paler straw-strewn earth where it is reaped or mown, 12 -
        // and its plants are drawn on it one by one, further down.)
        let near = cam.zoom < FIELD_ZOOM;
        let soil: [Texture2D; 4] = std::array::from_fn(|_| self.earth.clone());
        for (m, (t, set, tile)) in [(0, &self.stone, PAINTED_TILE), (2, if near { &soil } else { &self.fields[0] }, if near { PAINTED_TILE } else { FIELD_TILE }), (3, &self.fields[1], FIELD_TILE), (4, &self.fields[2], FIELD_TILE)].into_iter().enumerate() {
            if let Some(shares) = lands[t].as_ref().filter(|_| if t == 4 { hemp } else { has(t) }) {
                let land = &self.land[m];
                tiled(land, tile);
                for (name, texture) in ["a", "b", "c", "d"].into_iter().zip(set) {
                    land.set_texture(name, texture.clone());
                }
                land.set_uniform("keep", if t == 4 { vec4(1.0, 1.0, 1.0, 0.0) } else { Vec4::ONE });
                // (From afar a field is its crop's colour: its picture's
                // rows, which run across the screen whichever way the farm
                // lies, blurred away.)
                land.set_uniform("blur", if t >= 2 && !near { FIELD_BLUR } else { 0.0f32 });
                // (Rock, sand and gravel, painted in spring's colours, turn
                // with the season; they and the paving darken when wet. A
                // crop keeps its look.)
                let tints = if t == 0 {
                    [palette::turned(palette::ROCK, 0, yf), palette::turned(palette::SAND, 0, yf), palette::turned(palette::GRAVEL, 0, yf), [1.0; 3]].map(|c| Vec3::from(c) * soak)
                } else if t == 2 && near {
                    [SOIL, SOIL, SOIL, STRAW].map(|c| Vec3::from(c) * soak)
                } else {
                    [Vec3::ONE; 4]
                };
                for (name, tint) in ["tint_a", "tint_b", "tint_c", "tint_d"].into_iter().zip(tints) {
                    land.set_uniform(name, tint);
                }
                draw_texture_ex(shares, 0.0, 0.0, WHITE, whole.clone());
            }
        }
        // Coal and iron: their veins over the rock.
        if let Some(shares) = lands[ORES].as_ref().filter(|_| has(ORES)) {
            tiled(&self.ore, ORE_TILE);
            self.ore.set_texture("coal", self.ores[0].clone());
            self.ore.set_texture("iron", self.ores[1].clone());
            self.ore.set_uniform("tint", Vec3::from(palette::turned(palette::ROCK, 0, yf)) * soak);
            draw_texture_ex(shares, 0.0, 0.0, WHITE, whole.clone());
        }
        if let Some(shares) = lands[1].as_ref().filter(|_| water) {
            tiled(&self.water, PAINTED_TILE);
            // (Drifting some 2 world pixels a second one way and 1.2 the other.)
            let (lot, t) = ((PAINTED_TILE as i32 * REPEAT) as f32, renderer.time());
            self.water.set_uniform("drift", vec2((t * 2.0) % lot, (t * 1.2) % lot));
            for (name, t) in ["water", "deep", "ice"].into_iter().zip(&self.waters) {
                self.water.set_texture(name, t.clone());
            }
            self.water.set_uniform("frozen", palette::ice(game.clock.year_frac()));
            draw_texture_ex(shares, 0.0, 0.0, WHITE, whole.clone());
        }
        if let Some(mask) = lands[1].as_ref().filter(|_| strips) {
            gl_use_material(&self.strip);
            self.strip.set_uniform("screen", vec2(fw as f32 * px, fh as f32 * px));
            self.strip.set_uniform("kept", kept_at);
            self.strip.set_texture("mask", mask.clone());
            let to_screen = |x: f32, y: f32| vec3((x - ox as f32) / z * px, (y - oy as f32) / z * px, 0.0);
            for strip in &renderer.strips {
                // Points along its middle: where, which way is its left,
                // how far along; which picture, how wide, which side out.
                let (points, k, wide, out): (Vec<(f32, f32, f32, f32, f32)>, usize, f32, f32) = match *strip {
                    Strip::Line(i) => {
                        let Some(l) = game.lines.get(i as usize).and_then(|l| l.as_ref()) else { continue };
                        // (Every 2 world pixels: the samples are every half.)
                        let mut points: Vec<_> = l.samples.iter().step_by(4).map(|p| (p.x, p.y, p.normal().0, p.normal().1, p.s)).collect();
                        if let Some(p) = l.samples.last().filter(|_| l.samples.len() % 4 != 1) {
                            points.push((p.x, p.y, p.normal().0, p.normal().1, p.s));
                        }
                        (points, if l.kind == Kind::Stakes { 1 } else { 0 }, wall::width(l.kind), l.outside)
                    }
                    Strip::Bridge(i) => {
                        let Some(b) = game.buildings.get(i as usize).and_then(|b| b.as_ref()) else { continue };
                        let p = b.pose;
                        // (Its deck and rails: 17 px across till 2026-12-06.)
                        let (span, n) = (p.front(), (p.dy, -p.dx));
                        (vec![(p.x - p.dx * span, p.y - p.dy * span, n.0, n.1, 0.0), (p.x + p.dx * span, p.y + p.dy * span, n.0, n.1, 2.0 * span)], 2, 2.0 * BRIDGE_HALF_WIDE, 1.0)
                    }
                };
                // Its outer side (toward the dead) at the top of the picture.
                let half = wide / 2.0;
                let vertex = |&(x, y, nx, ny, s): &(f32, f32, f32, f32, f32), d: f32| Vertex::new2(to_screen(x + nx * d, y + ny * d), vec2(s / STRIP_REPEAT[k], (half - d * out) / wide), WHITE);
                // (In pieces of up to 800 quads: a draw's 5,000 indices.)
                for chunk in points.windows(2).collect::<Vec<_>>().chunks(800) {
                    let mut vertices = vec![vertex(&chunk[0][0], half), vertex(&chunk[0][0], -half)];
                    let mut indices = Vec::with_capacity(chunk.len() * 6);
                    for (j, pair) in chunk.iter().enumerate() {
                        vertices.extend([vertex(&pair[1], half), vertex(&pair[1], -half)]);
                        let a = (j * 2) as u16;
                        indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
                    }
                    draw_mesh(&Mesh { vertices, indices, texture: Some(self.strips[k].clone()) });
                }
            }
        }
        // The season: the trees' look before and after the nearest
        // season's first moment, and how many days from it (`turning`).
        let (before, after, days) = turning(&game.clock);
        if let Some(crowns) = self.crowns.as_ref().filter(|_| far && !kept) {
            tiled(&self.forest, FOREST_TILE);
            for (name, wood) in ["oak", "birch", "spruce"].into_iter().zip(&self.woods) {
                self.forest.set_texture(name, wood[before].clone());
            }
            for (name, wood) in ["oak_next", "birch_next"].into_iter().zip(&self.woods) {
                self.forest.set_texture(name, wood[after].clone());
            }
            self.forest.set_uniform("turn", smoothstep(-0.5, 0.5, days));
            self.forest.set_uniform("snow", game.clock.snow());
            draw_texture_ex(crowns, 0.0, 0.0, WHITE, whole.clone());
        }

        gl_use_material(&self.over);
        // The trees in view, and those whose picture or shadow reaches into
        // it (the largest crown's picture, half of it, and its longest
        // shadow), each its kind's picture - the same one, the same way
        // round, every frame. (From afar none: the woods are drawn above.)
        let w = &game.world;
        let cols = w.size.div_ceil(TREE_CELL);
        let reach = (1.0 + 15.0 * TREE_R_STEP) * (PAINTED_CROWN * CELL as f32 / (CELL - 2 * MARGIN) as f32 / 2.0 + 0.95) + 1.0;
        let cell = |v: f32| ((v / TREE_CELL as f32).floor().max(0.0) as usize).min(cols - 1);
        let (cx0, cx1) = (cell(ox as f32 - reach), cell(ox as f32 + fw as f32 * z + reach));
        let (cy0, cy1) = (cell(oy as f32 - reach), cell(oy as f32 + fh as f32 * z + reach));
        // A tree's picture, how it fades into the next season's, and how
        // it is turned.
        let look = |t: &Tree| pictured(t, before, after, days);
        let mut trees = Vec::new();
        for cy in (cy0..=cy1).filter(|_| !far && !kept) {
            for cx in cx0..=cx1 {
                let Some(t) = w.standing(cy * cols + cx) else { continue };
                let (base, top, turn) = look(&t);
                trees.push((t.cx(), t.cy(), t.r(), base, top, turn));
            }
        }
        // Felled trees lying where they fell till chopped up
        // (`World::trunks`), as the frame draws them (`life`): the trunk
        // from its stump the way it fell, its crown at the far end - the
        // tree's own picture, in the season's look (the owner, 2026-12-06:
        // "we need a picture for felled trees"). And the logs stacked where
        // a group camped, greying as they rot, and the wood felled at a
        // building waiting to be fetched. Each log or stack: where, how big
        // (across, along), turned how, its picture and how grey.
        let (vx0, vy0, vx1, vy1) = (ox as f32 - 30.0, oy as f32 - 30.0, ox as f32 + fw as f32 * z + 30.0, oy as f32 + fh as f32 * z + 30.0);
        let in_view = |x: f32, y: f32| x > vx0 && x < vx1 && y > vy0 && y < vy1;
        let (mut lying, mut logs) = (Vec::new(), Vec::new());
        if !far {
            for &c in &w.trunks {
                let Some(t) = w.trunk(c as usize) else { continue };
                let (r, foot) = (t.r(), (t.cx(), t.cy()));
                if !in_view(foot.0, foot.1) {
                    continue;
                }
                let len = (r * 2.0).round();
                let (ux, uy) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][t.fall as usize & 3];
                logs.push(((foot.0 + ux * len / 2.0, foot.1 + uy * len / 2.0), (len / 4.0, len), ux.atan2(-uy), FELLED_TRUNKS[(t.species == 2) as usize], 0.0));
                let (base, top, turn) = look(&t);
                lying.push((foot.0 + ux * (len + r * 0.4), foot.1 + uy * (len + r * 0.4), r, base, top, turn));
            }
            let day = game.clock.day();
            for l in game.logs_lying.iter().filter(|l| in_view(l.x, l.y)) {
                let rows = (l.count as u32).div_ceil(3).min(4) as f32;
                let rot = (day - l.day) as f32 / LOGS_DAYS as f32;
                logs.push(((l.x, l.y), (5.0, rows + 1.0), 0.0, FELLED_STACK, rot.min(1.0) * 0.35));
            }
            for b in game.buildings.iter().flatten().filter(|b| b.felled > 0 && in_view(b.pose.x, b.pose.y)) {
                let rows = (b.felled as u32).div_ceil(3).min(6) as f32;
                let at = b.pose.world(-7.5, b.kind().front() + 2.0 + rows / 2.0);
                logs.push((at, (5.0, rows + 1.0), b.pose.dx.atan2(-b.pose.dy), FELLED_STACK, 0.0));
            }
        }
        let to_screen = |x: f32, y: f32| ((x - ox as f32) / z * px, (y - oy as f32) / z * px);
        let roofs = Color::new(0.3 + 0.7 * soak, 0.3 + 0.7 * soak, 0.3 + 0.7 * soak, 1.0);
        // The fields' plants, one by one (`field_rows`), near: each farm in
        // view's field looked over as it comes into view, and again every
        // `ROWS_EVERY` frames - each farm on its own frame - and forgotten
        // once out of view. Wet, they darken as the
        // roofs do.
        self.turn = self.turn.wrapping_add(1);
        let span = ashenfort::probe::span("painted: fields' plants");
        if cam.zoom < FIELD_ZOOM {
            let reach = ashenfort::config::FIELD_RADIUS_MAX as f32 + 8.0;
            // (The snow lies on reaped land, not on a standing crop, as the
            // frame's: no tufts through it.)
            let snowy = game.clock.snow() >= 0.5;
            let (x0, y0, x1, y1) = (ox as f32, oy as f32, ox as f32 + fw as f32 * z, oy as f32 + fh as f32 * z);
            let farms: Vec<u16> = game
                .buildings
                .iter()
                .enumerate()
                .filter_map(|(i, b)| b.as_ref().map(|b| (i as u16, b)))
                .filter(|(_, b)| b.built && b.pose.kind == Kind::Farm && b.sweep.is_some())
                .filter(|(_, b)| b.pose.x > x0 - reach && b.pose.x < x1 + reach && b.pose.y > y0 - reach && b.pose.y < y1 + reach)
                .map(|(i, _)| i)
                .collect();
            self.rows.retain(|i, _| farms.contains(i));
            // (Paused too: a site or a wall laid over a field while the
            // game stands still takes its plants.)
            let turn = self.turn;
            let due: Vec<u16> = farms.iter().copied().filter(|&i| !self.rows.contains_key(&i) || turn.wrapping_add(i as u32).is_multiple_of(ROWS_EVERY)).collect();
            let due: Vec<(u16, Farm)> = due.into_iter().filter_map(|i| Farm::of(game, i).map(|f| (i, f))).collect();
            let made: Vec<(u16, (Vec<Sprite>, usize))> = due.par_iter().map(|(i, farm)| (*i, field_rows(w, farm))).collect();
            for (i, (sprites, furrows)) in made {
                self.rows.insert(i, Rows { sprites, furrows });
            }
            let (cell_w, cell_h) = (1.0 / CROP_VARIANTS as f32, 1.0 / CROP_ROWS);
            // (A texel in from a cell's edge: nothing of the next cell's.)
            let (in_u, in_v) = (1.0 / (CROP_CELL * CROP_VARIANTS as f32), 1.0 / (CROP_CELL * CROP_ROWS));
            let tint = roofs;
            let mut mesh = Mesh { vertices: Vec::with_capacity(3200), indices: Vec::with_capacity(4800), texture: Some(self.crops.clone()) };
            let far = 8.0;
            for i in &farms {
                let Some(rows) = self.rows.get(i) else { continue };
                // (A step out, a furrow is thinner than a screen pixel: none.)
                let first = if cam.zoom > 1 { rows.furrows } else { 0 };
                for s in rows.sprites[first..].iter().filter(|s| s.at.0 > x0 - far && s.at.0 < x1 + far && s.at.1 > y0 - far && s.at.1 < y1 + far).filter(|s| !(snowy && s.cell.1 == STUBBLE_ROW)) {
                    let (u, v) = (s.cell.0 as f32 * cell_w, s.cell.1 as f32 * cell_h);
                    let a = mesh.vertices.len() as u16;
                    for (du, dv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let (sx, sy) = to_screen(s.at.0 + s.along.0 * du + s.across.0 * dv, s.at.1 + s.along.1 * du + s.across.1 * dv);
                        let uv = vec2(u + if du > 0.0 { cell_w - in_u } else { in_u }, v + if dv > 0.0 { cell_h - in_v } else { in_v });
                        mesh.vertices.push(Vertex::new2(vec3(sx, sy, 0.0), uv, tint));
                    }
                    mesh.indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
                    // (In pieces of up to 800: a draw's 5,000 indices.)
                    if mesh.indices.len() >= 4800 {
                        draw_mesh(&mesh);
                        mesh.vertices.clear();
                        mesh.indices.clear();
                    }
                }
            }
            if !mesh.indices.is_empty() {
                draw_mesh(&mesh);
            }
        } else {
            self.rows.clear();
        }
        // The kitchen gardens' plants, one by one, in rows along each
        // cottage as it stands - over its beds' bare earth and a little past
        // it - and none under the snow (the owner, 2026-12-06: "place the
        // things individualy do lines of them, scale the cabbage down 50%").
        drop(span);
        let span = ashenfort::probe::span("painted: gardens' plants");
        // (Through spring each plant comes up, small at first; through
        // autumn it browns, shrivels and is gone, each at its own moment:
        // `Clock::garden`.)
        let (grown, dying) = game.clock.garden();
        if grown > 0.0 {
            let (x0, y0, x1, y1) = (ox as f32 - 30.0, oy as f32 - 30.0, ox as f32 + fw as f32 * z + 30.0, oy as f32 + fh as f32 * z + 30.0);
            for b in game.buildings.iter().flatten().filter(|b| b.built && b.pose.kind == Kind::House) {
                let p = b.pose;
                if p.x < x0 || p.x > x1 || p.y < y0 || p.y > y1 {
                    continue;
                }
                let turn = p.dx.atan2(-p.dy);
                for k in 0..(2.0 * GARDEN_REACH / PLANT_ROW) as i32 {
                    let slack = (hash2(p.x as u32, p.y as u32 ^ (k as u32) << 20, 0x6A7F) & 255) as f32 / 255.0 - 0.5;
                    let v = -GARDEN_REACH + (k as f32 + 0.5 + slack * GARDEN_SLACK) * PLANT_ROW;
                    let (row, size) = PLANTS[k as usize % PLANTS.len()];
                    let step = size * PLANT_STEP;
                    for i in 0..(2.0 * GARDEN_REACH / step) as i32 {
                        let h = hash2(p.x as u32 ^ (k as u32) << 20, p.y as u32 ^ (i as u32) << 20, 0x6A7D);
                        let jitter = |shift: u32| ((h >> shift) & 255) as f32 / 255.0 - 0.5;
                        // (Planted by hand: a row wanders along its length
                        // with the rows beside it, its plants unevenly apart
                        // and no two the same size.)
                        let u = -GARDEN_REACH + (i as f32 + 0.5) * step + jitter(0) * 0.9;
                        let bend = GARDEN_BEND * (vnoise(u / GARDEN_WAVE + p.x * 0.37, v / (GARDEN_WAVE * 0.6) + p.y * 0.37, 0x6A7E) - 0.5) * 2.0;
                        let (x, y) = p.world(u, v + bend + jitter(8) * 0.5);
                        if !w.inside(x as i32, y as i32) || !matches!(w.cover[w.idx(x as usize, y as usize)], C_GARDEN | M_GARDEN) {
                            continue;
                        }
                        let stage = garden_plant(grown, (hash2(p.x as u32 ^ (k as u32) << 20, p.y as u32 ^ (i as u32) << 20, 0x6A80) & 255) as f32 / 255.0);
                        if stage <= 0.0 {
                            continue;
                        }
                        let d = size * (1.0 + jitter(18) * GARDEN_SIZES) * (GARDEN_SMALLEST + (1.0 - GARDEN_SMALLEST) * stage) / z * px;
                        let brown = if dying { 1.0 - stage } else { 0.0 };
                        let tint = |c: f32, k: f32| c * (1.0 - brown * (1.0 - k));
                        let colour = Color { r: tint(roofs.r, GARDEN_WITHERED[0]), g: tint(roofs.g, GARDEN_WITHERED[1]), b: tint(roofs.b, GARDEN_WITHERED[2]), a: roofs.a };
                        let (sx, sy) = to_screen(x, y);
                        let cell = PLANT_CELL as f32;
                        let source = Rect::new(((h >> 16) as usize % PLANT_VARIANTS) as f32 * cell, row * cell, cell, cell);
                        let params = DrawTextureParams { dest_size: Some(vec2(d, d)), source: Some(source), rotation: turn + jitter(24) * 0.3, flip_x: h & 1 << 31 != 0, ..Default::default() };
                        draw_texture_ex(&self.plants, sx - d / 2.0, sy - d / 2.0, colour, params);
                    }
                }
            }
        }
        drop(span);
        let span = ashenfort::probe::span("painted: logs, buildings, snow");
        for &((x, y), (across, along), turn, source, grey) in &logs {
            let (dw, dh) = (across / z * px, along / z * px);
            let (sx, sy) = to_screen(x, y);
            let colour = Color { r: roofs.r * (1.0 - grey), g: roofs.g * (1.0 - grey), b: roofs.b * (1.0 - grey), a: 1.0 };
            draw_texture_ex(&self.felled, sx - dw / 2.0, sy - dh / 2.0, colour, DrawTextureParams { dest_size: Some(vec2(dw, dh)), source: Some(source), rotation: turn, ..Default::default() });
        }
        // The buildings in view that have pictures (`Renderer::placed`):
        // their own shadows are the frame's, on the ground round them. Wet,
        // they darken as the frame's roofs do.
        // A site's picture rises with the work done (`Placed::built`), down
        // from its top, a faint band of what comes next ahead of it, over
        // the bare earth the frame leaves open (turned about the whole
        // picture's middle).
        for p in &renderer.placed {
            let d = PICTURES[p.picture].side / z * px;
            let (sx, sy) = to_screen(p.x, p.y);
            let picture = &self.buildings[p.picture];
            let (w, h) = (picture.width(), picture.height());
            let ahead = if p.built < 1.0 { (p.built + SITE_AHEAD).min(1.0) } else { 1.0 };
            for (from, to, a) in [(0.0, p.built, 1.0), (p.built, ahead, 0.35)] {
                if to > from {
                    let source = Some(Rect::new(0.0, h * from, w, h * (to - from)));
                    let params = DrawTextureParams { dest_size: Some(vec2(d, d * (to - from))), source, rotation: p.turn, flip_x: p.mirror, pivot: Some(vec2(sx, sy)), ..Default::default() };
                    draw_texture_ex(picture, sx - d / 2.0, sy - d / 2.0 + d * from, Color { a, ..roofs }, params);
                }
            }
        }
        // The snow, where the frame would show it (`world_pixel`): on the
        // ground, and on the buildings' cold roofs here and there - so
        // after them, and under the trees' shadows.
        if let Some(shares) = lands[4].as_ref().filter(|_| snow) {
            let land = &self.land[4];
            tiled(land, PAINTED_TILE);
            for name in ["a", "b", "c", "d"] {
                land.set_texture(name, self.snow.clone());
            }
            land.set_uniform("keep", vec4(0.0, 0.0, 0.0, 1.0));
            land.set_uniform("blur", 0.0f32);
            land.set_uniform("tint_d", Vec3::ONE);
            draw_texture_ex(shares, 0.0, 0.0, WHITE, whole.clone());
        }
        drop(span);
        gl_use_material(&self.tree);
        self.tree.set_texture("tone", self.tone.clone());
        self.tree.set_uniform("snow", game.clock.snow());
        let cell_px = CELL as f32;
        let sprite = |x: f32, y: f32, r: f32, (col, row): (usize, usize), turn: f32, colour: Color| {
            // (The cell's margin drawn too: the picture is the crown's size.)
            let d = r * PAINTED_CROWN * CELL as f32 / (CELL - 2 * MARGIN) as f32 / z * px;
            let (sx, sy) = to_screen(x, y);
            let source = Rect::new(col as f32 * cell_px, row as f32 * cell_px, cell_px, cell_px);
            draw_texture_ex(&self.trees, sx - d / 2.0, sy - d / 2.0, colour, DrawTextureParams { dest_size: Some(vec2(d, d)), source: Some(source), rotation: turn, ..Default::default() });
        };
        // (The felled crowns lie under the standing trees and their shadows.)
        for &(x, y, r, base, top, turn) in &lying {
            sprite(x, y, r, base, turn, WHITE);
            if let Some((cell, k)) = top {
                sprite(x, y, r, cell, turn, Color::new(1.0, 1.0, 1.0, k));
            }
        }
        // Their shadows, by day, the way the hour hand points (as the frame's,
        // `render::shadow_steps`) - longer when the sun is low.
        let (rise, set) = game.clock.sun();
        let t = game.clock.day_frac();
        if t > rise && t < set {
            let a = (t * 24.0) % 12.0 / 12.0 * std::f32::consts::TAU;
            let height = ((t - rise) / (set - rise) * std::f32::consts::PI).sin();
            // (`reach` counts on 0.95 at the longest.)
            let long = 0.35 + 0.6 * (1.0 - height);
            // (While a tree fades, each look's shadow as much as it shows.)
            let dark = |k: f32| Color::new(0.0, 0.0, 0.0, 0.38 * k);
            for &(x, y, r, base, top, turn) in &trees {
                let (sx, sy) = (x + a.sin() * r * long, y - a.cos() * r * long);
                let k = top.map_or(0.0, |(_, k)| k);
                sprite(sx, sy, r, base, turn, dark(1.0 - k));
                if let Some((cell, k)) = top {
                    sprite(sx, sy, r, cell, turn, dark(k));
                }
            }
        }
        for &(x, y, r, base, top, turn) in &trees {
            sprite(x, y, r, base, turn, WHITE);
            if let Some((cell, k)) = top {
                sprite(x, y, r, cell, turn, Color::new(1.0, 1.0, 1.0, k));
            }
        }
        if kept {
            self.pieces.lay(&view, game.world.size, px, woods::sun(&game.clock));
        }

        // Onto the window, lit and fogged.
        let span = ashenfort::probe::span("painted:   of it, handed to the card");
        set_default_camera();
        drop(span);
        let (Some(painting), Some(_)) = (painting, fog.texture()) else { return };
        // (Kept, the card adds the light: `LIGHT`, the same for the
        // painting and for the standing world's solid pixels over it.)
        let lights = |m: &Material| {
            m.set_uniform("kept", kept_at);
            m.set_uniform("by_card", if glow.is_some() { 1.0f32 } else { 0.0 });
            if let (Some(glow), Some(lit), Some((ambient, clouds))) = (&glow, &self.lit, self.by_card) {
                m.set_texture("glow", glow.clone());
                m.set_texture("noise", lit.noise.clone());
                m.set_texture("bayer", lit.bayer.clone());
                m.set_uniform("ambient", Vec3::from(ambient));
                // (The clouds' drift less whole turns of their noise - every 20
                // of it across, both its scales come round - but still past the
                // map, as the frame's: it counts toward nothing from either side.)
                let [dx, dy, edge, depth] = clouds.unwrap_or([0.0; 4]);
                let turn = (ashenfort::render::CLOUD_NOISE * 20) as f32;
                let near = |d: f32| if d.abs() < 2.0 * turn { d } else { d % turn + 2.0 * turn * d.signum() };
                m.set_uniform("view", vec4(ox as f32 - near(dx), oy as f32 - near(dy), fw as f32 * z, fh as f32 * z));
                m.set_uniform("map", vec3(ox as f32, oy as f32, game.world.size as f32));
                m.set_uniform("cloud", vec2(edge, depth));
                m.set_uniform("frame", vec2(fw as f32, fh as f32));
                m.set_uniform("shown", renderer.dim);
            }
            fog.set_on(m);
        };
        gl_use_material(&self.shade);
        self.shade.set_texture("painting", painting.texture);
        lights(&self.shade);
        draw_texture_ex(light, 0.0, 0.0, WHITE, whole.clone());
        if let Some(base) = ground.base.as_ref().filter(|_| glow.is_some()) {
            gl_use_material(&self.solid);
            lights(&self.solid);
            draw_texture_ex(base, 0.0, 0.0, WHITE, whole);
        }
        gl_use_default_material();
    }

    /// The pens' and pastures' animals, the horses and the carts
    /// (`Renderer::beasts`) and the
    /// villagers and plain skeletons (`Renderer::figures`) at the nearest
    /// view, over the frame - an animal one picture turned to where it goes;
    /// a figure put together of its
    /// parts, turned to its heading, its arms swinging as it walks and its
    /// tool swung by the frame figure's tables (`figure::swing`), eased from
    /// one frame into the next; lit by the light where it stands, as the
    /// painting under the frame is. After `draw` (its light).
    pub fn people(&self, cam: &Camera, frame: &Frame, renderer: &Renderer, px: f32, m: usize) {
        use ashenfort::render::figure::{self, Act, Head, Kit, Look};
        use std::f32::consts::{FRAC_PI_2, PI};
        let (fw, fh, px) = (frame.w / m, frame.h / m, px * m as f32);
        if self.by_card.is_none() && self.bytes.len() != fw * fh * 4 {
            return;
        }
        let (ox, oy) = cam.origin(fw, fh);
        let (ox, oy, z) = (ox as f32, oy as f32, cam.zoom as f32);
        // Screen units to a world pixel.
        let unit = px / z;
        let cell = |k: usize| Rect::new((k % 4) as f32 * PART, (k / 4) as f32 * PART, PART, PART);
        let whole = PART * PART_SCALE;
        // A wooden haft: the axe's.
        let haft = Rect::new(cell(AXE).x + 60.0, 40.0, 8.0, 76.0);
        // (Their alpha left whole: a shadow would make the screen see-through.)
        gl_use_material(&self.over);
        let tint = |c: [u8; 3], own: [f32; 3]| [0, 1, 2].map(|k| (c[k] as f32 / own[k]).min(1.0));
        // Draws `source` of the parts, `w` x `h` world pixels, its middle at
        // world (x, y), the top of the picture turned to `toward` (`flip`,
        // mirrored side to side).
        let part_with = |source: Rect, (x, y): (f32, f32), (w, h): (f32, f32), toward: f32, colour: Color, flip: bool| {
            let (sx, sy, w, h) = ((x - ox) * unit, (y - oy) * unit, w * unit, h * unit);
            let params = DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(source), rotation: toward + FRAC_PI_2, flip_x: flip, ..Default::default() };
            draw_texture_ex(&self.people, sx - w / 2.0, sy - h / 2.0, colour, params);
        };
        let part = |source: Rect, at: (f32, f32), size: (f32, f32), toward: f32, colour: Color| part_with(source, at, size, toward, colour, false);
        // The light where (x, y) stands; none well off the view.
        let light_at = |x: f32, y: f32| {
            let (lx, ly) = (((x - ox) / z) as i32, ((y - oy) / z) as i32);
            if lx < -8 || ly < -8 || lx > fw as i32 + 8 || ly > fh as i32 + 8 {
                return None;
            }
            let (lx, ly) = (lx.clamp(0, fw as i32 - 1) as usize, ly.clamp(0, fh as i32 - 1) as usize);
            // (Kept, the tiles' light there, and what the card adds: `lit`.)
            if let Some((ambient, clouds)) = self.by_card {
                let kept = &renderer.ground;
                if kept.frame != (fw, fh) {
                    return None;
                }
                let i = self.tiles.idx(kept, lx, ly) * 4;
                let (fx, fy) = (lx as f32 + 0.5, ly as f32 + 0.5);
                let glow = renderer.lamps.iter().map(|l| l.at(fx, fy)).sum::<f32>().min(1.2);
                let murk = ashenfort::render::light::murk(fx / fw as f32 * 2.0 - 1.0, fy / fh as f32 * 2.0 - 1.0).min(0.5);
                let shade = clouds.map_or(1.0, |c| ashenfort::render::cloud_shade(&renderer.noise, c, x, y));
                return Some([0, 1, 2].map(|k| (self.tiles.lit[i + k] as f32 / 255.0 * shade * (ambient[k] + ashenfort::render::light::WARM[k] * glow) * (1.0 - murk)).min(1.0)));
            }
            let i = (ly * fw + lx) * 4;
            Some([0, 1, 2].map(|k| self.bytes[i + k] as f32 / 255.0))
        };
        // The animals and the carts first, under anyone among them: a
        // shadow down and to the right, as a figure's, then the animal.
        for b in &renderer.beasts {
            let Some(light) = light_at(b.x, b.y) else { continue };
            let lit = Color::new(light[0], light[1], light[2], 1.0);
            let shade = Color::new(0.0, 0.0, 0.0, 0.3);
            // A rail's side: its picture's band laid end to end along it,
            // RAIL_THICK as thick as the frame's rail (each piece as long as
            // at its full thickness), each piece lit where it lies, over a
            // faint shadow.
            if b.kind == figure::RAIL {
                let (k, top, rows) = RAILS[(b.pick as usize).min(1)];
                let (len, thick) = (b.lift, b.scale * RAIL_THICK);
                let piece = b.scale * PART / rows;
                let (ax, ay) = (b.heading.cos(), b.heading.sin());
                let mut from = -len / 2.0;
                while from < len / 2.0 - 0.01 {
                    let l = piece.min(len / 2.0 - from);
                    let (x, y) = (b.x + ax * (from + l / 2.0), b.y + ay * (from + l / 2.0));
                    let c = cell(k);
                    let source = Rect::new(c.x, c.y + top, PART * l / piece, rows);
                    let light = light_at(x, y).unwrap_or(light);
                    part(source, (x + 0.3, y + 0.3), (l, thick), b.heading - FRAC_PI_2, Color::new(0.0, 0.0, 0.0, 0.25));
                    part(source, (x, y), (l, thick), b.heading - FRAC_PI_2, Color::new(light[0], light[1], light[2], 1.0));
                    from += l;
                }
                continue;
            }
            // A good lying out: its picture, `scale` world pixels across, a
            // sack, a heap or a crate's contents tinted to it. A thing by a
            // door the same, with no shadow: the frame's falls round it.
            if b.kind == figure::GOOD || b.kind == figure::THING {
                let (k, own) = match b.pick {
                    figure::GOOD_SACK => (SACK, Some(SACK_OWN)),
                    figure::GOOD_BARREL => (BARREL, None),
                    figure::GOOD_OPEN_CRATE => (OPEN_CRATE, None),
                    figure::GOOD_HEAP => (LOOSE, Some(LOOSE_OWN)),
                    figure::GOOD_PILE => (HEAP, Some(HEAP_OWN)),
                    figure::GOOD_LOGS => (LOGS, None),
                    figure::GOOD_STONE => (STONE, None),
                    figure::GOOD_FISH => (FISH, None),
                    figure::GOOD_MEAT => (MEAT, None),
                    figure::GOOD_HIDE => (HIDE_ROLL, None),
                    figure::GOOD_BREAD => (LOAVES, None),
                    figure::GOOD_IRON => (INGOTS, None),
                    figure::GOOD_BASKET => (BASKET, None),
                    figure::THING_BENCH => (BENCH, Some(BENCH_OWN)),
                    figure::THING_WASHING => (WASHING, None),
                    figure::THING_HAY => (HAY_BALE, None),
                    figure::THING_TROUGH => (TROUGH, None),
                    figure::THING_WOODPILE => (WOODPILE, None),
                    figure::THING_BLOCK => (BLOCK, None),
                    figure::THING_HIVE => (HIVE, None),
                    figure::THING_TABLE => (ALE_TABLE, Some(TABLE_OWN)),
                    figure::THING_SEAT => (LOG_SEAT, None),
                    figure::THING_RACK => (RACK, None),
                    figure::THING_ANVIL => (ANVIL, None),
                    figure::THING_MUSHROOM_RACKS => (MUSHROOM_RACKS, None),
                    figure::THING_KILN_WOOD => (KILN_WOOD, None),
                    figure::THING_KILN_MOUND => (KILN_MOUND, None),
                    figure::THING_TOOL_RACK => (TOOL_RACK, None),
                    figure::THING_GRINDSTONE => (GRINDSTONE, None),
                    figure::THING_MAIL_STAND => (MAIL_STAND, None),
                    _ => (CRATE, None),
                };
                let tinted = |own: [f32; 3]| {
                    let t = tint(b.load.unwrap_or([255; 3]), own);
                    Color::new(t[0] * light[0], t[1] * light[1], t[2] * light[2], 1.0)
                };
                let side = b.scale;
                let fall = if side < 2.0 { 0.25 } else { 0.5 };
                if b.kind == figure::GOOD {
                    part(cell(k), (b.x + fall, b.y + fall), (side, side), b.heading, shade);
                }
                part(cell(k), (b.x, b.y), (side, side), b.heading, own.map_or(lit, tinted));
                if b.pick == figure::GOOD_OPEN_CRATE {
                    // (Its goods heaped inside it, in their colour.)
                    part(cell(HEAP), (b.x, b.y), (side * 0.62, side * 0.62), b.heading + 0.4, tinted(HEAP_OWN));
                }
                continue;
            }
            // The dead's beasts, the boats and the animals about the houses:
            // each its picture over its shadow - a crow's shadow on the
            // ground under it as it flies; a giant's club from its right
            // hand, back over the shoulder at rest and over in an arc to lie
            // on the ground ahead as it strikes. A hen and a dog tinted to
            // their colours.
            if b.kind >= figure::HOUND {
                let (k, side) = match b.kind {
                    figure::GIANT => (GIANT, GIANT_SIDE),
                    figure::HOUND => (HOUND, HOUND_SIDE),
                    figure::BLOATED => (BLOATED, BLOATED_SIDE),
                    figure::CROW => (CROW + b.pick as usize, CROW_SIDE),
                    figure::BOAT => (BOAT + b.pick as usize, BOAT_SIDE),
                    figure::UPTURNED => (UPTURNED, BOAT_SIDE),
                    figure::NETS => (NETS, NETS_SIDE),
                    figure::HEN => (HEN, HEN_SIDE),
                    _ => (DOG + b.pick as usize, DOG_SIDE),
                };
                let side = side * b.scale;
                let own = match b.kind {
                    figure::HEN => Some(HEN_OWN),
                    figure::DOG => Some(DOG_OWN),
                    _ => None,
                };
                let lit = match own.zip(b.load) {
                    Some((own, c)) => {
                        let t = tint(c, own);
                        Color::new(t[0] * light[0], t[1] * light[1], t[2] * light[2], 1.0)
                    }
                    None => lit,
                };
                let fall = if b.kind == figure::GIANT { 1.2 } else if side < 4.0 { 0.35 } else { 0.6 };
                part(cell(k), (b.x + fall, b.y + fall), (side, side), b.heading, shade);
                part(cell(k), (b.x, b.y - b.lift), (side, side), b.heading, lit);
                if b.kind == figure::GIANT {
                    let (ax, ay) = (b.heading.cos(), b.heading.sin());
                    let angle = PI * b.club;
                    let (r, a) = (0.35 * angle.sin(), -angle.cos());
                    let d = r.hypot(a);
                    let (ux, uy) = ((r * -ay + a * ax) / d, (r * ax + a * ay) / d);
                    let (hx, hy) = (b.x - GIANT_HAND * ay, b.y + GIANT_HAND * ax);
                    let long = CLUB_LONG * PART / 116.0;
                    part(cell(CLUB), (hx + ux * CLUB_LONG / 2.0, hy + uy * CLUB_LONG / 2.0), (long, long), uy.atan2(ux), lit);
                }
                continue;
            }
            if b.kind >= figure::WAGON {
                // A cart, then what lies in its bed: logs, or a heap tinted to
                // the good - a horse cart's two, one ahead of the other.
                let (k, lit) = ((b.kind - figure::WAGON) as usize, Color::new(light[0], light[1], light[2], 1.0));
                let side = CART_SIDE[k];
                part(cell(CART + k), (b.x + 0.6, b.y + 0.6), (side, side), b.heading, Color::new(0.0, 0.0, 0.0, 0.3));
                part(cell(CART + k), (b.x, b.y), (side, side), b.heading, lit);
                let Some(c) = b.load else { continue };
                let horse_cart = b.kind == figure::WAGON;
                if c == figure::WOOD_LOAD {
                    part(cell(LOGS), (b.x, b.y), if horse_cart { (7.0, 9.9) } else { (5.4, 4.3) }, b.heading, lit);
                    continue;
                }
                let t = tint(c, HEAP_OWN);
                let colour = Color::new(t[0] * light[0], t[1] * light[1], t[2] * light[2], 1.0);
                let (ax, ay) = (b.heading.cos(), b.heading.sin());
                let (heaps, side): (&[(f32, f32)], f32) = if horse_cart { (&[(1.95, 0.0), (-1.95, PI)], 4.2) } else { (&[(0.0, 0.0)], 3.1) };
                for &(a, turn) in heaps {
                    part(cell(HEAP), (b.x + a * ax, b.y + a * ay), (side, side), b.heading + turn, colour);
                }
                continue;
            }
            let side = BEAST_SIDE[b.kind as usize] * b.scale;
            let k = BEAST + b.kind as usize * 2 + b.pick as usize;
            part(cell(k), (b.x + 0.6, b.y + 0.6), (side, side), b.heading, Color::new(0.0, 0.0, 0.0, 0.3));
            part(cell(k), (b.x, b.y), (side, side), b.heading, Color::new(light[0], light[1], light[2], 1.0));
            // A raider's horse in horse armour (`load`): mail on its chest
            // and over its croup, before and behind its rider (who covers
            // its back).
            if b.kind == figure::HORSE && b.load.is_some() {
                let (ax, ay) = (b.heading.cos(), b.heading.sin());
                for (a, turn) in [(0.24, 0.0), (-0.22, PI)] {
                    part(cell(MAIL), (b.x + a * side * ax, b.y + a * side * ay), (side * 0.42, side * 0.42), b.heading + turn, lit);
                }
            }
        }
        for p in &renderer.figures {
            let Some(light) = light_at(p.x, p.y) else { continue };
            let lit = |c: [f32; 3]| Color::new(c[0] * light[0], c[1] * light[1], c[2] * light[2], 1.0);
            let f = &p.fig;
            // In the figure's own terms: to its right, ahead.
            let (ax, ay) = (p.heading.cos(), p.heading.sin());
            let at = |r: f32, a: f32| (p.x - r * ay + a * ax, p.y + r * ax + a * ay);
            let toward = |r: f32, a: f32| (r * ax + a * ay).atan2(a * ax - r * ay);
            // Walking, a stride a frame: the arms swing in turn (the right
            // forward first, as the frame figure's) and the shoulders with them.
            let stride = if f.act == Act::Walk { ((f.step % 2) as f32 + p.t) * PI } else { 0.0 };
            let arm = if f.act == Act::Walk && f.load.is_none() { 0.7 * stride.cos() } else { 0.0 };
            let turn = if f.act == Act::Walk { 0.08 * stride.cos() } else { 0.0 };
            let bony = matches!(p.look, Look::Skeleton | Look::Armoured | Look::Necromancer);
            let (body, head, hand) = match p.look {
                Look::Villager => (BODY, HEAD, HAND),
                Look::Skeleton => (BONES, SKULL, BONY_HAND),
                Look::Armoured => (RUSTY_PLATE, RUSTY_HELM, BONY_HAND),
                Look::Necromancer => (ROBE, HOOD, BONY_HAND),
                Look::Soldier { head, armour } => (
                    match armour {
                        2 => MAIL,
                        1 => LEATHER,
                        _ => BODY,
                    },
                    match head {
                        Head::Hair => HEAD,
                        Head::Helm => HELM,
                        Head::Hood => HOOD,
                    },
                    HAND,
                ),
            };
            // Cloth and hair tinted toward the frame figure's colours; bone,
            // iron and leather as painted.
            let body_c = match body {
                BODY => tint(f.body, LINEN),
                ROBE => tint(f.body, ROBE_OWN),
                _ => [1.0; 3],
            };
            let head_c = match head {
                HEAD => tint(f.head, HAIR),
                HOOD => tint(f.head, HOOD_OWN),
                _ => [1.0; 3],
            };
            // A spear or a staff is held its own way (below), not swung.
            let long_arm = matches!(f.kit, Kit::Spear(_) | Kit::Staff);
            // The tool: this frame's swing, eased into the next's over the
            // frame's second half; the axe and the pick turned about the
            // hand all through the stroke instead (`figure::chop`).
            let tool = if f.act == Act::Chop {
                Some(figure::chop((f.step as f32 + p.t) / f.act.frames().0 as f32))
            } else {
                figure::swing(f.act, f.step).zip(figure::swing(f.act, f.step + 1)).map(|((r0, a0, l0), (r1, a1, l1))| {
                    let e = ((p.t - 0.5) * 2.0).clamp(0.0, 1.0);
                    let e = e * e * (3.0 - 2.0 * e);
                    let v0 = ((r0 * l0) as f32, (a0 * l0) as f32);
                    let v1 = ((r1 * l1) as f32, (a1 * l1) as f32);
                    (v0.0 + (v1.0 - v0.0) * e, v0.1 + (v1.1 - v0.1) * e)
                })
            }
            .filter(|_| !long_arm);
            // The right hand holds it; a sword's follows the blade round.
            let grip = match tool {
                Some((r, a)) if f.act == Act::Slash => {
                    let d = r.hypot(a).max(0.01);
                    (1.4 * r / d, 0.4 + 0.8 * (a / d).max(0.0))
                }
                _ if f.load.is_some() => (1.1, 1.1),
                _ => (1.6, 0.5 + arm),
            };
            let left = if f.load.is_some() { (-1.1, 1.1) } else { (-1.6, 0.5 - arm) };
            // A shadow down and to the right, as the frame figure's.
            let shade = Color::new(0.0, 0.0, 0.0, 0.3);
            let (x, y) = (p.x, p.y);
            part(cell(body), (x + 0.7, y + 0.7), (whole, whole), p.heading + turn, shade);
            part(cell(hand), at(left.0, left.1), (whole, whole), p.heading, lit([1.0; 3]));
            part(cell(hand), at(grip.0, grip.1), (whole, whole), p.heading, lit([1.0; 3]));
            part(cell(body), (x, y), (whole, whole), p.heading + turn, lit(body_c));
            if let Some(c) = f.load {
                // Logs as a bundle across the arms; a smith's bar across
                // them, dark and reddened; the others each its picture (the
                // far side ahead), else a sack in the colour of what is in it.
                let load = match c {
                    figure::WOOD_LOAD => None,
                    figure::BAR_LOAD => None,
                    figure::FOOD_LOAD => Some((BASKET, [1.0; 3])),
                    figure::MEAT_LOAD => Some((MEAT, [1.0; 3])),
                    figure::FISH_LOAD => Some((FISH, [1.0; 3])),
                    figure::LEATHER_LOAD => Some((HIDE_ROLL, [1.0; 3])),
                    figure::STONE_LOAD => Some((STONE, [1.0; 3])),
                    figure::BUCKET_LOAD => Some((BUCKET, [1.0; 3])),
                    figure::BUNDLE_LOAD => Some((BUNDLE, [1.0; 3])),
                    _ => Some((SACK, tint(c, SACK_OWN))),
                };
                match load {
                    // (Held out ahead of the hands, so the head hides little of it.)
                    Some((k, c)) => part(cell(k), at(0.0, 1.9), (whole * 0.5, whole * 0.5), p.heading, lit(c)),
                    None if c == figure::WOOD_LOAD => part(cell(LOGS), at(0.0, 1.4), (whole * 0.45, whole * 0.45), p.heading + FRAC_PI_2, lit([1.0; 3])),
                    None => part(haft, at(0.0, 1.9), (16.0 * PART_SCALE, 2.8), p.heading + FRAC_PI_2, lit([1.0, 0.78, 0.66])),
                }
            }
            // A shield on the left arm, ahead of it, its face tilted to the
            // front and out: the swordsman's red, the militia's of planks.
            let shield = match f.kit {
                Kit::Sword => Some(SHIELD),
                Kit::Spear(true) => Some(PLANK_SHIELD),
                _ => None,
            };
            if let Some(k) = shield {
                part(cell(k), at(left.0 - 0.3, left.1 + 0.6), (3.4, 1.5), p.heading - 0.35, lit([1.0; 3]));
            }
            part(cell(head), (x, y), (whole, whole), p.heading + turn * 0.5, lit(head_c));
            // A tool from the hand: the axe or the blade its own picture,
            // the hilt at the hand (each 110 of its pixels long, the grip at
            // 116); the rest a wooden haft. Seen end on, shorter.
            let blade = match f.act {
                Act::Chop => Some(if f.kit == Kit::Pick { PICK } else { AXE }),
                _ if f.act == Act::Slash || f.kit == Kit::Sword => Some(if bony { BLADE } else { SWORD }),
                Act::Hammer => Some(HAMMER),
                Act::Mow => Some(SCYTHE),
                Act::Saw => Some(SAW),
                Act::Stir => Some(PADDLE),
                Act::Scrape => Some(SCRAPER),
                Act::Whittle => Some(KNIFE),
                Act::Peel => Some(PEEL),
                Act::Pitch => Some(FORK),
                _ => None,
            };
            let held = tool.or((f.kit == Kit::Sword).then_some((0.0, 3.0)));
            if let Some((r, a)) = held.filter(|(r, a)| r.hypot(*a) > 0.05) {
                let d = r.hypot(a);
                let long = d * TOOL_PX;
                let (gx, gy) = at(grip.0, grip.1);
                let (ux, uy) = ((r * -ay + a * ax) / d, (r * ax + a * ay) / d);
                let aim = toward(r, a);
                match blade {
                    Some(k) => {
                        let sy = long / 110.0;
                        let reach = (116.0 - 64.0) * sy;
                        // (Chopping, the axe's edge leads round the turn:
                        // the picture's is on its other side.)
                        part_with(cell(k), (gx + ux * reach, gy + uy * reach), (whole, PART * sy), aim, lit([1.0; 3]), f.act == Act::Chop);
                    }
                    None => {
                        part(haft, (gx + ux * long / 2.0, gy + uy * long / 2.0), (8.0 * PART_SCALE, long), aim, lit([1.0; 3]));
                    }
                }
            }
            // A spear or a staff in the right hand, its head ahead and a
            // little out; thrust out in a fight (a mage's as it casts). Each
            // picture some 120 of its pixels long, drawn wider than the
            // whole so its shaft shows.
            if long_arm {
                let (k, long, behind) = if f.kit == Kit::Staff { (STAFF, 4.6, 1.2) } else { (SPEAR, 6.6, 2.2) };
                let out = if f.act == Act::Slash { 1.2 } else { 0.0 };
                let (r, a): (f32, f32) = (0.25, 1.0);
                let d = r.hypot(a);
                let (ux, uy) = ((r * -ay + a * ax) / d, (r * ax + a * ay) / d);
                let (gx, gy) = at(grip.0, grip.1);
                let mid = long / 2.0 - behind + out;
                part(cell(k), (gx + ux * mid, gy + uy * mid), (whole * 1.6, long * PART / 120.0), toward(r, a), lit([1.0; 3]));
                // The necromancer's light at the staff's head, unlit by the
                // world's: a light of its own.
                if p.look == Look::Necromancer {
                    let tip = long - behind + out;
                    let side = if f.act == Act::Slash { NECRO_FLARE } else { NECRO_GLOW };
                    let (sx, sy, w) = ((gx + ux * tip - ox) * unit, (gy + uy * tip - oy) * unit, side * unit);
                    let [r, g, b] = NECRO_LIGHT;
                    draw_texture_ex(&self.glow, sx - w / 2.0, sy - w / 2.0, Color::new(r, g, b, 0.9), DrawTextureParams { dest_size: Some(vec2(w, w)), ..Default::default() });
                    let w = 1.3 * unit;
                    draw_texture_ex(&self.glow, sx - w / 2.0, sy - w / 2.0, Color::new(0.85, 1.0, 0.85, 1.0), DrawTextureParams { dest_size: Some(vec2(w, w)), ..Default::default() });
                }
            }
            // A bow across the front, held at its grip in the left hand (the
            // picture's grip 27 of its pixels ahead of its middle); drawn, an
            // arrow on the string.
            if f.kit == Kit::Bow {
                const BOW_SIDE: f32 = 4.0;
                let (gr, ga) = (left.0 + 0.6, left.1 + 0.6);
                part(cell(BOW), at(gr, ga - 27.0 / PART * BOW_SIDE), (BOW_SIDE, BOW_SIDE), p.heading, lit([1.0; 3]));
                if f.act == Act::Shoot && f.step.is_multiple_of(2) {
                    part(haft, at(gr, ga - 0.4), (5.0 * PART_SCALE, 2.6), p.heading, lit([1.0; 3]));
                }
            }
        }
        gl_use_default_material();
    }

    /// What is drawn next goes over the painting with its alpha left whole
    /// (`OVER`), until `gl_use_default_material`.
    pub fn over(&self) {
        gl_use_material(&self.over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The land's shares and the veins as they were first worked out - each
    /// pixel's 3 x 3, each pixel's whole square - and as `shares` and
    /// `spread` work them out now, byte for byte the same.
    #[test]
    fn shares_and_veins_are_as_summed_pixel_by_pixel() {
        let (fw, fh) = (97, 61);
        // (Patches of one code, some pixels of others in them.)
        let pick = [0u8, 1, 2, 5, 7, 9, 14, 20, COAL, IRON];
        let codes: Vec<u8> = (0..fw * fh)
            .map(|i| {
                let (x, y) = ((i % fw) as u32, (i / fw) as u32);
                let h = hash2(x, y, 5);
                pick[if h % 7 == 0 { h as usize >> 8 } else { hash2(x / 13, y / 9, 6) as usize } % pick.len()]
            })
            .collect();
        for fade in [1, 3, 12] {
            let (mut out, mut veins) = (Default::default(), Veins::default());
            let shown = shares(&codes, fw, fh, fade, &mut out, &mut veins);
            let at = |x: isize, y: isize| codes[y.clamp(0, fh as isize - 1) as usize * fw + x.clamp(0, fw as isize - 1) as usize];
            for y in 0..fh as isize {
                for x in 0..fw as isize {
                    let mut sum = [0u32; LANDS * 4 + 1];
                    for (dx, dy, k) in [(0, 0, 4), (-1, 0, 2), (1, 0, 2), (0, -1, 2), (0, 1, 2), (-1, -1, 1), (1, -1, 1), (-1, 1, 1), (1, 1, 1)] {
                        let c = at(x + dx, y + dy);
                        sum[c as usize] += k;
                        sum[1] += k * (c == COAL || c == IRON) as u32;
                    }
                    let i = (y as usize * fw + x as usize) * 4;
                    for t in (0..ORES).filter(|t| (shown >> (1 + 4 * t)) & 15 != 0) {
                        let want: Vec<u8> = (0..4).map(|ch| (sum[1 + t * 4 + ch] * 255 / 16) as u8).collect();
                        assert_eq!(out[t][i..i + 4], want[..], "texture {t} at {x}, {y}");
                    }
                    let r = fade as isize;
                    let vein = |code: u8| {
                        let n: u32 = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).map(|(dx, dy)| (at(x + dx, y + dy) == code) as u32).sum();
                        (n * 255 / ((2 * r + 1) * (2 * r + 1)) as u32) as u8
                    };
                    assert_eq!(out[ORES][i..i + 4], [vein(COAL), vein(IRON), out[0][i], 255], "veins at {x}, {y}, reach {fade}");
                }
            }
        }
    }
    use ashenfort::config::{DAY_TICKS, YEAR_DAYS};

    /// The trees' looks at a day of the game (and a share of it): before,
    /// after, and how far each of a few trees has faded.
    fn looks(day: f32) -> (usize, usize, Vec<f32>) {
        let clock = Clock { tick: (day * DAY_TICKS as f32) as u64 };
        let (before, after, days) = turning(&clock);
        (before, after, (0..=8).map(|k| fade(days, k as f32 / 8.0)).collect())
    }

    /// A field's plants (`field_rows`) stand where their crop does, as
    /// grown as the pixel under each - ripe wheat on ripe wheat, a tuft of
    /// stubble on the reaped part, potatoes only if the farm grows them -
    /// none on bare ground, none on the land nearer a neighbour's barn; and
    /// the same field gives the same plants every time.
    #[test]
    fn a_fields_plants_stand_on_their_own_crop() {
        use ashenfort::world::{World, WHEAT};
        let mut w = World::blank(256);
        // Ripe wheat to the left, stubble in the middle, growing potatoes
        // to the right; nothing above row 100.
        for y in 100..180 {
            for x in 70..190 {
                w.set_field(x, y, if x < 110 { WHEAT * 8 + 7 } else if x < 150 { C_STUBBLE } else { POTATO * 8 + 4 });
            }
        }
        let pose = Pose { kind: Kind::Farm, span: 0, x: 128.5, y: 140.5, dx: 1.0, dy: 0.0, mirror: false };
        let farm = |second: Option<u8>, others: Vec<(f32, f32)>| Farm { pose, main: WHEAT, second, others, reach: 79.0 };
        // (Its furrows first, so many; then its plants.)
        let plants = |f: &Farm| -> Vec<((i32, i32), u8)> {
            let (sprites, furrows) = field_rows(&w, f);
            assert!(sprites[..furrows].iter().all(|s| s.cell.1 == FURROW_ROW) && sprites[furrows..].iter().all(|s| s.cell.1 != FURROW_ROW));
            sprites[furrows..].iter().map(|s| ((s.at.0 as i32, s.at.1 as i32), s.cell.1)).collect()
        };
        // (Potatoes it does not grow itself stand on its land too - a
        // neighbour's, on a strip that came to it: shown as what they are.)
        let alone = plants(&farm(None, Vec::new()));
        assert!(alone.len() > 400, "a field of plants: {}", alone.len());
        for &((x, y), row) in &alone {
            assert!((70..190).contains(&x) && (100..180).contains(&y), "a plant off the field at {x}, {y}");
            assert_eq!(row, if x < 110 { 2 } else if x < 150 { STUBBLE_ROW } else { POTATO * 3 + 1 }, "at {x}, {y}");
        }
        assert!(alone.iter().any(|&((x, _), _)| x >= 150), "the neighbour's potatoes on its land, shown");
        assert_eq!(alone, plants(&farm(None, Vec::new())), "the same every time");
        // With potatoes its second crop, those in rows of their own.
        let both = plants(&farm(Some(POTATO), Vec::new()));
        assert!(both.iter().any(|&((x, _), row)| x >= 150 && row == POTATO * 3 + 1));
        assert!(both.iter().all(|&((x, _), row)| (x >= 150) == (row == POTATO * 3 + 1)));
        // A neighbour's barn to the left: nothing on the land that is its
        // (`land::owns`: nearer its barn, by a line that wanders up to
        // BORDER_BEND either way).
        let (others, bend) = (vec![(68.5, 140.5)], ashenfort::config::BORDER_BEND as i32 + 1);
        let shared = plants(&farm(None, others.clone()));
        assert!(!shared.is_empty() && shared.iter().all(|&((x, _), _)| x >= 98 - bend), "plants on a neighbour's land");
        assert!(shared.iter().any(|&((x, _), _)| x < 110), "and plants up to the line");
    }

    #[test]
    fn trees_turn_within_half_a_day_of_each_seasons_start() {
        let year = YEAR_DAYS as f32;
        // A new game, at dawn on the first day of spring: green.
        let (before, after, _) = looks(0.25);
        assert_eq!((before, after), (0, 0));
        // Mid-winter: bare.
        let (before, _, w) = looks(year + 28.0);
        assert!(before == 2 && w.iter().all(|&w| w == 0.0));
        // Each season's start: none turned half a day before, all half a day after.
        for start in [16.0, 24.0, year] {
            let (b, a, w) = looks(year + start - 0.5);
            assert!(b != a && w.iter().all(|&w| w == 0.0), "before {start}");
            let (_, _, w) = looks(year + start + 0.5);
            assert!(w.iter().all(|&w| w == 1.0), "after {start}");
        }
    }
}
