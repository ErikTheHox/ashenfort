//! A building's card, as the owner's reference screenshots lay it out: the
//! name, then rows of a label and its value, rules between the sections,
//! and goods as icon and figure - what a store holds and what it does with
//! each good, what a house has in it, what a workshop has to work on and has
//! made, what a site has to build with. A problem is one short red line;
//! there are no hints and no sentences. Clicking a building pins its card at
//! the right, where a store's goods can be clicked to change what it does
//! with them; pointing at one shows only the name, its main figure and a
//! problem.

use super::*;

/// One good on a card: its icon, how much is here and the room for it (0:
/// none to speak of), and what the store does with it.
pub(super) struct Cell {
    pub cargo: Cargo,
    pub have: u32,
    pub room: u32,
    pub flow: Option<Flow>,
    /// A workshop's product the player can switch off (true: switched off).
    pub off: Option<bool>,
    /// Shown as "have/room" (what a site has against what it still needs).
    pub of: bool,
}

/// A line of a card above its goods.
pub(super) enum Row {
    /// A label at the left, its value at the right.
    Pair(String, String, [u8; 3]),
    /// A line on its own: a state, or a problem in red.
    Line(String, [u8; 3]),
    /// A section's name, dim.
    Heading(String),
    /// A rule between sections.
    Rule,
    /// What a workshop makes, as Whisker Wood shows it: what goes in (if
    /// anything) > how long a batch takes > what comes out, and how far
    /// along the batch at hand is, as a ring (0..=1; None: idle).
    Recipe { from: Option<(Cargo, u32)>, secs: u32, to: (Cargo, u32), progress: Option<f32> },
    /// A bar: a label, how much against how much (a store's capacity).
    Bar(String, u32, u32),
    /// A store's two tabs: what it holds, or how it gathers and sends (true).
    Tabs(bool),
}

impl Row {
    fn height(&self) -> i32 {
        match self {
            Row::Rule => 5,
            Row::Recipe { .. } => RECIPE_H,
            Row::Bar(..) | Row::Tabs(_) => LINE + 3,
            _ => LINE,
        }
    }

    fn width(&self) -> i32 {
        match self {
            Row::Pair(l, v, _) => text_width(l) + 3 * CHAR_W + text_width(v),
            Row::Line(t, _) | Row::Heading(t) => text_width(t),
            Row::Rule => 0,
            Row::Recipe { .. } => 2 * (art::ICON + 2 + 3 * CHAR_W) + 2 * 3 * CHAR_W + 5 * CHAR_W + RECIPE_H + 4,
            Row::Bar(l, ..) => text_width(l) + 14 * CHAR_W,
            Row::Tabs(_) => text_width("STORAGE") + text_width("LOGISTICS") + 6 * CHAR_W,
        }
    }
}

/// A card, laid out: the title, its rows, the cells (goods) in rows, and
/// - over a good on a pinned card - a closing line saying what it is.
pub(super) struct Card {
    pub title: String,
    pub rows: Vec<Row>,
    pub cells: Vec<Cell>,
    pub per_row: usize,
    pub pinned: bool,
    /// A site's star, on its pinned card (true: starred - built first).
    pub star: Option<bool>,
}

/// A cell's size: the icon, its figure beside it, a fill bar under that.
const CELL_W: i32 = art::ICON + 2 + 4 * CHAR_W + 3;
const CELL_H: i32 = art::ICON + 3;
/// A recipe row's height: room for its ring.
const RECIPE_H: i32 = 26;

/// A site's star, seven pixels square.
const STAR: [&str; 7] = ["...#...", "..###..", "#######", ".#####.", "..###..", ".##.##.", "#.....#"];
/// The bars, rules and marks on the dark wood (`art::pal`): a bar's empty
/// groove, its fill (warning colour near full); arrows in, out, kept.
const BAR_BACK: [u8; 3] = [0x24, 0x18, 0x11];
const RULE: [u8; 3] = art::pal::TRIM;
const BAR_FILL: [u8; 3] = art::pal::SUCCESS;
const BAR_FULL: [u8; 3] = art::pal::WARNING;
const MARK_IN: [u8; 3] = [0x3C, 0x8A, 0x3C];
const MARK_OUT: [u8; 3] = [0xB8, 0x3A, 0x2A];
const MARK_KEEP: [u8; 3] = [0x6A, 0x50, 0x3A];
/// Bright writing in a dark band, and the band's gold (arrows, ring, rim).
const BRIGHT: [u8; 3] = art::pal::TEXT;
const GOLD: [u8; 3] = art::pal::TRIM_LIGHT;

