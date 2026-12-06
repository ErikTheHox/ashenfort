//! Saves: one the player makes and one made at the start of each day, kept
//! in the player's own folder. A file is a short header the menus can read
//! alone (`peek`), then the game deflated: the camera, the changed chunks of
//! the map's four pixel layers, and the `Game` (with its world's small
//! parts) as CBOR - every struct a map of its fields by name, every enum by
//! its variant's name. Loading makes the map again from its seed and lays
//! the changed chunks back on; the navigation grid is worked out again.
//!
//! A save from another build loads (the owner, 2026-11-24: "sacrifices ...
//! are warranted"): it is read leniently (`lenient`) - fields added are
//! zero, fields gone passed over, a building of a kind gone pulled down
//! (`Game::after_load`). When the map maker has changed since
//! (`MAP_TURN`), the map is made anew from the seed: the changed chunks are
//! not laid back, and the buildings that no longer fit it are pulled down.
//! Saves from before 2026-11-24 (bincode, by position) cannot be read.

use crate::config::CHUNK;
use crate::render::Camera;
use crate::sim::nav::Nav;
use crate::sim::Game;
use crate::time::SEASON_NAMES;
use crate::ui::Session;
use crate::sim::building::{Building, Kind, BRIDGE_HALF_WIDE, BRIDGE_OUT, BRIDGE_WIDEST};
use crate::world::{is_bridge, World, C_BUILDING, C_NONE, MAP_KINDS, M_ASH};
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use std::io::{Read, Write};
use std::path::PathBuf;

/// The map maker's turn: a save keeps its map as a seed, so when a seed
/// makes another map than it did (`world.rs`), the turn is raised, and a
/// save from before has its map made anew (see above). Not for a change a
/// town would not notice under it: the rivers no longer deepening the
/// lakes they cross (2026-11-24) changed only water's depth away from the
/// towns, and a save's own changed chunks are laid back as they were. 4: a
/// valley's floor twice as wide and walled ranges lower (2026-11-25).
/// 5: the stone map, stones under the trees too (2026-11-26).
/// 7: side gorges beside a valley's mouth (2026-11-30). 8: the home hills,
/// one node of each ore near the start, and none by the map's edge or in
/// the opening (2026-12-02). 9: the home hills each their own way from the
/// start (2026-12-03). 10: a valley's gorge through its north or south edge
/// (2026-12-03). Not raised for the forests a fifth thinner (2026-12-05,
/// `FOREST_SHARE`): the owner wanted saved games thinned too, and a save's
/// felled, planted and built-over trees are laid back as they were.
pub const MAP_TURN: u32 = 10;
/// A save's first bytes: those since 2026-11-24, CBOR; and those from
/// before, bincode, which cannot be read.
const MAGIC: &[u8; 8] = b"FDSAVE\x00\x02";
const MAGIC_BINCODE: &[u8; 8] = b"FDSAVE\x00\x01";

/// The player's save and the one made each day - and the peaceful town
/// (the owner, 2026-11-29): a town left to itself for two years with no
/// raids, to try defences and waves on with the debug tools (F8). The game
/// never writes that one: it is made by the headless scenario `peaceful`
/// and laid in the save folder, and the LOAD list offers it while it lies
/// there; saved while played, it goes to the player's save as any game.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slot {
    Save,
    Autosave,
    Peaceful,
}

impl Slot {
    pub fn path(self) -> PathBuf {
        folder().join(match self {
            Slot::Save => "save.fd",
            Slot::Autosave => "autosave.fd",
            Slot::Peaceful => "peaceful.fd",
        })
    }
}

/// Where saves are kept: `%APPDATA%\Ashenfort` on Windows; elsewhere
/// `$XDG_DATA_HOME/ashenfort`, or `~/.local/share/ashenfort`.
pub fn folder() -> PathBuf {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        env("APPDATA").unwrap_or_default().join("Ashenfort")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share"))).unwrap_or_default().join("ashenfort")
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
    /// The day and the people: "Y2 SUMMER 4, 120 PEOPLE".
    pub label: String,
    /// When it was written, in seconds since 1970.
    pub written: u64,
    /// The map maker's turn its map was made with (`MAP_TURN`).
    pub map: u32,
    /// The build that wrote it (the crate's version), for the inspector.
    pub build: String,
    /// A save from before 2026-11-24, which cannot be read.
    #[serde(skip)]
    pub old: bool,
}

impl Header {
    /// Whether this build can load it: any save since 2026-11-24.
    pub fn fits(&self) -> bool {
        !self.old
    }
}

