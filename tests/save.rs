//! Saves: a game saved and loaded is the game it was saved from, and a save
//! from another build of the game loads as much of it as fits.

use ashenfort::config::DAY_TICKS;
use ashenfort::headless::build_village;
use ashenfort::save;
use ashenfort::sim::Setup;
use ashenfort::ui::Session;
use ashenfort::world::Layout;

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
        let whole = ashenfort::sim::nav::Nav::new(&s.game.world);
        let off = whole.cost.iter().zip(&s.game.nav.cost).filter(|(a, b)| a != b).count();
        println!("{off} of {} cells differ from the running game's grid", whole.cost.len());
        assert!(whole.cost == loaded.game.nav.cost, "the navigation grid");
        assert_eq!((loaded.cam.x, loaded.cam.y), (s.cam.x, s.cam.y));
        assert!(body(&save::encode(&loaded)) == body(&bytes), "saved again, the same bytes");
        // (Its villagers: not those moving away, who walk on.)
        let villagers = |g: &ashenfort::sim::Game| g.npcs.iter().filter(|n| !n.guest).count();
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
    let on_map = |w: &ashenfort::world::World| (0..w.stones.len()).filter(|&c| w.stone(c).is_some()).collect::<Vec<usize>>();
    let w = &mut s.game.world;
    let cells = on_map(w);
    assert!(cells.len() > 20, "{} stones", cells.len());
    let under = cells.iter().filter_map(|&c| w.stone(c)).filter(|st| w.canopy[w.idx(st.x as usize, st.y as usize)] != 0).count();
    assert!(under > 0, "some under the trees");
    let gone = cells[cells.len() / 2];
    assert!(w.mine_stone(gone) > 0);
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

/// A save made before a look changed (the owner, 2026-12-06: a yard's edge
/// in planks, a low rail till then) loads with the look of now: a large
/// yard standing in it, its edge the old rail, is drawn anew with planks.
#[test]
fn a_saves_yard_is_drawn_anew_with_planks() {
    use ashenfort::sim::building::{Kind, Pose};
    use ashenfort::world::{M_PLANK, M_RAIL, M_YARD};
    let mut s = Session::new(1024, 3);
    build_village(&mut s.game, 512.0, 512.0);
    let pose = Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 700.5, y: 400.5, dx: 0.0, dy: 1.0 };
    let i = s.game.place_built(pose).expect("a large yard");
    let mut edge = Vec::new();
    s.game.buildings[i as usize].as_ref().unwrap().pose.pixels(0.0, |x, y, _, _| edge.push((x as usize, y as usize)));
    let w = &mut s.game.world;
    let plank = |c: u8| (M_PLANK..M_PLANK + 3).contains(&c);
    edge.retain(|&(x, y)| plank(w.cover[w.idx(x, y)]));
    // (As a save from before has it: the edge a rail, the planks' inner row earth.)
    for &(x, y) in &edge {
        let k = w.idx(x, y);
        w.cover[k] = M_RAIL;
    }
    let loaded = save::decode(&save::encode(&s)).expect("loads");
    let w = &loaded.game.world;
    assert!(!edge.is_empty() && edge.iter().all(|&(x, y)| plank(w.cover[w.idx(x, y)])), "its edge planks again");
    assert!(w.cover[w.idx(700, 400)] == M_YARD, "its earth as it was");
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