impl Card {
    fn pad(&self) -> i32 {
        if self.pinned { PANEL_PAD } else { NOTE_PAD }
    }

    /// Where the cells begin, below the title, its rule and the rows.
    fn cells_top(&self) -> i32 {
        LINE + 5 + self.rows.iter().map(Row::height).sum::<i32>() + 2
    }

    /// Only the glance a pointed-at building gives: the name, the first
    /// figure (workers, people, how far built) and any problem.
    fn glance(mut self) -> Card {
        let first = self.rows.iter().position(|r| matches!(r, Row::Pair(..)));
        let rows = std::mem::take(&mut self.rows);
        self.rows = rows.into_iter().enumerate().filter(|(k, r)| Some(*k) == first || matches!(r, Row::Line(_, c) if *c == WARN)).map(|(_, r)| r).collect();
        self.cells.clear();
        self
    }

    fn rows(&self) -> i32 {
        self.cells.len().div_ceil(self.per_row.max(1)) as i32
    }

    /// The card's width and height, its frame included.
    pub fn size(&self) -> (i32, i32) {
        // (The title centred, with room for the star either side.)
        let star = if self.star.is_some() { 2 * (STAR.len() as i32 + CHAR_W) } else { 0 };
        let text = std::iter::once(text_width(&self.title) + star).chain(self.rows.iter().map(Row::width)).max().unwrap_or(0);
        let grid = self.per_row.min(self.cells.len()) as i32 * CELL_W;
        // (A pinned card with goods keeps a line under them for what the one pointed at is.)
        let footer = if self.pinned && !self.cells.is_empty() { LINE + 2 } else { 0 };
        let w = text.max(grid).max(if self.pinned { 22 * CHAR_W } else { 0 });
        (w + 2 * self.pad(), self.cells_top() + self.rows() * CELL_H + footer + 2 * self.pad() - 3)
    }

    /// Where the star is drawn, for a card drawn at (x, y): its top left.
    fn star_spot(&self, x: i32, y: i32) -> (i32, i32) {
        (x + self.size().0 - self.pad() - STAR.len() as i32, y + self.pad())
    }

    /// Is (mx, my) on the star (with a pixel or two round it), for a card drawn at (x, y)?
    pub fn star_at(&self, x: i32, y: i32, mx: i32, my: i32) -> bool {
        let (sx, sy) = self.star_spot(x, y);
        let n = STAR.len() as i32;
        self.star.is_some() && (sx - 2..sx + n + 2).contains(&mx) && (sy - 2..sy + n + 2).contains(&my)
    }

    /// Which of a store's tabs is at (mx, my), for a card drawn at (x, y):
    /// Some(true) the logistics tab, Some(false) the storage tab.
    pub fn tab_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<bool> {
        let mut ry = y + self.pad() + LINE + 5;
        for row in &self.rows {
            if matches!(row, Row::Tabs(_)) {
                let inner = self.size().0 - 2 * self.pad();
                let (u, v) = (mx - x - self.pad(), my - ry);
                return ((0..LINE + 1).contains(&v) && (0..inner).contains(&u)).then_some(u >= inner / 2);
            }
            ry += row.height();
        }
        None
    }

    /// The cell at (mx, my), for a card drawn at (x, y).
    pub fn cell_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<&Cell> {
        let (cx, cy) = (mx - x - self.pad(), my - y - self.pad() - self.cells_top());
        if cx < 0 || cy < 0 || cx >= self.per_row as i32 * CELL_W {
            return None;
        }
        self.cells.get((cy / CELL_H) as usize * self.per_row + (cx / CELL_W) as usize)
    }
}

/// What a store does with a good, in a word.
fn flow_word(flow: Flow) -> &'static str {
    match flow {
        Flow::Pull => "GATHERS",
        Flow::Empty => "SENDS AWAY",
        _ => "KEEPS",
    }
}

