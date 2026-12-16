//! The status overlay: while its key is held (R), the world is dimmed and
//! every building in trouble shows a sign over it - on fire, knocked down,
//! nobody working, full and waiting for carriers, short of a good (that
//! good's own icon), a household cold. Pointing at a sign gives
//! the one line that explains it.

use super::*;
use crate::render::art::Sign;

/// What a sign shows: one of the overlay's own, or the good a building is
/// short of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trouble {
    Sign(Sign),
    Short(Cargo),
}

impl Session {
    /// A building's trouble, if it has one - the worst first - and the line
    /// that explains it.
    pub fn trouble(&self, i: u16, b: &Building) -> Option<(Trouble, String)> {
        let g = &self.game;
        let kind = b.kind();
        let sign = |s: Sign, line: &str| Some((Trouble::Sign(s), line.to_string()));
        let short = |c: Cargo, line: String| Some((Trouble::Short(c), line));
        if b.burning > 0 {
            return sign(Sign::Fire, "ON FIRE");
        }
        if b.broken {
            return sign(Sign::Damaged, "KNOCKED DOWN - WAITING TO BE RAISED AGAIN");
        }
        // (Torn at by the dead, or clubbed: what is left of it - its sign
        // over the town hall too, which has no card. siege-plan.md, B.)
        if b.built && b.progress < b.pose.build_work() {
            return sign(Sign::Damaged, &format!("DAMAGED: {}% LEFT", b.progress * 100 / b.pose.build_work().max(1)));
        }
        // (A site over a stack waits for it to be carried off: `Kind::Stack`.)
        if !b.built && g.stacked(i) {
            return sign(Sign::Full, "A STACK LIES ON IT - WAITING FOR CARRIERS TO CLEAR IT");
        }
        if !b.built {
            // A site with nothing to build with.
            return kind
                .build_costs()
                .into_iter()
                .map(|(c, cost)| (c, cost, g.stock(c)))
                .find(|&(c, cost, have)| cost > 0 && have == 0 && b.goods[c as usize] == 0 && (c != Cargo::Wood || b.felled == 0))
                .and_then(|(c, ..)| short(c, format!("SITE WAITING FOR {}", c.name())));
        }
        if kind.is_home() {
            if b.residents == 0 {
                return None;
            }
            let pantry: u32 = Cargo::EDIBLE.iter().map(|&c| b.goods[c as usize]).sum();
            if pantry == 0 {
                return short(Cargo::Food, "NO FOOD IN THE HOUSE".to_string());
            }
            if HEAT_BY_SEASON[g.clock.season()] > 0 && b.heat == 0 {
                return sign(Sign::Cold, "COLD - NO FIRE IN THE HEARTH");
            }
            return None;
        }
        let places = b.jobs();
        // (Switched off by the player: the owner, 2026-11-30.)
        if b.disabled {
            return sign(Sign::Disabled, "DISABLED - SWITCHED OFF ON ITS CARD");
        }
        if places > 0 && b.workers == 0 && crate::sim::places(b) > 0 {
            return sign(Sign::NoWorkers, "NOBODY WORKS HERE");
        }
        if let Some((from, _, need, _, _)) = g.recipe_of(i)
            && need > 0
            && b.to_work_on(from) < need as u32
            && b.workers > 0
        {
            return short(from, format!("SHORT OF {}", from.name()));
        }
        if crate::sim::haul::pig_feed(b) > 0 && crate::sim::npc::PIG_FEED.iter().all(|&c| b.goods[c as usize] == 0) {
            return short(Cargo::Grain, "OUT OF PIG FEED".to_string());
        }
        if let Some(&c) = g.out_of(i, b).first() {
            return short(c, format!("OUT OF {}", c.name()));
        }
        if b.horses > 0 && !b.horsed {
            return short(Cargo::Hay, "HORSES NOT FED".to_string());
        }
        // (No room in the stores for what it makes: carriers cannot help.)
        if let Some(w @ crate::sim::why::Why::NoRoom(_)) = g.why(i) {
            return sign(Sign::Full, &w.line());
        }
        if !kind.is_store() && (b.made() >= b.yard_room() || g.held(b).iter().any(|&(c, n)| n as u32 >= b.waits_most(c))) {
            return sign(Sign::Full, "FULL - WAITING FOR CARRIERS");
        }
        None
    }

