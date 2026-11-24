//! The title screen's scene (the owner, 2026-11-24): not a game, a little
//! town of its own behind the menu - a tavern by a lake, its fishing dock,
//! a few houses, a fire pit, a road along the shore - at dusk, its people
//! about. The same every start but for the weather: half the time a summer
//! thunderstorm, rain and far thunder, never a strike. Nothing in it grows,
//! no one comes, the dead never do.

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
/// Where the road runs at `x`.
fn road_y(x: f32) -> f32 {
    290.0 + IN + 5.0 * ((x - IN) / 80.0).sin()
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
        // the houses at the right, the road across between them, woods about.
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
        // Woods along the top, and off at the bottom right.
        for k in 0..320u32 {
            let h = |s: u32| crate::rng::hash01(k, s, 0x7E);
            let (x, y) = if k % 2 == 0 { (40.0 + h(1) * 600.0, 150.0 + h(2) * 85.0) } else { (420.0 + h(1) * 220.0, 372.0 + h(2) * 110.0) };
            world.plant(x + IN, y + IN, 3.0 + h(3) * 3.0);
        }
        // Sparser woods farther out, for a frame wider than the town: not on
        // the town, nor the road.
        for k in 0..900u32 {
            let h = |s: u32| crate::rng::hash01(k, s, 0x7F);
            let (x, y) = (-700.0 + h(1) * 2040.0, -700.0 + h(2) * 2040.0);
            if ((40.0..640.0).contains(&x) && (140.0..490.0).contains(&y)) || (road_y(x + IN) - IN - y).abs() < 14.0 {
                continue;
            }
            world.plant(x + IN, y + IN, 3.0 + h(3) * 3.0);
        }
        let mut game = Game::with_world(world, 7);
        (game.autonomy, game.raids, game.trader_day, game.settlers_due) = (false, false, u32::MAX, -1.0e9);
        // The town hall far off to the right, out of sight: the stores.
        let _ = game.place_built(pose(Kind::TownHall, 900.0, 330.0, -1.0, 0.0));
        let mut stocked = Vec::new();
        // The tavern between the road and the water, its door to the road.
        stocked.extend(game.place_built(pose(Kind::Tavern, 200.0, 318.0, 0.0, -1.0)).ok());
        stocked.extend(game.place_built(pose(Kind::FirePit, 212.0, 266.0, 0.0, 1.0)).ok());
        // (Its hut on the shore, the pier out over the lake.)
        let dock = game.fit_dock(pose(Kind::Dock, 135.0, 335.0, 0.0, -1.0));
        let _ = game.place_built(dock);
        for (x, y, dy) in [(440.0, 262.0, 1.0), (478.0, 258.0, 1.0), (520.0, 264.0, 1.0), (450.0, 322.0, -1.0), (495.0, 328.0, -1.0), (160.0, 262.0, 1.0), (110.0, 258.0, 1.0)] {
            stocked.extend(game.place_built(pose(Kind::House, x, y, 0.0, dy)).ok());
        }
        // Its people: a dozen, not the hall's start.
        game.npcs.clear();
        game.add_settlers(12);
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
