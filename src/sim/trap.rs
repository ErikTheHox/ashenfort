//! The traps (the owner, 2026-12-04; traps-plan.md): stakes and powder mines.
//! The dead do not see them: their ways go over them as over plain ground
//! (`nav::dead_cost`), and nothing of them is torn at. Nor do they harm the
//! town's own, who only go slowly there.

use super::building::{Kind, NONE};
use super::dead::DeadKind;
use super::Game;
use crate::config::*;
use crate::world::is_trap;

impl Game {
    /// On a trap's ground?
    pub(super) fn trap_at(&self, x: f32, y: f32) -> bool {
        self.world.inside(x as i32, y as i32) && is_trap(self.world.cover[self.world.idx(x as usize, y as usize)])
    }

    /// The dead on the traps. One stepping onto stakes takes a wound, and
    /// wears the section down; worn through, builders raise it again as a
    /// wall's (`breach`). Enough of them by a powder mine set it off, and its
    /// blast those within it, one after another (the owner, 2026-12-04).
    pub(super) fn spring_traps(&mut self) {
        for k in 0..self.skeletons.len() {
            let s = &self.skeletons[k];
            let (x, y, giant) = (s.x, s.y, s.kind == DeadKind::Giant);
            if s.hp == 0 || s.kind.flies() || !self.trap_at(x, y) || self.trap_at(x - s.step.0, y - s.step.1) {
                continue;
            }
            let Some(b) = self.building_at(x, y) else { continue };
            let Some(Some(stakes)) = self.buildings.get_mut(b as usize) else { continue };
            if stakes.kind() != Kind::Stakes || stakes.progress == 0 {
                continue;
            }
            let wound = Kind::Stakes.build_work() / STAKES_WOUNDS;
            stakes.progress = stakes.progress.saturating_sub(if giant { STAKES_TRAMPLE * wound } else { wound });
            let worn = stakes.progress == 0;
            self.strike_dead(k, 1, NONE);
            if worn {
                self.breach(b);
            }
        }
        let tick = self.clock.tick;
        if !tick.is_multiple_of(MINE_LOOK) {
            return;
        }
        // (The mines gone off at the last look: a blast of no tower's.)
        let lit: Vec<_> = self.blasts.iter().filter(|b| b.from == NONE && b.tick + MINE_LOOK >= tick).map(|b| (b.x, b.y)).collect();
        if self.skeletons.is_empty() && lit.is_empty() {
            return;
        }
        let mines: Vec<_> = self.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::PowderMine).map(|b| b.pose).collect();
        for mine in mines {
            let on = self.skeletons.iter().filter(|s| s.hp > 0 && !s.kind.flies() && (s.x - mine.x).hypot(s.y - mine.y) < CANNON_BLAST).count();
            let caught = lit.iter().any(|&(x, y)| (x - mine.x).hypot(y - mine.y) < CANNON_BLAST);
            if (caught || on as u32 >= CANNON_WORTH) && self.bulldoze(mine.x, mine.y).is_ok() {
                self.blast(mine.x, mine.y, 0.0, NONE);
                // (Dug in anew once the dead have gone: `settle`.)
                self.rebuilds.push(mine);
            }
        }
    }
}
