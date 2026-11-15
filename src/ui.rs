//! The player's side of the game: camera, build tools and the HUD. Knows nothing
//! about windows; it is fed an `Input` each frame and draws into a `Frame`.

use crate::config::*;
use crate::render::font::{text, text_shadow, text_width};
use crate::render::{Camera, Frame, Renderer};
use crate::sim::building::{Kind, Pose};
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
    pub right_down: bool,
    pub middle_down: bool,
    /// +1 = zoom in one step, -1 = zoom out.
    pub wheel: i32,
    /// Direction held on the keyboard, each component -1, 0 or 1.
    pub pan: (f32, f32),
    pub rotate: f32,
    pub keys: Vec<Key>,
}

const BAR: [(&str, Tool); 5] = [
    ("T HALL", Tool::Build(Kind::TownHall)),
    ("H HOUSE", Tool::Build(Kind::House)),
    ("F FARM", Tool::Build(Kind::Farm)),
    ("P FIRE", Tool::Build(Kind::FirePit)),
    ("X CLEAR", Tool::Bulldoze),
];
const BUTTON_W: i32 = 40;
const BUTTON_H: i32 = 11;
const TOP_BAR: i32 = 9;

const HELP: [&str; 12] = [
    "YOU MARK THE SITES. THE PEOPLE DO THE BUILDING,",
    "AND BUILD FOR THEMSELVES WHEN THEY LACK SOMETHING.",
    "",
    "WASD / ARROWS / RIGHT-DRAG   MOVE THE VIEW",
    "MOUSE WHEEL                  ZOOM",
    "T  H  F  P                   MARK HALL, HOUSE, FARM, FIRE PIT",
    "X                            REMOVE A BUILDING OR SITE",
    "Q  E                         TURN THE BUILDING",
    "R                            FACE THE TOWN HALL AGAIN",
    "RIGHT CLICK / ESC            PUT THE TOOL AWAY",
    "SPACE  PAUSE                 1 2 3 4  SPEED",
    "F2  PIXEL SIZE     F11  FULLSCREEN     F1  CLOSE HELP",
];