/// A goods' array, `[T; GOODS]` indexed by `Cargo`, kept by each good's
/// name (`#[serde(with = "crate::save::by_good")]`): a good added, taken
/// out or moved does not shift the rest; one added reads as zero.
pub mod by_good {
    use crate::config::GOODS;
    use crate::sim::npc::Cargo;
    use serde::ser::SerializeMap;

    /// Each good's name as a save keeps it.
    pub fn name(c: Cargo) -> String {
        format!("{c:?}")
    }

    /// The good of a name a save keeps, if the game still has it.
    pub fn named(name: &str) -> Option<Cargo> {
        Cargo::ALL.into_iter().find(|&c| self::name(c) == name)
    }

    pub fn serialize<S: serde::Serializer, T: serde::Serialize>(goods: &[T; GOODS], to: S) -> Result<S::Ok, S::Error> {
        let mut map = to.serialize_map(Some(GOODS))?;
        for c in Cargo::ALL {
            map.serialize_entry(&name(c), &goods[c as usize])?;
        }
        map.end()
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de> + Default + Copy>(from: D) -> Result<[T; GOODS], D::Error> {
        let saved: Vec<(String, T)> = super::pairs(from)?;
        let mut goods = [T::default(); GOODS];
        for (n, t) in saved {
            if let Some(c) = named(&n) {
                goods[c as usize] = t;
            }
        }
        Ok(goods)
    }
}

/// A map's entries as pairs, in order.
fn pairs<'de, D: serde::Deserializer<'de>, K: serde::Deserialize<'de>, V: serde::Deserialize<'de>>(from: D) -> Result<Vec<(K, V)>, D::Error> {
    struct Pairs<K, V>(std::marker::PhantomData<(K, V)>);
    impl<'de, K: serde::Deserialize<'de>, V: serde::Deserialize<'de>> serde::de::Visitor<'de> for Pairs<K, V> {
        type Value = Vec<(K, V)>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a map")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some(entry) = map.next_entry()? {
                out.push(entry);
            }
            Ok(out)
        }
    }
    from.deserialize_map(Pairs(std::marker::PhantomData))
}

