//! The clutter of a lived-in village, its animals and its grit, all only to
//! look at: marks on the ground about the buildings, woodpiles as full as
//! the hearth's store, carts standing at the stores, the stocks before the
//! hall; hens, dogs, cats and crows; and
//! what the village remembers - the shells of burned buildings, bones and
//! blood where someone fell. (Graves are stamped into the world.)

use super::palette::{Pal, Rgb};
use super::{figure, hand_cart, horse, sprite, wagon, Camera, Frame};
use crate::config::{DAY_TICKS, MASS_GRAVE_DIG, MASS_GRAVE_FILL, MASS_GRAVE_HOLDS, REMAINS_DAYS, RUIN_DAYS, SCORCH_DAYS};
use crate::rng::hash2;
use crate::sim::building::{Building, Kind, Pose, Shape, CART_YARD_ROWS, CART_YARD_U, GRAVE_PEN, MASS_GRAVE_HALF, RAIL_OUT};
use crate::sim::npc::{Cargo, State};
use crate::sim::Game;
use crate::world::*;
use std::f32::consts::TAU;

const MUD: &[Rgb] = &[[66, 54, 44], [58, 48, 40], [76, 62, 50]];
const STRAW: &[Rgb] = &[[200, 170, 90], [176, 146, 74], [92, 70, 44]];
const CHIPS: &[Rgb] = &[[204, 176, 126], [178, 148, 102], [150, 120, 80]];
const ASH: &[Rgb] = &[[96, 92, 88], [70, 66, 64], [122, 118, 112]];
const SOOT: &[Rgb] = &[[52, 48, 46], [40, 38, 38], [64, 60, 58]];
const COAL: &[Rgb] = &[[40, 38, 42], [56, 54, 58]];
const SPOIL: &[Rgb] = &[[140, 136, 128], [110, 106, 100]];
const RUST: &[Rgb] = &[[130, 80, 56], [104, 66, 48]];
const BLOOD: &[Rgb] = &[[96, 36, 30], [78, 30, 26]];
const FLOUR: &[Rgb] = &[[226, 220, 206], [208, 202, 188]];
const SCRAPS: &[Rgb] = &[[120, 150, 70], [176, 128, 74], [150, 62, 52], [92, 70, 44]];
const GUTS: &[Rgb] = &[[170, 180, 184], [120, 60, 50]];

/// The screen pixel of a world point, if it is in view (with a margin).
fn seen(cam: &Camera, frame: &Frame, x: f32, y: f32, margin: i32) -> Option<(i32, i32)> {
    let (fx, fy) = cam.to_frame(frame.w, frame.h, x, y);
    (fx >= -margin && fy >= -margin && fx < frame.w as i32 + margin && fy < frame.h as i32 + margin).then_some((fx, fy))
}

/// Open ground, with nothing on it: where marks show and animals go.
fn bare(w: &World, x: f32, y: f32) -> bool {
    w.inside(x as i32, y as i32) && {
        let i = w.idx(x as usize, y as usize);
        (w.cover[i] == C_NONE || w.cover[i] == C_PORCH) && w.canopy[i] == 0 && passable(w.ground[i])
    }
}

/// How wide a building is either side of its middle.
fn half_width(pose: &Pose) -> f32 {
    match pose.parts()[0].shape {
        Shape::Rect(hw, _) => hw,
        Shape::Disc(r) => r,
    }
}

/// What a building leaves on the ground about it: where (a middle in its own
/// terms, and from and to how far out), how much of it, and its colours.
fn marks(kind: Kind, front: f32) -> Option<((f32, f32), (f32, f32), u32, &'static [Rgb])> {
    Some(match kind {
        Kind::Well => ((0.0, 0.0), (4.0, 10.0), 60, MUD),
        Kind::Stable | Kind::Farm => ((0.0, front + 3.0), (2.0, 13.0), 45, STRAW),
        Kind::Logistics => ((0.0, front + RAIL_OUT - 2.0), (2.0, 16.0), 50, STRAW),
        Kind::Woodcutter => ((4.0, front + 2.0), (1.5, 8.0), 50, CHIPS),
        Kind::Carpenter => ((0.0, front + 3.0), (2.0, 12.0), 50, CHIPS),
        Kind::FirePit => ((0.0, 0.0), (12.5, 17.0), 40, ASH),
        Kind::Smithy => ((8.0, front + 2.0), (1.0, 10.0), 50, SOOT),
        Kind::CoalMine => ((0.0, front + 4.0), (2.0, 24.0), 90, COAL),
        Kind::Mine => ((0.0, front + 4.0), (2.0, 20.0), 60, SPOIL),
        Kind::IronMine => ((0.0, front + 4.0), (2.0, 20.0), 60, RUST),
        Kind::Hunter => ((-3.0, front + 2.0), (1.0, 6.0), 25, BLOOD),
        Kind::Tavern => ((0.0, front + 6.0), (2.0, 14.0), 30, STRAW),
        Kind::Alehouse => ((0.0, front + 4.0), (1.5, 8.0), 20, STRAW),
        Kind::Dock => ((0.0, front + 2.0), (1.0, 8.0), 20, GUTS),
        Kind::Market => ((0.0, front + 4.0), (2.0, 14.0), 40, SCRAPS),
        Kind::Mill | Kind::Bakery => ((0.0, front + 2.0), (1.0, 8.0), 25, FLOUR),
        _ => return None,
    })
}