const INK: [u8; 3] = [222, 214, 196];
const DIM: [u8; 3] = [150, 142, 128];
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
    message: String,
    message_time: f32,
    ticks_owed: f32,
    /// Mouse position while a pan drag is in progress, and whether it has moved.
    drag: Option<(i32, i32)>,
    dragged: bool,
    right_was_down: bool,
    starved_seen: u32,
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
            message: String::new(),
            message_time: 0.0,
            ticks_owed: 0.0,
            drag: None,
            dragged: false,
            right_was_down: false,
            starved_seen: 0,
        }
    }

    fn say(&mut self, message: &str) {
        self.message = message.to_string();
        self.message_time = 2.5;
    }

    /// One frame: handle input, advance the simulation, draw. `dt` in seconds.
    pub fn frame(&mut self, input: &Input, dt: f32, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        for key in &input.keys {
            match *key {
                Key::Pause => self.paused = !self.paused,
                Key::Speed(i) => {
                    self.speed = i.min(SPEEDS.len() - 1);
                    self.paused = false;
                }
                Key::Tool(t) => self.tool = if self.tool == t { Tool::None } else { t },
                Key::Cancel if self.help => self.help = false,
                Key::Cancel => self.tool = Tool::None,
                Key::Help => self.help = !self.help,
                Key::FaceHall => self.face_hall = true,
            }
        }

        // Build bar.
        let bar_x = (fw as i32 - (BAR.len() as i32 * (BUTTON_W + 2) - 2)) / 2;
        let bar_y = fh as i32 - BUTTON_H - 2;
        let button_x = |i: usize| bar_x + i as i32 * (BUTTON_W + 2);
        let hover = (0..BAR.len()).find(|&i| {
            (button_x(i)..button_x(i) + BUTTON_W).contains(&input.mx) && (bar_y..bar_y + BUTTON_H).contains(&input.my)
        });
        let over_ui = hover.is_some() || input.my < TOP_BAR;
        if input.left_pressed && let Some(i) = hover {
            self.tool = if self.tool == BAR[i].1 { Tool::None } else { BAR[i].1 };
        }

        self.move_camera(input, dt, fw, fh);

        // Tool under the cursor.
        let (wx, wy) = self.cam.to_world(fw, fh, input.mx, input.my);
        let click = input.left_pressed && !over_ui;
        let mut ghost = None;
        match self.tool {
            Tool::Build(kind) => {
                if input.rotate != 0.0 {
                    self.face_hall = false;
                    self.angle += input.rotate * 2.4 * dt;
                }
                if self.face_hall && let Some(Some(hall)) = self.game.hall.map(|h| self.game.buildings[h as usize].as_ref()) {
                    let (dx, dy) = (hall.pose.x - wx, hall.pose.y - wy);
                    if dx * dx + dy * dy > 4.0 {
                        self.angle = dy.atan2(dx);
                    }
                }
                let pose = Pose { kind, x: wx, y: wy, dx: self.angle.cos(), dy: self.angle.sin() };
                ghost = Some((pose, self.game.check_place(&pose).is_ok()));
                if click {
                    match self.game.apply(Command::Place(pose)) {
                        Ok(()) if kind == Kind::TownHall => self.tool = Tool::None,
                        Ok(()) => {}
                        Err(why) => self.say(why),
                    }
                }
            }
            Tool::Bulldoze if click => {
                if let Err(why) = self.game.apply(Command::Bulldoze(wx, wy)) {
                    self.say(why);
                }
            }
            _ => {}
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
        if self.game.starved > self.starved_seen {
            self.starved_seen = self.game.starved;
            self.say("A VILLAGER HAS STARVED");
        }

        self.renderer.render(&self.game, &self.cam, frame, if self.paused { 0.0 } else { dt });

        if let Some((pose, ok)) = ghost {
            self.draw_ghost(&pose, ok, frame);
        }
        if self.tool == Tool::Bulldoze && let Some(b) = self.game.building_at(wx, wy).and_then(|i| self.game.buildings[i as usize].as_ref()) {
            self.draw_ghost(&b.pose, false, frame);
        }
        self.message_time = (self.message_time - dt).max(0.0);
        self.draw_hud(frame, bar_x, bar_y, hover);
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
        if pose.kind == Kind::Farm && ok {
            // How far the fields can reach.
            for k in 0..120 {
                let a = k as f32 / 120.0 * std::f32::consts::TAU;
                let (x, y) = self.cam.to_frame(fw, fh, pose.x + a.cos() * FIELD_RADIUS as f32, pose.y + a.sin() * FIELD_RADIUS as f32);
                frame.blend(x, y, [230, 210, 120], 110);
            }
        }
    }

    fn draw_hud(&self, frame: &mut Frame, bar_x: i32, bar_y: i32, hover: Option<usize>) {
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        let g = &self.game;

        // Status line.
        frame.rect_blend(0, 0, fw, TOP_BAR, PANEL, 176);
        let hours = g.clock.day_frac() * 24.0;
        let status = format!(
            "POP {}  HOMELESS {}  FOOD {}  YEAR {} {} DAY {}  {:02}:{:02}",
            g.npcs.len(),
            g.homeless(),
            g.food,
            g.clock.year() + 1,
            SEASON_NAMES[g.clock.season()],
            g.clock.day_of_season() + 1,
            hours as u32,
            (hours.fract() * 60.0) as u32
        );
        text(frame, 3, 2, &status, INK);
        let speed = if self.paused { "PAUSED".to_string() } else { format!("SPEED X{}", SPEEDS[self.speed]) };
        text(frame, fw - text_width(&speed) - 3, 2, &speed, if self.paused { [240, 170, 90] } else { DIM });

        // Build bar.
        for (i, (label, tool)) in BAR.iter().enumerate() {
            let x = bar_x + i as i32 * (BUTTON_W + 2);
            let active = self.tool == *tool;
            frame.rect_blend(x, bar_y, BUTTON_W, BUTTON_H, PANEL, 200);
            let edge = if active {
                [226, 172, 88]
            } else if hover == Some(i) {
                [150, 140, 120]
            } else {
                [70, 64, 58]
            };
            frame.outline(x, bar_y, BUTTON_W, BUTTON_H, edge);
            text(frame, x + (BUTTON_W - text_width(label)) / 2, bar_y + 3, label, if active { [250, 226, 170] } else { INK });
        }

        let centred = |frame: &mut Frame, y: i32, s: &str, c: [u8; 3]| text_shadow(frame, (fw - text_width(s)) / 2, y, s, c);
        if self.message_time > 0.0 {
            centred(frame, bar_y - 9, &self.message, [255, 190, 120]);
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
