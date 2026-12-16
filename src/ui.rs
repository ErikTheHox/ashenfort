//! The player's side of the game: camera, build tools and the HUD. Knows nothing
//! about windows; it is fed an `Input` each frame and draws into a `Frame`.

mod army;
mod badge;
mod card;

/// The most letters a search field takes (`Session::find`).
const FIND_MOST: usize = 14;
/// `Session::typing`'s kind for a carpenter's order figure (0-2 are the trader's),
/// for the population lock's cap on the town screen, and for a good's
/// minimum target on the statistics (its index the good).
pub const ORDER_TYPING: u8 = 3;
pub const CAP_TYPING: u8 = 4;
pub const TARGET_TYPING: u8 = 5;
/// A store's target for a good on its card (its index the good; the store:
/// `order_at`).
pub const STORE_TYPING: u8 = 6;
/// A minimum target's - and + step (`Session::step`).
const TARGET_STEP: u32 = 10;
pub mod sounds;
pub mod tools;
pub mod status;
pub mod menu;
pub mod scroll;
use crate::config::*;
use crate::render::font::{pen_as_is, shown, text, text_as_is, text_shadow, text_width, width_as_is, CHAR_H, CHAR_W, LINE};
use crate::render::{art, view_ladder, Camera, Frame, Renderer};
use crate::sim::building::{Building, Flow, Kind, Pose};
use crate::sim::land::{owns, Soil};
use crate::sim::npc::{extras, recipes, Cargo};
use crate::sim::war::{kit, Arm, Order};
use crate::sim::{Command, Game, Setup};

/// The work order's panel (the owner, 2026-11-21: a panel of its own, up
/// and down arrows): the lines above the trades, the side of an arrow
/// button, the space between its columns, and its heading.
const ORDER_TOP: i32 = 1;
const ARROW_B: i32 = 7;
const ORDER_GAP: i32 = 12;
const ORDER_HEAD: &str = "WORK ORDER - FILLED FROM THE TOP";

/// The work order's panel: its box, how many trades to a column, and a
/// column's width (`Session::orders_panel`).
struct OrdersBox {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    per: i32,
    col_w: i32,
}

impl OrdersBox {
    /// Where the `i`th trade's line starts.
    fn at(&self, i: i32) -> (i32, i32) {
        let (col, row) = (i / self.per, i % self.per);
        (self.x + PANEL_PAD + col * (self.col_w + ORDER_GAP), self.y + PANEL_PAD + (ORDER_TOP + row) * LINE)
    }

    /// The `i`th trade's up and down arrow, top left.
    fn arrows(&self, i: i32) -> [(i32, i32); 2] {
        let (tx, ty) = self.at(i);
        let right = tx + self.col_w;
        [(right - 2 * ARROW_B - 2, ty - 2), (right - ARROW_B, ty - 2)]
    }
}

/// An arrow on the work order's panel: a trade to move up, or down.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OrderAct {
    Up(Kind),
    Down(Kind),
}
/// A line of the war panel: its words, a figure at the right, their
/// colour, the clickable parts of the words (first character, length, what
/// a click does), and marks instead of words (`card::Row::Marks`).
type WarLine = (String, String, [u8; 3], Vec<(usize, usize, WarAct)>, Vec<card::MarkItem>);
/// The war panel's pictures, seven pixels high at most: a war horn (the
/// next raid), ours out (a flag), a flame (burnt), a broken roof
/// (smashed), and the war map's four alerts as it draws them.
const WAR_HORN: [&str; 5] = ["#....", "##...", "#.###", "##..#", "#.###"];
const WAR_OUT: [&str; 7] = ["#####", "####.", "###..", "#....", "#....", "#....", "#...."];
const WAR_FLAME: [&str; 7] = ["..#..", "..#..", ".##..", ".###.", "#####", "##.##", ".###."];
const WAR_SMASHED: [&str; 6] = ["..#..", ".#.#.", "#...#", ".....", "#.#.#", "##.##"];
const WAR_BREACH: [&str; 5] = ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"];
const WAR_NO_KIT: [&str; 5] = ["#####", "#####", "#####", ".###.", "..#.."];
const WAR_NO_FOOD: [&str; 5] = [".....", "#...#", "#####", "#####", ".###."];
const WAR_LOW_ARROWS: [&str; 5] = ["..#..", ".###.", "#.#.#", "..#..", "..#.."];

/// A side the dead come from, short: THE SOUTH-EAST is SE.
fn side_short(side: &str) -> String {
    side.trim_start_matches("THE ").split('-').map(|w| &w[..1]).collect()
}

/// A store's panel: how many goods to a column, a column's width, and the
/// lines above the goods.
use crate::time::SEASON_NAMES;
use crate::world::{CATTLE, FARM_NAMES};

/// What a click has picked out for `Session::linked`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Building(u16),
    Npc(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    None,
    Build(Kind),
    Bulldoze,
    /// Placing a garrison's rally flag, or the spawn point, on the map.
    Rally(u16),
    SpawnPoint,
    /// Where a company is to go, or the company that is to join it (the
    /// company's id).
    Move(u32),
    Join(u32),
}

/// What a click on the war panel does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WarAct {
    Spawn,
    SpawnClear,
    Map,
    /// A company picked out, and the view taken to it.
    Find(u32),
    /// Disband: asked first, done on the second click.
    Disband(u32),
    /// The next page of companies.
    Page,
}

/// Companies listed to a page of the war panel.
const COMPANY_PAGE: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Pause,
    Speed(usize),
    Tool(Tool),
    Cancel,
    Help,
    People,
    /// Turns the house tool's snapping into rows on or off.
    Snap,
    /// F: flips the building in hand side to side - or, if it looks
    /// the same flipped, turns it a quarter, one way or the other.
    Flip,
    /// The war map on or off.
    WarMap,
    /// Picks the companies kept in a group - picked already, the view to
    /// them - or, with Ctrl (Shift too: a browser keeps Ctrl and a digit for
    /// its tabs), keeps those picked in it.
    Group(usize),
    /// Takes a building like the one under the mouse in hand, set as it is
    /// (`Session::copy_at`).
    Copy,
    /// Enter: builds the wall or moat drawn out.
    Confirm,
    /// The debug view on or off: ranges of buildings and companies on guard.
    Debug,
    /// A build menu tab opened from the keyboard (< Z X C V B N M, as the
    /// tabs stand); with a list open a digit picks from it.
    /// (`Speed(i)`: 1 to 4 while no list is open.)
    Category(usize),
    /// The game a speed faster, after the fastest the slowest again (no key
    /// of its own since 2026-11-24: the speeds are 1 to 4).
    NextSpeed,
}

/// The wheel in a browser, as steps (`WHEEL_QUIET`, `WHEEL_REPEAT`): the
/// first event of a burst - or one turned the other way - steps at once;
/// the rest of the burst steps again only every WHEEL_REPEAT. (A step a
/// frame took the whole zoom at one flick.)
#[derive(Default)]
pub struct WheelBurst {
    /// When the last event came and the last step was taken, and its way.
    last_event: Option<f64>,
    last_step: f64,
    way: i32,
}

impl WheelBurst {
    /// The step for this frame's wheel (`raw`, as the page gave it) at `now`
    /// seconds: -1, 0 or 1.
    pub fn step(&mut self, raw: f32, now: f64) -> i32 {
        if raw == 0.0 {
            return 0;
        }
        let way = if raw > 0.0 { 1 } else { -1 };
        let fresh = self.last_event.is_none_or(|t| now - t > WHEEL_QUIET) || way != self.way;
        self.last_event = Some(now);
        if fresh || now - self.last_step >= WHEEL_REPEAT {
            (self.last_step, self.way) = (now, way);
            way
        } else {
            0
        }
    }
}

/// What the player did this frame.
#[derive(Default, Clone)]
pub struct Input {
    /// The mouse, in the UI layer's pixels.
    pub mx: i32,
    pub my: i32,
    /// The mouse in the world frame's pixels; if not given, worked out from
    /// `mx`, `my` (both frames cover the same screen).
    pub world_mouse: Option<(i32, i32)>,
    pub left_pressed: bool,
    /// The left button let go this frame: what a menu's buttons act on
    /// (`menu::Clicks`); the game's own panels act on the press.
    pub left_released: bool,
    pub left_down: bool,
    pub right_down: bool,
    pub middle_down: bool,
    /// Ctrl held: the wheel zooms even while a building is being placed.
    pub ctrl: bool,
    /// Shift held: a house goes exactly where it is put, not into the row beside it.
    pub shift: bool,
    /// Alt held: the right click sends the picked companies to FALL BACK there.
    pub alt: bool,
    /// +1 = zoom in one step, -1 = zoom out.
    pub wheel: i32,
    /// A zoom key pressed this frame: a step in (1) or out (-1), about the
    /// middle of the view (`Action::Zoom`).
    pub zoom: i32,
    /// Direction held on the keyboard, each component -1, 0 or 1.
    pub pan: (f32, f32),
    pub rotate: f32,
    /// The status overlay's key held down.
    pub status: bool,
    pub keys: Vec<Key>,
    /// The keys a click of the middle button stands for (a drag moves the view).
    pub middle: Vec<Key>,
    /// What was typed this frame: digits, '\u{8}' for Backspace and '\t'
    /// for Tab (a figure being typed into a field, `Session::typing`).
    pub typed: Vec<char>,
}

/// A left-button drag boxing companies in (`Session::boxing`).
struct Boxing {
    from: (f32, f32),
    screen: (i32, i32),
    moved: bool,
    before: (Option<u16>, Option<u32>, Option<Link>, Vec<u32>),
}

/// A wall or moat being drawn out, length after length, end to end: the
/// points it runs through (the first where it starts, each next the end of
/// a length) - one wall through them all (`wall::path`, the owner,
/// 2026-12-07; till then a wall to each length, each with a bend of its
/// own) - which side of it faces the dead once the player has said (FLIP;
/// None: chosen by itself, `Game::path_side`), which point is being
/// dragged, and whether the press that started it is still held. Nothing
/// is laid until all of it is built. (A bridge: its two ends.)
struct Draft {
    pts: Vec<(f32, f32)>,
    side: Option<f32>,
    grabbed: Option<usize>,
    held: bool,
}

/// A bridge's two ends, where its draft's markers go once let go (a pixel
/// in from each, so drawn again from them it lies as it did), the one
/// nearer `first` first.
fn bridge_ends(p: &Pose, first: (f32, f32)) -> Vec<(f32, f32)> {
    let f = p.front() - 1.0;
    let ends = [(p.x - p.dx * f, p.y - p.dy * f), (p.x + p.dx * f, p.y + p.dy * f)];
    let d = |e: (f32, f32)| (e.0 - first.0).hypot(e.1 - first.1);
    if d(ends[0]) <= d(ends[1]) { ends.to_vec() } else { vec![ends[1], ends[0]] }
}

impl Draft {
    /// Has it a length yet (not its start alone)?
    fn drawn(&self) -> bool {
        self.pts.len() >= 2
    }

    /// Where length `k`'s middle marker is: halfway along it.
    fn mid(&self, k: usize) -> (f32, f32) {
        ((self.pts[k].0 + self.pts[k + 1].0) / 2.0, (self.pts[k].1 + self.pts[k + 1].1) / 2.0)
    }

    /// A right click on it at `at` (the owner, 2026-12-07): on a point's
    /// square (within `grab`), that point is taken away; on one of its
    /// lengths (within `half` of its middle line), a new point is put
    /// there, on the line, for shaping it by. True if it did either.
    fn right_click(&mut self, at: (f32, f32), grab: f32, half: f32) -> bool {
        let d = |p: (f32, f32)| (p.0 - at.0).hypot(p.1 - at.1);
        if let Some(k) = (0..self.pts.len()).find(|&k| d(self.pts[k]) <= grab) {
            self.pts.remove(k);
            return true;
        }
        let (line, _) = crate::sim::wall::path(&self.pts, 0.5);
        let Some(on) = line.iter().min_by(|a, b| d((a.x, a.y)).total_cmp(&d((b.x, b.y)))).filter(|q| d((q.x, q.y)) <= half) else { return false };
        // Which length it is on: the one whose straight way lies nearest.
        let off = |k: usize| {
            let (a, b) = (self.pts[k], self.pts[k + 1]);
            let (vx, vy) = (b.0 - a.0, b.1 - a.1);
            let t = (((on.x - a.0) * vx + (on.y - a.1) * vy) / (vx * vx + vy * vy).max(1e-6)).clamp(0.0, 1.0);
            (a.0 + vx * t - on.x).hypot(a.1 + vy * t - on.y)
        };
        let Some(k) = (0..self.pts.len() - 1).min_by(|&a, &b| off(a).total_cmp(&off(b))) else { return false };
        self.pts.insert(k + 1, (on.x, on.y));
        true
    }
}

/// The build menu: a row of categories, and above it the buildings of the
/// one that is open. Before there is a town hall only that is offered.
const MENU: [(&str, &[Tool]); 10] = [
    (
        "HOMES",
        &[
            Tool::Build(Kind::House),
            Tool::Build(Kind::TownHouse),
            Tool::Build(Kind::FirePit),
            Tool::Build(Kind::Alehouse),
            Tool::Build(Kind::Market),
        ],
    ),
    // The food in two tabs since 2026-12-02 (the owner's; FOOD till then):
    // what is taken from the land and the water with nothing brought, and
    // what turns something brought into more food. (The sheep farm in
    // RESOURCES since 2026-12-02.)
    (
        "HARVEST",
        &[
            Tool::Build(Kind::Farm),
            Tool::Build(Kind::Forager),
            Tool::Build(Kind::Hunter),
            Tool::Build(Kind::Dock),
            // (Back from RESOURCES, 2026-12-06, the owner's: "now there is
            // space there"; last, so the others keep their digits.)
            Tool::Build(Kind::HayCutter),
        ],
    ),
    (
        "KITCHENS",
        &[
            Tool::Build(Kind::MushroomFarm),
            Tool::Build(Kind::PigFarm),
            Tool::Build(Kind::Mill),
            Tool::Build(Kind::Bakery),
            Tool::Build(Kind::Brewery),
        ],
    ),
    (
        "RESOURCES",
        &[
            Tool::Build(Kind::Woodcutter),
            Tool::Build(Kind::ClayPit),
            Tool::Build(Kind::Mine),
            Tool::Build(Kind::CoalMine),
            Tool::Build(Kind::IronMine),
            Tool::Build(Kind::SulphurMine),
            // (Magic: `config::MAGIC`.)
            Tool::Build(Kind::CrystalMine),
            // (From FOOD, 2026-12-02, for the mushroom farm: wool is what
            // it is for.)
            Tool::Build(Kind::SheepFarm),
        ],
    ),
    (
        "INDUSTRY",
        &[
            Tool::Build(Kind::Smithy),
            Tool::Build(Kind::Carpenter),
            Tool::Build(Kind::Smelter),
            Tool::Build(Kind::CharcoalBurner),
            Tool::Build(Kind::Tannery),
            Tool::Build(Kind::Spinner),
            Tool::Build(Kind::Weaver),
            Tool::Build(Kind::TileKiln),
            Tool::Build(Kind::Stable),
        ],
    ),
    (
        "STORAGE",
        &[
            Tool::Build(Kind::Warehouse),
            Tool::Build(Kind::StorageYard),
            Tool::Build(Kind::Yard),
            // (The hauler just above the armory: the owner, 2026-11-25.)
            Tool::Build(Kind::Logistics),
            Tool::Build(Kind::Armory),
            Tool::Build(Kind::ArrowSupply),
            Tool::Build(Kind::ExplosiveStorage),
        ],
    ),
    (
        "TOWN",
        &[
            // (The town planner first: the owner, 2026-11-25.)
            Tool::Build(Kind::TownPlanner),
            Tool::Build(Kind::Bridge),
            Tool::Build(Kind::FireBrigade),
            // (Before the demolish tool, which has keys of its own: 2026-11-27.)
            Tool::Build(Kind::PavingYard),
            Tool::Build(Kind::Mason),
            Tool::Bulldoze,
        ],
    ),
    (
        "ARMS",
        &[
            Tool::Build(Kind::Woodwright),
            Tool::Build(Kind::Weaponsmith),
            Tool::Build(Kind::Arrowsmith),
            Tool::Build(Kind::Leatherworker),
            // (Black powder: `config::BLACK_POWDER`.)
            Tool::Build(Kind::PowderMaker),
            Tool::Build(Kind::CannonMaker),
            Tool::Build(Kind::BombForge),
            // (Magic: `config::MAGIC`.)
            Tool::Build(Kind::StoneCircle),
            // (From MILITARY, 2026-12-01, the owner's: the thunder mortar
            // was the eleventh there, with no digit of its own.)
            Tool::Build(Kind::TrainingGround),
        ],
    ),
    (
        "MILITARY",
        &[
            Tool::Build(Kind::Garrison),
            Tool::Build(Kind::Tower),
            Tool::Build(Kind::Ballista),
            // (The training ground in ARMS since 2026-12-01: ten to a tab.)
            // (Black powder: `config::BLACK_POWDER`.)
            Tool::Build(Kind::CannonTower),
            // (Magic: `config::MAGIC`.)
            Tool::Build(Kind::MageTower),
            Tool::Build(Kind::ThunderMortar),
        ],
    ),
    // (From MILITARY, with the traps: the owner, 2026-12-04.)
    (
        "WALLS",
        &[
            Tool::Build(Kind::Rampart),
            Tool::Build(Kind::StoneWall),
            Tool::Build(Kind::Moat),
            Tool::Build(Kind::Gate),
            Tool::Build(Kind::Stakes),
            Tool::Build(Kind::PowderMine),
        ],
    ),
];
const HALL_BUTTON: Tool = Tool::Build(Kind::TownHall);

/// A build menu tab's name (for the key list).
pub fn category_name(c: usize) -> &'static str {
    MENU.get(c).map_or("?", |m| m.0)
}

/// The digit that picks item `i` of an open list: 1 to 9, then 0 - and
/// none past the tenth, which no digit picks (an eleventh showed a 1 till
/// 2026-12-01; no tab has one now, `every_build_tab_has_a_digit_for_each`).
fn item_digit(i: usize) -> String {
    if i < 10 { ((i + 1) % 10).to_string() } else { String::new() }
}
/// The building whose picture each category's tab shows.

/// A build menu entry's name: the building's own (`Kind::name`), so that
/// the menu, the cards and the messages all say the same.
fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Build(kind) => kind.name(),
        Tool::Bulldoze => "CLEAR",
        _ => "",
    }
}

/// The panels that can be dragged about.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Town,
    War,
    /// The town plan.
    Plan,
    /// The work order.
    Orders,
}

/// The windows the left-hand buttons open, in the order they stand from
/// the buttons rightwards (`Session::left_x`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Left {
    Town,
    Orders,
    Stats,
    War,
}

/// The panels open at the start of a frame (`Session::open_panels`).
struct Open {
    people: bool,
    stats: bool,
    war: bool,
    orders: bool,
    help: bool,
    picked: Vec<u32>,
    watched: (Option<u32>, Option<Link>),
    detail: Option<Vec<Cargo>>,
}

/// What a panel's X closes (`Session::close_x`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Close {
    /// The pinned card (and with it the town plan).
    Pinned,
    /// The card held by its pin (`Session::held`).
    Held,
    /// The pinned building's own panel (a garrison's, a town planner's, a
    /// paving yard's), and the held building's: the other tab of its card
    /// (`Session::tabs`), so either X lets the building go.
    PinnedPanel,
    HeldPanel,
    Plan,
    Picked,
    War,
    Town,
    Orders,
    Stats,
    Help,
    Watched,
    Detail,
    /// The wall window's BUILD, FLIP and DROP.
    WallBuild,
    WallDrop,
    WallFlip,
}

/// The size of the wall window's BUILD and DROP.
const WALL_BUTTON: (i32, i32) = (44, 15);

/// A panel's X: a small plank button in its top right corner, inside the
/// frame's brass corner (the owner, 2026-11-22).
/// The wheel's step on a card too tall for the screen, in pixels.
const CARD_WHEEL: i32 = 16;

/// The scrollbar of a pinned card `w` x `h` at (x, y) when it runs past the
/// bottom of a frame `fh` high, `first` pixels scrolled: in the card's
/// right margin, from under its X to above its frame's foot.
fn card_bar(x: i32, y: i32, (w, h): (i32, i32), foot: i32, first: usize) -> Option<scroll::Bar> {
    let room = foot - y;
    (h > room).then(|| scroll::Bar { x: x + w - PANEL_PAD + 1, y: y + 20, h: room - 30, first: first.min((h - room) as usize), shown: room as usize, total: h as usize })
}

/// How far a card scrolled by `bar` is to be scrolled to show the part of it
/// `top` to `top + h` (from its top) whole: no further than it must.
fn into_view(bar: &scroll::Bar, (top, h): (i32, i32)) -> usize {
    // (A little room to spare: the frame's foot is drawn over the band's end.)
    let least = top + h + 8 - bar.shown as i32;
    (bar.first as i32).max(least).min(top - 4).clamp(0, bar.last() as i32) as usize
}

fn close_spot(x: i32, y: i32, w: i32) -> (i32, i32, i32, i32) {
    const SIZE: i32 = 11;
    (x + w - SIZE - 8, y + 6, SIZE, SIZE)
}

/// A panel `w` x `h` wanted at `at`, kept on the screen and under the top bar.
fn on_screen(at: (i32, i32), w: i32, h: i32, fw: i32, fh: i32) -> (i32, i32) {
    (at.0.clamp(0, (fw - w).max(0)), at.1.clamp(TOP_BAR, (fh - h).max(TOP_BAR)))
}

/// A change as one figure: "+3" in green, "-2" in red, "0" dim.
fn change(made: u32, used: u32) -> (String, [u8; 3]) {
    let d = made as i64 - used as i64;
    if d > 0 {
        (format!("+{d}"), GOOD)
    } else if d < 0 {
        (d.to_string(), WARN)
    } else {
        ("0".to_string(), DIM)
    }
}

/// What a button in the build menu does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Tab(usize),
    Pick(Tool),
}

/// The category a tool is listed under.
fn category(tool: Tool) -> Option<usize> {
    MENU.iter().position(|(_, tools)| tools.contains(&tool))
}

const BUTTON_W: i32 = 74;
/// A build menu tab: its picture above its name (the owner's mock-up, 2026-11-20).
const TAB_H: i32 = art::TAB_ICON + CHAR_H + 8;
/// A build menu tab with no room for its name: its picture and key only,
/// the name in a tip (2026-12-02). (Ten of them on one row in a 1280-wide
/// window: 3 px narrower since 2026-12-04.)
const TAB_BARE: (i32, i32) = (art::TAB_ICON + 13, art::TAB_ICON + 8);
/// A building's row in the build menu's list.
const LIST_H: i32 = 16;
/// The top bar's plaques: their height, the room above them, and how far
/// down the screen the bar reaches.
const PLAQUE_H: i32 = 14;
const TOP_BAR: i32 = PLAQUE_H + 4;
/// Where panels and cards at the right of the screen open: under the wave
/// timer.
const RIGHT_TOP: i32 = TOP_BAR + PLAQUE_H + 2;
/// What a building is for, in a line or two for its card on the build menu:
/// what it makes, from what, and what else it does.
/// A moment as the top bar's clock gives it: "Y1 AUT 5 18:05".
fn when(tick: u64) -> String {
    let c = crate::time::Clock { tick };
    let hours = c.day_frac() * 24.0;
    format!("Y{} {} {} {:02}:{:02}", c.year() + 1, &SEASON_NAMES[c.season()][..3], c.day_of_season() + 1, hours as u32, (hours.fract() * 60.0) as u32)
}


/// A batch as the build menu's tip shows it: what goes in, each with how
/// many, and what comes out.
type Batch = (Vec<(BandIcon, u32)>, (BandIcon, u32));

/// What a band shows by its icon: a good, one of the top bar's pictures (the
/// villager a recruit is) or a troop.
#[derive(Clone, Copy)]
enum BandIcon {
    Good(Cargo),
    Pic(art::Pic),
    Troop(Arm),
}

/// A row of the build menu's tip: a line of words; what a building costs,
/// by the goods' icons (each with its figure, and whether the stores lack
/// it), the hours it takes to build and the most who build it at once; or
/// what it makes, as its card's recipe band - each batch it can make side
/// by side, what goes in > what comes out, by the goods' icons.
enum MenuTip {
    Text(String, [u8; 3]),
    Cost(Vec<(Cargo, u32, bool)>, u32, u32),
    Band(Vec<Batch>),
}

/// A level line, for a figure that did not move (beside `art::ARROW_UP`
/// and `ARROW_DOWN`).
const LEVEL: [&str; 3] = [".....", "#####", "....."];
/// A clock face, the hours a building takes.
const CLOCK: [&str; 7] = ["..###..", ".#...#.", "#..#..#", "#..##.#", "#.....#", ".#...#.", "..###.."];
const TIP_GOLD: [u8; 3] = art::pal::TRIM_LIGHT;
/// A good in a band: its icon and how many (no figure for 0: as much as
/// the year gives, a farm's crops).
fn tip_good_w(n: u32) -> i32 {
    if n == 0 { art::ICON } else { art::ICON + 2 + text_width(&n.to_string()) }
}

/// What a building that gathers, hunts, fishes, mows or keeps animals
/// brings in, as a band of what it makes with nothing going in: each good
/// and how much a trip or a head, a farm's crops as it chooses (the owner,
/// 2026-11-26: the food buildings' tips like the mines').
fn gathered(kind: Kind) -> Vec<Batch> {
    let out = |c: Cargo, n: u32| (Vec::new(), (BandIcon::Good(c), n));
    match kind {
        Kind::Forager => vec![out(Cargo::Food, FORAGE_FOOD as u32)],
        Kind::Hunter => vec![out(Cargo::Meat, GAME_MEAT as u32), out(Cargo::Hides, 1)],
        Kind::Dock => vec![out(Cargo::Fish, FISH_CATCH as u32)],
        Kind::HayCutter => vec![out(Cargo::Hay, HAY_CARRY as u32)],
        Kind::SheepFarm => vec![out(Cargo::Wool, WOOL_PER_HEAD as u32), out(Cargo::Meat, MEAT_PER_SHEEP as u32), out(Cargo::Hides, 1)],
        Kind::PigFarm => vec![out(Cargo::Meat, MEAT_PER_PIG as u32), out(Cargo::Hides, 1)],
        Kind::Farm => [Cargo::Grain, Cargo::Potatoes, Cargo::Hemp].map(|c| out(c, 0)).to_vec(),
        _ => Vec::new(),
    }
}

/// What a garrison hires, as a band: a villager and the kit each recruit
/// takes from the stores > the troop (the owner, 2026-12-01: "like the
/// producing buildings"). (The militia at the town hall since 2026-12-04.)
fn hired(kind: Kind) -> Vec<Batch> {
    let arms: &[Arm] = match kind {
        Kind::Garrison => &[Arm::Sword, Arm::Bow, Arm::Raider],
        _ => &[],
    };
    arms.iter()
        .map(|&arm| {
            let mut ins = vec![(BandIcon::Pic(art::Pic::People), 1)];
            ins.extend(kit(arm).iter().map(|&(c, n)| (BandIcon::Good(c), n)));
            if arm.quiver() > 0 {
                ins.push((BandIcon::Good(Cargo::Arrows), arm.quiver()));
            }
            // (A raider's horse, from a horse farm.)
            if arm.mounted() {
                ins.push((BandIcon::Pic(art::Pic::Horse), 1));
            }
            (ins, (BandIcon::Troop(arm), 1))
        })
        .collect()
}

/// A batch's width in a band: its goods in, ">", what comes out.
fn tip_batch_w((ins, (_, n)): &Batch) -> i32 {
    ins.iter().map(|&(_, k)| tip_good_w(k)).max().map_or(0, |w| w + 3 * CHAR_W) + tip_good_w(*n)
}

impl MenuTip {
    fn builders(most: u32) -> String {
        format!("UP TO {most} BUILDERS")
    }

    fn height(&self) -> i32 {
        match self {
            MenuTip::Text(..) => LINE,
            MenuTip::Cost(..) => LINE + 3,
            MenuTip::Band(batches) => (batches.iter().map(|b| b.0.len()).max().unwrap_or(1).max(1) as i32 * (art::ICON + 1) + 6).max(art::ICON + 6) + 2,
        }
    }

    fn width(&self) -> i32 {
        match self {
            MenuTip::Text(l, _) => text_width(l),
            MenuTip::Cost(goods, hours, most) => {
                goods.iter().map(|&(_, n, _)| art::TOP_ICON + 2 + text_width(&n.to_string()) + 2 * CHAR_W).sum::<i32>() + CLOCK[0].len() as i32 + 2 + text_width(&format!("{hours}H")) + 2 * CHAR_W + text_width(&MenuTip::builders(*most))
            }
            MenuTip::Band(batches) => 6 + batches.iter().map(tip_batch_w).sum::<i32>() + (batches.len() as i32 - 1) * 4 * CHAR_W,
        }
    }

    /// Drawn with its top left at (x, y), `inner` wide.
    fn draw(&self, frame: &mut Frame, x: i32, y: i32, inner: i32) {
        match self {
            MenuTip::Text(l, c) => text(frame, x, y, l, *c),
            MenuTip::Cost(goods, hours, most) => {
                let (mut x, ty) = (x, y + (art::TOP_ICON - CHAR_H) / 2);
                for &(c, n, short) in goods {
                    art::goods_icon_small(frame, c as usize, x, y);
                    x += art::TOP_ICON + 2;
                    let n = n.to_string();
                    text(frame, x, ty, &n, if short { WARN } else { INK });
                    x += text_width(&n) + 2 * CHAR_W;
                }
                art::glyph(frame, &CLOCK, x, y + (art::TOP_ICON - CLOCK.len() as i32) / 2, INK);
                x += CLOCK[0].len() as i32 + 2;
                let hours = format!("{hours}H");
                text(frame, x, ty, &hours, INK);
                x += text_width(&hours) + 2 * CHAR_W;
                text(frame, x, ty, &MenuTip::builders(*most), DIM);
            }
            MenuTip::Band(batches) => {
                let h = self.height() - 2;
                art::slot_box(frame, x, y, inner, h - 2, art::Tone::Plain);
                let mid = y + (h - 2) / 2;
                let good = |frame: &mut Frame, what: BandIcon, n: u32, x: i32, y: i32| {
                    match what {
                        BandIcon::Good(c) => art::goods_icon(frame, c as usize, x, y),
                        BandIcon::Pic(p) => art::pic_large(frame, p, x, y),
                        BandIcon::Troop(arm) => art::troop_icon(frame, arm as usize, x, y),
                    }
                    if n > 0 {
                        text(frame, x + art::ICON + 2, y + (art::ICON - CHAR_H) / 2, &n.to_string(), TIP_GOLD);
                    }
                };
                let mut x = x + 3;
                for (k, batch @ (ins, (to, n))) in batches.iter().enumerate() {
                    // (Between batches a thin rule.)
                    if k > 0 {
                        frame.rect(x - 2 * CHAR_W, y + 3, 1, h - 8, art::pal::WOOD_LIGHT);
                    }
                    let (start, top) = (x, mid - ins.len() as i32 * (art::ICON + 1) / 2);
                    for (k, &(c, n)) in ins.iter().enumerate() {
                        good(frame, c, n, x, top + k as i32 * (art::ICON + 1));
                    }
                    if !ins.is_empty() {
                        x += ins.iter().map(|&(_, n)| tip_good_w(n)).max().unwrap_or(0) + CHAR_W;
                        text(frame, x, mid - CHAR_H / 2, ">", TIP_GOLD);
                        x += 2 * CHAR_W;
                    }
                    good(frame, *to, *n, x, mid - art::ICON / 2);
                    x = start + tip_batch_w(batch) + 4 * CHAR_W;
                }
            }
        }
    }
}

/// What the build menu says of a building below its costs and its band: one
/// short line, none where the pictures say it all (the owner, 2026-12-04).
fn kind_makes(kind: Kind) -> &'static str {
    match kind {
        Kind::TownHall => "COMES WITH A BARN AND A LARGE YARD",
        Kind::House => "GARDEN FOOD IN SUMMER AND AUTUMN",
        Kind::TownHouse => "THREE HOUSEHOLDS, NO GARDEN",
        Kind::FirePit => "A MEETING PLACE FOR THE HOUSES AROUND IT",
        Kind::Alehouse => "EVENINGS OUT FOR THE HOUSES AROUND IT",
        Kind::Market => "FOOD FOR THE HOUSES AROUND IT",
        Kind::Farm => "WANTS MORE HANDS AT SOWING AND HARVEST",
        Kind::Forager => "NOT IN WINTER",
        Kind::HayCutter => "FEEDS THE HORSES - NOT IN WINTER",
        Kind::Hunter => "NEEDS FOREST AROUND IT",
        Kind::Dock => "LITTLE IN WINTER, PLENTY IN THE SALMON RUN",
        Kind::SheepFarm => "WOOL ALL YEAR, MEAT AND HIDES IN AUTUMN",
        Kind::PigFarm => "THE PIGS EAT ANY FOOD BUT MEAT",
        Kind::MushroomFarm => "GROWS IN WINTER TOO",
        Kind::Mill => "AS FAST AS THE WIND",
        Kind::Brewery => "FOR THE ALEHOUSE AND THE SOLDIERS",
        Kind::Woodcutter => "FELLS GROWN TREES AND PLANTS NEW ONES",
        Kind::ClayPit => "STANDS BY WATER",
        Kind::SulphurMine => "GOES ONTO A SULPHUR PIT",
        Kind::CrystalMine => "GOES ONTO A CRYSTAL VEIN",
        Kind::CharcoalBurner => "BURNS 50 WOOD INTO 50 COAL IN 2 DAYS",
        Kind::TileKiln => "FOR THE BEST ROOFS AND THE SMITHIES",
        Kind::Smithy => "TOOLS MAKE WORKERS FASTER",
        Kind::Carpenter => "BARRELS FOR ALE AND FOOD, CARTS TO HAUL WITH",
        Kind::Weaver => "COATS FOR THE WINTER",
        Kind::Stable => "A PAIR MAKES A MINE DIG 30% FASTER",
        Kind::Warehouse => "STORES FOOD, HAY AND BARRELS",
        Kind::StorageYard => "STORES WHAT A BARN DOES NOT",
        Kind::Yard => "HALF A LARGE YARD, HOLDING HALF AS MUCH",
        Kind::Logistics => "6 HAULERS WHO DO NOTHING BUT CARRY",
        Kind::Armory => "STORES ARMS AND ARMOUR",
        Kind::ArrowSupply => "600 ARROWS WHERE THE BOWMEN WANT THEM",
        Kind::ExplosiveStorage => "STORES SHELLS AND BLACK POWDER",
        Kind::Bridge => "DRAG BANK TO BANK: 1 WOOD A PIXEL LONG",
        Kind::TownPlanner => "VILLAGERS BUILD ON THEIR OWN IN ITS RING",
        Kind::FireBrigade => "ITS WATER CART PUTS OUT FIRES",
        Kind::PavingYard => "PAVES BUSY PATHS: WALKED TWICE AS FAST",
        Kind::Mason => "4 MASONS WHO MEND AND BUILD",
        Kind::Woodwright => "ARMS FOR THE MILITIA",
        Kind::Weaponsmith => "ARMS FOR THE SWORDSMEN",
        Kind::Leatherworker => "ARMOUR FOR THE SOLDIERS",
        Kind::Arrowsmith => "ARMS FOR THE BOWMEN",
        Kind::TrainingGround => "DRILLED SOLDIERS FIGHT UP TO 50% BETTER",
        Kind::Garrison => "CLICK IT TO HIRE, UP TO 60 A COMPANY",
        Kind::Rampart => "CLICK A WALL: THE WAY UP IT - F TURNS THEM",
        Kind::StoneWall => "20 STONE A SECTION - WALL STAIRS LEAD UP",
        Kind::Moat => "CLICK A WALL TO DIG ALONG IT",
        Kind::Stakes => "SLOW AND WOUND THE DEAD: CLICK A WALL",
        Kind::PowderMine => "GOES OFF UNDER 3 OR MORE OF THE DEAD",
        Kind::Gate => "CLICK A WALL: ONLY THE LIVING PASS",
        Kind::Tower => "10 BOWS, REACHING NEARLY TWICE AS FAR",
        Kind::Ballista => "CREW OF 2 - BEST AGAINST GIANTS",
        Kind::CannonTower => "CREW OF 4 - FIRES AT GROUPS OF 3 OR MORE",
        Kind::MageTower => "1 MAGE - LIGHTNING THAT STRIKES UP TO 6",
        Kind::ThunderMortar => "CREW OF 6 - FIRES AT CROWDS FROM BEHIND A WALL",
        _ => "",
    }
}

/// Breaks a line of text into lines no wider than `width`, at its " - "
/// separators where it can, else between words.
fn wrap(line: &str, width: i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for piece in line.split(" - ").flat_map(|p| {
        // A single piece too wide is broken between words.
        let mut parts: Vec<String> = vec![String::new()];
        for word in p.split(' ') {
            let last = parts.last_mut().unwrap();
            if !last.is_empty() && text_width(&format!("{last} {word}")) > width {
                // (Mid-sentence: in lower case, which `shown` keeps.)
                let mid = !last.ends_with(['.', '!', '?', ':']);
                parts.push(if mid { word.to_ascii_lowercase() } else { word.to_string() });
            } else if last.is_empty() {
                last.push_str(word);
            } else {
                last.push(' ');
                last.push_str(word);
            }
        }
        parts
    }) {
        match lines.last_mut() {
            Some(last) if text_width(&format!("{last} - {piece}")) <= width => {
                last.push_str(" - ");
                last.push_str(&piece);
            }
            _ => lines.push(piece),
        }
    }
    lines
}

/// A good's painted icon (`art::ICON` square), its top left at (x, y).
/// A hover tip: its lines in a note box just below and right of the mouse,
/// kept on the screen (left of it, or above, where there is no room).
pub(crate) fn draw_tip(frame: &mut Frame, mx: i32, my: i32, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let w = lines.iter().map(|l| text_width(l)).max().unwrap_or(0) + 2 * NOTE_PAD;
    let h = lines.len() as i32 * LINE + 2 * NOTE_PAD - 3;
    let (fw, fh) = (frame.w as i32, frame.h as i32);
    let x = if mx + 10 + w <= fw - 1 { mx + 10 } else { (mx - 4 - w).max(1) };
    let y = if my + 12 + h <= fh - 1 { my + 12 } else { (my - 4 - h).max(1) };
    art::note_box(frame, x, y, w, h);
    for (k, line) in lines.iter().enumerate() {
        text(frame, x + NOTE_PAD, y + NOTE_PAD + LINE * k as i32, line, INK);
    }
}

/// A build menu entry's picture: its place among `art::BUILDING_NAMES`, by
/// the name `picture_name` gives it (the owner, 2026-11-26: by their place
/// in the menu, a reordered menu showed the bridge a graveyard).
fn menu_picture(tool: Tool) -> usize {
    art::BUILDING_NAMES.iter().position(|&n| n == picture_name(tool)).unwrap_or(0)
}

/// The name of a build menu entry's picture (`assets/ui/buildings/NAME.png`).
fn picture_name(tool: Tool) -> &'static str {
    let Tool::Build(kind) = tool else { return if tool == Tool::Bulldoze { "clear" } else { "" } };
    match kind {
        Kind::House => "house",
        Kind::TownHouse => "town_house",
        Kind::FirePit => "fire_pit",
        Kind::Alehouse => "alehouse",
        Kind::Market => "market",
        Kind::Farm => "farm",
        Kind::Forager => "forager",
        Kind::MushroomFarm => "mushroom_farm",
        Kind::Hunter => "hunter",
        Kind::HayCutter => "hay_cutter",
        Kind::SheepFarm => "sheep_farm",
        Kind::PigFarm => "pig_farm",
        Kind::Dock => "fishery",
        Kind::Mill => "mill",
        Kind::Bakery => "bakery",
        Kind::Brewery => "brewery",
        Kind::Woodcutter => "woodcutter",
        Kind::ClayPit => "clay_pit",
        Kind::Mine => "quarry",
        Kind::CoalMine => "coal_mine",
        Kind::IronMine => "iron_mine",
        Kind::SulphurMine => "sulphur_mine",
        Kind::CrystalMine => "crystal_mine",
        Kind::Smithy => "smithy",
        Kind::Carpenter => "carpenter",
        Kind::Smelter => "smelter",
        Kind::CharcoalBurner => "charcoal",
        Kind::Tannery => "tannery",
        Kind::Spinner => "spinner",
        Kind::Weaver => "weaver",
        Kind::TileKiln => "tile_kiln",
        Kind::Stable => "horse_farm",
        Kind::Logistics => "logistics",
        Kind::Warehouse => "barn",
        Kind::StorageYard => "yard",
        Kind::Yard => "small_yard",
        Kind::Armory => "armory",
        Kind::ArrowSupply => "arrow_supply",
        Kind::Bridge => "bridge",
        Kind::FireBrigade => "fire_brigade",
        Kind::TownPlanner => "town_planner",
        Kind::Weaponsmith => "weaponsmith",
        Kind::Woodwright => "woodwright",
        Kind::Arrowsmith => "arrowsmith",
        Kind::Leatherworker => "leatherworker",
        Kind::PowderMaker => "powder_maker",
        Kind::CannonMaker => "cannon_maker",
        Kind::BombForge => "bomb_forge",
        Kind::StoneCircle => "stone_circle",
        Kind::ExplosiveStorage => "explosive_storage",
        Kind::Garrison => "garrison",
        Kind::TrainingGround => "training_ground",
        Kind::PavingYard => "paving_yard",
        Kind::Mason => "mason",
        Kind::StoneWall => "stone_wall",
        Kind::Moat => "moat",
        Kind::Stakes => "stakes",
        Kind::PowderMine => "powder_mine",
        Kind::Gate => "gatehouse",
        Kind::Rampart => "ramparts",
        Kind::Tower => "tower",
        Kind::Ballista => "ballista",
        Kind::CannonTower => "cannon_tower",
        Kind::MageTower => "mage_tower",
        Kind::ThunderMortar => "thunder_mortar",
        Kind::TownHall => "town_hall",
        _ => "",
    }
}

/// Pause and the speeds, at the right of the top bar: each button's width.
const SPEED_W: i32 = 7;
/// From one speed button to the next: closer than they are wide, so the
/// arrows sit close together - they are a reading of the speed more than
/// buttons (the owner, 2026-11-23: the keys change it). Each is clicked on
/// its own step; its arrow, SPEED_W wide, reaches a pixel past it.
const SPEED_STEP: i32 = 6;

/// The wave timer: a plank of its own under the clock, its right end with
/// the clock's (the owner, 2026-11-23) (x, y, w, h).
fn wave_plaque(fw: i32) -> (i32, i32, i32, i32) {
    let w = art::TOP_ICON + 2 + text_width("99D") + 2 * 8;
    (fw - 4 - PLAQUE_H - w, TOP_BAR, w, PLAQUE_H)
}

/// The wave timer's figure beside its skull for `left` days to the next
/// raid, and whether it is the last day: whole days rounded up ("15D"),
/// under a day the hours ("14H"), then "NOW" (in words - "WAVE IN 15 DAYS"
/// - till 2026-11-28; the words are in its tip). `left` is to the hour it
/// rises (`raid_left`).
pub fn wave_in(left: f32) -> (String, bool) {
    if left <= 0.0 {
        ("NOW".to_string(), true)
    } else if left < 1.0 {
        (format!("{}H", (left * 24.0).ceil() as u32), true)
    } else {
        (format!("{}D", left.ceil() as u32), false)
    }
}

/// Days, and their part, from now to raid day `raid`'s rising - its dawn,
/// RAID_RISES into the day (the owner, 2026-11-30: not its midnight, six
/// hours before the dead come).
pub fn raid_left(g: &Game, raid: u32) -> f32 {
    raid as f32 + crate::config::RAID_RISES - (g.clock.day() as f32 + g.clock.day_frac())
}

/// The settings' gear, at the far right of the top bar (x, y, w, h).
fn gear_button(fw: i32) -> (i32, i32, i32, i32) {
    (fw - 2 - PLAQUE_H, 2, PLAQUE_H, PLAQUE_H)
}

/// The war map's button, under the gear beside the wave timer: lit while
/// the war map is on, a click turns it on or off as T does (the owner,
/// 2026-11-26) (x, y, w, h).
fn war_map_button(fw: i32) -> (i32, i32, i32, i32) {
    (fw - 2 - PLAQUE_H, TOP_BAR, PLAQUE_H, PLAQUE_H)
}

/// The left-hand buttons, one under another at the middle of the left edge:
/// the house (the town screen), statistics,
/// the war panel, help (x, y, w, h). (A scroll under the house opened the
/// town screen too, till 2026-11-29: the owner took it out.)
pub(crate) fn side_buttons(fh: i32) -> [(i32, i32, i32, i32); 4] {
    let s = art::SIDE_ICON + 6;
    let y0 = fh / 2 - 4 * (s + 2) / 2;
    std::array::from_fn(|k| (3, y0 + k as i32 * (s + 2), s, s))
}

/// Where a panel at the left starts, so as not to cover the left-hand
/// buttons (the town screen, the town plan, a villager's note).
fn beside_side_buttons() -> i32 {
    side_buttons(0)[0].0 + art::SIDE_ICON + 10
}

/// The build menu's tabs, as the bottom row lists them.
fn menu_tabs() -> Vec<(&'static str, Button)> {
    MENU.iter().enumerate().map(|(i, (label, _))| (*label, Button::Tab(i))).collect()
}

/// Where the pause button (k = 0) or the k-th speed is clicked: x, y,
/// width, height (drawn SPEED_W wide from x). The pause stands a little
/// apart from the arrows.
fn speed_button(fw: i32, k: i32) -> (i32, i32, i32, i32) {
    let apart = if k == 0 { 2 } else { 0 };
    (fw - 12 - PLAQUE_H - (SPEEDS.len() as i32 + 1 - k) * SPEED_STEP - 2 - apart, 2 + (PLAQUE_H - 8) / 2, SPEED_STEP, 8)
}

/// The goods the top bar shows one by one, always; the food is one figure
/// (`Cargo::EDIBLE`), and the arms and the other goods are a group each, in
/// the order their tables list them: weapons, armour, then what is shot;
/// water and what is grown or dug, then what is made of it.
pub const TOP_BASICS: [Cargo; 4] = [Cargo::Wood, Cargo::Stone, Cargo::Coal, Cargo::Iron];
pub const TOP_ARMS: [Cargo; 16] = [Cargo::Swords, Cargo::Bows, Cargo::Shields, Cargo::LeatherArmour, Cargo::Mail, Cargo::HorseArmour, Cargo::Arrows, Cargo::WoodArrows, Cargo::Bolts, Cargo::WoodSpears, Cargo::WoodShields, Cargo::Cannons, Cargo::FireShells, Cargo::Powder, Cargo::RuneStones, Cargo::ThunderShells];
pub const TOP_OTHERS: [Cargo; 19] = [
    Cargo::Hemp,
    Cargo::Honey,
    Cargo::Hay,
    Cargo::Hides,
    Cargo::IronOre,
    Cargo::Sulphur,
    Cargo::Crystals,
    Cargo::Leather,
    Cargo::Wool,
    Cargo::Yarn,
    Cargo::Clothes,
    Cargo::Coats,
    Cargo::Clay,
    Cargo::RoofTiles,
    Cargo::Ale,
    Cargo::Tools,
    Cargo::Barrels,
    Cargo::Carts,
    Cargo::HorseCarts,
];

/// A build menu tab's tools, in its order: `MENU`'s - without the black
/// powder buildings while that feature is off (`config::BLACK_POWDER`).
fn menu_tools(tab: usize) -> Vec<Tool> {
    MENU[tab].1.iter().copied().filter(|t| !matches!(t, Tool::Build(k) if !k.in_game())).collect()
}

/// A top bar figure's picture: one of its own, or a good's.
#[derive(Clone, Copy)]
enum TopPic {
    Pic(art::Pic),
    Good(usize),
}

/// What pointing at a top bar figure shows: lines, or a table of goods -
/// or nothing, a click opening its card or doing what it does.
#[derive(Clone)]
enum Tip {
    Lines(Vec<String>),
    Goods(Vec<Cargo>),
    Card(TopCard),
    /// The available workers: a click opens the work order.
    Click,
}

/// The cards the top bar's first figures open, under the figure (in
/// pictures, the words in their tips): the soldiers' on a click (the owner,
/// 2026-11-29), the people's on hover (the owner, 2026-12-10: shown while
/// its figure or the card itself is pointed at).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TopCard {
    People,
    Soldiers,
}

/// The top bar's tips, drawn after the cards and panels so that they lie
/// over a pinned card (the owner, 2026-11-26): the one under the mouse (its
/// plaque's x) and the wave timer's (or the war map button's).
struct TopTips {
    tip: Option<(i32, Tip)>,
    wave: Option<Vec<String>>,
}

const HELP: [&str; 23] = [
    "YOU MARK THE SITES. THE PEOPLE DO THE BUILDING,",
    "AND BUILD FOR THEMSELVES WITHIN A TOWN PLANNER'S RING.",
    "WASD / ARROWS / RIGHT-DRAG   MOVE THE VIEW",
    "WHEEL / NUM + - / PGUP PGDN  ZOOM",
    "TAB                          WHO DOES WHAT - AND THE WORK ORDER, ARROWS TO MOVE A TRADE",
    "< Z X C V B N M , . THEN 1-9 0  A TAB OF THE BUILD MENU, THEN A BUILDING FROM ITS LIST",
    "DEL / G                      REMOVE A BUILDING OR SITE",
    "MIDDLE CLICK / CTRL+C        COPY THE BUILDING POINTED AT, WITH ITS SETTINGS",
    "CLICK, OR PRESS AND DRAG     MARK THE SITE - A DRAG AIMS THE DOOR",
    "Q  E                         TURN IT, 15 DEGREES A PRESS",
    "F                            FLIP IT FRONT TO BACK - THE DOOR TO THE OTHER SIDE",
    "J                            HOUSES SNAP INTO ROWS: ON OR OFF",
    "CLICK A GARRISON             HIRE A COMPANY: - + FIVE AT A TIME, HIRE",
    "CLICK OR BOX SOLDIERS        PICK COMPANIES (SHIFT ADDS, CTRL DROPS): HOLD GUARD ATTACK JOIN",
    "RIGHT CLICK / RIGHT DRAG     MOVE THE PICKED COMPANIES / DRAW OUT THEIR BATTLE LINE",
    "CTRL + RIGHT CLICK / DRAG    THE SAME, FIGHTING WHAT THEY MEET ON THE WAY",
    "ALT + RIGHT CLICK            FALL BACK THERE, RUNNING (OR THE FALL BACK PLANK, THEN A RIGHT CLICK)",
    "5-9                          PICK A GROUP OF COMPANIES - CTRL OR SHIFT KEEPS THOSE PICKED IN IT",
    "T                            THE WAR MAP: ON OR OFF",
    "RIGHT CLICK / ESC            PUT THE TOOL AWAY - ESC AGAIN CLOSES THE MENU",
    "SPACE  PAUSE                 1-4  SPEED X1 X2 X4 X8 (NO BUILD LIST OPEN)",
    "F11  FULLSCREEN     F1  CLOSE HELP",
    "POINT AT A BUILDING TO SEE WHO LIVES OR WORKS THERE",
];

/// Writing, on the dark wood everything is drawn on (`art::pal`).
const INK: [u8; 3] = art::pal::TEXT;
const DIM: [u8; 3] = art::pal::TEXT_DIM;
const WARN: [u8; 3] = art::pal::WARNING;
const GOOD: [u8; 3] = art::pal::SUCCESS;
/// A figure that fell yesterday (a gain is GOOD).
const LOSS: [u8; 3] = art::pal::DANGER;

/// The picked company's rings, and their words in its order menu: gold for
/// the ground it goes out over, red for how far its bowmen shoot.
pub(crate) const ENGAGE_RING: [u8; 3] = [240, 196, 70];
pub(crate) const SHOOT_RING: [u8; 3] = [240, 96, 70];

/// The top bar's arrows (`Game::arrow_count`): every arrow the town has,
/// and how many full quivers that is for each bowman - red under one,
/// amber under two. The hover is the goods table as any other good's: iron
/// and wooden arrows and the ballistas' bolts (owner, 2026-11-23: a glance,
/// no lines to read).
fn arrows_item(g: &Game) -> (TopPic, String, [u8; 3], Tip) {
    let a = g.arrow_count();
    let each = a.quivers_each_tenths();
    let label = match each {
        Some(t) => format!("{} ({}Q)", a.total(), t / 10),
        None => a.total().to_string(),
    };
    let colour = match each {
        Some(t) if t < 10 => LOSS,
        Some(t) if t < 20 => WARN,
        _ => INK,
    };
    // (Bolts first, wooden arrows last: the owner, 2026-11-29.)
    (TopPic::Good(Cargo::Arrows as usize), label, colour, Tip::Goods(vec![Cargo::Bolts, Cargo::Arrows, Cargo::WoodArrows]))
}

/// A top bar figure's colour by yesterday's change: green up, red down.
fn by_change(change: i64) -> [u8; 3] {
    match change {
        c if c > 0 => GOOD,
        c if c < 0 => LOSS,
        _ => INK,
    }
}

/// How far in a panel's text sits from its frame, and a note's.
const PANEL_PAD: i32 = 14;
const NOTE_PAD: i32 = 7;

/// A notice under the top bar, in the middle of the screen, kept till it is
/// dismissed (its X): what happened, a line more, and where - a click on it
/// takes the camera there.
pub struct Note {
    pub title: String,
    pub line: String,
    pub warn: bool,
    pub at: Option<(f32, f32)>,
    /// Seconds left before it closes by itself, a bar along its foot
    /// running down meanwhile (None: it stays till closed).
    pub left: Option<f32>,
}

/// How long the notice that the dead have come stays up: a bar along its
/// foot, 2 px high, runs down over it (the owner, 2026-11-26).
pub const DEAD_NOTE_SECS: f32 = 10.0;

/// A company struck out of the view is told of again only once it has gone
/// ATTACK_NOTE_GAP ticks unstruck (`Session::war_notes`).
pub const ATTACK_NOTE_GAP: u64 = 30 * TICKS_PER_SEC as u64;

/// Where the notices stand: each as wide as a top-bar plaque and three
/// times as tall, one under another (x, y, w, h).
/// (Wider, if its lines need it: room at the left for its sign, at the
/// right for its X.)
pub fn note_rects(fw: i32, notes: &[Note]) -> Vec<(i32, i32, i32, i32)> {
    let h = 3 * PLAQUE_H;
    notes
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let w = (fw * 3 / 10).max(text_width(&n.title).max(text_width(&n.line)) + 54).min(fw - 8);
            ((fw - w) / 2, TOP_BAR + 2 + k as i32 * (h + 2), w, h)
        })
        .collect()
}

/// A notice's X: a button at the right, halfway down - clear of the
/// frame's brass corners (owner, 2026-11-21; before, a bare cross over the
/// top right corner).
pub fn note_close((x, y, w, h): (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    const SIZE: i32 = 12;
    (x + w - SIZE - 7, y + (h - SIZE) / 2, SIZE, SIZE)
}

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
    /// Whether the war panel is showing: the garrisons, their levies, orders
    /// and rally points.
    pub war: bool,
    /// The building whose card is pinned at the right: a store (whose goods
    /// can be clicked to set what it gathers and sends away) or a house.
    pub pinned: Option<u16>,
    /// A building's card held by its pin (the owner, 2026-11-24): it stays
    /// where it is and closes only by its X; other buildings' cards open
    /// beside it (`pinned`).
    pub held: Option<u16>,
    /// The card an order was last clicked on, the held one or the other:
    /// where a figure typed for it goes.
    order_card: Option<u16>,
    /// A villager with a cart, clicked on: where they come from and are going
    /// is shown (by the villager's id).
    pub watched: Option<u32>,
    /// A house, a workplace or a villager clicked on: white lines to the
    /// grown-ups who live or work there, or from the villager to their home
    /// and workplace.
    pub linked: Option<Link>,
    /// Those lines this frame, as (x0, y0, x1, y1) on the world's frame,
    /// drawn one screen pixel thin over it by the window (`app.rs`).
    pub links: Vec<[f32; 4]>,
    /// Painted, the footprints marked this frame (in hand, a site, the
    /// buildings of a kind): smooth, drawn by the window at the screen's own
    /// pixels over the world's frame (`app.rs`), not a world pixel at a time.
    pub smooth: std::cell::RefCell<crate::render::Smooth>,
    /// The company picked out (its id): its soldiers marked, its order menu
    /// at the bottom left.
    pub picked: Vec<u32>,
    /// The debug view: the reach of the building pointed at or pinned, and
    /// of every company on guard.
    pub debug: bool,
    /// The size of the next company to hire, in a garrison's panel.
    pub hire_size: u8,
    /// A company whose disbanding waits for a second click on the war panel,
    /// and the page of companies it shows.
    disbanding: Option<u32>,
    war_page: usize,
    /// The build menu's open category, if any.
    pub menu: Option<usize>,
    /// Esc found nothing left to close: the window opens its game menu
    /// (`app.rs`) and clears this.
    pub game_menu: bool,
    /// The status overlay's counts: which building a click goes to next.
    trouble_next: usize,
    /// The status overlay's layer (`status::LAYERS`), changed by Tab.
    pub status_layer: u8,
    /// The game over page has been shown for this town's fall (`app.rs`).
    pub over_seen: bool,
    /// The key each game action is bound to, as shown (`settings::shown`):
    /// the build menu shows them. Empty: the menu's own letters.
    pub keys: Vec<(Key, String)>,
    /// The minimap's side in UI pixels, as its corner was last dragged
    /// (`settings.txt` keeps it; `map_side` the side shown).
    pub map_side: i32,
    /// Its corner held: where the mouse was taken down, and the side then.
    pub map_drag: Option<(i32, i32, i32)>,
    /// Zoomed in past 1:1: the world is drawn at half the size and shown
    /// twice as large; the menus and the top bar stay as they are.
    pub magnified: bool,
    /// Screen pixels to a frame pixel: at the nearest step (`pixel`, `NEAREST`),
    /// for the view as it is (`scale`), and the fewest the screen allows
    /// (`finest`) - zoomed out, the world is drawn finer (`view_ladder`).
    pub pixel: u32,
    pub scale: u32,
    finest: u32,
    /// Milliseconds the frame's ticks took, last frame.
    pub ticked_ms: f32,
    /// Milliseconds the world took to draw, last frame, and on average.
    pub drawn_ms: f32,
    drawn_avg: f32,
    /// Where the world is drawn while magnified.
    zoomed: Frame,
    /// The painted world shown (its pictures here: always, once fetched in a browser).
    pub painted: bool,
    /// Filmed (`film.rs`): the game is stepped by the film's script, not
    /// here (it is `paused`), but what is drawn moves on with the frame's time.
    pub filming: bool,
    /// Whether a house in hand settles into the plot beside a house (J toggles).
    snap: bool,
    /// Facing of the building being placed, in radians. It is the player's to
    /// set, and stays as set from one building to the next.
    pub angle: f32,
    /// The building in hand is flipped side to side.
    pub mirror: bool,
    /// Turns through the shapes of a building with several the player
    /// places (an alehouse's): the next one placed takes the next.
    pub shape_turn: u8,
    /// Where the mouse went down with a build tool: the building goes there,
    /// and dragging away from it aims the door; and where it went down on
    /// the screen (UI pixels), for how far it has been dragged.
    anchor: Option<(f32, f32)>,
    pressed_at: (i32, i32),
    /// A wall or moat being drawn out (`Draft`).
    draft: Option<Draft>,
    /// A next length of the wall being drawn out was offered this frame,
    /// on to the cursor (for tests).
    pub wall_offered: bool,
    /// The wall being drawn out, for its window: how long, the stone and
    /// wood it takes, and why it cannot be built, if it cannot; and where
    /// the window was drawn last.
    wall_sum: Option<(f32, u32, u32, Option<&'static str>)>,
    /// Why the building in hand cannot stand where its ghost is, and the
    /// pixels in its way, marked under the ghost (the owner, 2026-12-10:
    /// told only on a click till then).
    ghost_why: Option<&'static str>,
    ghost_marks: Vec<(i32, i32)>,
    wall_box: std::cell::Cell<Option<(i32, i32, i32, i32)>>,
    /// Which side of the wall being drawn out faces the dead as it stands
    /// (for FLIP to turn), and the marker of it under the cursor or in
    /// hand - a length's diamond (true) or a point's square, and which.
    wall_side: f32,
    wall_hover: Option<(bool, usize)>,
    /// The wall drawn out as last planned, and for what: a wall round a
    /// town is some milliseconds to plan, so it is planned again only when
    /// its points or its side change, or the game has run on a little
    /// (`drawn_plan`).
    wall_plan: Option<((Kind, Vec<(f32, f32)>, Option<f32>, u64), crate::sim::wall::Plan)>,
    /// The goods whose makers are listed (the top bar's goods, clicked), and,
    /// as last drawn, the goods under the mouse in the top bar and the
    /// list's rows (where on the screen, which building).
    pub detail: Option<Vec<Cargo>>,
    pub(crate) top_goods: std::cell::RefCell<Option<Vec<Cargo>>>,
    /// The available workers in the top bar pointed at: a click opens the
    /// town screen, its work order.
    top_workers: std::cell::Cell<bool>,
    /// The top bar's skull pointed at; and how many times it has been
    /// clicked, to go to each group of the dead in turn.
    top_dead: std::cell::Cell<bool>,
    /// The necromancers' count pointed at: a click goes to each in turn.
    top_necro: std::cell::Cell<bool>,
    /// The top bar's card open (`TopCard`), the one whose figure is pointed
    /// at, and where the open one was last drawn: its figure's left edge,
    /// and its box.
    pub(crate) top_card: Option<TopCard>,
    top_card_hover: std::cell::Cell<Option<TopCard>>,
    /// The people's card shown on hover (`TopCard`), over the one open.
    people_hover: bool,
    top_card_x: std::cell::Cell<i32>,
    top_card_box: std::cell::Cell<Option<(i32, i32, i32, i32)>>,
    /// The people's card's last line clicked: the view to where the latest
    /// loss was, again to the one before.
    loss_turn: usize,
    dead_turn: usize,
    /// Where the top bar's arrows were last drawn (their left edge): for
    /// the headless shots to point at them.
    pub(crate) top_arrows_x: std::cell::Cell<Option<i32>>,
    /// A figure being typed: which (`ORDER_TYPING`, `CAP_TYPING`), of
    /// which good, and the digits so far.
    pub typing: Option<(u8, u8, String)>,
    /// What is typed in the search fields (`card::Row::Find`): the
    /// statistics' (0) and a barn's or yard's list's (1), in capitals.
    pub find: [String; 2],
    /// The search field that has the keys, if one does: clicked, or Ctrl+F.
    pub finding: Option<usize>,
    /// Tab has moved `typing` to another field: its card is scrolled to it.
    reveal: bool,
    /// The notices showing (`Note`), and the raids already told of.
    pub notes: Vec<Note>,
    /// The statistics panel open (a left-hand button).
    pub stats: bool,
    /// Q or E held: which way, and for how long (seconds).
    turn_held: Option<(f32, f32)>,
    /// The minimap as last drawn (fine pixels, a row at a time) and when.
    minimap: std::cell::RefCell<(u64, Vec<[u8; 4]>)>,
    raids_seen: u32,
    /// Each company's last strike told of or let pass (`war_notes`).
    attacks_told: Vec<(u32, u64)>,
    detail_rows: std::cell::RefCell<Vec<(i32, i32, i32, i32, u16)>>,
    /// The left edge of the top bar figure whose "where it is made" panel
    /// is open: the panel opens under it, as a top bar card does.
    detail_x: std::cell::Cell<i32>,
    message: String,
    pub(crate) message_time: f32,
    ticks_owed: f32,
    /// Mouse position while a pan drag is in progress, and whether it has moved.
    drag: Option<(i32, i32)>,
    dragged: bool,
    right_was_down: bool,
    /// The building the one in hand was copied from (`copy_at`): its index
    /// and serial.
    copied: Option<(u16, u32)>,
    /// Where a right-button drag drawing out the picked companies' line
    /// began, in world pixels (Total War style: the line is its front).
    form_from: Option<(f32, f32)>,
    /// Shift held as that press began.
    form_shift: bool,
    /// The FALL BACK plank pressed: the next right click sends the picked
    /// companies to fall back there, as with Alt.
    pub(crate) fall_armed: bool,
    /// Where the mouse was in the world frame at that press: a line is drawn
    /// out by the mouse moving on the screen, not by the view moving under
    /// it (`draws_line`).
    form_mouse: (i32, i32),
    /// A left-button drag boxing companies in (the owner, 2026-11-26):
    /// where it began in the world and on screen, whether it has moved far
    /// enough to be a box, and what the press itself opened or closed - put
    /// back once it is a box.
    boxing: Option<Boxing>,
    /// Where the mouse is, in UI pixels.
    mouse: (i32, i32),
    /// Ctrl and Shift held this frame: how far a - or + steps (`Session::step`).
    mods: (bool, bool),
    /// Where the town screen and the war panel were dragged to (None: where
    /// they open), and the one being dragged with where it was taken hold of.
    town_at: Option<(i32, i32)>,
    orders_at: Option<(i32, i32)>,
    /// The work order's panel is open (from the town screen's line, or the
    /// available workers on the top bar).
    pub orders: bool,
    war_at: Option<(i32, i32)>,
    moving: Option<(Panel, i32, i32)>,
    /// Where the town plan was dragged to.
    plan_at: Option<(i32, i32)>,
    /// The cards scrolled, when taller than the room under their top (the
    /// owner, 2026-11-23): whose card and how many pixels down; and whose
    /// scrollbar's thumb is held, how far below its top.
    card_scroll: Vec<(u16, usize)>,
    card_grab: Option<(u16, i32)>,
    /// The statistics scrolled as a card is, when taller than the room
    /// under their top (the owner, 2026-11-29: at 1920 x 1080 they ran off
    /// the screen); and their thumb held, how far below its top.
    stats_first: usize,
    stats_grab: Option<i32>,
    /// The town plan closed by its X while the hall's card stays open (open
    /// again the next time the card is).
    plan_shut: bool,
    /// The pinned and held buildings with a panel of their own that are on
    /// their card's tab (`Session::tabs`); the rest show their panel.
    pub store_tab: Vec<u16>,
    /// The panels' Xs drawn last frame, and what each closes: a press on
    /// one closes that panel and goes no further.
    closers: std::cell::RefCell<Vec<((i32, i32, i32, i32), Close)>>,
    /// The pins beside the panels' Xs, as drawn last frame; and the panels
    /// pinned (a bit for each `Close`): those close only by their X (the
    /// owner, 2026-11-24), never on Esc or a click elsewhere. Not saved.
    pins: std::cell::RefCell<Vec<((i32, i32, i32, i32), Close)>>,
    kept: u32,
    /// Deaths already reported: starved, frozen.
    /// The tick of the latest loss told of (none yet: what a loaded game
    /// had lost is not told again).
    seen_loss: Option<u64>,
}

/// Where a row of buttons goes: wrapped onto as many rows as it takes, the
/// last ending just above `bottom`.
struct Layout {
    w: i32,
    h: i32,
    per_row: i32,
    x: i32,
    y: i32,
    /// Each column as wide as given here (else all `w` wide).
    widths: Vec<i32>,
}

impl Layout {
    fn new(count: usize, fw: i32, bottom: i32, (w, h): (i32, i32)) -> Layout {
        let per_row = ((fw - 4) / (w + 2)).clamp(1, count.max(1) as i32);
        let rows = (count as i32 + per_row - 1) / per_row;
        Layout { w, h, per_row, x: (fw - (per_row * (w + 2) - 2)) / 2, y: bottom - rows * (h + 2), widths: Vec::new() }
    }

    /// The build menu's categories on one row along the bottom, and whether
    /// the minimap (`side` across) stands beside them in the corner. Each
    /// its picture above its name, left of the minimap: all of a width
    /// while they fit so, else each as wide as its picture and name need.
    /// Too many for that, they take the whole width and the minimap stands
    /// above their right end (the owner, 2026-12-02, when the food became
    /// two tabs; till then they wrapped in rows between the left-hand
    /// buttons and the minimap). Too many for that too, their pictures and
    /// keys only, the names in tips: beside the minimap, else across. In
    /// rows across the whole width only as a last resort.
    fn tabs(tabs: &[(&str, Button)], fw: i32, bottom: i32, side: i32) -> (Layout, bool) {
        let n = tabs.len().max(1) as i32;
        // (4 pixels each side of a name: 6 till 2026-12-04, 8 till
        // 2026-12-02, when ten and nine tabs so did not fit beside the
        // minimap on a 1920 x 1080 screen.)
        let named: Vec<i32> = tabs.iter().map(|(label, _)| (text_width(label) + 8).max(art::TAB_ICON + 14)).collect();
        let bare = vec![TAB_BARE.0; tabs.len()];
        // (One row of them `h` high, centred in `room` from `left`.)
        let row = |need: &[i32], h: i32, left: i32, room: i32| {
            let w = need.iter().copied().max().unwrap_or(0);
            let (even, each) = (n * w + 2 * (n - 1), need.iter().sum::<i32>() + 2 * (n - 1));
            let (total, widths) = if even <= room { (even, Vec::new()) } else { (each, need.to_vec()) };
            (total <= room).then(|| Layout { w, h, per_row: n, x: left + (room - total) / 2, y: bottom - h - 4, widths })
        };
        let (beside, across) = (fw - side - 18, fw - 8);
        row(&named, TAB_H, 0, beside)
            .map(|l| (l, true))
            .or_else(|| row(&named, TAB_H, 4, across).map(|l| (l, false)))
            .or_else(|| row(&bare, TAB_BARE.1, 0, beside).map(|l| (l, true)))
            .or_else(|| row(&bare, TAB_BARE.1, 4, across).map(|l| (l, false)))
            .unwrap_or_else(|| (Layout::new(tabs.len(), fw, bottom - 2, TAB_BARE), false))
    }

    fn width(&self, i: usize) -> i32 {
        self.widths.get(i % self.per_row as usize).copied().unwrap_or(self.w)
    }

    fn button(&self, i: usize) -> (i32, i32) {
        let (col, row) = (i % self.per_row as usize, (i / self.per_row as usize) as i32);
        let before = if self.widths.is_empty() { col as i32 * self.w } else { self.widths[..col].iter().sum() };
        (self.x + before + 2 * col as i32, self.y + row * (self.h + 2))
    }

    fn hit(&self, i: usize, mx: i32, my: i32) -> bool {
        let (x, y) = self.button(i);
        (x..x + self.width(i)).contains(&mx) && (y..y + self.h).contains(&my)
    }
}

/// The open category's buildings: a list rising from its tab (or, before
/// there are tabs, from the middle of the bottom edge), wide enough for the
/// longest name and its key.
fn list_layout(items: &[(&str, Button)], tabs: &Layout, open: Option<usize>, fw: i32, fh: i32, map_x: i32) -> Layout {
    let w = items
        .iter()
        .map(|&(label, _)| {
            // (Room for how many stand, "SMITHY (2)", and for its digit.)
            17 + text_width(label) + text_width(" (99)") + 2 * CHAR_W + text_width("0") + 10
        })
        .max()
        .unwrap_or(0)
        .max(BUTTON_W);
    let (x, bottom) = match open {
        Some(c) if tabs.y < fh => (tabs.button(c).0, tabs.y - 5),
        _ => ((fw - w) / 2, fh - 2),
    };
    // (Clear of the side buttons, drawn over it otherwise, and of the
    // minimap at the bottom right, its left edge at `map_x`.)
    Layout { w, h: LIST_H, per_row: 1, x: x.clamp(beside_side_buttons(), (map_x - 2 - w).max(beside_side_buttons())), y: bottom + 2 - items.len() as i32 * (LIST_H + 2), widths: Vec::new() }
}

impl Session {
    /// A new game on open land.
    pub fn new(size: usize, seed: u64) -> Session {
        Session::start(&Setup::plain(size, seed))
    }

    /// A new game as set up, its hall still to be placed: the tests' and the
    /// headless runs' (`new_game` is the player's).
    pub fn start(setup: &Setup) -> Session {
        let (x, y) = setup.layout.start(setup.size);
        // (The town hall in hand from the start: the owner, 2026-11-26. No
        // window over it since 2026-12-04, the owner's.)
        Session { tool: HALL_BUTTON, ..Session::with_game(Game::start(setup), Camera { x, y, zoom: 1 }) }
    }

    /// A new game as played: the town hall standing (`Game::found_town`).
    pub fn new_game(setup: &Setup) -> Session {
        let mut s = Session { tool: Tool::None, ..Session::start(setup) };
        if let Some(at) = s.game.found_town() {
            (s.cam.x, s.cam.y) = at;
        }
        s
    }

    /// A session on a game made or loaded, the camera where given.
    pub fn with_game(game: Game, cam: Camera) -> Session {
        Session {
            attacks_told: Vec::new(),
            game,
            cam,
            renderer: Renderer::new(),
            tool: Tool::None,
            paused: false,
            speed: 0,
            help: false,
            people: false,
            war: false,
            pinned: None,
            watched: None,
            linked: None,
            links: Vec::new(),
            smooth: Default::default(),
            picked: Vec::new(),
            debug: false,
            hire_size: HIRE_SIZE,
            disbanding: None,
            war_page: 0,
            menu: None,
            game_menu: false,
            trouble_next: 0,
            status_layer: 0,
            over_seen: false,
            keys: crate::settings::Settings::default().game_keys(),
            map_side: MINIMAP,
            map_drag: None,
            magnified: false,
            painted: false,
            filming: false,
            pixel: NEAREST,
            scale: NEAREST,
            finest: 1,
            ticked_ms: 0.0,
            drawn_ms: 0.0,
            drawn_avg: 0.0,
            zoomed: Frame::new(1, 1),
            snap: true,
            angle: std::f32::consts::FRAC_PI_2,
            mirror: false,
            shape_turn: 0,
            anchor: None,
            pressed_at: (0, 0),
            draft: None,
            wall_offered: false,
            wall_sum: None,
            ghost_why: None,
            ghost_marks: Vec::new(),
            wall_box: Default::default(),
            wall_side: 1.0,
            wall_hover: None,
            wall_plan: None,
            detail: None,
            top_goods: Default::default(),
            top_workers: Default::default(),
            top_dead: Default::default(),
            top_necro: Default::default(),
            top_card: None,
            top_card_hover: Default::default(),
            people_hover: false,
            top_card_x: Default::default(),
            top_card_box: Default::default(),
            loss_turn: 0,
            dead_turn: 0,
            top_arrows_x: Default::default(),
            typing: None,
            find: Default::default(),
            finding: None,
            reveal: false,
            notes: Vec::new(),
            stats: false,
            turn_held: None,
            minimap: std::cell::RefCell::new((u64::MAX, Vec::new())),
            raids_seen: 0,
            detail_rows: Default::default(),
            detail_x: Default::default(),
            message: String::new(),
            message_time: 0.0,
            ticks_owed: 0.0,
            drag: None,
            dragged: false,
            right_was_down: false,
            copied: None,
            form_from: None,
            form_shift: false,
            fall_armed: false,
            form_mouse: (0, 0),
            boxing: None,
            mouse: (0, 0),
            mods: (false, false),
            town_at: None,
            orders_at: None,
            orders: false,
            war_at: None,
            held: None,
            order_card: None,
            plan_at: None,
            card_scroll: Vec::new(),
            card_grab: None,
            stats_first: 0,
            stats_grab: None,
            plan_shut: false,
            store_tab: Vec::new(),
            closers: Default::default(),
            pins: Default::default(),
            kept: 0,
            moving: None,
            seen_loss: None,
        }
    }

    /// Where the panels' Xs were drawn last frame (x, y, w, h), in the order
    /// drawn (for tests).
    pub fn close_spots(&self) -> Vec<(i32, i32, i32, i32)> {
        self.closers.borrow().iter().map(|r| r.0).collect()
    }

    /// The points of the wall being drawn out, and the side of it facing
    /// the dead as it stands (for tests).
    pub fn wall_points(&self) -> (Vec<(f32, f32)>, f32) {
        (self.draft.as_ref().map_or(Vec::new(), |d| d.pts.clone()), self.wall_side)
    }

    /// Where the town plan is (x, y, w, h), if it is open (for tests).
    pub fn plan_rect(&self, fw: i32, fh: i32) -> Option<(i32, i32, i32, i32)> {
        self.plan_panel(fw, fh).map(|p| (p.x, p.y, p.w, p.h))
    }

    /// Where a town planner's panel is (x, y, w, h), if it is open (for tests).
    pub fn planner_rect(&self, fw: i32, fh: i32) -> Option<(i32, i32, i32, i32)> {
        // (Placed with the others at the right: after a garrison's, if one is open.)
        self.planner_panel()?;
        self.army_panels(fw, fh).get(self.garrison_panel().is_some() as usize).map(|p| (p.x, p.y, p.w, p.h))
    }

    /// Where the panels' pins were drawn last frame, in the order drawn (for tests).
    pub fn pin_spots(&self) -> Vec<(i32, i32, i32, i32)> {
        self.pins.borrow().iter().map(|r| r.0).collect()
    }

    /// The pinned card's scrollbar in a frame `fw` x `fh`, when the card is
    /// taller than the room under its top.
    pub fn card_scrollbar(&self, fw: i32, fh: i32) -> Option<scroll::Bar> {
        let (x, y, card) = self.pinned_card(fw)?;
        card_bar(x, y, card.size(), self.card_foot(x, card.size().0, fw, fh), self.scrolled(self.pinned?))
    }

    /// How far a building's card is scrolled.
    fn scrolled(&self, i: u16) -> usize {
        self.card_scroll.iter().find(|s| s.0 == i).map_or(0, |s| s.1)
    }

    /// A building's card scrolled to `first`.
    fn scroll_card(&mut self, i: u16, first: usize) {
        match self.card_scroll.iter_mut().find(|s| s.0 == i) {
            Some(s) => s.1 = first,
            None => self.card_scroll.push((i, first)),
        }
    }

    /// Closes what a panel's X closes - and unpins it.
    fn close(&mut self, c: Close) {
        self.kept &= !(1 << c as u32);
        match c {
            // (A building's card and its own panel are one window: either X
            // lets it go.)
            Close::Pinned | Close::PinnedPanel => self.pinned = None,
            Close::Held | Close::HeldPanel => self.held = None,
            // (And the hall let go: its card is never shown, so nothing
            // of it is left open.)
            Close::Plan => {
                self.plan_shut = true;
                for slot in [&mut self.pinned, &mut self.held] {
                    if slot.is_some() && *slot == self.game.hall {
                        *slot = None;
                    }
                }
            }
            Close::Picked => self.picked.clear(),
            Close::War => self.war = false,
            Close::Town => self.people = false,
            Close::Orders => self.orders = false,
            Close::Stats => self.stats = false,
            Close::Help => self.help = false,
            Close::Watched => (self.watched, self.linked) = (None, None),
            Close::Detail => self.detail = None,
            Close::WallBuild => {
                if let (Some(d), Tool::Build(kind)) = (self.draft.take(), self.tool) {
                    self.draft = self.lay(kind, d);
                }
            }
            Close::WallDrop => self.draft = None,
            Close::WallFlip => self.flip_wall(),
        }
    }

    /// Draws a panel's X in the top right corner of the panel at (x, y), `w`
    /// wide, lit under the mouse, and keeps it for next frame's press; and
    /// beside it the panel's pin, gold while pinned (on the town plan since
    /// 2026-11-24, the owner's).
    fn close_x(&self, frame: &mut Frame, x: i32, y: i32, w: i32, c: Close) {
        let under = |(bx, by, bw, bh): (i32, i32, i32, i32)| (bx..bx + bw).contains(&self.mouse.0) && (by..by + bh).contains(&self.mouse.1);
        let r @ (cx, cy, cw, ch) = close_spot(x, y, w);
        art::button_box(frame, cx, cy, cw, ch, if under(r) { art::Tone::Lit } else { art::Tone::Plain });
        art::glyph(frame, &art::CROSS, cx + (cw - 5) / 2, cy + (ch - 5) / 2, art::pal::TEXT);
        self.closers.borrow_mut().push((r, c));
        let p @ (px, py, pw, ph) = (cx - cw - 2, cy, cw, ch);
        // (Pinned: pressed in, a gold pin in a gold-rimmed recess.)
        if self.kept(c) {
            art::slot_box(frame, px, py, pw, ph, art::Tone::Lit);
            art::glyph(frame, &art::PIN, px + (pw - 5) / 2, py + (ph - 6) / 2, art::pal::TRIM_LIGHT);
        } else {
            art::button_box(frame, px, py, pw, ph, if under(p) { art::Tone::Lit } else { art::Tone::Plain });
            art::glyph(frame, &art::PIN, px + (pw - 5) / 2, py + (ph - 6) / 2, art::pal::TEXT_DIM);
        }
        self.pins.borrow_mut().push((p, c));
    }

    /// Whether a panel is pinned (the held card always is).
    fn kept(&self, c: Close) -> bool {
        matches!(c, Close::Held | Close::HeldPanel) || self.kept & (1 << c as u32) != 0
    }

    /// The panels open, to put back those pinned that anything but their X
    /// closed (`keep_pinned`).
    fn open_panels(&self) -> Open {
        Open { people: self.people, stats: self.stats, war: self.war, orders: self.orders, help: self.help, picked: self.picked.clone(), watched: (self.watched, self.linked), detail: self.detail.clone() }
    }

    /// Puts back each pinned panel that was open (`was`) and has been closed
    /// since by anything but its X - Esc, a button, a click elsewhere - while
    /// what it shows is still there. (One showing a building, a company or a
    /// villager may be turned to another; only closing it is kept from.)
    fn keep_pinned(&mut self, was: &Open) {
        let kept = self.kept;
        let k = |c: Close| kept & (1 << c as u32) != 0;
        // (A building's card held is not opened again beside itself.)
        if self.pinned.is_some() && self.pinned == self.held {
            self.pinned = None;
        }
        for (c, open, now) in [(Close::Town, was.people, &mut self.people), (Close::Stats, was.stats, &mut self.stats), (Close::War, was.war, &mut self.war), (Close::Orders, was.orders, &mut self.orders), (Close::Help, was.help, &mut self.help)] {
            if k(c) && open {
                *now = true;
            }
        }
        if k(Close::Picked) && self.picked.is_empty() {
            self.picked = was.picked.iter().copied().filter(|&c| self.game.company(c).is_some()).collect();
        }
        if k(Close::Watched) && self.watched.is_none() && self.linked.is_none() {
            (self.watched, self.linked) = was.watched;
        }
        if k(Close::Detail) && self.detail.is_none() {
            self.detail = was.detail.clone();
        }
    }

    fn note(&mut self, note: Note) {
        self.notes.push(note);
        if self.notes.len() > NOTES_MOST {
            self.notes.remove(0);
        }
    }

    /// Notices of the war (the owner, 2026-12-05): a company struck out of
    /// the view - told again only after ATTACK_NOTE_GAP unstruck. A click on
    /// one takes the view there; the minimap marks it while it is up. (A
    /// lair found was told of too till 2026-12-08: taken out, the owner's -
    /// too small a thing for a notice.) (`fw` x `fh`: the UI's frame.)
    fn war_notes(&mut self, fw: usize, fh: usize) {
        let now = self.game.clock.tick;
        let (hw, hh) = (fw as f32 * self.view() / 2.0, fh as f32 * self.view() / 2.0);
        let mut notes = Vec::new();
        for c in self.game.companies.iter().filter(|c| c.formed && c.struck > 0 && c.struck + TICKS_PER_SEC as u64 >= now) {
            let unseen = (c.anchor.0 - self.cam.x).abs() > hw || (c.anchor.1 - self.cam.y).abs() > hh;
            let new = match self.attacks_told.iter_mut().find(|t| t.0 == c.id) {
                Some(t) => std::mem::replace(&mut t.1, c.struck) + ATTACK_NOTE_GAP <= c.struck,
                None => {
                    self.attacks_told.push((c.id, c.struck));
                    true
                }
            };
            if new && unseen {
                notes.push((format!("{} UNDER ATTACK", c.name()), c.anchor));
            }
        }
        for (title, at) in notes {
            self.note(Note { title, line: "CLICK TO SEE".to_string(), warn: true, at: Some(at), left: Some(DEAD_NOTE_SECS) });
        }
    }

    fn say(&mut self, message: &str) {
        self.message = message.to_string();
        self.message_time = 2.5;
    }

    /// The build menu as it stands: the buildings of the open category (or
    /// the town hall, before there is one), then the categories.
    /// Where the next wave's skulls stand on the screen, while the war map is
    /// on (the owner, 2026-11-27): one on each spot it rises at
    /// (`Game::next_wave_spots`) that is in view - under the top bar, over
    /// the build menu's tabs - the top left of its plate in the UI's pixels.
    /// One out of view is not shown: it is no longer pinned to the view's
    /// edge (the owner, 2026-11-27: "dont have it connected to the side of
    /// the screen if it is not visible"); the minimap still shows it.
    /// `fw` x `fh` the world's frame.
    fn wave_skulls(&self, (uw, uh): (i32, i32), fw: usize, fh: usize) -> Vec<(i32, i32)> {
        if !self.renderer.war_map {
            return Vec::new();
        }
        self.signs_at(self.game.next_wave_spots(), (uw, uh), fw, fh)
    }

    /// Where on the screen a sign's plate stands over each of these spots in
    /// view (`wave_skulls`).
    fn signs_at(&self, spots: Vec<(f32, f32)>, (uw, uh): (i32, i32), fw: usize, fh: usize) -> Vec<(i32, i32)> {
        let size = art::TOP_ICON + 4;
        let bottom = self.bar(uw, uh).0.y - 4;
        spots
            .into_iter()
            .map(|(wx, wy)| {
                let (fx, fy) = self.cam.to_frame(fw, fh, wx, wy);
                (fx * uw / fw.max(1) as i32 - size / 2, fy * uh / fh.max(1) as i32 - size / 2)
            })
            .filter(|&(x, y)| x >= -size && x <= uw && y >= TOP_BAR && y <= bottom - size)
            .collect()
    }

    /// The next wave's skulls (`wave_skulls`), on an amber plate - a loss's
    /// is red; the line of the one the mouse is on, if any.
    fn draw_wave_skulls(&self, ui: &mut Frame, fw: usize, fh: usize, mouse: (i32, i32)) -> Option<String> {
        let size = art::TOP_ICON + 4;
        let mut pointed = None;
        // (The main army in the fog, each body of it: a red plate; the owner, 2026-12-04.)
        let hidden = self.game.sight.army.iter().copied().filter(|p| !self.game.sees(p.0, p.1)).collect();
        for (x, y) in self.signs_at(hidden, (ui.w as i32, ui.h as i32), fw, fh) {
            art::sign_plate(ui, x, y, size, LOSS);
            art::pic(ui, art::Pic::Skull, x + 2, y + 2);
            if (x..x + size).contains(&mouse.0) && (y..y + size).contains(&mouse.1) {
                pointed = Some("THE MAIN ARMY IS HERE".to_string());
            }
        }
        for (x, y) in self.wave_skulls((ui.w as i32, ui.h as i32), fw, fh) {
            art::sign_plate(ui, x, y, size, art::pal::WARNING);
            art::pic(ui, art::Pic::Skull, x + 2, y + 2);
            if (x..x + size).contains(&mouse.0) && (y..y + size).contains(&mouse.1) {
                pointed = self.game.next_raid().map(|(day, side)| format!("THE NEXT WAVE RISES HERE - DAY {day}, FROM {side}"));
            }
        }
        pointed
    }

    /// A small skull where someone died in the last LOSS_MARK_TICKS, floating
    /// up and fading out (`fw` x `fh` the world's frame, the skulls in the
    /// UI's pixels). None for old age (the owner, 2026-11-29), nor for one
    /// who moved away.
    fn draw_losses(&self, ui: &mut Frame, fw: usize, fh: usize) {
        use crate::sim::remember::Loss;
        let (now, half) = (self.game.clock.tick, art::TOP_ICON / 2);
        for l in self.game.losses.iter().filter(|l| !matches!(l.cause, Loss::OldAge | Loss::MovedAway) && l.tick <= now && l.tick + LOSS_MARK_TICKS > now) {
            let (age, all) = ((now - l.tick) as i32, LOSS_MARK_TICKS as i32);
            let (fx, fy) = self.cam.to_frame(fw, fh, l.x, l.y);
            let (x, y) = (fx * ui.w as i32 / fw.max(1) as i32 - half, fy * ui.h as i32 / fh.max(1) as i32 - half - LOSS_MARK_RISE * age / all);
            if x < -art::TOP_ICON || y < TOP_BAR || x > ui.w as i32 || y > ui.h as i32 {
                continue;
            }
            // (Whole for the first half of its way up, then fading.)
            art::pic_faded(ui, art::Pic::Skull, x, y, (510 * (all - age) / all).min(255) as u32);
        }
    }

    /// The build menu opened at the tab with building `kind`, and a point
    /// on its button - for the headless pictures of its tip.
    pub fn menu_button(&mut self, kind: Kind, fw: i32, fh: i32) -> Option<(i32, i32)> {
        self.menu = Some(MENU.iter().position(|(_, tools)| tools.contains(&Tool::Build(kind)))?);
        let rows = self.menu_rows();
        let (tabs, map) = self.bar(fw, fh);
        let items = list_layout(&rows[0], &tabs, self.menu, fw, fh, map.0);
        let i = rows[0].iter().position(|(_, b)| matches!(b, Button::Pick(Tool::Build(k)) if *k == kind))?;
        let (x, y) = items.button(i);
        Some((x + 2, y + 2))
    }

    fn menu_rows(&self) -> [Vec<(&'static str, Button)>; 2] {
        if self.game.hall.is_none() {
            return [vec![(tool_name(HALL_BUTTON), Button::Pick(HALL_BUTTON))], Vec::new()];
        }
        let items = self.menu.map_or(Vec::new(), |c| menu_tools(c).into_iter().map(|tool| (tool_name(tool), Button::Pick(tool))).collect());
        [items, menu_tabs()]
    }

    /// The minimap's side as set (`map_side`, its corner dragged), no more
    /// than a third of the screen's height.
    fn map_side(&self, fh: i32) -> i32 {
        self.map_side.clamp(MINIMAP_MIN, MINIMAP_MAX).min((fh / 3).max(MINIMAP_MIN))
    }

    /// The build menu's tabs (`Layout::tabs`) and the minimap - x, y,
    /// width, height - on a `fw` x `fh` screen: the minimap at the bottom
    /// right, in the corner left of which the tabs stand (since 2026-11-20,
    /// the owner's), or just above the tabs' panel where they take the
    /// whole width (2026-12-02). (Its frame is drawn 4 pixels round it,
    /// clear of the panel, 4 round the tabs.)
    fn bar(&self, fw: i32, fh: i32) -> (Layout, (i32, i32, i32, i32)) {
        let side = self.map_side(fh);
        let (tabs, beside) = Layout::tabs(&self.menu_rows()[1], fw, fh, side);
        let bottom = if beside { fh - 6 } else { tabs.y - 10 };
        (tabs, (fw - side - 6, bottom - side, side, side))
    }

    /// The minimap: x, y, width, height (`bar`).
    pub(crate) fn minimap_rect(&self, fw: i32, fh: i32) -> (i32, i32, i32, i32) {
        self.bar(fw, fh).1
    }

    /// Where its top left corner is taken to make it smaller or larger:
    /// the frame's brass corner there.
    fn map_grip(&self, fw: i32, fh: i32) -> (i32, i32, i32, i32) {
        let (x, y, ..) = self.minimap_rect(fw, fh);
        (x - 6, y - 6, 10, 10)
    }

    /// Picks up a tool (or puts it away if it is already in hand), closing
    /// the build list (opening its category when put away). A building
    /// still locked is not picked up: the player is told what to build
    /// first (`Game::locked`).
    pub fn pick(&mut self, tool: Tool) {
        self.copied = None;
        let offered = if self.game.hall.is_none() { tool == HALL_BUTTON } else { category(tool).is_some() };
        if let Tool::Build(kind) = tool
            && offered
            && self.tool != tool
            && let Some(why) = self.game.locked(kind)
        {
            self.say(why);
            self.menu = category(tool).or(self.menu);
            return;
        }
        if offered {
            self.tool = if self.tool == tool { Tool::None } else { tool };
            // (Taken in hand, the list closes - by click, digit or a key
            // of its own alike; the owner, 2026-11-23.)
            self.menu = if self.tool != Tool::None && self.game.hall.is_some() { None } else { category(tool).or(self.menu) };
        }
    }

    /// Takes a building like the one at (x, y) in hand, turned as it is; what
    /// is placed is set as it is too (the owner, 2026-12-03).
    fn copy_at(&mut self, x: f32, y: f32) {
        let Some((i, b)) = self.game.building_at(x, y).and_then(|i| Some((i, self.game.buildings[i as usize].as_ref()?))) else { return };
        let (tool, pose, serial) = (Tool::Build(b.kind()), b.pose, b.serial);
        if category(tool).is_none() {
            return;
        }
        self.tool = Tool::None;
        self.pick(tool);
        if self.tool == tool {
            (self.angle, self.mirror) = (pose.dy.atan2(pose.dx), pose.mirror);
            self.copied = Some((i, serial));
        }
    }

    /// Sets the building just placed as the one it was copied from, if that
    /// still stands.
    fn set_copied(&mut self) {
        let all = || self.game.buildings.iter().enumerate().filter_map(|(i, b)| Some((b.as_ref()?.serial, i as u16)));
        if let Some((of, serial)) = self.copied
            && all().any(|b| b == (serial, of))
            && let Some((_, new)) = all().max()
        {
            let _ = self.game.apply(Command::CopySettings(of, new));
        }
    }

    /// One frame: handle input, advance the simulation, draw. `dt` in seconds.
    /// The world is drawn into `world`; the menus, cards and notes into `ui`,
    /// a clear layer laid over it (F2 sizes only the world's pixels).

    pub fn frame(&mut self, input: &Input, dt: f32, world: &mut Frame, ui: &mut Frame) {
        // A search field (the owner, 2026-12-06): Ctrl+F gives the keys to
        // a barn's or yard's open list, else the open statistics'; letters
        // and Backspace are its text, Enter leaves it, Escape clears and
        // leaves it - and nothing else reacts to the keys: the rest of the
        // frame reads an input without them.
        let listed = [self.held, self.pinned].into_iter().flatten().any(|i| self.game.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && b.kind().has_targets()));
        if input.typed.contains(&'\u{6}') && (listed || self.stats) {
            (self.finding, self.typing) = (Some(if listed { 1 } else { 0 }), None);
        }
        if self.typing.is_some() || self.finding.is_some_and(|k| if k == 0 { !self.stats } else { !listed }) {
            self.finding = None;
        }
        let quiet;
        let input = if let Some(k) = self.finding {
            for &ch in &input.typed {
                if ch == '\u{8}' {
                    self.find[k].pop();
                } else if (ch.is_ascii_alphabetic() || ch == ' ') && self.find[k].len() < FIND_MOST {
                    self.find[k].push(ch.to_ascii_uppercase());
                }
            }
            if input.keys.contains(&Key::Cancel) {
                self.find[k].clear();
            }
            if input.keys.contains(&Key::Cancel) || input.keys.contains(&Key::Confirm) {
                self.finding = None;
            }
            quiet = Input { pan: (0.0, 0.0), rotate: 0.0, zoom: 0, status: false, keys: Vec::new(), middle: Vec::new(), typed: Vec::new(), ..input.clone() };
            &quiet
        } else {
            input
        };
        let span = crate::probe::span("  interface: cleared");
        ui.clear();
        drop(span);
        self.game.look_out();
        let (fw, fh) = (ui.w, ui.h);
        let (vw, vh) = (world.w, world.h);
        let (wmx, wmy) = input.world_mouse.unwrap_or((input.mx * vw as i32 / fw.max(1) as i32, input.my * vh as i32 / fh.max(1) as i32));
        self.mouse = (input.mx, input.my);
        self.mods = (input.ctrl, input.shift);
        // A panel's X pressed: that panel closed, and the press goes no
        // further; its pin pressed: pinned, or not.
        let hit = |list: &std::cell::RefCell<Vec<((i32, i32, i32, i32), Close)>>| input.left_pressed.then(|| list.borrow().iter().find(|((x, y, w, h), _)| (*x..x + w).contains(&input.mx) && (*y..y + h).contains(&input.my)).map(|r| r.1)).flatten();
        let (closed, pin) = (hit(&self.closers), hit(&self.pins));
        self.closers.borrow_mut().clear();
        self.pins.borrow_mut().clear();
        match (closed, pin) {
            (Some(c), _) => self.close(c),
            // A building's card pinned is held: it stays, and the next opens
            // beside it; the held one's pin lets it go, the other card again.
            (None, Some(Close::Pinned | Close::PinnedPanel)) => self.held = self.pinned.take(),
            (None, Some(Close::Held | Close::HeldPanel)) => self.pinned = self.held.take(),
            (None, Some(c)) => {
                self.kept ^= 1 << c as u32;
                // (The town screen pinned while the house button shows it: open.)
                self.people |= c == Close::Town && self.kept(c);
            }
            (None, None) => {}
        }
        let held;
        let input = if closed.is_some() || pin.is_some() {
            held = Input { left_pressed: false, ..input.clone() };
            &held
        } else {
            input
        };
        let open = self.open_panels();
        if self.game.hall.is_some() {
            // (The town hall in hand from the start is put down once one stands.)
            if self.tool == HALL_BUTTON {
                self.tool = Tool::None;
            }
        }
        if self.game.hall.is_none() || (self.pinned != self.game.hall && self.held != self.game.hall) {
            self.plan_shut = false;
        }
        // A figure being typed takes the keys: digits, Backspace, Enter to
        // set it, Escape to leave it, Tab to set it and type the next
        // figure, Shift and Tab the one before (the owner, 2026-12-06) -
        // and nothing else reacts to them.
        let mut keys = input.keys.clone();
        // (The middle button let go without a drag: `move_camera`.)
        if self.drag.is_some() && !self.dragged && !self.right_was_down && !input.right_down && !input.middle_down {
            keys.extend(&input.middle);
        }
        let typed_figure = self.typing.is_some();
        if let Some((kind, idx, mut digits)) = self.typing.take() {
            for &ch in &input.typed {
                if ch == '\u{8}' {
                    digits.pop();
                } else if ch.is_ascii_digit() && digits.len() < 5 {
                    digits.push(ch);
                }
            }
            let order = kind == ORDER_TYPING;
            let cap = kind == CAP_TYPING;
            let target = (kind == TARGET_TYPING).then(|| Cargo::ALL[idx as usize]);
            let store = (kind == STORE_TYPING).then(|| Cargo::ALL[idx as usize]).zip(self.order_at());
            // (The fields in their order before the figure is set: a good
            // set to nothing may leave the statistics.)
            let tab = input.typed.contains(&'\t');
            let fields = if tab { self.fields(kind) } else { Vec::new() };
            if keys.contains(&Key::Confirm) || tab {
                if let Ok(n) = digits.parse::<u32>() {
                    if cap {
                        let _ = self.game.apply(Command::PopulationCap(n));
                    } else if let Some(c) = target {
                        let _ = self.game.apply(Command::MinTarget(c, c.unshown(n)));
                    } else if let Some((c, i)) = store {
                        let _ = self.game.apply(Command::StoreTarget(i, c, c.unshown(n)));
                    } else if order {
                        // (Arrows are typed by the arrow: `Cargo::unshown`.)
                        let kind = self.order_at().and_then(|i| self.game.buildings[i as usize].as_ref()).map(|b| b.kind());
                        let n = kind.and_then(|k| crate::sim::order_goods(k).get(idx as usize)).map_or(n, |c| c.unshown(n));
                        self.set_order(idx as usize, n);
                    }
                }
            }
            let open = if cap { self.people } else if target.is_some() { self.stats } else { store.is_some() || (order && self.order_at().is_some()) };
            if open && !keys.contains(&Key::Confirm) && !keys.contains(&Key::Cancel) {
                // (Round from the last to the first, and back.)
                let next = fields.iter().position(|&f| f == idx).map(|k| fields[(k + if input.shift { fields.len() - 1 } else { 1 }) % fields.len()]);
                self.typing = Some(match next {
                    Some(n) => {
                        self.reveal = true;
                        (kind, n, String::new())
                    }
                    None => (kind, idx, digits),
                });
            }
            keys.clear();
        }
        // The build menu's lists by digits (the owner, 2026-11-23): with a
        // list open - a tab's, or the town hall's alone before there is one -
        // a digit picks from it, 1 the top, 0 the tenth; with none, 1 to 4
        // are the speeds (the tabs are the bottom row of letters since
        // 2026-11-24).
        let tools = self.menu.map(menu_tools);
        let list = if self.game.hall.is_none() { Some(&[HALL_BUTTON][..]) } else { tools.as_deref() };
        // (Not the digits of a figure being typed.)
        if let (false, Some(list), Some(&d)) = (typed_figure, list, input.typed.iter().find(|ch| ch.is_ascii_digit())) {
            // (A digit picks from the list, not a speed.)
            keys.retain(|k| !matches!(k, Key::Speed(_) | Key::Group(_)));
            if let Some(&tool) = list.get((d as usize - '0' as usize + 9) % 10) {
                let refused = matches!(tool, Tool::Build(k) if self.tool != tool && self.game.locked(k).is_some());
                self.pick(tool);
                self.picked.clear();
                if !refused && self.game.hall.is_some() {
                    self.menu = None;
                }
            }
        }
        for key in &keys {
            match *key {
                Key::Pause => self.paused = !self.paused,
                Key::Speed(i) => {
                    self.speed = i.min(SPEEDS.len() - 1);
                    self.paused = false;
                }
                // The next speed up, after the fastest the slowest again.
                Key::NextSpeed => {
                    self.speed = if self.paused { self.speed } else { (self.speed + 1) % SPEEDS.len() };
                    self.paused = false;
                }
                Key::Tool(t) => self.pick(t),
                // Esc closes one thing at a time; with nothing left to
                // close it asks for the game menu.
                Key::Cancel => {
                    if !self.cancel() {
                        self.game_menu = true;
                    }
                }
                // (Taken up below: by the wall tool, and once the spot under
                // the mouse is known.)
                Key::Confirm | Key::Copy => {}
                Key::Help => self.help = !self.help,
                // (R held: Tab goes through the overlay's layers.)
                Key::People if input.status => self.status_layer = (self.status_layer + 1) % status::LAYERS.len() as u8,
                Key::People => self.people = !self.people,
                Key::Snap => {
                    self.snap = !self.snap;
                    self.say(if self.snap { "HOUSES SNAP INTO ROWS" } else { "HOUSES GO WHERE YOU PUT THEM" });
                }
                Key::WarMap => self.renderer.war_map = !self.renderer.war_map,
                Key::Group(g) => self.group_key(g as u8 + 1, input.ctrl || input.shift),
                Key::Debug => self.debug = !self.debug,
                // As a click on the tab.
                Key::Category(c) if self.game.hall.is_some() && c < MENU.len() => {
                    self.menu = if self.menu == Some(c) { None } else { Some(c) };
                    self.picked.clear();
                }
                Key::Category(_) => {}
                // F flips the building in hand front to back, across the
                // line along its front: mirrored side to side and given a
                // half turn, so its door is on the other side. (For a wall
                // or moat it flips which side faces the dead.)
                Key::Flip if self.draft.as_ref().is_some_and(|d| d.drawn()) && self.tool == Tool::Build(Kind::StoneWall) => self.flip_wall(),
                Key::Flip => {
                    if let Tool::Build(kind) = self.tool {
                        self.mirror = !self.mirror;
                        if !kind.laid() {
                            self.angle += std::f32::consts::PI;
                        }
                    }
                }
            }
        }
        self.keep_pinned(&open);

        // Clicks on the build menu and on the speed buttons.
        let rows = self.menu_rows();
        let (tabs, map) = self.bar(fw as i32, fh as i32);
        let items = list_layout(&rows[0], &tabs, self.menu, fw as i32, fh as i32, map.0);
        let layouts = [&items, &tabs];
        let hover = (0..2).find_map(|r| (0..rows[r].len()).find(|&i| layouts[r].hit(i, input.mx, input.my)).map(|i| (r, i)));
        let menu_top = if rows[0].is_empty() { tabs.y } else { items.y };
        let speed_hover = (0..=SPEEDS.len() as i32).find(|&k| {
            let (x, y, w, h) = speed_button(fw as i32, k);
            (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my)
        });
        // The town screen's work order: a click moves a trade up a place.
        // A panel being dragged follows the mouse; letting go puts it down.
        if !input.left_down {
            self.moving = None;
        }
        if let Some((panel, ox, oy)) = self.moving {
            let at = Some((input.mx - ox, input.my - oy));
            match panel {
                Panel::Town => self.town_at = at,
                Panel::Orders => self.orders_at = at,
                Panel::War => self.war_at = at,
                Panel::Plan => self.plan_at = at,
            }
        }
        // The work order's panel: an arrow under the mouse, if any.
        let orders = self.orders_panel(fw as i32, fh as i32);
        let on_orders = orders.as_ref().is_some_and(|b| (b.x..b.x + b.w).contains(&input.mx) && (b.y..b.y + b.h).contains(&input.my));
        let order_hit = self.order_hit(fw as i32, fh as i32, input.mx, input.my);
        let inside = |(x, y, w, h): (i32, i32, i32, i32)| (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my);
        // (The house among the left-hand buttons opens the town screen
        // clicked, never pointed at: the owner, 2026-11-30, "only opens if
        // clicked not hover"; shown while pointed at from 2026-11-29.)
        // (The town screen under it is not clicked through it.)
        let town = self.town_panel(fw as i32, fh as i32);
        let on_people = !on_orders && town.as_ref().is_some_and(|&(x, y, w, h, _)| (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my));
        let town_pick = town.as_ref().and_then(|(x, y, _, _, card)| card.choice_at(*x, *y, input.mx, input.my));
        let cap_hit = town.as_ref().filter(|_| on_people).and_then(|(x, y, _, _, card)| card.cap_at(*x, *y, input.mx, input.my));
        // A store's panel: a click on a good's line moves it on to the next setting.
        // A card whose building is gone closes.
        if self.pinned.is_some() && self.pinned_card(fw as i32).is_none() {
            self.pinned = None;
        }
        if self.held.is_some() && self.held_card(fw as i32).is_none() {
            self.held = None;
        }
        // Which tab a building is on is forgotten with the building.
        let cards = [self.pinned, self.held];
        self.store_tab.retain(|i| cards.contains(&Some(*i)));
        let (open_i, held_i) = (self.pinned, self.held);
        self.card_scroll.retain(|s| Some(s.0) == open_i || Some(s.0) == held_i);
        // The cards open: the held one and the other, each in its place
        // (`held_card`, `pinned_card`). A card taller than the room under
        // its top shows a band of it (x, y, w, h), scrolled by its bar. The
        // mouse works the card it is over (`card_i`; the one whose thumb is
        // held, while it is): its parts answer only inside the band, off the
        // bar (`cmx`, `cmy`), and are found where they are drawn, `first`
        // pixels up.
        let slots: Vec<(u16, (i32, i32, card::Card))> = [self.held.zip(self.held_card(fw as i32)), self.pinned.zip(self.pinned_card(fw as i32))].into_iter().flatten().filter(|s| self.card_shown(s.0)).collect();
        let bars: Vec<Option<scroll::Bar>> = slots.iter().map(|(i, (x, y, card))| card_bar(*x, *y, card.size(), self.card_foot(*x, card.size().0, fw as i32, fh as i32), self.scrolled(*i))).collect();
        let bands: Vec<(i32, i32, i32, i32)> = slots.iter().zip(&bars).map(|((_, (x, y, card)), bar)| (*x, *y, card.size().0, bar.map_or(card.size().1, |b| b.shown as i32))).collect();
        let over = |(x, y, w, h): (i32, i32, i32, i32)| (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my);
        if !input.left_down {
            self.card_grab = None;
        }
        // (Where they overlap, the one drawn last - on top - is under the mouse.)
        let at = self.card_grab.and_then(|(i, _)| slots.iter().position(|s| s.0 == i)).or_else(|| bands.iter().rposition(|&b| over(b)));
        let card_i = at.map(|k| slots[k].0);
        let card_bar = at.and_then(|k| bars[k]);
        let band = at.map(|k| bands[k]);
        let bar_hit = card_bar.and_then(|b| b.hit(input.mx, input.my));
        let on_card = band.is_some_and(over);
        let (cmx, cmy) = if on_card && bar_hit.is_none() { (input.mx, input.my) } else { (-1000, -1000) };
        if let (Some(i), Some(bar)) = (card_i, card_bar) {
            let first = match (self.card_grab, bar_hit) {
                (Some((_, grab)), _) => bar.dragged(input.my - grab),
                (None, Some(scroll::Hit::Thumb(grab))) if input.left_pressed => {
                    self.card_grab = Some((i, grab));
                    bar.first
                }
                (None, Some(scroll::Hit::Page(down))) if input.left_pressed => bar.paged(down),
                _ if on_card => (bar.first as i32 - input.wheel * CARD_WHEEL).clamp(0, bar.last() as i32) as usize,
                _ => bar.first,
            };
            self.scroll_card(i, first);
        }
        // The statistics, too tall for the room: scrolled as a card is.
        let stats = self.stats_panel(fw as i32, fh as i32);
        let on_stats = stats.as_ref().is_some_and(|(x, y, card, bar)| over((*x, *y, card.size().0, bar.map_or(card.size().1, |b| b.shown as i32))));
        if !input.left_down {
            self.stats_grab = None;
        }
        if let Some((.., Some(bar))) = stats {
            self.stats_first = match (self.stats_grab, bar.hit(input.mx, input.my)) {
                (Some(grab), _) => bar.dragged(input.my - grab),
                (None, Some(scroll::Hit::Thumb(grab))) if input.left_pressed => {
                    self.stats_grab = Some(grab);
                    bar.first
                }
                (None, Some(scroll::Hit::Page(down))) if input.left_pressed => bar.paged(down),
                _ if on_stats => (bar.first as i32 - input.wheel * CARD_WHEEL).clamp(0, bar.last() as i32) as usize,
                _ => bar.first,
            };
        }
        // The field Tab moved to, scrolled into its card's band.
        if std::mem::take(&mut self.reveal) {
            if let Some((_, _, card, Some(bar))) = &stats
                && let Some(span) = card.typing_span()
            {
                self.stats_first = into_view(bar, span);
            }
            for ((i, (_, _, card)), bar) in slots.iter().zip(&bars) {
                if let (Some(bar), Some(span)) = (bar, card.typing_span()) {
                    self.scroll_card(*i, into_view(bar, span));
                }
            }
        }
        // A good's minimum target clicked: typed in; its - and + step it
        // by TARGET_STEP (Shift ten times, Ctrl a hundred; both, - takes it
        // off) - by the arrow, as typed (the owner, 2026-12-02).
        if input.left_pressed
            && on_stats
            && let Some((x, y, card, bar)) = &stats
            && let Some((c, hit)) = card.target_at(*x, *y - bar.map_or(0, |b| b.first as i32), input.mx, input.my)
        {
            if hit == card::OrderHit::Field {
                self.typing = Some((TARGET_TYPING, c as u8, String::new()));
                self.say("TYPE THE MIN TARGET - ENTER SETS IT, ESCAPE LEAVES IT");
            } else {
                let to = self.stepped(c, self.game.min_target[c as usize], hit);
                let _ = self.game.apply(Command::MinTarget(c, to));
            }
        }
        let pinned = at.map(|k| {
            let (_, (x, y, card)) = &slots[k];
            (*x, *y - bars[k].map_or(0, |b| b.first as i32), card)
        });
        // A search field clicked takes the keys; a click anywhere else
        // gives them back.
        if input.left_pressed {
            let on_stats_find = on_stats && stats.as_ref().is_some_and(|(x, y, card, bar)| card.find_at(*x, *y - bar.map_or(0, |b| b.first as i32), input.mx, input.my));
            let on_list_find = card_i.is_some() && pinned.as_ref().is_some_and(|(x, y, card)| card.find_at(*x, *y, cmx, cmy));
            self.finding = if on_stats_find { Some(0) } else if on_list_find { Some(1) } else { None };
            if self.finding.is_some() {
                self.typing = None;
            }
        }
        // (A list's line is not a good of a grid: `card_line`.)
        let card_cell = pinned.as_ref().and_then(|(x, y, card)| card.cell_hit(*x, *y, cmx, cmy));
        let card_over = card_cell.map(|(cell, _)| cell.cargo);
        let card_hit = card_over.filter(|_| card_cell.is_some_and(|(cell, _)| cell.kept.is_none()));
        let card_line = card_cell.filter(|(cell, _)| cell.kept.is_some()).and_then(|(cell, hit)| Some((cell.cargo, hit?)));
        let star_hit = pinned.as_ref().is_some_and(|(x, y, card)| card.star_at(*x, *y, cmx, cmy));
        let off_hit = pinned.as_ref().is_some_and(|(x, y, card)| card.off_at(*x, *y, cmx, cmy));
        // A building's panel tab pressed on its card: the panel shown in its
        // place (and the press goes no further: not onto that panel).
        let tabbed = input.left_pressed && card_i.is_some() && pinned.as_ref().and_then(|(x, y, card)| card.tab_at(*x, *y, cmx, cmy)) == Some(0);
        if tabbed && let Some(i) = card_i && self.on_card(i) {
            self.turn_tab(i);
        }
        // A mine's, a hauler's or a bridge's upgrade pressed (`Command::Upgrade`).
        if input.left_pressed
            && let Some(i) = card_i
            && pinned.as_ref().is_some_and(|(x, y, card)| card.button_at(*x, *y, cmx, cmy))
        {
            let _ = self.game.apply(Command::Upgrade(i));
        }
        // A forester's CUT & PLANT (0) or CLEAR CUT (1) pressed; a
        // store's CHECK ALL (0) or CLEAR (1).
        if input.left_pressed
            && let (Some(i), Some(k)) = (card_i, pinned.as_ref().and_then(|(x, y, card)| card.choice_at(*x, *y, cmx, cmy)))
        {
            let store = self.game.buildings[i as usize].as_ref().is_some_and(|b| b.kind().has_targets());
            let _ = self.game.apply(if store { Command::Bar(i, None, k == 1) } else { Command::ClearCut(i, k == 1) });
        }
        // A good of a store's list: its box, barred or let in again; its
        // target, by - and + or typed in.
        if input.left_pressed
            && let (Some(i), Some((c, hit))) = (card_i, card_line)
            && let Some((barred, target)) = self.game.buildings[i as usize].as_ref().map(|b| (b.barred[c as usize], b.targets[c as usize]))
        {
            let _ = match hit {
                card::OrderHit::Name => self.game.apply(Command::Bar(i, Some(c), !barred)),
                card::OrderHit::Field => {
                    self.order_card = Some(i);
                    self.typing = Some((STORE_TYPING, c as u8, String::new()));
                    self.say("TYPE THE TARGET - ENTER SETS IT, ESCAPE LEAVES IT");
                    Ok(())
                }
                _ => self.game.apply(Command::StoreTarget(i, c, self.stepped(c, target, hit))),
            };
        }
        // A workplace's - and +: the most allowed to work there, down to
        // none, up to all its places (then as the town plan wants).
        if input.left_pressed
            && let (Some(i), Some(step)) = (card_i, pinned.as_ref().and_then(|(x, y, card)| card.step_at(*x, *y, cmx, cmy)))
            && let Some(b) = self.game.buildings[i as usize].as_ref()
        {
            // (Ctrl or Shift held: all the way, to none or all.)
            let jobs = b.jobs() as i32;
            let step = if input.ctrl || input.shift { step as i32 * jobs } else { step as i32 };
            let now = b.staff.map_or(jobs, |m| m as i32) + step;
            let most = if now >= jobs { None } else { Some(now.max(0) as u8) };
            let _ = self.game.apply(Command::Staff(i, most));
        }
        // An order (a carpenter's, a weaponsmith's, an arrowsmith's): - and
        // + (Shift ten, Ctrl a hundred, both all the way), its figure typed
        // in, its name made here or not.
        if input.left_pressed
            && let (Some(i), Some((cargo, hit))) = (card_i, pinned.as_ref().and_then(|(x, y, card)| card.order_at(*x, *y, cmx, cmy)))
            && let Some(b) = self.game.buildings[i as usize].as_ref()
            && let Some(k) = crate::sim::order_goods(b.kind()).iter().position(|&c| c == cargo)
        {
            self.order_card = Some(i);
            let (now, off) = (b.orders[k] as u32, b.off & (1 << cargo as u64) != 0);
            match hit {
                card::OrderHit::Less | card::OrderHit::More => {
                    let more = hit == card::OrderHit::More;
                    let to = match (self.step(1), more) {
                        (None, true) => card::ORDER_MOST,
                        (None, false) => 0,
                        (Some(by), true) => now + by,
                        (Some(by), false) => now.saturating_sub(by),
                    };
                    self.set_order(k, to);
                }
                card::OrderHit::Field => {
                    self.typing = Some((ORDER_TYPING, k as u8, String::new()));
                    self.say("TYPE THE FIGURE - ENTER SETS IT, ESCAPE LEAVES IT");
                }
                card::OrderHit::Name => {
                    let _ = self.game.apply(Command::Product(i, cargo, off));
                }
            }
        }
        let war_hit = self.war_hit(fw as i32, fh as i32, input.mx, input.my);
        // A garrison's panel, and the picked company's order menu above the build menu.
        // (A company gone - fallen, disbanded, joined to another - drops out.)
        self.picked.retain(|&c| self.game.company(c).is_some());
        let army_panels = self.army_panels(fw as i32, fh as i32);
        let on_army = army_panels.iter().any(|p| p.contains(input.mx, input.my));
        let army_hit = army_panels.iter().find_map(|p| p.hit(input.mx, input.my)).filter(|_| !tabbed);
        let war = self.war_panel(fw as i32, fh as i32);
        let on_war = war.is_some_and(|(x, y, w, h)| (x - PANEL_PAD..x + w + PANEL_PAD).contains(&input.mx) && (y - PANEL_PAD..y + h + PANEL_PAD).contains(&input.my));
        // The list of where a good is made: a row under the mouse, if any.
        let detail_row = self.detail_rows.borrow().iter().find(|&&(x, y, w, h, _)| (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my)).map(|r| r.4);
        let on_detail = self.detail.is_some() && self.detail_rows.borrow().iter().any(|&(x, y, w, h, _)| (x..x + w).contains(&input.mx) && (y - LINE..y + h + LINE).contains(&input.my));
        // A notice: its X dismisses it; a click elsewhere on it takes the
        // camera to where it happened.
        let notes = note_rects(fw as i32, &self.notes);
        let on_note = notes.iter().position(|&r| inside(r));
        if let (Some(k), true) = (on_note, input.left_pressed) {
            if inside(note_close(notes[k])) {
                self.notes.remove(k);
            } else if let Some((x, y)) = self.notes[k].at {
                (self.cam.x, self.cam.y) = (x, y);
            }
        }
        // The left-hand buttons (none till the town hall stands), the minimap
        // and the settings' gear.
        let side = side_buttons(fh as i32);
        let on_side = side.iter().position(|&r| inside(r)).filter(|_| self.game.hall.is_some());
        let mini = self.minimap_rect(fw as i32, fh as i32);
        // (Its top left corner taken and dragged: the minimap smaller or
        // larger, its bottom right kept.)
        let on_grip = inside(self.map_grip(fw as i32, fh as i32));
        if !input.left_down {
            self.map_drag = None;
        }
        if let Some((sx, sy, side)) = self.map_drag {
            self.map_side = side + (sx - input.mx).max(sy - input.my);
            self.map_side = self.map_side(fh as i32);
        }
        let on_mini = inside(mini) || on_grip || self.map_drag.is_some();
        if input.left_pressed {
            match on_side {
                // The house: the town screen opened or closed (the owner,
                // 2026-11-29: the town hall's card and plan till then).
                Some(0) => self.people = !self.people,
                Some(1) => self.stats = !self.stats,
                Some(2) => self.war = !self.war,
                Some(3) => self.help = !self.help,
                _ => {}
            }
            if inside(gear_button(fw as i32)) {
                self.game_menu = true;
            }
            if inside(war_map_button(fw as i32)) {
                self.renderer.war_map = !self.renderer.war_map;
            }
            if on_grip {
                self.map_drag = Some((input.mx, input.my, self.map_side(fh as i32)));
            } else if on_mini {
                let size = self.game.world.size as f32;
                (self.cam.x, self.cam.y) = ((input.mx - mini.0) as f32 / mini.2 as f32 * size, (input.my - mini.1) as f32 / mini.3 as f32 * size);
            }
        }
        // (The status overlay's strip of counts, under the top bar.)
        let on_counts = input.status && input.my < TOP_BAR + 4 + art::SIGN_ICON + 6;
        let on_wave = (self.game.next_raid().is_some() && inside(wave_plaque(fw as i32))) || inside(war_map_button(fw as i32));
        let on_wall_box = self.wall_box.get().is_some_and(|(x, y, w, h)| (x..x + w).contains(&input.mx) && (y..y + h).contains(&input.my));
        let shown_card = self.shown_card();
        let top_card_box = self.top_card_box.get().filter(|_| shown_card.is_some());
        let on_top_card = top_card_box.is_some_and(|r| inside(r));
        // The people's card while its figure, or the card shown under it
        // (from the bar's foot down, and left to the figure's edge, for the
        // card may stand right of it, beside the left-hand buttons), is
        // pointed at.
        let on_people_card = shown_card == Some(TopCard::People) && top_card_box.is_some_and(|(x, y, w, h)| (x.min(self.top_card_x.get())..x + w).contains(&input.mx) && (2 + PLAQUE_H..y + h).contains(&input.my));
        self.people_hover = (self.top_card_hover.get() == Some(TopCard::People) && input.my < 2 + PLAQUE_H) || on_people_card;
        let over_ui = on_wall_box || on_top_card || on_stats || hover.is_some() || input.my < TOP_BAR || on_wave || on_counts || on_people || on_orders || bands.iter().any(|&b| over(b)) || self.card_grab.is_some() || on_war || on_army || on_detail || on_note.is_some() || on_side.is_some() || on_mini;
        // A town plan slider held and dragged follows the mouse.
        if let (true, false, Some(act @ (army::ArmyAct::Share(..) | army::ArmyAct::Roads(..) | army::ArmyAct::Zone(..) | army::ArmyAct::Crew(..)))) = (input.left_down, input.left_pressed, army_hit) {
            self.army_act(act);
        }
        if input.left_pressed {
            // A top bar card's figure clicked: its card opened, or shut; a
            // click anywhere else shuts it. The people's last line clicked
            // takes the view to where the latest loss was, again to the one
            // before.
            let was = self.top_card.take();
            // (What was pointed at when last drawn, if the mouse is still in
            // the bar; the people's card is on hover.)
            match self.top_card_hover.get().filter(|&c| c != TopCard::People && input.my < 2 + PLAQUE_H) {
                Some(c) => {
                    self.top_card = (was != Some(c)).then_some(c);
                    // (One thing open under the bar at a time.)
                    if self.top_card.is_some() {
                        self.detail = None;
                    }
                }
                None if on_top_card => {
                    self.top_card = was;
                    let losses = &self.game.losses;
                    if let (Some(TopCard::People), Some((_, y, ..)), false) = (shown_card, top_card_box, losses.is_empty()) {
                        let card = self.top_card_of(TopCard::People);
                        if card.row_at(y, input.my) == Some(card.rows.len() - 1) {
                            let l = losses[losses.len() - 1 - self.loss_turn % losses.len()];
                            (self.cam.x, self.cam.y) = (l.x, l.y);
                            self.loss_turn += 1;
                        }
                    }
                }
                None => {}
            }
            // A good in the top bar clicked: where it is made, listed (or the
            // list put away); a row of the list clicked: that building shown.
            let top = self.top_goods.borrow().clone();
            if let Some(goods) = top {
                self.detail = if self.detail.as_ref() == Some(&goods) { None } else { Some(goods) };
            } else if self.top_workers.get() {
                // (The work order: the owner, 2026-11-21.)
                self.orders = !self.orders;
            } else if self.top_necro.get() {
                // A necromancer: the next, by turns.
                let necros: Vec<(f32, f32)> = self.game.dead_seen().filter(|s| s.kind == crate::sim::dead::DeadKind::Necromancer).map(|s| (s.x, s.y)).collect();
                if !necros.is_empty() {
                    (self.cam.x, self.cam.y) = necros[self.dead_turn % necros.len()];
                    self.dead_turn += 1;
                }
            } else if self.top_dead.get() {
                // The dead: the next group, the biggest first.
                let groups = self.game.dead_groups();
                if !groups.is_empty() {
                    (self.cam.x, self.cam.y) = groups[self.dead_turn % groups.len()].0;
                    self.dead_turn += 1;
                }
            } else if let Some(i) = detail_row
                && let Some(b) = self.game.buildings[i as usize].as_ref()
            {
                (self.cam.x, self.cam.y) = (b.pose.x, b.pose.y);
            }
            match war_hit {
                Some(act) => self.war_act(act),
                None => self.disbanding = None,
            }
            if let Some(act) = army_hit {
                self.army_act(act);
            }
            if on_people && town_pick == Some(0) {
                (self.war, self.pinned) = (!self.war, None);
            }
            if on_people && town_pick == Some(1) {
                self.orders = !self.orders;
            }
            // The population lock: the padlock locks or opens it, - and +
            // move the cap by POP_CAP_STEP, the figure is typed in.
            match cap_hit {
                Some(card::OrderHit::Name) => _ = self.game.apply(Command::LockPopulation(!self.game.pop_locked)),
                Some(hit @ (card::OrderHit::Less | card::OrderHit::More)) => {
                    let (now, step) = (self.game.pop_cap, crate::config::POP_CAP_STEP);
                    let to = if hit == card::OrderHit::More { now + step } else { now.saturating_sub(step) };
                    let _ = self.game.apply(Command::PopulationCap(to));
                }
                Some(card::OrderHit::Field) => {
                    self.typing = Some((CAP_TYPING, 0, String::new()));
                    self.say("TYPE THE CAP - ENTER SETS IT, ESCAPE LEAVES IT");
                }
                None => {}
            }
            match order_hit {
                Some(OrderAct::Up(kind)) => _ = self.game.apply(Command::Promote(kind)),
                Some(OrderAct::Down(kind)) => _ = self.game.apply(Command::Demote(kind)),
                None => {}
            }
            // Anywhere on a panel that is not to be clicked takes hold of it.
            if let (true, None, Some((x, y, ..))) = (on_war, war_hit, war) {
                self.moving = Some((Panel::War, input.mx - x, input.my - y));
            } else if let (true, None, Some(b)) = (on_orders, order_hit, orders.as_ref()) {
                self.moving = Some((Panel::Orders, input.mx - b.x, input.my - b.y));
            } else if let (true, Some((x, y, ..))) = (on_people && town_pick.is_none() && cap_hit.is_none(), town.as_ref()) {
                self.moving = Some((Panel::Town, input.mx - x, input.my - y));
            } else if let Some(p) = army_panels.iter().find(|p| p.close == Some(Close::Plan) && p.contains(input.mx, input.my)).filter(|_| army_hit.is_none()) {
                self.moving = Some((Panel::Plan, input.mx - p.x, input.my - p.y));
            }
            // A site's star clicked: starred - built first - or not; a
            // workplace's: its priority, first and always full, or not.
            if let (true, Some(i)) = (star_hit, card_i) {
                // (A wall's star is its whole line's, built piece or not.)
                match self.game.buildings[i as usize].as_ref().filter(|b| b.built && !b.kind().laid()).map(|b| b.first) {
                    Some(first) => drop(self.game.apply(Command::Prioritise(i, !first))),
                    // (Ctrl held: every site of its kind - the owner, 2026-11-30.)
                    None if input.ctrl => drop(self.game.apply(Command::StarKind(i))),
                    None => drop(self.game.apply(Command::Star(i))),
                }
            }
            // A workplace's switch clicked: off, or on again.
            if let (true, Some(i)) = (off_hit, card_i)
                && let Some(off) = self.game.buildings[i as usize].as_ref().map(|b| b.disabled)
            {
                drop(self.game.apply(Command::Disable(i, !off)));
            }
            // A workshop's product clicked: switched off, or on again.
            if let (Some(shop), Some(cargo)) = (card_i, card_hit)
                && let Some(b) = self.game.buildings[shop as usize].as_ref().filter(|b| card::products(b.kind()).contains(&cargo))
            {
                let on = b.off & (1 << cargo as u64) != 0;
                let _ = self.game.apply(Command::Product(shop, cargo, on));
            }
            if let (Some(store), Some(cargo)) = (card_i, card_hit)
                && let Some(policy) = self.game.buildings[store as usize].as_ref().filter(|b| b.kind().is_store()).map(|b| b.policy[cargo as usize])
            {
                let next = [Flow::Pull, Flow::Empty, Flow::Keep, Flow::Auto][policy as usize];
                if let Err(why) = self.game.apply(Command::Flow(store, cargo, next)) {
                    self.say(why);
                }
            }
            match hover.map(|(r, i)| rows[r][i].1) {
                // A building picked from the list: in hand, and the list
                // closed at once (the owner, 2026-11-20) - left open when it
                // is locked and only says what to build first.
                Some(Button::Pick(tool)) => {
                    let refused = matches!(tool, Tool::Build(k) if self.tool != tool && self.game.locked(k).is_some());
                    self.pick(tool);
                    self.picked.clear();
                    if self.game.hall.is_some() && !refused {
                        self.menu = None;
                    }
                }
                Some(Button::Tab(c)) => {
                    self.menu = if self.menu == Some(c) { None } else { Some(c) };
                    self.picked.clear();
                }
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

        // (The wheel only zooms: Q and E turn a building in hand.)
        // Companies picked: a right press starts drawing out their line.
        let pressed_right = input.right_down && !self.right_was_down;
        if pressed_right && self.tool == Tool::None && !over_ui && !self.picked.is_empty() {
            let m = if self.magnified { 2 } else { 1 };
            self.form_from = Some(self.cam.to_world(vw / m, vh / m, wmx / m as i32, wmy / m as i32));
            self.form_shift = input.shift;
            self.form_mouse = (wmx / m as i32, wmy / m as i32);
        }
        let wheel = if (on_card && card_bar.is_some()) || on_stats { 0 } else { input.wheel };
        let in_hand = self.tool != Tool::None || self.draft.is_some();
        // (A zoom key steps about the middle of the view, the wheel about the mouse.)
        let (step, zoom_at) = if input.zoom != 0 { (input.zoom, (vw as i32 / 2, vh as i32 / 2)) } else { (wheel, (wmx, wmy)) };
        let right_click = self.move_camera(input, (wmx, wmy), (step, zoom_at), dt, vw, vh);

        // Tool under the cursor. Magnified, the world is drawn into a frame
        // half the size, so its pixels and the cursor's are halved too.
        let m = if self.magnified { 2 } else { 1 };
        let (wfw, wfh) = (vw / m, vh / m);
        let (wx, wy) = self.cam.to_world(wfw, wfh, wmx / m as i32, wmy / m as i32);
        if keys.contains(&Key::Copy) && !over_ui && self.draft.is_none() {
            self.copy_at(wx, wy);
        }
        // A right click on the map with nothing in hand and a garrison's
        // panel open: its rally point there (the owner, 2026-11-26).
        let rally = [self.pinned, self.held].into_iter().flatten().find(|&i| self.game.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && crate::sim::war::raises(b.kind()) && (self.game.hall != Some(i) || self.store_tab.contains(&i)) && !matches!(b.kind(), Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar))).filter(|_| right_click && !in_hand && !over_ui && self.picked.is_empty());
        // Any other right click (not a drag) with nothing in hand closes as
        // Esc does - but never asks for the game menu (the owner,
        // 2026-11-26). (With a building in hand it puts it away; a wall
        // drawn out is kept: as before.)
        if right_click && !in_hand && rally.is_none() && self.picked.is_empty() {
            self.cancel();
        }
        if let Some(g) = rally
        {
            match self.game.apply(Command::Rally(g, Some((wx, wy)))) {
                Ok(()) => self.say("RALLY POINT SET"),
                Err(why) => self.say(why),
            }
        }
        // The right button let go: the companies to where it was drawn out -
        // a click, there as they stand (each kept where it is from the
        // others), or on one of the dead, against its army (since
        // 2026-12-02: `Game::target_company`); a drag, their fronts along the line, facing to its left
        // (drawn left to right on screen: facing up), shared out among them
        // by their sizes (`Session::line_out`).
        if let Some(from) = self.form_from.filter(|_| !input.right_down)
            && !self.picked.is_empty()
        {
            self.form_from = None;
            // (With Shift, held at the press or the let-go, a stop on there
            // after where they are sent - never a line, however the mouse
            // moved: the owner, 2026-12-05, "the shift does not feel 100%".)
            let then = input.shift || self.form_shift;
            // (With Alt, or the FALL BACK plank pressed: they fall back
            // there - a drag too, to where it began; the owner, 2026-12-16.)
            let fall = std::mem::take(&mut self.fall_armed) || input.alt;
            let done = if fall {
                self.fall_back_picked(from)
            } else if !self.draws_line(input.shift, (wx, wy), (wfw, wfh)) {
                match self.dead_at(from.0, from.1) {
                    Some(dead) => self.target_picked(dead),
                    None => self.move_picked(from, then),
                }
            } else {
                self.line_out(from, (wx, wy)).into_iter().map(|(c, at, facing, rank, _)| self.game.apply(Command::Form(c, at, facing, rank))).fold(Ok(()), Result::and)
            };
            // (With Ctrl they fight what they meet on the way.)
            if input.ctrl && done.is_ok() {
                for &c in &self.picked {
                    let _ = self.game.apply(Command::Sweep(c));
                }
            }
            match done {
                Ok(()) => self.game.hear_all(crate::sim::noise::Noise::Order),
                Err(why) => self.say(why),
            }
        } else if self.picked.is_empty() {
            self.form_from = None;
        }
        // A left press on the map with nothing in hand may be the start of a
        // box round companies; let go, every company with a soldier in it is
        // picked (Shift: added to those picked), and what the press opened
        // or closed is put back.
        if input.left_pressed && self.tool == Tool::None && !over_ui {
            self.boxing = Some(Boxing { from: (wx, wy), screen: (input.mx, input.my), moved: false, before: (self.pinned, self.watched, self.linked, self.picked.clone()) });
        }
        if let Some(b) = self.boxing.as_mut() {
            b.moved |= (input.mx - b.screen.0).abs().max((input.my - b.screen.1).abs()) > 4;
        }
        if !input.left_down
            && let Some(b) = self.boxing.take()
            && b.moved
        {
            let (x0, x1, y0, y1) = (b.from.0.min(wx), b.from.0.max(wx), b.from.1.min(wy), b.from.1.max(wy));
            let mut picked = if input.shift { b.before.3.clone() } else { Vec::new() };
            for s in self.game.soldiers.iter().filter(|s| s.visible() && (x0..=x1).contains(&s.x) && (y0..=y1).contains(&s.y)) {
                if !picked.contains(&s.company) && self.game.company(s.company).is_some() && !self.game.is_crew(s.company) {
                    picked.push(s.company);
                }
            }
            (self.pinned, self.watched, self.linked) = (b.before.0, b.before.1, b.before.2);
            self.picked = picked;
            if !self.picked.is_empty() {
                self.menu = None;
            }
        }
        let mut ghost: Vec<(Pose, Option<&'static str>)> = Vec::new();
        // (Wall stairs in hand: where their foot would be.)
        let mut stair_foot: Option<(u16, u16)> = None;
        // A wall or a moat in hand: the very pixels each of its lengths
        // would lay; the next length, on to the cursor; and the square round
        // the cursor where a click starts or carries on the wall.
        let mut line_plans: Vec<crate::sim::wall::Plan> = Vec::new();
        let mut next_plan: Option<crate::sim::wall::Plan> = None;
        self.wall_offered = false;
        self.wall_sum = None;
        self.ghost_why = None;
        self.ghost_marks.clear();
        self.wall_hover = None;
        let mut wall_cursor: Option<(f32, f32)> = None;
        // (Red where no wall can start: the mountains, water, a building.)
        let mut cursor_red = false;
        match self.tool {
            // A bridge (the owner, 2026-12-06): drafted as a wall is. Pressed
            // on one bank and dragged (or clicked) to the other, it is laid
            // between, its ends snapped onto the banks
            // (`Game::bridge_across`), a square marker at each end to drag;
            // BUILD (Enter) builds it, DROP (Esc) drops it.
            Tool::Build(Kind::Bridge) => {
                let grab = 4.0 * self.view().max(1.0);
                let confirm = input.keys.contains(&Key::Confirm);
                if let Some(mut d) = self.draft.take() {
                    let click = input.left_pressed && !over_ui;
                    let mut let_go = false;
                    let over = (0..d.pts.len()).filter(|_| d.drawn()).find(|&k| (d.pts[k].0 - wx).hypot(d.pts[k].1 - wy) <= grab);
                    if !d.drawn() {
                        // Its far end: where a drag from the start is let
                        // go, else where the next click comes.
                        let moved = (wx - d.pts[0].0).hypot(wy - d.pts[0].1) > 6.0;
                        if (d.held && !input.left_down && moved) || (click && !d.held) {
                            d.pts.push((wx, wy));
                            let_go = true;
                        }
                    } else if click {
                        // A press on an end's marker takes hold of it.
                        d.grabbed = over;
                    }
                    if !input.left_down {
                        d.held = false;
                        let_go |= d.grabbed.take().is_some();
                    }
                    if let Some(k) = d.grabbed {
                        d.pts[k] = (wx, wy);
                    }
                    self.wall_hover = d.grabbed.or(over).map(|k| (false, k));
                    let laid = self.game.bridge_across(d.pts[0], d.pts.get(1).copied().unwrap_or((wx, wy)));
                    // Let go, its markers move onto the ends it snapped to.
                    if let (true, Ok(p)) = (let_go, &laid) {
                        d.pts = bridge_ends(p, d.pts[0]);
                    }
                    let (pose, why) = match laid {
                        Ok(p) => (p, self.game.check_place_player(&p).err()),
                        Err((p, why)) => (p, Some(why)),
                    };
                    ghost = vec![(pose, why)];
                    if d.drawn() {
                        self.wall_sum = Some((pose.long() as f32, 0, pose.build_costs()[0].1, why));
                    }
                    self.draft = if confirm && d.drawn() { self.lay(Kind::Bridge, d) } else { Some(d) };
                } else {
                    wall_cursor = (!over_ui).then_some((wx, wy));
                    if input.left_pressed && !over_ui {
                        self.draft = Some(Draft { pts: vec![(wx, wy)], side: None, grabbed: None, held: true });
                    }
                }
            }
            // A wall or a moat: a square round the cursor shows where it
            // would start. Press there, then drag (or click) to where its
            // first length ends; from then on the next length is drawn on to
            // the cursor, and each click ends one there. Every point and the
            // marker halfway along each length can be dragged - the last
            // bends the length through the marker. Nothing is laid until
            // Enter or a right click builds all of it; Esc drops it.
            // Started on a wall, a moat is dug along the whole of that wall
            // at one click.
            Tool::Build(kind @ (Kind::StoneWall | Kind::Moat | Kind::Stakes)) => {
                let on_wall = (kind != Kind::StoneWall && self.draft.is_none())
                    .then(|| self.game.building_at(wx, wy))
                    .flatten()
                    .and_then(|i| self.game.line_of(i))
                    .filter(|&l| self.game.lines[l as usize].as_ref().is_some_and(|l| l.kind.wall_line()));
                let grab = 4.0 * self.view().max(1.0);
                let confirm = input.keys.contains(&Key::Confirm);
                // The cursor snaps to a remembered end of a wall near it.
                let node = self.game.wall_node_near((wx, wy), WALL_NODE_SNAP.max(grab));
                let (px, py) = node.unwrap_or((wx, wy));
                cursor_red = node.is_none() && !self.wall_start_ok((px, py));
                if let Some(l) = on_wall {
                    line_plans.extend(self.game.plan_along(kind, l));
                    if input.left_pressed && !over_ui {
                        if let Err(why) = self.game.apply(Command::Along(kind, l)) {
                            self.say(why);
                        }
                    }
                } else if let Some(mut d) = self.draft.take() {
                    // The marker under the cursor: a point's square before
                    // a length's diamond.
                    let near = |p: (f32, f32)| (p.0 - wx).hypot(p.1 - wy) <= grab;
                    let over_pt = (0..d.pts.len()).filter(|_| d.drawn()).find(|&k| near(d.pts[k]));
                    let over_mid = (0..d.pts.len() - 1).filter(|_| over_pt.is_none()).find(|&k| near(d.mid(k)));
                    let click = input.left_pressed && !over_ui;
                    // The wall drawn so far, as it stands - one wall through
                    // all its points; and whether the cursor is on it (the
                    // owner, 2026-11-23: there, as on a marker, no next
                    // length is offered and a click ends none).
                    let drawn = d.drawn().then(|| self.drawn_plan(kind, &d));
                    let half = crate::sim::wall::width(kind) / 2.0;
                    let on_drawn = d.grabbed.is_none() && drawn.as_ref().is_some_and(|p| p.samples.iter().any(|s| (s.x - wx).hypot(s.y - wy) <= half));
                    let before = d.pts.clone();
                    if !d.drawn() {
                        // The first length: it ends where a drag from the
                        // start is let go, else where the next click comes.
                        let moved = (wx - d.pts[0].0).hypot(wy - d.pts[0].1) > 6.0;
                        if (d.held && !input.left_down && moved) || (click && !d.held) {
                            d.pts.push((px, py));
                        }
                    } else if click {
                        // A press on a square takes hold of its point; on
                        // a diamond, puts a point there and takes hold of
                        // that (the owner, 2026-12-07: a diamond dragged
                        // becomes a square); anywhere else, the next
                        // length ends there.
                        if let Some(k) = over_pt {
                            d.grabbed = Some(k);
                        } else if let Some(k) = over_mid {
                            d.pts.insert(k + 1, d.mid(k));
                            d.grabbed = Some(k + 1);
                        } else if !on_drawn {
                            d.pts.push((px, py));
                        }
                    }
                    if !input.left_down {
                        (d.held, d.grabbed) = (false, None);
                    }
                    if let Some(k) = d.grabbed {
                        d.pts[k] = (px, py);
                        // (An end dragged onto the other end closes a ring.)
                        let other = if k == 0 { d.pts.len() - 1 } else { 0 };
                        if d.pts.len() >= 4 && (k == 0 || k == d.pts.len() - 1) && near(d.pts[other]) {
                            d.pts[k] = d.pts[other];
                        }
                    }
                    self.wall_hover = d.grabbed.map(|k| (false, k)).or(over_pt.map(|k| (false, k))).or(over_mid.map(|k| (true, k)));
                    // (Worked out again only if the press changed it.)
                    let drawn = if d.pts == before { drawn } else { d.drawn().then(|| self.drawn_plan(kind, &d)) };
                    if let Some(p) = &drawn {
                        self.wall_side = p.outside;
                    }
                    // The next length, on to the cursor - while a click
                    // would end one there (no marker under it, none in
                    // hand, and not on a length already drawn): the whole
                    // wall as it would then be, its last point turned as
                    // the others are, facing as it does now.
                    let last = d.pts[d.pts.len() - 1];
                    if over_pt.is_none() && over_mid.is_none() && !on_drawn && d.grabbed.is_none() && !over_ui {
                        wall_cursor = Some((px, py));
                        if (px - last.0).hypot(py - last.1) > 6.0 {
                            let on: Vec<(f32, f32)> = d.pts.iter().copied().chain([(px, py)]).collect();
                            next_plan = Some(self.game.plan_path(kind, &on, d.side.or(drawn.as_ref().map(|p| p.outside))));
                            self.wall_offered = true;
                        }
                    }
                    line_plans.extend(drawn);
                    self.draft = if confirm && d.drawn() { self.lay(kind, d) } else { Some(d) };
                    // What its window shows (the owner, 2026-11-23).
                    if self.draft.as_ref().is_some_and(|d| d.drawn()) {
                        let cost = |f: fn(Kind) -> u32| line_plans.iter().map(|p| p.sections.len() as u32 * f(kind) + p.gates.len() as u32 * f(Kind::Gate)).sum::<u32>();
                        self.wall_sum = Some((line_plans.iter().map(|p| p.len).sum(), cost(Kind::stone_cost), cost(Kind::wood_cost), line_plans.iter().find_map(|p| p.error)));
                    }
                } else {
                    wall_cursor = (!over_ui).then_some((px, py));
                    if input.left_pressed && !over_ui {
                        // (A new wall: nothing planned for the last holds.)
                        self.wall_plan = None;
                        self.draft = Some(Draft { pts: vec![(px, py)], side: None, grabbed: None, held: true });
                    }
                }
            }
            // A gatehouse is cut into a wall where it is clicked.
            Tool::Build(Kind::Gate) => {
                if let Ok((_, _, pose)) = self.game.gate_at(wx, wy) {
                    ghost = vec![(pose, None)];
                }
                if input.left_pressed && !over_ui {
                    if let Err(why) = self.game.apply(Command::CutGate(wx, wy)) {
                        self.say(why);
                    }
                }
            }
            // Wall stairs go onto a wall where it is clicked, on its inside,
            // lying along it: F turns them to rise the other way (their
            // foot is marked white).
            Tool::Build(Kind::Rampart) => {
                if let Ok((_, _, pose, foot, _)) = self.game.rampart_at(wx, wy, if self.mirror { -1.0 } else { 1.0 }) {
                    ghost = vec![(pose, None)];
                    stair_foot = Some(foot);
                }
                if input.left_pressed && !over_ui {
                    if let Err(why) = self.game.apply(Command::Rampart(wx, wy, self.mirror)) {
                        self.say(why);
                    }
                }
            }
            Tool::Build(kind) => {
                if input.left_pressed && !over_ui {
                    self.anchor = Some((wx, wy));
                    self.pressed_at = (input.mx, input.my);
                }
                // The building stands where the mouse went down; dragging away
                // from there aims its door. Otherwise it keeps the angle it
                // was last given - it is never turned for the player.
                let (x, y) = self.anchor.unwrap_or((wx, wy));
                let (ax, ay) = (wx - x, wy - y);
                // Aimed: the mouse itself dragged DRAG_AIM screen pixels -
                // not the view moving under it, nor a click that slipped.
                let (dmx, dmy) = ((input.mx - self.pressed_at.0) as f32, (input.my - self.pressed_at.1) as f32);
                let aimed = self.anchor.is_some() && (dmx * dmx + dmy * dmy) * (UI_SCALE * UI_SCALE) as f32 >= DRAG_AIM * DRAG_AIM;
                // One of TURNS set angles: the nearest to where it was turned or aimed.
                let step = std::f32::consts::TAU / TURNS;
                if aimed && ax * ax + ay * ay > 0.0 {
                    self.angle = ay.atan2(ax);
                } else if input.rotate != 0.0 {
                    // Q or E pressed: a step at once; held past TURN_DELAY, a
                    // step every so often, at twice TURN_SPEED (the owner,
                    // 2026-11-20: smooth turning felt awful).
                    let dir = input.rotate.signum();
                    if self.turn_held.is_none_or(|(d, _)| d != dir) {
                        self.angle = (self.angle / step).round() * step + dir * step;
                        self.turn_held = Some((dir, 0.0));
                    } else if let Some((_, held)) = self.turn_held.as_mut() {
                        let every = step / (2.0 * TURN_SPEED);
                        let before = ((*held - TURN_DELAY) / every).floor().max(-1.0);
                        *held += dt;
                        let after = ((*held - TURN_DELAY) / every).floor().max(-1.0);
                        self.angle += dir * step * (after - before);
                    }
                } else {
                    self.turn_held = None;
                }
                let angle = (self.angle / step).round() * step;
                // (An alehouse: each the next of its shapes, the blueprint showing which.)
                let span = if kind == Kind::Alehouse { self.shape_turn % kind.layouts() } else { 0 };
                let free = Pose { mirror: self.mirror, span, kind, x, y, dx: angle.cos(), dy: angle.sin() };
                // A house in hand settles into the nearest free plot beside a
                // house, unless Shift is held or it was aimed by dragging.
                // A tower near a wall is set on it.
                let free = match kind {
                    Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower => self.game.fit_tower(free),
                    // A sulphur quarry onto the pit near it, turning round it.
                    Kind::SulphurMine | Kind::CrystalMine => self.game.fit_pit(free),
                    // (A fishery is turned by hand like any other building:
                    // the owner, 2026-11-26. It turned its pier to the water
                    // by itself till then.)
                    // A farm in hand is its barn alone: its silo and shed are
                    // set where there is room once it is placed.
                    _ => free,
                };
                let pose = if kind.is_home() && self.snap && !input.shift && !aimed {
                    self.game.plot_beside_house(kind, x, y, angle).unwrap_or(free)
                } else {
                    free
                };
                // (A farm as it will stand: `FARM_LAYOUT`.)
                let fitted = if kind == Kind::Farm { self.game.fit_layout(pose) } else { pose };
                ghost = vec![(fitted, self.game.check_place_player(&fitted).err())];
                if let Some(why) = ghost[0].1 {
                    self.ghost_why = Some(why);
                    self.ghost_marks = self.game.place_blockers(&fitted);
                }
                if self.anchor.is_some() && !input.left_down {
                    self.anchor = None;
                    let placed = self.game.apply(Command::Place(pose));
                    if placed.is_ok() {
                        self.set_copied();
                    }
                    match placed {
                        // One town hall, and one mine to a node: the tool is put away.
                        Ok(()) if kind == Kind::TownHall || kind.vein().is_some() => self.tool = Tool::None,
                        Ok(()) => self.shape_turn = self.shape_turn.wrapping_add(1),
                        Err(why) => self.say(why),
                    }
                }
            }
            Tool::Bulldoze if input.left_pressed && !over_ui => {
                if let Err(why) = self.game.apply(Command::Bulldoze(wx, wy)) {
                    self.say(why);
                }
            }
            // A click on the town hall opens (or closes) the list of who does
            // what, and its goods; a click on any other store, its goods.
            // A rally flag, or the spawn point, where the click is.
            Tool::Rally(g) if input.left_pressed && !over_ui => {
                if let Err(why) = self.game.apply(Command::Rally(g, Some((wx, wy)))) {
                    self.say(why);
                }
                self.tool = Tool::None;
            }
            Tool::SpawnPoint if input.left_pressed && !over_ui => {
                let _ = self.game.apply(Command::SpawnPoint(Some((wx, wy))));
                self.tool = Tool::None;
            }
            // A company: where it is to go, or the one that is to join it.
            Tool::Move(c) if input.left_pressed && !over_ui => {
                if let Err(why) = self.game.apply(Command::Move(c, (wx, wy))) {
                    self.say(why);
                }
                self.tool = Tool::None;
            }
            Tool::Join(c) if input.left_pressed && !over_ui => {
                match self.company_at(wx, wy) {
                    // (Several picked: all of them into the one clicked.)
                    Some(other) if self.picked.len() > 1 => {
                        let from: Vec<u32> = self.picked.iter().copied().filter(|&p| p != other).collect();
                        if let Err(why) = from.into_iter().map(|p| self.game.apply(Command::Join(other, p))).fold(Ok(()), Result::and) {
                            self.say(why);
                        }
                        self.picked = vec![other];
                    }
                    Some(other) => {
                        if let Err(why) = self.game.apply(Command::Join(c, other)) {
                            self.say(why);
                        }
                    }
                    None => self.say("NO COMPANY THERE"),
                }
                self.tool = Tool::None;
            }
            // A company's soldiers or its flag: picked out, for its orders -
            // Shift adds it to those picked, Ctrl drops it from them. Not on
            // a tower or ballista: a click there is the building's.
            Tool::None if input.left_pressed && !over_ui && !self.tower_at(wx, wy) && self.company_at(wx, wy).is_some() => {
                let c = self.company_at(wx, wy).unwrap_or_default();
                if input.ctrl {
                    self.picked.retain(|&p| p != c);
                } else if input.shift {
                    if !self.picked.contains(&c) {
                        self.picked.push(c);
                    }
                } else {
                    self.picked = vec![c];
                }
                (self.menu, self.watched, self.linked) = (None, None, None);
            }
            Tool::None if input.left_pressed && !over_ui => {
                if !input.shift {
                    self.picked.clear();
                }
                let near = |n: &&crate::sim::npc::Npc| (n.x - wx).hypot(n.y - wy);
                let hit = self.game.building_at(wx, wy);
                // A villager under the click: lines to their home and work,
                // and their note - what they do and why (`Game::explain`);
                // else a house or a workplace: lines to its grown-ups. A click
                // on a building is the building's, never a villager's on it or
                // by it (the owner, 2026-12-03; the hall's and the towers'
                // alone till then).
                let grab = 6.0 * self.view().max(1.0);
                let villager = self.game.npcs.iter().filter(|n| n.visible()).min_by(|a, b| near(a).total_cmp(&near(b))).filter(|n| hit.is_none() && near(n) < grab).map(|n| n.id);
                self.watched = villager;
                let place = hit.filter(|&i| self.game.buildings[i as usize].as_ref().is_some_and(|b| b.kind().is_home() || b.kind().jobs() > 0));
                self.linked = match (villager, place) {
                    (Some(id), _) => Some(Link::Npc(id)),
                    (None, Some(i)) if self.linked != Some(Link::Building(i)) => Some(Link::Building(i)),
                    _ => None,
                };
                // A store or a house: its card pinned, or unpinned.
                let carded = hit.filter(|&i| self.card(i, true).is_some());
                if villager.is_some() {
                    self.pinned = None;
                } else if hit.is_some() && hit == self.game.hall {
                    // The town plan, and nothing else (the owner, 2026-11-29:
                    // the town screen is the house button's, the stores'
                    // cards the barn's and the yard's).
                    let open = self.plan_panel(fw as i32, fh as i32).is_some();
                    self.pinned = if open { None } else { hit };
                } else if carded.is_some() {
                    self.pinned = carded.filter(|_| self.pinned != carded);
                }
            }
            _ => {}
        }
        if !matches!(self.tool, Tool::Build(_)) {
            self.anchor = None;
        }
        if !matches!(self.tool, Tool::Build(Kind::StoneWall | Kind::Moat | Kind::Stakes | Kind::Bridge)) {
            self.draft = None;
        }

        // Simulation - told what is on screen, so what is not can be stepped less often.
        let shrink = if self.magnified { 2.0 } else { 1.0 };
        let (sw, sh) = (vw as f32 * self.cam.zoom as f32 / shrink, vh as f32 * self.cam.zoom as f32 / shrink);
        self.game.view = Some(crate::sim::View::of(self.cam.x, self.cam.y, sw, sh, self.cam.zoom));
        self.ticked_ms = 0.0;
        if !self.paused {
            self.ticks_owed += dt * TICKS_PER_SEC as f32 * SPEEDS[self.speed] as f32;
            // As many ticks as are owed - but only as long as the frame has
            // time for them (TICK_BUDGET_MS): past that the game runs slower
            // rather than the picture stuttering.
            let n = (self.ticks_owed as u32).min(40);
            let start = crate::clock::seconds();
            for k in 0..n {
                if k > 0 && (crate::clock::seconds() - start) as f32 * 1000.0 > TICK_BUDGET_MS {
                    break;
                }
                self.game.tick();
            }
            self.ticked_ms = (crate::clock::seconds() - start) as f32 * 1000.0;
            // If the machine cannot keep up, slow the game rather than fall behind.
            self.ticks_owed = (self.ticks_owed - n as f32).min(1.0);
        }
        // A loss: what it was, and where to look (the owner, 2026-11-26).
        let latest = self.game.losses.last().copied();
        if let (Some(seen), Some(l)) = (self.seen_loss, latest)
            && l.tick > seen
        {
            self.say(&format!("{} - THE PEOPLE IN THE TOP BAR SHOW WHERE", l.cause.name()));
            self.loss_turn = 0;
        }
        self.seen_loss = Some(latest.map_or(self.seen_loss.unwrap_or(0), |l| l.tick));
        // The dead: a notice when a raid sets out, saying which way it comes.
        if self.game.raids_sent > self.raids_seen {
            if self.raids_seen > 0 || self.game.raids_sent == 1 {
                let at = self.game.raid_from;
                let several = self.game.raid_spots.len() > 1;
                let way = at.filter(|_| !several).map_or(if several { "FROM SEVERAL SIDES - CLICK TO SEE".to_string() } else { String::new() }, |(x, y)| {
                    let (hx, hy) = self.game.centre();
                    let (dx, dy) = (x - hx, y - hy);
                    let ns = if dy < -dx.abs() * 0.4 { "NORTH" } else if dy > dx.abs() * 0.4 { "SOUTH" } else { "" };
                    let ew = if dx < -dy.abs() * 0.4 { "WEST" } else if dx > dy.abs() * 0.4 { "EAST" } else { "" };
                    format!("FROM THE {ns}{}{ew} - CLICK TO SEE", if !ns.is_empty() && !ew.is_empty() { "-" } else { "" })
                });
                self.note(Note { title: "THE DEAD HAVE COME".to_string(), line: way, warn: true, at, left: Some(DEAD_NOTE_SECS) });
            }
            self.raids_seen = self.game.raids_sent;
        }
        self.war_notes(fw, fh);

        // (The clicks taken: pinned panels closed by any of them open again.)
        self.keep_pinned(&open);
        // The world, and over it what the land offers and the ghost of what
        // is being placed - drawn at the world's own scale.
        *self.smooth.borrow_mut() = Default::default();
        let mut zoomed = std::mem::replace(&mut self.zoomed, Frame::new(1, 1));
        let hovered = if over_ui { None } else { self.game.building_at(wx, wy) };
        let hovered_building = hovered.and_then(|i| self.game.buildings[i as usize].as_ref());
        let mut note: Option<(String, [u8; 3])> = None;
        let mut details: Vec<String> = Vec::new();
        let mut hover_card: Option<card::Card> = None;
        // The demolish tool over a building it can pull down: its picture
        // drawn at the cursor (the owner, 2026-11-24: missed several times).
        let mut pulling_down = false;
        {
            let target: &mut Frame = if m == 2 {
                zoomed.resize(wfw, wfh);
                &mut zoomed
            } else {
                &mut *world
            };
            let drawing = crate::clock::seconds();
            self.renderer.fine = (self.fine() / m as i32).max(1);
            self.renderer.painted = self.painted;
            self.renderer.render(&self.game, &self.cam, target, if self.paused && !self.filming { 0.0 } else { dt });
            self.drawn_ms = (crate::clock::seconds() - drawing) as f32 * 1000.0;
            self.drawn_avg = self.drawn_avg * 0.95 + self.drawn_ms * 0.05;
            // The status overlay held: the world dimmed under its signs.
            self.renderer.dim = if input.status { 0.6 } else { 1.0 };
            if input.status {
                for p in target.px.iter_mut() {
                    for k in 0..3 {
                        p[k] = (p[k] as u16 * 3 / 5) as u8;
                    }
                }
            }
            if matches!(self.tool, Tool::Build(Kind::StoneWall | Kind::Gate | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::Rampart)) {
                self.draw_dead_route(target);
                // The walls standing: the slits toward the dead, the ways in.
                for l in self.game.lines.iter().flatten().filter(|l| l.kind.wall_line()) {
                    let gates = l.gates.iter().filter_map(|&g| self.game.buildings.get(g as usize)?.as_ref().map(|b| b.pose));
                    let feet: Vec<(f32, f32, bool)> = l.stairs.iter().map(|&st| (l.foot(st).0, l.foot(st).1, l.rise(st) != 0.0)).collect();
                    self.draw_wall_sides(target, &l.samples, &self.game.standing(l), l.outside, &feet, gates);
                }
            }
            for (pose, problem) in ghost.iter().skip(1) {
                self.draw_ghost(pose, problem.is_none(), target);
            }
            // What is in the building's way, in yellow under its ghost.
            let (tw, th) = (target.w, target.h);
            for &(x, y) in &self.ghost_marks {
                let (fx, fy) = self.cam.to_frame(tw, th, x as f32 + 0.5, y as f32 + 0.5);
                if fx >= 0 && fy >= 0 && (fx as usize) < tw && (fy as usize) < th {
                    let p = &mut target.px[fy as usize * tw + fx as usize];
                    *p = [255, 214, 64, 255];
                }
            }
            // (Wall stairs in hand: the foot they would have.)
            if let Some((x, y)) = stair_foot {
                let (fx, fy) = self.cam.to_frame(target.w, target.h, x as f32 + 0.5, y as f32 + 0.5);
                for k in 0..9 {
                    target.blend(fx - 1 + k % 3, fy - 1 + k / 3, [255, 255, 255], 230);
                }
            }
            // (The next length, on to the cursor, fainter than those drawn out.)
            for (plan, faint) in line_plans.iter().map(|p| (p, false)).chain(next_plan.iter().map(|p| (p, true))) {
                let ok = plan.error.is_none();
                // (Red all over only when the fault is the whole line's; else
                // only the pixels in the way.)
                let colour = if ok || !plan.bad.is_empty() { [120, 220, 120] } else { [230, 80, 70] };
                // (And the stones of a standing wall a turret of it takes in.)
                for (x, y) in plan.pixels().chain(plan.taken.iter().copied()) {
                    let (fx, fy) = self.cam.to_frame(target.w, target.h, x as f32 + 0.5, y as f32 + 0.5);
                    target.blend(fx, fy, colour, if faint { 70 } else { 120 });
                }
                for &(x, y) in &plan.bad {
                    let (fx, fy) = self.cam.to_frame(target.w, target.h, x as f32 + 0.5, y as f32 + 0.5);
                    target.blend(fx, fy, [230, 60, 50], 220);
                }
                for (pose, _) in &plan.gates {
                    self.draw_ghost(pose, ok, target);
                }
                if plan.kind.wall_line() {
                    self.draw_wall_sides(target, &plan.samples, &[(0.0, plan.len)], plan.outside, &[], plan.gates.iter().map(|g| g.0));
                }
            }
            // Why it cannot be built, if it cannot (no tooltip otherwise):
            // a length drawn out before the one following the cursor.
            // (Once its window is up, that tells the lengths drawn out.)
            let told = if self.wall_sum.is_some() { &[][..] } else { &line_plans[..] };
            if let Some(why) = told.iter().chain(&next_plan).find_map(|p| p.error) {
                note = Some((why.to_string(), WARN));
            }
            // In wall mode, the remembered ends of walls, to snap to: a small
            // square on each, the one the cursor snaps to filled.
            if matches!(self.tool, Tool::Build(Kind::StoneWall | Kind::Moat | Kind::Stakes)) {
                let grab = 4.0 * self.view().max(1.0);
                let snapped = self.game.wall_node_near((wx, wy), WALL_NODE_SNAP.max(grab));
                for &p in &self.game.wall_nodes {
                    let at = self.cam.to_frame(target.w, target.h, p.0, p.1);
                    let full = snapped == Some(p);
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            if full || dx != 0 || dy != 0 {
                                self.mark(target, at, (dx, dy), [150, 220, 250], 230);
                            }
                        }
                    }
                }
            }
            // The markers of a wall being drawn out: a square on each point
            // it runs through, a diamond halfway along each length (or where
            // it was bent); and a larger square round the cursor where a
            // click would start the wall or end its next length.
            let outline = |p: (f32, f32), r: i32, diamond: bool| {
                let at = self.cam.to_frame(target.w, target.h, p.0, p.1);
                (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy))).filter(move |&(dx, dy): &(i32, i32)| if diamond { dx.abs() + dy.abs() == r } else { dx.abs().max(dy.abs()) == r }).map(move |d| (at, d))
            };
            // (The squares breathe - 5 px across, then 7, twice a second -
            // and the marker under the cursor or in hand stands at 7, twice
            // as thick and brighter: what the player is working with. The
            // owner, 2026-12-07.)
            const HOT: [u8; 3] = [255, 252, 225];
            let big = (crate::clock::seconds() * 2.0) as i64 % 2 == 0;
            let mut marks: Vec<((i32, i32), (i32, i32), [u8; 3])> = Vec::new();
            if let Some(d) = self.draft.as_ref().filter(|d| d.drawn()) {
                for (k, &p) in d.pts.iter().enumerate() {
                    if self.wall_hover == Some((false, k)) {
                        marks.extend(outline(p, 3, false).chain(outline(p, 2, false)).map(|(at, d)| (at, d, HOT)));
                    } else {
                        marks.extend(outline(p, if big { 3 } else { 2 }, false).map(|(at, d)| (at, d, [250, 230, 150])));
                    }
                }
                // (A bridge is not bent.)
                if self.tool != Tool::Build(Kind::Bridge) {
                    for k in 0..d.pts.len() - 1 {
                        if self.wall_hover == Some((true, k)) {
                            marks.extend(outline(d.mid(k), 3, true).chain(outline(d.mid(k), 2, true)).map(|(at, d)| (at, d, HOT)));
                        } else {
                            marks.extend(outline(d.mid(k), 2, true).map(|(at, d)| (at, d, [250, 230, 150])));
                        }
                    }
                }
            }
            let cursor: Vec<_> = wall_cursor.into_iter().flat_map(|p| outline(p, 3, false)).collect();
            for (at, d, c) in marks {
                self.mark(target, at, d, c, 256);
            }
            for (at, d) in cursor {
                self.mark(target, at, d, if cursor_red { [230, 70, 60] } else { [250, 230, 150] }, 256);
            }
            if let Some((pose, problem)) = ghost.first() {
                if pose.kind == Kind::Farm {
                    self.draw_aura(pose.x, pose.y, target);
                }
                if pose.kind == Kind::ClayPit {
                    self.draw_clay_ground(target);
                }
                if pose.kind.vein().is_some() {
                    self.draw_nodes(pose.kind, target);
                }
                // (Its own reach in gold; the others' are drawn while it is in hand.)
                if let Some(r) = self.reach(pose.kind, (pose.x, pose.y), None) {
                    self.draw_ring(target, (pose.x, pose.y), r, art::pal::TRIM_LIGHT);
                }
                self.draw_ghost(pose, problem.is_none(), target);
                // A hunter's lodge or forager's hut: how good the spot is
                // (the owner, 2026-11-21).
                if let Some((pct, others)) = self.woods_yield(pose.kind, (pose.x, pose.y)) {
                    let shared = match others {
                        0 => String::new(),
                        1 => " - SHARES ITS WOODS WITH 1 OTHER".to_string(),
                        n => format!(" - SHARES ITS WOODS WITH {n} OTHERS"),
                    };
                    note = Some((format!("EFFICIENCY {pct}%{shared}"), if pct >= 60 { GOOD } else if pct >= 30 { INK } else { WARN }));
                }
            } else if let Some((.., stairs)) = (self.tool == Tool::Bulldoze && !over_ui).then(|| self.game.stairs_at(wx, wy)).flatten() {
                // Stairs onto a wall: they alone, not the wall (the owner,
                // 2026-11-30).
                self.draw_placed(&stairs, false, target);
                pulling_down = true;
                note = Some(("CLICK TO PULL DOWN THE STAIRS".to_string(), WARN));
            } else if let (Some(b), Tool::Bulldoze) = (hovered_building, self.tool) {
                // The demolish tool: the building marked red, what a click does
                // in red in place of its card, and the tool's picture at the
                // cursor - the town hall only marked and named as staying.
                self.draw_placed(&b.pose, false, target);
                let hall = hovered.is_some() && hovered == self.game.hall;
                pulling_down = !hall;
                note = Some((if hall { "THE TOWN HALL STAYS".to_string() } else { format!("CLICK TO PULL DOWN {}", b.kind().name()) }, WARN));
            } else if let Some(b) = hovered_building {
                if matches!(b.kind(), Kind::Woodcutter | Kind::Forager | Kind::Hunter | Kind::Dock | Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar | Kind::PowderMine) {
                    self.draw_reaches(b.kind(), (b.pose.x, b.pose.y), target);
                    // Where its people have worked lately: a mark at each place.
                    for &(x, y) in &b.trail {
                        let at = self.cam.to_frame(target.w, target.h, x as f32, y as f32);
                        for d in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                            self.mark(target, at, d, [250, 220, 120], 200);
                        }
                    }
                }
                // A store or a house shows its card (unless it is the one pinned).
                let open = |i: Option<u16>| i.is_some() && (i == self.pinned || i == self.held);
                if let Some(card) = hovered.filter(|&i| !open(Some(i))).and_then(|i| self.card(i, false)) {
                    hover_card = Some(card);
                } else if !open(hovered) {
                    note = Some((self.describe(b, hovered), INK));
                    details = self.details(b, hovered);
                }
            }
            // The buildings whose cards are open are marked.
            for i in [self.pinned, self.held].into_iter().flatten() {
                let Some(b) = self.game.buildings[i as usize].as_ref() else { continue };
                self.draw_placed(&b.pose, true, target);
                // (A tower's or ballista's card open: every one's reach, so
                // the ground no bow covers shows - the owner, 2026-11-24.)
                if matches!(b.kind(), Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar) {
                    self.draw_reaches(b.kind(), (b.pose.x, b.pose.y), target);
                }
                // (A farm's: its land, the owner, 2026-11-26.)
                if b.kind() == Kind::Farm
                    && let Some(r) = self.reach(Kind::Farm, (b.pose.x, b.pose.y), Some(i))
                {
                    self.draw_ring(target, (b.pose.x, b.pose.y), r, art::pal::TRIM_LIGHT);
                }
            }
            // A building pointed at in the build menu, or one being placed:
            // every one of its kind marked on the map, sites too (the owner,
            // 2026-11-20 and 21).
            let pointed = hover.and_then(|(r, i)| match rows[r][i].1 {
                Button::Pick(Tool::Build(kind)) => Some(kind),
                _ => None,
            });
            let placing = match self.tool {
                Tool::Build(kind) => Some(kind),
                _ => None,
            };
            // And their reach, wherever the cursor is (the owner, 2026-11-24).
            let kin = pointed.or(placing);
            if let Some(kind) = kin {
                for b in self.game.buildings.iter().flatten().filter(|b| b.kind() == kind && b.line.is_none()) {
                    self.draw_placed(&b.pose, true, target);
                }
                self.draw_kin(kind, None, target);
            }
            // Sites still under the trees: outlined over the canopy, so one
            // marked in the forest shows until it is cleared.
            for b in self.game.buildings.iter().flatten().filter(|b| !b.built && b.trees) {
                self.draw_outline(&b.pose, target);
            }
            // A watched villager: where they set out from, and a dotted line to
            // where it is going, both buildings marked.
            if let Some(n) = self.watched.and_then(|id| self.game.npcs.iter().find(|n| n.id == id)) {
                let building = |i: u16| self.game.buildings.get(i as usize).and_then(|b| b.as_ref());
                if let Some(b) = building(n.from) {
                    self.draw_placed(&b.pose, false, target);
                }
                if let Some(b) = building(n.dest) {
                    self.draw_placed(&b.pose, true, target);
                    let (dx, dy) = b.door_px();
                    let steps = ((dx - n.x).hypot(dy - n.y) / 3.0) as i32;
                    for k in 0..steps {
                        let t = k as f32 / steps.max(1) as f32;
                        let (fx, fy) = self.cam.to_frame(target.w, target.h, n.x + (dx - n.x) * t, n.y + (dy - n.y) * t);
                        target.blend(fx, fy, [120, 220, 120], 220);
                    }
                }
                let at = self.cam.to_frame(target.w, target.h, n.x, n.y);
                for d in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
                    self.mark(target, at, d, [250, 220, 120], 230);
                }
            }
            // The rally flags and the spawn point; and a flag in hand. (Not
            // in a film or a picture of the world: the companies' flags and
            // bars are the interface's - the owner, 2026-12-11: "remove the
            // healtbars when you do the video", "hide the flags as well. do
            // that for the pictures as well". A picture of the game as it is
            // played, its interface on, is not paused and has them.)
            let world_only = self.filming && self.paused;
            if !world_only {
                self.draw_flags(target, matches!(self.tool, Tool::Rally(_) | Tool::SpawnPoint | Tool::Move(_)).then_some((wx, wy)));
            }
            self.draw_picked(target);
            if !world_only {
                self.draw_strength(target);
            }
            // The line being drawn out: the front, and a stub the way it will face.
            if let Some(from) = self.form_from.filter(|_| self.draws_line(self.mods.1, (wx, wy), (target.w, target.h))) {
                let (dx, dy) = (wx - from.0, wy - from.1);
                let len = dx.hypot(dy);
                let steps = (len / 2.0) as i32 + 1;
                for k in 0..=steps {
                    let t = k as f32 / steps as f32;
                    let (fx, fy) = self.cam.to_frame(target.w, target.h, from.0 + dx * t, from.1 + dy * t);
                    target.blend(fx, fy, [250, 226, 120], 110);
                }
                {
                    let (mx, my) = ((from.0 + wx) / 2.0, (from.1 + wy) / 2.0);
                    for k in 1..=4 {
                        let (fx, fy) = self.cam.to_frame(target.w, target.h, mx + dy / len * k as f32 * 2.0, my - dx / len * k as f32 * 2.0);
                        target.blend(fx, fy, [250, 226, 120], 230);
                    }
                    // Where each soldier will stand in it (the owner,
                    // 2026-11-26), company by company.
                    // (White and gold by turns, so each company's stretch shows.)
                    // (A soldier is four pixels across and three deep, as they
                    // face: two pixels are their middle, close up.)
                    for (k, (_, _, facing, _, spots)) in self.line_out(from, (wx, wy)).into_iter().enumerate() {
                        let colour = if k % 2 == 0 { [255, 255, 255] } else { [250, 200, 70] };
                        let beside = if facing.0.abs() > facing.1.abs() { (0, -1) } else { (-1, 0) };
                        for p in spots {
                            let at = self.cam.to_frame(target.w, target.h, p.0, p.1);
                            self.mark(target, at, (0, 0), colour, 255);
                            if self.fine() == 1 {
                                self.mark(target, at, beside, colour, 255);
                            }
                        }
                    }
                }
            }
            // A box being drawn round companies.
            if let Some(b) = self.boxing.as_ref().filter(|b| b.moved) {
                let (a, z) = (self.cam.to_frame(target.w, target.h, b.from.0, b.from.1), self.cam.to_frame(target.w, target.h, wx, wy));
                let (x0, x1, y0, y1) = (a.0.min(z.0), a.0.max(z.0), a.1.min(z.1), a.1.max(z.1));
                for x in x0..=x1 {
                    target.blend(x, y0, [250, 226, 120], 200);
                    target.blend(x, y1, [250, 226, 120], 200);
                }
                for y in y0..=y1 {
                    target.blend(x0, y, [250, 226, 120], 200);
                    target.blend(x1, y, [250, 226, 120], 200);
                }
            }
            // The build areas (`Game::planner_at`), while a town planner is
            // being placed, pointed at, or has its card pinned (the one
            // pointed at in gold, else the pinned). (The hall's too till
            // 2026-11-27: it plans none since.)
            let plans = |i: &u16| self.game.buildings.get(*i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::TownPlanner);
            let placing = ghost.first().filter(|(pose, _)| pose.kind == Kind::TownPlanner).map(|(pose, _)| (pose.x, pose.y));
            let planning = hovered.filter(plans).or(self.pinned.filter(plans)).or(self.held.filter(plans));
            let planner_in_hand = kin == Some(Kind::TownPlanner);
            if placing.is_some() || planning.is_some() || planner_in_hand {
                self.draw_zones(target, placing, planning, planner_in_hand);
            }
            if self.debug {
                self.draw_ranges(target, hovered);
            }
        }
        self.make_links(wfw, wfh, m as f32);
        if m == 2 {
            // Every world pixel shown as a block of four, and the light kept
            // under it (`Frame::under`, read by the painting).
            // (All of it written here: not a tracked frame, `Frame::marks`.)
            world.untrack();
            world.under.clear();
            world.under.resize(if zoomed.under.is_empty() { 0 } else { vw * vh }, [0; 4]);
            // (And what is drawn on it from here on comes after the fog too.)
            world.after = zoomed.after;
            world.fog = zoomed.fog.as_ref().map(|f| Box::new(f.finer()));
            for y in 0..vh {
                let row = (y / 2).min(wfh - 1) * wfw;
                for x in 0..vw {
                    let i = row + (x / 2).min(wfw - 1);
                    world.px[y * vw + x] = zoomed.px[i];
                    if let Some(&u) = zoomed.under.get(i) {
                        world.under[y * vw + x] = u;
                    }
                }
            }
        }
        self.zoomed = zoomed;
        // The site pointed at's badge (how far it is built).
        self.draw_badges(ui, wfw, wfh, hovered);
        // A small skull where someone has just died, floating up.
        self.draw_losses(ui, wfw, wfh);
        // On the war map, a skull where the next wave rises, while that is in
        // view; pointed at, when and whence.
        if let Some(line) = self.draw_wave_skulls(ui, wfw, wfh, (input.mx, input.my)) {
            note = Some((line, WARN));
        }
        // The status overlay: a sign over each building in trouble; the one
        // pointed at says what it is.
        let trouble = status::LAYERS[self.status_layer as usize % status::LAYERS.len()] == "TROUBLE";
        if input.status && !trouble {
            if let Some(line) = self.draw_layer(ui, wfw, wfh, (input.mx, input.my)) {
                note = Some((line, WARN));
                details.clear();
            }
        }
        // Every damaged building's sign and bar, always (the overlay draws
        // its own).
        if !(input.status && trouble)
            && let Some((line, _)) = self.draw_damaged(ui, wfw, wfh, (input.mx, input.my))
        {
            note = Some((line, WARN));
            details.clear();
        }
        if input.status && trouble {
            let _ = self.draw_layer(ui, wfw, wfh, (input.mx, input.my));
            if let Some((line, i)) = self.draw_troubles(ui, wfw, wfh, (input.mx, input.my)) {
                // A click on a sign opens its building's card.
                if input.left_pressed && self.card(i, true).is_some() {
                    self.pinned = Some(i);
                }
                note = Some((line, WARN));
                details.clear();
            }
            if let Some(line) = self.draw_trouble_counts(ui, input) {
                note = Some((line, WARN));
                details.clear();
            }
        }
        if let Some((line, color)) = note {
            // A card under the cursor: the line about it, and below, dimmer,
            // the figures. Too long for the screen, lines are broken at their dashes.
            let mut lines: Vec<(String, [u8; 3])> = wrap(&line, fw as i32 - 16).into_iter().map(|l| (l, color)).collect();
            lines.extend(details.iter().flat_map(|d| wrap(d, fw as i32 - 16)).map(|l| (l, DIM)));
            let w = lines.iter().map(|(l, _)| text_width(l)).max().unwrap_or(0) + 2 * NOTE_PAD;
            let h = lines.len() as i32 * LINE + 2 * NOTE_PAD - 3;
            let x = (input.mx - w / 2).clamp(1, (fw as i32 - w - 1).max(1));
            // (Above the hint line over the menu.)
            let y = (input.my + 12).min(menu_top - 28 - h).max(TOP_BAR + 1);
            art::note_box(ui, x, y, w, h);
            for (k, (part, colour)) in lines.iter().enumerate() {
                text(ui, x + NOTE_PAD, y + NOTE_PAD + LINE * k as i32, part, *colour);
            }
        }

        // The watched villager's note, at the top left, kept up to date, laid
        // out like a building's card (the owner, 2026-11-22): their title,
        // a rule; what they do and why (`Game::explain`); what they have with
        // them as a store's goods are listed, icon, name and figure
        // (`Game::carried_by`).
        if let Some(n) = self.watched.and_then(|id| self.game.npcs.iter().find(|n| n.id == id)) {
            let title = self.game.who(n);
            let lines: Vec<String> = self.game.explain(n).iter().flat_map(|l| wrap(l, (fw as i32 / 2).max(160))).collect();
            let carried = self.game.carried_by(n);
            const RULE_H: i32 = 5;
            const ROW_H: i32 = LINE + 2;
            let figure_w = carried.iter().map(|(.., k)| text_width(&k.to_string())).max().unwrap_or(0) + CHAR_W;
            let carry_h = LINE + RULE_H + carried.len().max(1) as i32 * ROW_H;
            let w = lines.iter().map(|l| text_width(l)).chain(carried.iter().map(|(_, name, _)| art::TOP_ICON + 3 + figure_w + text_width(name))).chain([text_width(&title) + 40]).max().unwrap_or(0) + 2 * NOTE_PAD;
            let h = (lines.len() as i32 + 1) * LINE + RULE_H + carry_h + 2 * NOTE_PAD;
            // (Right of the left-hand buttons, so as not to cover them.)
            let (x, y) = (beside_side_buttons(), TOP_BAR + 4);
            art::note_box(ui, x, y, w, h);
            let (px, inner) = (x + NOTE_PAD, w - 2 * NOTE_PAD);
            let mut py = y + NOTE_PAD;
            text(ui, px + (inner - text_width(&title)) / 2, py, &title, art::pal::ACCENT);
            py += LINE;
            ui.rect(px, py + 1, inner, 1, art::pal::TRIM);
            py += RULE_H;
            for line in &lines {
                // (A bonus green, what slows them in the warning's colour.)
                let colour = if line.starts_with('+') { GOOD } else if line.starts_with('-') { WARN } else { INK };
                text(ui, px, py, line, colour);
                py += LINE;
            }
            ui.rect(px, py + 1, inner, 1, art::pal::WOOD_LIGHT);
            py += RULE_H;
            text(ui, px, py, "CARRIES", DIM);
            py += LINE;
            if carried.is_empty() {
                text(ui, px, py, "NOTHING", DIM);
                py += ROW_H;
            }
            for (cargo, name, k) in &carried {
                let ty = py + (ROW_H - 1 - CHAR_H) / 2;
                art::goods_icon_small(ui, *cargo as usize, px, py + (ROW_H - 1 - art::TOP_ICON) / 2);
                text(ui, px + art::TOP_ICON + 3, ty, &k.to_string(), INK);
                text(ui, px + art::TOP_ICON + 3 + figure_w, ty, name, INK);
                py += ROW_H;
            }
            self.close_x(ui, x, y, w, Close::Watched);
        }
        if let Some(card) = hover_card {
            let (w, h) = card.size();
            let x = (input.mx - w / 2).clamp(1, (fw as i32 - w - 1).max(1));
            let y = (input.my + 12).min(menu_top - 28 - h).max(TOP_BAR + 1);
            self.draw_card(ui, &card, x, y, None);
        }
        // The demolish tool in hand: a bold red cross on the cursor itself,
        // wherever it is over the world - larger over a building a click
        // pulls down (the owner, 2026-11-24: the pick's picture beside the
        // cursor was too discreet; "a strong X at least").
        if self.tool == Tool::Bulldoze && !over_ui {
            art::pull_down_cross(ui, input.mx, input.my, if pulling_down { 7 } else { 5 });
        }

        self.message_time = (self.message_time - dt).max(0.0);
        // A notice on a timer runs down, and closes at the end of it.
        for n in self.notes.iter_mut() {
            if let Some(left) = n.left.as_mut() {
                *left -= dt;
            }
        }
        self.notes.retain(|n| n.left.is_none_or(|l| l > 0.0));
        let top_tips = self.draw_hud(ui, &rows, layouts, hover, speed_hover);
        // The cards: each its band, the frame and bar of one too tall, its X
        // and pin (the held one's pressed in); the one under the mouse lit.
        for (k, (i, (x, y, card))) in slots.iter().enumerate() {
            let (b @ (bx, by, bw, bh), bar, mine) = (bands[k], bars[k], at == Some(k));
            let y = y - bar.map_or(0, |b| b.first as i32);
            ui.clipped(b, |ui| self.draw_card(ui, card, *x, y, card_over.filter(|_| mine)));
            if let Some(bar) = bar {
                art::library_frame(ui, bx, by, bw, bh, 3);
                bar.draw(ui, mine && (self.card_grab.is_some() || matches!(bar_hit, Some(scroll::Hit::Thumb(_)))));
            }
            self.close_x(ui, bx, by, bw, if Some(*i) == self.held { Close::Held } else { Close::Pinned });
            if mine && let Some(lines) = self.card_tip_for(Some(*i), card, *x, y, cmx, cmy) {
                draw_tip(ui, input.mx, input.my, &lines);
            }
        }
        self.draw_war(ui, war_hit);
        for p in &army_panels {
            p.draw(ui, army_hit, self.mouse);
            if let Some(c) = p.close {
                self.close_x(ui, p.x, p.y, p.w, c);
            }
        }
        // A panel's piece under the mouse with words to show (a good shown by its icon alone).
        if let Some(t) = army_panels.iter().rev().find(|p| p.contains(input.mx, input.my)).and_then(|p| p.tip_at(input.mx, input.my)) {
            draw_tip(ui, input.mx, input.my, &t.split('\n').map(str::to_string).collect::<Vec<_>>());
        }
        if self.detail.is_none() {
            self.detail_rows.borrow_mut().clear();
        }
        self.draw_detail(ui);
        // The top bar's tips over all of it, pinned cards too.
        self.draw_top_tips(ui, top_tips);
        // The debug view: how long the world takes to draw, at what pixels.
        if self.debug {
            let line = format!(
                "DRAW {:.1} MS (AVERAGE {:.1}) - FRAME {}X{} - {} SCREEN PX A PIXEL, 1:{} - FINEST {}",
                self.drawn_ms, self.drawn_avg, vw, vh, self.scale, self.cam.zoom, self.finest
            );
            let w = text_width(&line) + 4;
            ui.rect_blend(2, TOP_BAR + 1, w, LINE + 2, [0, 0, 0], 170);
            text(ui, 4, TOP_BAR + 3, &line, [250, 226, 170]);
        }
    }

    /// The nearest step's screen pixels to a world pixel and the fewest a
    /// frame pixel may be: when either changes, the view keeps its step on
    /// the ladder.
    pub fn set_view(&mut self, pixel: u32, finest: u32) {
        if (pixel, finest) != (self.pixel, self.finest) {
            let i = self.level();
            (self.pixel, self.finest) = (pixel, finest);
            (self.scale, self.cam.zoom) = view_ladder(pixel, finest)[i];
        }
    }

    /// The view's step on the ladder (`view_ladder`): the one it is on, or
    /// the nearest at least as far out.
    fn level(&self) -> usize {
        let ladder = view_ladder(self.pixel, self.finest);
        let view = self.cam.zoom as f32 / self.scale as f32;
        ladder.iter().position(|&step| step == (self.scale, self.cam.zoom)).unwrap_or_else(|| ladder.iter().position(|&(s, z)| z as f32 / s as f32 >= view * 0.99).unwrap_or(ladder.len() - 1))
    }

    /// World pixels to a pixel of the nearest step's size on screen: how far out
    /// the view is, whatever the frame's pixels.
    pub fn view(&self) -> f32 {
        self.cam.zoom as f32 * self.pixel as f32 / self.scale as f32
    }

    /// The white lines of `linked`, on the world's frame (`m` its pixels to
    /// one of the `fw` x `fh` frame the camera draws). A villager gone, or a
    /// building, lets go of it.
    fn make_links(&mut self, fw: usize, fh: usize, m: f32) {
        self.links.clear();
        let (ox, oy) = self.cam.origin(fw, fh);
        let z = self.cam.zoom as f32;
        let at = |(x, y): (f32, f32)| ((x - ox as f32) / z * m, (y - oy as f32) / z * m);
        let door = |i: u16| self.game.buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| at(b.door_px()));
        let mut lines = Vec::new();
        match self.linked {
            Some(Link::Npc(id)) => match self.game.npcs.iter().find(|n| n.id == id) {
                Some(n) => {
                    let from = at((n.x, n.y));
                    lines.extend([n.home, n.job].into_iter().filter_map(door).map(|to| [from.0, from.1, to.0, to.1]));
                }
                None => self.linked = None,
            },
            Some(Link::Building(i)) => match door(i) {
                Some(from) => {
                    let day = self.game.clock.day();
                    for n in self.game.npcs.iter().filter(|n| (n.home == i || n.job == i) && n.adult(day)) {
                        let to = at((n.x, n.y));
                        lines.push([from.0, from.1, to.0, to.1]);
                    }
                }
                None => self.linked = None,
            },
            None => {}
        }
        self.links = lines;
    }

    /// Sets how many of the `k`th good (`order_goods`) are ordered at the
    /// workshop whose order was last clicked (`order_card`), else at the
    /// one whose card is pinned.
    fn set_order(&mut self, k: usize, n: u32) {
        let at = self.order_at();
        let kind = at.and_then(|i| self.game.buildings[i as usize].as_ref()).map(|b| b.kind());
        if let (Some(i), Some(&cargo)) = (at, kind.and_then(|k2| crate::sim::order_goods(k2).get(k))) {
            let _ = self.game.apply(Command::MakeOrder(i, cargo, n.min(card::ORDER_MOST) as u16));
        }
    }

    /// The fields of a kind of figure (`Session::typing`) in the order Tab
    /// goes through them, as their index: down the statistics, down a
    /// store's list - its left column, then its right - and down a
    /// workshop's orders; the cap is a field of its own.
    fn fields(&self, kind: u8) -> Vec<u8> {
        match kind {
            TARGET_TYPING => self.stats_card().fields(),
            STORE_TYPING => self.order_at().and_then(|i| Some(self.store_card(self.game.buildings[i as usize].as_ref()?, i, true).fields())).unwrap_or_default(),
            ORDER_TYPING => {
                let kind = self.order_at().and_then(|i| self.game.buildings[i as usize].as_ref()).map(|b| b.kind());
                (0..kind.map_or(0, |k| crate::sim::order_goods(k).len()) as u8).collect()
            }
            _ => vec![0],
        }
    }

    /// The workshop a typed order is for: the one whose order was last
    /// clicked, while its card is open; else the pinned card's.
    fn order_at(&self) -> Option<u16> {
        self.order_card.filter(|&i| Some(i) == self.pinned || Some(i) == self.held).or(self.pinned)
    }

    /// How far a - or + steps, `unit` the plain step: Shift ten units, Ctrl a
    /// hundred, both together all the way (None) - as Surviving Mars's
    /// amounts.
    pub(crate) fn step(&self, unit: u32) -> Option<u32> {
        match self.mods {
            (true, true) => None,
            (true, false) => Some(unit * 100),
            (false, true) => Some(unit * 10),
            _ => Some(unit),
        }
    }

    /// A target of `n` of good `c` after a click on its - or + (`hit`):
    /// TARGET_STEP a click (`step`), of arrows a sheaf; never under 0.
    fn stepped(&self, c: Cargo, n: u32, hit: card::OrderHit) -> u32 {
        let (now, unit) = (c.shown(n), TARGET_STEP.max(c.shown(1)));
        c.unshown(match (hit == card::OrderHit::More, self.step(unit)) {
            (true, by) => now + by.unwrap_or(100 * unit),
            (false, Some(by)) => now.saturating_sub(by),
            (false, None) => 0,
        })
    }

    /// Frame pixels to a pixel of the nearest step's size.
    fn fine(&self) -> i32 {
        (self.pixel / self.scale).max(1) as i32
    }

    /// One pixel of a marker drawn over the world, `(dx, dy)` from `(fx,
    /// fy)` in pixels of the nearest step's size: a block of `fine()` frame
    /// pixels, so markers keep their size on screen when the world is drawn
    /// finer. (`a` 256: opaque.)
    /// Builds the wall or moat drawn out, as one line through all its
    /// points. Nothing is laid if it cannot be (no half a wall): it stays
    /// drawn out (None: built).
    fn lay(&mut self, kind: Kind, d: Draft) -> Option<Draft> {
        if kind == Kind::Bridge {
            let placed = match d.pts.get(1).map(|&b| self.game.bridge_across(d.pts[0], b)) {
                Some(Ok(p)) => self.game.apply(Command::Place(p)),
                Some(Err((_, why))) => Err(why),
                None => return Some(d),
            };
            if let Err(why) = placed {
                self.say(why);
                return Some(d);
            }
            // One bridge, and the tool is put away (the owner, 2026-12-16:
            // "you most likely just wanted to build a single bridge").
            self.tool = Tool::None;
            return None;
        }
        if !d.drawn() {
            return Some(d);
        }
        // One wall through all its points, facing as it was shown.
        let plan = self.game.plan_path(kind, &d.pts, d.side);
        let laid = match plan.error {
            Some(why) => Err(why),
            None => self.game.apply(Command::PlaceWall(kind, d.pts.clone(), plan.outside)),
        };
        if let Err(why) = laid {
            self.say(why);
            return Some(d);
        }
        None
    }

    /// Turns the wall being drawn out to face the other way, all of it
    /// (F, or its window's FLIP: the owner, 2026-12-07).
    /// The wall being drawn out, planned (`Game::plan_path`) - or as it was
    /// planned last, while nothing of it has changed and the game has run no
    /// more than a quarter of a second on.
    fn drawn_plan(&mut self, kind: Kind, d: &Draft) -> crate::sim::wall::Plan {
        let key = (kind, d.pts.clone(), d.side, self.game.clock.tick as u64 / (TICKS_PER_SEC as u64 / 4).max(1));
        if let Some((_, plan)) = self.wall_plan.as_ref().filter(|(k, _)| *k == key) {
            return plan.clone();
        }
        let plan = self.game.plan_path(kind, &d.pts, d.side);
        self.wall_plan = Some((key, plan.clone()));
        plan
    }

    fn flip_wall(&mut self) {
        let side = -self.wall_side;
        if let Some(d) = self.draft.as_mut().filter(|d| d.drawn()) {
            d.side = Some(side);
        }
    }

    pub(crate) fn mark(&self, frame: &mut Frame, (fx, fy): (i32, i32), (dx, dy): (i32, i32), c: [u8; 3], a: u32) {
        let k = self.fine();
        frame.rect_blend(fx + dx * k - k / 2, fy + dy * k - k / 2, k, k, c, a);
    }

    /// What Esc closes, one thing at a time (a right click on the map too:
    /// the owner, 2026-11-26). A building's card and its marks, opened by
    /// one click, close together (they took two presses till 2026-11-26).
    /// False with nothing left to close.
    fn cancel(&mut self) -> bool {
        if std::mem::take(&mut self.fall_armed) {
            return true;
        }
        let free = self.tool == Tool::None;
        if self.help {
            self.help = false;
        } else if self.top_card.is_some() {
            self.top_card = None;
        } else if free && (self.watched.is_some() || self.linked.is_some()) {
            // (The card the same click pinned goes with them.)
            if let Some(Link::Building(i)) = self.linked
                && self.pinned == Some(i)
            {
                self.pinned = None;
            }
            (self.watched, self.linked) = (None, None);
        } else if free && !self.picked.is_empty() {
            self.picked.clear();
        } else if free && self.pinned.is_some() {
            self.pinned = None;
        } else if free && self.war {
            self.war = false;
        } else if free && self.orders && self.game.hall.is_some() {
            self.orders = false;
        } else if free && self.people && self.game.hall.is_some() {
            self.people = false;
        } else if free && self.menu.is_some() {
            self.menu = None;
        } else if self.draft.is_some() {
            self.draft = None;
        } else if self.detail.is_some() {
            self.detail = None;
        } else if !free {
            self.tool = Tool::None;
        } else {
            return false;
        }
        true
    }

    /// `(mx, my)`: the mouse on the world's frame, `fw` x `fh`.
    /// (True on a right click that did not drag.)
    /// Whether the right button held since `form_from` draws out a line:
    /// no Shift at its press or now, and the mouse moved 6 world px or more
    /// across the screen - not the view under it, as WASD pans it while the
    /// button is held (the owner, 2026-12-05: panning made a Shift + right
    /// click a line, its way replaced, until #330; a click without Shift
    /// a line still).
    fn draws_line(&self, shift: bool, (wx, wy): (f32, f32), (fw, fh): (usize, usize)) -> bool {
        let (px, py) = self.cam.to_world(fw, fh, self.form_mouse.0, self.form_mouse.1);
        !(shift || self.form_shift) && (wx - px).hypot(wy - py) >= 6.0
    }

    fn move_camera(&mut self, input: &Input, (mx, my): (i32, i32), (wheel, at): (i32, (i32, i32)), dt: f32, fw: usize, fh: usize) -> bool {
        // World pixels per frame pixel: half a pixel each when magnified.
        // (The keys pan as fast on screen however fine the frame.)
        let z = self.cam.zoom as f32 / if self.magnified { 2.0 } else { 1.0 };
        let pan = z * self.pixel as f32 / self.scale as f32;
        self.cam.x += input.pan.0 * 260.0 * pan * dt;
        self.cam.y += input.pan.1 * 260.0 * pan * dt;

        // Drag with the right or middle button. A right click that did not drag
        // puts the current tool away.
        let right = input.right_down && self.form_from.is_none();
        let mut clicked = false;
        if right || input.middle_down {
            if let Some((lx, ly)) = self.drag {
                let (dx, dy) = (mx - lx, my - ly);
                if dx != 0 || dy != 0 {
                    self.cam.x -= dx as f32 * z;
                    self.cam.y -= dy as f32 * z;
                    self.dragged = true;
                }
            }
            self.drag = Some((mx, my));
        } else {
            // (While laying a wall, it keeps what is drawn out - its window
            // builds or drops it - and drops only a start marked alone.)
            if self.right_was_down && !self.dragged && self.form_from.is_none() {
                clicked = true;
                match self.draft.take() {
                    // (On a wall drawn out: a point put on the length under
                    // the cursor, or the point under it taken away - the
                    // owner, 2026-12-07.)
                    Some(mut d) if d.drawn() => {
                        if let Tool::Build(kind @ (Kind::StoneWall | Kind::Moat | Kind::Stakes)) = self.tool {
                            let at = self.cam.to_world(fw, fh, mx, my);
                            d.right_click(at, 4.0 * self.view().max(1.0), crate::sim::wall::width(kind) / 2.0);
                        }
                        self.draft = Some(d);
                    }
                    Some(_) => {}
                    None => self.tool = Tool::None,
                }
            }
            self.drag = None;
            self.dragged = false;
        }
        self.right_was_down = input.right_down;

        // A step on the ladder (`view_ladder`), the world under the mouse
        // kept under it. One step in past the nearest doubles the pixels on
        // screen; one step out undoes it.
        let i = self.level();
        if wheel > 0 && i == 0 {
            self.magnified = true;
        } else if wheel < 0 && self.magnified {
            self.magnified = false;
        } else if wheel != 0 {
            let j = (i as i32 - wheel).clamp(0, ZOOMS.len() as i32 - 1) as usize;
            if j != i {
                // (About `at`: the mouse, or for a zoom key the view's middle.)
                let (ax, ay) = at;
                let before = self.cam.to_world(fw, fh, ax, ay);
                let (scale, zoom) = view_ladder(self.pixel, self.finest)[j];
                // (The frame the window makes next, and the spot on it.)
                let (was, now) = (self.scale as i32, scale as i32);
                let (nfw, nfh, nmx, nmy) = (fw as i32 * was / now, fh as i32 * was / now, ax * was / now, ay * was / now);
                (self.scale, self.cam.zoom) = (scale, zoom);
                let after = self.cam.to_world(nfw as usize, nfh as usize, nmx, nmy);
                self.cam.x += before.0 - after.0;
                self.cam.y += before.1 - after.1;
            }
        }
        let size = self.game.world.size as f32;
        self.cam.x = self.cam.x.clamp(0.0, size);
        self.cam.y = self.cam.y.clamp(0.0, size);
        clicked
    }

    /// A line about a building: who lives or works there, and how it fares.
    fn describe(&self, b: &Building, index: Option<u16>) -> String {
        let (g, kind) = (&self.game, b.kind());
        if !b.built {
            let waiting = if kind.wood_cost() > 0 && g.wood == 0 { " - WAITING FOR WOOD" } else { "" };
            return format!("{} SITE {}%{waiting}", kind.name(), b.progress * 100 / b.pose.build_work());
        }
        let name = kind.name();
        // (Those at work there just now, against its places.)
        let workers = format!("{name} {}/{}", index.map_or(0, |i| g.at_work(i)), b.jobs());
        let held: String = g.held(b).iter().map(|(cargo, n)| format!(" - {} {}", cargo.shown(*n as u32), cargo.name())).collect();
        match kind {
            _ if b.burning > 0 => {
                let crew = index.map_or(0, |i| g.npcs.iter().filter(|n| n.state == crate::sim::npc::State::Fire && n.dest == i).count());
                let line = match index.and_then(|i| g.water_cart_at(i)) {
                    Some(true) => "THE FIRE BRIGADE'S WATER CART IS PUMPING".to_string(),
                    Some(false) => "THE FIRE BRIGADE'S WATER CART IS COMING".to_string(),
                    None if index.and_then(|i| g.fire_line(i)).is_none() => "NO WATER IN REACH TO PUT IT OUT".to_string(),
                    None => format!("{crew} IN THE BUCKET LINE"),
                };
                format!("{} - ON FIRE - {line}", kind.name())
            }
            k if k.is_home() && b.residents == 0 => format!("{} - EMPTY", k.name()),
            k @ (Kind::House | Kind::TownHouse) => {
                // (Its grown-ups only: no count of children - the owner, 2026-11-25.)
                let (beds, grown) = k.beds();
                let adults = index.map_or(0, |i| g.adults_by_home()[i as usize]);
                let warm = if b.heat > 0 { " - WARM" } else { "" };
                let pantry: u32 = Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum();
                format!("{} - {adults}/{grown} ADULTS - FUEL {}/{HOUSE_FUEL} - FOOD {pantry}/{}{warm}", k.name(), b.input, PANTRY_DAYS * beds as u32)
            }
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
            Kind::Forager => format!("{workers} - FORAGE NEARBY {:.0}", g.forage_around(b.pose.x, b.pose.y)),
            Kind::HayCutter => format!("{workers}{held}"),
            Kind::Hunter => format!("{workers} - GAME NEARBY {:.0}{held}", g.game_around(b.pose.x, b.pose.y)),
            Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine => {
                let horse = if !b.yard_clear { " - CLEARING FOR THE HORSE GIN".to_string() } else if g.horsed(b) { " - HORSE-POWERED".to_string() } else { format!(" - {} OF 2 HORSES", b.horses) };
                format!("{workers}{horse}{held}")
            }
            Kind::Stable | Kind::SheepFarm | Kind::PigFarm if !b.yard_clear => format!("{workers} - CLEARING THE PEN"),
            Kind::PigFarm => format!("{workers} - {} PIGS{held}", b.flock),
            Kind::SheepFarm => format!("{workers} - {} SHEEP{held}", b.flock),
            Kind::Stable => format!("{workers} - {} HORSES HERE - {} MORE WANTED AT MINES, CARTS AND GARRISONS", b.horses, g.horses_wanted()),
            Kind::Alehouse => format!("ALEHOUSE - {} SEATS", b.pose.seats().len()),
            Kind::TownHall => "TOWN HALL".to_string(),
            Kind::Warehouse | Kind::StorageYard | Kind::Yard => kind.name().to_string(),
            Kind::Logistics => format!("{workers} HAULERS - {} CARTS AND {} HORSE CARTS OUT - {} SPARE HORSES", g.carts_out[0], g.carts_out[1], g.spare_horses),
            Kind::Mill | Kind::Bakery | Kind::Smithy | Kind::Brewery => format!("{workers} - {} TO WORK ON{held}", recipes(kind).iter().map(|r| b.to_work_on(r.0)).sum::<u32>()),
            Kind::Smelter => format!("{workers} - {} ORE TO WORK ON{held}", b.input),
            Kind::CharcoalBurner if b.kiln > 0 => format!("{workers} - THE KILN IS BURNING: {:.1} DAYS LEFT", b.kiln as f32 / DAY_TICKS as f32),
            Kind::CharcoalBurner if b.stored > 0 => format!("{workers} - {} COAL WAITING TO BE FETCHED", b.stored),
            Kind::CharcoalBurner => format!("{workers} - {} OF {KILN_WOOD} WOOD STACKED IN THE KILN", b.input),
            Kind::Carpenter => format!("{workers} - MAKING {} - {} WOOD TO WORK ON{held}", b.making.name(), b.input),
            Kind::Market if b.workers == 0 => "MARKET - NOBODY TO MIND THE STALLS".to_string(),
            Kind::Market => format!("{workers} - MINDING THE STALLS"),
            Kind::Dock if g.salmon_run() => format!("{workers} - THE SALMON ARE RUNNING"),
            Kind::Dock => {
                let (tx, ty) = b.pose.pier_tip();
                format!("{workers} - FISH IN ITS WATERS {:.0} OF {:.0}", g.fish_near(tx, ty), g.fish_most_near(tx, ty))
            }
            Kind::Woodcutter => workers,
            Kind::PowderMaker => format!("{workers} - {} SULPHUR TO WORK ON{held}", b.input),
            Kind::BombForge => format!("{workers} - {} IRON INGOTS TO WORK ON{held}", b.input),
            Kind::StoneCircle => format!("{workers} - {} CRYSTALS TO INFUSE{held}", b.input),
            Kind::CrystalMine => format!("{workers} - {} BARRELS OF BLACK POWDER TO BLAST WITH{held}", b.input),
            Kind::CannonMaker => format!("{workers} - {} OF {} IRON INGOTS FOR A CANNON{held}", b.input, CANNON_IRON),
            // (A wall says how many stairs lead up it: it is laid with none.)
            Kind::StoneWall => match index.and_then(|i| g.line_of(i)).and_then(|l| g.lines[l as usize].as_ref()).map(|l| l.stairs.len()) {
                Some(0) => "STONE WALL - NO WAY UP: SET WALL STAIRS ON IT".to_string(),
                Some(1) => "STONE WALL - 1 WAY UP BY STAIRS".to_string(),
                Some(n) => format!("STONE WALL - {n} WAYS UP BY STAIRS"),
                None => kind.name().to_string(),
            },
            Kind::Bridge | Kind::Gate | Kind::Moat | Kind::Stakes | Kind::PowderMine => kind.name().to_string(),
            Kind::Rampart => "WALL STAIRS - THE WAY UP ONTO THE WALL".to_string(),
            Kind::Tower if index.is_some_and(|i| g.crewed(i)) => format!("TOWER - ITS OWN CREW, {} OF {TOWER_ARCHERS}{held}", b.residents),
            Kind::Tower if index.is_some_and(|i| g.manned_by_soldiers(i)) => format!("TOWER - MANNED BY THE BOWMEN POSTED BY IT{held}"),
            Kind::Tower => format!("TOWER - {} OF {TOWER_ARCHERS} GUARDS UP{held}", g.npcs.iter().filter(|n| g.on_tower(n) == index).count().min(TOWER_ARCHERS)),
            // What it makes is whatever the garrisons are furthest short of now.
            Kind::Weaponsmith | Kind::Arrowsmith | Kind::Woodwright => match g.armament(kind) {
                Some(arms) => format!("{workers} - MAKING {} - {} WOOD TO WORK ON{held}", arms.name(), b.input),
                None => format!("{workers} - NOTHING WANTED - {} WOOD TO WORK ON{held}", b.input),
            },
            Kind::Leatherworker => format!("{workers} - {} LEATHER TO WORK ON{held}", b.input),
            Kind::Tannery => format!("{workers} - {} HIDES TO WORK ON{held}", b.input),
            Kind::Weaver => format!("{workers} - {} YARN TO WORK ON{held}", b.input),
            Kind::Spinner => format!("{workers} - {} WOOL OR HEMP TO WORK ON{held}", b.input),
            Kind::TileKiln => format!("{workers} - {} CLAY TO WORK ON{held}", b.input),
            Kind::MushroomFarm => format!("{workers} - {} WOOD TO GROW ON{held}", b.input),
            Kind::ClayPit => format!("{workers}{held}"),
            Kind::Ballista => {
                let at = g.soldiers.iter().filter(|s| s.visible() && g.ballista_at(s.x, s.y) == index).count();
                let by = if index.is_some_and(|i| g.crewed(i)) { "ITS OWN CREW" } else { "SOLDIERS" };
                format!("BALLISTA - {by}, {at} OF {BALLISTA_CREW} AT IT{held}")
            }
            Kind::CannonTower => {
                let at = g.soldiers.iter().filter(|s| s.visible() && b.pose.contains(s.x, s.y, 1.0)).count();
                let by = if index.is_some_and(|i| g.crewed(i)) { "ITS OWN CREW" } else { "SOLDIERS" };
                format!("CANNON TOWER - {by}, {at} OF {CANNON_CREW} AT IT{held}")
            }
            Kind::MageTower => {
                let at = g.soldiers.iter().filter(|s| s.visible() && b.pose.contains(s.x, s.y, 1.0)).count();
                let by = if index.is_some_and(|i| g.crewed(i)) { "ITS OWN MAGE" } else { "NO MAGE" };
                format!("MAGE TOWER - {by}, {at} OF {MAGE_CREW} AT IT{held}")
            }
            Kind::Stack => {
                let goods: Vec<String> = Cargo::ALL.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| format!("{} {}", c.shown(b.goods[c as usize]), c.name())).collect();
                format!("STACK - {}", goods.join(", "))
            }
            Kind::ThunderMortar => {
                let at = g.soldiers.iter().filter(|s| s.visible() && b.pose.contains(s.x, s.y, 1.0)).count();
                let by = if index.is_some_and(|i| g.crewed(i)) { "ITS OWN CREW" } else { "SOLDIERS" };
                format!("THUNDER MORTAR - {by}, {at} OF {MORTAR_CREW} AT IT{held}")
            }
            Kind::Armory | Kind::ArrowSupply | Kind::ExplosiveStorage => format!("{}{held}", kind.name()),
            Kind::FieldCamp => format!("KITCHEN TENT{held} - SUPPLIES FOR THE COMPANY CAMPED HERE"),
            Kind::WoodPile => format!("WOOD PILE{held} - FIREWOOD FOR THE CAMP"),
            // A tent in one of the homeless's tent cities, not a company's.
            Kind::Tent if index.is_some_and(|i| g.tent_cities.iter().any(|c| c.places.iter().any(|p| p.tent == Some(i)))) => "HOMELESS TENT".to_string(),
            Kind::Tent | Kind::CampFire => kind.name().to_string(),
            Kind::Garrison => format!("{} - {} OF {GARRISON_SIZE} SOLDIERS", kind.name(), b.residents),
            Kind::TownPlanner => format!("{workers} - BUILD AREA {}%", b.zone[0]),
            Kind::Mason => format!("{workers} - {} OF {MASON_HORSES} HORSES HERE, {} CARTS OUT", b.horses, b.carts_out),
            Kind::PavingYard => format!("PAVING YARD - {} STONE A DAY FOR STONE ROADS", b.road_stone),
            Kind::FireBrigade => format!("FIRE BRIGADE - ITS WATER CART IS {}", if b.cart_away { "OUT AT A FIRE" } else { "HOME, FOR ANY FIRE" }),
            // Those drilling there, and the garrisons that send them.
            Kind::TrainingGround => {
                let here = |i: u16| g.soldiers.iter().filter(|s| s.duty == crate::sim::war::Duty::Train && s.store == i).count();
                let sends = |i: u16| g.ground_of.iter().filter(|&&t| t == i).count();
                match index {
                    Some(i) if sends(i) > 0 => format!("TRAINING GROUND - {} OF {TRAIN_PLACES} DRILLING - FOR {} GARRISON{}", here(i), sends(i), if sends(i) == 1 { "" } else { "S" }),
                    _ => format!("TRAINING GROUND - NO GARRISON WITHIN A {TRAIN_WALK_SECS:.0} SECOND WALK"),
                }
            }
        }
    }

    /// The figures about a building, below its line: what it has made this
    /// year and last, and what it can be expected to make in a year; for a
    /// store, the room it adds and what the village holds.
    fn details(&self, b: &Building, index: Option<u16>) -> Vec<String> {
        let g = &self.game;
        if !b.built {
            return Vec::new();
        }
        if b.kind() == Kind::Market {
            let held: Vec<String> = Cargo::ALL.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| format!("{} {}", b.goods[c as usize], c.name())).collect();
            let stalls = if held.is_empty() { "NOTHING".to_string() } else { held.join(", ") };
            return vec![
                format!("ON THE STALLS: {stalls}"),
                format!("FEEDS THE HOUSES WITHIN {MARKET_REACH:.0} PX - HAULERS BRING UP TO {MARKET_FOOD} FOOD"),
            ];
        }
        if b.kind().is_store() {
            let main = [Cargo::Food, Cargo::Wood, Cargo::Grain, Cargo::Stone, Cargo::Coal, Cargo::Iron];
            let here: Vec<String> = main.iter().filter(|&&c| b.room(c as usize) > 0).map(|&c| format!("{}/{} {}", b.goods[c as usize], b.room(c as usize), c.name())).collect();
            let village: Vec<String> = main.iter().map(|&c| format!("{} {}", g.count(c), c.name())).collect();
            let named = |flow: Flow| Cargo::ALL.iter().filter(|&&c| b.flow[c as usize] == flow).map(|c| c.name()).collect::<Vec<_>>().join(", ");
            let (pulls, empties) = (named(Flow::Pull), named(Flow::Empty));
            let mut lines = vec![format!("HOLDS {}", here.join(", ")), format!("THE VILLAGE HOLDS {}", village.join(", "))];
            if b.kind().has_targets() {
                lines.push("CLICK TO SET WHAT IT TAKES AND HOW MUCH OF EACH".to_string());
                return lines;
            }
            if !pulls.is_empty() {
                lines.push(format!("GATHERS {pulls}"));
            }
            if !empties.is_empty() {
                lines.push(format!("SENDS AWAY {empties}"));
            }
            lines.push("CLICK TO SEE AND SET WHAT IT GATHERS AND SENDS AWAY".to_string());
            return lines;
        }
        let product = match b.kind() {
            Kind::Farm if b.sweep.as_ref().is_some_and(|s| s.crop >= CATTLE) => "MEAT AND HIDES",
            Kind::Farm => b.sweep.as_ref().map_or("CROPS", |s| FARM_NAMES[s.crop as usize]),
            Kind::Woodcutter => "WOOD",
            Kind::Forager => "FORAGE",
            Kind::Hunter => "MEAT",
            Kind::Dock => "FISH",
            kind => match crate::sim::npc::output_of(b) {
                Some(c) => c.name(),
                None if kind == Kind::Mill => "FLOUR",
                None => return Vec::new(),
            },
        };
        let mut line = format!("{product}: {} THIS YEAR, {} LAST YEAR", b.made[0], b.made[1]);
        if let Some(year) = index.and_then(|i| g.expected_year(b, i)) {
            line.push_str(&format!(" - ABOUT {year} A YEAR WITH A FULL CREW"));
        }
        vec![line]
    }

    /// Tints the ground a farm at (x, y) could reach by what it is worth:
    /// nothing where nothing grows, red for poor soil, yellow for middling,
    /// green for good, and a faint orange where another farm already reaches
    /// (faint, because neighbours can work such ground together). Forest is
    /// tinted thinly: good land, once the trees are cleared.
    /// The debug view's rings: the main reach of the building pointed at and
    /// of the one pinned, and the guard reach of every company on guard -
    /// round its post when out, round its garrison when at home.
    /// A wall's sides, as one is placed: toward the dead a white dot, 2 x 2,
    /// before each killing slit of its battlements (the owner, 2026-11-24;
    /// until then a white line along its inside edge, 2026-11-23); on its safe
    /// side a white bar at each way in - the foot of each stair up to its
    /// walkway, and each gatehouse's inner door.
    fn draw_wall_sides(&self, frame: &mut Frame, samples: &[crate::sim::wall::Sample], on: &[(f32, f32)], outside: f32, feet: &[(f32, f32, bool)], gates: impl Iterator<Item = Pose>) {
        use crate::sim::wall::{at_s, BATTLEMENT, MERLON};
        let half = WALL_WIDTH / 2.0;
        // (A dot `size` frame pixels square, centred on (x, y).)
        let mut dot = |x: f32, y: f32, size: i32| {
            let (fx, fy) = self.cam.to_frame(frame.w, frame.h, x, y);
            for k in 0..size * size {
                frame.blend(fx - size / 2 + k % size, fy - size / 2 + k / size, [255, 255, 255], 210);
            }
        };
        // (Along what stands of it, `on`.)
        let on = |s: f32| on.iter().any(|&(a, b)| s >= a && s <= b);
        // The slits: the middle of each gap between merlons, just outside
        // the outer face.
        let len = samples.last().map_or(0.0, |p| p.s);
        let mut s = MERLON as f32 + (BATTLEMENT - MERLON) as f32 / 2.0;
        while s <= len {
            if on(s) {
                let p = at_s(samples, s);
                let (nx, ny) = p.normal();
                let d = outside * (half + 1.5);
                dot(p.x + nx * d, p.y + ny * d, 2);
            }
            s += BATTLEMENT as f32;
        }
        // The foot of each stair (how far along and across, `Line::foot`):
        // a bar across a flight lying along the wall; along the wall
        // before a stair standing straight out from it.
        for &(st, d, flight) in feet.iter().filter(|f| on(f.0)) {
            let p = crate::sim::wall::at_s(samples, st);
            let (nx, ny) = p.normal();
            for k in -6..=6 {
                let u = k as f32 * 0.5;
                if flight {
                    // (From the foot in to the wall's face.)
                    let d = d.signum() * (half + 1.0 + (u + 3.0) / 6.0 * (STAIR_FOOT - 1.0));
                    dot(p.x + nx * d, p.y + ny * d, 1);
                } else {
                    dot(p.x + nx * d + p.tx * u, p.y + ny * d + p.ty * u, 1);
                }
            }
        }
        for pose in gates {
            for k in -12..=12 {
                let (x, y) = pose.world(k as f32 * 0.5, -(half + 6.0));
                dot(x, y, 1);
            }
        }
    }

    /// Can a wall or moat start here: on the map clear of its edge, on
    /// ground one can walk, not on a building (a wall's own pixels are fine)?
    fn wall_start_ok(&self, (x, y): (f32, f32)) -> bool {
        let w = &self.game.world;
        let (xi, yi, edge) = (x as i32, y as i32, 32);
        if xi < edge || yi < edge || xi >= w.size as i32 - edge || yi >= w.size as i32 - edge {
            return false;
        }
        let i = w.idx(xi as usize, yi as usize);
        let c = w.cover[i];
        use crate::world::{is_wall, passable, C_BUILDING, M_GATE, M_MOAT, M_TRENCH};
        passable(w.ground[i]) && (c < C_BUILDING || is_wall(c) || [M_TRENCH, M_MOAT, M_GATE].contains(&c))
    }

    fn draw_ranges(&self, frame: &mut Frame, hovered: Option<u16>) {
        for i in [hovered, self.pinned, self.held].into_iter().flatten() {
            let Some(b) = self.game.buildings.get(i as usize).and_then(|b| b.as_ref()) else { continue };
            if let Some(r) = self.reach(b.kind(), (b.pose.x, b.pose.y), Some(i)) {
                self.draw_ring(frame, (b.pose.x, b.pose.y), r, [120, 220, 250]);
            }
        }
        for c in self.game.companies.iter().filter(|c| c.order == Order::Guard) {
            let home = self.game.buildings.get(c.home as usize).and_then(|b| b.as_ref()).map(|b| (b.pose.x, b.pose.y));
            if let Some(at) = if c.out { Some(c.post) } else { home } {
                self.draw_ring(frame, at, GUARD_REACH, [250, 120, 100]);
            }
        }
    }

    /// How good a spot is for a hunter's lodge or a forager's hut: the share
    /// of the woods within WOODS_REACH that are under trees, where game and
    /// forage grow - a pixel others of its kind also work counted at its
    /// share of it - as a percentage of all of it woods and its own; and how
    /// many others' areas overlap it. None for any other kind.
    fn woods_yield(&self, kind: Kind, at: (f32, f32)) -> Option<(u32, usize)> {
        if !matches!(kind, Kind::Hunter | Kind::Forager) {
            return None;
        }
        let w = &self.game.world;
        let others: Vec<(f32, f32)> = self.game.buildings.iter().flatten().filter(|b| b.kind() == kind && (b.pose.x - at.0).hypot(b.pose.y - at.1) > 1.0).map(|b| (b.pose.x, b.pose.y)).collect();
        let near: Vec<(f32, f32)> = others.into_iter().filter(|o| (o.0 - at.0).hypot(o.1 - at.1) < 2.0 * WOODS_REACH).collect();
        let (mut all, mut got) = (0u32, 0.0f32);
        let step = 10;
        let r = WOODS_REACH as i32;
        for dy in (-r..=r).step_by(step) {
            for dx in (-r..=r).step_by(step) {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                all += 1;
                let (x, y) = (at.0 as i32 + dx, at.1 as i32 + dy);
                if x < 0 || y < 0 || x >= w.size as i32 || y >= w.size as i32 || w.canopy[w.idx(x as usize, y as usize)] == 0 {
                    continue;
                }
                let sharing = near.iter().filter(|o| (o.0 - x as f32).hypot(o.1 - y as f32) <= WOODS_REACH).count();
                got += 1.0 / (1 + sharing) as f32;
            }
        }
        Some(((got * 100.0 / all.max(1) as f32).round() as u32, near.len()))
    }

    /// A ring of the given radius round a world point.
    /// A hunter's, forager's or dock's area - the woods or water it works,
    /// within which others of its kind share what there is: its ring at
    /// `at` in gold, and the rings of the others of its kind in a paler
    /// tone, so overlaps show (the owner, 2026-11-20).
    fn draw_reaches(&self, kind: Kind, at: (f32, f32), frame: &mut Frame) {
        self.draw_kin(kind, Some(at), frame);
        let own = self.game.buildings.iter().enumerate().find_map(|(i, b)| b.as_ref().filter(|b| b.kind() == kind && b.pose.x == at.0 && b.pose.y == at.1).map(|b| (i as u16, b)));
        let (centre, i) = own.map_or((at, None), |(i, b)| (reach_centre(b), Some(i)));
        if let Some(r) = self.reach(kind, at, i) {
            self.draw_ring(frame, centre, r, art::pal::TRIM_LIGHT);
        }
    }

    /// How far a building of `kind` at `at` reaches - the woods a lodge
    /// works, a dock's water, a market's or store's round, a
    /// tower's bows, a ballista's bolts, a powder mine's blast, a garrison's guard, a farm's land
    /// (`i`: the farm itself, if it stands) - or None for a kind with no
    /// ring (a planner's is its build area: `draw_zones`).
    fn reach(&self, kind: Kind, at: (f32, f32), i: Option<u16>) -> Option<f32> {
        Some(match kind {
            Kind::Hunter | Kind::Forager => WOODS_REACH,
            Kind::Dock => DOCK_REACH,
            // (How far its bowmen shoot, and the ballista's bolts: the owner, 2026-11-23.)
            Kind::Tower => BOW_RANGE * TOWER_REACH,
            Kind::Ballista => BALLISTA_RANGE,
            Kind::CannonTower => CANNON_RANGE,
            Kind::MageTower => MAGE_RANGE,
            Kind::ThunderMortar => MORTAR_RANGE,
            // (Its blast, which sets off the mines within it too.)
            Kind::PowderMine => CANNON_BLAST,
            Kind::Market => MARKET_REACH,
            Kind::Farm => self.game.farm_land(at.0, at.1, i).1 as f32,
            // (A hauler's none: the owner, 2026-11-26.)
            Kind::TownHall | Kind::TownPlanner | Kind::Logistics => return None,
            k if crate::sim::war::is_garrison(k) => GUARD_REACH,
            k if k.is_store() => STORE_REACH,
            _ => return None,
        })
    }

    /// Every building of `kind`'s reach, sites too, in a paler tone -
    /// but the one at `except` (the owner, 2026-11-24: always seen while
    /// one is placed).
    fn draw_kin(&self, kind: Kind, except: Option<(f32, f32)>, frame: &mut Frame) {
        for (i, b) in self.game.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.kind() == kind && except.is_none_or(|at| (b.pose.x - at.0).hypot(b.pose.y - at.1) > 1.0)) else { continue };
            if let Some(r) = self.reach(kind, (b.pose.x, b.pose.y), Some(i as u16)) {
                self.draw_ring(frame, reach_centre(b), r, [200, 170, 120]);
            }
        }
    }

    /// Every planner's build area as a ring: the one pointed at or pinned
    /// (`planning`) and the one being placed (`placing`, at full size) in
    /// gold, the others paler - a town planner's once it stands, or as a
    /// site too while one is in hand (`sites`, the owner, 2026-11-24).
    fn draw_zones(&self, frame: &mut Frame, placing: Option<(f32, f32)>, planning: Option<u16>, sites: bool) {
        for (i, b) in self.game.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.kind() == Kind::TownPlanner && (b.built || sites)) else { continue };
            if b.zone[0] > 0 {
                self.draw_ring(frame, (b.pose.x, b.pose.y), b.plan_reach(), if planning == Some(i as u16) { art::pal::TRIM_LIGHT } else { [200, 170, 120] });
            }
        }
        if let Some(at) = placing {
            self.draw_ring(frame, at, PLAN_REACH, art::pal::TRIM_LIGHT);
        }
    }

    fn draw_ring(&self, frame: &mut Frame, (x, y): (f32, f32), r: f32, colour: [u8; 3]) {
        let steps = ((r * 7.0 / self.cam.zoom as f32) as i32).max(24);
        for k in 0..steps {
            let a = k as f32 / steps as f32 * std::f32::consts::TAU;
            let (fx, fy) = self.cam.to_frame(frame.w, frame.h, x + a.cos() * r, y + a.sin() * r);
            frame.blend(fx, fy, colour, 230);
        }
    }

    fn draw_aura(&self, x: f32, y: f32, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom as f32;
        let (others, radius) = self.game.farm_land(x, y, None);
        let reach2 = (radius * radius) as f32;
        let r = (radius as f32 / z).ceil() as i32;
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
                // Land nearer another farm's barn is that farm's.
                let shared = !owns(x, y, &others, wx, wy);
                let color = if shared {
                    [240, 150, 40]
                } else if fertility < 60 {
                    [226, 70, 60]
                } else if fertility < SOIL_GREEN {
                    [232, 204, 70]
                } else {
                    [110, 214, 100]
                };
                frame.blend(fx, fy, color, if shared { 60 } else { 120 });
            }
        }
    }

    /// While a clay pit is being placed (the owner, 2026-11-30): over the
    /// whole view, a dot every CLAY_DOTS pixels each way (on the map's own
    /// grid, so the dots do not crawl as the view moves) - green where the
    /// ground could take a building and there is water near enough for a
    /// pit whose middle is there (within CLAY_WATER of its nearest side, a
    /// sure margin: turned to the water, its far sides reach farther, so the
    /// ghost may be allowed a little past the last green dot), faint red on
    /// other land; nothing over water and mountains. How far the water is
    /// is worked out for the whole view at once, a frame pixel at a time,
    /// each taking the ground at its middle (two passes, 3 a step straight
    /// and 4 aslant: within a few percent of the true distance).
    fn draw_clay_ground(&self, frame: &mut Frame) {
        use crate::world::{can_build, is_bridge, is_water, C_BUILDING, G_MOUNTAIN};
        let w = &self.game.world;
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom.max(1);
        // (The pit's nearest side is 2.5 px from its middle, between the sheds.)
        let reach = CLAY_WATER + 2.5;
        // The view and a margin of the reach round it, in frame pixels.
        let m = (reach / z as f32).ceil() as i32 + 1;
        let (gw, gh) = (fw as i32 + 2 * m, fh as i32 + 2 * m);
        let at = |gx: i32, gy: i32| (gy * gw + gx) as usize;
        let mut far = vec![u16::MAX / 2; (gw * gh) as usize];
        // (A frame pixel's middle on the map, as `Camera::to_world` has it.)
        let (ox, oy) = self.cam.origin(fw, fh);
        let size = w.size as i32;
        for gy in 0..gh {
            let y = oy + (gy - m) * z + z / 2;
            if !(0..size).contains(&y) {
                continue;
            }
            let row = &w.ground[y as usize * w.size..(y as usize + 1) * w.size];
            for gx in 0..gw {
                let x = ox + (gx - m) * z + z / 2;
                if (0..size).contains(&x) && is_water(row[x as usize]) {
                    far[at(gx, gy)] = 0;
                }
            }
        }
        for gy in 0..gh {
            for gx in 0..gw {
                let mut d = far[at(gx, gy)];
                if gx > 0 {
                    d = d.min(far[at(gx - 1, gy)] + 3);
                }
                if gy > 0 {
                    d = d.min(far[at(gx, gy - 1)] + 3);
                    if gx > 0 {
                        d = d.min(far[at(gx - 1, gy - 1)] + 4);
                    }
                    if gx + 1 < gw {
                        d = d.min(far[at(gx + 1, gy - 1)] + 4);
                    }
                }
                far[at(gx, gy)] = d;
            }
        }
        for gy in (0..gh).rev() {
            for gx in (0..gw).rev() {
                let mut d = far[at(gx, gy)];
                if gx + 1 < gw {
                    d = d.min(far[at(gx + 1, gy)] + 3);
                }
                if gy + 1 < gh {
                    d = d.min(far[at(gx, gy + 1)] + 3);
                    if gx + 1 < gw {
                        d = d.min(far[at(gx + 1, gy + 1)] + 4);
                    }
                    if gx > 0 {
                        d = d.min(far[at(gx - 1, gy + 1)] + 4);
                    }
                }
                far[at(gx, gy)] = d;
            }
        }
        let step = CLAY_DOTS as i32;
        // (The first dot on the map's grid of them.)
        let (sx, sy) = ((-(ox / z)).rem_euclid(step), (-(oy / z)).rem_euclid(step));
        for fy in (sy..fh as i32).step_by(CLAY_DOTS) {
            for fx in (sx..fw as i32).step_by(CLAY_DOTS) {
                let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                if !w.inside(wx as i32, wy as i32) {
                    continue;
                }
                let i = w.idx(wx as usize, wy as usize);
                let g = w.ground[i];
                if is_water(g) || g == G_MOUNTAIN {
                    continue;
                }
                let near = far[at(fx + m, fy + m)] as f32 / 3.0 * z as f32 <= reach;
                if near && can_build(g) && w.cover[i] < C_BUILDING && !is_bridge(w.cover[i]) {
                    frame.blend(fx, fy, [110, 214, 100], 170);
                } else {
                    frame.blend(fx, fy, [226, 70, 60], 70);
                }
            }
        }
    }

    /// While a mine is being placed: every node in view that a mine of this
    /// kind could stand on, as a patch of rock (the owner, 2026-11-27: "not
    /// a perfect circle but something to indicate its status") - a jagged
    /// outline round it, the same for the node every time (by its place),
    /// faintly filled: green if free, amber with a mine site going up on
    /// it, red worked by a mine. The spot a mine can go is as it was, within
    /// NODE_REACH of the node; the outline wanders a little in and out of
    /// it. (Over a worked node, what its mine still dug for its age till
    /// 2026-11-29, when the owner took the mines' ageing out.)
    fn draw_nodes(&self, kind: Kind, frame: &mut Frame) {
        use std::f32::consts::TAU;
        // (So many corners to an outline, each up to NODE_RUGGED in or out,
        // and some drawn in by up to NODE_NOTCH more: crags, not a blob nor
        // a star.)
        const POINTS: usize = 13;
        const NODE_RUGGED: f32 = 0.14;
        const NODE_NOTCH: f32 = 0.3;
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom as f32;
        let r = (NODE_REACH / z).max(3.0);
        for &(x, y, ore) in &self.game.world.nodes {
            if Some(ore) != kind.vein() || !self.game.known(x, y) {
                continue;
            }
            let (cx, cy) = self.cam.to_frame(fw, fh, x, y);
            let reach = (r * (1.0 + NODE_RUGGED)).ceil() as i32 + 1;
            if cx < -reach || cy < -reach || cx > fw as i32 + reach || cy > fh as i32 + reach {
                continue;
            }
            let mine = self.game.buildings.iter().flatten().find(|b| b.kind() == kind && (b.pose.x - x).hypot(b.pose.y - y) < NODE_REACH);
            let colour = match mine {
                None => [110, 214, 100],
                Some(b) if !b.built => [236, 176, 60],
                Some(_) => [226, 70, 60],
            };
            // The outline's corners, each its own way out, and straight
            // edges between them: how far out the edge lies the way of a
            // pixel (where the ray that way meets it).
            let corner = |k: usize| {
                let a = k as f32 / POINTS as f32 * TAU;
                let cut = crate::rng::hash01(x as u32, y as u32, 0x0C7 + k as u32);
                let notch = if cut < 0.4 { 1.0 - NODE_NOTCH * cut / 0.4 } else { 1.0 };
                let d = r * notch * (1.0 - NODE_RUGGED + 2.0 * NODE_RUGGED * crate::rng::hash01(x as u32, y as u32, 0x0DE + k as u32));
                (a.cos() * d, a.sin() * d)
            };
            let corners: [(f32, f32); POINTS] = std::array::from_fn(corner);
            let edge = |dx: f32, dy: f32| {
                let k = (dy.atan2(dx).rem_euclid(TAU) / TAU * POINTS as f32) as usize % POINTS;
                let (a, b) = (corners[k], corners[(k + 1) % POINTS]);
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let l = dx.hypot(dy).max(0.01);
                (a.0 * ey - a.1 * ex) / ((dx / l) * ey - (dy / l) * ex)
            };
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (d, e) = (((dx * dx + dy * dy) as f32).sqrt(), edge(dx as f32, dy as f32));
                    if (d - e).abs() < 0.6 {
                        frame.blend(cx + dx, cy + dy, colour, 230);
                    } else if d < e {
                        frame.blend(cx + dx, cy + dy, colour, 45);
                    }
                }
            }
        }
    }

    /// The top bar's card shown: the people's while pointed at, else the one open.
    fn shown_card(&self) -> Option<TopCard> {
        if self.people_hover { Some(TopCard::People) } else { self.top_card }
    }

    /// A card of the top bar's (`TopCard`), in pictures, the words in their
    /// tips (the owner, 2026-11-29: "with icons as much as possible").
    fn top_card_of(&self, which: TopCard) -> card::Card {
        use crate::sim::remember::Loss;
        use card::{Mark, Row};
        let g = &self.game;
        let d = &g.daily;
        let mark = |m: Mark, figure: String, colour: [u8; 3], tip: String| (m, figure, colour, tip);
        // (Which way a figure went: an arrow up or down, or level.)
        let trend = |c: i64| -> &'static [&'static str] {
            match c.signum() {
                1 => &art::ARROW_UP,
                -1 => &art::ARROW_DOWN,
                _ => &LEVEL,
            }
        };
        let (title, rows) = match which {
            TopCard::People => {
                let census = g.census();
                let (adults, soldiers, workless) = (census.adults + g.soldiers.len(), g.soldiers.len(), g.workless());
                let line = |name: &str, n: usize, colour: [u8; 3]| Row::Pair(name.to_string(), n.to_string(), colour);
                let (_, free_beds) = g.housing();
                let mut rows = vec![
                    Row::Marks(vec![
                        mark(Mark::Pic(art::Pic::People), adults.to_string(), INK, format!("ADULTS {adults}, SOLDIERS AMONG THEM - {} PEOPLE IN ALL", g.people())),
                        mark(Mark::Child, census.children.to_string(), INK, format!("CHILDREN {}", census.children)),
                        mark(Mark::Good(Cargo::Swords), soldiers.to_string(), INK, format!("SOLDIERS {soldiers}")),
                    ]),
                    Row::Marks(vec![
                        mark(Mark::Glyph(trend(d.people_change as i64)), format!("{:+}", d.people_change), by_change(d.people_change as i64), format!("YESTERDAY {:+}", d.people_change)),
                        mark(Mark::Pic(art::Pic::Bed), free_beds.to_string(), if free_beds == 0 { WARN } else { INK }, format!("FREE BEDS {free_beds}")),
                    ]),
                    Row::Marks(vec![mark(Mark::Good(Cargo::Carts), g.arriving().to_string(), INK, format!("ON THEIR WAY HERE {}", g.arriving()))]),
                    // Who works, and who has nothing to do (the owner, 2026-12-03).
                    Row::Rule,
                    line("WORKING", census.adults - census.free - workless, INK),
                    line("EMPLOYED, NO WORK", workless, if workless > 0 { WARN } else { DIM }),
                    line("FREE HANDS", census.free, INK),
                    line("  BUILDING", census.building, DIM),
                    line("  HAULING", census.carrying, DIM),
                    line("  IDLE", census.free - census.building - census.carrying, DIM),
                ];
                // What the town has lost (the owner, 2026-11-26: "a way to
                // troubleshoot this as a player"), by cause, each tipped with
                // when the latest was.
                let lost = |c: Loss| match c {
                    Loss::Starved => g.starved,
                    Loss::Froze => g.frozen,
                    Loss::OldAge => g.died_old,
                    Loss::Killed => g.killed,
                    Loss::Fell => g.fallen,
                    Loss::MovedAway => g.moved_away,
                };
                let losses: Vec<card::MarkItem> = Loss::ALL
                    .into_iter()
                    .filter(|&c| lost(c) > 0)
                    .map(|c| {
                        let pic = match c {
                            Loss::Starved => Mark::Good(Cargo::Bread),
                            Loss::Froze => Mark::Good(Cargo::Coats),
                            Loss::OldAge => Mark::Pic(art::Pic::Bed),
                            Loss::Killed => Mark::Pic(art::Pic::Skull),
                            Loss::Fell => Mark::Good(Cargo::Swords),
                            Loss::MovedAway => Mark::Pic(art::Pic::Homeless),
                        };
                        let latest = g.losses.iter().rev().find(|l| l.cause == c).map_or(String::new(), |l| format!(" - THE LATEST {}", when(l.tick)));
                        mark(pic, lost(c).to_string(), if c == Loss::OldAge { DIM } else { WARN }, format!("{} {}{latest}", c.name(), lost(c)))
                    })
                    .collect();
                if !losses.is_empty() {
                    rows.push(Row::Rule);
                    rows.push(Row::Marks(losses));
                }
                // (Last, so that a click on it is found: `Session::frame`.)
                if !g.losses.is_empty() {
                    rows.push(Row::Line("CLICK: WHERE THE LATEST WAS LOST".to_string(), DIM));
                }
                ("PEOPLE", rows)
            }
            TopCard::Soldiers => {
                let (soldiers, bowmen) = g.under_arms();
                ("SOLDIERS", vec![Row::Marks(vec![
                    mark(Mark::Good(Cargo::Swords), soldiers.to_string(), INK, format!("SOLDIERS {soldiers}")),
                    mark(Mark::Good(Cargo::Bows), bowmen.to_string(), INK, format!("WITH BOWS {bowmen}")),
                ])])
            }
        };
        card::Card { title: title.to_string(), rows, cells: Vec::new(), per_row: 1, pinned: false, star: None, off: None, groups: Vec::new() }
    }

    /// The town screen, as a card (in pictures since 2026-11-23, each with
    /// its words in a tip): the people, the buttons that open the war panel and
    /// the work order, who does what, the houses, yesterday, and how the year
    /// looks.
    fn town_card(&self) -> card::Card {
        use card::{Mark, Row};
        let g = &self.game;
        let c = g.census();
        let job = |kind: Kind| c.by_job[kind as usize];
        // Everything edible counts as food here.
        let flow = &g.flow_yesterday;
        let eaten = Cargo::EDIBLE.iter().fold([0, 0], |t, &c| [t[0] + flow[c as usize][0], t[1] + flow[c as usize][1]]);
        let wood = flow[Cargo::Wood as usize];
        // How the year looks: people, and whether food and wood will last.
        let (came, died) = g.this_year();
        let food_days = g.food_outlook().days;
        let harvest_in = g.days_to_harvest();
        // Fuel in logs' worth, and what the houses burn through a winter.
        let fuel = g.wood + g.coal * COAL_HEAT;
        let roofs: u32 = g.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home()).map(|b| ROOF_FUEL[b.tier.clamp(1, 3) as usize - 1]).sum();
        let winter_fuel = roofs * SEASON_DAYS * HEAT_BY_SEASON[3] * HOUSE_HEAT_PERCENT / 10_000;
        let mark = |m: Mark, figure: String, colour: [u8; 3], tip: String| (m, figure, colour, tip);
        let warn_if = |n: u32| if n > 0 { WARN } else { INK };
        let idle = c.free - c.building - c.carrying;
        let tier = |t: u8| g.buildings.iter().flatten().filter(|b| b.built && b.kind().is_home() && b.tier == t).count();
        let (food, food_c) = change(eaten[0], eaten[1]);
        let (logs, logs_c) = change(wood[0], wood[1]);
        let (people, people_c) = change(came, died);
        let rows = vec![
            Row::Table(vec![
                mark(Mark::Pic(art::Pic::People), g.people().to_string(), INK, format!("PEOPLE {}, SOLDIERS {} AMONG THEM", g.people(), g.soldiers.len())),
                mark(Mark::Child, c.children.to_string(), INK, format!("CHILDREN {}", c.children)),
            ]),
            Row::Cap { locked: g.pop_locked, people: g.villagers() as u32, cap: g.pop_cap, typing: self.typing.as_ref().filter(|t| t.0 == CAP_TYPING).map(|t| t.2.clone()) },
            // (Neither pressed in: both panels can be open at once.)
            Row::Choice(["WAR", "WORK ORDER"], 2),
            Row::Rule,
            Row::Heading("WORK".to_string()),
            Row::Table(vec![
                mark(Mark::Pic(art::Pic::NoWork), c.free.to_string(), warn_if(c.free as u32), format!("FREE HANDS {} - WITH NO WORKPLACE OF THEIR OWN", c.free)),
                mark(Mark::Pic(art::Pic::Market), job(Kind::Market).to_string(), INK, format!("AT THE MARKET {}", job(Kind::Market))),
            ]),
            Row::Stack(vec![
                (c.building as u32, art::pal::TRIM, format!("BUILDING {}", c.building)),
                (c.carrying as u32, art::pal::WOOD_LIGHT, format!("CARRYING {}", c.carrying)),
                (idle as u32, WARN, format!("IDLE {idle}")),
            ]),
            Row::Rule,
            Row::Heading("HOUSES".to_string()),
            Row::Table(vec![
                mark(Mark::Roof(1), tier(1).to_string(), INK, format!("THATCH ROOFS {}", tier(1))),
                mark(Mark::Roof(2), tier(2).to_string(), INK, format!("SHINGLE ROOFS {}", tier(2))),
                mark(Mark::Roof(3), tier(3).to_string(), INK, format!("TILE ROOFS {}", tier(3))),
            ]),
            Row::Table(vec![
                mark(Mark::Good(Cargo::Clothes), g.undressed.to_string(), warn_if(g.undressed as u32), format!("NO COAT BY SPRING {}", g.undressed)),
                mark(Mark::Good(Cargo::Coats), g.uncoated.to_string(), INK, format!("NO WARM COAT BY SPRING {}", g.uncoated)),
            ]),
            Row::Rule,
            Row::Heading("YESTERDAY".to_string()),
            Row::Table(vec![
                mark(Mark::Good(Cargo::Food), food.clone(), food_c, format!("FOOD YESTERDAY {food}")),
                mark(Mark::Good(Cargo::Wood), logs.clone(), logs_c, format!("WOOD YESTERDAY {logs}")),
            ]),
            Row::Heading("THIS YEAR".to_string()),
            Row::Table(vec![
                mark(Mark::Pic(art::Pic::People), people.clone(), people_c, format!("PEOPLE THIS YEAR {people}")),
                mark(
                    Mark::Good(Cargo::Food),
                    food_days.map_or("OK".to_string(), |d| format!("{d}D")),
                    if food_days.is_some_and(|d| d < harvest_in) { WARN } else { GOOD },
                    food_days.map_or("FOOD LASTS: MORE MADE THAN EATEN".to_string(), |d| format!("FOOD LASTS {d} DAYS")),
                ),
                mark(
                    Mark::Good(Cargo::Grain),
                    if harvest_in == 0 { "NOW".to_string() } else { format!("{harvest_in}D") },
                    DIM,
                    if harvest_in == 0 { "HARVEST NOW".to_string() } else { format!("HARVEST IN {harvest_in} DAYS") },
                ),
            ]),
            Row::Table(vec![mark(Mark::Good(Cargo::Wood), format!("{fuel}/{winter_fuel}"), if fuel < winter_fuel { WARN } else { GOOD }, format!("FUEL {fuel} - WINTER NEEDS {winter_fuel}"))]),
        ];
        card::Card { title: "THE TOWN".to_string(), rows, cells: Vec::new(), per_row: 1, pinned: true, star: None, off: None, groups: Vec::new() }
    }

    /// Where the town screen is, if it is open: its box, and its card.
    /// Where a window opened from the left-hand buttons starts (the owner,
    /// 2026-11-28): they stand in a row from beside the buttons - the town
    /// screen, its work order, statistics, the war panel, the list of where
    /// a good is made - each right of those open before it. One dragged
    /// away takes no place in the row.
    fn left_x(&self, which: Left, fw: i32, fh: i32) -> i32 {
        let mut x = beside_side_buttons();
        if which > Left::Town && self.town_at.is_none() && let Some((_, _, w, ..)) = self.town_panel(fw, fh) {
            x += w + 2;
        }
        if which > Left::Orders && self.orders_at.is_none() && let Some(b) = self.orders_panel(fw, fh) {
            x = x.max(b.x + b.w + 2);
        }
        if which > Left::Stats && self.stats && self.game.hall.is_some() {
            x += self.stats_card().size().0 + 2;
        }
        x
    }

    /// How far down a card `w` wide at `x` may reach: to the minimap's top
    /// where it stands over it, to the build menu's tabs left of it (the
    /// owner, 2026-11-28: nothing opens over the minimap or the tabs) - and
    /// to a picked company's order menu above the minimap where it stands
    /// over that (2026-11-30).
    fn card_foot(&self, x: i32, w: i32, fw: i32, fh: i32) -> i32 {
        let (tabs, (mx, my, ..)) = self.bar(fw, fh);
        let foot = if x + w > mx { my - 2 } else { tabs.y - 4 };
        match self.corner_menu(fw, fh) {
            Some(m) if x < m.x + m.w && x + w > m.x => foot.min(m.y - 2),
            _ => foot,
        }
    }

    fn town_panel(&self, fw: i32, fh: i32) -> Option<(i32, i32, i32, i32, card::Card)> {
        if !self.people || self.game.hall.is_none() {
            return None;
        }
        let card = self.town_card();
        // (Room at the right for the X.)
        let (w, h) = card.size();
        let (x, y) = on_screen(self.town_at.unwrap_or((beside_side_buttons(), TOP_BAR + 2)), w, h, fw, fh);
        Some((x, y, w, h, card))
    }

    /// The town screen: who does what, the work order, how the year looks.
    /// The minimap: the whole map in a wooden frame, drawn again from the
    /// world every MINIMAP_TICKS - water, forest, worn roads, rock, grass,
    /// and over them the buildings, faint - and the screen's view on it as a
    /// pale box.
    fn draw_minimap(&self, frame: &mut Frame, (x, y, w, h): (i32, i32, i32, i32)) {

        let d = frame.detail as i32;
        let (fw, fh) = (w * d, h * d);
        let wld = &self.game.world;
        let tick = self.game.clock.tick;
        let mut cache = self.minimap.borrow_mut();
        if cache.1.len() != (fw * fh) as usize || tick.abs_diff(cache.0) >= MINIMAP_TICKS {
            let size = wld.size;
            let mut map: Vec<[u8; 3]> = (0..fw * fh)
                .map(|k| {
                    let (u, v) = (k % fw, k / fw);
                    let (wx, wy) = ((u as usize * size) / fw as usize, (v as usize * size) / fh as usize);
                    let i = wld.idx(wx.min(size - 1), wy.min(size - 1));
                    let (g, c) = (wld.ground[i], wld.cover[i]);
                    // As the library's map: bright, the forest dappled by its
                    // crowns, fields tan, water blue (since 2026-11-20).
                    let dapple = crate::rng::hash2((wx / 6) as u32, (wy / 6) as u32, 0x4D) & 3;
                    if crate::world::is_water(g) {
                        [70, 128, 186]
                    } else if wld.canopy[i] != 0 {
                        [[46, 96, 44], [58, 112, 50], [70, 124, 56], [52, 104, 48]][dapple as usize]
                    } else if crate::world::is_field(c) {
                        [196, 174, 104]
                    } else if wld.wear[i] >= WEAR_DIRT {
                        [158, 128, 88]
                    } else if matches!(g, crate::world::G_ROCK | crate::world::G_MOUNTAIN | crate::world::G_GRAVEL) {
                        [140, 136, 128]
                    } else {
                        [104, 150, 68]
                    }
                })
                .collect();
            // The buildings: each pixel of the map under one tinted toward a
            // roof's red by how much of it is built over (looked at every
            // MINIMAP_LOOK world pixels at most) - a lone house a faint dot,
            // the streets of the town a stronger pattern, never full.
            let cell = size as f32 / fw as f32;
            let mut under = vec![false; (fw * fh) as usize];
            for b in self.game.buildings.iter().flatten() {
                let r = b.pose.radius();
                let span = |a: f32, n: i32| (((a - r) / cell).max(0.0) as i32, (((a + r) / cell) as i32).min(n - 1));
                let ((u0, u1), (v0, v1)) = (span(b.pose.x, fw), span(b.pose.y, fh));
                for v in v0..=v1 {
                    for u in u0..=u1 {
                        under[(v * fw + u) as usize] = true;
                    }
                }
            }
            let n = (cell / MINIMAP_LOOK).ceil().max(1.0) as usize;
            for k in (0..under.len()).filter(|&k| under[k]) {
                let (u, v) = (k as i32 % fw, k as i32 / fw);
                let (x0, y0) = (u as f32 * cell, v as f32 * cell);
                let built = (0..n * n)
                    .filter(|s| {
                        let (wx, wy) = ((x0 + (s % n) as f32 * cell / n as f32) as usize, (y0 + (s / n) as f32 * cell / n as f32) as usize);
                        wld.cover[wld.idx(wx.min(size - 1), wy.min(size - 1))] >= crate::world::C_BUILDING
                    })
                    .count();
                if built > 0 {
                    let share = (built as f32 / (n * n) as f32 * MINIMAP_BUILT_FULL).min(1.0);
                    let strength = MINIMAP_BUILT.0 + (MINIMAP_BUILT.1 - MINIMAP_BUILT.0) * share;
                    map[k] = crate::render::palette::mix(map[k], MINIMAP_ROOF, strength);
                }
            }
            // Out of sight, dim; not explored, black.
            for (k, c) in map.iter_mut().enumerate() {
                let (wx, wy) = ((k as i32 % fw) as f32 * cell, (k as i32 / fw) as f32 * cell);
                if !self.game.known(wx, wy) {
                    *c = [0; 3];
                } else if !self.game.sees(wx, wy) && self.game.hall.is_some() {
                    *c = crate::render::fog::fogged(*c, 0);
                }
            }
            *cache = (tick, map.into_iter().map(|c| [c[0], c[1], c[2], 255]).collect());
        }
        frame.blit_fine(x * d, y * d, fw as usize, &cache.1);
        // The view: where the screen looks.
        let size = wld.size as f32;
        let (vw, vh) = (frame.w as f32 * self.view(), frame.h as f32 * self.view());
        let to = |wx: f32, wy: f32| (x + (wx / size * w as f32) as i32, y + (wy / size * h as f32) as i32);
        let (x0, y0) = to(self.cam.x - vw / 2.0, self.cam.y - vh / 2.0);
        let (x1, y1) = to(self.cam.x + vw / 2.0, self.cam.y + vh / 2.0);
        let (x0, y0, x1, y1) = (x0.clamp(x, x + w - 1), y0.clamp(y, y + h - 1), x1.clamp(x, x + w - 1), y1.clamp(y, y + h - 1));
        frame.outline(x0, y0, (x1 - x0).max(2), (y1 - y0).max(2), [240, 236, 220]);
        // Home: the town hall, a small gold ring round its spot (dark at its
        // rim, to stand out on the buildings), the town about it showing
        // through (since 2026-11-21; before, a house over the town's middle).
        if let Some(b) = self.game.hall.and_then(|h| self.game.buildings[h as usize].as_ref()) {
            let (cx, cy) = ((x * d) as f32 + b.pose.x / size * fw as f32, (y * d) as f32 + b.pose.y / size * fh as f32);
            let (r, reach) = (MINIMAP_HOME as f32, MINIMAP_HOME + 3);
            for v in -reach..=reach {
                for u in -reach..=reach {
                    let off = ((u * u + v * v) as f32).sqrt() - r;
                    let colour = if off.abs() <= 1.0 { art::pal::TRIM_LIGHT } else if (1.0..=2.5).contains(&off) { art::pal::EDGE } else { continue };
                    frame.paint_fine(cx as i32 + u, cy as i32 + v, [colour[0], colour[1], colour[2], 255]);
                }
            }
        }
        // The main army, each body of it, on a red plate.
        for &(sx, sy) in &self.game.sight.army {
            let ((px, py), size) = (to(sx, sy), art::TOP_ICON + 4);
            let (px, py) = ((px - size / 2).clamp(x, x + w - size), (py - size / 2).clamp(y, y + h - size));
            art::sign_plate(frame, px, py, size, LOSS);
            art::pic(frame, art::Pic::Skull, px + 2, py + 2);
        }
        // The summoner camps (danger-plan.md), known from the start: a
        // skull on a plate of the necromancers' green.
        for l in self.game.lairs.iter().filter(|l| l.summoner) {
            let ((px, py), size) = (to(l.at.0, l.at.1), art::TOP_ICON + 4);
            let (px, py) = ((px - size / 2).clamp(x, x + w - size), (py - size / 2).clamp(y, y + h - size));
            art::sign_plate(frame, px, py, size, [110, 210, 120]);
            art::pic(frame, art::Pic::Skull, px + 2, py + 2);
        }
        // Where a notice points while it is up: a ring closing on it.
        for (at, left) in self.notes.iter().filter(|n| n.warn).filter_map(|n| Some((n.at?, n.left?))) {
            let (px, py) = to(at.0, at.1);
            let r = 6 - (left * 8.0) as i32 % 5;
            let (px, py) = (px.clamp(x + r, x + w - 1 - r), py.clamp(y + r, y + h - 1 - r));
            frame.outline(px - r, py - r, 2 * r + 1, 2 * r + 1, [240, 64, 40]);
        }
        // On the war map, a skull where the next wave rises, kept inside it.
        if self.renderer.war_map {
            let half = art::TOP_ICON / 2;
            for (sx, sy) in self.game.next_wave_spots() {
                let (px, py) = to(sx, sy);
                art::pic(frame, art::Pic::Skull, (px - half).clamp(x, x + w - art::TOP_ICON), (py - half).clamp(y, y + h - art::TOP_ICON));
            }
        }
        // The library's frame round it, its brass corners over the map's edge.
        art::library_frame(frame, x - 4, y - 4, w + 8, h + 8, 3);
    }

    /// The statistics panel, as a card (in pictures since 2026-11-23): every
    /// good the town holds or makes, or has a minimum target of, a line each
    /// - its icon, what is in store, what was made each of the last six days
    /// and today so far, over the past year (`made_days`), and the player's
    /// minimum target (`Game::min_target`) - the words in a tip on hover.
    fn stats_card(&self) -> card::Card {
        let g = &self.game;
        let mut made = [([0u32; 7], 0u32); GOODS];
        for b in g.buildings.iter().flatten().filter(|b| b.built) {
            if let Some(c) = card::charted(b) {
                let m = &mut made[c as usize];
                let week = card::week_and_today(&b.made_days, g.clock.day(), b.made[0].saturating_sub(b.made_at_dawn));
                for (day, n) in m.0.iter_mut().zip(week) {
                    *day += n;
                }
                m.1 += b.made_days.iter().sum::<u32>();
            }
        }
        let mut rows = vec![card::Row::Find { text: self.find[0].clone(), on: self.finding == Some(0), w: card::tally_w() }, card::Row::Heading("STORE - 7 DAYS - PAST YEAR - MIN TARGET".to_string())];
        let typing = |c: Cargo| self.typing.as_ref().filter(|t| (t.0, t.1) == (TARGET_TYPING, c as u8)).map(|t| t.2.clone());
        rows.extend(
            Cargo::ALL
                .iter()
                .map(|&c| (c, g.count(c), made[c as usize], g.min_target[c as usize]))
                .filter(|&(_, have, (days, year), target)| have > 0 || year > 0 || target > 0 || days.iter().any(|&d| d > 0))
                .filter(|&(c, ..)| card::found(c.name(), &self.find[0]))
                .map(|(cargo, held, (days, year), target)| card::Row::Tally { cargo, held, days, year, target, typing: typing(cargo) }),
        );
        card::Card { title: "STATISTICS".to_string(), rows, cells: Vec::new(), per_row: 1, pinned: true, star: None, off: None, groups: Vec::new() }
    }

    /// The statistics while open: where, the card, and its scrollbar if it
    /// is taller than the room under it.
    fn stats_panel(&self, fw: i32, fh: i32) -> Option<(i32, i32, card::Card, Option<scroll::Bar>)> {
        if !self.stats || self.game.hall.is_none() {
            return None;
        }
        let card = self.stats_card();
        let (w, h) = card.size();
        let (x, y) = (self.left_x(Left::Stats, fw, fh).min((fw - w).max(0)), TOP_BAR + 2);
        let bar = card_bar(x, y, (w, h), self.card_foot(x, w, fw, fh), self.stats_first);
        Some((x, y, card, bar))
    }

    /// A spot on a good's minimum target field in the statistics, if they
    /// are open and show it unscrolled (the tests, the ui shots).
    pub(crate) fn target_spot(&self, cargo: Cargo, fw: i32, fh: i32) -> Option<(i32, i32)> {
        self.target_hit_spot(cargo, card::OrderHit::Field, fw, fh)
    }

    /// The same, on its -, field or +.
    fn target_hit_spot(&self, cargo: Cargo, hit: card::OrderHit, fw: i32, fh: i32) -> Option<(i32, i32)> {
        let (x, y, card, _) = self.stats_panel(fw, fh)?;
        let (w, h) = card.size();
        (y..y + h).flat_map(|my| (x..x + w).map(move |mx| (mx, my))).find(|&(mx, my)| card.target_at(x, y, mx, my) == Some((cargo, hit)))
    }

    fn draw_stats(&self, frame: &mut Frame) {
        let Some((x, y, card, bar)) = self.stats_panel(frame.w as i32, frame.h as i32) else { return };
        let (w, h) = card.size();
        // (A band of it, scrolled, in its frame, as a pinned card.)
        let band @ (_, _, _, bh) = (x, y, w, bar.map_or(h, |b| b.shown as i32));
        let cy = y - bar.map_or(0, |b| b.first as i32);
        frame.clipped(band, |frame| self.draw_card(frame, &card, x, cy, None));
        if let Some(bar) = bar {
            art::library_frame(frame, x, y, w, bh, 3);
            bar.draw(frame, self.stats_grab.is_some());
        }
        self.close_x(frame, x, y, w, Close::Stats);
        let over = (x..x + w).contains(&self.mouse.0) && (y..y + bh).contains(&self.mouse.1);
        if over && let Some(lines) = self.card_tip(&card, x, cy, self.mouse.0, self.mouse.1) {
            draw_tip(frame, self.mouse.0, self.mouse.1, &lines);
        }
    }

    fn draw_people(&self, frame: &mut Frame) {
        let Some((x, y, w, _, card)) = self.town_panel(frame.w as i32, frame.h as i32) else { return };
        self.draw_card(frame, &card, x, y, None);
        self.close_x(frame, x, y, w, Close::Town);
        if let Some(lines) = self.card_tip(&card, x, y, self.mouse.0, self.mouse.1) {
            draw_tip(frame, self.mouse.0, self.mouse.1, &lines);
        }
    }

    /// The work order's trades in the order their places are filled, each
    /// with its hands at work of the places there are and their colour.
    fn order_rows(&self) -> Vec<(String, String, [u8; 3])> {
        let g = &self.game;
        let c = g.census();
        g.order
            .iter()
            .enumerate()
            .map(|(i, &k)| {
                let (at, places) = (c.by_job[k as usize], c.places[k as usize]);
                (format!("{}. {}", i + 1, k.name()), format!("{at}/{places}"), if places == 0 { DIM } else if at < places { WARN } else { GOOD })
            })
            .collect()
    }

    /// Where the work order's panel is, if it is open: beside the town
    /// screen where there is room for both, else over it, where the town
    /// screen opens - or where it was dragged to. Its trades stand in as
    /// many columns as it takes to stay above the build menu.
    fn orders_panel(&self, fw: i32, fh: i32) -> Option<OrdersBox> {
        if !self.orders || self.game.hall.is_none() {
            return None;
        }
        let rows = self.order_rows();
        let n = rows.len().max(1) as i32;
        let col_w = rows.iter().map(|(l, v, _)| text_width(l) + 3 * CHAR_W + text_width(v)).max().unwrap_or(0) + 2 * (ARROW_B + 2) + 2;
        // Lines that fit between the top bar and `bottom`, less the heading;
        // the panel's width and height with them in as many columns as it takes.
        let laid = |bottom: i32| {
            let fit = ((bottom - TOP_BAR - 2 * PANEL_PAD) / LINE - ORDER_TOP).max(1);
            let cols = (n + fit - 1) / fit;
            let per = (n + cols - 1) / cols;
            // (Room at the right of the heading for the X.)
            let w = (cols * col_w + (cols - 1) * ORDER_GAP).max(text_width(ORDER_HEAD) + 14) + 2 * PANEL_PAD;
            (w, (per + ORDER_TOP) * LINE + 2 * PANEL_PAD - 3, per)
        };
        // Down to the build menu's tabs - or, where it would stand over the
        // minimap, to the minimap's top, in more columns (the owner,
        // 2026-11-28); with no room for that beside the town screen, as far
        // right as clears the minimap, over the town screen's right side.
        let (tabs, (mx, my, ..)) = self.bar(fw, fh);
        let (tall, short) = (laid(tabs.y - 4), laid(my - 4));
        let home = (beside_side_buttons(), TOP_BAR + 2);
        let (tx, ty) = self.town_panel(fw, fh).filter(|_| self.town_at.is_none()).map_or(home, |(tx, ty, ..)| (tx, ty));
        let bx = self.left_x(Left::Orders, fw, fh);
        let ((w, h, per), beside) = if bx + tall.0 <= mx {
            (tall, (bx, ty))
        } else if bx + short.0 <= fw {
            (short, (bx, ty))
        } else if tx + tall.0 <= mx {
            (tall, ((mx - 2 - tall.0).max(tx), ty))
        } else {
            (short, (tx, ty))
        };
        let (x, y) = on_screen(self.orders_at.unwrap_or(beside), w, h, fw, fh);
        Some(OrdersBox { x, y, w, h, per, col_w })
    }

    /// Each trade's up and down arrow on the work order's panel, top left,
    /// while it is open (for tests).
    pub fn work_order_arrows(&self, fw: i32, fh: i32) -> Vec<[(i32, i32); 2]> {
        self.orders_panel(fw, fh).map_or(Vec::new(), |b| (0..self.game.order.len() as i32).map(|i| b.arrows(i)).collect())
    }

    /// The arrow under the mouse on the work order's panel, if any (the top
    /// trade has no up arrow, the bottom one no down arrow).
    fn order_hit(&self, fw: i32, fh: i32, mx: i32, my: i32) -> Option<OrderAct> {
        let b = self.orders_panel(fw, fh)?;
        let order = &self.game.order;
        order.iter().enumerate().find_map(|(i, &k)| {
            let [up, down] = b.arrows(i as i32);
            let on = |(ax, ay): (i32, i32)| (ax..ax + ARROW_B).contains(&mx) && (ay..ay + ARROW_B).contains(&my);
            if i > 0 && on(up) {
                Some(OrderAct::Up(k))
            } else if i + 1 < order.len() && on(down) {
                Some(OrderAct::Down(k))
            } else {
                None
            }
        })
    }

    /// The work order's panel: each trade on a banded line with its hands
    /// at work of its places, and its up and down arrows at the right, lit
    /// under the mouse.
    fn draw_orders(&self, frame: &mut Frame) {
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        let Some(b) = self.orders_panel(fw, fh) else { return };
        art::panel_box(frame, b.x, b.y, b.w, b.h);
        text(frame, b.x + PANEL_PAD, b.y + PANEL_PAD, ORDER_HEAD, DIM);
        self.close_x(frame, b.x, b.y, b.w, Close::Orders);
        let over = self.order_hit(fw, fh, self.mouse.0, self.mouse.1);
        let n = self.game.order.len();
        for (i, ((label, value, colour), &k)) in self.order_rows().into_iter().zip(&self.game.order).enumerate() {
            let (tx, ty) = b.at(i as i32);
            let right = tx + b.col_w - 2 * (ARROW_B + 2) - 2;
            if i as i32 % b.per % 2 == 0 {
                frame.rect_blend(tx - 2, ty - 2, b.col_w + 4, LINE, [120, 92, 62], 40);
            }
            text(frame, tx, ty, &label, INK);
            text(frame, right - text_width(&value), ty, &value, colour);
            let [up, down] = b.arrows(i as i32);
            for ((ax, ay), shown, act, picture) in [(up, i > 0, OrderAct::Up(k), &art::ARROW_UP), (down, i + 1 < n, OrderAct::Down(k), &art::ARROW_DOWN)] {
                if !shown {
                    continue;
                }
                let lit = over == Some(act);
                if lit {
                    frame.rect_blend(ax, ay, ARROW_B, ARROW_B, art::pal::EDGE, 160);
                }
                art::glyph(frame, picture, ax + 1, ay + 2, if lit { art::pal::TRIM_LIGHT } else { INK });
            }
        }
    }

    /// The war panel's rows: each a label, its figure, a colour, and the
    /// clickable parts of the label (first character, length, what a click does).
    fn war_lines(&self) -> Vec<WarLine> {
        use card::Mark;
        let g = &self.game;
        let row = |l: &str, v: String, c| (l.to_string(), v, c, Vec::new(), Vec::new());
        // A line of marks, each a picture and its figure, their words in tips
        // (since 2026-11-23, `icon-cards-plan.md`; a line of words each before).
        let marks = |m: Vec<card::MarkItem>| (String::new(), String::new(), INK, Vec::new(), m);
        let warn_if = |n: usize| if n > 0 { WARN } else { DIM };
        let mut lines = vec![row("WAR", String::new(), DIM)];
        // Ours and theirs: soldiers, who can be spared, the dead on the map,
        // ours out and the companies out.
        let out = g.soldiers.iter().filter(|s| s.visible()).count();
        let companies_out = g.companies.iter().filter(|c| c.formed).count();
        lines.push(marks(vec![
            (Mark::Good(Cargo::Swords), g.soldiers.len().to_string(), INK, format!("SOLDIERS {}", g.soldiers.len())),
            (Mark::Pic(art::Pic::People), g.reserves().to_string(), INK, format!("WHO CAN BE SPARED {}", g.reserves())),
            (Mark::Glyph(&WAR_OUT), format!("{out}/{companies_out}"), DIM, format!("OURS OUT {out} - COMPANIES OUT {companies_out}")),
            (Mark::Pic(art::Pic::Skull), g.the_dead().to_string(), warn_if(g.the_dead()), format!("THE DEAD IN SIGHT {}", g.the_dead())),
        ]));
        // What is coming: the days to the next raid and the side it comes from.
        // (To its rising at dawn, as the wave timer: `raid_left`.)
        let (figure, tip) = match g.next_raid() {
            Some((d, side)) => {
                let left = raid_left(g, d);
                let when = if left >= 1.0 { format!("IN {} DAYS", left.ceil() as u32) } else if left > 0.0 { format!("IN {} HOURS", (left * 24.0).ceil() as u32) } else { "NOW".to_string() };
                (format!("{} - {}", wave_in(left).0, side_short(side)), format!("NEXT RAID: DAY {d} AT DAWN, FROM {side} - {when}"))
            }
            None => ("-".to_string(), "NO RAID TO COME".to_string()),
        };
        let raid = (Mark::Glyph(&WAR_HORN), figure, if g.the_dead() == 0 { DIM } else { WARN }, tip);
        lines.push(marks(vec![raid, (Mark::Pic(art::Pic::Skull), g.raids_sent.to_string(), DIM, format!("RAIDS SO FAR {}", g.raids_sent)), (Mark::Glyph(&art::CROSS), g.slain.to_string(), GOOD, format!("THE DEAD SLAIN {}", g.slain))]));
        // Under arms, each arm by its weapon.
        use crate::sim::war::Arm;
        let arms: Vec<card::MarkItem> = [(Arm::Sword, Mark::Good(Cargo::Swords)), (Arm::Bow, Mark::Good(Cargo::Bows)), (Arm::Militia, Mark::Good(Cargo::WoodSpears)), (Arm::Raider, Mark::Pic(art::Pic::Horse))]
            .into_iter()
            .map(|(a, m)| (a, m, g.soldiers.iter().filter(|s| s.arm == a).count()))
            .filter(|&(.., n)| n > 0)
            .map(|(a, m, n)| (m, n.to_string(), INK, format!("{n} {}", a.name())))
            .collect();
        if !arms.is_empty() {
            lines.push(marks(arms));
        }
        // What was lost: soldiers fallen, villagers killed, buildings burnt and smashed.
        lines.push(marks(vec![
            (Mark::Good(Cargo::Shields), g.fallen.to_string(), warn_if(g.fallen as usize), format!("SOLDIERS FALLEN {}", g.fallen)),
            (Mark::Pic(art::Pic::People), g.killed.to_string(), warn_if(g.killed as usize), format!("VILLAGERS KILLED {}", g.killed)),
            (Mark::Glyph(&WAR_FLAME), g.burnt.to_string(), warn_if(g.burnt as usize), format!("BUILDINGS BURNT {}", g.burnt)),
            (Mark::Glyph(&WAR_SMASHED), g.smashed.to_string(), warn_if(g.smashed as usize), format!("BUILDINGS SMASHED {}", g.smashed)),
        ]));
        let map = if self.renderer.war_map { "MAP: WAR (T)" } else { "MAP: DEFAULT (T)" };
        lines.push((map.to_string(), String::new(), INK, vec![(0, map.len(), WarAct::Map)], Vec::new()));
        // What the war map marks: wall breaches (a cross), garrisons short of
        // kit (a shield) or food (a bowl), towers low on arrows (an arrow).
        use crate::render::WarAlert;
        let alerts = crate::render::war_alerts(g);
        let count = |a: WarAlert| alerts.iter().filter(|x| x.2 == a).count();
        // (As the war map draws them.)
        let alert = |a: WarAlert, glyph: &'static [&'static str], what: &str| (Mark::Glyph(glyph), count(a).to_string(), warn_if(count(a)), format!("{what} {}", count(a)));
        lines.push(marks(vec![
            alert(WarAlert::Breach, &WAR_BREACH, "WALL BREACHES"),
            alert(WarAlert::NoKit, &WAR_NO_KIT, "GARRISONS SHORT OF KIT"),
            alert(WarAlert::NoFood, &WAR_NO_FOOD, "GARRISONS SHORT OF FOOD"),
            alert(WarAlert::LowArrows, &WAR_LOW_ARROWS, "TOWERS LOW ON ARROWS"),
        ]));
        let spawn = match g.spawn_point {
            Some((x, y)) => format!("{x:.0},{y:.0}"),
            None => "NONE".to_string(),
        };
        let mut line = "SPAWN POINT  ".to_string();
        let mut acts = vec![(line.len(), 3, WarAct::Spawn)];
        line.push_str("SET  ");
        if g.spawn_point.is_some() {
            acts.push((line.len(), 5, WarAct::SpawnClear));
            line.push_str("CLEAR");
        }
        lines.push((line, spawn, DIM, acts, Vec::new()));
        // Every company, a row each, COMPANY_PAGE to a page: a click on its
        // name finds it on the map and picks it out (its orders are given
        // from the menu that opens); rehire fills it back to its size;
        // disband lets its soldiers go.
        let pages = g.companies.len().div_ceil(COMPANY_PAGE).max(1);
        let page = self.war_page % pages;
        let mut line = if g.companies.is_empty() { "NO COMPANY YET - HIRE ONE IN A GARRISON".to_string() } else { "COMPANIES  ".to_string() };
        let mut acts = Vec::new();
        if pages > 1 {
            let more = format!("MORE {}/{pages}", page + 1);
            acts.push((line.len(), more.len(), WarAct::Page));
            line.push_str(&more);
        }
        lines.push((line, String::new(), INK, acts, Vec::new()));
        for c in g.companies.iter().skip(page * COMPANY_PAGE).take(COMPANY_PAGE) {
            let name = c.name();
            let colour = if self.picked.contains(&c.id) { GOOD } else { INK };
            let mut line = format!("{name}  ");
            let mut acts = vec![(0, name.len(), WarAct::Find(c.id))];
            // (Short, it takes recruits by itself: no REHIRE since 2026-11-24.)
            if c.short() {
                line.push_str("HIRING  ");
            }
            let disband = if self.disbanding == Some(c.id) { "DISBAND?" } else { "DISBAND" };
            acts.push((line.len(), disband.len(), WarAct::Disband(c.id)));
            line.push_str(disband);
            let state = match (c.formed, c.out) {
                (false, _) => "AT HOME",
                (true, false) => "TURNED OUT",
                _ => c.order.name(),
            };
            lines.push((line, format!("{}/{} {state}", c.members.len(), c.size), colour, acts, Vec::new()));
        }
        lines
    }

    /// Where the war panel's rows are drawn (inside its frame): at the right,
    /// under the top bar, or where it was dragged.
    fn war_panel(&self, fw: i32, fh: i32) -> Option<(i32, i32, i32, i32)> {
        if !self.war {
            return None;
        }
        let lines = self.war_lines();
        let w = lines.iter().map(|(l, v, _, _, m)| (text_width(l) + if v.is_empty() { 0 } else { 3 * CHAR_W + text_width(v) }).max(card::marks_w(m))).max().unwrap_or(0) + 8;
        let h = lines.len() as i32 * LINE + 3;
        let (x, y) = self.war_at.unwrap_or((self.left_x(Left::War, fw, fh) + PANEL_PAD, TOP_BAR + 2 + PANEL_PAD));
        // (Its frame, PANEL_PAD round the rows, stays on the screen.)
        let (x, y) = on_screen((x - PANEL_PAD, y - PANEL_PAD), w + 2 * PANEL_PAD, h + 2 * PANEL_PAD, fw, fh);
        Some((x + PANEL_PAD, y + PANEL_PAD, w, h))
    }

    /// Where the clickable word `label` is on the war panel, on a `fw` x
    /// `fh` screen (for tests driving it).
    pub fn war_button(&self, fw: i32, fh: i32, label: &str) -> Option<(i32, i32)> {
        let (x, y, ..) = self.war_panel(fw, fh)?;
        self.war_lines().iter().enumerate().find_map(|(row, (line, _, _, acts, _))| {
            let line = shown(line);
            acts.iter().find(|&&(at, len, _)| line[at..at + len].to_ascii_uppercase().starts_with(&label.to_ascii_uppercase())).map(|&(at, len, _)| (x + 3 + pen_as_is(&line[..at]) + width_as_is(&line[at..at + len]) / 2, y + 1 + row as i32 * LINE + LINE / 2))
        })
    }

    /// The clickable part of the war panel under the mouse, if any.
    fn war_hit(&self, fw: i32, fh: i32, mx: i32, my: i32) -> Option<WarAct> {
        let (x, y, w, h) = self.war_panel(fw, fh)?;
        if !(x..x + w).contains(&mx) || !(y..y + h).contains(&my) {
            return None;
        }
        let row = (my - y - 1).div_euclid(LINE);
        let lines = self.war_lines();
        let (line, _, _, acts, _) = lines.get(row as usize)?;
        let line = shown(line);
        let u = mx - x - 3;
        acts.iter().find(|&&(at, len, _)| {
            let start = pen_as_is(&line[..at]);
            (start - 1..start + width_as_is(&line[at..at + len]) + 1).contains(&u)
        }).map(|&(.., act)| act)
    }

    /// What a click on the war panel does.
    fn war_act(&mut self, act: WarAct) {
        if !matches!(act, WarAct::Disband(_)) {
            self.disbanding = None;
        }
        let result = match act {
            WarAct::Spawn => {
                self.tool = Tool::SpawnPoint;
                Ok(())
            }
            WarAct::SpawnClear => self.game.apply(Command::SpawnPoint(None)),
            WarAct::Find(c) => {
                // To where it stands, or to its garrison.
                let at = self.game.company(c).and_then(|co| if co.formed { Some(co.anchor) } else { self.game.buildings.get(co.home as usize)?.as_ref().map(|b| (b.pose.x, b.pose.y)) });
                if let Some((x, y)) = at {
                    (self.cam.x, self.cam.y) = (x, y);
                }
                (self.picked, self.menu) = (vec![c], None);
                Ok(())
            }
            WarAct::Disband(c) if self.disbanding == Some(c) => {
                self.disbanding = None;
                self.game.apply(Command::Disband(c))
            }
            WarAct::Disband(c) => {
                self.disbanding = Some(c);
                Ok(())
            }
            WarAct::Map => {
                self.renderer.war_map = !self.renderer.war_map;
                Ok(())
            }
            WarAct::Page => {
                self.war_page += 1;
                Ok(())
            }
        };
        if let Err(why) = result {
            self.say(why);
        }
    }

    /// The war panel: the town's soldiers and those who can be spared, the
    /// spawn point, and each garrison with its levy and orders - the parts
    /// that can be clicked lit up under the mouse.
    fn draw_war(&self, frame: &mut Frame, over: Option<WarAct>) {
        let Some((x, y, w, h)) = self.war_panel(frame.w as i32, frame.h as i32) else { return };
        let pad = PANEL_PAD - 3;
        art::panel_box(frame, x - pad, y - pad, w + 2 * pad, h + 2 * pad);
        self.close_x(frame, x - pad, y - pad, w + 2 * pad, Close::War);
        for (row, (line, value, colour, acts, marks)) in self.war_lines().iter().enumerate() {
            let ly = y + 2 + row as i32 * LINE;
            if !marks.is_empty() {
                card::draw_marks(frame, x + 3, ly - 1, marks);
                continue;
            }
            if !value.is_empty() && row % 2 == 1 {
                frame.rect_blend(x + 1, ly - 2, w - 2, LINE, [120, 92, 62], 40);
            }
            let line = shown(line);
            text(frame, x + w - 3 - text_width(value), ly, value, *colour);
            // The line in pieces - each where the pen stands after what is
            // before it - what can be clicked inked in a darker box, lit
            // under the mouse.
            let mut from = 0;
            let mut cuts: Vec<(usize, usize, Option<WarAct>)> = Vec::new();
            let mut sorted: Vec<_> = acts.to_vec();
            sorted.sort_by_key(|a| a.0);
            for &(at, len, act) in &sorted {
                if at > from {
                    cuts.push((from, at, None));
                }
                cuts.push((at, at + len, Some(act)));
                from = at + len;
            }
            if from < line.len() {
                cuts.push((from, line.len(), None));
            }
            for (a, b, act) in cuts {
                let px = x + 3 + pen_as_is(&line[..a]);
                match act {
                    Some(act) => {
                        let lit = over == Some(act);
                        frame.rect_blend(px - 1, ly - 2, width_as_is(&line[a..b]) + 2, LINE - 1, if lit { art::pal::TRIM } else { art::pal::WOOD_LIGHT }, if lit { 110 } else { 70 });
                        text_as_is(frame, px, ly, &line[a..b], if lit { art::pal::TRIM_LIGHT } else { INK });
                    }
                    None => text_as_is(frame, px, ly, &line[a..b], *colour),
                }
            }
        }
        if let Some(lines) = self.war_tip(frame.w as i32, frame.h as i32, self.mouse.0, self.mouse.1) {
            draw_tip(frame, self.mouse.0, self.mouse.1, &lines);
        }
    }

    /// The words for the war panel's mark under (mx, my), if any.
    fn war_tip(&self, fw: i32, fh: i32, mx: i32, my: i32) -> Option<Vec<String>> {
        let (x, y, w, h) = self.war_panel(fw, fh)?;
        if !(x..x + w).contains(&mx) || !(y..y + h).contains(&my) {
            return None;
        }
        let lines = self.war_lines();
        let (.., marks) = lines.get((my - y - 1).div_euclid(LINE) as usize)?;
        card::marks_tip(marks, mx - x - 3)
    }

    /// Flags on poles: each company's out at its post - red, the picked
    /// one's gold - the rally point of the garrison whose panel is open
    /// (blue), the spawn point as a larger white-and-blue banner, and a flag
    /// in hand at the cursor while one is being placed.
    fn draw_flags(&self, frame: &mut Frame, in_hand: Option<(f32, f32)>) {
        const BLUE: [u8; 3] = [60, 110, 220];
        let flag = |frame: &mut Frame, (x, y): (f32, f32), big: bool, cloth: [u8; 3]| {
            let at = self.cam.to_frame(frame.w, frame.h, x, y);
            let tall = if big { 9 } else { 6 };
            for dy in 0..tall {
                self.mark(frame, at, (0, -dy), [60, 46, 36], 256);
            }
            let (w, h) = if big { (5, 4) } else { (3, 3) };
            for dy in 0..h {
                for dx in 1..=w {
                    let colour = if big && (dx + dy) % 2 == 0 { [236, 236, 240] } else { cloth };
                    self.mark(frame, at, (dx, -tall + 1 + dy), colour, 256);
                }
            }
        };
        for c in self.game.companies.iter().filter(|c| c.formed && c.out) {
            flag(frame, c.post, false, if self.picked.contains(&c.id) { [240, 196, 70] } else { [196, 48, 40] });
        }
        // The way the picked companies are sent, stop by stop.
        let gap = 4.0 * self.view().max(1.0);
        for c in self.game.companies.iter().filter(|c| c.formed && (c.marching || c.sweeping) && self.picked.contains(&c.id)) {
            let mut from = c.anchor;
            for &to in std::iter::once(&c.post).chain(&c.stops) {
                let len = (to.0 - from.0).hypot(to.1 - from.1);
                for k in 0..(len / gap) as i32 {
                    let t = k as f32 * gap / len;
                    let at = self.cam.to_frame(frame.w, frame.h, from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
                    // (Whole, so it is drawn above the fog: `Frame::blend`.)
                    self.mark(frame, at, (0, 0), [250, 226, 120], 256);
                }
                from = to;
            }
            c.stops.iter().for_each(|&at| flag(frame, at, false, [240, 196, 70]));
        }
        // The picked company's reach (the owner, 2026-11-24: its engage
        // range on guard; then "the attack range and engage range of
        // bowmen, just to have all the information"): in gold the ground
        // it goes out over against the dead, in red how far its bowmen
        // shoot from where they stand (`Game::company_reach`; the order
        // menu says both in words, in the same colours).
        for reach in self.picked.iter().filter_map(|&id| self.game.company_reach(id)) {
            if let Some((at, r)) = reach.engages {
                self.draw_ring(frame, at, r, ENGAGE_RING);
            }
            if let Some((at, r)) = reach.shoots {
                self.draw_ring(frame, at, r, SHOOT_RING);
            }
        }
        let open = match self.tool {
            Tool::Rally(g) => Some(g),
            _ => self.pinned.or(self.held),
        };
        if let Some(at) = open.and_then(|g| self.game.buildings.get(g as usize)?.as_ref()?.rally) {
            flag(frame, at, false, BLUE);
        }
        if let Some(at) = self.game.spawn_point {
            flag(frame, at, true, BLUE);
        }
        if let Some(at) = in_hand {
            let cloth = if matches!(self.tool, Tool::Move(_)) { [240, 196, 70] } else { BLUE };
            flag(frame, at, self.tool == Tool::SpawnPoint, cloth);
        }
    }

    /// Tints the footprint green (fits) or red (does not), and marks the door side.
    /// The way the dead will walk to the town hall, from where they come,
    /// by the way-field they follow: a dotted red line, so the gaps a wall
    /// must close show. It moves when walls change their way.
    fn draw_dead_route(&self, frame: &mut Frame) {
        use crate::sim::nav::{DIRS, DIR_GOAL, DIR_NONE};
        let Some(far) = self.game.dead_far.as_ref() else { return };
        let c = CELL as i32;
        // (From every spot a raid in several bodies rises at.)
        for (sx, sy) in self.game.raid_starts() {
            let (mut cx, mut cy) = (sx as i32 / c, sy as i32 / c);
            for k in 0..20_000 {
                let d = far.dir_at(cx, cy);
                if d == DIR_GOAL || d == DIR_NONE {
                    break;
                }
                (cx, cy) = (cx + DIRS[d as usize].0, cy + DIRS[d as usize].1);
                if k % 3 == 0 {
                    let (fx, fy) = self.cam.to_frame(frame.w, frame.h, (cx * c + c / 2) as f32, (cy * c + c / 2) as f32);
                    frame.blend(fx, fy, [230, 60, 50], 220);
                }
            }
        }
    }

    /// A building's footprint as a light dashed outline, faintly filled,
    /// over whatever stands above it: a site still hidden under the trees.
    fn draw_outline(&self, pose: &Pose, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let r = ((pose.radius() + 2.0) / self.cam.zoom as f32).ceil() as i32 + 1;
        let (cx, cy) = self.cam.to_frame(fw, fh, pose.x, pose.y);
        if cx + r < 0 || cy + r < 0 || cx - r >= fw as i32 || cy - r >= fh as i32 {
            return;
        }
        if self.smooth_footprint(pose, frame, pose.radius() + 1.0, [240, 222, 170], 28, (220, true), |u, v| pose.parts().iter().any(|p| p.holds(u, v, 0.0))) {
            return;
        }
        let inside = |fx: i32, fy: i32| {
            let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
            pose.contains(wx, wy, 0.0)
        };
        for fy in cy - r..=cy + r {
            for fx in cx - r..=cx + r {
                if !inside(fx, fy) {
                    continue;
                }
                let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| !inside(fx + dx, fy + dy));
                if !edge {
                    frame.blend(fx, fy, [240, 222, 170], 28);
                } else if (fx + fy).rem_euclid(4) < 2 {
                    frame.blend(fx, fy, [240, 222, 170], 220);
                }
            }
        }
    }

    /// Painted, a footprint (`inside`, in its own u and v, no further than
    /// `reach` from its middle either way) handed to the
    /// window to draw smooth (`render::Smooth`): filled `fill` strong, its
    /// edge `edge` strong (none at 0), half a frame pixel thick, dashed or
    /// not as the frame's were. False when not painted: the caller draws it
    /// into the frame.
    fn smooth_footprint(&self, pose: &Pose, frame: &Frame, reach: f32, colour: [u8; 3], fill: u32, edge: (u32, bool), inside: impl Fn(f32, f32) -> bool) -> bool {
        if !self.renderer.painted {
            return false;
        }
        let (ox, oy) = self.cam.origin(frame.w, frame.h);
        let (z, m) = (self.cam.zoom as f32, if self.magnified { 2.0 } else { 1.0 });
        let at = |(u, v): (f32, f32)| {
            let (x, y) = pose.world(u, v);
            ((x - ox as f32) / z, (y - oy as f32) / z)
        };
        // (Off the frame: nothing.)
        let (cx, cy) = at((0.0, 0.0));
        let r = (reach + 2.0) / z;
        if cx + r < 0.0 || cy + r < 0.0 || cx - r > frame.w as f32 || cy - r > frame.h as f32 {
            return true;
        }
        let mut smooth = self.smooth.borrow_mut();
        let crate::render::Smooth { fills, edges } = &mut *smooth;
        // (Half a frame pixel apart: two screen pixels at the nearest view.)
        let step = 0.5 * z / m;
        crate::render::smooth_shape(
            reach,
            step,
            inside,
            |t| {
                let [a, b, c] = t.map(at);
                fills.push(([a.0, a.1, b.0, b.1, c.0, c.1], colour, fill));
            },
            |a, b| {
                let (a, b) = (at(a), at(b));
                // (Dashed: on for two frame pixels, off for two, along x + y.)
                if edge.0 > 0 && !(edge.1 && ((a.0 + b.0 + a.1 + b.1) / 2.0).floor().rem_euclid(4.0) >= 2.0) {
                    edges.push(([a.0, a.1, b.0, b.1], colour, edge.0, 0.5));
                }
            },
        );
        true
    }

    fn draw_ghost(&self, pose: &Pose, ok: bool, frame: &mut Frame) {
        self.draw_footprint(pose, ok, false, frame);
    }

    /// A building placed, a site or built, marked: all of it (a farm's
    /// silo and shed too; the owner, 2026-11-26: a farm being built was
    /// marked as its barn alone).
    fn draw_placed(&self, pose: &Pose, ok: bool, frame: &mut Frame) {
        self.draw_footprint(pose, ok, true, frame);
    }

    fn draw_footprint(&self, pose: &Pose, ok: bool, whole: bool, frame: &mut Frame) {
        let (fw, fh) = (frame.w, frame.h);
        let z = self.cam.zoom as f32;
        let color = if ok { [120, 220, 120] } else { [230, 80, 70] };
        let front = pose.front();
        let r = ((pose.radius() + 6.0) / z).ceil() as i32 + 1;
        let (cx, cy) = self.cam.to_frame(fw, fh, pose.x, pose.y);
        // (Painted: smooth, by the window - the door's stub too.)
        let parts = pose.parts();
        let held = |u: f32, v: f32| {
            let some = if pose.kind == Kind::Farm && !whole { &parts[..1] } else if pose.kind == Kind::Logistics { &parts[..2] } else { &parts[..] };
            some.iter().any(|p| p.holds(u, v, 0.0))
        };
        let smooth = self.smooth_footprint(pose, frame, pose.radius() + 1.0, color, 120, (0, false), held);
        if smooth && !matches!(pose.kind, Kind::FirePit | Kind::Bridge | Kind::PowderMine) && !pose.kind.is_yard() {
            let w = z.max(1.0);
            let stub = |u: f32, v: f32| u.abs() < w && v > front && v < front + 5.0 && !held(u, v);
            self.smooth_footprint(pose, frame, front + 6.0, [255, 240, 200], 170, (0, false), stub);
        }
        // (Not painted: a world pixel at a time, into the frame.)
        let r = if smooth { -1 } else { r };
        for fy in cy - r..=cy + r {
            for fx in cx - r..=cx + r {
                let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                // (A farm in hand shows its barn alone.)
                let inside = if pose.kind == Kind::Farm && !whole {
                    let (u, v) = pose.local(wx, wy);
                    pose.parts()[0].holds(u, v, 0.0)
                } else if pose.kind == Kind::Logistics {
                    // (Its cart yard is open ground: dotted, below.)
                    let (u, v) = pose.local(wx, wy);
                    pose.parts()[..2].iter().any(|p| p.holds(u, v, 0.0))
                } else {
                    pose.contains(wx, wy, 0.0)
                };
                if inside {
                    frame.blend(fx, fy, color, 120);
                } else {
                    // A short stub out of the front shows where the door will be.
                    let (u, v) = pose.local(wx, wy);
                    // (A fire pit and a powder mine are round: they have no
                    // front. A yard is open all round, walked into from any
                    // side - the owner, 2026-12-06: "remove the entrence from
                    // yard". Wall stairs keep theirs: the foot of their flight.)
                    if !matches!(pose.kind, Kind::FirePit | Kind::Bridge | Kind::PowderMine) && !pose.kind.is_yard() && u.abs() < z.max(1.0) && v > front && v < front + 5.0 {
                        frame.blend(fx, fy, [255, 240, 200], 170);
                    }
                }
            }
        }
        // An alehouse's drinking yard, before it and down its free side,
        // where the tables go - and a hauler's cart yard, where its carts
        // stand (the owner, 2026-12-06: "give a soft outline line the
        // alehouse has"): a green dotted area (red where it cannot go).
        if pose.kind.is_inn() || pose.kind == Kind::Logistics {
            let yard = |u: f32, v: f32| {
                if pose.kind == Kind::Logistics {
                    let p = pose.parts();
                    return p[2].holds(u, v, 0.0) && !p[..2].iter().any(|p| p.holds(u, v, 0.0));
                }
                let (x, y) = pose.world(u, v);
                pose.owns(x, y) && !pose.contains(x, y, 0.0)
            };
            let r = ((pose.reach_all() + 2.0) / z).ceil() as i32 + 1;
            let dot = if ok { [110, 230, 110] } else { color };
            let edge = z.max(1.0);
            for fy in cy - r..=cy + r {
                for fx in cx - r..=cx + r {
                    let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                    let (u, v) = pose.local(wx, wy);
                    if !yard(u, v) {
                        continue;
                    }
                    let rim = !yard(u - edge, v) || !yard(u + edge, v) || !yard(u, v - edge) || !yard(u, v + edge);
                    if rim && (fx + fy).rem_euclid(3) == 0 {
                        frame.blend(fx, fy, dot, 220);
                    } else if !rim {
                        frame.blend(fx, fy, dot, 35);
                    }
                }
            }
        }
        // An animal farm's pen comes with it (owner, 2026-11-22): its fence,
        // open at the gate in its side, and within it, and the lane along
        // the shed to the gate, faintly - the ground kept clear.
        if let Some(p) = pose.pen_box() {
            let r = ((pose.reach_all() + 2.0) / z).ceil() as i32 + 1;
            let w = 0.5 * z.max(1.0);
            for fy in cy - r..=cy + r {
                for fx in cx - r..=cx + r {
                    let (wx, wy) = self.cam.to_world(fw, fh, fx, fy);
                    if pose.contains(wx, wy, 0.0) {
                        continue;
                    }
                    let (u, v) = pose.local(wx, wy);
                    let gate = u < p.u.0 + w && v > p.gate.0 && v < p.gate.1;
                    if p.holds(u, v, w) && !p.holds(u, v, -w) && !gate {
                        frame.blend(fx, fy, color, 170);
                    } else if p.holds(u, v, 0.0) || p.lane(u, v) {
                        frame.blend(fx, fy, color, 30);
                    }
                }
            }
        }
    }

    /// A note under the top bar, below the mouse: a table of goods, each with
    /// its icon, how much the village has (AVAILABLE), how that changed
    /// yesterday (green up, red down), and what is made and used a day over
    /// the last few days, with an arrow for which way each goes
    /// (`Game::flow_per_day`; owner, 2026-11-21). The food's ends in a
    /// TOTAL row, no icon, each column summed; no other text but the hint
    /// (the owner, 2026-11-30).
    fn draw_goods_table(&self, frame: &mut Frame, goods: &[Cargo]) {
        let g = &self.game;
        // AVAILABLE is the count (`Game::count`): all the town has of a
        // good that no user has taken - in the stores, waiting where it
        // was made, on its way in someone's hands. YESTERDAY is how that
        // figure changed. (No cargo: the TOTAL row.)
        type FlowRow = (Option<Cargo>, u32, i64, (f32, i8), (f32, i8));
        let mut rows: Vec<FlowRow> = goods.iter().map(|&c| {
            // (Arrows by the arrow: `Cargo::shown`.)
            let (k, per) = (c.shown(1), c.shown(1) as f32);
            let scaled = |(v, trend): (f32, i8)| (v * per, trend);
            (Some(c), c.shown(g.count(c)), g.changed_yesterday(c) as i64 * k as i64, scaled(g.flow_per_day(c, 0)), scaled(g.flow_per_day(c, 1)))
        }).collect();
        if goods == Cargo::EDIBLE.as_slice() {
            let total = rows.iter().fold((None, 0, 0, (0.0, 0), (0.0, 0)), |t: FlowRow, r| (None, t.1 + r.1, t.2 + r.2, (t.3.0 + r.3.0, 0), (t.4.0 + r.4.0, 0)));
            rows.push(total);
        }
        let name = |c: Option<Cargo>| c.map_or("TOTAL", Cargo::name);
        let heads = ["AVAILABLE", "YESTERDAY", "PRODUCTION", "CONSUMPTION"];
        let change = |d: i64| if d > 0 { (format!("+{d}"), GOOD) } else if d < 0 { (d.to_string(), WARN) } else { ("0".to_string(), DIM) };
        let rate = |v: f32| if v >= 10.0 || v == 0.0 { format!("{}", v.round() as u32) } else { format!("{v:.1}") };
        // (Each rate with room for its arrow beside it.)
        const ARROW: i32 = 7;
        let name_w = rows.iter().map(|r| text_width(name(r.0))).max().unwrap_or(0);
        let have_w = rows.iter().map(|r| text_width(&r.1.to_string())).chain([text_width(heads[0])]).max().unwrap_or(0);
        let change_w = rows.iter().map(|r| text_width(&change(r.2).0)).chain([text_width(heads[1])]).max().unwrap_or(0);
        let made_w = rows.iter().map(|r| text_width(&rate(r.3.0)) + ARROW).chain([text_width(heads[2])]).max().unwrap_or(0);
        let used_w = rows.iter().map(|r| text_width(&rate(r.4.0)) + ARROW).chain([text_width(heads[3])]).max().unwrap_or(0);

        let gap = 2 * CHAR_W;
        // Columns: icon, name, available, change, production, consumption
        // (each to the right). Too many rows for the screen: two such
        // columns side by side.
        // (The top bar's icons and a line a row: the owner, 2026-11-29 -
        // 16 px icons and 18 px rows till then.)
        let name_x = art::TOP_ICON + 3;
        let have_x = name_x + name_w + gap;
        let change_x = have_x + have_w + gap;
        let made_x = change_x + change_w + gap;
        let used_x = made_x + made_w + gap;
        let col_w = used_x + used_w;
        let row_h = LINE + 1;
        let ty = TOP_BAR + 3;
        // (Above it all, the store its goods are kept in and how full.)
        let fill = store_fill(g, goods);
        let fill_h = if fill.is_some() { art::BUILDING_ICON + 2 } else { 0 };
        let height = |per: usize| fill_h + LINE + per as i32 * row_h + 2 * NOTE_PAD - 2 + LINE;
        let cols = if ty + height(rows.len()) > frame.h as i32 - 2 { 2 } else { 1 };
        let per = rows.len().div_ceil(cols);
        // (Room on the right too for the frame, thicker than the pad.)
        let w = cols as i32 * col_w + (cols as i32 - 1) * gap + 2 * NOTE_PAD + 3;
        let hint = "CLICK: WHERE IT IS MADE";
        let w = w.max(text_width(hint) + 2 * NOTE_PAD + 3).max(store_fill_w(fill) + 2 * NOTE_PAD + 3);
        let h = height(per);
        let fw = frame.w as i32;
        // (Clear of the side buttons, drawn over it otherwise.)
        let tx = (self.mouse.0 - w / 2).clamp(beside_side_buttons(), (fw - w - 1).max(beside_side_buttons()));
        art::note_box(frame, tx, ty, w, h);
        let (left, y0) = (tx + NOTE_PAD, ty + NOTE_PAD + fill_h);
        if let Some(fill) = fill {
            draw_store_fill(frame, left, ty + NOTE_PAD, fill);
        }
        for c in 0..cols as i32 {
            let x0 = left + c * (col_w + gap);
            for (h, (x, w)) in heads.iter().zip([(have_x, have_w), (change_x, change_w), (made_x, made_w), (used_x, used_w)]) {
                text(frame, x0 + x + w - text_width(h), y0, h, DIM);
            }
        }
        for (k, (cargo, have, d, made, used)) in rows.iter().enumerate() {
            let x0 = left + (k / per) as i32 * (col_w + gap);
            let y = y0 + LINE + (k % per) as i32 * row_h;
            let ty = y + (art::TOP_ICON - CHAR_H) / 2;
            let held = if *have == 0 { DIM } else { INK };
            if let Some(c) = cargo {
                art::goods_icon_small(frame, *c as usize, x0, y);
            }
            text(frame, x0 + name_x, ty, name(*cargo), held);
            let have = have.to_string();
            text(frame, x0 + have_x + have_w - text_width(&have), ty, &have, held);
            let (c, colour) = change(*d);
            text(frame, x0 + change_x + change_w - text_width(&c), ty, &c, colour);
            // Made and used a day, each with its arrow: more made is good,
            // more used is not.
            for ((v, trend), right, up_good) in [(*made, made_x + made_w, true), (*used, used_x + used_w, false)] {
                let r = rate(v);
                text(frame, x0 + right - ARROW - text_width(&r), ty, &r, if v == 0.0 { DIM } else { INK });
                if trend != 0 {
                    let colour = if (trend > 0) == up_good { GOOD } else { WARN };
                    draw_trend(frame, x0 + right - 5, ty + (CHAR_H - 4) / 2, trend > 0, colour);
                }
            }
        }
        text(frame, left, y0 + LINE + per as i32 * row_h, hint, DIM);
    }

    /// The buildings that make these goods, those that made most this year
    /// first: a panel under the top bar figure clicked, each row the
    /// building's picture and name as in the build menu (the owner,
    /// 2026-11-29); a row clicked shows that building.
    fn draw_detail(&self, frame: &mut Frame) {
        let Some(goods) = self.detail.as_ref() else { return };
        let g = &self.game;
        // (The kitchen gardens together, as one row; nothing that made none.)
        let mut gardens = (0u32, 0u32);
        let mut rows: Vec<(u16, Kind, String, u32)> = g
            .buildings
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let b = b.as_ref().filter(|b| b.built)?;
                let makes = makes(g, b);
                if !makes.iter().any(|c| goods.contains(c)) {
                    return None;
                }
                if b.kind().is_home() {
                    gardens = (gardens.0 + 1, gardens.1 + b.made[0]);
                    return None;
                }
                (b.made[0] > 0).then(|| (i as u16, b.kind(), b.kind().name().to_string(), b.made[0]))
            })
            .collect();
        if gardens.1 > 0 {
            rows.push((crate::sim::building::NONE, Kind::House, format!("KITCHEN GARDENS OF {} HOUSES", gardens.0), gardens.1));
        }
        rows.sort_by_key(|r| std::cmp::Reverse(r.3));
        let total: u32 = rows.iter().map(|r| r.3).sum();
        // (A group by its name: the arms and the other goods said FOOD.)
        let (title, is) = match goods.first() {
            _ if goods == Cargo::EDIBLE.as_slice() => ("FOOD", "IS"),
            Some(&c) if goods.len() == 1 => (c.name(), "IS"),
            Some(&c) if c == TOP_ARMS[0] => ("ARMS", "ARE"),
            Some(&c) if c == TOP_OTHERS[0] => ("GOODS", "ARE"),
            _ => ("ARROWS", "ARE"),
        };
        let head = format!("WHERE THE {title} {is} MADE - {total} THIS YEAR");
        let shown: Vec<&(u16, Kind, String, u32)> = rows.iter().take(14).collect();
        // (Each row: the picture, the name, and after it how much and where.)
        let lines: Vec<(usize, &str, String)> = shown.iter().map(|(i, kind, name, made)| {
            let pic = menu_picture(Tool::Build(*kind));
            let Some(b) = g.buildings.get(*i as usize).and_then(|b| b.as_ref()) else { return (pic, name.as_str(), format!("{made}")) };
            let (cx, cy) = g.centre();
            let (dx, dy) = (b.pose.x - cx, b.pose.y - cy);
            let d = dx.hypot(dy);
            let way = if d < 60.0 { "IN THE MIDDLE".to_string() } else {
                let ns = if dy < -d * 0.38 { "NORTH" } else if dy > d * 0.38 { "SOUTH" } else { "" };
                let ew = if dx > d * 0.38 { "EAST" } else if dx < -d * 0.38 { "WEST" } else { "" };
                let dash = if !ns.is_empty() && !ew.is_empty() { "-" } else { "" };
                format!("{:.0} PX {ns}{dash}{ew}", d)
            };
            (pic, name.as_str(), format!("{made} - {way}"))
        }).collect();
        // (A row as high as a build menu button's picture, the name where the build menu has it.)
        let (row_h, name_x) = (art::BUILDING_ICON + 2, 17);
        let row_w = |(_, name, rest): &(usize, &str, String)| name_x + text_width(name) + 2 * CHAR_W + text_width(rest);
        let foot = if rows.is_empty() { "NOTHING MAKES IT YET" } else { "" };
        // (Under the heading, the store its goods are kept in and how full.)
        let fill = store_fill(g, goods);
        let fill_h = if fill.is_some() { row_h } else { 0 };
        let w = lines.iter().map(row_w).chain([text_width(foot), text_width(&head) + 24, store_fill_w(fill)]).max().unwrap_or(0) + 2 * NOTE_PAD + 3;
        let h = if foot.is_empty() { LINE } else { 2 * LINE } + fill_h + lines.len() as i32 * row_h + 2 * NOTE_PAD;
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        let x = (self.detail_x.get() - 4).clamp(beside_side_buttons(), (fw - w - 1).max(beside_side_buttons()));
        let (x, y) = on_screen((x, TOP_BAR + 1), w, h, fw, fh);
        art::note_box(frame, x, y, w, h);
        text(frame, x + NOTE_PAD, y + NOTE_PAD, &head, INK);
        self.close_x(frame, x, y, w, Close::Detail);
        if let Some(fill) = fill {
            draw_store_fill(frame, x + NOTE_PAD, y + NOTE_PAD + LINE, fill);
        }
        let mut hits = Vec::new();
        for (k, (pic, name, rest)) in lines.iter().enumerate() {
            let ly = y + NOTE_PAD + LINE + fill_h + k as i32 * row_h;
            let over = (x..x + w).contains(&self.mouse.0) && (ly..ly + row_h).contains(&self.mouse.1);
            let (lx, ty) = (x + NOTE_PAD, ly + (row_h - CHAR_H) / 2);
            art::building_icon(frame, *pic, lx, ly + 1);
            text(frame, lx + name_x, ty, name, if over { GOOD } else { INK });
            text(frame, lx + name_x + text_width(name) + 2 * CHAR_W, ty, rest, if over { GOOD } else { DIM });
            hits.push((x, ly, w, row_h, shown[k].0));
        }
        text(frame, x + NOTE_PAD, y + NOTE_PAD + LINE + fill_h + lines.len() as i32 * row_h + (LINE - CHAR_H) / 2, foot, DIM);
        *self.detail_rows.borrow_mut() = hits;
    }

    fn draw_hud(&self, frame: &mut Frame, rows: &[Vec<(&str, Button)>; 2], layouts: [&Layout; 2], hover: Option<(usize, usize)>, speed_hover: Option<i32>) -> TopTips {
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        let g = &self.game;
        // The top bar: plaques sized to what they hold, the world between
        // them - the people at the left, then the stores, and
        // at the right the date with pause and the speeds.
        let census = g.census();
        // (Each figure green if it rose yesterday, red if it fell.)
        let d = &g.daily;
        // The first four open a card of their own on a click, not on hover
        // (the owner, 2026-11-29: `TopCard`) - the available workers the
        // work order; the people's on hover since 2026-12-10. (The grown-ups, the soldiers among them: one who joins
        // the army is not lost - the owner, 2026-11-26; the children in the
        // card alone since 2026-12-03.)
        let mut people = vec![(TopPic::Pic(art::Pic::People), (census.adults + g.soldiers.len()).to_string(), by_change(d.adults_change as i64), Tip::Card(TopCard::People))];
        people.push((TopPic::Pic(art::Pic::NoWork), census.free.to_string(), if census.free > 0 { INK } else { DIM }, Tip::Click));
        if g.homeless() > 0 {
            people.push((TopPic::Pic(art::Pic::Homeless), g.homeless().to_string(), WARN, Tip::Lines(vec![format!("HOMELESS {} - THEY NEED HOUSES", g.homeless())])));
        }
        let (soldiers, _) = g.under_arms();
        if soldiers > 0 {
            people.push((TopPic::Good(Cargo::Swords as usize), soldiers.to_string(), INK, Tip::Card(TopCard::Soldiers)));
        }
        if g.the_dead() > 0 {
            let groups = g.dead_groups().len();
            let line = if groups == 1 { "CLICK TO GO TO THEM".to_string() } else { format!("IN {groups} GROUPS - CLICK TO GO TO EACH IN TURN, THE BIGGEST FIRST") };
            people.push((TopPic::Pic(art::Pic::Skull), g.the_dead().to_string(), WARN, Tip::Lines(vec![format!("THE DEAD IN SIGHT {}", g.the_dead()), line])));
        }
        // The necromancers, while one is on the map (the owner, 2026-11-25:
        // "some icon to indicate a summoner exists, and the amount").
        let necros: Vec<(f32, f32)> = g.dead_seen().filter(|s| s.kind == crate::sim::dead::DeadKind::Necromancer).map(|s| (s.x, s.y)).collect();
        if !necros.is_empty() {
            let hall = g.hall.and_then(|h| g.buildings[h as usize].as_ref()).map_or((0.0, 0.0), |b| (b.pose.x, b.pose.y));
            let nearest = necros.iter().map(|p| (p.0 - hall.0).hypot(p.1 - hall.1)).fold(f32::MAX, f32::min);
            let lines = vec![
                format!("NECROMANCERS IN SIGHT {}", necros.len()),
                "EACH RAISES THE FALLEN AS SKELETONS, AT THE MAP'S EDGE".to_string(),
                format!("THE NEAREST {nearest:.0} PX FROM THE TOWN HALL - CLICK TO GO TO EACH IN TURN"),
            ];
            people.push((TopPic::Pic(art::Pic::Necromancer), necros.len().to_string(), LOSS, Tip::Lines(lines)));
        }
        // The stores: all the food as one figure; the other goods and the
        // arms (that order since 2026-12-02, the owner's), each group as its
        // icon and total - pointing at one lists all its goods; then the
        // basics (TOP_BASICS), always. (The groups before the basics, so a
        // narrow screen never cuts them off.) A figure turns amber when the
        // store for it is nearly full; a group shows its goods' total, amber
        // when one of them is.
        let mut goods = Vec::new();
        // (A store nearly full shows amber, before the day's change.)
        let full = |have: u32, room: u32| have * 10 >= room * 9;
        // (Every figure is the count, `Game::count`: in the stores, where
        // it was made, on its way - all that no user has taken yet; and
        // its colour how that figure changed yesterday.)
        let change = |cs: &[Cargo]| cs.iter().map(|&c| g.changed_yesterday(c) as i64).sum::<i64>();
        let food = (g.edible_count(), Cargo::EDIBLE.iter().map(|&c| g.capacity(c)).sum());
        // (With the days it lasts at winter's rate, `Game::food_outlook`: the owner, 2026-11-21.)
        let food_days = g.food_outlook().days.map_or("OK".to_string(), |d| format!("{d}D"));
        // (All the food: shown by the bread, not forage's mushroom.)
        goods.push((TopPic::Good(Cargo::Bread as usize), format!("{} ({food_days})", food.0), if full(food.0, food.1) { WARN } else { by_change(change(&Cargo::EDIBLE)) }, Tip::Goods(Cargo::EDIBLE.to_vec())));
        // (A shield reads as the arms at the bar's size; a sword is a line.)
        // (The black powder goods only while that feature is on.)
        let on = |c: &Cargo| c.in_game();
        for (icon, group) in [(Cargo::Barrels, TOP_OTHERS.into_iter().filter(on).collect::<Vec<_>>()), (Cargo::Shields, TOP_ARMS.into_iter().filter(on).collect())] {
            let warn = group.iter().any(|&c| g.capacity(c) > 0 && full(g.count(c), g.capacity(c)));
            let total: u32 = group.iter().map(|&c| g.count(c)).sum();
            goods.push((TopPic::Good(icon as usize), total.to_string(), if warn { WARN } else { by_change(change(&group)) }, Tip::Goods(group)));
        }
        for c in TOP_BASICS {
            goods.push((TopPic::Good(c as usize), g.count(c).to_string(), if full(g.count(c), g.capacity(c)) { WARN } else { by_change(change(&[c])) }, Tip::Goods(vec![c])));
        }
        // Last, the arrows: how close to death the town is (the owner,
        // 2026-11-23).
        goods.push(arrows_item(g));

        // Right: the date, pause, and four arrows - as many filled as the speed.
        let hours = g.clock.day_frac() * 24.0;
        // (The season in three letters: the bar has no room to spare.)
        let date = format!("Y{} {} {} {:02}:{:02}", g.clock.year() + 1, &SEASON_NAMES[g.clock.season()][..3], g.clock.day_of_season() + 1, hours as u32, (hours.fract() * 60.0) as u32);
        let date_w = text_width("Y00 AUT 00 00:00");
        let (px, ..) = speed_button(fw, 0);
        let clock_x = px - 6 - date_w - 8;
        art::plaque(frame, clock_x, 2, fw - 4 - PLAQUE_H - clock_x, PLAQUE_H);
        // The settings' gear, a plank of its own at the far right.
        let (gx, gy, gw, gh) = gear_button(fw);
        let lit = (gx..gx + gw).contains(&self.mouse.0) && (gy..gy + gh).contains(&self.mouse.1);
        art::button_box(frame, gx, gy, gw, gh, if lit { art::Tone::Lit } else { art::Tone::Pressed });
        art::side_icon(frame, 4, gx + (gw - 12) / 2, gy + (gh - 12) / 2, 12);
        // The war map's button under it: the Arms tab's crossed swords,
        // darkened while the war map is off.
        let (mx, my, mw, mh) = war_map_button(fw);
        let (on, lit) = (self.renderer.war_map, (mx..mx + mw).contains(&self.mouse.0) && (my..my + mh).contains(&self.mouse.1));
        art::button_box(frame, mx, my, mw, mh, if lit { art::Tone::Lit } else { art::Tone::Pressed });
        art::tab_icon_sized(frame, 7, mx + (mw - 12) / 2, my + (mh - 12) / 2, 12);
        if !on {
            frame.rect_blend(mx + 1, my + 1, mw - 2, mh - 2, [20, 14, 10], 170);
        }
        text(frame, px - 6 - text_width(&date), 2 + (PLAQUE_H - CHAR_H) / 2, &date, INK);
        for k in 0..=SPEEDS.len() as i32 {
            let (bx, by, _, bh) = speed_button(fw, k);
            let on = if k == 0 { self.paused } else { self.speed + 1 >= k as usize };
            let colour = if speed_hover == Some(k) { [255, 240, 200] } else if on && (k == 0 || !self.paused) { [250, 226, 170] } else { DIM };
            art::play(frame, bx, by, SPEED_W, bh, k == 0, on, colour);
        }
        // Under the clock, the time to the next wave of the dead, from the
        // town hall's marking on; amber on its last day.
        let mut wave_tip = None;
        if let Some((raid, side)) = g.next_raid() {
            let (label, last) = wave_in(raid_left(g, raid));
            let (wx, wy, ww, wh) = wave_plaque(fw);
            art::plaque(frame, wx, wy, ww, wh);
            let ix = wx + ww - 8 - text_width(&label) - 2 - art::TOP_ICON;
            art::pic(frame, art::Pic::Skull, ix, wy + (wh - art::TOP_ICON) / 2);
            text(frame, ix + art::TOP_ICON + 2, wy + (wh - CHAR_H) / 2, &label, if last { WARN } else { INK });
            if (wx..wx + ww).contains(&self.mouse.0) && (wy..wy + wh).contains(&self.mouse.1) {
                // (And what it brings, by the town as it is now: the
                // skeletons grow with the people - the owner, 2026-11-27.)
                let mix = g.raid_mix(g.raids_sent + 1, raid);
                let mut lines = vec![format!("THE NEXT WAVE OF THE DEAD COMES ON DAY {raid}, FROM {side}"), format!("ABOUT {} OF THE DEAD:", mix.total())];
                lines.extend(mix.kinds().into_iter().map(|(n, name)| format!("  {n} {name}")));
                wave_tip = Some(lines);
            }
        }
        // (Its tip is the war map button's too, in the same place.)
        let (mx, my, mw, mh) = war_map_button(fw);
        if (mx..mx + mw).contains(&self.mouse.0) && (my..my + mh).contains(&self.mouse.1) {
            wave_tip = Some(vec![if self.renderer.war_map { "WAR MAP ON - CLICK OR T TO TURN IT OFF" } else { "WAR MAP OFF - CLICK OR T TO TURN IT ON" }.to_string()]);
        }

        // The plaques at the left, the second stopping short of the clock.
        let mut tip: Option<(i32, &Tip)> = None;
        let mut workers_hover = false;
        let mut dead_hover = false;
        let mut necro_hover = false;
        let mut card_hover = None;
        let mut x = 2;
        // (None till the town hall stands, all zeros then: the owner, 2026-12-04.)
        for (plaque, items) in [&people, &goods].into_iter().enumerate().filter(|_| g.hall.is_some()) {
            let item_w = |label: &str| art::TOP_ICON + 2 + text_width(label) + 4;
            // (Clear of the plank's iron bands at each end.)
            let mut w = 2 * 8;
            // The goods' last item - the arrows - is never cut: on a narrow
            // bar the items before it give way (the owner, 2026-11-23).
            let keep = if plaque == 1 { items.last().map(|(_, label, ..)| item_w(label)) } else { None };
            let mut shown: Vec<usize> = Vec::new();
            for (k, (_, label, ..)) in items.iter().enumerate().take(items.len() - keep.is_some() as usize) {
                if x + w + item_w(label) + keep.unwrap_or(0) > clock_x - 4 {
                    break;
                }
                w += item_w(label);
                shown.push(k);
            }
            if let Some(last) = keep.filter(|&lw| x + w + lw <= clock_x - 4) {
                w += last;
                shown.push(items.len() - 1);
            }
            if shown.is_empty() {
                break;
            }
            art::plaque(frame, x, 2, w, PLAQUE_H);
            let mut ix = x + 8;
            for (k, (pic, label, colour, item_tip)) in shown.iter().map(|&k| (k, &items[k])) {
                if keep.is_some() && k == items.len() - 1 {
                    self.top_arrows_x.set(Some(ix));
                }
                let iy = 2 + (PLAQUE_H - art::TOP_ICON) / 2;
                match *pic {
                    TopPic::Pic(p) => art::pic(frame, p, ix, iy),
                    TopPic::Good(i) => art::goods_icon_small(frame, i, ix, iy),
                }
                text(frame, ix + art::TOP_ICON + 2, 2 + (PLAQUE_H - CHAR_H) / 2, label, *colour);
                let pointed = (ix..ix + item_w(label)).contains(&self.mouse.0) && (2..2 + PLAQUE_H).contains(&self.mouse.1);
                if pointed {
                    match item_tip {
                        Tip::Card(c) => card_hover = Some(*c),
                        Tip::Click => {}
                        _ => tip = Some((ix, item_tip)),
                    }
                    workers_hover = matches!(*pic, TopPic::Pic(art::Pic::NoWork));
                    dead_hover = matches!(*pic, TopPic::Pic(art::Pic::Skull));
                    necro_hover = matches!(*pic, TopPic::Pic(art::Pic::Necromancer));
                }
                // Under a figure that opens something, a small arrow (the
                // owner, 2026-11-29) - shown while it is pointed at, and
                // bright while what it opens is open (the owner, 2026-11-29,
                // later: only on hover).
                let open = match item_tip {
                    Tip::Card(c) => self.shown_card() == Some(*c),
                    Tip::Goods(goods) => self.detail.as_ref() == Some(goods),
                    Tip::Click => self.orders,
                    Tip::Lines(_) => false,
                };
                match item_tip {
                    Tip::Card(_) if open => self.top_card_x.set(ix),
                    Tip::Goods(_) if open => self.detail_x.set(ix),
                    _ => {}
                }
                if !matches!(item_tip, Tip::Lines(_)) && (open || pointed) {
                    let cx = ix + (art::TOP_ICON + 2 + text_width(label)) / 2;
                    art::glyph(frame, &art::ARROW_DOWN, cx - 2, 2 + PLAQUE_H, if open { [255, 240, 200] } else { TIP_GOLD });
                }
                ix += item_w(label);
            }
            x += w + 4;
        }
        self.top_workers.set(workers_hover);
        self.top_dead.set(dead_hover);
        self.top_necro.set(necro_hover);
        self.top_card_hover.set(card_hover);
        *self.top_goods.borrow_mut() = match tip {
            Some((_, Tip::Goods(goods))) => Some(goods.clone()),
            _ => None,
        };
        // (Drawn last of all, over the cards: `draw_top_tips`.)
        let tips = TopTips { tip: tip.map(|(ix, t)| (ix, t.clone())), wave: wave_tip };

        // The notices, in the middle under the top bar.
        for (note, r) in self.notes.iter().zip(note_rects(fw, &self.notes)) {
            // A toast, as the library's: on the card wood, a warning sign
            // or a green check at the left, the words beside it, a cross to
            // close it at the right.
            let (x, y, w, h) = r;
            art::note_box(frame, x, y, w, h);
            if note.warn {
                art::warning(frame, x + 8, y + (h - 8) / 2);
            } else {
                art::ok_sign(frame, x + 7, y + (h - 10) / 2);
            }
            let ty = y + (h - 2 * LINE) / 2 + 1;
            text(frame, x + 22, ty, &note.title, if note.warn { WARN } else { art::pal::ACCENT });
            text(frame, x + 22, ty + LINE, &note.line, DIM);
            let (cx, cy, cw, ch) = note_close(r);
            let lit = (cx..cx + cw).contains(&self.mouse.0) && (cy..cy + ch).contains(&self.mouse.1);
            art::button_box(frame, cx, cy, cw, ch, if lit { art::Tone::Lit } else { art::Tone::Plain });
            art::glyph(frame, &art::CROSS, cx + (cw - 5) / 2, cy + (ch - 5) / 2, art::pal::TEXT);
            // Its time left: a bar 2 px high along its foot, inside the frame.
            if let Some(left) = note.left {
                let full = w - 20;
                let bw = (full as f32 * (left / DEAD_NOTE_SECS).clamp(0.0, 1.0)).round() as i32;
                frame.rect(x + 10, y + h - 9, bw, 2, if note.warn { WARN } else { art::pal::ACCENT });
            }
        }
        // (Open, or the house pointed at: `town_panel`.)
        self.draw_people(frame);
        self.draw_orders(frame);

        // Build menu: the categories on a panel across the bottom; the open
        // one's buildings in a list rising from its tab, each with its
        // picture, its name and its key.
        if !rows[1].is_empty() {
            // A dark plank panel just behind the tabs, centred.
            let t = layouts[1];
            let last = t.per_row as usize - 1;
            let (left, right) = (t.x - 4, t.button(last).0 + t.width(last) + 4);
            art::plaque(frame, left, t.y - 4, right - left, fh - t.y + 4);
        }
        for (r, row) in rows.iter().enumerate() {
            for (i, (label, button)) in row.iter().enumerate() {
                let (bx, by) = layouts[r].button(i);
                let active = match *button {
                    Button::Pick(tool) => self.tool == tool,
                    Button::Tab(c) => self.menu == Some(c),
                };
                let (w, h) = (layouts[r].width(i), layouts[r].h);
                // A building still locked (`Game::locked`): grey stone, as the
                // library's disabled buttons. One the stores cannot pay for
                // yet keeps its wood and colours, its name in the warning
                // colour (the owner, 2026-11-21: tell the two apart).
                let (locked, short) = match *button {
                    Button::Pick(Tool::Build(k)) => (g.locked(k).is_some(), k.build_costs().iter().any(|&(c, cost)| cost > g.stock(c))),
                    _ => (false, false),
                };
                let tone = if locked { art::Tone::Disabled } else if active || hover == Some((r, i)) { art::Tone::Lit } else { art::Tone::Plain };
                art::button_box(frame, bx, by, w, h, tone);
                // The demolish tool's button is red: its plank washed red -
                // deeper once it is in hand - and the cross for its picture
                // (the owner, 2026-11-24).
                let pulls_down = *button == Button::Pick(Tool::Bulldoze);
                if pulls_down {
                    // (Its picture's square left as wood: red on red is no cross.)
                    frame.rect_blend(bx + 16, by + 2, w - 18, h - 4, art::PULL_DOWN, if active { 150 } else { 80 });
                }
                let colour = if locked { [0xA8, 0xA4, 0x9C] } else if pulls_down { INK } else if short { WARN } else if active { art::pal::TRIM_LIGHT } else { INK };
                match *button {
                    // Dimmed while the stores cannot pay for it.
                    Button::Pick(tool) => {
                        let kind = match tool {
                            Tool::Build(kind) => Some(kind),
                            _ => None,
                        };
                        // (Its digit in the open list.)
                        let digit = item_digit(i);
                        let (key, name) = (digit.as_str(), *label);
                        if pulls_down {
                            art::pull_down_cross(frame, bx + 1 + art::BUILDING_ICON / 2, by + h / 2, 4);
                        } else {
                            art::building_icon(frame, menu_picture(tool), bx + 1, by + 1);
                        }
                        text(frame, bx + 17, by + (h - CHAR_H) / 2, name, colour);
                        // How many of it stand (built or going up), after its name.
                        let standing = kind.map_or(0, |k| g.buildings.iter().flatten().filter(|b| b.kind() == k).count());
                        if standing > 0 {
                            text(frame, bx + 17 + text_width(name), by + (h - CHAR_H) / 2, &format!(" ({standing})"), DIM);
                        }
                        // (Clear of the plank's iron band.)
                        text(frame, bx + w - 10 - text_width(key), by + (h - CHAR_H) / 2, key, DIM);
                        if locked {
                            frame.rect_blend(bx + 1, by + 1, 15, h - 2, art::pal::STONE, 150);
                        }
                    }
                    // A category: a picture for it, and its name.
                    // (Its picture above its name; the open one in gold.
                    // With no room for names, the picture alone: `Layout::tabs`.)
                    Button::Tab(c) => {
                        if active {
                            art::chosen_box(frame, bx, by, w, h);
                        }
                        art::tab_icon(frame, c, bx + (w - art::TAB_ICON) / 2, by + 4);
                        // Its key, in the top left corner.
                        if let Some((_, key)) = self.keys.iter().find(|(k, _)| *k == Key::Category(c)) {
                            text(frame, bx + 4, by + 4, key, DIM);
                        }
                        if h == TAB_H {
                            text(frame, bx + (w - text_width(label)) / 2, by + 5 + art::TAB_ICON, label, if active { [255, 240, 200] } else { colour });
                        }
                    }
                }
            }
        }
        // The left-hand buttons: the house (the town screen), statistics,
        // the war panel, help - lit when open or pointed at.
        if g.hall.is_some() {
            for (k, (x, y, w, h)) in side_buttons(fh).into_iter().enumerate() {
                let open = [self.people, self.stats, self.war, self.help][k];
                let lit = (x..x + w).contains(&self.mouse.0) && (y..y + h).contains(&self.mouse.1);
                if open {
                    art::chosen_box(frame, x, y, w, h);
                } else {
                    art::button_box(frame, x, y, w, h, if lit { art::Tone::Lit } else { art::Tone::Plain });
                }
                art::side_icon(frame, k, x + 3, y + 3, art::SIDE_ICON);
                // The war button: how many of the dead are in sight.
                let dead = g.the_dead() as u32;
                if k == 2 && dead > 0 {
                    art::count_badge(frame, x + w + 2, y + 2, dead);
                }
            }
        }
        // (The minimap from the start, to find a place for the town hall: the
        // owner, 2026-12-04.)
        self.draw_minimap(frame, self.minimap_rect(fw, fh));
        self.draw_stats(frame);
        // A tab drawn without its name: the name in a tip. The
        // minimap's corner pointed at: what it does.
        let (gx, gy, gw, gh) = self.map_grip(fw, fh);
        let on_grip = (gx..gx + gw).contains(&self.mouse.0) && (gy..gy + gh).contains(&self.mouse.1);
        match hover {
            Some((1, i)) if layouts[1].h != TAB_H => draw_tip(frame, self.mouse.0, self.mouse.1, &[rows[1][i].0.to_string()]),
            _ if on_grip && self.map_drag.is_none() => draw_tip(frame, self.mouse.0, self.mouse.1, &["DRAG TO MAKE THE MAP SMALLER OR LARGER".to_string()]),
            _ => {}
        }
        let layout = if rows[0].is_empty() { layouts[1] } else { layouts[0] };

        // A centred line above the menu; if too long for the screen, broken
        // into lines that rise from there.
        let centred = |frame: &mut Frame, y: i32, s: &str, c: [u8; 3]| {
            let lines = wrap(s, fw - 8);
            for (k, part) in lines.iter().enumerate() {
                text_shadow(frame, (fw - text_width(part)) / 2, y - LINE * (lines.len() - 1 - k) as i32, part, c);
            }
        };
        let pointed_tool = hover.filter(|&(r, _)| r == 0).map(|(_, i)| rows[0][i].0);
        if self.message_time > 0.0 {
            centred(frame, layout.y - 18, &self.message, WARN);
        } else if let Some(label) = pointed_tool {
            // A card for the building under the cursor: what it costs, who
            // lives or works there, and what it makes.
            let kind = hover.and_then(|(_, i)| match rows[0][i].1 {
                Button::Pick(Tool::Build(kind)) => Some(kind),
                _ => None,
            });
            let mut lines: Vec<MenuTip> = vec![MenuTip::Text(label.to_string(), [250, 226, 170])];
            if let Some(why) = kind.and_then(|k| g.locked(k)) {
                lines.push(MenuTip::Text(why.to_string(), WARN));
            }
            if let Some(kind) = kind {
                // What it costs by the goods' icons - wood always, the stone
                // and bricks when there are any, a figure the stores lack in
                // red - and the hours of building by a clock; then what it
                // makes as its card's band shows it (the owner, 2026-11-25).
                let goods = kind.build_costs().iter().filter(|&&(c, cost)| cost > 0 || c == Cargo::Wood).map(|&(c, cost)| (c, cost, cost > g.stock(c))).collect();
                lines.push(MenuTip::Cost(goods, kind.build_work() / (DAY_TICKS / 24), kind.max_builders() as u32));
                let batches: Vec<Batch> = recipes(kind)
                    .into_iter()
                    .map(|(from, to, need, gives, _)| {
                        let mut ins: Vec<(Cargo, u32)> = (need > 0).then_some((from, need as u32)).into_iter().collect();
                        let barrel = (kind == Kind::Brewery).then_some((Cargo::Barrels, 1));
                        ins.extend(extras(to).iter().chain(barrel.as_ref()).copied());
                        (ins.into_iter().map(|(c, n)| (BandIcon::Good(c), n)).collect(), (BandIcon::Good(to), to.shown(gives as u32)))
                    })
                    .collect();
                let batches = if batches.is_empty() { [gathered(kind), hired(kind)].concat() } else { batches };
                if !batches.is_empty() {
                    lines.push(MenuTip::Band(batches));
                }
                let people = match kind {
                    // (The mines' tips are their costs and what they dig, no
                    // words: the owner, 2026-11-29 - the card says the rest.)
                    Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine => String::new(),
                    k if k.is_home() => format!("HOUSES {} ADULTS", k.beds().1),
                    k if k.jobs() > 0 => format!("WORK FOR {}", k.jobs()),
                    _ => String::new(),
                };
                if !people.is_empty() {
                    lines.push(MenuTip::Text(people, INK));
                }
                let says = kind_makes(kind);
                if !says.is_empty() {
                    lines.push(MenuTip::Text(says.to_string(), DIM));
                }
                // (No "USES TOOLS" line since 2026-11-29, the owner's: the
                // building's card tells of its tools.)
            } else {
                lines.push(MenuTip::Text("REMOVES A BUILDING OR SITE".to_string(), DIM));
            }
            // (No wider than the room beside the list, not to cover it.)
            let room = (layout.x - 4).max(fw - layout.x - layout.w - 4) - 2 * NOTE_PAD;
            let lines: Vec<MenuTip> = lines
                .into_iter()
                .flat_map(|t| match t {
                    MenuTip::Text(l, c) => wrap(&l, room).into_iter().map(|part| MenuTip::Text(part, c)).collect(),
                    t => vec![t],
                })
                .collect();
            let w = lines.iter().map(MenuTip::width).max().unwrap_or(0) + 2 * NOTE_PAD;
            let h = lines.iter().map(MenuTip::height).sum::<i32>() + 2 * NOTE_PAD - 3;
            // To the right of the list (or its left, if there is no room),
            // its foot level with the list's.
            let foot = layout.y + rows[0].len() as i32 * (layout.h + 2) - 2;
            let x = if layout.x + layout.w + 4 + w <= fw { layout.x + layout.w + 4 } else { (layout.x - 4 - w).max(0) };
            let y = (foot - h).max(TOP_BAR + 1);
            art::note_box(frame, x, y, w, h);
            let mut ty = y + NOTE_PAD;
            for line in &lines {
                line.draw(frame, x + NOTE_PAD, ty, w - 2 * NOTE_PAD);
                ty += line.height();
            }
        } else if matches!(self.tool, Tool::Build(_)) {
            let hint = if matches!(self.tool, Tool::Build(Kind::StoneWall | Kind::Moat | Kind::Stakes)) {
                match &self.draft {
                    None => "PRESS WHERE IT STARTS - A MOAT, STAKES: OR CLICK A WALL",
                    Some(d) if !d.drawn() => "DRAG, OR CLICK, WHERE IT ENDS",
                    Some(_) => "CLICK: NEXT LENGTH - DRAG THE MARKERS - F: FLIP",
                }
            } else if self.tool == Tool::Build(Kind::Bridge) {
                match &self.draft {
                    None => "PRESS ON ONE BANK",
                    Some(d) if !d.drawn() => "DRAG, OR CLICK, TO THE OTHER BANK",
                    Some(_) => "DRAG THE MARKERS TO MOVE ITS ENDS",
                }
            } else if matches!(self.tool, Tool::Build(k) if k.is_home()) {
                if self.snap { "CLICK TO MARK - SNAPS INTO ROWS (J: OFF, SHIFT: FREE)" } else { "CLICK TO MARK - Q/E TO TURN - J: SNAP INTO ROWS" }
            } else {
                "CLICK TO MARK - Q/E TO TURN - F TO FLIP"
            };
            centred(frame, layout.y - 18, hint, DIM);
            // Why it cannot stand there, while the ghost is red; what is in
            // its way marked yellow.
            if let Some(why) = self.ghost_why {
                let line = if self.ghost_marks.is_empty() { why.to_string() } else { format!("{why} - MARKED YELLOW") };
                centred(frame, layout.y - 18 - LINE, &line, LOSS);
            }
        }
        // The wall being drawn out, in a window above the bar from its
        // first length on (the owner, 2026-11-23): how long, the stone (and
        // wood) it takes, why it cannot be built in red, BUILD and DROP.
        self.wall_box.set(None);
        if let Some((len, stone, wood, why)) = self.wall_sum {
            let sum = match (stone, wood) {
                (0, _) => format!("{} PX - {wood} WOOD", len.round() as u32),
                (_, 0) => format!("{} PX - {stone} STONE", len.round() as u32),
                _ => format!("{} PX - {stone} STONE, {wood} WOOD", len.round() as u32),
            };
            let (bw, bh) = WALL_BUTTON;
            // (What the markers are for: the owner, 2026-11-26.)
            // (FLIP, a wall's alone: a moat and stakes have no face.)
            let wall = self.tool == Tool::Build(Kind::StoneWall);
            let drag = if self.tool == Tool::Build(Kind::Bridge) { "DRAG A SQUARE TO MOVE AN END" } else { "DRAG A SQUARE OR A DIAMOND - RIGHT CLICK ADDS OR TAKES A SQUARE" };
            let buttons: &[(&str, Close)] = if wall { &[("BUILD", Close::WallBuild), ("FLIP", Close::WallFlip), ("DROP", Close::WallDrop)] } else { &[("BUILD", Close::WallBuild), ("DROP", Close::WallDrop)] };
            let row = buttons.len() as i32 * (bw + 8) - 8;
            let w = text_width(&sum).max(why.map_or(0, text_width)).max(text_width(drag)).max(row) + 2 * NOTE_PAD + 4;
            let h = 2 * NOTE_PAD + LINE * (2 + why.is_some() as i32) + bh + 2;
            let (x, y) = ((fw - w) / 2, layout.y - 22 - h);
            art::panel_box(frame, x, y, w, h);
            text(frame, x + (w - text_width(&sum)) / 2, y + NOTE_PAD, &sum, INK);
            if let Some(why) = why {
                text(frame, x + (w - text_width(why)) / 2, y + NOTE_PAD + LINE, why, LOSS);
            }
            text(frame, x + (w - text_width(drag)) / 2, y + NOTE_PAD + LINE * (1 + why.is_some() as i32), drag, DIM);
            let by = y + h - NOTE_PAD - bh + 2;
            for (k, &(label, c)) in buttons.iter().enumerate() {
                let r @ (rx, ry, rw, rh) = (x + (w - row) / 2 + k as i32 * (bw + 8), by, bw, bh);
                let lit = (rx..rx + rw).contains(&self.mouse.0) && (ry..ry + rh).contains(&self.mouse.1);
                let off = c == Close::WallBuild && why.is_some();
                match c {
                    _ if off => art::button_box(frame, rx, ry, rw, rh, art::Tone::Disabled),
                    Close::WallBuild => art::green_button(frame, rx, ry, rw, rh, lit),
                    _ => art::button_box(frame, rx, ry, rw, rh, if lit { art::Tone::Lit } else { art::Tone::Plain }),
                }
                text(frame, rx + (rw - text_width(label)) / 2, ry + (rh - CHAR_H) / 2, label, if off { DIM } else { INK });
                if !off {
                    self.closers.borrow_mut().push((r, c));
                }
            }
            self.wall_box.set(Some((x, y, w, h)));
        }
        // (No countdown to the town building on its own: the owner found it
        // strange, 2026-11-20.)
        if self.help {
            let w = HELP.iter().map(|l| text_width(l)).max().unwrap_or(0) + 2 * PANEL_PAD + 4;
            let h = HELP.len() as i32 * LINE + 2 * PANEL_PAD + 1;
            let (hx, hy) = ((fw - w) / 2, (fh - h) / 2);
            art::panel_box(frame, hx, hy, w, h);
            for (i, line) in HELP.iter().enumerate() {
                text(frame, hx + PANEL_PAD + 2, hy + PANEL_PAD + 2 + i as i32 * LINE, line, INK);
            }
            self.close_x(frame, hx, hy, w, Close::Help);
        }
        tips
    }

    /// The top bar's tips (`TopTips`), over everything else: the goods table
    /// of a good pointed at, a plaque's lines, the wave timer's.
    fn draw_top_tips(&self, frame: &mut Frame, tips: TopTips) {
        let (fw, fh) = (frame.w as i32, frame.h as i32);
        // The top bar's card open, under its figure, and its marks' tips.
        let open = self.shown_card().map(|c| {
            let card = self.top_card_of(c);
            let (w, h) = card.size();
            // (Clear of the left-hand buttons, as the goods' tables - unless
            // it ends above them; the people's then flush with the plaque's
            // left edge: the owner, 2026-12-02.)
            let clear = TOP_BAR + 1 + h < side_buttons(fh)[0].1;
            let left = if clear { 2 } else { beside_side_buttons() };
            let at = if c == TopCard::People { left } else { self.top_card_x.get() - 4 };
            let (x, y) = (at.clamp(left, (fw - w - 1).max(left)), TOP_BAR + 1);
            self.draw_card(frame, &card, x, y, None);
            if let Some(lines) = self.card_tip(&card, x, y, self.mouse.0, self.mouse.1) {
                draw_tip(frame, self.mouse.0, self.mouse.1, &lines);
            }
            (x, y, w, h)
        });
        self.top_card_box.set(open);
        match tips.tip {
            // (Not while its figure's panel is open under it: a click on
            // the figure opens the panel in the table's place, a second
            // shuts it and the table is back - the owner, 2026-11-29.)
            Some((_, Tip::Goods(goods))) if self.detail.as_ref() == Some(&goods) => {}
            Some((_, Tip::Goods(goods))) => self.draw_goods_table(frame, &goods),
            Some((ix, Tip::Lines(lines))) => {
                let w = lines.iter().map(|l| text_width(l)).max().unwrap_or(0) + 2 * NOTE_PAD;
                let h = lines.len() as i32 * LINE + 2 * NOTE_PAD - 3;
                let tx = (ix - 4).clamp(1, (fw - w - 1).max(1));
                art::note_box(frame, tx, TOP_BAR + 1, w, h);
                for (k, line) in lines.iter().enumerate() {
                    text(frame, tx + NOTE_PAD, TOP_BAR + 1 + NOTE_PAD + LINE * k as i32, line, INK);
                }
            }
            Some((_, Tip::Card(_) | Tip::Click)) | None => {}
        }
        if let Some(lines) = tips.wave {
            let (wx, wy, ww, wh) = wave_plaque(fw);
            let w = lines.iter().map(|l| text_width(l)).max().unwrap_or(0) + 2 * NOTE_PAD;
            let tx = (wx + ww - w).clamp(1, (fw - w - 1).max(1));
            art::note_box(frame, tx, wy + wh + 1, w, LINE * lines.len() as i32 + 2 * NOTE_PAD - 3);
            for (k, line) in lines.iter().enumerate() {
                text(frame, tx + NOTE_PAD, wy + wh + 1 + NOTE_PAD + k as i32 * LINE, line, if k == 0 { INK } else { DIM });
            }
        }
    }
}

/// The kind of store a top bar group's goods are kept in, and what all of
/// them hold together against their room (the owner, 2026-11-30): the food
/// in barns, the arms in armories (in yards while none stands), the other
/// goods in yards. None for a figure of its own (wood, stone, arrows).
fn store_fill(g: &Game, goods: &[Cargo]) -> Option<(Kind, u32, u32)> {
    let first = goods.first();
    let kind = if goods == Cargo::EDIBLE.as_slice() {
        Kind::Warehouse
    } else if first == Some(&TOP_ARMS[0]) && g.built_of(Kind::Armory).next().is_some() {
        Kind::Armory
    } else if first == Some(&TOP_ARMS[0]) || first == Some(&TOP_OTHERS[0]) {
        Kind::StorageYard
    } else {
        return None;
    };
    // (A barn's or yard's one total, a barn's barrels' room for food on
    // top; an armory's room for each arm.)
    let room = kind.holds().unwrap_or_else(|| (0..GOODS).map(|c| kind.store_room(c)).sum());
    let barrels = |b: &Building| if kind == Kind::Warehouse { b.goods[Cargo::Barrels as usize].min(BARRELS_COUNTED) * BARREL_ROOM } else { 0 };
    // (The yards of both sizes.)
    let small = g.built_of(Kind::Yard).filter(|_| kind == Kind::StorageYard);
    Some(g.built_of(kind).chain(small).fold((kind, 0, 0), |(k, held, all), (_, b)| (k, held + b.held(), all + b.kind().holds().unwrap_or(room) + barrels(b))))
}

/// `store_fill` as a goods table's or panel's top line: how full the
/// stores are, amber from nine tenths as the top bar's figures.
fn store_fill_line((kind, held, room): (Kind, u32, u32)) -> (String, [u8; 3]) {
    if room == 0 {
        let any = if kind == Kind::StorageYard { Kind::Yard } else { kind };
        return (format!("NO {} YET", any.name()), DIM);
    }
    let all = match kind {
        Kind::Warehouse => "BARNS",
        Kind::Armory => "ARMORIES",
        _ => "YARDS",
    };
    (format!("{all} {}% FULL - {held} OF {room}", held.min(room) * 100 / room), if held * 10 >= room * 9 { WARN } else { INK })
}

/// The line, after the store's picture, a row as high as the picture.
fn draw_store_fill(frame: &mut Frame, x: i32, y: i32, fill: (Kind, u32, u32)) {
    let (line, colour) = store_fill_line(fill);
    art::building_icon(frame, menu_picture(Tool::Build(fill.0)), x, y + 1);
    text(frame, x + 17, y + (art::BUILDING_ICON + 2 - CHAR_H) / 2, &line, colour);
}

/// The width `draw_store_fill` takes.
fn store_fill_w(fill: Option<(Kind, u32, u32)>) -> i32 {
    fill.map_or(0, |f| 17 + text_width(&store_fill_line(f).0))
}

/// What a building makes, for the list of where a good is made: its own
/// output, a farm's crops and herd, a house's garden, a woodcutter's wood.
/// Where a building's reach is from: a dock's pier tip, else its middle.
fn reach_centre(b: &crate::sim::building::Building) -> (f32, f32) {
    if b.kind() == Kind::Dock { b.pose.pier_tip() } else { (b.pose.x, b.pose.y) }
}

fn makes(g: &Game, b: &crate::sim::building::Building) -> Vec<Cargo> {
    // (A woodcutter's wood is its output: the logs stacked for its wagon.)
    let mut v: Vec<Cargo> = crate::sim::npc::output_of(b).into_iter().collect();
    match b.kind() {
        Kind::Forager => v.push(Cargo::Food),
        Kind::Hunter => v.extend([Cargo::Meat, Cargo::Hides]),
        Kind::Dock => v.push(Cargo::Fish),
        Kind::House => v.push(Cargo::Food),
        Kind::Farm => {
            if let Some(s) = b.sweep.as_ref() {
                if s.crop >= crate::world::CATTLE {
                    v.extend([Cargo::Meat, Cargo::Hides]);
                } else {
                    v.push(crate::sim::npc::crop_cargo(s.crop));
                }
            }
        }
        _ => {}
    }
    let _ = g;
    v
}

/// A small arrow, five pixels wide and three high, pointing up or down:
/// which way a figure goes.
fn draw_trend(frame: &mut Frame, x: i32, y: i32, up: bool, colour: [u8; 3]) {
    for r in 0..3 {
        // (Up: the point at the top, widest at the bottom.)
        let half = if up { r } else { 2 - r };
        for dx in -half..=half {
            frame.put(x + 2 + dx, y + r, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A garrison opens one window (the owner, 2026-11-30: "no building
    /// should ever launch 2 windows"): its ARMY tab first, its STORE tab
    /// the card in the panel's place; either X lets it go, and opened anew
    /// it is on ARMY again.
    /// Every build tab fits the digits (the owner, 2026-12-01: an eleventh
    /// entry showed a 1, and no key picked it): no more than ten in a tab,
    /// each with a digit of its own, the tenth 0.
    #[test]
    fn every_build_tab_has_a_digit_for_each() {
        for tab in 0..MENU.len() {
            let tools = menu_tools(tab);
            assert!(tools.len() <= 10, "{}: {} entries, ten digits", MENU[tab].0, tools.len());
            let digits: Vec<String> = (0..tools.len()).map(item_digit).collect();
            assert!(digits.iter().all(|d| d.len() == 1), "{}: {digits:?}", MENU[tab].0);
        }
        assert_eq!((item_digit(9), item_digit(10)), ("0".to_string(), String::new()), "the tenth 0, an eleventh none");
    }

    /// A building under construction opens its site's card - its progress
    /// and what it still needs - not its finished panel (the owner,
    /// 2026-12-06: "my paving yard is being built but when i click on it it
    /// gives the modal of the finished building"). A paving yard's site
    /// made every kind the build menu offers in turn, each clicked: its
    /// site's card alone. The paving yard's ROADS a tab away; built, it
    /// opens on its ROADS again. A town hall's site its card, not the plan.
    #[test]
    fn a_site_opens_its_sites_card() {
        use crate::sim::building::Pose;
        use card::Row;
        let pose = |kind: Kind, x: f32, y: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        let (w, h) = (640, 360);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let idle = Input { mx: 0, my: 100, ..Default::default() };
        let x_of = |s: &Session, c: Close| s.closers.borrow().iter().find(|r| r.1 == c).map(|r| (r.0.0 + r.0.2 / 2, r.0.1 + r.0.3 / 2));
        // (Its card, its own panel, the town plan.)
        let shown = |s: &Session| (x_of(s, Close::Pinned).is_some(), x_of(s, Close::PinnedPanel).is_some(), x_of(s, Close::Plan).is_some());
        let site_card = |s: &Session, i: u16| s.card(i, true).is_some_and(|c| c.rows.iter().any(|r| matches!(r, Row::Built(_))));
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(pose(Kind::TownHall, 256.0, 256.0)).unwrap();
        let yard = game.place(pose(Kind::PavingYard, 256.0, 400.0)).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let kinds: Vec<Kind> = (0..MENU.len()).flat_map(menu_tools).filter_map(|t| match t {
            Tool::Build(k) if !k.laid() => Some(k),
            _ => None,
        }).collect();
        assert!(kinds.len() > 40, "the build menu's kinds: {}", kinds.len());
        for &kind in kinds.iter().chain([Kind::PavingYard].iter()) {
            s.game.buildings[yard as usize].as_mut().unwrap().pose.kind = kind;
            s.pinned = Some(yard);
            s.frame(&idle, 0.0, &mut world, &mut ui);
            assert!(site_card(&s, yard), "{kind:?}: no site's card");
            assert_eq!(shown(&s), (true, false, false), "{kind:?}: its site's card alone");
            s.pinned = None;
            s.frame(&idle, 0.0, &mut world, &mut ui);
        }
        // The yard's ROADS a tab away; let go and clicked anew, on its card again.
        s.pinned = Some(yard);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        s.turn_tab(yard);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        assert_eq!(shown(&s), (false, true, false), "ROADS: the panel alone");
        s.pinned = None;
        s.frame(&idle, 0.0, &mut world, &mut ui);
        s.pinned = Some(yard);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        assert_eq!(shown(&s), (true, false, false), "clicked anew: the site's card");
        // Built: its ROADS first.
        s.pinned = None;
        s.frame(&idle, 0.0, &mut world, &mut ui);
        s.game.finish(yard);
        s.pinned = Some(yard);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        assert_eq!(shown(&s), (false, true, false), "built: its ROADS");
        // A town hall's site: its card, not the town plan.
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let hall = game.place(pose(Kind::TownHall, 256.0, 256.0)).unwrap();
        assert_eq!(game.hall, Some(hall));
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.pinned = Some(hall);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        assert!(site_card(&s, hall), "the hall: no site's card");
        assert_eq!(shown(&s), (true, false, false), "the hall's site: its card alone");
    }

    #[test]
    fn a_garrison_opens_one_window_with_tabs() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (640, 360);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let idle = Input { mx: 0, my: 100, ..Default::default() };
        let x_of = |s: &Session, c: Close| s.closers.borrow().iter().find(|r| r.1 == c).map(|r| (r.0.0 + r.0.2 / 2, r.0.1 + r.0.3 / 2));
        let click = |s: &mut Session, (mx, my): (i32, i32), world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx: 0, my: 100, ..Default::default() }, 0.0, world, ui);
        };
        let shown = |s: &Session| (x_of(s, Close::Pinned).is_some(), x_of(s, Close::PinnedPanel).is_some());
        // The panel's STORE tab, and the card's ARMY tab, where they are drawn.
        let store_tab = |s: &Session| {
            let p = s.army_panels(w as i32, h as i32).into_iter().next().expect("the panel");
            (p.y..p.y + p.h).flat_map(|my| (p.x..p.x + p.w).map(move |mx| (mx, my))).find(|&(mx, my)| p.hit(mx, my) == Some(army::ArmyAct::Tab(g))).expect("its STORE tab")
        };
        let army_tab = |s: &Session| {
            let (x, y, card) = s.pinned_card(w as i32).expect("the card");
            let (cw, ch) = card.size();
            (y..y + ch).flat_map(|my| (x..x + cw).map(move |mx| (mx, my))).find(|&(mx, my)| card.tab_at(x, y, mx, my) == Some(0)).expect("its ARMY tab")
        };
        for close in [Close::Pinned, Close::PinnedPanel] {
            s.pinned = Some(g);
            s.frame(&idle, 0.0, &mut world, &mut ui);
            assert_eq!(shown(&s), (false, true), "the panel alone, on ARMY");
            let at = store_tab(&s);
            click(&mut s, at, &mut world, &mut ui);
            assert_eq!(shown(&s), (true, false), "STORE: the card alone");
            if close == Close::PinnedPanel {
                let at = army_tab(&s);
                click(&mut s, at, &mut world, &mut ui);
                assert_eq!(shown(&s), (false, true), "ARMY again: the panel alone");
            }
            let at = x_of(&s, close).unwrap();
            click(&mut s, at, &mut world, &mut ui);
            assert_eq!((s.pinned, shown(&s)), (None, (false, false)), "{close:?}: the garrison let go");
        }
        // Left on STORE and let go, opened anew: on ARMY.
        s.pinned = Some(g);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        let at = store_tab(&s);
        click(&mut s, at, &mut world, &mut ui);
        s.pinned = None;
        s.frame(&idle, 0.0, &mut world, &mut ui);
        s.pinned = Some(g);
        s.frame(&idle, 0.0, &mut world, &mut ui);
        assert_eq!(shown(&s), (false, true), "opened anew, on ARMY");
    }

    /// The town plan has a pin of its own (the owner, 2026-11-24): pinned,
    /// it stays open with the hall let go and another building's card open;
    /// its X closes it, and it is gone till the hall is clicked again.
    #[test]
    fn the_town_plan_pinned_stays_open() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let house = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mid = |(x, y, w, h): (i32, i32, i32, i32)| (x + w / 2, y + h / 2);
        let spot = |list: &std::cell::RefCell<Vec<((i32, i32, i32, i32), Close)>>| list.borrow().iter().find(|r| r.1 == Close::Plan).map(|r| mid(r.0));
        let click = |s: &mut Session, (mx, my): (i32, i32), world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx, my, ..Default::default() }, 0.0, world, ui);
        };
        s.pinned = Some(hall);
        s.frame(&Input { mx: 0, my: 100, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert!(s.plan_panel(w as i32, h as i32).is_some(), "the hall's plan");
        let pin = spot(&s.pins).expect("the plan's pin");
        click(&mut s, pin, &mut world, &mut ui);
        assert!(s.kept(Close::Plan), "pinned");
        // The hall let go, a house's card opened: the plan stays.
        s.pinned = Some(house);
        s.frame(&Input { mx: 0, my: 100, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert!(s.plan_panel(w as i32, h as i32).is_some(), "pinned: open with the hall let go");
        let x = spot(&s.closers).expect("the plan's X");
        click(&mut s, x, &mut world, &mut ui);
        assert!(s.plan_panel(w as i32, h as i32).is_none() && !s.kept(Close::Plan), "its X closes it and unpins it");
    }

    /// A pinned workplace's star is its priority: clicked, it is put first
    /// (always full), clicked again, back in the work order; it has a tip.
    /// Its troubles are signs: a mill nobody works at shows that one.
    #[test]
    fn a_workplace_star_is_its_priority_and_troubles_are_signs() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mill = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Mill, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.pinned = Some(mill);
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (x, y, card) = s.pinned_card(w as i32).expect("the mill's card");
        assert!(card.rows.iter().any(|r| matches!(r, card::Row::Signs(v) if v.iter().any(|(t, _)| *t == status::Trouble::Sign(art::Sign::NoWorkers)))), "nobody at work: its sign");
        let (cw, ch) = card.size();
        let (mx, my) = (x..x + cw).flat_map(|mx| (y..y + ch).map(move |my| (mx, my))).find(|&(mx, my)| card.star_at(x, y, mx, my)).expect("a star on the card");
        assert!(s.card_tip(&card, x, y, mx, my).is_some_and(|t| t[0].starts_with("PRIORITY")), "the star's tip");
        let first = |s: &Session| s.game.buildings[mill as usize].as_ref().unwrap().first;
        let click = |s: &mut Session, world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx, my, ..Default::default() }, 0.0, world, ui);
        };
        assert!(!first(&s));
        click(&mut s, &mut world, &mut ui);
        assert!(first(&s), "clicked: first, always full");
        click(&mut s, &mut world, &mut ui);
        assert!(!first(&s), "clicked again: back in the work order");
        // Beside the star, its switch (the owner, 2026-11-30): clicked, the
        // mill is disabled and the status overlay's sign says so; clicked
        // again, on.
        let (x, y, card) = s.pinned_card(w as i32).expect("the mill's card");
        let (cw, ch) = card.size();
        let (sx, sy) = (x..x + cw).flat_map(|mx| (y..y + ch).map(move |my| (mx, my))).find(|&(mx, my)| card.off_at(x, y, mx, my)).expect("a switch on the card");
        assert!(sx > mx && !card.star_at(x, y, sx, sy), "beside the star, not on it");
        assert!(s.card_tip(&card, x, y, sx, sy).is_some_and(|t| t[0].contains("DISABLE")), "the switch's tip");
        let off = |s: &Session| s.game.buildings[mill as usize].as_ref().unwrap().disabled;
        let press = |s: &mut Session, world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx: sx, my: sy, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx: sx, my: sy, ..Default::default() }, 0.0, world, ui);
        };
        press(&mut s, &mut world, &mut ui);
        assert!(off(&s), "clicked: disabled");
        let b = s.game.buildings[mill as usize].as_ref().unwrap();
        assert_eq!(s.trouble(mill, b).map(|t| t.0), Some(status::Trouble::Sign(art::Sign::Disabled)), "the R overlay's sign");
        press(&mut s, &mut world, &mut ui);
        assert!(!off(&s), "clicked again: on");
    }

    /// A bridge is drafted as a wall is (the owner, 2026-12-06): pressed on
    /// one bank and dragged into the water, it is laid from bank to bank,
    /// its markers on its ends; its far end's marker dragged far up the far
    /// bank, it lands on the bank as before; Enter lays it, and the tool is
    /// put away (2026-12-16).
    #[test]
    fn a_bridge_is_drafted_bank_to_bank() {
        use crate::sim::building::Pose;
        let mut world = crate::world::World::blank(512);
        for y in 0..512 {
            for x in 246..266 {
                world.ground[y * 512 + x] = crate::world::G_WATER;
            }
        }
        let mut game = Game::with_world(world, 3);
        (game.autonomy, game.locks_off) = (false, true);
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 120.0, y: 400.0, dx: 1.0, dy: 0.0 }).unwrap();
        let want = game.bridge_across((200.0, 256.5), (300.0, 256.5)).ok().expect("a bridge");
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.tool = Tool::Build(Kind::Bridge);
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let drag = |s: &mut Session, from: (f32, f32), to: (f32, f32), world: &mut Frame, ui: &mut Frame| {
            let ((ax, ay), (bx, by)) = (s.cam.to_frame(w, h, from.0, from.1), s.cam.to_frame(w, h, to.0, to.1));
            s.frame(&Input { mx: ax, my: ay, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx: bx, my: by, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx: bx, my: by, ..Default::default() }, 0.0, world, ui);
        };
        drag(&mut s, (220.0, 256.5), (256.0, 256.5), &mut world, &mut ui);
        let ends = bridge_ends(&want, (220.0, 256.5));
        assert_eq!(s.draft.as_ref().map(|d| d.pts.clone()), Some(ends.clone()), "drawn to the water: from bank to bank");
        drag(&mut s, ends[1], (340.0, 256.5), &mut world, &mut ui);
        assert_eq!(s.draft.as_ref().map(|d| d.pts.clone()), Some(ends), "its end dragged up the bank: back on the bank");
        s.frame(&Input { keys: vec![Key::Confirm], ..Default::default() }, 0.0, &mut world, &mut ui);
        assert!(s.draft.is_none(), "laid");
        let laid: Vec<Pose> = s.game.buildings.iter().flatten().filter(|b| b.kind() == Kind::Bridge).map(|b| b.pose).collect();
        assert!(laid.len() == 1 && (laid[0].x, laid[0].y, laid[0].span) == (want.x, want.y, want.span), "one bridge, where it was drawn");
        assert!(s.tool == Tool::None, "the tool put away once it is laid");
    }

    /// A wall going up is clicked as any building (the owner, 2026-11-27):
    /// its card is its whole line's, with a star; clicked, the star puts
    /// every piece of it still going up first, clicked again, none.
    #[test]
    fn a_wall_is_clicked_and_starred_whole() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 300.0, dx: 0.0, dy: 1.0 }).unwrap();
        let plan = game.plan_line(Kind::StoneWall, (150.0, 140.0), None, (360.0, 140.0), false);
        let line = game.place_line(plan, false).unwrap();
        let sections = game.lines[line as usize].as_ref().unwrap().sections.clone();
        // (A point on the wall's pixels: a section there.)
        let (wx, wy, hit) = (150..360).find_map(|x| game.building_at(x as f32, 140.0).filter(|i| sections.contains(i)).map(|i| (x as f32, 140.0, i))).expect("a section on the wall's line");
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 180.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let click = |s: &mut Session, (mx, my): (i32, i32), world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx, my, ..Default::default() }, 0.0, world, ui);
        };
        let on_wall = s.cam.to_frame(w, h, wx, wy);
        click(&mut s, on_wall, &mut world, &mut ui);
        assert_eq!(s.pinned, Some(hit), "the wall clicked: its card pinned");
        let (x, y, card) = s.pinned_card(w as i32).expect("the wall's card");
        assert_eq!(card.title, "STONE WALL", "the whole line's");
        assert_eq!(card.star, Some(false), "a star, not yet lit");
        let (cw, ch) = card.size();
        let star = (x..x + cw).flat_map(|mx| (y..y + ch).map(move |my| (mx, my))).find(|&(mx, my)| card.star_at(x, y, mx, my)).expect("a star on the card");
        click(&mut s, star, &mut world, &mut ui);
        assert!(sections.iter().all(|i| s.game.starred.contains(i)), "starred: every section of it");
        click(&mut s, star, &mut world, &mut ui);
        assert!(sections.iter().all(|i| !s.game.starred.contains(i)), "clicked again: none");
    }

    /// A workshop's card shows what it makes as a block: every good that
    /// goes in (a tannery's hides and its wood for the bark), each with what
    /// a batch takes and what is here of the most kept, > what comes out;
    /// those goods leave the grid, which has no PRODUCTION or NEEDS names.
    /// A woodcutter's: its tools wearing out as a block of their own.
    #[test]
    fn a_workshop_card_is_a_block_of_ins_and_outs() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let tannery = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tannery, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mine = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodcutter, x: 330.0, y: 180.0, dx: 0.0, dy: 1.0 }).unwrap();
        if let Some(b) = game.buildings[tannery as usize].as_mut() {
            b.input = 4;
            b.goods[Cargo::Wood as usize] = 2;
        }
        if let Some(b) = game.buildings[mine as usize].as_mut() {
            b.goods[Cargo::Tools as usize] = 1;
        }
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.pinned = Some(tannery);
        let (_, _, card) = s.pinned_card(480).expect("the tannery's card");
        let block = card.rows.iter().find_map(|r| match r {
            card::Row::Recipe { from, to: Some(to), .. } => Some((from.iter().map(|s| (s.cargo, s.per, s.have)).collect::<Vec<_>>(), to.cargo)),
            _ => None,
        });
        let (ins, out) = block.expect("a block");
        assert_eq!(ins, vec![(Cargo::Hides, 3, 4), (Cargo::Wood, 1, 2)], "hides and wood, each with what a batch takes and what is here");
        assert_eq!(out, Cargo::Leather);
        assert!(card.groups.is_empty(), "no PRODUCTION or NEEDS");
        assert!(!card.cells.iter().any(|c| matches!(c.cargo, Cargo::Hides | Cargo::Wood | Cargo::Leather)), "the block's goods leave the grid");
        s.pinned = Some(mine);
        let (_, _, card) = s.pinned_card(480).expect("the woodcutter's card");
        assert!(card.rows.iter().any(|r| matches!(r, card::Row::Recipe { from, to: None, progress: Some(_), .. } if from[0].cargo == Cargo::Tools && from[0].have == 1)), "its tools, wearing");
        assert!(!card.cells.iter().any(|c| c.cargo == Cargo::Tools));
    }

    /// A building's health shows (siege-plan.md, B: "give helth bar to
    /// buildings, when clicked"): HEALTH on its pinned card, in hundredths;
    /// and torn at, the damaged sign over it with how much is left - over
    /// the town hall too, which has no card to say it.
    #[test]
    fn a_buildings_health_is_on_its_card_and_damage_is_its_sign() {
        use crate::sim::building::Pose;
        // (A hall and a house, each struck so hard; the house's bar, and both their signs.)
        let health = |house_blow: f32, hall_blow: f32| {
            let mut game = Game::with_world(crate::world::World::blank(512), 3);
            game.autonomy = false;
            let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
            let house = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
            if house_blow > 0.0 {
                game.batter(house, house_blow);
                game.batter(hall, hall_blow);
            }
            let s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
            let bar = s.card(house, true).expect("the house's card").rows.iter().find_map(|r| match r {
                card::Row::Bar(l, have, room) if l == "HEALTH" => Some((*have, *room)),
                _ => None,
            });
            let sign = |i: u16| s.trouble(i, s.game.buildings[i as usize].as_ref().unwrap()).map(|t| t.1);
            (bar, sign(house), sign(hall))
        };
        assert_eq!(health(0.0, 0.0), (Some((100, 100)), None, None), "whole: no sign");
        let (bar, house_sign, hall_sign) = health(0.5, 0.25);
        assert_eq!(bar, Some((50, 100)));
        assert_eq!(house_sign.as_deref(), Some("DAMAGED: 50% LEFT"));
        assert_eq!(hall_sign.as_deref(), Some("DAMAGED: 99% LEFT"), "the hall's first blow takes what a tick allows");
    }

    /// A house's card: its people as pips, an empty pantry as the no-food
    /// sign; pointed at, the pips and the words. A site's: its builders as
    /// pips and how far built, both on its hover card too.
    #[test]
    fn house_and_site_cards_are_pictures() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let house = game.place_built(Pose { mirror: false, span: 0, kind: Kind::House, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
        let site = game.place(Pose { mirror: false, span: 0, kind: Kind::House, x: 330.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        if let Some(b) = game.buildings[house as usize].as_mut() {
            b.residents = 2;
            b.goods.iter_mut().for_each(|g| *g = 0);
        }
        let s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let pinned = s.card(house, true).expect("the house's card");
        assert!(matches!(pinned.rows.first(), Some(card::Row::Pips(..))), "its people first, as pips");
        assert!(pinned.rows.iter().any(|r| matches!(r, card::Row::Signs(v) if v.iter().any(|(t, l)| *t == status::Trouble::Short(Cargo::Food) && l == "NO FOOD"))), "no food: its sign, said once");
        let glance = s.card(house, false).expect("its hover card");
        assert!(matches!(glance.rows.first(), Some(card::Row::Pips(..))) && glance.rows.iter().any(|r| matches!(r, card::Row::Line(l, _) if l == "NO FOOD")), "pointed at: the pips and the words");
        let site_card = s.card(site, false).expect("the site's hover card");
        assert!(site_card.rows.iter().any(|r| matches!(r, card::Row::Pips(..))) && site_card.rows.iter().any(|r| matches!(r, card::Row::Built(0))), "builders and how far built");
    }

    /// The town plan's groups are icons with their names in tips, and so are
    /// a town planner's zones on its panel.
    #[test]
    fn the_town_plan_names_its_icons_in_tips() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let planner = game.plan_by_hall().unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let tips = |p: army::ArmyPanel| (p.x..p.x + p.w).flat_map(|mx| (p.y..p.y + p.h).map(move |my| (mx, my))).filter_map(|(mx, my)| p.tip_at(mx, my)).collect::<Vec<String>>();
        s.pinned = Some(hall);
        assert!(tips(s.plan_panel(480, 270).expect("the town plan")).iter().any(|t| t.starts_with("FOOD - ")), "food by its icon");
        s.pinned = Some(planner);
        assert!(tips(s.planner_panel().expect("the planner's panel")).iter().any(|t| t.starts_with("HOMES - ")), "homes by the build menu's tab");
    }

    /// A click on the town hall pins its card though its settlers crowd
    /// round it (the nearest of them took the click before). No build area
    /// is ringed: the hall plans none since 2026-11-27 (ringed in gold
    /// while pinned from 2026-11-24).
    #[test]
    fn a_click_on_the_crowded_hall_pins_it() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.add_settlers(20);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 8 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mouse = |at: (i32, i32), press: bool| Input { mx: at.0, my: at.1, world_mouse: Some(at), left_pressed: press, left_down: press, ..Default::default() };
        let on_hall = s.cam.to_frame(w, h, 256.0, 256.0);
        s.frame(&mouse(on_hall, true), 0.0, &mut world, &mut ui);
        s.frame(&mouse(on_hall, false), 0.0, &mut world, &mut ui);
        assert_eq!(s.pinned, Some(hall), "the hall pinned (its plan), not a settler picked");
        s.frame(&mouse((w as i32 / 2, h as i32 - 20), false), 0.0, &mut world, &mut ui);
        let (rx, ry) = s.cam.to_frame(w, h, 256.0 + PLAN_REACH, 256.0);
        let px = world.px[ry as usize * w + rx as usize];
        let gold = art::pal::TRIM_LIGHT;
        assert!(!(0..3).all(|c| (px[c] as i32 - gold[c] as i32).abs() < 30), "no ring at {PLAN_REACH} px: {px:?}");
    }

    /// A click of the middle button - a drag of it moves the view - or
    /// Ctrl+C takes a building like the one pointed at in hand, turned the
    /// same; the one placed is a site set as the first is (the owner,
    /// 2026-12-03). One picked from the menu is not. And a click on a building
    /// with a villager on it is the building's.
    #[test]
    fn a_middle_click_copies_a_building_with_its_settings() {
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let pose = |kind, x, y| Pose { mirror: false, span: 0, kind, x, y, dx: 1.0, dy: 0.0 };
        game.place_built(pose(Kind::TownHall, 100.0, 256.0)).unwrap();
        let yard = game.place_built(pose(Kind::StorageYard, 256.0, 256.0)).unwrap();
        game.apply(Command::Bar(yard, Some(Cargo::Wood), true)).unwrap();
        game.apply(Command::StoreTarget(yard, Cargo::Stone, 40)).unwrap();
        game.add_settlers(1);
        (game.npcs[0].x, game.npcs[0].y) = (256.0, 256.0);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.paused = true;
        let (w, h) = (640, 360);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mut frame = |s: &mut Session, at: (i32, i32), how: &dyn Fn(&mut Input)| {
            let mut input = Input { mx: at.0, my: at.1, world_mouse: Some(at), middle: vec![Key::Copy], ..Default::default() };
            how(&mut input);
            s.frame(&input, 0.0, &mut world, &mut ui);
        };
        let on = s.cam.to_frame(w, h, 256.0, 256.0);
        frame(&mut s, on, &|i| (i.left_pressed, i.left_down) = (true, true));
        frame(&mut s, on, &|_| ());
        assert_eq!((s.pinned, s.watched), (Some(yard), None), "the yard, not the villager on it");
        // A drag moves the view, and copies nothing.
        frame(&mut s, on, &|i| i.middle_down = true);
        frame(&mut s, (on.0 + 9, on.1), &|i| i.middle_down = true);
        frame(&mut s, (on.0 + 9, on.1), &|_| ());
        assert!(s.tool == Tool::None, "a drag copies nothing");
        // A click: one in hand, placed beside it.
        let on = s.cam.to_frame(w, h, 256.0, 256.0);
        frame(&mut s, on, &|i| i.middle_down = true);
        frame(&mut s, on, &|_| ());
        assert!(s.tool == Tool::Build(Kind::StorageYard) && s.angle == 0.0, "a yard in hand, turned as the first");
        let mut place = |s: &mut Session, y: f32| {
            let there = s.cam.to_frame(w, h, 256.0, y);
            frame(s, there, &|i| (i.left_pressed, i.left_down) = (true, true));
            frame(s, there, &|_| ());
            let b = s.game.buildings.iter().flatten().max_by_key(|b| b.serial).unwrap();
            assert!(!b.built && (b.pose.y - y).abs() < 2.0, "a site there");
            (b.barred[Cargo::Wood as usize], b.targets[Cargo::Stone as usize])
        };
        assert_eq!(place(&mut s, 340.0), (true, 40), "set as the first");
        s.tool = Tool::None;
        s.pick(Tool::Build(Kind::StorageYard));
        assert_eq!(place(&mut s, 172.0), (false, 0), "one from the menu is not");
        // By the keyboard too.
        s.tool = Tool::None;
        let there = s.cam.to_frame(w, h, 256.0, 256.0);
        frame(&mut s, there, &|i| i.keys = vec![Key::Copy]);
        assert!(s.tool == Tool::Build(Kind::StorageYard), "and by its key");
    }

    /// A click on a tower is the tower's - its card and its panel - never
    /// that of its crew or the villagers up on it (the owner, 2026-11-30).
    #[test]
    fn a_click_on_a_manned_tower_pins_it() {
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        (game.autonomy, game.camping) = (false, false);
        let pose = |kind, x, y| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        game.place_built(pose(Kind::TownHall, 150.0, 256.0)).unwrap();
        let t = game.place_built(pose(Kind::Tower, 350.0, 256.0)).unwrap();
        game.debug.instant_garrison = true;
        game.apply(Command::Crew(t, 4)).unwrap();
        game.add_settlers(1);
        // A villager on the platform, in sight, where the click falls; the
        // crew still indoors.
        let at = (354.0, 260.0);
        (game.npcs[0].x, game.npcs[0].y) = at;
        assert!(game.soldiers.len() == 4 && game.npcs[0].visible());
        let mut s = Session::with_game(game, Camera { x: 350.0, y: 256.0, zoom: 8 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mouse = |at: (i32, i32), press: bool| Input { mx: at.0, my: at.1, world_mouse: Some(at), left_pressed: press, left_down: press, ..Default::default() };
        let click = s.cam.to_frame(w, h, at.0, at.1);
        let mut clicked = |s: &mut Session, who: &str| {
            s.pinned = None;
            s.frame(&mouse(click, true), 0.0, &mut world, &mut ui);
            s.frame(&mouse(click, false), 0.0, &mut world, &mut ui);
            assert_eq!((s.pinned, s.picked.clone(), s.watched), (Some(t), Vec::new(), None), "{who} on it: the tower pinned, no company picked, nobody watched");
        };
        clicked(&mut s, "a villager");
        // And the crew up there with them.
        for x in s.game.soldiers.iter_mut() {
            (x.x, x.y, x.drilling) = (at.0, at.1, true);
        }
        assert!(s.company_at(at.0, at.1).is_some(), "the crew under the click");
        clicked(&mut s, "the crew");
    }

    /// A click on the town hall opens its town plan and nothing else - no
    /// card of its own, no town screen - and a second closes it; the house
    /// among the left-hand buttons opens the town screen clicked, not
    /// pointed at (the owner, 2026-11-29; shown while pointed at till
    /// 2026-11-30, the owner: "only opens if clicked not hover").
    #[test]
    fn the_hall_opens_its_plan_alone_and_the_house_shows_the_town() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let hall = game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 8 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mouse = |at: (i32, i32), press: bool| Input { mx: at.0, my: at.1, world_mouse: Some(at), left_pressed: press, left_down: press, ..Default::default() };
        // (Each step's UI pixels, for what is drawn.)
        let mut go = |s: &mut Session, at: (i32, i32), click: bool| {
            if click {
                s.frame(&mouse(at, true), 0.0, &mut world, &mut ui);
            }
            s.frame(&mouse(at, false), 0.0, &mut world, &mut ui);
            (ui.px.clone(), ui.w * ui.detail)
        };
        let on_hall = s.cam.to_frame(w, h, 256.0, 256.0);
        go(&mut s, on_hall, true);
        assert!(s.plan_panel(w as i32, h as i32).is_some() && s.pinned == Some(hall), "the plan opened");
        assert!(!s.card_shown(hall) && s.town_panel(w as i32, h as i32).is_none(), "and nothing else");
        go(&mut s, on_hall, true);
        assert!(s.plan_panel(w as i32, h as i32).is_none() && s.pinned.is_none(), "closed by a second click");
        let (bx, by, bw, bh) = side_buttons(h as i32)[0];
        let (house, away) = ((bx + bw / 2, by + bh / 2), (w as i32 - 40, h as i32 / 2));
        let town = |s: &Session| s.town_panel(w as i32, h as i32).map(|(x, y, tw, th, _)| (x, y, tw, th));
        go(&mut s, house, false);
        assert!(town(&s).is_none() && !s.people, "pointed at: nothing (the owner, 2026-11-30)");
        go(&mut s, house, true);
        go(&mut s, away, false);
        assert!(town(&s).is_some() && s.people, "clicked: kept open");
    }

    /// The people figure at the top bar's left shows its card on hover (the
    /// owner, 2026-12-10; on a click till then): kept while the mouse moves
    /// onto the card, whose last line clicked takes the view to where the
    /// latest loss was; gone once neither is pointed at.
    #[test]
    fn the_people_show_their_card_on_hover() {
        use crate::sim::building::Pose;
        use crate::sim::remember::{Loss, Lost};
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.losses.push(Lost { cause: Loss::Starved, tick: game.clock.tick, x: 100.0, y: 400.0 });
        game.starved += 1;
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mut go = |s: &mut Session, (mx, my): (i32, i32), press: bool, keys: Vec<Key>| {
            s.frame(&Input { mx, my, left_pressed: press, left_down: press, keys, ..Default::default() }, 0.0, &mut world, &mut ui);
        };
        // (The people figure, found by pointing along the bar.)
        let people = (0..60).map(|mx| (mx, 8)).find(|&at| {
            go(&mut s, at, false, vec![]);
            s.top_card_hover.get() == Some(TopCard::People)
        });
        let people = people.expect("the people in the top bar");
        go(&mut s, people, false, vec![]);
        assert_eq!(s.shown_card(), Some(TopCard::People), "shown on hover");
        go(&mut s, people, true, vec![]);
        go(&mut s, people, false, vec![]);
        assert!(s.top_card.is_none() && s.shown_card() == Some(TopCard::People), "a click pins nothing");
        let (x, y, cw, ch) = s.top_card_box.get().expect("drawn");
        assert!(x >= beside_side_buttons(), "clear of the left-hand buttons");
        let card = s.top_card_of(TopCard::People);
        let last = (y..y + ch).find(|&my| card.row_at(y, my) == Some(card.rows.len() - 1)).expect("its last line");
        go(&mut s, (people.0, y + 4), false, vec![]);
        assert_eq!(s.shown_card(), Some(TopCard::People), "kept straight under the figure");
        go(&mut s, (x + cw / 2, last), false, vec![]);
        assert_eq!(s.shown_card(), Some(TopCard::People), "kept on the card");
        go(&mut s, (x + cw / 2, last), true, vec![]);
        assert_eq!(((s.cam.x, s.cam.y), s.shown_card()), ((100.0, 400.0), Some(TopCard::People)), "the view at the loss, the card shown");
        go(&mut s, (300, 200), false, vec![]);
        assert!(s.shown_card().is_none(), "gone off it");
        // On a tall screen (a 4K one's UI) it ends above those buttons:
        // flush with the bar's left edge (the owner, 2026-12-02).
        let (mut world, mut ui) = (Frame::new(960, 540), Frame::layer(960, 540, crate::config::UI_DETAIL));
        s.top_card = Some(TopCard::People);
        s.frame(&Input { mx: 300, my: 200, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.top_card_box.get().map(|r| r.0), Some(2), "flush left on a tall screen");
    }

    /// The food's, the arms' and the other goods' tables and panels say
    /// which stores keep them and how full those are (the owner,
    /// 2026-11-30): the food the barns, the arms the armories - the yards
    /// while none stands - and the other goods the yards; a good of its own
    /// none.
    #[test]
    fn a_goods_group_says_how_full_its_stores_are() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let at = |kind: Kind, x: f32, y: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        // (The hall's own barn and yard, and a barn and a yard more.)
        game.place_built(at(Kind::TownHall, 256.0, 420.0)).unwrap();
        let arms: Vec<Cargo> = TOP_ARMS.to_vec();
        let (food, goods) = (store_fill(&game, &Cargo::EDIBLE).unwrap(), store_fill(&game, &TOP_OTHERS).unwrap());
        let barn = game.place_built(at(Kind::Warehouse, 150.0, 150.0)).unwrap();
        let yard = game.place_built(at(Kind::StorageYard, 350.0, 150.0)).unwrap();
        game.put(barn, Cargo::Grain, 250);
        game.put(yard, Cargo::Swords, 60);
        assert_eq!(store_fill(&game, &Cargo::EDIBLE), Some((Kind::Warehouse, food.1 + 250, food.2 + BARN_HOLDS)), "the barns");
        assert_eq!(store_fill(&game, &arms), Some((Kind::StorageYard, goods.1 + 60, goods.2 + YARD_HOLDS)), "the arms in the yards, no armory");
        assert_eq!(store_fill(&game, &TOP_OTHERS), store_fill(&game, &arms), "the other goods in the yards");
        assert_eq!(store_fill(&game, &[Cargo::Wood]), None, "a good of its own");
        // (A barrel in a barn: room for BARREL_ROOM more food.)
        game.put(barn, Cargo::Barrels, 1);
        assert_eq!(store_fill(&game, &Cargo::EDIBLE).unwrap().2, food.2 + BARN_HOLDS + BARREL_ROOM, "a barrel's room");
        let armory = game.place_built(at(Kind::Armory, 250.0, 300.0)).unwrap();
        game.put(armory, Cargo::Bows, 30);
        assert!(matches!(store_fill(&game, &arms), Some((Kind::Armory, 30, room)) if room > 0), "the armories, once one stands");
        assert_eq!(store_fill_line((Kind::Warehouse, 250, 1000)).0, "BARNS 25% FULL - 250 OF 1000");
        assert_eq!(store_fill_line((Kind::Armory, 0, 0)).0, "NO ARMORY YET");
    }

    /// The food in the top bar (the owner, 2026-11-29): pointed at, its
    /// table; clicked, the table gone and where it is made open under it;
    /// clicked again, that shut and the table back as it was.
    #[test]
    fn a_goods_figure_clicked_opens_its_panel_in_the_tables_place() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let mut go = |s: &mut Session, mx: i32, press: bool| {
            s.frame(&Input { mx, my: 8, left_pressed: press, left_down: press, ..Default::default() }, 0.0, &mut world, &mut ui);
            ui.px.clone()
        };
        let food = (0..w as i32).find(|&mx| {
            go(&mut s, mx, false);
            s.top_goods.borrow().as_deref() == Some(Cargo::EDIBLE.as_slice())
        });
        let food = food.expect("the food in the top bar");
        let table = go(&mut s, food, false);
        go(&mut s, food, true);
        let open = go(&mut s, food, false);
        assert_eq!(s.detail.as_deref(), Some(Cargo::EDIBLE.as_slice()), "a click opens the panel");
        assert!(open != table, "in the table's place");
        go(&mut s, food, true);
        assert!(s.detail.is_none(), "a second click shuts it");
        assert!(go(&mut s, food, false) == table, "and the table is back");
    }

    /// The statistics, taller than the room under them, scroll as a pinned
    /// card does (the owner, 2026-11-29: at 1920 x 1080 they ran off the
    /// screen): a scrollbar, the wheel over them scrolling them to the end
    /// and no further, and not zooming the map.
    #[test]
    fn the_statistics_scroll_when_too_tall() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        // (Some of every good: a line each.)
        for c in Cargo::ALL {
            game.set_stock(c, 5);
        }
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.stats = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (x, y, card, bar) = s.stats_panel(w as i32, h as i32).expect("open");
        let bar = bar.expect("too tall for the room: a scrollbar");
        assert!(y + bar.shown as i32 <= s.card_foot(x, card.size().0, w as i32, h as i32), "the band above the build menu");
        let zoom = s.cam.zoom;
        for _ in 0..card.size().1 {
            s.frame(&Input { mx: x + 30, my: y + 40, wheel: -1, ..Default::default() }, 0.0, &mut world, &mut ui);
        }
        assert_eq!((s.stats_first, s.cam.zoom), (bar.last(), zoom), "scrolled to the end, the map not zoomed");
    }

    #[test]
    fn magnified_and_painted_the_window_frame_keeps_the_light_under() {
        // (Magnified, the world is drawn into a frame of half the size and
        // copied up: the painting reads the light under it from the window's
        // frame, `Frame::under` - empty there, it panicked on its first row.)
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        (s.painted, s.magnified) = (true, true);
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        s.frame(&Input::default(), 0.0, &mut world, &mut ui);
        assert_eq!(world.under.len(), w * h);
    }

    /// Tab in a typed figure (the owner, 2026-12-06): sets it and types the
    /// field below, Shift and Tab the one above, round from the last to the
    /// first; the statistics scroll to the field; a store's list goes down
    /// its left column, then its right.
    #[test]
    fn tab_sets_the_figure_and_types_the_next() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        // (Some of every good: a line each, too many for the room.)
        for c in Cargo::ALL {
            game.set_stock(c, 5);
        }
        let barn = barn_by_hall(&game);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.stats = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let fields = s.fields(TARGET_TYPING);
        let (first, second, last) = (fields[0], fields[1], *fields.last().unwrap());
        let (mx, my) = s.target_spot(Cargo::ALL[first as usize], w as i32, h as i32).expect("the first good's field");
        s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        let tab = |s: &mut Session, typed: &[char], shift: bool, world: &mut Frame, ui: &mut Frame| {
            let typed = typed.iter().copied().chain(['\t']).collect();
            s.frame(&Input { mx: 400, my: 200, typed, shift, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx: 400, my: 200, ..Default::default() }, 0.0, world, ui);
            s.typing.as_ref().map(|t| (t.0, t.1, t.2.clone()))
        };
        assert_eq!(tab(&mut s, &['7', '5'], false, &mut world, &mut ui), Some((TARGET_TYPING, second, String::new())), "Tab: the next field");
        assert_eq!(s.game.min_target[first as usize], 75, "the figure set");
        assert_eq!(tab(&mut s, &[], true, &mut world, &mut ui), Some((TARGET_TYPING, first, String::new())), "Shift and Tab: the one above");
        assert_eq!(s.game.min_target[first as usize], 75, "nothing typed: left as it was");
        assert_eq!(tab(&mut s, &[], true, &mut world, &mut ui), Some((TARGET_TYPING, last, String::new())), "round to the last");
        let (_, _, card, bar) = s.stats_panel(w as i32, h as i32).expect("open");
        let (top, fh) = card.typing_span().expect("the last field on the card");
        let first = bar.expect("too tall: scrolled").first as i32;
        assert!(top >= first && top + fh <= first + bar.unwrap().shown as i32, "scrolled to it: {top}..{} not in {first}..", top + fh);
        s.frame(&Input { keys: vec![Key::Cancel], ..Default::default() }, 0.0, &mut world, &mut ui);
        // A store's list: its left column first, down.
        s.stats = false;
        s.pinned = Some(barn);
        let b = s.game.buildings[barn as usize].as_ref().unwrap();
        let card = s.store_card(b, barn, true);
        let list: Vec<u8> = card.cells.iter().filter(|c| c.kept.is_some()).map(|c| c.cargo as u8).collect();
        assert!(list.len() > 4, "a list of goods");
        s.typing = Some((STORE_TYPING, list[0], String::new()));
        assert_eq!(tab(&mut s, &[], false, &mut world, &mut ui), Some((STORE_TYPING, list[2], String::new())), "the good beneath, not beside");
    }

    /// The search fields (the owner, 2026-12-06): Ctrl+F gives the
    /// statistics' the keys, the letters typed leave only the goods whose
    /// name holds them - and move no view, pick nothing; Enter leaves the
    /// field with the list still searched, Escape clears it. A pinned
    /// barn's list has its own, and Ctrl+F goes to it first.
    #[test]
    fn the_long_lists_are_searched() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let barn = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Warehouse, x: 256.0, y: 340.0, dx: 0.0, dy: -1.0 }).unwrap();
        for c in [Cargo::Wood, Cargo::Stone, Cargo::Food] {
            game.set_stock(c, 5);
        }
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.stats = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let away = Input { mx: 240, my: 200, ..Default::default() };
        let tallies = |s: &Session| s.stats_card().rows.iter().filter_map(|r| if let card::Row::Tally { cargo, .. } = r { Some(*cargo) } else { None }).collect::<Vec<_>>();
        assert!(tallies(&s).len() >= 3);
        let cam = (s.cam.x, s.cam.y, s.speed);
        s.frame(&Input { typed: vec!['\u{6}'], ctrl: true, ..away.clone() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.finding, Some(0), "Ctrl+F: the statistics' field");
        s.frame(&Input { typed: vec!['W', 'O', 'X', '\u{8}'], pan: (1.0, 0.0), keys: vec![Key::Speed(2)], ..away.clone() }, 0.5, &mut world, &mut ui);
        assert_eq!((s.find[0].as_str(), tallies(&s)), ("WO", vec![Cargo::Wood]), "only the wood");
        assert_eq!((s.cam.x, s.cam.y, s.speed), cam, "the letters move no view, the keys set no speed");
        s.frame(&Input { keys: vec![Key::Confirm], ..away.clone() }, 0.0, &mut world, &mut ui);
        assert_eq!((s.finding, tallies(&s)), (None, vec![Cargo::Wood]), "Enter leaves it, searched still");
        s.frame(&Input { typed: vec!['\u{6}'], ctrl: true, ..away.clone() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { keys: vec![Key::Cancel], ..away.clone() }, 0.0, &mut world, &mut ui);
        assert!(s.finding.is_none() && s.find[0].is_empty() && tallies(&s).len() >= 3 && s.stats, "Escape clears it, the panel open still");
        // A pinned barn's list.
        s.pinned = Some(barn);
        let b = s.game.buildings[barn as usize].as_ref().unwrap();
        let (all, name) = (s.store_card(b, barn, true).cells.len(), s.store_card(b, barn, true).cells[0].cargo.name());
        s.frame(&Input { typed: vec!['\u{6}'], ctrl: true, ..away.clone() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { typed: name.chars().collect(), ..away.clone() }, 0.0, &mut world, &mut ui);
        let b = s.game.buildings[barn as usize].as_ref().unwrap();
        let left: Vec<Cargo> = s.store_card(b, barn, true).cells.iter().map(|c| c.cargo).collect();
        assert!(s.finding == Some(1) && all > 5 && !left.is_empty() && left.len() < all && left.iter().all(|c| c.name().contains(name)), "the barn's or yard's own: {left:?} of {all}");
        // A click elsewhere gives the keys back; one on a field takes them.
        let spot = |x: i32, y: i32, card: &card::Card| {
            let (cw, ch) = card.size();
            (y..y + ch).flat_map(|my| (x..x + cw).map(move |mx| (mx, my))).find(|&(mx, my)| card.find_at(x, y, mx, my)).expect("a search field")
        };
        let click = |s: &mut Session, (mx, my): (i32, i32), world: &mut Frame, ui: &mut Frame| s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
        click(&mut s, (240, 200), &mut world, &mut ui);
        assert_eq!(s.finding, None, "a click on the land");
        let (x, y, card, _) = s.stats_panel(w as i32, h as i32).expect("the statistics");
        click(&mut s, spot(x, y, &card), &mut world, &mut ui);
        assert_eq!(s.finding, Some(0), "the statistics' field clicked");
        s.stats = false;
        let (x, y, card) = s.pinned_card(w as i32).expect("the barn's card");
        click(&mut s, spot(x, y, &card), &mut world, &mut ui);
        assert_eq!((s.finding, s.pinned), (Some(1), Some(barn)), "the barn's field clicked");
    }

    /// A good's minimum target on the statistics (the owner, 2026-12-01):
    /// its field clicked takes a typed figure, Enter sets it.
    #[test]
    fn the_statistics_take_a_typed_min_target() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.set_stock(Cargo::Wood, 5);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.stats = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (mx, my) = s.target_spot(Cargo::Wood, w as i32, h as i32).expect("the wood's field");
        s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx, my, typed: vec!['7', '5'], keys: vec![Key::Confirm], ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.game.min_target[Cargo::Wood as usize], 75, "typed in");
        assert!(s.typing.is_none());
        // Its - and + (the owner, 2026-12-02): 10 a click.
        let click = |s: &mut Session, hit: card::OrderHit, world: &mut Frame, ui: &mut Frame| {
            let (mx, my) = s.target_hit_spot(Cargo::Wood, hit, w as i32, h as i32).expect("the wood's - and +");
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx, my, ..Default::default() }, 0.0, world, ui);
        };
        click(&mut s, card::OrderHit::More, &mut world, &mut ui);
        assert_eq!(s.game.min_target[Cargo::Wood as usize], 85, "+ adds 10");
        for _ in 0..10 {
            click(&mut s, card::OrderHit::Less, &mut world, &mut ui);
        }
        assert_eq!(s.game.min_target[Cargo::Wood as usize], 0, "- down to none, no lower");
        assert!(s.typing.is_none(), "- and + type nothing");
    }

    /// A tower pointed at shows every tower's reach: its own in gold, the
    /// others' paler, so the ground no bow covers shows (the owner,
    /// 2026-11-24).
    #[test]
    fn a_tower_pointed_at_shows_every_towers_reach() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 60.0, dx: 0.0, dy: 1.0 }).unwrap();
        for x in [200.0, 330.0] {
            game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tower, x, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        }
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 2 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let at = s.cam.to_frame(w, h, 200.0, 256.0);
        s.frame(&Input { mx: at.0, my: at.1, world_mouse: Some(at), ..Default::default() }, 0.0, &mut world, &mut ui);
        for (x, tone) in [(200.0, art::pal::TRIM_LIGHT), (330.0, [200, 170, 120])] {
            let (rx, ry) = s.cam.to_frame(w, h, x, 256.0 + BOW_RANGE * TOWER_REACH);
            let px = world.px[ry as usize * w + rx as usize];
            assert!((0..3).all(|c| (px[c] as i32 - tone[c] as i32).abs() < 30), "the ring of the tower at {x}: {px:?}, not {tone:?}");
        }
    }

    /// With a town planner or a tower in hand, every one's ring shows -
    /// a planner's site too - wherever the cursor is, off the map as well
    /// (the owner, 2026-11-24).
    #[test]
    fn rings_show_while_their_kind_is_in_hand() {
        use crate::sim::building::Pose;
        let at = |kind, x: f32, y: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        let town = || {
            let mut game = Game::with_world(crate::world::World::blank(2048), 3);
            game.autonomy = false;
            game.locks_off = true;
            game.place_built(at(Kind::TownHall, 1024.0, 1024.0)).unwrap();
            game.place(at(Kind::TownPlanner, 700.0, 1100.0)).expect("a planner's site");
            game.place_built(at(Kind::Tower, 1300.0, 1024.0)).unwrap();
            game
        };
        let pale = [200, 170, 120];
        for (kind, cam, ring) in [(Kind::TownPlanner, Camera { x: 1024.0, y: 1024.0, zoom: 8 }, (700.0, 1100.0 - PLAN_REACH)), (Kind::Tower, Camera { x: 1300.0, y: 1024.0, zoom: 2 }, (1300.0, 1024.0 + BOW_RANGE * TOWER_REACH))] {
            let mut s = Session::with_game(town(), cam);
            s.tool = Tool::Build(kind);
            let (w, h) = (480, 270);
            let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
            s.frame(&Input { mx: w as i32 / 2, my: 2, world_mouse: None, ..Default::default() }, 0.0, &mut world, &mut ui);
            let (rx, ry) = s.cam.to_frame(w, h, ring.0, ring.1);
            let px = world.px[ry as usize * w + rx as usize];
            assert!((0..3).all(|c| (px[c] as i32 - pale[c] as i32).abs() < 30), "{kind:?} in hand: the ring at {ring:?} is {px:?}");
        }
    }

    /// A town planner's site has its panel too: its build area set before
    /// it is built, the villagers building there only once it is (the
    /// owner, 2026-11-25) - a tab away, the site opening on its card (the
    /// owner, 2026-12-06; `a_site_opens_its_sites_card`).
    #[test]
    fn a_planners_site_can_be_set_before_it_is_built() {
        use crate::sim::building::Pose;
        use crate::sim::Command;
        let mut game = Game::with_world(crate::world::World::blank(2048), 3);
        game.autonomy = false;
        game.locks_off = true;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1024.0, y: 1024.0, dx: 0.0, dy: 1.0 }).unwrap();
        let site = game.place(Pose { mirror: false, span: 0, kind: Kind::TownPlanner, x: 1500.0, y: 1500.0, dx: 0.0, dy: 1.0 }).expect("a planner's site");
        let mut s = Session::with_game(game, Camera { x: 1500.0, y: 1500.0, zoom: 2 });
        s.pinned = Some(site);
        assert!(s.planner_panel().is_none(), "a site opens on its card");
        s.turn_tab(site);
        assert!(s.planner_panel().is_some(), "a site's panel, a tab away");
        s.game.apply(Command::Zone(site, 0, 40)).unwrap();
        assert_eq!(s.game.buildings[site as usize].as_ref().unwrap().zone[0], 40);
        assert_eq!(s.game.planner_at(1500.0, 1500.0), None, "not yet built: the villagers build nothing there");
        s.game.buildings[site as usize].as_mut().unwrap().built = true;
        assert_eq!(s.game.planner_at(1500.0, 1500.0), Some(site), "built: its ring holds");
    }

    /// The stone roads' slider is a paving yard's (the owner, 2026-11-27):
    /// the town plan has none; a yard's panel has it, 10 stone a day to
    /// begin with; clicked at its far end, 100; at its near end, none - and
    /// the town's road stone is what its built yards set aside; its card
    /// charts the stone used over seven days.
    #[test]
    fn a_paving_yard_sets_the_road_stone_on_its_panel() {
        use crate::sim::building::Pose;
        let pose = |kind: Kind, x: f32, y: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        let mut game = Game::with_world(crate::world::World::blank(2048), 3);
        game.autonomy = false;
        let hall = game.place_built(pose(Kind::TownHall, 1024.0, 1024.0)).unwrap();
        let mut s = Session::with_game(game, Camera { x: 1024.0, y: 1024.0, zoom: 2 });
        s.pinned = Some(hall);
        // (Every point of a panel a road slider answers at.)
        let roads = |p: &army::ArmyPanel| -> Vec<(i32, i32, army::ArmyAct)> {
            (p.y..p.y + p.h).flat_map(|my| (p.x..p.x + p.w).map(move |mx| (mx, my))).filter_map(|(mx, my)| p.hit(mx, my).filter(|a| matches!(a, army::ArmyAct::Roads(..))).map(|a| (mx, my, a))).collect()
        };
        assert!(roads(&s.plan_panel(1920, 1080).expect("the town plan")).is_empty(), "no roads slider on the town plan");
        assert_eq!(s.game.road_budget(), 0, "no yard, no road stone");
        let yard = s.game.place_built(pose(Kind::PavingYard, 1200.0, 1024.0)).unwrap();
        s.pinned = Some(yard);
        assert_eq!(s.game.buildings[yard as usize].as_ref().unwrap().road_stone, ROAD_BUDGET, "10 stone a day to begin with");
        let along = roads(&s.paving_panel().expect("the yard's panel"));
        assert!(!along.is_empty(), "its slider");
        // (Its two ends: the far one 100, the near one none.)
        let far = *along.iter().max_by_key(|a| a.0).unwrap();
        let near = *along.iter().min_by_key(|a| a.0).unwrap();
        for ((.., act), stone) in [(far, ROAD_BUDGET_MAX), (near, 0)] {
            assert!(matches!(act, army::ArmyAct::Roads(y, _) if y == yard), "the yard's own: {act:?}");
            s.army_act(act);
            assert_eq!(s.game.buildings[yard as usize].as_ref().unwrap().road_stone, stone);
        }
        s.army_act(army::ArmyAct::Roads(yard, 40));
        assert_eq!(s.game.road_budget(), 40, "the town's road stone, the yard's");
        // Its card charts the stone used, today's last (the owner, 2026-12-01).
        s.game.paved_today = 7;
        let card = s.card(yard, true).expect("the yard's card");
        let used = card.rows.iter().find_map(|r| match r {
            card::Row::Days { cargo: Cargo::Stone, what: "USED", days, .. } => Some(days[6]),
            _ => None,
        });
        assert_eq!(used, Some(7), "today's stone used charted last");
    }

    /// The town hall plans nothing (the owner, 2026-11-27: "town hall does
    /// not support auto build"): no build area round it, nor its box and
    /// sliders on the town plan. A town planner's "auto build" box is
    /// ticked from the start, and unticked its ring holds no more (the
    /// owner, 2026-11-26).
    #[test]
    fn only_a_town_planner_builds_of_itself() {
        use crate::sim::building::Pose;
        let pose = |kind: Kind, x: f32, y: f32| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        let mut game = Game::with_world(crate::world::World::blank(2048), 3);
        (game.autonomy, game.locks_off) = (false, true);
        let hall = game.place_built(pose(Kind::TownHall, 1024.0, 1024.0)).unwrap();
        assert_eq!(game.planner_at(1100.0, 1100.0), None, "nothing of the villagers' own round the hall");
        let planner = game.place_built(pose(Kind::TownPlanner, 1700.0, 1700.0)).unwrap();
        assert_eq!(game.planner_at(1700.0, 1700.0), Some(planner), "a town planner's ticked");
        let mut s = Session::with_game(game, Camera { x: 1024.0, y: 1024.0, zoom: 2 });
        s.pinned = Some(hall);
        assert!(s.army_button(1920, 1080, "AUTO BUILD").is_none(), "no box on the town plan");
        s.pinned = Some(planner);
        assert!(s.army_button(1920, 1080, "AUTO BUILD").is_some(), "the box on the planner's panel");
        s.army_act(army::ArmyAct::AutoBuild(planner, false));
        assert_eq!(s.game.planner_at(1700.0, 1700.0), None, "unticked: its ring holds no more");
    }

    /// A company struck out of the view is told of, once while the fight
    /// lasts; one struck in view is not; a lair found is not (since
    /// 2026-12-08). A notice's place is ringed on the minimap (the owner,
    /// 2026-12-05).
    #[test]
    fn a_company_struck_out_of_view_is_told_of() {
        use crate::sim::building::{Kind, Pose};
        let mut game = Game::with_world(crate::world::World::blank(2048), 3);
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 300.5, y: 300.5, dx: 0.0, dy: 1.0 }).unwrap();
        game.debug.instant_garrison = true;
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 300.5, y: 400.5, dx: 0.0, dy: -1.0 }).unwrap();
        for _ in 0..2 {
            game.apply(Command::Hire(g, 10, crate::sim::war::Arm::Sword)).unwrap();
        }
        let (far, near) = (game.companies[0].id, game.companies[1].id);
        game.apply(Command::Move(far, (1800.0, 1800.0))).unwrap();
        game.apply(Command::Move(near, (320.0, 320.0))).unwrap();
        let mut s = Session::with_game(game, Camera { x: 300.0, y: 300.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let titles = |s: &Session| s.notes.iter().map(|n| n.title.clone()).collect::<Vec<_>>();
        for _ in 0..3 {
            let now = s.game.clock.tick;
            s.game.companies.iter_mut().for_each(|c| (c.formed, c.struck, c.anchor) = (true, now, c.post));
            s.frame(&Input::default(), 0.1, &mut world, &mut ui);
        }
        assert_eq!(titles(&s), ["1ST SWORDSMEN UNDER ATTACK"], "the one out of view, told once");
        assert_eq!(s.notes[0].at, Some(s.game.companies[0].anchor), "a click takes the view to it");
        s.game.lairs.push(crate::sim::lair::Lair { at: (1500.0, 300.0), asleep: vec![crate::sim::dead::Skeleton::new(90_000, 1500.0, 300.0, crate::sim::dead::DeadKind::Skeleton)], found: true, ..Default::default() });
        for _ in 0..2 {
            s.frame(&Input::default(), 0.1, &mut world, &mut ui);
        }
        assert_eq!(titles(&s), ["1ST SWORDSMEN UNDER ATTACK"], "a lair found: no notice");
    }

    /// The notice that the dead have come closes by itself after
    /// DEAD_NOTE_SECS; one without a timer stays (the owner, 2026-11-26).
    #[test]
    fn the_dead_notice_closes_after_ten_seconds() {
        let mut s = Session::with_game(Game::with_world(crate::world::World::blank(512), 3), Camera { x: 256.0, y: 256.0, zoom: 2 });
        s.notes.push(Note { title: "THE DEAD HAVE COME".to_string(), line: String::new(), warn: true, at: None, left: Some(DEAD_NOTE_SECS) });
        s.notes.push(Note { title: "A TRADER HAS COME".to_string(), line: String::new(), warn: false, at: None, left: None });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        s.frame(&Input::default(), 6.0, &mut world, &mut ui);
        assert_eq!(s.notes.len(), 2, "both up after six seconds");
        s.frame(&Input::default(), 5.0, &mut world, &mut ui);
        assert_eq!(s.notes.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), ["A TRADER HAS COME"], "the dead's gone after eleven, the trader's stays");
    }

    /// A hauler has no ring; a store and a garrison still do (the owner,
    /// 2026-11-26).
    #[test]
    fn a_hauler_has_no_ring() {
        let s = Session::with_game(Game::with_world(crate::world::World::blank(512), 3), Camera { x: 256.0, y: 256.0, zoom: 2 });
        assert_eq!(s.reach(Kind::Logistics, (256.0, 256.0), None), None);
        assert_eq!(s.reach(Kind::Warehouse, (256.0, 256.0), None), Some(STORE_REACH));
        assert_eq!(s.reach(Kind::Garrison, (256.0, 256.0), None), Some(GUARD_REACH));
    }

    /// The top bar's skull clicked goes to each group of the dead in turn,
    /// the biggest first, and round again (the owner, 2026-11-25).
    #[test]
    fn the_skull_goes_to_each_group_of_the_dead() {
        use crate::sim::building::Pose;
        use crate::sim::dead::{DeadKind, Skeleton};
        let mut game = Game::with_world(crate::world::World::blank(1024), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.0, y: 512.0, dx: 0.0, dy: 1.0 }).unwrap();
        // Three groups: five in the north-east, three in the south-west, one alone in the south-east.
        game.debug.no_fog = true;
        for (k, (x, y)) in [(800.0, 200.0), (810.0, 205.0), (820.0, 195.0), (805.0, 215.0), (790.0, 190.0), (200.0, 800.0), (210.0, 810.0), (190.0, 805.0), (850.0, 850.0)].into_iter().enumerate() {
            game.skeletons.push(Skeleton::new(k as u32, x, y, DeadKind::Skeleton));
        }
        let mut s = Session::with_game(game, Camera { x: 512.0, y: 512.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let at = |mx: i32, press: bool| Input { mx, my: 8, left_pressed: press, left_down: press, ..Default::default() };
        // (Found by pointing along the top bar.)
        let skull = (0..w as i32).find(|&mx| {
            s.frame(&at(mx, false), 0.0, &mut world, &mut ui);
            s.top_dead.get()
        });
        let skull = skull.expect("the skull in the top bar");
        let mut seen = Vec::new();
        for _ in 0..4 {
            s.frame(&at(skull, true), 0.0, &mut world, &mut ui);
            s.frame(&at(skull, false), 0.0, &mut world, &mut ui);
            seen.push((s.cam.x.round(), s.cam.y.round()));
        }
        assert_eq!(seen, vec![(805.0, 201.0), (200.0, 805.0), (850.0, 850.0), (805.0, 201.0)], "the five, the three, the one, the five again");
    }

    /// Every build menu entry and the town hall's button has its own picture,
    /// found by its name (the owner, 2026-11-26: by place, the bridge showed
    /// a graveyard and the town planner a fire brigade).
    #[test]
    fn every_menu_entry_has_its_own_picture() {
        let tools: Vec<Tool> = MENU.iter().flat_map(|(_, items)| items.iter().copied()).chain([HALL_BUTTON]).collect();
        let mut seen = std::collections::HashSet::new();
        for &tool in &tools {
            let name = picture_name(tool);
            assert!(art::BUILDING_NAMES.contains(&name), "a picture for {}: {name:?}", tool_name(tool));
            assert!(seen.insert(name), "{name} shown for two entries");
        }
        assert_eq!(picture_name(Tool::Build(Kind::Bridge)), "bridge");
        assert_eq!(art::BUILDING_NAMES[menu_picture(Tool::Build(Kind::TownPlanner))], "town_planner");
    }

    /// A game whose hall is still to be placed starts with it in hand (the owner,
    /// 2026-11-26) and the minimap up, a click on it moving the view and placing nothing
    /// (2026-12-04); a game loaded starts with nothing in hand.
    #[test]
    fn a_new_game_starts_with_the_town_hall_in_hand() {
        let mut s = Session::start(&Setup::plain(1024, 3));
        assert!(s.tool == HALL_BUTTON, "the town hall in hand");
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (x, y, side, _) = s.minimap_rect(w as i32, h as i32);
        let was = (s.cam.x, s.cam.y);
        s.frame(&Input { mx: x + side / 4, my: y + side / 4, left_pressed: true, left_down: true, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert!((s.cam.x, s.cam.y) != was && s.game.hall.is_none(), "the minimap moves the view, and places no hall");
        let game = Game::with_world(crate::world::World::blank(512), 3);
        assert!(Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 }).tool == Tool::None, "nothing in hand otherwise");
    }

    /// The top bar's tips lie over a pinned card (the owner, 2026-11-26): a
    /// good pointed at in the top bar shows its table the same with the
    /// barn's card pinned beneath it as with none.
    #[test]
    fn the_top_bars_tips_lie_over_a_pinned_card() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let barn = barn_by_hall(&game);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let at = |mx: i32| Input { mx, my: 8, ..Default::default() };
        // (A good in the top bar, found by pointing along it from the right:
        // its table reaches over the card at the right.)
        let good = (0..w as i32).rev().find(|&mx| {
            s.frame(&at(mx), 0.0, &mut world, &mut ui);
            s.top_goods.borrow().is_some()
        });
        let good = good.expect("a good in the top bar");
        let mut shot = |s: &mut Session, mx: i32, pinned: bool| {
            s.pinned = pinned.then_some(barn);
            s.frame(&at(mx), 0.0, &mut world, &mut ui);
            ui.px.clone()
        };
        let (bare, table) = (shot(&mut s, 0, false), shot(&mut s, good, false));
        let (card, both) = (shot(&mut s, 0, true), shot(&mut s, good, true));
        // The table's pixels: where pointing at the good changes the screen.
        let mine: Vec<usize> = (0..table.len()).filter(|&i| table[i] != bare[i]).collect();
        assert!(mine.iter().any(|&i| card[i] != bare[i]), "the card lies where the table does (else this shows nothing)");
        assert!(mine.iter().all(|&i| both[i] == table[i]), "the table over the card, as without it");
    }

    /// Where someone dies a small skull floats up and fades out (the owner,
    /// 2026-11-29; a skull on a plate for a day till then): there at once,
    /// higher and fainter LOSS_MARK_TICKS / 4 * 3 on, gone after
    /// LOSS_MARK_TICKS; none for old age, nor for one who moved away.
    #[test]
    fn a_skull_floats_up_and_fades_where_someone_died() {
        use crate::sim::remember::{Loss, Lost};
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.clock.tick = 1_000;
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (480usize, 270usize);
        // What is painted for a loss of `cause`, `age` ticks old: its top
        // row and how much of it there is (the alphas summed).
        let mut drawn = |cause: Loss, age: u64| {
            s.game.losses = vec![Lost { cause, tick: 1_000 - age, x: 256.0, y: 256.0 }];
            let mut frame = Frame::layer(w, h, 1);
            s.draw_losses(&mut frame, w, h);
            let px: Vec<(usize, u32)> = frame.bytes().chunks(4).enumerate().filter(|(_, p)| p[3] > 0).map(|(i, p)| (i / w, p[3] as u32)).collect();
            (px.first().map(|p| p.0), px.iter().map(|p| p.1).sum::<u32>())
        };
        let (fresh, later) = (drawn(Loss::Killed, 0), drawn(Loss::Fell, LOSS_MARK_TICKS * 3 / 4));
        assert!(fresh.0.is_some(), "a skull where they died");
        assert!(later.0.unwrap() + 5 <= fresh.0.unwrap(), "higher later: row {:?}, {:?} at first", later.0, fresh.0);
        assert!(later.1 * 3 <= fresh.1 * 2 && later.1 > 0, "and fainter: {} of {}", later.1, fresh.1);
        assert_eq!(drawn(Loss::Starved, LOSS_MARK_TICKS).0, None, "gone after LOSS_MARK_TICKS");
        assert_eq!(drawn(Loss::OldAge, 0).0, None, "none for old age");
        assert_eq!(drawn(Loss::MovedAway, 0).0, None, "none for one who moved away");
    }

    /// On the war map a skull marks where the next wave rises (the owner,
    /// 2026-11-27): the first raids come from the east, so with the view on
    /// the town it is not shown (pinned to the view's edge till 2026-11-27);
    /// with the view on the spot, it stands on it, and pointed at tells the
    /// day and the side; with the war map off, none.
    #[test]
    fn a_skull_marks_where_the_next_wave_rises() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(1024), 3);
        game.autonomy = false;
        game.raids = true;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 300.0, y: 512.0, dx: 0.0, dy: 1.0 }).unwrap();
        // (The dead's way to the town worked out: the spot is on it.)
        for _ in 0..crate::config::FAR_REFRESH_TICKS + crate::config::FAR_INSTALL_DELAY + 40 {
            game.tick();
        }
        let spots = game.next_wave_spots();
        assert_eq!(spots.len(), 1, "one spot: {spots:?}");
        let (sx, sy) = spots[0];
        assert!(sx > 900.0 && (sy - 512.0).abs() < 40.0, "on the east edge, level with the town: ({sx}, {sy})");
        let mut s = Session::with_game(game, Camera { x: 300.0, y: 512.0, zoom: 1 });
        s.renderer.war_map = true;
        let (w, h) = (480usize, 270usize);
        let ui = (w as i32, h as i32);
        let size = art::TOP_ICON + 4;
        // Off in the east, out of view: no skull at the view's edge.
        assert!(s.wave_skulls(ui, w, h).is_empty(), "none while the spot is out of view");
        // In view: on the spot itself; pointed at, the day and the side.
        s.cam = Camera { x: sx - 100.0, y: sy, zoom: 1 };
        let on = s.wave_skulls(ui, w, h);
        let (fx, fy) = s.cam.to_frame(w, h, sx, sy);
        assert_eq!(on, vec![(fx - size / 2, fy - size / 2)], "on the spot");
        let mut frame = Frame::new(w, h);
        let line = s.draw_wave_skulls(&mut frame, w, h, (on[0].0 + 2, on[0].1 + 2));
        assert!(line.as_deref().is_some_and(|l| l.contains("NEXT WAVE") && l.contains("FROM THE EAST")), "its tip: {line:?}");
        // The war map off: no skull.
        s.renderer.war_map = false;
        assert!(s.wave_skulls(ui, w, h).is_empty(), "none with the war map off");
    }

    /// The war map's button under the gear (the owner, 2026-11-26): clicked,
    /// the war map goes off; clicked again, on - as T does.
    #[test]
    fn the_war_map_button_turns_it_off_and_on() {
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.renderer.war_map = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (bx, by, bw, bh) = war_map_button(w as i32);
        let at = |press: bool| Input { mx: bx + bw / 2, my: by + bh / 2, left_pressed: press, left_down: press, ..Default::default() };
        let mut click = |s: &mut Session| {
            s.frame(&at(true), 0.0, &mut world, &mut ui);
            s.frame(&at(false), 0.0, &mut world, &mut ui);
            s.renderer.war_map
        };
        assert!(!click(&mut s), "off");
        assert!(click(&mut s), "on again");
    }

    /// The necromancers on the map have their own figure in the top bar,
    /// their count (the owner, 2026-11-25), none while there are none; a
    /// click goes to each in turn.
    #[test]
    fn the_necromancers_are_counted_in_the_top_bar() {
        use crate::sim::building::Pose;
        use crate::sim::dead::{DeadKind, Skeleton};
        let mut game = Game::with_world(crate::world::World::blank(1024), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.0, y: 512.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.skeletons.push(Skeleton::new(0, 300.0, 300.0, DeadKind::Skeleton));
        let mut s = Session::with_game(game, Camera { x: 512.0, y: 512.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let at = |mx: i32, press: bool| Input { mx, my: 8, left_pressed: press, left_down: press, ..Default::default() };
        let find = |s: &mut Session, world: &mut Frame, ui: &mut Frame| (0..w as i32).find(|&mx| {
            s.frame(&at(mx, false), 0.0, world, ui);
            s.top_necro.get()
        });
        assert!(find(&mut s, &mut world, &mut ui).is_none(), "no necromancer, no figure");
        for (k, (x, y)) in [(800.0, 200.0), (200.0, 800.0)].into_iter().enumerate() {
            s.game.skeletons.push(Skeleton::new(10 + k as u32, x, y, DeadKind::Necromancer));
        }
        let mx = find(&mut s, &mut world, &mut ui).expect("the necromancers' figure in the top bar");
        let mut seen = Vec::new();
        for _ in 0..2 {
            s.frame(&at(mx, true), 0.0, &mut world, &mut ui);
            s.frame(&at(mx, false), 0.0, &mut world, &mut ui);
            seen.push((s.cam.x.round(), s.cam.y.round()));
        }
        assert_eq!(seen, vec![(800.0, 200.0), (200.0, 800.0)], "a click goes to each");
    }

    /// A workshop that makes to order keeps its card's layout when an order
    /// is given (the owner, 2026-11-29: a woodwright built, an order made,
    /// everything shifted down): the band and the chart are there before
    /// the first order, so the order rows under them stay where they were.
    #[test]
    fn an_order_does_not_shift_the_workshops_card() {
        use crate::sim::building::Pose;
        for kind in [Kind::Woodwright, Kind::Weaponsmith, Kind::Arrowsmith, Kind::Carpenter, Kind::Leatherworker] {
            let mut game = Game::with_world(crate::world::World::blank(512), 3);
            game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
            let shop = game.place_built(Pose { mirror: false, span: 0, kind, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
            let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
            let size = |s: &Session| s.card(shop, true).expect("its card").size();
            let before = size(&s);
            let _ = s.game.apply(Command::MakeOrder(shop, crate::sim::order_goods(kind)[0], 5));
            assert_eq!(size(&s), before, "{kind:?}: the card as it was, an order given");
        }
    }

    /// Arrows are shown and typed by the arrow, kept by the sheaf (the
    /// owner, 2026-11-24): 45 typed into an arrowsmith's order is three
    /// sheaves, shown as 60; a store's three sheaves are 60 in its tip.
    #[test]
    fn arrows_are_counted_by_the_arrow() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let smith = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Arrowsmith, x: 200.0, y: 330.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.pinned = Some(smith);
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let k = crate::sim::order_goods(Kind::Arrowsmith).iter().position(|&c| c == Cargo::Arrows).unwrap();
        s.typing = Some((ORDER_TYPING, k as u8, "45".to_string()));
        s.frame(&Input { mx: 5, my: 100, keys: vec![Key::Confirm], ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.game.buildings[smith as usize].as_ref().unwrap().orders[k], 3, "45 arrows ordered: three sheaves");
        let (x, y, card) = s.pinned_card(w as i32).expect("the arrowsmith's card");
        let (cw, ch) = card.size();
        let tip = (x..x + cw).flat_map(|mx| (y..y + ch).map(move |my| (mx, my))).filter_map(|(mx, my)| s.card_tip(&card, x, y, mx, my)).find(|t| t[0].starts_with("ARROWS - "));
        assert!(tip.as_ref().is_some_and(|t| t[0].ends_with("60 MORE ORDERED")), "the order shown by the arrow: {tip:?}");
    }

    /// The statistics are a line a good: its tip names it, with what is in
    /// store and what was made.
    #[test]
    fn statistics_name_each_good_in_its_tip() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let card = s.stats_card();
        let (w, h) = card.size();
        let tips: Vec<String> = (0..h).filter_map(|my| s.card_tip(&card, 0, 0, w / 2, my)).map(|t| t[0].clone()).collect();
        assert!(card.rows.iter().any(|r| matches!(r, card::Row::Tally { cargo: Cargo::Wood, .. })), "the wood the town holds");
        assert!(tips.iter().any(|t| t.starts_with("WOOD - ") && t.ends_with("IN STORE")), "named in its tip: {tips:?}");
    }

    /// A forager's card charts the food it gathers, today's so far last,
    /// and so does the statistics panel (the owner, 2026-11-24: a mine
    /// that worked looked idle with only whole days shown).
    #[test]
    fn a_foragers_days_end_with_today() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let hut = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Forager, x: 150.0, y: 350.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.buildings[hut as usize].as_mut().unwrap().count_made(Cargo::Food, 3);
        let s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let card = s.card(hut, true).expect("the forager's card");
        let days = card.rows.iter().find_map(|r| match r {
            card::Row::Days { cargo: Cargo::Food, days, .. } => Some(*days),
            _ => None,
        });
        assert_eq!(days.map(|d| d[6]), Some(3), "its food charted, today's 3 last");
        let tally = s.stats_card().rows.iter().find_map(|r| match r {
            card::Row::Tally { cargo: Cargo::Food, days, .. } => Some(days[6]),
            _ => None,
        });
        assert_eq!(tally, Some(3), "the town's food made today counts the forager's");
    }

    /// A mine's card shows its horses as its tools: the hay they eat, and
    /// +30% while a fed pair walks the gin, nothing without (the owner,
    /// 2026-11-24).
    #[test]
    fn a_mines_horses_are_shown_as_its_tools() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        // (A mine stands on a node of its ore.)
        game.world.nodes.push((150.0, 350.0, Kind::Mine.quarries().unwrap()));
        let mine = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Mine, x: 150.0, y: 350.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let horses = |s: &Session| {
            s.card(mine, true).unwrap().rows.iter().find_map(|r| match r {
                card::Row::Recipe { from, work: card::Work::Horses { pace, .. }, .. } => Some((from[0].cargo, *pace)),
                _ => None,
            })
        };
        assert_eq!(horses(&s), Some((Cargo::Hay, 0)), "no horses yet: no boost");
        let b = s.game.buildings[mine as usize].as_mut().unwrap();
        (b.horses, b.horsed) = (2, true);
        assert_eq!(horses(&s), Some((Cargo::Hay, 30)), "a fed pair: +30%");
    }

    /// The war panel's figures are marks with tips: the first line's first
    /// is the soldiers, and the losses' line says what was lost.
    #[test]
    fn the_war_panel_marks_have_tips() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.war = true;
        let (x, y, w, h) = s.war_panel(480, 270).expect("the war panel");
        let tips: Vec<String> = (y..y + h).step_by(LINE as usize).filter_map(|my| s.war_tip(480, 270, x + 4, my + 2)).map(|t| t[0].clone()).collect();
        assert!(tips.first().is_some_and(|t| t.starts_with("SOLDIERS")), "the soldiers first: {tips:?}");
        assert!(tips.iter().any(|t| t.starts_with("SOLDIERS FALLEN")), "what was lost: {tips:?}");
        assert!(s.war_tip(480, 270, x + w + 5, y + 3).is_none(), "none off the panel");
    }

    /// What the build menu says of a building is one short line (the owner,
    /// 2026-12-04), so its tip keeps beside the list.
    #[test]
    fn the_build_menu_says_one_short_line() {
        for tool in MENU.iter().flat_map(|(_, tools)| tools.iter()) {
            if let Tool::Build(kind) = tool {
                let says = kind_makes(*kind);
                assert!(text_width(says) <= 200, "{}: {says}", kind.name());
            }
        }
    }

    /// The town screen is a card: its WAR button opens the war panel, its
    /// WORK ORDER button the work order; its figures have tips.
    #[test]
    fn the_town_screen_buttons_open_their_panels() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.add_settlers(1);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.people = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (x, y, tw, th, card) = s.town_panel(w as i32, h as i32).expect("the town screen");
        let spot = |k: usize| (x..x + tw).flat_map(|mx| (y..y + th).map(move |my| (mx, my))).find(|&(mx, my)| card.choice_at(x, y, mx, my) == Some(k)).expect("the button");
        let (wy, oy) = (spot(0), spot(1));
        let click = |s: &mut Session, (mx, my): (i32, i32), world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx, my, ..Default::default() }, 0.0, world, ui);
        };
        click(&mut s, oy, &mut world, &mut ui);
        assert!(s.orders, "the work order opened");
        click(&mut s, wy, &mut world, &mut ui);
        assert!(s.war, "the war panel opened");
        let tip = (x..x + tw).flat_map(|mx| (y..y + th).map(move |my| (mx, my))).find_map(|(mx, my)| s.card_tip(&card, x, y, mx, my));
        assert!(tip.is_some_and(|t| t[0].starts_with("PEOPLE")), "the first figure's tip: the people");
    }

    /// The town screen's population lock: the padlock locks it (the cap the
    /// villagers rounded up to 100), + and - move the cap by 100, the
    /// figure clicked takes a typed cap, and the padlock opens it again.
    #[test]
    fn the_town_screen_locks_the_population() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.add_settlers(1);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.people = true;
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        let (x, y, tw, th, card) = s.town_panel(w as i32, h as i32).expect("the town screen");
        let spot = |hit: card::OrderHit| (x..x + tw).flat_map(|mx| (y..y + th).map(move |my| (mx, my))).find(|&(mx, my)| card.cap_at(x, y, mx, my) == Some(hit)).expect("a spot on the lock's row");
        let (lock, less, more, field) = (spot(card::OrderHit::Name), spot(card::OrderHit::Less), spot(card::OrderHit::More), spot(card::OrderHit::Field));
        let click = |s: &mut Session, (mx, my): (i32, i32), world: &mut Frame, ui: &mut Frame| {
            s.frame(&Input { mx, my, left_pressed: true, left_down: true, ..Default::default() }, 0.0, world, ui);
            s.frame(&Input { mx, my, ..Default::default() }, 0.0, world, ui);
        };
        click(&mut s, lock, &mut world, &mut ui);
        assert!(s.game.pop_locked && s.game.pop_cap == 100, "locked at 100");
        click(&mut s, more, &mut world, &mut ui);
        click(&mut s, more, &mut world, &mut ui);
        click(&mut s, less, &mut world, &mut ui);
        assert_eq!(s.game.pop_cap, 200);
        click(&mut s, field, &mut world, &mut ui);
        s.frame(&Input { typed: vec!['4', '5', '0'], keys: vec![Key::Confirm], ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.game.pop_cap, 450, "typed in");
        assert!(s.typing.is_none());
        let (lx, ly) = lock;
        assert!(s.card_tip(&card, x, y, lx, ly).is_some_and(|t| t[0].starts_with("POPULATION")), "its tip");
        click(&mut s, lock, &mut world, &mut ui);
        assert!(!s.game.pop_locked, "opened again");
    }

    /// The barn put up beside a town hall when it is founded (the hall
    /// itself holds nothing since 2026-11-29).
    fn barn_by_hall(game: &Game) -> u16 {
        game.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.kind() == Kind::Warehouse)).expect("the hall's barn") as u16
    }

    /// A building's card pinned is held (the owner, 2026-11-24): pinned by
    /// the pin beside its X, the hall's card stays; a store clicked opens
    /// its card beside it, the two apart; a good clicked on the held card
    /// still sets its flow there; Esc closes the other card, never the held
    /// one; the held one's X closes it.
    #[test]
    fn a_held_card_stays_and_the_next_opens_beside_it() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let barn = barn_by_hall(&game);
        let yard = game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 380.0, y: 300.0, dx: -1.0, dy: 0.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (fw, fh) = (640, 360);
        let (mut world, mut ui) = (Frame::new(fw, fh), Frame::layer(fw, fh, crate::config::UI_DETAIL));
        let mut at = |s: &mut Session, mx: i32, my: i32, press: bool, keys: Vec<Key>| s.frame(&Input { mx, my, left_pressed: press, left_down: press, keys, ..Default::default() }, 0.0, &mut world, &mut ui);
        let mid = |(x, y, w, h): (i32, i32, i32, i32)| (x + w / 2, y + h / 2);
        s.pinned = Some(barn);
        at(&mut s, 5, 300, false, vec![]);
        let pin = s.pins.borrow().iter().find(|r| r.1 == Close::Pinned).map(|r| r.0).expect("the barn card's pin");
        let (px, py) = mid(pin);
        at(&mut s, px, py, true, vec![]);
        assert_eq!((s.held, s.pinned), (Some(barn), None), "pinned: held");
        // A store clicked: its card opens beside the held one.
        s.pinned = Some(yard);
        at(&mut s, 5, 300, false, vec![]);
        let (hx, hy, held) = s.held_card(fw as i32).expect("the held card");
        let (ox, _, other) = s.pinned_card(fw as i32).expect("the yard's card");
        assert!(ox + other.size().0 <= hx, "the yard's card beside the held one, not over it: {ox} + {} > {hx}", other.size().0);
        // A good on the held card: its box clicked bars it at the barn, its +
        // and its field, typed in, set its target there.
        let (hw, hh) = held.size();
        let spot = |on: card::OrderHit| (hx..hx + hw).flat_map(|mx| (hy..hy + hh.min(fh as i32 - hy - 4)).map(move |my| (mx, my))).find(|&(mx, my)| held.cell_hit(hx, hy, mx, my).is_some_and(|(_, h)| h == Some(on))).expect("a good on the held card");
        let (mx, my) = spot(card::OrderHit::Name);
        let cargo = held.cell_at(hx, hy, mx, my).unwrap().cargo;
        let set = |s: &Session| s.game.buildings[barn as usize].as_ref().map(|b| (b.barred[cargo as usize], b.targets[cargo as usize])).unwrap();
        at(&mut s, mx, my, true, vec![]);
        assert_eq!(set(&s), (true, 0), "its box bars it");
        at(&mut s, mx, my, true, vec![]);
        let (mx, my) = spot(card::OrderHit::More);
        at(&mut s, mx, my, true, vec![]);
        assert_eq!(set(&s), (false, 10), "let in again; + adds 10");
        let (mx, my) = spot(card::OrderHit::Field);
        at(&mut s, mx, my, true, vec![]);
        s.typing.as_mut().expect("typing").2 = "75".to_string();
        at(&mut s, 5, 300, false, vec![Key::Confirm]);
        assert_eq!(set(&s), (false, 75), "typed in");
        assert_eq!((s.held, s.pinned), (Some(barn), Some(yard)), "both still open");
        // Esc closes the other card; the held one stays.
        at(&mut s, 5, 300, false, vec![Key::Cancel]);
        assert_eq!((s.held, s.pinned), (Some(barn), None), "Esc: the other card closed, the held one not");
        at(&mut s, 5, 300, false, vec![Key::Cancel]);
        assert_eq!(s.held, Some(barn), "nor on Esc again");
        // Its X closes it.
        let (cx, cy) = mid(close_spot(hx, hy, hw));
        at(&mut s, cx, cy, true, vec![]);
        assert_eq!(s.held, None, "its X closes it");
    }

    /// Where windows open (the owner, 2026-11-28): the left-hand buttons'
    /// in a row from beside them - the town screen, statistics, the war
    /// panel, none over another; a garrison's panel where its card would be
    /// (one window, 2026-11-30); a picked company's order menu just above
    /// the minimap, or clear of a panel already standing there, which is
    /// not moved aside for it (2026-11-30); and none of them over the
    /// left-hand buttons or the minimap.
    #[test]
    fn windows_open_by_what_opened_them() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (fw, fh) = (640, 360);
        (s.people, s.stats, s.war) = (true, true, true);
        let (tx, _, tw, ..) = s.town_panel(fw, fh).expect("the town screen");
        let sx = s.left_x(Left::Stats, fw, fh);
        let (wx, ..) = s.war_panel(fw, fh).expect("the war panel");
        assert_eq!(tx, beside_side_buttons(), "the town screen beside the buttons");
        assert!(sx >= tx + tw, "statistics right of the town screen: {sx} < {tx} + {tw}");
        assert!(wx - PANEL_PAD >= sx + s.stats_card().size().0, "the war panel right of statistics");
        (s.people, s.stats, s.war) = (false, false, false);
        s.pinned = Some(g);
        let (cx, cy, card) = s.pinned_card(fw).expect("the garrison's card");
        let (mx, my, ..) = s.minimap_rect(fw, fh);
        let clear = |p: &army::ArmyPanel| p.x >= beside_side_buttons() && (p.x + p.w <= mx || p.y + p.h <= my);
        let panels = s.army_panels(fw, fh);
        let p = panels.first().expect("the garrison's panel");
        assert!(!s.card_shown(g) && (p.x + p.w, p.y) == (cx + card.size().0, cy) && p.close == Some(Close::PinnedPanel) && clear(p), "in its card's place, its card not shown: {} + {} by {cx}", p.x, p.w);
        s.game.apply(Command::Hire(g, 5, crate::sim::war::Arm::Sword)).unwrap();
        s.picked = vec![s.game.companies[0].id];
        // (The garrison's panel stays where it was - HIRE was just clicked
        // there - and the order menu keeps clear of it.)
        let (gx, gy) = (p.x, p.y);
        let panels = s.army_panels(fw, fh);
        let (gp, menu) = (panels.first().expect("the garrison's panel"), panels.last().expect("the order menu"));
        assert_eq!((gp.x, gp.y), (gx, gy), "the garrison's panel not moved aside");
        assert!(menu.close == Some(Close::Picked) && clear(menu) && (gp.x + gp.w <= menu.x || menu.x + menu.w <= gp.x || gp.y + gp.h <= menu.y || menu.y + menu.h <= gp.y), "the order menu clear of it");
        // The town plan open: the menu left of it, not over it.
        s.pinned = s.game.hall;
        let plan = s.plan_panel(fw, fh).expect("the town plan");
        let menu = s.army_panels(fw, fh).pop().expect("the order menu");
        assert!(menu.x + menu.w <= plan.x || menu.y >= plan.y + plan.h, "the order menu clear of the town plan");
        // Alone: just above the minimap's frame, flush with its right edge
        // (2026-11-30), its buttons as wide as their words.
        s.pinned = None;
        let panels = s.army_panels(fw, fh);
        let (_, _, mw, _) = s.minimap_rect(fw, fh);
        let menu = &panels[0];
        assert!(panels.len() == 1 && (menu.x + menu.w, menu.y + menu.h) == (mx + mw + 4, my - 6), "alone, just above the minimap's frame: {} {}", menu.x, menu.y);
        assert!(menu.w < 3 * 50 + 2 * 3 + 2 * PANEL_PAD, "buttons as wide as their words: {} wide", menu.w);
        // No room above the minimap (320 x 180 UI pixels): docked at the right as before.
        let panels = s.army_panels(320, 180);
        let (mx, my, ..) = s.minimap_rect(320, 180);
        assert!(panels.len() == 1 && (panels[0].x + panels[0].w <= mx || panels[0].y + panels[0].h <= my), "clear of the minimap on a small screen");
    }

    /// A picked company's figures are pictures with the words in their tips
    /// (2026-11-28): its soldiers of its size, and the ground it engages over.
    #[test]
    fn a_companys_figures_say_their_words_in_tips() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        game.apply(Command::Hire(g, 5, crate::sim::war::Arm::Sword)).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.picked = vec![s.game.companies[0].id];
        let panels = s.army_panels(640, 360);
        let p = panels.last().expect("the order menu");
        let tips: Vec<String> = (p.y..p.y + 3 * LINE).flat_map(|my| (p.x..p.x + p.w).map(move |mx| (mx, my))).filter_map(|(mx, my)| p.tip_at(mx, my)).collect();
        assert!(tips.iter().any(|t| t.starts_with("0 OF 5 SOLDIERS")), "its soldiers: {tips:?}");
        assert!(tips.iter().any(|t| t.starts_with("ENGAGES")), "the ground it engages over: {tips:?}");
    }

    /// A wall in hand shows its killing slits toward the dead (the owner,
    /// 2026-11-24): along a straight 60 px wall a white 2 x 2 dot before each
    /// slit - one every BATTLEMENT pixels - all on the dead's side, none on
    /// the town's.
    #[test]
    fn a_wall_shows_its_slits_toward_the_dead() {
        use crate::sim::wall::{Sample, BATTLEMENT};
        let s = Session::with_game(Game::with_world(crate::world::World::blank(512), 3), Camera { x: 80.0, y: 100.0, zoom: 1 });
        let mut frame = Frame::new(160, 100);
        let samples: Vec<Sample> = (0..=60).map(|k| Sample { x: 50.0 + k as f32, y: 100.0, tx: 1.0, ty: 0.0, s: k as f32 }).collect();
        // (Its normal is +y: the dead's side below, `outside` +1.)
        s.draw_wall_sides(&mut frame, &samples, &[(0.0, 60.0)], 1.0, &[], std::iter::empty());
        let (_, wy) = s.cam.to_frame(160, 100, 0.0, 100.0);
        let white: Vec<(i32, i32)> = (0..100).flat_map(|y| (0..160).map(move |x| (x, y))).filter(|&(x, y)| frame.px[(y * 160 + x) as usize][0] > 150).collect();
        assert!(white.iter().all(|&(_, y)| y > wy), "all on the dead's side: {white:?}");
        assert_eq!(white.len(), 4 * (60 / BATTLEMENT) as usize, "a 2 x 2 dot at each slit");
    }

    /// A pinned card's goods and picture rows say in a hover tip what the
    /// card leaves unsaid: the town hall's goods, each by its name.
    #[test]
    fn a_card_tips_what_its_pictures_mean() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let barn = barn_by_hall(&game);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.pinned = Some(barn);
        let (x, y, card) = s.pinned_card(480).expect("the barn's card");
        let (w, h) = card.size();
        let spot = (x..x + w).flat_map(|mx| (y..y + h).map(move |my| (mx, my))).find(|&(mx, my)| card.cell_at(x, y, mx, my).is_some());
        let (mx, my) = spot.expect("a good on the card");
        let cargo = card.cell_at(x, y, mx, my).unwrap().cargo;
        let tip = s.card_tip(&card, x, y, mx, my).expect("a tip over a good");
        assert!(tip[0].starts_with(cargo.name()), "the good's name first: {tip:?}");
        assert!(s.card_tip(&card, x, y, x - 5, y - 5).is_none(), "none off the card");
    }

    /// A pinned card taller than the room under it - the town hall's, in the
    /// window as it opens (320 x 180 UI pixels) - shows a band of itself with
    /// a scrollbar (the owner, 2026-11-23): the wheel over it scrolls it to
    /// the end and no further, and leaves the zoom alone; the thumb dragged up
    /// scrolls it back; a good scrolled into the band is clicked where it is
    /// drawn.
    #[test]
    fn a_card_taller_than_the_screen_scrolls() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let barn = barn_by_hall(&game);
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        s.pinned = Some(barn);
        let (fw, fh) = (320, 180);
        let (mut world, mut ui) = (Frame::new(fw, fh), Frame::layer(fw, fh, crate::config::UI_DETAIL));
        let (x, y, card) = s.pinned_card(fw as i32).expect("the barn's card");
        let (w, h) = card.size();
        let last = card_bar(x, y, (w, h), s.card_foot(x, w, fw as i32, fh as i32), 0).expect("taller than the room").last();
        let zoom = s.cam.zoom;
        let mut at = |s: &mut Session, mx: i32, my: i32, wheel: i32, press: bool, down: bool| {
            s.frame(&Input { mx, my, wheel, left_pressed: press, left_down: down, ..Default::default() }, 0.0, &mut world, &mut ui);
        };
        for _ in 0..h {
            at(&mut s, x + w / 2, y + 40, -1, false, false);
        }
        assert_eq!(s.scrolled(barn), last, "the wheel scrolls it to the end");
        assert_eq!(s.cam.zoom, zoom, "and does not zoom");
        // A good drawn in the band now that was below the room before.
        let room = s.card_foot(x, w, fw as i32, fh as i32) - y;
        let spot = (y + 20..y + room - 4).flat_map(|my| (x..x + w - PANEL_PAD).map(move |mx| (mx, my))).find(|&(mx, my)| my + last as i32 >= y + room && matches!(card.cell_hit(x, y - last as i32, mx, my), Some((_, Some(card::OrderHit::More)))));
        let (mx, my) = spot.expect("a good scrolled into view");
        let cargo = card.cell_at(x, y - last as i32, mx, my).unwrap().cargo;
        at(&mut s, mx, my, 0, true, true);
        at(&mut s, mx, my, 0, false, false);
        assert_eq!(s.game.buildings[barn as usize].as_ref().unwrap().targets[cargo as usize], 10, "{}'s + clicked where it is drawn", cargo.name());
        // The thumb taken and dragged to the top.
        let (tx, ty, ..) = card_bar(x, y, (w, h), s.card_foot(x, w, fw as i32, fh as i32), last).unwrap().thumb();
        at(&mut s, tx + 2, ty + 2, 0, true, true);
        at(&mut s, tx + 2, ty - 200, 0, false, true);
        at(&mut s, tx + 2, ty - 200, 0, false, false);
        assert_eq!(s.scrolled(barn), 0, "the thumb dragged to the top");
    }

    /// No build menu tab under the minimap or the left-hand buttons, from a
    /// 1280-wide window (320 UI pixels) up, the minimap at its smallest, as
    /// the game comes and at its largest: the minimap once hid STORAGE. On
    /// one row from 1280 up; with their names from 1920 (480) up, and there
    /// beside the minimap as the game comes.
    #[test]
    fn the_tabs_stay_clear_of_the_minimap_and_the_side_buttons() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        for map in [MINIMAP_MIN, MINIMAP, MINIMAP_MAX] {
            s.map_side = map;
            for fw in [320, 341, 360, 400, 427, 480, 640] {
                let fh = fw * 9 / 16;
                let (t, (mx, my, mw, mh)) = s.bar(fw, fh);
                assert_eq!(t.per_row as usize, MENU.len(), "one row at {fw} wide, the minimap {map}");
                assert!(t.h == TAB_H || fw < 480, "names at {fw} wide, the minimap {map}");
                assert!(map != MINIMAP || fw < 480 || my + mh + 6 == fh, "beside the minimap as the game comes at {fw} wide");
                assert!(my - 4 > TOP_BAR, "the minimap under the top bar at {fw} wide, {map}");
                let side = side_buttons(fh);
                let (side_right, side_top, side_bottom) = (side[0].0 + side[0].2, side[0].1, side[3].1 + side[3].3);
                for i in 0..MENU.len() {
                    let (x, y) = t.button(i);
                    // (The minimap's frame 4 pixels round it.)
                    let under = x < mx + mw + 4 && x + t.width(i) > mx - 4 && y < my + mh + 4 && y + t.h > my - 4;
                    assert!(!under, "tab {i} under the minimap at {fw} wide, the minimap {map}");
                    let beside = y < side_bottom && y + t.h > side_top;
                    assert!(!beside || x >= side_right, "tab {i} under the left-hand buttons at {fw} wide");
                }
            }
        }
    }

    /// The minimap's top left corner dragged makes it larger or smaller,
    /// its bottom right kept, from MINIMAP_MIN to MINIMAP_MAX - the view
    /// not taken anywhere by it (the owner, 2026-12-02).
    #[test]
    fn the_minimap_is_sized_by_its_corner() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (fw, fh) = (640, 360);
        let (mut world, mut ui) = (Frame::new(fw as usize, fh as usize), Frame::layer(fw as usize, fh as usize, crate::config::UI_DETAIL));
        let (x0, y0, side0, _) = s.minimap_rect(fw, fh);
        let drag = |s: &mut Session, dx: i32, dy: i32, world: &mut Frame, ui: &mut Frame| {
            let (gx, gy, gw, gh) = s.map_grip(fw, fh);
            let (mx, my) = (gx + gw / 2, gy + gh / 2);
            for (mx, my, pressed, down) in [(mx, my, true, true), (mx + dx, my + dy, false, true), (mx + dx, my + dy, false, false)] {
                s.frame(&Input { mx, my, left_pressed: pressed, left_down: down, ..Default::default() }, 0.0, world, ui);
            }
        };
        drag(&mut s, -20, -10, &mut world, &mut ui);
        let (x, y, side, _) = s.minimap_rect(fw, fh);
        assert_eq!((s.map_side, x + side, y + side), (side0 + 20, x0 + side0, y0 + side0), "20 larger, its bottom right kept");
        drag(&mut s, -1000, -1000, &mut world, &mut ui);
        assert_eq!(s.map_side, MINIMAP_MAX.min(fh / 3), "no larger than the most, nor a third of the screen's height");
        drag(&mut s, 1000, 1000, &mut world, &mut ui);
        assert_eq!(s.map_side, MINIMAP_MIN, "no smaller than the least");
        assert_eq!((s.cam.x, s.cam.y), (256.0, 256.0), "the view not moved");
    }

    /// The wheel in a browser comes as a burst of events, and a burst is a
    /// step (the owner, 2026-11-30: "The scroll in the web version of the
    /// game is to sensetive ... cant zoom one step"): one event, one step;
    /// a second of events a frame - a trackpad flicked, momentum and all -
    /// a step and one each WHEEL_REPEAT after, not sixty; after a pause, or
    /// turned the other way, a step at once.
    #[test]
    fn a_burst_of_wheel_events_is_a_step() {
        let mut w = WheelBurst::default();
        assert_eq!(w.step(-100.0, 10.0), -1, "one event, one step");
        let mut w = WheelBurst::default();
        let steps: i32 = (0..60).map(|k| w.step(3.0, 20.0 + k as f64 / 60.0)).sum();
        assert!((3..=4).contains(&steps), "a second's flick: {steps} steps, not sixty");
        assert_eq!(w.step(3.0, 21.0 + WHEEL_QUIET + 0.05), 1, "after a pause, at once");
        assert_eq!(w.step(-3.0, 21.0 + WHEEL_QUIET + 0.06), -1, "turned the other way, at once");
        assert_eq!(w.step(0.0, 30.0), 0, "no wheel, no step");
    }

    /// A zoom key (numpad + and -, Page Up and Down: the owner, 2026-11-30)
    /// steps the view one step out or in about its middle, wherever the
    /// mouse is.
    #[test]
    fn a_zoom_key_steps_about_the_middle() {
        use crate::sim::building::Pose;
        let mut game = Game::with_world(crate::world::World::blank(512), 3);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 100.0, y: 100.0, dx: 0.0, dy: 1.0 }).unwrap();
        let mut s = Session::with_game(game, Camera { x: 256.0, y: 256.0, zoom: 1 });
        let (w, h) = (480, 270);
        let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
        s.frame(&Input::default(), 0.0, &mut world, &mut ui);
        let (level, at) = (s.level(), (s.cam.x, s.cam.y));
        s.frame(&Input { mx: 20, my: 20, zoom: -1, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.level(), level + 1, "a step out");
        assert!((s.cam.x - at.0).abs() < 2.0 && (s.cam.y - at.1).abs() < 2.0, "about the middle: {at:?} -> ({}, {})", s.cam.x, s.cam.y);
        s.frame(&Input { mx: 20, my: 20, zoom: 1, ..Default::default() }, 0.0, &mut world, &mut ui);
        assert_eq!(s.level(), level, "and a step back in");
    }

    /// While WASD pans the view, a right click on the map is still a click
    /// - the company sent to that point, not drawn out in a line - and each
    /// Shift + right click adds a stop to its way, never replacing it (the
    /// owner, 2026-12-05: "under no circumstandes do we want to lose this").
    #[test]
    fn a_right_click_while_the_view_pans_sends_and_shift_adds_stops() {
        use crate::sim::building::{Kind, Pose};
        for pan in [(0.0, 0.0), (1.0, 0.0), (-1.0, 1.0)] {
            let mut game = Game::with_world(crate::world::World::blank(2048), 3);
            game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 300.5, y: 300.5, dx: 0.0, dy: 1.0 }).unwrap();
            game.debug.instant_garrison = true;
            let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 300.5, y: 400.5, dx: 0.0, dy: -1.0 }).unwrap();
            game.apply(Command::Hire(g, 10, crate::sim::war::Arm::Sword)).unwrap();
            let c = game.companies[0].id;
            game.companies.iter_mut().for_each(|c| (c.formed, c.anchor) = (true, (400.0, 400.0)));
            let mut s = Session::with_game(game, Camera { x: 400.0, y: 400.0, zoom: 1 });
            s.picked = vec![c];
            let (w, h) = (480, 270);
            let (mut world, mut ui) = (Frame::new(w, h), Frame::layer(w, h, crate::config::UI_DETAIL));
            let mut clicked = Vec::new();
            for k in 0..3 {
                let at = (150 + 60 * k, 60);
                let mut i = Input { mx: at.0, my: at.1, world_mouse: Some(at), shift: k > 0, pan, ..Default::default() };
                s.frame(&i, 0.05, &mut world, &mut ui);
                i.right_down = true;
                for _ in 0..6 {
                    s.frame(&i, 0.05, &mut world, &mut ui);
                }
                // (Pressed as the view stood a frame into the hold.)
                clicked.push(s.form_from.unwrap());
                i.right_down = false;
                s.frame(&i, 0.05, &mut world, &mut ui);
            }
            let co = s.game.company(c).unwrap();
            assert!((co.post.0 - clicked[0].0).hypot(co.post.1 - clicked[0].1) < 0.5, "panning {pan:?}: sent to the point clicked {:?}, not a line: {:?}", clicked[0], co.post);
            assert_eq!(co.stops.len(), 2, "panning {pan:?}: both stops added, the way kept");
        }
    }
}
