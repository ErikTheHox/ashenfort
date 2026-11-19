//! Round badges over the world: a disc with a one-colour icon in the middle
//! and a ring round it that fills clockwise from the top - how far a site
//! pointed at is built, how long the trader has left to stay.

use super::*;

/// Radius of a badge, in the UI's finer pixels (one to a screen pixel).
const RADIUS: i32 = 26;
/// How thick its ring is.
const RING: i32 = 5;
/// The icon's bitmap pixels, in finer pixels.
const DOT: i32 = 3;

/// A hammer, its head up and to the right.
const HAMMER: [&str; 11] = [
    "......###..",
    ".....#####.",
    "....######.",
    "...#######.",
    "....#####..",
    "...###.##..",
    "..###......",
    ".###.......",
    "###........",
    "##.........",
    "...........",
];

/// The trader: a sack of coin, tied at the neck.
const SACK: [&str; 11] = [
    "...#...#...",
    "....###....",
    ".....#.....",
    "....###....",
    "...#####...",
    "..#######..",
    ".####.####.",
    ".###...###.",
    ".####.####.",
    "..#######..",
    "...........",
];

pub(super) enum Icon {
    Hammer,
    Sack,
}

impl Session {
    /// The badges of this frame on the UI layer (`fw` x `fh` the world's
    /// frame): the trader's while it comes and stays, and the site the mouse
    /// is on, if any.
    pub(super) fn draw_badges(&self, ui: &mut Frame, fw: usize, fh: usize, site: Option<u16>) {
        let (pw, ph) = (ui.pw() as i32, ui.ph() as i32);
        let at = |x: f32, y: f32| {
            let (fx, fy) = self.cam.to_frame(fw, fh, x, y);
            (fx * pw / fw.max(1) as i32, fy * ph / fh.max(1) as i32)
        };
        if let Some(c) = self.game.caravan.as_ref().filter(|c| !c.going) {
            // Over the camp once it has made it, else over the lead cart.
            let (place, left) = if c.camped() {
                let left = c.leaves.saturating_sub(self.game.clock.tick) as f32 / TRADER_STAY as f32;
                (Some((c.centre.0, c.centre.1 - c.radius - 10.0)), left)
            } else {
                ((0..c.pairs as usize).find_map(|j| c.cart_at(j)).map(|(x, y)| (x, y - 14.0)), 1.0)
            };
            if let Some((x, y)) = place {
                badge(ui, at(x, y), left, Icon::Sack, [240, 196, 70]);
            }
        }
        if let Some(b) = site.and_then(|i| self.game.buildings[i as usize].as_ref()).filter(|b| !b.built) {
            let built = b.progress as f32 / b.kind().build_work().max(1) as f32;
            badge(ui, at(b.pose.x, b.pose.y), built, Icon::Hammer, [120, 220, 120]);
        }
    }
}

/// A badge centred at (cx, cy) in finer pixels, its ring `filled` (0 to 1)
/// in `colour`.
pub(super) fn badge(ui: &mut Frame, (cx, cy): (i32, i32), filled: f32, icon: Icon, colour: [u8; 3]) {
    let (r, inner) = (RADIUS as f32, (RADIUS - RING) as f32);
    for dy in -RADIUS..=RADIUS {
        for dx in -RADIUS..=RADIUS {
            let (x, y) = (dx as f32 + 0.5, dy as f32 + 0.5);
            let d = x.hypot(y);
            let c = if d > r {
                continue;
            } else if d > inner {
                // Clockwise from the top, as a share of the whole way round.
                let turn = (x.atan2(-y) / std::f32::consts::TAU).rem_euclid(1.0);
                if turn < filled { [colour[0], colour[1], colour[2], 255] } else { [30, 24, 20, 200] }
            } else if d > inner - 1.5 {
                [16, 12, 10, 240]
            } else {
                [52, 40, 32, 230]
            };
            ui.paint_fine(cx + dx, cy + dy, c);
        }
    }
    let rows = match icon {
        Icon::Hammer => &HAMMER,
        Icon::Sack => &SACK,
    };
    let half = rows.len() as i32 * DOT / 2;
    for (j, row) in rows.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch != b'#' {
                continue;
            }
            for k in 0..DOT * DOT {
                ui.paint_fine(cx - half + i as i32 * DOT + k % DOT, cy - half + j as i32 * DOT + k / DOT, [236, 222, 186, 255]);
            }
        }
    }
}
