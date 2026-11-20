//! The UI's painted pieces: oak, iron and parchment, made with PixelLab
//! (`tools/pixellab.py`) and kept under `assets/ui/`. They are built into the
//! game, decoded once, cropped to what is painted, and drawn by slicing: a
//! panel's corners stay as they are while its edges and middle are tiled to
//! any size (`nine`).

use super::Frame;
use std::sync::OnceLock;

/// A decoded piece, cropped to its painted part.
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    px: Vec<[u8; 4]>,
}

impl Sprite {
    fn load(bytes: &[u8]) -> Sprite {
        let img = image::load_from_memory(bytes).expect("ui art decodes").to_rgba8();
        let (w, h) = (img.width() as i32, img.height() as i32);
        let at = |x: i32, y: i32| img.get_pixel(x as u32, y as u32).0;
        // The painted part: the box round every pixel that is not clear.
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if at(x, y)[3] > 0 {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        let px = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
        Sprite { w: x1 - x0, h: y1 - y0, px }
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }
}

macro_rules! piece {
    ($name:ident, $file:literal) => {
        pub fn $name() -> &'static Sprite {
            static S: OnceLock<Sprite> = OnceLock::new();
            S.get_or_init(|| Sprite::load(include_bytes!(concat!("../../assets/ui/", $file))))
        }
    };
}

// A window: an oak frame with round iron bolts at the corners, parchment within.
piece!(panel, "panel.png");
// A thin oak frame round parchment, for small notes.
piece!(frame, "frame.png");
// An oak plank with iron bands at its ends.
piece!(button, "button.png");
// A long oak beam with bolted iron bands near its ends.
piece!(bar, "bar.png");
// A square recess in dark wood, rimmed with iron.
piece!(slot, "slot.png");

/// How far in from each side a piece's corners reach (left/right, top/bottom).
pub const PANEL_EDGE: (i32, i32) = (16, 16);
pub const FRAME_EDGE: (i32, i32) = (9, 9);
pub const BUTTON_EDGE: (i32, i32) = (8, 5);
pub const BAR_EDGE: (i32, i32) = (16, 5);

/// How light a piece is drawn: as painted, lit up (pointed at), or pressed
/// in (darker).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Lit,
    Pressed,
}

/// One painted pixel over the frame, by its alpha.
#[inline]
fn paint(frame: &mut Frame, x: i32, y: i32, c: [u8; 4], tone: Tone) {
    let shade = |v: u8| match tone {
        Tone::Plain => v,
        Tone::Lit => (v as u32 * 5 / 4 + 10).min(255) as u8,
        Tone::Pressed => (v as u32 * 3 / 4) as u8,
    };
    frame.paint(x, y, [shade(c[0]), shade(c[1]), shade(c[2]), c[3]]);
}

/// The piece fitted to `w` x `h`: its corners (`edge` in from each side) as
/// painted, its edges and middle tiled to fill the rest.
pub fn nine(frame: &mut Frame, s: &Sprite, x: i32, y: i32, w: i32, h: i32, edge: (i32, i32), tone: Tone) {
    let (ex, ey) = (edge.0.min(w / 2).min(s.w / 2), edge.1.min(h / 2).min(s.h / 2));
    // Which pixel of the piece falls at offset `d` of `len`, on a side `size`
    // long with corners `e`: the corners mapped as they are, the middle tiled.
    let src = |d: i32, len: i32, size: i32, e: i32| -> i32 {
        if d < e {
            d
        } else if d >= len - e {
            size - (len - d)
        } else {
            let mid = (size - 2 * e).max(1);
            e + (d - e) % mid
        }
    };
    for v in 0..h {
        let sv = src(v, h, s.h, ey);
        for u in 0..w {
            paint(frame, x + u, y + v, s.at(src(u, w, s.w, ex), sv), tone);
        }
    }
}

/// A window of parchment in an oak frame.
pub fn panel_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    nine(frame, panel(), x, y, w, h, PANEL_EDGE, Tone::Plain);
}

/// A small note: parchment in a thin oak frame.
pub fn note_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    nine(frame, self::frame(), x, y, w, h, FRAME_EDGE, Tone::Plain);
}

/// A plank button, lit when pointed at, darker when pressed or chosen -
/// drawn as the owner's mock-up has it (2026-11-20): smooth dark wood with a
/// faint grain, a pale top edge and a shadowed bottom, a dark rim and an
/// iron rivet at each corner.
pub fn button_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone) {
    wood_box(frame, x, y, w, h, tone, false);
}

