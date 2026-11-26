//! The army's side of the interface: a garrison's panel, where companies
//! are hired, and the order menu of a company picked out on the map - both
//! oak-framed parchment with plank buttons, like the cards.

use super::*;
use crate::sim::building::ZONE_NAMES;
use crate::sim::plan::{reshare, GROUP_LIST, GROUP_NAMES, PRESETS};
use crate::sim::trader::{Rare, RARES};
use super::TradeDraft;
use crate::sim::war::{arm_of, is_garrison, kit, Arm, Company};

/// What a click on a garrison's panel or a company's order menu does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ArmyAct {
    /// The size of the company to hire, down or up a step.
    Less,
    More,
    /// A company hired at a garrison, of swordsmen or of bowmen (a tower's
    /// or a ballista's crew: bowmen).
    Hire(u16, Arm),
    /// A company picked out (its id).
    Pick(u32),
    /// A company picked out and the view taken to it, close up (the eye at
    /// the end of its row; the owner, 2026-11-25).
    Show(u32),
    Rally(u16),
    RallyClear(u16),
    Order(u32, Order),
    Join(u32),
    /// A tower's own crew let go.
    Disband(u32),
    /// The town plan: a group's share set (group, percent), or a ready-made plan.
    Share(u8, u8),
    Preset(u8),
    /// The town plan's stone a day for stone roads set.
    Roads(u8),
    /// A planner's slider set (`Command::Zone`): the building, which
    /// slider, the percent.
    Zone(u16, u8, u8),
    /// A planner's "auto build" box ticked or not.
    AutoBuild(u16, bool),
    /// A tower's crew slider set (`Command::Crew`): the tower, how many.
    Crew(u16, u8),
    /// The trade panel's deal in the making (`Session::trade_draft`): of a good
    /// (its place in `Cargo::ALL`), sell one fewer or more; buy one fewer or
    /// more; of a rarer thing (`trader::RARES`), one fewer or more.
    Sell(u8, bool),
    Buy(u8, bool),
    Rare(u8, bool),
    /// A trade figure clicked, to type it: 0 sell, 1 buy, 2 a rarer thing;
    /// of which good (its place in `Cargo::ALL`) or thing.
    Type(u8, u8),
    /// The deal struck, or the draft cleared.
    Accept,
    Clear,
    /// The trader sent off: done with the trade.
    SendOff,
}

/// How a piece of a panel looks.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    /// A line of text.
    Text,
    /// A row of text to click, banded under the mouse.
    Row,
    /// A plank button, pressed in when `chosen`.
    Plank { chosen: bool },
    /// A plank button that cannot be pressed now: grey stone.
    Off,
    /// A figure in an iron-rimmed recess.
    Slot,
    /// A small button the height of a line of text (the trade panel's - and +).
    Mini,
    /// A figure in a small dark box the height of a line, to click and type.
    Field,
    /// A good's icon with a figure beside it.
    Icon(Cargo),
    /// A good's small icon (the top bar's) with its name beside it.
    Small(Cargo),
    /// A top bar picture with a figure beside it.
    Pic(art::Pic),
    /// A build menu tab's picture (by its place) with a figure beside it.
    Tab(usize),
    /// A ruled line across the panel.
    Rule,
    /// The eye at the end of a company's row, gold, lit under the mouse.
    Eye,
    /// A slider: a groove filled to the share (percent), a knob at its end;
    /// clicked or dragged anywhere along it.
    Slider(u8),
    /// A checkbox, ticked or not, its label beside it.
    Check(bool),
}

/// A piece of a panel, placed within it.
struct Piece {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: String,
    colour: [u8; 3],
    act: Option<ArmyAct>,
    look: Look,
    /// The words shown on hover (a good shown by its icon alone).
    tip: Option<String>,
}

/// A laid-out panel: where its frame is on the screen, its size, its pieces.
pub(super) struct ArmyPanel {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pieces: Vec<Piece>,
    /// What its X closes (`Session::close_x`).
    pub close: Option<Close>,
}

/// A plank button's height, and the room between buttons.
const PLANK_H: i32 = 15;
const GAP: i32 = 3;
/// The garrison panel's width, and the town plan's.
const GARRISON_W: i32 = 236;
const PLAN_W: i32 = 186;

impl ArmyPanel {
    fn new(w: i32) -> ArmyPanel {
        ArmyPanel { x: 0, y: 0, w, h: 0, pieces: Vec::new(), close: None }
    }

    /// The width inside the frame.
    fn inner(&self) -> i32 {
        self.w - 2 * PANEL_PAD
    }

    fn put(&mut self, x: i32, y: i32, w: i32, h: i32, text: String, colour: [u8; 3], act: Option<ArmyAct>, look: Look) {
        self.pieces.push(Piece { x, y, w, h, text, colour, act, look, tip: None });
    }

    /// A picture (`Look::Small`, `Look::Pic`) with its figure at (x, y), and
    /// the words for its tip; how wide it is.
    fn figure(&mut self, x: i32, y: i32, figure: String, colour: [u8; 3], look: Look, tip: String) -> i32 {
        let w = art::TOP_ICON + 2 + text_width(&figure);
        self.put(x, y, w, LINE, figure, colour, None, look);
        if let Some(q) = self.pieces.last_mut() {
            q.tip = Some(tip);
        }
        w
    }

    /// A line of text at `y`.
    fn line(&mut self, y: &mut i32, text: String, colour: [u8; 3]) {
        self.put(PANEL_PAD, *y, text_width(&text), LINE, text, colour, None, Look::Text);
        *y += LINE;
    }

    /// A row that can be clicked, across the panel, and an eye at its end
    /// that does `eye`.
    fn row(&mut self, y: &mut i32, text: String, colour: [u8; 3], act: ArmyAct, eye: ArmyAct) {
        let e = art::EYE[0].len() as i32 + 4;
        self.put(PANEL_PAD, *y, self.inner() - e - GAP, LINE, text, colour, Some(act), Look::Row);
        self.put(PANEL_PAD + self.inner() - e, *y, e, LINE, String::new(), INK, Some(eye), Look::Eye);
        if let Some(q) = self.pieces.last_mut() {
            q.tip = Some("SHOW IT ON THE MAP".to_string());
        }
        *y += LINE;
    }

    /// A line ruled across the panel, with a little room either side.
    fn rule(&mut self, y: &mut i32) {
        *y += 2;
        let w = self.inner();
        self.put(PANEL_PAD, *y, w, 2, String::new(), INK, None, Look::Rule);
        *y += 5;
    }

    /// A row of plank buttons, each as wide as given (0: as wide as its word
    /// and the plank's iron bands).
    fn planks(&mut self, y: &mut i32, buttons: &[(String, i32, ArmyAct, bool)]) {
        let mut x = PANEL_PAD;
        for (label, w, act, chosen) in buttons {
            let w = if *w > 0 { *w } else { plank_w(label) };
            self.put(x, *y, w, PLANK_H, label.clone(), INK, Some(*act), Look::Plank { chosen: *chosen });
            x += w + GAP;
        }
        *y += PLANK_H + GAP;
    }

    /// The words for the piece under (mx, my), if it has any.
    pub fn tip_at(&self, mx: i32, my: i32) -> Option<String> {
        let (u, v) = (mx - self.x, my - self.y);
        self.pieces.iter().find(|p| p.tip.is_some() && (p.x..p.x + p.w).contains(&u) && (p.y..p.y + p.h).contains(&v)).and_then(|p| p.tip.clone())
    }

    pub fn contains(&self, mx: i32, my: i32) -> bool {
        (self.x..self.x + self.w).contains(&mx) && (self.y..self.y + self.h).contains(&my)
    }

    /// What can be clicked at (mx, my).
    pub fn hit(&self, mx: i32, my: i32) -> Option<ArmyAct> {
        let (u, v) = (mx - self.x, my - self.y);
        // (A slider says where along it: the share the mouse is at.)
        self.pieces.iter().filter(|p| (p.x..p.x + p.w).contains(&u) && (p.y..p.y + p.h).contains(&v)).find_map(|p| match (p.act, p.look) {
            (Some(ArmyAct::Share(g, _)), Look::Slider(_)) => Some(ArmyAct::Share(g, ((u - p.x) * 100 / (p.w - 1).max(1)).clamp(0, 100) as u8)),
            (Some(ArmyAct::Zone(b, k, _)), Look::Slider(_)) => Some(ArmyAct::Zone(b, k, ((u - p.x) * 100 / (p.w - 1).max(1)).clamp(0, 100) as u8)),
            (Some(ArmyAct::Crew(t, _)), Look::Slider(_)) => Some(ArmyAct::Crew(t, (((u - p.x) as f32 / (p.w - 1).max(1) as f32 * TOWER_ARCHERS as f32).round() as i32).clamp(0, TOWER_ARCHERS as i32) as u8)),
            (Some(ArmyAct::Roads(_)), Look::Slider(_)) => Some(ArmyAct::Roads(((u - p.x) * ROAD_BUDGET_MAX as i32 / (p.w - 1).max(1)).clamp(0, ROAD_BUDGET_MAX as i32) as u8)),
            (act, _) => act,
        })
    }

