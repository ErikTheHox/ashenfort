//! A building's card, as the owner's reference screenshots lay it out: the
//! name, then rows of a label and its value, rules between the sections,
//! and goods as icon and figure - what a store holds and what it does with
//! each good, what a house has in it, what a workshop has to work on and has
//! made, what a site has to build with. A problem is one short red line;
//! there are no hints and no sentences. Clicking a building pins its card at
//! the right, where a store's goods can be clicked to change what it does
//! with them; pointing at one shows only the name, its main figure and a
//! problem.

use super::status::Trouble;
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
    /// Shown as "have/room" (what a site has been brought of all it costs).
    pub of: bool,
    /// A good of a store with targets, a line of its list.
    pub kept: Option<Kept>,
}

/// What the player has set for a good at a yard or barn: barred from coming
/// in or let in (`Building::barred`, its box), and how much it is to hold
/// (`Building::targets`; `typing`: the digits so far).
pub(super) struct Kept {
    pub barred: bool,
    pub target: u32,
    pub typing: Option<String>,
}

impl Cell {
    fn barred(&self) -> bool {
        self.kept.as_ref().is_some_and(|k| k.barred)
    }
}

/// A good in a block: its icon, what a batch takes or gives (or a tool's
/// wear uses up), how much is here and the most kept here.
pub(super) struct Stock {
    pub cargo: Cargo,
    pub per: u32,
    pub have: u32,
    pub most: u32,
}

/// What a block's ring stands for, for its words.
pub(super) enum Work {
    /// A batch of `secs`; `town_full`: the town's stores are full of what
    /// it makes, so it waits; `most_ins`: the most goods any batch of the
    /// workshop's takes, the band's height.
    Batch { secs: u32, town_full: bool, most_ins: usize },
    /// Tools wearing out, how much faster its people work for them, and
    /// how much a tool for every place makes it (%).
    Wear { pace: u32, most: u32 },
    /// A mine's horses at its gin: how much faster it digs for them (%),
    /// how many there are, and whether they graze today (no hay eaten).
    Horses { pace: u32, horses: u8, grazing: bool },
    /// An animal farm's (`Game::herd_rows`): what it is - written in
    /// place of the feed where none goes in - the head it adds, in place
    /// of a good, and its tip.
    Herd { label: &'static str, figure: String, tip: Vec<String> },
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
    /// A block, as the owner laid it out (2026-11-24): what goes in, each
    /// as its icon, what a batch takes and "here/most" > what comes out the
    /// same way, and how far along the batch at hand is, as a ring (0..=1;
    /// None: idle). A workshop's or a mine's batch, or its tools wearing
    /// out (`to` none: the ring is the next tool's wear).
    Recipe { from: Vec<Stock>, to: Option<Stock>, work: Work, progress: Option<f32> },
    /// A bar: a label, how much against how much (a store's capacity).
    Bar(String, u32, u32),
    /// A workplace's workers against the most it takes, with a - and a +
    /// to set that most (`Command::Staff`); `set`: the player has.
    Workers { have: u8, most: u8, set: bool },
    /// A button across the card, lit if it can be pressed (`button_at`): a
    /// mine's upgrade.
    Button(String, bool),
    /// A workplace's troubles as the status overlay's signs, each with the
    /// line it stands for (its hover tip): on fire, nobody at work, full,
    /// out of or short of a good.
    Signs(Vec<(Trouble, String)>),
    /// What it made a day over the last seven days, oldest first, as bars
    /// (yesterday's lit), and over the past year.
    Days { cargo: Cargo, what: &'static str, days: [u32; 7], year: u32 },
    /// Marks with a figure each, and the words for their tips: how many
    /// the town plan wants here, the most the player allows.
    Marks(Vec<MarkItem>),
    /// The same in TABLE_COLS columns that stand where they are whatever
    /// the figures (the town screen: the owner, 2026-12-03).
    Table(Vec<MarkItem>),
    /// People as pips, a group each - a person filled for each there, dim
    /// for each free place - and the words for its tip: a house's grown-ups
    /// and children, a site's builders.
    Pips(Vec<(Pip, u32, u32)>, Vec<String>),
    /// How far a site is built, in percent: a hammer and a bar.
    Built(u32),
    /// One good on a line (the statistics): its small icon, how much is in
    /// store, what was made each of the last seven days as small bars, over
    /// the past year, and the player's minimum target in a field (clicked:
    /// typed in; `typing`: the digits so far).
    Tally { cargo: Cargo, held: u32, days: [u32; 7], year: u32, target: u32, typing: Option<String> },
    /// A search field over a long list of goods (the owner, 2026-12-06):
    /// what is typed so far, whether it has the keys (`Session::finding`),
    /// and the width it keeps for its card whatever is left of the list.
    Find { text: String, on: bool, w: i32 },
    /// A whole split in parts: a bar, each part its length and colour and
    /// the words for its tip (who is building, carrying, idle).
    Stack(Vec<(u32, [u8; 3], String)>),
    /// A carpenter's, weaponsmith's or arrowsmith's order for one good
    /// (`order_at`): its icon and name
    /// (clicked: made here or not, as the town wants), how many the stores
    /// hold, and - its figure + how many more are ordered (the figure
    /// clicked: typed in; `typing`: the digits so far).
    Order { cargo: Cargo, have: u32, ordered: u16, off: bool, typing: Option<String> },
    /// The population lock on the town screen (the owner, 2026-11-24): a
    /// padlock button, lit while locked; and - [cap] + at the right, the cap
    /// typed in when clicked, red once the villagers have reached it.
    Cap { locked: bool, people: u32, cap: u32, typing: Option<String> },
    /// The tabs of a building with a panel of its own (`tab_at`): the
    /// panel's, then the card's; the card's pressed in (the owner,
    /// 2026-11-30: one window to a building, its parts as tabs).
    Tabs([&'static str; 2]),
    /// Two choices side by side, the one in force pressed in (`choice_at`):
    /// a forester's CUT & PLANT or CLEAR CUT (the owner, 2026-11-30).
    Choice([&'static str; 2], usize),
}

/// A small mark drawn in code before a figure (`Row::Marks`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    /// The town plan's target: a ringed dot.
    Plan,
    /// A limit the player set: a padlock.
    Allow,
    /// A house's roof, by its tier (1 thatch, 2 shingles, 3 tiles).
    Roof(u8),
    /// A starred site's place in the order: a small star.
    Rank,
    /// A top bar picture (people, no work, a skull ...), eight pixels.
    Pic(art::Pic),
    /// A good's small icon, eight pixels.
    Good(Cargo),
    /// A child.
    Child,
    /// Any small picture drawn in code, in the mark's colour.
    Glyph(&'static [&'static str]),
}

/// A mark, its figure, the figure's colour and the words for its tip.
pub(super) type MarkItem = (Mark, String, [u8; 3], String);

/// A `Row::Table`'s columns.
const TABLE_COLS: i32 = 3;

/// How wide a line of marks is.
pub(super) fn marks_w(marks: &[MarkItem]) -> i32 {
    marks.iter().map(|(m, f, ..)| mark_w(*m) + 2 + text_width(f) + 2 * CHAR_W).sum()
}

/// Draws a line of marks, each with its figure, from (x, y).
pub(super) fn draw_marks(frame: &mut Frame, x: i32, y: i32, marks: &[MarkItem]) {
    let mut x = x;
    for (m, figure, colour, _) in marks {
        let tint = match m {
            Mark::Roof(t) => ROOF_COLOURS[(t.clamp(&1, &3) - 1) as usize],
            _ => *colour,
        };
        match *m {
            Mark::Pic(pic) => art::pic(frame, pic, x, y),
            Mark::Good(c) => art::goods_icon_small(frame, c as usize, x, y),
            // (A child stands on the line, as a grown-up's mark does.)
            Mark::Child => art::glyph(frame, &CHILD, x, y + 3, tint),
            Mark::Rank => draw_star(frame, &RANK_MARK, x, y, true),
            m => {
                let glyph = mark_glyph(m);
                art::glyph(frame, glyph, x, y + (7 - glyph.len() as i32).max(0) / 2, tint)
            }
        }
        x += mark_w(*m) + 2;
        text(frame, x, y, figure, *colour);
        x += text_width(figure) + 2 * CHAR_W;
    }
}

/// The tip of the mark at `rx` from a line of marks' left.
pub(super) fn marks_tip(marks: &[MarkItem], rx: i32) -> Option<Vec<String>> {
    let mut x = 0;
    marks.iter().find_map(|(m, figure, _, tip)| {
        x += mark_w(*m) + 2 + text_width(figure) + 2 * CHAR_W;
        (rx >= 0 && rx < x).then(|| vec![tip.clone()])
    })
}

/// A person on a `Row::Pips`: a grown-up (houses no longer show their
/// children: the owner, 2026-11-26).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Pip {
    Adult,
}

/// The marks' pictures, seven pixels high.
const PLAN_MARK: [&str; 7] = ["..###..", ".#...#.", "#..#..#", "#.###.#", "#..#..#", ".#...#.", "..###.."];
const ALLOW_MARK: [&str; 7] = [".###.", "#...#", "#...#", "#####", "##.##", "##.##", "#####"];
const ROOF_MARK: [&str; 7] = ["...#...", "..###..", ".#####.", "#######", ".#...#.", ".#...#.", ".#####."];
/// The roofs' colours: thatch, shingles, tiles.
const ROOF_COLOURS: [[u8; 3]; 3] = [[0xD8, 0xB0, 0x5A], [0x9A, 0x66, 0x38], [0xC0, 0x48, 0x30]];
/// A starred site's place in the order: the card's star, seven pixels high
/// (`draw_star`).
const RANK_MARK: [&str; 7] = ["...#...", "..#*#..", "###Oo##", "#OOooa#", ".#ooa#.", ".#o#a#.", "##...##"];

/// Draws a star (`STAR`, `RANK_MARK`) from its top left: gold when on,
/// dark wood when off - outlined, lit and shaded either way.
fn draw_star(frame: &mut Frame, glyph: &[&str], x: i32, y: i32, on: bool) {
    for (r, row) in glyph.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            let colour = match (ch, on) {
                ('#', _) => art::pal::EDGE,
                ('*', true) => [0xFF, 0xFA, 0xDC],
                ('O', true) => [0xFF, 0xE2, 0x8A],
                ('o', true) => art::pal::TRIM_LIGHT,
                ('a', true) => [0xC0, 0x84, 0x34],
                ('*' | 'O', false) => [0x9B, 0x63, 0x45],
                ('o', false) => art::pal::WOOD_LIGHT,
                ('a', false) => [0x6E, 0x3C, 0x28],
                _ => continue,
            };
            frame.put(x + c as i32, y + r as i32, colour);
        }
    }
}
/// A child, smaller than a grown-up's `PERSON`.
const CHILD: [&str; 4] = [".#.", "###", ".#.", "#.#"];
/// A hammer, for a site's `Row::Built`.
const HAMMER: [&str; 7] = ["..####", ".#####", "..###.", ".##...", "##....", "#.....", "......"];
/// A person, for the workers' pips: filled at work, dim for a free place.
const PERSON: [&str; 5] = [".#.", "###", ".#.", ".#.", "#.#"];
/// A `Button` row's height, and the up arrow at its left (the owner,
/// 2026-11-26: the upgrade button thicker, with an up icon).
const BUTTON_H: i32 = LINE + 7;
/// A tab's height (as a panel's plank) and width.
const TAB_H: i32 = 15;
pub(super) fn tab_w(name: &str) -> i32 {
    text_width(name) + 4 * CHAR_W
}
const UP_ICON: [&str; 7] = ["...#...", "..###..", ".#####.", "#######", "..###..", "..###..", "..###.."];
/// The most pips drawn; more, and the figure says it alone.
const PIPS_MOST: u8 = 10;
/// A sign's plate, and a day's bar on a `Days` row.
const SIGN_W: i32 = art::SIGN_ICON + 4;
const SIGN_GAP: i32 = 3;
const DAY_W: i32 = 5;
pub(super) const DAYS_H: i32 = art::ICON + 2;
/// A `Tally` row's room for what is in store, and a day's small bar.
const TALLY_HELD: i32 = 5 * CHAR_W;
const TALLY_DAY: i32 = 4;

/// Where a click on an order row (`Row::Order`) falls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OrderHit {
    Name,
    Less,
    More,
    Field,
}

/// The most of one good that can be ordered at a workshop.
pub(super) const ORDER_MOST: u32 = 999;
/// An order row's height, and the room its figure takes.
const ORDER_H: i32 = art::ICON + 2;
fn order_figure_w() -> i32 {
    text_width("999_") + 4
}

/// The goods' groups on a store's card, as Whisker Wood's warehouse sorts
/// them, and which a good is in.
const GROUPS: [&str; 5] = ["FOOD", "RAW MATERIALS", "ORES AND FUEL", "GOODS", "ARMS AND GEAR"];
fn group_of(c: Cargo) -> usize {
    if Cargo::EDIBLE.contains(&c) {
        0
    } else if matches!(c, Cargo::Coal | Cargo::IronOre | Cargo::Sulphur | Cargo::Crystals) {
        2
    } else if crate::ui::TOP_ARMS.contains(&c) {
        4
    } else if matches!(c, Cargo::Wood | Cargo::Stone | Cargo::Clay | Cargo::Hemp | Cargo::Grain | Cargo::Hides | Cargo::Wool | Cargo::Hay) {
        1
    } else {
        3
    }
}

/// Whether the player sets how many work here (+ and - on its card): any
/// workplace but those with their own rules - a logistics center's staff
/// and temps, the hall's watch, a market's stalls.
pub(super) fn staffed(kind: Kind) -> bool {
    kind.jobs() > 0 && !matches!(kind, Kind::Logistics | Kind::TownHall | Kind::Market)
}

/// How wide the workers' pips are for `most` places (none past PIPS_MOST).
fn pips_w(most: u8) -> i32 {
    if most > PIPS_MOST { 0 } else { most as i32 * 4 }
}

fn mark_w(m: Mark) -> i32 {
    match m {
        Mark::Pic(_) | Mark::Good(_) => art::TOP_ICON,
        m => mark_glyph(m)[0].len() as i32,
    }
}

fn mark_glyph(m: Mark) -> &'static [&'static str] {
    match m {
        Mark::Plan => &PLAN_MARK,
        Mark::Allow => &ALLOW_MARK,
        Mark::Roof(_) => &ROOF_MARK,
        Mark::Rank => &RANK_MARK,
        Mark::Child => &CHILD,
        Mark::Glyph(g) => g,
        Mark::Pic(_) | Mark::Good(_) => &[],
    }
}

/// A stepper's square buttons and the room its figure takes between them.
const STEP: i32 = LINE + 1;
fn stepper_figure_w() -> i32 {
    text_width("99/99")
}

