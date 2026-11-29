//! Lists the sound effects there are (`assets/audio/sfx/*.ogg`) for the
//! window to build in (`src/audio.rs`), so the game builds with any of them,
//! or none, made yet. For a browser (`wasm32`) only their names are built
//! in: there the page fetches the files (`src/audio_web.rs`).

use std::fs;
use std::path::Path;

fn main() {
    sound_list();
}

/// `$OUT_DIR/sounds.rs`: every sound effect's name and bytes.
fn sound_list() {
    // (In a browser the files are the page's to fetch: no bytes built in.)
    let named_only = std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let bytes = |file: std::path::PathBuf| if named_only { String::from("&[]") } else { format!("include_bytes!({file:?})") };
    let dir = Path::new("assets/audio/sfx");
    println!("cargo:rerun-if-changed=assets/audio/sfx");
    let mut names: Vec<String> = fs::read_dir(dir).map_or(Vec::new(), |d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".ogg").map(str::to_string)).collect());
    names.sort();
    let abs = fs::canonicalize(dir).unwrap_or_default();
    let mut out = String::from("/// The sound effects built in: name, and the Ogg file's bytes (none in a browser).\npub static SFX: &[(&str, &[u8])] = &[\n");
    for n in names {
        out += &format!("    ({n:?}, {}),\n", bytes(abs.join(format!("{n}.ogg"))));
    }
    out += "];\n";
    // And the music, played streamed.
    let dir = Path::new("assets/audio/music");
    println!("cargo:rerun-if-changed=assets/audio/music");
    let mut names: Vec<String> = fs::read_dir(dir).map_or(Vec::new(), |d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".ogg").map(str::to_string)).collect());
    names.sort();
    let abs = fs::canonicalize(dir).unwrap_or_default();
    out += "/// The music built in: name, and the Ogg file's bytes (none in a browser).\npub static MUSIC: &[(&str, &[u8])] = &[\n";
    for n in names {
        out += &format!("    ({n:?}, {}),\n", bytes(abs.join(format!("{n}.ogg"))));
    }
    out += "];\n";
    fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("sounds.rs"), out).unwrap();
}
