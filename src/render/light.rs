//! Night and firelight. Fires add warm light to the pixels they reach, added
//! up a row of the frame at a time (`Lamp::shine`); the result
//! is cut into a few dithered bands so the glow reads as pixel art, then
//! multiplied into the picture together with the ambient light and a vignette.

use super::palette::Pal;
use rayon::prelude::*;
use super::{rows_at_once, Camera, Frame, EMISSIVE, MARK};
use crate::rng::hash2;
use crate::sim::building::Kind;
use crate::sim::npc::{night_of, night_shift};
use crate::sim::npc::State;
use crate::sim::Game;

pub const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
/// Firelight's colour.
pub const WARM: [f32; 3] = [1.0, 0.62, 0.28];
const BANDS: f32 = 7.0;

/// One light: its middle and radius in framebuffer pixels, its strength,
/// and the box of pixels it can reach (x0, x1, y0, y1).
pub struct Lamp {
    pub at: (f32, f32),
    pub radius: f32,
    pub strength: f32,
    reach: (usize, usize, usize, usize),
}

impl Lamp {
    fn new(fw: usize, fh: usize, cx: f32, cy: f32, radius: f32, strength: f32) -> Lamp {
        let (x0, x1) = ((cx - radius).floor().max(0.0) as usize, ((cx + radius).ceil() as i32).clamp(0, fw as i32) as usize);
        let (y0, y1) = ((cy - radius).floor().max(0.0) as usize, ((cy + radius).ceil() as i32).clamp(0, fh as i32) as usize);
        Lamp { at: (cx, cy), radius, strength, reach: (x0, x1, y0, y1) }
    }

    /// Its light at (x, y) of the frame.
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let d = ((x - self.at.0).powi(2) + (y - self.at.1).powi(2)).sqrt() / self.radius;
        if d < 1.0 { (1.0 - d) * (1.0 - d) * self.strength } else { 0.0 }
    }

    /// Adds the light's falloff into row `y` of the frame's firelight.
    fn shine(&self, y: usize, row: &mut [f32]) {
        let ((cx, cy), (x0, x1, y0, y1)) = (self.at, self.reach);
        if y < y0 || y >= y1 {
            return;
        }
        for (x, glow) in row.iter_mut().enumerate().take(x1).skip(x0) {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = (dx * dx + dy * dy).sqrt() / self.radius;
            if d < 1.0 {
                *glow += (1.0 - d) * (1.0 - d) * self.strength;
            }
        }
    }
}

/// The light of one pixel is one of `GLOWS` steps of firelight and one of
/// `MURKS` of the vignette: what each makes of a channel's 256 values.
const GLOWS: usize = 10;
const MURKS: usize = 7;

