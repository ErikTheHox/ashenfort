//! The status overlay: while its key is held (R), the world is dimmed and
//! every building in trouble shows a sign over it - on fire, knocked down,
//! nobody working, full and waiting for carriers, short of a good (that
//! good's own icon), a household unhappy or cold. Pointing at a sign gives
//! the one line that explains it.

use super::*;
use crate::render::art::Sign;
use crate::sim::content::Mood;

/// What a sign shows: one of the overlay's own, or the good a building is
/// short of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trouble {
    Sign(Sign),
    Short(Cargo),
}

impl Session {
    /// A building's trouble, if it has one - the worst first - and the line
    /// that explains it.
    pub fn trouble(&self, i: u16, b: &Building) -> Option<(Trouble, String)> {
        let g = &self.game;
        let kind = b.kind();
        let sign = |s: Sign, line: &str| Some((Trouble::Sign(s), line.to_string()));
        let short = |c: Cargo, line: String| Some((Trouble::Short(c), line));
        if b.burning > 0 {
            return sign(Sign::Fire, "ON FIRE");
        }
        if b.broken {
            return sign(Sign::Damaged, "KNOCKED DOWN - WAITING TO BE RAISED AGAIN");
        }
        if !b.built {
            // A site with nothing to build with.
            return [(Cargo::Wood, kind.wood_cost(), g.wood), (Cargo::Stone, kind.stone_cost(), g.stone)]
                .into_iter()
                .find(|&(c, cost, have)| cost > 0 && have == 0 && b.goods[c as usize] == 0 && (c != Cargo::Wood || b.felled == 0))
                .and_then(|(c, ..)| short(c, format!("SITE WAITING FOR {}", c.name())));
        }
        if kind.is_home() {
            if b.residents == 0 {
                return None;
            }
            let pantry: u32 = Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum();
            if b.leaving {
                return sign(Sign::Unhappy, "UNHAPPY TOO LONG - PACKING UP TO LEAVE");
            }
            if pantry == 0 {
                return short(Cargo::Food, "NO FOOD IN THE HOUSE".to_string());
            }
            if b.dry {
                return short(Cargo::Water, "NO WATER".to_string());
            }
            if HEAT_BY_SEASON[g.clock.season()] > 0 && b.heat == 0 {
                return sign(Sign::Cold, "COLD - NO FIRE IN THE HEARTH");
            }
            if Mood::of(b.content) == Mood::Unhappy {
                let wants: Vec<&str> = b.wants().iter().map(|n| n.name()).collect();
                return Some((Trouble::Sign(Sign::Unhappy), format!("UNHAPPY - WANTS {}", wants.join(", "))));
            }
            return None;
        }
        let places = kind.jobs();
        if places > 0 && b.workers == 0 && b.wanted > 0 {
            return sign(Sign::NoWorkers, "NOBODY WORKS HERE");
        }
        if let Some((from, _, need, _, _)) = g.recipe_of(i)
            && need > 0
            && b.input < need
            && b.workers > 0
        {
            return short(from, format!("SHORT OF {}", from.name()));
        }
        if let Some((c, _)) = crate::sim::haul::supplies(b).into_iter().find(|&(c, _)| b.goods[c as usize] == 0) {
            return short(c, format!("OUT OF {}", c.name()));
        }
        if b.horses > 0 && !b.horsed {
            return short(Cargo::Hay, "HORSES NOT FED".to_string());
        }
        let full = (MINE_SLOTS * SLOT_UNITS) as u32;
        if !kind.is_store() && (b.made() as u32 >= full || g.held(b).iter().any(|&(_, n)| n as u32 >= full)) {
            return sign(Sign::Full, "FULL - WAITING FOR CARRIERS");
        }
        None
    }

    /// Every building in trouble, and its trouble.
    pub fn troubles(&self) -> Vec<(u16, Trouble, String)> {
        self.game.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().and_then(|b| self.trouble(i as u16, b)).map(|(t, line)| (i as u16, t, line))).collect()
    }

    /// The overlay drawn: each sign over its building on screen (`fw` x
    /// `fh` the world's frame, the signs in the UI's pixels); the line of
    /// the one the mouse is on, if any.
    pub(super) fn draw_troubles(&self, ui: &mut Frame, fw: usize, fh: usize, mouse: (i32, i32)) -> Option<String> {
        let half = art::SIGN_ICON / 2;
        let mut pointed = None;
        for (i, trouble, line) in self.troubles() {
            let Some(b) = self.game.buildings[i as usize].as_ref() else { continue };
            let (fx, fy) = self.cam.to_frame(fw, fh, b.pose.x, b.pose.y);
            let (x, y) = (fx * ui.w as i32 / fw.max(1) as i32 - half, fy * ui.h as i32 / fh.max(1) as i32 - half);
            if x < -art::SIGN_ICON || y < TOP_BAR || x > ui.w as i32 || y > ui.h as i32 {
                continue;
            }
            // On a badge, as the library's: ringed in red for a fire or a
            // building down, in gold for the rest.
            let urgent = matches!(trouble, Trouble::Sign(Sign::Fire | Sign::Damaged));
            art::sign_plate(ui, x - 2, y - 2, art::SIGN_ICON + 4, if urgent { art::pal::DANGER } else { art::pal::WARNING });
            match trouble {
                Trouble::Sign(s) => art::sign(ui, s, x, y),
                Trouble::Short(c) => art::goods_sign(ui, c as usize, x, y),
            }
            if (x..x + art::SIGN_ICON).contains(&mouse.0) && (y..y + art::SIGN_ICON).contains(&mouse.1) {
                pointed = Some(line);
            }
        }
        pointed
    }
}
