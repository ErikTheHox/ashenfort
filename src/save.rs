//! Saves: one the player makes and one made at the start of each day, kept
//! in the player's own folder. A file is a short header the menus can read
//! alone (`peek`), then the game deflated: the camera, the changed chunks of
//! the map's four pixel layers, and the `Game` (with its world's small
//! parts) as bincode. Loading makes the map again from its seed and lays the
//! changed chunks back on; the navigation grid is worked out again.
//!
//! A save carries `LAYOUT`, worked out from the source of every type it
//! holds (`build.rs`). A save whose layout is not this build's is refused.

use crate::config::CHUNK;
use crate::render::Camera;
use crate::sim::nav::Nav;
use crate::sim::Game;
use crate::time::SEASON_NAMES;
use crate::ui::Session;
use crate::world::{World, MAP_KINDS};
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use std::io::{Read, Write};
use std::path::PathBuf;

/// The layout of what a save holds, for this build; and after it the map
/// maker's turn - a save keeps its map as a seed, so when a seed makes
/// another map than it did (`world.rs`), the turn is raised and the saves
/// from before are refused like those of another layout.
pub const LAYOUT: &str = concat!(env!("SAVE_LAYOUT"), "-map3");
const MAGIC: &[u8; 8] = b"FDSAVE\x00\x01";

/// The player's save and the one made each day.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slot {
    Save,
    Autosave,
}

impl Slot {
    pub fn path(self) -> PathBuf {
        folder().join(match self {
            Slot::Save => "save.fd",
            Slot::Autosave => "autosave.fd",
        })
    }
}

/// Where saves are kept: `%APPDATA%\FinalDefense` on Windows; elsewhere
/// `$XDG_DATA_HOME/final-defense`, or `~/.local/share/final-defense`.
pub fn folder() -> PathBuf {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        env("APPDATA").unwrap_or_default().join("FinalDefense")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share"))).unwrap_or_default().join("final-defense")
    }
}

/// The ten longest-held towns on this machine (`sim::score`), from
/// `scores.txt` in the save folder: none if there is no such file.
pub fn scores() -> Vec<crate::sim::score::Score> {
    std::fs::read_to_string(folder().join("scores.txt")).map(|t| t.lines().filter_map(crate::sim::score::Score::parse).collect()).unwrap_or_default()
}

/// A fallen town's score put into the table and the table written back:
/// the table, and where the town came in it (None: not in the ten).
pub fn record(score: crate::sim::score::Score) -> (Vec<crate::sim::score::Score>, Option<usize>) {
    let mut table = scores();
    let at = crate::sim::score::rank(&mut table, score);
    let text: String = table.iter().map(|s| s.line() + "\n").collect();
    if let Err(e) = std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(folder().join("scores.txt"), text)) {
        eprintln!("could not keep the scores: {e}");
    }
    (table, at)
}

/// What the menus show of a save without loading it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Header {
    pub layout: String,
    /// The day and the people: "Y2 SUMMER 4, 120 PEOPLE".
    pub label: String,
    /// When it was written, in seconds since 1970.
    pub written: u64,
}

impl Header {
    /// Whether this build can load it.
    pub fn fits(&self) -> bool {
        self.layout == LAYOUT
    }
}

/// A `Vec<u8>` written and read as one block (`#[serde(with =
/// "crate::save::bytes")]`). The file holds the same bytes as serde's own
/// way would put there - a count, then the bytes - but that hands them over
/// one at a time: a town of 500's 26 MB of flow fields took 30 ms so.
pub mod bytes {
    pub fn serialize<S: serde::Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
        struct Block;
        impl serde::de::Visitor<'_> for Block {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a block of bytes")
            }
            fn visit_byte_buf<E>(self, bytes: Vec<u8>) -> Result<Vec<u8>, E> {
                Ok(bytes)
            }
            fn visit_bytes<E>(self, bytes: &[u8]) -> Result<Vec<u8>, E> {
                Ok(bytes.to_vec())
            }
        }
        from.deserialize_byte_buf(Block)
    }
}

/// A chunk of one of the map's four pixel layers, changed since the map was
/// made: which chunk, which layer, its pixels.
#[derive(serde::Serialize, serde::Deserialize)]
struct Chunk {
    at: u32,
    layer: u8,
    #[serde(with = "bytes")]
    px: Vec<u8>,
}

/// What follows the header, as written.
#[derive(serde::Serialize)]
struct BodyOut<'a> {
    kind: &'static str,
    cam: (f32, f32, i32),
    chunks: Vec<Chunk>,
    game: &'a Game,
}

/// What follows the header, as read.
#[derive(serde::Deserialize)]
struct BodyIn {
    kind: String,
    cam: (f32, f32, i32),
    chunks: Vec<Chunk>,
    game: Game,
}

/// A session's save taken, not yet packed: the magic and the header, and
/// what follows them as bincode. Taking it needs the game, and so the
/// frame's thread; packing it (`Taken::pack`, most of the work) does not.
pub struct Taken {
    head: Vec<u8>,
    raw: Vec<u8>,
}

/// The buffer the last save was taken into, kept for the next: fresh memory
/// for a town of 500's 40 MB costs more than writing them does (16 ms of 25).
static SPARE: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// The session as a save's bytes. Only a world made from a seed can be
/// saved (`Game::new`, which works out `World::made`).
pub fn encode(session: &Session) -> Vec<u8> {
    take(session).pack()
}

