//! Saves: a game saved and loaded is the game it was saved from, and a save
//! from another build of the game loads as much of it as fits.

use final_defense::config::DAY_TICKS;
use final_defense::headless::build_village;
use final_defense::save;
use final_defense::sim::Setup;
use final_defense::ui::Session;
use final_defense::world::Layout;

/// A save's bytes after its header (the header holds when it was written).
fn body(bytes: &[u8]) -> &[u8] {
    let n = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    &bytes[12 + n..]
}

/// A village a day old, saved and loaded: everything a save keeps comes back
/// the same (saving it again gives the same bytes), the map's changed chunks
/// are laid back on the map made again from its seed, and the navigation
/// grid is made again as it was. The loaded game runs on.
#[test]
fn a_saved_game_loads_as_it_was() {
    // (On open land, and in a valley: a save keeps how its map was laid out.)
    for mut s in [Session::new(1024, 3), Session::start(&Setup { layout: Layout::Valley, ..Setup::plain(1024, 3) })] {
        build_village(&mut s.game, 512.0, 512.0);
        for _ in 0..DAY_TICKS {
            s.game.tick();
        }
        let bytes = save::encode(&s);
        let mut loaded = save::decode(&bytes).unwrap();
        let (a, b) = (&s.game.world, &loaded.game.world);
        assert!(a.ground == b.ground && a.cover == b.cover && a.wear == b.wear && a.canopy == b.canopy, "the map's pixels");
        assert!(a.trees == b.trees && !a.tree_edits.is_empty(), "the tree map, with the trees felled and planted since it was made");
        // (The running game's grid is patched as things change, so it may lag a
        // little behind one made whole from the same world.)
        let whole = final_defense::sim::nav::Nav::new(&s.game.world);
        let off = whole.cost.iter().zip(&s.game.nav.cost).filter(|(a, b)| a != b).count();
        println!("{off} of {} cells differ from the running game's grid", whole.cost.len());
        assert!(whole.cost == loaded.game.nav.cost, "the navigation grid");
        assert_eq!((loaded.cam.x, loaded.cam.y), (s.cam.x, s.cam.y));
        assert!(body(&save::encode(&loaded)) == body(&bytes), "saved again, the same bytes");
        // (Its villagers: travellers passing through walk on.)
        let villagers = |g: &final_defense::sim::Game| g.npcs.iter().filter(|n| !n.guest).count();
        let people = villagers(&loaded.game);
        assert!(people > 10, "{people} people");
        for _ in 0..DAY_TICKS {
            loaded.game.tick();
        }
        assert!(villagers(&loaded.game) >= people - 2, "{} of {people} people a day on", villagers(&loaded.game));
        assert_eq!(loaded.game.world.layout, s.game.world.layout);
    }
}

/// The stone map (since 2026-11-26): made from the seed - some stones under
/// the trees - and a stone mined is still gone once saved and loaded, the
/// others all there.
#[test]
fn a_mined_stone_stays_gone() {
    let mut s = Session::new(1024, 3);
    let on_map = |w: &final_defense::world::World| (0..w.stones.len()).filter(|&c| w.stone(c).is_some()).collect::<Vec<usize>>();
    let w = &mut s.game.world;
    let cells = on_map(w);
    assert!(cells.len() > 20, "{} stones", cells.len());
    let under = cells.iter().filter_map(|&c| w.stone(c)).filter(|st| w.canopy[w.idx(st.x as usize, st.y as usize)] != 0).count();
    assert!(under > 0, "some under the trees");
    let gone = cells[cells.len() / 2];
    assert!(w.mine_stone(gone, false) > 0);
    let loaded = save::decode(&save::encode(&s)).unwrap();
    let after = on_map(&loaded.game.world);
    assert!(!after.contains(&gone), "the mined stone is gone");
    assert_eq!(after.len(), cells.len() - 1, "the others all there");
}

/// A save from before saves carried over (bincode, by position) is
/// refused, and its header still reads, so the menus can say why.
#[test]
fn a_save_from_before_saves_carried_over_is_refused() {
    let mut bytes = save::encode(&Session::new(256, 3));
    bytes[7] = 1;
    assert_eq!(save::decode(&bytes).err().as_deref(), Some("TOO OLD: MADE BEFORE SAVES CARRIED OVER"));
    assert_eq!(save::decode(b"not a save at all").err().as_deref(), Some("NOT A SAVE"));
}

/// A save's header and body as CBOR values, and back.
fn unpack(bytes: &[u8]) -> (ciborium::Value, ciborium::Value) {
    use std::io::Read;
    let n = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let head = ciborium::from_reader(&bytes[12..12 + n]).unwrap();
    let mut raw = Vec::new();
    flate2::read::DeflateDecoder::new(&bytes[12 + n..]).read_to_end(&mut raw).unwrap();
    (head, ciborium::from_reader(&raw[..]).unwrap())
}

