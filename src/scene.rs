//! The title screen's scene (the owner, 2026-11-24): not a game, a town of
//! its own behind the menu, at dusk, its people about. Built out (the
//! owner, later the same day: "a lot more built out", "more dynamic angles
//! for buildings and roads"): a road that swings across it, lanes off the
//! road at their own angles, rows of houses turned along them, a tavern by
//! a lake with its fishing dock, the hall and its market, workshops,
//! stores, pens, fire pits, watchtowers, a wood all round. The same every
//! start but for the weather: half the time a summer thunderstorm, rain
//! and far thunder, never a strike. Nothing in it grows, no one comes, the
//! dead never do.

use crate::config::*;
use crate::render::{Camera, Frame, Renderer};
use crate::sim::building::{Kind, Pose};
use crate::sim::npc::Cargo;
use crate::sim::Game;
use crate::time::Clock;
use crate::world::{World, G_DEEP, G_ROAD, G_WATER};

/// The scene's map edge (room about it for a frame 2048 wide), and how far
/// in its town stands: the camera looks at (320, 320) of the town as laid
/// out below, the middle of the map.
const SIZE: usize = 2048;
const IN: f32 = 704.0;
const CENTRE: (f32, f32) = (320.0 + IN, 320.0 + IN);
/// The part of a day it plays through, over and over: from a little before
/// sunset into the first dark.
const DUSK: (f32, f32) = (0.85, 0.93);
/// Game ticks a second of the scene.
const TICKS_A_SECOND: f32 = 12.0;
/// A passing horse cart's pace, in world pixels a second; and the seconds
/// between one and the next, at least and at most.
const CART_SPEED: f32 = 18.0;
const CART_GAP: (f32, f32) = (9.0, 16.0);
/// Seconds of the scene run before it is first shown: its people come from
/// the hall in that time, and most gather at the tavern.
const WARM_SECONDS: u32 = 110;
/// Where the road runs at `x`: no straight line - it swings down across
/// the town from the north-west to the south-east, with a small waver on it.
pub fn road_y(x: f32) -> f32 {
    let t = x - IN;
    300.0 + IN + 38.0 * ((t - 320.0) / 125.0).sin() + 5.0 * (t / 31.0).sin()
}

/// The lanes off the road (the owner, 2026-11-24: "more dynamic angles for
/// buildings and roads"), each a run of points in the town's own terms:
/// north-east up to the hall, a back lane north off it, one south-east to
/// the far houses, one north-west past the tavern's neighbours, a path
/// down to the dock, and one north behind the menu to the top of the frame.
const LANES: [&[(f32, f32)]; 8] = [
    &[(432.0, 331.0), (470.0, 292.0), (522.0, 252.0), (588.0, 208.0), (680.0, 178.0)],
    &[(470.0, 292.0), (452.0, 244.0), (428.0, 198.0), (418.0, 140.0)],
    &[(458.0, 338.0), (482.0, 382.0), (528.0, 424.0), (600.0, 452.0)],
    &[(216.0, 274.0), (182.0, 236.0), (128.0, 206.0), (40.0, 186.0)],
    &[(122.0, 259.0), (104.0, 300.0), (118.0, 338.0)],
    &[(300.0, 296.0), (318.0, 244.0), (346.0, 204.0), (396.0, 160.0)],
    // South along the lake's east shore, and a short one east of the hall.
    &[(352.0, 309.0), (342.0, 362.0), (318.0, 410.0), (296.0, 480.0)],
    &[(600.0, 333.0), (640.0, 372.0), (700.0, 392.0)],
];

/// The rows of houses along the lanes: the lane, the side they stand on
/// (1 its left as it runs, -1 its right), how far along it the row starts
/// and ends, and the kind. Each faces the lane, turned as it turns.
const ROWS: [(usize, f32, f32, f32, Kind); 16] = [
    (0, 1.0, 22.0, 150.0, Kind::House),
    (0, -1.0, 60.0, 250.0, Kind::House),
    (0, 1.0, 190.0, 270.0, Kind::TownHouse),
    (1, 1.0, 30.0, 150.0, Kind::House),
    (1, -1.0, 40.0, 150.0, Kind::House),
    (2, 1.0, 14.0, 150.0, Kind::House),
    (2, -1.0, 30.0, 170.0, Kind::House),
    (3, 1.0, 10.0, 180.0, Kind::House),
    (3, -1.0, 20.0, 170.0, Kind::House),
    (5, 1.0, 30.0, 150.0, Kind::House),
    (5, -1.0, 60.0, 150.0, Kind::House),
    (2, 1.0, 160.0, 230.0, Kind::House),
    (6, 1.0, 24.0, 170.0, Kind::House),
    (6, -1.0, 36.0, 170.0, Kind::House),
    (7, 1.0, 20.0, 100.0, Kind::House),
    (7, -1.0, 30.0, 100.0, Kind::House),
];

