//! The clutter of a lived-in village, its animals and its grit, all only to
//! look at: marks on the ground about the buildings, woodpiles as full as
//! the hearth's store, carts standing at the stores, the stocks before the
//! hall; hens, dogs, cats and crows; and
//! what the village remembers - the shells of burned buildings, bones and
//! blood where someone fell. (Graves are stamped into the world.)

use super::palette::{Pal, Rgb};
use super::{cart, figure, sprite, Camera, Frame};
use crate::config::{DAY_TICKS, REMAINS_DAYS, RUIN_DAYS, SCORCH_DAYS, STAIN_DAYS, STAIN_SQUARE};
use crate::rng::hash2;
use crate::sim::building::{Kind, Pose, Shape, CART_YARD_ROWS, CART_YARD_U, RAIL_OUT};
use crate::sim::npc::{Cargo, State};
use crate::sim::Game;
use crate::world::*;
use std::f32::consts::TAU;

const STRAW: &[Rgb] = &[[200, 170, 90], [176, 146, 74], [92, 70, 44]];
const CHIPS: &[Rgb] = &[[204, 176, 126], [178, 148, 102], [150, 120, 80]];
const ASH: &[Rgb] = &[[96, 92, 88], [70, 66, 64], [122, 118, 112]];
const SOOT: &[Rgb] = &[[52, 48, 46], [40, 38, 38], [64, 60, 58]];
const COAL: &[Rgb] = &[[40, 38, 42], [56, 54, 58]];
const SPOIL: &[Rgb] = &[[140, 136, 128], [110, 106, 100]];
const RUST: &[Rgb] = &[[130, 80, 56], [104, 66, 48]];
const SULPHUR: &[Rgb] = &[[168, 148, 62], [130, 110, 52]];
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
        Shape::Disc(r) | Shape::Oct(r) => r,
    }
}

/// What a building leaves on the ground about it: where (a middle in its own
/// terms, and from and to how far out), how much of it, and its colours.
fn marks(kind: Kind, front: f32) -> Option<((f32, f32), (f32, f32), u32, &'static [Rgb])> {
    Some(match kind {
        Kind::Stable | Kind::Farm => ((0.0, front + 3.0), (2.0, 13.0), 45, STRAW),
        Kind::Logistics => ((0.0, front + RAIL_OUT - 2.0), (2.0, 16.0), 50, STRAW),
        Kind::Woodcutter => ((4.0, front + 2.0), (1.5, 8.0), 50, CHIPS),
        Kind::Carpenter => ((0.0, front + 3.0), (2.0, 12.0), 50, CHIPS),
        Kind::FirePit => ((0.0, 0.0), (12.5, 17.0), 40, ASH),
        Kind::Smithy => ((8.0, front + 2.0), (1.0, 10.0), 50, SOOT),
        Kind::CoalMine => ((0.0, front + 4.0), (2.0, 24.0), 90, COAL),
        Kind::Mine => ((0.0, front + 4.0), (2.0, 20.0), 60, SPOIL),
        Kind::IronMine => ((0.0, front + 4.0), (2.0, 20.0), 60, RUST),
        Kind::SulphurMine => ((0.0, front + 4.0), (2.0, 20.0), 60, SULPHUR),
        Kind::CrystalMine => ((0.0, front + 4.0), (2.0, 20.0), 60, SPOIL),
        Kind::Hunter => ((-3.0, front + 2.0), (1.0, 6.0), 25, BLOOD),
        Kind::Alehouse => ((0.0, front + 4.0), (1.5, 8.0), 20, STRAW),
        Kind::Dock => ((0.0, front + 2.0), (1.0, 8.0), 20, GUTS),
        Kind::Market => ((0.0, front + 4.0), (2.0, 14.0), 40, SCRAPS),
        Kind::Mill | Kind::Bakery => ((0.0, front + 2.0), (1.0, 8.0), 25, FLOUR),
        _ => return None,
    })
}