/// Marks on the ground, woodpiles, carts standing at the stores, the
/// stocks; the shells of burned buildings; bones and blood.
/// What lies in a mass grave's pit, over its dark floor: earth not dug
/// out yet (from the gate end back, as it is dug the far end opens first);
/// the dead thrown in, bones in rows from the far end; earth shovelled back
/// over them, from the far end, once it is full.
fn mass_grave(frame: &mut Frame, cam: &Camera, b: &Building) {
    const EARTH: [Rgb; 2] = [[104, 80, 56], [90, 68, 48]];
    const BONE: [Rgb; 2] = [[224, 218, 200], [190, 184, 166]];
    let p = &b.pose;
    let (hu, hv) = (MASS_GRAVE_HALF.0 - 1.0, MASS_GRAVE_HALF.1 - 1.0);
    let len = 2.0 * hv;
    // How far from the far end (v = -2 MASS_GRAVE_HALF.1) the pit is open,
    // and how far the earth is back over it.
    let dug = len * b.pit_dug.min(MASS_GRAVE_DIG) as f32 / MASS_GRAVE_DIG as f32;
    let covered = len * b.pit_fill.min(MASS_GRAVE_FILL) as f32 / MASS_GRAVE_FILL as f32;
    let (fw, fh) = (frame.w, frame.h);
    let (cx, cy) = cam.to_frame(fw, fh, p.x, p.y);
    let r = ((2.0 * MASS_GRAVE_HALF.1 + 2.0) / cam.zoom as f32).ceil() as i32 + 1;
    if cx < -r || cy < -r || cx > fw as i32 + r || cy > fh as i32 + r {
        return;
    }
    for py in cy - r..=cy + r {
        for px in cx - r..=cx + r {
            let (wx, wy) = cam.to_world(fw, fh, px, py);
            let (u, v) = p.local(wx, wy);
            let from_far = v + 2.0 * MASS_GRAVE_HALF.1 - 1.0;
            if u.abs() >= hu || from_far < 0.0 || from_far >= len {
                continue;
            }
            let h = hash2(wx as u32, wy as u32, 0x6A) as usize;
            if from_far >= dug || from_far < covered {
                frame.put(px, py, EARTH[h % 2]);
                continue;
            }
            // The dead: three across, a row of them every 3 px, each a
            // skull and a few bones, the far rows first.
            let (col, row) = (((u + hu) / (2.0 * hu / 3.0)).floor() as i32, (from_far / 3.0).floor() as i32);
            let k = row * 3 + col;
            if k < b.pit_dead as i32 && k < MASS_GRAVE_HOLDS as i32 && (h % 3 != 0) {
                frame.put(px, py, BONE[(h / 3) % 2]);
            }
        }
    }
}