impl Row {
    fn height(&self) -> i32 {
        match self {
            Row::Rule => 5,
            // (Room for the most a batch of its takes, whichever it is on:
            // a weaver's coat and its clothes one height - the owner,
            // 2026-11-29: nothing on a card shifts.)
            Row::Recipe { from, work, .. } => {
                let ins = match work {
                    Work::Batch { most_ins, .. } => from.len().max(*most_ins),
                    _ => from.len(),
                };
                RECIPE_H.max(ins as i32 * STOCK_H + 6)
            }
            Row::Bar(..) | Row::Workers { .. } => LINE + 3,
            Row::Button(..) => BUTTON_H + 2,
            Row::Tabs(_) | Row::Choice(..) => TAB_H + 4,
            Row::Order { .. } | Row::Cap { .. } => ORDER_H,
            Row::Signs(_) => SIGN_W + 3,
            Row::Days { .. } => DAYS_H,
            Row::Marks(_) | Row::Table(_) => LINE + 1,
            Row::Pips(..) => LINE,
            Row::Built(_) | Row::Stack(_) => LINE + 3,
            Row::Tally { .. } => LINE + 1,
            Row::Find { .. } => LINE + 4,
            _ => LINE,
        }
    }

    fn width(&self) -> i32 {
        match self {
            Row::Pair(l, v, _) => text_width(l) + 3 * CHAR_W + text_width(v),
            Row::Line(t, _) | Row::Heading(t) => text_width(t),
            Row::Rule => 0,
            Row::Recipe { from, to, work, .. } => {
                let ins = from.iter().map(stock_w).max().unwrap_or(0);
                let out = to.as_ref().map_or_else(|| text_width(&wear_figure(work)), stock_w);
                // (An animal farm's line with no feed: its name before the ">".)
                let ins = match work {
                    Work::Herd { label, .. } if from.is_empty() => text_width(label),
                    _ => ins,
                };
                let arrow = !from.is_empty() || matches!(work, Work::Herd { .. });
                3 + ins + if arrow { 3 * CHAR_W } else { 0 } + out + 4 + RECIPE_H + 4
            }
            Row::Bar(l, ..) => text_width(l) + 14 * CHAR_W,
            Row::Workers { most, .. } => pips_w(*most).max(text_width("WORKERS")) + 3 * CHAR_W + 2 * STEP + stepper_figure_w() + 8,
            Row::Button(t, _) => text_width(t) + 4 * CHAR_W + UP_ICON[0].len() as i32 + 4,
            Row::Tabs(names) | Row::Choice(names, _) => names.iter().map(|n| tab_w(n)).sum::<i32>() + 2,
            Row::Signs(v) => v.len() as i32 * (SIGN_W + SIGN_GAP),
            Row::Days { year, .. } => art::ICON + 4 + 7 * DAY_W + 2 * CHAR_W + text_width(&year.to_string()),
            Row::Marks(v) => marks_w(v),
            Row::Table(_) => TABLE_COLS * (art::TOP_ICON + 2 + text_width("99999") + CHAR_W),
            Row::Pips(groups, _) => groups.iter().map(|&(_, _, most)| most.min(PIPS_MOST as u32) as i32 * 4 + 2 * CHAR_W).sum(),
            Row::Built(_) | Row::Stack(_) => 20 * CHAR_W,
            Row::Tally { .. } => tally_w(),
            Row::Find { w, .. } => *w,
            Row::Cap { .. } => lock_button_w() + 2 * CHAR_W + 2 * STEP + cap_figure_w() + 6,
            Row::Order { cargo, .. } => art::ICON + 3 + text_width("HORSE CARTS").max(text_width(cargo.name())) + 2 * CHAR_W + text_width("999") + 2 * CHAR_W + 2 * STEP + order_figure_w() + 6,
        }
    }
}