/// Marks on the ground, woodpiles, carts standing at the stores, the
/// stocks; the shells of burned buildings; bones and blood.
/// (Painted, the felled trees and the logs lying are the painting's:
/// `painted::Painted::draw`.)
pub fn clutter_pass(game: &Game, cam: &Camera, pal: &Pal, painted: bool, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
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
                let colour = colours[(h >> 20) as usize % colours.len()];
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
        // each, their shafts empty: its horses stand at its rail
        // (`render::horses_pass`; the owner, 2026-11-29 - a horse in every
        // cart's shafts showed horses that were not there).
        if b.kind() == Kind::Logistics {
            let across = p.dy.atan2(p.dx) + std::f32::consts::FRAC_PI_2;
            for (k, &v) in CART_YARD_ROWS.iter().enumerate().take(b.goods[Cargo::HorseCarts as usize] as usize) {
                let (x, y) = p.world(CART_YARD_U - 4.0 - (k % 2) as f32, v);
                cart(frame, cam, beasts.as_deref_mut(), (x, y, across), figure::WAGON, None);
            }
        } else if b.kind().is_store() {
            let ahead = p.dy.atan2(p.dx);
            let hw = half_width(p);
            let hand = b.goods[Cargo::Carts as usize].min(2);
            let horse = b.goods[Cargo::HorseCarts as usize].min(1);
            for k in 0..hand {
                let (x, y) = p.world(hw + 5.0, p.front() - 3.0 - k as f32 * 7.0);
                if bare(w, x, y) && bare(w, x + 3.0, y) && bare(w, x - 3.0, y) {
                    cart(frame, cam, beasts.as_deref_mut(), (x, y, ahead), figure::HAND_CART, None);
                }
            }
            if horse > 0 {
                let (x, y) = p.world(-hw - 6.0, p.front() - 6.0);
                if bare(w, x, y) && bare(w, x + 5.0, y) && bare(w, x - 5.0, y) {
                    cart(frame, cam, beasts.as_deref_mut(), (x, y, ahead), figure::WAGON, None);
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
    // The dead, lying a day where they died: wrapped in a shroud, the head
    // end darker, each lying its own way.
    for (k, d) in game.bodies.iter().enumerate() {
        if seen(cam, frame, d.x, d.y, 6).is_none() {
            continue;
        }
        let a = (hash2(k as u32, d.at as u32, 0x63) & 1023) as f32 / 1023.0 * TAU;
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
    for (k, l) in game.logs_lying.iter().enumerate().filter(|_| !painted) {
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
    for &c in w.trunks.iter().filter(|_| !painted) {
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
    // Where the dead fell the ground is black (a play tester, 2026-11-29:
    // "make the ground black, darker"): each stained square mottled dark,
    // fading over STAIN_DAYS - on open ground only.
    let sq = STAIN_SQUARE as i32;
    for &(sx, sy, since) in &game.stains {
        let (x0, y0) = (sx as i32 * sq, sy as i32 * sq);
        if seen(cam, frame, (x0 + sq / 2) as f32, (y0 + sq / 2) as f32, sq / cam.zoom + 2).is_none() {
            continue;
        }
        let fade = 1.0 - (day.saturating_sub(since)) as f32 / STAIN_DAYS as f32;
        // (A blotch round the square's middle, thick there and thinning
        // out past its edges into the next: no square shows.)
        for j in 0..96u32 {
            let h = hash2(sx as u32, sy as u32, 0x57A1 + j);
            let off = |a: u32, b: u32| ((a % 29 + b % 29) as i32 - 28) / 2;
            let (x, y) = (x0 + sq / 2 + off(h, h >> 5), y0 + sq / 2 + off(h >> 10, h >> 15));
            if bare(w, x as f32, y as f32) {
                let (fx, fy) = cam.to_frame(frame.w, frame.h, x as f32, y as f32);
                frame.blend(fx, fy, [[22, 19, 18], [34, 30, 28]][(h >> 20) as usize % 2], (200.0 * fade) as u32);
            }
        }
    }
    // The fallen dead, lying a day: bones.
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

/// The crows of the fields and over the fallen, painted: the dead's crow
/// (`figure::CROW`, 8 world pixels across) drawn some 3.5 across, as the
/// frame's three pixels' wingspan.
const CROW_SCALE: f32 = 0.45;

/// Which houses (by their place in `Game::buildings`) keep hens - a third -
/// and which a dog - a fifth.
fn house_animals(i: usize) -> (bool, bool) {
    let h = hash2(i as u32, 0, 0x60);
    (h % 3 == 0, h % 5 == 1)
}

/// Hens about the doors, dogs with the children or on the porch, cats'
/// eyes in the dark, and crows: on the stubble, and wheeling over the
/// graves and wherever someone fell.
pub fn critters_pass(game: &Game, cam: &Camera, pal: &Pal, time: f32, mut beasts: Option<&mut Vec<figure::Beast>>, frame: &mut Frame) {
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
                // (Painted, a hen's picture tinted to her colour, ducking a
                // little forward to peck: `figure::HEN`, 2026-12-07.)
                if let Some(out) = beasts.as_deref_mut() {
                    let x = x + ahead as f32 * if peck { 0.4 } else { 0.0 };
                    out.push(figure::Beast { x, y, heading: if ahead > 0 { 0.0 } else { std::f32::consts::PI }, kind: figure::HEN, pick: 0, scale: 1.0, load: Some(body), lift: 0.0, club: 0.0 });
                    continue;
                }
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
            if let Some(out) = beasts.as_deref_mut().filter(|_| bare(w, x, y)) {
                // (Painted, standing or curled up asleep, tinted to its coat.)
                out.push(figure::Beast { x, y, heading: a, kind: figure::DOG, pick: lying as u8, scale: if lying { 0.85 } else { 1.0 }, load: Some(coat), lift: 0.0, club: 0.0 });
            } else if bare(w, x, y) {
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
                    let flap = (time * 6.0 + k as f32) as u32 % 2 == 0;
                    let lift = if aloft { ((t * std::f32::consts::PI).sin() * 8.0) as i32 + 1 } else { 0 };
                    // (Painted, the dead's crow drawn small: its wings out
                    // and beating aloft, folded on the ground; flying on
                    // toward where they settle, else each its own way.)
                    match beasts.as_deref_mut() {
                        Some(out) => {
                            let heading = if aloft { (to.1 - from.1).atan2(to.0 - from.0) } else { (h >> 8) as f32 };
                            out.push(figure::Beast { x, y, heading, kind: figure::CROW, pick: (!aloft || !flap) as u8, scale: CROW_SCALE, load: None, lift: lift as f32, club: 0.0 });
                        }
                        None => crow(frame, fx, fy, flap, lift),
                    }
                }
            }
        }
    }
    // And wheeling high over where the dead lie and were fought.
    let mut over: Vec<(f32, f32)> = game.remains.iter().map(|r| (r.x, r.y)).collect();
    over.extend(game.bodies.iter().map(|b| (b.x, b.y)));
    // (Over one in four of the fallen dead: they may lie long.)
    over.extend(game.foes.iter().step_by(4).map(|b| (b.x, b.y)));
    for (k, &(x, y)) in over.iter().enumerate() {
        for j in 0..3u32 {
            let a = time * 0.5 + j as f32 * 2.1 + k as f32;
            let r = 10.0 + j as f32 * 3.0;
            let (cx, cy) = (x + a.cos() * r, y + a.sin() * r * 0.7);
            if let Some((fx, fy)) = seen(cam, frame, cx, cy, 0) {
                let flap = (time * 5.0 + j as f32) as u32 % 2 == 0;
                match beasts.as_deref_mut() {
                    // (Flying round the circle: along it.)
                    Some(out) => out.push(figure::Beast { x: cx, y: cy, heading: (a.cos() * 0.7).atan2(-a.sin()), kind: figure::CROW, pick: !flap as u8, scale: CROW_SCALE, load: None, lift: 12.0, club: 0.0 }),
                    None => crow(frame, fx, fy, flap, 12),
                }
            }
        }
    }
}

/// An animal farm's pen staked out while the site is built (the
/// owner, 2026-11-23; before, nothing showed of it till the fence went up):
/// a stake every few pixels along the fence line to come, twine between,
/// open at the gate. Drawn at every zoom (the twine alone, zoomed out
/// further than 2), as the fence that replaces it is.
pub fn pen_stakes_pass(game: &Game, cam: &Camera, pal: &Pal, frame: &mut Frame) {
    let w = &game.world;
    let mut line = Vec::new();
    for b in game.buildings.iter().flatten().filter(|b| !b.built) {
        let p = &b.pose;
        // (A farm's other timber is its troughs and racks.)
        if !matches!(b.kind(), Kind::SheepFarm | Kind::PigFarm | Kind::Stable) {
            continue;
        }
        if seen(cam, frame, p.x, p.y, (p.reach_all() / cam.zoom as f32) as i32 + 1).is_none() {
            continue;
        }
        line.clear();
        p.yard(|x, y, m| {
            if m == C_FENCE {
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

/// A site staked out (the owner, 2026-12-06: a building going up had no
/// edge to see, least of all painted - bare earth among bare earth): a cord
/// round its footprint, a pixel outside it, dashed, and a stake at every
/// corner, from the day it is marked out till it stands. On bare ground
/// only - nothing over a neighbour's wall, or in water. Zoomed out further
/// than 2 the cord alone, unbroken (as a pen's twine). Not what is laid in
/// lengths (walls, moats), a bridge, a stack or a camp's pieces. Painted
/// (`smooth`), the cord and the stakes are the window's, drawn smooth along
/// the footprint however it is turned (the owner, 2026-12-08: "borders of
/// buildings are still low poly ... when it being build / placed"): the
/// cord CORD_WIDE world pixels thick, a stake STAKE_SIDE across.
pub fn site_stakes_pass(game: &Game, cam: &Camera, pal: &Pal, mut smooth: Option<&mut super::Smooth>, frame: &mut Frame) {
    const CORD: [u8; 3] = [226, 214, 176];
    const CORD_WIDE: f32 = 0.4;
    const STAKE_SIDE: f32 = 0.9;
    let w = &game.world;
    let near = cam.zoom <= 2;
    let [r, g, b] = pal.mat[M_FRAME as usize];
    let stake = [(r as u32 * 3 / 5) as u8, (g as u32 * 3 / 5) as u8, (b as u32 * 3 / 5) as u8];
    for site in game.buildings.iter().flatten().filter(|b| !b.built) {
        let p = &site.pose;
        if p.kind.laid() || matches!(p.kind, Kind::Bridge | Kind::Stack | Kind::Tent | Kind::CampFire | Kind::FieldCamp | Kind::WoodPile) {
            continue;
        }
        if seen(cam, frame, p.x, p.y, ((p.radius() + 3.0) / cam.zoom as f32) as i32 + 1).is_none() {
            continue;
        }
        // (Painted: the frame's place of a world point, and a colour in the
        // light of the hour, as the frame's own are lit.)
        let (ox, oy) = cam.origin(frame.w, frame.h);
        let z = cam.zoom as f32;
        let place = |(u, v): (f32, f32)| {
            let (x, y) = p.world(u, v);
            ((x - ox as f32) / z, (y - oy as f32) / z)
        };
        let lit = |c: [u8; 3]| [0, 1, 2].map(|k| (c[k] as f32 * pal.ambient[k]).min(255.0) as u8);
        if let Some(smooth) = smooth.as_deref_mut() {
            // The cord: the footprint's edge grown by half a pixel, where
            // the frame's lies; near, dashed as there.
            let parts = p.parts();
            let (cord, strength) = (lit(CORD), if near { 200 } else { 150 });
            crate::render::smooth_shape(p.radius() + 2.0, 0.25 * z, |u, v| parts.iter().any(|q| q.holds(u, v, 0.5)), |_| {}, |a, b| {
                let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let (x, y) = p.world(mid.0, mid.1);
                if !bare(w, x, y) || (near && (mid.0.floor() as i32 + mid.1.floor() as i32).rem_euclid(3) == 2) {
                    return;
                }
                let (a, b) = (place(a), place(b));
                smooth.edges.push(([a.0, a.1, b.0, b.1], cord, strength, CORD_WIDE / z));
            });
        } else {
            // The cord: the outermost pixels of the footprint grown by one.
            p.pixels(1.0, |x, y, u, v| {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let edge = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|d| !p.contains(cx + d.0, cy + d.1, 1.0));
            if !edge || !bare(w, cx, cy) || (near && (u.floor() as i32 + v.floor() as i32).rem_euclid(3) == 2) {
                return;
            }
            if let Some((fx, fy)) = seen(cam, frame, cx, cy, 0) {
                frame.blend(fx, fy, CORD, if near { 200 } else { 150 });
            }
            });
        }
        if !near {
            continue;
        }
        // The stakes: at the corners of its outline - a part's corner no
        // other part holds; round a tower's, eight.
        let parts = p.parts();
        let mut at = |u: f32, v: f32| {
            let (x, y) = p.world(u, v);
            if !bare(w, x, y) {
                return;
            }
            if let Some(smooth) = smooth.as_deref_mut() {
                // (A small square, turned with the building.)
                let h = STAKE_SIDE / 2.0;
                let [a, b, c, d] = [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(du, dv)| place((u + du, v + dv)));
                let colour = lit(stake);
                smooth.fills.push(([a.0, a.1, b.0, b.1, c.0, c.1], colour, 256));
                smooth.fills.push(([a.0, a.1, c.0, c.1, d.0, d.1], colour, 256));
            } else if let Some((fx, fy)) = seen(cam, frame, x, y, 0) {
                frame.put(fx, fy, stake);
            }
        };
        for (k, part) in parts.iter().enumerate() {
            match part.shape {
                Shape::Rect(hw, hd) => {
                    for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let (u, v) = (part.u + su * (hw + 1.0), part.v + sv * (hd + 1.0));
                        if !parts.iter().enumerate().any(|(j, other)| j != k && other.holds(u, v, 0.5)) {
                            at(u, v);
                        }
                    }
                }
                Shape::Disc(r) | Shape::Oct(r) => {
                    for (cu, cv) in [(1.0, 0.0), (0.7071, 0.7071), (0.0, 1.0), (-0.7071, 0.7071), (-1.0, 0.0), (-0.7071, -0.7071), (0.0, -1.0), (0.7071, -0.7071)] {
                        at(part.u + cu * (r + 1.0), part.v + cv * (r + 1.0));
                    }
                }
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
