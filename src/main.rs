// On Windows, do not open a console window next to the game.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod audio;

use final_defense::config::WORLD_SIZE;
use final_defense::sim::{Difficulty, Setup};
use final_defense::world::{Layout, MapKind};
use final_defense::headless;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();

    if flag("--help") {
        println!("final-defense [--seed N] [--size PIXELS] [--map fjord|highlands|lakes|plains] [--layout valley|passes|open] [--difficulty easy|normal|hard]   (no --seed: a new map every game)");
        println!("final-defense --headless --scenario map|village|settle|look|ui|gallery|pasture|bench [--ticks N] [--out DIR]");
        return;
    }
    // A new map every game, unless one is asked for; the headless scenarios
    // keep to map 1 so their pictures can be compared.
    let fresh = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 % 1_000_000 + 2);
    let mut seed = value("--seed").and_then(|v| v.parse().ok()).unwrap_or(if flag("--headless") { 1 } else { fresh });
    // A kind of map asked for: the first seed from there that makes one.
    if let Some(key) = value("--map") {
        let Some(kind) = MapKind::named(&key) else {
            eprintln!("--map must be fjord, highlands, lakes or plains");
            std::process::exit(2);
        };
        while MapKind::of(seed) != kind {
            seed += 1;
        }
    }
    println!("map: {} (seed {seed})", MapKind::of(seed).name);
    let size: usize = value("--size").and_then(|v| v.parse().ok()).unwrap_or(WORLD_SIZE);
    if !size.is_multiple_of(64) || !(256..=16384).contains(&size) {
        eprintln!("--size must be a multiple of 64 between 256 and 16384");
        std::process::exit(2);
    }
    // How the mountains stand: open land unless asked for.
    let layout = match value("--layout") {
        None => Layout::Open,
        Some(key) => Layout::named(&key).unwrap_or_else(|| {
            eprintln!("--layout must be valley, passes or open");
            std::process::exit(2);
        }),
    };
    // How hard the dead press: easy unless asked for.
    let difficulty = match value("--difficulty") {
        None => Difficulty::Easy,
        Some(key) => Difficulty::named(&key).unwrap_or_else(|| {
            eprintln!("--difficulty must be easy, normal or hard");
            std::process::exit(2);
        }),
    };
    if flag("--headless") {
        headless::run(&headless::Args {
            scenario: value("--scenario").unwrap_or_else(|| "map".into()),
            seed,
            ticks: value("--ticks").and_then(|v| v.parse().ok()).unwrap_or(0),
            out: value("--out").unwrap_or_else(|| "shots".into()),
            size,
            layout,
            difficulty,
        });
        return;
    }
    app::run(Setup { layout, size, difficulty, seed }, value("--selftest"));
}