/// The same plank chosen: brighter, ringed in gold (a tab that is open).
pub fn chosen_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    wood_box(frame, x, y, w, h, Tone::Lit, true);
}

/// A plank of smooth dark wood (`button_box`, `chosen_box`).
pub fn wood_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone, chosen: bool) {
    if w < 3 || h < 3 {
        return;
    }
    let base: [i32; 3] = match (tone, chosen) {
        (_, true) => [150, 92, 40],
        (Tone::Lit, _) => [112, 72, 44],
        (Tone::Plain, _) => [90, 57, 36],
        (Tone::Pressed, _) => [74, 46, 30],
    };
    let px = |frame: &mut Frame, u: i32, v: i32, c: [i32; 3]| frame.put(x + u, y + v, [c[0].clamp(0, 255) as u8, c[1].clamp(0, 255) as u8, c[2].clamp(0, 255) as u8]);
    for v in 0..h {
        for u in 0..w {
            // A faint grain along the plank, a few long streaks.
            let grain = ((crate::rng::hash2((v + y) as u32 / 2, (u + x) as u32 / 9, 0x6D) & 7) as i32 - 3) * 2;
            let c = if v == 1 {
                [base[0] + 34, base[1] + 24, base[2] + 16]
            } else if v == h - 2 {
                [base[0] - 26, base[1] - 18, base[2] - 12]
            } else {
                [base[0] + grain, base[1] + grain, base[2] + grain / 2]
            };
            px(frame, u, v, c);
        }
    }
    // The rim: dark, or gold for one chosen (two pixels).
    let rim = if chosen { [236, 176, 70] } else { [34, 21, 14] };
    for u in 0..w {
        px(frame, u, 0, rim);
        px(frame, u, h - 1, rim);
    }
    for v in 0..h {
        px(frame, 0, v, rim);
        px(frame, w - 1, v, rim);
    }
    if chosen {
        let inner = [250, 214, 120];
        for u in 1..w - 1 {
            px(frame, u, 1, inner);
            px(frame, u, h - 2, inner);
        }
        for v in 1..h - 1 {
            px(frame, 1, v, inner);
            px(frame, w - 2, v, inner);
        }
    }
    // An iron rivet in each corner, lit on its top left.
    if w >= 10 && h >= 8 {
        for (cu, cv) in [(2, 2), (w - 4, 2), (2, h - 4), (w - 4, h - 4)] {
            px(frame, cu, cv, [170, 168, 160]);
            px(frame, cu + 1, cv, [120, 118, 112]);
            px(frame, cu, cv + 1, [120, 118, 112]);
            px(frame, cu + 1, cv + 1, [64, 62, 60]);
        }
    }
}

/// A beam `w` long, at its own height, centred on `y`.
pub fn beam(frame: &mut Frame, x: i32, y: i32, w: i32) {
    let s = bar();
    nine(frame, s, x, y - s.h / 2, w, s.h, BAR_EDGE, Tone::Plain);
}

/// The iron-rimmed recess, fitted to `w` x `h`.
pub fn slot_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone) {
    nine(frame, slot(), x, y, w, h, (6, 6), tone);
}