/// The lights in a frame of `fw` x `fh` pixels, in the order they are lit:
/// none by day. (`light_pass` adds them up for the frame; the window's
/// painting has the graphics card add them up, `painted::glow`.)
pub fn lamps(game: &Game, cam: &Camera, pal: &Pal, flicker: u32, (fw, fh): (usize, usize)) -> Vec<Lamp> {
    let dark = 1.0 - pal.daylight;
    // (By day there is no firelight to add up.)
    let lit = dark > 0.03;
    // The lights, in the order they are lit: each row of the frame adds
    // up those that reach it, on its own core.
    let mut lamps: Vec<Lamp> = Vec::new();
    if lit {
        let z = cam.zoom as f32;
        let t = game.clock.day_frac();
        let (rise, set) = game.clock.sun();
        // A lived-in house always shows some light at night: bright while its
        // people are up, a low glow once they have gone to bed. Each house
        // keeps its own hours, and the more live there the brighter it is.
        let glow = |i: usize, residents: u8| {
            let own = (hash2(i as u32, 0, 43) & 255) as f32 / 255.0;
            let up = t > set - 0.12 && t < set + 0.12 + own * 0.16 || (t > rise - 0.03 - own * 0.07 && t < rise + 0.06);
            (0.22 + residents as f32 * 0.11) * if up { 1.0 } else { 0.4 }
        };
        // Who is at home, house by house: a house lights up as its people
        // come in, so the town's windows come on one by one.
        let mut home = vec![0u8; game.buildings.len()];
        for n in game.npcs.iter().filter(|n| matches!(n.state, State::Home | State::Porch)) {
            if let Some(count) = home.get_mut(n.home as usize) {
                *count = count.saturating_add(1);
            }
        }
        // And a workplace's lamp burns only while someone is at work there.
        let mut busy = vec![false; game.buildings.len()];
        for n in game.npcs.iter().filter(|n| matches!(n.state, State::Work | State::Rest)) {
            if let Some(lit) = busy.get_mut(n.job as usize) {
                *lit = true;
            }
        }
        for (i, b) in game.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built) else { continue };
            // An alehouse's lanterns, along its front and its free side.
            if b.kind().is_inn() {
                for (u, v) in b.pose.alehouse_yard().1 {
                    let (lx, ly) = b.pose.world(u, v);
                    let (fx, fy) = cam.to_frame(fw, fh, lx, ly);
                    lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, (20.0 / z).max(1.5), 0.85 * dark.powf(0.7)));
                }
            }
            // A bridge's four lanterns, on the tall posts at its ends.
            if b.kind() == Kind::Bridge {
                let r = (18.0 / z).max(1.5);
                for (lx, ly) in b.pose.bridge_lanterns() {
                    let (fx, fy) = cam.to_frame(fw, fh, lx, ly);
                    if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                        continue;
                    }
                    lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, 0.8 * dark.powf(0.7)));
                }
                continue;
            }
            let (x, y, radius, strength) = match b.kind() {
                // A building on fire lights up everything around it.
                _ if b.burning > 0 => (b.pose.x, b.pose.y, 70.0 + b.kind().radius() * 2.0, 1.3),
                Kind::FirePit if b.heat > 0 => (b.pose.x, b.pose.y, 92.0, 1.15),
                // A camp fire burning, and the kitchen tent's pot fire.
                Kind::CampFire if b.heat > 0 => (b.pose.x, b.pose.y, 56.0, 1.0),
                // A charcoal kiln burning: a dull glow through its vents.
                Kind::CharcoalBurner if b.kiln > 0 => {
                    let (x, y) = b.pose.world(0.0, -17.0);
                    (x, y, 22.0, 0.45)
                }
                Kind::FieldCamp => {
                    let (x, y) = b.pose.world(4.5, 0.0);
                    (x, y, 24.0, 0.7)
                }
                Kind::TownHall => (b.door.0 as f32, b.door.1 as f32, 48.0, 0.8),
                Kind::Alehouse => (b.door.0 as f32, b.door.1 as f32, 30.0, 0.9),
                // A baker's oven burns through the night.
                Kind::Bakery => {
                    let (x, y) = b.pose.chimney_point().unwrap_or((b.pose.x, b.pose.y));
                    (x, y, 28.0, 0.7)
                }
                // A forge glows through the night, on its own side of the
                // workshop (mirrored with it); and a smelter's furnace.
                Kind::Smithy | Kind::Weaponsmith | Kind::Smelter => {
                    let (x, y) = b.pose.chimney_point().unwrap_or((b.pose.x, b.pose.y));
                    (x, y, 28.0, 0.8)
                }
                k if k.is_home() && home[i] > 0 => (b.door.0 as f32, b.door.1 as f32, 26.0, glow(i, home[i])),
                // Nothing to light on a cold fire, a well or an empty house.
                Kind::FirePit | Kind::House | Kind::TownHouse => continue,
                // Any other door shows a lamp while someone is at work inside.
                _ if busy[i] => (b.door.0 as f32, b.door.1 as f32, 24.0, 0.55),
                _ => continue,
            };
            let (fx, fy) = cam.to_frame(fw, fh, x, y);
            let r = (radius / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            // Each fire flickers on its own.
            let f = 0.86 + (hash2(i as u32, flicker, 41) & 255) as f32 / 255.0 * 0.14;
            lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, strength * f * dark.powf(0.7)));
            // Light spills out of an open door, a little way down the path.
            if !matches!(b.kind(), Kind::FirePit | Kind::Bakery | Kind::Smithy | Kind::CharcoalBurner) {
                let (sx, sy) = (fx as f32 + 0.5 + b.pose.dx * 6.0 / z, fy as f32 + 0.5 + b.pose.dy * 6.0 / z);
                lamps.push(Lamp::new(fw, fh, sx, sy, r * 0.8, strength * f * dark.powf(0.7) * 0.7));
            }
        }
        // A fire shell's burst and its wave of fire.
        for b in game.blasts.iter().filter(|b| b.ring(game.clock.tick).is_some()) {
            let (fx, fy) = cam.to_frame(fw, fh, b.x, b.y);
            let r = ((crate::config::CANNON_FIRE + 50.0) / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, 1.4 * dark.powf(0.7)));
        }
        // A forest fire's burning edge.
        for f in game.wildfires.iter().filter(|f| f.out == 0) {
            let (fx, fy) = cam.to_frame(fw, fh, f.x, f.y);
            let r = ((f.radius + 40.0) / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, 1.2 * dark.powf(0.7)));
        }
        // A camp's fire on the road.
        for (i, c) in game.camps.iter().enumerate().filter(|(_, c)| c.people > 0) {
            let (fx, fy) = cam.to_frame(fw, fh, c.x, c.y);
            let r = (56.0 / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            let f = 0.86 + (hash2(i as u32 + 7919, flicker, 41) & 255) as f32 / 255.0 * 0.14;
            lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, f * dark.powf(0.7)));
        }
        // A necromancer's staff glows.
        for s in game.dead_seen().chain(game.lairs_known().flat_map(|l| &l.asleep)).filter(|s| s.kind == crate::sim::dead::DeadKind::Necromancer) {
            let (fx, fy) = cam.to_frame(fw, fh, s.x, s.y - 5.0);
            let r = (if s.striking { 14.0 } else { 7.0 } / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, 0.8 * dark.powf(0.7)));
        }
        // Guards on the night shift carry lamps: brightest on the walker, the
        // light falling off along the way behind them.
        let night = night_of(&game.clock);
        for n in game.npcs.iter().filter(|n| game.hall == Some(n.job) && night_shift(n, night) && n.visible()) {
            let (fx, fy) = cam.to_frame(fw, fh, n.x, n.y);
            let r = (15.0 / z).max(1.5);
            if (fx as f32) < -3.0 * r || (fy as f32) < -3.0 * r || (fx as f32) > fw as f32 + 3.0 * r || (fy as f32) > fh as f32 + 3.0 * r {
                continue;
            }
            // Which way they are going: toward the next point on their way.
            let (tx, ty) = n.path.get(n.next).copied().unwrap_or((n.x, n.y));
            let d = ((tx - n.x).powi(2) + (ty - n.y).powi(2)).sqrt().max(0.001);
            let (bx, by) = ((n.x - tx) / d / z, (n.y - ty) / d / z);
            for (back, strength) in [(0.0, 0.9), (6.0, 0.45), (12.0, 0.22)] {
                lamps.push(Lamp::new(fw, fh, fx as f32 + 0.5 + bx * back, fy as f32 + 0.5 + by * back, r * (1.0 - back / 30.0), strength * dark.powf(0.7)));
            }
        }
    }
    lamps
}

