//! The painted world's buildings (a test, F3; `dokumentation/painted-plan.md`):
//! which buildings are drawn as a painted picture, and where it lies.
//!
//! Each picture was painted (PixelLab) over the building's plan as the game
//! draws it at its first pose - its door down (dx 0, dy 1), not mirrored -
//! in a square `side` world pixels across, with the pixel the pose stands in
//! at its middle. Only what stands up of it (roof, walls, chimney) is
//! painted: what lies round it and on the ground - a cottage's beds and
//! kitchen garden, its woodbox and porch, the things by a door - is drawn in
//! the frame as it always was. So the frame leaves only that open, and the
//! window trims each picture to the footprint.
//!
//! Since 2026-12-05 a picture is the game's own plan of what stands up,
//! repainted by PixelLab (an edit by text, its outline kept) and laid back
//! on the plan: so it keeps to it, and a cottage's three roofs to one
//! another (`dokumentation/painted-plan.md`, *Making a picture*). A work
//! floor (a smithy's yard and the like) and what stands on it are the
//! frame's, as a cottage's beds are.

use crate::sim::building::{Building, Kind, FARM_LAYOUT};

pub struct Picture {
    pub kind: Kind,
    /// The cottage's shape it shows (`Pose::house_shape`), or the layout
    /// (`Pose::layout`) for the rest.
    pub form: u8,
    /// The roof it shows, for a home (`Building::style`: a cottage's roof
    /// tier, as it shows); any for the rest, whose roof is only a look.
    pub roof: Option<u8>,
    /// How many world pixels the picture spans, each way.
    pub side: f32,
    /// Its picture's name in `assets/painted/` (`buildings/NAME`): built
    /// into the game, or in a browser fetched (`painted.rs`, `file`).
    pub file: &'static str,
}

/// A picture: of what kind, in what form, under what roof, how many world
/// pixels across, from which file in `assets/painted/buildings/`.
macro_rules! picture {
    ($kind:ident, $form:expr, $roof:expr, $side:expr, $file:literal) => {
        Picture { kind: Kind::$kind, form: $form, roof: $roof, side: $side, file: concat!("buildings/", $file) }
    };
}