    /// Drawn, with what is under the mouse lit.
    pub fn draw(&self, frame: &mut Frame, over: Option<ArmyAct>) {
        art::panel_box(frame, self.x, self.y, self.w, self.h);
        for p in &self.pieces {
            let (x, y) = (self.x + p.x, self.y + p.y);
            let lit = p.act.is_some() && over == p.act;
            match p.look {
                Look::Text => text(frame, x, y, &p.text, p.colour),
                Look::Row => {
                    if lit {
                        frame.rect_blend(x - 2, y - 2, p.w + 4, p.h, art::pal::TRIM, 45);
                    }
                    text(frame, x, y, &p.text, p.colour);
                }
                Look::Plank { chosen } => {
                    if chosen {
                        art::chosen_box(frame, x, y, p.w, p.h);
                    } else {
                        art::button_box(frame, x, y, p.w, p.h, if lit { art::Tone::Lit } else { art::Tone::Plain });
                    }
                    let colour = if chosen { art::pal::TRIM_LIGHT } else { p.colour };
                    // A stepper's - and + as the library's: gold marks.
                    let gold = if lit { art::pal::TRIM_LIGHT } else { art::pal::TRIM };
                    match p.text.as_str() {
                        "-" => art::glyph(frame, &art::MINUS, x + (p.w - 5) / 2, y + p.h / 2, gold),
                        "+" => art::glyph(frame, &art::PLUS, x + (p.w - 5) / 2, y + (p.h - 5) / 2, gold),
                        t => text(frame, x + (p.w - text_width(t)) / 2, y + (p.h - CHAR_H) / 2, t, colour),
                    }
                }
                Look::Off => {
                    art::button_box(frame, x, y, p.w, p.h, art::Tone::Disabled);
                    text(frame, x + (p.w - text_width(&p.text)) / 2, y + (p.h - CHAR_H) / 2, &p.text, [0xA8, 0xA4, 0x9C]);
                }
                Look::Mini => {
                    // A stepper's small square button: a gold - or + on a plank.
                    art::button_box(frame, x, y - 1, p.w, p.h + 1, if lit { art::Tone::Lit } else { art::Tone::Plain });
                    let c = if lit { art::pal::TRIM_LIGHT } else { art::pal::TRIM };
                    match p.text.as_str() {
                        "-" => art::glyph(frame, &art::MINUS, x + (p.w - 5) / 2, y + (p.h - 1) / 2, c),
                        "+" => art::glyph(frame, &art::PLUS, x + (p.w - 5) / 2, y + (p.h - 5) / 2, c),
                        t => text(frame, x + (p.w - text_width(t)) / 2, y + (p.h - CHAR_H) / 2, t, art::pal::TEXT),
                    }
                }
                Look::Field => {
                    let typing = p.text.ends_with('_');
                    art::slot_box(frame, x, y - 1, p.w, p.h + 1, if typing || lit { art::Tone::Lit } else { art::Tone::Plain });
                    text(frame, x + (p.w - text_width(&p.text)) / 2, y + (p.h - CHAR_H) / 2, &p.text, art::pal::TEXT);
                }
                Look::Slot => {
                    art::slot_box(frame, x, y, p.w, p.h, art::Tone::Plain);
                    text(frame, x + (p.w - text_width(&p.text)) / 2, y + (p.h - CHAR_H) / 2, &p.text, art::pal::TEXT);
                }
                Look::Icon(c) => {
                    art::goods_icon(frame, c as usize, x, y);
                    text(frame, x + art::ICON + 2, y + (art::ICON - CHAR_H) / 2, &p.text, p.colour);
                }
                Look::Small(c) => {
                    art::goods_icon_small(frame, c as usize, x, y);
                    text(frame, x + art::TOP_ICON + 2, y, &p.text, p.colour);
                }
                Look::Pic(pic) => {
                    art::pic(frame, pic, x, y);
                    text(frame, x + art::TOP_ICON + 2, y, &p.text, p.colour);
                }
                Look::Tab(i) => {
                    art::tab_icon_sized(frame, i, x, y, art::TOP_ICON);
                    text(frame, x + art::TOP_ICON + 2, y, &p.text, p.colour);
                }
                Look::Rule => {
                    frame.rect(x, y, p.w, 1, art::pal::WOOD_LIGHT);
                    frame.rect(x, y + 1, p.w, 1, art::pal::EDGE);
                }
                Look::Slider(share) => art::slider(frame, x, y + (p.h - 11) / 2, p.w, share as f32 / 100.0, lit),
                Look::Check(on) => {
                    art::checkbox(frame, x, y + (p.h - 10) / 2, on, lit);
                    text(frame, x + 13, y, &p.text, p.colour);
                }
                Look::Eye => {
                    if lit {
                        frame.rect_blend(x, y - 2, p.w, p.h, art::pal::TRIM, 45);
                    }
                    art::glyph(frame, &art::EYE, x + 2, y + (p.h - 2 - art::EYE.len() as i32) / 2, if lit { art::pal::TRIM_LIGHT } else { art::pal::TRIM });
                }
            }
        }
    }
}

/// A plank as wide as its word, clear of its iron bands.
fn plank_w(label: &str) -> i32 {
    text_width(label) + 2 * art::BUTTON_EDGE.0 + 6
}

/// Where a company is, in a few words.
pub(super) fn company_state(c: &Company) -> String {
    let at_post = (c.anchor.0 - c.post.0).hypot(c.anchor.1 - c.post.1) < 3.0;
    match (c.formed, c.out) {
        (false, _) => "AT HOME".to_string(),
        (true, false) => "TURNED OUT".to_string(),
        (true, true) if at_post => format!("{} - AT ITS POST", c.order.name()),
        (true, true) => format!("{} - ON THE MARCH", c.order.name()),
    }
}

