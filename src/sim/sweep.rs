//! Work that spreads outward from a farm, pixel by pixel: sowing and reaping
//! its fields, and clearing forest for more.
//!
//! A sweep is a best-first flood from the barn, ordered by distance bent with
//! noise, so the worked area grows as a ragged shape that flows around
//! obstacles. It keeps to the farm's own land - what lies nearer its barn
//! than any other - so farms side by side share the ground between them and
//! no pixel is worked twice. Sowing claims free ground up to a yearly cap:
//! the flood picks the year's field at once (going on past roads and paths,
//! which are left unsown), and two sowers walk it in furrows, row by row,
//! while the other hands fell the trees in the way; reaping takes what has ripened;
//! clearing, in autumn and winter, fells forest a farm short of land will
//! sow next year.

use super::building::Pose;
use super::land::{bent, owns};
use crate::config::*;
use crate::rng::{hash01, hash2, vnoise};
use crate::time::{AUTUMN, SPRING, SUMMER};
use crate::world::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Task {
    Idle,
    Sow,
    Harvest,
    /// Fell forest on the farm's land, for next year's fields.
    Clear,
    /// In the farm's down time, fell the trees and gather the loose stones
    /// standing within its field (`in_field`), for a whole field next year.
    Tidy,
    /// Mow the grass on the farm's land for hay.
    Mow,
    /// Put up the fence around a pasture.
    Fence,
}

/// What one unit of work achieved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Nothing left to do.
    Done,
    Sown,
    /// A tree stands in the way, its crown over this pixel: the farmer
    /// fells it as a forester does (since 2026-11-26, the owner: before,
    /// its crown was cleared a patch at a time, no tree felled).
    Tree(i32, i32),
    /// A loose stone lies on the land there, mined while clearing.
    Stone(i32, i32),
    /// A ripe pixel was cut; carries the soil's fertility (1..=100).
    /// A ripe pixel reaped: the soil's fertility, and which crop it was.
    Reaped(u32, u8),
    /// A stretch of fence went up.
    Fenced,
    /// A pen was closed and this many pixels of trees inside it felled.
    Grazed(u32),
    /// A pixel of grass was mown; with enough of them, a unit of hay.
    Mown(bool),
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Sweep {
    pub task: Task,
    /// How far the farm's land reaches, and the barns of the farms that
    /// share it; both taken anew whenever a sweep begins.
    radius: i32,
    others: Vec<(f32, f32)>,
    /// The buildings near that keep ground of their own (`Pose::owns`: an
    /// animal farm's pen and the lane to its gate, a tavern's yard), sites too: never sown (the owner,
    /// 2026-11-30 - a pen marked out had a field sown over it before its
    /// fence went up). Set at each look at the calendar, not saved.
    #[serde(skip)]
    pub kept: Vec<Pose>,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
    seen: Vec<bool>,
    /// Pixels sown this year.
    pub sown: u32,
    /// Distance from the building at which work is currently happening.
    pub front: f32,
    /// Year (+1) of the last sowing, and day (+1) of the last harvest and clearing sweeps.
    sow_year: u32,
    harvest_day: u32,
    clear_day: u32,
    /// Before its first sowing: the open ground its land has to sow - grass
    /// or bare earth, no tree on it, nothing built or trodden - and the day
    /// (+1) it was counted (`short_of_land`).
    room: u32,
    room_day: u32,
    /// Pixels of forest cleared since this year's sowing.
    pub(crate) cleared: u32,
    /// Year (+1) the farm last chose what to grow.
    chose_year: u32,
    /// Whether the village wants hay, the day (+1) of the last mowing, and
    /// the pixels mown that day.
    pub mow: bool,
    mow_day: u32,
    mown: u32,
    /// What a farm grows or keeps this year, and whether bees work its fields.
    pub crop: u8,
    /// How many springs the farm has chosen what to do: a farm in the forest
    /// keeps animals its first year.
    pub years: u32,
    /// A second crop grown on one side of the farm - the side that way from
    /// the barn - and the direction of that side.
    pub second: Option<(u8, f32, f32)>,
    /// How much more the fields give for the bees working them, in percent.
    pub bonus: i32,
    /// A livestock farm's fence, pixel by pixel in the order it is built; how
    /// much of it stands; and the animals inside once it is closed.
    ring: Vec<(u16, u16)>,
    ring_built: usize,
    pub fenced: bool,
    pub herd: u8,
    /// Where the fence stands - centre and radius - and which animals it holds.
    pub ring_at: (f32, f32, f32),
    pub animals: u8,
    /// Whether the farm has grown enough to keep bees: its hives are out.
    pub hives: bool,
    /// This year's field, pixel by pixel in the order it is sown: in rows,
    /// back and forth. How far the sower has got, and how far ahead the
    /// trees in the way have been looked for; whether any are left.
    plan: Vec<(u16, u16)>,
    next: usize,
    fell: usize,
    pub forest_ahead: bool,
    /// What had been sown when the field was picked, and whether to pick
    /// more: the field ran out short of the cap (trodden into paths, built
    /// on) after some was sown.
    sown_at_plan: u32,
    replan: bool,
    /// The sowers (villagers' ids) and the tick each last sowed.
    pub sowers: [u32; SOWERS],
    pub sowers_seen: [u64; SOWERS],
    /// Where the last unit of work was done, and the way the sower is going.
    pub at: (f32, f32),
    pub heading: (f32, f32),
}

