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
    pub layout: crate::world::Layout,
}

/// Writes the frame as a PNG, each pixel enlarged `scale` times.
pub fn save_png(frame: &Frame, path: &Path, scale: usize) {
    let (w, h) = (frame.pw() * scale, frame.ph() * scale);
    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let p = frame.px[(y / scale) * frame.pw() + x / scale];
            buf[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&p);
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("create output directory");
    }
    image::save_buffer(path, &buf, w as u32, h as u32, image::ColorType::Rgba8).expect("write png");
    println!("wrote {}", path.display());
}

/// The whole map at a glance, a pixel for each RELIEF_CELL square: its
/// ground (water, a stream or an old road if any runs through it), darker
/// under trees, lighter the higher the land.
pub fn atlas(w: &World, path: &Path) {
    use crate::world::*;
    let c = RELIEF_CELL;
    let n = w.size / c;
    let mut f = Frame::new(n, n);
    for cy in 0..n {
        for cx in 0..n {
            let mid = w.idx(cx * c + c / 2, cy * c + c / 2);
            let (mut g, mut road) = (w.ground[mid], false);
            for y in cy * c..cy * c + c {
                for x in cx * c..cx * c + c {
                    let h = w.ground[y * w.size + x];
                    if is_water(h) || (h == G_DITCH && !is_water(g)) {
                        g = h;
                    }
                    road |= is_road(h, w.wear[y * w.size + x]);
                }
            }
            let road = road && passable(g);
            let col: [f32; 3] = if road { [190.0, 130.0, 70.0] } else { match g {
                G_MOUNTAIN => [150.0, 150.0, 160.0],
                G_SEA | G_DEEP => [30.0, 60.0, 100.0],
                G_WATER => [50.0, 95.0, 145.0],
                G_DITCH => [110.0, 160.0, 190.0],
                G_ROCK | G_COAL | G_IRON | G_GRAVEL => [125.0, 115.0, 105.0],
                G_SAND => [200.0, 190.0, 140.0],
                G_GRASS_DRY => [140.0, 140.0, 75.0],
                G_DIRT => [130.0, 100.0, 70.0],
                _ => [75.0, 125.0, 55.0],
            } };
            let tree = if w.canopy[mid] != 0 && passable(g) && !road { 0.75 } else { 1.0 };
            let lit = tree * (0.75 + 0.6 * w.relief[cy * n + cx] as f32 / 255.0);
            f.px[cy * n + cx] = [(col[0] * lit).min(255.0) as u8, (col[1] * lit).min(255.0) as u8, (col[2] * lit).min(255.0) as u8, 255];
        }
    }
    save_png(&f, path, 1);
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
    // (These two load a save: no world is made for them.)
    match args.scenario.as_str() {
        "inspect" => return inspect(args),
        "raidmap" => return raid_map(args),
        "raidtrials" => return raid_trials(args),
        "svalley" => return s_valley(args),
        "frames" => return frames(args),
        "title" => return title_scene(args),
        "tools" => return tools_shots(args),
        "assault" => return assault(args),
        "explore" => return explore(args),
        "swords" => return swords(args),
        "supply" => return supply_cart(args),
        "wave" => return wave(args),
        "promo" => return crate::promo::run(args),
        #[cfg(not(target_arch = "wasm32"))]
        "war" => return crate::film::tune(args),
        #[cfg(not(target_arch = "wasm32"))]
        "trailer" => return crate::trailer::run(args),
        _ => {}
    }
    let t0 = Instant::now();
    let mut game = Game::start(&crate::sim::Setup { layout: args.layout, size: args.size, seed: args.seed, wave_later: 0 });
    println!("world {}x{} generated in {:.0} ms", args.size, args.size, t0.elapsed().as_secs_f64() * 1000.0);
    let mut renderer = Renderer::new();
    let c = args.size as f32 / 2.0;
    match args.scenario.as_str() {
        "map" => {
            atlas(&game.world, &Path::new(&args.out).join("map_atlas.png"));
            println!("layout: {}, {} old roads, {} ways in for the dead", game.world.layout.name(), game.world.roads(), game.world.raid_ways.len());
            println!("mountains: {:.1}% of the map", game.world.ground.iter().filter(|&&g| g == crate::world::G_MOUNTAIN).count() as f32 * 100.0 / game.world.ground.len() as f32);
            // The stoniest spot, close up: a field of loose stones.
            let per_row = game.world.size / CHUNK;
            if let Some((k, _)) = game.world.stone_count.iter().enumerate().max_by_key(|&(_, &n)| n) {
                let (sx, sy) = (((k % per_row) * CHUNK + CHUNK / 2) as f32, ((k / per_row) * CHUNK + CHUNK / 2) as f32);
                let all = game.world.stone_count.iter().map(|&n| n as u32).sum::<u32>();
                let under = (0..game.world.stones.len()).filter_map(|c| game.world.stone(c)).filter(|s| game.world.canopy[game.world.idx(s.x as usize, s.y as usize)] != 0).count();
                println!("loose stones: {all} ({under} under the trees); the stoniest chunk has {}", game.world.stone_count[k]);
                shot(&game, &mut renderer, sx, sy, 1, "map_stones", &args.out);
            }
            let (sx, sy) = game.world.start();
            for zoom in ZOOMS {
                shot(&game, &mut renderer, sx, sy, zoom, &format!("map_z{zoom}"), &args.out);
            }
            // The home hills, close up (`World::home_hills`): a node of each ore near the start.
            for &(x, y, ore) in &game.world.home {
                println!("home hills: ore {ore} {:.0} px from the start", (x - sx).hypot(y - sy));
                shot(&game, &mut renderer, x, y, 1, &format!("map_home_{ore}"), &args.out);
            }
            // The sulphur pit nearest the start, close up (`config::BLACK_POWDER`).
            let far = |n: &&(f32, f32, u8)| (n.0 - sx).hypot(n.1 - sy);
            if let Some(pit) = game.world.nodes.iter().filter(|n| n.2 == crate::world::ORE_SULPHUR).min_by(|a, b| far(a).total_cmp(&far(b))) {
                println!("sulphur: the nearest pit {:.0} px from the start", far(&pit));
                shot(&game, &mut renderer, pit.0, pit.1, 1, "map_sulphur", &args.out);
            }
            // And the crystal vein nearest it (`config::MAGIC`).
            if let Some(vein) = game.world.nodes.iter().filter(|n| n.2 == crate::world::ORE_CRYSTAL).min_by(|a, b| far(a).total_cmp(&far(b))) {
                println!("crystal: the nearest vein {:.0} px from the start", far(&vein));
                shot(&game, &mut renderer, vein.0, vein.1, 1, "map_crystal", &args.out);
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
            // How high the mountains stand on their own height map (drawn
            // by it, `peaks.rs`): the share of their squares over each height.
            {
                let hs: Vec<u16> = game.world.peaks.v.iter().map(|p| p[0]).filter(|&h| h > 0).collect();
                let share = |line: f32| hs.iter().filter(|&&h| h as f32 > line * 65535.0).count() as f32 * 100.0 / hs.len().max(1) as f32;
                let t = Instant::now();
                let again = crate::peaks::build(&game.world);
                println!("mountains' height map: {} squares, made in {:.0} ms", again.v.len(), t.elapsed().as_secs_f64() * 1000.0);
                println!("mountain heights: over 0.2 {:.0}%, 0.4 {:.0}%, 0.6 {:.0}%, 0.8 {:.0}%", share(0.2), share(0.4), share(0.6), share(0.8));
            }
            // A range by the north edge, deep in it: its ridges, at
            // midsummer and midwinter (the owner, 2026-11-27).
            {
                let w = &game.world;
                // (By the map's north edge: a walled map's range, not one
                // standing in the land.)
                let (sx, sy) = (w.size as f32 / 2.0, 900.0);
                let near = (0..w.size).step_by(8).flat_map(|y| (0..w.size).step_by(8).map(move |x| (x, y))).filter(|&(x, y)| {
                    // (Deep in a range: mountain 500 px round, not a spur.)
                    (0..8).all(|k| {
                        let a = k as f32 * std::f32::consts::TAU / 8.0;
                        let (px, py) = (x as f32 + a.cos() * 500.0, y as f32 + a.sin() * 500.0);
                        w.inside(px as i32, py as i32) && w.ground[w.idx(px as usize, py as usize)] == crate::world::G_MOUNTAIN
                    }) && w.ground[w.idx(x, y)] == crate::world::G_MOUNTAIN
                }).min_by_key(|&(x, y)| (x as i64 - sx as i64).pow(2) + (y as i64 - sy as i64).pow(2));
                if let Some((mx, my)) = near {
                    let (x, y) = (mx as f32, my as f32);
                    for (name, season) in [("summer", 1), ("winter", 3)] {
                        game.clock.tick = (season * SEASON_DAYS as u64 + SEASON_DAYS as u64 / 2) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
                        shot(&game, &mut renderer, x, y, 1, &format!("map_range_{name}"), &args.out);
                        shot(&game, &mut renderer, x, y, 2, &format!("map_range_{name}_z2"), &args.out);
                        shot(&game, &mut renderer, x, y, 4, &format!("map_range_{name}_z4"), &args.out);
                        shot(&game, &mut renderer, x, y, 16, &format!("map_range_{name}_z16"), &args.out);
                    }
                    // What a frame of nothing but mountain costs to draw.
                    for zoom in [1, 4, 16] {
                        let mut frame = Frame::new(480, 270);
                        let cam = Camera { x, y, zoom };
                        renderer.warm_up(&game, &cam, &frame);
                        let t = Instant::now();
                        for _ in 0..30 {
                            renderer.render(&game, &cam, &mut frame, 1.0 / 60.0);
                        }
                        println!("mountain render ms at 480x270, 1:{zoom}: {:.2}", t.elapsed().as_secs_f64() * 1000.0 / 30.0);
                    }
                }
            }
            // The highest mountain, close up and from a little further out, at midsummer.
            game.clock.tick = (SEASON_DAYS as u64 * 3 / 2) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
            let w = &game.world;
            let top = (0..w.relief.len()).max_by_key(|&c| (w.relief[c], std::cmp::Reverse(c))).unwrap_or(0);
            let cells = w.size / crate::world::RELIEF_CELL;
            let (x, y) = (((top % cells) as f32 + 0.5) * crate::world::RELIEF_CELL as f32, ((top / cells) as f32 + 0.5) * crate::world::RELIEF_CELL as f32);
            shot(&game, &mut renderer, x, y, 1, "map_peak", &args.out);
            shot(&game, &mut renderer, x, y, 4, "map_peak_z4", &args.out);
            // The wadeable stretch of stream nearest the start.
            let w = &game.world;
            let ford = (0..w.size).step_by(4).flat_map(|y| (0..w.size).step_by(4).map(move |x| (x, y))).filter(|&(x, y)| w.ground[w.idx(x, y)] == crate::world::G_DITCH).min_by_key(|&(x, y)| (x as i64 - c as i64).pow(2) + (y as i64 - c as i64).pow(2));
            if let Some((x, y)) = ford {
                shot(&game, &mut renderer, x as f32, y as f32, 1, "map_ford", &args.out);
            }
            // The trickle running up a mountainside nearest the start.
            let trickle = (1..w.size - 1).step_by(2).flat_map(|y| (1..w.size - 1).step_by(2).map(move |x| (x, y))).filter(|&(x, y)| {
                let i = w.idx(x, y);
                w.ground[i] == crate::world::G_WATER && [i - 1, i + 1, i - w.size, i + w.size].iter().filter(|&&j| w.ground[j] == crate::world::G_MOUNTAIN).count() >= 2
            });
            if let Some((x, y)) = trickle.min_by_key(|&(x, y)| (x as i64 - c as i64).pow(2) + (y as i64 - c as i64).pow(2)) {
                shot(&game, &mut renderer, x as f32, y as f32, 1, "map_trickle", &args.out);
            }
            // The heads of the first two fjords, where each ends in a point.
            for (k, &(x, y)) in game.world.fjord_heads.clone().iter().take(2).enumerate() {
                shot(&game, &mut renderer, x, y, 1, &format!("map_fjord_{k}"), &args.out);
                shot(&game, &mut renderer, x, y, 4, &format!("map_fjord_{k}_z4"), &args.out);
            }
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
            println!("mine nodes: stone {} coal {} iron {} sulphur {} crystal {}", nodes(crate::world::G_ROCK), nodes(crate::world::G_COAL), nodes(crate::world::G_IRON), nodes(crate::world::ORE_SULPHUR), nodes(crate::world::ORE_CRYSTAL));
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
        "winter" => {
            // (As in `settle`: a stand-in raises the garrisons.)
            game.stand_in = true;
            // (RAIDS=0: no raids - the soldiers' supply alone, over a long run.)
            if std::env::var("RAIDS").is_ok_and(|v| v == "0") {
                game.raids = false;
            }
            let _ = game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 });
            game.plan_by_hall();
            if let Some(k) = std::env::var("PLAN").ok().and_then(|k| k.parse::<usize>().ok()) {
                let _ = game.apply(crate::sim::Command::Plan(crate::sim::plan::PRESETS[k].1));
            }
            let total = if args.ticks == 0 { 40 * DAY_TICKS as u64 } else { args.ticks };
            let start = game.clock.tick;
            let t0 = Instant::now();
            while game.clock.tick - start < total {
                game.tick();
                if game.clock.tick % DAY_TICKS as u64 == DAY_TICKS as u64 / 2 {
                    let day = game.clock.day();
                    let adults = game.npcs.iter().filter(|n| !n.guest && n.adult(day)).count();
                    let homes: Vec<&crate::sim::building::Building> = game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home()).collect();
                    let cold = homes.iter().filter(|b| b.heat == 0).count();
                    let fuel: u32 = homes.iter().map(|b| b.input as u32).sum();
                    println!(
                        "day {day:>2} {:<6} pop {:>3} adults {:>3} homeless {:>3} | born {} arrived {} | old {} starved {} frozen {} killed {} | edible {} wood {} coal {} | homes {} cold {} fuel at homes {} | soldiers {} dead walking {} slain {} burnt {}",
                        SEASON_NAMES[game.clock.season()], game.pop, adults, game.homeless(), game.born, game.arrived, game.died_old, game.starved, game.frozen, game.killed, game.edible(), game.wood, game.coal, homes.len(), cold, fuel, game.soldiers.len(), game.skeletons.len(), game.slain, game.burnt
                    );
                    // The raids, the haulers' backlog, and the town's fall.
                    let loads: u32 = game.hauls.iter().map(|h| h.loads as u32).sum();
                    let urgent: u32 = game.hauls.iter().filter(|h| h.urgent).map(|h| h.loads as u32).sum();
                    let haulers: u32 = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Logistics).map(|b| b.workers as u32).sum();
                    let jobless = game.npcs.iter().filter(|n| !n.guest && n.adult(day) && n.job == crate::sim::building::NONE).count();
                    if std::env::var("DBGSOLD").is_ok() {
                        use crate::sim::npc::MEALS;
                        let meals = |b: &crate::sim::building::Building| MEALS.iter().map(|&c| b.goods[c as usize]).sum::<u32>();
                        let stores: u32 = game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_store() && !matches!(b.kind(), Kind::Garrison | Kind::FieldCamp)).map(meals).sum();
                        let garrisons: Vec<(String, u32)> = game.buildings.iter().flatten().filter(|b| b.built && matches!(b.kind(), Kind::Garrison | Kind::FieldCamp)).map(|b| (b.kind().name().to_string(), meals(b))).collect();
                        let houses: u32 = game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home()).map(meals).sum();
                        let hunger: Vec<u8> = game.soldiers.iter().map(|s| s.hunger).collect();
                        let duties: Vec<String> = game.soldiers.iter().take(6).map(|s| format!("{:?}", s.duty)).collect();
                        let kinds: Vec<String> = MEALS.iter().map(|&c| format!("{:?}={}", c, game.stock(c))).collect();
                        println!("   DBG stores meals {stores} houses {houses} garrisons {garrisons:?} hunger {hunger:?} duties {duties:?} stock {kinds:?}");
                    }
                    // The soldiers: hungry ones (a day or more without a
                    // meal), bowmen with an empty quiver, the arrows they hold
                    // and those in store, the meals at their garrisons.
                    {
                        use crate::sim::npc::MEALS;
                        let hungry = game.soldiers.iter().filter(|s| s.hunger > 0).count();
                        let most_hunger = game.soldiers.iter().map(|s| s.hunger).max().unwrap_or(0);
                        let bows: Vec<&crate::sim::war::Soldier> = game.soldiers.iter().filter(|s| s.arm.bow()).collect();
                        let empty = bows.iter().filter(|s| s.arrows == 0).count();
                        let held: u32 = bows.iter().map(|s| s.arrows as u32).sum();
                        let garrison = |b: &&crate::sim::building::Building| b.built && matches!(b.kind(), Kind::Garrison | Kind::FieldCamp);
                        let meals: u32 = game.buildings.iter().flatten().filter(garrison).map(|b| MEALS.iter().map(|&c| b.goods[c as usize]).sum::<u32>()).sum();
                        let arrows_at: u32 = game.buildings.iter().flatten().filter(garrison).map(|b| (b.goods[Cargo::Arrows as usize] + b.goods[Cargo::WoodArrows as usize]) as u32).sum();
                        let smiths: Vec<(u8, u8)> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Arrowsmith).map(|b| (b.built as u8, b.workers)).collect();
                        println!(
                            "   arrowsmiths (built, workers) {smiths:?} | arrows want {:?} | wood {} iron {}",
                            game.arm_wants(Kind::Arrowsmith), game.wood, game.iron
                        );
                        println!(
                            "   soldiers {} hungry {hungry} (most {most_hunger} d) starved {} | bowmen {} empty quivers {empty} arrows held {held} at garrisons {arrows_at} in town {} | meals at garrisons {meals} | {:.2} ms/tick",
                            game.soldiers.len(), game.soldiers_starved, bows.len(), game.stock(Cargo::Arrows) + game.stock(Cargo::WoodArrows), t0.elapsed().as_secs_f64() * 1000.0 / (game.clock.tick - start) as f64
                        );
                    }
                    let party_walking = game.skeletons.iter().filter(|s| game.in_party(s.id)).count();
                    println!("   raids {} next raid {} parties {} ({party_walking} walking) | loads waiting {} urgent {} haulers {} jobless {} | fallen {:?}", game.raids_sent, game.raid_size(game.raids_sent + 1), game.parties.len(), loads, urgent, haulers, jobless, game.over);
                }
            }
        }
        "village" | "settle" => {
            // Nobody plays: a stand-in raises the garrisons and their levies.
            game.stand_in = true;
            if args.scenario == "village" {
                build_village(&mut game, c, c);
            } else {
                // Only the town hall is marked, and a town planner by it:
                // everything else is up to the villagers.
                let _ = game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 });
                game.plan_by_hall();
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
                println!("hay {} horses {} (spare {}) horse carts out {}", game.stock(Cargo::Hay), game.horses, game.spare_horses, game.carts_out[1]);
                println!(
                    "day {:>3} {:<6}  villagers {:>4} pop {:>4} ({} children, {} homeless)  houses {} farms {} fires {} woodcutters {} foragers {} hunters {} stores {} alehouses {} markets {} mills {} bakeries {} docks {} mines {} smithies {} breweries {} carpenters {} logistics {} carts out {}/{} town houses {} horse farms {} horses {} guards {} bridges {} sites {}  edible {} fish {} meat {} hides {} leather {} bread {} wood {} stone {} coal {} iron {} tools {} ale {} barrels {} carts {}  born {} arrived {} old {} starved {} frozen {}  soldiers {} dead {} slain {} killed {} fallen {} burnt {}  ({:.2} ms/tick)",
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
                    count(Kind::Forager),
                    count(Kind::Hunter),
                    count(Kind::Warehouse),
                    count(Kind::Alehouse),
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
                    count(Kind::Bridge),
                    game.sites.len(),
                    game.edible(),
                    game.fish,
                    game.meat,
                    game.hides,
                    game.leather,
                    game.bread,
                    game.wood,
                    game.stone,
                    game.coal,
                    game.iron,
                    game.tools,
                    game.ale,
                    game.barrels,
                    game.carts,
                    game.born,
                    game.arrived,
                    game.died_old,
                    game.starved,
                    game.frozen,
                    game.soldiers.len(),
                    game.skeletons.len(),
                    game.slain,
                    game.killed,
                    game.fallen,
                    game.burnt,
                    t0.elapsed().as_secs_f64() * 1000.0 / (total * k / shots) as f64
                );
                // The villagers' own bows (`archers.rs`).
                let (bows, loaded) = game.npcs.iter().filter(|n| n.bow).fold((0, 0), |(b, l), n| (b + 1, l + (n.arrows > 0) as u32));
                println!("        villagers with a bow {bows} (with arrows {loaded}) | bows in town {} spare {} | arrows {}", game.stock(Cargo::Bows), game.spare_bows(), game.stock(Cargo::Arrows) + game.stock(Cargo::WoodArrows));
                shot(&game, &mut renderer, c, c, 1, &format!("{}_{k}_z1", args.scenario), &args.out);
                shot(&game, &mut renderer, c, c, 2, &format!("{}_{k}_z2", args.scenario), &args.out);
                // The houses at the last, centred on them: how the blocks
                // stand (2026-11-23).
                if k == shots && !homes.is_empty() {
                    // (The house with the most others within 80 px.)
                    let around = |a: &(f32, f32)| homes.iter().filter(|b| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) < 80.0 * 80.0).count();
                    let &(hx, hy) = homes.iter().max_by_key(|a| around(a)).unwrap();
                    shot(&game, &mut renderer, hx, hy, 1, &format!("{}_houses", args.scenario), &args.out);
                    close(&game, &mut renderer, hx, hy, &format!("{}_houses_close", args.scenario), &args.out);
                }
            }
            // The town as a save, for the inspector and the tests to start from.
            if let Some(path) = std::env::var_os("AF_SAVE_OUT") {
                let session = Session::with_game(game, Camera { x: c, y: c, zoom: 1 });
                std::fs::write(&path, crate::save::encode(&session)).expect("write the save");
                println!("saved {}", Path::new(&path).display());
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
        "life" => life(&mut renderer, args),
        "felled" => {
            // Trees standing and trees felled lying each way, side by side,
            // to compare their crowns.
            let mut world = World::blank(512);
            for k in 0..8 {
                for (row, r) in [(0, 4.0), (1, 6.0), (2, 7.5)] {
                    world.plant(150.0 + k as f32 * 28.0, 200.0 + row as f32 * 40.0, r);
                }
            }
            let cells: Vec<usize> = (0..world.trees.len()).filter(|&c| world.tree(c).is_some()).collect();
            for (k, &c) in cells.iter().enumerate().filter(|(k, _)| k % 2 == 0) {
                world.fell_tree(c, Some((k / 2 % 4) as u8));
            }
            let mut game = Game::with_world(world, args.seed);
            game.clock.tick = DAY_TICKS as u64 / 2;
            shot(&game, &mut renderer, 250.0, 240.0, 1, "felled", &args.out);
        }
        "logistics" => logistics(&mut game, &mut renderer, args),
        "audit" => audit(&mut game, args),
        "bench" => bench(&mut game, &mut renderer, args),
        "ui" => ui_shots(game, args),
        "peaceful" => return peaceful(game, &mut renderer, args),
        "style" => style_sheet(args),
        "menus" => {
            // The title menu (the mouse on CONTINUE) with a save and an
            // autosave from another version; the load list LOAD opens; the
            // loading screen part way through making the world.
            use crate::save::{Header, MAP_TURN};
            use crate::ui::menu::{draw_backdrop, draw_loading, game_menu, load_menu, map_line, title_menu, Confirm, KeyHit, Notice, KeyList, SetHit, SettingsPage, SetupHit, SetupPage, CONTINUE, MUSIC, SAVE, SETUP_FIRST, YES};
            use crate::ui::sounds::{Played, SoundList, Voice};
            let (mut frame, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
            let saves = [
                Some(Header { label: "Y1 SUMMER 4, 42 PEOPLE".to_string(), written: 2, map: MAP_TURN, build: String::new(), old: false }),
                Some(Header { label: "FROM BEFORE SAVES CARRIED OVER".to_string(), written: 0, map: 0, build: String::new(), old: true }),
                // (And the peaceful town, its file in the save folder.)
                Some(Header { label: "Y3 SPRING 1, 767 PEOPLE".to_string(), written: 1, map: MAP_TURN, build: String::new(), old: false }),
            ];
            draw_backdrop(&mut frame);
            ui.clear();
            title_menu(&saves, "", Some("2 YEARS 5 DAYS")).draw(&mut ui, Some(CONTINUE));
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("title.png"), 1);
            ui.clear();
            load_menu(&saves).draw(&mut ui, Some(0));
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("load.png"), 1);
            // The new game page as it opens, the mouse on START.
            ui.clear();
            SetupPage { pick: SETUP_FIRST, number: String::new() }.draw(&mut ui, Some(SetupHit::Start), None);
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("new_game.png"), 1);
            // And with the first wave 12 days later, the mouse on +6 DAYS.
            ui.clear();
            SetupPage { pick: [0, 1, 2], number: "40417".to_string() }.draw(&mut ui, Some(SetupHit::Pick(2, 1)), None);
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("new_game_later.png"), 1);
            // And by keyboard: the focus on the first wave's row, no mouse.
            ui.clear();
            SetupPage { pick: [0, 0, 1], number: String::new() }.draw(&mut ui, None, Some(2));
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("new_game_keys.png"), 1);
            // The sound list (F8): two sounds locked, a bed and the tune
            // going on, and what was heard, the newest sounding still.
            ui.clear();
            let files = ["amb_forest_day", "axe_1", "axe_2", "bow_1", "cart_3", "door_2", "giant_falls", "anvil_1", "anvil_3", "horn", "saw_1", "wall_falls"];
            let mut list = SoundList::new(files.iter().map(|&n| (n, if n.starts_with("amb") { Voice::Bed } else { Voice::Effect })).chain([("town_day_2", Voice::Music)]).collect());
            list.locked = vec!["anvil_3", "giant_falls"];
            list.playing = vec![Played { name: "amb_forest_day", voice: Voice::Bed, db: -14.0, secs: 0.0 }, Played { name: "town_day_2", voice: Voice::Music, db: 0.0, secs: 0.0 }];
            for (t, name, voice, db) in [(2.0, "horn", Voice::Effect, 0.0), (140.0, "door_2", Voice::Town, -19.0), (171.0, "cart_3", Voice::Town, -16.0), (188.0, "bow_1", Voice::Effect, -7.0), (193.0, "anvil_3", Voice::Town, -12.0), (194.0, "axe_2", Voice::Town, -11.0), (195.0, "axe_2", Voice::Town, -11.0), (196.0, "axe_2", Voice::Town, -11.0), (199.6, "saw_1", Voice::Town, -13.0)] {
                list.heard(Played { name, voice, db, secs: 1.0 }, t);
            }
            ui.clear();
            draw_loading(&mut ui, 0.45, "SHAPING THE GROUND");
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("loading.png"), 1);
            // Over a game: the game menu just after saving (dimmed game
            // behind), the settings, and the key list waiting for a key.
            let mut session = Session::new(args.size, args.seed);
            let still = Input { mx: -1000, my: -1000, world_mouse: Some((-1000, -1000)), ..Default::default() };
            // (The sound list as the game shows it: the debug tools' AUDIO tab.)
            let mut tools = crate::ui::tools::Tools::new(list);
            (tools.open, tools.tab) = (true, crate::ui::tools::Tab::Audio);
            tools.take(&still, &mut session.game, 480, 270, 200.0);
            ui.clear();
            tools.draw(&mut ui, &session.game, 0, 0, 200.0);
            save_png(&under(&frame, &ui), &Path::new(&args.out).join("sound_list.png"), 1);
            let settings = crate::settings::Settings::default();
            // A town fallen after 2 years and 5 days, the third longest held.
            use crate::sim::score::Score;
            let fell = Score { days: 69, raids: 25, peak: 412, immigrants: 690, born: 148, killed: 371, fallen: 46, starved: 12, frozen: 9, old: 31, slain: 1830, burnt: 64, smashed: 11, seed: 482113, map: "Valley".to_string() };
            let mut table: Vec<Score> = [(131, "Valley, +12 days", 77012, 655), (90, "Passes, +6 days", 3301, 520), (52, "Open land, +12 days", 918201, 300), (21, "Open land", 12, 90)]
                .into_iter()
                .map(|(days, map, seed, peak)| Score { days, peak, seed, map: map.to_string(), ..Score::default() })
                .collect();
            let rank = crate::sim::score::rank(&mut table, fell.clone());
            let pages: [(&str, &dyn Fn(&mut Frame)); 6] = [
                ("game_over", &|ui| crate::ui::menu::Board { score: &fell, table: &table, rank, hall: false }.draw(ui, Some(crate::ui::menu::OVER_WATCH))),
                ("game_menu", &|ui| game_menu("SAVED: Y1 SPRING 1, 0 PEOPLE", &map_line(crate::world::Layout::Valley, 4096, 40417)).draw(ui, Some(SAVE))),
                ("settings", &|ui| SettingsPage { s: &settings }.draw(ui, Some(SetHit::Row(MUSIC, 8)))),
                ("confirm", &|ui| Confirm { title: "CONFIRMATION", question: "QUIT TO THE TITLE?", line: "WHAT IS NOT SAVED IS LOST" }.draw(ui, Some(YES))),
                ("saved", &|ui| Notice { title: "GAME SAVED", line: "SAVED: Y1 SPRING 1, 0 PEOPLE" }.draw(ui, false)),
                ("keys", &|ui| KeyList::new(&settings, 0, Some((2, 1))).draw(ui, Some(KeyHit::Slot(13, 1)))),
            ];
            for (name, draw) in pages {
                session.frame(&still, 0.0, &mut frame, &mut ui);
                crate::ui::menu::dim(&mut ui);
                draw(&mut ui);
                save_png(&under(&frame, &ui), &Path::new(&args.out).join(format!("{name}.png")), 1);
            }
            // The key list in the window as it opens (1280 x 720, 320 x 180
            // UI pixels): not all its rows fit, so a scrollbar at their
            // right, scrolled to the keys that cannot be changed and its
            // thumb pointed at.
            let (mut small, mut small_ui) = (Frame::new(320, 180), Frame::layer(320, 180, UI_DETAIL));
            session.frame(&still, 0.0, &mut small, &mut small_ui);
            crate::ui::menu::dim(&mut small_ui);
            let list = KeyList::new(&settings, 0, None);
            KeyList::new(&settings, list.rows.len() - list.shown(180), None).draw(&mut small_ui, Some(KeyHit::Bar(crate::ui::scroll::Hit::Thumb(0))));
            save_png(&under(&small, &small_ui), &Path::new(&args.out).join("keys_window.png"), 1);
            return;
        }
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
            for x in [410.5, 450.5, 490.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Farm, x, y: 384.5, dx: -1.0, dy: 0.0 });
            }
            game.add_settlers(20);
            game.set_stock(Cargo::Food, 100_000);
            game.set_stock(Cargo::Wood, 1_000);
            for (frac, name) in [(0.02, "farms_sowing"), (0.40, "farms_sown"), (0.55, "farms_summer")] {
                while game.clock.tick < (YEAR_TICKS as f32 * frac) as u64 {
                    game.tick();
                }
                let mut frame = Frame::new(480, 270);
                renderer.render(&game, &Camera { x: 450.0, y: 384.0, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 3);
            }
        }
        "farmyards" => {
            // Farms at several angles, each fitted to the ground about it -
            // a wood here, a house there - to see their silos, sheds and
            // yard things set where there is room.
            let mut world = World::blank(512);
            for y in (40..140).step_by(4) {
                for x in (40..200).step_by(4) {
                    world.plant(x as f32, y as f32, 3.0);
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 420.5, y: 440.5, dx: 0.0, dy: 1.0 });
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 300.5, y: 150.5, dx: 0.0, dy: 1.0 });
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 150.5, y: 300.5, dx: 1.0, dy: 0.0 });
            for (k, (x, y)) in [(130.5, 170.5), (270.5, 170.5), (400.5, 170.5), (130.5, 300.5), (270.5, 280.5), (400.5, 300.5), (130.5, 420.5), (270.5, 420.5)].into_iter().enumerate() {
                let a = k as f32 * 0.7;
                match game.place_built(Pose { mirror: false, span: 0, kind: Kind::Farm, x, y, dx: a.cos(), dy: a.sin() }) {
                    Ok(i) => println!("  farm {k}: layout {}", game.buildings[i as usize].as_ref().unwrap().pose.span),
                    Err(e) => println!("  farm {k}: {e}"),
                }
            }
            game.clock.tick = DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(480, 270);
            for (name, y) in [("farmyards_north", 220.0), ("farmyards_south", 370.0)] {
                renderer.render(&game, &Camera { x: 265.0, y, zoom: 1 }, &mut frame, 0.0);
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
        "yard_goods" => {
            // A large yard holding coal, iron ore, stone, wood and iron, and a
            // yard of stone and tools, close up: how each good lies in its squares.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 150.5, y: 256.5, dx: 1.0, dy: 0.0 });
            let yard = game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 300.5, y: 256.5, dx: 0.0, dy: 1.0 }).unwrap_or(0);
            let small = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Yard, x: 334.5, y: 256.5, dx: 0.0, dy: 1.0 }).unwrap_or(0);
            game.npcs.clear();
            // (A square full of coal, one half full, a little ore, and iron
            // in crates.)
            for (cargo, n) in [(Cargo::Coal, 150), (Cargo::IronOre, 22), (Cargo::Stone, 12), (Cargo::Wood, 6), (Cargo::Iron, 6)] {
                game.put(yard, cargo, n);
            }
            game.put(small, Cargo::Stone, 150);
            game.put(small, Cargo::Tools, 60);
            let mut frame = Frame::new(100, 56);
            renderer.render(&game, &Camera { x: 316.0, y: 256.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("yard_goods.png"), 8);
            let goods = |i: u16| game.buildings[i as usize].as_ref().map(|b| [Cargo::Coal, Cargo::IronOre, Cargo::Stone, Cargo::Wood, Cargo::Iron].map(|c| b.goods[c as usize]));
            println!("yard {:?} (coal, ore, stone, wood, iron)", goods(yard));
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
                b.horses = 10;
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
            // The center close up: its cart yard, a horse cart standing there.
            renderer.render(&game, &Camera { x: 350.0, y: 470.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("cart_yard.png"), 4);
            let _ = hall;
            println!("{} hand carts and {} horse carts out, {} spare horses", game.carts_out[0], game.carts_out[1], game.spare_horses);
        }
        "docks" => {
            // A fishing dock with its smokehouse on a pond in summer - nets
            // drying before the hut, the year's catch on the racks and in the
            // smoke, the boats out - and in winter, its boats lying upturned
            // on the shore.
            let mut world = World::blank(512);
            for y in 150..300usize {
                for x in 180..340usize {
                    world.ground[y * 512 + x] = crate::world::G_WATER;
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 420.5, dx: 0.0, dy: 1.0 });
            game.set_stock(Cargo::Food, 2_000);
            // (With its smokehouse: a span past its layouts keeps the second.)
            let dock = game.place_built(Pose { mirror: false, span: 3, kind: Kind::Dock, x: 260.5, y: 314.5, dx: 0.0, dy: 1.0 });
            if let Err(e) = dock {
                println!("  could not place a dock: {e}");
            }
            let mut frame = Frame::new(160, 90);
            // (The settlers come after each turn of the clock: one turned
            // forward under them finds them days without food, and they die.)
            game.clock.tick = (YEAR_TICKS as f32 * 0.3) as u64 + DAY_TICKS as u64 / 2;
            game.add_settlers(10);
            for _ in 0..DAY_TICKS / 3 {
                game.tick();
            }
            if let Some(b) = dock.ok().and_then(|d| game.buildings[d as usize].as_mut()) {
                b.made[0] = b.made[0].max(120);
            }
            renderer.warm_up(&game, &Camera { x: 260.0, y: 320.0, zoom: 1 }, &frame);
            renderer.render(&game, &Camera { x: 260.0, y: 320.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("dock_summer.png"), 6);
            // (Food short, so the fishers go out on the ice: since 2026-11-28
            // they fish through it in winter.)
            game.clock.tick = (YEAR_TICKS as f32 * 0.85) as u64 + DAY_TICKS as u64 * 3 / 10;
            game.npcs.clear();
            game.add_settlers(10);
            game.set_stock(Cargo::Food, 0);
            // (Two of them its fishers: the plan hires only those with a roof.)
            if let Ok(d) = dock {
                for n in game.npcs.iter_mut().take(2) {
                    n.job = d;
                }
            }
            for _ in 0..1200 {
                game.tick();
            }
            renderer.render(&game, &Camera { x: 260.0, y: 320.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("dock_winter.png"), 6);
        }
        "bridges" => {
            // Bridges as the player drags them (the owner, 2026-12-06): over
            // a river square across and askew, over a stream, one still a
            // site, and two of stone; each from bank to bank
            // (`Game::bridge_across`).
            let mut world = World::blank(512);
            for y in 0..512usize {
                // (A river bending a little, 36 px across; a stream 3 px.)
                let bend = (y as f32 / 40.0).sin() * 6.0;
                for x in 0..512usize {
                    let (xf, i) = (x as f32, y * 512 + x);
                    if (xf - 200.0 - bend).abs() < 18.0 {
                        world.ground[i] = crate::world::G_WATER;
                    } else if (355..358).contains(&x) {
                        world.ground[i] = crate::world::G_DITCH;
                    }
                }
            }
            let mut game = Game::with_world(world, args.seed);
            (game.autonomy, game.locks_off) = (false, true);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 300.5, y: 440.5, dx: 0.0, dy: 1.0 });
            // (The last two of stone: upgraded at once.)
            for (k, (a, b, built)) in [((150.0, 200.0), (250.0, 200.0), true), ((150.0, 250.0), (250.0, 300.0), true), ((330.0, 230.0), (380.0, 230.0), true), ((150.0, 120.0), (250.0, 120.0), false), ((150.0, 40.0), (250.0, 40.0), true), ((150.0, 340.0), (250.0, 400.0), true)].into_iter().enumerate() {
                match game.bridge_across(a, b) {
                    Ok(p) => match if built { game.place_built(p) } else { game.place(p) } {
                        Ok(i) if k >= 4 => {
                            let _ = game.upgraded(i);
                        }
                        Ok(_) => {}
                        Err(e) => println!("  could not place a bridge: {e}"),
                    },
                    Err((_, why)) => println!("  no bridge from {a:?} to {b:?}: {why}"),
                }
            }
            // (Noon in summer.)
            game.clock.tick = 12 * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
            shot(&game, &mut renderer, 256.0, 210.0, 1, "bridges", &args.out);
            // Close: each, 160 world px across, at noon and at night.
            let mut frame = Frame::new(160, 90);
            for (name, x, y) in [("bridge_river", 195.0, 200.0), ("bridge_askew", 200.0, 275.0), ("bridge_stream", 356.0, 230.0), ("bridge_site", 195.0, 120.0), ("bridge_stone", 195.0, 40.0), ("bridge_stone_askew", 200.0, 370.0)] {
                for (when, tick) in [("", 12 * DAY_TICKS as u64 + DAY_TICKS as u64 / 2), ("_night", 12 * DAY_TICKS as u64 + DAY_TICKS as u64 / 20)] {
                    if name == "bridge_site" && !when.is_empty() {
                        continue;
                    }
                    game.clock.tick = tick;
                    let cam = Camera { x, y, zoom: 1 };
                    renderer.warm_up(&game, &cam, &frame);
                    renderer.render(&game, &cam, &mut frame, 1.0 / 30.0);
                    save_png(&frame, &Path::new(&args.out).join(format!("{name}{when}.png")), 6);
                }
            }
            // The first bridge's card, pinned: its upgrade to stone offered,
            // under way (half its stone brought, a third worked in), done.
            game.clock.tick = 12 * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
            let first = game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind() == Kind::Bridge)).map(|i| i as u16);
            let mut session = Session::new(64, args.seed);
            session.game = game;
            session.game.debug.no_fog = true;
            (session.cam.x, session.cam.y) = (195.0, 200.0);
            session.pinned = first;
            let (mut frame, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
            let mut snap = |session: &mut Session, name: &str| {
                session.frame(&Input { mx: 60, my: 60, ..Default::default() }, 0.0, &mut frame, &mut ui);
                save_png(&under(&frame, &ui), &Path::new(&args.out).join(format!("{name}.png")), 1);
            };
            if let Some(i) = first {
                snap(&mut session, "bridge_card");
                if session.game.apply(crate::sim::Command::Upgrade(i)).is_ok() {
                    if let Some(b) = session.game.buildings[i as usize].as_mut() {
                        b.up_goods[0] = (b.pose.upgrade_cost()[0].1 / 2) as u16;
                        b.up_work = b.pose.upgrade_work() / 3;
                    }
                    snap(&mut session, "bridge_card_upgrading");
                    let _ = session.game.upgraded(i);
                    snap(&mut session, "bridge_card_stone");
                }
            }
        }
        "workfloors" => {
            // The later work floors at work: the brewery's vats, the
            // arrowsmith's lean-to and bench, the mill's sack bay (the miller
            // going in at the door) and the well's windlass.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 100.5, dx: 0.0, dy: 1.0 });
            for (k, x) in [150.5, 180.5, 330.5, 360.5].into_iter().enumerate() {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 50.5 + (k % 2) as f32 * 4.0, dx: 0.0, dy: 1.0 });
            }
            // (A bowmen's garrison, so that arrows are wanted.)
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 430.5, y: 200.5, dx: 0.0, dy: 1.0 });
            // (A span past its layouts keeps the layout given: 2 is the first, 3 the second.)
            let shops = [
                Pose { mirror: false, span: 2, kind: Kind::Brewery, x: 150.5, y: 180.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 2, kind: Kind::Arrowsmith, x: 300.5, y: 180.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Mill, x: 150.5, y: 270.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 3, kind: Kind::Brewery, x: 150.5, y: 360.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 3, kind: Kind::Smithy, x: 120.5, y: 450.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Bakery, x: 300.5, y: 450.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Stable, x: 430.5, y: 330.5, dx: 0.0, dy: 1.0 },
            ];
            let mut placed = Vec::new();
            for p in shops {
                match game.place_built(p) {
                    Ok(i) => placed.push(i),
                    Err(e) => println!("  could not place {}: {e}", p.kind.name()),
                }
            }
            game.add_settlers(30);
            game.set_stock(Cargo::Food, 2_000);
            for &i in &placed {
                if let Some(b) = game.buildings[i as usize].as_mut() {
                    b.input = 20;
                    for c in [Cargo::Honey, Cargo::Barrels, Cargo::Wood, Cargo::Iron, Cargo::Grain, Cargo::Coal, Cargo::Flour] {
                        b.goods[c as usize] = 20;
                    }
                }
            }
            while game.clock.tick < DAY_TICKS as u64 * 3 / 2 {
                game.tick();
            }
            for &i in &placed {
                let (door, jobs) = game.buildings[i as usize].as_ref().map(|b| (b.door_px(), b.kind().jobs())).unwrap();
                for k in 0..jobs {
                    if let Some(n) = game.npcs.iter_mut().find(|n| !placed.contains(&n.job) && n.adult(0) && !n.guest) {
                        (n.job, n.at, n.state, n.x, n.y, n.tx, n.ty) = (i, i, State::Work, door.0 + k as f32, door.1, door.0 + k as f32, door.1);
                        n.path.clear();
                        n.work = 0;
                    }
                }
                if let Some(b) = game.buildings[i as usize].as_mut() {
                    b.workers = jobs as u8;
                }
            }
            let mut frame = Frame::new(160, 90);
            for k in 0..3 {
                // (Kept in work: what each takes in, topped up.)
                for _ in 0..60 {
                    for &i in &placed {
                        if let Some(b) = game.buildings[i as usize].as_mut() {
                            b.input = b.input.max(10);
                            b.goods[Cargo::Barrels as usize] = b.goods[Cargo::Barrels as usize].max(10);
                        }
                    }
                    game.tick();
                }
                for (name, at) in [("brewery", (140.0, 185.0)), ("arrowsmith", (312.0, 182.0)), ("mill", (160.0, 275.0)), ("brewery3", (140.0, 365.0)), ("smithy_beyond", (100.0, 452.0)), ("bakery", (290.0, 455.0)), ("stable", (425.0, 312.0))] {
                    renderer.render(&game, &Camera { x: at.0, y: at.1, zoom: 1 }, &mut frame, k as f32 * 0.7);
                    save_png(&frame, &Path::new(&args.out).join(format!("floors_{name}_{k}.png")), 6);
                }
            }
        }
        "workshops" => {
            // The workshops with work yards at work - smithy, weaponsmith,
            // smelter, carpenter, leatherworker, tannery - the workers on
            // their rounds; a smithy turned and mirrored.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 150.5, dx: 0.0, dy: 1.0 });
            for (k, x) in [150.5, 180.5, 330.5, 360.5].into_iter().enumerate() {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 90.5 + (k % 2) as f32 * 4.0, dx: 0.0, dy: 1.0 });
            }
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 256.5, y: 220.5, dx: 0.0, dy: 1.0 });
            // (Woodcutters, so that tools are wanted; a garrison, so that arms are.)
            for x in [60.5, 100.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodcutter, x, y: 420.5, dx: 0.0, dy: -1.0 });
            }
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 430.5, y: 200.5, dx: 0.0, dy: 1.0 });
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 450.5, y: 300.5, dx: 0.0, dy: 1.0 });
            let shops = [
                Pose { mirror: false, span: 0, kind: Kind::Smithy, x: 200.5, y: 300.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Weaponsmith, x: 290.5, y: 300.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: true, span: 0, kind: Kind::Smithy, x: 250.5, y: 380.5, dx: 1.0, dy: 0.0 },
                Pose { mirror: false, span: 0, kind: Kind::Smelter, x: 200.5, y: 450.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Carpenter, x: 300.5, y: 450.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Leatherworker, x: 380.5, y: 450.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Tannery, x: 100.5, y: 300.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Weaver, x: 150.5, y: 250.5, dx: 0.0, dy: 1.0 },
                Pose { mirror: false, span: 0, kind: Kind::Spinner, x: 80.5, y: 220.5, dx: 0.0, dy: 1.0 },
            ];
            let mut placed = Vec::new();
            for p in shops {
                match game.place_built(p) {
                    Ok(i) => placed.push(i),
                    Err(e) => println!("  could not place {}: {e}", p.kind.name()),
                }
            }
            game.add_settlers(30);
            game.set_stock(Cargo::Food, 2_000);
            game.set_stock(Cargo::Iron, 60);
            game.set_stock(Cargo::Coal, 30);
            for &i in &placed {
                if let Some(b) = game.buildings[i as usize].as_mut() {
                    b.input = 20;
                    b.goods[Cargo::Iron as usize] = 20;
                    b.goods[Cargo::Wood as usize] = 20;
                    b.goods[Cargo::Coal as usize] = 10;
                }
            }
            // Into the working day, until the smiths are at their yards.
            // Midday on the second day, two smiths at work at each, from their doors.
            while game.clock.tick < DAY_TICKS as u64 * 3 / 2 {
                game.tick();
            }
            for &i in &placed {
                let door = game.buildings[i as usize].as_ref().map(|b| b.door_px()).unwrap();
                for k in 0..2 {
                    if let Some(n) = game.npcs.iter_mut().find(|n| !placed.contains(&n.job) && n.adult(0) && !n.guest) {
                        (n.job, n.at, n.state, n.x, n.y, n.tx, n.ty) = (i, i, State::Work, door.0 + k as f32, door.1, door.0 + k as f32, door.1);
                        n.path.clear();
                        n.work = 0;
                    }
                }
                if let Some(b) = game.buildings[i as usize].as_mut() {
                    b.workers = 2;
                }
            }
            let mut frame = Frame::new(240, 135);
            for k in 0..4 {
                for _ in 0..40 {
                    game.tick();
                }
                renderer.render(&game, &Camera { x: 255.0, y: 330.0, zoom: 1 }, &mut frame, k as f32 * 0.7);
                save_png(&frame, &Path::new(&args.out).join(format!("smiths_{k}.png")), 6);
                renderer.render(&game, &Camera { x: 295.0, y: 440.0, zoom: 1 }, &mut frame, k as f32 * 0.7);
                save_png(&frame, &Path::new(&args.out).join(format!("workshops_{k}.png")), 6);
                renderer.render(&game, &Camera { x: 110.0, y: 300.0, zoom: 1 }, &mut frame, k as f32 * 0.7);
                save_png(&frame, &Path::new(&args.out).join(format!("tannery_{k}.png")), 6);
                // The spinner and the weaver: yarn spun, and woven.
                renderer.render(&game, &Camera { x: 115.0, y: 235.0, zoom: 1 }, &mut frame, k as f32 * 0.7);
                save_png(&frame, &Path::new(&args.out).join(format!("spinner_{k}.png")), 6);
            }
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
            // A pair of stalls side by side, with their crates and barrels.
            for x in [248.5, 263.5] {
                if let Ok(m) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Market, x, y: 325.5, dx: 0.0, dy: -1.0 }) {
                    if let Some(b) = game.buildings[m as usize].as_mut() {
                        b.goods[Cargo::Food as usize] = 60;
                    }
                }
            }
            game.clock.tick = DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(240, 135);
            renderer.render(&game, &Camera { x: 256.0, y: 325.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("market_pair.png"), 6);
        }
        "war" => {
            // Two garrisons' companies hired and met at a rally flag, then
            // joined: the soldiers in formation by day, their camp by night.
            let mut game = Game::with_world(World::blank(1024), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 400.5, y: 512.5, dx: 0.0, dy: 1.0 });
            for y in [450.5, 480.5, 550.5, 580.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 340.5, y, dx: 1.0, dy: 0.0 });
            }
            let garrison = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 480.5, y: 512.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            // (A second garrison for the bowmen: one raises both since 2026-11-26.)
            let archery = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 480.5, y: 600.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            game.add_settlers(40);
            game.set_stock(Cargo::Food, 3000);
            for (g, c) in [(garrison, Cargo::Swords), (garrison, Cargo::Shields), (archery, Cargo::Bows), (archery, Cargo::Arrows)] {
                game.put(g, c, 20);
            }
            for (g, arm) in [(garrison, crate::sim::war::Arm::Sword), (archery, crate::sim::war::Arm::Bow)] {
                let _ = game.apply(crate::sim::Command::Rally(g, Some((640.0, 512.0))));
                let _ = game.apply(crate::sim::Command::Hire(g, 8, arm));
            }
            let mut frame = Frame::new(240, 135);
            let cam = Camera { x: 600.0, y: 520.0, zoom: 1 };
            // Once raised, the bowmen join the swordsmen: one company at the
            // flag, the swordsmen in front and the bowmen behind.
            for _ in 0..DAY_TICKS / 3 {
                game.tick();
            }
            let ids: Vec<u32> = game.companies.iter().filter(|c| c.home == garrison || c.home == archery).map(|c| c.id).collect();
            if let [swords, bows] = ids[..] {
                let _ = game.apply(crate::sim::Command::Join(swords, bows));
            }
            while game.clock.day_frac() < 0.55 || game.clock.day() < 1 {
                game.tick();
            }
            renderer.render(&game, &cam, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("war_rally.png"), 6);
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
                game.skeletons.push(crate::sim::dead::Skeleton { id: 900 + k, x: 860.0 + a.cos() * 12.0, y: 500.0 + a.sin() * 12.0, hp: 3, wait: 0, prey: crate::sim::dead::Prey::None, reached: false, aim: u16::MAX, look: (400.0, 512.0), striking: false, kind: crate::sim::dead::DeadKind::Skeleton, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 });
            }
            // What the war map flags: a wall east of the town with a section
            // knocked down, a tower with no arrows, a garrison out of food.
            let plan = game.plan_line(Kind::StoneWall, (720.5, 400.5), None, (720.5, 620.5), false);
            if game.place_line(plan, true).is_ok()
                && let Some(b) = game.buildings.iter_mut().flatten().find(|b| b.kind() == Kind::StoneWall)
            {
                (b.broken, b.built) = (true, false);
            }
            if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tower, x: 660.5, y: 380.5, dx: 1.0, dy: 0.0 }) {
                println!("  could not place a tower: {e}");
            }
            if let Some(b) = game.buildings.iter_mut().flatten().find(|b| b.kind() == Kind::Garrison) {
                for c in [Cargo::Food, Cargo::Bread, Cargo::Fish, Cargo::Meat] {
                    b.goods[c as usize] = 0;
                }
            }
            println!("war map alerts: {:?}", crate::render::war_alerts(&game).iter().map(|a| a.2).collect::<Vec<_>>());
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
            println!("{} soldiers, {} companies, camp: {}", game.soldiers.len(), game.companies.len(), game.buildings.iter().flatten().any(|b| b.kind() == Kind::FieldCamp));
        }
        "tower" => {
            // A tower's crew of ten and a party of the dead in its reach:
            // a stream of arrows, each bowman at one of their own.
            let mut game = Game::with_world(World::blank(1024), args.seed);
            (game.autonomy, game.locks_off, game.debug.instant_garrison) = (false, true, true);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 512.5, dx: 0.0, dy: 1.0 });
            let tower = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tower, x: 500.5, y: 500.5, dx: 0.0, dy: 1.0 }).unwrap_or(0);
            game.put(tower, Cargo::Arrows, 20);
            let _ = game.apply(crate::sim::Command::Crew(tower, TOWER_ARCHERS as u8));
            for _ in 0..200 {
                game.tick();
            }
            for k in 0..14 {
                let mut d = crate::sim::dead::Skeleton::new(900 + k, 400.0 + k as f32 * 15.0, 640.0 + (k % 3) as f32 * 8.0, crate::sim::dead::DeadKind::Skeleton);
                d.hp = 200;
                game.skeletons.push(d);
            }
            let mut frame = Frame::new(240, 135);
            let cam = Camera { x: 500.0, y: 560.0, zoom: 1 };
            for shot in 0..3 {
                for _ in 0..SHOOT_TICKS / 2 {
                    game.tick();
                }
                renderer.render(&game, &cam, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("tower_stream_{shot}.png")), 6);
                println!("tick {}: {} arrows in the air", game.clock.tick, game.arrows_flying.len());
            }
        }
        "blastsize" => blast_size(&args),
        "cannon" => {
            // Black powder (`config::BLACK_POWDER`): a cannon tower on a
            // wall, its crew of four at the cannon, and the dead coming in
            // close order - the tower, a shell on its way, its burst, its
            // wave of fire, the ground after; and what each shell fells.
            use crate::sim::dead::{DeadKind, Skeleton};
            let mut game = Game::with_world(World::blank(1024), args.seed);
            (game.autonomy, game.locks_off, game.debug.instant_garrison) = (false, true, true);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.5, y: 300.5, dx: 0.0, dy: 1.0 });
            let plan = game.plan_line(Kind::StoneWall, (300.0, 440.0), None, (724.0, 440.0), false);
            if let Err(why) = game.place_line(plan, true) {
                println!("  no wall: {why}");
            }
            let at = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::CannonTower, x: 512.5, y: 446.5, dx: 1.0, dy: 0.0 });
            let tower = game.place_built(at).unwrap_or_else(|why| panic!("no cannon tower: {why}"));
            game.put(tower, Cargo::FireShells, CANNON_SHELLS);
            let _ = game.apply(crate::sim::Command::Hire(tower, CANNON_CREW as u8, crate::sim::war::Arm::Bow));
            for _ in 0..600 {
                game.tick();
            }
            let pose = game.buildings[tower as usize].as_ref().map(|b| b.pose).unwrap_or(at);
            println!("the tower at ({:.0}, {:.0}), {} of its crew at the cannon", pose.x, pose.y, game.soldiers.iter().filter(|s| s.visible() && pose.contains(s.x, s.y, 1.0)).count());
            let dead: u32 = std::env::var("AF_DEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(64);
            for k in 0..dead {
                game.skeletons.push(Skeleton::new(900 + k, 484.0 + (k % 8) as f32 * RAID_FILE, 790.0 + (k / 8) as f32 * RAID_RANK, DeadKind::Skeleton));
            }
            let snap = |game: &Game, renderer: &mut Renderer, (x, y): (f32, f32), (w, h): (usize, usize), scale: usize, name: &str| {
                let mut frame = Frame::new(w, h);
                renderer.render(game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), scale);
            };
            snap(&game, &mut renderer, (pose.x, pose.y), (150, 100), 6, "cannon_tower");
            // The first shell: half way there; its burst; its fire; after.
            let (mut shells, mut felled, mut seen, mut shot) = (0, Vec::new(), 0u64, false);
            let before = game.slain;
            for _ in 0..3 * DAY_TICKS / 4 {
                game.tick();
                if !shot
                    && let Some(a) = game.arrows_flying.iter().find(|a| a.shell && a.left < 30)
                {
                    shot = true;
                    snap(&game, &mut renderer, (pose.x, (pose.y + a.y) / 2.0 + 20.0), (200, 300), 3, "cannon_shot");
                }
                if let Some(b) = game.blasts.last().filter(|b| b.tick > seen) {
                    (seen, shells) = (b.tick, shells + 1);
                    felled.push(game.slain);
                }
                if let Some(b) = game.blasts.first().filter(|_| shells == 1) {
                    let age = game.clock.tick - b.tick;
                    for (when, name) in [(2, "cannon_burst"), (CANNON_FIRE_TICKS / 2, "cannon_fire"), (CANNON_FIRE_TICKS + BLAST_SMOKE_TICKS / 2, "cannon_after")] {
                        if age == when {
                            snap(&game, &mut renderer, (b.x, b.y), (150, 100), 6, name);
                        }
                    }
                }
                if game.skeletons.is_empty() {
                    break;
                }
            }
            // (What each shell felled, its fire with it: the count at the next shell.)
            felled.push(game.slain);
            let each: Vec<u32> = felled.windows(2).map(|w| w[1] - w[0]).collect();
            println!("{dead} of the dead came; {shells} shells felled {} of them, {} left: {each:?}", game.slain - before, game.skeletons.len());
        }
        "mage" => {
            // Magic (`config::MAGIC`, magic-plan.md): a mage tower on a wall,
            // its mage at the crystal, rune stones in its store; the dead
            // coming in close order (`AF_DEAD`, 48), a necromancer walking
            // behind them and a flock of crows over them - the tower, a bolt
            // jumping through them, by day and by night; and what each bolt
            // fells, the bolt that fells the necromancer, the crows.
            use crate::sim::dead::{DeadKind, Skeleton};
            let mut game = Game::with_world(World::blank(1024), args.seed);
            (game.autonomy, game.locks_off, game.debug.instant_garrison) = (false, true, true);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.5, y: 300.5, dx: 0.0, dy: 1.0 });
            let plan = game.plan_line(Kind::StoneWall, (300.0, 440.0), None, (724.0, 440.0), false);
            if let Err(why) = game.place_line(plan, true) {
                println!("  no wall: {why}");
            }
            let at = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::MageTower, x: 512.5, y: 446.5, dx: 1.0, dy: 0.0 });
            let tower = game.place_built(at).unwrap_or_else(|why| panic!("no mage tower: {why}"));
            game.put(tower, Cargo::RuneStones, MAGE_STONES);
            let _ = game.apply(crate::sim::Command::Hire(tower, MAGE_CREW as u8, crate::sim::war::Arm::Bow));
            for _ in 0..600 {
                game.tick();
            }
            let pose = game.buildings[tower as usize].as_ref().map(|b| b.pose).unwrap_or(at);
            println!("the tower at ({:.0}, {:.0}), {} mage at it", pose.x, pose.y, game.soldiers.iter().filter(|s| s.visible() && pose.contains(s.x, s.y, 1.0)).count());
            let dead: u32 = std::env::var("AF_DEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(48);
            for k in 0..dead {
                game.skeletons.push(Skeleton::new(900 + k, 484.0 + (k % 8) as f32 * RAID_FILE, 700.0 + (k / 8) as f32 * RAID_RANK, DeadKind::Skeleton));
            }
            let necro = 900 + dead;
            game.skeletons.push(Skeleton::new(necro, 512.0, 700.0 + (dead / 8 + 3) as f32 * RAID_RANK, DeadKind::Necromancer));
            for k in 0..6u32 {
                game.skeletons.push(Skeleton::new(necro + 1 + k, 470.0 + k as f32 * 14.0, 760.0, DeadKind::Crow));
            }
            let snap = |game: &Game, renderer: &mut Renderer, (x, y): (f32, f32), (w, h): (usize, usize), scale: usize, name: &str| {
                let mut frame = Frame::new(w, h);
                renderer.render(game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), scale);
            };
            snap(&game, &mut renderer, (pose.x, pose.y), (100, 70), 6, "mage_tower");
            let crows = |game: &Game| game.skeletons.iter().filter(|s| s.kind == DeadKind::Crow).count();
            let (mut bolts, mut felled, mut seen, mut necro_at) = (0u32, vec![game.slain], 0u64, None);
            let before = game.slain;
            for _ in 0..3 * DAY_TICKS / 4 {
                game.tick();
                if let Some(z) = game.zaps.last().filter(|z| z.tick > seen) {
                    (seen, bolts) = (z.tick, bolts + 1);
                    felled.push(game.slain);
                    // (The second bolt by day, the fourth by night.)
                    let mid = z.struck.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
                    let mid = (mid.0 / z.struck.len() as f32, (mid.1 / z.struck.len() as f32 + pose.y) / 2.0);
                    if bolts == 2 {
                        snap(&game, &mut renderer, mid, (200, 200), 4, "mage_bolt");
                    }
                    if bolts == 4 {
                        // (The bolt moved to the night with the clock.)
                        let was = game.clock.tick;
                        game.clock.tick = was - was % DAY_TICKS as u64 + DAY_TICKS as u64 * 95 / 100;
                        let night = game.clock.tick;
                        game.zaps.iter_mut().for_each(|z| z.tick = night - (was - z.tick).min(night));
                        snap(&game, &mut renderer, mid, (200, 200), 4, "mage_bolt_night");
                        game.zaps.iter_mut().for_each(|z| z.tick = was - (night - z.tick));
                        game.clock.tick = was;
                    }
                }
                if necro_at.is_none() && !game.skeletons.iter().any(|s| s.id == necro) {
                    necro_at = Some(bolts);
                }
                if game.skeletons.is_empty() {
                    break;
                }
            }
            felled.push(game.slain);
            let each: Vec<u32> = felled.windows(2).map(|w| w[1] - w[0]).collect();
            let left = game.buildings[tower as usize].as_ref().map_or(0, |b| b.goods[Cargo::RuneStones as usize]);
            println!("{dead} of the dead, a necromancer and 6 crows came; {bolts} bolts felled {} of them, {} left ({} crows), {left} rune stones left: {each:?}", game.slain - before, game.skeletons.len(), crows(&game));
            println!("the necromancer fell to bolt {}", necro_at.map_or("none".to_string(), |b| b.to_string()));
        }
        "salvage" => {
            // Pulled down by the player (the owner, 2026-12-01): a storage
            // yard full of goods and a smithy pulled down - their stacks at
            // their middles, three quarters of what they were built of and
            // all the yard held (`salvage_stacks`); then a house marked over
            // the smithy's stack (`salvage_site`).
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 160.5, dx: 0.0, dy: 1.0 });
            let yard = game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 220.5, y: 300.5, dx: 0.0, dy: 1.0 }).expect("a yard");
            for (c, n) in [(Cargo::Wood, 40), (Cargo::Stone, 30), (Cargo::Coal, 20), (Cargo::IronOre, 12), (Cargo::Clay, 8)] {
                game.put(yard, c, n);
            }
            let smithy = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Smithy, x: 300.5, y: 300.5, dx: 0.0, dy: 1.0 }).expect("a smithy");
            let (a, b) = [yard, smithy].map(|i| game.buildings[i as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap_or_default()).into();
            let _ = game.apply(crate::sim::Command::Bulldoze(a.0, a.1));
            let _ = game.apply(crate::sim::Command::Bulldoze(b.0, b.1));
            game.tick();
            for b in game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Stack) {
                let goods: Vec<String> = Cargo::ALL.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| format!("{} {}", b.goods[c as usize], c.name())).collect();
                println!("a stack at ({:.0}, {:.0}): {}", b.pose.x, b.pose.y, goods.join(", "));
            }
            let snap = |game: &Game, renderer: &mut Renderer, name: &str| {
                let mut frame = Frame::new(140, 80);
                renderer.render(game, &Camera { x: 260.0, y: 300.0, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            };
            snap(&game, &mut renderer, "salvage_stacks");
            if let Err(why) = game.place(Pose { mirror: false, span: 0, kind: Kind::House, x: b.0, y: b.1, dx: 0.0, dy: 1.0 }) {
                println!("no house over the stack: {why}");
            }
            game.tick();
            snap(&game, &mut renderer, "salvage_site");
        }
        "lairs" => {
            // The dead asleep on a new map (`sim/lair.rs`): each lair
            // printed, and the home iron's, the first with giants and the
            // first camp close by; then the whole map, the lairs marked.
            use crate::sim::dead::DeadKind;
            let game = Game::start(&crate::sim::Setup { layout: crate::world::Layout::Passes, size: crate::config::MAP_SIZES[0], seed: args.seed, wave_later: 0 });
            let has = |l: &crate::sim::lair::Lair, kind: DeadKind| l.asleep.iter().filter(|s| s.kind == kind).count();
            for l in &game.lairs {
                println!("({:.0}, {:.0}): {} skeletons, {} giants, {} hounds, {} necromancers", l.at.0, l.at.1, has(l, DeadKind::Skeleton), has(l, DeadKind::Giant), has(l, DeadKind::Hound), has(l, DeadKind::Necromancer));
            }
            let mut snap = |name: &str, (x, y): (f32, f32), zoom: i32, (w, h): (usize, usize), scale: usize| {
                let mut frame = Frame::new(w, h);
                renderer.render(&game, &Camera { x, y, zoom }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), scale);
            };
            for (name, kind) in [("lair_home", DeadKind::Skeleton), ("lair_giants", DeadKind::Giant), ("lair_camp", DeadKind::Necromancer)] {
                if let Some(l) = game.lairs.iter().find(|l| has(l, kind) > 0) {
                    snap(name, l.at, 1, (180, 120), 5);
                }
            }
            // (A small group in the woods, `LAIR_SCATTER`.)
            let woods = |l: &&crate::sim::lair::Lair| l.asleep.len() <= 15 && l.asleep.iter().all(|s| game.world.canopy[game.world.idx(s.x as usize, s.y as usize)] != 0);
            if let Some(l) = game.lairs.iter().find(woods) {
                snap("lair_woods", l.at, 1, (180, 120), 5);
            }
            // (A summoner camp, danger-plan.md: its ring and its
            // necromancers' lights over the fog.)
            if let Some(l) = game.lairs.iter().find(|l| l.summoner) {
                snap("lair_summoner", l.at, 1, (180, 120), 5);
                snap("lair_summoner_far", l.at, 2, (240, 160), 3);
            }
            let mid = game.world.size as f32 / 2.0;
            snap("lairs_map", (mid, mid), 4, (game.world.size / 4, game.world.size / 4), 1);
        }
        "mortar" => {
            // Magic, the top weapon (`config::MAGIC`, magic-plan.md): a
            // thunder mortar 60 px behind a wall, its crew of six at it,
            // thunder shells in its store; the dead coming in close order
            // (`AF_DEAD`, 96) with `AF_GIANTS` giants (2) among them - the
            // mortar, a shell high on its arc, its burst with the forks of
            // lightning, its fire; and what each shell fells.
            use crate::sim::dead::{DeadKind, Skeleton};
            let mut game = Game::with_world(World::blank(1024), args.seed);
            (game.autonomy, game.locks_off, game.debug.instant_garrison) = (false, true, true);
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.5, y: 260.5, dx: 0.0, dy: 1.0 });
            let plan = game.plan_line(Kind::StoneWall, (300.0, 440.0), None, (724.0, 440.0), false);
            if let Err(why) = game.place_line(plan, true) {
                println!("  no wall: {why}");
            }
            let at = Pose { mirror: false, span: 0, kind: Kind::ThunderMortar, x: 512.5, y: 380.5, dx: 0.0, dy: -1.0 };
            let mortar = game.place_built(at).unwrap_or_else(|why| panic!("no thunder mortar: {why}"));
            game.put(mortar, Cargo::ThunderShells, MORTAR_SHELLS);
            let _ = game.apply(crate::sim::Command::Hire(mortar, MORTAR_CREW as u8, crate::sim::war::Arm::Bow));
            for _ in 0..600 {
                game.tick();
            }
            let pose = game.buildings[mortar as usize].as_ref().map(|b| b.pose).unwrap_or(at);
            println!("the mortar at ({:.0}, {:.0}), {} of its crew at it", pose.x, pose.y, game.soldiers.iter().filter(|s| s.visible() && pose.contains(s.x, s.y, 1.0)).count());
            let env = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
            let (dead, giants) = (env("AF_DEAD", 96), env("AF_GIANTS", 2));
            // (The giants spread through the ranks, one in every so many.)
            let stride = ((dead + giants) / giants.max(1)).max(1);
            for k in 0..dead + giants {
                let kind = if giants > 0 && k % stride == stride / 2 && k / stride < giants { DeadKind::Giant } else { DeadKind::Skeleton };
                game.skeletons.push(Skeleton::new(900 + k, 470.0 + (k % 10) as f32 * RAID_FILE, 760.0 + (k / 10) as f32 * RAID_RANK, kind));
            }
            let snap = |game: &Game, renderer: &mut Renderer, (x, y): (f32, f32), (w, h): (usize, usize), scale: usize, name: &str| {
                let mut frame = Frame::new(w, h);
                renderer.render(game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), scale);
            };
            snap(&game, &mut renderer, (pose.x, pose.y), (100, 70), 6, "thunder_mortar");
            let (mut shells, mut felled, mut seen, mut shot) = (0, vec![game.slain], 0u64, false);
            let before = game.slain;
            for _ in 0..3 * DAY_TICKS / 4 {
                game.tick();
                if !shot
                    && let Some(a) = game.arrows_flying.iter().find(|a| a.thunder && a.left < 40)
                {
                    shot = true;
                    snap(&game, &mut renderer, (pose.x, (pose.y + a.y) / 2.0), (200, 300), 3, "thunder_shot");
                }
                if let Some(b) = game.blasts.last().filter(|b| b.tick > seen) {
                    (seen, shells) = (b.tick, shells + 1);
                    felled.push(game.slain);
                }
                if let Some(b) = game.blasts.first().filter(|_| shells == 1) {
                    let age = game.clock.tick - b.tick;
                    for (when, name) in [(2, "thunder_burst"), (CANNON_FIRE_TICKS / 2, "thunder_fire")] {
                        if age == when {
                            snap(&game, &mut renderer, (b.x, b.y), (150, 100), 6, name);
                        }
                    }
                }
                if game.skeletons.is_empty() {
                    break;
                }
            }
            felled.push(game.slain);
            let each: Vec<u32> = felled.windows(2).map(|w| w[1] - w[0]).collect();
            println!("{dead} of the dead and {giants} giants came; {shells} thunder shells felled {} of them, {} left ({} giants): {each:?}", game.slain - before, game.skeletons.len(), game.skeletons.iter().filter(|s| s.giant()).count());
        }
        "training" => {
            // The training ground (2026-11-27): built and empty, then by day
            // the swordsmen and bowmen of the garrison by it drilling there
            // in rows before its pells.
            let mut game = Game::with_world(World::blank(1024), args.seed);
            game.autonomy = false;
            game.camping = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 400.5, y: 512.5, dx: 0.0, dy: 1.0 });
            for y in [450.5, 480.5, 550.5, 580.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 340.5, y, dx: 1.0, dy: 0.0 });
            }
            let garrison = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 480.5, y: 512.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TrainingGround, x: 560.5, y: 512.5, dx: -1.0, dy: 0.0 }) {
                println!("  could not place the training ground: {e}");
            }
            game.add_settlers(40);
            game.set_stock(Cargo::Food, 3000);
            for c in [Cargo::Swords, Cargo::Shields, Cargo::Mail, Cargo::Bows, Cargo::Arrows] {
                game.put(garrison, c, 30);
            }
            let mut frame = Frame::new(240, 135);
            let cam = Camera { x: 540.0, y: 512.0, zoom: 1 };
            renderer.render(&game, &cam, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("training_empty.png"), 6);
            for arm in [crate::sim::war::Arm::Sword, crate::sim::war::Arm::Bow] {
                let _ = game.apply(crate::sim::Command::Hire(garrison, 12, arm));
            }
            for _ in 0..DAY_TICKS / 2 {
                game.tick();
            }
            let ids: Vec<u32> = game.companies.iter().map(|c| c.id).collect();
            for id in ids {
                let _ = game.apply(crate::sim::Command::Home(id));
            }
            let day = game.clock.day() + 1;
            while game.clock.day() < day || game.clock.day_frac() < 0.45 {
                game.tick();
            }
            for _ in 0..20 {
                renderer.render(&game, &cam, &mut frame, 0.1);
            }
            save_png(&frame, &Path::new(&args.out).join("training_drill.png"), 6);
            let on = game.soldiers.iter().filter(|s| s.duty == crate::sim::war::Duty::Train).count();
            let trained = game.training(|_| true).map_or(0.0, |t| t.0);
            println!("{} soldiers, {on} at the training ground, trained {:.0}%", game.soldiers.len(), trained * 100.0);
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
        "paved" => {
            // Stone roads every way they run - along, across, both slants, a
            // bend, a square: close, from one and two steps out, and under
            // snow.
            let mut world = World::blank(512);
            let mut pave = |x: i32, y: i32| world.ground[y as usize * 512 + x as usize] = crate::world::G_PAVED;
            for k in 0..150 {
                for t in 0..5 {
                    pave(180 + k, 232 + t);
                    pave(236 + t, 190 + k % 100);
                    pave(190 + k * 2 / 3 + t, 196 + k * 2 / 3);
                    pave(320 - k * 2 / 3 + t, 200 + k * 2 / 3);
                    // (A bend: a quarter of a ring.)
                    let a = k as f32 / 150.0 * std::f32::consts::FRAC_PI_2;
                    pave(290 + (a.cos() * (30.0 + t as f32)) as i32, 215 - (a.sin() * (30.0 + t as f32)) as i32);
                }
            }
            for y in 252..270 {
                for x in 262..292 {
                    pave(x, y);
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            game.clock.tick = DAY_TICKS as u64 * 9 + DAY_TICKS as u64 / 2;
            for (zoom, name) in [(1, "paved"), (2, "paved_z2"), (4, "paved_z4")] {
                let mut frame = Frame::new(160, 90);
                renderer.render(&game, &Camera { x: 256.0, y: 236.0, zoom }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            }
            game.clock.tick = (3 * SEASON_DAYS as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(160, 90);
            renderer.render(&game, &Camera { x: 256.0, y: 236.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("paved_snow.png"), 6);
        }
        "tiles" => {
            // A clay pit at a river, its pit toward the water; a tile kiln -
            // the workshop under its tiles, the round kiln, the racks. (And a
            // potter till 2026-12-02.)
            let mut world = World::blank(512);
            for y in 0..512usize {
                for x in 309..380usize {
                    world.ground[y * 512 + x] = crate::world::G_WATER;
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 150.5, y: 420.5, dx: 0.0, dy: -1.0 });
            let pit = game.place_built(Pose { mirror: false, span: 0, kind: Kind::ClayPit, x: 277.5, y: 245.5, dx: -1.0, dy: 0.0 });
            let kiln = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TileKiln, x: 215.5, y: 235.5, dx: 0.0, dy: 1.0 });
            println!("clay pit {pit:?}, tile kiln {kiln:?}");
            game.clock.tick = DAY_TICKS as u64 * 9 + DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(160, 90);
            renderer.render(&game, &Camera { x: 250.0, y: 245.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("tiles.png"), 6);
        }
        "alehouse" => {
            // The alehouse's three shapes - a corner tower, a wing, a lean-to
            // and kitchen - by day, and at night with their lanterns lit;
            // and one turned and mirrored.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 400.5, dx: 0.0, dy: -1.0 });
            for (span, x) in [(0u8, 190.5), (1, 250.5), (2, 315.5)] {
                if let Err(e) = game.place_built(Pose { mirror: false, span, kind: Kind::Alehouse, x, y: 230.5, dx: 0.0, dy: 1.0 }) {
                    println!("  could not place ALEHOUSE {span}: {e}");
                }
            }
            let (s, c) = 200f32.to_radians().sin_cos();
            if let Err(e) = game.place_built(Pose { mirror: true, span: 1, kind: Kind::Alehouse, x: 255.5, y: 300.5, dx: c, dy: s }) {
                println!("  could not place ALEHOUSE turned: {e}");
            }
            for (name, at) in [("alehouse_day", DAY_TICKS / 2), ("alehouse_night", DAY_TICKS * 9 / 10)] {
                game.clock.tick = DAY_TICKS as u64 * 9 + at as u64;
                let mut frame = Frame::new(200, 120);
                renderer.render(&game, &Camera { x: 253.0, y: 262.0, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            }
        }
        "tiers" => {
            // A cottage and a town house at each tier: thatch, wood shingles,
            // clay tiles.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 420.5, dx: 0.0, dy: -1.0 });
            for (k, tier) in [1u8, 2, 3].into_iter().enumerate() {
                for (kind, y) in [(Kind::House, 220.5), (Kind::TownHouse, 270.5)] {
                    let x = 200.5 + k as f32 * 56.0;
                    if let Ok(i) = game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 })
                        && let Some(b) = game.buildings[i as usize].as_mut()
                    {
                        (b.tier, b.style) = (tier, tier - 1);
                        b.restamp(&mut game.world);
                    }
                }
            }
            game.clock.tick = DAY_TICKS as u64 * 9 + DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(160, 90);
            renderer.render(&game, &Camera { x: 256.0, y: 245.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("house_tiers.png"), 6);
        }
        "sheep" => {
            // A sheep farm with its flock in the pen, at midday in summer.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 120.5, y: 400.5, dx: 0.0, dy: -1.0 });
            let fold = game.place_built(Pose { mirror: false, span: 0, kind: Kind::SheepFarm, x: 256.5, y: 300.5, dx: 0.0, dy: 1.0 }).unwrap_or(0);
            if let Some(b) = game.buildings[fold as usize].as_mut() {
                (b.flock, b.yard_clear) = (FLOCK_SIZE, true);
            }
            game.clock.tick = (SEASON_DAYS as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 2;
            let mut frame = Frame::new(160, 90);
            renderer.render(&game, &Camera { x: 256.0, y: 286.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("sheep_farm.png"), 6);
        }
        "flip" => {
            // Pairs placed plain and flipped (F): a horse farm and a
            // brewery - each pair mirror images.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 440.5, dx: 0.0, dy: -1.0 });
            for (k, kind) in [Kind::Stable, Kind::Brewery].into_iter().enumerate() {
                for (j, mirror) in [false, true].into_iter().enumerate() {
                    let (x, y) = (190.5 + j as f32 * 130.0, 150.5 + k as f32 * 75.0);
                    let _ = game.place_built(Pose { mirror, span: 0, kind, x, y, dx: 0.0, dy: 1.0 });
                }
            }
            let mut frame = Frame::new(240, 135);
            renderer.render(&game, &Camera { x: 256.0, y: 225.0, zoom: 2 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("flip.png"), 6);
        }
        "archers" => {
            // Villagers with bows of their own standing to shoot at the dead
            // coming in on their houses by day.
            let mut game = Game::with_world(World::blank(512), args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 330.5, dx: 0.0, dy: -1.0 });
            for x in [190.5, 220.5, 290.5, 320.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 270.5, dx: 0.0, dy: -1.0 });
            }
            game.add_settlers(12);
            game.set_stock(Cargo::Food, 2_000);
            game.clock.tick = DAY_TICKS as u64 * 2 / 5;
            for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
                game.tick();
            }
            let day = game.clock.day();
            for n in game.npcs.iter_mut().filter(|n| n.adult(day)) {
                (n.bow, n.arrows, n.iron_arrows) = (true, VILLAGER_ARROWS, VILLAGER_ARROWS);
            }
            let (cx, cy) = game.npcs.iter().filter(|n| n.visible()).fold((0.0f32, 0.0f32, 0.0f32), |(x, y, k), n| (x + n.x, y + n.y, k + 1.0)).into_k();
            for k in 0..6 {
                game.skeletons.push(crate::sim::dead::Skeleton::new(k, cx - 40.0 + k as f32 * 16.0, cy - 110.0, crate::sim::dead::DeadKind::Skeleton));
            }
            let mut shot_one = false;
            for _ in 0..2_000 {
                game.tick();
                let shooting = game.npcs.iter().filter(|n| n.state == crate::sim::npc::State::Shoot).count();
                if !shot_one && shooting >= 3 && !game.arrows_flying.is_empty() {
                    let (sx, sy) = game.npcs.iter().filter(|n| n.state == crate::sim::npc::State::Shoot).fold((0.0f32, 0.0f32, 0.0f32), |(x, y, k), n| (x + n.x, y + n.y, k + 1.0)).into_k();
                    // (Close enough to see the bows, wide enough for the dead in range.)
                    let mut frame = Frame::new(240, 135);
                    let cam = Camera { x: sx, y: sy - 35.0, zoom: 1 };
                    renderer.warm_up(&game, &cam, &frame);
                    renderer.render(&game, &cam, &mut frame, 1.0 / 30.0);
                    save_png(&frame, &Path::new(&args.out).join("archers_shooting.png"), 4);
                    shot_one = true;
                }
                if game.skeletons.is_empty() {
                    break;
                }
            }
            let left: u32 = game.npcs.iter().filter(|n| n.bow).map(|n| n.arrows as u32).sum();
            println!("archers: {} of the dead left, {} slain, {} killed, {left} arrows left in hand", game.skeletons.len(), game.slain, game.killed);
        }
        "horde" => {
            // A raid of thirty, a giant and three hounds coming in on a town
            // through a band of forest, arrayed in bands: spread out on the
            // way, the giant's cut through the trees, halted before the town,
            // and the trodden way they leave behind.
            let mut world = World::blank(768);
            for y in (200..300usize).step_by(5) {
                for x in (0..768usize).step_by(5) {
                    world.plant(x as f32 + 2.5, y as f32 + 2.5, 3.0 + (crate::rng::hash2(x as u32, y as u32, 7) % 3) as f32 * 0.5);
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 384.5, y: 620.5, dx: 0.0, dy: -1.0 });
            for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
                game.tick();
            }
            for k in 0..30 {
                game.skeletons.push(crate::sim::dead::Skeleton::new(k, 384.0 + (k % 6) as f32, 60.0 + (k / 6) as f32, crate::sim::dead::DeadKind::Skeleton));
            }
            game.skeletons.push(crate::sim::dead::Skeleton::new(99, 384.0, 40.0, crate::sim::dead::DeadKind::Giant));
            // (And three hounds, hunting about it: since 2026-12-01.)
            for k in 0..3 {
                game.skeletons.push(crate::sim::dead::Skeleton::new(100 + k, 370.0 + k as f32 * 14.0, 50.0, crate::sim::dead::DeadKind::Hound));
            }
            // (Arrayed, as a raid comes: `dead::Muster`.)
            let ids: Vec<u32> = game.skeletons.iter().map(|s| s.id).collect();
            game.array_raid(1, &ids);
            for (ticks, name) in [(350, "horde_coming"), (500, "horde_forest"), (700, "horde_through")] {
                for _ in 0..ticks {
                    game.tick();
                }
                // (The skeletons' spread, the giant and the hounds left out.)
                let foot = |s: &&crate::sim::dead::Skeleton| s.kind == crate::sim::dead::DeadKind::Skeleton;
                let (n, cx, cy) = game.skeletons.iter().filter(foot).fold((0.0f32, 0.0f32, 0.0f32), |(n, x, y), s| (n + 1.0, x + s.x, y + s.y));
                let xs: Vec<f32> = game.skeletons.iter().filter(foot).map(|s| s.x).collect();
                let ys: Vec<f32> = game.skeletons.iter().filter(foot).map(|s| s.y).collect();
                let near: Vec<f32> = game.skeletons.iter().map(|a| game.skeletons.iter().filter(|b| b.id != a.id).map(|b| (a.x - b.x).hypot(a.y - b.y)).fold(f32::MAX, f32::min)).collect();
                println!("{name}: x {:.0}..{:.0}, y {:.0}..{:.0}, nearest neighbour mean {:.1}", xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(f32::MIN, f32::max), ys.iter().cloned().fold(f32::MAX, f32::min), ys.iter().cloned().fold(f32::MIN, f32::max), near.iter().sum::<f32>() / near.len().max(1) as f32);
                shot(&game, &mut renderer, cx / n.max(1.0), cy / n.max(1.0), 1, name, &args.out);
            }
            game.skeletons.clear();
            shot(&game, &mut renderer, 384.0, 250.0, 1, "horde_trail", &args.out);
            println!("horde: {} trunks lying", game.world.trunks.len());
        }
        "giants" => {
            // A giant and four skeletons come at a wall sealed against rock
            // at both ends: on the way, the club brought down on the wall, the
            // gap with the dead coming through, and the builders raising it
            // again once they are gone.
            use crate::sim::dead::{DeadKind, Prey, Skeleton};
            let mut world = World::blank(512);
            for y in 180..320usize {
                for x in (0..80usize).chain(432..512) {
                    world.ground[y * 512 + x] = crate::world::G_MOUNTAIN;
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 420.5, dx: 0.0, dy: -1.0 });
            for x in [180.5, 330.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 330.5, dx: 0.0, dy: -1.0 });
            }
            game.add_settlers(20);
            game.set_stock(Cargo::Food, 2000);
            game.set_stock(Cargo::Wood, 300);
            let plan = game.plan_line(Kind::StoneWall, (90.0, 250.0), None, (422.0, 250.0), false);
            let _ = game.place_line(plan, true);
            for _ in 0..(FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20) {
                game.tick();
            }
            let dead = |id: u32, x: f32, y: f32, giant: bool| Skeleton { id, x, y, hp: if giant { GIANT_HP } else { SKELETON_HP }, wait: 0, prey: Prey::None, reached: false, aim: u16::MAX, look: (256.0, 250.0), striking: false, kind: if giant { DeadKind::Giant } else { DeadKind::Skeleton }, step: (0.0, 0.0), climb: 0, lured: None, low: 0, hurt: 0 };
            game.skeletons.push(dead(0, 256.0, 170.0, true));
            for k in 0..4 {
                game.skeletons.push(dead(1 + k, 240.0 + k as f32 * 9.0, 158.0, false));
            }
            let mut frame = Frame::new(160, 90);
            let mut snap = |game: &Game, name: &str, at: (f32, f32)| {
                renderer.render(game, &Camera { x: at.0, y: at.1, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            };
            let giant = |game: &Game| game.skeletons.iter().find(|s| s.giant()).map(|s| (s.x, s.y));
            for _ in 0..300 {
                game.tick();
            }
            snap(&game, "giants_approach", giant(&game).unwrap_or((256.0, 200.0)));
            // Mid-blow at the wall.
            for _ in 0..4000 {
                game.tick();
                if game.skeletons.iter().any(|s| s.giant() && s.striking && s.wait < GIANT_SWING - 20) {
                    break;
                }
            }
            snap(&game, "giants_club", giant(&game).unwrap_or((256.0, 240.0)));
            for _ in 0..4000 {
                game.tick();
                if giant(&game).is_some_and(|g| g.1 > 268.0) {
                    break;
                }
            }
            snap(&game, "giants_breach", (256.0, 255.0));
            // The dead gone, on till the builders have a broken section half up.
            game.skeletons.clear();
            for _ in 0..2 * DAY_TICKS {
                game.tick();
                if game.buildings.iter().flatten().any(|b| b.broken && b.progress * 2 > b.pose.build_work()) {
                    break;
                }
            }
            snap(&game, "giants_repair", (256.0, 255.0));
            println!("smashed {}, broken sections left {}", game.smashed, game.buildings.iter().flatten().filter(|b| b.broken).count());
            // A ballista behind the wall, with bolts and its own crew of two,
            // and another giant coming: the crew winding it, and the giant's bones.
            if let Ok(b) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Ballista, x: 256.5, y: 290.5, dx: 0.0, dy: -1.0 }) {
                game.buildings[b as usize].as_mut().unwrap().goods[Cargo::Bolts as usize] = BALLISTA_BOLTS;
                game.bolts += BALLISTA_BOLTS;
                let _ = game.apply(crate::sim::Command::Hire(b, 2, crate::sim::war::Arm::Bow));
                for _ in 0..DAY_TICKS {
                    game.tick();
                    if game.soldiers.iter().filter(|s| game.ballista_at(s.x, s.y) == Some(b)).count() == BALLISTA_CREW {
                        break;
                    }
                }
                game.skeletons.push(dead(10, 236.0, 165.0, true));
                for _ in 0..3000 {
                    game.tick();
                    if game.arrows_flying.iter().any(|a| a.bolt && a.y < 250.0 && a.y > 160.0) {
                        break;
                    }
                }
                let mut tall = Frame::new(170, 180);
                let mut snap_tall = |game: &Game, name: &str| {
                    renderer.render(game, &Camera { x: 252.0, y: 212.0, zoom: 1 }, &mut tall, 0.0);
                    save_png(&tall, &Path::new(&args.out).join(format!("{name}.png")), 5);
                };
                snap_tall(&game, "giants_ballista");
                for _ in 0..3000 {
                    game.tick();
                    if game.skeletons.is_empty() {
                        break;
                    }
                }
                snap_tall(&game, "giants_felled");
                println!("the second giant {}", if game.skeletons.is_empty() { "fell to the ballista" } else { "still stands" });
            }
        }
        "wallpath" => {
            // A wall drawn through several points is one wall (the owner,
            // 2026-12-07): a zigzag, a gentle run, a ring and a star, each
            // one line facing one way, its sharp corners turrets; a moat
            // along the gentle run.
            let world = World::blank(768);
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 384.5, y: 700.5, dx: 0.0, dy: -1.0 });
            let mut lay = |pts: &[(f32, f32)]| -> Option<u16> {
                let plan = game.plan_path(Kind::StoneWall, pts, None);
                match game.place_line(plan, true) {
                    Ok(l) => Some(l),
                    Err(e) => {
                        println!("  could not lay {pts:?}: {e}");
                        None
                    }
                }
            };
            lay(&[(40.0, 120.0), (110.0, 60.0), (150.0, 140.0), (220.0, 50.0), (250.0, 150.0), (330.0, 110.0)]);
            let gentle = lay(&[(400.0, 150.0), (460.0, 90.0), (530.0, 70.0), (600.0, 95.0), (650.0, 60.0), (710.0, 80.0)]);
            lay(&[(60.0, 250.0), (300.0, 240.0), (320.0, 400.0), (180.0, 430.0), (50.0, 390.0), (60.0, 250.0)]);
            let star: Vec<(f32, f32)> = (0..=10).map(|k| {
                let a = k as f32 * std::f32::consts::PI / 5.0;
                let r = if k % 2 == 0 { 110.0 } else { 50.0 };
                (560.0 + a.sin() * r, 340.0 - a.cos() * r)
            }).collect();
            lay(&star);
            // Walls joined (the owner, 2026-12-07: a long wall, then a U
            // added onto it): a small tower where each foot of the U sits
            // on the long wall, and on the U's own corners; one where a
            // wall runs on from the long wall's end at a sharp turn; none
            // where one carries straight on.
            lay(&[(110.0, 560.0), (340.0, 560.0)]);
            lay(&[(170.0, 560.0), (170.0, 490.0), (270.0, 490.0), (270.0, 560.0)]);
            lay(&[(340.0, 560.0), (315.0, 490.0)]);
            lay(&[(110.0, 560.0), (50.0, 560.0)]);
            for at in [(320.0, 400.0)] {
                let on = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::Tower, x: at.0 + 6.5, y: at.1 + 4.5, dx: 0.0, dy: 1.0 });
                match game.place_built(on) {
                    Ok(t) => println!("  a tower on the turret at {at:?}: at {:.1},{:.1} facing {:.2},{:.2}, its door {:?}", on.x, on.y, on.dx, on.dy, game.buildings[t as usize].as_ref().map(|b| b.door)),
                    Err(e) => println!("  no tower on the turret at {at:?}: {e}"),
                }
            }
            // Wall stairs along each (a wall is laid with none: the player's
            // to set), about one to every 96 px where there is room.
            wall_stairs(&mut game);
            if let Some(plan) = gentle.and_then(|l| game.plan_along(Kind::Moat, l)) {
                let _ = game.place_line(plan, true);
            }
            for _ in 0..30 {
                game.tick();
            }
            for l in game.lines.iter().flatten() {
                println!("  {:?}: {:.0} px, {} sections, {} corners, {} wall stairs, outside {}", l.kind, l.len, l.sections.len(), l.corners.len(), l.stairs.len(), l.outside);
            }
            let mut frame = Frame::new(350, 190);
            for (name, x, y) in [("path_zigzag", 185.0, 100.0), ("path_gentle", 555.0, 100.0), ("path_ring", 185.0, 335.0), ("path_star", 560.0, 340.0), ("path_joins", 185.0, 530.0)] {
                renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 4);
            }
            // The same long wall and U as a save from before 2026-12-07 has
            // them: each length a wall of its own, joined, no turret - and
            // what loading that save makes of them.
            use crate::sim::Command;
            for (a, b) in [((450.0, 560.0), (700.0, 560.0)), ((520.0, 560.0), (520.0, 490.0)), ((520.0, 490.0), (630.0, 490.0)), ((630.0, 490.0), (630.0, 560.0))] {
                if let Err(e) = game.apply(Command::PlaceLine(Kind::StoneWall, a, None, b, false)) {
                    println!("  could not lay {a:?} to {b:?}: {e}");
                }
            }
            let sites: Vec<u16> = game.lines.iter().flatten().flat_map(|l| l.sections.clone()).collect();
            for i in sites {
                game.finish(i);
            }
            renderer.render(&game, &Camera { x: 575.0, y: 530.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("path_joins_old_before.png"), 4);
            game.after_load(&[], false);
            println!("  after loading: {} corners on the old walls", game.lines.iter().flatten().skip(8).map(|l| l.corners.len()).sum::<usize>());
            renderer.render(&game, &Camera { x: 575.0, y: 530.0, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("path_joins_old.png"), 4);
        }
        "walls" => {
            // Walls as lines: one straight with a gatehouse cut in, villagers
            // walking through, and a moat dug along it; one at a slant across
            // an old road, its gatehouse put in by itself; a bent one sealed
            // against a rock face; and one only marked out, going up.
            let mut world = World::blank(512);
            for y in 330..470usize {
                for x in 470..512usize {
                    let face = 470 + (crate::rng::hash2(y as u32, 0, 3) % 5) as usize;
                    if x >= face {
                        world.ground[y * 512 + x] = crate::world::G_MOUNTAIN;
                    }
                }
            }
            for y in 0..512usize {
                for x in 360..366usize {
                    world.ground[y * 512 + x] = crate::world::G_ROAD;
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.5, y: 420.5, dx: 0.0, dy: -1.0 });
            let lay = |game: &mut Game, a: (f32, f32), bend: Option<(f32, f32)>, b: (f32, f32), built: bool| {
                let plan = game.plan_line(Kind::StoneWall, a, bend, b, false);
                if let Err(e) = game.place_line(plan, built) {
                    println!("  could not lay a wall {a:?} -> {b:?}: {e}");
                }
            };
            lay(&mut game, (60.0, 200.0), None, (250.0, 200.0), true);
            let _ = game.cut_gate(155.0, 200.0);
            let gate = game.lines.iter().flatten().flat_map(|l| l.gates.clone()).collect::<Vec<_>>();
            for g in gate {
                game.finish(g);
            }
            let plan = game.plan_line(Kind::StoneWall, (280.0, 120.0), None, (450.0, 260.0), false);
            if let Err(e) = game.place_line(plan, true) {
                println!("  could not lay a stone wall: {e}");
            }
            // A tower set on the first wall east of its gatehouse, staffed
            // with a crew of its own.
            let tower = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::Tower, x: 215.5, y: 205.5, dx: 0.0, dy: 1.0 });
            if let Ok(t) = game.place_built(tower) {
                game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
                game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
                let _ = game.apply(crate::sim::Command::Hire(t, TOWER_ARCHERS as u8, crate::sim::war::Arm::Bow));
            }
            game.add_settlers(20);
            game.set_stock(Cargo::Food, 1000);
            // A swordsmen's and a bowmen's company, to go up on the first wall.
            for (arm, x, kit) in [(crate::sim::war::Arm::Sword, 100.5, [Cargo::Swords, Cargo::Shields]), (crate::sim::war::Arm::Bow, 200.5, [Cargo::Bows, Cargo::Arrows])] {
                match game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x, y: 252.5, dx: 0.0, dy: -1.0 }) {
                    Ok(g) => {
                        for c in kit {
                            game.put(g, c, 20);
                        }
                        let _ = game.apply(crate::sim::Command::Hire(g, 6, arm));
                    }
                    Err(e) => println!("  no garrison: {e}"),
                }
            }
            for _ in 0..DAY_TICKS / 2 {
                game.tick();
            }
            // A moat dug along the first wall, a gap left at its gatehouse.
            if let Some(l) = game.building_at(70.0, 200.0).and_then(|i| game.line_of(i)) {
                if let Some(plan) = game.plan_along(Kind::Moat, l) {
                    let _ = game.place_line(plan, true);
                }
            }
            // A bent length, built, its end carried into the rock; and one
            // only marked out, going up.
            lay(&mut game, (300.0, 420.0), Some((380.0, 360.0)), (462.0, 400.0), true);
            // (Stone for the one going up.)
            game.set_stock(Cargo::Stone, 400);
            let plan = game.plan_line(Kind::StoneWall, (60.0, 300.0), None, (250.0, 330.0), false);
            let _ = game.place_line(plan, false);
            // Wall stairs on every wall standing (a wall is laid with none:
            // the player sets each), and on the slanted wall one more, turned
            // the other way and only marked out.
            let walls: Vec<u16> = game.lines.iter().enumerate().filter(|(_, l)| l.as_ref().is_some_and(|l| l.kind.wall_line())).map(|(i, _)| i as u16).collect();
            for &l in &walls {
                let built = game.lines[l as usize].as_ref().is_some_and(|l| l.sections.iter().all(|&b| game.buildings[b as usize].as_ref().is_some_and(|b| b.built)));
                if built {
                    game.stairs_along(l, 96.0);
                }
            }
            let slant = game.building_at(303.0, 139.0).and_then(|i| game.line_of(i));
            let mut ramparts = (370.0, 210.0);
            if let Some(l) = slant.and_then(|l| game.lines[l as usize].clone()) {
                let free = (20..l.len as i32 - 20).step_by(4).map(|s| l.point(s as f32, 0.0)).find(|at| game.rampart_at(at.0, at.1, -1.0).is_ok());
                match free.map(|at| (at, game.add_rampart(at.0, at.1, -1.0))) {
                    Some((at, Ok(_))) => ramparts = at,
                    other => println!("  no wall stairs marked out on the slanted wall: {:?}", other.map(|o| o.1)),
                }
            }
            println!("  wall stairs: {}", game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Rampart).count());
            for _ in 0..200 {
                game.tick();
            }
            let mut frame = Frame::new(240, 135);
            for (name, x, y) in [("walls_straight", 155.0, 200.0), ("walls_slant", 370.0, 210.0), ("walls_wall_stairs", ramparts.0, ramparts.1), ("walls_site", 155.0, 310.0), ("walls_curve", 400.0, 390.0)] {
                renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            }
            // The two companies, joined, sent up on the first wall west of
            // its gatehouse: halfway up the stair, and stood along the walkway.
            let field: Vec<u32> = game.companies.iter().filter(|c| !game.is_crew(c.id)).map(|c| c.id).collect();
            if field.len() >= 2 {
                let (a, b) = (field[0], field[1]);
                // (No night camp: it is dusk by now, and a company that
                // pitches its camp stays down - 0 of 12 went up, the
                // pictures empty, till 2026-12-07.)
                game.camping = false;
                let _ = game.apply(crate::sim::Command::Join(a, b));
                if let Err(e) = game.apply(crate::sim::Command::Move(a, (100.0, 196.0))) {
                    println!("  could not send them up the wall: {e}");
                }
                let mut climbing = false;
                for _ in 0..2000 {
                    game.tick();
                    if !climbing && game.soldiers.iter().filter(|s| s.company == a && s.up.is_some()).count() >= 4 {
                        climbing = true;
                        renderer.render(&game, &Camera { x: 100.0, y: 215.0, zoom: 1 }, &mut frame, 0.0);
                        save_png(&frame, &Path::new(&args.out).join("walls_stairs.png"), 6);
                    }
                    if game.soldiers.iter().filter(|s| s.company == a).all(|s| s.up.is_some_and(|u| !u.moving)) {
                        break;
                    }
                }
                renderer.render(&game, &Camera { x: 100.0, y: 215.0, zoom: 1 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join("walls_walkway.png"), 6);
                println!("  {} of {} soldiers up on the wall", game.soldiers.iter().filter(|s| s.up.is_some()).count(), game.soldiers.iter().filter(|s| s.company == a).count());
            }
            while game.clock.day_frac() < 0.9 {
                game.tick();
            }
            for _ in 0..20 {
                renderer.render(&game, &Camera { x: 155.0, y: 250.0, zoom: 1 }, &mut frame, 0.1);
            }
            save_png(&frame, &Path::new(&args.out).join("walls_night.png"), 6);
            println!("{} lines, {} gatehouses", game.lines.iter().flatten().count(), game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Gate).count());
        }
        "warcamp" => {
            // A company of 24 swordsmen posted at the edge of a wood: pitching
            // its camp at dusk (trees felled on its ground), asleep at night
            // round the fires with the watch in a ring, and back in its line
            // in the morning with the camp standing behind it.
            let mut world = World::blank(2048);
            for y in (900..1150).step_by(7) {
                for x in (740..880).step_by(7) {
                    if (x + y) % 3 != 0 {
                        world.plant(x as f32, y as f32, 3.0);
                    }
                }
            }
            let mut game = Game::with_world(world, args.seed);
            game.autonomy = false;
            game.clock.tick = (DAY_TICKS as f32 * 0.3) as u64;
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 600.5, y: 1024.5, dx: 0.0, dy: 1.0 });
            for y in [960.5, 990.5, 1060.5, 1090.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 540.5, y, dx: 1.0, dy: 0.0 });
            }
            let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 680.5, y: 1024.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
            game.add_settlers(40);
            game.set_stock(Cargo::Food, 3000);
            for c in [Cargo::Swords, Cargo::Shields] {
                game.put(g, c, 30);
            }
            game.set_stock(Cargo::Wood, 300);
            while game.clock.day_frac() < 0.3 || game.clock.day_frac() > 0.35 {
                game.tick();
            }
            let _ = game.apply(crate::sim::Command::Rally(g, Some((900.0, 1024.0))));
            let _ = game.apply(crate::sim::Command::Hire(g, 24, crate::sim::war::Arm::Sword));
            let mut frame = Frame::new(240, 135);
            // The swordsmen's company and its camp.
            let swords = game.companies.iter().find(|c| c.home == g).map_or(0, |c| c.id);
            let site = |game: &Game| game.camp_of(swords).map(|k| game.war_camps[k].centre);
            let cam = |c: (f32, f32)| Camera { x: (c.0 + 900.0) / 2.0, y: c.1, zoom: 1 };
            let mut shot = |game: &Game, cam: Camera, name: &str, frame: &mut Frame| {
                for _ in 0..10 {
                    renderer.render(game, &cam, frame, 0.1);
                }
                save_png(frame, &Path::new(&args.out).join(format!("{name}.png")), 6);
            };
            let mut pitching = false;
            let day = game.clock.day();
            while game.clock.day() == day {
                game.tick();
                let built = game.camp_of(swords).map_or(0, |k| game.war_camps[k].pieces.iter().filter(|p| p.built.is_some()).count());
                if !pitching && built >= 3 {
                    pitching = true;
                    shot(&game, cam(site(&game).unwrap_or((860.0, 1024.0))), "warcamp_pitching", &mut frame);
                }
            }
            let at = site(&game).unwrap_or((860.0, 1024.0));
            shot(&game, cam(at), "warcamp_night", &mut frame);
            while game.clock.day_frac() < 0.4 {
                game.tick();
            }
            shot(&game, cam(at), "warcamp_morning", &mut frame);
            // Its fifth day: fenced, its watchtowers up, clutter about.
            let day0 = game.camp_of(swords).map_or(0, |k| game.war_camps[k].day);
            while game.clock.day() < day0 + CAMP_TOWER_DAY || game.clock.day_frac() < 0.5 {
                game.tick();
            }
            shot(&game, cam(at), "warcamp_day5", &mut frame);
            // Moved off, the camp left behind, half rotted away.
            let _ = game.apply(crate::sim::Command::Move(swords, (1000.0, 1250.0)));
            for _ in 0..DAY_TICKS * CAMP_ROT_DAYS / 2 {
                game.tick();
            }
            shot(&game, cam(at), "warcamp_left", &mut frame);
            println!("  {} soldiers; {} camps", game.soldiers.len(), game.war_camps.len());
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
            game.spawn_group(500.5, 1024.5, 10);
            for _ in 0..120 {
                game.tick();
            }
            let (x, y) = centre(&game);
            renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join("camp_wagon.png"), 4);
            while game.clock.day_frac() < game.clock.schedule().2 - 0.03 {
                game.tick();
            }
            game.spawn_group(60.5, 1024.5, 10);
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
    // The town hall as the player marks it, its well with it.
    let (fs, fc) = (180.0f32 - 90.0).to_radians().sin_cos();
    if let Err(e) = game.apply(crate::sim::Command::Place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: cx, y: cy, dx: fc, dy: fs })) {
        println!("  could not place the town hall: {e}");
    }
    let mut place = |kind: Kind, angle: f32, radius: f32, turn: f32| {
        let (s, c) = angle.to_radians().sin_cos();
        let (fs, fc) = (angle + 180.0 + turn).to_radians().sin_cos();
        let pose = Pose { mirror: false, span: 0, kind, x: cx + c * radius, y: cy + s * radius, dx: fc, dy: fs };
        if let Err(e) = game.place(pose) {
            println!("  could not place {} at {:.0} deg: {e}", kind.name(), angle);
        }
    };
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
    // And a town planner by the hall: only a planner's build area is built
    // in of the villagers' own accord (since 2026-11-27).
    game.plan_by_hall();
}

/// A close look at one spot: a small frame, much enlarged.
fn close(game: &Game, renderer: &mut Renderer, x: f32, y: f32, name: &str, out: &str) {
    let mut frame = Frame::new(160, 90);
    let cam = Camera { x, y, zoom: 1 };
    renderer.warm_up(game, &cam, &frame);
    renderer.render(game, &cam, &mut frame, 1.0 / 30.0);
    save_png(&frame, &Path::new(out).join(format!("{name}.png")), 6);
}

/// The village's life up close: carts on the roads and the ruts they leave,
/// children at play, the clutter of yards and animals,
/// the weather, and what the village remembers.
/// The logistics center at work: first in a village the villagers run, with
/// more people than places; then in a small town four times over - its
/// haulers on foot, with hand carts only, with horse carts only, and with
/// both - each hour how many work there and how many are without work, and
/// what its haulers carry and with what.
fn logistics(game: &mut Game, renderer: &mut Renderer, args: &Args) {
    let hour = DAY_TICKS / 24;
    // A town of the villagers' own on the generated map, as in `settle`; on
    // its tenth day the player puts up a center by the hall, with carts.
    let c = args.size as f32 / 2.0;
    game.stand_in = true;
    let _ = game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 });
    game.plan_by_hall();
    while game.clock.day() < 10 {
        game.tick();
    }
    let hall = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map_or((c, c), |b| (b.pose.x, b.pose.y));
    let spot = (0..400).map(|k| (k / 20, k % 20)).map(|(r, a)| {
        let (s, co) = (a as f32 * 0.314).sin_cos();
        Pose { mirror: false, span: 0, kind: Kind::Logistics, x: (hall.0 + co * (60.0 + r as f32 * 12.0)).floor() + 0.5, y: (hall.1 + s * (60.0 + r as f32 * 12.0)).floor() + 0.5, dx: 0.0, dy: 1.0 }
    }).find(|p| game.check_place(p).is_ok());
    let Some(pose) = spot else {
        println!("town: no room for a logistics center");
        return;
    };
    let center = game.place(pose).unwrap_or(NONE);
    println!("town on day {}: {} villagers; logistics center {center} at ({:.0}, {:.0})", game.clock.day(), game.villagers(), pose.x, pose.y);
    let mut put = false;
    for h in 0..96 {
        for _ in 0..hour {
            game.tick();
        }
        let Some(built) = game.buildings.get(center as usize).and_then(|b| b.as_ref()).map(|b| b.built) else { break };
        if built && !put {
            game.put(center, Cargo::Carts, 4);
            game.put(center, Cargo::HorseCarts, 2);
            put = true;
        }
        let b = game.buildings[center as usize].as_ref().unwrap();
        let day = game.clock.day();
        let census = game.census();
        let haulers: Vec<_> = game.npcs.iter().filter(|n| n.job == center).collect();
        let carrying = haulers.iter().filter(|n| n.carry > 0).count();
        let fetching = haulers.iter().filter(|n| n.carry == 0 && n.site != NONE).count();
        let idle = haulers.iter().filter(|n| n.carry == 0 && n.site == NONE).count();
        let temps = haulers.iter().filter(|n| n.temp).count();
        let jobless_carrying = game.npcs.iter().filter(|n| !n.guest && n.adult(day) && n.job == NONE && n.carry > 0).count();
        let loads: u32 = game.hauls.iter().map(|h| h.loads as u32).sum();
        println!(
            "  day {day} {:02}:00  {} center workers {}/{} ({temps} temps of {}): carrying {carrying}, going for a load {fetching}, idle {idle}  |  hauls waiting {loads} loads  |  without work {} (carrying {jobless_carrying}, building {})  carts out {:?}",
            (h + 1) % 24,
            if b.built { "built" } else { "site " },
            b.workers,
            Kind::Logistics.jobs(),
            b.wanted.saturating_sub(LOGISTICS_STAFF).min(LOGISTICS_TEMPS),
            census.free,
            census.building,
            game.carts_out
        );
    }

    // A small town: wood waits in a yard far out; the center brings it in.
    for (mode, carts, horse_carts) in [("people", 0, 0), ("carts", 6, 0), ("horses", 0, 6), ("all", 3, 3)] {
        let mut game = Game::with_world(World::blank(768), args.seed);
        game.autonomy = false;
        let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 384.5, dx: 1.0, dy: 0.0 });
        for y in [250.5, 280.5, 310.5, 460.5, 490.5, 520.5] {
            let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 140.5, y, dx: 1.0, dy: 0.0 });
        }
        let center = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Logistics, x: 330.5, y: 480.5, dx: 0.0, dy: -1.0 }).unwrap_or(0);
        let yard = game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 600.5, y: 384.5, dx: -1.0, dy: 0.0 }).unwrap_or(0);
        // (A forester by the yard: what is made near it, it sends away.)
        let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodcutter, x: 640.5, y: 430.5, dx: -1.0, dy: 0.0 });
        game.npcs.clear();
        game.add_settlers(10);
        game.set_stock(Cargo::Food, 2_000);
        game.set_stock(Cargo::Wood, 0);
        game.set_stock(Cargo::Carts, 0);
        game.set_stock(Cargo::HorseCarts, 0);
        game.set_stock(Cargo::Hay, if horse_carts > 0 { 100 } else { 0 });
        game.put(center, Cargo::Carts, carts);
        game.put(center, Cargo::HorseCarts, horse_carts);
        if let Some(b) = game.buildings[center as usize].as_mut() {
            b.horses = if horse_carts > 0 { 8 } else { 0 };
        }
        // (The horses are first fed the next morning.)
        while game.clock.day() < 1 || game.clock.tick % DAY_TICKS as u64 != DAY_TICKS as u64 / 4 {
            game.tick();
        }
        // The yard kept full all day, and what reaches the town used at once,
        // so there is always more to bring in.
        game.put(yard, Cargo::Wood, 400);
        let in_yard = |game: &Game| game.buildings[yard as usize].as_ref().map_or(0, |b| b.goods[Cargo::Wood as usize]);
        let mut brought = 0;
        // Loads picked up by the center's haulers: on foot, by hand cart, by horse cart.
        let (mut loads, mut carrying) = ([0u32; 3], vec![0u8; 64]);
        let mut shot = false;
        println!("{mode}: {carts} hand carts, {horse_carts} horse carts");
        for h in 6..20 {
            for _ in 0..hour {
                if game.clock.tick % 20 == 0 {
                    let left = in_yard(&game);
                    brought += game.stock(Cargo::Wood) - left;
                    game.set_stock(Cargo::Wood, 0);
                    game.put(yard, Cargo::Wood, 400);
                }
                game.tick();
                for (k, n) in game.npcs.iter().enumerate().take(carrying.len()) {
                    if n.job == center && n.carry > 0 && carrying[k] == 0 {
                        loads[n.cart.min(2) as usize] += 1;
                    }
                    carrying[k] = n.carry;
                }
                if !shot && let Some(n) = game.npcs.iter().find(|n| n.job == center && n.carry > 0 && n.x < 520.0) {
                    let mut frame = Frame::new(320, 180);
                    renderer.render(&game, &Camera { x: n.x, y: n.y, zoom: 1 }, &mut frame, 0.0);
                    save_png(&frame, &Path::new(&args.out).join(format!("logistics_{mode}.png")), 4);
                    shot = true;
                }
            }
            let c = game.census();
            let workers = game.buildings[center as usize].as_ref().map_or(0, |b| b.workers);
            println!("  {:02}:00  center workers {workers}/{}  without work {}  wood brought in {brought}", h + 1, Kind::Logistics.jobs(), c.free);
        }
        println!("  loads: {} on foot, {} by hand cart, {} by horse cart; brought in {brought} wood in the day", loads[0], loads[1], loads[2]);
    }
}

fn life(renderer: &mut Renderer, args: &Args) {
    // Every kind of cart at nine headings, each just round a bend in its road:
    // a hand cart empty and loaded, a horse cart, a settlers' wagon.
    let mut show = Game::with_world(World::blank(512), args.seed);
    show.clock.tick = DAY_TICKS as u64 / 2;
    let rows = [(1, false, 0, Cargo::Food), (1, false, 10, Cargo::Wood), (2, false, 30, Cargo::Stone), (2, false, 30, Cargo::Food), (0, true, 0, Cargo::Food)];
    for (row, &(cart, wagon, carry, cargo)) in rows.iter().enumerate() {
        for k in 0..9 {
            let a = k as f32 * 40f32.to_radians();
            let (x, y) = (40.0 + k as f32 * 36.0, 34.0 + row as f32 * 44.0);
            let (c, s) = (a.cos(), a.sin());
            let (bc, bs) = ((a - 0.9).cos(), (a - 0.9).sin());
            let mut n = crate::sim::npc::Npc::new(show.npcs.len() as u32, x, y, -1000, 1000);
            n.path = vec![(x - c * 8.0 - bc * 30.0, y - s * 8.0 - bs * 30.0), (x - c * 8.0, y - s * 8.0), (x + c * 30.0, y + s * 30.0)];
            n.next = 2;
            (n.state, n.cart, n.wagon, n.carry, n.cargo) = (State::ToStore, cart, wagon, carry, cargo);
            show.npcs.push(n);
        }
    }
    let mut frame = Frame::new(360, 240);
    renderer.render(&show, &Camera { x: 180.0, y: 120.0, zoom: 1 }, &mut frame, 0.0);
    save_png(&frame, &Path::new(&args.out).join("life_carts_headings.png"), 4);

    // The dead on a summer's day: the town's own lying about a small
    // village, and the fallen dead (the enemy) where they were cut down -
    // each a day, and gone (no graveyard since 2026-12-02, the owner's).
    let mut yard = Game::with_world(World::blank(512), args.seed);
    yard.autonomy = false;
    yard.clock.tick = (SEASON_DAYS as u64 + 2) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    yard.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 256.5, dx: 1.0, dy: 0.0 }).ok();
    for y in [150.5, 180.5, 330.5, 360.5] {
        yard.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 140.5, y, dx: 1.0, dy: 0.0 }).ok();
    }
    yard.npcs.clear();
    yard.add_settlers(8);
    yard.set_stock(Cargo::Food, 1_000);
    let fell = yard.clock.tick;
    for k in 0..9 {
        yard.bodies.push(crate::sim::remember::Body { x: 170.0 + (k % 3) as f32 * 9.0, y: 300.0 + (k / 3) as f32 * 7.0, at: fell, bitten: false });
    }
    close(&yard, renderer, 180.0, 307.0, "life_dead_village", &args.out);
    // Their bones lie a day on ground stained black, and are gone; the
    // stain fades after.
    for k in 0..30 {
        let (x, y) = (390.0 + (k % 6) as f32 * 8.0, 320.0 + (k / 6) as f32 * 9.0);
        yard.foes.push(crate::sim::remember::Fallen { x, y, at: fell });
        let square = ((x / STAIN_SQUARE) as i16, (y / STAIN_SQUARE) as i16, yard.clock.day());
        if !yard.stains.contains(&square) {
            yard.stains.push(square);
        }
    }
    close(&yard, renderer, 410.0, 340.0, "life_fallen", &args.out);
    let mut bare = false;
    for _ in 0..DAY_TICKS * 2 / 20 {
        for _ in 0..20 {
            yard.tick();
        }
        // The bones gone after their day, the ground black still.
        if !bare && yard.foes.is_empty() {
            close(&yard, renderer, 410.0, 340.0, "life_fallen_gone", &args.out);
            bare = true;
        }
    }
    println!("the dead scene: {} of the town's dead lying, {} of the fallen, {} squares of ground stained", yard.bodies.len(), yard.foes.len(), yard.stains.len());

    // Fire on a summer's day: lightning in a house by a pond (by a well
    // till 2026-12-02), and in a wood.
    let mut world = World::blank(512);
    for y in 410..432 {
        for x in 165..190 {
            world.ground[y * 512 + x] = crate::world::G_WATER;
        }
    }
    for y in (60..200).step_by(5) {
        for x in (300..480).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut fire = Game::with_world(world, args.seed);
    fire.autonomy = false;
    fire.clock.tick = (SEASON_DAYS as u64 + 3) * DAY_TICKS as u64 + DAY_TICKS as u64 * 3 / 10;
    fire.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 300.5, dx: 0.0, dy: 1.0 }).ok();
    let mut houses = Vec::new();
    for x in [150.5, 200.5, 250.5] {
        houses.push(fire.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: 370.5, dx: 0.0, dy: -1.0 }).unwrap_or(NONE));
    }
    fire.npcs.clear();
    fire.add_settlers(12);
    fire.set_stock(Cargo::Food, 1_000);
    for _ in 0..300 {
        fire.tick();
    }
    let house = fire.buildings.get(houses[1] as usize).and_then(|b| b.as_ref()).map_or((200.0, 370.0), |b| (b.pose.x, b.pose.y));
    fire.strike_at(house.0, house.1);
    fire.strike_at(390.0, 130.0);
    let mut seen = [false; 2];
    for _ in 0..DAY_TICKS / 20 {
        for _ in 0..20 {
            fire.tick();
        }
        let line = fire.npcs.iter().filter(|n| n.state == State::Fire && n.next >= n.path.len() && (n.tx - n.x).hypot(n.ty - n.y) <= 1.0).count();
        if !seen[0] && line >= 6 {
            close(&fire, renderer, house.0 - 10.0, house.1 + 20.0, "life_fire_line", &args.out);
            seen[0] = true;
        }
        if !seen[1] && fire.wildfires.iter().any(|f| f.out == 0 && f.radius > 12.0) {
            close(&fire, renderer, 390.0, 130.0, "life_wildfire", &args.out);
            seen[1] = true;
        }
    }
    close(&fire, renderer, house.0, house.1, "life_fire_after", &args.out);
    close(&fire, renderer, 390.0, 130.0, "life_wildfire_after", &args.out);
    println!("fire scene: house {}, forest fire reach {:?}", if fire.buildings.get(houses[1] as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.burning == 0) { "saved" } else { "lost" }, fire.wildfires.iter().map(|f| f.reach as i32).collect::<Vec<_>>());

    // The fire brigade: no well near, its crew run to it, the fire wagon
    // driven out with its horse, drawn up and pumping, the crew round it.
    let mut brigade = Game::with_world(World::blank(512), args.seed);
    brigade.autonomy = false;
    brigade.clock.tick = (SEASON_DAYS as u64 + 3) * DAY_TICKS as u64 + DAY_TICKS as u64 * 3 / 10;
    brigade.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 200.5, y: 300.5, dx: 0.0, dy: 1.0 }).ok();
    let burnt = brigade.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 200.5, y: 370.5, dx: 0.0, dy: -1.0 }).unwrap_or(NONE);
    if let Ok(b) = brigade.place_built(Pose { mirror: false, span: 0, kind: Kind::FireBrigade, x: 130.5, y: 372.5, dx: 0.0, dy: -1.0 }) {
        brigade.buildings[b as usize].as_mut().map(|b| b.horses = 1);
    }
    brigade.npcs.clear();
    brigade.add_settlers(20);
    brigade.set_stock(Cargo::Food, 1_000);
    brigade.set_stock(Cargo::Hay, 100);
    for _ in 0..300 {
        brigade.tick();
    }
    close(&brigade, renderer, 140.0, 365.0, "life_fire_brigade", &args.out);
    brigade.strike_at(200.5, 370.5);
    let mut seen = [false; 2];
    for _ in 0..DAY_TICKS / 20 {
        for _ in 0..20 {
            brigade.tick();
        }
        if !seen[0] && brigade.npcs.iter().any(|n| n.cart > 0 && brigade.with_water_cart(n)) {
            for _ in 0..60 {
                brigade.tick();
            }
            close(&brigade, renderer, 165.0, 365.0, "life_fire_cart_out", &args.out);
            seen[0] = true;
        }
        if !seen[1] && brigade.water_cart_at(burnt) == Some(true) {
            for _ in 0..100 {
                brigade.tick();
            }
            close(&brigade, renderer, 185.0, 365.0, "life_fire_cart", &args.out);
            seen[1] = true;
        }
    }
    println!("fire brigade scene: house {}, cart {}", if brigade.buildings.get(burnt as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.burning == 0) { "saved" } else { "lost" }, if brigade.npcs.iter().any(|n| n.cart > 0) { "still out" } else { "home" });

    // Open land, with forest to the south-east for the woodcutter.
    let mut world = World::blank(1024);
    for y in (690..1020).step_by(5) {
        for x in (690..1020).step_by(5) {
            world.plant(x as f32, y as f32, 4.0);
        }
    }
    let mut game = Game::with_world(world, args.seed);
    let game = &mut game;
    let c = 512.0;
    build_village(game, c, c);
    // A woodcutter out on the diagonal with a yard beside it, and a
    // logistics center by the hall: its carts bring the wood in.
    let mut ticks = 0;
    while game.hall.and_then(|h| game.buildings[h as usize].as_ref()).is_none_or(|b| !b.built) && ticks < 4 * DAY_TICKS {
        game.tick();
        ticks += 1;
    }
    // The dead come in autumn: there will be graves, bones and ashes.
    game.raids = true;
    let mut put_up = |kind: Kind, x: f32, y: f32, dx: f32, dy: f32| {
        game.place_built(Pose { mirror: false, span: 0, kind, x: c + x, y: c + y, dx, dy }).unwrap_or_else(|e| {
            println!("  could not put up {}: {e}", kind.name());
            NONE
        })
    };
    let center = put_up(Kind::Logistics, 150.5, 10.5, 0.0, -1.0);
    let yard = put_up(Kind::StorageYard, 330.5, 240.5, -1.0, 0.0);
    put_up(Kind::Woodcutter, 370.5, 272.5, -1.0, 0.0);
    // A paving yard, for the stone roads (since 2026-11-27 none are paved
    // without one): the first spot of these it fits.
    let paving = [(-150.5, 10.5), (10.5, 150.5), (-10.5, -150.5), (150.5, -150.5), (-150.5, 150.5)].iter().find_map(|&(x, y)| {
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::PavingYard, x: c + x, y: c + y, dx: 0.0, dy: 1.0 }).ok()
    });
    println!("paving yard: {}", if paving.is_some() { "put up" } else { "no room" });
    game.put(center, Cargo::HorseCarts, 2);
    game.put(center, Cargo::Carts, 2);
    game.put(game.hall.unwrap_or(NONE), Cargo::Carts, 2);
    game.put(game.hall.unwrap_or(NONE), Cargo::Hay, 60);
    if let Some(b) = game.buildings.get_mut(center as usize).and_then(|b| b.as_mut()) {
        b.horses = 4;
    }
    let until = |game: &mut Game, day: u32, frac: f32| {
        let target = day as u64 * DAY_TICKS as u64 + (frac * DAY_TICKS as f32) as u64;
        while game.clock.tick < target {
            if game.clock.tick % 400 == 0 {
                let left = game.buildings.get(yard as usize).and_then(|b| b.as_ref()).map_or(0, |b| b.goods[Cargo::Wood as usize]);
                if left < 60 {
                    game.put(yard, Cargo::Wood, 100);
                }
            }
            game.tick();
        }
    };
    until(game, 3, 0.4);
    // More children, for more to play with.
    let houses: Vec<u16> = (0..game.buildings.len() as u16).filter(|&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind() == Kind::House)).collect();
    for h in houses {
        for _ in 0..2 {
            game.add_child(h);
        }
    }
    until(game, 3, 0.45);
    shot(game, renderer, c, c, 1, "life_village", &args.out);
    if let Some(paving) = paving {
        let _ = game.apply(crate::sim::Command::Roads(paving, ROAD_BUDGET_MAX));
    }
    game.set_stock(Cargo::Stone, 300);
    // Carts on the way, wherever they are.
    let mut k = 0;
    for _ in 0..40 {
        until(game, game.clock.day(), game.clock.day_frac() + 0.004);
        if let Some(n) = game.npcs.iter().filter(|n| n.cart > 0 && !n.path.is_empty() && n.next < n.path.len()).nth(k % 3) {
            close(game, renderer, n.x, n.y, &format!("life_cart_{k}"), &args.out);
            k += 1;
            if k == 6 {
                break;
            }
        }
    }
    // A few days on, the ruts the carts have worn on the way to the yard.
    until(game, 7, 0.5);
    for (k, f) in [0.25, 0.5, 0.75].iter().enumerate() {
        close(game, renderer, c + 150.0 + 180.0 * f, c + 10.0 + 230.0 * f, &format!("life_ruts_{k}"), &args.out);
    }
    // The stone roads paved by then (at the most road stone a day since the
    // village shot), close up where the most lie.
    let paved: Vec<usize> = (0..game.world.ground.len()).filter(|&i| game.world.ground[i] == crate::world::G_PAVED).collect();
    println!("paved: {} px, stone {}", paved.len(), game.stone);
    if let Some(&i) = paved.get(paved.len() / 2) {
        let size = game.world.size;
        close(game, renderer, (i % size) as f32, (i / size) as f32, "life_paved", &args.out);
    }
    let deepest = (0..game.world.ruts.len()).filter_map(|i| game.world.ruts[i].as_ref().map(|r| *r.iter().max().unwrap_or(&0))).max();
    println!("ruts: {} chunks, deepest {deepest:?}", game.world.ruts.iter().flatten().count());
    // Children at their games, each caught once in the spell
    // of days given.
    let catch = |game: &mut Game, renderer: &mut Renderer, plays: &[crate::sim::npc::Play], days: u32| {
        let mut left: Vec<crate::sim::npc::Play> = plays.to_vec();
        let end = game.clock.tick + days as u64 * DAY_TICKS as u64;
        while !left.is_empty() && game.clock.tick < end {
            for _ in 0..30 {
                game.tick();
            }
            if !(0.3..0.65).contains(&game.clock.day_frac()) {
                continue;
            }
            // The gang with most children at it, close up.
            let mut gangs: std::collections::HashMap<(u32, crate::sim::npc::Play), Vec<(f32, f32)>> = std::collections::HashMap::new();
            for n in &game.npcs {
                // (Of a kite gang, only those holding a kite: half of it.)
                let flying = |p: &(crate::sim::npc::Play, u32, u32)| p.0 != crate::sim::npc::Play::Kites || p.2 % 2 == 0;
                if let Some((play, gang, _)) = game.playing(n).filter(|p| left.contains(&p.0) && flying(p)) {
                    gangs.entry((gang, play)).or_default().push((n.x, n.y));
                }
            }
            // (Kites are few: one up is enough. A snowball fight needs two
            // sides - in winter, with the raids, few children are out.)
            let need = |p: crate::sim::npc::Play| match p {
                crate::sim::npc::Play::Kites => 1,
                crate::sim::npc::Play::Snowballs => 2,
                _ => 3,
            };
            if let Some(((_, play), kids)) = gangs.into_iter().filter(|(k, v)| v.len() >= need(k.1)).max_by_key(|(k, v)| (v.len(), k.0)) {
                let (x, y) = (kids.iter().map(|k| k.0).sum::<f32>() / kids.len() as f32, kids.iter().map(|k| k.1).sum::<f32>() / kids.len() as f32);
                let mut frame = Frame::new(100, 56);
                let cam = Camera { x, y, zoom: 1 };
                renderer.warm_up(game, &cam, &frame);
                renderer.render(game, &cam, &mut frame, 1.0 / 30.0);
                save_png(&frame, &Path::new(&args.out).join(format!("life_play_{}.png", format!("{play:?}").to_lowercase())), 8);
                left.retain(|&p| p != play);
            }
        }
        if !left.is_empty() {
            println!("  not seen: {left:?}");
        }
    };
    {
        use crate::sim::npc::Play::*;
        catch(game, renderer, &[Ring, Tag, Leader, Ball], 4);
    }
    // The weather: the first moment ahead when the test holds.
    let seek = |game: &Game, test: &dyn Fn(&Clock) -> bool| -> Option<(u32, f32)> {
        (game.clock.tick..game.clock.tick + 30 * DAY_TICKS as u64).step_by(2).map(|tick| Clock { tick }).find(|c| test(c)).map(|c| (c.day(), c.day_frac()))
    };
    let daytime = |c: &Clock| (0.35..0.65).contains(&c.day_frac());
    for (name, test) in [
        ("life_clouds", &(|c: &Clock| daytime(c) && c.weather().cloud > 0.6 && c.weather().rain == 0.0) as &dyn Fn(&Clock) -> bool),
        ("life_rain", &|c: &Clock| daytime(c) && c.weather().rain > 0.9),
        ("life_puddles", &|c: &Clock| daytime(c) && c.weather().rain == 0.0 && c.weather().wet > 0.7),
        ("life_lightning", &|c: &Clock| c.flash().0 >= 0.8 && !daytime(c)),
    ] {
        let Some((day, frac)) = seek(game, test) else {
            println!("  no {name} in the next 30 days");
            continue;
        };
        until(game, day, frac);
        shot(game, renderer, c, c, 1, name, &args.out);
        close(game, renderer, c + 150.0 + 90.0, c + 10.0 + 115.0, &format!("{name}_close"), &args.out);
        if name == "life_rain" {
            // The rain's heavy bands blowing over: the same view half a
            // second apart (`render::rain_gust`).
            // (With a pond dug for the while to the right of the view, so
            // open water shows it as well as the puddles.)
            let mut frame = Frame::new(480, 270);
            let cam = Camera { x: c, y: c, zoom: 1 };
            let size = game.world.size;
            let pond: Vec<usize> = (0..size * size).filter(|&i| ((i % size) as f32 - c - 170.0).powi(2) / 4900.0 + ((i / size) as f32 - c).powi(2) / 10000.0 < 1.0).collect();
            let was: Vec<u8> = pond.iter().map(|&i| game.world.ground[i]).collect();
            for &i in &pond {
                game.world.ground[i] = crate::world::G_WATER;
            }
            for k in 0..4 {
                renderer.render(game, &cam, &mut frame, if k == 0 { 1.0 / 30.0 } else { 0.5 });
                save_png(&frame, &Path::new(&args.out).join(format!("life_rain_gust_{k}.png")), 2);
            }
            // Zoomed out to one screen pixel a frame pixel on a 1080p
            // screen: rain and splashes over the whole frame, as heavy.
            let mut big = Frame::new(1920, 1080);
            renderer.fine = 4;
            renderer.render(game, &cam, &mut big, 1.0 / 30.0);
            renderer.fine = 1;
            save_png(&big, &Path::new(&args.out).join("life_rain_fine.png"), 1);
            for (&i, &g) in pond.iter().zip(&was) {
                game.world.ground[i] = g;
            }
        }
        println!("  {name}: day {day} at {frac:.2}");
    }
    {
        use crate::sim::npc::Play::*;
        // Autumn's games, watched for together until winter
        // comes - no longer, or the snow is gone before the snowballs are
        // looked for.
        until(game, 17, 0.3);
        let to_winter = (3 * SEASON_DAYS).saturating_sub(game.clock.day()).max(1);
        catch(game, renderer, &[Puddles, Kites], to_winter);
    }
    // Autumn noon: the clutter about the buildings, hens and dogs, crows on
    // the stubble.
    until(game, game.clock.day() + 1, 0.5);
    shot(game, renderer, c, c, 1, "life_autumn", &args.out);
    let pick = |game: &Game, test: &dyn Fn(usize, &crate::sim::building::Building) -> bool| game.buildings.iter().enumerate().find_map(|(i, b)| b.as_ref().filter(|b| b.built && test(i, b)).map(|b| (b.pose.x, b.pose.y)));
    use crate::rng::hash2;
    for (name, test) in [
        ("life_hens", &(|i: usize, b: &crate::sim::building::Building| b.kind() == Kind::House && b.residents > 0 && hash2(i as u32, 0, 0x60) % 3 == 0) as &dyn Fn(usize, &crate::sim::building::Building) -> bool),
        ("life_dog", &|i: usize, b: &crate::sim::building::Building| b.kind() == Kind::House && b.residents > 0 && hash2(i as u32, 0, 0x60) % 5 == 1),
        ("life_crows", &|_, b: &crate::sim::building::Building| b.kind() == Kind::Farm),
        ("life_stocks", &|_, b: &crate::sim::building::Building| b.kind() == Kind::TownHall),
    ] {
        if let Some((x, y)) = pick(game, test) {
            close(game, renderer, x, y, name, &args.out);
        }
    }
    {
        use crate::sim::npc::Play::*;
        // As soon as the snow lies deep enough - before the winter's dead
        // keep the children in hiding.
        until(game, 3 * SEASON_DAYS + 1, 0.5);
        catch(game, renderer, &[Snowballs], 4);
    }
    // One of the dead after a raid, lying out by day, a day and gone.
    let end = game.clock.tick + 6 * DAY_TICKS as u64;
    while game.clock.tick < end {
        for _ in 0..20 {
            game.tick();
        }
        if let Some(d) = game.bodies.first().filter(|_| (0.3..0.65).contains(&game.clock.day_frac())) {
            close(game, renderer, d.x, d.y, "life_dead", &args.out);
            break;
        }
    }
    shot(game, renderer, c, c, 1, "life_winter", &args.out);
    println!("  snowmen: {}", game.snowmen.len());
    println!("  day {}: {} villagers ({} grown), {} homeless, food {}; died: old {} cold {} hunger {} killed {} fallen {}", game.clock.day(), game.npcs.len(), game.npcs.iter().filter(|n| n.adult(game.clock.day())).count(), game.npcs.iter().filter(|n| n.home == NONE && !n.guest).count(), game.edible(), game.died_old, game.frozen, game.starved, game.killed, game.fallen);
    println!("  deaths {} (killed {}) lying {} remains {} (bones {}) ruins {} slain {}", game.deaths(), game.killed, game.bodies.len(), game.remains.len(), game.remains.iter().filter(|r| r.bones).count(), game.ruins.len(), game.slain);
    // The freshest bones and blood.
    for (bones, name) in [(true, "life_bones"), (false, "life_blood")] {
        if let Some(r) = game.remains.iter().rev().find(|r| r.bones == bones) {
            close(game, renderer, r.x, r.y, name, &args.out);
        }
    }
    if let Some((p, _)) = game.ruins.first() {
        close(game, renderer, p.x, p.y, "life_ruin", &args.out);
    }
}

/// A ready-made town round a town hall on the nearest ground to the map's
/// middle where it can stand: rings of `houses` houses, a fire pit every so
/// often, farms beyond, every bed filled. With `work`, stores and workplaces
/// stand among the houses and the stores hold what they work on, so most
/// grown-ups have work (without: farms only, nearly everyone idle - the
/// first bench's town). Where the hall stands and how far out the houses
/// reach; None if the hall has nowhere to stand.
pub fn ready_town(game: &mut Game, houses: u32, work: bool) -> Option<((f32, f32), f32)> {
    let mid = game.world.size as f32 / 2.0;
    let hall_at = |game: &mut Game, (x, y): (f32, f32)| game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x, y, dx: 1.0, dy: 0.0 }).is_ok();
    let mut rings = (0..80).flat_map(|ring| {
        let (r, n) = (ring as f32 * 24.0, (ring * 6).max(1));
        (0..n).map(move |k| {
            let (s, co) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            ((mid + co * r).floor() + 0.5, (mid + s * r).floor() + 0.5)
        })
    });
    let (cx, cy) = rings.find(|&at| hall_at(game, at))?;
    let place = |game: &mut Game, kind: Kind, angle: f32, radius: f32| {
        let (s, co) = angle.sin_cos();
        game.place_built(Pose { mirror: false, span: 0, kind, x: cx + co * radius, y: cy + s * radius, dx: -co, dy: -s }).is_ok()
    };
    // With work: every WORK_EVERY rings one of stores and workplaces, in turn.
    const WORK_EVERY: u32 = 2;
    const WORKPLACES: [Kind; 20] = [
        Kind::Warehouse, Kind::StorageYard, Kind::Logistics, Kind::Market, Kind::Bakery, Kind::Mill, Kind::Smithy, Kind::Carpenter, Kind::Brewery, Kind::Alehouse,
        Kind::Weaver, Kind::Tannery, Kind::Warehouse, Kind::StorageYard, Kind::Leatherworker, Kind::Weaponsmith, Kind::Arrowsmith, Kind::Woodcutter, Kind::Forager, Kind::Hunter,
    ];
    let (mut count, mut farms, mut pits, mut works, mut ring, mut tried) = (0, 0, 0, 0usize, 0u32, 0u32);
    let mut radius = 50.0;
    while count < houses && radius < 4000.0 {
        if work && ring % WORK_EVERY == WORK_EVERY - 1 {
            // (Further apart: a workplace is larger than a house.)
            let n = (std::f32::consts::TAU * (radius + 30.0) / 85.0) as u32;
            for k in 0..n {
                let angle = k as f32 / n as f32 * std::f32::consts::TAU + radius * 0.37;
                // (The next kind only once this one stands.)
                tried += 1;
                works += place(game, WORKPLACES[works % WORKPLACES.len()], angle, radius + 30.0) as usize;
            }
            radius += 75.0;
        } else {
            let n = (std::f32::consts::TAU * radius / 22.0) as u32;
            for k in 0..n {
                let angle = k as f32 / n as f32 * std::f32::consts::TAU + radius * 0.37;
                if k % 24 == 11 {
                    pits += place(game, Kind::FirePit, angle, radius) as u32;
                } else {
                    count += place(game, Kind::House, angle, radius) as u32;
                }
            }
            radius += 21.0;
        }
        ring += 1;
    }
    let mut farm_radius = radius + 90.0;
    while farms < 250.min(houses / 8) && farm_radius < mid - 100.0 {
        let n = (std::f32::consts::TAU * farm_radius / 150.0) as u32;
        for k in 0..n {
            farms += place(game, Kind::Farm, k as f32 / n as f32 * std::f32::consts::TAU, farm_radius) as u32;
        }
        farm_radius += 150.0;
    }
    // A ready-made town: nothing left for the villagers to found themselves.
    game.autonomy = false;
    game.npcs.clear();
    game.add_settlers(count * HOUSE_ADULTS as u32);
    for i in 0..game.buildings.len() {
        if game.buildings[i].as_ref().is_some_and(|b| b.kind() == Kind::House) {
            for _ in HOUSE_ADULTS..HOUSE_CAPACITY {
                game.add_child(i as u16);
            }
        }
    }
    game.set_stock(Cargo::Food, 1_000_000);
    if work {
        // What the workshops work on, in the barns and yards as far as they have room.
        if let Some(hall) = game.hall {
            let people = game.npcs.len() as u32;
            for (cargo, share) in [(Cargo::Wood, 24), (Cargo::Stone, 4), (Cargo::Grain, 2), (Cargo::Flour, 1), (Cargo::Honey, 1), (Cargo::Iron, 1), (Cargo::Coal, 1), (Cargo::Hides, 1), (Cargo::Hemp, 1), (Cargo::Barrels, 1), (Cargo::Leather, 1), (Cargo::Carts, 1)] {
                game.put_near(hall, cargo, people * share / 4);
            }
        }
    } else {
        game.set_stock(Cargo::Wood, 1_000_000);
    }
    println!("town at {cx:.0},{cy:.0}: {count} houses, {pits} fire pits, {farms} farms, {works} stores and workplaces (of {tried} tried), {} villagers, radius {radius:.0} px", game.npcs.len());
    Some(((cx, cy), radius))
}

/// A town of about ten thousand: measures how long ticks and frames take.
/// (AF_HOUSES sets the town's size: 2,000 houses, about 10,000 people, by
/// default; AF_WORK=1 gives its people work, `ready_town`.)
fn bench(game: &mut Game, renderer: &mut Renderer, args: &Args) {
    let want: u32 = std::env::var("AF_HOUSES").ok().and_then(|v| v.parse().ok()).unwrap_or(2000);
    let work = std::env::var("AF_WORK").is_ok_and(|v| v != "0");
    let Some(((cx, cy), radius)) = ready_town(game, want, work) else {
        println!("no ground for a town hall within 1,900 px of the map's middle");
        return;
    };
    let _ = radius;

    // Paced like real play at the top speed, so background work has the same
    // time to finish as it would in the game.
    // (And, as in the window, a tick never waits for the background fields;
    // and with the screen on the town's middle at 1:1, those off it are
    // stepped as the window steps them.)
    game.never_wait = true;
    game.lod = std::env::var("AF_LOD").map_or(true, |v| v != "0");
    game.view = Some(crate::sim::View::of(cx, cy, 480.0, 270.0, 1));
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
    // (The stutters: ticks longer than a 60 fps frame.)
    println!("ticks over 16.6 ms: {} of {}, over 33 ms: {}", times.iter().filter(|&&t| t > 16.6).count(), times.len(), times.iter().filter(|&&t| t > 33.0).count());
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
    // (From the hall's door, which is open ground.)
    let door = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map_or((cx, cy), |b| b.door_px());
    let field = crate::sim::nav::build_field(&game.nav.cost, game.nav.n, (door.0 as usize / CELL, door.1 as usize / CELL), None);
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

    // Each step of the wheel on a 1920 x 1080 screen at pixel size 4: the
    // frame finer as it zooms out (`view_ladder`).
    for (scale, zoom) in crate::render::view_ladder(4, 1) {
        let (w, h) = (1920 / scale as usize, 1080 / scale as usize);
        let mut frame = Frame::new(w, h);
        let cam = Camera { x: cx, y: cy, zoom };
        renderer.warm_up(game, &cam, &frame);
        let t = Instant::now();
        for _ in 0..30 {
            renderer.render(game, &cam, &mut frame, 1.0 / 60.0);
        }
        println!("render ms at {w}x{h}, 1:{zoom}: {:.2}", t.elapsed().as_secs_f64() * 1000.0 / 30.0);
        save_png(&frame, &Path::new(&args.out).join(format!("bench_{w}_z{zoom}.png")), 1);
    }
}

/// The world with the UI's layer over it, at the layer's finer pixels.
/// The interface's pieces side by side, as the owner's component library
/// lays them out (`dokumentation/ui-art/`): a panel and a note, buttons as
/// they stand, lit, pressed, chosen and disabled, and the recess plain, lit
/// and disabled - to look at them all at once.
fn style_sheet(args: &Args) {
    use crate::render::art::{self, Tone};
    use crate::render::font::{text, CHAR_H, LINE};
    let (mut frame, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    crate::ui::menu::draw_backdrop(&mut frame);
    ui.clear();
    art::panel_box(&mut ui, 8, 8, 220, 120);
    text(&mut ui, 24, 22, "PANEL", art::pal::ACCENT);
    text(&mut ui, 24, 34, "WRITING ON THE WOOD", art::pal::TEXT);
    text(&mut ui, 24, 44, "A DIMMER LINE", art::pal::TEXT_DIM);
    art::note_box(&mut ui, 24, 60, 120, 50);
    text(&mut ui, 34, 70, "A NOTE", art::pal::TEXT);
    let states = [("DEFAULT", Tone::Plain), ("HOVER", Tone::Lit), ("PRESSED", Tone::Pressed), ("DISABLED", Tone::Disabled)];
    for (k, (name, tone)) in states.iter().enumerate() {
        let y = 10 + k as i32 * 22;
        art::button_box(&mut ui, 240, y, 80, 17, *tone);
        let ink = if *tone == Tone::Disabled { [0xA8, 0xA4, 0x9C] } else { art::pal::TEXT };
        text(&mut ui, 250, y + (17 - CHAR_H) / 2, name, ink);
        art::slot_box(&mut ui, 330, y, 80, 17, if *tone == Tone::Pressed { Tone::Plain } else { *tone });
    }
    art::chosen_box(&mut ui, 240, 98, 80, 17);
    text(&mut ui, 250, 98 + (17 - CHAR_H) / 2, "CHOSEN", art::pal::TRIM_LIGHT);
    for (k, c) in [art::pal::SUCCESS, art::pal::WARNING, art::pal::DANGER, art::pal::INFO, art::pal::ACCENT].iter().enumerate() {
        ui.rect(330 + k as i32 * 16, 100, 12, 12, *c);
    }
    // The widgets: sliders, toggles, checkboxes, a dropdown, a stepper, the signs.
    art::panel_box(&mut ui, 8, 136, 220, 120);
    text(&mut ui, 24, 150, "WIDGETS", art::pal::ACCENT);
    art::slider(&mut ui, 24, 164, 90, 0.7, false);
    art::slider(&mut ui, 24, 180, 90, 0.3, true);
    art::toggle(&mut ui, 130, 165, true, false);
    art::toggle(&mut ui, 130, 181, false, false);
    art::checkbox(&mut ui, 160, 165, true, false);
    art::checkbox(&mut ui, 160, 181, false, true);
    art::dropdown(&mut ui, 24, 198, 60, 13, false);
    text(&mut ui, 28, 198 + (13 - CHAR_H) / 2, "SELECT", art::pal::TEXT);
    art::button_box(&mut ui, 100, 198, 15, 13, Tone::Plain);
    art::glyph(&mut ui, &art::MINUS, 105, 204, art::pal::TRIM);
    art::slot_box(&mut ui, 117, 198, 26, 13, Tone::Plain);
    text(&mut ui, 125, 198 + (13 - CHAR_H) / 2, "10", art::pal::TEXT);
    art::button_box(&mut ui, 145, 198, 15, 13, Tone::Lit);
    art::glyph(&mut ui, &art::PLUS, 150, 202, art::pal::TRIM_LIGHT);
    art::ok_sign(&mut ui, 24, 222);
    art::warning(&mut ui, 40, 223);
    art::danger_sign(&mut ui, 54, 222);
    art::info_sign(&mut ui, 68, 222);
    art::count_badge(&mut ui, 84, 221, 12);
    art::sign_plate(&mut ui, 112, 220, 16, art::pal::DANGER);
    art::sign(&mut ui, art::Sign::Fire, 114, 222);
    // A toast.
    art::note_box(&mut ui, 240, 136, 170, 34);
    art::warning(&mut ui, 248, 149);
    text(&mut ui, 262, 145, "NOT ENOUGH RESOURCES", art::pal::WARNING);
    text(&mut ui, 262, 145 + LINE, "A LINE MORE", art::pal::TEXT_DIM);
    save_png(&under(&frame, &ui), &Path::new(&args.out).join("style.png"), 1);
}

pub(crate) fn under(world: &Frame, ui: &Frame) -> Frame {
    let mut out = Frame::new(ui.pw(), ui.ph());
    for y in 0..out.h {
        for x in 0..out.w {
            out.px[y * out.w + x] = world.px[(y * world.h / out.h) * world.w + x * world.w / out.w];
            out.paint(x as i32, y as i32, ui.px[y * out.w + x]);
        }
    }
    out
}

/// The mouse on (x, y) in the `ui` shots' 480 x 270 frame - the view moved
/// onto it first if it lies off the frame (a mouse clamped to the edge would
/// point at nothing, and the shot show nothing); and where the view was.
fn aim(session: &mut Session, x: f32, y: f32) -> (Input, (f32, f32)) {
    let was = (session.cam.x, session.cam.y);
    let inside = |(fx, fy): (i32, i32)| (8..472).contains(&fx) && (24..250).contains(&fy);
    if !inside(session.cam.to_frame(480, 270, x, y)) {
        (session.cam.x, session.cam.y) = (x, y);
    }
    let (mx, my) = session.cam.to_frame(480, 270, x, y);
    (Input { mx, my, ..Default::default() }, was)
}

/// What the player sees: the HUD, a farm's aura, a note on a house. Drives the
/// same `Session` the window does, with a made-up mouse.
/// The title screen's scene (`scene::Scene`, 2026-11-24): dry and rainy,
/// in the window's frame at 3840 x 2160 (since 2026-11-27), 1920 x 1080 and
/// 1280 x 720, a few seconds in and a minute in, the title menu over it.
fn title_scene(args: &Args) {
    use crate::ui::menu::{title_menu, CONTINUE};
    for rain in [false, true] {
        let mut scene = crate::scene::Scene::new(rain);
        let mut shown = 0.0;
        for (secs, name) in [(5.0, "start"), (60.0, "minute")] {
            while shown < secs {
                scene.step(1.0 / 30.0);
                shown += 1.0 / 30.0;
            }
            for (w, h) in [(960, 540), (480, 270), (320, 180)] {
                let (mut frame, mut ui) = (Frame::new(w, h), Frame::layer(w, h, UI_DETAIL));
                scene.draw(&mut frame, 1.0 / 30.0);
                ui.clear();
                title_menu(&[None, None, None], "", None).draw(&mut ui, Some(CONTINUE));
                let file = format!("title_{}_{name}_{w}.png", if rain { "rain" } else { "dry" });
                save_png(&under(&frame, &ui), &Path::new(&args.out).join(file), 1);
            }
            // (And the town by itself, wider than any window shows it: to
            // look the layout over.)
            if name == "minute" {
                let mut frame = Frame::new(1200, 700);
                scene.draw(&mut frame, 1.0 / 30.0);
                save_png(&frame, &Path::new(&args.out).join(format!("title_{}_town.png", if rain { "rain" } else { "dry" })), 1);
                let mut kinds: std::collections::BTreeMap<String, u32> = Default::default();
                for b in scene.game.buildings.iter().flatten() {
                    *kinds.entry(format!("{:?}", b.kind())).or_default() += 1;
                }
                println!("buildings: {kinds:?}");
            }
            let g = &scene.game;
            let inn = g.buildings.iter().flatten().find(|b| b.kind() == Kind::Alehouse).map_or((0.0, 0.0), |b| (b.pose.x, b.pose.y));
            let near = g.npcs.iter().filter(|n| n.visible() && (n.x - inn.0).hypot(n.y - inn.1) < 60.0).count();
            println!("{} {name}: day {} {:.3}, rain {:.2} storm {}, villagers {}, by the alehouse {near}", if rain { "rain" } else { "dry" }, g.clock.day(), g.clock.day_frac(), g.clock.weather().rain, g.clock.weather().storm, g.villagers());
        }
    }
}

/// Every kind with places to work at (`Kind::jobs`).
const WORKPLACES: [Kind; 32] = [
    Kind::Farm, Kind::Logistics, Kind::Woodcutter, Kind::Mine, Kind::CoalMine, Kind::IronMine, Kind::Forager, Kind::Hunter,
    Kind::HayCutter, Kind::Mill, Kind::Bakery, Kind::Dock, Kind::Smithy, Kind::Smelter, Kind::Brewery, Kind::Stable,
    Kind::Carpenter, Kind::Weaponsmith, Kind::Arrowsmith, Kind::Leatherworker, Kind::Tannery, Kind::Spinner, Kind::Weaver, Kind::SheepFarm, Kind::PigFarm,
    Kind::ClayPit, Kind::TileKiln, Kind::CharcoalBurner, Kind::Market, Kind::TownPlanner,
    Kind::MushroomFarm, Kind::Mason,
];

/// The workplaces audited (the owner, 2026-11-24: "test each building"):
/// a town of the villagers' own, from the town hall alone, run `--ticks`
/// (a year by default) with no raids. Each working hour every built workplace is asked
/// why it is not working (`sim::why`); per kind, the share of the looks in
/// each answer, how full its places were while at work, and what it made
/// against what its card says it makes a year, scaled to the hours it was
/// at work and the hands it had.
fn audit(game: &mut Game, args: &Args) {
    use crate::sim::why::Why;
    use std::collections::BTreeMap;
    game.stand_in = true;
    // (The buildings, not the war: no raid burns the town down.)
    game.raids = false;
    let (sx, sy) = game.world.start();
    if game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: sx, y: sy, dx: 0.0, dy: 1.0 }).is_err() {
        println!("no room for the town hall at the start");
        return;
    }
    game.plan_by_hall();
    // The seams within reach of the hall: the nearest node of each ore.
    for (name, ore) in [("stone", crate::world::G_ROCK), ("coal", crate::world::G_COAL), ("iron", crate::world::G_IRON)] {
        let near = game.world.nodes.iter().filter(|n| n.2 == ore).map(|n| (n.0 - sx).hypot(n.1 - sy)).fold(f32::MAX, f32::min);
        let n = game.world.nodes.iter().filter(|n| n.2 == ore).count();
        println!("{name} nodes: {n}, the nearest {near:.0} px from the hall (reach {:.0})", if ore == crate::world::G_IRON { IRON_SEARCH } else { MINE_SEARCH });
    }
    // Water near the hall, for a clay pit (`found_clay_pit`: a shore in a planner's build area).
    {
        let w = &game.world;
        let wet = |x: i32, y: i32| w.inside(x, y) && crate::world::is_water(w.ground[w.idx(x as usize, y as usize)]);
        let mut near = f32::MAX;
        for y in (sy as i32 - 1000..sy as i32 + 1000).step_by(4) {
            for x in (sx as i32 - 1000..sx as i32 + 1000).step_by(4) {
                if wet(x, y) {
                    near = near.min((x as f32 - sx).hypot(y as f32 - sy));
                }
            }
        }
        println!("water: the nearest {near:.0} px from the hall (a clay pit looks inside the build areas)");
    }
    const ANSWERS: [&str; 9] = ["work", "noworkers", "idle", "short", "full", "notwanted", "winter", "growing", "other"];
    let answer = |w: Why| match w {
        Why::Working => 0,
        Why::NoWorkers => 1,
        Why::Idle => 2,
        Why::Short(_) => 3,
        Why::Full => 4,
        Why::NotWanted => 5,
        Why::Winter => 6,
        Why::Growing => 7,
        _ => 8,
    };
    #[derive(Default)]
    struct Tally {
        looks: [u32; 9],
        short: BTreeMap<String, u32>,
        hands: f64,
        places: f64,
        expected: f64,
    }
    let mut tally: BTreeMap<String, Tally> = BTreeMap::new();
    let hour = (DAY_TICKS / 24) as u64;
    let total = if args.ticks == 0 { YEAR_TICKS as u64 - DAY_TICKS as u64 } else { args.ticks };
    let start = game.clock.tick;
    let mut work_hours = 0u64;
    let mut season_shown = u32::MAX;
    while game.clock.tick - start < total {
        game.tick();
        if game.clock.tick % hour != 0 || game.at_rest() {
            continue;
        }
        work_hours += 1;
        // Each season's first working hour: how the town stands.
        if game.clock.day() % SEASON_DAYS == 0 && game.clock.day() != season_shown {
            season_shown = game.clock.day();
            println!(
                "day {:>3}: villagers {} homeless {} edible {} | arrived {} born {} starved {} frozen {} old {} moved away {}",
                game.clock.day(), game.villagers(), game.homeless(), game.edible(), game.arrived, game.born, game.starved, game.frozen, game.died_old, game.moved_away
            );
        }
        for i in 0..game.buildings.len() as u16 {
            let Some(b) = game.buildings[i as usize].as_ref().filter(|b| b.built && b.kind().jobs() > 0) else { continue };
            let Some(why) = game.why(i) else { continue };
            let t = tally.entry(b.kind().name().to_string()).or_default();
            t.looks[answer(why)] += 1;
            if let Why::Short(c) = why {
                *t.short.entry(c.name().to_string()).or_default() += 1;
            }
            // Full: with the stores full of it too, or with a load the
            // carriers may fetch (one the stores have room for, `Game::waiting`).
            if why == Why::Full {
                let line = if game.waiting(b).is_some() { "FULL, A LOAD TO FETCH" } else { "FULL, STORES FULL" };
                *t.short.entry(line.to_string()).or_default() += 1;
            }
            if why == Why::Working {
                t.hands += b.workers as f64;
                t.places += b.jobs() as f64;
                // (Its card's year, for the hands it has.)
                let year = game.expected_year(b, i).unwrap_or(0) as f64;
                t.expected += year * b.workers as f64 / b.kind().jobs().max(1) as f64;
            }
        }
    }
    let per_day = work_hours as f64 / (total as f64 / DAY_TICKS as f64);
    println!("audit: {} days, {:.1} working hours a day, {} villagers", total / DAY_TICKS as u64, per_day, game.villagers());
    println!("{:<22} {:>5} {:>6} {:>8} {:>8} {:>7} {:>9}  {}", "kind", "built", "sites", "made", "expected", "ratio", "hand-day", "share of working-hour looks (hands/places while at work) [short of / full]");
    for (name, t) in &tally {
        let all: u32 = t.looks.iter().sum();
        let kind_of = |b: &&crate::sim::building::Building| b.kind().name() == name.as_str();
        let built = game.buildings.iter().flatten().filter(kind_of).filter(|b| b.built).count();
        let made: u32 = game.buildings.iter().flatten().filter(kind_of).map(|b| b.made[0] + b.made[1]).sum();
        let expected = t.expected / (YEAR_DAYS as f64 * per_day.max(1.0));
        let ratio = if expected > 0.5 { format!("{:.2}", made as f64 / expected) } else { "-".to_string() };
        // What a hand made in a working day at it (the day's working hours).
        let per_hand = if t.hands > 0.0 { format!("{:.1}", made as f64 / (t.hands / per_day.max(1.0))) } else { "-".to_string() };
        let shares: Vec<String> = ANSWERS.iter().zip(t.looks).filter(|(_, n)| *n > 0).map(|(a, n)| format!("{a} {:.0}%", n as f64 * 100.0 / all.max(1) as f64)).collect();
        let fill = if t.places > 0.0 { format!(" ({:.1}/{:.1})", t.hands / t.looks[0].max(1) as f64, t.places / t.looks[0].max(1) as f64) } else { String::new() };
        let short = if t.short.is_empty() { String::new() } else { format!(" {:?}", t.short) };
        let sites = game.buildings.iter().flatten().filter(kind_of).filter(|b| !b.built).count();
        println!("{:<22} {:>5} {:>6} {:>8} {:>8.0} {:>7} {:>9}  {}{fill}{short}", name, built, sites, made, expected, ratio, per_hand, shares.join(", "));
    }
    // The homes: how many at each tier.
    let mut tiers: BTreeMap<u8, u32> = BTreeMap::new();
    for b in game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home() && b.residents > 0) {
        *tiers.entry(b.tier).or_default() += 1;
    }
    println!("homes by tier {tiers:?}");
    // The workplaces the town never built.
    let never: Vec<&str> = WORKPLACES.iter().filter(|k| !tally.contains_key(k.name())).map(|k| k.name()).collect();
    println!("never built: {never:?}");
}

fn ui_shots(game: Game, args: &Args) {
    let c = game.world.size as f32 / 2.0;
    let mut session = Session::new(64, args.seed);
    session.game = game;
    session.game.debug.no_fog = true;
    session.cam.x = c;
    session.cam.y = c;
    let mut frame = Frame::new(480, 270);
    let mut ui = Frame::layer(480, 270, UI_DETAIL);
    let mut snap = |session: &mut Session, input: Input, name: &str| {
        session.frame(&input, 0.0, &mut frame, &mut ui);
        let mut out = under(&frame, &ui);
        // The clicked-on lines, as the window draws them: one pixel, white.
        let k = out.w as f32 / frame.w as f32;
        for &[x0, y0, x1, y1] in &session.links {
            let [x0, y0, x1, y1] = [x0 * k, y0 * k, x1 * k, y1 * k];
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                out.blend((x0 + (x1 - x0) * t) as i32, (y0 + (y1 - y0) * t) as i32, [255, 255, 255], 255);
            }
        }
        save_png(&out, &Path::new(&args.out).join(format!("ui_{name}.png")), 1);
    };
    snap(&mut session, Input { mx: 160, my: 90, ..Default::default() }, "start");

    build_village(&mut session.game, c, c);
    let ticks = if args.ticks == 0 { 4 * DAY_TICKS as u64 + DAY_TICKS as u64 / 4 } else { args.ticks };
    for _ in 0..ticks {
        session.game.tick();
    }
    snap(&mut session, Input { mx: 160, my: 60, ..Default::default() }, "village");
    // A building knocked to 40%: its damaged sign and bar over it, always
    // (2026-12-16); then whole again for the rest.
    let near = |b: &crate::sim::building::Building| (b.pose.x - c).hypot(b.pose.y - c);
    let hit = session.game.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().filter(|b| b.built && b.kind() != Kind::TownHall && near(b) < 80.0).map(|b| (i as u16, near(b)))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|h| h.0);
    if let Some(h) = hit {
        session.game.batter(h, 0.6);
        snap(&mut session, Input { mx: 160, my: 60, ..Default::default() }, "damaged");
        if let Some(b) = session.game.buildings[h as usize].as_mut() {
            b.progress = b.pose.build_work();
        }
    }
    snap(&mut session, Input { mx: 95, my: 8, ..Default::default() }, "larder");
    // The arms and the other goods: each a group in the top bar, pointed at
    // (found by moving the mouse along the bar).
    let (mut probe, mut probe_ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    let mut groups: Vec<(i32, Vec<Cargo>)> = Vec::new();
    for mx in (100..400).step_by(3) {
        session.frame(&Input { mx, my: 8, ..Default::default() }, 0.0, &mut probe, &mut probe_ui);
        if let Some(goods) = session.top_goods.borrow().clone().filter(|g| g.len() > 1 && g[0] != Cargo::Food)
            && !groups.iter().any(|(_, g)| *g == goods)
        {
            groups.push((mx, goods));
        }
    }
    for (mx, goods) in &groups {
        let name = if goods[0] == crate::ui::TOP_ARMS[0] { "top_arms" } else { "top_goods" };
        snap(&mut session, Input { mx: *mx, my: 8, ..Default::default() }, name);
    }
    // The food, pointed at: what of it there is, and how long it lasts.
    let food = (100..400).step_by(3).find(|&mx| {
        session.frame(&Input { mx, my: 8, ..Default::default() }, 0.0, &mut probe, &mut probe_ui);
        session.top_goods.borrow().as_ref().is_some_and(|g| g.first() == Some(&Cargo::Food))
    });
    if let Some(mx) = food {
        snap(&mut session, Input { mx, my: 8, ..Default::default() }, "top_food");
    }
    // The arrows, at the end of the goods: a bowmen's garrison with bowmen
    // in it, arrows in store and in their quivers, a ballista's bolts.
    {
        let g = &mut session.game;
        // (Wherever there is room for it about the village.)
        let spots = (0..64).map(|k| (c + ((k % 8) as f32 - 3.5) * 60.0 + 0.5, c + ((k / 8) as f32 - 3.5) * 60.0 + 0.5));
        let range = spots.clone().find_map(|(x, y)| g.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x, y, dx: 0.0, dy: -1.0 }).ok());
        let _ = spots.rev().find_map(|(x, y)| g.place_built(Pose { mirror: false, span: 0, kind: Kind::Ballista, x, y, dx: 0.0, dy: 1.0 }).ok());
        if let Some(r) = range {
            g.put(r, Cargo::Arrows, 20);
            g.put(r, Cargo::WoodArrows, 30);
            g.put(r, Cargo::Bows, 12);
            let _ = g.apply(crate::sim::Command::Hire(r, 10, crate::sim::war::Arm::Bow));
        }
        if let Some(b) = g.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Ballista)) {
            g.put(b as u16, Cargo::Bolts, 9);
        }
        for _ in 0..DAY_TICKS {
            session.game.tick();
        }
    }
    session.frame(&Input { mx: 0, my: 100, ..Default::default() }, 0.0, &mut probe, &mut probe_ui);
    if let Some(ax) = session.top_arrows_x.get() {
        snap(&mut session, Input { mx: ax + 4, my: 8, ..Default::default() }, "top_arrows");
    }
    // The wave timer under the clock on the raid's last day (amber, in
    // hours), pointed at: the day and the side it comes from.
    if let Some((raid, _)) = session.game.next_raid() {
        let tick = session.game.clock.tick;
        session.game.clock.tick = (raid as u64 - 1) * crate::config::DAY_TICKS as u64 + crate::config::DAY_TICKS as u64 * 2 / 5;
        snap(&mut session, Input { mx: 480 - 4 - 14 - 20, my: 25, ..Default::default() }, "wave_timer");
        session.game.clock.tick = tick;
    }
    // A ballista's crew panel, its bolts and its reload as a ring, part
    // wound (the owner, 2026-11-30).
    if let Some(b) = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Ballista)) {
        if let Some(bd) = session.game.buildings[b].as_mut() {
            bd.winding = crate::config::BOLT_RELOAD * crate::config::BALLISTA_CREW as u16 * 2 / 5;
        }
        session.pinned = Some(b as u16);
        snap(&mut session, Input { mx: 0, my: 100, ..Default::default() }, "ballista_panel");
        session.pinned = None;
    }
    // The town plan under the hall's pinned card, as a game starts (growth) and at war.
    session.pinned = session.game.hall;
    snap(&mut session, Input { mx: 160, my: 170, ..Default::default() }, "plan");
    let _ = session.game.apply(crate::sim::Command::Plan(crate::sim::plan::PRESETS[2].1));
    snap(&mut session, Input { mx: 160, my: 170, ..Default::default() }, "plan_war");
    let _ = session.game.apply(crate::sim::Command::Plan(crate::sim::plan::GROWTH));
    session.pinned = None;
    // Where the wood is made, and the food.
    session.detail = Some(vec![Cargo::Wood]);
    snap(&mut session, Input { mx: 600, my: 500, ..Default::default() }, "made_wood");
    // (The mouse on the food's figure: the panel under it in the table's
    // place, its arrow bright.)
    session.detail = Some(Cargo::EDIBLE.to_vec());
    snap(&mut session, Input { mx: food.unwrap_or(600), my: 8, ..Default::default() }, "made_food");
    // (The arms' panel: the armories' fill, or the yards' - the owner, 2026-11-30.)
    session.detail = Some(crate::ui::TOP_ARMS.into_iter().filter(|c| c.in_game()).collect());
    snap(&mut session, Input { mx: 600, my: 500, ..Default::default() }, "made_arms");
    session.detail = None;
    // A woodwright built, its card pinned, before an order and after: the
    // same card, nothing shifted (the owner, 2026-11-29).
    let spots = (0..64).map(|k| (c + ((k % 8) as f32 - 3.5) * 60.0 + 0.5, c + ((k / 8) as f32 - 3.5) * 60.0 + 0.5));
    if let Some(ww) = spots.clone().find_map(|(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodwright, x, y, dx: 0.0, dy: 1.0 }).ok()) {
        session.pinned = Some(ww);
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, "woodwright");
        let _ = session.game.apply(crate::sim::Command::MakeOrder(ww, Cargo::WoodSpears, 5));
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, "woodwright_ordered");
        session.pinned = None;
    }
    // A weaver's card on a coat (yarn and leather), then on clothes (no
    // leather): the band one height (the owner, 2026-11-30).
    if let Some(wv) = spots.clone().find_map(|(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Weaver, x, y, dx: 0.0, dy: 1.0 }).ok()) {
        session.pinned = Some(wv);
        let leather = session.game.leather;
        session.game.set_stock(Cargo::Leather, 10);
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, "weaver_coats");
        session.game.set_stock(Cargo::Leather, 0);
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, "weaver_clothes");
        session.game.set_stock(Cargo::Leather, leather);
        session.pinned = None;
    }
    // A forester's card pinned, CUT & PLANT and CLEAR CUT (the owner, 2026-11-30).
    if let Some(hut) = spots.clone().find_map(|(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodcutter, x, y, dx: 0.0, dy: 1.0 }).ok()) {
        session.pinned = Some(hut);
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, "forester");
        let _ = session.game.apply(crate::sim::Command::ClearCut(hut, true));
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, "forester_clear_cut");
        let _ = session.game.apply(crate::sim::Command::ClearCut(hut, false));
        session.pinned = None;
    }
    // Each tower's own panel and its card (the owner, 2026-11-30: pictures
    // and figures, its kills a day as a workplace's goods).
    for (kind, name) in [(Kind::Tower, "tower"), (Kind::Ballista, "ballista"), (Kind::CannonTower, "cannon_tower"), (Kind::MageTower, "mage_tower"), (Kind::ThunderMortar, "thunder_mortar")] {
        let Some(t) = spots.clone().find_map(|(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 }).ok()) else { continue };
        // (A week of kills to chart: as after a raid two days ago.)
        let day = session.game.clock.day();
        if let Some(Some(b)) = session.game.buildings.get_mut(t as usize) {
            for (k, n) in [3, 0, 0, 14, 41, 6].into_iter().enumerate() {
                b.kills_days[((day + crate::config::YEAR_DAYS - 6 + k as u32) % crate::config::YEAR_DAYS) as usize] = n;
            }
            b.kills_today = 2;
        }
        session.pinned = Some(t);
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, &format!("{name}_crew"));
        session.store_tab.push(t);
        snap(&mut session, Input { mx: 100, my: 250, ..Default::default() }, &format!("{name}_card"));
        session.store_tab.clear();
        session.pinned = None;
    }
    // A clay pit being placed by the water nearest the town (the owner,
    // 2026-11-30): the whole view dotted - green where one may stand,
    // faint red on other land - close up and zoomed out.
    let shore = {
        let w = &session.game.world;
        let wet = |x: i32, y: i32| w.inside(x, y) && crate::world::is_water(w.ground[w.idx(x as usize, y as usize)]);
        let ci = c as i32;
        (ci - 900..ci + 900).step_by(4).flat_map(|y| (ci - 900..ci + 900).step_by(4).map(move |x| (x, y))).filter(|&(x, y)| wet(x, y)).min_by_key(|&(x, y)| (x - ci).pow(2) + (y - ci).pow(2))
    };
    if let Some((x, y)) = shore {
        let was = (session.cam.x, session.cam.y, session.cam.zoom);
        (session.tool, session.menu) = (Tool::Build(Kind::ClayPit), None);
        // (The mouse on a spot where one may stand, the view round it.)
        let fits = |(px, py): (f32, f32)| session.game.check_place(&Pose { mirror: false, span: 0, kind: Kind::ClayPit, x: px, y: py, dx: 0.0, dy: 1.0 }).is_ok();
        let spot = (-60..=60).step_by(4).flat_map(|dy| (-60..=60).step_by(4).map(move |dx| (x as f32 + dx as f32 + 0.5, y as f32 + dy as f32 + 0.5))).find(|&p| fits(p)).unwrap_or((x as f32 + 0.5, y as f32 + 0.5));
        for (zoom, name) in [(1, "placing_clay_pit"), (4, "placing_clay_pit_far")] {
            (session.cam.x, session.cam.y, session.cam.zoom) = (spot.0, spot.1, zoom);
            snap(&mut session, Input { mx: 240, my: 135, ..Default::default() }, name);
        }
        (session.cam.x, session.cam.y, session.cam.zoom) = was;
        session.tool = Tool::None;
    }
    // Notices under the top bar: the dead.
    session.notes.push(crate::ui::Note { title: "THE DEAD HAVE COME".to_string(), line: "FROM THE NORTH-EAST - CLICK TO SEE".to_string(), warn: true, at: None, left: Some(crate::ui::DEAD_NOTE_SECS * 0.6) });
    snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "notes");
    session.notes.clear();
    // The statistics panel (a left-hand button), with a minimum target met
    // (gold) and one not (red), and the tip of the first's field.
    session.stats = true;
    let targets = [(Cargo::Wood, session.game.count(Cargo::Wood) + 50), (Cargo::Stone, 10)];
    for (c, n) in targets {
        let _ = session.game.apply(crate::sim::Command::MinTarget(c, n));
    }
    snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "stats");
    if let Some((mx, my)) = session.target_spot(Cargo::Wood, 480, 270) {
        snap(&mut session, Input { mx, my, ..Default::default() }, "stats_target");
    }
    // Its search field with the keys, two letters typed: the goods left.
    session.finding = Some(0);
    snap(&mut session, Input { mx: 400, my: 250, typed: vec!['O', 'O'], ..Default::default() }, "stats_search");
    (session.finding, session.find) = (None, Default::default());
    // Pinned by the pin beside its X: the pin in gold (2026-11-24).
    if let Some(&(px, py, pw, ph)) = session.pin_spots().first() {
        snap(&mut session, Input { mx: px + pw / 2, my: py + ph / 2, left_pressed: true, left_down: true, ..Default::default() }, "stats_pinned");
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "stats_pinned");
    }
    // With a line for every good: too tall, scrolled two notches down by
    // the wheel, its scrollbar at its right (2026-11-29).
    let none: Vec<Cargo> = Cargo::ALL.into_iter().filter(|&c| session.game.stock(c) == 0).collect();
    for &c in &none {
        session.game.set_stock(c, 1);
    }
    for _ in 0..2 {
        snap(&mut session, Input { mx: 120, my: 120, wheel: -1, ..Default::default() }, "stats_scrolled");
    }
    for &c in &none {
        session.game.set_stock(c, 0);
    }
    for (c, _) in targets {
        let _ = session.game.apply(crate::sim::Command::MinTarget(c, 0));
    }
    session.stats = false;
    // Cards as Whisker Wood's: a workshop's (in > time > out, the batch's
    // ring) and a store's (its tabs, its capacity, what it holds).
    let (hx, hy) = session.game.hall.and_then(|h| session.game.buildings[h as usize].as_ref()).map_or((1024.0, 1024.0), |b| (b.pose.x, b.pose.y));
    let mill = [(140.0, 0.0), (-140.0, 0.0), (0.0, 140.0), (0.0, -140.0), (160.0, 120.0)].iter().find_map(|&(dx, dy)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Mill, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }).ok());
    if let Some(mill) = mill {
        session.game.set_stock(Cargo::Grain, 40);
        if let Some(b) = session.game.buildings[mill as usize].as_mut() {
            (b.input, b.workers) = (4, 1);
        }
        let ticks = session.game.batch(mill).map_or(100, |(r, _)| r.4);
        if let Some(n) = session.game.npcs.iter_mut().find(|n| n.adult(0)) {
            (n.job, n.state, n.work) = (mill, State::Work, ticks * 3 / 5);
        }
        session.pinned = Some(mill);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_workshop");
        // Pointed at its recipe: the words the picture leaves out, as a tip.
        snap(&mut session, Input { mx: 420, my: 100, ..Default::default() }, "card_tip");
        // The most allowed set to one.
        let _ = session.game.apply(crate::sim::Command::Staff(mill, Some(1)));
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_workshop_staff");
        let _ = session.game.apply(crate::sim::Command::Staff(mill, None));
    }
    // The animal farms' cards (the owner, 2026-11-29): feed > what comes
    // out, a ring to each next - piglets and slaughter, wool, lambs and
    // cull. Each with its keeper, its pen cleared, a few days' feed.
    for (kind, flock, name) in [(Kind::PigFarm, 8, "card_pigfarm"), (Kind::SheepFarm, 14, "card_sheepfarm")] {
        let spots = [(220.0, 0.0), (-220.0, 0.0), (0.0, 220.0), (0.0, -220.0), (220.0, 200.0), (-220.0, -200.0), (220.0, -200.0), (-220.0, 200.0), (300.0, 0.0), (-300.0, 0.0)];
        let Some(farm) = spots.iter().find_map(|&(dx, dy)| session.game.place_built(Pose { mirror: false, span: 0, kind, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }).ok()) else {
            println!("  no room for {name}");
            continue;
        };
        if let Some(b) = session.game.buildings[farm as usize].as_mut() {
            (b.workers, b.yard_clear, b.flock) = (1, true, flock);
            b.goods[Cargo::Grain as usize] = 6;
            b.stored = 7;
            b.yard[0] = 12;
        }
        session.pinned = Some(farm);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, name);
        session.pinned = None;
    }
    // A horse farm's card (the owner, 2026-12-02): hay > the next foal, its
    // ring the breeders' work toward it, its tip when it comes. Two
    // breeders, half a foal raised, two horse carts wanting horses.
    let spots = [(-300.0, 0.0), (300.0, 0.0), (0.0, 300.0), (0.0, -300.0), (300.0, 260.0), (-300.0, -260.0), (300.0, -260.0), (-300.0, 260.0)];
    if let Some(farm) = spots.iter().find_map(|&(dx, dy)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Stable, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }).ok()) {
        if let Some(b) = session.game.buildings[farm as usize].as_mut() {
            (b.workers, b.yard_clear, b.horsed) = (2, true, true);
            b.goods[Cargo::Hay as usize] = 5;
            b.stored = (crate::config::HORSE_TICKS / 120) as u8;
        }
        session.game.horse_carts = 2;
        session.pinned = Some(farm);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_horsefarm");
        session.pinned = None;
    } else {
        println!("  no room for card_horsefarm");
    }
    // The soldiers' stores' cards, with some of what they keep.
    let stores: [(Kind, &str, &[(Cargo, u32)]); 3] = [
        (Kind::Armory, "card_armory", &[(Cargo::Bows, 12), (Cargo::Arrows, 20), (Cargo::WoodArrows, 30), (Cargo::Bolts, 40), (Cargo::Swords, 8)]),
        (Kind::ArrowSupply, "card_arrow_supply", &[(Cargo::Arrows, 20), (Cargo::WoodArrows, 5)]),
        (Kind::ExplosiveStorage, "card_explosive_storage", &[(Cargo::FireShells, 50), (Cargo::Powder, 10), (Cargo::ThunderShells, 5)]),
    ];
    for (kind, name, goods) in stores {
        let Some(i) = spots.iter().find_map(|&(dx, dy)| session.game.place_built(Pose { mirror: false, span: 0, kind, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }).ok()) else {
            println!("  no room for {name}");
            continue;
        };
        for &(c, n) in goods {
            session.game.put(i, c, n);
        }
        session.pinned = Some(i);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, name);
        session.pinned = None;
    }
    // A farm marked out, picked: all of it marked - barn, silo and shed -
    // and its land (the owner, 2026-11-26).
    let farm = [(-200.0, 160.0), (200.0, 160.0), (-200.0, -160.0), (200.0, -160.0)].iter().find_map(|&(dx, dy)| {
        let _ = session.game.apply(crate::sim::Command::Place(Pose { mirror: false, span: 0, kind: Kind::Farm, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }));
        (0..session.game.buildings.len() as u16).rev().find(|&i| session.game.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == Kind::Farm && !b.built))
    });
    if let Some(farm) = farm {
        let cam = (session.cam.x, session.cam.y);
        (session.cam.x, session.cam.y) = session.game.buildings[farm as usize].as_ref().map(|b| (b.pose.x, b.pose.y)).unwrap();
        session.pinned = Some(farm);
        snap(&mut session, Input { mx: 10, my: 10, ..Default::default() }, "farm_site_picked");
        session.pinned = None;
        (session.cam.x, session.cam.y) = cam;
    }
    if let Some(store) = (0..session.game.buildings.len() as u16).find(|&i| session.game.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind().is_store() && b.kind() != Kind::TownHall)) {
        session.pinned = Some(store);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_store");
        // Two of its goods unticked (2026-12-02: a yard's or barn's list,
        // each good's box): dimmed, neither CHECK ALL nor CLEAR pressed in;
        // and two with a target (2026-12-03), one of them met.
        let kept: Vec<Cargo> = Cargo::ALL.into_iter().filter(|&c| session.game.buildings[store as usize].as_ref().is_some_and(|b| b.kind().store_room(c as usize) > 0)).take(2).collect();
        for &c in &kept {
            let _ = session.game.apply(crate::sim::Command::Bar(store, Some(c), true));
        }
        for (c, n) in [(Cargo::Stone, 10), (Cargo::Bread, 50), (Cargo::Coal, 100), (Cargo::Grain, 10)] {
            let _ = session.game.apply(crate::sim::Command::StoreTarget(store, c, n));
        }
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_store_forbidden");
        let _ = session.game.apply(crate::sim::Command::Bar(store, None, false));
        // The store's card held by its pin (2026-11-24), another store's
        // opened beside it (the town hall's until 2026-11-29, when it lost
        // its card).
        if let Some(other) = (0..session.game.buildings.len() as u16).find(|&i| i != store && session.game.buildings[i as usize].as_ref().is_some_and(|b| b.built && b.kind().is_store() && b.kind() != Kind::TownHall)) {
            (session.held, session.pinned) = (Some(store), Some(other));
            snap(&mut session, Input { mx: 60, my: 250, ..Default::default() }, "card_held");
            (session.held, session.pinned) = (None, Some(store));
        }
        // In the window as it opens (1280 x 720, 320 x 180 UI pixels), if
        // the card is taller than the room: a band of it, two notches of the
        // wheel down, its scrollbar's thumb pointed at. (Since the icon cards,
        // 2026-11-24, a store's fits.)
        let (mut small, mut small_ui) = (Frame::new(320, 180), Frame::layer(320, 180, UI_DETAIL));
        match session.card_scrollbar(320, 180) {
            Some(bar) => {
                for wheel in [-1, -1] {
                    session.frame(&Input { mx: bar.x - 40, my: bar.y + 20, wheel, ..Default::default() }, 0.0, &mut small, &mut small_ui);
                }
                let (tx, ty, ..) = session.card_scrollbar(320, 180).unwrap().thumb();
                session.frame(&Input { mx: tx + 2, my: ty + 2, ..Default::default() }, 0.0, &mut small, &mut small_ui);
                save_png(&under(&small, &small_ui), &Path::new(&args.out).join("ui_card_store_window.png"), 1);
            }
            None => println!("  the store's card fits 320 x 180: no ui_card_store_window"),
        }
    }
    // A logistics center's card: its haulers and upgrade, the hauling the
    // town wants, its storage and what it gathers.
    let center = [(140.0, 120.0), (-150.0, 130.0), (150.0, -140.0), (-140.0, -150.0)].iter().find_map(|&(dx, dy)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Logistics, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }).ok());
    if let Some(center) = center {
        session.game.put(center, Cargo::Carts, 3);
        session.pinned = Some(center);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_hauler");
    }
    // A town planner's card and its panel: the build area drawn in to a
    // ring that fits the screen, the workshops at less than full weight.
    let planner = [(90.0, 150.0), (-100.0, 150.0), (120.0, -150.0), (-120.0, -140.0), (0.0, 170.0)].iter().find_map(|&(dx, dy)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownPlanner, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 }).ok());
    if let Some(planner) = planner {
        let _ = session.game.apply(crate::sim::Command::Zone(planner, 0, 6));
        let _ = session.game.apply(crate::sim::Command::Zone(planner, 3, 40));
        for _ in 0..DAY_TICKS / 10 {
            session.game.tick();
        }
        let at = session.game.buildings[planner as usize].as_ref().map_or((hx, hy), |b| (b.pose.x, b.pose.y));
        let cam = (session.cam.x, session.cam.y);
        (session.cam.x, session.cam.y) = at;
        session.pinned = None;
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "planner");
        session.pinned = Some(planner);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_planner");
        (session.cam.x, session.cam.y) = cam;
        // The hall plans too: the town plan's build area, under its work.
        session.pinned = session.game.hall;
        snap(&mut session, Input { mx: 160, my: 170, ..Default::default() }, "plan_area");
    }
    session.pinned = None;
    // The status overlay held: a sign over each building in trouble.
    snap(&mut session, Input { mx: 400, my: 250, status: true, ..Default::default() }, "status");
    // Its other layers (Tab while R is held): hauling, work.
    for (k, name) in ["status_hauling", "status_work"].into_iter().enumerate() {
        session.status_layer = k as u8 + 1;
        snap(&mut session, Input { mx: 400, my: 250, status: true, ..Default::default() }, name);
    }
    session.status_layer = 0;
    // A workplace switched off (the owner, 2026-11-30): its card, the
    // switch red beside its star, and its sign on the status overlay.
    let shop = (0..session.game.buildings.len() as u16).find(|&i| session.game.buildings[i as usize].as_ref().is_some_and(|b| b.built && matches!(b.kind(), Kind::Woodcutter | Kind::Farm | Kind::Mill | Kind::Forager)));
    if let Some(i) = shop {
        let _ = session.game.apply(crate::sim::Command::Disable(i, true));
        // (Its people let go: an hour on.)
        for _ in 0..DAY_TICKS / 24 {
            session.game.tick();
        }
        let cam = (session.cam.x, session.cam.y);
        (session.cam.x, session.cam.y) = session.game.buildings[i as usize].as_ref().map_or(cam, |b| (b.pose.x, b.pose.y));
        session.pinned = Some(i);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_disabled");
        session.pinned = None;
        snap(&mut session, Input { mx: 400, my: 250, status: true, ..Default::default() }, "status_disabled");
        let _ = session.game.apply(crate::sim::Command::Disable(i, false));
        (session.cam.x, session.cam.y) = cam;
    }
    // The debug view: its ranges, and how long the world took to draw.
    session.debug = true;
    snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "debug");
    session.debug = false;
    session.help = true;
    snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "help");
    session.help = false;
    // The build menu's tabs, each open: homes, harvest, kitchens, resources, industry, storage, town, arms
    // military and walls.
    for (tab, name) in ["homes", "harvest", "kitchens", "resources", "industry", "storage", "town", "arms", "military", "walls"].into_iter().enumerate() {
        session.menu = Some(tab);
        snap(&mut session, Input { mx: 200, my: 100, ..Default::default() }, &format!("menu_{name}"));
    }
    session.menu = None;
    // A hauler with a cart, clicked on: where from, where to.
    session.game.set_stock(Cargo::Carts, 3);
    for _ in 0..DAY_TICKS {
        if session.game.npcs.iter().any(|n| n.cart > 0 && n.carry > 0) {
            break;
        }
        session.game.tick();
    }
    // (With a bow of their own, iron-headed and wooden arrows.)
    if let Some(k) = session.game.npcs.iter().position(|n| n.cart > 0 && n.carry > 0).or_else(|| session.game.npcs.iter().position(|n| n.cart > 0)) {
        let n = &mut session.game.npcs[k];
        (n.bow, n.arrows, n.iron_arrows) = (true, VILLAGER_ARROWS, VILLAGER_ARROWS - 3);
        (session.watched, session.cam.x, session.cam.y) = (Some(n.id), n.x, n.y);
        snap(&mut session, Input { mx: 400, my: 200, ..Default::default() }, "carter");
        (session.watched, session.cam.x, session.cam.y) = (None, c, c);
    }
    // A house, a workplace and a villager clicked on: white lines to the
    // house's and the workplace's grown-ups, and to the villager's home and work.
    let near = |session: &Session, i: usize| session.game.buildings[i].as_ref().map(|b| b.door_px());
    let house = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind().is_home()));
    let work = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind().jobs() > 0 && !b.kind().is_home()));
    for (i, name) in [(house, "linked_house"), (work, "linked_work")] {
        if let Some(i) = i
            && let Some((x, y)) = near(&session, i)
        {
            (session.linked, session.cam.x, session.cam.y) = (Some(crate::ui::Link::Building(i as u16)), x, y);
            snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, name);
        }
    }
    let day = session.game.clock.day();
    if let Some(n) = session.game.npcs.iter().find(|n| n.visible() && n.adult(day) && n.home != NONE && n.job != NONE) {
        (session.linked, session.cam.x, session.cam.y) = (Some(crate::ui::Link::Npc(n.id)), n.x, n.y);
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "linked_villager");
    }
    (session.linked, session.cam.x, session.cam.y) = (None, c, c);
    session.people = true;
    snap(&mut session, Input { mx: 200, my: 100, ..Default::default() }, "people");
    // The population locked, the cap at the villagers: the cap red.
    let _ = session.game.apply(crate::sim::Command::LockPopulation(true));
    let _ = session.game.apply(crate::sim::Command::PopulationCap(session.game.villagers() as u32));
    snap(&mut session, Input { mx: 200, my: 100, ..Default::default() }, "people_locked");
    let _ = session.game.apply(crate::sim::Command::LockPopulation(false));
    // The work order's panel beside it, the mouse on the second trade's up arrow.
    session.orders = true;
    let at = session.work_order_arrows(480, 270).get(1).map_or((200, 100), |a| (a[0].0 + 3, a[0].1 + 3));
    snap(&mut session, Input { mx: at.0, my: at.1, ..Default::default() }, "work_order");
    (session.people, session.orders) = (false, false);
    // The house among the left-hand buttons pointed at: the town screen
    // while it is (2026-11-29).
    let (bx, by, bw, bh) = crate::ui::side_buttons(270)[0];
    snap(&mut session, Input { mx: bx + bw / 2, my: by + bh / 2, ..Default::default() }, "people_hover");
    // A store's goods, and what it gathers and sends away: a barn's and a
    // storage yard's (the hall's too until 2026-11-29, when it stored
    // nothing more).
    for (kind, name) in [(Kind::Warehouse, "store_warehouse"), (Kind::StorageYard, "store_yard")] {
        if let Some(i) = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind() == kind)) {
            session.pinned = Some(i as u16);
            snap(&mut session, Input { mx: 250, my: 70, ..Default::default() }, name);
        }
    }
    // A workplace's card, pinned (a site's is shot starred, below).
    let workplace = |b: &crate::sim::building::Building| b.built && b.kind().jobs() > 0 && !b.kind().is_store() && !b.kind().is_home();
    if let Some(i) = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(workplace)) {
        session.pinned = Some(i as u16);
        snap(&mut session, Input { mx: 250, my: 70, ..Default::default() }, "pinned_work");
    }
    // A mine's card with its upgrade, and the mine upgraded (centred on it:
    // its two more sheds) - a stone quarry put on the nearest node if the
    // village has none.
    let mine = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind().upgradable() && !matches!(b.kind(), Kind::Bridge | Kind::Mason))).map(|i| i as u16).or_else(|| {
        let mut nodes: Vec<(f32, f32, u8)> = session.game.world.nodes.iter().copied().filter(|n| n.2 == crate::world::G_ROCK).collect();
        nodes.sort_by(|a, b| (a.0 - c).hypot(a.1 - c).total_cmp(&(b.0 - c).hypot(b.1 - c)));
        nodes.iter().find_map(|&(x, y, _)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Mine, x, y, dx: 0.0, dy: 1.0 }).ok())
    });
    if let Some(i) = mine {
        let was = (session.cam.x, session.cam.y);
        let p = session.game.buildings[i as usize].as_ref().unwrap().pose;
        (session.cam.x, session.cam.y) = (p.x, p.y);
        session.pinned = Some(i);
        // A miner part way through a unit: the ring.
        let ticks = session.game.batch(i).map_or(100, |(r, _)| r.4);
        if let Some(n) = session.game.npcs.iter_mut().find(|n| n.adult(0)) {
            (n.job, n.state, n.work) = (i, State::Work, ticks * 3 / 5);
        }
        snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_mine");
        // Its upgrade ordered, half its materials brought and a third
        // worked in (`pinned_mine_upgrading`); then done.
        match session.game.apply(crate::sim::Command::Upgrade(i)) {
            Ok(()) => {
                if let Some(b) = session.game.buildings[i as usize].as_mut() {
                    for (k, &(_, n)) in b.pose.upgrade_cost().iter().enumerate() {
                        b.up_goods[k] = (n / 2) as u16;
                    }
                    b.up_work = b.pose.upgrade_work() / 3;
                }
                snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_mine_upgrading");
                let _ = session.game.upgraded(i);
                snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_mine_upgraded");
            }
            Err(e) => println!("  could not upgrade the mine: {e}"),
        }
        // Put first: its priority lit.
        if session.game.apply(crate::sim::Command::Prioritise(i, true)).is_ok() {
            snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_mine_first");
            let _ = session.game.apply(crate::sim::Command::Prioritise(i, false));
        }
        (session.cam.x, session.cam.y) = was;
    }
    // A charcoal kiln's card, its burn half done: the band in days, the ring.
    let kiln = [(c - 140.0, c - 120.0), (c + 120.0, c - 170.0), (c - 180.0, c + 60.0)].iter().find_map(|&(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::CharcoalBurner, x, y, dx: 0.0, dy: 1.0 }).ok());
    if let Some(k) = kiln {
        if let Some(b) = session.game.buildings[k as usize].as_mut() {
            b.kiln = crate::config::KILN_DAYS * DAY_TICKS / 2;
        }
        session.pinned = Some(k);
        snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_kiln");
    }
    // A carpenter's card: its order, carts ordered and horse carts' figure
    // being typed.
    let carpenter = [(c + 150.0, c + 90.0), (c - 150.0, c - 60.0), (c + 60.0, c + 180.0)].iter().find_map(|&(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Carpenter, x, y, dx: 0.0, dy: 1.0 }).ok());
    if let Some(k) = carpenter {
        session.pinned = Some(k);
        let _ = session.game.apply(crate::sim::Command::MakeOrder(k, crate::sim::npc::Cargo::Carts, 3));
        session.typing = Some((crate::ui::ORDER_TYPING, 2, "12".to_string()));
        snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_carpenter");
        session.typing = None;
    }
    // An arrowsmith's card: its order rows too, bows ordered.
    let fletcher = [(c - 150.0, c + 90.0), (c + 150.0, c - 60.0), (c - 60.0, c + 180.0)].iter().find_map(|&(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Arrowsmith, x, y, dx: 0.0, dy: 1.0 }).ok());
    if let Some(k) = fletcher {
        session.pinned = Some(k);
        let _ = session.game.apply(crate::sim::Command::MakeOrder(k, crate::sim::npc::Cargo::Bows, 4));
        snap(&mut session, Input { mx: 60, my: 60, ..Default::default() }, "pinned_arrowsmith");
        // Pointed at its first trouble sign: the line it stands for.
        snap(&mut session, Input { mx: 320, my: 120, ..Default::default() }, "card_sign_tip");
    }
    // A leatherworker's card: its order row (since 2026-12-16), armour
    // ordered - the card wheeled down to it.
    if let Some(k) = spots.into_iter().find_map(|(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Leatherworker, x, y, dx: 0.0, dy: 1.0 }).ok()) {
        session.pinned = Some(k);
        let _ = session.game.apply(crate::sim::Command::MakeOrder(k, Cargo::LeatherArmour, 6));
        for _ in 0..16 {
            snap(&mut session, Input { mx: 400, my: 100, wheel: -1, ..Default::default() }, "pinned_leatherworker");
        }
    }
    // A bomb forge's card: its order rows (since 2026-12-01), fire shells
    // ordered - the card wheeled down to them.
    let forge = [(c + 150.0, c + 180.0), (c - 150.0, c + 150.0), (c + 180.0, c - 150.0)].iter().find_map(|&(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::BombForge, x, y, dx: 0.0, dy: 1.0 }).ok());
    if let Some(k) = forge {
        session.pinned = Some(k);
        let _ = session.game.apply(crate::sim::Command::MakeOrder(k, crate::sim::npc::Cargo::FireShells, 20));
        for _ in 0..16 {
            snap(&mut session, Input { mx: 400, my: 100, wheel: -1, ..Default::default() }, "pinned_bomb_forge");
        }
    }
    session.pinned = None;
    // A swordsmen's garrison: its panel, then its STORE tab (its card); a
    // company hired from it, met at its rally flag and picked out, with its
    // order menu; and the war panel listing it.
    let garrison = [(c + 140.0, c + 120.0), (c - 160.0, c + 140.0), (c + 160.0, c - 150.0)].iter().find_map(|&(x, y)| session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x, y, dx: 0.0, dy: 1.0 }).ok());
    if let Some(g) = garrison {
        for cargo in [Cargo::Swords, Cargo::Shields, Cargo::Bows, Cargo::Arrows] {
            session.game.put(g, cargo, 20);
        }
        let _ = session.game.apply(crate::sim::Command::Rally(g, Some((c + 60.0, c + 70.0))));
        let _ = session.game.apply(crate::sim::Command::SpawnPoint(Some((c - 60.0, c + 70.0))));
        session.pinned = Some(g);
        snap(&mut session, Input { mx: 150, my: 74, ..Default::default() }, "garrison_panel");
        // Its STORE tab: the card in the panel's place (one window, 2026-11-30).
        session.store_tab = vec![g];
        snap(&mut session, Input { mx: 150, my: 74, ..Default::default() }, "garrison_store");
        session.store_tab.clear();
        session.hire_size = 15;
        let _ = session.game.apply(crate::sim::Command::Hire(g, 15, crate::sim::war::Arm::Sword));
        for _ in 0..DAY_TICKS / 4 {
            session.game.tick();
        }
        snap(&mut session, Input { mx: 60, my: 160, ..Default::default() }, "garrison_hired");
        session.pinned = None;
        if let Some(co) = session.game.companies.first() {
            (session.picked, session.cam.x, session.cam.y) = (vec![co.id], co.anchor.0, co.anchor.1 + 20.0);
            snap(&mut session, Input { mx: 30, my: 215, ..Default::default() }, "company_orders");
        }
        (session.picked, session.cam.x, session.cam.y) = (Vec::new(), c, c);
        // A second company, of bowmen, still taking recruits, for the war
        // panel's list.
        let _ = session.game.apply(crate::sim::Command::Hire(g, 5, crate::sim::war::Arm::Bow));
    }
    session.war = true;
    snap(&mut session, Input { mx: 250, my: 52, ..Default::default() }, "war_panel");
    session.war = false;
    // The war map on: a skull where the next wave rises - from the town, on
    // the minimap alone (none at the view's edge since 2026-11-27); then
    // over the spot itself.
    session.renderer.war_map = true;
    snap(&mut session, Input::default(), "wave_skull_edge");
    if let Some(&(sx, sy)) = session.game.next_wave_spots().first() {
        let (cx, cy) = (session.cam.x, session.cam.y);
        (session.cam.x, session.cam.y) = (sx - (sx - cx).signum() * 120.0, sy);
        snap(&mut session, Input::default(), "wave_skull_spot");
        (session.cam.x, session.cam.y) = (cx, cy);
    }
    session.renderer.war_map = false;
    // A wall going up by the town, its card - the whole line's - pinned,
    // starred.
    let wall = [-180.0, 170.0, -230.0, 220.0].iter().find_map(|&dy| {
        let plan = session.game.plan_line(Kind::StoneWall, (c - 120.0, c + dy), None, (c + 80.0, c + dy), false);
        session.game.place_line(plan, false).ok()
    });
    if let Some(sections) = wall.and_then(|l| session.game.lines[l as usize].as_ref()).map(|l| l.sections.clone()) {
        let _ = session.game.apply(crate::sim::Command::Star(sections[0]));
        let at = session.game.buildings[sections[0] as usize].as_ref().map(|b| (b.pose.x, b.pose.y));
        if let Some((x, y)) = at {
            let (cx, cy) = (session.cam.x, session.cam.y);
            (session.cam.x, session.cam.y, session.pinned) = (x, y, Some(sections[0]));
            snap(&mut session, Input::default(), "wall_card");
            (session.cam.x, session.cam.y, session.pinned) = (cx, cy, None);
        }
    }
    // Hovering a house, wherever one ended up.
    // (A young village may have no house yet: one is built by the hall, and
    // the clock run on till people have moved in.)
    if !session.game.buildings.iter().flatten().any(|b| b.built && b.kind() == Kind::House && b.residents > 0) {
        let hall = session.game.hall.and_then(|h| session.game.buildings[h as usize].as_ref()).map(|b| b.pose);
        if let Some(h) = hall {
            for (dx, dy) in [(-50.0, 0.0), (50.0, 0.0), (0.0, -50.0), (0.0, 50.0), (-50.0, 40.0)] {
                if session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: (h.x + dx).floor() + 0.5, y: (h.y + dy).floor() + 0.5, dx: 0.0, dy: 1.0 }).is_ok() {
                    break;
                }
            }
        }
        for _ in 0..DAY_TICKS {
            session.game.tick();
            if session.game.buildings.iter().flatten().any(|b| b.built && b.kind() == Kind::House && b.residents > 0) {
                break;
            }
        }
    }
    if let Some(i) = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.built && b.kind() == Kind::House && b.residents > 0)) {
        let pose = session.game.buildings[i].as_ref().map(|b| b.pose).unwrap();
        let (input, was) = aim(&mut session, pose.x, pose.y);
        snap(&mut session, input, "hover_house");
        // The demolish tool over it: marked red, the line, the red cross on the cursor.
        session.tool = Tool::Bulldoze;
        let (input, _) = aim(&mut session, pose.x, pose.y);
        snap(&mut session, input, "demolish_hover");
        // And over open ground, its button's list open: the cross still on
        // the cursor, the button red.
        // (The town tab: where CLEAR is.)
        session.menu = Some(6);
        let (input, _) = aim(&mut session, pose.x + 60.0, pose.y - 30.0);
        snap(&mut session, input, "demolish_tool");
        session.menu = None;
        session.tool = Tool::None;
        (session.cam.x, session.cam.y) = was;
        // And pinned.
        session.pinned = Some(i as u16);
        snap(&mut session, Input { mx: 20, my: 200, ..Default::default() }, "pinned_house");
        session.pinned = None;
    }
    // A loss: its skull on the map, a third of its way up, and the people's
    // card listing it (shown on hover since 2026-12-10: the first frame
    // finds the figure pointed at, the second shows the card).
    let (cx, cy) = (session.cam.x, session.cam.y);
    let lost = crate::sim::remember::Lost { cause: crate::sim::remember::Loss::Starved, tick: session.game.clock.tick - LOSS_MARK_TICKS / 3, x: cx + 30.0, y: cy + 20.0 };
    session.game.losses.push(lost);
    session.game.starved += 1;
    for _ in 0..2 {
        snap(&mut session, Input { mx: 14, my: 6, ..Default::default() }, "losses");
    }
    session.game.losses.pop();
    session.game.starved -= 1;
    // The build menu's tip: costs by icon, what it makes as its card's band.
    // (No message up: it takes the tip's place.)
    session.message_time = 0.0;
    for (kind, name) in [(Kind::CannonTower, "menu_cannon"), (Kind::Bakery, "menu_bakery"), (Kind::Weaponsmith, "menu_weaponsmith"), (Kind::Mine, "menu_mine"), (Kind::House, "menu_house"), (Kind::Forager, "menu_forager"), (Kind::Hunter, "menu_hunter"), (Kind::Farm, "menu_farm"), (Kind::Garrison, "menu_garrison")] {
        if let Some((mx, my)) = session.menu_button(kind, 480, 270) {
            snap(&mut session, Input { mx, my, ..Default::default() }, name);
        }
    }
    session.menu = None;
    for (kind, name) in [(Kind::Farm, "hover_farm"), (Kind::TownHall, "hover_hall"), (Kind::Woodcutter, "hover_woodcutter"), (Kind::FirePit, "hover_firepit"), (Kind::Mine, "hover_mine")] {
        if let Some((x, y)) = session.game.buildings.iter().flatten().find(|b| b.built && b.kind() == kind).map(|b| (b.pose.x, b.pose.y)) {
            let (input, was) = aim(&mut session, x, y);
            snap(&mut session, input, name);
            (session.cam.x, session.cam.y) = was;
        }
    }
    // Working buildings, built in view by the hall: hovered after a few hours.
    let hall = session.game.hall.and_then(|h| session.game.buildings[h as usize].as_ref()).map(|b| b.pose);
    let mut made = Vec::new();
    if let Some(h) = hall {
        session.game.set_stock(Cargo::Grain, 200);
        for (kind, dx, dy, name) in [(Kind::FirePit, 45.0, 50.0, "card_firepit"), (Kind::Mill, -75.0, 55.0, "card_mill"), (Kind::Woodcutter, 85.0, -40.0, "card_woodcutter")] {
            for k in 0..6 {
                let (x, y) = ((h.x + dx + k as f32 * 9.0).floor() + 0.5, (h.y + dy).floor() + 0.5);
                if let Ok(i) = session.game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 }) {
                    made.push((i, name));
                    break;
                }
            }
        }
        for _ in 0..DAY_TICKS / 6 {
            session.game.tick();
        }
    }
    for (i, name) in made {
        let Some(pose) = session.game.buildings[i as usize].as_ref().map(|b| b.pose) else { continue };
        let (input, was) = aim(&mut session, pose.x, pose.y);
        snap(&mut session, input, name);
        (session.cam.x, session.cam.y) = was;
    }
    // A building site, if one is going up - pointed at, then pinned and starred.
    if let Some(i) = session.game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| !b.built && !b.kind().laid())) {
        // (The view on it, so it is under the mouse - with its badge.)
        let pose = session.game.buildings[i].as_ref().map(|b| b.pose).unwrap();
        let was = (session.cam.x, session.cam.y);
        (session.cam.x, session.cam.y) = (pose.x, pose.y);
        let (fx, fy) = session.cam.to_frame(480, 270, pose.x, pose.y);
        snap(&mut session, Input { mx: fx, my: fy, ..Default::default() }, "hover_site");
        (session.cam.x, session.cam.y) = was;
        session.pinned = Some(i as u16);
        let _ = session.game.apply(crate::sim::Command::Star(i as u16));
        snap(&mut session, Input { mx: 20, my: 200, ..Default::default() }, "pinned_site");
        let _ = session.game.apply(crate::sim::Command::Star(i as u16));
        session.pinned = None;
    }
    // A house marked in the forest near the town: its outline over the trees.
    let hall = session.game.hall.and_then(|h| session.game.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y));
    if let Some((hx, hy)) = hall {
        let house = |k: i32| Pose { mirror: false, span: 0, kind: Kind::House, x: (hx + 60.0 + (k % 8 * 30) as f32).floor() + 0.5, y: (hy - 120.0 + (k / 8 * 30) as f32).floor() + 0.5, dx: 0.0, dy: 1.0 };
        let spot = (0..64).map(house).find(|p| {
            let w = &session.game.world;
            w.canopy[w.idx(p.x as usize, p.y as usize)] != 0 && session.game.check_place(p).is_ok()
        });
        if let Some(pose) = spot {
            if session.game.place(pose).is_ok() {
                let was = (session.cam.x, session.cam.y, session.cam.zoom);
                (session.cam.x, session.cam.y, session.cam.zoom) = (pose.x, pose.y, 1);
                snap(&mut session, Input { mx: 440, my: 40, ..Default::default() }, "site_in_forest");
                let _ = session.game.bulldoze(pose.x, pose.y);
                (session.cam.x, session.cam.y, session.cam.zoom) = was;
            }
        }
    }
    for (tool, mx, my, name) in [
        (Kind::Farm, 250, 70, "farm_aura"),
        (Kind::Farm, 60, 120, "farm_aura_2"),
        (Kind::Forager, 260, 120, "forager"),
        (Kind::Hunter, 260, 120, "hunter"),
        (Kind::Mine, 200, 50, "mine"),
        (Kind::CoalMine, 230, 120, "coal_mine"),
        (Kind::Warehouse, 100, 60, "warehouse"),
        (Kind::Alehouse, 260, 60, "alehouse_yard"),
    ] {
        // (The alehouse wants a brewery first: unlocked here, to show its yard.)
        let locks = session.game.locks_off;
        session.game.locks_off = locks || tool == Kind::Alehouse;
        session.pick(Tool::Build(tool));
        snap(&mut session, Input { mx, my, ..Default::default() }, name);
        session.game.locks_off = locks;
    }
    session.tool = Tool::None;
    // A pig farm site going up, pinned: its pen staked out, its card's
    // materials brought of all it takes (the owner, 2026-12-01; a
    // henhouse's till it went on 2026-12-02).
    {
        let (hx, hy) = session.game.centre();
        let spot = (0..64).map(|k| Pose { mirror: false, span: 0, kind: Kind::PigFarm, x: (hx - 120.0 + (k % 8 * 40) as f32).floor() + 0.5, y: (hy + 90.0 + (k / 8 * 40) as f32).floor() + 0.5, dx: 0.0, dy: 1.0 }).find(|p| session.game.check_place(p).is_ok());
        if let Some(i) = spot.and_then(|p| session.game.place(p).ok()) {
            let pose = session.game.buildings[i as usize].as_ref().map(|b| b.pose).unwrap();
            let was = (session.cam.x, session.cam.y, session.cam.zoom);
            (session.cam.x, session.cam.y, session.cam.zoom) = (pose.x, pose.y, 1);
            snap(&mut session, Input { mx: 20, my: 200, ..Default::default() }, "pigfarm_site");
            session.pinned = Some(i);
            snap(&mut session, Input { mx: 20, my: 200, ..Default::default() }, "pigfarm_site_card");
            session.pinned = None;
            let _ = session.game.bulldoze(pose.x, pose.y);
            (session.cam.x, session.cam.y, session.cam.zoom) = was;
        } else {
            println!("  no room for a pig farm site");
        }
    }
    // A mine in hand over the stone nodes nearest the hall (the owner,
    // 2026-11-27): one free, one with a mine site going up, one worked by a
    // mine half its decline old - each a rocky patch in its own colour, the
    // old mine's pace above it.
    {
        let hall = session.game.centre();
        // (Those no mine works yet.)
        let mut nodes: Vec<(f32, f32)> = session.game.world.nodes.iter().filter(|n| Some(n.2) == Kind::Mine.quarries() && !session.game.node_at(Kind::Mine, n.0, n.1).is_some_and(|(_, taken)| taken)).map(|n| (n.0, n.1)).collect();
        nodes.sort_by(|a, b| (a.0 - hall.0).hypot(a.1 - hall.1).total_cmp(&(b.0 - hall.0).hypot(b.1 - hall.1)));
        let was = (session.cam.x, session.cam.y, session.cam.zoom);
        for (k, (state, name)) in [(0, "mine_node_free"), (1, "mine_node_site"), (2, "mine_node_old")].into_iter().enumerate() {
            let Some(&(x, y)) = nodes.get(k) else {
                println!("  no stone node for {name}");
                continue;
            };
            if state > 0 {
                let spots = [(0.0, 0.0), (8.0, 0.0), (-8.0, 0.0), (0.0, 8.0), (0.0, -8.0), (12.0, 12.0), (-12.0, -12.0)];
                let mine = spots.iter().find_map(|&(ox, oy)| {
                    let pose = Pose { mirror: false, span: 0, kind: Kind::Mine, x: x + ox, y: y + oy, dx: 0.0, dy: 1.0 };
                    if state == 1 { session.game.place(pose).ok() } else { session.game.place_built(pose).ok() }
                });
                if mine.is_none() {
                    println!("  no room for a mine at the node for {name}");
                }
            }
            (session.cam.x, session.cam.y, session.cam.zoom) = (x, y + 20.0, 1);
            (session.tool, session.menu) = (Tool::Build(Kind::Mine), None);
            session.notes.clear();
            snap(&mut session, Input { mx: 400, my: 60, ..Default::default() }, name);
        }
        (session.cam.x, session.cam.y, session.cam.zoom) = was;
        session.tool = Tool::None;
    }
    // A sulphur quarry in hand with the mouse 28 px off a pit: on the pit,
    // its middle on the hole's; then turned, round the hole (the owner,
    // 2026-11-30).
    if let Some(&(x, y, _)) = session.game.world.nodes.iter().find(|n| n.2 == crate::world::ORE_SULPHUR) {
        let was = (session.cam.x, session.cam.y, session.cam.zoom, session.angle, session.game.locks_off);
        (session.cam.x, session.cam.y, session.cam.zoom) = (x, y, 1);
        (session.tool, session.menu, session.game.locks_off) = (Tool::Build(Kind::SulphurMine), None, true);
        session.notes.clear();
        snap(&mut session, Input { mx: 260, my: 155, ..Default::default() }, "sulphur_quarry_snapped");
        session.angle += 60f32.to_radians();
        snap(&mut session, Input { mx: 260, my: 155, ..Default::default() }, "sulphur_quarry_turned");
        (session.cam.x, session.cam.y, session.cam.zoom, session.angle, session.game.locks_off) = was;
        session.tool = Tool::None;
    }
    // A crystal mine in hand the same, on a crystal vein (`config::MAGIC`).
    if let Some(&(x, y, _)) = session.game.world.nodes.iter().find(|n| n.2 == crate::world::ORE_CRYSTAL) {
        let was = (session.cam.x, session.cam.y, session.cam.zoom, session.angle, session.game.locks_off);
        (session.cam.x, session.cam.y, session.cam.zoom) = (x, y, 1);
        (session.tool, session.menu, session.game.locks_off) = (Tool::Build(Kind::CrystalMine), None, true);
        session.notes.clear();
        snap(&mut session, Input { mx: 260, my: 155, ..Default::default() }, "crystal_mine_snapped");
        // Its card, built: a workshop's since 2026-12-02 - a barrel of black
        // powder > 5 crystals, the batch's ring - and crystals in its yard.
        session.tool = Tool::None;
        if let Ok(i) = session.game.place_built(Pose { mirror: false, span: 0, kind: Kind::CrystalMine, x, y, dx: 0.0, dy: 1.0 }) {
            if let Some(b) = session.game.buildings[i as usize].as_mut() {
                (b.input, b.workers, b.stored, b.dig) = (3, 1, 5, 0.6);
                let b = &*b;
                b.restamp(&mut session.game.world);
            }
            session.pinned = Some(i);
            snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "card_crystal_mine");
            session.pinned = None;
        }
        (session.cam.x, session.cam.y, session.cam.zoom, session.angle, session.game.locks_off) = was;
        session.tool = Tool::None;
    }
    // The card for the first building on the open menu (Industry), pointed at.
    let (tx, ty) = (135, 148);
    snap(&mut session, Input { mx: tx, my: ty, ..Default::default() }, "card");
    session.tool = Tool::None;
    session.cam.zoom = 4;
    snap(&mut session, Input { mx: 160, my: 60, ..Default::default() }, "zoomed_out");
    // A company of bowmen picked: in red how far they shoot, in gold the
    // ground they go out over on guard, both in words in the order menu.
    let bowmen = session.game.companies.iter().filter(|c| c.formed && c.out).find(|c| session.game.soldiers.iter().any(|s| s.company == c.id && s.arm.bow() && s.visible())).map(|c| (c.id, c.anchor));
    match bowmen {
        Some((id, at)) => {
            let _ = session.game.apply(crate::sim::Command::Order(id, crate::sim::war::Order::Guard));
            session.picked = vec![id];
            let was = (session.cam.x, session.cam.y);
            (session.cam.x, session.cam.y) = at;
            snap(&mut session, Input { mx: 400, my: 60, ..Default::default() }, "picked_bowmen_far");
            session.cam.zoom = 1;
            snap(&mut session, Input { mx: 400, my: 60, ..Default::default() }, "picked_bowmen");
            session.picked.clear();
            (session.cam.x, session.cam.y) = was;
        }
        None => println!("  no company of bowmen out to pick"),
    }
    // The companies out boxed in together (the owner, 2026-11-26): their
    // order menu, then a line being drawn out with the right button, each
    // soldier's spot in it shown (`picked_group`, `line_preview`); let go,
    // they go to it.
    let out: Vec<(u32, (f32, f32))> = session.game.companies.iter().filter(|c| c.formed && c.out && !session.game.is_crew(c.id)).map(|c| (c.id, c.anchor)).collect();
    if out.len() >= 2 {
        let n = out.len() as f32;
        let mid = (out.iter().map(|c| c.1 .0).sum::<f32>() / n, out.iter().map(|c| c.1 .1).sum::<f32>() / n);
        let was = (session.cam.x, session.cam.y, session.cam.zoom);
        (session.cam.x, session.cam.y, session.cam.zoom) = (mid.0, mid.1, 1);
        session.picked = out.iter().map(|c| c.0).collect();
        snap(&mut session, Input { mx: 400, my: 60, ..Default::default() }, "picked_group");
        session.menu = None;
        // (Out on the map right of the order menu.)
        let (a, b) = ((250, 120), (420, 100));
        snap(&mut session, Input { mx: a.0, my: a.1, right_down: true, ..Default::default() }, "line_preview");
        snap(&mut session, Input { mx: b.0, my: b.1, right_down: true, ..Default::default() }, "line_preview");
        snap(&mut session, Input { mx: b.0, my: b.1, ..Default::default() }, "line_sent");
        session.picked.clear();
        (session.cam.x, session.cam.y, session.cam.zoom) = was;
    } else {
        println!("  fewer than two companies out to box in");
    }
    // A wall being drawn out: pressed, dragged to its end, its middle marker
    // dragged out to bend it - not yet built.
    session.pick(Tool::Build(Kind::StoneWall));
    session.cam.zoom = 1;
    let (cx, cy) = (session.game.world.size as f32 / 2.0 + 140.0, session.game.world.size as f32 / 2.0 - 60.0);
    (session.cam.x, session.cam.y) = (cx, cy);
    let drive = |session: &mut Session, (x, y): (f32, f32), pressed: bool, down: bool| {
        let (fx, fy) = session.cam.to_frame(480, 270, x, y);
        let input = Input { mx: fx * UI_DETAIL as i32, my: fy * UI_DETAIL as i32, world_mouse: Some((fx, fy)), left_pressed: pressed, left_down: down, ..Default::default() };
        let (mut f, mut u) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
        session.frame(&input, 0.0, &mut f, &mut u);
    };
    // (A wall laid before, below it: its ends show as snap points.)
    session.game.set_stock(Cargo::Stone, session.game.stock(Cargo::Stone).max(400));
    if let Err(e) = session.game.apply(crate::sim::Command::PlaceLine(Kind::StoneWall, (cx + 20.0, cy + 75.0), None, (cx + 130.0, cy + 70.0), false)) {
        println!("  could not lay the wall below: {e}");
    }
    // (Clear of its window: the corner at `b`, with its turret, shows.)
    let (a, b, bend) = ((cx - 90.0, cy - 15.0), (cx + 90.0, cy + 5.0), (cx, cy - 60.0));
    drive(&mut session, a, true, true);
    drive(&mut session, b, false, true);
    drive(&mut session, b, false, false);
    drive(&mut session, (cx, cy - 5.0), true, true);
    drive(&mut session, bend, false, true);
    drive(&mut session, bend, false, false);
    // (Two lengths more, by a click each: a corner, then a gentle turn, rounded.)
    for p in [(cx + 150.0, cy - 55.0), (cx + 210.0, cy - 75.0)] {
        drive(&mut session, p, false, false);
        drive(&mut session, p, true, true);
        drive(&mut session, p, false, false);
    }
    let at = session.cam.to_frame(480, 270, bend.0, bend.1);
    snap(&mut session, Input { mx: at.0 * UI_DETAIL as i32, my: at.1 * UI_DETAIL as i32, world_mouse: Some(at), ..Default::default() }, "wall_draft");
    // With a wall in hand, the way the dead will come is shown.
    let zoom = session.cam.zoom;
    session.cam.zoom = 16;
    snap(&mut session, Input { mx: 160, my: 60, ..Default::default() }, "dead_route");
    // The dead on the map, far off: their count on the war button's badge.
    {
        use crate::sim::dead::{DeadKind, Skeleton};
        let (zoom_was, tool_was) = (session.cam.zoom, session.tool);
        (session.cam.zoom, session.tool) = (zoom, Tool::None);
        for k in 0..12 {
            session.game.skeletons.push(Skeleton::new(90_000 + k, 20.0 + k as f32 * 3.0, 20.0, DeadKind::Skeleton));
        }
        snap(&mut session, Input { mx: 400, my: 250, ..Default::default() }, "war_count");
        session.game.skeletons.retain(|s| s.id < 90_000);
        (session.cam.zoom, session.tool) = (zoom_was, tool_was);
    }
    session.cam.zoom = zoom;
    // Wall stairs in hand over the wall laid below: where they would go on
    // its inside, their foot marked white; clicked, their site.
    session.pick(Tool::Build(Kind::Rampart));
    // (East of the sheds that stand against it.)
    let on = (cx + 108.0, cy + 71.0);
    let at = session.cam.to_frame(480, 270, on.0, on.1);
    let over = Input { mx: at.0 * UI_DETAIL as i32, my: at.1 * UI_DETAIL as i32, world_mouse: Some(at), ..Default::default() };
    for rise in [1.0, -1.0] {
        if let Err(why) = session.game.rampart_at(on.0, on.1, rise) {
            println!("  no wall stairs at {on:?} rising {rise}: {why}");
        }
    }
    snap(&mut session, over.clone(), "stairs_tool");
    drive(&mut session, on, true, true);
    drive(&mut session, on, false, false);
    println!("  wall stairs marked out with the tool: {}", session.game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Rampart).count());
    snap(&mut session, Input { mx: over.mx + 160, ..over }, "stairs_site");
    (session.tool, session.menu) = (Tool::None, None);
}

/// A ring drawn over a picture, in world terms: its middle, its radius,
/// its colour and how many of the picture's pixels thick.
struct Ring {
    at: (f32, f32),
    r: f32,
    colour: [u8; 3],
    thick: usize,
}

/// `save_png`, with rings drawn over it at the picture's own pixels (not
/// the frame's): a ring 1 thick is one pixel of the PNG, however large the
/// frame was scaled. A ring thicker than 1 has a dark pixel outside it, to
/// show on any ground.
fn save_png_rings(frame: &Frame, cam: &Camera, rings: &[Ring], path: &Path, scale: usize) {
    let (w, h) = (frame.pw() * scale, frame.ph() * scale);
    let mut buf = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let p = frame.px[(y / scale) * frame.pw() + x / scale];
            buf[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&p);
        }
    }
    let (ox, oy) = cam.origin(frame.pw(), frame.ph());
    let z = cam.zoom as f32;
    let mut put = |x: i32, y: i32, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let i = (y as usize * w + x as usize) * 4;
            buf[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    };
    for ring in rings {
        let (cx, cy) = ((ring.at.0 - ox as f32) / z * scale as f32, (ring.at.1 - oy as f32) / z * scale as f32);
        let r = ring.r / z * scale as f32;
        let steps = (r * 8.0).max(64.0) as usize;
        if ring.thick > 1 {
            for k in 0..steps {
                let a = k as f32 / steps as f32 * std::f32::consts::TAU;
                put((cx + a.cos() * (r + ring.thick as f32 * 0.5 + 0.5)).floor() as i32, (cy + a.sin() * (r + ring.thick as f32 * 0.5 + 0.5)).floor() as i32, [20, 18, 16]);
            }
        }
        for t in 0..ring.thick {
            let rr = r - ring.thick as f32 * 0.5 + t as f32 + 0.5;
            for k in 0..steps {
                let a = k as f32 / steps as f32 * std::f32::consts::TAU;
                put((cx + a.cos() * rr).floor() as i32, (cy + a.sin() * rr).floor() as i32, ring.colour);
            }
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("create output directory");
    }
    image::save_buffer(path, &buf, w as u32, h as u32, image::ColorType::Rgba8).expect("write png");
    println!("wrote {}", path.display());
}

/// The middle of the fullest blast among the dead on the ground - of those
/// within CANNON_BLAST of one of them, the most - and how many are in it:
/// where a cannon tower's shell would land on them standing still.
fn densest(game: &Game) -> Option<((f32, f32), usize)> {
    let dead: Vec<(f32, f32)> = game.skeletons.iter().filter(|s| !s.kind.flies()).map(|s| (s.x, s.y)).collect();
    let within = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) < CANNON_BLAST * CANNON_BLAST;
    let heart = dead.iter().copied().max_by_key(|&p| dead.iter().filter(|&&q| within(p, q)).count())?;
    let group: Vec<(f32, f32)> = dead.iter().copied().filter(|&q| within(heart, q)).collect();
    let n = group.len() as f32;
    Some(((group.iter().map(|p| p.0).sum::<f32>() / n, group.iter().map(|p| p.1).sum::<f32>() / n), group.len()))
}

/// The blast's size, shown (the owner, 2026-11-30: "overlay on an
/// aproacing army the size of the explosion ... and one when then crawl the
/// wall ... one with the explosion and justa 1 pixel circkle showing the
/// effective explosion range"). A stone wall across the map with, on it, a
/// tower, a cannon tower and a ballista, staffed (`blast_towers`); 120
/// skeletons coming at it in close order, the blast (white) and its fire's
/// reach (orange) ringed where the densest of them are (`blast_army`); the
/// same at the wall, once they crowd it (`blast_wall`); then the cannon given
/// its shells, and its burst with a ring one pixel thin at CANNON_BLAST
/// (`blast_burst`), its fire half grown with the fire's reach ringed too
/// (`blast_fire`); and the three towers' reaches (`blast_reaches`). Prints
/// how many of the dead each ring holds.
fn blast_size(args: &Args) {
    use crate::sim::dead::{DeadKind, Skeleton};
    let white = [250, 250, 240];
    let orange = [255, 150, 40];
    // (Mountains down both sides, the wall sealed against them: no way
    // round, so the dead come to its face.)
    let mut world = World::blank(1024);
    for y in 0..1024usize {
        for x in (0..56usize).chain(968..1024) {
            world.ground[y * 1024 + x] = crate::world::G_MOUNTAIN;
        }
    }
    let mut game = Game::with_world(world, args.seed);
    (game.autonomy, game.locks_off, game.debug.instant_garrison) = (false, true, true);
    let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.5, y: 280.5, dx: 0.0, dy: 1.0 });
    let plan = game.plan_line(Kind::StoneWall, (64.0, 440.0), None, (960.0, 440.0), false);
    if let Err(why) = game.place_line(plan, true) {
        return println!("no wall: {why}");
    }
    let mut towers = Vec::new();
    for (kind, x) in [(Kind::Tower, 430.5), (Kind::CannonTower, 512.5), (Kind::Ballista, 594.5)] {
        let at = game.fit_tower(Pose { mirror: false, span: 0, kind, x, y: 446.5, dx: 1.0, dy: 0.0 });
        match game.place_built(at) {
            Ok(t) => {
                let _ = if kind == Kind::Tower { game.apply(crate::sim::Command::Crew(t, TOWER_ARCHERS as u8)) } else { game.apply(crate::sim::Command::Hire(t, if kind == Kind::Ballista { BALLISTA_CREW } else { CANNON_CREW } as u8, crate::sim::war::Arm::Bow)) };
                towers.push((kind, t, at));
            }
            Err(why) => return println!("no {}: {why}", kind.name()),
        }
    }
    for _ in 0..600 {
        game.tick();
    }
    let out = |name: &str| Path::new(&args.out).join(format!("{name}.png"));
    let mut renderer = Renderer::new();
    let cam = Camera { x: 512.0, y: 444.0, zoom: 1 };
    let mut frame = Frame::new(260, 70);
    renderer.render(&game, &cam, &mut frame, 0.0);
    save_png(&frame, &out("blast_towers"), 5);
    // (Nothing of the towers' to shoot with, till the pictures of the dead
    // coming are taken.)
    for k in 0..120u32 {
        game.skeletons.push(Skeleton::new(900 + k, 468.0 + (k % 12) as f32 * RAID_FILE, 700.0 + (k / 12) as f32 * RAID_RANK, DeadKind::Skeleton));
    }
    let rings = |at: (f32, f32), fire: bool, thick: usize| {
        let mut v = vec![Ring { at, r: CANNON_BLAST, colour: white, thick }];
        if fire {
            v.push(Ring { at, r: CANNON_FIRE, colour: orange, thick });
        }
        v
    };
    let count = |game: &Game, at: (f32, f32), r: f32| game.skeletons.iter().filter(|s| (s.x - at.0).hypot(s.y - at.1) < r).count();
    let mut frame = Frame::new(200, 130);
    // Coming on: their front 80 px out from the wall.
    for _ in 0..4000 {
        game.tick();
        if game.skeletons.iter().map(|s| s.y).fold(f32::MAX, f32::min) < 448.0 + 80.0 {
            break;
        }
    }
    if let Some((at, n)) = densest(&game) {
        let cam = Camera { x: at.0, y: at.1, zoom: 1 };
        renderer.render(&game, &cam, &mut frame, 0.0);
        save_png_rings(&frame, &cam, &rings(at, true, 2), &out("blast_army"), 5);
        println!("coming on: {n} in the densest blast, {} within the blast ring, {} within the fire's", count(&game, at, CANNON_BLAST), count(&game, at, CANNON_FIRE));
    }
    // At the wall: till most of them crowd its face.
    for _ in 0..6000 {
        game.tick();
        let at_wall = game.skeletons.iter().filter(|s| s.y < 448.0 + 24.0).count();
        if at_wall * 10 >= game.skeletons.len() * 7 {
            break;
        }
    }
    if let Some((at, n)) = densest(&game) {
        let cam = Camera { x: at.0, y: at.1 - 10.0, zoom: 1 };
        renderer.render(&game, &cam, &mut frame, 0.0);
        save_png_rings(&frame, &cam, &rings(at, true, 2), &out("blast_wall"), 5);
        println!("at the wall: {n} in the densest blast, {} within the blast ring, {} within the fire's", count(&game, at, CANNON_BLAST), count(&game, at, CANNON_FIRE));
    }
    // The cannon given its shells: its first burst, ringed one pixel thin.
    let cannon = towers.iter().find(|t| t.0 == Kind::CannonTower).map(|t| t.1).unwrap_or(0);
    game.put(cannon, Cargo::FireShells, CANNON_SHELLS);
    let mut frame = Frame::new(120, 80);
    for _ in 0..2000 {
        game.tick();
        let Some(b) = game.blasts.first().copied() else { continue };
        let age = game.clock.tick - b.tick;
        if age == 2 {
            let cam = Camera { x: b.x, y: b.y, zoom: 1 };
            renderer.render(&game, &cam, &mut frame, 0.0);
            save_png_rings(&frame, &cam, &rings((b.x, b.y), false, 1), &out("blast_burst"), 6);
        }
        if age == CANNON_FIRE_TICKS / 2 {
            let cam = Camera { x: b.x, y: b.y, zoom: 1 };
            renderer.render(&game, &cam, &mut frame, 0.0);
            save_png_rings(&frame, &cam, &rings((b.x, b.y), true, 1), &out("blast_fire"), 6);
            println!("the burst at ({:.0}, {:.0}), {} of the dead within its ring", b.x, b.y, count(&game, (b.x, b.y), CANNON_BLAST));
            break;
        }
    }
    // The towers' reaches, each in its colour.
    let mut frame = Frame::new(420, 380);
    let cam = Camera { x: 512.0, y: 440.0, zoom: 2 };
    renderer.render(&game, &cam, &mut frame, 0.0);
    let reach: Vec<Ring> = towers.iter().map(|&(kind, _, at)| match kind {
        Kind::Tower => Ring { at: (at.x, at.y), r: BOW_RANGE * TOWER_REACH, colour: [120, 220, 120], thick: 2 },
        Kind::Ballista => Ring { at: (at.x, at.y), r: BALLISTA_RANGE, colour: [110, 170, 255], thick: 2 },
        _ => Ring { at: (at.x, at.y), r: CANNON_RANGE, colour: orange, thick: 2 },
    }).collect();
    save_png_rings(&frame, &cam, &reach, &out("blast_reaches"), 2);
}

/// One of every building, at several angles, on open ground: to see that each
/// can be told apart and that roofs are lit from one side whatever way they turn.
fn gallery(args: &Args) {
    // (1536 across since 2026-12-01: the magic buildings to the east of
    // the rest, `gallery_magic`.)
    let mut world = World::blank(1536);
    // A field each of rock, coal and iron for the mines.
    // (And rock for a sulphur mine, whose pit has no ground of its own.)
    // (And a crystal mine's, the same, east of the black powder buildings:
    // `config::MAGIC`.)
    let mines = [(Kind::Mine, 120.5, G_ROCK), (Kind::CoalMine, 300.5, G_COAL), (Kind::IronMine, 480.5, G_IRON), (Kind::SulphurMine, 660.5, crate::world::ORE_SULPHUR), (Kind::CrystalMine, 1310.5, crate::world::ORE_CRYSTAL)];
    for (_, x0, ground) in mines {
        for y in 1030..1260 {
            for x in x0 as usize - 75..x0 as usize + 75 {
                world.ground[y * world.size + x] = if ground >= crate::world::ORE_SULPHUR { G_ROCK } else { ground };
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
    let kinds = [Kind::House, Kind::FirePit, Kind::Woodcutter, Kind::Forager, Kind::Hunter, Kind::HayCutter, Kind::PigFarm, Kind::PavingYard];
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
                    // Fill half the storage slots, then all four, to see the
                    // blocks; and give it a fed pair of horses.
                    if let Some(b) = game.buildings[idx as usize].as_mut() {
                        b.stored = SLOT_UNITS * MINE_YARD_SLOTS / 2 * (k as u8 + 1);
                        (b.horsed, b.horses, b.yard_clear) = (true, (HORSES_PER_MINE + MINE_CART_HORSES) as u8, true);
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
    // The market, stable, well and storage yard facing south and turned, and a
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
    for (kind, x) in [(Kind::Market, 70.5), (Kind::Stable, 190.5), (Kind::StorageYard, 392.5)] {
        for (y, degrees) in [(350.5, 90.0f32), (480.5, 30.0)] {
            let (s, c) = degrees.to_radians().sin_cos();
            if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: c, dy: s }) {
                println!("  could not place {}: {e}", kind.name());
            }
        }
    }
    if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Dock, x: 470.5, y: 395.5, dx: 0.0, dy: 1.0 }) {
        println!("  could not place FISHERY: {e}");
    }
    // A farm, a warehouse, an alehouse and the workshops (the carpenter last), facing south and turned.
    let big = [(Kind::Farm, 220.5), (Kind::Warehouse, 350.5), (Kind::Alehouse, 510.5), (Kind::Mill, 640.5), (Kind::Bakery, 730.5), (Kind::Smithy, 820.5), (Kind::Brewery, 920.5), (Kind::Carpenter, 1030.5)];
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
    // The black powder buildings (`config::BLACK_POWDER`), facing south and
    // turned: the powder maker, the cannon maker with two cannons cast, the
    // bomb forge, and the explosive storage half full.
    for (kind, x) in [(Kind::PowderMaker, 830.5), (Kind::CannonMaker, 935.5), (Kind::BombForge, 1040.5), (Kind::ExplosiveStorage, 1130.5)] {
        for (y, degrees) in [(1090.5, 90.0f32), (1205.5, 20.0)] {
            let (s, c) = degrees.to_radians().sin_cos();
            match game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: c, dy: s }) {
                Ok(i) if kind == Kind::CannonMaker => game.buildings[i as usize].as_mut().unwrap().stored = 2,
                Ok(i) if kind == Kind::ExplosiveStorage => {
                    game.put(i, Cargo::FireShells, EXPLOSIVE_SHELLS / 2);
                    game.put(i, Cargo::Powder, EXPLOSIVE_POWDER / 2);
                }
                Ok(_) => {}
                Err(e) => println!("  could not place {}: {e}", kind.name()),
            }
        }
    }
    // The magic buildings (`config::MAGIC`) beside the crystal mine,
    // facing south and turned.
    for (kind, x) in [(Kind::StoneCircle, 1460.5), (Kind::MageTower, 1400.5), (Kind::ThunderMortar, 1490.5)] {
        let rows: &[(f32, f32)] = match kind {
            Kind::MageTower => &[(1030.5, 90.0), (1205.5, 20.0)],
            Kind::ThunderMortar => &[(1035.5, 90.0)],
            _ => &[(1090.5, 90.0), (1205.5, 20.0)],
        };
        for &(y, degrees) in rows {
            let (s, c) = degrees.to_radians().sin_cos();
            if let Err(e) = game.place_built(Pose { mirror: false, span: 0, kind, x, y, dx: c, dy: s }) {
                println!("  could not place {}: {e}", kind.name());
            }
        }
    }
    // Something in store, for the storage yards' piles to show.
    let yards: Vec<u16> = (0..game.buildings.len() as u16).filter(|&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == Kind::StorageYard)).collect();
    for (cargo, share) in [(Cargo::Wood, 0.75), (Cargo::Stone, 0.5), (Cargo::Coal, 0.33), (Cargo::IronOre, 0.25)] {
        for &y in &yards {
            game.put(y, cargo, (Kind::StorageYard.store_room(cargo as usize) as f32 * share) as u32);
        }
    }
    for (name, x, y) in [("gallery_top", 268.0, 135.0)] {
        let mut frame = Frame::new(536, 270);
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
    for (name, w, h, x, y, scale) in [("gallery_people", 260, 135, 120.0, 640.0, 6), ("gallery_poses", 260, 72, 600.0, 600.0, 7)] {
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
    let big_shots = [("gallery_big", 600, 300.0, 885.0), ("gallery_workshops", 600, 835.0, 885.0), ("gallery_small", 640, 320.0, 410.0), ("gallery_mines", 660, 390.0, 1145.0), ("gallery_black_powder", 420, 985.0, 1145.0), ("gallery_magic", 300, 1390.0, 1145.0)];
    for (name, w, x, y) in big_shots {
        let mut frame = Frame::new(w, 270);
        renderer.render(&game, &Camera { x, y, zoom: 1 }, &mut frame, 0.0);
        save_png(&frame, &Path::new(&args.out).join(format!("{name}.png")), 3);
    }
    // The mushroom farm (2026-12-02), facing south and turned: its log stack
    // full and baskets of forage picked, close up.
    for (x, degrees) in [(300.5, 90.0f32), (400.5, 20.0)] {
        let (s, c) = degrees.to_radians().sin_cos();
        match game.place_built(Pose { mirror: false, span: 0, kind: Kind::MushroomFarm, x, y: 700.5, dx: c, dy: s }) {
            Ok(i) => {
                let b = game.buildings[i as usize].as_mut().unwrap();
                (b.input, b.stored) = (10, 12);
            }
            Err(e) => println!("  could not place {}: {e}", Kind::MushroomFarm.name()),
        }
    }
    let mut frame = Frame::new(200, 70);
    renderer.render(&game, &Camera { x: 355.0, y: 700.0, zoom: 1 }, &mut frame, 0.0);
    save_png(&frame, &Path::new(&args.out).join("gallery_mushroom_farm.png"), 6);
    // The mason's (2026-12-03), facing south and turned: its yard full and
    // its horse carts home, close up.
    for (x, degrees) in [(540.5, 90.0f32), (640.5, 20.0)] {
        let (s, c) = degrees.to_radians().sin_cos();
        match game.place_built(Pose { mirror: false, span: 0, kind: Kind::Mason, x, y: 700.5, dx: c, dy: s }) {
            Ok(i) => {
                let b = game.buildings[i as usize].as_mut().unwrap();
                b.horses = MASON_HORSES as u8;
                for (c, keep) in MASON_STORE {
                    b.goods[c as usize] = keep;
                }
            }
            Err(e) => println!("  could not place {}: {e}", Kind::Mason.name()),
        }
    }
    let mut frame = Frame::new(220, 90);
    renderer.render(&game, &Camera { x: 600.0, y: 700.0, zoom: 1 }, &mut frame, 0.0);
    save_png(&frame, &Path::new(&args.out).join("gallery_mason.png"), 6);
    // At night: lit roof windows and doors.
    game.clock.tick = DAY_TICKS as u64 * 93 / 100;
    let mut frame = Frame::new(240, 70);
    renderer.render(&game, &Camera { x: 120.0, y: 605.0, zoom: 1 }, &mut frame, 0.0);
    save_png(&frame, &Path::new(&args.out).join("gallery_homes_night.png"), 6);
    // (And the magic buildings: the runes glow red by night.)
    for (name, w, x, y) in big_shots[..3].iter().chain(&big_shots[5..]) {
        let mut frame = Frame::new(*w, 270);
        renderer.render(&game, &Camera { x: *x, y: *y, zoom: 1 }, &mut frame, 0.0);
        save_png(&frame, &Path::new(&args.out).join(format!("{name}_night.png")), 3);
    }
}

/// The peaceful town (the owner, 2026-11-29: "a save file from a world that
/// has been peaceful for 2 years. so have something built out to start
/// with"): the town hall where a new game starts and a town planner by it,
/// no raids and nobody playing - what stands is what the villagers marked
/// and built themselves. Run to the dawn `--ticks` on (two years by
/// default) and written to `--out` as `peaceful.fd`, the file the LOAD list
/// offers as the peaceful town once it lies in the save folder
/// (`save::Slot::Peaceful`): the dead stay away from it till they are
/// switched on, or a wave is spawned (F8, `ui::tools`). Pictures of the
/// town beside it.
fn peaceful(mut game: Game, renderer: &mut Renderer, args: &Args) {
    game.raids = false;
    let (sx, sy) = game.world.start();
    if let Err(why) = game.apply(crate::sim::Command::Place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: sx, y: sy, dx: 0.0, dy: 1.0 })) {
        return println!("no room for the town hall at the start: {why}");
    }
    game.plan_by_hall();
    let total = if args.ticks == 0 { 2 * YEAR_TICKS as u64 } else { args.ticks };
    let (from, t0) = (game.clock.tick, Instant::now());
    let mut day = game.clock.day();
    while game.clock.tick - from < total {
        game.tick();
        if game.clock.day() != day {
            day = game.clock.day();
            if day.is_multiple_of(4) {
                let built = game.buildings.iter().flatten().filter(|b| b.built).count();
                println!(
                    "day {day:>3} Y{} {:<6}  {:>5} people ({} grown at work or free)  {built} buildings, {} sites  food {} wood {} stone {}  ({:.2} ms/tick)",
                    game.clock.year() + 1,
                    SEASON_NAMES[game.clock.season()],
                    game.npcs.len(),
                    game.villagers(),
                    game.sites.len(),
                    game.edible_count(),
                    game.count(Cargo::Wood),
                    game.count(Cargo::Stone),
                    t0.elapsed().as_secs_f64() * 1000.0 / (game.clock.tick - from) as f64
                );
            }
        }
    }
    let (hx, hy) = game.centre();
    let _ = std::fs::create_dir_all(&args.out);
    for (zoom, name) in [(1, "peaceful"), (4, "peaceful_z4"), (16, "peaceful_z16")] {
        shot(&game, renderer, hx, hy, zoom, name, &args.out);
    }
    let session = Session::with_game(game, Camera { x: hx, y: hy, zoom: 1 });
    let path = Path::new(&args.out).join("peaceful.fd");
    match std::fs::write(&path, crate::save::encode(&session)) {
        Ok(()) => println!("{}: {} people, {} buildings, written in {:.0} s", path.display(), session.game.npcs.len(), session.game.buildings.iter().flatten().filter(|b| b.built).count(), t0.elapsed().as_secs_f64()),
        Err(e) => println!("could not write {}: {e}", path.display()),
    }
}

/// The debug tools' window (F8, `ui::tools`) in pictures, over the save in
/// AF_SAVE - or, with none, a village two days old: COMMANDS with instant
/// build just switched on; a garrison and a wall placed so, and a company
/// raised with instant garrison coming out of its door; ENEMIES with a
/// figure of the player's own wave being typed, and after that wave was
/// spawned in the east; and the wave where it rose.
fn tools_shots(args: &Args) {
    use crate::sim::Command;
    use crate::ui::sounds::SoundList;
    use crate::ui::tools::{Tab, ToolHit, Tools};
    let mut session = match std::env::var_os("AF_SAVE") {
        Some(_) => match load_save() {
            Ok(s) => s,
            Err(e) => return println!("cannot load the save: {e}"),
        },
        None => {
            let mut s = Session::new(args.size, args.seed);
            let c = args.size as f32 / 2.0;
            build_village(&mut s.game, c, c);
            for _ in 0..2 * DAY_TICKS {
                s.game.tick();
            }
            (s.cam.x, s.cam.y) = (c, c);
            s
        }
    };
    while session.game.dead_far.is_none() {
        session.game.tick();
    }
    let (fw, fh) = (480, 270);
    let (mut frame, mut ui) = (Frame::new(fw as usize, fh as usize), Frame::layer(fw as usize, fh as usize, UI_DETAIL));
    let mut tools = Tools::new(SoundList::new(Vec::new()));
    tools.open = true;
    let out = args.out.clone();
    let mut go = |session: &mut Session, tools: &mut Tools, input: Input, name: Option<&str>| {
        let input = tools.take(&input, &mut session.game, fw, fh, 200.0);
        session.frame(&input, 0.0, &mut frame, &mut ui);
        tools.draw(&mut ui, &session.game, input.mx, input.my, 200.0);
        if let Some(name) = name {
            save_png(&under(&frame, &ui), &Path::new(&out).join(format!("{name}.png")), 1);
        }
    };
    let press = |tools: &Tools, hit: ToolHit| {
        let (mx, my) = tools.spot(fw, fh, hit).expect("the part is on the window");
        Input { mx, my, left_pressed: true, left_down: true, world_mouse: Some((-1000, -1000)), ..Default::default() }
    };
    let away = Input { mx: 30, my: 200, world_mouse: Some((-1000, -1000)), ..Default::default() };
    // STATS, the tab it opens on: the window's figures as a 1920 x 1080
    // screen at 1x would give them.
    tools.figures = crate::ui::tools::Figures { zoom: 1.0, frame: (1920, 1080), screen: (1920, 1080), dpi: 1.0, frame_ms: 16.7, ticked_ms: 2.1, drawn_ms: 6.3, painting_ms: Some(4.2), speed: Some(1), at: (session.cam.x, session.cam.y) };
    go(&mut session, &mut tools, away.clone(), Some("tools_stats"));
    let input = press(&tools, ToolHit::Tab(Tab::Commands));
    go(&mut session, &mut tools, input, None);
    let input = press(&tools, ToolHit::Switch(0));
    go(&mut session, &mut tools, input, None);
    let input = press(&tools, ToolHit::Switch(1));
    go(&mut session, &mut tools, input, Some("tools_commands"));
    // A garrison and a wall, placed: standing at once; a company raised: there at once.
    let (hx, hy) = session.game.hall.and_then(|h| session.game.buildings[h as usize].as_ref()).map_or((0.0, 0.0), |b| (b.pose.x, b.pose.y));
    session.game.locks_off = true;
    let spot = [(0.0, 120.0), (120.0, 0.0), (-120.0, 0.0), (0.0, -120.0), (150.0, 150.0), (-150.0, 150.0)].into_iter().find(|&(dx, dy)| session.game.apply(Command::Place(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: hx + dx, y: hy + dy, dx: 0.0, dy: 1.0 })).is_ok());
    let garrison = (0..session.game.buildings.len() as u16).find(|&i| session.game.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == Kind::Garrison && b.built));
    match (spot, garrison) {
        (Some((dx, dy)), Some(g)) => {
            let wall = session.game.apply(Command::PlaceLine(Kind::StoneWall, (hx + dx - 90.0, hy + dy + 70.0), None, (hx + dx + 90.0, hy + dy + 70.0), false));
            let hired = session.game.apply(Command::Hire(g, 20, crate::sim::war::Arm::Sword));
            println!("instant build: a garrison at ({:.0}, {:.0}) from the hall, the wall {wall:?}; instant garrison: {hired:?}, {} soldiers", dx, dy, session.game.soldiers.len());
            for (ticks, name) in [(0, "tools_instant"), (120, "tools_instant_out"), (500, "tools_instant_met")] {
                for _ in 0..ticks {
                    session.game.tick();
                }
                shot(&session.game, &mut session.renderer, hx + dx, hy + dy + 30.0, 1, name, &args.out);
            }
        }
        _ => println!("no room for a garrison by the hall"),
    }
    // ENEMIES: a figure typed, a side picked, the wave spawned.
    let input = press(&tools, ToolHit::Tab(Tab::Enemies));
    go(&mut session, &mut tools, input, None);
    let input = press(&tools, ToolHit::Figure(2));
    go(&mut session, &mut tools, input, None);
    go(&mut session, &mut tools, Input { typed: vec!['1', '2'], ..away.clone() }, Some("tools_enemies_typing"));
    let input = press(&tools, ToolHit::Side(crate::sim::debug::Side::East));
    go(&mut session, &mut tools, input, None);
    let input = press(&tools, ToolHit::Own);
    go(&mut session, &mut tools, input, None);
    go(&mut session, &mut tools, away.clone(), Some("tools_enemies"));
    println!("{}; {} of the dead on the map, from {:?}", tools.note, session.game.skeletons.len(), session.game.raid_from);
    if let Some((x, y)) = session.game.raid_from {
        shot(&session.game, &mut session.renderer, x - 60.0, y, 1, "tools_wave", &args.out);
        for _ in 0..600 {
            session.game.tick();
        }
        let n = session.game.skeletons.len().max(1) as f32;
        let (mx, my) = session.game.skeletons.iter().fold((0.0, 0.0), |(x, y), s| (x + s.x / n, y + s.y / n));
        shot(&session.game, &mut session.renderer, mx, my, 1, "tools_wave_on", &args.out);
    }
    // And the list's second page, the mouse on a wave's button.
    let input = press(&tools, ToolHit::Page(1));
    go(&mut session, &mut tools, input, Some("tools_enemies_page"));
}

/// A new game as it starts, and explored (the owner, 2026-12-04): the town
/// hall with its four militia, close up and from afar; the hall's window, on
/// its plan and on its army; and after the militia's walk out west.
fn explore(args: &Args) {
    use crate::sim::{Command, Setup};
    let mut s = crate::ui::Session::new_game(&Setup::plain(args.size, args.seed));
    let still = Input { mx: -1000, my: -1000, world_mouse: Some((-1000, -1000)), ..Default::default() };
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    let mut shot = |s: &mut crate::ui::Session, name: &str, zoom: i32| {
        s.cam.zoom = zoom;
        s.frame(&still, 0.0, &mut world, &mut ui);
        save_png(&under(&world, &ui), &Path::new(&args.out).join(format!("{name}.png")), 1);
    };
    let home = (s.cam.x, s.cam.y);
    (0..300).for_each(|_| s.game.tick());
    shot(&mut s, "start", 1);
    shot(&mut s, "start_far", 4);
    let hall = s.game.hall.unwrap_or_default();
    s.pinned = Some(hall);
    shot(&mut s, "hall_plan", 1);
    s.store_tab = vec![hall];
    shot(&mut s, "hall_army", 1);
    (s.pinned, s.store_tab) = (None, Vec::new());
    let company = s.game.companies[0].id;
    println!("sent west: {:?}", s.game.apply(Command::Move(company, (home.0 - 640.0, home.1))));
    for at in [(home.0 - 200.0, home.1 + 60.0), (home.0 - 60.0, home.1 + 60.0)] {
        let _ = s.game.apply(Command::Then(company, at));
    }
    let _ = s.game.apply(Command::Patrol(company));
    s.picked = vec![company];
    shot(&mut s, "way", 1);
    s.picked.clear();
    (0..3000).for_each(|_| s.game.tick());
    shot(&mut s, "explored", 4);
    // Struck out of the view: a notice, and its place ringed on the minimap.
    let now = s.game.clock.tick;
    s.game.companies.iter_mut().filter(|c| c.id == company).for_each(|c| c.struck = now);
    s.cam.x = home.0 + 900.0;
    shot(&mut s, "attacked", 1);
    // A summoner camp in the fog (danger-plan.md): its ring and lights,
    // and on the minimap its plate.
    if let Some(at) = s.game.lairs.iter().find(|l| l.summoner).map(|l| l.at) {
        (s.cam.x, s.cam.y) = at;
        shot(&mut s, "summoner", 1);
        shot(&mut s, "summoner_far", 4);
    }
}

/// How a wave meets a wall, measured (`dokumentation/horde-plan.md`): on
/// flat open ground a town hall inside a closed square of stone wall 640 px
/// a side - a gatehouse in the middle of its east side unless `AF_GATE=0`,
/// `AF_BOWS` bowmen up on the middle of that side - and `AF_DEAD` skeletons
/// (300) with `AF_GIANTS` giants risen at the east edge, 670 px out. Every
/// 100 ticks it prints how many of the dead are at the wall (within 12 px of
/// its outer face, or on it), how much of the east face they cover (the
/// share of its forty 16 px stretches with one of them at it) and of the
/// whole ring, how many are within 48 px of the gate, how many are up on
/// the wall or inside it - and at the end when the first came to the wall,
/// when half and nine in ten of them had, and the tick's cost. Pictures of
/// the east face as the first arrive, and 300, 900 and 2,400 ticks on.
///
/// With `AF_SIDE=1` the wall is the middle half of that east side alone,
/// 320 px of it, before a town three times as broad: two rows of houses
/// 960 px from end to end. It then also prints how many of the dead went
/// over the wall and how many passed it by on their way to the town (the
/// owner, 2026-11-29: "if there is a straight line to town, enemies should
/// not go out of their way to hit it"). (The wave rises 670 px out: it has
/// the time to spread to some 630 px across, no more.) With `AF_BREACH=1` a section of the ring's east side
/// 160 px north of its middle is knocked down as the first come to the
/// wall, and it prints how many went through the gap. `AF_SWORDS=n` sends
/// swordsmen up on the east side as `AF_BOWS` does bowmen (100 px north of
/// its middle); with either it prints the most of the dead at the wall
/// within 96 px of their post and of the spot as far south of the middle
/// (the dead's slight pull toward the soldiers).
/// A field battle (the owner, 2026-12-01: "swordsmen tear thru the enemy
/// like paper"): `AF_MEN` soldiers (60) of an instant company - armed,
/// armoured and drilled, as the debug tools raise them; `AF_RAW=1` without
/// the armour and the drill - swordsmen of a garrison, or the town
/// hall's militia with `AF_ARM=militia`, formed up in the open 160 px east of
/// a town hall, and a wave of `AF_DEAD` skeletons (200), `AF_GIANTS` giants
/// (4) and `AF_CROWS` crows (0) risen at the east edge coming on them.
/// `AF_ORDER=hold` or `attack` (guard), `AF_RANK` how many across (10),
/// `AF_LATE` the order to attack given with the dead that many px off.
/// `AF_SHOTS=1`: pictures of the fight, 2 and 6 s into it.
/// Every 200 ticks a line; at the end who is left and how long it took.
/// A supply cart (`sim::supply`, 2026-12-16): ten bowmen formed up on hold
/// 400 px east of a town, their quivers at 10 of 60; a hauler takes a horse
/// cart of arrows out to them (`supply_out`), it stands behind their line
/// while they come for arrows (`supply_parked`), and it goes back
/// (`supply_back`).
fn supply_cart(args: &Args) {
    use crate::sim::supply::Leg;
    use crate::sim::war::{Arm, Order};
    use crate::sim::Command;
    let mut game = Game::with_world(World::blank(2048), args.seed);
    (game.autonomy, game.locks_off, game.camping, game.raids) = (false, true, false, false);
    let at = |kind: Kind, x: f32, y: f32, dx: f32, dy: f32| Pose { mirror: false, span: 0, kind, x: x + 0.5, y: y + 0.5, dx, dy };
    let _ = game.place_built(at(Kind::TownHall, 1000.0, 1024.0, 0.0, 1.0));
    for y in [900.0, 930.0, 1120.0, 1150.0] {
        let _ = game.place_built(at(Kind::House, 900.0, y, 1.0, 0.0));
    }
    let (Ok(center), Ok(store)) = (game.place_built(at(Kind::Logistics, 1000.0, 1160.0, 0.0, -1.0)), game.place_built(at(Kind::ArrowSupply, 1080.0, 1024.0, -1.0, 0.0))) else { return };
    game.add_settlers(8);
    game.set_stock(Cargo::Food, 2_000);
    game.set_stock(Cargo::Hay, 80);
    game.put(center, Cargo::HorseCarts, 2);
    if let Some(b) = game.buildings[center as usize].as_mut() {
        b.horses = 2;
    }
    game.debug.instant_garrison = true;
    let Ok(g) = game.place_built(at(Kind::Garrison, 960.0, 960.0, 0.0, 1.0)) else { return };
    if game.apply(Command::Hire(g, 10, Arm::Bow)).is_err() {
        return;
    }
    let c = game.companies[0].id;
    let _ = game.apply(Command::Order(c, Order::Hold));
    let _ = game.apply(Command::Form(c, (1480.0, 1024.0), (1.0, 0.0), 5));
    for _ in 0..DAY_TICKS {
        game.tick();
    }
    game.put(store, Cargo::Arrows, 40);
    for s in game.soldiers.iter_mut().filter(|s| s.company == c) {
        (s.arrows, s.iron_arrows) = (10, 10);
    }
    let mut renderer = Renderer::new();
    let mut shots = vec!["supply_out", "supply_parked", "supply_back"].into_iter().peekable();
    let (mut parked_for, mut driver) = (0, None);
    for _ in 0..DAY_TICKS {
        game.tick();
        let leg = game.supply_cart_of(c).and_then(|n| n.supply.map(|s| (s.leg, n.x, n.y)));
        driver = driver.or(game.supply_cart_of(c).map(|n| n.id));
        let home = driver.and_then(|id| game.npcs.iter().find(|n| n.id == id)).map(|n| (n.x, n.y));
        let due = match (shots.peek().copied(), leg) {
            (Some("supply_out"), Some((Leg::Out, x, _))) if x > 1200.0 => true,
            (Some("supply_parked"), Some((Leg::Parked, ..))) => {
                parked_for += 1;
                parked_for == 25
            }
            (Some("supply_back"), None) => home.is_some_and(|(x, _)| x < 1380.0),
            _ => false,
        };
        if due {
            let (x, y) = leg.map(|(_, x, y)| (x, y)).or(home).unwrap_or((1300.0, 1024.0));
            let name = shots.next().unwrap_or_default();
            shot(&game, &mut renderer, x.max(1300.0), y, 1, name, &args.out);
            println!("{name}: tick {}, quivers {}", game.clock.tick, game.soldiers.iter().map(|s| s.arrows as u32).sum::<u32>());
        }
        if shots.peek().is_none() {
            break;
        }
    }
}

fn swords(args: &Args) {
    use crate::sim::Command;
    use crate::sim::dead::{DeadKind, RaidMix};
    use crate::sim::debug::Side;
    use crate::sim::war::{Arm, Order};
    let env = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (men, dead, giants, crows, raw) = (env("AF_MEN", 60), env("AF_DEAD", 200), env("AF_GIANTS", 4), env("AF_CROWS", 0), env("AF_RAW", 0) != 0);
    let militia = std::env::var("AF_ARM").is_ok_and(|a| a == "militia");
    // (AF_ARM=raider: raiders, the charge.)
    let raider = std::env::var("AF_ARM").is_ok_and(|a| a == "raider");
    let (arm, name) = if militia { (Arm::Militia, "militia") } else if raider { (Arm::Raider, "raiders") } else { (Arm::Sword, "swordsmen") };
    let size = 2048;
    let mut game = Game::with_world(World::blank(size), args.seed);
    (game.autonomy, game.locks_off) = (false, true);
    let c = size as f32 / 2.0;
    let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c + 0.5, y: c + 0.5, dx: 0.0, dy: 1.0 });
    game.debug.instant_garrison = true;
    let g = if militia { hall } else { game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: c - 80.5, y: c + 100.5, dx: 0.0, dy: -1.0 }) };
    match g.and_then(|g| game.apply(Command::Hire(g, men.min(GARRISON_SIZE) as u8, arm))) {
        Ok(()) => {
            let company = game.companies.last().map_or(0, |co| co.id);
            let _ = game.apply(Command::Form(company, (c + 160.0, c), (1.0, 0.0), env("AF_RANK", COMPANY_RANK as u32) as u8));
        }
        Err(why) => return println!("no {name}: {why}"),
    }
    if raw {
        for s in game.soldiers.iter_mut() {
            (s.armour, s.shield, s.trained, s.barding) = (0, false, 0.0, false);
        }
    }
    // (Under its order once it stands there; AF_LATE: attacking only with
    // the dead that near it.)
    let order = match std::env::var("AF_ORDER").as_deref() {
        Ok("hold") => Order::Hold,
        Ok("attack") => Order::Attack,
        _ => Order::Guard,
    };
    let (company, mut late) = (game.companies.last().map_or(0, |co| co.id), env("AF_LATE", 0) as f32);
    let raised = game.soldiers.len();
    let toughness = game.soldiers.first().map_or(0, |s| s.toughness());
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    if order != Order::Guard {
        for _ in 0..600 {
            game.tick();
        }
        let _ = game.apply(Command::Order(company, order));
    }
    let mut mix = [0u32; 7];
    (mix[0], mix[2], mix[4]) = (dead, giants, crows);
    if let Err(why) = game.spawn_wave(RaidMix::of(mix), Side::East) {
        return println!("no wave: {why}");
    }
    println!("{raised} {name} (fell to {toughness} blows{}) against {dead} skeletons, {giants} giants, {crows} crows", if raw { ", no armour, no drill" } else { ", armoured, drilled" });
    let left = |game: &Game, kind: DeadKind| game.skeletons.iter().filter(|s| s.kind == kind).count();
    let (start, (killed0, slain0)) = (game.clock.tick, (game.killed, game.slain));
    let mut first = None;
    println!("  tick   soldiers  skeletons  giants (hp)  crows");
    let most = if args.ticks > 0 { args.ticks } else { 12_000 };
    while game.clock.tick - start < most {
        game.tick();
        let tick = game.clock.tick - start;
        if late > 0.0 && game.company(company).is_some_and(|co| game.skeletons.iter().any(|d| (d.x - co.anchor.0).hypot(d.y - co.anchor.1) < late)) {
            let _ = game.apply(Command::Order(company, Order::Attack));
            late = 0.0;
        }
        if first.is_none() && game.soldiers.iter().any(|s| game.skeletons.iter().any(|d| !d.kind.flies() && (d.x - s.x).hypot(d.y - s.y) < 8.0)) {
            first = Some(tick);
        }
        if env("AF_SHOTS", 0) > 0 && first.is_some_and(|f| [40, 120].contains(&(tick - f))) {
            let at = game.company(company).map_or((c, c), |co| co.anchor);
            let mut session = Session::with_game(game, Camera { x: at.0, y: at.1, zoom: 1 });
            let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
            session.frame(&Input { mx: 400, my: 250, ..Default::default() }, 0.0, &mut world, &mut ui);
            save_png(&under(&world, &ui), &Path::new(&args.out).join(format!("swords_{}.png", tick - first.unwrap_or(tick))), 1);
            game = session.game;
        }
        let ground = game.skeletons.iter().filter(|s| !s.kind.flies()).count();
        if tick.is_multiple_of(200) || ground == 0 || game.soldiers.is_empty() {
            let hp: u32 = game.skeletons.iter().filter(|s| s.giant()).map(|s| s.hp as u32).sum();
            println!("{tick:>6}  {:>9}  {:>9}  {:>6} ({hp:>3})  {:>5}", game.soldiers.len(), left(&game, DeadKind::Skeleton), left(&game, DeadKind::Giant), left(&game, DeadKind::Crow));
        }
        if ground == 0 || game.soldiers.is_empty() {
            break;
        }
    }
    let tick = game.clock.tick - start;
    let from = first.unwrap_or(tick);
    println!(
        "after {tick} ticks ({} s of fighting from first contact at tick {from}): {} of {raised} {name} stand; skeletons {} of {dead} left, giants {} of {giants}, crows {} of {crows}; {} villagers killed, {} of the dead slain",
        (tick - from) / TICKS_PER_SEC as u64,
        game.soldiers.len(),
        left(&game, DeadKind::Skeleton),
        left(&game, DeadKind::Giant),
        left(&game, DeadKind::Crow),
        game.killed - killed0,
        game.slain - slain0
    );
}

/// Wall stairs along every wall of the game, about one to every 96 px: a
/// wall is laid with none (since 2026-12-07), and a scenario has no player
/// to set them.
fn wall_stairs(game: &mut Game) {
    let walls: Vec<u16> = game.lines.iter().enumerate().filter(|(_, l)| l.as_ref().is_some_and(|l| l.kind.wall_line())).map(|(i, _)| i as u16).collect();
    for l in walls {
        game.stairs_along(l, 96.0);
    }
}

fn assault(args: &Args) {
    use crate::sim::dead::RaidMix;
    use crate::sim::debug::Side;
    use crate::sim::Command;
    let env = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (dead, giants, gate, bows) = (env("AF_DEAD", 300), env("AF_GIANTS", 0), env("AF_GATE", 1) != 0, env("AF_BOWS", 0));
    let (side, breach) = (env("AF_SIDE", 0) != 0, env("AF_BREACH", 0) != 0);
    let swords = env("AF_SWORDS", 0);
    let size = 2048;
    let mut game = Game::with_world(World::blank(size), args.seed);
    (game.autonomy, game.locks_off) = (false, true);
    let (c, r) = (size as f32 / 2.0, 320.0);
    let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c + 0.5, y: c + 0.5, dx: 0.0, dy: 1.0 });
    (game.debug.instant_build, game.debug.instant_garrison) = (true, true);
    let corners = [(c - r, c - r), (c + r, c - r), (c + r, c + r), (c - r, c + r)];
    // (The length of the east side's wall either way of its middle.)
    let half = if side { r / 2.0 } else { r };
    for k in if side { 1..2 } else { 0..4 } {
        let (a, b) = if side { ((c + r, c - half), (c + r, c + half)) } else { (corners[k], corners[(k + 1) % 4]) };
        if let Err(why) = game.apply(Command::PlaceLine(Kind::StoneWall, a, None, b, false)) {
            return println!("the wall's side {k} could not be laid: {why}");
        }
    }
    wall_stairs(&mut game);
    if side {
        for k in 0..13 {
            for x in [c - 60.5, c + 60.5] {
                let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x, y: c - 480.0 + 80.0 * k as f32 + 0.5, dx: 1.0, dy: 0.0 });
            }
        }
    }
    if gate && !side && let Err(why) = game.apply(Command::CutGate(c + r, c)) {
        return println!("no gatehouse could be cut: {why}");
    }
    // The traps: `AF_STAKES=1` stakes along every wall, `AF_MINES` powder
    // mines in a row 100 px out from the east side.
    if env("AF_STAKES", 0) != 0 {
        for wall in 0..game.lines.len() as u16 {
            let _ = game.apply(Command::Along(Kind::Stakes, wall));
        }
    }
    let mines = env("AF_MINES", 0);
    for k in 0..mines {
        let y = c - half + (k as f32 + 0.5) * 2.0 * half / mines as f32;
        let _ = game.place_built(Pose { mirror: false, span: 0, kind: Kind::PowderMine, x: c + r + 100.5, y, dx: 1.0, dy: 0.0 });
    }
    if bows + swords > 0 {
        let arm = if bows > 0 { crate::sim::war::Arm::Bow } else { crate::sim::war::Arm::Sword };
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: c + 150.0, y: c + 120.5, dx: 0.0, dy: -1.0 });
        match g.and_then(|g| game.apply(Command::Hire(g, (bows + swords).min(60) as u8, arm))) {
            Ok(()) => {
                let company = game.companies.last().map_or(0, |co| co.id);
                let up = game.apply(Command::Move(company, (c + r, c - 100.0)));
                println!("{} {} raised, sent up on the east wall: {up:?}", game.soldiers.len(), if bows > 0 { "bowmen" } else { "swordsmen" });
            }
            Err(why) => println!("no soldiers: {why}"),
        }
    }
    // Black powder: `AF_CANNONS` cannon towers along the east side, staffed,
    // their stores full (kept full with `AF_REFILL=1`: how they do with
    // shells never short).
    let (cannons, refill) = (env("AF_CANNONS", 0), env("AF_REFILL", 0) != 0);
    let mut cannon_towers: Vec<u16> = Vec::new();
    for k in 0..cannons {
        let y = c - half + (k as f32 + 0.5) * 2.0 * half / cannons as f32;
        // (Not on the gatehouse.)
        let y = if (y - c).abs() < 40.0 { c + 40.0 } else { y };
        let at = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::CannonTower, x: c + r + 0.5, y: y + 0.5, dx: 1.0, dy: 0.0 });
        match game.place_built(at) {
            Ok(t) => {
                game.put(t, Cargo::FireShells, CANNON_SHELLS);
                let _ = game.apply(Command::Hire(t, CANNON_CREW as u8, crate::sim::war::Arm::Bow));
                cannon_towers.push(t);
            }
            Err(why) => println!("no cannon tower at y {y:.0}: {why}"),
        }
    }
    // Magic: `AF_MORTARS` thunder mortars 70 px inside the east side,
    // staffed, their stores full (and kept full with `AF_REFILL=1`).
    // (`AF_BACK` px inside it, 70 if not given.)
    let (mortars, back) = (env("AF_MORTARS", 0), env("AF_BACK", 70) as f32);
    let mut mortar_at: Vec<u16> = Vec::new();
    for k in 0..mortars {
        let y = c - half + (k as f32 + 0.5) * 2.0 * half / mortars as f32;
        match game.place_built(Pose { mirror: false, span: 0, kind: Kind::ThunderMortar, x: c + r - back - 0.5, y: y + 0.5, dx: 1.0, dy: 0.0 }) {
            Ok(t) => {
                game.put(t, Cargo::ThunderShells, MORTAR_SHELLS);
                let _ = game.apply(Command::Hire(t, MORTAR_CREW as u8, crate::sim::war::Arm::Bow));
                mortar_at.push(t);
            }
            Err(why) => println!("no thunder mortar at y {y:.0}: {why}"),
        }
    }
    let (mut thunder, mut seen_thunder) = (0u32, vec![MORTAR_SHELLS; mortars as usize]);
    let mut mortar_fell: Vec<Option<u64>> = vec![None; mortars as usize];
    let mut shells = 0u32;
    // (Each tower's shells as last seen, and when it fell, if it did.)
    let mut seen_shells: Vec<u32> = vec![CANNON_SHELLS; cannons as usize];
    let mut fell: Vec<Option<u64>> = vec![None; cannons as usize];
    // (The ways mapped with the wall standing; the bowmen up.)
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    let outside = (c + r + 200.0, c);
    println!("the ring: {} sections, a gatehouse {gate}; the living can walk in from outside {}; {} soldiers up on the wall", game.buildings.iter().flatten().filter(|b| b.kind() == Kind::StoneWall).count(), game.wade_far.as_ref().is_some_and(|f| f.reaches(outside.0, outside.1)), game.soldiers.iter().filter(|s| s.up.is_some()).count());
    // (They rise at dawn, as a raid does: they are at the wall by day.)
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (dead, giants);
    if let Err(why) = game.spawn_wave(RaidMix::of(mix), Side::East) {
        return println!("no wave: {why}");
    }
    let all = game.skeletons.len();
    let start = game.clock.tick;
    // How far outside the ring's outer face (16 px across: 8 either side of its line) a point is; under 0 on or inside it.
    let out = |x: f32, y: f32| {
        let (dx, dy) = ((x - c).abs() - (r + 8.0), (y - c).abs() - (r + 8.0));
        if dx <= 0.0 && dy <= 0.0 { dx.max(dy) } else { dx.max(0.0).hypot(dy.max(0.0)) }
    };
    // (A place along the ring, clockwise from the north-east corner, by the nearest side.)
    let along = |x: f32, y: f32| {
        let (dx, dy) = (x - c, y - c);
        if dx.abs() >= dy.abs() { if dx > 0.0 { dy + r } else { 4.0 * r + (r - dy) } } else if dy > 0.0 { 2.0 * r + (r - dx) } else { 6.0 * r + (dx + r) }
    };
    let mut renderer = Renderer::new();
    let mut touched: std::collections::HashMap<u32, u64> = Default::default();
    let (mut first, mut shots, t0) = (None, 0, Instant::now());
    // (Those who were up on the east side's wall, went through the gap
    // knocked in it, or came west of its line beyond its ends.)
    let (mut over, mut through, mut past, mut west): (std::collections::HashSet<u32>, std::collections::HashSet<u32>, std::collections::HashSet<u32>, std::collections::HashSet<u32>) = Default::default();
    let gap = (c + r, c - 160.0);
    let mut fallen = false;
    // (The most at the wall at one time within 96 px of the soldiers' post
    // on it, 100 px north of the east side's middle, and of the spot as far
    // south of it.)
    let (mut by_post, mut by_mirror) = (0u32, 0u32);
    println!("tick   left  at the wall  east face  whole ring  by the gate  on the wall  inside");
    let mut tick = 0u64;
    while tick < 9000 && !game.skeletons.is_empty() {
        game.tick();
        tick = game.clock.tick - start;
        // (The shells shot, by what is gone from the towers' stores while
        // they stand; and when each falls.)
        for (k, &t) in cannon_towers.iter().enumerate() {
            let Some(have) = game.buildings[t as usize].as_ref().filter(|b| b.kind() == Kind::CannonTower).map(|b| b.goods[Cargo::FireShells as usize]) else {
                fell[k].get_or_insert(tick);
                continue;
            };
            shells += seen_shells[k].saturating_sub(have);
            seen_shells[k] = have;
            if refill && have < CANNON_SHELLS {
                game.put(t, Cargo::FireShells, CANNON_SHELLS - have);
                seen_shells[k] = CANNON_SHELLS;
            }
        }
        for (k, &t) in mortar_at.iter().enumerate() {
            let Some(have) = game.buildings[t as usize].as_ref().filter(|b| b.kind() == Kind::ThunderMortar).map(|b| b.goods[Cargo::ThunderShells as usize]) else {
                mortar_fell[k].get_or_insert(tick);
                continue;
            };
            thunder += seen_thunder[k].saturating_sub(have);
            seen_thunder[k] = have;
            if refill && have < MORTAR_SHELLS {
                game.put(t, Cargo::ThunderShells, MORTAR_SHELLS - have);
                seen_thunder[k] = MORTAR_SHELLS;
            }
        }
        let mut bins = [false; 160];
        let (mut at, mut by_gate, mut on, mut inside) = (0, 0, 0, 0);
        let (mut post, mut mirror) = (0u32, 0u32);
        for s in game.skeletons.iter().filter(|s| !s.kind.flies()) {
            if (s.x - (c + r)).abs() <= 8.0 && (s.y - c).abs() <= half + 8.0 {
                if breach && fallen && (s.y - gap.1).abs() < 20.0 {
                    through.insert(s.id);
                } else {
                    over.insert(s.id);
                }
            }
            // (By where it first came west of the wall's line.)
            if side && s.x < c + r - 8.0 && !over.contains(&s.id) && !west.contains(&s.id) {
                west.insert(s.id);
                if (s.y - c).abs() > half + 8.0 {
                    past.insert(s.id);
                }
            }
            let d = out(s.x, s.y);
            if d > 12.0 {
                continue;
            }
            touched.entry(s.id).or_insert(tick);
            first.get_or_insert(tick);
            match d {
                d if d < -16.0 => inside += 1,
                d if d < 0.0 => on += 1,
                _ => {}
            }
            at += 1;
            (post, mirror) = (post + ((s.x - (c + r)).abs() < 24.0 && (s.y - (c - 100.0)).abs() < 96.0) as u32, mirror + ((s.x - (c + r)).abs() < 24.0 && (s.y - (c + 100.0)).abs() < 96.0) as u32);
            bins[((along(s.x, s.y) / 16.0) as usize).min(159)] = true;
            by_gate += ((s.x - (c + r)).hypot(s.y - c) < 48.0) as u32;
        }
        (by_post, by_mirror) = (by_post.max(post), by_mirror.max(mirror));
        if breach && !fallen && first.is_some() {
            if let Some(b) = game.building_at(gap.0, gap.1) {
                for _ in 0..8 {
                    game.batter(b, GIANT_BLOW);
                }
                fallen = true;
                println!("a section knocked down at tick {tick}");
            }
        }
        if tick.is_multiple_of(100) && first.is_some() {
            let face = bins[..40].iter().filter(|&&b| b).count() as f32 / 40.0;
            let ring = bins.iter().filter(|&&b| b).count() as f32 / 160.0;
            println!("{tick:>5}  {:>5}  {at:>11}  {:>8.0}%  {:>9.0}%  {by_gate:>11}  {on:>11}  {inside:>6}", game.skeletons.len(), face * 100.0, ring * 100.0);
        }
        if let Some(f) = first {
            for (k, after) in [0u64, 300, 900, 2400].into_iter().enumerate() {
                if shots == k && tick == f + after {
                    shot(&game, &mut renderer, c + r + 60.0, c, 2, &format!("assault_{after}"), &args.out);
                    shots += 1;
                }
            }
        }
    }
    if !mortar_at.is_empty() {
        println!("thunder mortars brought down at ticks {:?}; they shot {thunder} thunder shells", mortar_fell);
    }
    if !cannon_towers.is_empty() {
        println!("cannon towers brought down at ticks {:?}", fell);
        println!("{} cannon towers shot {shells} fire shells in {tick} ticks: {} of {all} slain, {:.1} to a shell", cannon_towers.len(), game.slain, game.slain as f32 / shells.max(1) as f32);
    }
    let mut ticks: Vec<u64> = touched.values().copied().collect();
    ticks.sort_unstable();
    let nth = |share: f32| ticks.get(((all as f32 * share) as usize).saturating_sub(1)).map_or("never".to_string(), |t| (t - ticks[0]).to_string());
    if bows + swords > 0 {
        println!("at the wall within 96 px of the soldiers' post at most {by_post}, of the spot as far the other way {by_mirror}");
    }
    if side || breach {
        let only_over = over.difference(&through).filter(|id| !past.contains(id)).count();
        println!("{} went over the wall, {} through the gap, {} passed it by", only_over, through.len(), past.len());
    }
    println!("{all} rose; {} came to the wall - the first {} ticks after rising, half of all {} ticks after the first, nine in ten {}; {} left ({} giants), {} slain; {:.2} ms a tick", ticks.len(), ticks.first().copied().unwrap_or(0), nth(0.5), nth(0.9), game.skeletons.len(), game.skeletons.iter().filter(|s| s.giant()).count(), game.slain, t0.elapsed().as_secs_f64() * 1000.0 / tick.max(1) as f64);
}

/// A wave on a saved town (`load_save`: `AF_SAVE`, else the save slot), to
/// see the tide on a real map (`dokumentation/horde-plan.md`): `AF_DEAD`
/// skeletons (300) and `AF_GIANTS` giants spawned from the side `AF_FROM`
/// (1 east, 2 south, 3 west, 4 north; 0, where the next raid would come
/// from), followed for `--ticks` (12,000). Prints the tide's window and how
/// long it takes to make; every 500 ticks how many of the dead are far off
/// (beyond the tide), on their way, within the gathering's 300 px, and in
/// the town, how many buildings burn, and whether the raid has halted and
/// stormed; any of them that stood still 1,500 ticks short of the town,
/// neither gathered nor in it (and, for the first of those still there,
/// its way as it stands and a picture, `wave_stuck.png`); and the tick's
/// cost. Pictures of their middle at the horn and 600 ticks on
/// (`wave_horn.png`, `wave_storm.png`).
fn wave(args: &Args) {
    use crate::sim::dead::RaidMix;
    use crate::sim::debug::Side;
    let env = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let mut session = match load_save() {
        Ok(s) => s,
        Err(e) => return println!("cannot load the save: {e}"),
    };
    let game = &mut session.game;
    println!("{} people, {} buildings ({} wall sections, {} gatehouses, {} towers), {} soldiers", game.pop, game.buildings.iter().flatten().count(), game.buildings.iter().flatten().filter(|b| b.kind() == Kind::StoneWall).count(), game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Gate).count(), game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Tower).count(), game.soldiers.len());
    while game.dead_far.is_none() {
        game.tick();
    }
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (env("AF_DEAD", 300), env("AF_GIANTS", 0));
    let side = [Side::Next, Side::East, Side::South, Side::West, Side::North][env("AF_FROM", 1).min(4) as usize];
    // (As the raid of that number: from the fourth a body comes in packs.)
    game.raids_sent = env("AF_RAID", game.raids_sent);
    if let Err(why) = game.spawn_wave(RaidMix::of(mix), side) {
        return println!("no wave: {why}");
    }
    let t0 = Instant::now();
    game.make_tide();
    let made = t0.elapsed().as_secs_f64() * 1000.0;
    match game.tide.as_ref() {
        Some(t) => println!("the tide: {} x {} cells from ({}, {}), made in {made:.0} ms", t.way.w, t.way.h, t.way.x0 * CELL, t.way.y0 * CELL),
        None => return println!("no tide"),
    }
    let ticks = if args.ticks == 0 { 12_000 } else { args.ticks };
    let start = game.clock.tick;
    let mut last: std::collections::HashMap<u32, ((f32, f32), u64)> = Default::default();
    let mut stuck: Vec<(u32, i32, i32, u64)> = Vec::new();
    let (mut horn, mut shots, t0) = (None, 0, Instant::now());
    println!("tick   left  far off  on the way  gathering  in the town  burning  halted  stormed");
    for _ in 0..ticks {
        session.game.tick();
        let game = &session.game;
        let tick = game.clock.tick - start;
        // (A wave in several bodies: any of them halted; they storm on one horn.)
        let (halted, stormed) = (game.musters.iter().any(|m| m.halted.is_some()), game.musters.iter().any(|m| m.storm.is_some()));
        if stormed && horn.is_none() {
            horn = Some(tick);
        }
        let near = |s: &crate::sim::dead::Skeleton| game.tide.as_ref().and_then(|t| t.near_at(s.x, s.y));
        for s in game.skeletons.iter().filter(|s| !s.kind.flies()) {
            let e = last.entry(s.id).or_insert(((s.x, s.y), tick));
            if (s.x - e.0 .0).hypot(s.y - e.0 .1) > 2.0 || s.reached || near(s).is_some_and(|d| d < 100.0) || (halted && !stormed) {
                *e = ((s.x, s.y), tick);
            } else if tick - e.1 == 1_500 {
                stuck.push((s.id, s.x as i32, s.y as i32, tick));
            }
        }
        if tick.is_multiple_of(500) {
            let (mut far, mut way, mut gathering, mut town) = (0, 0, 0, 0);
            for s in game.skeletons.iter().filter(|s| !s.kind.flies()) {
                match near(s) {
                    _ if s.reached => town += 1,
                    None => far += 1,
                    Some(d) if d <= RAID_MUSTER + 8.0 => gathering += 1,
                    Some(_) => way += 1,
                }
            }
            println!("{tick:>5}  {:>5}  {far:>7}  {way:>10}  {gathering:>9}  {town:>11}  {:>7}  {halted:>6}  {stormed:>7}", game.skeletons.len(), game.buildings.iter().flatten().filter(|b| b.burning > 0).count());
        }
        for (k, (at, name)) in [(0u64, "wave_horn"), (600, "wave_storm")].into_iter().enumerate() {
            if shots == k && horn.is_some_and(|h| tick == h + at) {
                let n = game.skeletons.len().max(1) as f32;
                let (mx, my) = game.skeletons.iter().fold((0.0, 0.0), |(x, y), s| (x + s.x / n, y + s.y / n));
                shot(game, &mut session.renderer, mx, my, 2, name, &args.out);
                shots += 1;
            }
        }
        if game.skeletons.is_empty() {
            break;
        }
    }
    let game = &session.game;
    println!("stood still 1,500 ticks short of the town: {stuck:?}");
    // (The first of them still there, as it stands: its way, and a picture.)
    if let Some(s) = stuck.iter().find_map(|st| game.skeletons.iter().find(|s| s.id == st.0)) {
        let c = CELL as f32;
        let (cx, cy) = ((s.x / c) as i32, (s.y / c) as i32);
        let t = game.tide.as_ref();
        println!("  {:?} {} at ({:.0}, {:.0}): reached {}, prey {:?}, aim {}; the tide's way {:?}, side {:?}, near {:?}, straight {:?}; the hall's way {:?}", s.kind, s.id, s.x, s.y, s.reached, s.prey, s.aim, t.map(|t| t.way.dir_at(cx, cy)), t.map(|t| t.side(s.x, s.y)), t.and_then(|t| t.near_at(s.x, s.y)), t.and_then(|t| t.aim_at(s.x, s.y)), game.dead_far.as_ref().map(|f| f.dir_at(cx, cy)));
        shot(game, &mut session.renderer, s.x, s.y, 1, "wave_stuck", &args.out);
    }
    println!("{} left, {} slain, {} buildings burnt; the horn {horn:?}; {:.2} ms a tick", game.skeletons.len(), game.slain, game.burnt, t0.elapsed().as_secs_f64() * 1000.0 / (game.clock.tick - start).max(1) as f64);
}

/// The save in AF_SAVE, or the save slot.
fn load_save() -> Result<Session, String> {
    match std::env::var_os("AF_SAVE") {
        Some(path) => crate::save::read_file(Path::new(&path)),
        None => crate::save::read(crate::save::Slot::Save),
    }
}

/// The window's loop on a save (`load_save`), as on a 1920 x 1080 screen at
/// the pixel size 4: `--ticks` frames (1,200 by default) a 60th of a second
/// apart, the mouse over the world, at the view's step AF_VIEW out (0, the
/// nearest, by default) and the speed AF_SPEED (the fastest by default).
/// Prints how long the frames took - the ticks, the drawing of the world,
/// and the rest (the interface) - how many ran over a 60th of a second, and
/// the slowest; then how long a save takes, and how much of it the
/// autosave leaves on the frame's thread (`save::write_behind`).
/// With AF_TOWN (so many houses) it loads no save but makes a world and a
/// town ready on it; AF_SKIP steps the game so many ticks first.
fn frames(args: &Args) {
    let env = |name: &str, or: usize| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    // (AF_TOWN: no save, but a town of so many houses made ready, `ready_town`.)
    let mut session = match env("AF_TOWN", 0) {
        0 => match load_save() {
            Ok(s) => s,
            Err(e) => return println!("cannot load the save: {e}"),
        },
        houses => {
            let mut game = Game::start(&crate::sim::Setup { layout: args.layout, size: args.size, seed: args.seed, wave_later: 0 });
            let Some(((x, y), _)) = ready_town(&mut game, houses as u32, true) else { return println!("no ground for a town") };
            Session::with_game(game, Camera { x, y, zoom: 1 })
        }
    };
    let ladder = crate::render::view_ladder(4, 1);
    let (scale, zoom) = ladder[env("AF_VIEW", 0).min(ladder.len() - 1)];
    session.set_view(4, 1);
    (session.scale, session.cam.zoom) = (scale, zoom);
    (session.speed, session.paused) = (env("AF_SPEED", SPEEDS.len() - 1).min(SPEEDS.len() - 1), false);
    // (AF_SKIP: so many ticks stepped first - 3,600 from a new town's dawn is dusk.)
    for _ in 0..env("AF_SKIP", 0) {
        session.game.tick();
    }
    // (As in the window: no tick waits for the fields, the unseen stepped less often.)
    (session.game.never_wait, session.game.lod) = (true, true);
    // (And as in the window, the fog of war left to the graphics card -
    // `AF_CPU_FOG` as `--cpu-fog`, drawn here.)
    session.renderer.gpu_fog = std::env::var("AF_CPU_FOG").is_err();
    let mut frame = Frame::new(1920 / scale as usize, 1080 / scale as usize);
    let mut ui = Frame::layer(1920 / UI_SCALE as usize, 1080 / UI_SCALE as usize, UI_DETAIL);
    let input = Input { mx: ui.w as i32 / 2, my: ui.h as i32 / 2, ..Default::default() };
    let count = if args.ticks == 0 { 1200 } else { args.ticks as usize };
    let sixtieth = std::time::Duration::from_micros(16_667);
    // Each frame: all of it, its ticks, its drawing; how many ticks, and the first.
    let mut rows: Vec<([f64; 3], u64, u64)> = Vec::with_capacity(count);
    for _ in 0..count {
        let (t, first) = (Instant::now(), session.game.clock.tick);
        session.frame(&input, 1.0 / 60.0, &mut frame, &mut ui);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        rows.push(([ms, session.ticked_ms as f64, session.drawn_ms as f64], session.game.clock.tick - first, first));
        // (The rest of the 60th left to the background threads, as the window's wait for the screen does.)
        if let Some(rest) = sixtieth.checked_sub(t.elapsed()) {
            std::thread::sleep(rest);
        }
    }
    let mean = |k: usize| rows.iter().map(|r| r.0[k]).sum::<f64>() / rows.len() as f64;
    let mut sorted: Vec<f64> = rows.iter().map(|r| r.0[0]).collect();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f64| sorted[((sorted.len() - 1) as f64 * p) as usize];
    let over = |ms: f64| rows.iter().filter(|r| r.0[0] > ms).count();
    println!("{} people, {}x{} at 1:{zoom}, speed x{}: {count} frames, {} ticks", session.game.npcs.len(), frame.w, frame.h, SPEEDS[session.speed], rows.iter().map(|r| r.1).sum::<u64>());
    println!("frame ms: mean {:.2}  median {:.2}  p99 {:.2}  max {:.2}", mean(0), pct(0.5), pct(0.99), pct(1.0));
    println!("  of the mean: ticks {:.2}, drawing the world {:.2}, the rest {:.2}", mean(1), mean(2), mean(0) - mean(1) - mean(2));
    println!("  frames over 16.7 ms: {}; over 33.3: {}; over 50: {}; over 100: {}", over(16.7), over(33.3), over(50.0), over(100.0));
    let mut slowest: Vec<usize> = (0..rows.len()).collect();
    slowest.sort_by(|&a, &b| rows[b].0[0].total_cmp(&rows[a].0[0]));
    for &k in slowest.iter().take(10) {
        let ([ms, ticks, drawn], n, first) = rows[k];
        println!("  frame {k}: {ms:.1} ms - {n} ticks from {first} {ticks:.1}, drawing {drawn:.1}, the rest {:.1}", ms - ticks - drawn);
    }
    // (Twice: the second is taken into the buffer the first left, as every autosave after a game's first is.)
    let mut took = [0.0; 2];
    let (mut all, mut size) = (0.0, 0);
    for ms in &mut took {
        let t = Instant::now();
        let taken = crate::save::take(&session);
        *ms = t.elapsed().as_secs_f64() * 1000.0;
        size = taken.pack().len();
        all = t.elapsed().as_secs_f64() * 1000.0;
    }
    println!("a save: {all:.0} ms, {:.0} of them on the frame's thread when it is the autosave ({:.0} the first time); {:.1} MB", took[1], took[0], size as f64 / 1e6);
}

/// The save inspector (`dokumentation/testing-plan.md`): loads a save - the
/// file in AF_SAVE, or the save slot - and steps it on for `--ticks` (a day
/// by default), printing the town's health every three hours: the grown-ups
/// by what they are doing, those without work, the stores, and every site
/// and workplace not at work with the reason why (`sim::why`).
fn inspect(args: &Args) {
    use crate::sim::why::Why;
    let mut game = match load_save() {
        Ok(s) => s.game,
        Err(e) => return println!("cannot load the save: {e}"),
    };
    let total = if args.ticks == 0 { DAY_TICKS as u64 } else { args.ticks };
    let step = DAY_TICKS as u64 / 8;
    let end = game.clock.tick + total;
    loop {
        let day = game.clock.day();
        let hours = game.clock.day_frac() * 24.0;
        let adults: Vec<_> = game.npcs.iter().filter(|n| n.adult(day) && !n.guest).collect();
        let count = |list: &[&&crate::sim::npc::Npc]| {
            let mut by = std::collections::BTreeMap::new();
            for n in list {
                *by.entry(format!("{:?}", n.state)).or_insert(0) += 1;
            }
            by.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ")
        };
        let jobless: Vec<_> = adults.iter().filter(|n| n.job == NONE).collect();
        let everyone: Vec<_> = adults.iter().collect();
        println!("== day {day} {:02}:{:02} {} - {} grown-ups, {} without work", hours as u32, (hours.fract() * 60.0) as u32, SEASON_NAMES[game.clock.season()], adults.len(), jobless.len());
        println!("  doing:   {}", count(&everyone));
        println!("  jobless: {}", count(&jobless));
        let goods = [Cargo::Wood, Cargo::Stone, Cargo::Food, Cargo::Hay, Cargo::Iron, Cargo::Coal, Cargo::Tools];
        println!("  stores:  {}", goods.iter().map(|&c| format!("{} {}", c.name(), game.stock(c))).collect::<Vec<_>>().join(", "));
        let mut sites = std::collections::BTreeMap::new();
        let mut idle = Vec::new();
        for i in 0..game.buildings.len() as u16 {
            let Some(b) = game.buildings[i as usize].as_ref() else { continue };
            let Some(why) = game.why(i) else { continue };
            if !b.built {
                *sites.entry(why.line()).or_insert(0) += 1;
            } else if !matches!(why, Why::Working | Why::Evening | Why::NotWanted | Why::Winter | Why::Growing) {
                idle.push(format!("{} {i}: {}", b.kind().name(), why.line()));
            }
        }
        println!("  sites:   {}", sites.iter().map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join(", "));
        for line in &idle {
            println!("  idle:    {line}");
        }
        if game.clock.tick >= end {
            break;
        }
        for _ in 0..step.min(end - game.clock.tick) {
            game.tick();
        }
    }
}

/// A sum of points and their count, as their middle.
trait IntoMiddle {
    fn into_k(self) -> (f32, f32);
}

impl IntoMiddle for (f32, f32, f32) {
    fn into_k(self) -> (f32, f32) {
        (self.0 / self.2.max(1.0), self.1 / self.2.max(1.0))
    }
}

/// The window of a raid's map: the dead and the town's buildings with a
/// margin, as (first cell across, first cell down, cells across, cells down).
fn raid_window(game: &Game) -> (usize, usize, usize, usize) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y) in game.skeletons.iter().map(|s| (s.x, s.y)).chain(game.buildings.iter().flatten().map(|b| (b.pose.x, b.pose.y))) {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    let size = game.world.size as f32;
    let (x0, y0, x1, y1) = ((x0 - 200.0).max(0.0), (y0 - 200.0).max(0.0), (x1 + 200.0).min(size - 1.0), (y1 + 200.0).min(size - 1.0));
    (x0 as usize / CELL, y0 as usize / CELL, ((x1 - x0) as usize / CELL).max(1), ((y1 - y0) as usize / CELL).max(1))
}

/// A raid's map: a pixel of it a walking cell (4 px), `k` times as large -
/// open ground, forest, water (shut water darker), rock grey, walls black,
/// buildings brown, the line a raid halts on yellow (RAID_MUSTER from the
/// town's works), soldiers cyan, the dead red (in the town orange), giants
/// magenta.
fn raid_plan(g: &Game, (cx0, cy0, cw, ch): (usize, usize, usize, usize), k: usize) -> image::RgbImage {
    let c = CELL;
    let mut img = image::RgbImage::new((cw * k) as u32, (ch * k) as u32);
    for j in 0..ch {
        for i in 0..cw {
            let (wx, wy) = ((cx0 + i) * c + c / 2, (cy0 + j) * c + c / 2);
            let idx = g.world.idx(wx, wy);
            let cover = g.world.cover[idx];
            let cost = g.nav.cost[(cy0 + j) * g.nav.n + cx0 + i];
            let mut px = if crate::world::is_wall(cover) {
                [20, 20, 20]
            } else if cover >= crate::world::C_BUILDING {
                [150, 100, 60]
            } else if crate::world::is_water(g.world.ground[idx]) {
                if g.dead_may_stand(wx as f32, wy as f32) { [120, 170, 230] } else { [60, 100, 200] }
            } else if cost == 0 {
                [110, 110, 110]
            } else if g.world.canopy[idx] != 0 {
                [70, 120, 70]
            } else {
                [150, 180, 120]
            };
            if g.tide.as_ref().and_then(|t| t.near_at(wx as f32, wy as f32)).is_some_and(|d| (d - RAID_MUSTER).abs() < 4.0) {
                px = [240, 220, 60];
            }
            for dy in 0..k {
                for dx in 0..k {
                    img.put_pixel((i * k + dx) as u32, (j * k + dy) as u32, image::Rgb(px));
                }
            }
        }
    }
    let mut dot = |x: f32, y: f32, r: i32, col: [u8; 3]| {
        let (ix, iy) = (((x - (cx0 * c) as f32) / c as f32 * k as f32) as i32, ((y - (cy0 * c) as f32) / c as f32 * k as f32) as i32);
        for dy in -r..=r {
            for dx in -r..=r {
                let (px, py) = (ix + dx, iy + dy);
                if px >= 0 && py >= 0 && (px as usize) < cw * k && (py as usize) < ch * k {
                    img.put_pixel(px as u32, py as u32, image::Rgb(col));
                }
            }
        }
    };
    for s in &g.soldiers {
        dot(s.x, s.y, 0, [0, 230, 230]);
    }
    for s in &g.skeletons {
        let (r, col) = if s.giant() { (2, [255, 0, 255]) } else if s.reached { (0, [255, 140, 0]) } else { (0, [230, 0, 0]) };
        dot(s.x, s.y, r, col);
    }
    img
}

/// A wave risen on a game for a scenario: `dead` skeletons - and, `mixed`,
/// what a late raid brings with them: a fifth as many armoured, a giant for
/// every 250, one of the bloated for every 100, a necromancer for every 200
/// - from the side `from` (0 where the next raid would come from, 1 east,
/// 2 south, 3 west, 4 north), any dead and raids there were taken away
/// first; the tide made for it.
fn rise(game: &mut Game, dead: u32, giants: u32, mixed: bool, from: u32) -> Result<u32, &'static str> {
    use crate::sim::dead::RaidMix;
    use crate::sim::debug::Side;
    while game.dead_far.is_none() {
        game.tick();
    }
    game.skeletons.clear();
    game.musters.clear();
    let mut mix = [0u32; 7];
    (mix[0], mix[2]) = (dead, giants);
    if mixed {
        (mix[1], mix[2], mix[5], mix[6]) = (dead / 5, giants.max(dead / 250), dead / 100, dead / 200);
    }
    let side = [Side::Next, Side::East, Side::South, Side::West, Side::North][from.min(4) as usize];
    // (As the raid of the number `AF_RAID`: from the fourth a body comes in packs.)
    if let Some(n) = std::env::var("AF_RAID").ok().and_then(|v| v.parse().ok()) {
        game.raids_sent = n;
    }
    let n = game.spawn_wave(RaidMix::of(mix), side)?;
    game.make_tide();
    Ok(n)
}

/// A raid on a saved town (`load_save`: `AF_SAVE`, else the save slot),
/// drawn as a map every `AF_EVERY` ticks (200) for `--ticks` (2,000): how
/// it marches, opens and halts on a real map (`dokumentation/horde-plan.md`,
/// *The march as a drop*). The raid is the save's own - or, with `AF_DEAD`,
/// that many skeletons and `AF_GIANTS` giants risen from the side
/// `AF_FROM`, as the `wave` scenario's. Each map (`raid_NN.png`:
/// `raid_plan`, times `AF_SCALE`) covers the dead and the town. Prints for
/// each how many are left, how broad and deep the raid's front is, and
/// when it halted and stormed.
pub fn raid_map(args: &Args) {
    let env = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let mut session = match load_save() {
        Ok(s) => s,
        Err(e) => return println!("cannot load the save: {e}"),
    };
    let game = &mut session.game;
    let (every, total) = (env("AF_EVERY", 200) as u64, if args.ticks == 0 { 2_000 } else { args.ticks });
    if env("AF_DEAD", 0) > 0 {
        if let Err(why) = rise(game, env("AF_DEAD", 0), env("AF_GIANTS", 0), false, env("AF_FROM", 1)) {
            return println!("no wave: {why}");
        }
    }
    let hall = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y)).unwrap_or((0.0, 0.0));
    println!("tick {}, day {} {:.1} h; {} dead, {} musters, {} soldiers; the hall at ({:.0}, {:.0}); world {}", game.clock.tick, game.clock.day(), game.clock.day_frac() * 24.0, game.skeletons.len(), game.musters.len(), game.soldiers.len(), hall.0, hall.1, game.world.size);
    let window = raid_window(game);
    let k = env("AF_SCALE", 1) as usize;
    println!("window ({}, {}), {} x {} px", window.0 * CELL, window.1 * CELL, window.2 * k, window.3 * k);
    for step in 0..=total / every {
        let g = &session.game;
        let name = format!("raid_{:02}.png", step);
        raid_plan(g, window, k).save(Path::new(&args.out).join(&name)).unwrap();
        for m in &g.musters {
            let alive: Vec<&(u32, f32, f32, u64)> = m.slots.iter().filter(|sl| g.skeletons.iter().any(|s| s.id == sl.0)).collect();
            let (lo, hi) = alive.iter().fold((f32::MAX, f32::MIN), |a, sl| (a.0.min(sl.1), a.1.max(sl.1)));
            let ranks = alive.iter().map(|sl| sl.2).fold(0.0f32, f32::max);
            println!("  {name} tick {}: raid {} - {} of {} left, its front {:.0} px broad ({lo:.0}..{hi:.0}), {:.0} px deep; halted {:?}, storm {:?}; {} in the town", g.clock.tick, m.raid, alive.len(), m.slots.len(), hi - lo, ranks, m.halted, m.storm, g.skeletons.iter().filter(|s| s.reached).count());
        }
        for _ in 0..every {
            session.game.tick();
        }
    }
}

/// What a raid did, as `follow_raid` saw it.
#[derive(Default)]
struct RaidReport {
    /// Its walkers (all but hounds and crows) as it rose.
    n: usize,
    /// Ticks after it rose that the first halted before the town, the horn
    /// blew, and each walker first came within 24 px of the town's works.
    halted: Option<u64>,
    horn: Option<u64>,
    came: Vec<u64>,
    /// The pace it storms at: its slowest kind's own.
    pace: f32,
    /// As the horn blew: how many of it there were, and how many of them
    /// within 250 px of the halt's line - together.
    at_horn: usize,
    together: usize,
    /// Those who were inside the halt's line before the horn - ahead of
    /// the raid, in reach of the wall's bows: how many in all, and at once.
    inside: usize,
    inside_most: usize,
    /// Those slain: in all, before the horn, with fewer than three others
    /// of the dead within 100 px (alone), and alone more than 150 px
    /// nearer the town than the raid's middle (ahead of it).
    died: u32,
    died_before: u32,
    died_alone: u32,
    died_ahead: u32,
    /// On the march, far out: how broad it stood across its way at the
    /// most, how broad its column is meant to be, and for how many ticks it
    /// stood more than 2.5 times that (and 300 px) broad - a line.
    march_broad: f32,
    column: f32,
    line_ticks: u32,
    /// Ticks one of them stood where the dead may not stand: on rock, and
    /// in water they do not wade; those that stood still 400 ticks and more within
    /// 12 px of rock while the raid marched, and those that stood still
    /// 1,500 ticks short of the town - of both, only the ones that had not
    /// come to the town's works when the following ended (neither counted
    /// where it rose, while the raid forms up); and the longest any of it
    /// stood still where it rose.
    on_rock: u32,
    in_water: u32,
    at_rock: usize,
    /// On the march, far out (more than RAID_MUSTER + 150 px from the
    /// works, before the halt; fliers left out): walker-ticks within 8, 16
    /// and 32 px of rock or water no one wades, and of them all - how
    /// cleanly it keeps off the land (the owner, 2026-12-01: "if the army
    /// scrapes the mountain/wall then that is bad and should give a lower
    /// score"). `scrape`.
    near: [u64; 3],
    marching: u64,
    /// Of those on the march so: how many walkers ever touched (stood in a
    /// cell beside) rock, and how many water no one wades.
    rock_hits: usize,
    lake_hits: usize,
    /// Walker-ticks in each walking cell, all the way (`s_valley`'s picture).
    heat: Vec<u32>,
    /// Touches of rock or a lake where there was room to keep off, by cell.
    touch: Vec<u32>,
    stuck: usize,
    /// Those that stood still 1,500 ticks on the way and came on all the same.
    held: usize,
    /// Those stuck: what each is, and where.
    stuck_at: Vec<String>,
    formed: u32,
    /// At the end: left, of them in the town; ticks followed, ms a tick.
    left: usize,
    in_town: usize,
    ticks: u64,
    ms: f64,
}

impl RaidReport {
    /// Shares (per cent) of the march's walker-ticks within 8, 16 and 32 px
    /// of rock or water no one wades, and the scrape score made of them -
    /// the nearer, the dearer: 4, 2 and 1 times. 0 is clean.
    fn scrape(&self) -> ([f32; 3], f32) {
        let share = self.near.map(|k| 100.0 * k as f32 / self.marching.max(1) as f32);
        (share, 4.0 * share[0] + 2.0 * share[1] + share[2])
    }

    /// What is wrong with it, if anything.
    fn faults(&self) -> Vec<String> {
        let n = self.n.max(1) as f32;
        let mut out = Vec::new();
        if self.inside as f32 > 0.02 * n {
            out.push(format!("{} inside the halt's line before the horn", self.inside));
        }
        if self.died_ahead as f32 > 0.02 * n {
            out.push(format!("{} slain alone ahead of the raid", self.died_ahead));
        }
        if self.line_ticks > 100 {
            out.push(format!("a line {:.0} px broad on the march for {} ticks", self.march_broad, self.line_ticks));
        }
        if self.on_rock > 0 {
            out.push(format!("{} ticks on rock", self.on_rock));
        }
        if self.in_water as f32 > 2.0 * n {
            out.push(format!("{} ticks in water the dead do not wade", self.in_water));
        }
        if self.at_rock as f32 > 0.01 * n {
            out.push(format!("{} stood at rock", self.at_rock));
        }
        if self.stuck > 0 {
            out.push(format!("{} stuck ({})", self.stuck, self.stuck_at.join("; ")));
        }
        match (self.halted, self.horn) {
            (_, None) => out.push("no horn".to_string()),
            // (After the whole wait, and not together then: a raid at its
            // giants' pace is a column a thousand ticks and more long, and
            // the horn blows as its tail closes up - no fault, if it has.)
            (Some(halted), Some(horn)) if horn >= halted + RAID_MUSTER_TICKS - 5 && (self.together as f32) < 0.8 * self.at_horn as f32 => {
                out.push(format!("the horn after {} ticks of waiting with only {} of {} together", horn - halted, self.together, self.at_horn))
            }
            _ => {}
        }
        // (Strung out: nine in ten more than 210 px of walking behind the
        // first tenth, at the pace it storms at - its slowest's. 600 ticks
        // at a skeleton's pace, as the limit was while a raid stormed at
        // that; some 1,170 at a giant's, since it keeps to its giants.)
        if let (Some(&first), Some(&last)) = (self.came.get(self.came.len() / 10), self.came.get(self.came.len() * 9 / 10))
            && (last - first) as f32 * self.pace > 210.0
        {
            out.push(format!("strung out: nine in ten at the works {} ticks after the first tenth, {:.0} px at its pace", last - first, (last - first) as f32 * self.pace));
        }
        if (self.came.len() as f32) < 0.8 * (self.n as f32 - self.died as f32) {
            out.push(format!("only {} of {} came to the works", self.came.len(), self.n));
        }
        out
    }
}

/// Follows the raid there is on `game` (its first, `Game::musters[0]` - and
/// every other body and pack of its wave, which halt and storm with it)
/// for `cap` ticks at the most, or till 3,000 ticks after its horn, or till
/// none of it is left outside the town. With `maps`, a folder and a name:
/// its map (`raid_plan`) as it halts, at the horn, 600 ticks on, and at the
/// first tick it is a line on the march.
fn follow_raid(game: &mut Game, cap: u64, maps: Option<(&str, &str)>) -> RaidReport {
    use crate::sim::dead::DeadKind;
    use std::collections::{HashMap, HashSet};
    // (A wave's bodies and packs carry its number; nought is a raid alone.)
    let wave = game.musters.first().map_or(0, |m| m.wave);
    let of_it = move |k: usize, m: &crate::sim::dead::Muster| if wave == 0 { k == 0 } else { m.wave == wave };
    let ids: HashSet<u32> = game.musters.iter().enumerate().filter(|&(k, m)| of_it(k, m)).flat_map(|(_, m)| m.slots.iter().map(|s| s.0)).collect();
    // (Which body each walker marches in: a wave by two ways from one side - a
    // valley's mouth and a side gorge - is two columns, not one broad line.)
    let body_of: HashMap<u32, u8> = game.musters.iter().enumerate().filter(|&(k, m)| of_it(k, m)).flat_map(|(_, m)| m.slots.iter().map(move |s| (s.0, m.part))).collect();
    let mut r = RaidReport { n: ids.len(), column: (ids.len() as f32).sqrt().ceil() * RAID_FILE, ..Default::default() };
    r.pace = game.skeletons.iter().filter(|s| ids.contains(&s.id)).fold(SKELETON_SPEED, |a, s| {
        a.min(match s.kind {
            DeadKind::Giant => GIANT_SPEED,
            DeadKind::Bloated => BLOATED_SPEED,
            DeadKind::Armoured => ARMOURED_SPEED,
            _ => SKELETON_SPEED,
        })
    });
    let window = raid_window(game);
    let every: u64 = std::env::var("AF_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let map = |game: &Game, what: &str| {
        if let Some((out, name)) = maps {
            let _ = raid_plan(game, window, 1).save(Path::new(out).join(format!("{name}_{what}.png")));
        }
    };
    // How far each walking cell is from rock or water no one wades, in px
    // (a chamfer pass down and one back up: 4 px a step, 5.66 on the slant).
    let room = |what: u8| {
        let n = game.nav.n;
        let mut d: Vec<f32> = (0..n * n).map(|i| if game.nav.land_shut(i % n, i / n) == what { 0.0 } else { f32::MAX }).collect();
        let c = CELL as f32;
        let steps = [(-1i32, 0i32, c), (-1, -1, c * 1.414), (0, -1, c), (1, -1, c * 1.414)];
        for pass in 0..2 {
            for k in 0..n * n {
                let i = if pass == 0 { k } else { n * n - 1 - k };
                let (x, y) = ((i % n) as i32, (i / n) as i32);
                for &(dx, dy, w) in &steps {
                    let (dx, dy) = if pass == 0 { (dx, dy) } else { (-dx, -dy) };
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < n && (ny as usize) < n {
                        let v = d[ny as usize * n + nx as usize] + w;
                        if v < d[i] {
                            d[i] = v;
                        }
                    }
                }
            }
        }
        d
    };
    let (rock_room, lake_room, cells) = (room(1), room(2), game.nav.n);
    // (How far from rock, and from water no one wades.)
    let room_at = |x: f32, y: f32| {
        let (cx, cy, n) = ((x / CELL as f32) as usize, (y / CELL as f32) as usize, cells);
        let i = cy.min(n - 1) * n + cx.min(n - 1);
        (rock_room[i], lake_room[i])
    };
    let (mut rock_hit, mut lake_hit): (HashSet<u32>, HashSet<u32>) = Default::default();
    r.heat = vec![0; cells * cells];
    r.touch = vec![0; cells * cells];
    // Where the land left room to keep off it: within 80 px (20 cells) a
    // cell 48 px or more from rock and water. In a gorge narrower than
    // that a touch is no fault of the way - not counted.
    let roomy = {
        let n = cells;
        let free: Vec<bool> = (0..n * n).map(|i| rock_room[i].min(lake_room[i]) >= 48.0).collect();
        let reach = 20usize;
        let mut along = vec![false; n * n];
        for y in 0..n {
            let mut last = None::<usize>;
            let row: Vec<Option<usize>> = (0..n).map(|x| { if free[y * n + x] { last = Some(x); } last }).collect();
            let mut next = None::<usize>;
            for x in (0..n).rev() {
                if free[y * n + x] { next = Some(x); }
                along[y * n + x] = row[x].is_some_and(|l| x - l <= reach) || next.is_some_and(|nx| nx - x <= reach);
            }
        }
        let mut out = vec![false; n * n];
        for x in 0..n {
            let mut last = None::<usize>;
            let col: Vec<Option<usize>> = (0..n).map(|y| { if along[y * n + x] { last = Some(y); } last }).collect();
            let mut next = None::<usize>;
            for y in (0..n).rev() {
                if along[y * n + x] { next = Some(y); }
                out[y * n + x] = col[y].is_some_and(|l| y - l <= reach) || next.is_some_and(|ny| ny - y <= reach);
            }
        }
        out
    };
    // (Each walker: where it was, how long it has stood still, and how far from the town; and where it rose.)
    let mut last: HashMap<u32, (f32, f32, u32, f32)> = HashMap::new();
    let rose: HashMap<u32, (f32, f32)> = game.skeletons.iter().map(|s| (s.id, (s.x, s.y))).collect();
    let (mut came, mut inside, mut at_rock, mut stuck): (HashMap<u32, u64>, HashSet<u32>, HashSet<u32>, HashSet<u32>) = Default::default();
    let (mut lined, mut horn_at) = (false, None::<u64>);
    let mut at_horn: HashMap<u32, (f32, f32, f32)> = HashMap::new();
    let t0 = Instant::now();
    for t in 0..cap {
        game.tick();
        r.ticks = t + 1;
        let its = || game.musters.iter().enumerate().filter(|&(k, m)| of_it(k, m)).map(|(_, m)| m);
        let (halted, storm) = (its().any(|m| m.halted.is_some()), its().any(|m| m.storm.is_some()));
        if halted && r.halted.is_none() {
            r.halted = Some(t);
            map(game, "halt");
        }
        if storm && r.horn.is_none() {
            (r.horn, horn_at) = (Some(t), Some(t));
            map(game, "horn");
            // (How much of it is together as the horn blows: within 250 px
            // of the halt's line - its deepest ranks stand some 100 px
            // behind it, and the tail of a column is closing up.)
            let of: Vec<f32> = game.skeletons.iter().filter(|s| ids.contains(&s.id)).filter_map(|s| game.tide.as_ref().and_then(|t| t.far_from(s.x, s.y))).collect();
            (r.at_horn, r.together) = (of.len(), of.iter().filter(|&&d| d <= RAID_MUSTER + 250.0).count());
            // (Where each stood then, and how far from the works as they
            // stood: what it has to cover to have come to them, below.)
            at_horn = game.skeletons.iter().filter(|s| ids.contains(&s.id)).filter_map(|s| game.tide.as_ref().and_then(|t| t.far_from(s.x, s.y)).map(|d| (s.id, (s.x, s.y, d)))).collect();
        }
        if horn_at.is_some_and(|h| t == h + 600) {
            map(game, "storm");
        }
        // (And with `AF_EVERY`, every so many ticks.)
        if every > 0 && t > 0 && t % every == 0 {
            map(game, &format!("t{t:05}"));
        }
        let Some(tide) = game.tide.as_ref() else { continue };
        // Those of the raid there are: where, and how far from the town.
        let now: Vec<(u32, f32, f32, f32, bool, DeadKind)> = game.skeletons.iter().filter(|s| ids.contains(&s.id)).map(|s| (s.id, s.x, s.y, tide.far_from(s.x, s.y).unwrap_or(f32::MAX), s.reached, s.kind)).collect();
        let mut out: Vec<f32> = now.iter().filter(|w| !w.4).map(|w| w.3).collect();
        out.sort_by(f32::total_cmp);
        let middle = out.get(out.len() / 2).copied().unwrap_or(0.0);
        // The slain: those there were and are no more.
        let here: HashSet<u32> = now.iter().map(|w| w.0).collect();
        let gone: Vec<(u32, (f32, f32, u32, f32))> = last.iter().filter(|(id, _)| !here.contains(id)).map(|(id, w)| (*id, *w)).collect();
        for (id, (x, y, _, far)) in gone {
            last.remove(&id);
            let near = now.iter().filter(|w| (w.1 - x) * (w.1 - x) + (w.2 - y) * (w.2 - y) < 100.0 * 100.0).count();
            r.died += 1;
            r.died_before += !storm as u32;
            r.died_alone += (near < 3) as u32;
            r.died_ahead += (near < 3 && middle - far > 150.0) as u32;
        }
        let mut within = 0;
        let (mut sx, mut sy) = (0.0f32, 0.0f32);
        for &(id, x, y, far, reached, kind) in &now {
            let was = last.get(&id).copied();
            let step = was.map_or((0.0, 0.0), |w| (x - w.0, y - w.1));
            let still = if was.is_some() && step.0.abs() + step.1.abs() < 0.05 { was.map_or(0, |w| w.2) + 1 } else { 0 };
            last.insert(id, (x, y, still, far));
            if rose.get(&id).is_some_and(|r| (x - r.0).abs() + (y - r.1).abs() <= 200.0) {
                r.formed = r.formed.max(still);
            }
            (sx, sy) = (sx + step.0, sy + step.1);
            // (At the works - or as far on as they stood when the horn
            // blew: since 2026-11-29 the dead tear down what they come to,
            // siege-plan.md B, and the town's edge draws back before those
            // behind; measured to the works of the moment they looked
            // strung out, at the works a thousand ticks apart.)
            let covered = at_horn.get(&id).is_some_and(|&(x0, y0, far0)| (x - x0).hypot(y - y0) >= far0 - 24.0);
            if far < 24.0 || reached || covered {
                came.entry(id).or_insert(t);
            }
            if reached {
                continue;
            }
            if !storm && far < RAID_MUSTER - 40.0 {
                within += 1;
                inside.insert(id);
            }
            // (Not where a cell open to them has a pixel of water or rock in it: a trickle, a mountain's ragged foot.)
            if !kind.flies() && !game.dead_may_stand(x, y) && !game.nav.dead_at(x as i32 / CELL as i32, y as i32 / CELL as i32) {
                let rock = game.world.ground[game.world.idx(x as usize, y as usize)] == crate::world::G_MOUNTAIN;
                (r.on_rock, r.in_water) = (r.on_rock + rock as u32, r.in_water + !rock as u32);
            }
            // (Not where it rose, the raid still forming up there.)
            let gone = rose.get(&id).is_none_or(|r| (x - r.0).abs() + (y - r.1).abs() > 200.0);
            if let Some(h) = r.heat.get_mut(((y / CELL as f32) as usize).min(cells - 1) * cells + ((x / CELL as f32) as usize).min(cells - 1)) {
                *h += 1;
            }
            let i = ((y / CELL as f32) as usize).min(cells - 1) * cells + ((x / CELL as f32) as usize).min(cells - 1);
            if !kind.flies() && !halted && gone && far > RAID_MUSTER + 150.0 && far < f32::MAX && roomy[i] {
                let (rock, lake) = room_at(x, y);
                let d = rock.min(lake);
                // (Beside it: in the cell next to it, straight or aslant.)
                if rock <= 6.0 {
                    rock_hit.insert(id);
                    r.touch[i] += 1;
                }
                if lake <= 6.0 {
                    lake_hit.insert(id);
                    r.touch[i] += 1;
                }
                r.marching += 1;
                for (k, most) in [8.0, 16.0, 32.0].into_iter().enumerate() {
                    r.near[k] += (d < most) as u64;
                }
            }
            if still >= 400 && !halted && gone {
                let rock = |dx: f32, dy: f32| game.world.inside((x + dx) as i32, (y + dy) as i32) && game.world.ground[game.world.idx((x + dx) as usize, (y + dy) as usize)] == crate::world::G_MOUNTAIN;
                if [(1.0, 0.0), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7), (-1.0, 0.0), (-0.7, -0.7), (0.0, -1.0), (0.7, -0.7)].iter().any(|&(ux, uy)| rock(ux * 6.0, uy * 6.0) || rock(ux * 12.0, uy * 12.0)) {
                    at_rock.insert(id);
                }
            }
            // (Not a necromancer: it stands by the fallen as long as it has
            // them to raise. Nor one at a building or at a site going up,
            // which it is striking - a site is none of the town's works
            // yet, by the tide's measure: one skeleton at a warehouse half
            // built on the edge of the owner's town, 84 px from the
            // nearest house, was the one "stuck" of a raid from the south.)
            if still >= 1_500 && kind != DeadKind::Necromancer && (far > RAID_MUSTER + 80.0 && gone || horn_at.is_some_and(|h| t > h + 1_500) && far > 30.0) && !game.buildings.iter().flatten().any(|b| b.pose.contains(x, y, 8.0)) {
                stuck.insert(id);
            }
        }
        r.inside_most = r.inside_most.max(within);
        // On the march, far out: how broad across the way they go.
        let l = (sx * sx + sy * sy).sqrt();
        if !halted && middle > RAID_MUSTER + RAID_FAN_MAX + 200.0 && l > 0.05 * now.len() as f32 && t > 400 {
            let (px, py) = (-sy / l, sx / l);
            // Each body against its own column (one body: as before).
            let mut lined_now = false;
            for part in now.iter().map(|w| body_of.get(&w.0).copied().unwrap_or(0)).collect::<std::collections::BTreeSet<u8>>() {
                let mut across: Vec<f32> = now.iter().filter(|w| body_of.get(&w.0).copied().unwrap_or(0) == part).map(|w| w.1 * px + w.2 * py).collect();
                if across.len() < 20 {
                    continue;
                }
                across.sort_by(f32::total_cmp);
                let broad = across[across.len() * 19 / 20] - across[across.len() / 20];
                r.march_broad = r.march_broad.max(broad);
                lined_now |= broad > (2.5 * (across.len() as f32).sqrt().ceil() * RAID_FILE).max(300.0);
            }
            if lined_now {
                r.line_ticks += 1;
                if r.line_ticks == 60 && !lined {
                    lined = true;
                    map(game, "line");
                }
            }
        }
        if now.iter().all(|w| w.4) || horn_at.is_some_and(|h| t >= h + 3_000) {
            break;
        }
    }
    map(game, "end");
    r.ms = t0.elapsed().as_secs_f64() * 1000.0 / r.ticks.max(1) as f64;
    // (Stuck, or pressed against rock: of those that stood so, the ones
    // that had still not come to the town's works at the end and stand
    // still then too, 200 ticks and more - the rest were held up on the
    // way, waiting for their raid's slowest, and came on: two of the
    // bloated, the last of a column held up at a narrow place, were 60 px
    // short of the wall and walking when the following ended, 3,000 ticks
    // after the horn.)
    let standing = |id: &u32| !came.contains_key(id) && last.get(id).is_some_and(|w| w.2 >= 200);
    let out = |ids: &HashSet<u32>| ids.iter().filter(|id| standing(id)).count();
    (r.held, r.at_rock, r.stuck) = (stuck.len(), out(&at_rock), out(&stuck));
    // (And which those stuck are, and where.)
    r.stuck_at = game
        .skeletons
        .iter()
        .filter(|s| stuck.contains(&s.id) && standing(&s.id))
        .map(|s| {
            let (i, c) = (game.world.idx(s.x as usize, s.y as usize), crate::config::CELL as i32);
            let (cx, cy) = (s.x as i32 / c, s.y as i32 / c);
            format!(
                "{:?} at {:.0},{:.0}, {:.0} px from the town: ground {} cover {}, the tide's way {:?} side {:?}, reached {}, prey {:?}, may stand {}",
                s.kind,
                s.x,
                s.y,
                game.tide.as_ref().and_then(|t| t.far_from(s.x, s.y)).unwrap_or(-1.0),
                game.world.ground[i],
                game.world.cover[i],
                game.tide.as_ref().map(|t| t.way.dir_at(cx, cy)),
                game.tide.as_ref().map(|t| t.side(s.x, s.y)),
                s.reached,
                s.prey,
                game.dead_may_stand(s.x, s.y)
            )
        })
        .collect();
    (r.rock_hits, r.lake_hits) = (rock_hit.len(), lake_hit.len());
    r.inside = inside.len();
    r.came = came.values().copied().collect();
    r.came.sort_unstable();
    r.left = game.skeletons.iter().filter(|s| ids.contains(&s.id)).count();
    r.in_town = game.skeletons.iter().filter(|s| ids.contains(&s.id) && s.reached).count();
    r
}

/// A town for a raid's trial on a map of the given kind: `ready_town` of so
/// many houses with work; with `wall`, a ring of stone wall round it - 24
/// lengths, 70 px beyond the furthest house, each laid where the land lets
/// it be, a gatehouse cut in at each of the four winds - and `bows` bowmen
/// from a garrison of their own up on it at each of the four. Stepped on
/// till the soldiers are up and the ways mapped. None where the hall has
/// no ground to stand on.
fn trial_town(size: usize, seed: u64, kind: &crate::world::MapKind, layout: crate::world::Layout, houses: u32, wall: bool, bows: u8) -> Option<Game> {
    use crate::sim::war::Arm;
    use crate::sim::Command;
    let mut game = Game::with_world(World::generate_laid(size, seed, kind, layout), seed);
    let ((cx, cy), reach) = ready_town(&mut game, houses, true)?;
    (game.debug.instant_build, game.debug.instant_garrison, game.locks_off) = (true, true, true);
    let r = reach + 70.0;
    // (No sin or cos here either: 24 points round a circle by a turn at a time.)
    let (co, si) = (0.965_925_8f32, 0.258_819_05f32);
    let ring: Vec<(f32, f32)> = (0..24).scan((1.0f32, 0.0f32), |u, _| { let at = *u; *u = (u.0 * co - u.1 * si, u.0 * si + u.1 * co); Some(at) }).map(|(ux, uy)| (cx + ux * r, cy + uy * r)).collect();
    if wall {
        let laid = (0..24).filter(|&k| game.apply(Command::PlaceLine(Kind::StoneWall, ring[k], None, ring[(k + 1) % 24], false)).is_ok()).count();
        // (A gatehouse in the middle of a length, not at its end.)
        let mid = |k: usize| ((ring[k].0 + ring[(k + 1) % 24].0) / 2.0, (ring[k].1 + ring[(k + 1) % 24].1) / 2.0);
        let gates = [0usize, 6, 12, 18].iter().filter(|&&k| game.apply(Command::CutGate(mid(k).0, mid(k).1)).is_ok()).count();
        wall_stairs(&mut game);
        let mut posted = 0;
        for k in [0usize, 6, 12, 18].into_iter().filter(|_| bows > 0) {
            let (ux, uy) = ((ring[k].0 - cx) / r, (ring[k].1 - cy) / r);
            // (A garrison on the first free ground inside the wall there.)
            let Some(g) = (1..12).flat_map(|back| [0.0f32, 40.0, -40.0, 80.0, -80.0].map(move |aside| (back as f32 * 30.0 + 30.0, aside))).find_map(|(back, aside)| game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: (ring[k].0 - ux * back - uy * aside).floor() + 0.5, y: (ring[k].1 - uy * back + ux * aside).floor() + 0.5, dx: ux, dy: uy }).ok()) else { continue };
            if game.apply(Command::Hire(g, bows, Arm::Bow)).is_ok() {
                let company = game.companies.last().map(|c| c.id).unwrap_or(0);
                // (On the length beside the gatehouse's.)
                posted += game.apply(Command::Move(company, mid((k + 23) % 24))).is_ok() as u32;
            }
        }
        println!("  {} seed {seed}: the wall {laid} of 24 lengths, {gates} gatehouses, {posted} companies of {bows} bowmen sent up", kind.name);
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 900 {
        game.tick();
    }
    println!("  {} seed {seed}: {} people, {} soldiers of whom {} up on the wall", kind.name, game.pop, game.soldiers.len(), game.soldiers.iter().filter(|s| s.up.is_some()).count());
    Some(game)
}

/// Raid trials (the owner, 2026-11-29: "run the simulatiosn check that
/// enemies hold togher so no enemy runs ahead and dies alone, make sure
/// they dont ahve strange lines, crows the mountains, dont get stuck. run
/// may simulatiosn for this"): raids followed (`follow_raid`) on many
/// towns, a line for each and what is wrong with it, if anything.
///
/// On a save (`AF_SAVE=path`): a wave from each side in `AF_FROM` (a list:
/// 1 east, 2 south, 3 west, 4 north, 0 where the next raid would come
/// from; all four by default) of each size in `AF_DEAD` (a list; 300 and
/// 1,000 by default), the save loaded anew for each. With no save: on
/// maps made for it - each kind in `AF_KINDS` (their keys; all four by
/// default) for each seed in `AF_SEEDS` (1 to 3 by default), `--size`
/// across - a ready-made town of `AF_HOUSES` houses (300) in a ring of
/// stone wall with gatehouses and `AF_BOWS` bowmen (20) up on it at each of
/// the four winds (`AF_WALL=0`: no wall, no soldiers), the wave from the
/// side the seed picks. A wave is skeletons and what a late raid brings
/// with them (`rise`). `AF_MAPS=1`: maps of each raid as it halts, at the
/// horn, 600 ticks on and at the end, and of any line on the march, into
/// `--out`. Each raid is followed for `--ticks` at the most (16,000).
/// The S valley (the owner, 2026-12-01: "create a valley like S curved, 2
/// lakes in some parts close to north and one to the southern mountain wall
/// and see how many times you hit them with the army and that will score
/// that path finding algorithm"): a map 4,096 px across, all mountain but
/// an open basin in the west - a town hall in a square of stone wall 640 px
/// a side - and a valley 460 px broad winding from it to the east edge in
/// one whole S, an 80 px gorge in it near the way in (a narrow pass must
/// stay a way), two lakes against its north wall and one against its south
/// wall, each taking a third of its breadth. Variant 2 is the same mirrored
/// north to south. A mixed wave of each size in `AF_DEAD` (300, 1000, 3000)
/// for each variant in `AF_SEEDS` (1, 2) risen at the east edge and
/// followed (`follow_raid`, maps with `AF_MAPS=1`): a line each and the mean
/// scrape score - 0 clean; the walkers that touched rock or a lake on the
/// march; and how long it took to halt.
fn s_valley(args: &Args) {
    let list = |name: &str, or: &str| std::env::var(name).unwrap_or(or.to_string()).split(',').filter_map(|v| v.parse::<u32>().ok()).collect::<Vec<u32>>();
    let cap = if args.ticks == 0 { 16_000 } else { args.ticks };
    let maps = std::env::var("AF_MAPS").is_ok_and(|v| v != "0");
    println!("variant  dead | halted   horn | touched rock, a lake | within 8/16/32 px %, scrape | on rock, in water | stood at rock, stuck | ms a tick");
    let (mut scores, mut touched, mut faulty) = (Vec::new(), 0usize, 0);
    for variant in list("AF_SEEDS", "1,2") {
        for dead in list("AF_DEAD", "300,1000,3000") {
            let mut game = s_valley_town(variant == 2);
            // (All of it in sight, as to a player watching the march: out of
            // sight and far out the dead are hurried on in file, `far_off`.)
            (game.view, game.lod) = (Some(crate::sim::View::of(2048.0, 2048.0, 4096.0, 4096.0, 1)), true);
            if let Err(why) = rise(&mut game, dead, 0, true, 1) {
                println!("variant {variant}, {dead}: no wave ({why})");
                continue;
            }
            let name = format!("svalley_{variant}_{dead}");
            let r = follow_raid(&mut game, cap, maps.then_some((args.out.as_str(), name.as_str())));
            let ((share, score), tick) = (r.scrape(), |t: Option<u64>| t.map_or("-".to_string(), |t| t.to_string()));
            println!("{variant:>7} {dead:>5} | {:>6} {:>6} | {:>5} {:>5} | {:>4.1} {:>4.1} {:>4.1} {:>5.1} | {:>5} {:>5} | {:>4} {:>4} | {:.2}", tick(r.halted), tick(r.horn), r.rock_hits, r.lake_hits, share[0], share[1], share[2], score, r.on_rock, r.in_water, r.at_rock, r.stuck, r.ms);
            let faults = r.faults();
            if !faults.is_empty() {
                faulty += 1;
                println!("    FAULT: {}", faults.join("; "));
            }
            scores.push(score);
            touched += r.rock_hits + r.lake_hits;
            if maps {
                // The whole march: a pixel a walking cell - rock grey, water
                // blue, open ground green, and where they walked red, the
                // more the brighter.
                let n = game.nav.n;
                let most = r.heat.iter().copied().max().unwrap_or(1).max(1) as f32;
                let img = image::RgbImage::from_fn(n as u32, n as u32, |cx, cy| {
                    let i = cy as usize * n + cx as usize;
                    let h = r.heat[i];
                    if r.touch[i] > 0 {
                        return image::Rgb([255, 230, 0]);
                    }
                    if h > 0 {
                        let v = (0.35 + 0.65 * (h as f32 / most).sqrt()).min(1.0);
                        return image::Rgb([(255.0 * v) as u8, 30, 30]);
                    }
                    match game.nav.land_shut(cx as usize, cy as usize) {
                        1 => image::Rgb([110, 110, 110]),
                        2 => image::Rgb([40, 80, 200]),
                        _ => image::Rgb([60, 120, 50]),
                    }
                });
                let _ = img.save(Path::new(&args.out).join(format!("{name}_trail.png")));
            }
        }
    }
    println!("{} raids, {faulty} with a fault; scrape score mean {:.1}, worst {:.1}; {touched} walkers touched rock or a lake", scores.len(), scores.iter().sum::<f32>() / scores.len().max(1) as f32, scores.iter().copied().fold(0.0, f32::max));
}

/// The S valley's town (`s_valley`), mirrored north to south with `flip`:
/// the ways mapped; dawn. (Also `tests/raid_march.rs`.)
pub fn s_valley_town(flip: bool) -> Game {
    use crate::sim::building::Pose;
    use crate::sim::Command;
    use crate::world::{G_DEEP, G_GRASS, G_MOUNTAIN};
    const SIZE: usize = 4096;
    let mid = SIZE as f32 / 2.0;
    let (town, basin) = ((1100.0f32, mid), 1000.0f32);
    let mut world = World::blank(SIZE);
    world.ground.fill(G_MOUNTAIN);
    // The valley's middle line, a point every 4 px: one whole S from the
    // basin's edge to the map's east edge; how far each point is along it
    // (0 to 1).
    let (x0, amp) = (1900.0f32, 450.0f32);
    let sign = if flip { -1.0 } else { 1.0 };
    let line: Vec<(f32, f32, f32)> = (0..)
        .map(|k| x0 - 40.0 + 4.0 * k as f32)
        .take_while(|&x| x < SIZE as f32 + 40.0)
        .map(|x| {
            let t = ((x - x0) / (SIZE as f32 - x0)).clamp(0.0, 1.0);
            (x, mid + sign * amp * (std::f32::consts::TAU * t).sin(), t)
        })
        .collect();
    // (Half its breadth there: 230 px, 40 in the gorge.)
    let half = |t: f32| if (0.86..0.92).contains(&t) { 40.0 } else { 230.0 };
    // Each pixel's distance to the line and the point it is nearest:
    // stamped out round each point as far as the valley is broad.
    let mut near = vec![(f32::MAX, 0.0f32); SIZE * SIZE];
    for &(lx, ly, t) in &line {
        let r = 232.0f32;
        for y in (ly - r).max(0.0) as usize..((ly + r) as usize).min(SIZE - 1) {
            for x in (lx - r).max(0.0) as usize..((lx + r) as usize).min(SIZE - 1) {
                let d = (x as f32 - lx).hypot(y as f32 - ly);
                let c = &mut near[y * SIZE + x];
                if d < c.0 {
                    *c = (d, t);
                }
            }
        }
    }
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (d, t) = near[y * SIZE + x];
            if d < half(t) || (x as f32 - town.0).hypot(y as f32 - town.1) < basin {
                world.ground[y * SIZE + x] = G_GRASS;
            }
        }
    }
    // The lakes: against the north wall at a third and three quarters of
    // the way, against the south wall half way - each 95 px round, its
    // middle 60 px in from the wall (so it runs into the rock).
    let at = |t: f32| line.iter().min_by(|a, b| (a.2 - t).abs().total_cmp(&(b.2 - t).abs())).map(|&(x, y, _)| (x, y)).unwrap();
    for (t, north) in [(0.3f32, true), (0.75, true), (0.52, false)] {
        let ((ax, ay), (bx, by)) = (at(t - 0.01), at(t + 0.01));
        let l = (bx - ax).hypot(by - ay).max(0.01);
        // (The normal toward the north - up the map - mirrored with the map.)
        let (mut nx, mut ny) = (-(by - ay) / l, (bx - ax) / l);
        if ny > 0.0 {
            (nx, ny) = (-nx, -ny);
        }
        let side = if north != flip { 1.0 } else { -1.0 };
        let (cx, cy) = at(t);
        let (lx, ly) = (cx + side * nx * (230.0 - 60.0), cy + side * ny * (230.0 - 60.0));
        for y in (ly - 96.0) as usize..(ly + 96.0) as usize {
            for x in (lx - 96.0) as usize..(lx + 96.0) as usize {
                if (x as f32 - lx).hypot(y as f32 - ly) < 95.0 {
                    world.ground[y * SIZE + x] = G_DEEP;
                }
            }
        }
    }
    let mut game = Game::with_world(world, 1);
    (game.autonomy, game.locks_off) = (false, true);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: town.0 + 0.5, y: town.1 + 0.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_build = true;
    let r = 320.0;
    let corners = [(town.0 - r, town.1 - r), (town.0 + r, town.1 - r), (town.0 + r, town.1 + r), (town.0 - r, town.1 + r)];
    for k in 0..4 {
        game.apply(Command::PlaceLine(Kind::StoneWall, corners[k], None, corners[(k + 1) % 4], false)).unwrap();
    }
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 20 {
        game.tick();
    }
    game.clock.tick = (game.clock.day() as u64 + 1) * DAY_TICKS as u64 + DAY_TICKS as u64 / 4;
    game
}

fn raid_trials(args: &Args) {
    let list = |name: &str, or: &str| std::env::var(name).unwrap_or(or.to_string()).split(',').filter(|v| !v.is_empty()).map(str::to_string).collect::<Vec<String>>();
    let env = |name: &str, or: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let sizes: Vec<u32> = list("AF_DEAD", "300,1000").iter().filter_map(|v| v.parse().ok()).collect();
    let cap = if args.ticks == 0 { 16_000 } else { args.ticks };
    let maps = env("AF_MAPS", 0) > 0;
    let mut faulty = 0;
    let mut runs = 0;
    let mut scrapes: Vec<f32> = Vec::new();
    println!("town                  from  dead | halted   horn (together then, of) | at the works: a tenth, half, nine in ten | inside before the horn (at once) | slain: all, before the horn, alone, alone ahead | on the march: broad (column) | within 8/16/32 px of rock or lake %, scrape | left, in the town | longest stood where it rose, held up 1,500 ticks on the way | ms a tick");
    let mut say = |name: &str, from: u32, dead: u32, r: &RaidReport| {
        let at = |share: f32| r.came.get(((r.came.len() as f32 * share) as usize).min(r.came.len().saturating_sub(1))).map_or("-".to_string(), |t| t.to_string());
        let tick = |t: Option<u64>| t.map_or("-".to_string(), |t| t.to_string());
        println!("{name:<21} {:<5} {dead:>4} | {:>6} {:>6} ({:>4} of {:>4}) | {:>6} {:>6} {:>6} ({} came) | {:>4} ({:>3}) | {:>4} {:>4} {:>4} {:>4} | {:>5.0} ({:>3.0}) | {:>4.1} {:>4.1} {:>4.1} {:>5.1} | {:>4} {:>4} | {:>5} {:>4} | {:.2}", ["next", "east", "south", "west", "north"][from.min(4) as usize], tick(r.halted), tick(r.horn), r.together, r.at_horn, at(0.1), at(0.5), at(0.9), r.came.len(), r.inside, r.inside_most, r.died, r.died_before, r.died_alone, r.died_ahead, r.march_broad, r.column, r.scrape().0[0], r.scrape().0[1], r.scrape().0[2], r.scrape().1, r.left, r.in_town, r.formed, r.held, r.ms);
        let faults = r.faults();
        runs += 1;
        scrapes.push(r.scrape().1);
        if !faults.is_empty() {
            faulty += 1;
            println!("    FAULT: {}", faults.join("; "));
        }
    };
    if std::env::var_os("AF_SAVE").is_some() {
        for from in list("AF_FROM", "1,2,3,4").iter().filter_map(|v| v.parse::<u32>().ok()) {
            for &dead in &sizes {
                let mut session = match load_save() {
                    Ok(s) => s,
                    Err(e) => return println!("cannot load the save: {e}"),
                };
                let game = &mut session.game;
                if let Err(why) = rise(game, dead, 0, true, from) {
                    println!("the save, from {from}, {dead}: no wave ({why})");
                    continue;
                }
                let name = format!("save_{from}_{dead}");
                let r = follow_raid(game, cap, maps.then_some((args.out.as_str(), name.as_str())));
                say("the save", from, dead, &r);
            }
        }
    } else {
        let kinds = list("AF_KINDS", "fjord,highlands,lakes,plains");
        let seeds: Vec<u64> = list("AF_SEEDS", "1,2,3").iter().filter_map(|v| v.parse().ok()).collect();
        let (houses, wall, bows) = (env("AF_HOUSES", 300), env("AF_WALL", 1) > 0, env("AF_BOWS", 20).min(60) as u8);
        for kind in crate::world::MAP_KINDS.iter().filter(|k| kinds.iter().any(|key| key == k.key)) {
            for &seed in &seeds {
                for &dead in &sizes {
                    let Some(mut game) = trial_town(args.size, seed, kind, args.layout, houses, wall, bows) else {
                        println!("{} seed {seed}: no ground for a town hall", kind.name);
                        continue;
                    };
                    // (`AF_FROM` one side for all - 0 where the map's next raid comes from, a valley's way in.)
                    let from = std::env::var("AF_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(1 + (seed as u32 + dead / 100) % 4);
                    if let Err(why) = rise(&mut game, dead, 0, true, from) {
                        println!("{} seed {seed}, from {from}, {dead}: no wave ({why})", kind.name);
                        continue;
                    }
                    let name = format!("{}_{seed}_{dead}", kind.key);
                    // (`AF_SEEN=1`: the whole map in sight, so far out the
                    // march is walked, not hurried on in file - `far_off`.)
                    if env("AF_SEEN", 0) > 0 {
                        let size = game.world.size as f32;
                        (game.view, game.lod) = (Some(crate::sim::View::of(size / 2.0, size / 2.0, size, size, 1)), true);
                    }
                    let r = follow_raid(&mut game, cap, maps.then_some((args.out.as_str(), name.as_str())));
                    say(&format!("{} {seed}", kind.name), from, dead, &r);
                }
            }
        }
    }
    println!("{runs} raids followed, {faulty} with a fault; scrape score mean {:.1}, worst {:.1} (0 clean)", scrapes.iter().sum::<f32>() / scrapes.len().max(1) as f32, scrapes.iter().copied().fold(0.0, f32::max));
}
