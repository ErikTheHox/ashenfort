//! Night and firelight. Fires add warm light into a per-pixel buffer; the result
//! is cut into a few dithered bands so the glow reads as pixel art, then
//! multiplied into the picture together with the ambient light and a vignette.

use super::palette::Pal;
use rayon::prelude::*;
use super::{Camera, Frame, EMISSIVE};
use crate::rng::hash2;
use crate::sim::building::Kind;
use crate::sim::npc::{night_of, night_shift};
use crate::sim::npc::State;
use crate::sim::Game;

const BAYER: [f32; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
const WARM: [f32; 3] = [1.0, 0.62, 0.28];
const BANDS: f32 = 7.0;

/// Adds one light's falloff into the buffer. Position and radius in framebuffer pixels.
fn stamp(buf: &mut [f32], fw: usize, fh: usize, cx: f32, cy: f32, radius: f32, strength: f32) {
    let (x0, x1) = ((cx - radius).floor().max(0.0) as usize, ((cx + radius).ceil() as i32).clamp(0, fw as i32) as usize);
    let (y0, y1) = ((cy - radius).floor().max(0.0) as usize, ((cy + radius).ceil() as i32).clamp(0, fh as i32) as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = (dx * dx + dy * dy).sqrt() / radius;
            if d < 1.0 {
                buf[y * fw + x] += (1.0 - d) * (1.0 - d) * strength;
            }
        }
    }
}

pub fn light_pass(game: &Game, cam: &Camera, pal: &Pal, flicker: u32, buf: &mut Vec<f32>, frame: &mut Frame) {
    let (fw, fh) = (frame.w, frame.h);
    buf.clear();
    buf.resize(fw * fh, 0.0);
    let dark = 1.0 - pal.daylight;
    if dark > 0.03 {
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
            // A tavern's lanterns, along its front.
            if b.kind().is_inn() {
                let lanterns: &[(f32, f32)] = if b.kind() == Kind::Tavern { &crate::sim::building::TAVERN_LANTERNS } else { &crate::sim::building::ALEHOUSE_LANTERNS };
                for &(u, v) in lanterns {
                    let (lx, ly) = b.pose.world(u, b.kind().front() + v);
                    let (fx, fy) = cam.to_frame(fw, fh, lx, ly);
                    stamp(buf, fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, (20.0 / z).max(1.5), 0.85 * dark.powf(0.7));
                }
            }
            let (x, y, radius, strength) = match b.kind() {
                // A building on fire lights up everything around it.
                _ if b.burning > 0 => (b.pose.x, b.pose.y, 70.0 + b.kind().radius() * 2.0, 1.3),
                Kind::FirePit if b.heat > 0 => (b.pose.x, b.pose.y, 92.0, 1.15),
                // A camp fire burning, and the kitchen tent's pot fire.
                Kind::CampFire if b.heat > 0 => (b.pose.x, b.pose.y, 56.0, 1.0),
                Kind::FieldCamp => {
                    let (x, y) = b.pose.world(4.5, 0.0);
                    (x, y, 24.0, 0.7)
                }
                Kind::TownHall => (b.door.0 as f32, b.door.1 as f32, 48.0, 0.8),
                // The tavern is never dark.
                Kind::Tavern => (b.door.0 as f32, b.door.1 as f32, 44.0, 1.0),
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
                // Nothing to light on a cold fire, a well, a bridge or an empty house.
                Kind::FirePit | Kind::Well | Kind::Bridge | Kind::House | Kind::TownHouse => continue,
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
            stamp(buf, fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, strength * f * dark.powf(0.7));
            // Light spills out of an open door, a little way down the path.
            if !matches!(b.kind(), Kind::FirePit | Kind::Bakery | Kind::Smithy) {
                let (sx, sy) = (fx as f32 + 0.5 + b.pose.dx * 6.0 / z, fy as f32 + 0.5 + b.pose.dy * 6.0 / z);
                stamp(buf, fw, fh, sx, sy, r * 0.8, strength * f * dark.powf(0.7) * 0.7);
            }
        }
        // A forest fire's burning edge.
        for f in game.wildfires.iter().filter(|f| f.out == 0) {
            let (fx, fy) = cam.to_frame(fw, fh, f.x, f.y);
            let r = ((f.radius + 40.0) / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            stamp(buf, fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, 1.2 * dark.powf(0.7));
        }
        // A camp's fire on the road.
        for (i, c) in game.camps.iter().enumerate().filter(|(_, c)| c.people > 0) {
            let (fx, fy) = cam.to_frame(fw, fh, c.x, c.y);
            let r = (56.0 / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            let f = 0.86 + (hash2(i as u32 + 7919, flicker, 41) & 255) as f32 / 255.0 * 0.14;
            stamp(buf, fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, f * dark.powf(0.7));
        }
        // A necromancer's staff glows.
        for s in game.skeletons.iter().filter(|s| s.kind == crate::sim::dead::DeadKind::Necromancer) {
            let (fx, fy) = cam.to_frame(fw, fh, s.x, s.y - 5.0);
            let r = (if s.striking { 14.0 } else { 7.0 } / z).max(1.5);
            if (fx as f32) < -r || (fy as f32) < -r || fx as f32 > fw as f32 + r || fy as f32 > fh as f32 + r {
                continue;
            }
            stamp(buf, fw, fh, fx as f32 + 0.5, fy as f32 + 0.5, r, 0.8 * dark.powf(0.7));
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
                stamp(buf, fw, fh, fx as f32 + 0.5 + bx * back, fy as f32 + 0.5 + by * back, r * (1.0 - back / 30.0), strength * dark.powf(0.7));
            }
        }
    }

    let (hx, hy) = (fw as f32 / 2.0, fh as f32 / 2.0);
    // (Row by row on every core: a frame one screen pixel to a pixel is big.)
    frame.px.par_chunks_mut(fw).zip(buf.par_chunks(fw)).enumerate().for_each(|(y, (row, light))| {
        for (x, p) in row.iter_mut().enumerate() {
            if p[3] == EMISSIVE {
                p[3] = 255;
                continue;
            }
            let dither = BAYER[(y & 3) * 4 + (x & 3)] / 16.0;
            let glow = ((light[x].min(1.2) * BANDS + dither).floor() / BANDS).max(0.0);
            // Vignette: the corners fall away into murk.
            let (dx, dy) = ((x as f32 - hx) / hx, (y as f32 - hy) / hy);
            let edge = ((dx * dx + dy * dy - 0.55) * 0.32).max(0.0);
            let vignette = 1.0 - ((edge * 12.0 + dither).floor() / 12.0).min(0.5);
            for k in 0..3 {
                let m = (pal.ambient[k] + WARM[k] * glow) * vignette;
                p[k] = (p[k] as f32 * m).min(255.0) as u8;
            }
        }
    });
}