pub fn clutter_pass(game: &Game, cam: &Camera, pal: &Pal, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let w = &game.world;
    let day = game.clock.day();
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref() else { continue };
        let p = &b.pose;
        let reach = p.radius() + 30.0;
        if seen(cam, frame, p.x, p.y, (reach / cam.zoom as f32) as i32).is_none() {
            continue;
        }
        if b.built && b.kind() == Kind::MassGrave {
            mass_grave(frame, cam, b);
        }
        // A site being built: chips and offcuts all round it.
        let spec = if b.built { marks(b.kind(), p.front()) } else { Some(((0.0, 0.0), (p.radius() + 1.0, p.radius() + 7.0), 40, CHIPS)) };
        if let Some(((u0, v0), (r0, r1), count, colours)) = spec {
            for k in 0..count {
                let h = hash2(i as u32, k, 0x5A);
                let a = (h & 1023) as f32 / 1023.0 * TAU;
                let r = r0 + (r1 - r0) * (((h >> 10) & 1023) as f32 / 1023.0).sqrt();
                let (x, y) = p.world(u0 + a.cos() * r, v0 + a.sin() * r);
                if !bare(w, x, y) {
                    continue;
                }
                let Some((fx, fy)) = seen(cam, frame, x, y, 0) else { continue };
                // By a well after rain, the mud holds water.
                let colour = if b.kind() == Kind::Well && pal.wet > 0.2 && h >> 28 < 5 { pal.puddle } else { colours[(h >> 20) as usize % colours.len()] };
                frame.blend(fx, fy, colour, 110 + (h >> 24) % 80);
            }
        }
        if !b.built {
            continue;
        }
        // A home's woodpile is as full as its store of fuel; the rest of the
        // box stands empty.
        if b.kind().is_home() {
            let mut k = 0;
            p.woodbox(|x, y| {
                if k >= b.input as u32 {
                    if let Some((fx, fy)) = seen(cam, frame, x as f32, y as f32, 0) {
                        frame.put(fx, fy, if k % 4 == 0 || k % 4 == 3 { [96, 72, 48] } else { [64, 50, 38] });
                    }
                }
                k += 1;
            });
        }
        // Carts standing at the store that holds them, out of the way at
        // its sides: hand carts on one side, a horse cart on the other.
        // A logistics center's horse carts stand in its cart yard, a row
        // each, the horse in the shafts ahead.
        if b.kind() == Kind::Logistics {
            let across = p.dy.atan2(p.dx) + std::f32::consts::FRAC_PI_2;
            for (k, &v) in CART_YARD_ROWS.iter().enumerate().take(b.goods[Cargo::HorseCarts as usize] as usize) {
                let (x, y) = p.world(CART_YARD_U - 4.0 - (k % 2) as f32, v);
                sprite(frame, cam, x, y, across, 6.0, |u, v| wagon(u, v, false, None));
                let (hx, hy) = p.world(CART_YARD_U + 7.0 - (k % 2) as f32, v);
                horse(frame, cam, hx, hy, across, 9.0);
            }
        } else if b.kind().is_store() {
            let ahead = p.dy.atan2(p.dx);
            let hw = half_width(p);
            let hand = b.goods[Cargo::Carts as usize].min(2);
            let horse = b.goods[Cargo::HorseCarts as usize].min(1);
            for k in 0..hand {
                let (x, y) = p.world(hw + 5.0, p.front() - 3.0 - k as f32 * 7.0);
                if bare(w, x, y) && bare(w, x + 3.0, y) && bare(w, x - 3.0, y) {
                    sprite(frame, cam, x, y, ahead, 4.5, |u, v| hand_cart(u, v, false, None));
                }
            }
            if horse > 0 {
                let (x, y) = p.world(-hw - 6.0, p.front() - 6.0);
                if bare(w, x, y) && bare(w, x + 5.0, y) && bare(w, x - 5.0, y) {
                    sprite(frame, cam, x, y, ahead, 6.0, |u, v| wagon(u, v, false, None));
                }
            }
        }
        match b.kind() {
            // The stocks before the hall, and now and then someone in them.
            Kind::TownHall => {
                let (x, y) = p.world(-16.0, p.front() + 7.0);
                let Some((fx, fy)) = seen(cam, frame, x, y, 8) else { continue };
                if cam.zoom == 1 && hash2(day, 0, 0x5C) % 3 == 0 && pal.daylight > 0.5 {
                    figure::draw(frame, fx, fy - 2, &figure::Figure { face: 0, act: figure::Act::Stand, step: 0, head: [150, 120, 96], body: [96, 88, 76], load: None, lamp: false, kit: figure::Kit::None });
                }
                for dx in -3..=3 {
                    frame.put(fx + dx, fy, if dx.abs() == 3 { [70, 52, 36] } else { [112, 82, 52] });
                }
            }
            _ => {}
        }
    }
    // The shells of buildings burned down: charred ground, black beams
    // round the edge, fading as the weeks go by.
    for (k, &(pose, burned)) in game.ruins.iter().enumerate() {
        if seen(cam, frame, pose.x, pose.y, (pose.radius() / cam.zoom as f32) as i32 + 4).is_none() {
            continue;
        }
        let fade = 1.0 - (day - burned) as f32 / RUIN_DAYS as f32;
        let edge = half_width(&pose).min(pose.front()) - 1.5;
        pose.pixels(0.0, |x, y, u, v| {
            let i = w.idx(x as usize, y as usize);
            if w.cover[i] != C_NONE {
                return;
            }
            let h = hash2(x as u32, y as u32, 0x77 + k as u32);
            let Some((fx, fy)) = seen(cam, frame, x as f32, y as f32, 0) else { return };
            let rim = (u.abs() > half_width(&pose) - 1.5 || v.abs() > pose.front() - 1.5) && u.abs().max(v.abs()) > edge;
            if rim && h % 3 != 0 {
                frame.blend(fx, fy, [26, 22, 20], (230.0 * fade) as u32);
            } else if (h % 100) as f32 / 100.0 < 0.75 * fade {
                frame.blend(fx, fy, [44, 40, 38], (200.0 * fade) as u32);
            }
        });
    }
    // Forest fires: the ground they burned over charred, fading as the
    // weeks go by; while one burns, flames dance along its edge.
    let tick = game.clock.tick;
    for (k, f) in game.wildfires.iter().enumerate() {
        let r = f.radius.ceil() as i32;
        if seen(cam, frame, f.x, f.y, r / cam.zoom + 2).is_none() {
            continue;
        }
        let fade = if f.out == 0 { 1.0 } else { 1.0 - (tick - f.out) as f32 / (SCORCH_DAYS as f32 * DAY_TICKS as f32) };
        let beat = (tick / 4) as u32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                let (x, y) = (f.x as i32 + dx, f.y as i32 + dy);
                if d > f.radius || !w.inside(x, y) {
                    continue;
                }
                let i = w.idx(x as usize, y as usize);
                if w.canopy[i] != 0 || w.cover[i] != C_NONE || is_water(w.ground[i]) {
                    continue;
                }
                let Some((fx, fy)) = seen(cam, frame, x as f32, y as f32, 0) else { continue };
                let h = hash2(x as u32, y as u32, 0x64 + k as u32);
                if f.out == 0 && d > f.radius - 2.5 && hash2(x as u32, y as u32, beat) % 3 == 0 {
                    frame.glow(fx, fy, [[255, 214, 96], [244, 132, 44], [196, 62, 30]][(h % 3) as usize]);
                } else if (h % 100) as f32 / 100.0 < 0.85 * fade {
                    frame.blend(fx, fy, if h & 8 == 0 { [36, 32, 30] } else { [58, 52, 48] }, (190.0 * fade) as u32);
                }
            }
        }
    }
    // The dead, lying where they died till the gravedigger comes: wrapped
    // in a shroud, the head end darker, each lying its own way.
    for (k, d) in game.bodies.iter().enumerate() {
        if seen(cam, frame, d.x, d.y, 6).is_none() {
            continue;
        }
        let a = (hash2(k as u32, d.day, 0x63) & 1023) as f32 / 1023.0 * TAU;
        sprite(frame, cam, d.x, d.y, a, 3.5, |u, v| {
            if u.abs() > 2.6 || v.abs() > 1.1 {
                None
            } else if u > 1.6 {
                Some([150, 140, 122])
            } else {
                Some(if (u + 8.0).floor() as i32 % 2 == 0 { [206, 200, 184] } else { [188, 182, 166] })
            }
        });
    }
    // Logs left lying where a group felled trees to camp: a stack, a row of
    // three for every three, greying as they rot.
    for (k, l) in game.logs_lying.iter().enumerate() {
        let Some((fx, fy)) = seen(cam, frame, l.x, l.y, 8) else { continue };
        let rot = (day - l.day) as f32 / crate::config::LOGS_DAYS as f32;
        let tint = |c: [u8; 3]| super::palette::mix(c, [96, 92, 84], rot.min(1.0) * 0.7);
        for row in 0..(l.count as u32).div_ceil(3).min(4) as i32 {
            for col in 0..4 {
                let c = if col == 0 || col == 3 { [96, 70, 44] } else { [126, 92, 58] };
                frame.put(fx + col - 2 + (k as i32 & 1), fy + row - 1, tint(c));
            }
        }
    }
    // Felled trees lying where they fell till chopped up (`World::trunks`):
    // the trunk from its stump the way it fell, wider near the foot of a big
    // one, its broken crown at the far end - hidden under crowns standing.
    let w = &game.world;
    for &c in &w.trunks {
        let Some(t) = w.trunk(c as usize) else { continue };
        let len = (t.r() * 2.0).round() as i32;
        if seen(cam, frame, t.cx(), t.cy(), len + 4).is_none() {
            continue;
        }
        let (ux, uy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][t.fall as usize & 3];
        let bark = if t.species == 2 { [[88, 62, 42], [70, 50, 34]] } else { [[124, 92, 60], [96, 70, 46]] };
        let leaves = if t.species == 2 { [64, 90, 52] } else { [112, 124, 58] };
        let mut put = |x: i32, y: i32, colour: [u8; 3]| {
            if w.inside(x, y) {
                let i = w.idx(x as usize, y as usize);
                if w.canopy[i] == 0 && matches!(w.cover[i], C_NONE | C_STONES) {
                    let (fx, fy) = cam.to_frame(frame.w, frame.h, x as f32 + 0.5, y as f32 + 0.5);
                    frame.put(fx, fy, colour);
                }
            }
        };
        for k in 0..=len {
            let (x, y) = (t.x as i32 + ux * k, t.y as i32 + uy * k);
            put(x, y, bark[if k * 10 > len * 7 { 1 } else { 0 }]);
            if t.r() > 4.0 && k * 2 < len {
                put(x - uy, y + ux, bark[1]);
            }
        }
        // Its crown lying at the far end, as wide as it stood (since
        // 2026-11-20; a thin fan of twigs before): the side toward the light
        // paler, gaps where branches broke.
        let r = t.r();
        let (cx, cy) = (t.x as f32 + 0.5 + ux as f32 * (len as f32 + r * 0.4), t.y as f32 + 0.5 + uy as f32 * (len as f32 + r * 0.4));
        let shade = [leaves, [(leaves[0] as f32 * 0.72) as u8, (leaves[1] as f32 * 0.72) as u8, (leaves[2] as f32 * 0.72) as u8]];
        let ir = r.ceil() as i32;
        for dy in -ir..=ir {
            for dx in -ir..=ir {
                let d2 = (dx * dx + dy * dy) as f32;
                let (x, y) = ((cx + dx as f32).floor() as i32, (cy + dy as f32).floor() as i32);
                if d2 > r * r || hash2(x as u32, y as u32, 0x7C) % 7 == 0 {
                    continue;
                }
                put(x, y, shade[(dx + dy > 0 || d2 > r * r * 0.7) as usize]);
            }
        }
    }
    // The fallen dead, lying till a mass grave takes them: bones.
    for f in &game.foes {
        let Some((fx, fy)) = seen(cam, frame, f.x, f.y, 6) else { continue };
        for (dx, dy, c) in [(0, 0, [232, 228, 212]), (1, 0, [232, 228, 212]), (0, 1, [196, 190, 172]), (1, 1, [40, 36, 34]), (3, 1, [210, 204, 186]), (4, 2, [210, 204, 186]), (-2, 2, [210, 204, 186]), (-1, 3, [210, 204, 186])] {
            frame.put(fx + dx, fy + dy, c);
        }
    }
    // Bones of the dead, cut down; blood where the living fell, redder on snow.
    for (k, r) in game.remains.iter().enumerate() {
        let Some((fx, fy)) = seen(cam, frame, r.x, r.y, 6) else { continue };
        let fade = 1.0 - (day - r.day) as f32 / REMAINS_DAYS as f32;
        if r.bones {
            for (dx, dy, c) in [(0, 0, [232, 228, 212]), (1, 0, [232, 228, 212]), (0, 1, [196, 190, 172]), (1, 1, [40, 36, 34]), (3, 1, [210, 204, 186]), (4, 2, [210, 204, 186]), (-2, 2, [210, 204, 186]), (-1, 3, [210, 204, 186])] {
                frame.put(fx + dx, fy + dy, c);
            }
        } else {
            let snowy = pal.snow_ground > 40;
            for j in 0..9 {
                let h = hash2(k as u32, j, 0x5E);
                let colour = if snowy { [140, 28, 26] } else { BLOOD[(h >> 8) as usize % 2] };
                frame.blend(fx + (h & 7) as i32 - 3, fy + ((h >> 3) & 7) as i32 - 3, colour, (210.0 * fade) as u32);
            }
        }
    }
}