/// Days of the goods' arrays (`Game::flow_days`), each kept by the goods'
/// names as `by_good`.
pub mod days_by_good {
    use crate::config::GOODS;

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Day(#[serde(with = "super::by_good")] [[u32; 2]; GOODS]);

    pub fn serialize<S: serde::Serializer>(days: &[Vec<[u32; 2]>], to: S) -> Result<S::Ok, S::Error> {
        let days: Vec<Day> = days.iter().map(|d| Day(std::array::from_fn(|k| d.get(k).copied().unwrap_or_default()))).collect();
        serde::Serialize::serialize(&days, to)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<Vec<[u32; 2]>>, D::Error> {
        let days: Vec<Day> = serde::Deserialize::deserialize(from)?;
        Ok(days.into_iter().map(|d| d.0.to_vec()).collect())
    }
}

/// A set of goods kept as a bit for each (`Building::off`), kept as the
/// goods' names.
pub mod good_bits {
    use crate::sim::npc::Cargo;

    pub fn serialize<S: serde::Serializer>(bits: &u64, to: S) -> Result<S::Ok, S::Error> {
        let names: Vec<String> = Cargo::ALL.into_iter().filter(|&c| bits & (1 << c as u64) != 0).map(super::by_good::name).collect();
        serde::Serialize::serialize(&names, to)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<u64, D::Error> {
        let names: Vec<String> = serde::Deserialize::deserialize(from)?;
        Ok(names.iter().filter_map(|n| super::by_good::named(n)).fold(0, |bits, c| bits | 1 << c as u64))
    }
}

/// A farm's yard (`Building::yard`), indexed as `sim::YARD_GOODS`, kept by
/// the goods' names.
pub mod by_yard {
    use crate::sim::YARD_GOODS;
    use serde::ser::SerializeMap;

    pub fn serialize<S: serde::Serializer>(yard: &[u8; 5], to: S) -> Result<S::Ok, S::Error> {
        let mut map = to.serialize_map(Some(yard.len()))?;
        for (c, n) in YARD_GOODS.iter().zip(yard) {
            map.serialize_entry(&super::by_good::name(*c), n)?;
        }
        map.end()
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<[u8; 5], D::Error> {
        let saved: Vec<(String, u8)> = super::pairs(from)?;
        let mut yard = [0; 5];
        for (n, v) in saved {
            if let Some(k) = YARD_GOODS.iter().position(|&c| super::by_good::name(c) == n) {
                yard[k] = v;
            }
        }
        Ok(yard)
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
    /// The bridges' half-width it was written with (`BRIDGE_HALF_WIDE`).
    bridge: f32,
}

/// What follows the header, as read.
#[derive(serde::Deserialize)]
struct BodyIn {
    kind: String,
    cam: (f32, f32, i32),
    chunks: Vec<Chunk>,
    game: Game,
    /// 0 in a save from before 2026-12-06's evening.
    bridge: f32,
}

/// A session's save taken, not yet packed: the magic and the header, and
/// what follows them as CBOR. Taking it needs the game, and so the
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
        label: format!("Y{} {} {}, {} PEOPLE", c.year() + 1, SEASON_NAMES[c.season()], c.day_of_season() + 1, game.npcs.len()),
        written: crate::clock::unix() as u64,
        map: MAP_TURN,
        build: env!("CARGO_PKG_VERSION").to_string(),
        old: false,
    };
    let body = BodyOut { kind, cam: (session.cam.x, session.cam.y, session.cam.zoom), chunks, game, bridge: BRIDGE_HALF_WIDE };
    let mut out = MAGIC.to_vec();
    let mut head = Vec::new();
    ciborium::into_writer(&header, &mut head).unwrap();
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(&head);
    // Into memory first (writing into the deflater is slower), where the last save was.
    let mut raw = SPARE.lock().map(|mut spare| std::mem::take(&mut *spare)).unwrap_or_default();
    raw.clear();
    ciborium::into_writer(&body, &mut raw).unwrap();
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
    if bytes.get(..8) == Some(MAGIC_BINCODE) {
        return Ok((Header { label: "FROM BEFORE SAVES CARRIED OVER".to_string(), written: 0, map: 0, build: String::new(), old: true }, bytes.len()));
    }
    if bytes.get(..8) != Some(MAGIC) {
        return Err(bad());
    }
    let len = u32::from_le_bytes(bytes.get(8..12).ok_or_else(bad)?.try_into().unwrap()) as usize;
    let value: ciborium::Value = ciborium::from_reader(bytes.get(12..12 + len).ok_or_else(bad)?).map_err(|_| bad())?;
    let (header, _) = crate::lenient::read::<Header>(&value).map_err(|_| bad())?;
    Ok((header, 12 + len))
}

/// A session from a save's bytes: the map made again from its seed, the
/// changed chunks laid back on, the navigation grid worked out again.
pub fn decode(bytes: &[u8]) -> Result<Session, String> {
    let (header, at) = header(bytes)?;
    if !header.fits() {
        return Err("TOO OLD: MADE BEFORE SAVES CARRIED OVER".to_string());
    }
    let damaged = || "THE SAVE IS DAMAGED".to_string();
    let mut raw = Vec::new();
    DeflateDecoder::new(&bytes[at..]).read_to_end(&mut raw).map_err(|_| damaged())?;
    let value: ciborium::Value = ciborium::from_reader(&raw[..]).map_err(|_| damaged())?;
    drop(raw);
    let (body, report) = crate::lenient::read::<BodyIn>(&value).map_err(|_| damaged())?;
    drop(value);
    let mut game = body.game;
    let (size, seed) = (game.world.size, game.world.map_seed);
    // (A map kind gone: the first.)
    let kind = MAP_KINDS.iter().find(|k| k.key == body.kind).unwrap_or(&MAP_KINDS[0]);
    // The map made anew when the map maker has changed since: nothing laid
    // back on it of what was done to the old one.
    let map_changed = header.map != MAP_TURN;
    if map_changed {
        game.world.tree_edits.clear();
    }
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
    // The stones as laid; once the town's ground is back on, those mined
    // or built over since are gone from it (`recount_stones`).
    (world.stones, world.stone_count) = (made.stones, made.stone_count);
    world.peaks = made.peaks;
    (world.raid_ways, world.raid_sizes, world.raid_gorge) = (made.raid_ways, made.raid_sizes, made.raid_gorge);
    world.home = made.home.clone();
    // The map made anew: its nodes as made, and those the town's mines
    // stand on kept.
    if map_changed {
        let mined = |&(x, y, ore): &(f32, f32, u8)| game.buildings.iter().flatten().any(|b| b.kind().vein() == Some(ore) && (b.pose.x - x).hypot(b.pose.y - y) < crate::config::NODE_REACH);
        let kept: Vec<(f32, f32, u8)> = world.nodes.iter().copied().filter(mined).filter(|n| !made.nodes.contains(n)).collect();
        world.nodes = made.nodes.clone();
        world.nodes.extend(kept);
    }
    // (A save from before the black powder feature has no sulphur pits, one
    // from before magic no crystal veins: those of its map made anew, as a
    // new game on it would have.)
    for ore in [crate::world::ORE_SULPHUR, crate::world::ORE_CRYSTAL] {
        let pit = |n: &&(f32, f32, u8)| n.2 == ore;
        if !world.nodes.iter().any(|n| pit(&n)) {
            world.nodes.extend(made.nodes.iter().filter(pit).copied());
        }
    }
    for Chunk { at, layer, px } in body.chunks.iter().filter(|_| !map_changed) {
        if *at as usize >= world.made.len() || *layer >= 4 || px.len() != CHUNK * CHUNK {
            return Err(damaged());
        }
        // (A field's pixel of a crop gone, stubble; a grave's, bare ground:
        // `retired_cover`.)
        if *layer == 1 && px.iter().any(|&c| crate::world::retired_cover(c).is_some()) {
            let px: Vec<u8> = px.iter().map(|&c| crate::world::retired_cover(c).unwrap_or(c)).collect();
            world.put_chunk_bytes(*at as usize, 1, &px);
            continue;
        }
        world.put_chunk_bytes(*at as usize, *layer as usize, px);
    }
    // Looks changed since a save may have been made (the owner, 2026-12-06:
    // a yard's planks, a carpenter's and woodwright's work floor, the barn's
    // and the forester's roofs): those standing drawn anew - but one a fire
    // has charred, which keeps its ash, or one not wholly on the map. (On a
    // map made anew `after_load` stamps every building.)
    let redrawn = [Kind::Yard, Kind::StorageYard, Kind::Carpenter, Kind::Woodwright, Kind::Warehouse, Kind::Woodcutter];
    for b in game.buildings.iter().flatten().filter(|b| b.built && !map_changed && redrawn.contains(&b.kind())) {
        let mut keep = false;
        b.pose.pixels(0.0, |x, y, _, _| keep |= !world.inside(x, y) || world.cover[world.idx(x as usize, y as usize)] == M_ASH);
        if !keep {
            b.restamp(world);
        }
    }
    // Bridges laid wider than now (`BRIDGE_HALF_WIDE`; a save that does not
    // say at what width holds them at 17 px, from before 2026-12-06, or 25):
    // one with its deck or rails past its footprint has what lies there, out
    // to the widest a bridge has been, taken up, and all are laid anew - else
    // its old rails and posts would stand beside the deck. (Not one laid
    // narrower: what stands beside it is another building's.)
    if body.bridge != BRIDGE_HALF_WIDE && !map_changed {
        let bridges: Vec<&Building> = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Bridge).collect();
        let out = body.bridge.max(BRIDGE_WIDEST) + BRIDGE_OUT;
        for p in bridges.iter().map(|b| b.pose) {
            let reach = p.front() + out + 1.0;
            let (x0, y0) = ((p.x - reach).floor().max(0.0) as i32, (p.y - reach).floor().max(0.0) as i32);
            let mut band = Vec::new();
            for y in y0..(p.y + reach).ceil() as i32 {
                for x in x0..(p.x + reach).ceil() as i32 {
                    let (u, v) = p.local(x as f32 + 0.5, y as f32 + 0.5);
                    if world.inside(x, y) && u.abs() <= out && v.abs() <= p.front() && !p.contains(x as f32 + 0.5, y as f32 + 0.5, 0.0) {
                        band.push((x as usize, y as usize));
                    }
                }
            }
            if !band.iter().any(|&(x, y)| is_bridge(world.cover[world.idx(x, y)])) {
                continue;
            }
            for (x, y) in band {
                let i = world.idx(x, y);
                if world.cover[i] >= C_BUILDING || is_bridge(world.cover[i]) {
                    world.cover[i] = C_NONE;
                    world.touch(x, y);
                }
            }
        }
        // (All after: one may cross another.)
        for b in bridges {
            if b.built {
                b.restamp(world);
            } else {
                let work = b.pose.build_work().max(1);
                b.pose.stamp(world, b.style, b.progress.min(work) as f32 / work as f32, 0);
            }
        }
    }
    world.recount_stones();
    // A sulphur pit or crystal vein no quarry fits on for its ground (a map
    // made before 2026-12-01, `World::pit_fits`), with none marked on it
    // yet: moved to the nearest spot one fits, clear, within two squares
    // (one in a pocket of rock ringed by mountain found none in its own).
    for k in 0..world.nodes.len() {
        let (x, y, ore) = world.nodes[k];
        let quarried = || game.buildings.iter().flatten().any(|b| b.kind().pit_quarry() && (b.pose.x - x).hypot(b.pose.y - y) < 0.5);
        if (ore == crate::world::ORE_SULPHUR || ore == crate::world::ORE_CRYSTAL) && !world.pit_fits(x, y, false) && !quarried() {
            if let Some((nx, ny)) = world.pit_spot(x, y, 2.0 * crate::config::NODE_CELL as f32) {
                world.nodes[k] = (nx, ny, ore);
            }
        }
    }
    crate::world::progress(0.97, "MAPPING THE WAYS");
    game.nav = Nav::new(&game.world);
    // What another build's save brought that this one has not: buildings of
    // kinds gone, and (the map made anew) those that no longer fit.
    let left_out = game.after_load(&report.lost_buildings, map_changed);
    for (e, name) in &report.unknown {
        eprintln!("the save's {e} {name:?} is not known: read as the first");
    }
    let (x, y, zoom) = body.cam;
    let mut session = Session::with_game(game, Camera { x, y, zoom });
    if left_out > 0 || map_changed {
        let line = if map_changed { format!("THE MAP MADE ANEW - {left_out} BUILDINGS LEFT OUT") } else { format!("{left_out} BUILDINGS OF KINDS GONE LEFT OUT") };
        session.notes.push(crate::ui::Note { title: "A SAVE FROM ANOTHER VERSION".to_string(), line, warn: true, at: None, left: None });
    }
    Ok(session)
}

/// Writes the session to `slot`: to a file beside it first, so a save
/// cut short never spoils the one before.
pub fn write(slot: Slot, session: &Session) -> std::io::Result<()> {
    put(slot, &encode(session))
}

#[cfg(not(target_arch = "wasm32"))]
fn put(slot: Slot, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder())?;
    let (path, part) = (slot.path(), slot.path().with_extension("part"));
    std::fs::File::create(&part)?.write_all(bytes)?;
    std::fs::rename(part, path)
}

/// The bytes of the save in `slot`, if there is one.
#[cfg(not(target_arch = "wasm32"))]
fn bytes_of(slot: Slot) -> Option<Vec<u8>> {
    std::fs::read(slot.path()).ok()
}

// In a browser there are no files: the page keeps one save, the player's
// (`Slot::Save`), in the browser's IndexedDB, and has read it before the
// game started (`web/ashenfort.js`). No autosave there: packing it would
// hold up the one thread at every midnight.
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// How long the page's save is, in bytes: 0 for none.
    fn af_save_len() -> u32;
    /// The page's save written at `at`.
    fn af_save_read(at: *mut u8);
    /// A save for the page to keep in place of its own, `len` bytes at
    /// `at`: 1 if it took it (a page without the function answers 0).
    fn af_save_put(at: *const u8, len: u32) -> u32;
}

