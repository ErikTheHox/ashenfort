//! The player's side of the game: camera, build tools and the HUD. Knows nothing
//! about windows; it is fed an `Input` each frame and draws into a `Frame`.

use crate::config::*;
use crate::render::font::{text, text_shadow, text_width};
use crate::render::{Camera, Frame, Renderer};
use crate::sim::building::{Building, Kind, Pose};
use crate::sim::land::{water_bonus, Soil};
use crate::sim::npc::Cargo;
use crate::sim::{Command, Game};

/// The town screen: its width for clicks, and the line its work order starts on.
const PEOPLE_W: i32 = 112;
const ORDER_LINE: i32 = 4;
use crate::time::SEASON_NAMES;
use crate::world::{CATTLE, FARM_NAMES, G_COAL, G_IRON, G_ROCK};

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
    People,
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
    /// Ctrl held: the wheel zooms even while a building is being placed.
    pub ctrl: bool,
    /// +1 = zoom in one step, -1 = zoom out.
    pub wheel: i32,
    /// Direction held on the keyboard, each component -1, 0 or 1.
    pub pan: (f32, f32),
    pub rotate: f32,
    pub keys: Vec<Key>,
}

/// The build menu: a row of categories, and above it the buildings of the
/// one that is open. Before there is a town hall only that is offered.
const MENU: [(&str, &[(&str, Tool)]); 4] = [
    (
        "HOMES",
        &[
            ("H HOUSE", Tool::Build(Kind::House)),
            ("V WELL", Tool::Build(Kind::Well)),
            ("P FIRE PIT", Tool::Build(Kind::FirePit)),
            ("K TAVERN", Tool::Build(Kind::Tavern)),
            ("R MARKET", Tool::Build(Kind::Market)),
        ],
    ),
    (
        "FOOD",
        &[
            ("F FARM", Tool::Build(Kind::Farm)),
            ("U FORAGER", Tool::Build(Kind::Hunter)),
            ("O DOCK", Tool::Build(Kind::Dock)),
            ("N MILL", Tool::Build(Kind::Mill)),
            ("B BAKERY", Tool::Build(Kind::Bakery)),
        ],
    ),
    (
        "INDUSTRY",
        &[
            ("L WOODCUT", Tool::Build(Kind::Woodcutter)),
            ("M STONE", Tool::Build(Kind::Mine)),
            ("C COAL", Tool::Build(Kind::CoalMine)),
            ("I IRON", Tool::Build(Kind::IronMine)),
            ("Y SMITHY", Tool::Build(Kind::Smithy)),
        ],
    ),
    (
        "TOWN",
        &[("G STORE", Tool::Build(Kind::Warehouse)), ("Z BRIDGE", Tool::Build(Kind::Bridge)), ("X CLEAR", Tool::Bulldoze)],
    ),
];
const HALL_BUTTON: (&str, Tool) = ("T TOWN HALL", Tool::Build(Kind::TownHall));

/// What a button in the build menu does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Tab(usize),
    Pick(Tool),
}

/// The category a tool is listed under.
fn category(tool: Tool) -> Option<usize> {
    MENU.iter().position(|(_, tools)| tools.iter().any(|t| t.1 == tool))
}

const BUTTON_W: i32 = 46;
const BUTTON_H: i32 = 11;
const TOP_BAR: i32 = 18;
/// The colour of each kind of goods in the top bar, in `Cargo` order.
const CHIPS: [[u8; 3]; GOODS] = [
    [214, 178, 84],
    [136, 100, 62],
    [158, 154, 146],
    [70, 66, 72],
    [176, 104, 66],
    [70, 124, 96],
    [174, 178, 78],
    [240, 170, 60],
    [176, 70, 60],
    [232, 232, 224],
    [188, 166, 132],
    [226, 200, 110],
    [236, 230, 214],
    [176, 122, 64],
    [120, 150, 176],
    [200, 190, 160],
];
/// Pause and the speeds, at the right of the top bar.
const SPEED_W: i32 = 13;

