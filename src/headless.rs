//! Runs the game without a window: scripted scenarios that write PNG screenshots.

use crate::config::*;
use crate::render::{Camera, Frame, Renderer};
use crate::sim::building::{Kind, Pose};
use crate::sim::Game;
use crate::time::{Clock, SEASON_NAMES};
use std::path::Path;
use std::time::Instant;

pub struct Args {
    pub scenario: String,
    pub seed: u64,
    pub ticks: u64,
    pub out: String,
    pub size: usize,
}

/// Writes the frame as a PNG, each pixel enlarged `scale` times.
pub fn save_png(frame: &Frame, path: &Path, scale: usize) {
    let (w, h) = (frame.w * scale, frame.h * scale);
    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let p = frame.px[(y / scale) * frame.w + x / scale];
            buf[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&p);
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("create output directory");
    }
    image::save_buffer(path, &buf, w as u32, h as u32, image::ColorType::Rgba8).expect("write png");
    println!("wrote {}", path.display());
}

/// Renders one view of the game and saves it.
pub fn shot(game: &Game, renderer: &mut Renderer, x: f32, y: f32, zoom: i32, name: &str, out: &str) {
    let mut frame = Frame::new(480, 270);
    let cam = Camera { x, y, zoom };
    renderer.warm_up(game, &cam, &frame);
    renderer.render(game, &cam, &mut frame, 1.0 / 30.0);
    save_png(&frame, &Path::new(out).join(format!("{name}.png")), 2);
}

pub fn run(args: &Args) {
    let t0 = Instant::now();
    let mut game = Game::new(args.size, args.seed);
    println!("world {}x{} generated in {:.0} ms", args.size, args.size, t0.elapsed().as_secs_f64() * 1000.0);
    let mut renderer = Renderer::new();
    let c = args.size as f32 / 2.0;
    match args.scenario.as_str() {
        "map" => {
            for zoom in ZOOMS {
                shot(&game, &mut renderer, c, c, zoom, &format!("map_z{zoom}"), &args.out);
            }
            // The same spot through the year.
            for (i, name) in ["spring", "summer", "autumn", "winter"].iter().enumerate() {
                game.clock.tick = (i as u64 * SEASON_DAYS as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
                shot(&game, &mut renderer, c + 500.0, c + 300.0, 1, &format!("map_{name}"), &args.out);
                shot(&game, &mut renderer, c + 1250.0, c + 200.0, 1, &format!("forest_{name}"), &args.out);
            }
        }
        "village" => {
            build_village(&mut game, c, c);
            let total = if args.ticks == 0 { YEAR_TICKS as u64 } else { args.ticks };
            let shots = 8;
            let t0 = Instant::now();
            for k in 1..=shots {
                while game.clock.tick - Clock::new().tick < total * k / shots {
                    game.tick();
                }
                println!(
                    "day {:>3} {:<6} {:>4.0}%  pop {:>4}  food {:>5}  arrived {:>4}  starved {:>3}  ({:.3} ms/tick)",
                    game.clock.day(),
                    SEASON_NAMES[game.clock.season()],
                    game.clock.day_frac() * 100.0,
                    game.npcs.len(),
                    game.food,
                    game.arrived,
                    game.starved,
                    t0.elapsed().as_secs_f64() * 1000.0 / (total * k / shots) as f64
                );
                shot(&game, &mut renderer, c, c, 1, &format!("village_{k}_z1"), &args.out);
                shot(&game, &mut renderer, c, c, 2, &format!("village_{k}_z2"), &args.out);
            }
        }
        "look" => {
            // The village at chosen moments of the day and year.
            build_village(&mut game, c, c);
            for (day, frac, name) in [
                (2, 0.50, "spring_noon"),
                (2, 0.77, "spring_dusk"),
                (2, 0.93, "spring_night"),
                (5, 0.50, "summer_noon"),
                (7, 0.50, "autumn_noon"),
                (9, 0.74, "winter_dusk"),
                (10, 0.50, "winter_noon"),
            ] {
                let target = day as u64 * DAY_TICKS as u64 + (frac * DAY_TICKS as f32) as u64;
                while game.clock.tick < target {
                    game.tick();
                }
                shot(&game, &mut renderer, c, c, 1, &format!("look_{name}"), &args.out);
            }
            shot(&game, &mut renderer, c, c, 4, "look_winter_noon_z4", &args.out);
        }
        other => {
            eprintln!("unknown scenario '{other}'");
            std::process::exit(2);
        }
    }
}

/// A small scripted town around (cx, cy): hall, a ring of houses facing it,
/// farms further out and two fire pits.
pub fn build_village(game: &mut Game, cx: f32, cy: f32) {
    let mut place = |kind: Kind, angle: f32, radius: f32, turn: f32| {
        let (s, c) = angle.to_radians().sin_cos();
        let (fs, fc) = (angle + 180.0 + turn).to_radians().sin_cos();
        let pose = Pose { kind, x: cx + c * radius, y: cy + s * radius, dx: fc, dy: fs };
        if let Err(e) = game.place(pose) {
            println!("  could not place {} at {:.0} deg: {e}", kind.name(), angle);
        }
    };
    place(Kind::TownHall, 0.0, 0.0, -90.0);
    for (i, a) in [20.0, 52.0, 85.0, 118.0, 150.0, 195.0, 232.0, 268.0, 300.0, 335.0].iter().enumerate() {
        place(Kind::House, *a, 62.0 + (i % 3) as f32 * 9.0, (i as f32 * 37.0) % 30.0 - 15.0);
    }
    for (i, a) in [5.0, 70.0, 135.0, 215.0, 285.0, 320.0].iter().enumerate() {
        place(Kind::House, *a, 100.0 + (i % 2) as f32 * 12.0, (i as f32 * 53.0) % 40.0 - 20.0);
    }
    for a in [40.0, 130.0, 220.0, 310.0] {
        place(Kind::Farm, a, 185.0, 0.0);
    }
    place(Kind::FirePit, 100.0, 36.0, 0.0);
    place(Kind::FirePit, 250.0, 44.0, 0.0);
}