/// A crow, from above: wings out in a shallow V, beating as it flies, its
/// shadow on the ground below if it is aloft.
fn crow(frame: &mut Frame, fx: i32, fy: i32, flap: bool, lift: i32) {
    const BLACK: Rgb = [24, 22, 26];
    if lift > 0 {
        frame.blend(fx, fy, [0, 0, 0], 60);
        frame.blend(fx + 1, fy, [0, 0, 0], 40);
    }
    let (x, y) = (fx, fy - lift);
    frame.put(x, y, BLACK);
    if lift > 0 {
        let wing = if flap { 0 } else { -1 };
        frame.put(x - 1, y + wing, BLACK);
        frame.put(x + 1, y + wing, BLACK);
    } else {
        frame.put(x + 1, y, [44, 42, 48]);
    }
}

/// Which houses (by their place in `Game::buildings`) keep hens - a third -
/// and which a dog - a fifth.
fn house_animals(i: usize) -> (bool, bool) {
    let h = hash2(i as u32, 0, 0x60);
    (h % 3 == 0, h % 5 == 1)
}

/// Hens about the doors, dogs with the children or on the porch, cats'
/// eyes in the dark, and crows: on the stubble, and wheeling over the
/// graves and wherever someone fell.
pub fn critters_pass(game: &Game, cam: &Camera, pal: &Pal, time: f32, frame: &mut Frame) {
    if cam.zoom > 1 {
        return;
    }
    let w = &game.world;
    let day = pal.daylight > 0.5;
    let out = day && pal.rain < 0.3;
    // Where each house's children are at play, for its dog to follow.
    let mut child: std::collections::HashMap<u16, (f32, f32, f32, f32)> = std::collections::HashMap::new();
    for n in game.npcs.iter().filter(|n| n.state == State::Play && seen(cam, frame, n.x, n.y, 40).is_some()) {
        child.entry(n.home).or_insert((n.x, n.y, n.tx, n.ty));
    }
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b.as_ref().filter(|b| b.built && b.kind() == Kind::House && b.residents > 0) else { continue };
        let p = &b.pose;
        if seen(cam, frame, p.x, p.y, 40).is_none() {
            continue;
        }
        let h = hash2(i as u32, 0, 0x60);
        let (hens, dog) = house_animals(i);
        // Hens, pecking about before the house by day.
        if hens && out {
            for k in 0..4u32 {
                let beat = time / 3.0 + k as f32 * 0.37;
                let (hop, at) = (hash2(i as u32, k, beat as u32), beat.fract());
                let (u, v) = ((hop & 15) as f32 - 7.5, p.front() + 3.0 + ((hop >> 4) & 7) as f32);
                let (x, y) = p.world(u, v);
                if !bare(w, x, y) {
                    continue;
                }
                let Some((fx, fy)) = seen(cam, frame, x, y, 0) else { continue };
                let body = [[232, 228, 216], [150, 96, 54], [40, 36, 34]][(hash2(i as u32, k, 1) % 3) as usize];
                let ahead = if (hop >> 8) & 1 == 0 { 1 } else { -1 };
                // Head down to peck now and then, comb red.
                let peck = at > 0.5 && (time * 4.0) as u32 % 2 == 0;
                frame.blend(fx + 1, fy + 1, [0, 0, 0], 50);
                frame.put(fx, fy, body);
                frame.put(fx + ahead, fy + peck as i32, [196, 48, 40]);
            }
        }
        // A dog at every fifth house: at the heels of the children at play,
        // else lying on the porch.
        if dog {
            let coat = [[110, 80, 52], [40, 36, 34], [150, 140, 128], [176, 140, 96]][(h >> 8) as usize % 4];
            let (x, y, a, lying) = match child.get(&(i as u16)) {
                Some(&(cx, cy, tx, ty)) if day => {
                    let a = (ty - cy).atan2(tx - cx);
                    (cx - a.cos() * 3.0 + (time * 3.0).sin(), cy - a.sin() * 3.0, a, false)
                }
                _ => {
                    let (x, y) = p.world(3.0, p.front() + 3.0);
                    (x, y, p.dy.atan2(p.dx) + 1.2, true)
                }
            };
            if bare(w, x, y) {
                let wag = (time * 8.0) as i32 % 2 == 0;
                sprite(frame, cam, x, y, a, 3.5, |u, v| {
                    let v = v.abs();
                    if lying {
                        (u.abs() < 1.6 && v < 1.0).then_some(coat)
                    } else if u > 1.0 && u < 2.6 && v < 0.6 {
                        Some([coat[0] / 2, coat[1] / 2, coat[2] / 2])
                    } else if u.abs() <= 1.0 && v < 1.0 {
                        Some(coat)
                    } else if u < -1.0 && u > -2.6 && v < 0.6 && wag {
                        Some(coat)
                    } else {
                        None
                    }
                });
            }
        }
        // A cat at every seventh house: by night only its eyes, on the porch.
        if h % 7 == 2 && !day && hash2(i as u32, (time / 1.5) as u32, 0x61) % 6 != 0 {
            let (x, y) = p.world(-9.0, p.front() + 1.0);
            if let Some((fx, fy)) = seen(cam, frame, x, y, 0) {
                frame.glow(fx, fy, [190, 230, 90]);
                frame.glow(fx + 2, fy, [190, 230, 90]);
            }
        }
    }
    if !day {
        return;
    }
    // Crows on the stubble of the farms in autumn and winter: a flock pecking
    // in one place, lifting now and then and settling somewhere else.
    let season = game.clock.season();
    if season >= 2 {
        for (i, b) in game.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.built && b.kind() == Kind::Farm) else { continue };
            if seen(cam, frame, b.pose.x, b.pose.y, 80).is_none() {
                continue;
            }
            let beat = time / 14.0 + (i % 7) as f32 * 0.3;
            let spot = |epoch: u32| -> Option<(f32, f32)> {
                (0..12).map(|k| hash2(i as u32, epoch, k)).map(|h| (b.pose.x + ((h & 127) as f32 - 64.0) * 0.6, b.pose.y + (((h >> 7) & 127) as f32 - 64.0) * 0.6)).find(|&(x, y)| w.inside(x as i32, y as i32) && w.cover[w.idx(x as usize, y as usize)] == C_STUBBLE)
            };
            let (Some(from), Some(to)) = (spot(beat as u32 - 1), spot(beat as u32)) else { continue };
            let t = (beat.fract() * 10.0).min(1.0);
            for k in 0..7u32 {
                let h = hash2(i as u32, k, 0x62);
                let (ox, oy) = ((h & 15) as f32 - 7.5, ((h >> 4) & 15) as f32 - 7.5);
                let (x, y) = (from.0 + (to.0 - from.0) * t + ox, from.1 + (to.1 - from.1) * t + oy);
                if let Some((fx, fy)) = seen(cam, frame, x, y, 0) {
                    let aloft = t < 1.0;
                    crow(frame, fx, fy, (time * 6.0 + k as f32) as u32 % 2 == 0, if aloft { ((t * std::f32::consts::PI).sin() * 8.0) as i32 + 1 } else { 0 });
                }
            }
        }
    }
    // And wheeling high over the graveyard and where the dead
    // were fought.
    let mut over: Vec<(f32, f32)> = game.remains.iter().map(|r| (r.x, r.y)).collect();
    over.extend(game.bodies.iter().map(|b| (b.x, b.y)));
    // (Over one in four of the fallen dead: they may lie long.)
    over.extend(game.foes.iter().step_by(4).map(|b| (b.x, b.y)));
    over.extend(game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Graveyard).map(|b| b.pose.world(GRAVE_PEN.0, GRAVE_PEN.1)));
    for (k, &(x, y)) in over.iter().enumerate() {
        for j in 0..3u32 {
            let a = time * 0.5 + j as f32 * 2.1 + k as f32;
            let r = 10.0 + j as f32 * 3.0;
            if let Some((fx, fy)) = seen(cam, frame, x + a.cos() * r, y + a.sin() * r * 0.7, 0) {
                crow(frame, fx, fy, (time * 5.0 + j as f32) as u32 % 2 == 0, 12);
            }
        }
    }
}