const HELP: [&str; 20] = [
    "YOU MARK THE SITES. THE PEOPLE DO THE BUILDING,",
    "AND BUILD FOR THEMSELVES WHEN THEY LACK SOMETHING.",
    "",
    "WASD / ARROWS / RIGHT-DRAG   MOVE THE VIEW",
    "MOUSE WHEEL                  ZOOM - OR TURN THE BUILDING IN HAND",
    "CTRL + MOUSE WHEEL           ZOOM WHILE PLACING A BUILDING",
    "TAB, OR CLICK THE TOWN HALL  WHO DOES WHAT - CLICK A TRADE TO MOVE IT UP",
    "BOTTOM ROW                   BUILD MENU BY CATEGORY - OR THE KEYS:",
    "H V P K R                    HOUSE, WELL, FIRE PIT, TAVERN, MARKET",
    "F U O N B                    FARM, FORAGER, FISHING DOCK, MILL, BAKERY",
    "L M C I Y                    WOODCUTTER, STONE, COAL, IRON MINE, SMITHY",
    "G Z                          WAREHOUSE, BRIDGE",
    "X                            REMOVE A BUILDING OR SITE",
    "CLICK                        MARK THE SITE",
    "PRESS AND DRAG               AIM THE DOOR, RELEASE TO MARK",
    "Q  E                         TURN IT SMOOTHLY, TO ANY ANGLE",
    "RIGHT CLICK / ESC            PUT THE TOOL AWAY - ESC AGAIN CLOSES THE MENU",
    "SPACE  PAUSE                 1 2 3 4  SPEED X1 X2 X4 X8",
    "F2  PIXEL SIZE     F11  FULLSCREEN     F1  CLOSE HELP",
    "POINT AT A BUILDING TO SEE WHO LIVES OR WORKS THERE",
];

const INK: [u8; 3] = [222, 214, 196];
const DIM: [u8; 3] = [150, 142, 128];
const WARN: [u8; 3] = [255, 190, 120];
const GOOD: [u8; 3] = [170, 220, 150];
const PANEL: [u8; 3] = [18, 16, 16];

pub struct Session {
    pub game: Game,
    pub cam: Camera,
    pub renderer: Renderer,
    pub tool: Tool,
    pub paused: bool,
    pub speed: usize,
    pub help: bool,
    /// Whether the list of who does what is showing.
    pub people: bool,
    /// The build menu's open category, if any.
    menu: Option<usize>,
    /// Zoomed in past 1:1: the window shows every framebuffer pixel twice as large.
    pub magnified: bool,
    /// Facing of the building being placed, in radians. It is the player's to
    /// set, and stays as set from one building to the next.
    angle: f32,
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
    /// Where the mouse is, in framebuffer pixels.
    mouse: (i32, i32),
    /// Deaths already reported: starved, frozen.
    seen: (u32, u32, u32),
}

/// Where a row of buttons goes: wrapped onto as many rows as it takes, the
/// last ending just above `bottom`.
struct Layout {
    per_row: i32,
    x: i32,
    y: i32,
}

impl Layout {
    fn new(count: usize, fw: i32, bottom: i32) -> Layout {
        let per_row = ((fw - 4) / (BUTTON_W + 2)).clamp(1, count.max(1) as i32);
        let rows = (count as i32 + per_row - 1) / per_row;
        Layout { per_row, x: (fw - (per_row * (BUTTON_W + 2) - 2)) / 2, y: bottom - rows * (BUTTON_H + 2) }
    }

    fn button(&self, i: usize) -> (i32, i32) {
        (self.x + (i as i32 % self.per_row) * (BUTTON_W + 2), self.y + (i as i32 / self.per_row) * (BUTTON_H + 2))
    }