/// Does a tree or a stone at (x, y) stand within a farm's field: its crops
/// or stubble within TIDY_REACH of it in at least six of the eight ways
/// round - among them, not at the field's edge?
fn in_field(world: &World, x: i32, y: i32) -> bool {
    const WAYS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    WAYS.iter()
        .filter(|&&(dx, dy)| (1..=TIDY_REACH).any(|k| world.inside(x + dx * k, y + dy * k) && is_field(world.cover[world.idx((x + dx * k) as usize, (y + dy * k) as usize)])))
        .count()
        >= 6
}

/// Is a pixel beside a road or a path?
fn by_road(world: &World, x: i32, y: i32) -> bool {
    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
        world.inside(x + dx, y + dy) && {
            let j = world.idx((x + dx) as usize, (y + dy) as usize);
            is_road(world.ground[j], world.wear[j])
        }
    })
}

/// Fields are sown from the first day of spring to early summer.
fn sow_season(season: usize, year_frac: f32) -> bool {
    season == SPRING || (season == SUMMER && year_frac < 0.40)
}

impl Sweep {
    pub fn new(radius: i32) -> Sweep {
        Sweep {
            task: Task::Idle,
            radius,
            others: Vec::new(),
            kept: Vec::new(),
            heap: BinaryHeap::new(),
            seen: Vec::new(),
            sown: 0,
            front: 8.0,
            sow_year: 0,
            harvest_day: 0,
            clear_day: 0,
            room: 0,
            room_day: 0,
            cleared: 0,
            chose_year: 0,
            mow: false,
            mow_day: 0,
            mown: 0,
            crop: WHEAT,
            years: 0,
            second: None,
            bonus: 0,
            ring: Vec::new(),
            ring_built: 0,
            fenced: false,
            herd: 0,
            ring_at: (0.0, 0.0, 0.0),
            animals: CATTLE,
            hives: false,
            plan: Vec::new(),
            next: 0,
            fell: 0,
            forest_ahead: false,
            sown_at_plan: 0,
            replan: false,
            sowers: [u32::MAX; SOWERS],
            sowers_seen: [0; SOWERS],
            at: (0.0, 0.0),
            heading: (1.0, 0.0),
        }
    }

    /// True if the farm has yet to choose what to grow this year.
    pub fn choosing(&self, year: u32) -> bool {
        self.chose_year != year + 1
    }

    /// Marks this year's choice as made.
    pub fn chosen(&mut self, year: u32) {
        self.chose_year = year + 1;
    }

    /// Is it the sowing season, with this year's sowing not yet done?
    pub fn sowing_due(&self, season: usize, year_frac: f32, year: u32) -> bool {
        sow_season(season, year_frac) && (self.sow_year != year + 1 || self.task == Task::Sow)
    }

