//! What an animal farm's card shows of its work (the owner, 2026-11-29):
//! the feed going in, what comes out, and how far along to the next of it
//! - a pig farm's piglets and slaughter, a sheep farm's
//! wool, lambs and cull. Everything there happens at midnight
//! (`Game::tend_flocks`), so each ring is time to the midnight it falls on,
//! worked out from the clock and the rules - not from the people at work.
//! A farm without its keeper, or its pen still to clear, does nothing at
//! midnight: its rings are empty.
//! A horse farm's foal is the exception: raised by its breeders' work
//! (`Game::breed`), its ring is the work done toward it and its time the
//! breeders' working hours left (the owner, 2026-12-02: "you know when the
//! next horse is gonna be produced").

use super::building::Kind;
use super::npc::{Cargo, PIG_FEED};
use super::Game;
use crate::config::*;

/// One line of an animal farm's card.
pub struct HerdRow {
    /// What it is, shown where no feed goes in: WOOL, LAMBS, CULL, SLAUGHTER.
    pub label: &'static str,
    /// The feed eaten at midnight: the kind most kept here (the icon), how
    /// much a day, how much is here, the most kept here.
    pub feed: Option<(Cargo, u32, u32, u32)>,
    /// A good it gives: what, how much at the next, how much waits here,
    /// the most that waits here.
    pub out: Option<(Cargo, u32, u32, u32)>,
    /// In place of a good: the head it adds ("+3").
    pub figure: String,
    /// How far to the next, 0..=1; None while nothing will come of it.
    pub progress: Option<f32>,
    /// The hover tip.
    pub tip: Vec<String>,
}

/// Days from now to the midnight that begins day `d` of the year (the next
/// one, never this morning's), less the part of today gone: how long till then.
fn till(g: &Game, d: u32) -> f32 {
    let yd = g.clock.day() % YEAR_DAYS;
    let days = match (d + YEAR_DAYS - yd) % YEAR_DAYS {
        0 => YEAR_DAYS,
        n => n,
    };
    days as f32 - g.clock.day_frac()
}

/// Days in words, whole: "IN 3 DAYS", "TONIGHT".
fn in_days(t: f32) -> String {
    match t.ceil() as u32 {
        0 | 1 => "TONIGHT".to_string(),
        n => format!("IN {n} DAYS"),
    }
}

/// Fed pigs' growth a night (`tend_pigs`).
fn pigs_grow(f: u8) -> u8 {
    (f + (f / 3).max(1)).min(PIG_HERD)
}

/// Midnights till a herd of `flock` fed pigs is slaughtered: it grows each
/// night it is short of PIG_HERD, and at PIG_HERD the next night is the
/// slaughter.
pub fn pig_nights(flock: u8) -> u32 {
    let (mut f, mut n) = (flock.max(1), 1);
    while f < PIG_HERD {
        f = pigs_grow(f);
        n += 1;
    }
    n
}

impl Game {
    /// The sheep of farm `i`'s flock of `flock` shorn at the midnight that
    /// begins `day`: each on its own WOOL_SHEARS days of the WOOL_ROUND
    /// round, spread evenly through it.
    pub(crate) fn wool_due(i: usize, flock: u8, day: u32) -> u32 {
        (0..flock as u32).filter(|&k| ((day + crate::rng::hash2(i as u32, k, 31)) * WOOL_SHEARS) % WOOL_ROUND < WOOL_SHEARS).count() as u32
    }

    /// The feed at building `i`: the kind there is most of (Grain when
    /// there is none), and all kinds together.
    fn feed_here(&self, i: u16) -> (Cargo, u32) {
        let Some(Some(b)) = self.buildings.get(i as usize) else { return (Cargo::Grain, 0) };
        let most = PIG_FEED.iter().copied().max_by_key(|&c| (b.goods[c as usize], std::cmp::Reverse(c as usize))).filter(|&c| b.goods[c as usize] > 0).unwrap_or(Cargo::Grain);
        (most, PIG_FEED.iter().map(|&c| b.goods[c as usize]).sum())
    }