    /// Every building in trouble, and its trouble.
    pub fn troubles(&self) -> Vec<(u16, Trouble, String)> {
        self.game.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().and_then(|b| self.trouble(i as u16, b)).map(|(t, line)| (i as u16, t, line))).collect()
    }

    /// The strip across the top while the overlay is held: each trouble
    /// there is, its sign and how many buildings have it; a click on one
    /// takes the view to the next of those buildings, one after another.
    /// The line for the count pointed at, if any.
    pub(super) fn draw_trouble_counts(&mut self, ui: &mut Frame, input: &Input) -> Option<String> {
        let all = self.troubles();
        let mut kinds: Vec<(Trouble, Vec<u16>, String)> = Vec::new();
        for (i, t, line) in all {
            match kinds.iter_mut().find(|(k, ..)| *k == t) {
                Some((_, list, _)) => list.push(i),
                None => kinds.push((t, vec![i], line)),
            }
        }
        // The worst first: fire and buildings down, then by how many.
        let rank = |t: &Trouble| !matches!(t, Trouble::Sign(Sign::Fire | Sign::Damaged)) as u8;
        kinds.sort_by(|a, b| rank(&a.0).cmp(&rank(&b.0)).then(b.1.len().cmp(&a.1.len())));
        let (mut x, y) = (8, TOP_BAR + 4);
        let mut pointed = None;
        for (t, list, line) in kinds {
            let count = list.len().to_string();
            let w = art::SIGN_ICON + 4 + 3 + text_width(&count) + 4;
            if x + w > ui.w as i32 - 8 {
                break;
            }
            let urgent = matches!(t, Trouble::Sign(Sign::Fire | Sign::Damaged));
            art::note_box(ui, x, y, w, art::SIGN_ICON + 4);
            art::sign_plate(ui, x, y, art::SIGN_ICON + 4, if urgent { art::pal::DANGER } else { art::pal::WARNING });
            match t {
                Trouble::Sign(s) => art::sign(ui, s, x + 2, y + 2),
                Trouble::Short(c) => art::goods_sign(ui, c as usize, x + 2, y + 2),
            }
            text(ui, x + art::SIGN_ICON + 7, y + (art::SIGN_ICON + 4 - CHAR_H) / 2, &count, WARN);
            if (x..x + w).contains(&input.mx) && (y..y + art::SIGN_ICON + 4).contains(&input.my) {
                pointed = Some(format!("{line} - {} - CLICK TO GO TO THE NEXT", list.len()));
                if input.left_pressed {
                    let k = self.trouble_next % list.len();
                    self.trouble_next = self.trouble_next.wrapping_add(1);
                    if let Some(b) = self.game.buildings[list[k] as usize].as_ref() {
                        (self.cam.x, self.cam.y) = (b.pose.x, b.pose.y);
                    }
                }
            }
            x += w + 4;
        }
        pointed
    }

    /// The overlay drawn: each sign over its building on screen (`fw` x
    /// `fh` the world's frame, the signs in the UI's pixels); the line of
    /// the one the mouse is on, if any, and its building.
    pub(super) fn draw_troubles(&self, ui: &mut Frame, fw: usize, fh: usize, mouse: (i32, i32)) -> Option<(String, u16)> {
        let half = art::SIGN_ICON / 2;
        let mut pointed = None;
        for (i, trouble, line) in self.troubles() {
            let Some(b) = self.game.buildings[i as usize].as_ref() else { continue };
            let (fx, fy) = self.cam.to_frame(fw, fh, b.pose.x, b.pose.y);
            let (x, y) = (fx * ui.w as i32 / fw.max(1) as i32 - half, fy * ui.h as i32 / fh.max(1) as i32 - half);
            if x < -art::SIGN_ICON || y < TOP_BAR || x > ui.w as i32 || y > ui.h as i32 {
                continue;
            }
            // On a badge, as the library's: ringed in red for a fire or a
            // building down, in gold for the rest.
            let urgent = matches!(trouble, Trouble::Sign(Sign::Fire | Sign::Damaged));
            art::sign_plate(ui, x - 2, y - 2, art::SIGN_ICON + 4, if urgent { art::pal::DANGER } else { art::pal::WARNING });
            match trouble {
                Trouble::Sign(s) => art::sign(ui, s, x, y),
                Trouble::Short(c) => art::goods_sign(ui, c as usize, x, y),
            }
            if (x..x + art::SIGN_ICON).contains(&mouse.0) && (y..y + art::SIGN_ICON).contains(&mouse.1) {
                pointed = Some((line, i));
            }
        }
        pointed
    }

    /// Over every damaged building, always - not only with the overlay held
    /// (the owner, 2026-12-16: "a clearer indication if a building has been
    /// damaged"): the damaged sign on its red badge and a bar of how much is
    /// left under it. The line of the one the mouse is on, if any, and its
    /// building.
    pub(super) fn draw_damaged(&self, ui: &mut Frame, fw: usize, fh: usize, mouse: (i32, i32)) -> Option<(String, u16)> {
        let half = art::SIGN_ICON / 2;
        let mut pointed = None;
        for (i, b) in self.game.buildings.iter().enumerate().filter_map(|(i, b)| Some((i as u16, b.as_ref().filter(|b| b.hurt())?))) {
            let (fx, fy) = self.cam.to_frame(fw, fh, b.pose.x, b.pose.y);
            let (x, y) = (fx * ui.w as i32 / fw.max(1) as i32 - half, fy * ui.h as i32 / fh.max(1) as i32 - half);
            if x < -art::SIGN_ICON || y < TOP_BAR || x > ui.w as i32 || y > ui.h as i32 {
                continue;
            }
            art::sign_plate(ui, x - 2, y - 2, art::SIGN_ICON + 4, art::pal::DANGER);
            art::sign(ui, Sign::Damaged, x, y);
            // (The bar: what is left, green, the rest dark.)
            let (bw, by) = (art::SIGN_ICON + 4, y + art::SIGN_ICON + 3);
            let left = b.progress * 100 / b.pose.build_work().max(1);
            ui.rect(x - 2, by, bw, 4, art::pal::EDGE);
            ui.rect(x - 1, by + 1, ((bw - 2) * left as i32 / 100).max(1), 2, art::pal::SUCCESS);
            if (x - 2..x + bw).contains(&mouse.0) && (y - 2..by + 4).contains(&mouse.1) {
                let doing = if b.builders > 0 { "BEING MENDED" } else { "WAITING TO BE MENDED" };
                pointed = Some((format!("DAMAGED: {left}% LEFT - {doing}"), i));
            }
        }
        pointed
    }

    /// The layer the overlay shows, its name, and the line for what is
    /// pointed at in it. TROUBLE draws nothing here (`draw_troubles`).
    pub(super) fn draw_layer(&self, ui: &mut Frame, fw: usize, fh: usize, mouse: (i32, i32)) -> Option<String> {
        let (uw, uh) = (ui.w as i32, ui.h as i32);
        let to_ui = |x: f32, y: f32| {
            let (fx, fy) = self.cam.to_frame(fw, fh, x, y);
            (fx * uw / fw.max(1) as i32, fy * uh / fh.max(1) as i32)
        };
        let near = |p: (i32, i32), r: i32| (p.0 - mouse.0).abs() <= r && (p.1 - mouse.1).abs() <= r;
        let mut pointed = None;
        let g = &self.game;
        match LAYERS[self.status_layer as usize % LAYERS.len()] {
            "HAULING" => {
                // Every load waiting: a line from the store to where it is
                // wanted, thicker the more is wanted, red if urgent.
                for h in g.hauls.iter().filter(|h| h.loads > 0) {
                    let (Some(f), Some(t)) = (g.buildings[h.from as usize].as_ref(), g.buildings[h.to as usize].as_ref()) else { continue };
                    let (a, b) = (to_ui(f.pose.x, f.pose.y), to_ui(t.pose.x, t.pose.y));
                    let width = if h.amount >= 30 { 3 } else if h.amount >= 10 { 2 } else { 1 };
                    let colour = if h.urgent { art::pal::DANGER } else { art::pal::WARNING };
                    ui_line(ui, a, b, width, colour);
                    ui.rect(b.0 - 2, b.1 - 2, 5, 5, colour);
                    if near(b, 3) {
                        pointed = Some(format!("WANTS {} {}{}", h.cargo.shown(h.amount), h.cargo.name(), if h.urgent { " - URGENT" } else { "" }));
                    }
                }
                // Loads on their way: from the hauler to where it goes; a
                // cart's or a horse cart's marked.
                for n in g.npcs.iter().filter(|n| n.drop != crate::sim::building::NONE && n.visible()) {
                    let Some(t) = g.buildings.get(n.drop as usize).and_then(|b| b.as_ref()) else { continue };
                    let (a, b) = (to_ui(n.x, n.y), to_ui(t.pose.x, t.pose.y));
                    ui_line(ui, a, b, 1, art::pal::TEXT_DIM);
                    let mark = match n.cart {
                        2 => Some(art::pal::TRIM_LIGHT),
                        1 => Some(art::pal::TRIM),
                        _ => None,
                    };
                    if let Some(c) = mark {
                        ui.rect(a.0 - 2, a.1 - 2, 4, 4, c);
                    }
                }
                // A fill bar over every store.
                for (i, b) in g.buildings.iter().enumerate() {
                    let Some(b) = b.as_ref().filter(|b| b.built && b.kind().is_store()) else { continue };
                    let (held, room) = super::card::capacity(b);
                    if room == 0 {
                        continue;
                    }
                    let (x, y) = to_ui(b.pose.x, b.pose.y);
                    let (bx, by) = (x - 8, y - 10);
                    ui.rect(bx - 1, by - 1, 18, 4, art::pal::EDGE);
                    ui.rect(bx, by, (16 * held / room).min(16) as i32, 2, art::pal::SUCCESS);
                    if near((x, by), 8) && pointed.is_none() {
                        pointed = Some(format!("{} - {} OF {} ROOM USED", g.buildings[i].as_ref().map_or("", |b| b.kind().name()), held, room));
                    }
                }
            }
            "WORK" => {
                // The grown-ups without work, by home; and every workplace
                // short of hands, green if one of them can walk to it, red if
                // none can.
                let day = g.clock.day();
                let idle: Vec<&crate::sim::npc::Npc> = g.npcs.iter().filter(|n| !n.guest && n.adult(day) && !n.on_the_way() && n.job == crate::sim::building::NONE).collect();
                let mut by_home: Vec<(u16, u32)> = Vec::new();
                for n in &idle {
                    match by_home.iter_mut().find(|(h, _)| *h == n.home) {
                        Some((_, k)) => *k += 1,
                        None => by_home.push((n.home, 1)),
                    }
                }
                for &(h, k) in by_home.iter().filter(|(h, _)| *h != crate::sim::building::NONE) {
                    let Some(b) = g.buildings.get(h as usize).and_then(|b| b.as_ref()) else { continue };
                    let (x, y) = to_ui(b.pose.x, b.pose.y);
                    let label = k.to_string();
                    ui.rect(x - 4, y - 5, text_width(&label) + 4, CHAR_H + 3, art::pal::INFO);
                    text(ui, x - 2, y - 4, &label, art::pal::EDGE);
                    if near((x, y), 5) {
                        pointed = Some(format!("{k} WITHOUT WORK HERE"));
                    }
                }
                let doors: Vec<(f32, f32)> = idle.iter().filter_map(|n| g.buildings.get(n.home as usize).and_then(|b| b.as_ref()).map(|b| b.door_px())).collect();
                for (i, b) in g.buildings.iter().enumerate() {
                    let Some(b) = b.as_ref().filter(|b| b.built && b.kind().jobs() > 0 && b.workers < b.wanted && !b.kind().is_home()) else { continue };
                    let reached = g.fields.get(i).and_then(|f| f.as_ref()).is_some_and(|f| doors.iter().any(|d| f.reaches(d.0, d.1)));
                    let (x, y) = to_ui(b.pose.x, b.pose.y);
                    ui.rect(x - 3, y - 3, 7, 7, art::pal::EDGE);
                    ui.rect(x - 2, y - 2, 5, 5, if reached { art::pal::SUCCESS } else { art::pal::DANGER });
                    if near((x, y), 4) {
                        let short = b.wanted - b.workers;
                        pointed = Some(format!("{} WANTS {short} MORE - {}", b.kind().name(), if reached { "SOMEONE WITHOUT WORK CAN COME" } else { "NO ONE WITHOUT WORK CAN REACH IT" }));
                    }
                }
            }
            _ => {}
        }
        // The layers as a row of signs, the one shown rimmed in gold, and
        // its name; Tab goes to the next (2026-11-28: "TROUBLE - TAB:
        // HAULING" before, which ran past both ends of its plaque).
        const SIGNS: [art::Sign; LAYERS.len()] = [art::Sign::Damaged, art::Sign::Full, art::Sign::NoWorkers];
        let now = self.status_layer as usize % LAYERS.len();
        let step = art::SIGN_ICON + 4;
        let names = LAYERS.iter().map(|l| text_width(l)).max().unwrap_or(0);
        let (w, h) = (2 * NOTE_PAD + LAYERS.len() as i32 * step + 2 + names, art::SIGN_ICON + 2 * NOTE_PAD);
        let (x, y) = (ui.w as i32 - w - 4, RIGHT_TOP + 2);
        art::note_box(ui, x, y, w, h);
        for (k, sign) in SIGNS.into_iter().enumerate() {
            let sx = x + NOTE_PAD + k as i32 * step;
            art::sign_plate(ui, sx - 1, y + NOTE_PAD - 1, art::SIGN_ICON + 2, if k == now { art::pal::TRIM_LIGHT } else { art::pal::WOOD_LIGHT });
            art::sign(ui, sign, sx, y + NOTE_PAD);
            if near((sx + art::SIGN_ICON / 2, y + NOTE_PAD + art::SIGN_ICON / 2), art::SIGN_ICON / 2 + 1) {
                pointed = Some(format!("{} - TAB GOES TO THE NEXT", LAYERS[k]));
            }
        }
        text(ui, x + NOTE_PAD + LAYERS.len() as i32 * step + 2, y + (h - CHAR_H) / 2, LAYERS[now], WARN);
        pointed
    }
}

/// The overlay's layers, in the order Tab goes through them (R held).
pub const LAYERS: [&str; 3] = ["TROUBLE", "HAULING", "WORK"];

/// A line `width` pixels wide on the interface, from `a` to `b`.
fn ui_line(ui: &mut Frame, a: (i32, i32), b: (i32, i32), width: i32, colour: [u8; 3]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    for k in 0..=steps {
        let (x, y) = (a.0 + dx * k / steps, a.1 + dy * k / steps);
        for o in 0..width {
            let off = o - width / 2;
            if dx.abs() > dy.abs() {
                ui.put(x, y + off, colour);
            } else {
                ui.put(x + off, y, colour);
            }
        }
    }
}
