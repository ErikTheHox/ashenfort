// On Windows, do not open a console window next to the game.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
// (What is heard; played by the system's sound, or in a browser the page's.)
mod audio;
#[cfg(target_arch = "wasm32")]
mod browser;
// (The painted world, a test: F3.)
mod painted;
// (The fog of war, drawn by the graphics card.)
mod fog_shade;
// (A frame's texture, only what changed handed over.)
mod sparse;

use ashenfort::config::{IN_BROWSER, MAP_SIZES, WORLD_SIZE};
use ashenfort::sim::Setup;
use ashenfort::world::{Layout, MapKind};

/// What the arguments ask for.
struct Asked {
    setup: Setup,
    /// The map is the one asked for (`--seed`, `--map`) in every game.
    fixed: bool,
    headless: bool,
    scenario: String,
    ticks: u64,
    out: String,
    selftest: Option<String>,
    town: Option<u32>,
    /// The painted world on from the start (F3 in the game).
    painted: bool,
    /// The fog of war drawn by the processor, as before 2026-12-06, not by
    /// the graphics card: to compare the two.
    cpu_fog: bool,
}

/// The arguments read; what is wrong with them, if anything is.
fn asked(args: &[String]) -> Result<Asked, String> {
    let flag = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let headless = flag("--headless");
    // A new map every game, unless one is asked for; the headless scenarios
    // keep to map 1 so their pictures can be compared.
    let mut seed = value("--seed").and_then(|v| v.parse().ok()).unwrap_or(if headless { 1 } else { app::fresh_seed() });
    // (In the window a new game takes a new seed each time, unless one is asked for.)
    let fixed = value("--seed").is_some() || value("--map").is_some();
    // A kind of map asked for: the first seed from there that makes one.
    if let Some(key) = value("--map") {
        let kind = MapKind::named(&key).ok_or("--map must be fjord, highlands, lakes or plains")?;
        while MapKind::of(seed) != kind {
            seed += 1;
        }
    }
    // (In a browser the small map, the only one it has: `IN_BROWSER`.)
    let size: usize = value("--size").and_then(|v| v.parse().ok()).unwrap_or(if IN_BROWSER { MAP_SIZES[0] } else { WORLD_SIZE });
    if !size.is_multiple_of(64) || !(256..=16384).contains(&size) {
        return Err("--size must be a multiple of 64 between 256 and 16384".into());
    }
    // How the mountains stand: open land unless asked for.
    let layout = match value("--layout") {
        None => Layout::Open,
        Some(key) => Layout::named(&key).ok_or("--layout must be valley, passes or open")?,
    };
    let town = match value("--town") {
        None => None,
        Some(v) => Some(v.parse::<u32>().ok().filter(|n| (1..=5000).contains(n)).ok_or("--town must be a number of houses, 1 to 5000")?),
    };
    Ok(Asked {
        setup: Setup { layout, size, seed, wave_later: 0 },
        fixed,
        headless,
        scenario: value("--scenario").unwrap_or_else(|| "map".into()),
        ticks: value("--ticks").and_then(|v| v.parse().ok()).unwrap_or(0),
        out: value("--out").unwrap_or_else(|| "shots".into()),
        selftest: value("--selftest"),
        town,
        painted: flag("--painted"),
        cpu_fog: {
            // (The painted trees as before 2026-12-06, to compare.)
            painted::EACH_FRAME.store(flag("--trees-each-frame"), std::sync::atomic::Ordering::Relaxed);
            painted::GROUND_EACH_FRAME.store(flag("--ground-each-frame"), std::sync::atomic::Ordering::Relaxed);
            flag("--cpu-fog")
        },
    })
}

fn main() {
    // In a browser the arguments are the page's (`browser.rs`), and the
    // time is the page's too (`clock`).
    #[cfg(target_arch = "wasm32")]
    let args = {
        ashenfort::clock::set(macroquad::miniquad::date::now);
        browser::args()
    };
    #[cfg(not(target_arch = "wasm32"))]
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help") {
        println!("ashenfort [--seed N] [--size PIXELS] [--map fjord|highlands|lakes|plains] [--layout valley|passes|open]   (no --seed: a new map every game)");
        println!("ashenfort --town HOUSES [--size PIXELS] [--seed N]   (the window on a town ready made, its frame times printed)");
        println!("ashenfort --selftest FILE.png [--town HOUSES] [--painted]   (a picture of the window after 240 frames; --painted: the painted world, F3)");
        println!("ashenfort --headless --scenario map|village|settle|look|ui|gallery|pasture|bench [--ticks N] [--out DIR]");
        return;
    }
    // (`--measure`: where a frame's time goes, `app.rs`.)
    ashenfort::probe::set(args.iter().any(|a| a == "--measure"));
    let asked = match asked(&args) {
        Ok(asked) => asked,
        // (A page's address may say anything: in a browser, what cannot be
        // read is left out and the game opens as it would with no arguments.)
        Err(why) if IN_BROWSER => {
            macroquad::logging::warn!("{why}: the page's arguments are left out");
            asked(&[]).expect("no arguments are good arguments")
        }
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(2);
        }
    };
    // (In the window with no seed asked for, each new game says its own: `app.rs`.)
    if asked.headless || asked.fixed || asked.selftest.is_some() || asked.town.is_some() {
        println!("map: {} (seed {})", MapKind::of(asked.setup.seed).name, asked.setup.seed);
    }
    // (A page has nowhere to write pictures: no headless scenarios in a browser.)
    if asked.headless && !IN_BROWSER {
        ashenfort::headless::run(&ashenfort::headless::Args { scenario: asked.scenario, seed: asked.setup.seed, ticks: asked.ticks, out: asked.out, size: asked.setup.size, layout: asked.setup.layout });
        return;
    }
    app::run(asked.setup, asked.fixed, asked.selftest, asked.town, asked.painted, asked.cpu_fog);
}
