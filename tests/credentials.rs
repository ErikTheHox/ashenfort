//! The sound's Content Credentials stay with it (ASSETS.md): every `NAME.ogg` under
//! `assets/audio/` has a `NAME.c2pa` beside it holding Stability's own credentials, and says
//! in its own comments that a machine made it. (That each `.c2pa` is right for its Ogg, hash
//! and signatures, is `python3 tools/stability.py check`: it needs c2patool.) A sound from
//! another source needs its own rule here - and terms that let its file lie in the repository.

use std::fs;
use std::path::Path;

fn holds(all: &[u8], part: &[u8]) -> bool {
    all.windows(part.len()).any(|w| w == part)
}

#[test]
fn every_sound_has_its_credentials_beside_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio");
    for folder in ["sfx", "music"] {
        // (A copy without its sound builds a silent game: nothing to look at then.)
        let Ok(files) = fs::read_dir(root.join(folder)) else { continue };
        for entry in files.flatten() {
            let path = entry.path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            match path.extension().and_then(|e| e.to_str()) {
                Some("ogg") => {
                    let ogg = fs::read(&path).unwrap();
                    // The comments are in the Ogg's first pages.
                    let head = &ogg[..ogg.len().min(65536)];
                    assert!(holds(head, b"DIGITAL_SOURCE_TYPE=http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia"), "{name} does not say in its comments that a machine made it");
                    assert!(holds(head, b"SOURCE=Stability AI"), "{name} does not say in its comments what made it");
                    let beside = path.with_extension("c2pa");
                    let credentials = fs::read(&beside).unwrap_or_else(|_| panic!("{name} has no credentials beside it (tools/stability.py writes them)"));
                    assert!(holds(&credentials, b"Stability AI"), "the credentials beside {name} do not hold Stability's");
                    assert!(holds(&credentials, b"trainedAlgorithmicMedia"), "the credentials beside {name} do not say a machine made it");
                }
                Some("c2pa") => assert!(path.with_extension("ogg").exists(), "{name} is the credentials of no sound"),
                _ => panic!("{name}: neither a sound nor its credentials"),
            }
        }
    }
}
