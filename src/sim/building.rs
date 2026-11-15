//! Buildings: rotated rectangles rasterised once into the world's cover layer.

use super::sweep::Sweep;
use crate::config::*;
use crate::rng::hash01;
use crate::world::*;

/// "No building" in the u16 references villagers keep.
pub const NONE: u16 = u16::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    TownHall,
    House,
    Farm,
    FirePit,
    Woodcutter,
    Hunter,
    Mine,
    CoalMine,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::TownHall => "TOWN HALL",
            Kind::House => "HOUSE",
            Kind::Farm => "FARM",
            Kind::FirePit => "FIRE PIT",
            Kind::Woodcutter => "WOODCUTTER",
            Kind::Hunter => "HUNTER",
            Kind::Mine => "STONE MINE",
            Kind::CoalMine => "COAL MINE",
        }
    }

    /// Half extents in pixels: (along the front edge, front to back).
    pub fn half(self) -> (f32, f32) {
        match self {
            Kind::TownHall => (15.0, 10.0),
            Kind::House => (6.5, 4.5),
            Kind::Farm => (8.0, 5.5),
            Kind::FirePit => (3.5, 3.5),
            Kind::Woodcutter | Kind::Hunter => (5.5, 4.0),
            Kind::Mine | Kind::CoalMine => (6.5, 5.0),
        }
    }

    /// Ticks of labour it takes to build one.
    pub fn build_work(self) -> u32 {
        match self {
            Kind::TownHall => 900,
            Kind::House => 500,
            Kind::Farm => 700,
            Kind::FirePit => 160,
            Kind::Woodcutter | Kind::Hunter => 360,
            Kind::Mine | Kind::CoalMine => 700,
        }
    }

    /// How many villagers can work on one site at a time.
    pub fn max_builders(self) -> u8 {
        match self {
            Kind::TownHall => 6,
            Kind::Farm => 4,
            Kind::FirePit => 2,
            _ => 3,
        }
    }

    /// How many villagers it employs once built.
    pub fn jobs(self) -> u8 {
        match self {
            Kind::Farm => 4,
            Kind::Mine | Kind::CoalMine => 3,
            Kind::Woodcutter | Kind::Hunter => 2,
            _ => 0,
        }
    }

    /// The ground a mine digs out, if this is a mine.
    pub fn quarries(self) -> Option<u8> {
        match self {
            Kind::Mine => Some(G_ROCK),
            Kind::CoalMine => Some(G_COAL),
            _ => None,
        }
    }

    /// Hubs are destinations many villagers share; each gets a flow field.
    pub fn is_hub(self) -> bool {
        self != Kind::House
    }

    /// How far (in cells) a hub's flow field reaches.
    pub fn field_radius(self) -> usize {
        match self {
            Kind::TownHall => HALL_RADIUS,
            Kind::Woodcutter | Kind::Hunter => LODGE_RADIUS,
            _ => HUB_RADIUS,
        }
    }
}

/// Where a building stands and which way its door faces. (dx, dy) is a unit vector.
#[derive(Clone, Copy)]
pub struct Pose {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Pose {
    /// Local coordinates of a world point: u runs along the front edge, v toward the door.
    #[inline]
    pub fn local(&self, px: f32, py: f32) -> (f32, f32) {
        let (rx, ry) = (px - self.x, py - self.y);
        (-rx * self.dy + ry * self.dx, rx * self.dx + ry * self.dy)
    }

    #[inline]
    pub fn contains(&self, px: f32, py: f32, margin: f32) -> bool {
        let (u, v) = self.local(px, py);
        let (hw, hd) = self.kind.half();
        if self.kind == Kind::FirePit {
            u * u + v * v <= (hw + margin) * (hw + margin)
        } else {
            u.abs() <= hw + margin && v.abs() <= hd + margin
        }
    }

    /// True if the straight walk from `a` to `b` passes through the footprint
    /// (treated as its bounding rectangle).
    pub fn crosses(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (hw, hd) = self.kind.half();
        let (au, av) = self.local(a.0, a.1);
        let (bu, bv) = self.local(b.0, b.1);
        // Clip the segment against the two slabs of the rectangle.
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p, d, h) in [(au, bu - au, hw), (av, bv - av, hd)] {
            if d.abs() < 1e-6 {
                if p.abs() > h {
                    return false;
                }
            } else {
                let (ta, tb) = ((-h - p) / d, (h - p) / d);
                t0 = t0.max(ta.min(tb));
                t1 = t1.min(ta.max(tb));
                if t0 > t1 {
                    return false;
                }
            }
        }
        true
    }

    /// Calls `f(x, y, u, v)` for every pixel whose centre lies inside the footprint
    /// grown by `margin`.
    pub fn pixels(&self, margin: f32, mut f: impl FnMut(i32, i32, f32, f32)) {
        let (hw, hd) = self.kind.half();
        let r = (hw * hw + hd * hd).sqrt() + margin + 1.0;
        for py in (self.y - r).floor() as i32..=(self.y + r).ceil() as i32 {
            for px in (self.x - r).floor() as i32..=(self.x + r).ceil() as i32 {
                let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
                if self.contains(cx, cy, margin) {
                    let (u, v) = self.local(cx, cy);
                    f(px, py, u, v);
                }
            }
        }
    }

