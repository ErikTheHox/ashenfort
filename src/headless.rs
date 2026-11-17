//! Runs the game without a window: scripted scenarios that write PNG screenshots.

use crate::config::*;
use crate::render::figure::{self, Act, Figure};
use crate::render::{Camera, Frame, Renderer};
use crate::sim::building::{Kind, Pose, NONE};
use crate::sim::npc::{Cargo, State};
use crate::sim::Game;
use crate::ui::{Input, Session, Tool};
use crate::time::{Clock, SEASON_NAMES};
use crate::world::{World, G_COAL, G_IRON, G_ROCK};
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
                shot(&game, &mut renderer, c + 1250.0, c + 200.0, 2, &format!("forest_{name}"), &args.out);
            }
            // The old roads' longest bridges, close up.
            let mut bridges = game.world.old_bridges.clone();
            bridges.sort_by(|a, b| ((b.1.0 - b.0.0).hypot(b.1.1 - b.0.1)).total_cmp(&(a.1.0 - a.0.0).hypot(a.1.1 - a.0.1)));
            for (k, &((ax, ay), (bx, by))) in bridges.iter().take(2).enumerate() {
                shot(&game, &mut renderer, (ax + bx) / 2.0, (ay + by) / 2.0, 2, &format!("map_old_bridge_{k}"), &args.out);
            }
            println!("old roads: {} bridges", bridges.len());
            // How much of the land is what.
            let w = &game.world;
            let mut ground = [0usize; crate::world::GROUND_KINDS];
            let mut trees = 0usize;
            for i in (0..w.ground.len()).step_by(7) {
                ground[w.ground[i] as usize] += 1;
                trees += (w.canopy[i] != 0) as usize;
            }
            let total = ground.iter().sum::<usize>() as f32 / 100.0;
            let parts: Vec<String> = crate::world::GROUND_NAMES.iter().zip(ground).map(|(n, g)| format!("{n} {:.1}%", g as f32 / total)).collect();
            println!("ground: {}", parts.join("  "));
            let nodes = |ore: u8| w.nodes.iter().filter(|n| n.2 == ore).count();
            println!("mine nodes: stone {} coal {} iron {}", nodes(crate::world::G_ROCK), nodes(crate::world::G_COAL), nodes(crate::world::G_IRON));
            // Dense forest: 64-pixel blocks at least nine tenths under trees.
            let blocks = w.size / 64;
            let mut dense = 0;
            for by in 0..blocks {
                for bx in 0..blocks {
                    let mut covered = 0;
                    for y in (by * 64..by * 64 + 64).step_by(4) {
                        for x in (bx * 64..bx * 64 + 64).step_by(4) {
                            covered += (w.canopy[y * w.size + x] != 0) as usize;
                        }
                    }
                    dense += (covered * 10 >= 256 * 9) as usize;
                }
            }
            println!("under trees: {:.1}% of the map; dense forest: {:.1}% of the map", trees as f32 / total, dense as f32 * 100.0 / (blocks * blocks) as f32);
        }
        "village" | "settle" => {
            // Nobody plays: a stand-in raises the garrisons and their levies.
            game.stand_in = true;
            if args.scenario == "village" {
                build_village(&mut game, c, c);
            } else {
                // Only the town hall is marked: everything else is up to the villagers.
                let _ = game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 });
            }
            let total = if args.ticks == 0 { YEAR_TICKS as u64 } else { args.ticks };
            let shots = 8;
            let t0 = Instant::now();
            for k in 1..=shots {
                while game.clock.tick - Clock::new().tick < total * k / shots {
                    game.tick();
                }
                let count = |kind: Kind| game.buildings.iter().flatten().filter(|b| b.kind() == kind && b.built).count();
                // How close the houses stand: the mean distance to the nearest other house.
                let homes: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::House).map(|b| (b.pose.x, b.pose.y)).collect();
                let near: f32 = homes
                    .iter()
                    .map(|a| homes.iter().filter(|b| *b != a).map(|b| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()).fold(f32::MAX, f32::min))
                    .sum::<f32>()
                    / homes.len().max(1) as f32;
                println!("house spacing {near:.0}");
                println!(
                    "day {:>3} {:<6}  villagers {:>4} pop {:>4} ({} children, {} homeless)  houses {} farms {} fires {} woodcutters {} foragers {} stores {} taverns {} markets {} mills {} bakeries {} docks {} mines {} smithies {} breweries {} carpenters {} logistics {} carts out {}/{} town houses {} horse farms {} horses {} guards {} posts {} wells {} dry {} water {} bridges {} sites {}  edible {} fish {} bread {} wood {} coal {} iron {} tools {} ale {} barrels {} carts {} coin {}  born {} arrived {} visitors {} stayed {} old {} starved {} frozen {} thirst {}  soldiers {} dead {} slain {} killed {} fallen {} burnt {}  ({:.2} ms/tick)",
                    game.clock.day(),
                    SEASON_NAMES[game.clock.season()],
                    game.villagers(),
                    game.npcs.len(),
                    game.children(),
                    game.homeless(),
                    count(Kind::House),
                    count(Kind::Farm),
                    count(Kind::FirePit),
                    count(Kind::Woodcutter),
                    count(Kind::Hunter),
                    count(Kind::Warehouse),
                    count(Kind::Tavern),
                    count(Kind::Market),
                    count(Kind::Mill),
                    count(Kind::Bakery),
                    count(Kind::Dock),
                    count(Kind::CoalMine) + count(Kind::IronMine),
                    count(Kind::Smithy),
                    count(Kind::Brewery),
                    count(Kind::Carpenter),
                    count(Kind::Logistics),
                    game.carts_out[0],
                    game.carts_out[1],
                    count(Kind::TownHouse),
                    game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Stable).map(|b| if b.built { b.workers as usize * 10 + 1 } else { 0 }).sum::<usize>(),
                    game.horses,
                    game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map_or(0, |b| b.workers),
                    count(Kind::GuardPost),
                    count(Kind::Well),
                    game.dry,
                    game.water,
                    count(Kind::Bridge),
                    game.sites.len(),
                    game.edible(),
                    game.fish,
                    game.bread,
                    game.wood,
                    game.coal,
                    game.iron,
                    game.tools,
                    game.ale,
                    game.barrels,
                    game.carts,
                    game.coin,
                    game.born,
                    game.arrived,
                    game.visitors,
                    game.stayed,
                    game.died_old,
                    game.starved,
                    game.frozen,
                    game.parched,
                    game.soldiers.len(),
                    game.skeletons.len(),
                    game.slain,
                    game.killed,
                    game.fallen,
                    game.burnt,
                    t0.elapsed().as_secs_f64() * 1000.0 / (total * k / shots) as f64
                );
                shot(&game, &mut renderer, c, c, 1, &format!("{}_{k}_z1", args.scenario), &args.out);
                shot(&game, &mut renderer, c, c, 2, &format!("{}_{k}_z2", args.scenario), &args.out);
            }
        }
        "look" => {
            // Nobody plays: a stand-in raises the garrisons and their levies.
            game.stand_in = true;
            // The village at chosen moments of the day and year.
            build_village(&mut game, c, c);
            for (day, frac, name) in [
                (3, 0.50, "spring_noon"),
                (3, 0.77, "spring_dusk"),
                (3, 0.93, "spring_night"),
                (12, 0.50, "summer_noon"),
                (19, 0.50, "autumn_noon"),
                (26, 0.72, "winter_dusk"),
                (27, 0.50, "winter_noon"),
            ] {
                let target = day as u64 * DAY_TICKS as u64 + (frac * DAY_TICKS as f32) as u64;
                while game.clock.tick < target {
                    game.tick();
                }
                shot(&game, &mut renderer, c, c, 1, &format!("look_{name}"), &args.out);
                println!("  {name}: {} talking of {} villagers", game.npcs.iter().filter(|n| n.state == State::Chat).count(), game.npcs.len());
            }
            shot(&game, &mut renderer, c, c, 4, "look_winter_noon_z4", &args.out);
        }
        "bench" => bench(&mut game, &mut renderer, args),
        "ui" => ui_shots(game, args),
        "gallery" => gallery(args),
        "farms" => {
            // Three farms side by side, sharing the land between them, at the
            // end of sowing and again in summer as the fields ripen.
            let mut world = World::blank(768);
            for y in (40..200).step_by(5) {
                for x in (380..740).step_by(5) {
                    world.plant(x as f32, y as f32, 4.0);
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 150.5, y: 384.5, dx: 1.0, dy: 0.0 });
            for y in [270.5, 300.5, 330.5, 440.5, 470.5, 500.5, 530.5, 560.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 90.5, y, dx: 1.0, dy: 0.0 });
            }
            for x in [420.5, 450.5, 480.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Farm, x, y: 384.5, dx: -1.0, dy: 0.0 });
            }
            game.add_settlers(20);
            game.set_stock(Cargo::Food, 100_000);
            game.set_stock(Cargo::Wood, 1_000);
            for (frac, name) in [(0.40, "farms_sown"), (0.55, "farms_summer")] {
                while game.clock.tick < (YEAR_TICKS as f32 * frac) as u64 {
                    game.tick();
                }
                let mut frame = Frame::new(480, 270);
                renderer.render(&game, &Camera { x: 450.0, y: 384.0, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 3);
            }
        }
        "pasture" => {
            // A farm on poor ground, a week on: the fence and the herd.
            let mut world = World::blank(512);
            world.ground.fill(crate::world::G_GRASS_DRY);
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 150.5, y: 256.5, dx: 1.0, dy: 0.0 });
            for y in [200.5, 230.5, 290.5, 320.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 210.5, y, dx: 1.0, dy: 0.0 });
            }
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Farm, x: 330.5, y: 256.5, dx: -1.0, dy: 0.0 });
            game.set_stock(Cargo::Wood, 300);
            for _ in 0..7 * DAY_TICKS + DAY_TICKS / 4 {
                game.tick();
            }
            let mut frame = Frame::new(320, 180);
            renderer.render(&game, &Camera { x: 300.0, y: 256.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("pasture.png"), 4);
        }
        "moment" => {
            // A house being built, with people watching; and the moment it
            // is finished: the crowd, the hearts, the flag.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 256.5, dx: 0.0, dy: 1.0 });
            for x in [120.5, 150.5, 180.5, 210.5, 300.5, 330.5, 360.5, 390.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 180.5, dx: 0.0, dy: 1.0 });
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 330.5, dx: 0.0, dy: -1.0 });
            }
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::FirePit, x: 200.5, y: 256.5, dx: 0.0, dy: 1.0 });
            game.set_stock(Cargo::Food, 3000);
            game.set_stock(Cargo::Wood, 400);
            let site = game.place(Pose { mirror: false, span: 0, kind: Kind::House, x: 150.5, y: 256.5, dx: 0.0, dy: 1.0 }).unwrap_or(0);
            let mut frame = Frame::new(240, 135);
            let cam = Camera { x: 170.0, y: 256.0, zoom: 1 };
            let mut watched = false;
            for _ in 0..6 * DAY_TICKS {
                game.tick();
                let built = game.buildings[site as usize].as_ref().is_some_and(|b| b.built);
                let watching = game.npcs.iter().filter(|n| n.state == State::Loiter && n.look == (150.5, 256.5)).count();
                if !built && !watched && watching >= 2 && game.clock.day_frac() > 0.3 && game.clock.day_frac() < 0.6 {
                    watched = true;
                    renderer.render(&game, &cam, &mut frame, 0.0);
                    save_png(&frame, &Path::new(&args.out).join("moment_watching.png"), 6);
                }
                if game.npcs.iter().filter(|n| n.state == State::Cheer).count() >= 3 {
                    for _ in 0..40 {
                        game.tick();
                    }
                    for _ in 0..8 {
                        renderer.render(&game, &cam, &mut frame, 0.2);
                    }
                    save_png(&frame, &Path::new(&args.out).join("moment_finished.png"), 6);
                    println!("{} cheering", game.npcs.iter().filter(|n| n.state == State::Cheer).count());
                    break;
                }
            }
        }
        "carts" => {
            // Haulers on the way with a hand cart and a horse cart, from a
            // yard by a woodcutter to the town hall; and the logistics center.
            let mut game = Game::with_world(World::blank(768), args.seed);
            game.autonomy = false;
            let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 384.5, dx: 1.0, dy: 0.0 }).unwrap_or(0);
            for y in [280.5, 310.5, 460.5, 490.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 140.5, y, dx: 1.0, dy: 0.0 });
            }
            let center = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Logistics, x: 330.5, y: 480.5, dx: 0.0, dy: -1.0 }).unwrap_or(0);
            let yard = game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 560.5, y: 384.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodcutter, x: 600.5, y: 430.5, dx: -1.0, dy: 0.0 });
            // Only the woodcutter's pair and the center's three: nobody else to carry.
            game.npcs.clear();
            game.add_settlers(5);
            game.set_stock(Cargo::Food, 600);
            game.set_stock(Cargo::Hay, 80);
            game.set_stock(Cargo::Wood, 0);
            game.put(center, Cargo::HorseCarts, 2);
            game.put(center, Cargo::Carts, 2);
            if let Some(b) = game.buildings[center as usize].as_mut() {
                b.horses = 6;
            }
            for _ in 0..DAY_TICKS + DAY_TICKS / 4 {
                game.tick();
            }
            game.put(yard, Cargo::Wood, 200);
            let mut frame = Frame::new(320, 180);
            // A loaded horse cart well on its way, and the center behind it.
            let mut at = (400.0, 420.0);
            for _ in 0..2400 {
                game.tick();
                if let Some(n) = game.npcs.iter().find(|n| n.cart == 2 && n.carry > 0 && n.x < 470.0) {
                    at = ((n.x + 330.0) / 2.0, (n.y + 470.0) / 2.0);
                    break;
                }
            }
            renderer.render(&game, &Camera { x: at.0, y: at.1, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("carts_on_the_way.png"), 4);
            let _ = hall;
            println!("{} hand carts and {} horse carts out, {} spare horses", game.carts_out[0], game.carts_out[1], game.spare_horses);
        }
        "market" => {
            // A market the villagers set up between two rows of houses, full
            // of goods: its stalls set out where there was room.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 220.5, dx: 0.0, dy: 1.0 });
            for (k, x) in [166.5, 192.5, 218.5, 294.5, 320.5, 346.5].into_iter().enumerate() {
                let (dx, dy) = if k % 2 == 0 { (0.0, 1.0) } else { (0.26, 0.966) };
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 300.5, dx, dy });
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 350.5, dx: 0.0, dy: -1.0 });
            }
            if let Ok(m) = game.place_built(Pose { mirror: false, span: 1, kind: Kind::Market, x: 256.5, y: 325.5, dx: 0.0, dy: -1.0 }) {
                if let Some(b) = game.buildings[m as usize].as_mut() {
                    b.goods[Cargo::Food as usize] = 120;
                }
            }
            game.clock.tick = DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(240, 135);
            renderer.render(&game, &Camera { x: 256.0, y: 325.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("market_loose.png"), 6);
        }
        "war" => {
            // A garrison levied and sent out to its rally flag: the soldiers in
            // formation by day, and their field camp by night.
            let mut game = Game::with_world(World::blank(1024), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 400.5, y: 512.5, dx: 0.0, dy: 1.0 });
            for y in [450.5, 480.5, 550.5, 580.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 340.5, y, dx: 1.0, dy: 0.0 });
            }
            let barracks = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Barracks, x: 480.5, y: 512.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            let archery = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Archery, x: 480.5, y: 600.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            // A war stable with raiders, their horses walked over from the hall.
            let stable = game.place_built(Pose { mirror: false, span: 0, kind: Kind::WarStable, x: 480.5, y: 420.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            if let Some(h) = game.hall.and_then(|h| game.buildings[h as usize].as_mut()) {
                h.horses = 10;
            }
            for (c, n) in [(Cargo::Swords, 10), (Cargo::Bows, 10), (Cargo::Arrows, 20), (Cargo::Hay, 20)] {
                game.put(stable, c, n);
            }
            let _ = game.apply(crate::sim::Command::Levy(stable, 10, true));
            game.add_settlers(40);
            game.set_stock(Cargo::Food, 3000);
            game.set_stock(Cargo::Water, 300);
            for (g, c) in [(barracks, Cargo::Spears), (barracks, Cargo::Shields), (archery, Cargo::Bows), (archery, Cargo::Arrows)] {
                game.put(g, c, 20);
            }
            game.coin = 3000;
            for g in [barracks, archery] {
                let _ = game.apply(crate::sim::Command::Levy(g, 8, true));
                let _ = game.apply(crate::sim::Command::Rally(g, Some((640.0, 512.0))));
            }
            let mut frame = Frame::new(240, 135);
            let cam = Camera { x: 600.0, y: 520.0, zoom: 1 };
            while game.clock.day_frac() < 0.55 || game.clock.day() < 1 {
                game.tick();
            }
            renderer.render(&game, &cam, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("war_rally.png"), 6);
            renderer.render(&game, &Camera { x: 470.0, y: 420.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("war_stable.png"), 6);
            while game.clock.day_frac() < 0.85 {
                game.tick();
            }
            for _ in 0..20 {
                renderer.render(&game, &cam, &mut frame, 0.1);
            }
            save_png(&frame, &Path::new(&args.out).join("war_camp.png"), 6);
            // The war map, zoomed out: a raid party coming in from the east.
            for k in 0..14 {
                let a = k as f32 * 2.4;
                game.skeletons.push(crate::sim::dead::Skeleton { id: 900 + k, x: 860.0 + a.cos() * 12.0, y: 500.0 + a.sin() * 12.0, hp: 3, wait: 0, prey: crate::sim::dead::Prey::None, reached: false, aim: u16::MAX, look: (400.0, 512.0), striking: false });
            }
            let wide = Camera { x: 620.0, y: 512.0, zoom: 4 };
            let noon = |game: &mut Game, day: u64| game.clock.tick = day * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
            for (name, day, war) in [("map_default", 20, false), ("map_war", 20, true), ("map_war_winter", 28, true)] {
                noon(&mut game, day);
                renderer.war_map = war;
                renderer.render(&game, &wide, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            }
            game.clock.tick += DAY_TICKS as u64 * 2 / 5;
            for _ in 0..20 {
                renderer.render(&game, &wide, &mut frame, 0.1);
            }
            save_png(&frame, &Path::new(&args.out).join("map_war_night.png"), 6);
            renderer.war_map = false;
            println!("{} soldiers, {} lances, camp: {}", game.soldiers.len(), game.lances.len(), game.buildings.iter().flatten().any(|b| b.kind() == Kind::FieldCamp));
        }
        "drain" => {
            // A river with marsh on its east bank and a drain mill on the
            // bank: its ditches dug, the marsh half dry, and drained.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 440.5, y: 256.5, dx: -1.0, dy: 0.0 });
            for y in 0..512usize {
                for x in 160..184usize {
                    game.world.ground[y * 512 + x] = crate::world::G_WATER;
                }
                // A ragged edge to the marsh.
                let edge = 300 + ((y as f32 * 0.07).sin() * 18.0 + (y as f32 * 0.19).cos() * 7.0) as usize;
                for x in 184..edge {
                    if (150..360).contains(&y) {
                        game.world.ground[y * 512 + x] = crate::world::G_MARSH;
                    }
                }
            }
            let m = game.place_built(Pose { mirror: false, span: 0, kind: Kind::DrainMill, x: 196.5, y: 256.5, dx: 1.0, dy: 0.0 }).unwrap_or(0);
            let mut frame = Frame::new(240, 135);
            let cam = Camera { x: 250.0, y: 256.0, zoom: 2 };
            let shot = |game: &mut Game, renderer: &mut Renderer, frame: &mut Frame, ticks: u64, name: &str| {
                for _ in 0..ticks {
                    game.tick();
                }
                renderer.render(game, &cam, frame, 0.0);
                save_png(frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            };
            shot(&mut game, &mut renderer, &mut frame, DITCH_TICKS + 40, "drain_ditches");
            let takes = game.buildings[m as usize].as_ref().and_then(|b| b.drain.as_ref()).map_or(0, |d| d.takes());
            shot(&mut game, &mut renderer, &mut frame, takes / 2, "drain_half");
            shot(&mut game, &mut renderer, &mut frame, takes / 2 + 200, "drain_done");
            println!("drain mill now a {}", game.buildings[m as usize].as_ref().map_or("?", |b| b.kind().name()));
        }
        "carry" => {
            // A site marked out in a wood: its felled trees lie by it in a
            // pile; haulers carry wood to it and logs to a fire pit.
            let mut world = World::blank(512);
            for y in (90..180).step_by(4) {
                for x in (280..380).step_by(4) {
                    world.plant(x as f32, y as f32, 4.0);
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 256.5, dx: 1.0, dy: 0.0 });
            for y in [200.5, 230.5, 290.5, 320.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 140.5, y, dx: 1.0, dy: 0.0 });
            }
            game.add_settlers(14);
            game.set_stock(Cargo::Food, 2000);
            game.set_stock(Cargo::Wood, 200);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::FirePit, x: 300.5, y: 256.5, dx: -1.0, dy: 0.0 });
            let _ = game.place(Pose { mirror: false, span: 0, kind: Kind::Warehouse, x: 330.5, y: 140.5, dx: 0.0, dy: 1.0 });
            for _ in 0..DAY_TICKS / 3 {
                game.tick();
            }
            let mut frame = Frame::new(240, 135);
            renderer.render(&game, &Camera { x: 290.0, y: 190.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("carry.png"), 6);
        }
        "flip" => {
            // Pairs placed plain and flipped (R/F): a horse farm, a brewery,
            // a war stable - each pair mirror images.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 440.5, dx: 0.0, dy: -1.0 });
            for (k, kind) in [Kind::Stable, Kind::Brewery, Kind::WarStable].into_iter().enumerate() {
                for (j, mirror) in [false, true].into_iter().enumerate() {
                    let (x, y) = (190.5 + j as f32 * 130.0, 150.5 + k as f32 * 75.0);
                    let _ = game.place_built(Pose { mirror, span: 0, kind, x, y, dx: 0.0, dy: 1.0 });
                }
            }
            let mut frame = Frame::new(240, 135);
            renderer.render(&game, &Camera { x: 256.0, y: 225.0, zoom: 2 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("flip.png"), 6);
        }
        "walls" => {
            // A wall laid straight and one laid at a slant, each with a gate,
            // villagers walking through; close up.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 420.5, dx: 0.0, dy: -1.0 });
            for (a, b) in [((60.0, 200.0), (250.0, 200.0)), ((280.0, 120.0), (460.0, 300.0))] {
                let pieces = game.wall_line(a, b);
                for p in &pieces {
                    let _ = game.place_built(*p);
                }
                let mid = pieces[pieces.len() / 2];
                let _ = game.place_built(Pose { kind: Kind::Gate, ..mid });
            }
            game.add_settlers(20);
            game.set_stock(Cargo::Food, 1000);
            for _ in 0..DAY_TICKS / 2 {
                game.tick();
            }
            // A moat dug along the first wall, a gap left at its gate.
            if let Some(w) = game.building_at(70.0, 200.0) {
                for p in game.moat_along(w) {
                    let _ = game.place_built(p);
                }
            }
            // A bent length, built; and one only marked out, going up.
            for p in game.wall_curve((300.0, 420.0), Some((380.0, 360.0)), (470.0, 420.0)) {
                let _ = game.place_built(p);
            }
            for p in game.wall_line((60.0, 300.0), (250.0, 330.0)) {
                let _ = game.apply(crate::sim::Command::Place(p));
            }
            for _ in 0..200 {
                game.tick();
            }
            let mut frame = Frame::new(240, 135);
            for (name, x, y) in [("walls_straight", 155.0, 200.0), ("walls_slant", 370.0, 210.0), ("walls_site", 155.0, 310.0), ("walls_curve", 385.0, 400.0)] {
                renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            }
            while game.clock.day_frac() < 0.9 {
                game.tick();
            }
            for _ in 0..20 {
                renderer.render(&game, &Camera { x: 155.0, y: 250.0, zoom: 1 }, &mut frame, 0.1);
            }
            save_png(&frame, &Path::new(&args.out).join("walls_night.png"), 6);
        }
        "camp" => {
            // Ten settlers with their wagon on the road by day; and a group
            // caught out by nightfall, in camp.
            let mut game = Game::with_world(World::blank(2048), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1024.5, y: 1024.5, dx: 1.0, dy: 0.0 });
            game.set_stock(Cargo::Food, 3000);
            let mut frame = Frame::new(320, 180);
            let centre = |game: &Game| {
                let group: Vec<_> = game.npcs.iter().filter(|n| n.party > 0 && !n.guest && n.on_the_way()).collect();
                let k = group.len().max(1) as f32;
                (group.iter().map(|n| n.x).sum::<f32>() / k, group.iter().map(|n| n.y).sum::<f32>() / k)
            };
            while game.clock.day_frac() < 0.5 {
                game.tick();
            }
            game.spawn_group(500.5, 1024.5, 10, None);
            for _ in 0..120 {
                game.tick();
            }
            let (x, y) = centre(&game);
            renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("camp_wagon.png"), 4);
            while game.clock.day_frac() < game.clock.schedule().2 - 0.03 {
                game.tick();
            }
            game.spawn_group(60.5, 1024.5, 10, None);
            let day = game.clock.day();
            while game.clock.day() == day {
                game.tick();
            }
            let (x, y) = game.camps.first().map_or((1024.0, 1024.0), |c| (c.x, c.y));
            for _ in 0..30 {
                renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.1);
            }
            save_png(&frame, &Path::new(&args.out).join("camp_night.png"), 4);
            println!("{} camps, {} on the way, {} horses", game.camps.len(), game.arriving(), game.horses);
        }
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
        let pose = Pose { mirror: false, span: 0, kind, x: cx + c * radius, y: cy + s * radius, dx: fc, dy: fs };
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
        game.place_built(Pose { mirror: false, span: 0, kind, x: c + co * radius, y: c + s * radius, dx: -co, dy: -s }).is_ok()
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
    game.add_settlers(houses * HOUSE_ADULTS as u32);
    for i in 0..game.buildings.len() {
        if game.buildings[i].as_ref().is_some_and(|b| b.kind() == Kind::House) {
            for _ in HOUSE_ADULTS..HOUSE_CAPACITY {
                game.add_child(i as u16);
            }
        }
    }
    game.set_stock(Cargo::Food, 1_000_000);
    game.set_stock(Cargo::Wood, 1_000_000);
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