/// The murk a frame's corners fall away into (the vignette), at (dx, dy)
/// from its middle, each -1 to 1 edge to edge: how much darker, of 1.
pub fn murk(dx: f32, dy: f32) -> f32 {
    ((dx * dx + dy * dy - 0.55) * 0.32).max(0.0)
}

pub fn light_pass(game: &Game, cam: &Camera, pal: &Pal, lamps: &[Lamp], frame: &mut Frame) {
    let (fw, fh) = (frame.w, frame.h);
    let lit = 1.0 - pal.daylight > 0.03;
    // What a step of firelight and a step of murk make of each value a
    // channel can have, worked out once: a pixel is then three look-ups.
    let glows = if lit { GLOWS } else { 1 };
    let mut shades = vec![[[0u8; 256]; 3]; glows * MURKS];
    for (i, shade) in shades.iter_mut().enumerate() {
        let glow = (i / MURKS) as f32 / BANDS;
        let vignette = 1.0 - ((i % MURKS) as f32 / 12.0).min(0.5);
        for k in 0..3 {
            let m = (pal.ambient[k] + WARM[k] * glow) * vignette;
            for (v, out) in shade[k].iter_mut().enumerate() {
                *out = (v as f32 * m).min(255.0) as u8;
            }
        }
    }
    let (hx, hy) = (fw as f32 / 2.0, fh as f32 / 2.0);
    // The dark beyond the map's edges (`Beyond`): where nothing was drawn on
    // it and no lamp reaches, its lit grain copied in, not worked out. (What
    // is lit there pixel by pixel is lit the same way: by no corner's murk.)
    let (xs, ys) = super::on_map(cam, game.world.size, fw, fh);
    let dark = super::Beyond::get();
    let dark_lit = dark.lit(&shades[0]);
    let row = |y: usize, px: &mut [[u8; 4]], mut under: Option<&mut [[u8; 4]]>, light: &mut [f32], marks: Option<&[u8]>| {
        if marks.is_some_and(|marks| marks.iter().all(|&m| m == 0)) {
            return;
        }
        light.fill(0.0);
        for lamp in lamps {
            lamp.shine(y, light);
        }
        let light = &*light;
        let dy = (y as f32 - hy) / hy;
        let one = |x: usize, p: &mut [u8; 4], q: Option<&mut [u8; 4]>, beyond: bool| {
            if p[3] == EMISSIVE {
                p[3] = 255;
                return;
            }
            // Vignette: the corners fall away into murk.
            let dx = (x as f32 - hx) / hx;
            let edge = if beyond { 0.0 } else { murk(dx, dy) };
            // A hole onto the painted world (`Frame::hollow`): the light
            // falling there, smooth - it is the painting that is lit, not
            // pixels to be cut into bands. So too the light kept under
            // smoke blended onto a hole (`Frame::under`).
            let hole = |q: &mut [u8; 4]| {
                let glow = light.get(x).map_or(0.0, |l| l.min(1.2));
                for k in 0..3 {
                    q[k] = (q[k] as f32 * (pal.ambient[k] + WARM[k] * glow) * (1.0 - edge.min(0.5))).min(255.0) as u8;
                }
            };
            if p[3] == 0 {
                hole(p);
                return;
            }
            if let Some(q) = q.filter(|q| q[3] != 0) {
                hole(q);
            }
            let dither = BAYER[(y & 3) * 4 + (x & 3)] / 16.0;
            // (Neither sum is below 0: cut short, they are rounded down.)
            let glow = light.get(x).map_or(0, |l| (l.min(1.2) * BANDS + dither) as usize);
            let murk = ((edge * 12.0 + dither) as usize).min(MURKS - 1);
            let shade = &shades[glow * MURKS + murk];
            for k in 0..3 {
                p[k] = shade[k][p[k] as usize];
            }
        };
        // A tracked frame (kept, clear but for what moves): what is drawn on
        // it, in the squares drawn on.
        if let Some(marks) = marks {
            for k in (0..marks.len()).filter(|&k| marks[k] != 0) {
                for x in k * MARK..((k + 1) * MARK).min(px.len()) {
                    if px[x][3] != 0 {
                        one(x, &mut px[x], None, !(ys.contains(&y) && xs.contains(&x)));
                    }
                }
            }
            return;
        }
        let xs = if ys.contains(&y) { xs.clone() } else { 0..0 };
        for (from, to) in [(0, xs.start), (xs.end, px.len())] {
            let mut x = from;
            while x < to {
                let plain = dark.run(x, y, to - x);
                let n = plain.len();
                if px[x..x + n] == *plain && light.get(x..x + n).map_or(true, |l| l.iter().all(|&l| l == 0.0)) {
                    px[x..x + n].copy_from_slice(dark_lit.run(x, y, n));
                } else {
                    for i in x..x + n {
                        one(i, &mut px[i], under.as_deref_mut().map(|u| &mut u[i]), true);
                    }
                }
                x += n;
            }
        }
        for x in xs {
            one(x, &mut px[x], under.as_deref_mut().map(|u| &mut u[x]), false);
        }
    };
    // (Row by row on every core, each with a row of firelight of its own
    // - none by day: a frame one screen pixel to a pixel is big.)
    let new_light = || vec![0.0f32; if lit { fw } else { 0 }];
    if !frame.marks.is_empty() {
        let (across, marks) = (frame.squares().0, &frame.marks);
        frame.px.par_chunks_mut(fw).enumerate().with_min_len(rows_at_once(fw)).for_each_init(new_light, |light, (y, px)| row(y, px, None, light, Some(&marks[(y / MARK) * across..][..across])));
    } else if frame.under.is_empty() {
        frame.px.par_chunks_mut(fw).enumerate().with_min_len(rows_at_once(fw)).for_each_init(new_light, |light, (y, px)| row(y, px, None, light, None));
    } else {
        frame.px.par_chunks_mut(fw).zip(frame.under.par_chunks_mut(fw)).enumerate().with_min_len(rows_at_once(fw)).for_each_init(new_light, |light, (y, (px, under))| row(y, px, Some(under), light, None));
    }
}