    /// Material of the footprint pixel at local (u, v). Roof slopes are shaded by
    /// how much they face the light, which comes from the north-west.
    fn material(&self, style: u8, u: f32, v: f32) -> u8 {
        let (hw, hd) = self.kind.half();
        use std::f32::consts::FRAC_1_SQRT_2;
        const L: (f32, f32) = (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
        let front = self.dx * L.0 + self.dy * L.1;
        let right = -self.dy * L.0 + self.dx * L.1;
        let shade = |facing: f32| -> u8 {
            if facing > 0.25 {
                0
            } else if facing < -0.25 {
                2
            } else {
                1
            }
        };
        let edge = u.abs() > hw - 1.0 || v.abs() > hd - 1.0;
        match self.kind {
            Kind::FirePit => {
                let d = (u * u + v * v).sqrt();
                if d > 2.3 {
                    M_STONE
                } else if d < 1.3 {
                    M_EMBER
                } else {
                    M_ASH
                }
            }
            Kind::House => {
                if v > hd - 1.0 && u.abs() < 1.0 {
                    M_DOOR
                } else if edge {
                    M_EDGE
                } else if (hw * 0.45..hw * 0.45 + 2.0).contains(&u) && (-hd * 0.55..-hd * 0.55 + 2.0).contains(&v) {
                    M_CHIMNEY
                } else if v.abs() < 0.5 {
                    M_RIDGE
                } else {
                    M_ROOF + style * 3 + shade(front * v.signum())
                }
            }
            Kind::Woodcutter | Kind::Hunter => {
                if v > hd - 1.0 && u.abs() < 1.0 {
                    M_DOOR
                } else if edge {
                    M_EDGE
                } else if u > hw - 4.0 {
                    // A stack of logs, or hides stretched to dry.
                    if self.kind == Kind::Woodcutter { M_LOGS } else { M_HIDE }
                } else if v.abs() < 0.5 {
                    M_RIDGE
                } else {
                    M_ROOF + if self.kind == Kind::Woodcutter { 3 } else { 9 } + shade(front * v.signum())
                }
            }
            Kind::Mine | Kind::CoalMine => {
                if v > hd - 1.0 && u.abs() < 1.5 {
                    M_DOOR
                } else if edge {
                    M_EDGE
                } else if u.abs() > hw - 2.0 || v.abs() > hd - 2.0 {
                    M_STONE
                } else if u < -1.0 {
                    // The shaft.
                    M_ASH
                } else if self.kind == Kind::CoalMine {
                    M_ORE
                } else {
                    M_ROOF + 9 + shade(front * v.signum())
                }
            }
            Kind::Farm => {
                if v > hd - 1.0 && u.abs() < 2.0 {
                    M_DOOR
                } else if edge {
                    M_EDGE
                } else if u > hw - 4.5 {
                    // Open hay store at one end of the barn.
                    M_HAY
                } else if v.abs() < 0.5 {
                    M_RIDGE
                } else {
                    M_ROOF + 9 + shade(front * v.signum())
                }
            }
            Kind::TownHall => {
                if v > hd - 1.0 && u.abs() < 1.5 {
                    M_DOOR
                } else if edge {
                    M_EDGE
                } else if u.abs() > hw - 2.0 || v.abs() > hd - 2.0 {
                    M_STONE
                } else if u.abs() < 1.5 && v.abs() < 1.5 {
                    M_BANNER
                } else if u.abs() < 4.5 {
                    // Cross gable over the entrance.
                    if u.abs() < 0.5 { M_RIDGE } else { M_ROOF + 6 + shade(right * u.signum()) }
                } else if v.abs() < 0.5 {
                    M_RIDGE
                } else {
                    M_ROOF + 6 + shade(front * v.signum())
                }
            }
        }
    }

    /// The centre of the first navigation cell in front of the door that is
    /// entirely free of this building, other buildings and water.
    pub fn find_door(&self, world: &World) -> Option<(u16, u16)> {
        let (_, hd) = self.kind.half();
        let c = CELL as i32;
        let mut t = hd + 2.5;
        while t < hd + 16.0 {
            let (px, py) = (self.x + self.dx * t, self.y + self.dy * t);
            let (cx, cy) = ((px / c as f32).floor() as i32, (py / c as f32).floor() as i32);
            let mut free = true;
            for yy in cy * c..cy * c + c {
                for xx in cx * c..cx * c + c {
                    if !world.inside(xx, yy) || self.contains(xx as f32 + 0.5, yy as f32 + 0.5, 0.0) {
                        free = false;
                    } else {
                        let i = world.idx(xx as usize, yy as usize);
                        free &= world.cover[i] < C_BUILDING && !is_water(world.ground[i]);
                    }
                }
            }
            if free {
                return Some(((cx * c + c / 2) as u16, (cy * c + c / 2) as u16));
            }
            t += 1.0;
        }
        None
    }

    /// Checks that the building fits here; returns its door point.
    pub fn can_place(&self, world: &World, buildings: &[Option<Building>]) -> Result<(u16, u16), &'static str> {
        let edge = 24.0;
        let s = world.size as f32;
        if self.x < edge || self.y < edge || self.x > s - edge || self.y > s - edge {
            return Err("TOO CLOSE TO THE EDGE");
        }
        let mut reason = None;
        self.pixels(0.0, |x, y, _, _| {
            let i = world.idx(x as usize, y as usize);
            if is_water(world.ground[i]) {
                reason = Some("CANNOT BUILD ON WATER");
            } else if !can_build(world.ground[i]) {
                reason = Some("TOO WET TO BUILD HERE");
            } else if world.cover[i] >= C_BUILDING {
                reason = Some("SOMETHING IS IN THE WAY");
            }
        });
        if let Some(r) = reason {
            return Err(r);
        }
        let door = self.find_door(world).ok_or("NO ROOM FOR THE DOOR")?;
        // Do not wall in a neighbour's door.
        let c = CELL as i32;
        for b in buildings.iter().flatten() {
            if (b.pose.x - self.x).abs() > 80.0 || (b.pose.y - self.y).abs() > 80.0 {
                continue;
            }
            let (cx, cy) = (b.door.0 as i32 / c * c, b.door.1 as i32 / c * c);
            for yy in cy..cy + c {
                for xx in cx..cx + c {
                    if self.contains(xx as f32 + 0.5, yy as f32 + 0.5, 0.0) {
                        return Err("BLOCKS A DOOR");
                    }
                }
            }
        }
        Ok(door)
    }