    /// A crop farm whose land could not hold a full field this year: it
    /// clears forest for next year's, until there is room for one. Before
    /// its first sowing, by the open ground its land has (`room`): not short
    /// only for having sown nothing yet (the owner, 2026-11-30: "clear only
    /// if land is short" - a farm built after the sowing, grass enough
    /// round it, cleared its forest all winter).
    fn short_of_land(&self) -> bool {
        self.crop < CATTLE && if self.sow_year == 0 { self.room < FIELD_CAP } else { self.sown + self.cleared < FIELD_CAP }
    }

    /// The open ground on a farm's land, as `plan_field` would sow it:
    /// arable, no tree on it, nothing on it, no road or path and not by one.
    fn open_room(pose: &Pose, world: &World, (others, radius): &(Vec<(f32, f32)>, i32)) -> u32 {
        let (cx, cy) = (pose.x, pose.y);
        let r = *radius - 1;
        let mut room = 0;
        for y in cy as i32 - r..=cy as i32 + r {
            for x in cx as i32 - r..=cx as i32 + r {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                if !world.inside(x, y) || (px - cx).powi(2) + (py - cy).powi(2) > (r * r) as f32 || !owns(cx, cy, others, px, py) {
                    continue;
                }
                let i = world.idx(x as usize, y as usize);
                let open = is_arable(world.ground[i]) && !is_laid(world.ground[i]) && world.canopy[i] == 0 && world.cover[i] < C_PORCH && !is_crop(world.cover[i]) && world.wear[i] < WEAR_NO_SOW;
                room += (open && !by_road(world, x, y)) as u32;
            }
        }
        room
    }

    /// Is the farm short of room for a full field, with trees to fell for
    /// it: in the sowing, forest where this year's field is to go; after it,
    /// less sown and cleared than a full field. Then whoever fells for the
    /// stores fells on its land first (`Game::farm_tree`), and more hands
    /// are let work there (`open_places`).
    pub fn wants_room(&self) -> bool {
        if self.task == Task::Sow { self.forest_ahead } else { self.short_of_land() }
    }

    /// A livestock farm has no sowing: this marks the year's choice as made.
    /// How well the bees at the barn reach this farm's fields, 0..=1: the
    /// nearer the average sown pixel is to the hives, the better. A compact
    /// field does more for them than a sprawling one.
    pub fn bee_reach(&self) -> f32 {
        if !self.hives {
            return 0.0;
        }
        // A field of `sown` pixels around the barn is roughly a disc; its
        // pixels lie on average two thirds of its radius away.
        let average = (self.sown as f32 / std::f32::consts::PI).sqrt() * 2.0 / 3.0;
        (1.0 - average / BEE_REACH).clamp(0.2, 1.0)
    }

    /// Is there a fence, standing or going up?
    pub fn has_fence(&self) -> bool {
        !self.ring.is_empty()
    }

    /// Is a fence being put up right now?
    pub fn fencing(&self) -> bool {
        self.task == Task::Fence
    }

