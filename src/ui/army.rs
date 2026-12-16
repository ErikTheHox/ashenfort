//! The army's side of the interface: a garrison's panel, where companies
//! are hired, and the order menu of a company picked out on the map - both
//! oak-framed parchment with plank buttons, like the cards.

use super::*;
use crate::sim::building::ZONE_NAMES;
use crate::sim::plan::{reshare, GROUP_LIST, GROUP_NAMES, PRESETS};
use crate::sim::war::{arms_of, is_garrison, kit, raises, Arm, Company};

/// What a click on a garrison's panel or a company's order menu does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ArmyAct {
    /// The size of the company to hire, down or up a step, on the panel of
    /// the garrison (or the town hall) given.
    Less(u16),
    More(u16),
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
    /// The way a company is sent on made a round (`Command::Patrol`).
    Patrol(u32),
    /// The next right click a FALL BACK (`Session::fall_back_picked`).
    FallBack,
    /// A tower's own crew let go.
    Disband(u32),
    /// The town plan: a group's share set (group, percent), or a ready-made plan.
    Share(u8, u8),
    Preset(u8),
    /// A paving yard's stone a day for stone roads set (`Command::Roads`):
    /// the yard, the stone.
    Roads(u16, u8),
    /// A planner's slider set (`Command::Zone`): the building, which
    /// slider, the percent.
    Zone(u16, u8, u8),
    /// A planner's "auto build" box ticked or not.
    AutoBuild(u16, bool),
    /// A tower's crew slider set (`Command::Crew`): the tower, how many.
    Crew(u16, u8),
    /// A building's card's tab pressed on its panel (`Session::tabs`).
    Tab(u16),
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
    /// A figure in an iron-rimmed recess.
    Slot,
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
    /// The settings' gear (a tower's training) with a figure beside it.
    Gear,
    /// A tower's kills a day, the last seven, and over the past year: a
    /// skull by a workplace's chart of its goods (`card::draw_days`).
    Days([u32; 7], u32),
    /// A ballista's or cannon tower's ammunition - its good's icon and the
    /// text (in store/most) - and its reload as a ring at the right, wound
    /// or loaded so far (0..=1), as a workshop's batch on its card (the
    /// owner, 2026-11-30).
    Reload(Cargo, f32),
}