/// The town's other buildings: the kind, where, and the way its front
/// faces in degrees (0 east, 90 south, 270 north) - none square to the
/// frame but the tavern's neighbour the dock, which the shore sets.
const TOWN: [(Kind, f32, f32, f32); 30] = [
    // The tavern between the road and the water, its door to the road.
    (Kind::Tavern, 196.0, 316.0, 285.0),
    (Kind::FirePit, 236.0, 258.0, 100.0),
    // The hall at the head of the north-east lane, the market before it.
    (Kind::TownHall, 640.0, 232.0, 205.0),
    (Kind::Market, 492.0, 300.0, 315.0),
    (Kind::Market, 508.0, 288.0, 315.0),
    (Kind::Market, 444.0, 296.0, 240.0),
    (Kind::Well, 478.0, 318.0, 135.0),
    // Workshops south of the road at the right, their backs to the wood.
    (Kind::Smithy, 410.0, 372.0, 290.0),
    (Kind::Bakery, 528.0, 362.0, 255.0),
    (Kind::Mill, 566.0, 392.0, 240.0),
    (Kind::Carpenter, 440.0, 420.0, 320.0),
    (Kind::Brewery, 612.0, 290.0, 200.0),
    (Kind::Weaver, 632.0, 414.0, 280.0),
    (Kind::Tannery, 676.0, 300.0, 210.0),
    (Kind::Potter, 156.0, 296.0, 280.0),
    // Stores by the road.
    (Kind::Warehouse, 372.0, 220.0, 150.0),
    (Kind::StorageYard, 548.0, 318.0, 285.0),
    (Kind::StorageYard, 268.0, 222.0, 110.0),
    (Kind::Stable, 590.0, 440.0, 250.0),
    // Sheep in their pen south of the lake lane, pigs up by the wood.
    (Kind::SheepFarm, 392.0, 446.0, 285.0),
    (Kind::PigFarm, 168.0, 152.0, 100.0),
    (Kind::Bakery, 286.0, 262.0, 20.0),
    // The north-west end: an alehouse for the houses there, a forager and
    // a woodcutter at the wood's edge.
    (Kind::Alehouse, 96.0, 232.0, 120.0),
    (Kind::Woodcutter, 60.0, 150.0, 100.0),
    (Kind::Forager, 250.0, 170.0, 80.0),
    (Kind::FirePit, 500.0, 214.0, 60.0),
    (Kind::FirePit, 516.0, 398.0, 300.0),
    // Watch over the road at either end, and the graves on the hill.
    (Kind::Tower, 30.0, 246.0, 180.0),
    (Kind::Tower, 690.0, 352.0, 0.0),
    (Kind::Graveyard, 560.0, 150.0, 170.0),
];

/// How many live in it.
const PEOPLE: u32 = 120;

/// How near a point is to a lane's line, and the lane's heading there
/// (None beyond its ends' reach).
fn lane_at(lane: &[(f32, f32)], along: f32) -> Option<((f32, f32), (f32, f32))> {
    let mut left = along;
    for w in lane.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let len = dx.hypot(dy);
        if left <= len {
            let t = left / len;
            return Some(((w[0].0 + dx * t, w[0].1 + dy * t), (dx / len, dy / len)));
        }
        left -= len;
    }
    None
}

pub struct Scene {
    pub game: Game,
    pub renderer: Renderer,
    pub cam: Camera,
    /// Ticks owed to the game, a frame's share at a time.
    owed: f32,
    /// The day it plays, at dusk.
    day: u32,
    /// The buildings kept stocked: the tavern, the fire pit, the houses.
    stocked: Vec<u16>,
    /// The horse carts on the road: where each is along it, which way it
    /// goes (1 east, -1 west) and its load; seconds till the next sets out;
    /// how many have.
    carts: Vec<(f32, f32, Option<Cargo>)>,
    next_cart: f32,
    carts_sent: u32,
    /// Half the width of the frame last drawn: carts set out and leave just
    /// beyond it.
    half_w: f32,
    /// Smoke let build up before the first frame drawn.
    smoked: bool,
}

/// A building at (x, y) of the town as laid out.
fn pose(kind: Kind, x: f32, y: f32, dx: f32, dy: f32) -> Pose {
    Pose { mirror: false, span: 0, kind, x: x + IN, y: y + IN, dx, dy }
}