/// An animal farm's pen and a graveyard's fenced ground staked out while
/// the site is built (the owner, 2026-11-23; before, nothing showed of it
/// till the fence went up): a stake every few pixels along the fence line
/// to come, twine between, open at the gate. Drawn at every zoom (the
/// twine alone, zoomed out further than 2), as the fence that replaces it is.
pub fn pen_stakes_pass(game: &Game, cam: &Camera, pal: &Pal, frame: &mut Frame) {
    let w = &game.world;
    let mut line = Vec::new();
    for b in game.buildings.iter().flatten().filter(|b| !b.built) {
        let p = &b.pose;
        // (A graveyard's corner posts are its fence; a farm's other timber
        // is its troughs and racks.)
        let posts = match b.kind() {
            Kind::SheepFarm | Kind::PigFarm | Kind::Stable => false,
            Kind::Graveyard => true,
            _ => continue,
        };
        if seen(cam, frame, p.x, p.y, (p.reach_all() / cam.zoom as f32) as i32 + 1).is_none() {
            continue;
        }
        line.clear();
        p.yard(|x, y, m| {
            if m == C_FENCE || (posts && m == M_FRAME) {
                line.push((x, y));
            }
        });
        line.sort_unstable();
        line.dedup();
        for &(x, y) in &line {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            if !bare(w, cx, cy) {
                continue;
            }
            let Some((fx, fy)) = seen(cam, frame, cx, cy, 0) else { continue };
            // (Every fourth pixel along the line, in the farm's own terms,
            // whichever way it faces; zoomed out further than 2, too close
            // together to tell apart: twine only.)
            let (u, v) = p.local(cx, cy);
            if cam.zoom <= 2 && (u.floor() as i32 + v.floor() as i32).rem_euclid(4) == 0 {
                // (Dark against the twine: the fence's posts' timber, in shade.)
                let [r, g, b] = pal.mat[M_FRAME as usize];
                frame.put(fx, fy, [(r as u32 * 3 / 5) as u8, (g as u32 * 3 / 5) as u8, (b as u32 * 3 / 5) as u8]);
            } else {
                frame.blend(fx, fy, [206, 194, 158], 110);
            }
        }
    }
}

