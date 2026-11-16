//! Smoke from fires and chimneys, and flecks of ash and snow in the air. Purely
//! visual: none of this feeds back into the simulation.

use super::{Camera, Frame};
use crate::config::MAX_SMOKE;
use crate::rng::{hash2, smoothstep, Rng};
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
}

/// A speck drifting across the screen (framebuffer coordinates).
struct Fleck {
    x: f32,
    y: f32,
    speed: f32,
}

const ASH: usize = 36;
const FLECKS: usize = 300;

pub struct Particles {
    puffs: Vec<Puff>,
    flecks: Vec<Fleck>,
    rng: Rng,
    time: f32,
}

/// Wind in pixels per second; it wanders slowly.
/// The game's wind as a drift in pixels per second.
fn wind(game: &Game) -> (f32, f32) {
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
        for b in game.buildings.iter().flatten().filter(|b| b.built) {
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
                        self.puffs.push(Puff { x, y, vx: self.rng.range(-2.0, 2.0), vy: self.rng.range(-2.0, 2.0), age: 0.0, life: self.rng.range(8.0, 16.0), seed: self.rng.next_u64() as u32 });
                    }
                }
                continue;
            }
            // Where the smoke rises, in local (u, v) coordinates, and puffs per second.
            let Some((u, v)) = b.kind().chimney() else { continue };
            let rate = match b.kind() {
                Kind::FirePit if b.heat > 0 => 9.0,
                Kind::TownHall | Kind::Tavern | Kind::Bakery | Kind::Smithy => 3.0,
                k if k.is_home() && b.heat > 0 => 2.6,
                k if k.is_home() && b.residents > 0 && mealtime => 1.0,
                _ => continue,
            };
            if self.puffs.len() < MAX_SMOKE && self.rng.f32() < rate * dt / z {
                let (x, y) = (p.x - u * p.dy + v * p.dx, p.y + u * p.dx + v * p.dy);
                self.puffs.push(Puff {
                    x,
                    y,
                    vx: self.rng.range(-1.5, 1.5),
                    vy: self.rng.range(-1.5, 1.5),
                    age: 0.0,
                    life: self.rng.range(6.0, 13.0),
                    seed: self.rng.next_u64() as u32,
                });
            }
        }
        // And from the camp fires on the roads.
        for c in game.camps.iter().filter(|c| c.x >= x0 && c.y >= y0 && c.x <= x1 && c.y <= y1) {
            if self.puffs.len() < MAX_SMOKE && self.rng.f32() < 5.0 * dt / z {
                self.puffs.push(Puff {
                    x: c.x,
                    y: c.y,
                    vx: self.rng.range(-1.5, 1.5),
                    vy: self.rng.range(-1.5, 1.5),
                    age: 0.0,
                    life: self.rng.range(5.0, 10.0),
                    seed: self.rng.next_u64() as u32,
                });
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

    pub fn draw(&self, game: &Game, cam: &Camera, frame: &mut Frame) {
        let z = cam.zoom as f32;
        for p in &self.puffs {
            let t = p.age / p.life;
            let (fx, fy) = cam.to_frame(frame.w, frame.h, p.x, p.y);
            let r = ((1.2 + t * 5.5) / z).max(0.6);
            let alpha = ((1.0 - t).powf(1.3) * 150.0) as u32;
            // Dark where it leaves the fire, paler as it thins.
            let g = 56.0 + t.sqrt() * 84.0;
            let color = [g as u8, (g * 0.97) as u8, (g * 0.94) as u8];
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
    }
}

impl Default for Particles {
    fn default() -> Self {
        Self::new()
    }
}