#[cfg(target_arch = "wasm32")]
fn put(slot: Slot, bytes: &[u8]) -> std::io::Result<()> {
    if slot == Slot::Save && unsafe { af_save_put(bytes.as_ptr(), bytes.len() as u32) } != 0 {
        Ok(())
    } else {
        Err(std::io::Error::other("the page keeps no such save"))
    }
}

#[cfg(target_arch = "wasm32")]
fn bytes_of(slot: Slot) -> Option<Vec<u8>> {
    let n = if slot == Slot::Save { (unsafe { af_save_len() }) as usize } else { 0 };
    (n > 0).then(|| {
        let mut bytes = vec![0u8; n];
        unsafe { af_save_read(bytes.as_mut_ptr()) };
        bytes
    })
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
    decode(&bytes_of(slot).ok_or("NO SAVE")?)
}

/// The header of the save in `slot`, if there is one.
pub fn peek(slot: Slot) -> Option<Header> {
    #[cfg(not(target_arch = "wasm32"))]
    let head = {
        let mut head = Vec::new();
        std::fs::File::open(slot.path()).ok()?.take(4096).read_to_end(&mut head).ok()?;
        head
    };
    #[cfg(target_arch = "wasm32")]
    let head = bytes_of(slot)?;
    header(&head).ok().map(|(h, _)| h)
}