/// A small mark for what a store does with a good: an arrow down into the
/// store (gathers), up out of it (sends away), or a dot (keeps) - the dot
/// only on a pinned card, where goods are set.
fn draw_mark(frame: &mut Frame, x: i32, y: i32, flow: Flow, pinned: bool) {
    let (rows, colour): ([u8; 5], [u8; 3]) = match flow {
        Flow::Pull => ([0b00100, 0b00100, 0b10101, 0b01110, 0b00100], MARK_IN),
        Flow::Empty => ([0b00100, 0b01110, 0b10101, 0b00100, 0b00100], MARK_OUT),
        _ if pinned => ([0, 0, 0b00100, 0, 0], MARK_KEEP),
        _ => return,
    };
    // An arrow on a light chip, so it reads over the icon.
    if flow != Flow::Keep {
        frame.rect(x - 1, y - 1, 7, 7, art::pal::TEXT_DIM);
    }
    for (r, bits) in rows.iter().enumerate() {
        for c in 0..5 {
            if bits & (0b10000 >> c) != 0 {
                frame.put(x + c, y + r as i32, colour);
            }
        }
    }
}

impl Session {
    /// The card of building `i`, if it has one: every building but the laid
    /// ones (walls, gates, moats) and bridges.
    pub(super) fn card(&self, i: u16, pinned: bool) -> Option<Card> {
        let b = self.game.buildings.get(i as usize)?.as_ref()?;
        let kind = b.kind();
        if kind.laid() || kind == Kind::Bridge {
            return None;
        }
        let card = if !b.built {
            self.site_card(b, i)
        } else if kind.is_store() {
            self.store_card(b, i, pinned)
        } else if kind.is_home() {
            self.home_card(b, i)
        } else {
            self.work_card(b, i)
        };
        // A pinned site has a star to click: starred, it is built before the rest.
        let star = (!b.built && pinned).then(|| self.game.starred.contains(&i));
        let card = Card { pinned, star, ..card };
        Some(if pinned { card } else { card.glance() })
    }

    /// The card's name: the building's, as its line has it (a watermill, a water source).
    fn card_title(&self, b: &Building, i: u16) -> String {
        let described = self.describe(b, Some(i));
        let name = described.split(" - ").next().unwrap_or(&described);
        name.split(' ').take_while(|w| !w.contains('/') && !w.contains('%')).collect::<Vec<_>>().join(" ")
    }

    /// A store: its goods - every one it can keep, to be set, pinned - and
    /// whether it is nearly full.
    fn store_card(&self, b: &Building, i: u16, pinned: bool) -> Card {
        // Pinned, its storage tab shows only what it holds; its logistics
        // tab every good it has room for, to set what it gathers and sends.
        let logistics = pinned && self.store_logistics;
        let mut cells: Vec<Cell> = Cargo::ALL
            .iter()
            .filter(|&&c| b.room(c as usize) > 0 && (logistics || b.goods[c as usize] > 0 || (!pinned && b.flow[c as usize] == Flow::Pull)))
            .map(|&c| Cell { cargo: c, have: b.goods[c as usize], room: b.room(c as usize), flow: Some(b.flow[c as usize]), off: None, of: false })
            .collect();
        if !pinned {
            cells.sort_by_key(|c| c.have == 0);
        }
        let mut rows = Vec::new();
        if pinned {
            rows.push(Row::Tabs(logistics));
            // The whole store's room, as Whisker Wood's warehouse shows it.
            let (have, room) = Cargo::ALL.iter().fold((0, 0), |(h, r), &c| if b.room(c as usize) > 0 { (h + b.goods[c as usize], r + b.room(c as usize)) } else { (h, r) });
            rows.push(Row::Bar("CAPACITY".to_string(), have, room));
        }
        if b.burning > 0 {
            rows.push(Row::Line("ON FIRE".to_string(), WARN));
        }
        let full: Vec<&str> = cells.iter().filter(|c| c.have * 10 >= c.room * 9 && c.have > 0).map(|c| c.cargo.name()).collect();
        if !full.is_empty() {
            let names = if full.len() > 3 { format!("{} AND MORE", full[..3].join(", ")) } else { full.join(", ") };
            rows.push(Row::Line(format!("NEARLY FULL: {names}"), WARN));
        }
        if cells.is_empty() {
            rows.push(Row::Line("EMPTY".to_string(), DIM));
        }
        rows.push(Row::Rule);
        // (A garrison's pinned card leaves room at the left for its panel.)
        let per_row = if !pinned { 5 } else if crate::sim::war::is_garrison(b.kind()) { 4 } else { 6 };
        Card { title: self.card_title(b, i), rows, cells, per_row, pinned, star: None }
    }

