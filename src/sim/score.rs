//! The end of a town: when no one is left alive in it the game is over
//! (`Game::over`), and its record - how long it held, who came, who was born
//! and who died of what - is its score (`Score`), kept in a table of the ten
//! longest-lived towns on the machine (`save::record`).

use super::npc::State;
use super::Game;
use crate::config::YEAR_DAYS;

/// A town's record, at its end (or so far).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Score {
    /// Days it held, from its founding to its fall.
    pub days: u32,
    pub raids: u32,
    /// The most who lived in it at once.
    pub peak: u32,
    pub immigrants: u32,
    pub born: u32,
    /// The dead of each cause: cut down by the dead, soldiers fallen,
    /// starved, frozen, of old age.
    pub killed: u32,
    pub fallen: u32,
    pub starved: u32,
    pub frozen: u32,
    pub old: u32,
    /// The dead brought down, and buildings burnt and smashed.
    pub slain: u32,
    pub burnt: u32,
    pub smashed: u32,
    pub seed: u64,
    pub map: String,
}

impl Score {
    pub fn deaths(&self) -> u32 {
        self.killed + self.fallen + self.starved + self.frozen + self.old
    }

    /// How long it held, in words: "2 YEARS 5 DAYS".
    pub fn held(&self) -> String {
        let (years, days) = (self.days / YEAR_DAYS, self.days % YEAR_DAYS);
        let unit = |n: u32, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "S" });
        if years == 0 { unit(days, "DAY") } else { format!("{} {}", unit(years, "YEAR"), unit(days, "DAY")) }
    }

    /// As the table file keeps it: the figures, tab apart.
    pub fn line(&self) -> String {
        let n = [self.days, self.raids, self.peak, self.immigrants, self.born, self.killed, self.fallen, self.starved, self.frozen, self.old, self.slain, self.burnt, self.smashed];
        let mut s: Vec<String> = n.iter().map(u32::to_string).collect();
        s.push(self.seed.to_string());
        s.push(self.map.clone());
        s.join("\t")
    }

    /// From a line of the table file; None for one that does not read.
    /// (A line written before 2026-11-20 has a 16th field, the dead of
    /// thirst, after those of old age: it is dropped.)
    pub fn parse(line: &str) -> Option<Score> {
        let mut f: Vec<&str> = line.trim_end().split('\t').collect();
        if f.len() == 16 {
            f.remove(10);
        }
        if f.len() != 15 {
            return None;
        }
        let n = |k: usize| f[k].parse::<u32>().ok();
        Some(Score {
            days: n(0)?,
            raids: n(1)?,
            peak: n(2)?,
            immigrants: n(3)?,
            born: n(4)?,
            killed: n(5)?,
            fallen: n(6)?,
            starved: n(7)?,
            frozen: n(8)?,
            old: n(9)?,
            slain: n(10)?,
            burnt: n(11)?,
            smashed: n(12)?,
            seed: f[13].parse().ok()?,
            map: f[14].to_string(),
        })
    }
}

/// The ten longest-held towns: `table` with `score` put in its place
/// (longest first; a tie after those already there), and where it came -
/// None if it did not make the ten.
pub fn rank(table: &mut Vec<Score>, score: Score) -> Option<usize> {
    let at = table.iter().position(|s| s.days < score.days).unwrap_or(table.len());
    table.insert(at, score);
    table.truncate(BEST);
    (at < BEST).then_some(at)
}

/// How many towns the table keeps.
pub const BEST: usize = 10;

impl Game {
    /// Everyone alive in the town: villagers (not travellers, nor
    /// newcomers still on the road) and soldiers.
    pub fn alive(&self) -> u32 {
        (self.npcs.iter().filter(|n| !n.guest && !n.on_the_way() && n.state != State::Gone).count() + self.soldiers.len()) as u32
    }

    /// Now and then: the most who have lived in the town at once, and - in
    /// a real game, raids on - the town's end, once no one is left alive.
    pub(super) fn keep_score(&mut self) {
        let alive = self.alive();
        self.peak = self.peak.max(alive);
        if self.raids && self.over.is_none() && self.hall.is_some() && alive == 0 {
            self.over = Some(self.clock.day());
        }
    }

    /// The town's record: to its fall, or so far.
    pub fn score(&self) -> Score {
        let end = self.over.unwrap_or_else(|| self.clock.day());
        Score {
            days: end.saturating_sub(self.founded),
            raids: self.raids_sent,
            peak: self.peak,
            immigrants: self.arrived,
            born: self.born,
            killed: self.killed,
            fallen: self.fallen,
            starved: self.starved,
            frozen: self.frozen,
            old: self.died_old,
            slain: self.slain,
            burnt: self.burnt,
            smashed: self.smashed,
            seed: self.world.seed as u64,
            map: if self.wave_later == 0 { self.world.layout.name().to_string() } else { format!("{}, +{} days", self.world.layout.name(), self.wave_later) },
        }
    }
}