/// A one-pixel frame round a box.
fn outline(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    for (rx, ry, rw, rh) in [(x, y, w, 1), (x, y + h - 1, w, 1), (x, y, 1, h), (x + w - 1, y, 1, h)] {
        frame.rect(rx, ry, rw, rh, BRIGHT);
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
    /// A workplace's switch, beside its star on its pinned card (true:
    /// switched off - `Building::disabled`).
    pub off: Option<bool>,
    /// Where the goods fall into groups, each under its name: the first
    /// cell's index and the name (none: one grid).
    pub groups: Vec<(usize, &'static str)>,
}

/// A cell's size: the icon, its figure beside it, a fill bar under that.
const CELL_W: i32 = art::ICON + 2 + 4 * CHAR_W + 3;
const CELL_H: i32 = art::ICON + 3;
/// A list's line (`Card::is_list`), as on the
/// statistics: the box that bars it, the small icon, what is here - from
/// LIST_HELD_X - and the target's - [field] +.
const LIST_ROW_H: i32 = LINE + 2;
const LIST_BOX: i32 = 7;
const LIST_HELD_X: i32 = LIST_BOX + 2 + art::TOP_ICON + 2;
/// A statistics line's width (`Row::Tally`).
pub(super) fn tally_w() -> i32 {
    art::TOP_ICON + 2 + TALLY_HELD + 7 * TALLY_DAY + 2 * CHAR_W + text_width("9999") + CHAR_W + target_w()
}
/// Does a good named `name` pass a search for `find` (in capitals, as the
/// names are; nothing typed passes all)?
pub(super) fn found(name: &str, find: &str) -> bool {
    name.contains(find.trim())
}
fn list_w() -> i32 {
    LIST_HELD_X + TALLY_HELD + target_w()
}
/// A recipe row's height: room for its ring; and a good's line in it.
const RECIPE_H: i32 = 26;
const STOCK_H: i32 = art::ICON + 1;

/// A good's width in a block: icon, what a batch takes, "here/most".
fn stock_w(s: &Stock) -> i32 {
    art::ICON + 2 + text_width(&s.per.to_string()) + CHAR_W + text_width(&format!("{}/{}", s.have, s.most))
}

/// A tools block's figure in place of a product: how much faster.
fn wear_figure(work: &Work) -> String {
    match work {
        Work::Wear { pace, .. } | Work::Horses { pace, .. } => format!("+{pace}%"),
        Work::Herd { figure, .. } => figure.clone(),
        Work::Batch { .. } => String::new(),
    }
}

/// A batch's time in words: a kiln's burn in days, else seconds.
fn batch_time(secs: u32) -> String {
    let day = crate::config::DAY_TICKS / crate::config::TICKS_PER_SEC;
    match secs / day {
        d if d > 0 && secs % day == 0 => format!("{d} DAY{}", if d == 1 { "" } else { "S" }),
        _ => format!("{secs} S"),
    }
}

/// A good drawn in a block at (x, y), the line's top: its icon, what a
/// batch takes in gold, then "here/most" - red if short of a batch (an
/// input), amber at its most (or `full`).
fn draw_stock(frame: &mut Frame, s: &Stock, x: i32, y: i32, input: bool, full: bool) {
    art::goods_icon(frame, s.cargo as usize, x, y);
    let ty = y + (art::ICON - CHAR_H) / 2;
    let per = s.per.to_string();
    text(frame, x + art::ICON + 2, ty, &per, GOLD);
    let colour = if input && s.have < s.per.max(1) {
        art::pal::DANGER
    } else if full || (s.most > 0 && s.have >= s.most && !input) {
        art::pal::WARNING
    } else {
        BRIGHT
    };
    text(frame, x + art::ICON + 2 + text_width(&per) + CHAR_W, ty, &format!("{}/{}", s.have, s.most), colour);
}

/// A site's star, nine pixels square (the owner, 2026-12-06: "make it
/// stand out"): outlined dark (`#`), lit from the top left - its bright
/// faces (`O`), its middle (`o`), its faces in shade (`a`) - and a glint at
/// its top point (`*`). Drawn by `draw_star`.
const STAR: [&str; 9] = ["....#....", "...#*#...", "...#O#...", "####Oo###", "#OOOoooa#", ".#Oooaa#.", "..#oaa#..", ".#oa#aa#.", "##.....##"];
/// A workplace's switch beside the star, as large: a power sign, the ring
/// broken at the top for its bar.
const POWER: [&str; 7] = ["...#...", ".#.#.#.", "#..#..#", "#..#..#", "#.....#", ".#...#.", "..###.."];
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
    /// figure (workers, people, how far built), any problem and its priority.
    fn glance(mut self) -> Card {
        // (Signs in words: a pointed-at card has no tips.)
        let rows: Vec<Row> = std::mem::take(&mut self.rows)
            .into_iter()
            .flat_map(|r| match r {
                Row::Signs(v) => v.into_iter().map(|(_, line)| Row::Line(line, WARN)).collect(),
                r => vec![r],
            })
            .collect();
        let first = rows.iter().position(|r| matches!(r, Row::Pair(..) | Row::Pips(..)));
        self.rows = rows.into_iter().enumerate().filter(|(k, r)| Some(*k) == first || matches!(r, Row::Built(_)) || matches!(r, Row::Line(_, c) if *c == WARN || *c == GOLD)).map(|(_, r)| r).collect();
        self.cells.clear();
        self
    }

    /// The goods as lines, not a grid: a store's with targets
    /// (`Kind::has_targets`), `per_row` of them side by side.
    fn is_list(&self) -> bool {
        self.cells.iter().any(|c| c.kept.is_some())
    }

    /// A cell's size: a grid's, or a list's line and a gap after.
    fn cell_size(&self) -> (i32, i32) {
        if self.is_list() { (list_w() + 2 * CHAR_W, LIST_ROW_H) } else { (CELL_W, CELL_H) }
    }

    /// Where each cell stands below `cells_top`, where each group's name
    /// does, and how tall the goods are in all: one grid, or a grid a group
    /// under its name.
    fn cell_spots(&self) -> (Vec<(i32, i32)>, Vec<(i32, &'static str)>, i32) {
        let per = self.per_row.max(1);
        let (cell_w, cell_h) = self.cell_size();
        let mut spots = Vec::with_capacity(self.cells.len());
        let mut heads = Vec::new();
        if self.groups.is_empty() {
            for k in 0..self.cells.len() {
                spots.push(((k % per) as i32 * cell_w, (k / per) as i32 * cell_h));
            }
            return (spots, heads, self.cells.len().div_ceil(per) as i32 * cell_h);
        }
        let mut y = 0;
        for (g, &(start, name)) in self.groups.iter().enumerate() {
            let end = self.groups.get(g + 1).map_or(self.cells.len(), |n| n.0);
            heads.push((y, name));
            y += LINE;
            for k in 0..end - start {
                spots.push(((k % per) as i32 * cell_w, y + (k / per) as i32 * cell_h));
            }
            y += (end - start).div_ceil(per) as i32 * cell_h + 2;
        }
        (spots, heads, y)
    }

    /// The card's width and height, its frame included.
    pub fn size(&self) -> (i32, i32) {
        // (The title centred, with room for the star - and the switch
        // beside it - either side.)
        let icons = self.star.is_some() as i32 + self.off.is_some() as i32;
        let star = 2 * icons * (STAR.len() as i32 + CHAR_W);
        let text = std::iter::once(text_width(&self.title) + star).chain(self.rows.iter().map(Row::width)).max().unwrap_or(0);
        let grid = self.per_row.min(self.cells.len()) as i32 * self.cell_size().0;
        let w = text.max(grid).max(if self.pinned { 22 * CHAR_W } else { 0 });
        (w + 2 * self.pad(), self.cells_top() + self.cell_spots().2 + 2 * self.pad() - 3)
    }

    /// Where the star is drawn, for a card drawn at (x, y): its top left -
    /// left of the title, clear of the close X at the right.
    fn star_spot(&self, x: i32, y: i32) -> (i32, i32) {
        // (A pixel up: nine pixels high, it would touch the rule under the
        // title.)
        (x + self.pad(), y + self.pad() - 1)
    }

    /// Where the switch is drawn: right of the star.
    fn off_spot(&self, x: i32, y: i32) -> (i32, i32) {
        let (sx, sy) = self.star_spot(x, y);
        (sx + if self.star.is_some() { STAR.len() as i32 + CHAR_W } else { 0 }, sy)
    }

    /// Is (mx, my) on the switch, for a card drawn at (x, y)?
    pub fn off_at(&self, x: i32, y: i32, mx: i32, my: i32) -> bool {
        let (sx, sy) = self.off_spot(x, y);
        let n = POWER.len() as i32;
        self.off.is_some() && (sx - 1..sx + n + 2).contains(&mx) && (sy - 2..sy + n + 2).contains(&my)
    }

    /// Is (mx, my) on the star (with a pixel or two round it), for a card drawn at (x, y)?
    pub fn star_at(&self, x: i32, y: i32, mx: i32, my: i32) -> bool {
        let (sx, sy) = self.star_spot(x, y);
        let n = STAR.len() as i32;
        self.star.is_some() && (sx - 2..sx + n + 1).contains(&mx) && (sy - 2..sy + n + 2).contains(&my)
    }

    /// The goods' figures that can be typed in, in the order Tab goes
    /// through them: the statistics' minimum targets down the card, then a
    /// store's targets down the list's left column and on down its right.
    pub fn fields(&self) -> Vec<u8> {
        let tallies = self.rows.iter().filter_map(|r| if let Row::Tally { cargo, .. } = r { Some(*cargo as u8) } else { None });
        let (n, per) = (self.cells.len(), self.per_row.max(1));
        let down = (0..per).flat_map(|col| (col..n).step_by(per)).filter(|&k| self.cells[k].kept.is_some()).map(|k| self.cells[k].cargo as u8);
        tallies.chain(down).collect()
    }

    /// The field being typed into, if it is on this card: its top, down
    /// from the card's own top, and its height.
    pub fn typing_span(&self) -> Option<(i32, i32)> {
        let mut ry = self.pad() + LINE + 5;
        for row in &self.rows {
            if let Row::Tally { typing: Some(_), .. } | Row::Order { typing: Some(_), .. } | Row::Cap { typing: Some(_), .. } = row {
                return Some((ry, row.height()));
            }
            ry += row.height();
        }
        let k = self.cells.iter().position(|c| c.kept.as_ref().is_some_and(|k| k.typing.is_some()))?;
        Some((self.pad() + self.cells_top() + self.cell_spots().0[k].1, self.cell_size().1))
    }

    /// Which row (its index) is at height my, for a card drawn at y.
    pub fn row_at(&self, y: i32, my: i32) -> Option<usize> {
        let mut ry = y + self.pad() + LINE + 5;
        for (k, row) in self.rows.iter().enumerate() {
            if (ry..ry + row.height()).contains(&my) {
                return Some(k);
            }
            ry += row.height();
        }
        None
    }

    /// The row's top, for a card drawn at y, of the first row `is` picks.
    fn row_top(&self, y: i32, is: impl Fn(&Row) -> bool) -> Option<(i32, &Row)> {
        let mut ry = y + self.pad() + LINE + 5;
        for row in &self.rows {
            if is(row) {
                return Some((ry, row));
            }
            ry += row.height();
        }
        None
    }

    /// Is (mx, my) on its button, and may it be pressed, for a card drawn at (x, y)?
    pub fn button_at(&self, x: i32, y: i32, mx: i32, my: i32) -> bool {
        let Some((ry, Row::Button(_, on))) = self.row_top(y, |r| matches!(r, Row::Button(..))) else { return false };
        *on && (ry..ry + BUTTON_H).contains(&my) && (x + self.pad()..x + self.size().0 - self.pad()).contains(&mx)
    }

    /// The tab at (mx, my), for a card drawn at (x, y): 0 the panel's, 1 the card's.
    pub fn tab_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<usize> {
        let (ry, Row::Tabs(names)) = self.row_top(y, |r| matches!(r, Row::Tabs(_)))? else { return None };
        Self::pair_at(ry, names, x + self.pad(), mx, my)
    }

    /// The choice at (mx, my), for a card drawn at (x, y): 0 the first, 1 the second.
    pub fn choice_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<usize> {
        let (ry, Row::Choice(names, _)) = self.row_top(y, |r| matches!(r, Row::Choice(..)))? else { return None };
        Self::pair_at(ry, names, x + self.pad(), mx, my)
    }

    /// Which of two buttons side by side, the first's left edge at `left` and
    /// their top at `ry`, is at (mx, my) (`Row::Tabs`, `Row::Choice`).
    fn pair_at(ry: i32, names: &[&str; 2], left: i32, mx: i32, my: i32) -> Option<usize> {
        if !(ry..ry + TAB_H).contains(&my) {
            return None;
        }
        let w0 = tab_w(names[0]);
        if (left..left + w0).contains(&mx) {
            Some(0)
        } else {
            (left + w0 + 2..left + w0 + 2 + tab_w(names[1])).contains(&mx).then_some(1)
        }
    }

    /// The workers' - (-1) or + (1) at (mx, my), for a card drawn at (x, y).
    pub fn step_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<i8> {
        let (ry, _) = self.row_top(y, |r| matches!(r, Row::Workers { .. }))?;
        let right = x + self.size().0 - self.pad();
        let (plus, minus) = (right - STEP, right - 2 * STEP - stepper_figure_w() - 6);
        if !(ry..ry + STEP).contains(&my) {
            return None;
        }
        if (plus..plus + STEP).contains(&mx) {
            Some(1)
        } else if (minus..minus + STEP).contains(&mx) {
            Some(-1)
        } else {
            None
        }
    }

    /// The order row at (mx, my), and where on it, for a card drawn at (x, y).
    pub fn order_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<(Cargo, OrderHit)> {
        let mut ry = y + self.pad() + LINE + 5;
        let right = x + self.size().0 - self.pad();
        let (plus, minus) = order_buttons(right);
        for row in &self.rows {
            if let Row::Order { cargo, .. } = row
                && (ry..ry + ORDER_H).contains(&my)
            {
                let hit = if (plus..plus + STEP).contains(&mx) {
                    OrderHit::More
                } else if (minus..minus + STEP).contains(&mx) {
                    OrderHit::Less
                } else if (minus + STEP..plus).contains(&mx) {
                    OrderHit::Field
                } else if (x + self.pad()..x + self.pad() + art::ICON + 3 + text_width(cargo.name())).contains(&mx) {
                    OrderHit::Name
                } else {
                    return None;
                };
                return Some((*cargo, hit));
            }
            ry += row.height();
        }
        None
    }

    /// Is (mx, my) on its search field (`Row::Find`), for a card drawn at (x, y)?
    pub fn find_at(&self, x: i32, y: i32, mx: i32, my: i32) -> bool {
        let Some((ry, _)) = self.row_top(y, |r| matches!(r, Row::Find { .. })) else { return false };
        (ry..ry + LINE + 2).contains(&my) && (x + self.pad()..x + self.size().0 - self.pad()).contains(&mx)
    }

    /// The good whose minimum target (`Row::Tally`) is at (mx, my), for a
    /// card drawn at (x, y), and where: its - (`Less`), its field or its +.
    pub fn target_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<(Cargo, OrderHit)> {
        let hit = target_hit(x + self.size().0 - self.pad(), mx)?;
        match self.rows[self.row_at(y, my)?] {
            Row::Tally { cargo, .. } => Some((cargo, hit)),
            _ => None,
        }
    }

    /// Where on the population lock's row (mx, my) falls, for a card drawn
    /// at (x, y): its padlock button (`Name`), -, the figure or +.
    pub fn cap_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<OrderHit> {
        let (ry, _) = self.row_top(y, |r| matches!(r, Row::Cap { .. }))?;
        let (left, right) = (x + self.pad(), x + self.size().0 - self.pad());
        let (plus, minus) = cap_buttons(right);
        let by = ry + (ORDER_H - STEP) / 2;
        if !(by..by + STEP).contains(&my) {
            return None;
        }
        if (plus..plus + STEP).contains(&mx) {
            Some(OrderHit::More)
        } else if (minus..minus + STEP).contains(&mx) {
            Some(OrderHit::Less)
        } else if (minus + STEP..plus).contains(&mx) {
            Some(OrderHit::Field)
        } else if (left..left + lock_button_w()).contains(&mx) {
            Some(OrderHit::Name)
        } else {
            None
        }
    }

    /// The cell at (mx, my), for a card drawn at (x, y).
    pub fn cell_at(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<&Cell> {
        self.cell_hit(x, y, mx, my).map(|(cell, _)| cell)
    }

    /// The cell at (mx, my), and on a list's line where: its box or icon
    /// (`Name`: bars the good or lets it in) or its target's -, field or +.
    pub fn cell_hit(&self, x: i32, y: i32, mx: i32, my: i32) -> Option<(&Cell, Option<OrderHit>)> {
        let (cx, cy) = (mx - x - self.pad(), my - y - self.pad() - self.cells_top());
        let spots = self.cell_spots().0;
        let (w, h) = self.cell_size();
        // (A list's lines: the gap after each is not its own.)
        let w = if self.is_list() { w - 2 * CHAR_W } else { w };
        let k = spots.iter().position(|&(sx, sy)| (sx..sx + w).contains(&cx) && (sy..sy + h).contains(&cy))?;
        let cell = self.cells.get(k)?;
        let lx = cx - spots[k].0;
        let hit = if lx < LIST_HELD_X { Some(OrderHit::Name) } else { target_hit(list_w(), lx) };
        Some((cell, hit.filter(|_| cell.kept.is_some())))
    }
}

/// An order row's - and + buttons' left edges, for the card's inner right edge.
fn order_buttons(right: i32) -> (i32, i32) {
    (right - STEP, right - 2 * STEP - order_figure_w() - 4)
}

/// The population lock's figure, its padlock button's width, and its - and
/// + buttons' left edges for the card's inner right edge.
fn cap_figure_w() -> i32 {
    text_width("99999_") + 4
}
fn lock_button_w() -> i32 {
    STEP + 2 + text_width("LOCKED") + 3
}
fn cap_buttons(right: i32) -> (i32, i32) {
    (right - STEP, right - 2 * STEP - cap_figure_w() - 4)
}

/// A minimum target's - [field] + on the statistics (the owner,
/// 2026-12-02): their width, and the + and - buttons' left edges for the
/// card's inner right edge.
fn target_w() -> i32 {
    cap_figure_w() + 2 * STEP + 4
}
fn target_buttons(right: i32) -> (i32, i32) {
    (right - STEP, right - target_w())
}

/// Where on a target's - [field] +, its right edge at `right`, mx falls.
fn target_hit(right: i32, mx: i32) -> Option<OrderHit> {
    let (plus, minus) = target_buttons(right);
    if (plus..plus + STEP).contains(&mx) {
        Some(OrderHit::More)
    } else if (minus..minus + STEP).contains(&mx) {
        Some(OrderHit::Less)
    } else {
        (minus + STEP..plus).contains(&mx).then_some(OrderHit::Field)
    }
}

/// A target's - [field] +, its right edge at `right`: gold once `held` is as
/// much, red while it is less, dim with none set.
fn draw_target(frame: &mut Frame, right: i32, y: i32, held: u32, target: u32, typing: Option<&String>) {
    let (plus, minus) = target_buttons(right);
    for (bx, glyph) in [(minus, &art::MINUS[..]), (plus, &art::PLUS[..])] {
        art::button_box(frame, bx, y - 1, STEP, LINE, art::Tone::Plain);
        art::glyph(frame, glyph, bx + (STEP - 5) / 2, y - 1 + (LINE - glyph.len() as i32) / 2, GOLD);
    }
    let fx = minus + STEP + 2;
    art::slot_box(frame, fx, y - 1, cap_figure_w(), LINE, if typing.is_some() { art::Tone::Lit } else { art::Tone::Plain });
    let f = typing.map_or(target.to_string(), |d| format!("{d}_"));
    let colour = if typing.is_some() || (target > 0 && held >= target) { GOLD } else if target > 0 { art::pal::DANGER } else { DIM };
    text(frame, fx + (cap_figure_w() - text_width(&f)) / 2, y, &f, colour);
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

/// A store's good as a line of its list (`Card::is_list`), at (x, y):
/// its box - ticked while let in, empty and the line dimmed while barred -
/// the top bar's icon, what is here, and its target.
fn draw_line(frame: &mut Frame, cell: &Cell, kept: &Kept, x: i32, y: i32, over: bool) {
    let barred = kept.barred;
    if over {
        frame.rect_blend(x - 1, y, list_w() + 2, LIST_ROW_H - 1, art::pal::TRIM, 50);
    }
    let by = y + (LIST_ROW_H - 1 - LIST_BOX) / 2;
    frame.rect(x, by, LIST_BOX, LIST_BOX, BAR_BACK);
    outline(frame, x, by, LIST_BOX, LIST_BOX);
    if !barred {
        // A tick.
        for (dx, dy) in [(1, 3), (2, 4), (3, 3), (4, 2), (5, 1)] {
            frame.put(x + dx, by + dy, MARK_IN);
        }
    }
    let iy = y + (LIST_ROW_H - 1 - art::TOP_ICON) / 2;
    art::goods_icon_small(frame, cell.cargo as usize, x + LIST_BOX + 2, iy);
    if barred {
        frame.rect_blend(x + LIST_BOX + 2, iy, art::TOP_ICON, art::TOP_ICON, art::pal::EDGE, 150);
    }
    let ty = y + (LIST_ROW_H - 1 - CHAR_H) / 2;
    let near_full = cell.room > 0 && cell.have * 10 >= cell.room * 9;
    let colour = if barred || cell.have == 0 { DIM } else if near_full { WARN } else { INK };
    // (Arrows by the arrow: `Cargo::shown`.)
    let c = cell.cargo;
    text(frame, x + LIST_HELD_X, ty, &c.shown(cell.have).to_string(), colour);
    draw_target(frame, x + list_w(), ty, c.shown(cell.have), c.shown(kept.target), kept.typing.as_ref());
}

/// What a store holds, of what it has room for.
pub(super) fn capacity(b: &Building) -> (u32, u32) {
    match b.kind().holds() {
        // (A yard or a barn: what it holds in all, every good sharing it.)
        Some(all) => (b.held(), all),
        // (An arrow supply: its one box, the arrows of both kinds in it.)
        None if b.kind() == Kind::ArrowSupply => (Cargo::QUIVER.iter().map(|&c| c.shown(b.goods[c as usize])).sum(), Cargo::Arrows.shown(crate::config::ARROW_SUPPLY_STORE)),
        None => Cargo::ALL.iter().fold((0, 0), |(h, r), &c| if b.room(c as usize) > 0 { (h + c.shown(b.goods[c as usize]), r + c.shown(b.room(c as usize))) } else { (h, r) }),
    }
}

impl Session {
    /// The card of building `i`, if it has one: every building but a
    /// finished bridge - a wall's, a gatehouse's or a moat's piece the card
    /// of its whole line (`line_card`).
    pub(super) fn card(&self, i: u16, pinned: bool) -> Option<Card> {
        let b = self.game.buildings.get(i as usize)?.as_ref()?;
        let kind = b.kind();
        // (A bridge has a card as any building: a site's, to star it - the
        // owner's ask, 2026-11-20; finished, since 2026-12-06, its upgrade
        // to stone - none before.)
        if kind.laid() {
            let card = self.line_card(self.game.line_with(i)?, pinned);
            return Some(if pinned { card } else { card.glance() });
        }
        let card = if !b.built {
            self.site_card(b, i)
        } else if kind.is_store() {
            self.store_card(b, i, pinned)
        } else if kind.is_home() {
            self.home_card(b, i)
        } else {
            self.work_card(b, i, pinned)
        };
        // A pinned site has a star to click: starred, it is built before the
        // rest; a pinned workplace the same star for its priority - first,
        // always full (2026-11-23, in place of a switch across the card).
        let star = if !b.built {
            pinned.then(|| self.game.starred.contains(&i))
        } else {
            (pinned && b.jobs() > 0 && staffed(kind) && !kind.is_store() && !kind.is_home()).then_some(b.first)
        };
        // (And beside a workplace's star its switch: the owner, 2026-11-30.)
        let off = (b.built && star.is_some()).then_some(b.disabled);
        let mut card = Card { pinned, star, off, ..card };
        // Its own panel's tab and the card's, on top (the card's tab shown).
        if pinned && let Some(names) = self.tabs(i) {
            card.rows.insert(0, Row::Tabs(names));
        }
        // Its health (siege-plan.md, B: "give helth bar to buildings, when
        // clicked"): what the dead's hands and a giant's club have left of
        // it, on the card.
        if b.built {
            let whole = b.pose.build_work();
            if pinned {
                // (In hundredths: what is whole is the work it took to build.
                // Damaged, it has its sign too - `status::trouble` - which
                // the card pointed at says in words.)
                // (A store's under its capacity, so that its
                // CHECK ALL / CLEAR stands right over its goods.)
                let health = Row::Bar("HEALTH".to_string(), b.progress.min(whole) * 100 / whole.max(1), 100);
                match card.rows.iter().position(|r| matches!(r, Row::Bar(l, ..) if l == "CAPACITY")) {
                    Some(k) => card.rows.insert(k + 1, health),
                    None => card.rows.push(health),
                }
            }
        }
        Some(if pinned { card } else { card.glance() })
    }

    /// The card's name: the building's, as its line has it.
    fn card_title(&self, b: &Building, i: u16) -> String {
        let described = self.describe(b, Some(i));
        let name = described.split(" - ").next().unwrap_or(&described);
        name.split(' ').take_while(|w| !w.contains('/') && !w.contains('%')).collect::<Vec<_>>().join(" ")
    }

    /// A store. Pinned, on one page under headings (owner, 2026-11-21; tabs
    /// before): a logistics center's WORK and HAULING first (`hauler_rows`),
    /// then STORAGE - its capacity, what is nearly full - and LOGISTICS,
    /// every good it has room for, to set what it gathers and sends - with
    /// targets, which it takes and how much of each it is to hold.
    /// Pointed at: what it holds or gathers, and whether it is nearly full.
    pub(super) fn store_card(&self, b: &Building, i: u16, pinned: bool) -> Card {
        // One with targets, pinned: its goods as lines, two side by side,
        // each with its box to bar it (the owner, 2026-12-02) and its target
        // (2026-12-03, in place of what it gathers and sends away).
        let list = pinned && b.kind().has_targets();
        let typing = |c: Cargo| self.typing.as_ref().filter(|t| (t.0, t.1) == (STORE_TYPING, c as u8) && self.order_at() == Some(i)).map(|t| t.2.clone());
        let kept = |c: Cargo| Kept { barred: b.barred[c as usize], target: b.targets[c as usize], typing: typing(c) };
        let mut cells: Vec<Cell> = Cargo::ALL
            .iter()
            // (A barred good has no room: listed all the same, to let it in again.)
            .filter(|&&c| (b.room(c as usize) > 0 || (list && b.barred[c as usize])) && (pinned || b.goods[c as usize] > 0 || b.flow[c as usize] == Flow::Pull))
            .map(|&c| Cell { cargo: c, have: b.goods[c as usize], room: b.room(c as usize), flow: (!list).then_some(b.flow[c as usize]), off: None, of: false, kept: list.then(|| kept(c)) })
            .collect();
        // Pinned, the goods in their groups, each under its name, as Whisker
        // Wood's warehouse (a list's without the names); pointed at, what it
        // holds first.
        let mut groups = Vec::new();
        if pinned {
            cells.sort_by_key(|c| group_of(c.cargo));
            for (k, c) in cells.iter().enumerate() {
                let g = group_of(c.cargo);
                if !list && (k == 0 || group_of(cells[k - 1].cargo) != g) {
                    groups.push((k, GROUPS[g]));
                }
            }
        } else {
            cells.sort_by_key(|c| c.have == 0);
        }
        let mut rows = if b.kind() == Kind::Logistics { self.hauler_rows(b, pinned) } else { Vec::new() };
        if pinned {
            rows.push(Row::Heading("STORAGE".to_string()));
            // The whole store's room, as Whisker Wood's warehouse shows it.
            let (have, room) = capacity(b);
            rows.push(Row::Bar("CAPACITY".to_string(), have, room));
        }
        if b.burning > 0 {
            rows.push(Row::Line("ON FIRE".to_string(), WARN));
        }
        // (Not a barred good: it has no room, and is on its way out.)
        let full: Vec<&str> = cells.iter().filter(|c| c.have * 10 >= c.room * 9 && c.have > 0 && !c.barred()).map(|c| c.cargo.name()).collect();
        if !full.is_empty() {
            let names = if full.len() > 3 { format!("{} AND MORE", full[..3].join(", ")) } else { full.join(", ") };
            rows.push(Row::Line(format!("NEARLY FULL: {names}"), WARN));
        }
        if cells.iter().all(|c| c.have == 0) {
            rows.push(Row::Line("EMPTY".to_string(), DIM));
        }
        rows.push(Row::Rule);
        if pinned {
            rows.push(Row::Heading("LOGISTICS".to_string()));
        }
        // All let in or all barred at once, pressed in when all are; neither
        // when some are barred.
        if list {
            let barred = cells.iter().filter(|c| c.barred()).count();
            let on = if barred == 0 { 0 } else if barred == cells.len() { 1 } else { 2 };
            rows.push(Row::Choice(["CHECK ALL", "CLEAR"], on));
            // The list searched: only the goods whose name holds what is typed.
            rows.push(Row::Find { text: self.find[1].clone(), on: self.finding == Some(1), w: 2 * (list_w() + 2 * CHAR_W) });
            cells.retain(|c| found(c.cargo.name(), &self.find[1]));
        }
        // (A garrison's pinned card leaves room at the left for its panel.)
        let per_row = if list { 2 } else if !pinned { 5 } else if crate::sim::war::is_garrison(b.kind()) { 4 } else { 6 };
        Card { title: self.card_title(b, i), rows, cells, per_row, pinned, star: None, off: None, groups }
    }

    /// A logistics center's own rows: its haulers like any workplace's
    /// workers - pinned, the most allowed set with - and +, and its upgrade
    /// to twice the haulers - and, pinned, the hauling the whole
    /// town wants (owner, 2026-11-21): the loads waiting, and its haulers
    /// at work and waiting. Loads waiting with none waiting for one: more
    /// haulers are wanted.
    fn hauler_rows(&self, b: &Building, pinned: bool) -> Vec<Row> {
        let g = &self.game;
        let places = b.jobs();
        let most = b.staff.unwrap_or(places);
        if !pinned {
            return vec![Row::Pair("WORKERS".to_string(), format!("{}/{most}", b.workers), INK)];
        }
        let mut rows = vec![Row::Heading("WORK".to_string()), Row::Workers { have: b.workers, most, set: b.staff.is_some() }];
        rows.extend(upgrade_rows(b, "TWICE THE HAULERS"));
        rows.push(Row::Rule);
        rows.push(Row::Heading("HAULING IN THE TOWN".to_string()));
        let (loads, urgent) = g.hauls.iter().fold((0u32, 0u32), |(l, u), h| (l + h.loads as u32, u + if h.urgent { h.loads as u32 } else { 0 }));
        let haulers = g.npcs.iter().filter(|n| g.buildings.get(n.job as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::Logistics)).count();
        let waiting = g.haulers_free.min(haulers);
        rows.push(Row::Pair("LOADS WAITING".to_string(), if urgent > 0 { format!("{loads} ({urgent} URGENT)") } else { loads.to_string() }, if urgent > 0 { WARN } else { INK }));
        rows.push(Row::Pair("HAULERS AT WORK".to_string(), format!("{}/{haulers}", haulers - waiting), INK));
        rows.push(if loads > 0 && waiting == 0 {
            Row::Line("MORE HAULERS WANTED".to_string(), LOSS)
        } else {
            Row::Line("ENOUGH HAULERS".to_string(), GOOD)
        });
        rows.push(Row::Rule);
        rows
    }

    /// A house: who lives there; its food, water and fuel.
    fn home_card(&self, b: &Building, i: u16) -> Card {
        let g = &self.game;
        let kind = b.kind();
        let grown = kind.beds().1;
        let adults = g.adults_by_home()[i as usize];
        // Its grown-ups as people, a dim one for each free place - no
        // children counted (the owner, 2026-11-25 and 26).
        let tip = vec![format!("GROWN-UPS {adults} OF {grown}")];
        let mut rows = vec![Row::Pips(vec![(Pip::Adult, adults as u32, grown as u32)], tip)];
        // Its troubles as signs (their words in the tips), words for the rest.
        let mut signs: Vec<(Trouble, String)> = Vec::new();
        // Its tier, by its roof.
        if b.residents > 0 {
            let roof = ["THATCH", "SHINGLES", "TILES"][(b.tier.clamp(1, 3) - 1) as usize];
            let t = (b.tier.clamp(1, 3) - 1) as usize;
            let mut tip = format!("TIER {} - {roof}", b.tier);
            if ROOF_FUEL[t] < 100 {
                tip += &format!(" - {}% LESS FUEL", 100 - ROOF_FUEL[t]);
            }
            if ROOF_PACE[t] > 1.0 {
                tip += &format!(" - {:.0}% FASTER WORK", (ROOF_PACE[t] - 1.0) * 100.0);
            }
            rows.push(Row::Marks(vec![(Mark::Roof(b.tier), b.tier.to_string(), INK, tip)]));
            if b.joining.is_some() {
                // Joining the cottage beside it into a town house: the wood
                // for it, then the work.
                let needs = crate::sim::homes::roof_needs(b);
                let doing = if needs.iter().all(|&(c, n)| b.goods[c as usize] >= n) {
                    "BUILDING".to_string()
                } else {
                    needs.iter().map(|&(c, n)| format!("{} {}/{n}", c.name(), b.goods[c as usize].min(n))).collect::<Vec<_>>().join(" ")
                };
                rows.push(Row::Pair("TOWN HOUSE".to_string(), format!("JOINING - {doing}"), GOOD));
            } else if let Some((cargo, wanted)) = crate::sim::homes::next_roof(b).filter(|_| b.roofing) {
                let got = b.goods[cargo as usize].min(wanted);
                let doing = if got >= wanted { "ROOFING".to_string() } else { format!("{} {got}/{wanted}", cargo.name()) };
                let to = if b.tier == 1 { "SHINGLES" } else { "TILES" };
                rows.push(Row::Pair("NEW ROOF".to_string(), format!("{to} - {doing}"), GOOD));
            }
            // Where its drinkers go of an evening.
            if let Some(inn) = g.buildings.get(b.inn as usize).and_then(|i| i.as_ref()) {
                rows.push(Row::Line(format!("DRINKS AT THE {}", inn.kind().name()), GOOD));
            }
        }
        if b.burning > 0 {
            signs.insert(0, (Trouble::Sign(art::Sign::Fire), "ON FIRE".to_string()));
        }
        let pantry: u32 = Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum();
        let mut put = |t: Trouble, line: &str| match signs.iter_mut().find(|(s, _)| *s == t) {
            Some(sign) => sign.1 = line.to_string(),
            None => signs.push((t, line.to_string())),
        };
        if b.residents > 0 && pantry == 0 {
            put(Trouble::Short(Cargo::Food), "NO FOOD");
        }
        if b.residents > 0 && HEAT_BY_SEASON[g.clock.season()] > 0 && b.heat == 0 {
            put(Trouble::Sign(art::Sign::Cold), "COLD");
        }
        if !signs.is_empty() {
            rows.push(Row::Signs(signs));
        }
        rows.push(Row::Rule);
        let mut cells: Vec<Cell> = Cargo::EDIBLE.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| Cell { cargo: c, have: b.goods[c as usize], room: 0, flow: None, off: None, of: false, kept: None }).collect();
        cells.push(Cell { cargo: Cargo::Wood, have: b.input as u32, room: HOUSE_FUEL as u32, flow: None, off: None, of: false, kept: None });
        Card { title: self.card_title(b, i), rows, cells, per_row: 4, pinned: false, star: None, off: None, groups: Vec::new() }
    }

    /// A building site: who is building it, how far along, and its wood and
    /// stone brought to it (built in or lying there) against all it costs
    /// (the owner, 2026-12-01: none at first, filling as it is delivered).
    fn site_card(&self, b: &Building, i: u16) -> Card {
        let kind = b.kind();
        let work = b.pose.build_work().max(1);
        let builders = self.game.npcs.iter().filter(|n| matches!(n.state, crate::sim::npc::State::Build | crate::sim::npc::State::ToBuild) && n.site == i).count();
        let rank = self.game.starred.iter().position(|&s| s == i);
        let most = kind.max_builders() as u32;
        let mut rows = vec![
            Row::Pips(vec![(Pip::Adult, builders as u32, most)], vec![format!("BUILDERS {builders} OF {most}")]),
            Row::Built(b.progress * 100 / work),
        ];
        if let Some(k) = rank {
            rows.push(Row::Marks(vec![(Mark::Rank, (k + 1).to_string(), GOOD, format!("BUILT FIRST - NUMBER {} OF THE SITES STARRED", k + 1))]));
        }
        let mut signs = Vec::new();
        let used = |cost: u32| b.progress.min(work) * cost / work;
        let mut cells = Vec::new();
        for (c, cost) in b.pose.build_costs() {
            if cost == 0 {
                continue;
            }
            let felled = if c == Cargo::Wood { b.felled as u32 } else { 0 };
            // (The town hall builds from what it holds.)
            let have = b.goods[c as usize] + felled + if self.game.hall == Some(i) { self.game.held_at(i, c) } else { 0 };
            if have == 0 && used(cost) < cost {
                signs.push((Trouble::Short(c), format!("WAITING FOR {}", c.name())));
            }
            cells.push(Cell { cargo: c, have: (used(cost) + have).min(cost), room: cost, flow: None, off: None, of: true, kept: None });
        }
        if self.game.why(i) == Some(crate::sim::why::Why::NoBuilder) {
            signs.push((Trouble::Sign(art::Sign::NoWorkers), crate::sim::why::Why::NoBuilder.line()));
        }
        if !signs.is_empty() {
            rows.push(Row::Signs(signs));
        }
        rows.push(Row::Rule);
        if !cells.is_empty() {
            rows.push(Row::Heading("MATERIALS REQUIRED".to_string()));
        }
        Card { title: kind.name().to_string(), rows, cells, per_row: 1, pinned: false, star: None, off: None, groups: Vec::new() }
    }

    /// A wall's (or a moat's) card, for its whole line (the owner,
    /// 2026-11-27: walls clickable, their priority while they go up): how
    /// many of its pieces stand, its builders, how far it is built, what has
    /// been brought of all it takes; pinned, while any of it goes up, the
    /// star - for the whole line (`Command::Star`).
    fn line_card(&self, l: usize, pinned: bool) -> Card {
        let g = &self.game;
        let Some(line) = g.lines[l].as_ref() else { return Card { title: String::new(), rows: Vec::new(), cells: Vec::new(), per_row: 1, pinned, star: None, off: None, groups: Vec::new() } };
        let parts: Vec<(u16, &Building)> = line.sections.iter().chain(&line.gates).filter_map(|&j| g.buildings.get(j as usize)?.as_ref().map(|b| (j, b))).collect();
        let up = |b: &Building| b.built;
        let standing = parts.iter().filter(|(_, b)| up(b)).count();
        let (work, done) = parts.iter().fold((0u32, 0u32), |(w, d), (_, b)| {
            let k = b.pose.build_work().max(1);
            (w + k, d + if up(b) { k } else { b.progress.min(k) })
        });
        let builders = g.npcs.iter().filter(|n| matches!(n.state, crate::sim::npc::State::Build | crate::sim::npc::State::ToBuild) && parts.iter().any(|(j, _)| *j == n.site)).count();
        let mut rows = vec![
            Row::Pair("BUILT".to_string(), format!("{standing} OF {}", parts.len()), INK),
            Row::Pair("BUILDERS".to_string(), builders.to_string(), INK),
            Row::Built(done * 100 / work.max(1)),
        ];
        let rank = parts.iter().filter_map(|(j, _)| g.starred.iter().position(|s| s == j)).min();
        if let Some(k) = rank {
            rows.push(Row::Marks(vec![(Mark::Rank, (k + 1).to_string(), GOOD, format!("BUILT FIRST - NUMBER {} OF THE SITES STARRED", k + 1))]));
        }
        // What has been brought of all it takes (each good any of its
        // pieces takes: a gatehouse's wood with a wall's stone) - a piece
        // standing has all of it, one going up what is built in and lying
        // there, as a site's card (the owner, 2026-12-01).
        let mut goods: Vec<Cargo> = Vec::new();
        for (_, b) in &parts {
            for (c, _) in b.pose.build_costs() {
                if !goods.contains(&c) {
                    goods.push(c);
                }
            }
        }
        let mut cells = Vec::new();
        for c in goods {
            let (mut brought, mut total) = (0u32, 0u32);
            for (_, b) in &parts {
                let (work, cost) = (b.pose.build_work().max(1), b.pose.build_costs().iter().find(|&&(k, _)| k == c).map_or(0, |&(_, n)| n));
                total += cost;
                brought += if up(b) {
                    cost
                } else {
                    let felled = if c == Cargo::Wood { b.felled as u32 } else { 0 };
                    (b.progress.min(work) * cost / work + b.goods[c as usize] + felled).min(cost)
                };
            }
            if total > 0 {
                cells.push(Cell { cargo: c, have: brought, room: total, flow: None, off: None, of: true, kept: None });
            }
        }
        rows.push(Row::Rule);
        if !cells.is_empty() {
            rows.push(Row::Heading("MATERIALS REQUIRED".to_string()));
        }
        let star = (pinned && standing < parts.len()).then(|| parts.iter().filter(|(_, b)| !up(b)).all(|(j, _)| g.starred.contains(j)));
        Card { title: line.kind.name().to_string(), rows, cells, per_row: 1, pinned, star, off: None, groups: Vec::new() }
    }

    /// Any other building at work: its workers, what it made this year, a
    /// problem if it has one - then its stock: what it has to work on, what
    /// it made and waits to be fetched, the supply it keeps, its yard.
    fn work_card(&self, b: &Building, i: u16, pinned: bool) -> Card {
        let g = &self.game;
        let kind = b.kind();
        let mut rows = Vec::new();
        let mut stats = Vec::new();
        let places = b.jobs();
        if places > 0 && pinned && staffed(kind) {
            // The most allowed here, set with - and + (as the plan wants: all).
            // (Put first, or in the work order: the card's star, `Command::Prioritise`.)
            rows.push(Row::Workers { have: b.workers, most: b.staff.unwrap_or(places), set: b.staff.is_some() });
        } else if places > 0 {
            rows.push(Row::Pair("WORKERS".to_string(), format!("{}/{}", b.workers, b.staff.unwrap_or(places)), INK));
            if b.first {
                rows.push(Row::Line("PRIORITY: FIRST, ALWAYS FULL".to_string(), GOLD));
            }
        }
        // A forester's, pinned: cut and plant, or clear cut (`Command::ClearCut`).
        if pinned && kind == Kind::Woodcutter && b.built {
            rows.push(Row::Choice(["CUT & PLANT", "CLEAR CUT"], b.clear_cut as usize));
        }
        // A mine, pinned: its upgrade - twice the miners; a mason's, the
        // masons; a bridge's, to stone.
        if pinned && kind.upgradable() && b.built {
            let what = match kind {
                Kind::Bridge => "STONE, WALKED AS A STONE ROAD",
                Kind::Mason => "TWICE THE MASONS",
                _ => "TWICE THE MINERS",
            };
            rows.extend(upgrade_rows(b, what));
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
        // Who drills at a training ground, as its line says.
        if kind == Kind::TrainingGround
            && let Some((_, drill)) = self.describe(b, Some(i)).split_once(" - ")
        {
            rows.push(Row::Line(drill.to_string(), INK));
        }
        // (One that makes to order charts its first good till it has made
        // something: the chart is there before the first order, as the band is.)
        let output = charted(b).or(crate::sim::order_goods(kind).first().copied());
        // What it made a day over the last six days and today so far,
        // today's lit, and over the past year (`made_days`), as a chart.
        let week = |per_day: &[u32; crate::config::YEAR_DAYS as usize], now: u32| week_and_today(per_day, g.clock.day(), now);
        if let Some(c) = output {
            stats.push(Row::Days { cargo: c, what: "MADE", days: week(&b.made_days, b.made[0].saturating_sub(b.made_at_dawn)), year: b.made_days.iter().sum() });
        }
        // A farm's wood from clearing its land, as a good it makes, while it
        // has felled any.
        let cleared = b.cleared_days.iter().sum::<u32>() + b.cleared_today;
        if kind == Kind::Farm && cleared > 0 {
            stats.push(Row::Days { cargo: Cargo::Wood, what: "MADE", days: week(&b.cleared_days, b.cleared_today), year: b.cleared_days.iter().sum() });
        }
        // A paving yard's road stone used, the same way (the owner, 2026-12-01).
        if kind == Kind::PavingYard && b.built {
            let today = g.paved_by_yard().into_iter().find(|y| y.0 == i).map_or(0, |y| y.1);
            stats.push(Row::Days { cargo: Cargo::Stone, what: "USED", days: week(&b.paved_days, today), year: b.paved_days.iter().sum() });
        }
        let made_room = b.yard_room() as u32;
        // (Arrows by the arrow: `Cargo::shown`.)
        let stock = |cargo: Cargo, per: u32, have: u32, most: u32| Stock { cargo, per: cargo.shown(per), have: cargo.shown(have), most: cargo.shown(most) };
        // What it makes as a block (the owner, 2026-11-24): what goes in >
        // what comes out, each with what a batch takes or gives and what is
        // here of the most kept here, and the batch at hand as a ring; and
        // its tools wearing out the same way. The goods a block shows leave
        // the grids below.
        let mut shown: Vec<Cargo> = Vec::new();
        let batch = g.batch(i);
        // (A brewery's: one for each thing it brews from, the ring at the one
        // it brews from now - the owner, 2026-12-03.)
        let brews = if kind == Kind::Brewery { crate::sim::npc::recipes(kind) } else { batch.iter().map(|b| b.0).collect() };
        for (from, to, need, gives, ticks) in brews {
            let progress = batch.and_then(|(now, progress)| progress.filter(|_| now.0 == from));
            let supplied = g.supplies_at(i, b);
            let keep = |c: Cargo| supplied.iter().find(|s| s.0 == c).map_or(0, |s| s.1);
            let mut ins = Vec::new();
            if need > 0 {
                let most = if kind == Kind::CharcoalBurner { crate::config::KILN_WOOD } else { g.input_target(i).max(keep(from)) };
                // (An arrowsmith's wooden arrows are given iron heads first.)
                let wooden = b.goods[Cargo::WoodArrows as usize];
                if kind == Kind::Arrowsmith && to == Cargo::Arrows && wooden > 0 {
                    ins.push(stock(Cargo::WoodArrows, 1, wooden, crate::config::WOOD_ARROWS_HELD));
                } else {
                    ins.push(stock(from, need as u32, b.input as u32 + b.goods[from as usize], most));
                }
            }
            // (A brewery's barrel for each brew.)
            let barrel = (kind == Kind::Brewery).then_some((Cargo::Barrels, 1));
            // (The extras of the batch shown: an idle smith's too, `Game::batch`.)
            for &(c, per) in crate::sim::npc::extras(to).iter().chain(barrel.as_ref()) {
                ins.push(stock(c, per, b.goods[c as usize], keep(c)));
            }
            let most = if kind == Kind::CharcoalBurner { crate::config::KILN_COAL } else { made_room };
            // (Only a workshop waits for room in the stores: `can_process`.)
            let town_full = g.recipe_of(i).is_some() && g.count(to) >= g.capacity(to);
            shown.extend(ins.iter().map(|s| s.cargo).chain([to]));
            let secs = (ticks + crate::config::TICKS_PER_SEC / 2) / crate::config::TICKS_PER_SEC;
            let most_ins = crate::sim::npc::recipes(kind).iter().map(|&(_, to, need, ..)| (need > 0) as usize + crate::sim::npc::extras(to).len() + barrel.is_some() as usize).max().unwrap_or(0);
            rows.push(Row::Recipe { from: ins, to: Some(stock(to, gives as u32, b.made() as u32, most)), work: Work::Batch { secs, town_full, most_ins }, progress });
        }
        if kind.uses_tools() {
            let have = b.goods[Cargo::Tools as usize];
            let tools = Stock { cargo: Cargo::Tools, per: 1, have, most: crate::config::TOOLS_PER_JOB * b.jobs() as u32 };
            let pace = ((b.tool_pace() - 1.0) * 100.0).round() as u32;
            let most = (kind.tool_boost().unwrap_or(0.0) * 100.0).round() as u32;
            rows.push(Row::Recipe { from: vec![tools], to: None, work: Work::Wear { pace, most }, progress: (have > 0).then(|| b.tool_worn()) });
            shown.push(Cargo::Tools);
        }
        // An animal farm's work (the owner, 2026-11-29): the feed going in >
        // what comes out, each ring the time to the midnight it comes on.
        for h in g.herd_rows(i) {
            let from: Vec<Stock> = h.feed.iter().map(|&(c, per, have, most)| stock(c, per, have, most)).collect();
            let to = h.out.map(|(c, per, have, most)| stock(c, per, have, most));
            shown.extend(from.iter().map(|s| s.cargo).chain(to.as_ref().map(|s| s.cargo)));
            rows.push(Row::Recipe { from, to, work: Work::Herd { label: h.label, figure: h.figure, tip: h.tip }, progress: h.progress });
        }
        // A mine's horses as its tools are (the owner, 2026-11-24): the hay
        // they eat, MINE_HAY_PER_HORSE a horse a day, of what it keeps; how
        // much faster a fed pair at the gin digs; the ring the day their feed lasts.
        if kind.quarries().is_some() {
            let hay = Stock { cargo: Cargo::Hay, per: b.horses as u32 * crate::config::MINE_HAY_PER_HORSE, have: b.goods[Cargo::Hay as usize], most: crate::sim::haul::supplies(b).iter().find(|s| s.0 == Cargo::Hay).map_or(0, |s| s.1) };
            let fed = g.horsed(b);
            let pace = if fed { ((crate::config::HORSE_BOOST - 1.0) * 100.0).round() as u32 } else { 0 };
            let grazing = matches!(g.clock.season(), crate::time::SPRING | crate::time::SUMMER) && g.grazes(b);
            rows.push(Row::Recipe { from: vec![hay], to: None, work: Work::Horses { pace, horses: b.horses, grazing }, progress: fed.then(|| g.clock.day_frac()) });
            shown.push(Cargo::Hay);
        }
        // (A farm keeps its grids but for its tools: its own case.)
        let blocked = batch.is_some() && kind != Kind::Farm;
        if !blocked {
            shown.retain(|&c| matches!(c, Cargo::Tools | Cargo::Hay));
        }
        // Its troubles, each as the status overlay's sign where there is
        // one (a good's icon for what it is short of), else in words.
        let mut problems: Vec<(Option<Trouble>, String)> = Vec::new();
        if b.burning > 0 {
            problems.push((Some(Trouble::Sign(art::Sign::Fire)), "ON FIRE".to_string()));
        }
        let mut cells = Vec::new();
        let cell = |cargo: Cargo, have: u32, room: u32| Cell { cargo, have, room, flow: None, off: None, of: false, kept: None };
        // A workshop: its sacks to work on, and what it has made.
        if let Some((from, to, need, _, _)) = g.recipe_of(i) {
            if need > 0 {
                cells.push(cell(from, b.input as u32, 0));
                if b.to_work_on(from) < need as u32 && b.workers > 0 {
                    problems.push((Some(Trouble::Short(from)), format!("SHORT OF {}", from.name())));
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
                cells.push(cell(c, n as u32, b.waits_most(c)));
            }
        }
        // A farm's felled trees, lying at the barn to be fetched.
        if kind == Kind::Farm && (b.felled > 0 || cleared > 0) {
            cells.push(cell(Cargo::Wood, b.felled as u32, 0));
        }
        // (Full with no room in the stores either: it says so below.)
        if cells.iter().any(|c| c.room > 0 && c.have >= c.room) && !matches!(g.why(i), Some(crate::sim::why::Why::NoRoom(_))) {
            problems.push((Some(Trouble::Sign(art::Sign::Full)), "FULL - WAITING FOR CARRIERS".to_string()));
        }
        // The supply it keeps on hand, carried to it.
        problems.extend(g.out_of(i, b).into_iter().map(|c| (Some(Trouble::Short(c)), format!("OUT OF {}", c.name()))));
        for (c, keep) in crate::sim::haul::supplies(b) {
            let have = b.goods[c as usize];
            match cells.iter_mut().find(|cell| cell.cargo == c) {
                Some(cell) => cell.have += have,
                None => cells.push(cell(c, have, keep)),
            }
        }
        // Pigs' feed: any food but meat, all kinds together.
        if crate::sim::haul::pig_feed(b) > 0 && crate::sim::npc::PIG_FEED.iter().all(|&c| b.goods[c as usize] == 0) {
            problems.push((Some(Trouble::Short(Cargo::Food)), "OUT OF PIG FEED".to_string()));
        }
        // A market's stalls.
        if kind == Kind::Market {
            cells.extend(Cargo::ALL.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| cell(c, b.goods[c as usize], 0)));
        }
        if b.disabled {
            // (Switched off by the player: its sign, as the overlay's.)
            problems.push((Some(Trouble::Sign(art::Sign::Disabled)), "DISABLED - SWITCHED ON AGAIN BY ITS SWITCH".to_string()));
        } else if places > 0 && b.workers == 0 && crate::sim::places(b) == 0 {
            // (Or no room in the stores for what it makes: `sim::why`.)
            match g.why(i) {
                Some(w @ crate::sim::why::Why::NoRoom(_)) => problems.push((None, w.line())),
                _ => rows.push(Row::Line("NOT NEEDED NOW".to_string(), DIM)),
            }
        } else if places > 0 && b.workers == 0 {
            problems.push((Some(Trouble::Sign(art::Sign::NoWorkers)), "NOBODY WORKS HERE".to_string()));
        }
        if b.horses > 0 && !b.horsed {
            problems.push((Some(Trouble::Short(Cargo::Hay)), "HORSES NOT FED".to_string()));
        }
        // Workers there with nothing to do: why (`sim::why`).
        if b.workers > 0
            && let Some(w @ (crate::sim::why::Why::Idle | crate::sim::why::Why::NotWanted | crate::sim::why::Why::NoneNear(_) | crate::sim::why::Why::NoRoom(_))) = g.why(i)
        {
            problems.push((None, w.line()));
        }
        let signs: Vec<(Trouble, String)> = problems.iter().filter_map(|(t, line)| t.map(|t| (t, line.clone()))).collect();
        if !signs.is_empty() {
            rows.push(Row::Signs(signs));
        }
        rows.extend(problems.into_iter().filter(|(t, _)| t.is_none()).map(|(_, line)| Row::Line(line, WARN)));
        cells.retain(|c: &Cell| !shown.contains(&c.cargo));
        if !pinned {
            // Pointed at: the glance (`Card::glance`) takes what it needs.
            return Card { title: self.card_title(b, i), rows, cells, per_row: 4, pinned: false, star: None, off: None, groups: Vec::new() };
        }
        // Pinned: one page under headings (owner, 2026-11-21): work -
        // workers, the recipe, problems; statistics - what it made, and how
        // many the plan wants here; then its goods as lists: production -
        // all it makes (no rate a day since 2026-11-29, the owner's: the
        // chart above has it) - and needs, what it uses and keeps on hand
        // (a market: its stalls).
        let mut made: Vec<Cargo> = crate::sim::npc::output_of(b).into_iter().chain(products(kind).iter().copied()).chain((kind == Kind::Farm && cleared > 0).then_some(Cargo::Wood)).collect();
        for &(c, _) in &b.made_week {
            if !made.contains(&c) {
                made.push(c);
            }
        }
        // (A bridge has no work: its upgrade and health alone.)
        let mut out = if kind == Kind::Bridge { Vec::new() } else { vec![Row::Heading("WORK".to_string())] };
        out.extend(rows);
        if places > 0 {
            let plan = if b.wanted == u8::MAX { places } else { b.wanted.min(places) };
            let mut marks = vec![(Mark::Plan, format!("{plan}/{places}"), INK, format!("THE TOWN PLAN WANTS {plan} OF ITS {places} PLACES FILLED"))];
            if let Some(m) = b.staff {
                marks.push((Mark::Allow, m.to_string(), GOLD, format!("YOU ALLOW AT MOST {m} TO WORK HERE")));
            }
            stats.push(Row::Marks(marks));
        }
        if !stats.is_empty() {
            out.push(Row::Rule);
            out.push(Row::Heading("STATISTICS".to_string()));
            out.extend(stats);
        }
        // A carpenter's, a weaponsmith's, an arrowsmith's or a
        // leatherworker's (2026-12-16): a row for each thing it makes, to
        // order more of (the owner, 2026-11-21), in place of their
        // production list.
        let orderable = crate::sim::order_goods(kind);
        if !orderable.is_empty() {
            out.push(Row::Rule);
            out.push(Row::Heading("ORDER".to_string()));
            for (k, &c) in orderable.iter().enumerate() {
                let typing = self.typing.as_ref().filter(|t| (t.0, t.1) == (ORDER_TYPING, k as u8)).map(|t| t.2.clone());
                out.push(Row::Order { cargo: c, have: g.count(c), ordered: b.orders[k], off: b.off & (1 << c as u64) != 0, typing });
            }
        }
        let (mut makes, needs): (Vec<Cell>, Vec<Cell>) = cells.into_iter().partition(|c| made.contains(&c.cargo) || c.off.is_some());
        // (Each product listed, though none of it waits here now - but what
        // a block shows: the rest in one grid without names.)
        if blocked {
            made.clear();
        }
        for &c in &made {
            if !makes.iter().any(|cell| cell.cargo == c) {
                makes.push(cell(c, 0, 0));
            }
        }
        makes.retain(|c| !orderable.contains(&c.cargo));
        let mut groups = Vec::new();
        if blocked {
            // (One grid.)
        } else if !makes.is_empty() {
            groups.push((0, "PRODUCTION"));
        }
        if !needs.is_empty() && !blocked {
            groups.push((makes.len(), if kind == Kind::Market { "STALLS" } else { "NEEDS" }));
        }
        let cells: Vec<Cell> = makes.into_iter().chain(needs).collect();
        if !cells.is_empty() {
            out.push(Row::Rule);
        }
        Card { title: self.card_title(b, i), rows: out, cells, per_row: 4, pinned: true, star: None, off: None, groups }
    }

    /// Where the pinned card is drawn: at the right, under the wave timer -
    /// or, with a card held there (`held_card`), just left of it, though
    /// never past the left-hand buttons (on a narrow screen over the held
    /// card's edge: it is drawn over it, and the mouse works it there).
    pub(super) fn pinned_card(&self, fw: i32) -> Option<(i32, i32, Card)> {
        let i = self.pinned?;
        let card = self.card(i, true)?;
        let w = card.size().0;
        let x = match self.held.filter(|&h| h != i && self.card_shown(h)).and_then(|h| self.card(h, true)) {
            Some(held) => (fw - held.size().0 - 2 - w - 4).max(super::beside_side_buttons()),
            None => fw - w - 2,
        };
        Some((x, RIGHT_TOP, card))
    }

    /// Where the card held by its pin is drawn (`Session::held`): where it
    /// would be pinned.
    pub(super) fn held_card(&self, fw: i32) -> Option<(i32, i32, Card)> {
        let i = self.held?;
        let card = self.card(i, true)?;
        Some((fw - card.size().0 - 2, RIGHT_TOP, card))
    }

    /// Is building `i`'s card drawn? Not while a building with a panel of
    /// its own is on its panel's tab (`tabs`), and never the town hall's:
    /// clicked, it opens only the town plan (the owner, 2026-11-29 - its
    /// stores are the barn's and the yard's beside it, each with a card of
    /// its own).
    pub(super) fn card_shown(&self, i: u16) -> bool {
        // (The hall's site its card too: the town plan is the built hall's.)
        (self.tabs(i).is_none() || self.on_card(i)) && (Some(i) != self.game.hall || self.site(i))
    }

    /// Whether building `i` is a site, not yet built.
    pub(super) fn site(&self, i: u16) -> bool {
        self.game.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| !b.built)
    }

    /// Whether building `i`, one with `tabs`, shows its card, not its panel:
    /// a site its card first - its progress and what it still needs (the
    /// owner, 2026-12-06: a paving yard's site opened on its roads) - any
    /// other its panel; the other tab pressed turns it (`turn_tab`).
    pub(super) fn on_card(&self, i: u16) -> bool {
        self.store_tab.contains(&i) != self.site(i)
    }

    /// Building `i` turned to its other tab (`store_tab`: those turned
    /// from their first; forgotten when it is let go).
    pub(super) fn turn_tab(&mut self, i: u16) {
        match self.store_tab.iter().position(|&s| s == i) {
            Some(k) => {
                self.store_tab.remove(k);
            }
            None => self.store_tab.push(i),
        }
    }

    /// The tabs of a building with a panel of its own - its panel's, then
    /// its card's - or none (the owner, 2026-11-30: "no building should
    /// ever launch 2 windows"). One of the two is shown at a time, the
    /// panel's when it is clicked - a site's card (`on_card`); each has both
    /// tabs on top.
    pub(super) fn tabs(&self, i: u16) -> Option<[&'static str; 2]> {
        let b = self.game.buildings.get(i as usize)?.as_ref()?;
        let card = if !b.built { "SITE" } else if b.kind().is_store() { "STORE" } else { "WORK" };
        let panel = match b.kind() {
            Kind::Garrison if b.built => "ARMY",
            // (Its two panels, the town plan first: it has no card.)
            Kind::TownHall if b.built => return Some(["PLAN", "ARMY"]),
            Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar if b.built => "CREW",
            Kind::TownPlanner => "PLAN",
            Kind::PavingYard => "ROADS",
            _ => return None,
        };
        Some([panel, card])
    }

    /// The left edge of the cards open at the right (the screen's right
    /// edge with none): what a clicked thing's own panel - a garrison's, a
    /// planner's, the town plan, a company's orders - stands left of (the
    /// owner, 2026-11-28: its windows together, not at both ends of the
    /// screen).
    pub(super) fn dock_edge(&self, fw: i32) -> i32 {
        let docked = |c: Option<(i32, i32, Card)>| c.filter(|(_, y, _)| *y == RIGHT_TOP).map(|(x, ..)| x);
        // (A card not drawn takes no place.)
        let shown = |i: Option<u16>| i.is_some_and(|i| self.card_shown(i));
        [docked(self.held_card(fw).filter(|_| shown(self.held))), docked(self.pinned_card(fw).filter(|_| shown(self.pinned)))].into_iter().flatten().min().unwrap_or(fw)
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
        // A site's star: gold when starred, dark wood when not.
        if let Some(on) = card.star {
            let (sx, sy) = card.star_spot(x, y);
            draw_star(frame, &STAR, sx, sy, on);
        }
        // The switch: pale while it works, red switched off.
        if let Some(off) = card.off {
            let (sx, sy) = card.off_spot(x, y);
            let colour = if off { art::pal::DANGER } else { art::pal::WOOD_LIGHT };
            for (r, row) in POWER.iter().enumerate() {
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
                Row::Find { text: typed, on, .. } => {
                    art::slot_box(frame, px, py, inner, LINE + 2, if *on { art::Tone::Lit } else { art::Tone::Plain });
                    if typed.is_empty() && !*on {
                        text(frame, px + 3, py + 2, "SEARCH (CTRL+F)", DIM);
                    } else {
                        text(frame, px + 3, py + 2, typed, INK);
                        if *on {
                            text(frame, px + 3 + text_width(typed), py + 2, "_", GOLD);
                        }
                    }
                }
                Row::Rule => frame.rect(px, py + 2, inner, 1, art::pal::WOOD_LIGHT),
                Row::Recipe { from, to, work, progress } => {
                    // In > out, in a dark band, the inputs one above the
                    // other; the ring at the right.
                    let h = row.height();
                    let ring_r = RECIPE_H / 2 - 1;
                    let band_w = inner - 2 * ring_r - 4;
                    art::slot_box(frame, px, py, band_w, h - 2, art::Tone::Plain);
                    let mid = py + (h - 2) / 2;
                    let mut x = px + 3;
                    let top = mid - from.len() as i32 * STOCK_H / 2;
                    for (k, st) in from.iter().enumerate() {
                        draw_stock(frame, st, x, top + k as i32 * STOCK_H, true, false);
                    }
                    if let Work::Herd { label, .. } = work
                        && from.is_empty()
                    {
                        text(frame, x, mid - CHAR_H / 2, label, INK);
                        x += text_width(label) + CHAR_W;
                        text(frame, x, mid - CHAR_H / 2, ">", GOLD);
                        x += 2 * CHAR_W;
                    } else if !from.is_empty() {
                        x += from.iter().map(stock_w).max().unwrap_or(0) + CHAR_W;
                        text(frame, x, mid - CHAR_H / 2, ">", GOLD);
                        x += 2 * CHAR_W;
                    }
                    match (to, work) {
                        (Some(st), Work::Batch { town_full, .. }) => draw_stock(frame, st, x, mid - art::ICON / 2, false, *town_full),
                        (Some(st), _) => draw_stock(frame, st, x, mid - art::ICON / 2, false, false),
                        (None, w) => text(frame, x, mid - CHAR_H / 2, &wear_figure(w), GOLD),
                    }
                    let (rx, ry) = (px + inner - ring_r - 1, mid);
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
                Row::Tabs(names) => {
                    let w0 = tab_w(names[0]);
                    art::button_box(frame, px, py, w0, TAB_H, art::Tone::Plain);
                    text(frame, px + (w0 - text_width(names[0])) / 2, py + (TAB_H - CHAR_H) / 2, names[0], INK);
                    art::chosen_box(frame, px + w0 + 2, py, tab_w(names[1]), TAB_H);
                    text(frame, px + w0 + 2 + (tab_w(names[1]) - text_width(names[1])) / 2, py + (TAB_H - CHAR_H) / 2, names[1], art::pal::TRIM_LIGHT);
                }
                Row::Choice(names, on) => {
                    let mut bx = px;
                    for (k, name) in names.iter().enumerate() {
                        let w = tab_w(name);
                        let ink = if k == *on {
                            art::chosen_box(frame, bx, py, w, TAB_H);
                            art::pal::TRIM_LIGHT
                        } else {
                            art::button_box(frame, bx, py, w, TAB_H, art::Tone::Plain);
                            INK
                        };
                        text(frame, bx + (w - text_width(name)) / 2, py + (TAB_H - CHAR_H) / 2, name, ink);
                        bx += w + 2;
                    }
                }
                Row::Button(label, on) => {
                    art::button_box(frame, px, py, inner, BUTTON_H, if *on { art::Tone::Lit } else { art::Tone::Disabled });
                    let (iw, ih) = (UP_ICON[0].len() as i32, UP_ICON.len() as i32);
                    let w = iw + 4 + text_width(label);
                    let left = px + (inner - w) / 2;
                    let ink = if *on { BRIGHT } else { DIM };
                    art::glyph(frame, &UP_ICON, left, py + (BUTTON_H - ih) / 2, ink);
                    text(frame, left + iw + 4, py + (BUTTON_H - CHAR_H) / 2, label, ink);
                }
                Row::Signs(signs) => {
                    // As the status overlay's: a plate, red-rimmed for fire.
                    for (k, (t, _)) in signs.iter().enumerate() {
                        let sx = px + k as i32 * (SIGN_W + SIGN_GAP);
                        let rim = if *t == Trouble::Sign(art::Sign::Fire) { art::pal::DANGER } else { art::pal::WARNING };
                        art::sign_plate(frame, sx, py + 1, SIGN_W, rim);
                        match *t {
                            Trouble::Sign(sign) => art::sign(frame, sign, sx + 2, py + 3),
                            Trouble::Short(c) => art::goods_sign(frame, c as usize, sx + 2, py + 3),
                        }
                    }
                }
                Row::Pips(groups, _) => {
                    let mut x = px;
                    for &(pip, have, most) in groups {
                        let glyph: &[&str] = match pip {
                            Pip::Adult => &PERSON,
                        };
                        let top = py + 1 + (PERSON.len() - glyph.len()) as i32;
                        for k in 0..most.min(PIPS_MOST as u32) {
                            art::glyph(frame, glyph, x + k as i32 * 4, top, if k < have { BRIGHT } else { MARK_KEEP });
                        }
                        x += most.min(PIPS_MOST as u32) as i32 * 4 + 2 * CHAR_W;
                    }
                }
                Row::Tally { cargo, held, days, year, target, typing } => {
                    art::goods_icon_small(frame, *cargo as usize, px, py);
                    let h = cargo.shown(*held).to_string();
                    text(frame, px + art::TOP_ICON + 2, py, &h, if *held > 0 { INK } else { DIM });
                    let (bx, base) = (px + art::TOP_ICON + 2 + TALLY_HELD, py + LINE - 1);
                    let most = days.iter().copied().max().unwrap_or(0).max(1);
                    for (k, &n) in days.iter().enumerate() {
                        let x = bx + k as i32 * TALLY_DAY;
                        frame.rect(x, base - 6, TALLY_DAY - 1, 6, BAR_BACK);
                        let t = if n == 0 { 0 } else { (n as i32 * 6 / most as i32).max(1) };
                        frame.rect(x, base - t, TALLY_DAY - 1, t, if k == 6 { GOLD } else { art::pal::WOOD_LIGHT });
                    }
                    if (py..py + row.height()).contains(&self.mouse.1)
                        && let Some(k) = day_at(self.mouse.0 - px, art::TOP_ICON + 2 + TALLY_HELD, TALLY_DAY)
                    {
                        outline(frame, bx + k as i32 * TALLY_DAY - 1, base - 7, TALLY_DAY + 1, 8);
                    }
                    // The past year, and the minimum target's - [field] +
                    // at the right: red while the town holds less.
                    let f = cargo.shown(*year).to_string();
                    text(frame, px + inner - target_w() - CHAR_W - text_width(&f), py, &f, if *year > 0 { INK } else { DIM });
                    draw_target(frame, px + inner, py, cargo.shown(*held), cargo.shown(*target), typing.as_ref());
                }
                Row::Stack(parts) => {
                    // The parts side by side across the card, as long as their share.
                    art::slot_box(frame, px, py, inner, LINE + 1, art::Tone::Plain);
                    let total = parts.iter().map(|p| p.0).sum::<u32>().max(1);
                    let mut x = px + 1;
                    for &(n, colour, _) in parts {
                        let w = (n as i64 * (inner - 2) as i64 / total as i64) as i32;
                        frame.rect(x, py + 1, w, LINE - 1, colour);
                        x += w;
                    }
                }
                Row::Built(pct) => {
                    // The hammer, a bar filled as far as it is built, the percent.
                    art::glyph(frame, &HAMMER, px, py + 2, GOLD);
                    let (bx, bw) = (px + 9, inner - 9 - 5 * CHAR_W);
                    art::slot_box(frame, bx, py, bw, LINE + 1, art::Tone::Plain);
                    let fill = (*pct).min(100) as i32 * (bw - 2) / 100;
                    frame.rect(bx + 1, py + 1, fill, LINE - 1, art::pal::WOOD_LIGHT);
                    frame.rect(bx + 1, py + 1, fill, 1, art::pal::TRIM);
                    let f = format!("{pct}%");
                    text(frame, px + inner - text_width(&f), py + 2, &f, INK);
                }
                Row::Days { cargo, days, year, .. } => {
                    art::goods_icon(frame, *cargo as usize, px, py + 1);
                    draw_days(frame, px, py, inner, days, *year, self.mouse);
                }
                Row::Marks(marks) => draw_marks(frame, px, py, marks),
                // (A narrow mark by its figure: the figures in line too.)
                Row::Table(marks) => {
                    for (k, m) in marks.iter().enumerate() {
                        draw_marks(frame, px + k as i32 * inner / TABLE_COLS + art::TOP_ICON - mark_w(m.0), py, std::slice::from_ref(m));
                    }
                }
                Row::Workers { have, most, set } => {
                    // A person a place at the left (filled at work), or
                    // WORKERS past PIPS_MOST; - have/most + at the right (`step_at`).
                    if *most > PIPS_MOST {
                        text(frame, px, py + 2, "WORKERS", DIM);
                    }
                    for k in 0..(*most).min(PIPS_MOST) {
                        art::glyph(frame, &PERSON, px + k as i32 * 4, py + 2, if k < *have { BRIGHT } else { MARK_KEEP });
                    }
                    let right = px + inner;
                    let (plus, minus) = (right - STEP, right - 2 * STEP - stepper_figure_w() - 6);
                    for (bx, glyph) in [(minus, &art::MINUS[..]), (plus, &art::PLUS[..])] {
                        art::button_box(frame, bx, py, STEP, STEP, art::Tone::Plain);
                        art::glyph(frame, glyph, bx + (STEP - 5) / 2, py + (STEP - glyph.len() as i32) / 2, GOLD);
                    }
                    let f = format!("{have}/{most}");
                    let fx = minus + STEP + 3 + (stepper_figure_w() - text_width(&f)) / 2;
                    text(frame, fx, py + 2, &f, if *set { GOLD } else { INK });
                }
                Row::Cap { locked, people, cap, typing } => {
                    // The padlock button - lit and "LOCKED" while on - and
                    // - [cap] + at the right.
                    let by = py + (ORDER_H - STEP) / 2;
                    let ty = py + (ORDER_H - CHAR_H) / 2;
                    art::button_box(frame, px, by, lock_button_w(), STEP, if *locked { art::Tone::Pressed } else { art::Tone::Plain });
                    art::glyph(frame, &ALLOW_MARK, px + (STEP - 5) / 2 + 1, by + (STEP - ALLOW_MARK.len() as i32) / 2, if *locked { GOLD } else { DIM });
                    text(frame, px + STEP + 2, ty, if *locked { "LOCKED" } else { "OPEN" }, if *locked { GOLD } else { INK });
                    let (plus, minus) = cap_buttons(px + inner);
                    // (The cap red once the villagers have reached it.)
                    let full = *locked && people >= cap;
                    for (bx, glyph) in [(minus, &art::MINUS[..]), (plus, &art::PLUS[..])] {
                        art::button_box(frame, bx, by, STEP, STEP, art::Tone::Plain);
                        art::glyph(frame, glyph, bx + (STEP - 5) / 2, by + (STEP - glyph.len() as i32) / 2, GOLD);
                    }
                    let (fx, fw) = (minus + STEP + 2, plus - minus - STEP - 4);
                    art::slot_box(frame, fx, by, fw, STEP, if typing.is_some() { art::Tone::Lit } else { art::Tone::Plain });
                    let f = typing.as_ref().map_or(cap.to_string(), |d| format!("{d}_"));
                    text(frame, fx + (fw - text_width(&f)) / 2, ty, &f, if full && typing.is_none() { art::pal::DANGER } else if typing.is_some() || *locked { GOLD } else { DIM });
                }
                Row::Order { cargo, have, ordered, off, typing } => {
                    // The icon and name (crossed out while not made here),
                    // the stores' figure, then - [ordered] + at the right.
                    let ty = py + (ORDER_H - CHAR_H) / 2;
                    art::goods_icon(frame, *cargo as usize, px, py + 1);
                    if *off {
                        frame.rect_blend(px, py + 1, art::ICON, art::ICON, art::pal::EDGE, 150);
                        for k in 0..art::ICON {
                            frame.put(px + k, py + 1 + k, art::pal::DANGER);
                            frame.put(px + art::ICON - 1 - k, py + 1 + k, art::pal::DANGER);
                        }
                    }
                    text(frame, px + art::ICON + 3, ty, cargo.name(), if *off { DIM } else { INK });
                    let (plus, minus) = order_buttons(px + inner);
                    let h = cargo.shown(*have).to_string();
                    text(frame, minus - 2 * CHAR_W - text_width(&h), ty, &h, DIM);
                    let by = py + (ORDER_H - STEP) / 2;
                    for (bx, glyph) in [(minus, &art::MINUS[..]), (plus, &art::PLUS[..])] {
                        art::button_box(frame, bx, by, STEP, STEP, art::Tone::Plain);
                        art::glyph(frame, glyph, bx + (STEP - 5) / 2, by + (STEP - glyph.len() as i32) / 2, GOLD);
                    }
                    let (fx, fw) = (minus + STEP + 2, plus - minus - STEP - 4);
                    art::slot_box(frame, fx, by, fw, STEP, if typing.is_some() { art::Tone::Lit } else { art::Tone::Plain });
                    let f = typing.as_ref().map_or(cargo.shown(*ordered as u32).to_string(), |d| format!("{d}_"));
                    text(frame, fx + (fw - text_width(&f)) / 2, ty, &f, if typing.is_some() || *ordered > 0 { GOLD } else { DIM });
                }
            }
            py += row.height();
        }
        py += 2;
        let (spots, heads, _) = card.cell_spots();
        for &(hy, name) in &heads {
            text(frame, px, py + hy + 1, name, DIM);
        }
        for (k, cell) in card.cells.iter().enumerate() {
            let (cx, cy) = (px + spots[k].0, py + spots[k].1);
            if let Some(kept) = &cell.kept {
                draw_line(frame, cell, kept, cx, cy, over == Some(cell.cargo));
                continue;
            }
            if over == Some(cell.cargo) {
                frame.rect_blend(cx - 1, cy - 1, CELL_W - 1, CELL_H - 1, art::pal::TRIM, 50);
            }
            art::goods_icon(frame, cell.cargo as usize, cx, cy);
            let near_full = cell.room > 0 && cell.have * 10 >= cell.room * 9;
            let colour = if cell.of { INK } else if cell.have == 0 { DIM } else if near_full { WARN } else { INK };
            // (Arrows by the arrow: `Cargo::shown`.)
            let (have, room) = (cell.cargo.shown(cell.have), cell.cargo.shown(cell.room));
            let figure = if cell.of { format!("{have}/{room}") } else { have.to_string() };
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
    }

    /// The hover tip for what is under (mx, my) on a pinned card drawn at
    /// (x, y): a good - what it is, how much, what is done with it and what
    /// a click does - or a row drawn as a picture (the recipe, the workers,
    /// a capacity bar, an order's good). The words a card leaves out.
    pub(super) fn card_tip(&self, card: &Card, x: i32, y: i32, mx: i32, my: i32) -> Option<Vec<String>> {
        self.card_tip_for(self.pinned, card, x, y, mx, my)
    }

    /// `card_tip` for the card of building `at`.
    pub(super) fn card_tip_for(&self, at: Option<u16>, card: &Card, x: i32, y: i32, mx: i32, my: i32) -> Option<Vec<String>> {
        // A list's line: its good, and what is under the mouse.
        if let Some((cell, hit)) = card.cell_hit(x, y, mx, my)
            && let Some(kept) = &cell.kept
        {
            let (c, name) = (cell.cargo, cell.cargo.name());
            let (have, room, target) = (c.shown(cell.have), c.shown(cell.room), c.shown(kept.target));
            return Some(match hit {
                Some(OrderHit::Name) | None if kept.barred => vec![format!("{name} {have} - NOT TAKEN: WHAT IS HERE IS CARRIED AWAY"), "CLICK THE BOX TO TAKE IT".to_string()],
                Some(OrderHit::Name) | None => vec![format!("{name} {have}/{room}"), "CLICK THE BOX TO STOP TAKING IT".to_string()],
                _ => vec![
                    if target > 0 { format!("{name} - TARGET {target}, {have} HERE") } else { format!("{name} - NO TARGET, {have} HERE") },
                    "HAULERS FILL IT UP TO THIS FROM STORES WITH MORE THAN THEIR OWN TARGET".to_string(),
                    "CLICK THE FIGURE TO TYPE ONE - 0: NO TARGET".to_string(),
                ],
            });
        }
        if let Some(cell) = card.cell_at(x, y, mx, my) {
            let have = cell.cargo.shown(cell.have);
            let room = if cell.room > 0 { format!("/{}", cell.cargo.shown(cell.room)) } else { String::new() };
            let line = match (cell.flow, at.and_then(|p| self.game.buildings[p as usize].as_ref())) {
                (Some(flow), Some(b)) => {
                    let how = if b.policy[cell.cargo as usize] == Flow::Auto { " (AUTO)" } else { " (SET)" };
                    format!("{} {have}{room} - {}{how}", cell.cargo.name(), flow_word(flow))
                }
                _ if cell.off == Some(true) => format!("{} - NOT MADE HERE: CLICK TO MAKE IT AGAIN", cell.cargo.name()),
                _ if cell.off == Some(false) => format!("{} {have}{room} - CLICK TO STOP MAKING IT HERE", cell.cargo.name()),
                _ => format!("{} {have}{room}", cell.cargo.name()),
            };
            return Some(vec![line]);
        }
        if card.off_at(x, y, mx, my) {
            return Some(vec![if card.off == Some(true) { "DISABLED: NOBODY WORKS HERE, NOTHING IS BROUGHT - CLICK TO SWITCH IT ON" } else { "CLICK TO DISABLE IT: ITS PEOPLE GO TO OTHER WORK" }.to_string()]);
        }
        if card.star_at(x, y, mx, my) {
            let on = card.star == Some(true);
            let built = at.and_then(|p| self.game.buildings[p as usize].as_ref()).is_some_and(|b| b.built);
            let mut tip = vec![match (built, on) {
                (true, true) => "PRIORITY: FIRST, ALWAYS FULL - CLICK TO TAKE IT OFF",
                (true, false) => "PRIORITY OFF - CLICK: FIRST, ALWAYS FULL",
                (false, true) => "BUILT FIRST - CLICK TO TAKE IT OFF",
                (false, false) => "CLICK: BUILD IT BEFORE THE REST",
            }
            .to_string()];
            // (A site: ctrl+click stars every site of its kind, `Command::StarKind`.)
            if let Some(kind) = at.and_then(|p| self.game.buildings[p as usize].as_ref()).filter(|b| !b.built).map(|b| b.kind()) {
                tip.push(format!("CTRL+CLICK: EVERY {} SITE", kind.name()));
            }
            return Some(tip);
        }
        let inside = (x + card.pad()..x + card.size().0 - card.pad()).contains(&mx);
        let mut ry = y + card.pad() + LINE + 5;
        for row in &card.rows {
            if inside && (ry..ry + row.height()).contains(&my) {
                return row.tip(mx - x - card.pad(), card.size().0 - 2 * card.pad());
            }
            ry += row.height();
        }
        None
    }
}

/// A chart of seven days at (x, y), `inner` wide, its picture (`art::ICON`
/// square) left of it drawn by the caller: a bar a day (today's, so far,
/// gold), the one under `mouse` outlined (the owner, 2026-11-24), the
/// year's figure at the right. A workplace's goods made, a tower's kills.
pub(super) fn draw_days(frame: &mut Frame, x: i32, y: i32, inner: i32, days: &[u32; 7], year: u32, mouse: (i32, i32)) {
    let (bx, base) = (x + art::ICON + 4, y + DAYS_H - 2);
    let most = days.iter().copied().max().unwrap_or(0).max(1);
    let tall = DAYS_H - 4;
    for (k, &n) in days.iter().enumerate() {
        let x = bx + k as i32 * DAY_W;
        frame.rect(x, base - tall, DAY_W - 1, tall, BAR_BACK);
        let h = if n == 0 { 0 } else { (n as i32 * tall / most as i32).max(1) };
        frame.rect(x, base - h, DAY_W - 1, h, if k == 6 { GOLD } else { art::pal::WOOD_LIGHT });
    }
    if (y..y + DAYS_H).contains(&mouse.1)
        && let Some(k) = day_at(mouse.0 - x, art::ICON + 4, DAY_W)
    {
        outline(frame, bx + k as i32 * DAY_W - 1, base - tall - 1, DAY_W + 1, tall + 2);
    }
    let f = year.to_string();
    text(frame, x + inner - text_width(&f), y + (DAYS_H - CHAR_H) / 2, &f, INK);
}

/// The words for a chart of seven days (`draw_days`) at `rx` from its
/// left: `what` on the day pointed at, or over the past year.
pub(super) fn days_tip(what: &str, rx: i32, days: &[u32; 7], year: u32) -> String {
    match day_at(rx, art::ICON + 4, DAY_W) {
        Some(k) => format!("{what} {}: {}", day_name(k), days[k]),
        None => format!("{what} THE PAST YEAR: {year}"),
    }
}

/// The bar of a chart of seven days under `rx` (from the row's left), its
/// bars `w` apart from `start`.
fn day_at(rx: i32, start: i32, w: i32) -> Option<usize> {
    (rx >= start && rx < start + 7 * w).then(|| ((rx - start) / w) as usize)
}

/// A bar of a chart of seven days by its place: today's last.
fn day_name(k: usize) -> String {
    match 6 - k {
        0 => "TODAY SO FAR".to_string(),
        1 => "YESTERDAY".to_string(),
        n => format!("{n} DAYS AGO"),
    }
}

/// The good a building's chart of the days is of: what it makes, or a
/// forager's food, a hunter's meat, a fishery's fish (the owner, 2026-11-24).
pub fn charted(b: &crate::sim::building::Building) -> Option<Cargo> {
    crate::sim::npc::output_of(b).or(match b.kind() {
        Kind::Forager => Some(Cargo::Food),
        Kind::Hunter => Some(Cargo::Meat),
        Kind::Dock => Some(Cargo::Fish),
        _ => None,
    })
}

/// The last six whole days of `per_day` (a year's record, by day of the
/// year) and `now`, today's so far, last - so a chart moves while the day
/// goes on (the owner, 2026-11-24).
pub fn week_and_today(per_day: &[u32; crate::config::YEAR_DAYS as usize], day: u32, now: u32) -> [u32; 7] {
    let today = day + crate::config::YEAR_DAYS;
    std::array::from_fn(|k| if k == 6 { now } else { per_day[((today - 6 + k as u32) % crate::config::YEAR_DAYS) as usize] })
}

impl Row {
    /// The words for a row drawn as a picture, shown on hover; `rx` is
    /// the mouse's x from the row's left.
    fn tip(&self, rx: i32, inner: i32) -> Option<Vec<String>> {
        match self {
            Row::Signs(signs) => signs.get((rx / (SIGN_W + SIGN_GAP)).max(0) as usize).map(|(_, line)| vec![line.clone()]),
            Row::Days { cargo, what, days, year } => Some(vec![days_tip(&format!("{} {what}", cargo.name()), rx, days, *year)]),
            Row::Marks(marks) => marks_tip(marks, rx),
            Row::Table(marks) => marks.get((rx * TABLE_COLS / inner) as usize).map(|m| vec![m.3.clone()]),
            Row::Recipe { from, to, work, progress } => {
                let pct = progress.map(|p| (p * 100.0) as u32);
                let mut lines = Vec::new();
                match (to, work) {
                    (Some(to), Work::Batch { secs, town_full, .. }) => {
                        let input = from.iter().map(|s| format!("{} {}", s.per, s.cargo.name())).collect::<Vec<_>>().join(" + ");
                        let makes = format!("MAKES {} {} IN {}", to.per, to.cargo.name(), batch_time(*secs));
                        lines.push(if input.is_empty() { makes } else { format!("{input} - {makes}") });
                        lines.push(pct.map_or("NO BATCH UNDER WAY".to_string(), |p| format!("THIS BATCH {p}% DONE")));
                        if *town_full {
                            lines.push(format!("WAITING: THE STORES ARE FULL OF {}", to.cargo.name()));
                        }
                    }
                    (_, Work::Wear { pace, most }) => {
                        lines.push(format!("TOOLS: ONE A WORKER MAKES THEM WORK {most}% FASTER - THEY HAVE {pace}%"));
                        lines.push(pct.map_or("NO TOOLS IN USE".to_string(), |p| format!("THE NEXT TOOL IS {p}% WORN OUT")));
                    }
                    (_, Work::Horses { pace, horses, grazing }) => {
                        let most = crate::config::HORSES_PER_MINE;
                        lines.push(format!("HORSES: A FED PAIR AT THE GIN MAKES ITS MINERS DIG {}% FASTER - THEY HAVE +{pace}%", ((crate::config::HORSE_BOOST - 1.0) * 100.0).round() as u32));
                        lines.push(if (*horses as u32) < most {
                            format!("{horses} OF THE {most} HORSES AT THE GIN - ONE COMES FROM A HORSE FARM")
                        } else if progress.is_none() {
                            "NOT FED TODAY: NO HAY HERE THIS MORNING".to_string()
                        } else if *grazing {
                            format!("{horses} HORSES, GRAZING THEIR PEN TODAY")
                        } else {
                            format!("{horses} HORSES, FED THIS MORNING - THE DAY {}% GONE", pct.unwrap_or(0))
                        });
                    }
                    (None, Work::Batch { .. }) => {}
                    // (Its own lines, the feed of every kind among them.)
                    (_, Work::Herd { tip, .. }) => return Some(tip.clone()),
                }
                lines.extend(from.iter().chain(to.as_ref()).map(|s| format!("{}: {} HERE, KEEPS UP TO {}", s.cargo.name(), s.have, s.most)));
                Some(lines)
            }
            Row::Pips(_, tip) => Some(tip.clone()),
            Row::Built(pct) => Some(vec![format!("UNDER CONSTRUCTION - BUILT {pct}%")]),
            Row::Stack(parts) => Some(parts.iter().map(|p| p.2.clone()).collect()),
            Row::Tally { cargo, held, target, .. } if rx >= inner - target_w() => Some(vec![
                match *target {
                    0 => format!("{} - NO MIN TARGET", cargo.name()),
                    n => format!("{} - MIN TARGET {}, {} IN STORE", cargo.name(), cargo.shown(n), cargo.shown(*held)),
                },
                "WHILE THE STORE IS UNDER IT, MORE IS MADE".to_string(),
                "CLICK TO TYPE IT - ENTER SETS IT, 0 TAKES IT OFF".to_string(),
                "THE - AND +: 10 A CLICK, SHIFT 100, CTRL 1000".to_string(),
            ]),
            Row::Tally { cargo, held, days, year, .. } => Some(vec![
                format!("{} - {} IN STORE", cargo.name(), cargo.shown(*held)),
                match day_at(rx, art::TOP_ICON + 2 + TALLY_HELD, TALLY_DAY) {
                    Some(k) => format!("MADE {}: {}", day_name(k), cargo.shown(days[k])),
                    None => format!("MADE THE PAST YEAR: {}", cargo.shown(*year)),
                },
            ]),
            Row::Workers { have, most, set } => Some(vec![
                format!("WORKERS: {have} AT WORK - AT MOST {most}{}", if *set { " (YOU SET IT)" } else { " (AS THE TOWN PLAN WANTS)" }),
                "- AND +: HOW MANY MAY WORK HERE".to_string(),
            ]),
            Row::Bar(label, have, room) => Some(vec![format!("{label} {have} OF {room}")]),
            Row::Cap { locked, people, cap, .. } => Some(vec![
                if *locked {
                    format!("POPULATION LOCKED AT {cap}: {people} NOW - NEWCOMERS ONLY GROWN, INTO FREE BEDS, WHILE UNDER IT")
                } else {
                    format!("POPULATION OPEN: NEWCOMERS COME AS THEY WILL ({people} NOW)")
                },
                "THE PADLOCK LOCKS OR OPENS IT - AND + MOVE THE CAP BY 100, CLICK THE FIGURE TO TYPE IT".to_string(),
                "BIRTHS GO ON".to_string(),
            ]),
            Row::Order { cargo, have, ordered, off, .. } => Some(vec![
                format!("{} - {} IN THE STORES, {} MORE ORDERED", cargo.name(), cargo.shown(*have), cargo.shown(*ordered as u32)),
                if *off { "NOT MADE HERE - CLICK THE NAME TO MAKE IT AGAIN" } else { "CLICK THE NAME TO STOP MAKING IT HERE" }.to_string(),
            ]),
            _ => None,
        }
    }
}

/// What a workshop that makes several things can make, each of which can be
/// switched off on its card: what can be ordered there (`order_goods`).
pub(super) fn products(kind: Kind) -> &'static [Cargo] {
    crate::sim::order_goods(kind)
}


/// A mine's, a logistics center's, a mason's or a bridge's upgrade on its card (since
/// 2026-11-26, for materials brought and built in; for gold before), `what`
/// it brings: done; under way - its work as a bar, and what is still to be
/// brought; or the button, with what it takes.
fn upgrade_rows(b: &Building, what: &str) -> Vec<Row> {
    let cost = b.pose.upgrade_cost();
    let list = |f: &dyn Fn(Cargo, u32) -> String| cost.iter().map(|&(c, n)| f(c, n)).collect::<Vec<_>>().join(", ");
    if b.upgraded {
        return vec![Row::Line(format!("UPGRADED: {what}"), DIM)];
    }
    if !b.upgrading {
        return vec![Row::Button(format!("UPGRADE: {what} - {}", list(&|c, n| format!("{n} {}", c.name()))), true)];
    }
    let mut rows = vec![Row::Bar(format!("UPGRADING: {what}"), b.up_work, b.pose.upgrade_work())];
    let have = |c: Cargo| cost.iter().position(|&(d, _)| d == c).map_or(0, |k| b.up_goods[k] as u32);
    if cost.iter().any(|&(c, n)| have(c) < n) {
        rows.push(Row::Line(format!("BRINGING {}", list(&|c, n| format!("{}/{n} {}", have(c), c.name()))), WARN));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pointed at, a chart of the days names that day alone; off its bars,
    /// the year (the owner, 2026-11-24).
    #[test]
    fn a_days_tip_is_the_day_pointed_at() {
        let row = Row::Days { cargo: Cargo::Stone, what: "MADE", days: [1, 2, 3, 4, 5, 6, 7], year: 90 };
        let at = |k: i32| row.tip(art::ICON + 4 + k * DAY_W + 1, 200).unwrap();
        assert_eq!(at(6), vec!["STONE MADE TODAY SO FAR: 7"]);
        assert_eq!(at(5), vec!["STONE MADE YESTERDAY: 6"]);
        assert_eq!(at(0), vec!["STONE MADE 6 DAYS AGO: 1"]);
        assert_eq!(row.tip(0, 200).unwrap(), vec!["STONE MADE THE PAST YEAR: 90"]);
    }

    /// A workplace put first says so when it is only pointed at.
    #[test]
    fn a_workplace_put_first_says_so_pointed_at() {
        use crate::sim::building::Pose;
        let mut s = Session::new(512, 3);
        s.game.autonomy = false;
        s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        let hut = s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Woodcutter, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        let says = |s: &Session| s.card(hut, false).unwrap().rows.iter().any(|r| matches!(r, Row::Line(l, _) if l.starts_with("PRIORITY")));
        assert!(!says(&s));
        s.game.buildings[hut as usize].as_mut().unwrap().first = true;
        assert!(says(&s));
    }

    /// An arrow supply is one box of 600 arrows, iron-headed and wooden
    /// sharing it (the owner, 2026-11-26: its card said 60, the sheaves of
    /// both kinds added up): its card counts by the arrow.
    /// A yard's pinned card lists its goods as lines, two side by side, each
    /// with its box (the owner, 2026-12-02) and target (2026-12-03): a barred
    /// good still listed, unticked; CHECK ALL pressed in while none is
    /// barred, CLEAR while all are, neither between; a click on a line's box
    /// is told apart from one on its target, and + and - set that.
    #[test]
    fn a_yards_card_lists_its_goods_with_boxes() {
        use crate::sim::building::Pose;
        use crate::sim::Command;
        let mut s = Session::new(512, 3);
        s.game.autonomy = false;
        s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        let yard = s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::StorageYard, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        let choice = |card: &Card| card.rows.iter().find_map(|r| match r { Row::Choice(n, on) if n[0] == "CHECK ALL" => Some(*on), _ => None });
        let card = s.card(yard, true).unwrap();
        assert!(card.is_list() && card.per_row == 2 && card.groups.is_empty(), "lines, two side by side");
        assert!(card.cells.iter().all(|c| !c.barred()), "every good let in");
        assert_eq!(choice(&card), Some(0), "CHECK ALL pressed in");
        s.game.apply(Command::Bar(yard, Some(Cargo::Wood), true)).unwrap();
        let card = s.card(yard, true).unwrap();
        assert!(card.cells.iter().any(|c| c.cargo == Cargo::Wood && c.barred()), "barred, still listed");
        assert_eq!(choice(&card), Some(2), "some barred: neither pressed in");
        s.game.apply(Command::Bar(yard, None, true)).unwrap();
        assert_eq!(choice(&s.card(yard, true).unwrap()), Some(1), "all barred: CLEAR pressed in");
        // The first line's box, its figure, and its target's field.
        let card = s.card(yard, true).unwrap();
        let (x, y) = (10, 10);
        let (sx, sy) = card.cell_spots().0[0];
        let (left, top) = (x + card.pad() + sx, y + card.pad() + card.cells_top() + sy + 2);
        assert!(matches!(card.cell_hit(x, y, left + 2, top), Some((_, Some(OrderHit::Name)))), "on its box");
        assert!(matches!(card.cell_hit(x, y, left + LIST_HELD_X + 2, top), Some((_, None))), "on its figure");
        assert!(matches!(card.cell_hit(x, y, left + list_w() - 1, top), Some((_, Some(OrderHit::More)))), "on its +");
        assert!(matches!(card.cell_hit(x, y, left + list_w() - STEP - 4, top), Some((_, Some(OrderHit::Field)))), "on its field");
        s.game.apply(Command::StoreTarget(yard, Cargo::Wood, 70)).unwrap();
        let target = |s: &Session| s.card(yard, true).unwrap().cells.iter().find(|c| c.cargo == Cargo::Wood).unwrap().kept.as_ref().unwrap().target;
        assert_eq!(target(&s), 70, "its target on its line");
        s.game.apply(Command::StoreTarget(yard, Cargo::Wood, 1_000_000)).unwrap();
        assert_eq!(target(&s), Kind::StorageYard.holds().unwrap(), "no more than it has room for");
        // Pointed at, no lines: the glance.
        assert!(s.card(yard, false).unwrap().cells.is_empty());
    }

    #[test]
    fn an_arrow_supply_holds_six_hundred_arrows() {
        use crate::sim::building::Pose;
        let mut s = Session::new(512, 3);
        s.game.autonomy = false;
        s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        let box_ = s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::ArrowSupply, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        let capacity = |s: &Session| s.card(box_, true).unwrap().rows.iter().find_map(|r| match r { Row::Bar(l, have, room) if l == "CAPACITY" => Some((*have, *room)), _ => None }).unwrap();
        assert_eq!(capacity(&s), (0, 600), "a box of 600 arrows");
        // Twenty sheaves of iron-headed: room for ten of wooden, no more.
        assert_eq!(s.game.put(box_, Cargo::Arrows, 20), 20);
        assert_eq!(s.game.put(box_, Cargo::WoodArrows, 15), 10, "the two kinds share the box");
        assert_eq!(capacity(&s), (600, 600), "full: 600 arrows");
        let cells = s.card(box_, true).unwrap().cells;
        assert!(cells.iter().any(|c| c.cargo == Cargo::Arrows && c.have == 20), "in sheaves, drawn by the arrow (twice over until 2026-12-03: 8,000): {:?}", cells.iter().map(|c| (c.cargo, c.have, c.room)).collect::<Vec<_>>());
        // Its target steps by the sheaf, down as well as up (by 10 arrows
        // until 2026-12-03, which - rounded back up).
        assert_eq!((s.stepped(Cargo::Arrows, 2, OrderHit::Less), s.stepped(Cargo::Arrows, 2, OrderHit::More)), (1, 3));
    }
}
