//! Smoke from fires and chimneys, and flecks of ash and snow in the air. Purely
//! visual: none of this feeds back into the simulation.

use super::{Camera, Frame};
use crate::config::{MAX_SMOKE, SMOKE_PALE};
use crate::rng::{hash01, hash2, smoothstep, Rng};
use crate::sim::building::Kind;
use crate::sim::Game;

struct Puff {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    seed: u32,
    /// Not smoke: dust thrown up by wheels, or steam off a fire being put out.
    tint: Option<[u8; 3]>,
}

/// A speck drifting across the screen (framebuffer coordinates).
struct Fleck {
    x: f32,
    y: f32,
    speed: f32,
}

const ASH: usize = 36;
const FLECKS: usize = 300;
/// Rain streaks and splashes in view at the height of a shower, under a
/// heavy band (`super::rain_gust`); a lull keeps an eighth of them, and on
/// the whole about half are drawn.
const RAIN_MAX: u32 = 520;
/// How fast a rain streak falls, in screen heights a second: from the first
/// to the second (2026-11-20, the owner: slower - it was 1.4 to 2.4).
const RAIN_FALL: (f32, f32) = (0.6, 0.85);
/// Splashes come and go this many times a second (14 before 2026-11-20).
const RAIN_SPLASH_BEAT: f32 = 8.0;
const DUST: [u8; 3] = [178, 160, 124];
const STEAM: [u8; 3] = [222, 226, 230];
/// A crystal mine's blast: rock dust, grey-brown, for BLAST_DUST_TICKS.
const ROCK_DUST: [u8; 3] = [158, 150, 138];
const BLAST_DUST_TICKS: u64 = 120;
const SPLASHES_MAX: u32 = 100;

pub struct Particles {
    puffs: Vec<Puff>,
    flecks: Vec<Fleck>,
    rng: Rng,
    time: f32,
}

/// Wind in pixels per second; it wanders slowly.
/// The game's wind as a drift in pixels per second.
pub(super) fn wind(game: &Game) -> (f32, f32) {
    let (strength, toward) = game.clock.wind();
    let angle = toward * std::f32::consts::TAU;
    let speed = 2.0 + strength * 9.0;
    (angle.cos() * speed, angle.sin() * speed)
}

/// How hard it is snowing, 0..1: flurries through the winter.
fn snowfall(year_frac: f32, time: f32) -> f32 {
    let season = smoothstep(0.75, 0.78, year_frac) * (1.0 - smoothstep(0.90, 0.96, year_frac));
    season * (0.55 + 0.45 * (time * 0.03).sin())
}

impl Particles {
    pub fn new() -> Particles {
        let mut rng = Rng::new(0x5EED);
        let flecks = (0..FLECKS).map(|_| Fleck { x: rng.f32(), y: rng.f32(), speed: rng.range(0.6, 1.4) }).collect();
        Particles { puffs: Vec::new(), flecks, rng, time: 0.0 }
    }

