//! Works out the layout of what a save holds, so a save from a build whose
//! types differ is refused rather than misread (`src/save.rs`): a hash of
//! every struct and enum that derives serde's Deserialize, and of every type
//! alias, with comments and spacing left out. Changes to the game's code
//! elsewhere leave it, and older saves, as they are.

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=src");
    let mut files = Vec::new();
    walk(Path::new("src"), &mut files);
    files.sort();
    let mut text = String::new();
    for file in files {
        let src = plain(&fs::read_to_string(&file).unwrap());
        let mut rest = src.as_str();
        while let Some(i) = rest.find("serde::Deserialize") {
            let end = item_end(&rest[i..]);
            text.push_str(&rest[i..i + end]);
            rest = &rest[i + end..];
        }
        for line in src.lines().filter(|l| l.starts_with("pubtype") || l.starts_with("type")) {
            text.push_str(line);
        }
    }
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    println!("cargo:rustc-env=SAVE_LAYOUT={hash:016x}");
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The source without comments, and each line without spaces.
fn plain(src: &str) -> String {
    src.lines().map(|l| l.split("//").next().unwrap().split_whitespace().collect::<String>() + "\n").collect()
}

/// Where the item that starts in `s` ends: past the brace that closes its
/// body, or the semicolon after a tuple struct's fields.
fn item_end(s: &str) -> usize {
    let start = ["struct", "enum"].iter().filter_map(|k| s.find(k)).min().unwrap_or(0);
    let mut depth = 0;
    for (i, c) in s[start..].char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => {
                depth -= 1;
                if depth == 0 && c == '}' {
                    return start + i + 1;
                }
            }
            ';' if depth == 0 => return start + i + 1,
            _ => {}
        }
    }
    s.len()
}