impl Session {
    /// The panel of the garrison whose card is pinned, at the top left: a
    /// new company's size, `-` `+` and `HIRE`; what each recruit takes, and
    /// how much of it is in store; the companies raised there (a click picks
    /// one out); its rally point; a war stable's troop.
    pub(super) fn garrison_panel(&self) -> Option<ArmyPanel> {
        let game = &self.game;
        let g = [self.pinned, self.held].into_iter().flatten().find(|&i| game.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && is_garrison(b.kind())))?;
        let b = game.buildings.get(g as usize)?.as_ref().filter(|b| b.built && is_garrison(b.kind()))?;
        let mut p = ArmyPanel::new(GARRISON_W);
        let inner = p.inner();
        let mut y = PANEL_PAD;
        // A tower or a ballista: staffed with its own crew, or let go.
        if matches!(b.kind(), Kind::Tower | Kind::Ballista) {
            let tower = b.kind() == Kind::Tower;
            p.line(&mut y, b.kind().name().to_string(), INK);
            if tower {
                p.line(&mut y, format!("ITS OWN CREW: {} OF {TOWER_ARCHERS} BOWMEN", b.residents), DIM);
                let bows = b.goods[Cargo::Bows as usize];
                let arrows = Cargo::QUIVER.iter().map(|&c| b.goods[c as usize]).sum::<u32>() * ARROW_SHEAF;
                p.line(&mut y, format!("{bows} BOWS AND {arrows} ARROWS IN ITS STORE"), DIM);
                p.line(&mut y, "OPEN PLACES: THOSE HIDING IN IT, THEN THE GUARDS".to_string(), DIM);
                p.line(&mut y, "NO CREW: BOWMEN POSTED BY IT TAKE THEM ALL".to_string(), DIM);
            } else {
                p.line(&mut y, format!("ITS OWN CREW: {} OF {BALLISTA_CREW}", b.residents), DIM);
                p.line(&mut y, format!("{} BOLTS IN ITS STORE", b.goods[Cargo::Bolts as usize]), DIM);
                p.line(&mut y, "WITHOUT A CREW: TWO OF A COMPANY POSTED BY IT".to_string(), DIM);
            }
            p.rule(&mut y);
            if tower {
                // (A slider for its crew, 0 to TOWER_ARCHERS: the owner, 2026-11-26 -
                // STAFF TOWER and DISBAND before, all or none.)
                let size = game.companies.iter().find(|c| c.home == g).map_or(0, |c| c.size);
                let label_w = text_width("CREW 10") + CHAR_W;
                p.put(PANEL_PAD, y, label_w, LINE, format!("CREW {size}"), INK, None, Look::Text);
                if let Some(q) = p.pieces.last_mut() {
                    q.tip = Some(format!("DRAG: HOW MANY OF ITS {TOWER_ARCHERS} PLACES ITS OWN BOWMEN TAKE"));
                }
                p.put(PANEL_PAD + label_w, y - 1, inner - label_w, LINE, String::new(), INK, Some(ArmyAct::Crew(g, size)), Look::Slider((size as u32 * 100 / TOWER_ARCHERS as u32) as u8));
                y += LINE + 1;
            } else {
                match game.companies.iter().find(|c| c.home == g) {
                    Some(c) => p.planks(&mut y, &[("DISBAND".to_string(), 0, ArmyAct::Disband(c.id), false)]),
                    None => p.planks(&mut y, &[("STAFF BALLISTA".to_string(), 0, ArmyAct::Hire(g, Arm::Bow), false)]),
                }
            }
            p.h = y + PANEL_PAD - GAP;
            (p.x, p.y) = (2, TOP_BAR + 2);
            return Some(p);
        }
        let title = b.kind().name().to_string();
        p.line(&mut y, title, INK);
        // (No limit to how many it raises since 2026-11-24, the owner's: a
        // company up to GARRISON_SIZE, however many are out already.)
        p.line(&mut y, format!("{} SOLDIERS BELONG TO IT", b.residents), DIM);
        p.rule(&mut y);
        // Hire: - [10] +, then a row for each arm it raises, as a smith's
        // recipe with its HIRE - swordsmen and bowmen at a garrison (one
        // for both since 2026-11-26, the owner's), militia at a militia hall.
        let arms = if b.kind() == Kind::Garrison { vec![Arm::Sword, Arm::Bow] } else { vec![arm_of(b)] };
        p.line(&mut y, "HIRE A COMPANY".to_string(), INK);
        y += 2;
        let size = self.hire_size;
        let (small, slot) = (24, 34);
        p.put(PANEL_PAD, y, small, PLANK_H, "-".to_string(), INK, Some(ArmyAct::Less), Look::Plank { chosen: false });
        p.put(PANEL_PAD + small + GAP, y, slot, PLANK_H, size.to_string(), INK, None, Look::Slot);
        p.put(PANEL_PAD + small + slot + 2 * GAP, y, small, PLANK_H, "+".to_string(), INK, Some(ArmyAct::More), Look::Plank { chosen: false });
        y += PLANK_H + 4;
        // Each troop as a smith's recipe (the owner, 2026-11-26: "have
        // paths for the soldiers like smiths, show all possible versions"):
        // what each recruit takes, with what is in store - red short of the
        // company being hired - > the troop, and its HIRE.
        p.line(&mut y, "EACH RECRUIT TAKES, IN STORE:".to_string(), DIM);
        let hire = plank_w("HIRE") + 16;
        let row_h = art::ICON.max(PLANK_H);
        for &arm in &arms {
            let mut x = PANEL_PAD;
            let mut takes: Vec<(Cargo, u32)> = kit(arm).iter().map(|&(c, _)| (c, b.goods[c as usize])).collect();
            if arm.bow() {
                takes.push((Cargo::Arrows, Cargo::QUIVER.iter().map(|&c| b.goods[c as usize]).sum::<u32>() * ARROW_SHEAF));
            }
            let at = y + (row_h - art::ICON) / 2;
            for (c, have) in takes {
                let short = have < size as u32 * if c == Cargo::Arrows { ARROWS_CARRIED } else { 1 };
                let figure = have.to_string();
                let w = art::ICON + 2 + text_width(&figure) + 8;
                p.put(x, at, w, art::ICON, figure, if short { WARN } else { INK }, None, Look::Icon(c));
                x += w;
            }
            let name = format!("> {}", arm.name());
            p.put(x, y + (row_h - CHAR_H) / 2, text_width(&name), CHAR_H, name, INK, None, Look::Text);
            p.put(PANEL_PAD + inner - hire, y + (row_h - PLANK_H) / 2, hire, PLANK_H, "HIRE".to_string(), INK, Some(ArmyAct::Hire(g, arm)), Look::Plank { chosen: false });
            y += row_h + 2;
        }
        p.line(&mut y, format!("{} WITHOUT WORK", game.reserves()), DIM);
        // Its companies.
        let here: Vec<&Company> = game.companies.iter().filter(|c| c.home == g).collect();
        if !here.is_empty() {
            p.rule(&mut y);
            p.line(&mut y, "ITS COMPANIES - CLICK FOR ORDERS".to_string(), INK);
            y += 2;
            for c in here {
                let filling = if c.short() { "+" } else { "" };
                let colour = if self.picked.contains(&c.id) { GOOD } else { INK };
                let state = match (c.formed, c.out) {
                    (false, _) => "HOME",
                    (true, false) => "OUT",
                    _ => c.order.name(),
                };
                p.row(&mut y, format!("{} {}/{}{filling} {state}", c.name(), c.members.len(), c.size), colour, ArmyAct::Pick(c.id), ArmyAct::Show(c.id));
                y += 1;
            }
        }
        p.rule(&mut y);
        let mut row = vec![(if b.rally.is_some() { "MOVE RALLY POINT" } else { "SET RALLY POINT" }.to_string(), 0, ArmyAct::Rally(g), self.tool == Tool::Rally(g))];
        if b.rally.is_some() {
            row.push(("CLEAR".to_string(), 0, ArmyAct::RallyClear(g), false));
        }
        p.planks(&mut y, &row);
        p.h = y + PANEL_PAD - GAP;
        (p.x, p.y) = (2, TOP_BAR + 2);
        p.close = Some(if Some(g) == self.held { Close::Held } else { Close::Pinned });
        Some(p)
    }

    /// The picked company's order menu, at the bottom left with its foot at
    /// `bottom`: its name, size and whereabouts, and the orders - the one
    /// it is under pressed in.
    pub(super) fn order_menu(&self, bottom: i32) -> Option<ArmyPanel> {
        if self.picked.len() > 1 {
            return self.group_menu(bottom);
        }
        let c = self.game.company(*self.picked.first()?)?;
        let w = 50;
        let mut p = ArmyPanel::new(3 * w + 2 * GAP + 2 * PANEL_PAD);
        let mut y = PANEL_PAD;
        p.line(&mut y, c.name(), INK);
        p.line(&mut y, format!("{} OF {}{}", c.members.len(), c.size, if c.short() { " - HIRING" } else { "" }), DIM);
        p.line(&mut y, company_state(c), DIM);
        // Its reach, in the colours of its rings on the map (the owner,
        // 2026-11-24: "all the information"): how far its bowmen shoot,
        // and the ground it goes out over against the dead.
        if let Some(reach) = self.game.company_reach(c.id) {
            let bowmen = self.game.soldiers.iter().any(|s| s.company == c.id && s.arm.bow());
            match reach.shoots {
                Some((_, r)) => p.line(&mut y, format!("SHOOTS {r:.0} PX"), super::SHOOT_RING),
                None if bowmen => p.line(&mut y, format!("SHOOTS {BOW_RANGE:.0} PX"), super::SHOOT_RING),
                None => {}
            }
            let engages = match reach.engages {
                Some((_, r)) if c.formed && c.out => format!("ENGAGES {r:.0} PX ROUND ITS POST"),
                Some((_, r)) => format!("ENGAGES {r:.0} PX ROUND ITS GARRISON"),
                None if reach.anywhere => "ENGAGES ANYWHERE".to_string(),
                None => "ENGAGES ONLY WHAT COMES IN REACH".to_string(),
            };
            p.line(&mut y, engages, super::ENGAGE_RING);
        }
        // What its soldiers carry between them (the owner, 2026-11-22): the
        // kit (a raider's sword once issued), armour, the arrows in their
        // quivers - iron-headed and wooden - and their horses.
        let mut gear: Vec<(Cargo, u32)> = Vec::new();
        let mut add = |cargo: Cargo, n: u32| match gear.iter_mut().find(|(c, _)| *c == cargo) {
            Some((_, have)) => *have += n,
            None if n > 0 => gear.push((cargo, n)),
            None => {}
        };
        for s in self.game.soldiers.iter().filter(|s| c.members.contains(&s.id)) {
            for &(cargo, n) in kit(s.arm) {
                if !s.kit_due.contains(&cargo) {
                    add(cargo, n);
                }
            }
            if s.arm == crate::sim::war::Arm::Bow && s.sword {
                add(Cargo::Swords, 1);
            }
            match s.armour {
                1 => add(Cargo::LeatherArmour, 1),
                2 => add(Cargo::Mail, 1),
                _ => {}
            }
            add(Cargo::Arrows, s.iron_arrows as u32);
            add(Cargo::WoodArrows, s.arrows.saturating_sub(s.iron_arrows) as u32);
        }
        if !gear.is_empty() {
            y += 2;
            p.line(&mut y, "EQUIPMENT".to_string(), DIM);
            let mut x = PANEL_PAD;
            for (cargo, n) in gear {
                let figure = n.to_string();
                let w = art::ICON + 2 + text_width(&figure) + 8;
                if x > PANEL_PAD && x + w > PANEL_PAD + p.inner() {
                    (x, y) = (PANEL_PAD, y + art::ICON + 2);
                }
                p.put(x, y, w, art::ICON, figure, INK, None, Look::Icon(cargo));
                x += w;
            }
            y += art::ICON + 2;
        }
        y += 3;
        let under = |o: Order| c.formed && c.out && c.order == o;
        let orders = [Order::Hold, Order::Guard, Order::Attack].map(|o| (o.name().to_string(), w, ArmyAct::Order(c.id, o), under(o)));
        p.planks(&mut y, &orders);
        // (Moved with the right button: a click, or a line drawn out.)
        p.planks(&mut y, &[("JOIN".to_string(), w, ArmyAct::Join(c.id), self.tool == Tool::Join(c.id)), ("DISBAND".to_string(), w, ArmyAct::Disband(c.id), false)]);
        p.w = p.w.max(p.pieces.iter().map(|q| q.w).max().unwrap_or(0) + 2 * PANEL_PAD);
        p.h = y + PANEL_PAD - GAP;
        (p.x, p.y) = (2, bottom - p.h);
        p.close = Some(Close::Picked);
        Some(p)
    }

    /// The order menu with several companies picked (the owner,
    /// 2026-11-26): how many and how many soldiers between them, and the
    /// orders, for all of them - an order pressed in when all are under it.
    fn group_menu(&self, bottom: i32) -> Option<ArmyPanel> {
        let picked: Vec<&crate::sim::war::Company> = self.picked.iter().filter_map(|&c| self.game.company(c)).collect();
        let lead = picked.first()?.id;
        let w = 50;
        let mut p = ArmyPanel::new(3 * w + 2 * GAP + 2 * PANEL_PAD);
        let mut y = PANEL_PAD;
        p.line(&mut y, format!("{} COMPANIES", picked.len()), INK);
        p.line(&mut y, format!("{} SOLDIERS", picked.iter().map(|c| c.members.len()).sum::<usize>()), DIM);
        y += 3;
        let under = |o: Order| picked.iter().all(|c| c.formed && c.out && c.order == o);
        let orders = [Order::Hold, Order::Guard, Order::Attack].map(|o| (o.name().to_string(), w, ArmyAct::Order(lead, o), under(o)));
        p.planks(&mut y, &orders);
        p.planks(&mut y, &[("JOIN".to_string(), w, ArmyAct::Join(lead), self.tool == Tool::Join(lead)), ("DISBAND".to_string(), w, ArmyAct::Disband(lead), false)]);
        p.w = p.w.max(p.pieces.iter().map(|q| q.w).max().unwrap_or(0) + 2 * PANEL_PAD);
        p.h = y + PANEL_PAD - GAP;
        (p.x, p.y) = (2, bottom - p.h);
        p.close = Some(Close::Picked);
        Some(p)
    }

    /// The companies an order for `c` goes to: all those picked, if it is
    /// one of them; else `c` alone.
    fn ordered(&self, c: u32) -> Vec<u32> {
        if self.picked.contains(&c) { self.picked.clone() } else { vec![c] }
    }

    /// The garrison panel and the order menu as they stand on a `fw` x `fh`
    /// screen (the menu's foot just above the build menu's tabs).
    pub(super) fn army_panels(&self, fw: i32, fh: i32) -> Vec<ArmyPanel> {
        let tabs = Layout::tabs(&self.menu_rows()[1], fw, fh);
        [self.garrison_panel(), self.order_menu(tabs.y - 5), self.plan_panel(fw, fh), self.planner_panel(), self.trade_panel(fw, fh)].into_iter().flatten().collect()
    }

    /// Where the button or row labelled `label` is on a `fw` x `fh` screen,
    /// on the garrison panel or the order menu (for tests driving them).
    pub fn army_button(&self, fw: i32, fh: i32, label: &str) -> Option<(i32, i32)> {
        self.army_panels(fw, fh).into_iter().find_map(|p| p.pieces.iter().find(|q| q.act.is_some() && q.text.starts_with(label)).map(|q| (p.x + q.x + q.w / 2, p.y + q.y + q.h / 2)))
    }

    /// The town plan, while the town hall's card is pinned, at the top left
    /// (under the town screen when it is open): a ready-made plan to pick;
    /// for each group its share of the work (a slider - moving one moves the
    /// others, the whole always 100%), how much the town holds against its
    /// aim and how that went yesterday, and how many work for it against the
    /// places it wants and the hands the plan would give it.
    pub(super) fn plan_panel(&self, fw: i32, fh: i32) -> Option<ArmyPanel> {
        let game = &self.game;
        // (Beside the hall's card only while it is the only card open: with
        // another open beside a held one there is no room for it. Pinned, it
        // stays open whatever else is opened or closed, the hall's card too,
        // till its X - the owner, 2026-11-24.)
        let unpinned_shut = (self.pinned != game.hall && self.held != game.hall) || self.plan_shut || (self.pinned.is_some() && self.held.is_some());
        if game.hall.is_none() || (unpinned_shut && !self.kept(Close::Plan)) {
            return None;
        }
        let mut p = ArmyPanel::new(PLAN_W);
        let inner = p.inner();
        let mut y = PANEL_PAD;
        p.line(&mut y, "TOWN PLAN".to_string(), INK);
        // The work, then the hall's build area, in one (the owner,
        // 2026-11-24: a key card - two sides to switch between before; the
        // hall plans its area as a town planner does).
        p.line(&mut y, "WORK".to_string(), DIM);
        let presets: Vec<(String, i32, ArmyAct, bool)> = PRESETS.iter().enumerate().map(|(k, (name, shares))| (name.to_string(), 0, ArmyAct::Preset(k as u8), game.plan == *shares)).collect();
        p.planks(&mut y, &presets);
        p.rule(&mut y);
        let outlook = game.forecast();
        // (Each group by a good's icon, its name and its figures in tips:
        // since 2026-11-23, `icon-cards-plan.md`.)
        let label_w = 7 * CHAR_W;
        const ICONS: [Cargo; 5] = [Cargo::Food, Cargo::Wood, Cargo::Stone, Cargo::Iron, Cargo::Swords];
        for g in GROUP_LIST {
            let (k, o) = (g as usize, outlook[g as usize]);
            let share = game.plan[k];
            p.figure(PANEL_PAD, y, format!("{share}%"), INK, Look::Small(ICONS[k]), format!("{} - {share}% OF THE WORK", GROUP_NAMES[k]));
            p.put(PANEL_PAD + label_w, y - 1, inner - label_w, LINE, String::new(), INK, Some(ArmyAct::Share(k as u8, share)), Look::Slider(share));
            y += LINE + 1;
            // Held of the aim, and yesterday's change; at work of the places
            // wanted - or, short of hands, the places wanted and how many the
            // plan can give it.
            // (Yesterday's change green up, red down.)
            let change = if o.change >= 0 { format!("+{}", o.change) } else { o.change.to_string() };
            let short = o.got < o.wanted;
            let colour = if short || o.holds < o.target / 2 { WARN } else { DIM };
            let mut x = PANEL_PAD + art::TOP_ICON + 2;
            let held = format!("{}/{}", o.holds, o.target);
            p.put(x, y, text_width(&held), LINE, held.clone(), colour, None, Look::Text);
            if let Some(q) = p.pieces.last_mut() {
                q.tip = Some(format!("{} HELD {} - THE AIM {}", GROUP_NAMES[k], o.holds, o.target));
            }
            x += text_width(&held) + CHAR_W;
            p.put(x, y, text_width(&change), LINE, change.clone(), if o.change == 0 { DIM } else { by_change(o.change as i64) }, None, Look::Text);
            if let Some(q) = p.pieces.last_mut() {
                q.tip = Some(format!("YESTERDAY {change}"));
            }
            x += text_width(&change) + 2 * CHAR_W;
            let (work, tip) = if short {
                (format!("{}>{}", o.wanted, o.got), format!("WANTS {} AT WORK - THE PLAN CAN GIVE IT {}", o.wanted, o.got))
            } else {
                (format!("{}/{}", o.working, o.wanted), format!("AT WORK {} OF {} WANTED", o.working, o.wanted))
            };
            p.figure(x, y, work, colour, Look::Pic(art::Pic::People), tip);
            y += LINE;
        }
        // Stone a day for stone roads, and how much of it went today - a
        // rule above it, apart from the work's bars (the owner, 2026-11-25).
        p.rule(&mut y);
        let roads = game.road_budget;
        p.figure(PANEL_PAD, y, roads.to_string(), INK, Look::Small(Cargo::Stone), format!("ROADS: {roads} STONE A DAY FOR STONE ROADS"));
        p.put(PANEL_PAD + label_w, y - 1, inner - label_w, LINE, String::new(), INK, Some(ArmyAct::Roads(roads)), Look::Slider((roads as u32 * 100 / ROAD_BUDGET_MAX as u32) as u8));
        y += LINE + 1;
        let today = game.paved_today.min(roads as u32);
        p.figure(PANEL_PAD + art::TOP_ICON + 2, y, format!("{today}/{roads}"), DIM, Look::Text, format!("ROAD STONE TODAY: {today} OF {roads}"));
        // (The free hands on the same line, at its right.)
        let free = game.free_hands().to_string();
        p.figure(PANEL_PAD + inner - art::TOP_ICON - 2 - text_width(&free), y, free.clone(), DIM, Look::Pic(art::Pic::NoWork), format!("FREE HANDS: {free}"));
        y += LINE;
        // (Its first row is named BUILD AREA: no heading of its own, the
        // plan as short as it can be over the build menu.)
        if let Some(hall) = game.hall {
            p.rule(&mut y);
            self.zone_rows(&mut p, &mut y, hall);
        }
        Some(self.plan_placed(p, y, fw, fh))
    }

    /// The town plan, filled down to `y`, put where it goes: at the top
    /// left (beside the left-hand buttons), or under the town screen when
    /// it is open - or where it was dragged to.
    fn plan_placed(&self, mut p: ArmyPanel, y: i32, fw: i32, fh: i32) -> ArmyPanel {
        p.h = y + PANEL_PAD - GAP;
        let y = self.town_panel(fw, fh).map_or(TOP_BAR + 2, |(_, y, _, h, _)| y + h + 4);
        (p.x, p.y) = on_screen(self.plan_at.unwrap_or((super::beside_side_buttons(), y)), p.w, p.h, fw, fh);
        p.close = Some(Close::Plan);
        p
    }

    /// A planner's sliders (the town hall's on the town plan, a town
    /// planner's on its own panel): how wide its build area is - the ring
    /// on the map, within which alone the villagers mark out buildings of
    /// their own - and how much of each kind of building is to go there.
    fn zone_rows(&self, p: &mut ArmyPanel, y: &mut i32, planner: u16) {
        let Some(b) = self.game.buildings.get(planner as usize).and_then(|b| b.as_ref()) else { return };
        let inner = p.inner();
        let label_w = text_width("BUILD AREA 100%") + CHAR_W;
        // (The zones by the build menu's tabs - homes, food, industry,
        // storage - their names in tips: since 2026-11-23.)
        const TABS: [usize; 4] = [0, 1, 3, 4];
        // Its "auto build" box (the owner, 2026-11-26): unticked, the
        // villagers found nothing of their own in its area - a new game's
        // town hall starts so, a town planner ticked.
        let on = !b.auto_off;
        p.put(PANEL_PAD, *y, inner, LINE, "AUTO BUILD".to_string(), INK, Some(ArmyAct::AutoBuild(planner, !on)), Look::Check(on));
        if let Some(q) = p.pieces.last_mut() {
            q.tip = Some(if on { "TICKED: THE VILLAGERS PUT UP WHAT THE TOWN LACKS IN THIS RING\nCLICK: ONLY WHAT YOU MARK".to_string() } else { "UNTICKED: THE VILLAGERS BUILD ONLY WHAT YOU MARK HERE\nCLICK: LET THEM PUT UP WHAT THE TOWN LACKS IN THIS RING".to_string() });
        }
        *y += LINE + 1;
        for k in 0..=ZONE_NAMES.len() {
            let percent = b.zone[k];
            if k == 0 {
                // (How far out its ring is, in the tip: the owner's, 2026-11-24 -
                // a line of its own before, the town plan too tall.)
                let reach = b.plan_reach() as u32;
                p.put(PANEL_PAD, *y, label_w, LINE, format!("BUILD AREA {percent}%"), INK, None, Look::Text);
                if let Some(q) = p.pieces.last_mut() {
                    q.tip = Some(if reach == 0 { "THE VILLAGERS BUILD NOTHING HERE".to_string() } else { format!("VILLAGERS BUILD INSIDE THE RING, {reach} PX OUT\nBELOW: HOW MUCH OF EACH GOES HERE") });
                }
            } else {
                p.figure(PANEL_PAD, *y, format!("{percent}%"), INK, Look::Tab(TABS[k - 1]), format!("{} - {percent}% OF ALL THAT GOES HERE", ZONE_NAMES[k - 1]));
            }
            p.put(PANEL_PAD + label_w, *y - 1, inner - label_w, LINE, String::new(), INK, Some(ArmyAct::Zone(planner, k as u8, percent)), Look::Slider(percent));
            *y += LINE + 1;
        }
    }

    /// A town planner's panel, while its card is pinned, at the top left:
    /// its build area and zones (`zone_rows`). Its site's too, to be set in
    /// one go before it is built (the owner, 2026-11-25), though they take
    /// hold only once it is (`Game::planner_at`).
    pub(super) fn planner_panel(&self) -> Option<ArmyPanel> {
        let planner = |i: &u16| self.game.buildings.get(*i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::TownPlanner);
        let i = [self.pinned, self.held].into_iter().flatten().find(planner)?;
        let b = self.game.buildings.get(i as usize)?.as_ref()?;
        let mut p = ArmyPanel::new(PLAN_W);
        let mut y = PANEL_PAD;
        p.line(&mut y, b.kind().name().to_string(), INK);
        if !b.built {
            p.line(&mut y, "TAKES HOLD ONCE BUILT".to_string(), DIM);
        }
        p.rule(&mut y);
        self.zone_rows(&mut p, &mut y, i);
        p.h = y + PANEL_PAD - GAP;
        (p.x, p.y) = (super::beside_side_buttons(), TOP_BAR + 2);
        p.close = Some(if Some(i) == self.held { Close::Held } else { Close::Pinned });
        Some(p)
    }

    /// The trade panel, opened by the gold on the top bar, the trader's camp
    /// or the trading post, at the top right. While the trader is camped and
    /// no deal is under way: what the town can sell at the left and what the
    /// trader has at the right, each a row of icon, name, how many there
    /// are, the price and - figure + to set how many in the deal; under
    /// them what the deal comes to - gold to pay, or to get - and ACCEPT.
    /// While a deal is under way: how far each side of it has come.
    pub(super) fn trade_panel(&self, fw: i32, fh: i32) -> Option<ArmyPanel> {
        if !self.trading {
            return None;
        }
        let game = &self.game;
        let caravan = game.caravan.as_ref();
        let camped = caravan.is_some_and(|c| c.camped());
        let deal = game.deal.as_ref().filter(|d| d.open());
        // The goods each side, as rows: (good or rarer thing, how many there
        // are, price, in the deal / deal's progress).
        let sells: Vec<Cargo> = TRADE_SELLS.iter().copied().filter(|&c| match deal {
            Some(d) => d.sell[c as usize] + d.sold[c as usize] > 0,
            None => game.has(c) > 0 || self.trade_draft.sell[c as usize] > 0,
        }).collect();
        let buys: Vec<(usize, Cargo)> = TRADE_BUYS.iter().copied().enumerate().filter(|&(k, c)| match deal {
            Some(d) => d.buy[c as usize] + d.got[c as usize] > 0,
            None => caravan.is_some_and(|cv| cv.wares[k] > 0),
        }).collect();
        let rares: Vec<(usize, Rare)> = RARES.iter().copied().enumerate().filter(|&(k, r)| match deal {
            Some(d) => d.rare[k] + d.got_rare[k] > 0,
            None => caravan.is_some_and(|cv| cv.rare.get(k).copied().unwrap_or(0) > 0) && !matches!(r, Rare::Seed(crop) if game.seeds[crop as usize]),
        }).collect();
        // (A good by its icon alone, its name in a tip: since 2026-11-23.)
        let (sell_name, buy_name) = (art::TOP_ICON + 2 * CHAR_W, art::TOP_ICON + 2 * CHAR_W);
        let col = |chars: i32| chars * CHAR_W;
        let step = CHAR_W + 5;
        let order = 2 * step + 2 + col(5);
        let cols = [col(5), col(5)];
        let side = |name: i32| name + cols[0] + cols[1] + order;
        let (sell_w, buy_w) = (side(sell_name), side(buy_name));
        let gap = 3 * CHAR_W;
        let mut p = ArmyPanel::new(sell_w + gap + buy_w + 2 * PANEL_PAD);
        let mut y = PANEL_PAD;
        let hours = |ticks: u64| ticks * 24 / DAY_TICKS as u64;
        let status = match caravan {
            Some(c) if c.going => "THE TRADER IS LEAVING".to_string(),
            Some(c) if c.camped() && deal.is_some() => match c.leaves.saturating_sub(game.clock.tick) {
                0 => format!("THE TRADER WAITS FOR THE DEAL - {} HOURS MORE AT MOST", hours((c.leaves + TRADER_WAIT).saturating_sub(game.clock.tick)).max(1)),
                left => format!("A DEAL IS UNDER WAY - THE TRADER LEAVES IN {} HOURS, OR UP TO {} LATER FOR IT", hours(left), hours(TRADER_WAIT)),
            },
            Some(c) if c.camped() => format!("THE TRADER IS HERE - LEAVES IN {} HOURS", hours(c.leaves.saturating_sub(game.clock.tick))),
            Some(_) => "THE TRADER IS ON ITS WAY".to_string(),
            None => format!("THE TRADER COMES IN {} DAYS", game.trader_day.saturating_sub(game.clock.day()).max(1)),
        };
        p.line(&mut y, format!("TRADE - GOLD {}", game.coin), art::pal::ACCENT);
        // (Wide enough for its status, the goods being icons alone.)
        p.w = p.w.max(text_width(&status) + 2 * PANEL_PAD);
        p.line(&mut y, status, DIM);
        // (With no trading post the trader asks more: `asked`. A deal keeps
        // the prices it was struck at.)
        let dear = deal.map_or(game.trading_post().is_none(), |d| d.dear);
        if dear && (camped || deal.is_some()) {
            p.line(&mut y, format!("NO TRADING POST - THE TRADER ASKS {NO_POST_MARKUP}% MORE"), WARN);
        }
        if !camped && deal.is_none() {
            p.h = y + PANEL_PAD - 3;
            p.w = p.pieces.iter().map(|q| q.x + q.w).max().unwrap_or(0) + PANEL_PAD;
            (p.x, p.y) = on_screen((fw - p.w - 2, RIGHT_TOP), p.w, p.h, fw, fh);
            return Some(p);
        }
        p.rule(&mut y);
        let (sx, bx) = (PANEL_PAD, PANEL_PAD + sell_w + gap);
        p.put(sx, y, sell_w, LINE, "SELL".to_string(), art::pal::ACCENT, None, Look::Text);
        p.put(bx, y, buy_w, LINE, "BUY".to_string(), art::pal::ACCENT, None, Look::Text);
        y += LINE;
        let heads = |p: &mut ArmyPanel, x: i32, name: i32, names: [&str; 3]| {
            let xs = [x + name, x + name + cols[0], x + name + cols[0] + cols[1]];
            for (k, h) in names.iter().enumerate() {
                p.put(xs[k], y, text_width(h), LINE, h.to_string(), DIM, None, Look::Text);
            }
        };
        if deal.is_some() {
            heads(&mut p, sx, sell_name, ["HAS", "PRICE", "BROUGHT"]);
            heads(&mut p, bx, buy_name, ["LEFT", "PRICE", "HANDED"]);
        } else {
            heads(&mut p, sx, sell_name, ["HAS", "PRICE", "SELL"]);
            heads(&mut p, bx, buy_name, ["HAS", "PRICE", "BUY"]);
        }
        y += LINE;
        let top = y;
        let typing = self.typing.clone();
        let stepper = |p: &mut ArmyPanel, x: i32, y: i32, value: u32, less: ArmyAct, more: ArmyAct, field: (u8, u8)| {
            let shown = match &typing {
                Some((kind, idx, digits)) if (*kind, *idx) == field => format!("{digits}_"),
                _ => value.to_string(),
            };
            p.put(x, y, step - 1, LINE - 1, "-".to_string(), INK, Some(less), Look::Mini);
            p.put(x + step + 1, y, col(5), LINE - 1, shown, INK, Some(ArmyAct::Type(field.0, field.1)), Look::Field);
            p.put(x + step + col(5) + 2, y, step - 1, LINE - 1, "+".to_string(), INK, Some(more), Look::Mini);
        };
        // One row: icon and name, how many there are, price, then the
        // stepper (a draft) or the progress (a deal under way).
        let row = |p: &mut ArmyPanel, x: i32, y: i32, name_w: i32, icon: Cargo, name: &str, has: String, price: u32, end: Result<(u32, ArmyAct, ArmyAct, (u8, u8)), String>| {
            let set = match &end {
                Ok((n, ..)) => *n > 0,
                Err(_) => true,
            };
            p.put(x, y, name_w, LINE, String::new(), if set { INK } else { DIM }, None, Look::Small(icon));
            if let Some(q) = p.pieces.last_mut() {
                // (Arrows are dealt in sheaves: the trader counts them so.)
                let each = if Cargo::QUIVER.contains(&icon) { format!("A SHEAF OF {ARROW_SHEAF}") } else { "EACH".to_string() };
                q.tip = Some(format!("{name}: {has} - {price} GOLD {each}"));
            }
            p.put(x + name_w, y, cols[0], LINE, has, DIM, None, Look::Text);
            // (Arrows by the arrow, their price for a sheaf: "3/20".)
            let price = if Cargo::QUIVER.contains(&icon) { format!("{price}/{ARROW_SHEAF}") } else { price.to_string() };
            p.put(x + name_w + cols[0], y, cols[1], LINE, price, DIM, None, Look::Text);
            let ox = x + name_w + cols[0] + cols[1];
            match end {
                Ok((n, less, more, field)) => stepper(p, ox, y, n, less, more, field),
                Err(progress) => p.put(ox, y, order, LINE, progress, INK, None, Look::Text),
            }
        };
        let mut ly = top;
        for &c in &sells {
            let g = c as usize;
            // (Arrows counted by the arrow, as everywhere: `Cargo::shown`.)
            let end = match deal {
                Some(d) => Err(format!("{}/{}", c.shown(d.sold[g]), c.shown(d.sold[g] + d.sell[g]))),
                None => Ok((c.shown(self.trade_draft.sell[g]), ArmyAct::Sell(g as u8, false), ArmyAct::Sell(g as u8, true), (0, g as u8))),
            };
            row(&mut p, sx, ly, sell_name, c, c.name(), c.shown(game.has(c)).to_string(), PRICE[g], end);
            ly += LINE;
        }
        let mut ry = top;
        // The seeds first, apart (the owner, 2026-11-21): a crop the town
        // cannot grow without them, once only - their names in gold, a line
        // under them.
        let seed = |r: &Rare| matches!(r, Rare::Seed(_));
        for &(k, r) in rares.iter().filter(|(_, r)| seed(r)) {
            let left = caravan.map_or(0, |cv| cv.rare.get(k).copied().unwrap_or(0));
            let end = match deal {
                Some(d) => Err(format!("{}/{}", d.got_rare[k], d.got_rare[k] + d.rare[k])),
                None => Ok((self.trade_draft.rare[k], ArmyAct::Rare(k as u8, false), ArmyAct::Rare(k as u8, true), (2, k as u8))),
            };
            row(&mut p, bx, ry, buy_name, r.icon(), r.name(), left.to_string(), asked(RARE_PRICE[k], dear), end);
            if let Some(name) = p.pieces.iter_mut().rev().find(|q| q.y == ry && q.x == bx) {
                name.colour = art::pal::ACCENT;
            }
            ry += LINE;
        }
        if rares.iter().any(|(_, r)| seed(r)) {
            ry += 2;
            p.put(bx, ry, buy_w, 2, String::new(), INK, None, Look::Rule);
            ry += 5;
        }
        for &(k, c) in &buys {
            let g = c as usize;
            let left = caravan.map_or(0, |cv| cv.wares[k]);
            let end = match deal {
                Some(d) => Err(format!("{}/{}", c.shown(d.got[g]), c.shown(d.got[g] + d.buy[g]))),
                None => Ok((c.shown(self.trade_draft.buy[g]), ArmyAct::Buy(g as u8, false), ArmyAct::Buy(g as u8, true), (1, g as u8))),
            };
            row(&mut p, bx, ry, buy_name, c, c.name(), c.shown(left).to_string(), asked(trader_price(g), dear), end);
            ry += LINE;
        }
        for &(k, r) in rares.iter().filter(|(_, r)| !seed(r)) {
            let left = caravan.map_or(0, |cv| cv.rare.get(k).copied().unwrap_or(0));
            let end = match deal {
                Some(d) => Err(format!("{}/{}", d.got_rare[k], d.got_rare[k] + d.rare[k])),
                None => Ok((self.trade_draft.rare[k], ArmyAct::Rare(k as u8, false), ArmyAct::Rare(k as u8, true), (2, k as u8))),
            };
            row(&mut p, bx, ry, buy_name, r.icon(), r.name(), left.to_string(), asked(RARE_PRICE[k], dear), end);
            ry += LINE;
        }
        if sells.is_empty() {
            p.put(sx, ly, sell_w, LINE, "NOTHING THE TRADER TAKES".to_string(), DIM, None, Look::Text);
            ly += LINE;
        }
        if buys.is_empty() && rares.is_empty() {
            p.put(bx, ry, buy_w, LINE, "NOTHING LEFT TO SELL".to_string(), DIM, None, Look::Text);
            ry += LINE;
        }
        let mut y = ly.max(ry);
        p.rule(&mut y);
        // What the deal comes to.
        match deal {
            Some(d) => {
                // (One line, the rest in its tip.)
                p.line(&mut y, format!("ON ACCOUNT {} GOLD", d.credit), INK);
                if let Some(q) = p.pieces.last_mut() {
                    q.w = p.w - 2 * PANEL_PAD;
                    q.tip = Some(format!("ON ACCOUNT {} GOLD - PAID OUT ONCE ALL IS HANDED OVER\nTHE DEAREST IS HANDED OVER FIRST, AS WHAT IS PAID AND BROUGHT COVERS IT", d.credit));
                }
            }
            None => {
                let (sell, buy, rare) = self.draft_lists();
                let (worth, cost) = crate::sim::trader::deal_worth(&sell, &buy, &rare, dear);
                let (line, colour) = match cost.cmp(&worth) {
                    std::cmp::Ordering::Greater => (format!("YOU PAY {} GOLD - NOW", cost - worth), if cost - worth > game.coin { WARN } else { art::pal::ACCENT }),
                    std::cmp::Ordering::Less => (format!("YOU GET {} GOLD - AS THE GOODS ARRIVE", worth - cost), GOOD),
                    _ => ("EVEN - NO GOLD CHANGES HANDS".to_string(), INK),
                };
                p.line(&mut y, format!("YOU SELL FOR {worth} - YOU BUY FOR {cost}"), DIM);
                p.line(&mut y, line, colour);
                let empty = worth == 0 && cost == 0;
                let can = !empty && cost.saturating_sub(worth) <= game.coin;
                y += 2;
                let (aw, cw) = (plank_w("ACCEPT"), plank_w("CLEAR"));
                p.put(PANEL_PAD, y, aw, PLANK_H, "ACCEPT".to_string(), INK, can.then_some(ArmyAct::Accept), if can { Look::Plank { chosen: false } } else { Look::Off });
                p.put(PANEL_PAD + aw + GAP, y, cw, PLANK_H, "CLEAR".to_string(), INK, (!empty).then_some(ArmyAct::Clear), if empty { Look::Off } else { Look::Plank { chosen: false } });
                // Done with the trade: the trader sent off (the owner, 2026-11-21).
                let off = "SEND THE TRADER OFF";
                let can_off = caravan.is_some_and(|c| c.camped() && !c.going && c.leaves > game.clock.tick);
                p.put(PANEL_PAD + aw + cw + 2 * GAP, y, plank_w(off), PLANK_H, off.to_string(), INK, can_off.then_some(ArmyAct::SendOff), if can_off { Look::Plank { chosen: false } } else { Look::Off });
                y += PLANK_H;
            }
        }
        p.h = y + PANEL_PAD - 3;
        (p.x, p.y) = on_screen((fw - p.w - 2, RIGHT_TOP), p.w, p.h, fw, fh);
        p.close = Some(Close::Trade);
        Some(p)
    }

    /// The draft deal as lists: what to sell, to buy, and of the rarer things.
    #[allow(clippy::type_complexity)]
    pub(super) fn draft_lists(&self) -> (Vec<(Cargo, u32)>, Vec<(Cargo, u32)>, Vec<(u8, u32)>) {
        let d = &self.trade_draft;
        let sell = TRADE_SELLS.iter().filter(|&&c| d.sell[c as usize] > 0).map(|&c| (c, d.sell[c as usize])).collect();
        let buy = TRADE_BUYS.iter().filter(|&&c| d.buy[c as usize] > 0).map(|&c| (c, d.buy[c as usize])).collect();
        let rare = (0..RARES.len()).filter(|&k| d.rare[k] > 0).map(|k| (k as u8, d.rare[k])).collect();
        (sell, buy, rare)
    }

    /// The most of a good or rarer thing the draft may hold: what the town
    /// has to sell, what the trader has left to sell (seed: one, if the town
    /// has none yet).
    fn draft_most(&self, kind: u8, idx: u8) -> u32 {
        let game = &self.game;
        let caravan = game.caravan.as_ref();
        match kind {
            0 => game.has(Cargo::ALL[idx as usize]),
            1 => TRADE_BUYS.iter().position(|&c| c as u8 == idx).and_then(|k| caravan.map(|cv| cv.wares[k])).unwrap_or(0),
            _ => match RARES[idx as usize] {
                Rare::Seed(crop) if game.seeds[crop as usize] => 0,
                _ => caravan.and_then(|cv| cv.rare.get(idx as usize).copied()).unwrap_or(0),
            },
        }
    }

    /// A figure of the draft set, typed or stepped: within what there is.
    pub(super) fn set_trade(&mut self, kind: u8, idx: u8, n: u32) {
        let n = n.min(self.draft_most(kind, idx));
        let slot = match kind {
            0 => &mut self.trade_draft.sell[idx as usize],
            1 => &mut self.trade_draft.buy[idx as usize],
            _ => &mut self.trade_draft.rare[idx as usize],
        };
        *slot = n;
    }

    /// What a click on the garrison panel or the order menu does.
    pub(super) fn army_act(&mut self, act: ArmyAct) {
        let most = GARRISON_SIZE as u8;
        let result = match act {
            // A company's size: HIRE_STEP, Shift two steps, Ctrl five, both all the way.
            ArmyAct::Less | ArmyAct::More => {
                let by = match self.mods {
                    (true, true) => most,
                    (true, false) => 5 * HIRE_STEP,
                    (false, true) => 2 * HIRE_STEP,
                    _ => HIRE_STEP,
                };
                self.hire_size = if act == ArmyAct::More { self.hire_size.saturating_add(by).min(most) } else { self.hire_size.saturating_sub(by).max(HIRE_STEP) };
                Ok(())
            }
            ArmyAct::Hire(g, arm) => self.game.apply(Command::Hire(g, self.hire_size, arm)).map(|()| {
                if let Some(kind) = self.game.buildings[g as usize].as_ref().map(|b| b.kind()).filter(|&k| matches!(k, Kind::Tower | Kind::Ballista)) {
                    self.say(if kind == Kind::Tower { "THE TOWER IS STAFFED - ITS CREW IS ON THE WAY" } else { "THE BALLISTA IS STAFFED - ITS CREW IS ON THE WAY" });
                } else if let Some((id, name)) = self.game.companies.last().map(|c| (c.id, c.name())) {
                    self.picked = vec![id];
                    self.say(&format!("{name} HIRED - THEY MEET AT THE RALLY POINT"));
                }
            }),
            ArmyAct::Disband(c) => self.ordered(c).into_iter().map(|c| self.game.apply(Command::Disband(c))).fold(Ok(()), Result::and).map(|()| {
                self.picked.clear();
                self.say("LET GO - THEY GO HOME AND ARE VILLAGERS AGAIN");
            }),
            ArmyAct::Share(g, to) => self.game.apply(Command::Plan(reshare(self.game.plan, g as usize, to))),
            ArmyAct::Preset(k) => self.game.apply(Command::Plan(PRESETS[k as usize].1)),
            ArmyAct::Roads(stone) => self.game.apply(Command::Roads(stone)),
            ArmyAct::Zone(planner, slider, percent) => self.game.apply(Command::Zone(planner, slider, percent)),
            ArmyAct::AutoBuild(planner, on) => self.game.apply(Command::AutoBuild(planner, on)),
            ArmyAct::Crew(tower, size) => self.game.apply(Command::Crew(tower, size)),
            ArmyAct::Pick(c) => {
                self.picked = if self.picked == [c] { Vec::new() } else { vec![c] };
                Ok(())
            }
            ArmyAct::Show(c) => {
                self.picked = vec![c];
                self.show_company(c);
                Ok(())
            }
            ArmyAct::Rally(g) => {
                self.tool = Tool::Rally(g);
                self.say("CLICK THE MAP WHERE ITS COMPANIES ARE TO MEET");
                Ok(())
            }
            ArmyAct::RallyClear(g) => self.game.apply(Command::Rally(g, None)),
            ArmyAct::Order(c, order) => self.ordered(c).into_iter().map(|c| self.game.apply(Command::Order(c, order))).fold(Ok(()), Result::and),
            ArmyAct::Sell(g, more) | ArmyAct::Buy(g, more) | ArmyAct::Rare(g, more) => {
                let kind = match act {
                    ArmyAct::Sell(..) => 0,
                    ArmyAct::Buy(..) => 1,
                    _ => 2,
                };
                // One, Shift ten, Ctrl a hundred, both all the way.
                let now = [&self.trade_draft.sell, &self.trade_draft.buy, &self.trade_draft.rare][kind as usize][g as usize];
                let to = match (self.step(1), more) {
                    (None, true) => u32::MAX,
                    (None, false) => 0,
                    (Some(by), true) => now.saturating_add(by),
                    (Some(by), false) => now.saturating_sub(by),
                };
                self.set_trade(kind, g, to);
                Ok(())
            }
            ArmyAct::Accept => {
                let (sell, buy, rare) = self.draft_lists();
                self.game.apply(Command::Deal(sell, buy, rare)).map(|()| {
                    self.trade_draft = TradeDraft::default();
                    self.say("THE DEAL IS STRUCK - THE HAULERS CARRY WHAT IS SOLD TO THE TRADER");
                })
            }
            ArmyAct::Clear => {
                self.trade_draft = TradeDraft::default();
                Ok(())
            }
            ArmyAct::SendOff => self.game.apply(Command::SendTraderOff).map(|()| {
                self.trade_draft = TradeDraft::default();
                self.say("THE TRADER PACKS UP AND LEAVES");
            }),
            ArmyAct::Type(kind, idx) => {
                self.typing = Some((kind, idx, String::new()));
                self.say("TYPE THE FIGURE - ENTER SETS IT, ESCAPE LEAVES IT");
                Ok(())
            }
            ArmyAct::Join(c) => {
                self.tool = if self.tool == Tool::Join(c) { Tool::None } else { Tool::Join(c) };
                self.say(if self.picked.len() > 1 { "CLICK A COMPANY: THESE ALL JOIN IT" } else { "CLICK ANOTHER COMPANY: ITS SOLDIERS JOIN THESE" });
                Ok(())
            }
        };
        if let Err(why) = result {
            self.say(why);
        }
    }

    /// The view taken to company `c`, as close as it goes (the ladder's
    /// first step): over the middle of its front line when it is formed up
    /// out of doors (where it stands or marches - stragglers make for it),
    /// else over its garrison.
    fn show_company(&mut self, c: u32) {
        let Some(c) = self.game.company(c) else { return };
        let at = match self.game.buildings.get(c.home as usize).and_then(|b| b.as_ref()) {
            _ if c.formed => c.anchor,
            Some(b) => (b.pose.x, b.pose.y),
            None => return,
        };
        (self.scale, self.cam.zoom) = view_ladder(self.pixel, self.finest)[0];
        (self.cam.x, self.cam.y) = at;
    }

    /// The company whose soldier, or whose flag, is under (wx, wy), if any.
    pub(super) fn company_at(&self, wx: f32, wy: f32) -> Option<u32> {
        let z = self.view().max(1.0);
        let reach = 4.0 * z;
        let near = |x: f32, y: f32| (x - wx).hypot(y - wy);
        let soldier = self.game.soldiers.iter().filter(|s| s.visible() && self.game.company(s.company).is_some()).map(|s| (near(s.x, s.y - 1.0), s.company)).filter(|&(d, _)| d < reach).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, c)) = soldier {
            return Some(c);
        }
        // A flag: its pole and its cloth, up and to the right of its foot.
        self.game.companies.iter().filter(|c| c.formed && c.out).find(|c| wx >= c.post.0 - 2.0 * z && wx <= c.post.0 + 5.0 * z && wy >= c.post.1 - 8.0 * z && wy <= c.post.1 + 2.0 * z).map(|c| c.id)
    }

    /// Where a company is now: the middle of its soldiers out of doors, else
    /// where it stands formed up, else its post.
    fn company_now(&self, id: u32) -> Option<(f32, f32)> {
        let c = self.game.company(id)?;
        let (mut sum, mut n) = ((0.0, 0.0), 0.0);
        for s in self.game.soldiers.iter().filter(|s| s.company == id && s.visible()) {
            (sum, n) = ((sum.0 + s.x, sum.1 + s.y), n + 1.0);
        }
        Some(if n > 0.0 { (sum.0 / n, sum.1 / n) } else if c.formed { c.anchor } else { c.post })
    }

    /// The picked companies to `at`, as they stand (the owner, 2026-11-26):
    /// each kept where it is from the middle of them all - one alone, to
    /// `at` itself; one whose own spot will not do (water, a wall's face),
    /// to `at`.
    pub(super) fn move_picked(&mut self, at: (f32, f32)) -> Result<(), &'static str> {
        let now: Vec<(u32, (f32, f32))> = self.picked.iter().filter_map(|&c| Some((c, self.company_now(c)?))).collect();
        let n = now.len().max(1) as f32;
        let mid = (now.iter().map(|p| p.1 .0).sum::<f32>() / n, now.iter().map(|p| p.1 .1).sum::<f32>() / n);
        let mut done = Ok(());
        for (c, (x, y)) in now {
            let own = (at.0 + x - mid.0, at.1 + y - mid.1);
            done = done.and(self.game.apply(Command::Move(c, own)).or_else(|_| self.game.apply(Command::Move(c, at))));
        }
        done
    }

    /// The picked companies drawn out along the line `from` - `to` (the
    /// owner, 2026-11-26): a place in it for every 5 px, shared out among
    /// them by their sizes, each taking the stretch nearest where it is now
    /// (so none crosses another), facing to the line's left. For each: the
    /// company, the middle of its stretch, the way it faces, how many
    /// across - and where each of its soldiers will stand.
    pub fn line_out(&self, from: (f32, f32), to: (f32, f32)) -> Vec<(u32, (f32, f32), (f32, f32), u8, Vec<(f32, f32)>)> {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let len = dx.hypot(dy).max(0.01);
        let (ux, uy) = (dx / len, dy / len);
        let mut along: Vec<(f32, u32, usize)> = self.picked.iter().filter_map(|&c| {
            let (x, y) = self.company_now(c)?;
            Some(((x - from.0) * ux + (y - from.1) * uy, c, self.game.company(c)?.members.len().max(1)))
        }).collect();
        along.sort_by(|a, b| a.0.total_cmp(&b.0));
        if along.is_empty() {
            return Vec::new();
        }
        // The places, each company's share of them (at least one), the
        // rounding made up by the largest remainders.
        let places = ((len / 5.0).round() as usize + 1).max(along.len());
        let total: usize = along.iter().map(|a| a.2).sum();
        let exact: Vec<f32> = along.iter().map(|a| places as f32 * a.2 as f32 / total as f32).collect();
        let mut share: Vec<usize> = exact.iter().map(|&e| (e.floor() as usize).max(1)).collect();
        let mut order: Vec<usize> = (0..share.len()).collect();
        order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())));
        for &k in order.iter().cycle().take(places * 2) {
            let sum: usize = share.iter().sum();
            if sum == places {
                break;
            }
            if sum < places {
                share[k] += 1;
            } else if share[k] > 1 {
                share[k] -= 1;
            }
        }
        let gap = if places > 1 { len / (places - 1) as f32 } else { 0.0 };
        let (fx, fy) = (uy, -ux);
        let mut first = 0;
        along
            .iter()
            .zip(share)
            .filter_map(|(&(_, id, _), n)| {
                let at = (first as f32 + (n as f32 - 1.0) / 2.0) * gap;
                first += n;
                let middle = (from.0 + ux * at, from.1 + uy * at);
                let rank = (n as u8).clamp(1, crate::sim::war::LINE_WIDEST);
                let c = self.game.company(id)?;
                let spots = (0..c.members.len()).map(|place| self.game.spot_in_line(middle, (fx, fy), (c.front.min(c.members.len()), c.members.len()), rank, place)).collect();
                Some((id, middle, (fx, fy), rank, spots))
            })
            .collect()
    }

    /// The picked companies' soldiers marked, each with a light point above.
    pub(super) fn draw_picked(&self, frame: &mut Frame) {
        for s in self.game.soldiers.iter().filter(|s| self.picked.contains(&s.company) && s.visible()) {
            let at = self.cam.to_frame(frame.w, frame.h, s.x, s.y);
            let up = if self.view() >= 4.0 { 3 } else { 7 };
            self.mark(frame, at, (0, -up), [250, 226, 120], 256);
            self.mark(frame, at, (-1, -up), [250, 226, 120], 120);
            self.mark(frame, at, (1, -up), [250, 226, 120], 120);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The garrison's panel shows the company's size as set, up to sixty,
    /// whatever the garrison has out already (the owner, 2026-11-24: it
    /// showed the room left, 49, while + raised a figure behind it to 60,
    /// so - took steps to show); + at sixty stays at sixty, and the first -
    /// is seen at once.
    #[test]
    fn the_hire_figure_is_what_is_set() {
        let mut s = Session::new(512, 3);
        s.game.autonomy = false;
        s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        let g = s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        s.game.buildings[g as usize].as_mut().unwrap().residents = 11;
        s.pinned = Some(g);
        let shown = |s: &Session| s.garrison_panel().unwrap().pieces.iter().find(|q| matches!(q.look, Look::Slot)).map(|q| q.text.clone()).unwrap();
        s.mods = (false, false);
        for _ in 0..20 {
            s.army_act(ArmyAct::More);
        }
        assert_eq!(shown(&s), GARRISON_SIZE.to_string(), "sixty, eleven out or not");
        s.army_act(ArmyAct::Less);
        assert_eq!(shown(&s), (GARRISON_SIZE as u8 - HIRE_STEP).to_string(), "the first - seen at once");
    }

    /// - and + step one, Shift ten, Ctrl a hundred, both all the way - no
    /// further than there is; a company's size five, ten, twenty-five, all.
    #[test]
    fn shift_and_ctrl_step_further() {
        let mut s = Session::new(64, 3);
        let c = s.game.world.size as f32 / 2.0;
        s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 }).unwrap();
        s.game.set_stock(Cargo::Tools, 500);
        let t = Cargo::Tools as u8;
        let mut step = |mods: (bool, bool), more: bool| {
            s.mods = mods;
            s.army_act(ArmyAct::Sell(t, more));
            s.trade_draft.sell[t as usize]
        };
        assert_eq!(step((false, false), true), 1);
        assert_eq!(step((false, true), true), 11);
        assert_eq!(step((true, false), true), 111);
        assert_eq!(step((true, true), true), 500, "all the town has");
        assert_eq!(step((false, true), false), 490);
        assert_eq!(step((true, true), false), 0);
        s.hire_size = HIRE_STEP;
        for (mods, size) in [((false, false), 10u32), ((false, true), 20), ((true, false), 45), ((true, true), GARRISON_SIZE)] {
            s.mods = mods;
            s.army_act(ArmyAct::More);
            assert_eq!(s.hire_size as u32, size.min(GARRISON_SIZE), "{mods:?}");
        }
        s.mods = (true, true);
        s.army_act(ArmyAct::Less);
        assert_eq!(s.hire_size, HIRE_STEP, "down to the least");
    }

    /// The eye at the end of a company's row in its garrison's panel picks
    /// it out and takes the view to it, as close as it goes: over its front
    /// line out of doors (just hired, where it meets), over its garrison
    /// when it is at home.
    #[test]
    fn a_companys_eye_shows_it() {
        let mut game = Game::with_world(crate::world::World::blank(1024), 7);
        (game.autonomy, game.camping) = (false, false);
        let pose = |kind, x, y| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        game.place_built(pose(Kind::TownHall, 300.0, 512.0)).unwrap();
        let g = game.place_built(pose(Kind::Garrison, 600.0, 512.0)).unwrap();
        game.coin = 2_000;
        game.apply(Command::Rally(g, Some((800.0, 512.0)))).unwrap();
        let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 8 });
        s.army_act(ArmyAct::Hire(g, crate::sim::war::Arm::Bow));
        let c = s.game.companies[0].id;
        s.pinned = Some(g);
        // The eye clicked where the panel draws it.
        let eye = |s: &mut Session| {
            let p = s.garrison_panel().unwrap();
            let q = p.pieces.iter().find(|q| q.act == Some(ArmyAct::Show(c))).expect("an eye on the company's row");
            let act = p.hit(p.x + q.x + q.w / 2, p.y + q.y + q.h / 2).unwrap();
            (s.picked, s.cam.zoom) = (Vec::new(), 8);
            s.army_act(act);
            assert_eq!(s.picked, vec![c], "picked out");
            assert_eq!((s.scale, s.cam.zoom), view_ladder(s.pixel, s.finest)[0], "as close as it goes");
            (s.cam.x, s.cam.y)
        };
        assert_eq!(eye(&mut s), (800.0, 512.0), "out: over its front line, at the rally point");
        s.game.companies[0].formed = false;
        assert_eq!(eye(&mut s), (600.0, 512.0), "at home: over its garrison");
    }

    /// A tower's panel has a slider for its crew: pressed two fifths along,
    /// a crew of four (the owner, 2026-11-26).
    #[test]
    fn a_towers_crew_slider_sets_its_crew() {
        let mut game = Game::with_world(crate::world::World::blank(1024), 7);
        (game.autonomy, game.camping) = (false, false);
        let pose = |kind, x, y| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        game.place_built(pose(Kind::TownHall, 300.0, 512.0)).unwrap();
        let t = game.place_built(pose(Kind::Tower, 600.0, 512.0)).unwrap();
        let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 8 });
        s.pinned = Some(t);
        let p = s.garrison_panel().unwrap();
        let q = p.pieces.iter().find(|q| matches!(q.act, Some(ArmyAct::Crew(..)))).expect("a crew slider");
        let act = p.hit(p.x + q.x + (q.w - 1) * 2 / 5, p.y + q.y + q.h / 2).unwrap();
        assert_eq!(act, ArmyAct::Crew(t, 4));
        s.army_act(act);
        assert_eq!(s.game.companies.iter().find(|c| c.home == t).map(|c| c.size), Some(4), "a crew of four raised");
    }
}