/// Each good's icon as generated (64x64), in the order of `Cargo::ALL`.
const GOODS: [&[u8]; crate::config::GOODS] = [
    include_bytes!("../../assets/ui/goods/bread.png"), // Food shows as bread.
    include_bytes!("../../assets/ui/goods/wood.png"),
    include_bytes!("../../assets/ui/goods/stone.png"),
    include_bytes!("../../assets/ui/goods/coal.png"),
    include_bytes!("../../assets/ui/goods/iron_ingots.png"),
    include_bytes!("../../assets/ui/goods/hemp.png"),
    include_bytes!("../../assets/ui/goods/hops.png"),
    include_bytes!("../../assets/ui/goods/honey.png"),
    include_bytes!("../../assets/ui/goods/meat.png"),
    include_bytes!("../../assets/ui/goods/hides.png"),
    include_bytes!("../../assets/ui/goods/grain.png"),
    include_bytes!("../../assets/ui/goods/flour.png"),
    include_bytes!("../../assets/ui/goods/bread.png"),
    include_bytes!("../../assets/ui/goods/tools.png"),
    include_bytes!("../../assets/ui/goods/yarn.png"),
    include_bytes!("../../assets/ui/goods/water.png"),
    include_bytes!("../../assets/ui/goods/fish.png"),
    include_bytes!("../../assets/ui/goods/potatoes.png"),
    include_bytes!("../../assets/ui/goods/barley.png"),
    include_bytes!("../../assets/ui/goods/ale.png"),
    include_bytes!("../../assets/ui/goods/hay.png"),
    include_bytes!("../../assets/ui/goods/barrels.png"),
    include_bytes!("../../assets/ui/goods/carts.png"),
    include_bytes!("../../assets/ui/goods/horse_carts.png"),
    include_bytes!("../../assets/ui/goods/bows.png"),
    include_bytes!("../../assets/ui/goods/arrows.png"),
    include_bytes!("../../assets/ui/goods/spears.png"),
    include_bytes!("../../assets/ui/goods/shields.png"),
    include_bytes!("../../assets/ui/goods/leather.png"),
    include_bytes!("../../assets/ui/goods/mail.png"),
    include_bytes!("../../assets/ui/goods/swords.png"),
    include_bytes!("../../assets/ui/goods/wood_arrows.png"),
    include_bytes!("../../assets/ui/goods/iron.png"), // Iron ore: the lump.
    include_bytes!("../../assets/ui/goods/tanned_leather.png"),
    include_bytes!("../../assets/ui/goods/bolts.png"),
    include_bytes!("../../assets/ui/goods/wool.png"),
    include_bytes!("../../assets/ui/goods/clothes.png"),
    include_bytes!("../../assets/ui/goods/coats.png"),
    include_bytes!("../../assets/ui/goods/clay.png"),
    include_bytes!("../../assets/ui/goods/roof_tiles.png"),
    include_bytes!("../../assets/ui/goods/pottery.png"),
];

/// The size goods icons take in the layout. On the UI's layer, with its
/// finer pixels, they are shown at the 64x64 they were painted at.
pub const ICON: i32 = 16;
/// The finer pixels the icons are kept at.
const ICON_FINE: i32 = 64;

impl Sprite {
    /// The piece fitted into a `size` square, keeping its shape, centred:
    /// each pixel the most common solid colour of the patch it covers (clear
    /// if most of it is clear; the darkest on a tie, so outlines hold).
    fn fit(&self, size: i32) -> Sprite {
        // (Never larger: a piece smaller than `size` is centred as it is, so
        // its pixels stay even.)
        let side = self.w.max(self.h).max(size);
        let (ox, oy) = ((side - self.w) / 2, (side - self.h) / 2);
        let mut px = Vec::with_capacity((size * size) as usize);
        for y in 0..size {
            for x in 0..size {
                let (x0, x1, y0, y1) = (x * side / size, ((x + 1) * side / size).max(x * side / size + 1), y * side / size, ((y + 1) * side / size).max(y * side / size + 1));
                let mut counts: Vec<([u8; 4], u32)> = Vec::new();
                let (mut solid, mut all) = (0, 0);
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        all += 1;
                        let (u, v) = (sx - ox, sy - oy);
                        if u < 0 || v < 0 || u >= self.w || v >= self.h {
                            continue;
                        }
                        let c = self.at(u, v);
                        if c[3] < 128 {
                            continue;
                        }
                        solid += 1;
                        let c = [c[0], c[1], c[2], 255];
                        match counts.iter_mut().find(|e| e.0 == c) {
                            Some(e) => e.1 += 1,
                            None => counts.push((c, 1)),
                        }
                    }
                }
                let lum = |c: [u8; 4]| c[0] as u32 + c[1] as u32 + c[2] as u32;
                let best = counts.iter().max_by(|a, b| a.1.cmp(&b.1).then(lum(b.0).cmp(&lum(a.0)))).map(|e| e.0);
                px.push(if solid * 2 >= all { best.unwrap_or([0; 4]) } else { [0; 4] });
            }
        }
        Sprite { w: size, h: size, px }
    }
}