    /// An animal farm's lines for its card: none for any other building.
    pub fn herd_rows(&self, i: u16) -> Vec<HerdRow> {
        const FULL: u32 = (MINE_SLOTS * SLOT_UNITS) as u32;
        let Some(Some(b)) = self.buildings.get(i as usize) else { return Vec::new() };
        if !b.built || !matches!(b.kind(), Kind::PigFarm | Kind::SheepFarm | Kind::Stable) {
            return Vec::new();
        }
        // (Nothing comes of midnight without a keeper, or with the pen to clear.)
        let keeper = b.workers > 0 && b.yard_clear;
        let why_not = if b.workers == 0 { "NOBODY WORKS HERE: NOTHING COMES OF IT" } else { "THE PEN IS STILL BEING CLEARED" };
        let tonight = self.clock.day_frac();
        let (feed_c, feed_have) = self.feed_here(i);
        let keep = super::haul::pig_feed(b);
        match b.kind() {
            Kind::PigFarm => {
                let need = (b.flock as u32).div_ceil(2);
                let fed = feed_have >= need;
                let growing = b.flock < PIG_HERD;
                let born = pigs_grow(b.flock) - b.flock;
                let mut grow_tip = vec![format!("THE PIGS EAT 1 FEED FOR EVERY 2 AT MIDNIGHT - {need} FOR {}", b.flock)];
                grow_tip.push(if !keeper {
                    why_not.to_string()
                } else if !fed {
                    "NOT ENOUGH FEED HERE: NO PIGLETS, NO SLAUGHTER TONIGHT".to_string()
                } else if growing {
                    format!("FED, +{born} PIGLETS TONIGHT - THE DAY {}% GONE", (tonight * 100.0) as u32)
                } else {
                    format!("THE PEN IS FULL ({PIG_HERD}): {PIGS_CULLED} ARE SLAUGHTERED TONIGHT")
                });
                grow_tip.push(format!("FEED: {feed_have} HERE, KEEPS UP TO {keep}"));
                // The slaughter: the nights till the herd is full, and one;
                // the ring over a cycle from the herd left after one.
                let nights = pig_nights(b.flock);
                let cycle = pig_nights(if b.flock >= PIG_HERD - PIGS_CULLED { PIG_HERD - PIGS_CULLED } else { PIGS_START });
                let left = nights as f32 - tonight;
                let meat = (PIGS_CULLED * MEAT_PER_PIG) as u32;
                let cull_tip = vec![
                    format!("AT {PIG_HERD} PIGS, {PIGS_CULLED} ARE SLAUGHTERED: {meat} MEAT AND {PIGS_CULLED} HIDES"),
                    if keeper && fed { format!("NEXT SLAUGHTER {} - IF FED EVERY NIGHT TILL THEN", in_days(left)) } else { "NO SLAUGHTER WHILE UNFED".to_string() },
                    format!("MEAT: {} WAITING, HIDES: {}", b.yard[0], b.yard[1]),
                ];
                vec![
                    HerdRow { label: "PIGLETS", feed: Some((feed_c, need, feed_have, keep)), out: None, figure: if growing { format!("+{born}") } else { "FULL".to_string() }, progress: (keeper && fed).then_some(tonight), tip: grow_tip },
                    HerdRow { label: "SLAUGHTER", feed: None, out: Some((Cargo::Meat, meat, b.yard[0] as u32, HERD_YARD as u32)), figure: String::new(), progress: (keeper && fed).then(|| (1.0 - left / cycle as f32).clamp(0.0, 1.0)), tip: cull_tip },
                ]
            }
            Kind::Stable => {
                // A foal for every HORSE_TICKS of the breeders' work, counted
                // in `stored` by the 60 ticks (`breed`), by day only, while
                // its horses are fed and a horse is wanted somewhere.
                let full = HORSE_TICKS / 60;
                let raised = (b.stored as u32).min(full);
                let wanted = self.horses_wanted() > 0;
                let breeding = keeper && b.horsed && wanted;
                // When: the work left shared by the breeders, from what is
                // left of today's working hours, then whole working days.
                let (wake, evening, _) = self.clock.schedule();
                let left = (full - raised) as f32 * 60.0 / b.workers.max(1) as f32 / DAY_TICKS as f32;
                let today = (evening - tonight.max(wake)).max(0.0);
                let when = match ((left - today) / (evening - wake).max(0.01)).ceil() {
                    _ if left <= today => "TODAY".to_string(),
                    d if d <= 1.0 => "TOMORROW".to_string(),
                    d => format!("IN {} DAYS", d as u32),
                };
                let hay = b.goods[Cargo::Hay as usize];
                let hay_keep = super::haul::supplies(b).iter().find(|s| s.0 == Cargo::Hay).map_or(0, |s| s.1);
                let grazing = matches!(self.clock.season(), crate::time::SPRING | crate::time::SUMMER) && self.grazes(b);
                let hours = HORSE_TICKS / (DAY_TICKS / 24);
                let tip = vec![
                    format!("A FOAL FOR EVERY {hours} HOURS OF A BREEDER'S WORK - THE NEXT {}% RAISED", raised * 100 / full),
                    if !keeper {
                        why_not.to_string()
                    } else if !b.horsed {
                        "THE HORSES ARE NOT FED: NO FOAL TILL THEY HAVE HAY".to_string()
                    } else if !wanted {
                        "NO HORSE WANTED AT A MINE OR FOR A CART: NO FOAL TILL ONE IS".to_string()
                    } else {
                        format!("NEXT FOAL {when} - {} BREEDER{} AT WORK", b.workers, if b.workers == 1 { "" } else { "S" })
                    },
                    if grazing { "THE HORSES GRAZE THE PEN - NO HAY".to_string() } else { format!("HAY: 1 A HORSE A DAY - {} FOR {}, {hay} HERE, KEEPS UP TO {hay_keep}", b.horses, b.horses) },
                ];
                let eat = if grazing { 0 } else { b.horses as u32 };
                vec![HerdRow { label: "FOAL", feed: Some((Cargo::Hay, eat, hay, hay_keep)), out: None, figure: "+1".to_string(), progress: breeding.then_some(raised as f32 / full as f32), tip }]
            }
            _ => {
                // Wool: the sheep whose day it is, shorn at midnight.
                let next = self.clock.day() + 1;
                let due = Self::wool_due(i as usize, b.flock, next) * WOOL_PER_HEAD as u32;
                let wool_tip = vec![
                    format!("THE SHEEP GRAZE - NO FEED. EACH IS SHORN OF {WOOL_PER_HEAD} WOOL EVERY {} DAYS, A FEW EACH NIGHT", WOOL_ROUND as f32 / WOOL_SHEARS as f32),
                    if keeper { format!("{due} WOOL TONIGHT - THE DAY {}% GONE", (tonight * 100.0) as u32) } else { why_not.to_string() },
                    format!("WOOL: {} WAITING, ROOM FOR {FULL}", b.stored),
                ];
                // Lambs: every spring night, a lamb for every three head.
                let spring = (self.clock.day() + 1) % YEAR_DAYS < SEASON_DAYS;
                let lambs = if b.flock >= 2 { ((b.flock / 3).max(1)).min(FLOCK_SIZE - b.flock.min(FLOCK_SIZE)) } else { 0 };
                let to_spring = till(self, 0);
                let lamb_ring = if spring { tonight } else { (1.0 - to_spring / (YEAR_DAYS - SEASON_DAYS + 1) as f32).clamp(0.0, 1.0) };
                let lamb_tip = vec![
                    format!("EVERY SPRING NIGHT, A LAMB FOR EVERY 3 SHEEP, UP TO {FLOCK_SIZE}"),
                    if !keeper { why_not.to_string() } else if spring { format!("+{lambs} TONIGHT") } else { format!("NEXT LAMBS IN SPRING, {}", in_days(to_spring)) },
                ];
                // The cull: the first night of autumn, down to FLOCK_KEEP.
                let to_autumn = till(self, crate::time::AUTUMN as u32 * SEASON_DAYS);
                let culled = b.flock.saturating_sub(FLOCK_KEEP);
                let cull_tip = vec![
                    format!("THE FIRST NIGHT OF AUTUMN THE FLOCK IS THINNED TO {FLOCK_KEEP}: {MEAT_PER_SHEEP} MEAT AND A HIDE EACH"),
                    if keeper { format!("{culled} TO GO {} AS IT STANDS", in_days(to_autumn)) } else { why_not.to_string() },
                    format!("MEAT: {} WAITING, HIDES: {}", b.yard[0], b.yard[1]),
                ];
                vec![
                    HerdRow { label: "WOOL", feed: None, out: Some((Cargo::Wool, due, b.stored as u32, FULL)), figure: String::new(), progress: keeper.then_some(tonight), tip: wool_tip },
                    HerdRow { label: "LAMBS", feed: None, out: None, figure: format!("+{lambs}"), progress: keeper.then_some(lamb_ring), tip: lamb_tip },
                    HerdRow { label: "CULL", feed: None, out: Some((Cargo::Meat, (culled * MEAT_PER_SHEEP) as u32, b.yard[0] as u32, HERD_YARD as u32)), figure: String::new(), progress: keeper.then(|| (1.0 - to_autumn / YEAR_DAYS as f32).clamp(0.0, 1.0)), tip: cull_tip },
                ]
            }
        }
    }
}
