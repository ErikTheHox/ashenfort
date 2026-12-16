//! The debug tools' side of the game (the owner, 2026-11-29; the F8 window,
//! `ui::tools`): what its COMMANDS switch on - instant build, instant
//! garrison, the dead coming on their own or not - and its ENEMIES, a wave
//! spawned by hand. None of it is the game's own doing: a game they were
//! used in is marked (`Debug::used`), and its fall is kept out of the table
//! of the longest-held towns.

use super::building::Kind;
use super::dead::RaidMix;
use super::npc::Cargo;
use super::war::Arm;
use super::*;

/// What the debug tools have switched on in this game, kept with it.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Debug {
    /// What the player places stands at once, for nothing: buildings, walls,
    /// moats, gatehouses, an upgrade ordered. Not what the villagers mark
    /// themselves, which they build as ever.
    pub instant_build: bool,
    /// A company the player raises - or fills again, or a tower's crew set -
    /// stands at once: new people on top of the town's, armed, armoured and
    /// drilled, out of the garrison's door. Those it loses later are
    /// replaced the usual way.
    pub instant_garrison: bool,
    /// No fog of war: the whole map seen (`sight`).
    #[serde(default)]
    pub no_fog: bool,
    /// The lairs keep all of theirs in: none out wandering (`ROAM_DAY`),
    /// none riled by noise (for tests of a lair's own ways).
    #[serde(default)]
    pub still_lairs: bool,
    /// One of the tools has been used in this game.
    pub used: bool,
}

/// Where a wave spawned by hand comes from: where the next raid would
/// (the skull on the war map), or a side of the map.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    #[default]
    Next,
    East,
    South,
    West,
    North,
}

impl Side {
    pub const ALL: [Side; 5] = [Side::Next, Side::East, Side::South, Side::West, Side::North];

    pub fn name(self) -> &'static str {
        match self {
            Side::Next => "AS NEXT",
            Side::East => "EAST",
            Side::South => "SOUTH",
            Side::West => "WEST",
            Side::North => "NORTH",
        }
    }
}

/// The kinds of the dead a wave is made of, in the order the tools list
/// them, each with its short name.
pub const WAVE_KINDS: [&str; 7] = ["SKELETONS", "ARMOURED", "GIANTS", "HOUNDS", "CROWS", "BLOATED", "NECROMANCERS"];

impl RaidMix {
    /// How many of each kind, in `WAVE_KINDS`' order.
    pub fn counts(&self) -> [u32; 7] {
        [self.skeletons, self.armoured, self.giants, self.hounds, self.crows, self.bloated, self.necros]
    }

    /// A wave of so many of each kind, in `WAVE_KINDS`' order.
    pub fn of(n: [u32; 7]) -> RaidMix {
        RaidMix { skeletons: n[0], armoured: n[1], giants: n[2], hounds: n[3], crows: n[4], bloated: n[5], necros: n[6] }
    }
}

impl Game {
    /// What raid `wave` (the first is 1) would bring on the day it is due
    /// (`raid_day`), to the town as it stands: the default waves the tools
    /// list. (Not held to the size of the last raid, as the raids' own are.)
    pub fn wave_as_due(&self, wave: u32) -> RaidMix {
        self.mix_over(wave.max(1), self.raid_day(wave.max(1) - 1), 0)
    }