/// The build menu's pictures (`assets/ui/buildings/`, from
/// `tools/building_icons.txt`), in the menu's order (`ui::MENU`, read
/// through, then the town hall's), painted at 56x56: `BUILDING_ICON` pixels of the layout, one
/// finer pixel to a painted one.
const BUILDINGS: [&[u8]; 56] = [
    include_bytes!("../../assets/ui/buildings/house.png"),
    include_bytes!("../../assets/ui/buildings/town_house.png"),
    include_bytes!("../../assets/ui/buildings/fire_pit.png"),
    include_bytes!("../../assets/ui/buildings/tavern.png"),
    include_bytes!("../../assets/ui/buildings/market.png"),
    include_bytes!("../../assets/ui/buildings/farm.png"),
    include_bytes!("../../assets/ui/buildings/forager.png"),
    include_bytes!("../../assets/ui/buildings/hunter.png"),
    include_bytes!("../../assets/ui/buildings/hay_cutter.png"),
    include_bytes!("../../assets/ui/buildings/sheep_farm.png"),
    include_bytes!("../../assets/ui/buildings/pig_farm.png"),
    include_bytes!("../../assets/ui/buildings/fishery.png"),
    include_bytes!("../../assets/ui/buildings/mill.png"),
    include_bytes!("../../assets/ui/buildings/drain_mill.png"),
    include_bytes!("../../assets/ui/buildings/bakery.png"),
    include_bytes!("../../assets/ui/buildings/brewery.png"),
    include_bytes!("../../assets/ui/buildings/woodcutter.png"),
    include_bytes!("../../assets/ui/buildings/quarry.png"),
    include_bytes!("../../assets/ui/buildings/coal_mine.png"),
    include_bytes!("../../assets/ui/buildings/iron_mine.png"),
    include_bytes!("../../assets/ui/buildings/smithy.png"),
    include_bytes!("../../assets/ui/buildings/smelter.png"),
    include_bytes!("../../assets/ui/buildings/charcoal.png"),
    include_bytes!("../../assets/ui/buildings/tannery.png"),
    include_bytes!("../../assets/ui/buildings/weaver.png"),
    include_bytes!("../../assets/ui/buildings/clay_pit.png"),
    include_bytes!("../../assets/ui/buildings/tile_kiln.png"),
    include_bytes!("../../assets/ui/buildings/potter.png"),
    include_bytes!("../../assets/ui/buildings/horse_farm.png"),
    include_bytes!("../../assets/ui/buildings/barn.png"),
    include_bytes!("../../assets/ui/buildings/small_barn.png"),
    include_bytes!("../../assets/ui/buildings/trading_post.png"),
    include_bytes!("../../assets/ui/buildings/yard.png"),
    include_bytes!("../../assets/ui/buildings/small_yard.png"),
    include_bytes!("../../assets/ui/buildings/logistics.png"),
    include_bytes!("../../assets/ui/buildings/armory.png"),
    include_bytes!("../../assets/ui/buildings/arrow_supply.png"),
    include_bytes!("../../assets/ui/buildings/carpenter.png"),
    include_bytes!("../../assets/ui/buildings/bridge.png"),
    include_bytes!("../../assets/ui/buildings/graveyard.png"),
    include_bytes!("../../assets/ui/buildings/clear.png"),
    include_bytes!("../../assets/ui/buildings/weaponsmith.png"),
    include_bytes!("../../assets/ui/buildings/arrowsmith.png"),
    include_bytes!("../../assets/ui/buildings/leatherworker.png"),
    include_bytes!("../../assets/ui/buildings/bowmen.png"),
    include_bytes!("../../assets/ui/buildings/spearmen.png"),
    include_bytes!("../../assets/ui/buildings/swordsmen.png"),
    include_bytes!("../../assets/ui/buildings/wooden_wall.png"),
    include_bytes!("../../assets/ui/buildings/stone_wall.png"),
    include_bytes!("../../assets/ui/buildings/moat.png"),
    include_bytes!("../../assets/ui/buildings/gatehouse.png"),
    include_bytes!("../../assets/ui/buildings/tower.png"),
    include_bytes!("../../assets/ui/buildings/ballista.png"),
    include_bytes!("../../assets/ui/buildings/chamber_of_war.png"),
    include_bytes!("../../assets/ui/buildings/war_stable.png"),
    include_bytes!("../../assets/ui/buildings/town_hall.png"),
];
pub const BUILDING_ICON: i32 = 14;

