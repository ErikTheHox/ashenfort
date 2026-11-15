// On Windows, do not open a console window next to the game.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;

use final_defense::config::WORLD_SIZE;
use final_defense::headless;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();

    if flag("--help") {
        println!("final-defense [--seed N] [--size PIXELS]");
        println!("final-defense --headless --scenario map|village|settle|look|ui|gallery|pasture|bench [--ticks N] [--out DIR]");
        return;
    }
    let seed = value("--seed").and_then(|v| v.parse().ok()).unwrap_or(1);
    let size: usize = value("--size").and_then(|v| v.parse().ok()).unwrap_or(WORLD_SIZE);
    if !size.is_multiple_of(64) || !(256..=16384).contains(&size) {
        eprintln!("--size must be a multiple of 64 between 256 and 16384");
        std::process::exit(2);
    }
    if flag("--headless") {
        headless::run(&headless::Args {
            scenario: value("--scenario").unwrap_or_else(|| "map".into()),
            seed,
            ticks: value("--ticks").and_then(|v| v.parse().ok()).unwrap_or(0),
            out: value("--out").unwrap_or_else(|| "shots".into()),
            size,
        });
        return;
    }
    app::run(size, seed, value("--selftest"));
}
