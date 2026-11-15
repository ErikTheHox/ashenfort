//! The player's side of the game: camera, build tools and the HUD. Knows nothing
//! about windows; it is fed an `Input` each frame and draws into a `Frame`.

use crate::config::*;
use crate::render::font::{text, text_shadow, text_width};
use crate::render::{Camera, Frame, Renderer};
use crate::sim::building::{Building, Kind, Pose};
use crate::sim::land::Soil;
use crate::sim::{Command, Game};
use crate::time::SEASON_NAMES;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    None,
    Build(Kind),
    Bulldoze,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Pause,
    Speed(usize),
    Tool(Tool),
    Cancel,
    Help,
    FaceHall,
}

/// What the player did this frame. Mouse position is in framebuffer pixels.
#[derive(Default)]
pub struct Input {
    pub mx: i32,
    pub my: i32,
    pub left_pressed: bool,
    pub left_down: bool,
    pub right_down: bool,
    pub middle_down: bool,
    /// +1 = zoom in one step, -1 = zoom out.
    pub wheel: i32,
    /// Direction held on the keyboard, each component -1, 0 or 1.
    pub pan: (f32, f32),
    pub rotate: f32,
    pub keys: Vec<Key>,
}

/// The build bar. Before there is a town hall it offers only that; afterwards
/// everything else.
const BAR: [(&str, Tool); 9] = [
    ("T TOWN HALL", Tool::Build(Kind::TownHall)),
    ("H HOUSE", Tool::Build(Kind::House)),
    ("F FARM", Tool::Build(Kind::Farm)),
    ("P FIRE", Tool::Build(Kind::FirePit)),
    ("L WOOD", Tool::Build(Kind::Woodcutter)),
    ("U HUNT", Tool::Build(Kind::Hunter)),
    ("M MINE", Tool::Build(Kind::Mine)),
    ("C COAL", Tool::Build(Kind::CoalMine)),
    ("X CLEAR", Tool::Bulldoze),
];
const BUTTON_H: i32 = 11;
const TOP_BAR: i32 = 16;

const HELP: [&str; 14] = [
    "YOU MARK THE SITES. THE PEOPLE DO THE BUILDING,",
    "AND BUILD FOR THEMSELVES WHEN THEY LACK SOMETHING.",
    "",
    "WASD / ARROWS / RIGHT-DRAG   MOVE THE VIEW",
    "MOUSE WHEEL                  ZOOM",
    "H F P L U M C                HOUSE, FARM, FIRE PIT, WOODCUTTER,",
    "                             HUNTER, STONE MINE, COAL MINE",
    "X                            REMOVE A BUILDING OR SITE",
    "CLICK                        MARK THE SITE",
    "PRESS AND DRAG               AIM THE DOOR, RELEASE TO MARK",
    "Q  E                         TURN IT      R  FACE THE TOWN HALL",
    "RIGHT CLICK / ESC            PUT THE TOOL AWAY",
    "SPACE  PAUSE                 1 2 3 4  SPEED",
    "F2  PIXEL SIZE     F11  FULLSCREEN     F1  CLOSE HELP",
];

const INK: [u8; 3] = [222, 214, 196];
const DIM: [u8; 3] = [150, 142, 128];
const WARN: [u8; 3] = [255, 190, 120];
const PANEL: [u8; 3] = [18, 16, 16];

pub struct Session {
    pub game: Game,
    pub cam: Camera,
    pub renderer: Renderer,
    pub tool: Tool,
    pub paused: bool,
    pub speed: usize,
    pub help: bool,
    /// Facing of the building being placed, in radians; follows the hall until turned by hand.
    angle: f32,
    face_hall: bool,
    /// Where the mouse went down with a build tool: the building goes there,
    /// and dragging away from it aims the door.
    anchor: Option<(f32, f32)>,
    message: String,
    message_time: f32,
    ticks_owed: f32,
    /// Mouse position while a pan drag is in progress, and whether it has moved.
    drag: Option<(i32, i32)>,
    dragged: bool,
    right_was_down: bool,
    /// Deaths already reported: starved, frozen.
    seen: (u32, u32),
}