/// A `Look::Reload` row's height: the card's ring's.
const RELOAD_H: i32 = 22;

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

    /// An order menu finished with its foot under `y`: as wide as its
    /// widest row, closed by the X of a picked company.
    fn fitted(mut self, y: i32) -> ArmyPanel {
        self.w = self.w.max(self.pieces.iter().map(|q| q.x + q.w).max().unwrap_or(0) + PANEL_PAD);
        self.h = y + PANEL_PAD - GAP;
        self.close = Some(Close::Picked);
        self
    }

    /// The words for the piece under (mx, my), if it has any.
    pub fn tip_at(&self, mx: i32, my: i32) -> Option<String> {
        let (u, v) = (mx - self.x, my - self.y);
        let p = self.pieces.iter().find(|p| (p.tip.is_some() || matches!(p.look, Look::Days(..))) && (p.x..p.x + p.w).contains(&u) && (p.y..p.y + p.h).contains(&v))?;
        match p.look {
            Look::Days(days, year) => Some(super::card::days_tip("KILLED", u - p.x, &days, year)),
            _ => p.tip.clone(),
        }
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
            (Some(ArmyAct::Roads(y, _)), Look::Slider(_)) => Some(ArmyAct::Roads(y, ((u - p.x) * ROAD_BUDGET_MAX as i32 / (p.w - 1).max(1)).clamp(0, ROAD_BUDGET_MAX as i32) as u8)),
            (act, _) => act,
        })
    }

    /// Drawn, with what is under the mouse lit.
    pub fn draw(&self, frame: &mut Frame, over: Option<ArmyAct>, mouse: (i32, i32)) {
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
                Look::Gear => {
                    art::side_icon(frame, 4, x, y, art::TOP_ICON);
                    text(frame, x + art::TOP_ICON + 2, y, &p.text, p.colour);
                }
                Look::Days(days, year) => {
                    art::pic_large(frame, art::Pic::Skull, x, y + 1);
                    super::card::draw_days(frame, x, y, p.w, &days, year, mouse);
                }
                Look::Reload(c, loaded) => {
                    art::slot_box(frame, x, y, p.w, p.h, art::Tone::Plain);
                    art::goods_icon(frame, c as usize, x + 3, y + (p.h - art::ICON) / 2);
                    text(frame, x + 3 + art::ICON + 3, y + (p.h - CHAR_H) / 2, &p.text, p.colour);
                    let r = p.h / 2 - 1;
                    let (rx, ry) = (x + p.w - r - 2, y + p.h / 2);
                    art::ring(frame, rx, ry, r, loaded, art::pal::TRIM_LIGHT);
                    let pct = format!("{}", (loaded * 100.0) as u32);
                    text(frame, rx - text_width(&pct) / 2, ry - CHAR_H / 2, &pct, art::pal::TEXT);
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

/// The orders in a company's order menu, in a row.
const ORDERS: [Order; 3] = [Order::Hold, Order::Guard, Order::Attack];

/// The order menu's width before its pieces: its row of orders, each
/// as wide as its word.
fn orders_w() -> i32 {
    ORDERS.iter().map(|o| plank_w(o.name())).sum::<i32>() + 2 * GAP + 2 * PANEL_PAD
}

/// How far trained, and what it is worth: "TRAINED 40% - +20% DAMAGE AND
/// DEFENCE" (`Game::training`).
fn training_line(trained: Option<(f32, f32)>) -> Option<String> {
    trained.map(|(share, more)| format!("TRAINED {:.0}% - +{:.0}% DAMAGE AND DEFENCE", share * 100.0, more * 100.0))
}

/// How far from the middle one of a company's soldiers still counts as of
/// its body (`body`).
const BODY: f32 = 80.0;

/// The middle of the body of soldiers at `at`: of those within BODY of the
/// middle one (the median each way) - not of all of them, a few gone off
/// for a meal or arrows, or drilling at home, pulling it their way (the
/// owner, 2026-12-06: a company's strength bar hung far off it, over a wood,
/// toward the town). None for none.
fn body(at: &[(f32, f32)]) -> Option<(f32, f32)> {
    let mid = |f: fn(&(f32, f32)) -> f32| {
        let mut v: Vec<f32> = at.iter().map(f).collect();
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied()
    };
    let m = (mid(|p| p.0)?, mid(|p| p.1)?);
    let near: Vec<&(f32, f32)> = at.iter().filter(|p| (p.0 - m.0).hypot(p.1 - m.1) <= BODY).collect();
    let n = near.len() as f32;
    Some(if near.is_empty() { m } else { (near.iter().map(|p| p.0).sum::<f32>() / n, near.iter().map(|p| p.1).sum::<f32>() / n) })
}

impl Session {
    /// The panel of the garrison whose card is pinned, at the top left: a
    /// new company's size, `-` `+` and `HIRE`; what each recruit takes, and
    /// how much of it is in store; the companies raised there (a click picks
    /// one out); its rally point; a war stable's troop.

    /// A building's tabs under its name on its own panel, the panel's
    /// pressed in (as on its card: `Row::Tabs`) - the hall's second, its
    /// ARMY, a panel too.
    fn tab_planks(&self, p: &mut ArmyPanel, y: &mut i32, i: u16) {
        if let Some([panel, card]) = self.tabs(i) {
            let (w0, w1) = (super::card::tab_w(panel), super::card::tab_w(card));
            let second = self.on_card(i);
            let turn = |chosen: bool| (!chosen).then_some(ArmyAct::Tab(i));
            p.put(PANEL_PAD, *y, w0, PLANK_H, panel.to_string(), INK, turn(!second), Look::Plank { chosen: !second });
            p.put(PANEL_PAD + w0 + 2, *y, w1, PLANK_H, card.to_string(), INK, turn(second), Look::Plank { chosen: second });
            *y += PLANK_H + GAP;
        }
    }

    pub(super) fn garrison_panel(&self) -> Option<ArmyPanel> {
        let game = &self.game;
        let g = [self.pinned, self.held].into_iter().flatten().filter(|i| self.store_tab.contains(i) == (game.hall == Some(*i))).find(|&i| game.buildings.get(i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.built && raises(b.kind())))?;
        let b = game.buildings.get(g as usize)?.as_ref()?;
        let mut p = ArmyPanel::new(GARRISON_W);
        let inner = p.inner();
        let mut y = PANEL_PAD;
        // A tower, a ballista or a cannon tower: staffed with its own crew,
        // or let go. Pictures and figures, their words in tips (the owner,
        // 2026-11-30): its crew, what it shoots, its training; then its
        // kills a day as a workplace's goods.
        if matches!(b.kind(), Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar) {
            let tower = b.kind() == Kind::Tower;
            p.line(&mut y, b.kind().name().to_string(), INK);
            self.tab_planks(&mut p, &mut y, g);
            let (most, without) = match b.kind() {
                Kind::Tower => (TOWER_ARCHERS, "OPEN PLACES: THOSE HIDING IN IT, THEN THE GUARDS\nNO CREW: BOWMEN POSTED BY IT TAKE THEM ALL"),
                Kind::CannonTower => (CANNON_CREW, "WITHOUT A CREW: FOUR OF A COMPANY POSTED BY IT"),
                Kind::MageTower => (MAGE_CREW, "WITHOUT A MAGE OF ITS OWN IT CASTS NOTHING"),
                Kind::ThunderMortar => (MORTAR_CREW, "WITHOUT A CREW: SIX OF A COMPANY POSTED BY IT"),
                _ => (BALLISTA_CREW, "WITHOUT A CREW: TWO OF A COMPANY POSTED BY IT"),
            };
            let mut x = PANEL_PAD;
            x += p.figure(x, y, format!("{}/{most}", b.residents), INK, Look::Pic(art::Pic::People), format!("ITS OWN CREW: {} OF {most}\n{without}", b.residents)) + 2 * CHAR_W;
            if tower {
                let arrows = Cargo::QUIVER.iter().map(|&c| b.goods[c as usize]).sum::<u32>() * ARROW_SHEAF;
                for (c, n) in [(Cargo::Bows, b.goods[Cargo::Bows as usize]), (Cargo::Arrows, arrows)] {
                    x += p.figure(x, y, n.to_string(), INK, Look::Small(c), format!("{n} {} IN ITS STORE", c.name())) + 2 * CHAR_W;
                }
                // (Its training, a year staffed to the full: the owner, 2026-11-30.)
                let more = game.tower_drill(g);
                p.figure(x, y, format!("{:.0}%", more / TRAIN_MOST * 100.0), INK, Look::Gear, format!("TRAINED {:.0}% - +{:.0}% DAMAGE\nEACH OF ITS CREW HOLDS A TENTH OF IT, AND TAKES IT WHEN LET GO", more / TRAIN_MOST * 100.0, more * 100.0));
                y += LINE;
            } else {
                y += LINE;
                let cannon = b.kind() == Kind::CannonTower;
                let mage = b.kind() == Kind::MageTower;
                let mortar = b.kind() == Kind::ThunderMortar;
                // Its ammunition, and its reload as a ring, as a workshop's
                // batch on its card (the owner, 2026-11-30): wound (a
                // ballista) or loaded (a cannon) a step a tick for each of
                // its crew (`Building::winding`, down to 0). (A mage
                // tower's rune stones, and its mage gathering the next bolt.)
                let (cargo, most, full, name) = if mage {
                    (Cargo::RuneStones, MAGE_STONES, MAGE_RELOAD, "RUNE STONES")
                } else if mortar {
                    (Cargo::ThunderShells, MORTAR_SHELLS, MORTAR_RELOAD, "THUNDER SHELLS")
                } else if cannon {
                    (Cargo::FireShells, CANNON_SHELLS, CANNON_RELOAD, "FIRE SHELLS")
                } else {
                    (Cargo::Bolts, BALLISTA_BOLTS, BOLT_RELOAD, "BOLTS")
                };
                let full = full as f32 * if mage { MAGE_CREW } else if mortar { MORTAR_CREW } else if cannon { CANNON_CREW } else { BALLISTA_CREW } as f32;
                let loaded = (1.0 - b.winding as f32 / full).clamp(0.0, 1.0);
                let have = b.goods[cargo as usize];
                p.put(PANEL_PAD, y, inner, RELOAD_H, format!("{have}/{most}"), if have == 0 { WARN } else { INK }, None, Look::Reload(cargo, loaded));
                if let Some(q) = p.pieces.last_mut() {
                    let state = if loaded >= 1.0 { "READY".to_string() } else { format!("{} {:.0}%", if mage { "GATHERING" } else if cannon || mortar { "LOADING" } else { "WINDING" }, loaded * 100.0) };
                    // (A rune stone is good for MAGE_BOLTS bolts: those left
                    // in the one in hand.)
                    let bolts = if mage { format!(" - {} BOLTS LEFT IN THE ONE IN HAND", b.charge) } else { String::new() };
                    q.tip = Some(format!("{have} {name} OF {most} IN ITS STORE{bolts} - {state}"));
                }
                y += RELOAD_H + GAP;
            }
            let days = super::card::week_and_today(&b.kills_days, game.clock.day(), b.kills_today);
            p.put(PANEL_PAD, y, inner, super::card::DAYS_H, String::new(), INK, None, Look::Days(days, b.kills_days.iter().sum()));
            y += super::card::DAYS_H + GAP;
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
                    None => p.planks(&mut y, &[(match b.kind() { Kind::CannonTower => "STAFF CANNON TOWER", Kind::MageTower => "STAFF MAGE TOWER", Kind::ThunderMortar => "STAFF THUNDER MORTAR", _ => "STAFF BALLISTA" }.to_string(), 0, ArmyAct::Hire(g, Arm::Bow), false)]),
                }
            }
            p.h = y + PANEL_PAD - GAP;
                return Some(p);
        }
        let title = b.kind().name().to_string();
        p.line(&mut y, title, INK);
        self.tab_planks(&mut p, &mut y, g);
        // (No limit to how many it raises since 2026-11-24, the owner's: a
        // company up to GARRISON_SIZE, however many are out already.)
        p.figure(PANEL_PAD, y, b.residents.to_string(), DIM, Look::Pic(art::Pic::People), format!("{} SOLDIERS BELONG TO IT", b.residents));
        y += LINE;
        // Its training ground, and how far its soldiers are trained (the
        // owner, 2026-11-27).
        let ground = game.ground_of.get(g as usize).is_some_and(|&t| t != crate::sim::building::NONE);
        p.line(&mut y, if ground { "DRILLS AT A TRAINING GROUND BY DAY".to_string() } else { format!("NO TRAINING GROUND WITHIN A {TRAIN_WALK_SECS:.0} SECOND WALK") }, if ground { DIM } else { WARN });
        if let Some(line) = training_line(game.training(|s| s.garrison == g)) {
            p.line(&mut y, line, DIM);
        }
        p.rule(&mut y);
        // Hire: - [10] +, then a row for each arm it raises, as a smith's
        // recipe with its HIRE - swordsmen, bowmen and militia at a garrison
        // (one for all three, the owner's: since 2026-11-26 and 2026-11-30).
        // (The militia at the town hall since 2026-12-04, and bowmen since
        // 2026-12-07, from the town's stores.)
        let has = |c: Cargo| if b.kind() == Kind::TownHall { game.count(c) } else { game.kit_to_hand(c, g) };
        p.line(&mut y, "HIRE A COMPANY".to_string(), INK);
        y += 2;
        let size = self.hire_size;
        let (small, slot) = (24, 34);
        p.put(PANEL_PAD, y, small, PLANK_H, "-".to_string(), INK, Some(ArmyAct::Less(g)), Look::Plank { chosen: false });
        p.put(PANEL_PAD + small + GAP, y, slot, PLANK_H, size.to_string(), INK, None, Look::Slot);
        p.put(PANEL_PAD + small + slot + 2 * GAP, y, small, PLANK_H, "+".to_string(), INK, Some(ArmyAct::More(g)), Look::Plank { chosen: false });
        y += PLANK_H + 4;
        // Each troop as a smith's recipe (the owner, 2026-11-26: "have
        // paths for the soldiers like smiths, show all possible versions"):
        // what each recruit takes, with what is in store - red short of the
        // company being hired - > the troop, and its HIRE.
        p.line(&mut y, "EACH RECRUIT TAKES, IN STORE:".to_string(), DIM);
        let hire = plank_w("HIRE") + 16;
        let row_h = art::ICON.max(PLANK_H);
        for &arm in arms_of(b) {
            let mut x = PANEL_PAD;
            let mut takes: Vec<(Cargo, u32)> = kit(arm).iter().map(|&(c, _)| (c, has(c))).collect();
            // (The hall's bowmen fill their quivers from the town's stores.)
            if arm.quiver() > 0 {
                let arrows = |c: Cargo| if b.kind() == Kind::TownHall { has(c) } else { b.goods[c as usize] };
                takes.push((Cargo::Arrows, Cargo::QUIVER.iter().map(|&c| arrows(c)).sum::<u32>() * ARROW_SHEAF));
            }
            // (A row too long for the panel - a raider's, with a horse -
            // goes on below its HIRE, indented.)
            let (top, room) = (y, PANEL_PAD + inner - hire - GAP);
            let mut at = y + (row_h - art::ICON) / 2;
            let mut wrap = |x: &mut i32, y: &mut i32, at: &mut i32, w: i32| {
                if *x + w > room {
                    *y += row_h + 2;
                    (*x, *at) = (PANEL_PAD + 12, *y + (row_h - art::ICON) / 2);
                }
            };
            for (c, have) in takes {
                let short = have < size as u32 * if c == Cargo::Arrows { arm.quiver() } else { 1 };
                let figure = have.to_string();
                let w = art::ICON + 2 + text_width(&figure) + 8;
                wrap(&mut x, &mut y, &mut at, w);
                p.put(x, at, w, art::ICON, figure, if short { WARN } else { INK }, None, Look::Icon(c));
                x += w;
            }
            // A raider's horse: those waiting at the garrison, and the
            // horse farms' beyond their breeding pair, to be led here.
            if arm.mounted() {
                let spare: u32 = game.buildings.iter().flatten().filter(|s| s.built && s.kind() == Kind::Stable).map(|s| s.horses.saturating_sub(crate::config::STABLE_KEEPS) as u32).sum();
                let have = b.horses as u32 + spare;
                let figure = have.to_string();
                let w = art::TOP_ICON + 2 + text_width(&figure) + 8;
                wrap(&mut x, &mut y, &mut at, w);
                p.put(x, y + (row_h - LINE) / 2, w, LINE, figure, if have < size as u32 { WARN } else { INK }, None, Look::Pic(art::Pic::Horse));
                if let Some(q) = p.pieces.last_mut() {
                    q.tip = Some(format!("{have} HORSES FOR RAIDERS: AT THE GARRISON OR SPARE AT HORSE FARMS"));
                }
                x += w;
            }
            let name = format!("> {}", arm.name());
            wrap(&mut x, &mut y, &mut at, text_width(&name));
            p.put(x, y + (row_h - CHAR_H) / 2, text_width(&name), CHAR_H, name, INK, None, Look::Text);
            p.put(PANEL_PAD + inner - hire, top + (row_h - PLANK_H) / 2, hire, PLANK_H, "HIRE".to_string(), INK, Some(ArmyAct::Hire(g, arm)), Look::Plank { chosen: false });
            y += row_h + 2;
        }
        p.figure(PANEL_PAD, y, game.reserves().to_string(), DIM, Look::Pic(art::Pic::NoWork), format!("{} WITHOUT WORK, TO HIRE FROM", game.reserves()));
        y += LINE;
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
        p.close = Some(if Some(g) == self.held { Close::HeldPanel } else { Close::PinnedPanel });
        Some(p)
    }

    /// The picked company's order menu: its name, its figures as pictures,
    /// what its soldiers carry, and the orders - the one it is under
    /// pressed in. No lines of words (the owner, 2026-11-30: "minimal");
    /// the buttons only as wide as their words.
    pub(super) fn order_menu(&self) -> Option<ArmyPanel> {
        if self.picked.len() > 1 {
            return self.group_menu();
        }
        let c = self.game.company(*self.picked.first()?)?;
        let mut p = ArmyPanel::new(orders_w());
        let mut y = PANEL_PAD;
        p.line(&mut y, c.name(), INK);
        // Its figures as pictures on one line, the words in their tips
        // (2026-11-28; a line of words each before): its soldiers of its
        // size, and its reach below.
        let (mut x, fy) = (PANEL_PAD, y);
        y += LINE;
        let hiring = if c.short() { " - HIRING" } else { "" };
        x += p.figure(x, fy, format!("{}/{}", c.members.len(), c.size), if c.short() { WARN } else { DIM }, Look::Pic(art::Pic::People), format!("{} OF {} SOLDIERS{hiring}", c.members.len(), c.size)) + 2 * CHAR_W;
        // Its reach, in the colours of its rings on the map (the owner,
        // 2026-11-24: "all the information"): how far its bowmen shoot,
        // and the ground it goes out over against the dead.
        if let Some(reach) = self.game.company_reach(c.id) {
            let bowmen = self.game.soldiers.iter().any(|s| s.company == c.id && s.arm.bow());
            match reach.shoots {
                Some((_, r)) => Some(r),
                None if bowmen => Some(BOW_RANGE),
                None => None,
            }
            .map(|r| x += p.figure(x, fy, format!("{r:.0}"), super::SHOOT_RING, Look::Small(Cargo::Bows), format!("SHOOTS {r:.0} PX - THE RED RING")) + 2 * CHAR_W);
            let (engages, tip) = match reach.engages {
                Some((_, r)) if c.formed && c.out => (format!("{r:.0}"), format!("ENGAGES {r:.0} PX ROUND ITS POST - THE GOLD RING")),
                Some((_, r)) => (format!("{r:.0}"), format!("ENGAGES {r:.0} PX ROUND ITS GARRISON - THE GOLD RING")),
                None if reach.anywhere => ("ALL".to_string(), "ENGAGES ANYWHERE".to_string()),
                None => ("0".to_string(), "ENGAGES ONLY WHAT COMES IN REACH".to_string()),
            };
            p.figure(x, fy, engages, super::ENGAGE_RING, Look::Small(Cargo::Swords), tip);
        }
        // How its soldiers are (the owner, 2026-12-03: a summary for the
        // company): those with ale, their training, and any gone hungry.
        let men: Vec<_> = self.game.soldiers.iter().filter(|s| c.members.contains(&s.id)).collect();
        if !men.is_empty() {
            let (of, day) = (men.len(), self.game.clock.day());
            let ale = men.iter().filter(|s| s.had_ale(day)).count();
            let drill = men.iter().map(|s| s.drill()).sum::<f32>() / of as f32 * 100.0;
            let hungry = men.iter().filter(|s| s.hunger > 0).count();
            let (mut x, fy) = (PANEL_PAD, y);
            y += LINE;
            let tip = format!("{ale} OF {of} HAD ALE IN THE PAST {ALE_DAYS} DAYS - THEY HIT {:.0}% HARDER, THEIR ARROWS FLY FASTER", TAVERN_FIGHT * 100.0);
            x += p.figure(x, fy, format!("{ale}/{of}"), if ale > 0 { GOOD } else { DIM }, Look::Small(Cargo::Ale), tip) + 2 * CHAR_W;
            x += p.figure(x, fy, format!("+{drill:.0}%"), if drill >= 1.0 { GOOD } else { DIM }, Look::Small(Cargo::Shields), format!("TRAINING: THEY HIT {drill:.0}% HARDER, AND STAND AS MUCH MORE")) + 2 * CHAR_W;
            if hungry > 0 {
                p.figure(x, fy, hungry.to_string(), WARN, Look::Small(Cargo::Bread), format!("{hungry} HUNGRY"));
            }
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
            add(Cargo::HorseArmour, s.barding as u32);
            add(Cargo::Arrows, s.iron_arrows as u32);
            add(Cargo::WoodArrows, s.arrows.saturating_sub(s.iron_arrows) as u32);
        }
        if !gear.is_empty() {
            y += 2;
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
        let orders = ORDERS.map(|o| (o.name().to_string(), 0, ArmyAct::Order(c.id, o), under(o)));
        p.planks(&mut y, &orders);
        // (Moved with the right button: a click, or a line drawn out.)
        p.planks(&mut y, &[("JOIN".to_string(), 0, ArmyAct::Join(c.id), self.tool == Tool::Join(c.id)), ("DISBAND".to_string(), 0, ArmyAct::Disband(c.id), false)]);
        p.planks(&mut y, &[("PATROL".to_string(), 0, ArmyAct::Patrol(c.id), c.patrol), ("FALL BACK".to_string(), 0, ArmyAct::FallBack, self.fall_armed)]);
        Some(p.fitted(y))
    }

    /// The order menu with several companies picked (the owner,
    /// 2026-11-26): how many and how many soldiers between them, and the
    /// orders, for all of them - an order pressed in when all are under it.
    fn group_menu(&self) -> Option<ArmyPanel> {
        let picked: Vec<&crate::sim::war::Company> = self.picked.iter().filter_map(|&c| self.game.company(c)).collect();
        let lead = picked.first()?.id;
        let mut p = ArmyPanel::new(orders_w());
        let mut y = PANEL_PAD;
        p.line(&mut y, format!("{} COMPANIES", picked.len()), INK);
        p.line(&mut y, format!("{} SOLDIERS", picked.iter().map(|c| c.members.len()).sum::<usize>()), DIM);
        y += 3;
        let under = |o: Order| picked.iter().all(|c| c.formed && c.out && c.order == o);
        let orders = ORDERS.map(|o| (o.name().to_string(), 0, ArmyAct::Order(lead, o), under(o)));
        p.planks(&mut y, &orders);
        p.planks(&mut y, &[("JOIN".to_string(), 0, ArmyAct::Join(lead), self.tool == Tool::Join(lead)), ("DISBAND".to_string(), 0, ArmyAct::Disband(lead), false)]);
        p.planks(&mut y, &[("PATROL".to_string(), 0, ArmyAct::Patrol(lead), picked.iter().all(|c| c.patrol)), ("FALL BACK".to_string(), 0, ArmyAct::FallBack, self.fall_armed)]);
        Some(p.fitted(y))
    }

    /// The companies an order for `c` goes to: all those picked, if it is
    /// one of them; else `c` alone.
    fn ordered(&self, c: u32) -> Vec<u32> {
        if self.picked.contains(&c) { self.picked.clone() } else { vec![c] }
    }

    /// The picked company's order menu just above the minimap's frame, its
    /// right edge flush with the frame's (the owner, 2026-11-30: "down right
    /// above the map area"), if it stands there (`laid_panels`).
    pub(super) fn corner_menu(&self, fw: i32, fh: i32) -> Option<ArmyPanel> {
        let (mut panels, corner) = self.laid_panels(fw, fh);
        corner.then(|| panels.pop()).flatten()
    }

    /// The garrison panel and the order menu as they stand on a `fw` x `fh`
    /// screen.
    pub(super) fn army_panels(&self, fw: i32, fh: i32) -> Vec<ArmyPanel> {
        self.laid_panels(fw, fh).0
    }

    /// The panels laid out, and whether the order menu - the last of them -
    /// stands above the minimap.
    fn laid_panels(&self, fw: i32, fh: i32) -> (Vec<ArmyPanel>, bool) {
        // Each stands left of the cards open at the right and of the panel
        // before it, under the wave timer (the owner, 2026-11-28: what was
        // clicked and its panel together) - not past the left-hand buttons,
        // nor over the minimap. A building's panel has an X and a pin of
        // its own, and closes apart from its card (2026-11-29).
        let (mx, my, mw, _) = self.minimap_rect(fw, fh);
        let mut edge = self.dock_edge(fw);
        let dock = |mut p: ArmyPanel, edge: &mut i32| {
            if RIGHT_TOP + p.h > my - 2 {
                *edge = (*edge).min(mx);
            }
            p.x = (*edge - 2 - p.w).max(super::beside_side_buttons());
            p.y = self.dock_y(p.x, p.w, p.h, fw, fh);
            *edge = p.x;
            p
        };
        let mut panels: Vec<ArmyPanel> = Vec::new();
        for p in [self.garrison_panel(), self.planner_panel(), self.paving_panel()].into_iter().flatten() {
            panels.push(dock(p, &mut edge));
        }
        if let Some(p) = self.plan_panel(fw, fh) {
            if self.plan_at.is_none() {
                edge = edge.min(p.x);
            }
            panels.push(p);
        }
        let Some(mut p) = self.order_menu() else { return (panels, false) };
        // The order menu just above the minimap's frame (drawn 4 pixels
        // round it: `draw_minimap`) - where there is room under the wave
        // timer (not at 320 x 180 UI pixels) and no panel open stands
        // there: one does not move aside for it, under the mouse (a
        // garrison's, its HIRE just clicked). Else among them, as before.
        (p.x, p.y) = (mx + mw + 4 - p.w, my - 4 - 2 - p.h);
        let over = |q: &ArmyPanel| q.x < p.x + p.w && q.x + q.w > p.x && q.y < p.y + p.h && q.y + q.h > p.y;
        let corner = p.y >= RIGHT_TOP && !panels.iter().any(over);
        panels.push(if corner { p } else { dock(p, &mut edge) });
        (panels, corner)
    }

    /// The top of a panel `w` x `h` at `x` among those at the right: level
    /// with the cards, under the wave timer - or, too tall to clear the
    /// build menu's tabs from there and left of the wave timer, as far up
    /// as it takes, to the top bar.
    fn dock_y(&self, x: i32, w: i32, h: i32, fw: i32, fh: i32) -> i32 {
        let tabs = self.bar(fw, fh).0.y;
        if x + w <= super::wave_plaque(fw).0 { RIGHT_TOP.min(tabs - 2 - h).max(TOP_BAR + 2) } else { RIGHT_TOP }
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
        // (A hall's site opens its site's card, not the plan.)
        let unpinned_shut = (self.pinned != game.hall && self.held != game.hall) || game.hall.is_some_and(|h| self.site(h)) || self.plan_shut || (self.pinned.is_some() && self.held.is_some());
        let army = game.hall.is_some_and(|h| self.store_tab.contains(&h));
        if game.hall.is_none() || ((unpinned_shut || army) && !self.kept(Close::Plan)) {
            return None;
        }
        let mut p = ArmyPanel::new(PLAN_W);
        let inner = p.inner();
        let mut y = PANEL_PAD;
        p.line(&mut y, "TOWN PLAN".to_string(), INK);
        if let Some(h) = game.hall.filter(|&h| [self.pinned, self.held].contains(&Some(h))) {
            self.tab_planks(&mut p, &mut y, h);
        }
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
        // (The stone roads' slider is the paving yards' since 2026-11-27:
        // `paving_panel`.)
        // (No build area: the hall plans none since 2026-11-27, the owner -
        // a town planner's are on its own panel, `planner_panel`.)
        Some(self.plan_placed(p, y, fw, fh))
    }

    /// The town plan, filled down to `y`, put where it goes: at the top
    /// left (beside the left-hand buttons), or under the town screen when
    /// it is open - or where it was dragged to.
    fn plan_placed(&self, mut p: ArmyPanel, y: i32, fw: i32, fh: i32) -> ArmyPanel {
        p.h = y + PANEL_PAD - GAP;
        // (Left of the hall's card, and of another building's panel open with it.)
        let taken: i32 = [self.pinned, self.held].into_iter().flatten().filter_map(|i| self.game.buildings.get(i as usize)?.as_ref()).map(|b| match b.kind() {
            k if b.built && is_garrison(k) => GARRISON_W + 2,
            Kind::TownPlanner | Kind::PavingYard => PLAN_W + 2,
            _ => 0,
        }).sum();
        let x = (self.dock_edge(fw) - taken - 2 - p.w).max(super::beside_side_buttons());
        (p.x, p.y) = on_screen(self.plan_at.unwrap_or((x, self.dock_y(x, p.w, p.h, fw, fh))), p.w, p.h, fw, fh);
        p.close = Some(Close::Plan);
        p
    }

    /// A town planner's sliders, on its own panel: how wide its build area is - the ring
    /// on the map, within which alone the villagers mark out buildings of
    /// their own - and how much of each kind of building is to go there.
    fn zone_rows(&self, p: &mut ArmyPanel, y: &mut i32, planner: u16) {
        let Some(b) = self.game.buildings.get(planner as usize).and_then(|b| b.as_ref()) else { return };
        let inner = p.inner();
        let label_w = text_width("BUILD AREA 100%") + CHAR_W;
        // (The zones by the build menu's tabs - homes, harvest, industry,
        // storage - their names in tips: since 2026-11-23; the food two
        // tabs since 2026-12-02.)
        const TABS: [usize; 4] = [0, 1, 4, 5];
        // Its "auto build" box (the owner, 2026-11-26): unticked, the
        // villagers found nothing of their own in its area. Ticked to begin with.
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
    /// A paving yard's panel, held or pinned (the owner, 2026-11-27: the
    /// town plan's ROADS slider till then): its stone a day for the stone
    /// roads, 0 to ROAD_BUDGET_MAX; then the town's, all its yards
    /// together, how much of it went today, and the free hands who pave.
    pub(super) fn paving_panel(&self) -> Option<ArmyPanel> {
        let game = &self.game;
        let yard = |i: &u16| game.buildings.get(*i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::PavingYard);
        let i = [self.pinned, self.held].into_iter().flatten().filter(|&i| !self.on_card(i)).find(yard)?;
        let b = game.buildings.get(i as usize)?.as_ref()?;
        let mut p = ArmyPanel::new(PLAN_W);
        let inner = p.inner();
        // (As the town plan had it.)
        let label_w = 7 * CHAR_W;
        let mut y = PANEL_PAD;
        p.line(&mut y, b.kind().name().to_string(), INK);
        self.tab_planks(&mut p, &mut y, i);
        if !b.built {
            p.line(&mut y, "TAKES HOLD ONCE BUILT".to_string(), DIM);
        }
        p.rule(&mut y);
        let stone = b.road_stone;
        p.figure(PANEL_PAD, y, stone.to_string(), INK, Look::Small(Cargo::Stone), format!("ROADS: {stone} STONE A DAY FOR STONE ROADS"));
        p.put(PANEL_PAD + label_w, y - 1, inner - label_w, LINE, String::new(), INK, Some(ArmyAct::Roads(i, stone)), Look::Slider((stone as u32 * 100 / ROAD_BUDGET_MAX as u32) as u8));
        y += LINE + 1;
        let roads = game.road_budget();
        let today = game.paved_today.min(roads);
        p.figure(PANEL_PAD + art::TOP_ICON + 2, y, format!("{today}/{roads}"), DIM, Look::Text, format!("ROAD STONE TODAY, ALL THE PAVING YARDS: {today} OF {roads}"));
        // (The free hands on the same line, at its right.)
        let free = game.free_hands().to_string();
        p.figure(PANEL_PAD + inner - art::TOP_ICON - 2 - text_width(&free), y, free.clone(), DIM, Look::Pic(art::Pic::NoWork), format!("FREE HANDS: {free}"));
        y += LINE;
        p.h = y + PANEL_PAD - GAP;
        p.close = Some(if Some(i) == self.held { Close::HeldPanel } else { Close::PinnedPanel });
        Some(p)
    }

    pub(super) fn planner_panel(&self) -> Option<ArmyPanel> {
        let planner = |i: &u16| self.game.buildings.get(*i as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.kind() == Kind::TownPlanner);
        let i = [self.pinned, self.held].into_iter().flatten().filter(|&i| !self.on_card(i)).find(planner)?;
        let b = self.game.buildings.get(i as usize)?.as_ref()?;
        let mut p = ArmyPanel::new(PLAN_W);
        let mut y = PANEL_PAD;
        p.line(&mut y, b.kind().name().to_string(), INK);
        self.tab_planks(&mut p, &mut y, i);
        if !b.built {
            p.line(&mut y, "TAKES HOLD ONCE BUILT".to_string(), DIM);
        }
        p.rule(&mut y);
        self.zone_rows(&mut p, &mut y, i);
        p.h = y + PANEL_PAD - GAP;
        p.close = Some(if Some(i) == self.held { Close::HeldPanel } else { Close::PinnedPanel });
        Some(p)
    }

    /// What a click on the garrison panel or the order menu does.
    pub(super) fn army_act(&mut self, act: ArmyAct) {
        let most = GARRISON_SIZE as u8;
        let result = match act {
            // A company's size: HIRE_STEP, Shift two steps, Ctrl five, both
            // all the way; at the town hall HALL_HIRE_STEPS (since 2026-12-07).
            ArmyAct::Less(g) | ArmyAct::More(g) => {
                let [plain, ctrl, shift] = if self.game.hall == Some(g) { HALL_HIRE_STEPS } else { [HIRE_STEP, 5 * HIRE_STEP, 2 * HIRE_STEP] };
                let by = match self.mods {
                    (true, true) => most,
                    (true, false) => ctrl,
                    (false, true) => shift,
                    _ => plain,
                };
                self.hire_size = if matches!(act, ArmyAct::More(_)) { self.hire_size.saturating_add(by).min(most) } else { self.hire_size.saturating_sub(by).max(plain) };
                Ok(())
            }
            ArmyAct::Hire(g, arm) => self.game.apply(Command::Hire(g, self.hire_size, arm)).map(|()| {
                if let Some(kind) = self.game.buildings[g as usize].as_ref().map(|b| b.kind()).filter(|&k| matches!(k, Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar)) {
                    self.say(match kind {
                        Kind::Tower => "THE TOWER IS STAFFED - ITS CREW IS ON THE WAY",
                        Kind::CannonTower => "THE CANNON TOWER IS STAFFED - ITS CREW IS ON THE WAY",
                        Kind::MageTower => "THE MAGE TOWER IS STAFFED - ITS MAGE IS ON THE WAY",
                        Kind::ThunderMortar => "THE THUNDER MORTAR IS STAFFED - ITS CREW IS ON THE WAY",
                        _ => "THE BALLISTA IS STAFFED - ITS CREW IS ON THE WAY",
                    });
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
            ArmyAct::Roads(yard, stone) => self.game.apply(Command::Roads(yard, stone)),
            ArmyAct::Zone(planner, slider, percent) => self.game.apply(Command::Zone(planner, slider, percent)),
            ArmyAct::AutoBuild(planner, on) => self.game.apply(Command::AutoBuild(planner, on)),
            ArmyAct::Crew(tower, size) => self.game.apply(Command::Crew(tower, size)),
            ArmyAct::Tab(i) => {
                self.turn_tab(i);
                Ok(())
            }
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
            ArmyAct::Order(c, order) => self.ordered(c).into_iter().map(|c| self.game.apply(Command::Order(c, order))).fold(Ok(()), Result::and).map(|()| self.game.hear_all(crate::sim::noise::Noise::Order)),
            ArmyAct::FallBack => {
                self.fall_armed = !self.fall_armed;
                if self.fall_armed {
                    self.say("RIGHT CLICK WHERE TO FALL BACK - OR ALT WITH THE RIGHT CLICK");
                }
                Ok(())
            }
            ArmyAct::Patrol(c) => self.ordered(c).into_iter().map(|c| self.game.apply(Command::Patrol(c))).fold(Ok(()), Result::and).map(|()| self.game.hear_all(crate::sim::noise::Noise::Order)),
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

    /// A group's key (`Key::Group`): the companies picked kept in it, with
    /// `keep`; else those in it picked - and picked already, the view to them.
    pub(super) fn group_key(&mut self, group: u8, keep: bool) {
        if keep {
            for (c, was) in self.game.companies.iter().map(|c| (c.id, c.group)).collect::<Vec<_>>() {
                let now = if self.picked.contains(&c) { group } else if was == group { 0 } else { was };
                let _ = self.game.apply(Command::Group(c, now));
            }
            return self.say(if self.picked.is_empty() { "GROUP EMPTIED" } else { "GROUP KEPT" });
        }
        let of: Vec<u32> = self.game.companies.iter().filter(|c| c.group == group).map(|c| c.id).collect();
        if of.is_empty() {
            self.say("NO COMPANY IN THAT GROUP - CTRL AND ITS KEY KEEPS THOSE PICKED");
        } else if self.picked == of {
            if let Some(at) = self.company_now(of[0]) {
                (self.cam.x, self.cam.y) = at;
            }
        } else {
            (self.picked, self.menu) = (of, None);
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

    /// Whether a tower or ballista is under the point: a click there is
    /// the building's, never its crew's, a posted company's or the villagers'
    /// on it (the owner, 2026-11-30).
    pub(super) fn tower_at(&self, wx: f32, wy: f32) -> bool {
        self.game.building_at(wx, wy).and_then(|i| self.game.buildings[i as usize].as_ref()).is_some_and(|b| matches!(b.kind(), Kind::Tower | Kind::Ballista | Kind::CannonTower | Kind::MageTower | Kind::ThunderMortar))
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

    /// The one of the dead under (wx, wy), if any: the nearest within a few
    /// screen pixels.
    pub(super) fn dead_at(&self, wx: f32, wy: f32) -> Option<u32> {
        let reach = 4.0 * self.view().max(1.0);
        self.game.dead_seen().map(|d| ((d.x - wx).hypot(d.y - wy), d.id)).filter(|&(r, _)| r < reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id)
    }

    /// The picked companies against the enemy army `dead` stands in (the
    /// owner, 2026-12-02): a right click on one of the dead.
    pub(super) fn target_picked(&mut self, dead: u32) -> Result<(), &'static str> {
        let picked = self.picked.clone();
        picked.into_iter().map(|c| self.game.apply(Command::Target(c, dead))).fold(Ok(()), Result::and)
    }

    /// Where a company is now: the middle of the body of its soldiers out
    /// of doors (`body`), else where it stands formed up, else its post.
    fn company_now(&self, id: u32) -> Option<(f32, f32)> {
        let c = self.game.company(id)?;
        let out: Vec<(f32, f32)> = self.game.soldiers.iter().filter(|s| s.company == id && s.visible()).map(|s| (s.x, s.y)).collect();
        Some(body(&out).unwrap_or(if c.formed { c.anchor } else { c.post }))
    }

    /// A bar over each company picked or in a fight (no tower's crew): how much of its full
    /// strength it has (`Game::company_strength`), green, gold, then red.
    pub(super) fn draw_strength(&self, frame: &mut Frame) {
        const WIDE: i32 = 16;
        for c in self.game.companies.iter().filter(|c| c.formed && !self.game.is_crew(c.id)) {
            let fights = || self.game.soldiers.iter().any(|s| s.company == c.id && s.fought < 100);
            if !self.picked.contains(&c.id) && !fights() {
                continue;
            }
            let (Some(part), Some((x, y))) = (self.game.company_strength(c.id), self.company_now(c.id)) else { continue };
            let at = self.cam.to_frame(frame.w, frame.h, x, y);
            let colour = if part > 0.66 { [96, 200, 80] } else if part > 0.33 { [240, 196, 70] } else { [214, 52, 40] };
            for dx in -1..=WIDE {
                for dy in -1..=2 {
                    let edge = dx < 0 || dx == WIDE || dy < 0 || dy == 2;
                    let full = !edge && (dx as f32) < part * WIDE as f32;
                    self.mark(frame, at, (dx - WIDE / 2, dy - 20), if full { colour } else { [30, 22, 18] }, 230);
                }
            }
        }
    }

    /// The picked companies to `at`, as they stand (the owner, 2026-11-26):
    /// each kept where it is from the middle of them all - one alone, to
    /// `at` itself; one whose own spot will not do (water, a wall's face),
    /// to `at`. Or, `then`, on there after where they are sent already.
    pub(super) fn move_picked(&mut self, at: (f32, f32), then: bool) -> Result<(), &'static str> {
        self.send_picked(at, if then { Command::Then } else { Command::Move })
    }

    /// The picked companies FALL BACK to `at`, as they stand (`Command::FallBack`).
    pub(super) fn fall_back_picked(&mut self, at: (f32, f32)) -> Result<(), &'static str> {
        self.send_picked(at, Command::FallBack)
    }

    fn send_picked(&mut self, at: (f32, f32), to: fn(u32, (f32, f32)) -> Command) -> Result<(), &'static str> {
        let now: Vec<(u32, (f32, f32))> = self.picked.iter().filter_map(|&c| Some((c, self.company_now(c)?))).collect();
        let n = now.len().max(1) as f32;
        let mid = (now.iter().map(|p| p.1 .0).sum::<f32>() / n, now.iter().map(|p| p.1 .1).sum::<f32>() / n);
        let mut done = Ok(());
        for (c, (x, y)) in now {
            let own = (at.0 + x - mid.0, at.1 + y - mid.1);
            done = done.and(self.game.apply(to(c, own)).or_else(|_| self.game.apply(to(c, at))));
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
    /// A company's place is its body's (the owner, 2026-12-06: its strength
    /// bar hung far off it): eight together and two 600 px off toward the
    /// town, the middle of the eight - not a fifth of the way to the two.
    #[test]
    fn a_companys_place_is_its_bodys() {
        let mut at: Vec<(f32, f32)> = (0..8).map(|k| (1000.0 + (k % 4) as f32 * 5.0, 500.0 + (k / 4) as f32 * 5.0)).collect();
        let whole = super::body(&at).unwrap();
        at.extend([(600.0, 950.0), (610.0, 960.0)]);
        assert_eq!(super::body(&at), Some(whole), "the two gone off count for nothing");
        assert!((whole.0 - 1007.5).abs() < 0.01 && (whole.1 - 502.5).abs() < 0.01, "{whole:?}");
        assert_eq!(super::body(&[]), None);
    }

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
            s.army_act(ArmyAct::More(g));
        }
        assert_eq!(shown(&s), GARRISON_SIZE.to_string(), "sixty, eleven out or not");
        s.army_act(ArmyAct::Less(g));
        assert_eq!(shown(&s), (GARRISON_SIZE as u8 - HIRE_STEP).to_string(), "the first - seen at once");
    }

    /// A company's size at a garrison: - and + step five, Shift ten, Ctrl
    /// twenty-five, both all the way, five the least; at the town hall one,
    /// Ctrl five, Shift ten, one the least (the owner, 2026-12-07).
    #[test]
    fn shift_and_ctrl_step_further() {
        let mut s = Session::new(512, 3);
        s.game.autonomy = false;
        let hall = s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 256.0, y: 200.0, dx: 0.0, dy: 1.0 }).unwrap();
        let g = s.game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 256.0, y: 400.0, dx: 0.0, dy: -1.0 }).unwrap();
        for (at, least, steps) in [(g, HIRE_STEP, [10u32, 20, 45]), (hall, 1, [2, 12, 17])] {
            s.hire_size = least;
            for (mods, size) in [(false, false), (false, true), (true, false), (true, true)].into_iter().zip(steps.into_iter().chain([GARRISON_SIZE])) {
                s.mods = mods;
                s.army_act(ArmyAct::More(at));
                assert_eq!(s.hire_size as u32, size.min(GARRISON_SIZE), "{at} {mods:?}");
            }
            s.mods = (true, true);
            s.army_act(ArmyAct::Less(at));
            assert_eq!(s.hire_size, least, "{at}: down to the least");
        }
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

    /// Ctrl and a group's key keeps the companies picked in it (out of it
    /// those no longer picked), the key alone picks them, and again takes
    /// the view to them (the owner, 2026-12-04).
    #[test]
    fn a_groups_key_keeps_and_picks_companies() {
        let mut game = Game::with_world(crate::world::World::blank(1024), 7);
        (game.autonomy, game.camping) = (false, false);
        let pose = |kind, x, y| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        game.place_built(pose(Kind::TownHall, 300.0, 512.0)).unwrap();
        let g = game.place_built(pose(Kind::Garrison, 600.0, 512.0)).unwrap();
        game.apply(Command::Rally(g, Some((800.0, 512.0)))).unwrap();
        let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 8 });
        for _ in 0..3 {
            s.army_act(ArmyAct::Hire(g, crate::sim::war::Arm::Bow));
        }
        let ids: Vec<u32> = s.game.companies.iter().map(|c| c.id).collect();
        s.picked = ids[..2].to_vec();
        s.group_key(1, true);
        s.picked = vec![ids[0], ids[2]];
        s.group_key(1, true);
        s.picked.clear();
        s.group_key(1, false);
        assert_eq!((&s.picked, s.cam.x), (&vec![ids[0], ids[2]], 100.0), "picked, the view where it was");
        s.group_key(1, false);
        assert_eq!((s.cam.x, s.cam.y), (800.0, 512.0), "again: the view to them");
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

    /// A ballista's and a cannon tower's panel show their ammunition and
    /// their reload as a ring, as a workshop's batch (the owner,
    /// 2026-11-30): the bolts or shells in store of the most, and how far
    /// wound or loaded - a quarter wound, a quarter of the ring.
    #[test]
    fn a_ballista_shows_its_bolts_and_its_reload() {
        let mut game = Game::with_world(crate::world::World::blank(1024), 7);
        (game.autonomy, game.camping, game.locks_off) = (false, false, true);
        let pose = |kind, x, y| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy: 1.0 };
        game.place_built(pose(Kind::TownHall, 300.0, 512.0)).unwrap();
        for (kind, cargo, most, full) in [(Kind::Ballista, Cargo::Bolts, BALLISTA_BOLTS, BOLT_RELOAD * BALLISTA_CREW as u16), (Kind::CannonTower, Cargo::FireShells, CANNON_SHELLS, CANNON_RELOAD * CANNON_CREW as u16)] {
            let b = game.place_built(pose(kind, 600.0, if kind == Kind::Ballista { 400.0 } else { 650.0 })).unwrap();
            game.put(b, cargo, 5);
            game.buildings[b as usize].as_mut().unwrap().winding = full * 3 / 4;
            let mut s = Session::with_game(game, Camera { x: 100.0, y: 100.0, zoom: 8 });
            s.pinned = Some(b);
            let p = s.garrison_panel().unwrap();
            let q = p.pieces.iter().find(|q| matches!(q.look, Look::Reload(..))).expect("its reload row");
            assert_eq!(q.text, format!("5/{most}"), "{kind:?}: in store, of the most");
            assert!(matches!(q.look, Look::Reload(c, done) if c == cargo && (done - 0.25).abs() < 0.01), "{kind:?}: a quarter wound");
            game = s.game;
        }
    }
}