impl Scene {
    /// The scene, rainy or dry.
    pub fn new(rain: bool) -> Scene {
        let mut world = World::blank(SIZE);
        // The menu stands over the middle (world x 233 to 407, y 242 to
        // 397, at any window): the tavern, the lake and its dock at the left,
        // the hall, the market and the workshops at the right, houses along
        // every lane, the road swinging across between them, woods about.
        // The lake south of the road at the left, deep in its middle.
        let (lx, ly, rx, ry) = (150.0 + IN, 405.0 + IN, 125.0f32, 58.0f32);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let (u, v) = ((x as f32 - lx) / rx, (y as f32 - ly) / ry);
                // (Its shore not a true ellipse: a few slow bays and points.)
                let a = v.atan2(u);
                let d = (u * u + v * v) / (1.0 + 0.08 * (3.0 * a).sin() + 0.05 * (5.0 * a + 1.3).sin()).powi(2);
                if d < 1.0 {
                    world.ground[y * SIZE + x] = if d < 0.45 { G_DEEP } else { G_WATER };
                }
            }
        }
        // The road, edge to edge.
        for x in 0..SIZE {
            let y = road_y(x as f32);
            for dy in -2..=2 {
                world.ground[(y as i32 + dy) as usize * SIZE + x] = G_ROAD;
            }
        }
        // The lanes, narrower: trodden three wide.
        for lane in LANES {
            let mut along = 0.0;
            while let Some(((x, y), _)) = lane_at(lane, along) {
                for (ox, oy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    world.ground[((y + IN) as i32 + oy) as usize * SIZE + ((x + IN) as i32 + ox) as usize] = G_ROAD;
                }
                along += 0.5;
            }
        }
        // Is a point clear of the road and the lanes by `d`?
        let off_the_ways = |x: f32, y: f32, d: f32| {
            (road_y(x + IN) - IN - y).abs() >= d
                && LANES.iter().all(|lane| {
                    let mut along = 0.0;
                    while let Some(((lx, ly), _)) = lane_at(lane, along) {
                        if (lx - x).hypot(ly - y) < d {
                            return false;
                        }
                        along += 6.0;
                    }
                    true
                })
        };
        // Trees: a wood all round, thinning into the town - single trees
        // and clumps between its houses (a building's own ground is cleared
        // as it is put up), none on the ways.
        for k in 0..30_000u32 {
            let h = |s: u32| crate::rng::hash01(k, s, 0x7F);
            let (x, y) = (-700.0 + h(1) * 2040.0, -700.0 + h(2) * 2040.0);
            // (How far out of the town's middle, the frame's shape: 0 in it, 1 at its edge.)
            let out = ((x - 340.0) / 380.0).powi(2) + ((y - 310.0) / 210.0).powi(2);
            if h(4) > 0.035 + out * 0.5 || !off_the_ways(x, y, 9.0) {
                continue;
            }
            world.plant(x + IN, y + IN, 3.0 + h(3) * 3.0);
        }
        let mut game = Game::with_world(world, 7);
        (game.autonomy, game.raids, game.trader_day, game.settlers_due) = (false, false, u32::MAX, -1.0e9);
        let face = |deg: f32| (deg.to_radians().cos(), deg.to_radians().sin());
        let mut stocked = Vec::new();
        // The hall first (the first building must be it), then the rest.
        for (kind, x, y, deg) in TOWN.iter().copied().filter(|t| t.0 == Kind::TownHall).chain(TOWN.iter().copied().filter(|t| t.0 != Kind::TownHall)) {
            let (dx, dy) = face(deg);
            stocked.extend(game.place_built(pose(kind, x, y, dx, dy)).ok());
        }
        // (Its hut on the shore, the pier out over the lake.)
        let dock = game.fit_dock(pose(Kind::Dock, 132.0, 338.0, 0.0, -1.0));
        let _ = game.place_built(dock);
        // The rows: a house every plot along its lane, set back from it and
        // facing it; where something stands already, none.
        for (lane, side, from, to, kind) in ROWS {
            let (plot, back) = if kind == Kind::TownHouse { (44.0, 20.0) } else { (23.0, 17.0) };
            let mut along = from;
            while along <= to {
                if let Some(((x, y), (ux, uy))) = lane_at(LANES[lane], along) {
                    // (Left of the lane as it runs is (uy, -ux); the house faces back at it.)
                    let (nx, ny) = (uy * side, -ux * side);
                    stocked.extend(game.place_built(pose(kind, x + nx * back, y + ny * back, -nx, -ny)).ok());
                }
                along += plot;
            }
        }
        // Its people: not the hall's start.
        game.npcs.clear();
        game.add_settlers(PEOPLE);
        let day = Scene::evening(rain);
        game.clock = Clock { tick: day as u64 * DAY_TICKS as u64 + (DUSK.0 * DAY_TICKS as f32) as u64 };
        // (One already on its way, in sight at the left.)
        let mut scene = Scene { game, renderer: Renderer::new(), cam: Camera { x: CENTRE.0, y: CENTRE.1, zoom: 1 }, owed: 0.0, day, stocked, carts: vec![(120.0 + IN, 1.0, Some(Cargo::Wood))], next_cart: CART_GAP.0, carts_sent: 1, half_w: 240.0, smoked: false };
        scene.stock();
        for _ in 0..WARM_SECONDS * 30 {
            scene.step(1.0 / 30.0);
        }
        scene
    }

    /// A summer day whose evening is all a thunderstorm with no strike, or
    /// all dry: the first such from a summer's start.
    fn evening(rain: bool) -> u32 {
        let summer = SEASON_DAYS;
        (summer..summer + 400 * 4 * SEASON_DAYS)
            .filter(|d| (d / SEASON_DAYS) % 4 == 1)
            .find(|&d| {
                let at = |f: f32| Clock { tick: d as u64 * DAY_TICKS as u64 + (f * DAY_TICKS as f32) as u64 }.weather();
                let samples = (0..=8).map(|k| at(DUSK.0 + (DUSK.1 - DUSK.0) * k as f32 / 8.0));
                if rain {
                    Clock::strike_tick(d).is_none() && samples.into_iter().all(|w| w.rain > 0.6 && w.storm)
                } else {
                    samples.into_iter().all(|w| w.rain == 0.0 && w.wet < 0.1)
                }
            })
            .unwrap_or(summer)
    }

    /// Ale at the tavern, wood at the fire and the hearths, food in the
    /// pantries: what the town would carry there.
    fn stock(&mut self) {
        for &i in &self.stocked {
            for (c, n) in [(Cargo::Ale, 30), (Cargo::Wood, 8), (Cargo::Bread, 6)] {
                let _ = self.game.put(i, c, n);
            }
        }
        self.game.set_stock(Cargo::Food, 2_000);
        self.game.set_stock(Cargo::Ale, 200);
        self.game.set_stock(Cargo::Wood, 500);
    }

    /// The scene `dt` seconds on: its town's ticks, the evening begun again
    /// once it has run its course.
    pub fn step(&mut self, dt: f32) {
        self.owed += dt.min(0.1) * TICKS_A_SECOND;
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            self.game.tick();
        }
        if self.game.clock.day_frac() >= DUSK.1 || self.game.clock.day() != self.day {
            self.game.clock.tick = self.day as u64 * DAY_TICKS as u64 + (DUSK.0 * DAY_TICKS as f32) as u64;
            self.stock();
        }
        // The carts along the road, off it once well out of sight; the next
        // set out from one end or the other, by turns.
        let dt = dt.min(0.1);
        for c in &mut self.carts {
            c.0 += c.1 * CART_SPEED * dt;
        }
        let (west, east) = (CENTRE.0 - self.half_w - 50.0, CENTRE.0 + self.half_w + 50.0);
        self.carts.retain(|c| (west - 10.0..east + 10.0).contains(&c.0));
        self.next_cart -= dt;
        if self.next_cart <= 0.0 {
            // (A load on every other one.)
            const LOADS: [Option<Cargo>; 4] = [Some(Cargo::Wood), None, Some(Cargo::Barrels), None];
            let load = LOADS[self.carts_sent as usize % LOADS.len()];
            self.carts.push(if self.carts_sent.is_multiple_of(2) { (west, 1.0, load) } else { (east, -1.0, load) });
            self.carts_sent += 1;
            self.next_cart = CART_GAP.0 + (CART_GAP.1 - CART_GAP.0) * crate::rng::hash01(self.carts_sent, 0, 0xCA);
        }
        self.renderer.passing = self.carts.iter().map(|&(x, dir, load)| {
            let ahead = x + dir * 2.0;
            let heading = (road_y(ahead) - road_y(x)).atan2(ahead - x);
            (x, road_y(x) + 1.0, heading, load)
        }).collect();
    }

    /// Draws the scene into `frame`, centred.
    pub fn draw(&mut self, frame: &mut Frame, dt: f32) {
        self.half_w = frame.w as f32 / 2.0;
        if !self.smoked {
            self.renderer.warm_up(&self.game, &self.cam, frame);
            self.smoked = true;
        }
        self.renderer.render(&self.game, &self.cam, frame, dt);
    }
}