    /// A wave spawned by hand: `mix` rises at once on the map's edge - where
    /// the next raid would, or on a side - and comes on as a raid does,
    /// arrayed, the horn blown. The raids' own days and sizes are left as
    /// they were. How many rose.
    pub fn spawn_wave(&mut self, mix: RaidMix, side: Side) -> Result<u32, &'static str> {
        if self.hall.is_none() {
            return Err("BUILD A TOWN HALL FIRST");
        }
        if mix.total() == 0 {
            return Err("A WAVE OF NONE");
        }
        if mix.total() > WAVE_BY_HAND_MOST {
            return Err("TOO MANY AT ONCE");
        }
        // (Where the next raid would: by its ways, in bodies, as it would.)
        if side == Side::Next {
            let bodies = self.wave_bodies(self.raids_sent, mix.total());
            if bodies.is_empty() {
                return Err("THE WAYS IN ARE NOT MAPPED YET");
            }
            self.raise_bodies(&bodies, mix, self.raids_sent);
            self.debug.used = true;
            return Ok(mix.total());
        }
        let from = match side {
            Side::Next => None,
            Side::East => self.raid_from_by((1.0, 0.0)),
            Side::South => self.raid_from_by((0.0, 1.0)),
            Side::West => self.raid_from_by((-1.0, 0.0)),
            Side::North => self.raid_from_by((0.0, -1.0)),
        };
        let at = from.ok_or("THE WAYS IN ARE NOT MAPPED YET")?;
        self.raid_from = Some(at);
        self.raise_wave(at, mix, self.raids_sent);
        self.debug.used = true;
        Ok(mix.total())
    }

    /// Instant build: the sites a command of the player's just marked - all
    /// those not in `before` - stand at once, for nothing; an arrow supply
    /// among them full of arrows, with bolts beside them (`stock_supply`).
    pub(super) fn build_at_once(&mut self, before: &[u16]) {
        let marked: Vec<u16> = self.sites.iter().copied().filter(|s| !before.contains(s)).collect();
        for i in marked {
            self.finish(i);
            if self.kind_of(i) == Some(Kind::ArrowSupply) {
                self.stock_supply(i);
            }
            self.debug.used = true;
        }
    }

    /// Rebuild all (the owner, 2026-12-16: "a button in the F8 window for
    /// instant rebuild all buildings"; all the dead broke, and every site):
    /// fires put out, what they charred whole again; what fell or burnt
    /// down marked out again where it stood, its ruin cleared (as `settle`
    /// marks it); what is damaged mended; then every site - those, the
    /// breaches in the walls, the player's and the villagers' own - stands
    /// at once, for nothing (what was carried to a site is used up). How
    /// many buildings it put right.
    pub fn rebuild_all(&mut self) -> u32 {
        let mut done = 0;
        let mut charred = Vec::new();
        for (i, b) in self.buildings.iter_mut().enumerate() {
            if let Some(b) = b.as_mut().filter(|b| b.burning > 0) {
                (b.burning, b.quench) = (0, 0);
                charred.push(i as u16);
            }
        }
        for pose in std::mem::take(&mut self.rebuilds) {
            self.ruins.retain(|(p, _)| (p.x, p.y, p.kind) != (pose.x, pose.y, pose.kind));
            let _ = self.place_with(pose, None, None);
        }
        for i in 0..self.buildings.len() {
            let Some(b) = self.buildings[i].as_mut().filter(|b| b.hurt() || charred.contains(&(i as u16))) else { continue };
            let work = b.pose.build_work();
            (b.progress, b.mend) = (work, 0);
            if charred.contains(&(i as u16)) {
                let (pose, style, heat) = (b.pose, b.style, b.heat);
                match b.line.as_deref() {
                    Some(p) => p.stamp(&mut self.world, 1.0),
                    None => pose.stamp(&mut self.world, style, 1.0, 0),
                }
                if heat > 0 {
                    pose.set_heat(&mut self.world, heat);
                }
            }
            done += 1;
        }
        for i in self.sites.clone() {
            if !self.keeps_stock(i)
                && let Some(b) = self.buildings[i as usize].as_mut()
            {
                for (c, _) in b.pose.build_costs() {
                    b.goods[c as usize] = 0;
                }
            }
            self.finish(i);
            done += 1;
        }
        if done > 0 {
            self.debug.used = true;
        }
        done
    }

    /// An arrow supply filled from nothing (the owner, 2026-11-29: "if i
    /// build an arrow storage in instant build auto fill it with arrows and
    /// bolts"): iron-headed arrows to its room, and INSTANT_BOLTS bolts set
    /// down in it over its room - it keeps none of its own, so the haulers
    /// carry them on to the ballistas and the armory, as they do anything a
    /// store holds without room for it.
    fn stock_supply(&mut self, i: u16) {
        let arrows = self.put(i, Cargo::Arrows, ARROW_SUPPLY_STORE);
        self.tally(Cargo::Arrows, arrows, 0);
        let bolts = self.put_over(i, Cargo::Bolts, INSTANT_BOLTS);
        self.tally(Cargo::Bolts, bolts, 0);
    }

    /// Instant garrison: company `k` is filled at once to the size it was
    /// raised to (a tower's or a ballista's crew no further than it holds),
    /// with new people - not the town's - who stand in their garrison
    /// armed, armoured and drilled: swordsmen and bowmen in iron, the
    /// bowmen with a sword and a full quiver of iron-headed arrows, the
    /// militia in leather behind a wooden shield; a ballista's crew with
    /// nothing, as ever. They come out of its door as any company called
    /// out does.
    pub(super) fn fill_now(&mut self, k: usize) {
        self.raise_now(k, true);
        self.debug.used = true;
    }

    /// Company `k` filled with new people, armed - and, `ready`, armoured
    /// and drilled.
    pub(super) fn raise_now(&mut self, k: usize, ready: bool) {
        let (g, arm, id) = (self.companies[k].home, self.companies[k].arm, self.companies[k].id);
        let Some((door, kind, room)) = self.buildings.get(g as usize).and_then(|b| b.as_ref()).map(|b| (b.door_px(), b.kind(), super::war::holds(b).saturating_sub(b.residents as u32))) else { return };
        let crew = matches!(kind, Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar);
        let short = (self.companies[k].size as usize).saturating_sub(self.companies[k].members.len()) as u32;
        for _ in 0..if crew { short.min(room) } else { short } {
            let (born, dies) = self.grown();
            let mut s = super::war::Soldier::fresh(self.next_id, door.0, door.1, g, arm, id);
            self.next_id += 1;
            (s.born, s.dies, s.duty, s.recruit, s.trained) = (born, dies, super::war::Duty::Garrison, false, if ready { TRAIN_DAYS } else { 0.0 });
            s.shield = arm == Arm::Militia;
            if ready && !kind.gun() {
                match arm {
                    Arm::Sword => s.armour = 2,
                    Arm::Bow => (s.armour, s.sword, s.arrows, s.iron_arrows) = (2, true, ARROWS_CARRIED as u8, ARROWS_CARRIED as u8),
                    Arm::Militia => s.armour = 1,
                    // (Wooden arrows: a raider's are weak whatever their head.)
                    Arm::Raider => (s.armour, s.barding, s.arrows) = (2, true, RAIDER_ARROWS as u8),
                }
            }
            let soldier = s.id;
            self.soldiers.push(s);
            if let Some(b) = self.buildings[g as usize].as_mut() {
                b.residents += 1;
            }
            self.enlisted += 1;
            self.enrol(k, soldier);
        }
        let c = &mut self.companies[k];
        c.filling = c.short();
    }
}

