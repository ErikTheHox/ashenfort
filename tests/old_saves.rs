//! Saves made by older builds still load (the owner, 2026-11-24: old saves
//! load, whatever it costs, `save.rs`). `tests/saves/` keeps a save written
//! by the game as it stood on each date in its name, never changed or taken
//! away, with a line beside it of what it held. Each must load with this
//! build, its town mostly standing and its people there, and run on.
//!
//! A change that makes one fail breaks old saves: read it more leniently
//! (`lenient.rs`), or mend what it loads in `Game::after_load`. After a
//! large change to what a save holds, add a save of the game as it is now:
//! `FD_NAME=YYYY-MM-DD cargo test --release --test old_saves -- --ignored`.

use final_defense::config::DAY_TICKS;
use final_defense::headless::build_village;
use final_defense::save;
use final_defense::ui::Session;
use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/saves")
}

/// What a reference save held when written: its buildings and its people.
fn held(line: &str) -> (usize, usize) {
    let n = |key: &str| line.split_whitespace().skip_while(|w| *w != key).nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
    (n("buildings"), n("people"))
}

#[test]
fn every_reference_save_loads_and_runs() {
    let mut saves: Vec<PathBuf> = std::fs::read_dir(folder()).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "fd")).collect();
    saves.sort();
    assert!(!saves.is_empty(), "no reference saves in {}", folder().display());
    for path in saves {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let (buildings, people) = held(&std::fs::read_to_string(path.with_extension("txt")).unwrap_or_default());
        let mut s = save::read_file(&path).unwrap_or_else(|e| panic!("{name} does not load: {e}"));
        let (now_b, now_p) = (s.game.buildings.iter().flatten().count(), s.game.npcs.len());
        println!("{name}: {now_b} of {buildings} buildings, {now_p} of {people} people");
        // (Some may be gone with kinds taken out, or not fit a map made anew.)
        assert!(now_b * 10 >= buildings * 8, "{name}: {now_b} of its {buildings} buildings");
        assert_eq!(now_p, people, "{name}: its people");
        for _ in 0..DAY_TICKS / 2 {
            s.game.tick();
        }
        assert!(s.game.npcs.len() * 10 >= people * 8, "{name}: {} of {people} people half a day on", s.game.npcs.len());
    }
}

/// Writes a reference save of the game as it is now: a village a day old
/// on a small map, as `tests/saves/$FD_NAME.fd`, and what it holds beside
/// it.
#[test]
#[ignore]
fn write_reference_save() {
    let name = std::env::var("FD_NAME").expect("FD_NAME=YYYY-MM-DD");
    let mut s = Session::new(1024, 3);
    build_village(&mut s.game, 512.0, 512.0);
    for _ in 0..DAY_TICKS {
        s.game.tick();
    }
    let path = folder().join(format!("{name}.fd"));
    std::fs::create_dir_all(folder()).unwrap();
    std::fs::write(&path, save::encode(&s)).unwrap();
    let line = format!("buildings {} people {}\n", s.game.buildings.iter().flatten().count(), s.game.npcs.len());
    std::fs::write(path.with_extension("txt"), &line).unwrap();
    println!("wrote {} ({} KB): {line}", path.display(), std::fs::metadata(&path).unwrap().len() / 1024);
}