    /// Emits and moves smoke for the buildings in view. `dt` is in seconds.
    pub fn update(&mut self, game: &Game, cam: &Camera, fw: usize, fh: usize, dt: f32) {
        self.time += dt;
        let (wx, wy) = wind(game);
        let z = cam.zoom as f32;
        let (ox, oy) = cam.origin(fw, fh);
        let margin = 70.0;
        let (x0, y0) = (ox as f32 - margin, oy as f32 - margin);
        let (x1, y1) = (ox as f32 + fw as f32 * z + margin, oy as f32 + fh as f32 * z + margin);

        // Smoke rises wherever something burns: lit fire pits, the hall, and
        // houses - a wisp at mealtimes when someone is home, a steady plume
        // while they are being heated.
        let t = game.clock.day_frac();
        let (rise, set) = game.clock.sun();
        let mealtime = t < rise + 0.06 || t > set - 0.12;
        // The workshops someone is at work in just now (counted once a frame).
        let mut working = vec![false; game.buildings.len()];
        for n in game.npcs.iter().filter(|n| n.state == crate::sim::npc::State::Work) {
            if let Some(w) = working.get_mut(n.job as usize) {
                *w = true;
            }
        }
        for (i, b) in game.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i, b))).filter(|(_, b)| b.built) {
            let p = &b.pose;
            if p.x < x0 || p.y < y0 || p.x > x1 || p.y > y1 {
                continue;
            }
            // A building on fire pours smoke from all over its roof.
            if b.burning > 0 {
                let r = b.kind().radius() * 0.6;
                for _ in 0..3 {
                    if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 10.0 * dt / z {
                        let (x, y) = (p.x + self.rng.range(-r, r), p.y + self.rng.range(-r, r));
                        self.puffs.push(Puff { x, y, vx: self.rng.range(-2.0, 2.0), vy: self.rng.range(-2.0, 2.0), age: 0.0, life: self.rng.range(8.0, 16.0), seed: self.rng.next_u64() as u32, tint: None });
                    }
                }
                continue;
            }
            // A damaged building is no building at work: no smoke (the owner,
            // 2026-12-16).
            if b.hurt() {
                continue;
            }
            // Where the smoke rises - turned and mirrored with the building,
            // on a cottage's own chimney - and puffs per second.
            let Some((x, y)) = p.chimney_point() else { continue };
            let rate = match b.kind() {
                Kind::FirePit if b.heat > 0 => 9.0,
                // A smokehouse smokes while there is a catch to smoke.
                Kind::Dock if b.made[0] > 0 && game.clock.season() != crate::time::WINTER => 3.0,
                Kind::CampFire if b.heat > 0 => 5.0,
                Kind::TownHall | Kind::Alehouse => 3.0,
                // A workshop only while someone works at its fire.
                Kind::Bakery | Kind::Smithy | Kind::Smelter | Kind::Weaponsmith | Kind::Brewery if working[i] => 3.0,
                // A burning kiln smoulders, thick and steady, for days.
                Kind::CharcoalBurner if b.kiln > 0 => 7.0,
                k if k.is_home() && b.heat > 0 => 2.6,
                k if k.is_home() && b.residents > 0 && mealtime => 1.0,
                _ => continue,
            };
            if self.puffs.len() < MAX_SMOKE && self.rng.f32() < rate * dt / z {
                self.puffs.push(Puff {
                    x,
                    y,
                    vx: self.rng.range(-1.5, 1.5),
                    vy: self.rng.range(-1.5, 1.5),
                    age: 0.0,
                    life: self.rng.range(6.0, 13.0),
                    seed: self.rng.next_u64() as u32,
                    tint: None,
                });
            }
        }
        // And from the camp fires on the roads.
        for c in game.camps.iter().filter(|c| c.people > 0 && c.x >= x0 && c.y >= y0 && c.x <= x1 && c.y <= y1) {
            if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 5.0 * dt / z {
                self.puffs.push(Puff {
                    x: c.x,
                    y: c.y,
                    vx: self.rng.range(-1.5, 1.5),
                    vy: self.rng.range(-1.5, 1.5),
                    age: 0.0,
                    life: self.rng.range(5.0, 10.0),
                    seed: self.rng.next_u64() as u32,
                    tint: None,
                });
            }
        }
        // Dust behind the carts on a dry road, out of winter.
        let weather = game.clock.weather();
        if weather.wet < 0.05 && game.clock.snow() < 0.05 {
            for n in game.npcs.iter().filter(|n| (n.cart > 0 || n.wagon) && n.next < n.path.len() && n.visible()) {
                let (x, y, _) = super::trail(n, if n.cart == 1 && !n.wagon { 7.0 } else { 20.0 });
                let rate = if n.cart == 1 && !n.wagon { 1.5 } else { 3.5 };
                if x >= x0 && y >= y0 && x <= x1 && y <= y1 && self.puffs.len() < MAX_SMOKE && self.rng.f32() < rate * dt / z {
                    let (x, y) = (x + self.rng.range(-2.0, 2.0), y + self.rng.range(-2.0, 2.0));
                    self.puffs.push(Puff { x, y, vx: self.rng.range(-1.0, 1.0), vy: self.rng.range(-1.0, 1.0), age: 0.0, life: self.rng.range(1.5, 3.0), seed: self.rng.next_u64() as u32, tint: Some(DUST) });
                }
            }
        }
        // Smoke off the burning edge of a forest fire, and steam where a
        // bucket line throws water on a building.
        for f in game.wildfires.iter().filter(|f| f.out == 0 && f.x >= x0 && f.y >= y0 && f.x <= x1 && f.y <= y1) {
            for _ in 0..2 {
                if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 8.0 * dt / z {
                    let a = self.rng.f32() * std::f32::consts::TAU;
                    let (x, y) = (f.x + a.cos() * f.radius, f.y + a.sin() * f.radius);
                    self.puffs.push(Puff { x, y, vx: self.rng.range(-2.0, 2.0), vy: self.rng.range(-2.0, 2.0), age: 0.0, life: self.rng.range(8.0, 14.0), seed: self.rng.next_u64() as u32, tint: None });
                }
            }
        }
        // Smoke off where a fire shell burst, while it burns and a while after.
        for b in game.blasts.iter().filter(|b| b.x >= x0 && b.y >= y0 && b.x <= x1 && b.y <= y1) {
            for _ in 0..2 {
                if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 14.0 * dt / z {
                    let a = self.rng.f32() * std::f32::consts::TAU;
                    let r = self.rng.f32() * b.ring(game.clock.tick).unwrap_or(crate::config::CANNON_FIRE);
                    self.puffs.push(Puff { x: b.x + a.cos() * r, y: b.y + a.sin() * r, vx: self.rng.range(-2.0, 2.0), vy: self.rng.range(-2.0, 2.0), age: 0.0, life: self.rng.range(4.0, 9.0), seed: self.rng.next_u64() as u32, tint: None });
                }
            }
        }
        // Dust out of a crystal mine's pit after a blast (`npc::dig`), for
        // a few seconds.
        for b in game.buildings.iter().flatten().filter(|b| b.blasted > 0 && b.pose.x >= x0 && b.pose.y >= y0 && b.pose.x <= x1 && b.pose.y <= y1) {
            if game.clock.tick.saturating_sub(b.blasted) < BLAST_DUST_TICKS {
                for _ in 0..3 {
                    if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 20.0 * dt / z {
                        let a = self.rng.f32() * std::f32::consts::TAU;
                        let r = self.rng.f32() * crate::config::SULPHUR_PIT * 0.6;
                        self.puffs.push(Puff { x: b.pose.x + a.cos() * r, y: b.pose.y + a.sin() * r, vx: a.cos() * 3.0, vy: a.sin() * 3.0, age: 0.0, life: self.rng.range(3.0, 6.0), seed: self.rng.next_u64() as u32, tint: Some(ROCK_DUST) });
                    }
                }
            }
        }
        // Steam out of the sulphur pits, worked or not - but for one under a
        // damaged sulphur mine, which shows nothing at work (2026-12-16).
        let still: Vec<(f32, f32, f32)> = game.buildings.iter().flatten().filter(|b| b.hurt() && b.kind() == Kind::SulphurMine).map(|b| (b.pose.x, b.pose.y, b.pose.radius())).collect();
        let under = |x: f32, y: f32| still.iter().any(|&(bx, by, r)| (bx - x).hypot(by - y) <= r + crate::config::SULPHUR_PIT);
        for &(x, y, _) in game.world.nodes.iter().filter(|n| n.2 == crate::world::ORE_SULPHUR && n.0 >= x0 && n.1 >= y0 && n.0 <= x1 && n.1 <= y1 && !under(n.0, n.1)) {
            if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 1.6 * dt / z {
                let (x, y) = (x + self.rng.range(-3.0, 3.0), y + self.rng.range(-3.0, 3.0));
                self.puffs.push(Puff { x, y, vx: self.rng.range(-1.0, 1.0), vy: self.rng.range(-1.0, 1.0), age: 0.0, life: self.rng.range(3.0, 6.0), seed: self.rng.next_u64() as u32, tint: Some(STEAM) });
            }
        }
        for n in game.npcs.iter().filter(|n| n.state == crate::sim::npc::State::Fire && n.path.len() <= n.next && (n.tx - n.x).hypot(n.ty - n.y) <= 1.0) {
            let Some(b) = game.buildings.get(n.dest as usize).and_then(|b| b.as_ref()) else { continue };
            if b.pose.x >= x0 && b.pose.y >= y0 && b.pose.x <= x1 && b.pose.y <= y1 && self.puffs.len() < MAX_SMOKE && self.rng.f32() < 0.6 * dt / z {
                let r = b.pose.radius() * 0.6;
                let (x, y) = (b.pose.x + self.rng.range(-r, r), b.pose.y + self.rng.range(-r, r));
                self.puffs.push(Puff { x, y, vx: self.rng.range(-1.0, 1.0), vy: self.rng.range(-1.0, 1.0), age: 0.0, life: self.rng.range(2.0, 4.0), seed: self.rng.next_u64() as u32, tint: Some(STEAM) });
            }
        }
        for p in self.puffs.iter_mut() {
            p.age += dt;
            // Puffs pick up the wind as they rise.
            let pickup = (p.age * 0.6).min(1.0);
            p.x += (p.vx + wx * pickup) * dt;
            p.y += (p.vy + wy * pickup) * dt;
        }
        self.puffs.retain(|p| p.age < p.life);

        // Flecks live in screen space: ash drifts on the wind, snow falls.
        let (sx, sy) = (wx / fw as f32 / z, wy / fh as f32 / z);
        for (i, f) in self.flecks.iter_mut().enumerate() {
            if i < ASH {
                f.x += sx * 1.5 * f.speed * dt;
                f.y += (sy * 1.5 + 0.01) * f.speed * dt;
            } else {
                f.x += (sx * 2.0 + 0.01 * (self.time * f.speed + i as f32).sin()) * dt;
                f.y += 0.11 * f.speed * dt;
            }
            f.x = f.x.rem_euclid(1.0);
            f.y = f.y.rem_euclid(1.0);
        }
    }

    /// `noise` and `gust`: the rain's heavy bands (`super::rain_gust`).
    /// `fine`: frame pixels to a pixel of the player's setting (`Renderer::fine`).
    pub fn draw(&self, game: &Game, cam: &Camera, noise: &[u8], gust: (f32, f32), fine: i32, frame: &mut Frame) {
        let z = cam.zoom as f32;
        for p in &self.puffs {
            let t = p.age / p.life;
            let (fx, fy) = cam.to_frame(frame.w, frame.h, p.x, p.y);
            let r = if p.tint.is_some() { ((0.8 + t * 3.0) / z).max(0.6) } else { ((1.2 + t * 5.5) / z).max(0.6) };
            let alpha = ((1.0 - t).powf(1.3) * if p.tint.is_some() { 90.0 } else { 150.0 }) as u32;
            // Dark where it leaves the fire, paler as it thins: pale
            // enough at its end to lie over sunlit ground as a haze, not
            // darken it as a shadow would (the owner, 2026-12-06: "the smoke
            // still have some artifact of shadow like properties before
            // disaperaing"; it ended at 140, darker than the painted grass).
            let g = 56.0 + t.sqrt() * SMOKE_PALE;
            let color = p.tint.unwrap_or([g as u8, (g * 0.97) as u8, (g * 0.94) as u8]);
            let ir = r.ceil() as i32;
            for dy in -ir..=ir {
                for dx in -ir..=ir {
                    let d2 = (dx * dx + dy * dy) as f32;
                    if d2 > r * r {
                        continue;
                    }
                    // Ragged rim.
                    if d2 > r * r * 0.4 && hash2((fx + dx) as u32, (fy + dy) as u32, p.seed) & 1 == 0 {
                        continue;
                    }
                    frame.blend(fx + dx, fy + dy, color, alpha);
                }
            }
        }
        let snowing = snowfall(game.clock.year_frac(), self.time);
        let snow_count = ((FLECKS - ASH) as f32 * snowing) as usize;
        for (i, f) in self.flecks.iter().enumerate().take(ASH + snow_count) {
            let (x, y) = ((f.x * frame.w as f32) as i32, (f.y * frame.h as f32) as i32);
            if i < ASH {
                frame.blend(x, y, [176, 170, 162], 84);
            } else {
                frame.blend(x, y, [236, 240, 244], 200);
            }
        }
        // Rain: streaks slanting with the wind, and drops splashing.
        let weather = game.clock.weather();
        let (fw, fh) = (frame.w as f32, frame.h as f32);
        if weather.rain > 0.0 {
            let slant = (wind(game).0 / 11.0).clamp(-0.6, 0.6);
            // (Drawn only where the band over that spot is heavy enough:
            // thick under a band, a few in a lull.)
            let (ox, oy) = cam.origin(frame.w, frame.h);
            let z = cam.zoom as f32;
            let heavy = |x: f32, y: f32, roll: u32| (roll & 255) as f32 / 255.0 < 0.12 + 0.88 * super::rain_gust(noise, gust, ox as f32 + x.rem_euclid(fw) * z, oy as f32 + y * z);
            // Zoomed out to finer frame pixels, a streak keeps its length
            // on screen (a line `fine` times as long, one pixel wide), and
            // `fine` times as many fall, so the rain looks as heavy.
            let len = 3 * fine;
            for i in 0..(RAIN_MAX as f32 * weather.rain * fine as f32) as u32 {
                let h = hash2(i, 0, 0x7A1);
                // (Screen heights a second, on real time: the same whatever
                // the game's speed, still while paused - `dt` is 0 then.)
                let speed = RAIN_FALL.0 + (h & 255) as f32 / 255.0 * (RAIN_FALL.1 - RAIN_FALL.0);
                let t = ((h >> 18) as f32 / 16383.0 + self.time * speed).fract();
                let (x, y) = ((hash2(i, 2, 0x7A1) & 0xFFFF) as f32 / 65535.0 * fw + slant * t * fh, t * fh);
                if !heavy(x, y, hash2(i, 1, 0x7A3)) {
                    continue;
                }
                for k in 0..len {
                    let a = 100 - (75 * k / len) as u32;
                    frame.blend((x - slant * k as f32).rem_euclid(fw) as i32, y as i32 - k, [184, 198, 212], a);
                }
            }
            let beat = (self.time * RAIN_SPLASH_BEAT) as u32;
            // (Anywhere on the frame, however large; zoomed out, more of
            // them and a little larger, as the streaks.)
            let size = (fine + 1) / 2;
            for i in 0..(SPLASHES_MAX as f32 * weather.rain * fine as f32) as u32 {
                let h = hash2(i, beat, 0x7A2);
                let (x, y) = ((h % frame.w as u32) as i32, (hash2(i, beat, 0x7A4) % frame.h as u32) as i32);
                if heavy(x as f32, y as f32, h >> 20) {
                    frame.rect_blend(x, y, size, size, [210, 220, 230], 130);
                }
            }
        }
        // Lightning: a jagged bolt from the sky down to the ground, in the
        // first bright moment of a strike.
        let (flash, seed) = game.clock.flash();
        if flash >= 0.8 {
            // Down to where it struck, if that is in view; else anywhere.
            let struck = game.strikes.iter().rev().find(|s| game.clock.tick >= s.2 && game.clock.tick - s.2 < 12).map(|s| cam.to_frame(frame.w, frame.h, s.0, s.1)).filter(|&(x, y)| x >= 0 && y >= 0 && x < frame.w as i32 && y < frame.h as i32);
            let (mut x, mut y) = (hash01(seed, 1, 3) * fw, 0.0f32);
            let end = struck.map_or((0.35 + hash01(seed, 2, 3) * 0.5) * fh, |s| s.1 as f32);
            if let Some((sx, _)) = struck {
                x = sx as f32 + (hash01(seed, 9, 3) - 0.5) * 30.0;
            }
            let aim = struck.map(|s| s.0 as f32);
            let mut k = 0;
            while y < end {
                let step = (3.0 + hash01(seed, k, 4) * 5.0).min(end - y).max(1.0);
                let wander = x + (hash01(seed, k, 5) - 0.5) * 9.0;
                // A bolt bound for a strike closes in on it as it comes down.
                let nx = aim.map_or(wander, |a| wander + (a - wander) * ((y + step) / end.max(1.0)).powi(2));
                for j in 0..step as i32 {
                    let f = j as f32 / step;
                    frame.glow((x + (nx - x) * f) as i32, (y + j as f32) as i32, [236, 236, 255]);
                }
                // Now and then a short fork off to the side.
                if k % 4 == 3 {
                    let side = if hash2(seed, k, 6) & 1 == 0 { 1.0 } else { -1.0 };
                    for j in 0..6 {
                        frame.glow((nx + side * j as f32) as i32, (y + step + j as f32 * 0.8) as i32, [200, 200, 240]);
                    }
                }
                (x, y, k) = (nx, y + step, k + 1);
            }
        }
    }
}

impl Default for Particles {
    fn default() -> Self {
        Self::new()
    }
}