/// Every kind of tower loads as itself (the owner, 2026-11-30: "make sure in
/// a test that cannon towers are not loaded as any other tower"): a bow
/// tower, a ballista and a cannon tower, each standing alone and each set
/// onto a built stone wall, their stores filled (`fill_tower_ammo`), saved
/// and loaded - each comes back the same kind, in the same place, on the
/// wall where it stood on one, with what it had to shoot.
#[test]
fn every_kind_of_tower_loads_as_itself() {
    use ashenfort::render::Camera;
    use ashenfort::sim::building::{Kind, Pose};
    use ashenfort::sim::npc::Cargo;
    use ashenfort::sim::Game;
    let pose = |kind: Kind, x: f32, y: f32, dy: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy };
    let kinds = [Kind::Tower, Kind::Ballista, Kind::CannonTower];
    // (A map made from a seed: only such a map is saved.)
    let mut game = Game::new(1024, 3);
    (game.autonomy, game.locks_off, game.raids) = (false, true, false);
    let (sx, sy) = game.world.start();
    game.place_built(pose(Kind::TownHall, sx, sy, 1.0)).unwrap();
    // Where there is room, nearest a spot.
    let place = |game: &mut Game, kind: Kind, (x, y): (f32, f32)| (0..400).find_map(|k| game.place_built(pose(kind, x + (k % 20) as f32 * 12.0 - 120.0, y + (k / 20) as f32 * 12.0 - 120.0, 1.0)).ok()).expect("room for a tower");
    let mut towers: Vec<(u16, Kind)> = kinds.iter().enumerate().map(|(k, &kind)| (place(&mut game, kind, (sx - 150.0 + 150.0 * k as f32, sy - 150.0)), kind)).collect();
    let plan = game.plan_line(Kind::StoneWall, (sx - 300.0, sy + 200.0), None, (sx + 300.0, sy + 200.0), false);
    let line = game.place_line(plan, true).unwrap();
    let samples: Vec<(f32, f32)> = game.lines[line as usize].as_ref().unwrap().samples.iter().map(|p| (p.x, p.y)).collect();
    for (k, &kind) in kinds.iter().enumerate() {
        let at = samples[samples.len() * (k + 1) / 4];
        let on = game.fit_tower(pose(kind, at.0, at.1, -1.0));
        towers.push((game.place_built(on).unwrap(), kind));
    }
    let on_wall = |g: &Game| g.lines[line as usize].as_ref().map_or(Vec::new(), |l| l.towers.clone());
    assert_eq!(on_wall(&game).len(), 3, "the three set onto the wall");
    assert!(game.fill_tower_ammo() > 0);
    let seen = |g: &Game, i: u16| g.buildings[i as usize].as_ref().map(|b| (b.kind(), b.built, b.pose.x, b.pose.y, b.goods[Cargo::Arrows as usize], b.goods[Cargo::Bolts as usize], b.goods[Cargo::FireShells as usize]));
    let before: Vec<_> = towers.iter().map(|&(i, _)| seen(&game, i)).collect();
    let walled = on_wall(&game);
    let loaded = save::decode(&save::encode(&Session::with_game(game, Camera { x: 512.0, y: 512.0, zoom: 1 }))).unwrap();
    for (k, &(i, kind)) in towers.iter().enumerate() {
        let now = seen(&loaded.game, i);
        assert_eq!(now.map(|t| t.0), Some(kind), "tower {k} loads as a {kind:?}");
        assert_eq!(now, before[k], "tower {k} ({kind:?}) as it was saved");
    }
    assert_eq!(on_wall(&loaded.game), walled, "on the wall as before");
    let of = |g: &Game, kind: Kind| g.buildings.iter().flatten().filter(|b| b.kind() == kind).count();
    for kind in kinds {
        assert_eq!(of(&loaded.game, kind), 2, "two {kind:?}s, no more, no fewer");
    }
}

/// A save from when bridges were wider (25 px, the afternoon of 2026-12-06;
/// the owner, that evening: "make the thinner like 30% thinner") loads with
/// its bridges at today's width: the old rails and posts past the footprint
/// taken up, the bridge itself as it is laid now. One that was no wider
/// keeps what stands beside it.
#[test]
fn a_saves_wider_bridge_is_laid_anew_at_its_width() {
    use ashenfort::sim::building::{Kind, BRIDGE_OUT, BRIDGE_WIDEST};
    use ashenfort::world::{is_bridge, C_BUILDING, C_RAIL, G_WATER};
    let mut s = Session::new(1024, 3);
    build_village(&mut s.game, 512.0, 512.0);
    // (A river across, east of the village.)
    for y in 380..420 {
        for x in 780..900 {
            let i = s.game.world.idx(x, y);
            (s.game.world.ground[i], s.game.world.cover[i], s.game.world.canopy[i]) = (G_WATER, 0, 0);
        }
    }
    let pose = s.game.bridge_across((840.5, 370.5), (840.5, 430.5)).unwrap_or_else(|(_, e)| panic!("no bridge: {e}"));
    assert_eq!(pose.kind, Kind::Bridge);
    let i = s.game.place_built(pose).expect("built");
    let laid = s.game.world.cover.clone();
    // (As a save from then has it: rails and posts past today's footprint.)
    let band: Vec<usize> = {
        let w = &s.game.world;
        let p = s.game.buildings[i as usize].as_ref().unwrap().pose;
        (0..w.size * w.size)
            .filter(|&k| {
                let (x, y) = ((k % w.size) as f32 + 0.5, (k / w.size) as f32 + 0.5);
                let (u, v) = p.local(x, y);
                u.abs() <= BRIDGE_WIDEST + BRIDGE_OUT && v.abs() <= p.front() && !p.contains(x, y, 0.0)
            })
            .collect()
    };
    assert!(!band.is_empty());
    for &k in &band {
        s.game.world.cover[k] = C_RAIL;
    }
    let (head, mut body) = unpack(&save::encode(&s));
    let ciborium::Value::Map(m) = &mut body else { panic!("a map") };
    m.retain(|(k, _)| k.as_text() != Some("bridge"));
    let loaded = save::decode(&pack(&head, &body)).expect("loads");
    let w = &loaded.game.world;
    assert!(band.iter().all(|&k| !is_bridge(w.cover[k]) && w.cover[k] < C_BUILDING), "nothing of the old width left");
    assert!(w.cover == laid, "the bridge as it is laid now, the rest as it was");
    // (One laid no wider, from before the width was kept: what stands
    // beside it is another building's, and stays.)
    for &k in &band {
        s.game.world.cover[k] = laid[k];
    }
    s.game.world.cover[band[0]] = C_BUILDING;
    let (head, mut body) = unpack(&save::encode(&s));
    let ciborium::Value::Map(m) = &mut body else { panic!("a map") };
    m.retain(|(k, _)| k.as_text() != Some("bridge"));
    let loaded = save::decode(&pack(&head, &body)).expect("loads");
    assert_eq!(loaded.game.world.cover[band[0]], C_BUILDING, "a building's pixel beside a bridge no wider");
}