    fn hit(&self, i: usize, mx: i32, my: i32) -> bool {
        let (x, y) = self.button(i);
        (x..x + BUTTON_W).contains(&mx) && (y..y + BUTTON_H).contains(&my)
    }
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
            people: false,
            menu: None,
            magnified: false,
            angle: std::f32::consts::FRAC_PI_2,
            anchor: None,
            message: String::new(),
            message_time: 0.0,
            ticks_owed: 0.0,
            drag: None,
            dragged: false,
            right_was_down: false,
            mouse: (0, 0),
            seen: (0, 0, 0),
        }
    }

    fn say(&mut self, message: &str) {
        self.message = message.to_string();
        self.message_time = 2.5;
    }

    /// The build menu as it stands: the buildings of the open category (or
    /// the town hall, before there is one), then the categories.
    fn menu_rows(&self) -> [Vec<(&'static str, Button)>; 2] {
        if self.game.hall.is_none() {
            return [Vec::new(), vec![(HALL_BUTTON.0, Button::Pick(HALL_BUTTON.1))]];
        }
        let items = self.menu.map_or(Vec::new(), |c| MENU[c].1.iter().map(|&(label, tool)| (label, Button::Pick(tool))).collect());
        [items, MENU.iter().enumerate().map(|(i, (label, _))| (*label, Button::Tab(i))).collect()]
    }

    /// Picks up a tool (or puts it away if it is already in hand), opening its category.
    pub fn pick(&mut self, tool: Tool) {
        let offered = if self.game.hall.is_none() { tool == HALL_BUTTON.1 } else { category(tool).is_some() };
        if offered {
            self.tool = if self.tool == tool { Tool::None } else { tool };
            self.menu = category(tool).or(self.menu);
        }
    }

    /// One frame: handle input, advance the simulation, draw. `dt` in seconds.
    pub fn frame(&mut self, input: &Input, dt: f32, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        self.mouse = (input.mx, input.my);
        for key in &input.keys {
            match *key {
                Key::Pause => self.paused = !self.paused,
                Key::Speed(i) => {
                    self.speed = i.min(SPEEDS.len() - 1);
                    self.paused = false;
                }
                Key::Tool(t) => self.pick(t),
                Key::Cancel if self.help => self.help = false,
                Key::Cancel if self.tool == Tool::None => self.menu = None,
                Key::Cancel => self.tool = Tool::None,
                Key::Help => self.help = !self.help,
                Key::People => self.people = !self.people,
            }
        }

        // Clicks on the build menu and on the speed buttons.
        let rows = self.menu_rows();
        let tabs = Layout::new(rows[1].len(), fw as i32, fh as i32);
        let items = Layout::new(rows[0].len(), fw as i32, tabs.y);
        let layouts = [&items, &tabs];
        let hover = (0..2).find_map(|r| (0..rows[r].len()).find(|&i| layouts[r].hit(i, input.mx, input.my)).map(|i| (r, i)));
        let menu_top = if rows[0].is_empty() { tabs.y } else { items.y };
        let speed_x = |k: i32| fw as i32 - 3 - (SPEEDS.len() as i32 + 1 - k) * (SPEED_W + 1);
        let speed_hover = (0..=SPEEDS.len() as i32).find(|&k| (speed_x(k)..speed_x(k) + SPEED_W).contains(&input.mx) && (1..9).contains(&input.my));
        // The town screen's work order: a click moves a trade up a place.
        let order_row = (input.my - TOP_BAR - 3).div_euclid(7) - ORDER_LINE;
        let on_people = self.people && self.game.hall.is_some() && input.mx < PEOPLE_W && input.my >= TOP_BAR;
        let over_ui = hover.is_some() || input.my < TOP_BAR || on_people;
        if input.left_pressed {
            if let Some(&kind) = self.game.order.get(order_row as usize).filter(|_| on_people && order_row >= 0) {
                let _ = self.game.apply(Command::Promote(kind));
            }
            match hover.map(|(r, i)| rows[r][i].1) {
                Some(Button::Pick(tool)) => self.pick(tool),
                Some(Button::Tab(c)) => self.menu = if self.menu == Some(c) { None } else { Some(c) },
                None => {}
            }
            match speed_hover {
                Some(0) => self.paused = !self.paused,
                Some(k) => {
                    self.speed = k as usize - 1;
                    self.paused = false;
                }
                None => {}
            }
        }

        // While a building is being placed the wheel turns it, a twelfth of a
        // quarter-turn a notch; with Ctrl, or with no building in hand, it zooms.
        let placing = matches!(self.tool, Tool::Build(_));
        let turning = placing && !input.ctrl;
        if turning {
            self.angle += input.wheel as f32 * std::f32::consts::PI / 24.0;
        }
        self.move_camera(input, if turning { 0 } else { input.wheel }, dt, fw, fh);

        // Tool under the cursor.
        let (wx, wy) = self.cam.to_world(fw, fh, input.mx, input.my);
        let mut ghost = None;
        match self.tool {
            Tool::Build(kind) => {
                if input.left_pressed && !over_ui {
                    self.anchor = Some((wx, wy));
                }
                // The building stands where the mouse went down; dragging away
                // from there aims its door. Otherwise it keeps the angle it
                // was last given - it is never turned for the player.
                let (x, y) = self.anchor.unwrap_or((wx, wy));
                let (ax, ay) = (wx - x, wy - y);
                if ax * ax + ay * ay > (3 * self.cam.zoom).pow(2) as f32 {
                    self.angle = ay.atan2(ax);
                } else {
                    self.angle += input.rotate * 2.4 * dt;
                }
                let pose = Pose { kind, x, y, dx: self.angle.cos(), dy: self.angle.sin() };
                ghost = Some((pose, self.game.check_place(&pose).err()));
                if self.anchor.is_some() && !input.left_down {
                    self.anchor = None;
                    match self.game.apply(Command::Place(pose)) {
                        // One town hall, and one mine to a deposit: the tool is put away.
                        Ok(()) if kind == Kind::TownHall || kind.quarries().is_some() => self.tool = Tool::None,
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
            // A click on the town hall opens (or closes) the list of who does what.
            Tool::None if input.left_pressed && !over_ui && self.game.hall.is_some() && self.game.building_at(wx, wy) == self.game.hall => {
                self.people = !self.people;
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
        let parched = self.game.parched;
        if parched > self.seen.2 {
            self.say("A VILLAGER HAS DIED OF THIRST - BUILD A WELL");
        } else if starved > self.seen.0 {
            self.say("A VILLAGER HAS STARVED");
        } else if frozen > self.seen.1 {
            self.say("A VILLAGER HAS FROZEN TO DEATH");
        }
        self.seen = (starved, frozen, parched);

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
            if let Some(ore) = pose.kind.quarries() {
                self.draw_mine_map(ore, frame);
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
            text_shadow(frame, x, (input.my + 14).min(menu_top - 16), &line, color);
        }

        self.message_time = (self.message_time - dt).max(0.0);
        self.draw_hud(frame, &rows, layouts, hover, speed_x);
    }

    fn move_camera(&mut self, input: &Input, wheel: i32, dt: f32, fw: usize, fh: usize) {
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

        // One step in past 1:1 doubles the pixels on screen; one step out undoes it.
        if wheel > 0 && self.cam.zoom == ZOOMS[0] {
            self.magnified = true;
        } else if wheel < 0 && self.magnified {
            self.magnified = false;
        } else if wheel != 0 {
            let i = ZOOMS.iter().position(|&z| z == self.cam.zoom).unwrap_or(0) as i32;
            let j = (i - wheel).clamp(0, ZOOMS.len() as i32 - 1);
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
        let ore = |ground: u8| g.deposit(pose.x, pose.y, ground) / QUARRY_PX_PER_UNIT;
        match pose.kind {
            Kind::Farm => {
                let land = g.farm_potential(pose.x, pose.y, None);
                let clearing = if land.forest > 0.05 { format!(" - {:.0}% FOREST TO CLEAR", land.forest * 100.0) } else { String::new() };
                let wet = match water_bonus(g.water_distance(pose.x, pose.y, WATER_SEARCH)) {
                    0 => String::new(),
                    w => format!(" - WATER {w:+}%"),
                };
                format!("SOIL {:.0}% - FEEDS {}{clearing}{wet}", land.share * 100.0, land.feeds)
            }
            Kind::Hunter => format!("GAME NEARBY: {:.0}", g.game_around(pose.x, pose.y)),
            Kind::Woodcutter => format!("FOREST NEARBY: {:.0}%", g.forest_around(pose.x, pose.y, 120) * 100.0),
            Kind::Mine => format!("STONE WITHIN REACH: {}", ore(G_ROCK)),
            Kind::CoalMine => format!("COAL WITHIN REACH: {}", ore(G_COAL)),
            Kind::IronMine => format!("IRON WITHIN REACH: {}", ore(G_IRON)),
            Kind::Mill if g.water_distance(pose.x, pose.y, MILL_WATER + 1.0) <= MILL_WATER => "WATERMILL - GRINDS TWICE AS FAST".to_string(),
            Kind::Mill => "MILL - NO WATER HERE, SO WIND ONLY".to_string(),
            Kind::House if g.water_distance(pose.x, pose.y, WELL_REACH + 1.0) > WELL_REACH => "HOUSE - NO WATER NEAR: IT WILL NEED A WELL".to_string(),
            kind => kind.name().to_string(),
        }
    }

    /// A line about a building: who lives or works there, and how it fares.
    fn describe(&self, b: &Building, index: Option<u16>) -> String {
        let (g, kind) = (&self.game, b.kind());
        if !b.built {
            let waiting = if kind.wood_cost() > 0 && g.wood == 0 { " - WAITING FOR WOOD" } else { "" };
            return format!("{} SITE {}%{waiting}", kind.name(), b.progress * 100 / kind.build_work());
        }
        let name = if kind == Kind::Mill && b.water <= MILL_WATER { "WATERMILL" } else { kind.name() };
        let workers = format!("{name} {}/{}", b.workers, kind.jobs());
        let held: String = g.held(b).iter().map(|(cargo, n)| format!(" - {n} {}", cargo.name())).collect();
        match kind {
            Kind::House if b.residents == 0 => "HOUSE - EMPTY".to_string(),
            Kind::House => {
                let adults = index.map_or(0, |i| g.adults_by_home()[i as usize]);
                let children = b.residents.saturating_sub(adults);
                let warm = if b.heat > 0 { " - WARM" } else { "" };
                let dry = if g.watered(b) { "" } else { " - NO WATER" };
                format!("HOUSE - {adults}/{HOUSE_ADULTS} ADULTS, {children}/{} CHILDREN{warm}{dry}", HOUSE_CAPACITY - HOUSE_ADULTS)
            }
            Kind::Farm if g.clock.season() == crate::time::WINTER => format!("{workers} - SPINNING YARN FROM HEMP{held}"),
            Kind::Farm => match b.sweep.as_ref() {
                Some(s) if s.crop >= CATTLE && s.fenced => format!("{workers} - {} {}{held}", s.herd, FARM_NAMES[s.crop as usize]),
                Some(s) if s.crop >= CATTLE => format!("{workers} - FENCING FOR {}", FARM_NAMES[s.crop as usize]),
                Some(s) => {
                    let second = s.second.map_or(String::new(), |(crop, ..)| format!(" AND {}", FARM_NAMES[crop as usize]));
                    format!("{workers} - {}{second} - FEEDS {}{held}", FARM_NAMES[s.crop as usize], g.farm_potential(b.pose.x, b.pose.y, index).feeds)
                }
                None => workers,
            },
            Kind::FirePit => format!("FIRE PIT - {}", if b.heat > 0 { "BURNING" } else { "NO WOOD" }),
            Kind::Hunter => format!("{workers} - GAME NEARBY {:.0}", g.game_around(b.pose.x, b.pose.y)),
            Kind::Mine | Kind::CoalMine | Kind::IronMine if b.sweep.as_ref().is_some_and(|s| s.exhausted) => format!("{workers} - WORKED OUT{held}"),
            Kind::Mine | Kind::CoalMine | Kind::IronMine => format!("{workers}{held}"),
            Kind::Tavern => format!("TAVERN - {} TRAVELLERS IN THE VILLAGE", g.guests()),
            Kind::TownHall => format!("TOWN HALL - NIGHT WATCH {}", b.workers),
            Kind::Warehouse => kind.name().to_string(),
            Kind::Mill | Kind::Bakery | Kind::Smithy => format!("{workers} - {} TO WORK ON{held}", b.input),
            Kind::Market if b.workers == 0 => "MARKET - NOBODY TO MIND THE STALLS".to_string(),
            Kind::Market => format!("{workers} - {} COIN TAKEN", g.coin),
            Kind::Woodcutter | Kind::Dock => workers,
            Kind::Well | Kind::Bridge => kind.name().to_string(),
        }
    }

    /// Tints the ground a farm at (x, y) could reach by what it is worth:
    /// nothing where nothing grows, red for poor soil, yellow for middling,
    /// green for good, and a faint orange where another farm already reaches
    /// (faint, because neighbours can work such ground together). Forest is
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
                frame.blend(fx, fy, color, if shared { 60 } else { 120 });
            }
        }
    }

    /// While a mine is being placed: tints the whole view by whether a mine
    /// standing there would have enough to dig - green where it would, red
    /// where it would not.
    fn draw_mine_map(&self, ore: u8, frame: &mut Frame) {
        const CELL: i32 = 4;
        let (fw, fh) = (frame.w, frame.h);
        if self.cam.zoom > 4 {
            return;
        }
        for cy in 0..fh as i32 / CELL + 1 {
            for cx in 0..fw as i32 / CELL + 1 {
                let (wx, wy) = self.cam.to_world(fw, fh, cx * CELL + CELL / 2, cy * CELL + CELL / 2);
                let rich = self.game.deposit_sampled(wx, wy, ore, 8) >= Game::MIN_DEPOSIT;
                let color = if rich { [110, 214, 100] } else { [226, 70, 60] };
                for fy in cy * CELL..cy * CELL + CELL {
                    for fx in cx * CELL..cx * CELL + CELL {
                        if (fx + fy) & 1 == 0 {
                            frame.blend(fx, fy, color, if rich { 110 } else { 46 });
                        }
                    }
                }
            }
        }
    }

    /// The list of who does what, down the left side.
    fn draw_people(&self, frame: &mut Frame) {
        let g = &self.game;
        let c = g.census();
        let job = |kind: Kind| c.by_job[kind as usize];
        // Everything edible counts as food here.
        let flow = &g.flow_yesterday;
        let eaten = [Cargo::Food, Cargo::Meat, Cargo::Milk, Cargo::Honey, Cargo::Grain, Cargo::Flour, Cargo::Bread].iter().fold([0, 0], |t, &c| [t[0] + flow[c as usize][0], t[1] + flow[c as usize][1]]);
        let wood = flow[Cargo::Wood as usize];
        // How the year looks: people, and whether food and wood will last.
        let (came, died) = g.this_year();
        let food_days = g.edible() / (g.npcs.len() as u32).max(1);
        let harvest_in = g.days_to_harvest();
        let food_outlook = if harvest_in == 0 {
            format!(" FOOD FOR {food_days} DAYS - HARVEST IS ON")
        } else {
            format!(" FOOD FOR {food_days} DAYS - HARVEST IN {harvest_in}")
        };
        let (houses, _) = g.housing();
        // Fuel in logs' worth, and what the houses burn through a winter.
        let fuel = g.wood + g.coal * COAL_HEAT;
        let winter_fuel = houses as u32 * SEASON_DAYS * HEAT_BY_SEASON[3];
        let lines = [
            (format!("PEOPLE {}", g.villagers()), INK),
            (format!("TRAVELLERS {} - {} STAYED", g.guests(), g.stayed), DIM),
            (format!("CHILDREN {}", c.children), INK),
            ("WORK ORDER - CLICK TO MOVE UP".to_string(), DIM),
        ];
        // The trades in the order they are filled: hands at work of the places there are.
        let trades = g.order.iter().enumerate().map(|(i, &k)| {
            let (at, places) = (job(k), c.places[k as usize]);
            (format!(" {} {} {at}/{places}", i + 1, k.name()), if places == 0 { DIM } else if at < places { WARN } else { GOOD })
        });
        let rest = [
            (format!("AT THE MARKET {}", job(Kind::Market)), INK),
            (format!("NIGHT WATCH {}", job(Kind::TownHall)), INK),
            (format!("WITHOUT WORK {}", c.no_job), if c.no_job > 0 { WARN } else { INK }),
            (format!(" BUILDING {}", c.building), DIM),
            (format!(" CARRYING {}", c.carrying), DIM),
            (format!(" IDLE {}", c.no_job - c.building - c.carrying), DIM),
            ("YESTERDAY".to_string(), INK),
            (format!(" FOOD +{} -{}", eaten[0], eaten[1]), if eaten[1] > eaten[0] { WARN } else { GOOD }),
            (format!(" WOOD +{} -{}", wood[0], wood[1]), if wood[1] > wood[0] { WARN } else { GOOD }),
            ("THIS YEAR".to_string(), INK),
            (format!(" PEOPLE +{came} -{died}"), if died > came { WARN } else { GOOD }),
            (food_outlook, if food_days < harvest_in { WARN } else { GOOD }),
            (format!(" FUEL {fuel} - WINTER NEEDS {winter_fuel}"), if fuel < winter_fuel { WARN } else { GOOD }),
            ("TAB OR TOWN HALL: HIDE".to_string(), DIM),
        ];
        let lines: Vec<(String, [u8; 3])> = lines.into_iter().chain(trades).chain(rest).collect();
        let w = (lines.iter().map(|l| text_width(&l.0)).max().unwrap_or(0) + 8).max(PEOPLE_W);
        frame.rect_blend(0, TOP_BAR, w, lines.len() as i32 * 7 + 5, PANEL, 170);
        for (i, (line, color)) in lines.iter().enumerate() {
            text(frame, 4, TOP_BAR + 3 + i as i32 * 7, line, *color);
        }
    }

    /// Tints the footprint green (fits) or red (does not), and marks the door side.
    fn draw_ghost(&self, pose: &Pose, ok: bool, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom as f32;
        let color = if ok { [120, 220, 120] } else { [230, 80, 70] };
        let front = pose.kind.front();
        let r = ((pose.kind.radius() + 6.0) / z).ceil() as i32 + 1;
        let (cx, cy) = self.cam.to_frame(fw, fh, pose.x, pose.y);
        for fy in cy - r..=cy + r {
            for fx in cx - r..=cx + r {
                let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                if pose.contains(wx, wy, 0.0) {
                    frame.blend(fx, fy, color, 120);
                } else {
                    // A short stub out of the front shows where the door will be.
                    let (u, v) = pose.local(wx, wy);
                    // (A fire pit is round: it has no front.)
                    if !matches!(pose.kind, Kind::FirePit | Kind::Well | Kind::Bridge) && u.abs() < z.max(1.0) && v > front && v < front + 5.0 {
                        frame.blend(fx, fy, [255, 240, 200], 170);
                    }
                }
            }
        }
    }

    fn draw_hud(&self, frame: &mut Frame, rows: &[Vec<(&str, Button)>; 2], layouts: [&Layout; 2], hover: Option<(usize, usize)>, speed_x: impl Fn(i32) -> i32) {
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        let g = &self.game;
        frame.rect_blend(0, 0, fw, TOP_BAR, PANEL, 196);
        let put = |frame: &mut Frame, x: &mut i32, y: i32, s: String, c: [u8; 3]| {
            text(frame, *x, y, &s, c);
            *x += text_width(&s) + 7;
        };

        // Row 1: the people.
        let (_, free_beds) = g.housing();
        let census = g.census();
        let mut x = 3;
        put(frame, &mut x, 2, format!("PEOPLE {}", g.villagers()), INK);
        put(frame, &mut x, 2, format!("KIDS {}", census.children), DIM);
        put(frame, &mut x, 2, format!("FREE BEDS {free_beds}"), if free_beds > 0 { GOOD } else { INK });
        put(frame, &mut x, 2, format!("NO WORK {}", census.no_job), if census.no_job > 0 { INK } else { DIM });
        if g.homeless() > 0 {
            put(frame, &mut x, 2, format!("HOMELESS {}", g.homeless()), WARN);
        }
        if g.dry > 0 {
            put(frame, &mut x, 2, format!("NO WATER {}", g.dry), WARN);
        }
        if g.coin > 0 {
            put(frame, &mut x, 2, format!("COIN {}", g.coin), [240, 208, 110]);
        }
        if g.arriving() > 0 {
            put(frame, &mut x, 2, format!("COMING {}", g.arriving()), DIM);
        }

        // Row 2: the stores, as a row of coloured chips with a number each.
        // Only what the village has (and always food and wood). A number turns
        // amber when the store for it is nearly full. Pointing at a chip names it.
        let mut x = 3;
        let mut pointed: Option<String> = None;
        for (i, cargo) in Cargo::ALL.iter().enumerate() {
            let (have, room) = (g.stock(*cargo), g.capacity(*cargo));
            if have == 0 && i > 1 {
                continue;
            }
            let label = have.to_string();
            let w = 5 + text_width(&label);
            frame.rect(x, 11, 3, 5, CHIPS[i]);
            text(frame, x + 5, 11, &label, if have * 10 >= room * 9 { WARN } else { INK });
            if (x - 2..x + w + 3).contains(&self.mouse.0) && (9..TOP_BAR).contains(&self.mouse.1) {
                let flow = g.flow_yesterday[i];
                pointed = Some(format!("{} {have} OF {room} - YESTERDAY +{} -{}", cargo.name(), flow[0], flow[1]));
            }
            x += w + 6;
        }

        // Right: pause and speed buttons, the date below.
        for k in 0..=SPEEDS.len() as i32 {
            let label = if k == 0 { "II".to_string() } else { format!("X{}", SPEEDS[k as usize - 1]) };
            let on = if k == 0 { self.paused } else { !self.paused && self.speed == k as usize - 1 };
            let bx = speed_x(k);
            frame.outline(bx, 1, SPEED_W, 8, if on { [226, 172, 88] } else { [70, 64, 58] });
            text(frame, bx + (SPEED_W - text_width(&label)) / 2, 3, &label, if on { [250, 226, 170] } else { DIM });
        }
        let hours = g.clock.day_frac() * 24.0;
        let date = format!(
            "Y{} {} {}  {:02}:{:02}",
            g.clock.year() + 1,
            SEASON_NAMES[g.clock.season()],
            g.clock.day_of_season() + 1,
            hours as u32,
            (hours.fract() * 60.0) as u32
        );
        text(frame, fw - text_width(&date) - 3, 11, &date, DIM);
        if let Some(line) = pointed {
            let w = text_width(&line) + 6;
            let tx = (self.mouse.0 - w / 2).clamp(1, (fw - w - 1).max(1));
            frame.rect_blend(tx, TOP_BAR + 1, w, 9, PANEL, 230);
            text(frame, tx + 3, TOP_BAR + 3, &line, INK);
        }

        if self.people && g.hall.is_some() {
            self.draw_people(frame);
        }

        // Build menu: the open category's buildings above the row of categories.
        for (r, row) in rows.iter().enumerate() {
            for (i, (label, button)) in row.iter().enumerate() {
                let (bx, by) = layouts[r].button(i);
                let active = match *button {
                    Button::Pick(tool) => self.tool == tool,
                    Button::Tab(c) => self.menu == Some(c),
                };
                frame.rect_blend(bx, by, BUTTON_W, BUTTON_H, if r == 1 { [30, 26, 24] } else { PANEL }, 210);
                let edge = if active {
                    [226, 172, 88]
                } else if hover == Some((r, i)) {
                    [150, 140, 120]
                } else {
                    [70, 64, 58]
                };
                frame.outline(bx, by, BUTTON_W, BUTTON_H, edge);
                text(frame, bx + (BUTTON_W - text_width(label)) / 2, by + 3, label, if active { [250, 226, 170] } else { INK });
            }
        }
        let layout = if rows[0].is_empty() { layouts[1] } else { layouts[0] };

        let centred = |frame: &mut Frame, y: i32, s: &str, c: [u8; 3]| text_shadow(frame, (fw - text_width(s)) / 2, y, s, c);
        if self.message_time > 0.0 {
            centred(frame, layout.y - 9, &self.message, WARN);
        } else if matches!(self.tool, Tool::Build(_)) {
            centred(frame, layout.y - 9, "CLICK TO MARK - SCROLL TO TURN - CTRL+SCROLL ZOOMS", DIM);
        }
        if g.hall.is_none() && self.tool == Tool::None && !self.help {
            centred(frame, fh / 2 - 24, "THE LAST PEOPLE NEED A HOME", INK);
            centred(frame, fh / 2 - 15, "PRESS T AND MARK WHERE THE TOWN HALL SHALL STAND", INK);
            centred(frame, fh / 2 - 6, "F1 FOR HELP", DIM);
        }

        if self.help {
            let w = HELP.iter().map(|l| text_width(l)).max().unwrap_or(0) + 12;
            let h = HELP.len() as i32 * 8 + 10;
            let (hx, hy) = ((fw - w) / 2, (fh - h) / 2);
            frame.rect_blend(hx, hy, w, h, PANEL, 226);
            frame.outline(hx, hy, w, h, [110, 100, 86]);
            for (i, line) in HELP.iter().enumerate() {
                text(frame, hx + 6, hy + 6 + i as i32 * 8, line, INK);
            }
        }
    }
}