/// The pictures (2026-12-05): every building with something standing on it
/// (not the yards nor the training ground, `painted-plan.md`). A
/// cottage in each shape (1 the L, 2 the narrow, 4 the T) under each roof
/// (0 thatch, 1 shingles, 2 tiles), a town house under each; a farm only as
/// farms stand since 2026-11-25 (`FARM_LAYOUT`): one from an older save is
/// drawn as before.
pub static PICTURES: [Picture; 76] = [
    picture!(TownHall, 0, None, 64.0, "town_hall"),
    picture!(Tower, 0, None, 48.0, "tower"),
    picture!(House, 1, Some(0), 48.0, "house_l_thatch"),
    picture!(House, 1, Some(1), 48.0, "house_l_shingles"),
    picture!(House, 1, Some(2), 48.0, "house_l_tiles"),
    picture!(House, 4, Some(0), 48.0, "house_t_thatch"),
    picture!(House, 4, Some(1), 48.0, "house_t_shingles"),
    picture!(House, 4, Some(2), 48.0, "house_t_tiles"),
    picture!(House, 2, Some(0), 48.0, "house_narrow_thatch"),
    picture!(House, 2, Some(1), 48.0, "house_narrow_shingles"),
    picture!(House, 2, Some(2), 48.0, "house_narrow_tiles"),
    picture!(Farm, FARM_LAYOUT, None, 64.0, "farm"),
    picture!(Warehouse, 0, None, 48.0, "barn"),
    picture!(Mill, 0, None, 48.0, "windmill"),
    picture!(Bakery, 0, None, 64.0, "bakery"),
    picture!(Brewery, 0, None, 96.0, "brewery_0"),
    picture!(Brewery, 1, None, 96.0, "brewery_1"),
    picture!(Smithy, 0, None, 64.0, "smithy_0"),
    picture!(Smithy, 1, None, 96.0, "smithy_1"),
    picture!(Smelter, 0, None, 64.0, "smelter"),
    picture!(CharcoalBurner, 0, None, 64.0, "charcoal_burner"),
    picture!(Carpenter, 0, None, 64.0, "carpenter"),
    picture!(Woodwright, 0, None, 64.0, "woodwright"),
    picture!(Tannery, 0, None, 64.0, "tannery"),
    picture!(Spinner, 0, None, 48.0, "spinner"),
    picture!(Weaver, 0, None, 48.0, "weaver"),
    picture!(Leatherworker, 0, None, 64.0, "leatherworker"),
    picture!(TileKiln, 0, None, 64.0, "brick_kiln"),
    picture!(Mason, 0, None, 96.0, "mason"),
    picture!(Weaponsmith, 0, None, 64.0, "weaponsmith"),
    picture!(Arrowsmith, 0, None, 64.0, "fletcher"),
    picture!(Alehouse, 0, None, 64.0, "alehouse_0"),
    picture!(Alehouse, 1, None, 48.0, "alehouse_1"),
    picture!(Alehouse, 2, None, 48.0, "alehouse_2"),
    picture!(TownHouse, 0, Some(0), 48.0, "town_house_thatch"),
    picture!(TownHouse, 0, Some(1), 48.0, "town_house_shingles"),
    picture!(TownHouse, 0, Some(2), 48.0, "town_house_tiles"),
    picture!(Market, 0, None, 32.0, "market"),
    picture!(FirePit, 0, None, 32.0, "fire_pit"),
    picture!(TownPlanner, 0, None, 48.0, "town_planner"),
    picture!(Woodcutter, 0, None, 48.0, "forester"),
    picture!(Forager, 0, None, 48.0, "forager"),
    picture!(Hunter, 0, None, 48.0, "hunter"),
    picture!(HayCutter, 0, None, 48.0, "hay_cutter"),
    picture!(Logistics, 0, None, 96.0, "hauler"),
    picture!(FireBrigade, 0, None, 48.0, "fire_brigade"),
    picture!(PavingYard, 0, None, 64.0, "paving_yard"),
    picture!(Mine, 0, None, 96.0, "stone_quarry"),
    picture!(CoalMine, 0, None, 96.0, "coal_mine"),
    picture!(IronMine, 0, None, 96.0, "iron_mine"),
    picture!(SulphurMine, 0, None, 96.0, "sulphur_quarry"),
    picture!(CrystalMine, 0, None, 96.0, "crystal_mine"),
    picture!(MushroomFarm, 0, None, 64.0, "mushroom_farm"),
    picture!(ClayPit, 0, None, 64.0, "clay_pit"),
    picture!(SheepFarm, 0, None, 128.0, "sheep_farm"),
    picture!(PigFarm, 0, None, 128.0, "pig_farm"),
    picture!(Stable, 0, None, 128.0, "horse_farm"),
    picture!(Dock, 0, None, 96.0, "fishery_0"),
    picture!(Dock, 1, None, 96.0, "fishery_1"),
    picture!(Garrison, 0, None, 64.0, "garrison"),
    picture!(Armory, 0, None, 48.0, "armory"),
    picture!(ArrowSupply, 0, None, 32.0, "arrow_supply"),
    picture!(Ballista, 0, None, 32.0, "ballista"),
    picture!(CannonTower, 0, None, 32.0, "cannon_tower"),
    picture!(MageTower, 0, None, 48.0, "mage_tower"),
    picture!(ThunderMortar, 0, None, 32.0, "thunder_mortar"),
    picture!(Gate, 0, None, 48.0, "gatehouse"),
    picture!(PowderMaker, 0, None, 48.0, "powder_maker"),
    picture!(CannonMaker, 0, None, 64.0, "cannon_maker"),
    picture!(BombForge, 0, None, 48.0, "bomb_forge"),
    picture!(ExplosiveStorage, 0, None, 48.0, "explosive_storage"),
    picture!(StoneCircle, 0, None, 64.0, "stone_circle"),
    picture!(FieldCamp, 0, None, 32.0, "field_camp"),
    picture!(Tent, 0, None, 32.0, "tent"),
    picture!(CampFire, 0, None, 32.0, "camp_fire"),
    picture!(WoodPile, 0, None, 32.0, "wood_pile"),
];

/// A picture as it lies: which, its middle in the world, its turn (radians,
/// clockwise on the screen) and whether it is mirrored; and how much of it
/// stands - 1 finished, less on a site (its work done so far), drawn from
/// the picture's top so far down it.
#[derive(Clone, Copy)]
pub struct Placed {
    pub picture: usize,
    pub x: f32,
    pub y: f32,
    pub turn: f32,
    pub mirror: bool,
    pub built: f32,
}

/// The picture a building is drawn as in the painted world, if there is a
/// picture of it as it stands: a finished one, or a site going up (since
/// 2026-12-05, the owner: the sites looked "like the belong to the old
/// game") - not a wall's, stakes' or a gatehouse's, laid along their line.
pub fn placed(b: &Building) -> Option<Placed> {
    let p = b.pose;
    let built = if b.built { 1.0 } else if p.kind.laid() { return None } else { (b.progress as f32 / p.kind.build_work().max(1) as f32).clamp(0.0, 1.0) };
    let (form, flip) = if p.kind == Kind::House { p.house_shape() } else { (p.layout(), false) };
    let picture = PICTURES.iter().position(|q| q.kind == p.kind && q.form == form && q.roof.is_none_or(|r| r == b.style))?;
    // What lay at (sx, sy) from the pose in the picture lies at
    // pose + s sx (dy, -dx) + sy (dx, dy), s -1 mirrored (`Pose::world`):
    // its middle, half a pixel up and to the left of the pose.
    let s = if p.mirror ^ flip { -1.0 } else { 1.0 };
    let (sx, sy) = (-0.5, -0.5);
    Some(Placed { picture, x: p.x + s * sx * p.dy + sy * p.dx, y: p.y - s * sx * p.dx + sy * p.dy, turn: (-p.dx).atan2(p.dy), mirror: s < 0.0, built })
}