impl Session {
    pub fn new(size: usize, seed: u64) -> Session {
        let centre = size as f32 / 2.0;
        Session {
            game: Game::new(size, seed),
            cam: Camera { x: centre, y: centre, zoom: 1 },
            renderer: Renderer::new(),
            tool: Tool::None,
            paused: false,
            speed: 0,
            help: false,
            angle: std::f32::consts::FRAC_PI_2,
            face_hall: true,
            anchor: None,
            message: String::new(),
            message_time: 0.0,
            ticks_owed: 0.0,
            drag: None,
            dragged: false,
            right_was_down: false,
            seen: (0, 0),
        }
    }

    fn say(&mut self, message: &str) {
        self.message = message.to_string();
        self.message_time = 2.5;
    }

    /// The tools on offer right now.
    fn bar(&self) -> &'static [(&'static str, Tool)] {
        if self.game.hall.is_none() { &BAR[..1] } else { &BAR[1..] }
    }

    /// One frame: handle input, advance the simulation, draw. `dt` in seconds.
    pub fn frame(&mut self, input: &Input, dt: f32, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let bar = self.bar();
        for key in &input.keys {
            match *key {
                Key::Pause => self.paused = !self.paused,
                Key::Speed(i) => {
                    self.speed = i.min(SPEEDS.len() - 1);
                    self.paused = false;
                }
                // Only what the bar offers can be picked.
                Key::Tool(t) if bar.iter().any(|b| b.1 == t) => self.tool = if self.tool == t { Tool::None } else { t },
                Key::Tool(_) => {}
                Key::Cancel if self.help => self.help = false,
                Key::Cancel => self.tool = Tool::None,
                Key::Help => self.help = !self.help,
                Key::FaceHall => self.face_hall = true,
            }
        }

        // Build bar: buttons as wide as the window allows.
        let button_w = ((fw as i32 - 4) / bar.len() as i32 - 2).min(if bar.len() == 1 { 52 } else { 38 });
        let bar_x = (fw as i32 - (bar.len() as i32 * (button_w + 2) - 2)) / 2;
        let bar_y = fh as i32 - BUTTON_H - 2;
        let hover = (0..bar.len()).find(|&i| {
            let x = bar_x + i as i32 * (button_w + 2);
            (x..x + button_w).contains(&input.mx) && (bar_y..bar_y + BUTTON_H).contains(&input.my)
        });
        let over_ui = hover.is_some() || input.my < TOP_BAR;
        if input.left_pressed
            && let Some(i) = hover
        {
            self.tool = if self.tool == bar[i].1 { Tool::None } else { bar[i].1 };
        }

        self.move_camera(input, dt, fw, fh);

        // Tool under the cursor.
        let (wx, wy) = self.cam.to_world(fw, fh, input.mx, input.my);
        let mut ghost = None;
        match self.tool {
            Tool::Build(kind) => {
                if input.left_pressed && !over_ui {
                    self.anchor = Some((wx, wy));
                }
                // The building stands where the mouse went down; dragging away
                // from there aims its door.
                let (x, y) = self.anchor.unwrap_or((wx, wy));
                let (ax, ay) = (wx - x, wy - y);
                let aiming = ax * ax + ay * ay > (3 * self.cam.zoom).pow(2) as f32;
                if aiming {
                    self.face_hall = false;
                    self.angle = ay.atan2(ax);
                } else if input.rotate != 0.0 {
                    self.face_hall = false;
                    self.angle += input.rotate * 2.4 * dt;
                } else if self.face_hall
                    && let Some(Some(hall)) = self.game.hall.map(|h| self.game.buildings[h as usize].as_ref())
                {
                    let (dx, dy) = (hall.pose.x - x, hall.pose.y - y);
                    if dx * dx + dy * dy > 4.0 {
                        self.angle = dy.atan2(dx);
                    }
                }
                let pose = Pose { kind, x, y, dx: self.angle.cos(), dy: self.angle.sin() };
                ghost = Some((pose, self.game.check_place(&pose).err()));
                if self.anchor.is_some() && !input.left_down {
                    self.anchor = None;
                    match self.game.apply(Command::Place(pose)) {
                        Ok(()) if kind == Kind::TownHall => self.tool = Tool::None,
                        Ok(()) => {}
                        Err(why) => self.say(why),
                    }
                }
            }
            Tool::Bulldoze if input.left_pressed && !over_ui => {
                if let Err(why) = self.game.apply(Command::Bulldoze(wx, wy)) {
                    self.say(why);
                }
            }
            _ => {}
        }
        if !matches!(self.tool, Tool::Build(_)) {
            self.anchor = None;
        }

        // Simulation.
        if !self.paused {
            self.ticks_owed += dt * TICKS_PER_SEC as f32 * SPEEDS[self.speed] as f32;
            let n = (self.ticks_owed as u32).min(40);
            for _ in 0..n {
                self.game.tick();
            }
            // If the machine cannot keep up, slow the game rather than fall behind.
            self.ticks_owed = (self.ticks_owed - n as f32).min(1.0);
        }
        let (starved, frozen) = (self.game.starved, self.game.frozen);
        if starved > self.seen.0 {
            self.say("A VILLAGER HAS STARVED");
        } else if frozen > self.seen.1 {
            self.say("A VILLAGER HAS FROZEN TO DEATH");
        }
        self.seen = (starved, frozen);

        self.renderer.render(&self.game, &self.cam, frame, if self.paused { 0.0 } else { dt });

        // Overlays: what the land offers, the ghost of what is being placed,
        // and a word about whatever the cursor rests on.
        let hovered = if over_ui { None } else { self.game.building_at(wx, wy) };
        let hovered_building = hovered.and_then(|i| self.game.buildings[i as usize].as_ref());
        let mut note: Option<(String, [u8; 3])> = None;
        if let Some((pose, problem)) = &ghost {
            if pose.kind == Kind::Farm {
                self.draw_aura(pose.x, pose.y, None, frame);
            }
            self.draw_ghost(pose, problem.is_none(), frame);
            note = Some(match problem {
                Some(why) => (why.to_string(), WARN),
                None => (self.promise(pose), INK),
            });
        } else if let Some(b) = hovered_building {
            if self.tool == Tool::Bulldoze {
                self.draw_ghost(&b.pose, false, frame);
            } else if b.kind() == Kind::Farm {
                self.draw_aura(b.pose.x, b.pose.y, hovered, frame);
            }
            note = Some((self.describe(b, hovered), INK));
        }
        if let Some((line, color)) = note {
            let x = (input.mx - text_width(&line) / 2).clamp(2, (fw as i32 - text_width(&line) - 2).max(2));
            text_shadow(frame, x, (input.my + 14).min(bar_y - 8), &line, color);
        }

        self.message_time = (self.message_time - dt).max(0.0);
        self.draw_hud(frame, bar_x, bar_y, button_w, hover);
    }

    fn move_camera(&mut self, input: &Input, dt: f32, fw: usize, fh: usize) {
        let z = self.cam.zoom as f32;
        self.cam.x += input.pan.0 * 260.0 * z * dt;
        self.cam.y += input.pan.1 * 260.0 * z * dt;

        // Drag with the right or middle button. A right click that did not drag
        // puts the current tool away.
        if input.right_down || input.middle_down {
            if let Some((lx, ly)) = self.drag {
                let (dx, dy) = (input.mx - lx, input.my - ly);
                if dx != 0 || dy != 0 {
                    self.cam.x -= dx as f32 * z;
                    self.cam.y -= dy as f32 * z;
                    self.dragged = true;
                }
            }
            self.drag = Some((input.mx, input.my));
        } else {
            if self.right_was_down && !self.dragged {
                self.tool = Tool::None;
            }
            self.drag = None;
            self.dragged = false;
        }
        self.right_was_down = input.right_down;

        // Zoom toward the cursor.
        if input.wheel != 0 {
            let i = ZOOMS.iter().position(|&z| z == self.cam.zoom).unwrap_or(0) as i32;
            let j = (i - input.wheel).clamp(0, ZOOMS.len() as i32 - 1);
            if j != i {
                let before = self.cam.to_world(fw, fh, input.mx, input.my);
                self.cam.zoom = ZOOMS[j as usize];
                let after = self.cam.to_world(fw, fh, input.mx, input.my);
                self.cam.x += before.0 - after.0;
                self.cam.y += before.1 - after.1;
            }
        }
        let size = self.game.world.size as f32;
        self.cam.x = self.cam.x.clamp(0.0, size);
        self.cam.y = self.cam.y.clamp(0.0, size);
    }

    /// What the land promises a building placed here.
    fn promise(&self, pose: &Pose) -> String {
        let g = &self.game;
        match pose.kind {
            Kind::Farm => {
                let land = g.farm_potential(pose.x, pose.y, None);
                let clearing = if land.forest > 0.05 { format!(" - {:.0}% FOREST TO CLEAR", land.forest * 100.0) } else { String::new() };
                format!("SOIL {:.0}% - FEEDS {}{clearing}", land.share * 100.0, land.feeds)
            }
            Kind::Hunter => format!("GAME NEARBY: {:.0}", g.game_around(pose.x, pose.y)),
            Kind::Woodcutter => format!("FOREST NEARBY: {:.0}%", g.forest_around(pose.x, pose.y, 120) * 100.0),
            Kind::Mine => format!("STONE WITHIN REACH: {}", g.deposit(pose.x, pose.y, crate::world::G_ROCK) / QUARRY_PX_PER_UNIT),
            Kind::CoalMine => format!("COAL WITHIN REACH: {}", g.deposit(pose.x, pose.y, crate::world::G_COAL) / QUARRY_PX_PER_UNIT),
            kind => kind.name().to_string(),
        }
    }

    /// A line about a building: who lives or works there, and how it fares.
    fn describe(&self, b: &Building, index: Option<u16>) -> String {
        let kind = b.kind();
        if !b.built {
            return format!("{} SITE {}% - {} BUILDING", kind.name(), b.progress * 100 / kind.build_work(), b.builders);
        }
        let workers = format!("{} {}/{}", kind.name(), b.workers, kind.jobs());
        match kind {
            Kind::House if b.residents == 0 => "HOUSE - EMPTY".to_string(),
            Kind::House => {
                let adults = index.map_or(0, |i| self.game.adults_by_home()[i as usize]);
                let children = b.residents.saturating_sub(adults);
                format!("HOUSE - {adults} ADULTS, {children} CHILDREN{}", if b.heat > 0 { " - WARM" } else { "" })
            }
            Kind::Farm => format!("{workers} - FEEDS {}", self.game.farm_potential(b.pose.x, b.pose.y, index).feeds),
            Kind::FirePit => format!("FIRE PIT - {}", if b.heat > 0 { "BURNING" } else { "NO WOOD" }),
            Kind::Hunter => format!("{workers} - GAME NEARBY {:.0}", self.game.game_around(b.pose.x, b.pose.y)),
            Kind::Mine | Kind::CoalMine if b.sweep.as_ref().is_some_and(|s| s.exhausted) => format!("{workers} - WORKED OUT"),
            Kind::TownHall => kind.name().to_string(),
            _ => workers,
        }
    }

    /// Tints the ground a farm at (x, y) could reach by what it is worth:
    /// nothing where nothing grows, red for poor soil, yellow for middling,
    /// green for good, orange where another farm already reaches. Forest is
    /// tinted thinly: good land, once the trees are cleared.
    fn draw_aura(&self, x: f32, y: f32, except: Option<u16>, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom as f32;
        let others = self.game.other_farms(except);
        let reach2 = (FIELD_RADIUS * FIELD_RADIUS) as f32;
        let r = (FIELD_RADIUS as f32 / z).ceil() as i32;
        let (cx, cy) = self.cam.to_frame(fw, fh, x, y);
        for fy in cy - r..=cy + r {
            for fx in cx - r..=cx + r {
                let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                if (wx - x).powi(2) + (wy - y).powi(2) >= reach2 {
                    continue;
                }
                let (fertility, forest) = match self.game.soil(wx as i32, wy as i32) {
                    Soil::Barren => continue,
                    Soil::Forest(f) => (f, true),
                    Soil::Open(f) => (f, false),
                };
                // A dither keeps the land visible underneath.
                if (fx + fy) & 1 != 0 || (forest && fy & 2 != 0) {
                    continue;
                }
                let shared = others.iter().any(|o| (o.0 - wx).powi(2) + (o.1 - wy).powi(2) < reach2);
                let color = if shared {
                    [240, 150, 40]
                } else if fertility < 60 {
                    [226, 70, 60]
                } else if fertility < 90 {
                    [232, 204, 70]
                } else {
                    [110, 214, 100]
                };
                frame.blend(fx, fy, color, 120);
            }
        }
    }

    /// Tints the footprint green (fits) or red (does not), and marks the door side.
    fn draw_ghost(&self, pose: &Pose, ok: bool, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom as f32;
        let color = if ok { [120, 220, 120] } else { [230, 80, 70] };
        let (hw, hd) = pose.kind.half();
        let r = (((hw * hw + hd * hd).sqrt() + 6.0) / z).ceil() as i32 + 1;
        let (cx, cy) = self.cam.to_frame(fw, fh, pose.x, pose.y);
        for fy in cy - r..=cy + r {
            for fx in cx - r..=cx + r {
                let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                if pose.contains(wx, wy, 0.0) {
                    frame.blend(fx, fy, color, 120);
                } else {
                    // A short stub out of the front shows where the door will be.
                    let (u, v) = pose.local(wx, wy);
                    if u.abs() < z.max(1.0) && v > hd && v < hd + 5.0 {
                        frame.blend(fx, fy, [255, 240, 200], 170);
                    }
                }
            }
        }
    }

    fn draw_hud(&self, frame: &mut Frame, bar_x: i32, bar_y: i32, button_w: i32, hover: Option<usize>) {
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        let g = &self.game;

        // Status: the people and their houses first, then the stores and the date.
        frame.rect_blend(0, 0, fw, TOP_BAR, PANEL, 176);
        let (lived_in, houses) = g.homes();
        let homeless = g.homeless();
        let people = format!("PEOPLE {}  CHILDREN {}  HOUSES {} ({} EMPTY)", g.npcs.len(), g.children(), houses, houses - lived_in);
        text(frame, 3, 2, &people, INK);
        let mut x = 3 + text_width(&people) + 8;
        if homeless > 0 {
            let line = format!("HOMELESS {homeless}");
            text(frame, x, 2, &line, WARN);
            x += text_width(&line) + 8;
        }
        if g.arriving() > 0 {
            text(frame, x, 2, &format!("ARRIVING {}", g.arriving()), DIM);
        }
        let stores = format!("FOOD {}  WOOD {}  STONE {}  COAL {}", g.food, g.wood, g.stone, g.coal);
        text(frame, 3, 9, &stores, INK);
        let hours = g.clock.day_frac() * 24.0;
        let date = format!(
            "YEAR {} {} DAY {}  {:02}:{:02}",
            g.clock.year() + 1,
            SEASON_NAMES[g.clock.season()],
            g.clock.day_of_season() + 1,
            hours as u32,
            (hours.fract() * 60.0) as u32
        );
        text(frame, fw - text_width(&date) - 3, 9, &date, DIM);
        let speed = if self.paused { "PAUSED".to_string() } else { format!("SPEED X{}", SPEEDS[self.speed]) };
        text(frame, fw - text_width(&speed) - 3, 2, &speed, if self.paused { [240, 170, 90] } else { DIM });

        // Build bar.
        for (i, (label, tool)) in self.bar().iter().enumerate() {
            let x = bar_x + i as i32 * (button_w + 2);
            let active = self.tool == *tool;
            frame.rect_blend(x, bar_y, button_w, BUTTON_H, PANEL, 200);
            let edge = if active {
                [226, 172, 88]
            } else if hover == Some(i) {
                [150, 140, 120]
            } else {
                [70, 64, 58]
            };
            frame.outline(x, bar_y, button_w, BUTTON_H, edge);
            text(frame, x + (button_w - text_width(label)) / 2, bar_y + 3, label, if active { [250, 226, 170] } else { INK });
        }

        let centred = |frame: &mut Frame, y: i32, s: &str, c: [u8; 3]| text_shadow(frame, (fw - text_width(s)) / 2, y, s, c);
        if self.message_time > 0.0 {
            centred(frame, bar_y - 9, &self.message, WARN);
        } else if matches!(self.tool, Tool::Build(_)) {
            centred(frame, bar_y - 9, "CLICK TO MARK - DRAG TO AIM THE DOOR - Q/E TURN", DIM);
        }
        if g.hall.is_none() && self.tool == Tool::None && !self.help {
            centred(frame, fh / 2 - 24, "THE LAST PEOPLE NEED A HOME", INK);
            centred(frame, fh / 2 - 15, "PRESS T AND MARK WHERE THE TOWN HALL SHALL STAND", INK);
            centred(frame, fh / 2 - 6, "F1 FOR HELP", DIM);
        }

        if self.help {
            let w = HELP.iter().map(|l| text_width(l)).max().unwrap_or(0) + 12;
            let h = HELP.len() as i32 * 8 + 10;
            let (x, y) = ((fw - w) / 2, (fh - h) / 2);
            frame.rect_blend(x, y, w, h, PANEL, 226);
            frame.outline(x, y, w, h, [110, 100, 86]);
            for (i, line) in HELP.iter().enumerate() {
                text(frame, x + 6, y + 6 + i as i32 * 8, line, INK);
            }
        }
    }
}