/// The build menu's tab pictures (`assets/ui/tabs/`, `tools/tab_icons.txt`), in its order.
const TABS: [&[u8]; 7] = [
    include_bytes!("../../assets/ui/tabs/homes.png"),
    include_bytes!("../../assets/ui/tabs/food.png"),
    include_bytes!("../../assets/ui/tabs/industry.png"),
    include_bytes!("../../assets/ui/tabs/storage.png"),
    include_bytes!("../../assets/ui/tabs/town.png"),
    include_bytes!("../../assets/ui/tabs/arms.png"),
    include_bytes!("../../assets/ui/tabs/military.png"),
];
/// The left-hand buttons' pictures (`assets/ui/side/`, `tools/side_icons.txt`):
/// the town screen, statistics, the war panel, help; and the settings' gear.
const SIDE: [&[u8]; 5] = [
    include_bytes!("../../assets/ui/side/town.png"),
    include_bytes!("../../assets/ui/side/stats.png"),
    include_bytes!("../../assets/ui/side/war.png"),
    include_bytes!("../../assets/ui/side/help.png"),
    include_bytes!("../../assets/ui/side/gear.png"),
];
/// The size of a tab's picture and of a left-hand button's.
/// (Drawn at exactly twice their 32 pixels, so the pixels stay even.)
pub const TAB_ICON: i32 = 16;
pub const SIDE_ICON: i32 = 16;

/// A build menu tab's picture (by the tab's place), its top left at (x, y).
pub fn tab_icon(frame: &mut Frame, i: usize, x: i32, y: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &TABS, 32)[i], x, y, TAB_ICON);
}

/// A left-hand button's picture, its top left at (x, y).
pub fn side_icon(frame: &mut Frame, i: usize, x: i32, y: i32, size: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &SIDE, 32)[i], x, y, size);
}
pub const BUILDING_PICTURES: usize = BUILDINGS.len();

/// A build menu entry's picture (by its place in the menu), its top left at (x, y).
pub fn building_icon(frame: &mut Frame, i: usize, x: i32, y: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &BUILDINGS, BUILDING_ICON * crate::config::UI_DETAIL as i32)[i], x, y, BUILDING_ICON);
}

/// The size the top bar's icons take: half the goods icons', so 32x32 finer
/// pixels, each the most common colour of a 2x2 patch as painted.
pub const TOP_ICON: i32 = 8;
const TOP_FINE: i32 = TOP_ICON * crate::config::UI_DETAIL as i32;

/// The top bar's own pictures (`assets/ui/top/`, from `tools/top_icons.txt`).
#[derive(Clone, Copy)]
pub enum Pic {
    Gold,
    People,
    NoWork,
    Bed,
    Homeless,
    Skull,
    Content,
}

const PICS: [&[u8]; 7] = [
    include_bytes!("../../assets/ui/top/gold.png"),
    include_bytes!("../../assets/ui/top/people.png"),
    include_bytes!("../../assets/ui/top/no_work.png"),
    include_bytes!("../../assets/ui/top/bed.png"),
    include_bytes!("../../assets/ui/top/homeless.png"),
    include_bytes!("../../assets/ui/top/skull.png"),
    include_bytes!("../../assets/ui/top/content.png"),
];

/// The pieces in `list`, each fitted to `fine` finer pixels square, made once.
fn fitted(cache: &'static OnceLock<Vec<Sprite>>, list: &[&[u8]], fine: i32) -> &'static [Sprite] {
    cache.get_or_init(|| list.iter().map(|b| Sprite::load(b).fit(fine)).collect())
}

/// A good's icon (by its place in `Cargo::ALL`), `ICON` pixels square, its
/// top left at (x, y): in as much detail as the frame's finer pixels hold.
pub fn goods_icon(frame: &mut Frame, cargo: usize, x: i32, y: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &GOODS, ICON_FINE)[cargo], x, y, ICON);
}

/// A good's icon at the top bar's size, `TOP_ICON` square.
pub fn goods_icon_small(frame: &mut Frame, cargo: usize, x: i32, y: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &GOODS, TOP_FINE)[cargo], x, y, TOP_ICON);
}

/// One of the top bar's pictures, `TOP_ICON` square.
pub fn pic(frame: &mut Frame, which: Pic, x: i32, y: i32) {
    static PIECES: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&PIECES, &PICS, TOP_FINE)[which as usize], x, y, TOP_ICON);
}