/// What the player sees: the HUD, a farm's aura, a note on a house. Drives the
/// same `Session` the window does, with a made-up mouse.
fn ui_shots(game: Game, args: &Args) {
    let c = game.world.size as f32 / 2.0;
    let mut session = Session::new(64, args.seed);
    session.game = game;
    session.cam.x = c;
    session.cam.y = c;
    let mut frame = Frame::new(320, 180);
    let mut snap = |session: &mut Session, input: Input, name: &str| {
        session.frame(&input, 0.0, &mut frame);
        save_png(&frame, &Path::new(&args.out).join(format!("ui_{name}.png")), 3);
    };
    snap(&mut session, Input { mx: 160, my: 90, ..Default::default() }, "start");

    build_village(&mut session.game, c, c);
    let ticks = if args.ticks == 0 { 4 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 } else { args.ticks };
    for _ in 0..ticks {
        session.game.tick();
    }
    snap(&mut session, Input { mx: 160, my: 60, ..Default::default() }, "village");
    snap(&mut session, Input { mx: 10, my: 18, ..Default::default() }, "larder");
    session.people = true;
    snap(&mut session, Input { mx: 200, my: 100, ..Default::default() }, "people");
    session.people = false;
    // A store's goods, and what it gathers and sends away: the hall's, and
    // a warehouse's or a storage yard's if the village has one.
    for (kind, name) in [(Kind::TownHall, "store_hall"), (Kind::Warehouse, "store_warehouse"), (Kind::StorageYard, "store_yard")] {
        if let Some(i) = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind() == kind)) {
            session.store = Some(i as u16);
            snap(&mut session, Input { mx: 250, my: 70, ..Default::default() }, name);
        }
    }
    session.store = None;
    // The war panel, with a spearmen's garrison levied and its rally flag out.
    if let Some(g) = [(c + 140.0, c + 120.0), (c - 160.0, c + 140.0), (c + 160.0, c - 150.0)].iter().find_map(|&(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Barracks, x, y, dx: 0.0, dy: 1.0 }).ok()) {
        let _ = session.game.apply(crate::sim::Command::Levy(g, 20, true));
        let _ = session.game.apply(crate::sim::Command::Rally(g, Some((c + 60.0, c + 70.0))));
        let _ = session.game.apply(crate::sim::Command::SpawnPoint(Some((c - 60.0, c + 70.0))));
    }
    session.war = true;
    snap(&mut session, Input { mx: 250, my: 52, ..Default::default() }, "war_panel");
    session.war = false;
    // Hovering a house, wherever one ended up.
    if let Some(house) = session.game.buildings.iter().flatten().find(|b| b.built && b.kind() == Kind::House) {
        let (fx, fy) = session.cam.to_frame(320, 180, house.pose.x, house.pose.y);
        snap(&mut session, Input { mx: fx, my: fy, ..Default::default() }, "hover_house");
    }
    for (kind, name) in [(Kind::Farm, "hover_farm"), (Kind::TownHall, "hover_hall")] {
        if let Some(b) = session.game.buildings.iter().flatten().find(|b| b.built && b.kind() == kind) {
            let (fx, fy) = session.cam.to_frame(320, 180, b.pose.x, b.pose.y);
            snap(&mut session, Input { mx: fx.clamp(0, 319), my: fy.clamp(0, 179), ..Default::default() }, name);
        }
    }
    for (tool, mx, my, name) in [
        (Kind::Farm, 250, 70, "farm_aura"),
        (Kind::Farm, 60, 120, "farm_aura_2"),
        (Kind::Hunter, 260, 120, "hunter"),
        (Kind::Mine, 200, 50, "mine"),
        (Kind::CoalMine, 230, 120, "coal_mine"),
        (Kind::Warehouse, 100, 60, "warehouse"),
    ] {
        session.pick(Tool::Build(tool));
        snap(&mut session, Input { mx, my, ..Default::default() }, name);
    }
    // The card for the first building on the open menu (Industry), pointed at.
    let (tx, ty) = (135, 148);
    snap(&mut session, Input { mx: tx, my: ty, ..Default::default() }, "card");
    session.tool = Tool::None;
    session.cam.zoom = 4;
    snap(&mut session, Input { mx: 160, my: 60, ..Default::default() }, "zoomed_out");
}