    /// Starts on a fence: a ring of posts around (cx, cy), built in order.
    /// The fence is no circle but a rounded, lumpy shape of its own, about
    /// `radius` out from (cx, cy). With `gate` (a unit vector), a gap is left
    /// on that side so people can get in to the barn: the fence is a wall
    /// that nobody, and no path, goes through.
    /// Each way out, the ring stops short of the first building in its way,
    /// so it never closes round one.
    pub fn begin_fence(&mut self, cx: f32, cy: f32, radius: f32, gate: Option<(f32, f32)>, world: &World, own: &super::building::Pose) {
        use std::f32::consts::TAU;
        self.ring_at = (cx, cy, radius);
        let h = |k: u32| hash01(cx as u32, cy as u32, k);
        let (a2, a3, p2, p3) = (0.08 + 0.1 * h(1), 0.05 + 0.08 * h(2), h(3) * TAU, h(4) * TAU);
        let steps = (radius * TAU * 3.0) as usize;
        let mut ring: Vec<(u16, u16)> = Vec::with_capacity(steps);
        for k in 0..steps {
            let t = k as f32 / steps as f32 * TAU;
            let (dx, dy) = (t.cos(), t.sin());
            let mut r = radius * (1.0 + a2 * (2.0 * t + p2).sin() + a3 * (3.0 * t + p3).sin());
            // (Out from the barn's own footprint, half the radius, to the first building.)
            let mut s = radius * 0.5;
            while s < r {
                let (x, y) = ((cx + dx * s) as i32, (cy + dy * s) as i32);
                if world.inside(x, y) && world.cover[world.idx(x as usize, y as usize)] >= C_PORCH && !own.contains(x as f32 + 0.5, y as f32 + 0.5, 2.0) {
                    // (A lane's width short of it: three pixels off, the
                    // fence stood on the cell the house's door opens onto -
                    // 2026-11-24.)
                    r = (s - FENCE_BERTH).max(radius * 0.5);
                    break;
                }
                s += 1.0;
            }
            if let Some((gx, gy)) = gate
                && dx * gx + dy * gy > 0.0
                && (dx * gy - dy * gx).abs() * r < GATE_HALF_WIDTH
            {
                continue;
            }
            let (x, y) = ((cx + dx * r).floor(), (cy + dy * r).floor());
            if x >= 0.0 && y >= 0.0 && ring.last() != Some(&(x as u16, y as u16)) {
                ring.push((x as u16, y as u16));
            }
        }
        ring.dedup();
        self.ring = ring;
        self.ring_built = 0;
        self.fenced = false;
        self.herd = 0;
        self.task = Task::Fence;
    }

    /// Takes the fence down again and lets the animals go (the farm has
    /// turned to something else, or is being removed).
    pub fn unfence(&mut self, world: &mut World) {
        for &(x, y) in &self.ring {
            if world.inside(x as i32, y as i32) {
                let i = world.idx(x as usize, y as usize);
                if world.cover[i] == C_FENCE {
                    world.cover[i] = C_NONE;
                    world.touch(x as usize, y as usize);
                }
            }
        }
        self.ring.clear();
        self.fenced = false;
        self.herd = 0;
        if self.task == Task::Fence {
            self.task = Task::Idle;
        }
    }

    /// A farm's year: one sowing sweep from spring into early summer, then a
    /// reaping sweep every day until winter, taking whatever has ripened.
    /// A farm short of land clears forest on it in autumn, once the day's
    /// reaping is done, and through the winter. `land` is the farm's land
    /// (`Game::farm_land`), taken up when a sweep begins.
    pub fn farm_calendar(&mut self, pose: &Pose, world: &World, land: (Vec<(f32, f32)>, i32), season: usize, year: u32, day: u32, year_frac: f32) {
        // (Not sown yet: how much room its land has, counted once a day.)
        if self.sow_year == 0 && self.room_day != day + 1 {
            (self.room, self.room_day) = (Self::open_room(pose, world, &land), day + 1);
        }
        if sow_season(season, year_frac) {
            if self.sow_year != year + 1 {
                self.sow_year = year + 1;
                self.sown = 0;
                self.cleared = 0;
                self.begin(Task::Sow, pose, world, land);
            } else if self.idle() && self.replan {
                self.begin(Task::Sow, pose, world, land);
            } else if self.task == Task::Idle && self.clear_day != day + 1 {
                self.clear_day = day + 1;
                self.begin(Task::Tidy, pose, world, land);
            }
        } else if season == SUMMER || season == AUTUMN {
            if self.task == Task::Sow {
                self.task = Task::Idle;
            }
            if self.idle() && self.harvest_day != day + 1 {
                self.harvest_day = day + 1;
                self.begin(Task::Harvest, pose, world, land);
            } else if season == SUMMER && self.idle() && self.mow && self.mow_day != day + 1 {
                // Once the day's reaping is done, hay for the horses.
                self.mow_day = day + 1;
                self.mown = 0;
                self.begin(Task::Mow, pose, world, land);
            } else if season == AUTUMN && self.idle() && self.mow && self.mow_day != day + 1 {
                // Hay for the winter, while the grass still stands.
                self.mow_day = day + 1;
                self.mown = 0;
                self.begin(Task::Mow, pose, world, land);
            } else if season == AUTUMN && self.idle() && self.short_of_land() && self.clear_day != day + 1 {
                self.clear_day = day + 1;
                self.begin(Task::Clear, pose, world, land);
            } else if self.task == Task::Idle && self.clear_day != day + 1 {
                self.clear_day = day + 1;
                self.begin(Task::Tidy, pose, world, land);
            }
        } else if self.task != Task::Clear && self.short_of_land() && self.clear_day != day + 1 {
            self.clear_day = day + 1;
            self.begin(Task::Clear, pose, world, land);
        } else if self.task == Task::Idle && self.clear_day != day + 1 {
            self.clear_day = day + 1;
            self.begin(Task::Tidy, pose, world, land);
        } else if !matches!(self.task, Task::Clear | Task::Tidy) {
            self.task = Task::Idle;
        }
    }