/// `s` drawn `size` pixels square, its top left at (x, y), into the finer pixels.
fn icon(frame: &mut Frame, s: &Sprite, x: i32, y: i32, size: i32) {
    let side = size * frame.detail as i32;
    let (fx, fy) = (x * frame.detail as i32, y * frame.detail as i32);
    for v in 0..side {
        for u in 0..side {
            frame.paint_fine(fx + u, fy + v, s.at(u * s.w / side, v * s.h / side));
        }
    }
}

/// A play arrow (pointing right) or a pause sign, in the finer pixels of
/// the box `w` x `h` at (x, y): solid or, `filled` false, an outline.
pub fn play(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, pause: bool, filled: bool, c: [u8; 3]) {
    let d = frame.detail as i32;
    let (fx, fy, fw, fh) = (x * d, y * d, w * d, h * d);
    let ink = [c[0], c[1], c[2], 255];
    let (top, tall) = (fy + fh / 6, fh * 2 / 3);
    if pause {
        let bar = fw / 4;
        for v in top..top + tall {
            for u in (fx + fw / 6..fx + fw / 6 + bar).chain(fx + fw * 5 / 6 - bar..fx + fw * 5 / 6) {
                frame.paint_fine(u, v, ink);
            }
        }
        return;
    }
    let long = fw * 2 / 3;
    for v in 0..tall {
        let reach = long * (tall / 2 - (v - tall / 2).abs()) / (tall / 2).max(1);
        for u in 0..=reach {
            if filled || u == 0 || u == reach || v == 0 || v == tall - 1 {
                frame.paint_fine(fx + fw / 6 + u, top + v, ink);
            }
        }
    }
}

/// The status overlay's signs (`assets/ui/status/`, from
/// `tools/status_icons.txt`), painted at 48x48: `SIGN_ICON` pixels of the
/// layout, one finer pixel to a painted one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Fire,
    Damaged,
    NoWorkers,
    Full,
    Unhappy,
    Cold,
}

const SIGNS: [&[u8]; 6] = [
    include_bytes!("../../assets/ui/status/fire.png"),
    include_bytes!("../../assets/ui/status/damaged.png"),
    include_bytes!("../../assets/ui/status/no_workers.png"),
    include_bytes!("../../assets/ui/status/full.png"),
    include_bytes!("../../assets/ui/status/unhappy.png"),
    include_bytes!("../../assets/ui/status/cold.png"),
];
pub const SIGN_ICON: i32 = 12;

/// A sign of the status overlay, its top left at (x, y).
pub fn sign(frame: &mut Frame, which: Sign, x: i32, y: i32) {
    static PIECES: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&PIECES, &SIGNS, SIGN_ICON * crate::config::UI_DETAIL as i32)[which as usize], x, y, SIGN_ICON);
}

/// A good's icon at a sign's size: what a building is short of.
pub fn goods_sign(frame: &mut Frame, cargo: usize, x: i32, y: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &GOODS, SIGN_ICON * crate::config::UI_DETAIL as i32)[cargo], x, y, SIGN_ICON);
}

/// A round progress ring, a reusable piece (the owner's ask, 2026-11-20, as
/// Whisker Wood has them): centred on (cx, cy), `r` UI pixels out, filled
/// clockwise from the top to `filled` (0..=1) in `colour` over a dark track,
/// a dark rim outside and in, and an iron-dark disc within for a figure.
pub fn ring(frame: &mut Frame, cx: i32, cy: i32, r: i32, filled: f32, colour: [u8; 3]) {
    let d = frame.detail as i32;
    let (fx, fy, fr) = (cx * d, cy * d, (r * d) as f32);
    let band = (fr * 0.32).max(2.0);
    let ri = fr - band;
    let n = fr.ceil() as i32 + 1;
    for v in -n..=n {
        for u in -n..=n {
            let dist = ((u * u + v * v) as f32).sqrt();
            if dist > fr + 1.0 {
                continue;
            }
            let c: [u8; 3] = if dist > fr || (dist > ri - 1.0 && dist <= ri) {
                [34, 22, 16]
            } else if dist <= ri - 1.0 {
                [52, 40, 32]
            } else {
                // Clockwise from the top: 0 at twelve o'clock, 1 all the way round.
                let a = ((u as f32).atan2(-(v as f32)) / std::f32::consts::TAU + 1.0) % 1.0;
                if a <= filled.clamp(0.0, 1.0) { colour } else { [78, 62, 46] }
            };
            frame.paint_fine(fx + u, fy + v, [c[0], c[1], c[2], 255]);
        }
    }
}
