//! Lists the sound effects there are (`assets/audio/sfx/*.ogg`) for the
//! window to build in (`src/audio.rs`), so the game builds with any of them,
//! or none, made yet.

use std::fs;
use std::path::Path;

fn main() {
    sound_list();
}

/// `$OUT_DIR/sounds.rs`: every sound effect's name and bytes.
fn sound_list() {
    let dir = Path::new("assets/audio/sfx");
    println!("cargo:rerun-if-changed=assets/audio/sfx");
    let mut names: Vec<String> = fs::read_dir(dir).map_or(Vec::new(), |d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".ogg").map(str::to_string)).collect());
    names.sort();
    let abs = fs::canonicalize(dir).unwrap_or_default();
    let mut out = String::from("/// The sound effects built in: name, and the Ogg file's bytes.\npub static SFX: &[(&str, &[u8])] = &[\n");
    for n in names {
        out += &format!("    ({n:?}, include_bytes!({:?})),\n", abs.join(format!("{n}.ogg")));
    }
    out += "];\n";
    // And the music, played streamed.
    let dir = Path::new("assets/audio/music");
    println!("cargo:rerun-if-changed=assets/audio/music");
    let mut names: Vec<String> = fs::read_dir(dir).map_or(Vec::new(), |d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".ogg").map(str::to_string)).collect());
    names.sort();
    let abs = fs::canonicalize(dir).unwrap_or_default();
    out += "/// The music built in: name, and the Ogg file's bytes.\npub static MUSIC: &[(&str, &[u8])] = &[\n";
    for n in names {
        out += &format!("    ({n:?}, include_bytes!({:?})),\n", abs.join(format!("{n}.ogg")));
    }
    out += "];\n";
    fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("sounds.rs"), out).unwrap();
}
