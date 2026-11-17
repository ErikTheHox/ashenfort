//! A building's card: what a store holds and what it does with each good,
//! what a house has in it - as icons with figures, fill bars, flow marks and
//! a line of tags for its state. Pointing at a store or a house shows the
//! card by the cursor; clicking pins it at the right, where a store's goods
//! can be clicked to change what it does with them.

use super::*;

/// One good on a card: its icon, how much is here and the room for it (0:
/// none to speak of), and what the store does with it.
pub(super) struct Cell {
    pub cargo: Cargo,
    pub have: u32,
    pub room: u32,
    pub flow: Option<Flow>,
}

/// A card, laid out: its width and height, the title, the tags under it,
/// lines of text, the cells in rows, and a closing line.
pub(super) struct Card {
    pub title: String,
    pub tags: Vec<(String, [u8; 3])>,
    pub lines: Vec<(String, [u8; 3])>,
    pub cells: Vec<Cell>,
    pub per_row: usize,
    pub footer: String,
    pub pinned: bool,
}

/// A cell's size: the icon, its figure beside it, a fill bar under that.
const CELL_W: i32 = art::ICON + 2 + 4 * CHAR_W + 3;
const CELL_H: i32 = art::ICON + 3;

/// Ink for the bars and marks on the parchment.
const BAR_BACK: [u8; 3] = [178, 150, 108];
const BAR_FILL: [u8; 3] = [86, 112, 58];
const BAR_FULL: [u8; 3] = [196, 122, 40];
const MARK_IN: [u8; 3] = [48, 104, 40];
const MARK_OUT: [u8; 3] = [160, 58, 30];
const MARK_KEEP: [u8; 3] = [112, 90, 66];

impl Card {
    fn pad(&self) -> i32 {
        if self.pinned { PANEL_PAD } else { NOTE_PAD }
    }

    /// Where the cells begin, below the title, tags and lines.
    fn cells_top(&self) -> i32 {
        LINE * (1 + !self.tags.is_empty() as i32 + self.lines.len() as i32) + 2
    }

    fn rows(&self) -> i32 {
        self.cells.len().div_ceil(self.per_row.max(1)) as i32
    }