/// What grows up round a company's camp that stays (`sim::camp`), only for
/// the look: a fence of stakes round it with a gap toward the post, a little
/// watchtower at each watch post, crates and barrels among the tents - and,
/// once it is left, each piece of it rotting away in its own time.
pub fn war_camp_pass(game: &Game, cam: &Camera, frame: &mut Frame) {
    if cam.zoom > 2 {
        return;
    }
    let w = &game.world;
    for c in &game.war_camps {
        let ((cx, cy), r) = (c.centre, c.ring);
        if seen(cam, frame, cx, cy, ((r + 8.0) / cam.zoom as f32) as i32).is_none() {
            continue;
        }
        let seed = hash2(cx as u32, cy as u32, 0xCA);
        // A piece is gone once the rot passes its own mark.
        let gone = |h: u32| (h & 1023) as f32 / 1023.0 < c.rot;
        let mut put = |x: f32, y: f32, colour: Rgb| {
            if bare(w, x, y)
                && let Some((fx, fy)) = seen(cam, frame, x, y, 0)
            {
                frame.put(fx, fy, colour);
            }
        };
        if c.fence {
            let steps = (r * TAU * 2.0) as u32;
            for k in 0..steps {
                let a = k as f32 / steps as f32 * TAU;
                let (dx, dy) = (a.cos(), a.sin());
                let (x, y) = (cx + dx * r, cy + dy * r);
                // (A gap toward the post.)
                if dx * c.gap.0 + dy * c.gap.1 > 0.85 || gone(hash2(x as u32, y as u32, seed)) {
                    continue;
                }
                put(x, y, if k % 4 < 2 { [112, 80, 50] } else { [146, 108, 66] });
            }
        }
        if c.towers {
            for (i, &((x, y), _)) in c.posts.iter().enumerate() {
                if gone(hash2(i as u32, seed, 0x70)) {
                    continue;
                }
                // Four posts, a platform of planks between.
                for dy in -2..=1 {
                    for dx in -2..=1 {
                        let corner = (dx == -2 || dx == 1) && (dy == -2 || dy == 1);
                        let colour = if corner { [70, 50, 32] } else if dy % 2 == 0 { [124, 92, 58] } else { [150, 112, 70] };
                        put(x + dx as f32, y + dy as f32, colour);
                    }
                }
            }
        }
        for k in 0..c.clutter as u32 {
            let h = hash2(k, seed, 0xC1);
            if gone(h >> 12) {
                continue;
            }
            let a = (h & 1023) as f32 / 1023.0 * TAU;
            let d = (r - 6.0) * (0.35 + 0.6 * ((h >> 10) & 255) as f32 / 255.0);
            let (x, y) = ((cx + a.cos() * d).floor(), (cy + a.sin() * d).floor());
            // A crate, or a barrel with its hoop.
            let (lit, dark) = if h >> 31 == 0 { ([136, 102, 62], [96, 70, 44]) } else { ([118, 82, 50], [74, 52, 34]) };
            for (dx, dy, colour) in [(0.0, 0.0, lit), (1.0, 0.0, lit), (0.0, 1.0, dark), (1.0, 1.0, dark)] {
                put(x + dx, y + dy, colour);
            }
        }
    }
}