    /// Free for the year's work: nothing to do, or only tidying the field
    /// in the down time (`Task::Tidy`), which gives way to it.
    fn idle(&self) -> bool {
        matches!(self.task, Task::Idle | Task::Tidy)
    }

    /// Starts a sweep outward from the building, over the farm's land.
    pub fn begin(&mut self, task: Task, pose: &Pose, world: &World, (others, radius): (Vec<(f32, f32)>, i32)) {
        self.others = others;
        self.radius = radius;
        let span = (self.radius * 2 + 1) as usize;
        self.task = task;
        self.heap.clear();
        self.seen.clear();
        self.seen.resize(span * span, false);
        self.front = 8.0;
        // Seed with the ring of pixels just outside the building.
        pose.pixels(1.6, |x, y, _, _| {
            if !pose.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0) {
                self.push(pose.x, pose.y, x, y, world);
            }
        });
        if task == Task::Sow {
            self.plan_field(pose, world);
        }
    }

    /// Picks this year's field: the flood, run to the cap, taking every free
    /// pixel it reaches. It goes on past roads, paths and bare rock, sand or
    /// gravel (they stay unsown, the field carrying on beyond them), stops
    /// at water, buildings and a pasture. Then the field is put in sowing order: swaths
    /// SWATH furrows wide along the way the barn faces, back and forth, the
    /// furrows' pixels side by side at each step.
    fn plan_field(&mut self, pose: &Pose, world: &World) {
        let (cx, cy) = (pose.x, pose.y);
        let span = self.radius * 2 + 1;
        let (ox, oy) = (cx as i32 - self.radius, cy as i32 - self.radius);
        let (rx, ry, rr) = self.ring_at;
        self.plan.clear();
        (self.next, self.fell, self.forest_ahead) = (0, 0, false);
        (self.sown_at_plan, self.replan) = (self.sown, false);
        // (Pixels beside a road are fenced, not sown: they do not count.)
        let mut field = 0;
        while let Some(Reverse((_, packed))) = self.heap.pop() {
            let (x, y) = ((packed & 0xFFFF) as i32, (packed >> 16) as i32);
            let (lx, ly) = (x - ox, y - oy);
            if lx < 0 || ly < 0 || lx >= span || ly >= span || self.seen[(ly * span + lx) as usize] {
                continue;
            }
            self.seen[(ly * span + lx) as usize] = true;
            let i = world.idx(x as usize, y as usize);
            let (ground, cover) = (world.ground[i], world.cover[i]);
            let pasture = self.crop >= CATTLE && (x as f32 - rx).powi(2) + (y as f32 - ry).powi(2) < (rr * 1.3).powi(2);
            if cover >= C_PORCH || is_water(ground) || !passable(ground) || pasture {
                continue;
            }
            // (Kept ground: passed over, as a path is.)
            if is_laid(ground) || world.wear[i] >= WEAR_NO_SOW || self.keeps(x, y) {
                self.spread(cx, cy, x, y, world);
                continue;
            }
            // (Across bare rock, sand and gravel to the grass beyond, sowing
            // none of it: a barn on the rock by a mountain's foot sowed
            // nothing before 2026-11-30.)
            self.spread(cx, cy, x, y, world);
            if !is_arable(ground) || is_crop(cover) {
                continue;
            }
            self.forest_ahead |= world.canopy[i] != 0;
            self.plan.push((x as u16, y as u16));
            // (A tenth more than the cap, for what is trodden into paths or
            // built on before the sower gets there.)
            field += !by_road(world, x, y) as u32;
            if field >= FIELD_CAP + FIELD_CAP / 10 {
                break;
            }
        }
        self.heap.clear();
        let (fx, fy) = (pose.dx, pose.dy);
        self.plan.sort_by_key(|&(x, y)| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let across = (py * fx - px * fy).round() as i32;
            let row = across.div_euclid(SWATH);
            let along = (px * fx + py * fy).round() as i32;
            (row, if row & 1 == 0 { along } else { -along }, across)
        });
    }

    /// Fells the trees round a pixel of the field (a patch of five).
    /// A unit of sowing. The sower sows the next step of the field in order,
    /// up to SWATH pixels across the swath (felling the trees there first, if
    /// the others have not); the
    /// others fell the trees further along the rows, and have nothing to
    /// do once there are none.
    fn sow(&mut self, cx: f32, cy: f32, world: &mut World, sower: bool) -> Step {
        if !sower {
            let mut k = self.fell.max(self.next);
            while let Some(&(x, y)) = self.plan.get(k) {
                if world.canopy[world.idx(x as usize, y as usize)] != 0 {
                    (self.fell, self.at) = (k + 1, (x as f32 + 0.5, y as f32 + 0.5));
                    return Step::Tree(x as i32, y as i32);
                }
                k += 1;
            }
            (self.fell, self.forest_ahead) = (k, false);
            return Step::Done;
        }
        let mut cast = 0;
        while let Some(&(x, y)) = self.plan.get(self.next) {
            let (x, y) = (x as i32, y as i32);
            let i = world.idx(x as usize, y as usize);
            let (ground, cover) = (world.ground[i], world.cover[i]);
            // Built on, trodden into a path or sown since the field was picked.
            if cover >= C_PORCH || is_water(ground) || !is_arable(ground) || world.wear[i] >= WEAR_NO_SOW || is_crop(cover) || self.keeps(x, y) {
                self.next += 1;
                continue;
            }
            let here = (x as f32 + 0.5, y as f32 + 0.5);
            // (A step ends where the swath's next pixel lies apart from this one.)
            if cast > 0 && (here.0 - self.at.0).abs().max((here.1 - self.at.1).abs()) > SWATH as f32 {
                return Step::Sown;
            }
            if cast == 0 {
                let (hx, hy) = (here.0 - self.at.0, here.1 - self.at.1);
                if hx.abs().max(hy.abs()) > 0.1 {
                    let d = hx.hypot(hy);
                    self.heading = (hx / d, hy / d);
                }
                self.at = here;
                self.front = (here.0 - cx).hypot(here.1 - cy);
            }
            if world.canopy[i] != 0 {
                if cast > 0 {
                    return Step::Sown;
                }
                // (Sown once it is felled.)
                return Step::Tree(x, y);
            }
            self.next += 1;
            // Where the field meets a road, its edge is fenced instead of sown.
            if by_road(world, x, y) {
                world.cover[i] = C_FIELD_FENCE;
                world.touch(x as usize, y as usize);
                continue;
            }
            // (The line between its two crops wanders as its land's does.)
            let across = self.second.filter(|&(_, dx, dy)| {
                let (bx, by) = bent(x as f32, y as f32);
                (bx - cx) * dx + (by - cy) * dy > 0.0
            });
            let crop = match across {
                Some((other, ..)) => other,
                // Round a pasture, potatoes.
                _ if self.crop >= CATTLE => POTATO,
                _ => self.crop,
            };
            world.set_field(x as usize, y as usize, crop * 8 + STAGE_SOWN);
            self.sown += 1;
            cast += 1;
            if self.sown >= FIELD_CAP {
                self.task = Task::Idle;
                return Step::Sown;
            }
            if cast == SWATH {
                return Step::Sown;
            }
        }
        if cast > 0 {
            return Step::Sown;
        }
        self.replan = self.sown < FIELD_CAP && self.sown > self.sown_at_plan;
        self.task = Task::Idle;
        Step::Done
    }

    /// Does a building near keep this pixel (`kept`)?
    fn keeps(&self, x: i32, y: i32) -> bool {
        self.kept.iter().any(|p| p.owns(x as f32 + 0.5, y as f32 + 0.5))
    }

    fn push(&mut self, cx: f32, cy: f32, x: i32, y: i32, world: &World) {
        if !world.inside(x, y) {
            return;
        }
        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let d2 = dx * dx + dy * dy;
        if d2 > ((self.radius - 1) * (self.radius - 1)) as f32 || !owns(cx, cy, &self.others, x as f32 + 0.5, y as f32 + 0.5) {
            return;
        }
        // Distance, bent by smooth noise so the worked area grows in lobes
        // rather than a perfect disc, plus a little grain for a ragged edge.
        let lobes = 0.62 + 0.76 * vnoise(x as f32 / 17.0, y as f32 / 17.0, 31);
        let d = d2.sqrt();
        // Sowing goes round forest to open grass first, unless it is close in.
        let forest = self.task == Task::Sow && d > FIELD_CLEAR_NEAR && world.canopy[world.idx(x as usize, y as usize)] != 0;
        let detour = if forest { FIELD_FOREST_DETOUR } else { 0.0 };
        let prio = ((d * lobes + detour) * 8.0) as u32 + hash2(x as u32, y as u32, 31) % 28;
        self.heap.push(Reverse((prio, (y as u32) << 16 | x as u32)));
    }

    /// Is this villager one of the sowers - or may they take a sower's place
    /// (one not seen sowing lately)? With `claim`, they take it.
    pub fn sower(&mut self, id: u32, tick: u64, claim: bool) -> bool {
        let slot = self.sowers.iter().position(|&s| s == id).or_else(|| self.sowers_seen.iter().position(|&t| tick > t + SOWER_STALE));
        if let Some(k) = slot.filter(|_| claim) {
            (self.sowers[k], self.sowers_seen[k]) = (id, tick);
        }
        slot.is_some()
    }

    /// Does one unit of work (`sower`: one sowing, when it is sowing time).
    pub fn work(&mut self, cx: f32, cy: f32, world: &mut World, sower: bool) -> Step {
        if self.task == Task::Sow {
            return self.sow(cx, cy, world, sower);
        }
        if self.task == Task::Fence {
            while let Some(&(x, y)) = self.ring.get(self.ring_built) {
                self.ring_built += 1;
                if !world.inside(x as i32, y as i32) {
                    continue;
                }
                let i = world.idx(x as usize, y as usize);
                if world.cover[i] >= C_PORCH || is_water(world.ground[i]) {
                    continue;
                }
                world.cover[i] = C_FENCE;
                world.canopy[i] = 0;
                world.touch(x as usize, y as usize);
                self.front = (x as f32 - cx).hypot(y as f32 - cy);
                return Step::Fenced;
            }
            // The ring is closed: the trees inside are felled and any old
            // field let go back to grass for grazing, and the first animals
            // are let in.
            let (rx, ry, radius) = self.ring_at;
            let r = (radius * 0.9) as i32;
            let mut felled = 0;
            for dy in -r..=r {
                for dx in -r..=r {
                    let (x, y) = (rx as i32 + dx, ry as i32 + dy);
                    if dx * dx + dy * dy <= r * r && world.inside(x, y) {
                        let i = world.idx(x as usize, y as usize);
                        felled += (world.canopy[i] != 0) as u32;
                        world.canopy[i] = 0;
                        if is_field(world.cover[i]) {
                            world.cover[i] = C_NONE;
                            world.touch(x as usize, y as usize);
                        }
                    }
                }
            }
            if felled > 0 {
                world.touch(rx as usize, ry as usize);
            }
            self.fenced = true;
            self.herd = 2;
            self.task = Task::Idle;
            return Step::Grazed(felled);
        }
        let span = self.radius * 2 + 1;
        let (ox, oy) = (cx as i32 - self.radius, cy as i32 - self.radius);
        while let Some(Reverse((_, packed))) = self.heap.pop() {
            let (x, y) = ((packed & 0xFFFF) as i32, (packed >> 16) as i32);
            let (lx, ly) = (x - ox, y - oy);
            if lx < 0 || ly < 0 || lx >= span || ly >= span {
                continue;
            }
            let s = (ly * span + lx) as usize;
            if self.seen[s] {
                continue;
            }
            let i = world.idx(x as usize, y as usize);
            let (ground, cover) = (world.ground[i], world.cover[i]);
            // (Loose stones are no obstacle to clearing: they are mined.)
            if (cover >= C_PORCH && !(cover == C_STONES && matches!(self.task, Task::Clear | Task::Tidy))) || is_water(ground) || !passable(ground) {
                self.seen[s] = true;
                continue;
            }
            // How far from the building this pixel is: where the workers gather.
            let here = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            match self.task {
                // (Every sweep goes across whatever open ground lies between -
                // a road, bare rock - and works only its own pixels: since
                // 2026-11-30, the field beyond rock or a road reaped too.)
                Task::Harvest => {
                    self.seen[s] = true;
                    self.spread(cx, cy, x, y, world);
                    if !is_ripe(cover) {
                        continue;
                    }
                    world.set_field(x as usize, y as usize, C_STUBBLE);
                    self.front = here;
                    return Step::Reaped(fertility(ground), crop_of(cover));
                }
                Task::Clear => {
                    // Enough for a full field next year (the trees and
                    // stones felled and mined counted as they are set to).
                    if !self.short_of_land() {
                        self.task = Task::Idle;
                        self.heap.clear();
                        return Step::Done;
                    }
                    self.seen[s] = true;
                    self.spread(cx, cy, x, y, world);
                    if !is_arable(ground) {
                        continue;
                    }
                    if cover == C_STONES {
                        self.front = here;
                        return Step::Stone(x, y);
                    }
                    if world.canopy[i] == 0 {
                        continue;
                    }
                    self.front = here;
                    return Step::Tree(x, y);
                }
                Task::Tidy => {
                    self.seen[s] = true;
                    self.spread(cx, cy, x, y, world);
                    let stone = cover == C_STONES;
                    if !(stone || world.canopy[i] != 0) || !in_field(world, x, y) {
                        continue;
                    }
                    self.front = here;
                    return if stone { Step::Stone(x, y) } else { Step::Tree(x, y) };
                }
                Task::Mow => {
                    self.seen[s] = true;
                    self.spread(cx, cy, x, y, world);
                    if !is_arable(ground) {
                        continue;
                    }
                    // Grass, or stubble grown back over; never a crop, a tree or a path.
                    if is_crop(cover) || (cover != C_NONE && cover != C_STUBBLE) || world.canopy[i] != 0 || world.wear[i] >= WEAR_NO_SOW {
                        continue;
                    }
                    world.set_field(x as usize, y as usize, C_STUBBLE);
                    self.mown += 1;
                    self.front = here;
                    if self.mown >= MOW_DAY_PX {
                        self.task = Task::Idle;
                        self.heap.clear();
                    }
                    return Step::Mown(self.mown.is_multiple_of(MOW_PX_PER_HAY));
                }
                Task::Idle | Task::Fence | Task::Sow => return Step::Done,
            }
        }
        self.task = Task::Idle;
        Step::Done
    }

    fn spread(&mut self, cx: f32, cy: f32, x: i32, y: i32, world: &World) {
        self.push(cx, cy, x + 1, y, world);
        self.push(cx, cy, x - 1, y, world);
        self.push(cx, cy, x, y + 1, world);
        self.push(cx, cy, x, y - 1, world);
    }
}