    /// The card's width and height, its frame included.
    pub fn size(&self) -> (i32, i32) {
        let tags = self.tags.iter().map(|(t, _)| text_width(t) + 2 * CHAR_W).sum::<i32>();
        let text = [text_width(&self.title), tags, text_width(&self.footer)].into_iter().chain(self.lines.iter().map(|(l, _)| text_width(l))).max().unwrap_or(0);
        let grid = self.per_row.min(self.cells.len()) as i32 * CELL_W;
        let footer = if self.footer.is_empty() { 0 } else { LINE + 2 };
        (text.max(grid) + 2 * self.pad(), self.cells_top() + self.rows() * CELL_H + footer + 2 * self.pad() - 3)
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
        frame.rect(x - 1, y - 1, 7, 7, [232, 214, 176]);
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
    /// The card of building `i`, if it has one: a store's or a house's.
    pub(super) fn card(&self, i: u16, pinned: bool) -> Option<Card> {
        let g = &self.game;
        let b = g.buildings.get(i as usize)?.as_ref().filter(|b| b.built)?;
        let kind = b.kind();
        let mut tags = Vec::new();
        if b.burning > 0 {
            tags.push(("ON FIRE".to_string(), WARN));
        }
        if kind.is_store() {
            // Pinned, every good it can keep, to be set; else what it holds or gathers.
            let mut cells: Vec<Cell> = Cargo::ALL
                .iter()
                .filter(|&&c| b.room(c as usize) > 0 && (pinned || b.goods[c as usize] > 0 || b.flow[c as usize] == Flow::Pull))
                .map(|&c| Cell { cargo: c, have: b.goods[c as usize], room: b.room(c as usize), flow: Some(b.flow[c as usize]) })
                .collect();
            // Under the cursor, what it holds first, then what it gathers and has none of.
            if !pinned {
                cells.sort_by_key(|c| c.have == 0);
            }
            // (Three names at most.)
            let names = |v: Vec<&str>| if v.len() > 3 { format!("{} AND MORE", v[..3].join(", ")) } else { v.join(", ") };
            let full = names(cells.iter().filter(|c| c.have * 10 >= c.room * 9 && c.have > 0).map(|c| c.cargo.name()).collect());
            if !full.is_empty() {
                tags.push((format!("NEARLY FULL: {full}"), WARN));
            }
            if tags.is_empty() {
                tags.push(("ROOM TO SPARE".to_string(), GOOD));
            }
            let footer = if pinned { "CLICK A GOOD TO CHANGE IT" } else { "CLICK TO PIN" };
            // The name, and what else its line says (a hall's guards, say).
            let described = self.describe(b, Some(i));
            let (title, rest) = described.split_once(" - ").unwrap_or((&described, ""));
            let mut lines: Vec<(String, [u8; 3])> = rest.split(" - ").filter(|l| !l.is_empty()).map(|l| (l.to_string(), DIM)).collect();
            if cells.is_empty() {
                lines.push(("EMPTY".to_string(), DIM));
            }
            return Some(Card { title: title.to_string(), tags, lines, cells, per_row: if pinned { 6 } else { 5 }, footer: footer.to_string(), pinned });
        }
        if kind.is_home() {
            let (beds, grown) = kind.beds();
            let adults = g.adults_by_home()[i as usize];
            let children = b.residents.saturating_sub(adults);
            if b.residents == 0 {
                tags.push(("NOBODY LIVES HERE".to_string(), DIM));
            }
            let cold = b.residents > 0 && HEAT_BY_SEASON[g.clock.season()] > 0 && b.heat == 0;
            if b.heat > 0 {
                tags.push(("WARM".to_string(), GOOD));
            } else if cold {
                tags.push(("COLD".to_string(), WARN));
            }
            if b.dry {
                tags.push(("NO WATER".to_string(), WARN));
            }
            let pantry: u32 = Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum();
            let fill = PANTRY_DAYS * beds as u32;
            if b.residents > 0 && pantry == 0 {
                tags.push(("PANTRY EMPTY".to_string(), WARN));
            }
            let lines = vec![
                (format!("{adults}/{grown} GROWN-UPS, {children}/{} CHILDREN", beds - grown), INK),
                (format!("PANTRY {pantry}/{fill}"), DIM),
            ];
            // Fuel (as wood), water carried home if it is far, and the pantry's food.
            let mut cells = vec![Cell { cargo: Cargo::Wood, have: b.input as u32, room: HOUSE_FUEL as u32, flow: None }];
            if b.water > WELL_REACH {
                cells.push(Cell { cargo: Cargo::Water, have: b.goods[Cargo::Water as usize], room: HOUSE_WATER, flow: None });
            }
            cells.extend(Cargo::EDIBLE.iter().filter(|&&c| b.goods[c as usize] > 0).map(|&c| Cell { cargo: c, have: b.goods[c as usize], room: 0, flow: None }));
            let footer = if pinned { "CLICK AGAIN TO CLOSE" } else { "CLICK TO PIN" };
            return Some(Card { title: kind.name().to_string(), tags, lines, cells, per_row: 5, footer: footer.to_string(), pinned });
        }
        None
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
        text(frame, px, py, &card.title, ink(INK));
        py += LINE;
        if !card.tags.is_empty() {
            let mut tx = px;
            for (tag, colour) in &card.tags {
                text(frame, tx, py, tag, ink(*colour));
                tx += text_width(tag) + 2 * CHAR_W;
            }
            py += LINE;
        }
        for (line, colour) in &card.lines {
            text(frame, px, py, line, ink(*colour));
            py += LINE;
        }
        py += 2;
        for (k, cell) in card.cells.iter().enumerate() {
            let (cx, cy) = (px + (k % card.per_row) as i32 * CELL_W, py + (k / card.per_row) as i32 * CELL_H);
            if over == Some(cell.cargo) {
                frame.rect_blend(cx - 1, cy - 1, CELL_W - 1, CELL_H - 1, [120, 92, 62], 70);
            }
            art::blit(frame, art::goods_icon(cell.cargo as usize), cx, cy);
            let near_full = cell.room > 0 && cell.have * 10 >= cell.room * 9;
            let colour = if cell.have == 0 { DIM } else if near_full { WARN } else { INK };
            text(frame, cx + art::ICON + 2, cy + 1, &cell.have.to_string(), ink(colour));
            if cell.room > 0 {
                let bw = CELL_W - art::ICON - 6;
                let (bx, by) = (cx + art::ICON + 2, cy + LINE);
                frame.rect(bx, by, bw, 3, BAR_BACK);
                let fill = (cell.have.min(cell.room) as i32 * bw) / cell.room as i32;
                frame.rect(bx, by, fill, 3, if near_full { BAR_FULL } else { BAR_FILL });
            }
            if let Some(flow) = cell.flow {
                draw_mark(frame, cx + art::ICON - 6, cy + art::ICON - 6, flow, card.pinned);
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
                    _ => format!("{} {}{room}", cell.cargo.name(), cell.have),
                }
            }
            None => card.footer.clone(),
        };
        if !close.is_empty() {
            text(frame, px, py + 2, &close, ink(DIM));
        }
    }
}
