//! The painted world's buildings (a test, F3; `dokumentation/painted-plan.md`):
//! which buildings are drawn as a painted picture, and where it lies.
//!
//! Each picture was painted (PixelLab) over the building's plan as the game
//! draws it at its first pose - its door down (dx 0, dy 1), not mirrored -
//! in a square `side` world pixels across, with the pixel the pose stands in
//! at its middle. Only the footprint (`Pose::parts`) is painted: what lies
//! round it - a cottage's kitchen garden, its woodbox and porch, the things
//! by a door - is drawn in the frame as it always was. So the window trims
//! each picture to the footprint, and the frame leaves the footprint open.

use crate::sim::building::{Building, Kind};

pub struct Picture {
    pub kind: Kind,
    /// The cottage's shape it shows (`Pose::house_shape`); 0 for the rest.
    pub house: u8,
    /// The roof it shows, for a home (`Building::style`: a cottage's roof
    /// tier, as it shows); any for the rest, whose roof is only a look.
    pub roof: Option<u8>,
    /// How many world pixels the picture spans, each way.
    pub side: f32,
    pub png: &'static [u8],
}

/// The pictures so far (2026-12-05): the rest of the buildings come in
/// batches (`painted-plan.md`); until then they are drawn as before.
pub const PICTURES: [Picture; 3] = [
    Picture { kind: Kind::TownHall, house: 0, roof: None, side: 64.0, png: include_bytes!("../../assets/painted/buildings/town_hall.png") },
    Picture { kind: Kind::House, house: 1, roof: Some(2), side: 48.0, png: include_bytes!("../../assets/painted/buildings/house_l_tiles.png") },
    Picture { kind: Kind::Tower, house: 0, roof: None, side: 48.0, png: include_bytes!("../../assets/painted/buildings/tower.png") },
];

/// A picture as it lies: which, its middle in the world, its turn (radians,
/// clockwise on the screen) and whether it is mirrored.
#[derive(Clone, Copy)]
pub struct Placed {
    pub picture: usize,
    pub x: f32,
    pub y: f32,
    pub turn: f32,
    pub mirror: bool,
}

/// The picture a building is drawn as in the painted world: only a finished
/// one, and only if there is a picture of it as it stands.
pub fn placed(b: &Building) -> Option<Placed> {
    if !b.built {
        return None;
    }
    let p = b.pose;
    let (house, flip) = if p.kind == Kind::House { p.house_shape() } else { (0, false) };
    let picture = PICTURES.iter().position(|q| q.kind == p.kind && q.house == house && q.roof.is_none_or(|r| r == b.style))?;
    // What lay at (sx, sy) from the pose in the picture lies at
    // pose + s sx (dy, -dx) + sy (dx, dy), s -1 mirrored (`Pose::world`):
    // its middle, half a pixel up and to the left of the pose.
    let s = if p.mirror ^ flip { -1.0 } else { 1.0 };
    let (sx, sy) = (-0.5, -0.5);
    Some(Placed { picture, x: p.x + s * sx * p.dy + sy * p.dx, y: p.y - s * sx * p.dx + sy * p.dy, turn: (-p.dx).atan2(p.dy), mirror: s < 0.0 })
}