/// The session's save, taken (`Taken`).
pub fn take(session: &Session) -> Taken {
    let (game, world) = (&session.game, &session.game.world);
    assert_eq!(world.made.len(), (world.size / CHUNK).pow(2), "only a map made from a seed can be saved");
    let now = world.chunk_hashes();
    let chunks = (0..now.len() * 4).filter(|&k| now[k / 4][k % 4] != world.made[k / 4][k % 4]).map(|k| Chunk { at: k as u32 / 4, layer: (k % 4) as u8, px: world.chunk_bytes(k / 4, k % 4) }).collect();
    let kind = MAP_KINDS.iter().find(|k| k.name == world.kind).map_or("", |k| k.key);
    let c = &game.clock;
    let header = Header {
        layout: LAYOUT.to_string(),
        label: format!("Y{} {} {}, {} PEOPLE", c.year() + 1, SEASON_NAMES[c.season()], c.day_of_season() + 1, game.npcs.len()),
        written: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()),
    };
    let body = BodyOut { kind, cam: (session.cam.x, session.cam.y, session.cam.zoom), chunks, game };
    let mut out = MAGIC.to_vec();
    let head = bincode::serialize(&header).unwrap();
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(&head);
    // Into memory first (bincode writes too slowly into the deflater), where the last save was.
    let mut raw = SPARE.lock().map(|mut spare| std::mem::take(&mut *spare)).unwrap_or_default();
    raw.clear();
    bincode::serialize_into(&mut raw, &body).unwrap();
    Taken { head: out, raw }
}

impl Taken {
    /// The save's bytes: the header, then the rest deflated.
    pub fn pack(self) -> Vec<u8> {
        let mut deflate = DeflateEncoder::new(self.head, Compression::fast());
        deflate.write_all(&self.raw).unwrap();
        if let Ok(mut spare) = SPARE.lock() {
            *spare = self.raw;
        }
        deflate.finish().unwrap()
    }
}

/// The header at the start of a save's bytes.
fn header(bytes: &[u8]) -> Result<(Header, usize), String> {
    let bad = || "NOT A SAVE".to_string();
    if bytes.get(..8) != Some(MAGIC) {
        return Err(bad());
    }
    let len = u32::from_le_bytes(bytes.get(8..12).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let header: Header = bincode::deserialize(bytes.get(12..12 + len).ok_or_else(bad)?).map_err(|_| bad())?;
    Ok((header, 12 + len))
}

/// A session from a save's bytes: the map made again from its seed, the
/// changed chunks laid back on, the navigation grid worked out again.
pub fn decode(bytes: &[u8]) -> Result<Session, String> {
    let (header, at) = header(bytes)?;
    if !header.fits() {
        return Err("MADE WITH ANOTHER VERSION".to_string());
    }
    let mut raw = Vec::new();
    DeflateDecoder::new(&bytes[at..]).read_to_end(&mut raw).map_err(|_| "THE SAVE IS DAMAGED".to_string())?;
    let body: BodyIn = bincode::deserialize(&raw).map_err(|_| "THE SAVE IS DAMAGED".to_string())?;
    drop(raw);
    let mut game = body.game;
    let (size, seed) = (game.world.size, game.world.map_seed);
    let kind = MAP_KINDS.iter().find(|k| k.key == body.kind).ok_or("THE SAVE IS DAMAGED")?;
    let mut made = World::generate_laid(size, seed, kind, game.world.layout);
    // As `Game::new` left it when it noted each chunk's hashes.
    made.find_nodes();
    crate::world::progress(0.95, "LAYING THE TOWN BACK DOWN");
    let world = &mut game.world;
    world.made = made.chunk_hashes();
    (world.ground, world.cover, world.wear, world.canopy, world.kind) = (made.ground, made.cover, made.wear, made.canopy, made.kind);
    // The trees as grown, and every square changed since laid back on.
    (world.trees, world.tree_record) = (made.trees, true);
    for (&cell, &packed) in &world.tree_edits {
        if let Some(t) = world.trees.get_mut(cell as usize) {
            *t = packed;
        }
    }
    for Chunk { at, layer, px } in &body.chunks {
        if *at as usize >= world.made.len() || *layer >= 4 || px.len() != CHUNK * CHUNK {
            return Err("THE SAVE IS DAMAGED".to_string());
        }
        world.put_chunk_bytes(*at as usize, *layer as usize, px);
    }
    crate::world::progress(0.97, "MAPPING THE WAYS");
    game.nav = Nav::new(&game.world);
    let (x, y, zoom) = body.cam;
    Ok(Session::with_game(game, Camera { x, y, zoom }))
}

/// Writes the session to `slot`: to a file beside it first, so a save
/// cut short never spoils the one before.
pub fn write(slot: Slot, session: &Session) -> std::io::Result<()> {
    put(slot, &encode(session))
}

fn put(slot: Slot, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder())?;
    let (path, part) = (slot.path(), slot.path().with_extension("part"));
    std::fs::File::create(&part)?.write_all(bytes)?;
    std::fs::rename(part, path)
}

/// `write`, the frame held up only while the save is taken: it is packed
/// and written on a thread of its own (the autosave, as a day begins - a
/// quarter of a second in a town of 500, two thirds of it the packing).
pub fn write_behind(slot: Slot, session: &Session) {
    let taken = take(session);
    std::thread::spawn(move || {
        if let Err(e) = put(slot, &taken.pack()) {
            eprintln!("could not write the save: {e}");
        }
    });
}

/// The session saved in a file anywhere (the save inspector).
pub fn read_file(path: &std::path::Path) -> Result<Session, String> {
    decode(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)
}

/// The session in `slot`.
pub fn read(slot: Slot) -> Result<Session, String> {
    decode(&std::fs::read(slot.path()).map_err(|_| "NO SAVE".to_string())?)
}

/// The header of the save in `slot`, if there is one.
pub fn peek(slot: Slot) -> Option<Header> {
    let mut head = Vec::new();
    std::fs::File::open(slot.path()).ok()?.take(4096).read_to_end(&mut head).ok()?;
    header(&head).ok().map(|(h, _)| h)
}