/// One of every building, at several angles, on open ground: to see that each
/// can be told apart and that roofs are lit from one side whatever way they turn.
fn gallery(args: &Args) {
    let mut world = World::blank(1280);
    // A field each of rock, coal and iron for the mines.
    let mines = [(Kind::Mine, 120.5, G_ROCK), (Kind::CoalMine, 300.5, G_COAL), (Kind::IronMine, 480.5, G_IRON)];
    for (_, x0, ground) in mines {
        for y in 1030..1260 {
            for x in x0 as usize - 75..x0 as usize + 75 {
                world.ground[y * world.size + x] = ground;
            }
        }
    }
    let mut game = Game::with_world(world, args.seed);
    // A node for every mine to stand on: closer together than a map would have them.
    game.world.nodes = mines.iter().flat_map(|&(_, x, ground)| [(x, 1090.5, ground), (x, 1205.5, ground)]).collect();
    game.autonomy = false;
    // Everything else needs a town hall first. It stands with the other
    // kinds at twice the scale, which have rows of their own further down.
    if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 80.5, y: 820.5, dx: 0.0, dy: 1.0 }) {
        println!("  could not place TOWN HALL: {e}");
    }
    let kinds = [Kind::House, Kind::FirePit, Kind::Woodcutter, Kind::Hunter];
    for (i, kind) in kinds.iter().enumerate() {
        for (row, degrees) in [90.0f32, 20.0, 200.0, 315.0].iter().enumerate() {
            let (s, c) = degrees.to_radians().sin_cos();
            let pose = Pose { mirror: false, span: 0, kind: *kind, x: 48.0 + i as f32 * 56.0 + 0.5, y: 60.0 + row as f32 * 54.0 + 0.5, dx: c, dy: s };
            if let Err(e) = game.place_built(pose) {
                println!("  could not place {}: {e}", kind.name());
            }
        }
    }
    for (kind, x, _) in mines {
        for (k, (y, degrees)) in [(1090.5, 90.0f32), (1205.5, 300.0)].into_iter().enumerate() {
            let (s, c) = degrees.to_radians().sin_cos();
            let pose = Pose { mirror: false, span: 0, kind, x, y, dx: c, dy: s };
            match game.place_built(pose) {
                Ok(idx) => {
                    // Fill some of the storage slots, to see the blocks; and
                    // give it a fed pair of horses.
                    if let Some(b) = game.buildings[idx as usize].as_mut() {
                        b.stored = SLOT_UNITS * (k as u8 + 1);
                        (b.horsed, b.horses, b.yard_clear) = (true, HORSES_PER_MINE as u8, true);
                        let b = &*b;
                        b.restamp(&mut game.world);
                    }
                    // In the first row a miner is at work, so the pair walks the gin.
                    if k == 0
                        && let Some(n) = game.npcs.iter_mut().find(|n| n.job == NONE)
                    {
                        let door = game.buildings[idx as usize].as_ref().map_or((x, y), |b| b.door_px());
                        (n.job, n.state, n.x, n.y) = (idx, State::Work, door.0, door.1);
                    }
                }
                Err(e) => println!("  could not place {}: {e}", kind.name()),
            }
        }
    }
    game.clock.tick = DAY_TICKS as u64 / 2;
    let mut renderer = Renderer::new();
    // The market, stable, well, guard post and storage yard facing south and turned, and a
    // dock with its pier out over a pond; and the logistics center.
    for (y, degrees) in [(350.5, 90.0f32), (480.5, 30.0)] {
        let (s, c) = degrees.to_radians().sin_cos();
        if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Logistics, x: 590.5, y, dx: c, dy: s }) {
            println!("  could not place LOGISTICS: {e}");
        }
    }
    let w = &mut game.world;
    for y in 300..378 {
        for x in 420..520 {
            w.ground[y * w.size + x] = crate::world::G_WATER;
        }
    }
    for (kind, x) in [(Kind::Market, 70.5), (Kind::Stable, 190.5), (Kind::Well, 290.5), (Kind::GuardPost, 350.5), (Kind::StorageYard, 392.5)] {
        for (y, degrees) in [(350.5, 90.0f32), (480.5, 30.0)] {
            let (s, c) = degrees.to_radians().sin_cos();
            if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: c, dy: s }) {
                println!("  could not place {}: {e}", kind.name());
            }
        }
    }
    if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Dock, x: 470.5, y: 395.5, dx: 0.0, dy: 1.0 }) {
        println!("  could not place FISHING DOCK: {e}");
    }
    // A farm, a warehouse, the tavern and the workshops (the carpenter last), facing south and turned.
    let big = [(Kind::Farm, 220.5), (Kind::Warehouse, 350.5), (Kind::Tavern, 510.5), (Kind::Mill, 640.5), (Kind::Bakery, 730.5), (Kind::Smithy, 820.5), (Kind::Brewery, 920.5), (Kind::Carpenter, 1030.5)];
    for (kind, x) in big {
        for (y, degrees) in [(820.5, 90.0f32), (950.5, 20.0)] {
            let (s, c) = degrees.to_radians().sin_cos();
            if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: c, dy: s }) {
                println!("  could not place {}: {e}", kind.name());
            }
        }
    }
    // The homes, at twice the scale of the other buildings.
    for (kind, x, degrees) in [(Kind::House, 40.5, 90.0f32), (Kind::House, 84.5, 120.0), (Kind::TownHouse, 160.5, 90.0)] {
        let (s, c) = degrees.to_radians().sin_cos();
        if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind, x, y: 600.5, dx: c, dy: s }) {
            println!("  could not place {}: {e}", kind.name());
        }
    }
    // Something in store, for the storage yards' piles to show.
    let yards: Vec<u16> = (0..game.buildings.len() as u16).filter(|&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == Kind::StorageYard)).collect();
    for (cargo, share) in [(Cargo::Wood, 0.75), (Cargo::Stone, 0.5), (Cargo::Coal, 0.33), (Cargo::Iron, 0.25)] {
        for &y in &yards {
            game.put(y, cargo, (Kind::StorageYard.store_room(cargo as usize) as f32 * share) as u32);
        }
    }
    for (name, x, y) in [("gallery_top", 240.0, 135.0)] {
        let mut frame = Frame::new(480, 270);
        renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
        save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 3);
    }
    // Every pose of a grown villager: a row for each way it can face (south,
    // east, north, west), a column for each frame. Below the homes, and again
    // close up on bare grass.
    let hair = [104, 70, 42];
    let walker = (hair, [90, 96, 116], None);
    let carrier = (hair, [90, 96, 116], Some([126, 92, 58]));
    let woodcutter = (hair, [140, 66, 52], None);
    let builder = (hair, [132, 108, 72], None);
    let guard = ([150, 150, 160], [146, 44, 40], None);
    let mut poses = vec![(Act::Stand, 0, walker), (Act::Walk, 0, walker), (Act::Walk, 1, walker), (Act::Walk, 0, carrier)];
    for (act, who) in [(Act::Chop, woodcutter), (Act::Hammer, builder), (Act::Slash, guard)] {
        poses.extend((0..act.frames().0).map(|step| (act, step, who)));
    }
    for (name, w, h, x, y, scale) in [("gallery_people", 240, 135, 120.0, 640.0, 6), ("gallery_poses", 200, 72, 600.0, 600.0, 7)] {
        let mut frame = Frame::new(w, h);
        renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
        let top = h as i32 - 66;
        for face in 0..4u8 {
            for (col, &(act, step, (head, body, load))) in poses.iter().enumerate() {
                let fig = Figure { face, act, step, head, body, load, lamp: false, kit: figure::Kit::None };
                figure::draw(&mut frame, 10 + col as i32 * 13, top + face as i32 * 16, &fig);
            }
        }
        save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), scale);
    }
    // Four horses at each logistics center's rail, and six at each horse farm.
    for b in game.buildings.iter_mut().flatten() {
        match b.kind() {
            Kind::Logistics => b.horses = 4,
            Kind::Stable => b.horses = 6,
            _ => {}
        }
    }
    let big_shots = [("gallery_big", 600, 300.0, 885.0), ("gallery_workshops", 600, 835.0, 885.0), ("gallery_small", 640, 320.0, 410.0), ("gallery_mines", 480, 300.0, 1145.0)];
    for (name, w, x, y) in big_shots {
        let mut frame = Frame::new(w, 270);
        renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
        save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 3);
    }
    // At night: lit roof windows and doors.
    game.clock.tick = DAY_TICKS as u64 * 93 / 100;
    let mut frame = Frame::new(240, 70);
    renderer.render(&game, &Camera { x: 120.0, y: 605.0, zoom: 1 }, &mut frame, 0.0);
    save_png(&frame, &Path::new(&args.out).join("gallery_homes_night.png"), 6);
    for (name, w, x, y) in &big_shots[..3] {
        let mut frame = Frame::new(*w, 270);
        renderer.render(&game, &Camera { x: *x, y: *y, zoom: 1 }, &mut frame, 0.0);
        save_png(&frame, &Path::new(&args.out).join(format!("{name}_night.png")), 3);
    }
}