    /// A house: who lives there; its food, water and fuel.
    fn home_card(&self, b: &Building, i: u16) -> Card {
        let g = &self.game;
        let kind = b.kind();
        let (beds, grown) = kind.beds();
        let adults = g.adults_by_home()[i as usize];
        let children = b.residents.saturating_sub(adults);
        let mut rows = vec![Row::Pair("GROWN-UPS".to_string(), format!("{adults}/{grown}"), INK), Row::Pair("CHILDREN".to_string(), format!("{children}/{}", beds - grown), INK)];
        // Its tier, by its roof, and how its household feels: the needs of
        // its tier it goes without, and a tavern near by.
        if b.residents > 0 {
            use crate::sim::content::{Mood, TAVERN_BIT};
            let roof = ["THATCH", "SHINGLES", "TILES"][(b.tier.clamp(1, 3) - 1) as usize];
            rows.push(Row::Pair("TIER".to_string(), format!("{} - {roof}", b.tier), INK));
            if let Some((cargo, wanted)) = crate::sim::content::next_roof(b.tier).filter(|_| b.roofing) {
                let got = b.goods[cargo as usize].min(wanted);
                let doing = if got >= wanted { "ROOFING".to_string() } else { format!("{} {got}/{wanted}", cargo.name()) };
                let to = if b.tier == 1 { "SHINGLES" } else { "TILES" };
                rows.push(Row::Pair("NEW ROOF".to_string(), format!("{to} - {doing}"), GOOD));
            }
            let mood = Mood::of(b.content);
            let colour = match mood {
                Mood::Happy => GOOD,
                Mood::Content => INK,
                Mood::Unhappy => WARN,
            };
            rows.push(Row::Pair("HOUSEHOLD".to_string(), format!("{} {}", mood.name(), b.content), colour));
            // Unrest: how long unhappy, and when they will leave.
            if b.leaving {
                rows.push(Row::Line("PACKING UP TO LEAVE".to_string(), WARN));
            } else if b.unhappy_since >= 0 && mood == Mood::Unhappy {
                let days = (g.clock.day() as i32 - b.unhappy_since).max(0);
                rows.push(Row::Pair("UNHAPPY FOR".to_string(), format!("{days} DAYS - LEAVES AT {}", crate::config::LEAVE_DAYS), WARN));
            }
            let wants: Vec<&str> = b.wants().iter().map(|n| n.name()).collect();
            if !wants.is_empty() {
                rows.push(Row::Pair("WANTS".to_string(), wants.join(", "), WARN));
            }
            if b.needs & TAVERN_BIT != 0 {
                rows.push(Row::Line("A TAVERN NEAR BY".to_string(), GOOD));
            }
        }
        if b.burning > 0 {
            rows.push(Row::Line("ON FIRE".to_string(), WARN));
        }
        let pantry: u32 = Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum();
        if b.residents > 0 && pantry == 0 {
            rows.push(Row::Line("NO FOOD".to_string(), WARN));
        }
        if b.dry {
            rows.push(Row::Line("NO WATER".to_string(), WARN));
        }
        if b.residents > 0 && HEAT_BY_SEASON[g.clock.season()] > 0 && b.heat == 0 {
            rows.push(Row::Line("COLD".to_string(), WARN));
        }
        rows.push(Row::Rule);
        let mut cells: Vec<Cell> = Cargo::EDIBLE.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| Cell { cargo: c, have: b.goods[c as usize], room: 0, flow: None, off: None, of: false }).collect();
        if WATER_NEEDED && b.water > WELL_REACH {
            cells.push(Cell { cargo: Cargo::Water, have: b.goods[Cargo::Water as usize], room: HOUSE_WATER, flow: None, off: None, of: false });
        }
        cells.push(Cell { cargo: Cargo::Wood, have: b.input as u32, room: HOUSE_FUEL as u32, flow: None, off: None, of: false });
        Card { title: self.card_title(b, i), rows, cells, per_row: 4, pinned: false, star: None }
    }

    /// A building site: who is building it, how far along, and what it still
    /// needs - its wood and stone on the site against what is left to use.
    fn site_card(&self, b: &Building, i: u16) -> Card {
        let kind = b.kind();
        let work = kind.build_work().max(1);
        let builders = self.game.npcs.iter().filter(|n| matches!(n.state, crate::sim::npc::State::Build | crate::sim::npc::State::ToBuild) && n.site == i).count();
        let rank = self.game.starred.iter().position(|&s| s == i);
        let mut rows = vec![
            Row::Line("UNDER CONSTRUCTION".to_string(), INK),
            Row::Pair("BUILDERS".to_string(), format!("{builders}/{}", kind.max_builders()), INK),
            Row::Pair("BUILT".to_string(), format!("{}%", b.progress * 100 / work), INK),
        ];
        if let Some(k) = rank {
            rows.push(Row::Pair("PRIORITY".to_string(), (k + 1).to_string(), GOOD));
        }
        let left = |cost: u32| cost - b.progress.min(work) * cost / work;
        let mut cells = Vec::new();
        for (c, cost) in [(Cargo::Wood, kind.wood_cost()), (Cargo::Stone, kind.stone_cost())] {
            if cost == 0 {
                continue;
            }
            let felled = if c == Cargo::Wood { b.felled as u32 } else { 0 };
            // (The town hall builds from what it holds.)
            let have = b.goods[c as usize] + felled + if self.game.hall == Some(i) { self.game.held_at(i, c) } else { 0 };
            if have == 0 && left(cost) > 0 {
                rows.push(Row::Line(format!("WAITING FOR {}", c.name()), WARN));
            }
            cells.push(Cell { cargo: c, have: have.min(left(cost)), room: left(cost), flow: None, off: None, of: true });
        }
        if self.game.why(i) == Some(crate::sim::why::Why::NoBuilder) {
            rows.push(Row::Line(crate::sim::why::Why::NoBuilder.line(), WARN));
        }
        rows.push(Row::Rule);
        if !cells.is_empty() {
            rows.push(Row::Heading("NEEDED".to_string()));
        }
        Card { title: kind.name().to_string(), rows, cells, per_row: 1, pinned: false, star: None }
    }

    /// Any other building at work: its workers, what it made this year, a
    /// problem if it has one - then its stock: what it has to work on, what
    /// it made and waits to be fetched, the supply it keeps, its yard.
    fn work_card(&self, b: &Building, i: u16) -> Card {
        let g = &self.game;
        let kind = b.kind();
        let mut rows = Vec::new();
        let places = kind.jobs();
        if kind == Kind::Logistics {
            // Its own staff, and the temps it takes from the jobless (as
            // many places as half of those without work allow).
            let temps = g.npcs.iter().filter(|n| n.job == i && n.temp).count() as u8;
            rows.push(Row::Pair("STAFF".to_string(), format!("{}/{}", b.workers.saturating_sub(temps), crate::config::LOGISTICS_STAFF), INK));
            rows.push(Row::Pair("TEMPS".to_string(), format!("{temps}/{}", b.wanted.saturating_sub(crate::config::LOGISTICS_STAFF).min(crate::config::LOGISTICS_TEMPS)), INK));
        } else if places > 0 {
            rows.push(Row::Pair("WORKERS".to_string(), format!("{}/{places}", b.workers), INK));
        }
        // An animal farm's pen: how many it holds, of the most it keeps.
        let pen = match kind {
            Kind::SheepFarm => Some(("SHEEP", b.flock as u32, FLOCK_SIZE as u32)),
            Kind::PigFarm => Some(("PIGS", b.flock as u32, PIG_HERD as u32)),
            Kind::Farm => b.sweep.as_ref().filter(|s| s.fenced && s.crop >= crate::world::CATTLE).map(|s| (crate::world::FARM_NAMES[s.animals as usize], s.herd as u32, HERD_MAX[(s.animals - crate::world::CATTLE) as usize] as u32)),
            _ => None,
        };
        if let Some((name, have, most)) = pen {
            rows.push(Row::Pair(name.to_string(), format!("{have}/{most}"), INK));
        }
        let output = crate::sim::npc::output_of(b);
        // What it made yesterday, and over the past year (`made_days`).
        if let Some(c) = output {
            let yesterday = (g.clock.day() + crate::config::YEAR_DAYS - 1) % crate::config::YEAR_DAYS;
            rows.push(Row::Pair(format!("{} YESTERDAY", c.name()), b.made_days[yesterday as usize].to_string(), INK));
            rows.push(Row::Pair(format!("{} PAST YEAR", c.name()), b.made_days.iter().sum::<u32>().to_string(), INK));
        }
        // What it makes: in > time > out, and the batch at hand as a ring.
        if let Some((from, to, need, gives, ticks)) = g.recipe_of(i) {
            let progress = g.npcs.iter().filter(|n| n.job == i && n.state == crate::sim::npc::State::Work).map(|n| (n.work % ticks.max(1)) as f32 / ticks.max(1) as f32).fold(None, |a: Option<f32>, p| Some(a.map_or(p, |a| a.max(p))));
            rows.push(Row::Recipe { from: (need > 0).then_some((from, need as u32)), secs: ticks / crate::config::TICKS_PER_SEC as u32, to: (to, gives as u32), progress });
        }
        let mut problems = Vec::new();
        if b.burning > 0 {
            problems.push("ON FIRE".to_string());
        }
        let mut cells = Vec::new();
        let made_room = (MINE_SLOTS * SLOT_UNITS) as u32;
        let cell = |cargo: Cargo, have: u32, room: u32| Cell { cargo, have, room, flow: None, off: None, of: false };
        // A workshop: its sacks to work on, and what it has made.
        if let Some((from, to, need, _, _)) = g.recipe_of(i) {
            if need > 0 {
                cells.push(cell(from, b.input as u32, 0));
                if b.input < need && b.workers > 0 {
                    problems.push(format!("SHORT OF {}", from.name()));
                }
            }
            cells.push(cell(to, b.made() as u32, made_room));
        }
        // A workshop that makes several things: each of them, which the
        // player can switch off (and on again) by clicking it.
        for &c in products(kind) {
            let off = b.off & (1 << c as u64) != 0;
            match cells.iter_mut().find(|cell: &&mut Cell| cell.cargo == c) {
                Some(cell) => cell.off = Some(off),
                None => cells.push(Cell { off: Some(off), ..cell(c, 0, 0) }),
            }
        }
        // Its own output and its yard, waiting to be carried off.
        for (c, n) in g.held(b) {
            if !cells.iter().any(|cell: &Cell| cell.cargo == c) {
                cells.push(cell(c, n as u32, made_room));
            }
        }
        if cells.iter().any(|c| c.room > 0 && c.have >= c.room) {
            problems.push("FULL - WAITING FOR CARRIERS".to_string());
        }
        // The supply it keeps on hand, carried to it.
        for (c, keep) in crate::sim::haul::supplies(b) {
            let have = b.goods[c as usize];
            if have == 0 {
                problems.push(format!("OUT OF {}", c.name()));
            }
            match cells.iter_mut().find(|cell| cell.cargo == c) {
                Some(cell) => cell.have += have,
                None => cells.push(cell(c, have, keep)),
            }
        }
        // A market's stalls.
        if kind == Kind::Market {
            cells.extend(Cargo::ALL.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| cell(c, b.goods[c as usize], 0)));
        }
        if places > 0 && b.workers == 0 && b.wanted == 0 {
            rows.push(Row::Line("NOT NEEDED NOW".to_string(), DIM));
        } else if places > 0 && b.workers == 0 {
            problems.push("NOBODY WORKS HERE".to_string());
        }
        if b.horses > 0 && !b.horsed {
            problems.push("HORSES NOT FED".to_string());
        }
        // Workers there with nothing to do: why (`sim::why`).
        if b.workers > 0
            && let Some(w @ (crate::sim::why::Why::Idle | crate::sim::why::Why::NotWanted)) = g.why(i)
        {
            problems.push(w.line());
        }
        rows.extend(problems.into_iter().map(|p| Row::Line(p, WARN)));
        if !cells.is_empty() {
            rows.push(Row::Rule);
            rows.push(Row::Heading("STOCK".to_string()));
        }
        Card { title: self.card_title(b, i), rows, cells, per_row: 4, pinned: false, star: None }
    }

    /// Where the pinned card is drawn: at the right, under the top bar.
    pub(super) fn pinned_card(&self, fw: i32) -> Option<(i32, i32, Card)> {
        let card = self.card(self.pinned?, true)?;
        let (w, _) = card.size();
        Some((fw - w - 2, TOP_BAR + 2, card))
    }

    /// Draws a card with its top left at (x, y); `over` is the good the
    /// mouse is on, if any (its words then close the card).
    pub(super) fn draw_card(&self, frame: &mut Frame, card: &Card, x: i32, y: i32, over: Option<Cargo>) {
        let (w, h) = card.size();
        if card.pinned {
            art::panel_box(frame, x, y, w, h);
        } else {
            art::note_box(frame, x, y, w, h);
        }
        let (px, mut py) = (x + card.pad(), y + card.pad());
        let inner = w - 2 * card.pad();
        // The name, centred, and a rule under it.
        text(frame, px + (inner - text_width(&card.title)) / 2, py, &card.title, art::pal::ACCENT);
        py += LINE;
        // A site's star: gold when starred, faded when not.
        if let Some(on) = card.star {
            let (sx, sy) = card.star_spot(x, y);
            let colour = if on { art::pal::TRIM_LIGHT } else { art::pal::WOOD_LIGHT };
            for (r, row) in STAR.iter().enumerate() {
                for (c, ch) in row.chars().enumerate() {
                    if ch == '#' {
                        frame.put(sx + c as i32, sy + r as i32, colour);
                    }
                }
            }
        }
        frame.rect(px, py + 1, inner, 1, RULE);
        py += 5;
        for row in &card.rows {
            match row {
                Row::Pair(label, value, colour) => {
                    text(frame, px, py, label, DIM);
                    text(frame, px + inner - text_width(value), py, value, *colour);
                }
                Row::Line(t, colour) => text(frame, px, py, t, *colour),
                Row::Heading(t) => text(frame, px, py, t, DIM),
                Row::Rule => frame.rect(px, py + 2, inner, 1, art::pal::WOOD_LIGHT),
                Row::Recipe { from, secs, to, progress } => {
                    // In > time > out, in a dark band; the ring at the right.
                    let ring_r = RECIPE_H / 2 - 1;
                    let band_w = inner - 2 * ring_r - 4;
                    art::slot_box(frame, px, py, band_w, RECIPE_H - 2, art::Tone::Plain);
                    let iy = py + (RECIPE_H - 2 - art::ICON) / 2;
                    let ty = py + (RECIPE_H - 2 - CHAR_H) / 2;
                    let mut x = px + 3;
                    if let Some((c, n)) = from {
                        art::goods_icon(frame, *c as usize, x, iy);
                        text(frame, x + art::ICON + 1, ty, &n.to_string(), BRIGHT);
                        x += art::ICON + 2 + text_width(&n.to_string()) + CHAR_W;
                        text(frame, x, ty, ">", GOLD);
                        x += 2 * CHAR_W;
                    }
                    let t = format!("{secs}S");
                    text(frame, x, ty, &t, BRIGHT);
                    x += text_width(&t) + CHAR_W;
                    text(frame, x, ty, ">", GOLD);
                    x += 2 * CHAR_W;
                    art::goods_icon(frame, to.0 as usize, x, iy);
                    text(frame, x + art::ICON + 1, ty, &to.1.to_string(), BRIGHT);
                    let (rx, ry) = (px + inner - ring_r - 1, py + RECIPE_H / 2 - 1);
                    art::ring(frame, rx, ry, ring_r, progress.unwrap_or(0.0), art::pal::TRIM_LIGHT);
                    let pct = progress.map_or("-".to_string(), |p| format!("{}", (p * 100.0) as u32));
                    text(frame, rx - text_width(&pct) / 2, ry - CHAR_H / 2, &pct, BRIGHT);
                }
                Row::Bar(label, have, room) => {
                    // A capacity bar: filled to what is held, the figures on it.
                    art::slot_box(frame, px, py, inner, LINE + 1, art::Tone::Plain);
                    let fill = if *room == 0 { 0 } else { (*have.min(room) as i64 * (inner - 2) as i64 / *room as i64) as i32 };
                    frame.rect(px + 1, py + 1, fill, LINE - 1, art::pal::WOOD_LIGHT);
                    frame.rect(px + 1, py + 1, fill, 1, art::pal::TRIM);
                    text(frame, px + 3, py + 2, label, BRIGHT);
                    let f = format!("{have}/{room}");
                    text(frame, px + inner - 3 - text_width(&f), py + 2, &f, BRIGHT);
                }
                Row::Tabs(logistics) => {
                    // Two tabs, the open one chosen (clicked: `tab_at`).
                    let half = (inner - 2) / 2;
                    for (k, name) in ["STORAGE", "LOGISTICS"].iter().enumerate() {
                        let x = px + k as i32 * (half + 2);
                        if (k == 1) == *logistics {
                            art::chosen_box(frame, x, py, half, LINE + 1);
                        } else {
                            art::button_box(frame, x, py, half, LINE + 1, art::Tone::Plain);
                        }
                        text(frame, x + (half - text_width(name)) / 2, py + 2, name, BRIGHT);
                    }
                }
            }
            py += row.height();
        }
        py += 2;
        for (k, cell) in card.cells.iter().enumerate() {
            let (cx, cy) = (px + (k % card.per_row) as i32 * CELL_W, py + (k / card.per_row) as i32 * CELL_H);
            if over == Some(cell.cargo) {
                frame.rect_blend(cx - 1, cy - 1, CELL_W - 1, CELL_H - 1, art::pal::TRIM, 50);
            }
            art::goods_icon(frame, cell.cargo as usize, cx, cy);
            let near_full = cell.room > 0 && cell.have * 10 >= cell.room * 9;
            // (Against what a site needs: red while short, ink once it has it.)
            let colour = if cell.of { if cell.have < cell.room { WARN } else { INK } } else if cell.have == 0 { DIM } else if near_full { WARN } else { INK };
            let figure = if cell.of { format!("{}/{}", cell.have, cell.room) } else { cell.have.to_string() };
            text(frame, cx + art::ICON + 2, cy + 1, &figure, colour);
            if cell.room > 0 && !cell.of {
                let bw = CELL_W - art::ICON - 6;
                let (bx, by) = (cx + art::ICON + 2, cy + LINE);
                frame.rect(bx, by, bw, 3, BAR_BACK);
                let fill = (cell.have.min(cell.room) as i32 * bw) / cell.room as i32;
                frame.rect(bx, by, fill, 3, if near_full { BAR_FULL } else { BAR_FILL });
            }
            if let Some(flow) = cell.flow {
                draw_mark(frame, cx + art::ICON - 6, cy + art::ICON - 6, flow, card.pinned);
            }
            // A product switched off: greyed, crossed out.
            if cell.off == Some(true) {
                frame.rect_blend(cx, cy, art::ICON, art::ICON, art::pal::EDGE, 150);
                for k in 0..art::ICON {
                    frame.put(cx + k, cy + k, art::pal::DANGER);
                    frame.put(cx + art::ICON - 1 - k, cy + k, art::pal::DANGER);
                }
            }
        }
        py += card.rows() * CELL_H;
        // The closing line: what the good under the mouse is and does, else the hint.
        let close = match over.and_then(|c| card.cells.iter().find(|cell| cell.cargo == c)) {
            Some(cell) => {
                let room = if cell.room > 0 { format!("/{}", cell.room) } else { String::new() };
                match (cell.flow, self.pinned.and_then(|p| self.game.buildings[p as usize].as_ref())) {
                    (Some(flow), Some(b)) => {
                        let how = if b.policy[cell.cargo as usize] == Flow::Auto { " (AUTO)" } else { " (SET)" };
                        format!("{} {}{room} - {}{how}", cell.cargo.name(), cell.have, flow_word(flow))
                    }
                    _ if cell.off == Some(true) => format!("{} - NOT MADE HERE: CLICK TO MAKE IT AGAIN", cell.cargo.name()),
                    _ if cell.off == Some(false) && card.pinned => format!("{} {}{room} - CLICK TO STOP MAKING IT HERE", cell.cargo.name(), cell.have),
                    _ => format!("{} {}{room}", cell.cargo.name(), cell.have),
                }
            }
            None => String::new(),
        };
        if !close.is_empty() {
            text(frame, px, py + 2, &close, DIM);
        }
    }
}

/// What a workshop that makes several things can make, each of which can be
/// switched off on its card.
pub(super) fn products(kind: Kind) -> &'static [Cargo] {
    match kind {
        Kind::Carpenter => &[Cargo::Barrels, Cargo::Carts, Cargo::HorseCarts],
        Kind::Weaponsmith => &[Cargo::Spears, Cargo::Shields, Cargo::Swords, Cargo::Mail],
        Kind::Arrowsmith => &[Cargo::Bows, Cargo::Arrows, Cargo::WoodArrows, Cargo::Bolts],
        _ => &[],
    }
}