impl Game {
    /// Every built tower's store of what it shoots filled to its room at
    /// once - a bow tower's arrows, a ballista's bolts, a cannon tower's fire
    /// shells, a mage tower's rune stones, a thunder mortar's shells -
    /// whatever it held: the debug tools opened (F8; the owner, 2026-11-30:
    /// "if i press f8 after loading all towers should have full storage of
    /// amo"). Made from nothing, counted as made (`tally`); the game marked
    /// (`Debug::used`) when anything was put in. How much.
    pub fn fill_tower_ammo(&mut self) -> u32 {
        let wants: Vec<(u16, Cargo, u32)> = self.buildings.iter().enumerate().filter_map(|(i, b)| {
            let b = b.as_ref().filter(|b| b.built)?;
            let (c, have) = match b.kind() {
                // (Its quiver's room is shared by iron and wooden arrows: topped up with iron.)
                Kind::Tower => (Cargo::Arrows, Cargo::QUIVER.iter().map(|&q| b.goods[q as usize]).sum::<u32>()),
                Kind::Ballista => (Cargo::Bolts, b.goods[Cargo::Bolts as usize]),
                Kind::CannonTower => (Cargo::FireShells, b.goods[Cargo::FireShells as usize]),
                Kind::MageTower => (Cargo::RuneStones, b.goods[Cargo::RuneStones as usize]),
                Kind::ThunderMortar => (Cargo::ThunderShells, b.goods[Cargo::ThunderShells as usize]),
                _ => return None,
            };
            Some((i as u16, c, b.room(c as usize).saturating_sub(have)))
        }).filter(|w| w.2 > 0).collect();
        let mut all = 0;
        for (i, c, n) in wants {
            let put = self.put(i, c, n);
            self.tally(c, put, 0);
            all += put;
        }
        if all > 0 {
            self.debug.used = true;
        }
        all
    }
}
