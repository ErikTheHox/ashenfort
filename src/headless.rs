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
        "village" | "settle" => {
            if args.scenario == "village" {
                build_village(&mut game, c, c);
            } else {
                // Only the town hall is marked: everything else is up to the villagers.
                let _ = game.place(Pose { kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 });
            }
            let total = if args.ticks == 0 { YEAR_TICKS as u64 } else { args.ticks };
            let shots = 8;
            let t0 = Instant::now();
            for k in 1..=shots {
                while game.clock.tick - Clock::new().tick < total * k / shots {
                    game.tick();
                }
                let count = |kind: Kind, built: bool| game.buildings.iter().flatten().filter(|b| b.kind() == kind && b.built == built).count();
                println!(
                    "day {:>3} {:<6} {:>4.0}%  pop {:>4}  homeless {:>2}  houses {:>3}  farms {:>2}  fires {:>2}  sites {:>2}  food {:>5}  arrived {:>4}  starved {:>3}  ({:.3} ms/tick)",
                    game.clock.day(),
                    SEASON_NAMES[game.clock.season()],
                    game.clock.day_frac() * 100.0,
                    game.npcs.len(),
                    game.homeless(),
                    count(Kind::House, true),
                    count(Kind::Farm, true),
                    count(Kind::FirePit, true),
                    game.sites.len(),
                    game.food,
                    game.arrived,
                    game.starved,
                    t0.elapsed().as_secs_f64() * 1000.0 / (total * k / shots) as f64
                );
                shot(&game, &mut renderer, c, c, 1, &format!("{}_{k}_z1", args.scenario), &args.out);
                shot(&game, &mut renderer, c, c, 2, &format!("{}_{k}_z2", args.scenario), &args.out);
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
        "bench" => bench(&mut game, &mut renderer, args),
        other => {
            eprintln!("unknown scenario '{other}'");
            std::process::exit(2);
        }
    }
}

/// Marks out a small town around (cx, cy) for the villagers to build: hall, a
/// ring of houses facing it, farms further out and two fire pits.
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

/// A town of about ten thousand: measures how long ticks and frames take.
fn bench(game: &mut Game, renderer: &mut Renderer, args: &Args) {
    let c = game.world.size as f32 / 2.0;
    let place = |game: &mut Game, kind: Kind, angle: f32, radius: f32| {
        let (s, co) = angle.sin_cos();
        game.place_built(Pose { kind, x: c + co * radius, y: c + s * radius, dx: -co, dy: -s }).is_ok()
    };
    place(game, Kind::TownHall, 0.0, 0.0);
    let (mut houses, mut farms, mut pits) = (0, 0, 0);
    // Rings of houses, a fire pit every so often, farms beyond.
    let mut radius = 50.0;
    while houses < 2000 && radius < 900.0 {
        let count = (std::f32::consts::TAU * radius / 22.0) as u32;
        for k in 0..count {
            let angle = k as f32 / count as f32 * std::f32::consts::TAU + radius * 0.37;
            if k % 24 == 11 {
                pits += place(game, Kind::FirePit, angle, radius) as u32;
            } else {
                houses += place(game, Kind::House, angle, radius) as u32;
            }
        }
        radius += 21.0;
    }
    let mut farm_radius = radius + 90.0;
    while farms < 250 && farm_radius < c - 100.0 {
        let count = (std::f32::consts::TAU * farm_radius / 150.0) as u32;
        for k in 0..count {
            farms += place(game, Kind::Farm, k as f32 / count as f32 * std::f32::consts::TAU, farm_radius) as u32;
        }
        farm_radius += 150.0;
    }
    // A ready-made town: nothing left for the villagers to found themselves.
    game.autonomy = false;
    game.npcs.clear();
    game.add_settlers(houses * HOUSE_CAPACITY as u32);
    game.food = 1_000_000;
    println!("town: {houses} houses, {pits} fire pits, {farms} farms, {} villagers, radius {radius:.0} px", game.npcs.len());

    // Paced like real play at the top speed, so background work has the same
    // time to finish as it would in the game.
    let total = if args.ticks == 0 { DAY_TICKS as u64 } else { args.ticks };
    let pace = std::time::Duration::from_secs_f64(1.0 / (TICKS_PER_SEC * SPEEDS[SPEEDS.len() - 1]) as f64);
    let mut times: Vec<f64> = Vec::with_capacity(total as usize);
    for _ in 0..total {
        let t = Instant::now();
        game.tick();
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        if let Some(rest) = pace.checked_sub(t.elapsed()) {
            std::thread::sleep(rest);
        }
    }
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    times.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f64| times[((times.len() - 1) as f64 * p) as usize];
    println!("tick ms: mean {mean:.3}  median {:.3}  p99 {:.3}  max {:.3}", pct(0.5), pct(0.99), pct(1.0));
    println!("  => {:.0} ticks per 60 fps frame fit in 16.6 ms (speed x8 needs 2.7)", 16.6 / mean);

    // The two costs behind the slow ticks: refreshing costs, and the map-wide field.
    let t = Instant::now();
    game.world.chunk_dirty.iter_mut().zip(&game.world.chunk_worn).for_each(|(d, w)| *d = *w);
    let worn = game.world.chunk_worn.iter().filter(|w| **w).count();
    game.nav.refresh(&mut game.world);
    let rebuild = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let field = crate::sim::nav::build_field(&game.nav.cost, game.nav.n, (game.nav.n / 2, game.nav.n / 2 + 4), None);
    println!("cost refresh of {worn} worn chunks {rebuild:.1} ms, map-wide flow field {:.1} ms ({} cells)", t.elapsed().as_secs_f64() * 1000.0, field.dir.len());

    let mut states = std::collections::BTreeMap::new();
    for n in &game.npcs {
        *states.entry(format!("{:?}", n.state)).or_insert(0u32) += 1;
    }
    println!("villagers by state: {states:?}");
    let count = |f: &dyn Fn(&crate::sim::npc::Npc) -> bool| game.npcs.iter().filter(|n| f(n)).count();
    println!(
        "homeless {}  jobless {}  no fire {}  hungry {}  starved {}",
        count(&|n| n.home == crate::sim::building::NONE),
        count(&|n| n.job == crate::sim::building::NONE),
        count(&|n| n.pit == crate::sim::building::NONE),
        count(&|n| n.hunger > 0),
        game.starved
    );

    for zoom in ZOOMS {
        let mut frame = Frame::new(480, 270);
        let cam = Camera { x: c, y: c, zoom };
        renderer.warm_up(game, &cam, &frame);
        let t = Instant::now();
        for _ in 0..30 {
            renderer.render(game, &cam, &mut frame, 1.0 / 60.0);
        }
        println!("render ms at zoom 1:{zoom}: {:.2}", t.elapsed().as_secs_f64() * 1000.0 / 30.0);
        save_png(&frame, &Path::new(&args.out).join(format!("bench_z{zoom}.png")), 2);
    }
}
