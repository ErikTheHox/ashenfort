//! Saves: a game saved and loaded is the game it was saved from, and a save
//! from a build whose types differ is refused.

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
        let people = loaded.game.npcs.len();
        assert!(people > 10, "{people} people");
        for _ in 0..DAY_TICKS {
            loaded.game.tick();
        }
        assert!(loaded.game.npcs.len() >= people - 2, "{} of {people} people a day on", loaded.game.npcs.len());
        assert_eq!(loaded.game.world.layout, s.game.world.layout);
    }
}

/// A save whose layout is not this build's is refused, and its header still
/// reads, so the menus can say why.
#[test]
fn a_save_from_another_version_is_refused() {
    let mut bytes = save::encode(&Session::new(256, 3));
    let at = bytes.windows(save::LAYOUT.len()).position(|w| w == save::LAYOUT.as_bytes()).unwrap();
    bytes[at] = if bytes[at] == b'0' { b'1' } else { b'0' };
    assert_eq!(save::decode(&bytes).err().as_deref(), Some("MADE WITH ANOTHER VERSION"));
    assert_eq!(save::decode(b"not a save at all").err().as_deref(), Some("NOT A SAVE"));
}