    /// Prepares the ground for a new site: the trees around it are cleared and
    /// a patch of bare earth marks the door.
    pub fn clear_ground(&self, world: &mut World, door: (u16, u16)) {
        self.pixels(2.5, |x, y, _, _| {
            if world.inside(x, y) {
                let i = world.idx(x as usize, y as usize);
                world.canopy[i] = 0;
            }
        });
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                let (x, y) = (door.0 as i32 + dx, door.1 as i32 + dy);
                if dx * dx + dy * dy <= 6 && world.inside(x, y) && world.cover[world.idx(x as usize, y as usize)] < C_BUILDING {
                    world.add_wear(x as usize, y as usize, 150);
                }
            }
        }
    }

    /// Writes the building into the world. `progress` (0..=1) is how much of it
    /// stands: the rest shows as bare earth inside a timber frame.
    pub fn stamp(&self, world: &mut World, style: u8, progress: f32) {
        let (hw, hd) = self.kind.half();
        self.pixels(0.0, |x, y, u, v| {
            let i = world.idx(x as usize, y as usize);
            let rim = if self.kind == Kind::FirePit { u * u + v * v > 5.3 } else { u.abs() > hw - 1.0 || v.abs() > hd - 1.0 };
            world.cover[i] = if hash01(x as u32, y as u32, 57) < progress {
                self.material(style, u, v)
            } else if rim {
                M_FRAME
            } else {
                M_SITE
            };
            world.wear[i] = 0;
        });
    }

    /// Records how warm the building is (0 = cold) in the wear layer beneath
    /// it, where the renderer reads it: a warm roof sheds snow, and a fire
    /// without fuel shows dead embers.
    pub fn set_heat(&self, world: &mut World, heat: u8) {
        self.pixels(0.0, |x, y, _, _| {
            let i = world.idx(x as usize, y as usize);
            if world.cover[i] >= C_BUILDING {
                world.wear[i] = heat;
            }
        });
    }

    /// Removes the building, leaving bare earth that grows over as its wear decays.
    pub fn unstamp(&self, world: &mut World) {
        self.pixels(0.0, |x, y, _, _| {
            let i = world.idx(x as usize, y as usize);
            if world.cover[i] >= C_BUILDING {
                world.cover[i] = C_NONE;
                world.wear[i] = 0;
                world.add_wear(x as usize, y as usize, 150);
            }
        });
    }
}

pub struct Building {
    pub pose: Pose,
    pub door: (u16, u16),
    /// Villagers living here (houses) or working here (farms).
    pub residents: u8,
    pub workers: u8,
    /// Unique per building ever placed; slots in the building list are reused.
    pub serial: u32,
    pub style: u8,
    /// A site until the villagers have put in `Kind::build_work` ticks of labour.
    pub built: bool,
    pub progress: u32,
    pub builders: u8,
    /// Warmth: a house with fuel in winter, a fire pit with wood. 0 = cold.
    pub heat: u8,
    /// Fields of a farm, or the rock face of a mine.
    pub sweep: Option<Sweep>,
}

impl Building {
    pub fn kind(&self) -> Kind {
        self.pose.kind
    }

    pub fn door_px(&self) -> (f32, f32) {
        (self.door.0 as f32, self.door.1 as f32)
    }
}