fn pack(head: &ciborium::Value, body: &ciborium::Value) -> Vec<u8> {
    use std::io::Write;
    let mut h = Vec::new();
    ciborium::into_writer(head, &mut h).unwrap();
    let mut out = b"FDSAVE\x00\x02".to_vec();
    out.extend_from_slice(&(h.len() as u32).to_le_bytes());
    out.extend_from_slice(&h);
    let mut raw = Vec::new();
    ciborium::into_writer(body, &mut raw).unwrap();
    let mut z = flate2::write::DeflateEncoder::new(out, flate2::Compression::fast());
    z.write_all(&raw).unwrap();
    z.finish().unwrap()
}

/// A map value's entry by its key's name.
fn entry<'a>(v: &'a mut ciborium::Value, key: &str) -> &'a mut ciborium::Value {
    let ciborium::Value::Map(m) = v else { panic!("not a map: {key}") };
    &mut m.iter_mut().find(|(k, _)| k.as_text() == Some(key)).unwrap_or_else(|| panic!("no {key}")).1
}

/// A save as another build of the game would have written it - a field it
/// had not got yet, fields it had that this one has not, a building of a
/// kind this one has not (spearmen's garrisons, taken out 2026-11-23), a good
/// this one has not and one it had not - loads: the rest of the town as it
/// was, that building pulled down, and the game runs on. With the map maker
/// changed since, it loads on a map made anew, the buildings that no longer
/// fit it left out.
#[test]
fn a_save_from_another_build_loads() {
    use ciborium::Value;
    let mut s = Session::new(1024, 3);
    build_village(&mut s.game, 512.0, 512.0);
    for _ in 0..DAY_TICKS / 2 {
        s.game.tick();
    }
    let built = s.game.buildings.iter().flatten().count();
    let people = s.game.npcs.len();
    let (mut head, mut body) = unpack(&save::encode(&s));
    let game = entry(&mut body, "game");
    // Fields this build has that the save has not, and the save's own.
    let Value::Array(npcs) = entry(game, "npcs") else { panic!() };
    for n in npcs.iter_mut() {
        let Value::Map(m) = n else { panic!() };
        m.retain(|(k, _)| k.as_text() != Some("worn_out"));
        m.push((Value::Text("mood_of_old".into()), Value::Integer(3.into())));
    }
    let Value::Map(g) = game else { panic!() };
    g.push((Value::Text("a_field_long_gone".into()), Value::Array(vec![Value::Bool(true)])));
    // A building of a kind gone, and goods this build has not and had not.
    let Value::Array(buildings) = entry(game, "buildings") else { panic!() };
    let last = buildings.iter_mut().rev().find(|b| !b.is_null()).unwrap();
    *entry(entry(last, "pose"), "kind") = Value::Text("Spearmen".into());
    let Value::Map(goods) = entry(last, "goods") else { panic!() };
    goods.retain(|(k, _)| k.as_text() != Some("Wood"));
    goods.push((Value::Text("Spears".into()), Value::Integer(9.into())));
    let mut loaded = save::decode(&pack(&head, &body)).expect("another build's save loads");
    assert_eq!(loaded.game.buildings.iter().flatten().count(), built - 1, "the spearmen's garrison pulled down, the rest standing");
    assert_eq!(loaded.game.npcs.len(), people, "everyone back");
    assert!(loaded.notes.iter().any(|n| n.line.contains("1 BUILDINGS")), "the player told");
    for _ in 0..DAY_TICKS / 2 {
        loaded.game.tick();
    }
    assert!(loaded.game.npcs.len() >= people - 2, "the town runs on");
    // The map maker changed since: a map made anew from the seed, where one
    // more building no longer fits (moved to the map's edge).
    *entry(&mut head, "map") = Value::Integer(2.into());
    let game = entry(&mut body, "game");
    let Value::Array(buildings) = entry(game, "buildings") else { panic!() };
    let first = buildings.iter_mut().filter(|b| !b.is_null()).nth(1).unwrap();
    *entry(entry(first, "pose"), "x") = Value::Float(4.0);
    let mut anew = save::decode(&pack(&head, &body)).expect("loads on a map made anew");
    let kept = anew.game.buildings.iter().flatten().count();
    assert_eq!(kept, built - 2, "all but the spearmen's and the one at the edge");
    assert!(anew.notes.iter().any(|n| n.line.contains("MAP MADE ANEW")));
    for _ in 0..DAY_TICKS / 2 {
        anew.game.tick();
    }
}
