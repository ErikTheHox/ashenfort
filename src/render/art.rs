//! The UI's pieces. Panels, notes, buttons, recesses and the like are drawn
//! in code in the look of the owner's component library (2026-11-20,
//! `dokumentation/ui-art/component-library.png`): dark wood with a gold
//! trim, cream writing, its palette in `pal`. Pictures - goods, buildings,
//! signs - are PixelLab's (`tools/pixellab.py`), kept under `assets/ui/`,
//! decoded once and cropped to what is painted.

use super::Frame;
use std::cell::RefCell;
use std::collections::HashMap;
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

    /// Its top-left corner (`e` square) copied, mirrored, into the other three.
    fn mirrored_corner(mut self, e: i32) -> Sprite {
        let (w, h) = (self.w, self.h);
        for v in 0..e.min(h / 2) {
            for u in 0..e.min(w / 2) {
                let c = self.px[(v * w + u) as usize];
                for (x, y) in [(w - 1 - u, v), (u, h - 1 - v), (w - 1 - u, h - 1 - v)] {
                    self.px[(y * w + x) as usize] = c;
                }
            }
        }
        self
    }

    /// The dark ground round a piece cut from a picture made clear: from
    /// each corner inwards, while a pixel is darker than `dark`.
    fn cleared_outside(mut self, dark: u8) -> Sprite {
        let mut stack: Vec<(i32, i32)> = vec![(0, 0), (self.w - 1, 0), (0, self.h - 1), (self.w - 1, self.h - 1)];
        while let Some((x, y)) = stack.pop() {
            if x < 0 || y < 0 || x >= self.w || y >= self.h {
                continue;
            }
            let i = (y * self.w + x) as usize;
            let c = self.px[i];
            if c[3] == 0 || c[0].max(c[1]).max(c[2]) >= dark {
                continue;
            }
            self.px[i][3] = 0;
            stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        self
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }
}

/// How far in from each side a piece's corners reach (left/right, top/bottom).
pub const BUTTON_EDGE: (i32, i32) = (8, 5);

/// The component library's palette (its "Style & Palette" swatches).
pub mod pal {
    pub type Rgb = [u8; 3];
    pub const WOOD_DARK: Rgb = [0x2E, 0x1E, 0x14];
    pub const WOOD: Rgb = [0x5B, 0x34, 0x26];
    pub const WOOD_LIGHT: Rgb = [0x8B, 0x4F, 0x35];
    pub const TRIM: Rgb = [0xD3, 0x9B, 0x45];
    pub const TRIM_LIGHT: Rgb = [0xF3, 0xC8, 0x6E];
    pub const PANEL_DARK: Rgb = [0x3A, 0x24, 0x1B];
    pub const PANEL: Rgb = [0x6A, 0x3E, 0x2E];
    pub const TEXT: Rgb = [0xF8, 0xF1, 0xE6];
    pub const TEXT_DIM: Rgb = [0xC9, 0xB9, 0x9D];
    pub const ACCENT: Rgb = [0xE6, 0xB8, 0x51];
    pub const SUCCESS: Rgb = [0x6B, 0xCB, 0x6B];
    pub const WARNING: Rgb = [0xF2, 0xB4, 0x49];
    pub const DANGER: Rgb = [0xE2, 0x58, 0x58];
    pub const INFO: Rgb = [0x56, 0xA8, 0xF5];
    /// The outline round every piece, darker than the darkest wood.
    pub const EDGE: Rgb = [0x1A, 0x10, 0x0B];
    /// A piece that cannot be used: grey stone.
    pub const STONE: Rgb = [0x5E, 0x5C, 0x58];
}

/// How a piece is drawn: as it stands, lit (pointed at: brighter, ringed
/// in gold), pressed in (darker, its bevel turned over - also a plaque set
/// into a bar), or not to be used (grey stone).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Lit,
    Pressed,
    Disabled,
}

/// A window: dark planks in a wood frame with a gold trim and gold corner
/// brackets (the library's "Panel" in its "Frames & Corners").
pub fn panel_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    planks(frame, x + 2, y + 2, w - 4, h - 4, pal::PANEL_DARK);
    library_frame(frame, x, y, w, h, 3);
}

/// A small note: the lighter "Card" wood in a thinner frame.
pub fn note_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    planks(frame, x + 2, y + 2, w - 4, h - 4, pal::PANEL);
    library_frame(frame, x, y, w, h, 2);
}

/// The component library's frame (its "Frames & Corners": copper-wood
/// sides, a brass plate and a rivet at each corner - cut from
/// `dokumentation/ui-art/component-library.png`, `assets/ui/library/`),
/// its ring only, stretched round (x, y, w, h) with its corners whole: each
/// pixel of it `scale` fine pixels across (3 for a window, 2 for a note).
pub fn library_frame(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, scale: i32) {
    // The ring's pixels for a frame of each size, worked out once: the
    // minimap's is drawn every frame, a window's while it is up.
    thread_local! {
        static RINGS: RefCell<HashMap<(i32, i32, i32), Vec<(u16, u16, [u8; 4])>>> = RefCell::new(HashMap::new());
    }
    let d = frame.detail as i32;
    let (fx, fy, size) = (x * d, y * d, (w * d, h * d, scale));
    RINGS.with(|rings| {
        let mut rings = rings.borrow_mut();
        if rings.len() >= RINGS_KEPT && !rings.contains_key(&size) {
            rings.clear();
        }
        for &(u, v, c) in rings.entry(size).or_insert_with(|| library_ring(size.0, size.1, scale)).iter() {
            frame.paint_fine(fx + u as i32, fy + v as i32, c);
        }
    });
}

/// The pixels of `library_frame`'s ring for a frame `fw` x `fh` finer
/// pixels: where in the frame, and the colour.
fn library_ring(fw: i32, fh: i32, scale: i32) -> Vec<(u16, u16, [u8; 4])> {
    static FRAME: OnceLock<Sprite> = OnceLock::new();
    // (Its large top-left plate mirrored into every corner.)
    let s = FRAME.get_or_init(|| Sprite::load(include_bytes!("../../assets/ui/library/frame.png")).mirrored_corner(LIBRARY_FRAME_EDGE).cleared_outside(52));
    let (sw, sh) = (s.w * scale, s.h * scale);
    let edge = LIBRARY_FRAME_EDGE * scale;
    let (ex, ey) = (edge.min(fw / 2), edge.min(fh / 2));
    // (In the scaled piece: its corners as they are, its sides stretched.)
    let src = |p: i32, len: i32, size: i32, e: i32| -> i32 {
        if p < e {
            p
        } else if p >= len - e {
            size - (len - p)
        } else {
            e + (p - e) * (size - 2 * e).max(1) / (len - 2 * e).max(1)
        }
    };
    let mut ring = Vec::new();
    for v in 0..fh {
        let sv = src(v, fh, sh, ey) / scale;
        let in_v = v >= ey && v < fh - ey;
        for u in 0..fw {
            let in_u = u >= ex && u < fw - ex;
            // The ring only: what is inside it is the window's own - but
            // a corner's brass plate, which reaches in further, is kept.
            let su = src(u, fw, sw, ex) / scale;
            let (iu, iv) = (su.min(s.w - 1 - su), sv.min(s.h - 1 - sv));
            let c = s.at(su, sv);
            let inside = iu >= LIBRARY_FRAME_BAND && iv >= LIBRARY_FRAME_BAND;
            let plate = !in_u && !in_v && c[0].max(c[1]).max(c[2]) >= 110;
            if inside && !plate {
                continue;
            }
            if c[3] > 0 {
                ring.push((u as u16, v as u16, c));
            }
        }
    }
    ring
}

/// The library frame's corners (its brass plates), and its band, in its own pixels.
/// How many sizes of frame have their ring kept (`library_frame`).
const RINGS_KEPT: usize = 64;
const LIBRARY_FRAME_EDGE: i32 = 22;
const LIBRARY_FRAME_BAND: i32 = 9;

/// One pixel of a piece, its colour worked out in i32 and clamped.
fn put(frame: &mut Frame, x: i32, y: i32, c: [i32; 3]) {
    frame.put(x, y, [c[0].clamp(0, 255) as u8, c[1].clamp(0, 255) as u8, c[2].clamp(0, 255) as u8]);
}

fn rgb(c: pal::Rgb) -> [i32; 3] {
    [c[0] as i32, c[1] as i32, c[2] as i32]
}

fn add(c: pal::Rgb, d: i32) -> [i32; 3] {
    [c[0] as i32 + d, c[1] as i32 + d, c[2] as i32 + d * 2 / 3]
}

/// Planks of `wood`, standing side by side 14 pixels wide with a faint
/// seam between, a grain running down them - across the lines of writing
/// rather than along them, so no seam runs through a line.
fn planks(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, wood: pal::Rgb) {
    for u in 0..w {
        let (plank, k) = ((u + x).div_euclid(14), (u + x).rem_euclid(14));
        for v in 0..h {
            let c = if k == 0 {
                add(wood, -10)
            } else {
                // Long streaks down the plank, offset plank by plank.
                let streak = crate::rng::hash2((u + x) as u32, ((v + y) as u32 + plank as u32 * 7) / 13, 0x6D) & 7;
                add(wood, streak as i32 / 2 - 2)
            };
            put(frame, x + u, y + v, c);
        }
    }
}

/// A framed board: an outline, a wood band `band` pixels wide (lit along its
/// top and left, shaded along its bottom and right), a gold trim inside it
/// with a shadow under, gold brackets at the corners, and planks of `wood`
/// within.
pub fn board(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, band: i32, wood: pal::Rgb) {
    if w < 2 * band + 4 || h < 2 * band + 4 {
        return;
    }
    planks(frame, x + band + 2, y + band + 2, w - 2 * band - 4, h - 2 * band - 4, wood);
    for v in 0..h {
        for u in 0..w {
            let d = u.min(v).min(w - 1 - u).min(h - 1 - v);
            if d > band + 1 {
                continue;
            }
            // Lit from the top left: which side this pixel of the frame is on.
            let lit = u.min(v) == d;
            let c = if d == 0 {
                rgb(pal::EDGE)
            } else if d < band {
                let grain = (crate::rng::hash2((u + x) as u32 / 5, (v + y) as u32 / 5, 0x71) & 3) as i32;
                add(if lit { pal::WOOD_LIGHT } else { pal::WOOD }, grain * 3 - 4)
            } else if d == band {
                rgb(if lit { pal::TRIM_LIGHT } else { pal::TRIM })
            } else {
                rgb(pal::EDGE)
            };
            put(frame, x + u, y + v, c);
        }
    }
    // The corner brackets: gold over the band, `reach` along each side.
    let reach = band + 6;
    for (cx, cy, sx, sy) in [(0, 0, 1, 1), (w - 1, 0, -1, 1), (0, h - 1, 1, -1), (w - 1, h - 1, -1, -1)] {
        for a in 0..=reach {
            for b in 0..=band {
                for (u, v) in [(cx + sx * a, cy + sy * b), (cx + sx * b, cy + sy * a)] {
                    let edge = a == 0 || b == 0 || a == reach || b == band;
                    put(frame, x + u, y + v, rgb(if edge { pal::EDGE } else if b == 1 || a == 1 { pal::TRIM_LIGHT } else { pal::TRIM }));
                }
            }
        }
        // A rivet where the bracket's arms meet.
        put(frame, x + cx + sx * (band / 2 + 1), y + cy + sy * (band / 2 + 1), rgb(pal::WOOD_DARK));
    }
}

/// A piece that fills its whole box - a plank, a plaque - kept as it was
/// drawn: asked for again at the same place, it is laid from memory, a row
/// at a time (`Frame::blit_fine`), not worked out pixel by pixel again; the
/// bars and the build menu are the same pieces every frame. (A piece's
/// grain goes by where it lies, so its place is part of what it is.) Once
/// more than KEPT_BYTES are kept, all are let go.
fn kept(frame: &mut Frame, which: u8, (x, y, w, h): (i32, i32, i32, i32), draw: impl FnOnce(&mut Frame)) {
    // (The pieces by which, the frame's detail and the box; and their bytes in all.)
    thread_local! {
        static PIECES: RefCell<(HashMap<(u8, usize, i32, i32, i32, i32), Vec<[u8; 4]>>, usize)> = RefCell::new((HashMap::new(), 0));
    }
    let (d, key) = (frame.detail as i32, (which, frame.detail, x, y, w, h));
    if PIECES.with(|p| p.borrow().0.get(&key).map(|block| frame.blit_fine(x * d, y * d, (w * d) as usize, block)).is_some()) {
        return;
    }
    draw(frame);
    // (Only a piece drawn whole: none cut by the screen's edge or a window's.)
    if let Some(block) = frame.copy_fine((x, y, w, h)) {
        PIECES.with(|p| {
            let (pieces, bytes) = &mut *p.borrow_mut();
            if *bytes > KEPT_BYTES {
                pieces.clear();
                *bytes = 0;
            }
            *bytes += block.len() * 4;
            pieces.insert(key, block);
        });
    }
}
const KEPT_BYTES: usize = 32 << 20;

/// A plank button, as the library's buttons: lit when pointed at, darker and
/// turned in when pressed, grey when it cannot be used.
pub fn button_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone) {
    wood_box(frame, x, y, w, h, tone, false);
}

/// The same plank chosen: brighter, ringed in gold (a tab that is open).
pub fn chosen_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    wood_box(frame, x, y, w, h, Tone::Lit, true);
}

/// A plank (`button_box`, `chosen_box`): smooth wood with a faint grain, a
/// lit top edge and a shaded bottom (turned over when pressed), an outline
/// and a bronze rim - bright gold when lit or chosen - and a gold stud in
/// each corner.
pub fn wood_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone, chosen: bool) {
    if w >= 3 && h >= 3 {
        kept(frame, 1 + tone as u8 * 2 + chosen as u8, (x, y, w, h), |frame| draw_wood_box(frame, x, y, w, h, tone, chosen));
    }
}

fn draw_wood_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone, chosen: bool) {
    let (base, rim, stud) = match (tone, chosen) {
        (_, true) => ([0x94, 0x5C, 0x30], pal::TRIM_LIGHT, pal::TRIM_LIGHT),
        (Tone::Lit, _) => ([0x7A, 0x48, 0x30], pal::TRIM_LIGHT, pal::TRIM_LIGHT),
        (Tone::Plain, _) => (pal::PANEL, [0x9A, 0x66, 0x38], pal::TRIM),
        (Tone::Pressed, _) => ([0x40, 0x26, 0x1A], [0x8A, 0x5A, 0x30], pal::TRIM),
        (Tone::Disabled, _) => (pal::STONE, [0x7A, 0x78, 0x74], [0x8A, 0x88, 0x84]),
    };
    let (top, bottom) = if tone == Tone::Pressed { (-22, 14) } else { (30, -24) };
    let grey = tone == Tone::Disabled;
    for v in 0..h {
        for u in 0..w {
            let grain = ((crate::rng::hash2((v + y) as u32 / 2, (u + x) as u32 / 9, 0x6D) & 7) as i32 - 3) * if grey { 1 } else { 2 };
            let c = if v == 1 { add(base, top) } else if v == h - 2 { add(base, bottom) } else { add(base, grain) };
            put(frame, x + u, y + v, c);
        }
    }
    // The outline, and inside it the rim (two pixels when lit or chosen).
    let mut ring = |k: i32, c: [i32; 3]| {
        for u in k..w - k {
            put(frame, x + u, y + k, c);
            put(frame, x + u, y + h - 1 - k, c);
        }
        for v in k..h - k {
            put(frame, x + k, y + v, c);
            put(frame, x + w - 1 - k, y + v, c);
        }
    };
    ring(0, rgb(pal::EDGE));
    if w >= 6 && h >= 6 {
        ring(1, rgb(rim));
        if chosen || tone == Tone::Lit {
            ring(2, add(rim, -40));
        }
    }
    // A stud in each corner, lit on its top left.
    if w >= 12 && h >= 10 {
        for (cu, cv) in [(3, 3), (w - 5, 3), (3, h - 5), (w - 5, h - 5)] {
            put(frame, x + cu, y + cv, add(stud, 20));
            put(frame, x + cu + 1, y + cv, rgb(stud));
            put(frame, x + cu, y + cv + 1, rgb(stud));
            put(frame, x + cu + 1, y + cv + 1, add(stud, -70));
        }
    }
}

/// A recess - a field to type in, a bar's groove: near-black wood, its
/// top and left in shadow, a bronze rim (gold when lit, grey when it cannot
/// be used), as the library's text inputs.
pub fn slot_box(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, tone: Tone) {
    if w < 3 || h < 3 {
        return;
    }
    let rim = match tone {
        Tone::Lit => pal::TRIM_LIGHT,
        Tone::Disabled => [0x7A, 0x78, 0x74],
        _ => [0x8A, 0x5A, 0x30],
    };
    let inside = if tone == Tone::Disabled { [0x3A, 0x38, 0x36] } else { [0x24, 0x18, 0x11] };
    for v in 0..h {
        for u in 0..w {
            let c = if u == 0 || v == 0 || u == w - 1 || v == h - 1 {
                rgb(rim)
            } else if u == 1 || v == 1 {
                add(inside, -12)
            } else {
                rgb(inside)
            };
            put(frame, x + u, y + v, c);
        }
    }
}

/// Each good's icon as generated (64x64), in the order of `Cargo::ALL`.
const GOODS: [&[u8]; crate::config::GOODS] = [
    include_bytes!("../../assets/ui/goods/mushroom.png"), // Food (forage) shows as a mushroom (the owner, 2026-11-26; bread till then).
    include_bytes!("../../assets/ui/goods/wood.png"),
    include_bytes!("../../assets/ui/goods/stone.png"),
    include_bytes!("../../assets/ui/goods/coal.png"),
    include_bytes!("../../assets/ui/goods/iron_ingots.png"),
    include_bytes!("../../assets/ui/goods/hemp.png"),
    include_bytes!("../../assets/ui/goods/honey.png"),
    include_bytes!("../../assets/ui/goods/meat.png"),
    include_bytes!("../../assets/ui/goods/hides.png"),
    include_bytes!("../../assets/ui/goods/grain.png"),
    include_bytes!("../../assets/ui/goods/flour.png"),
    include_bytes!("../../assets/ui/goods/bread.png"),
    include_bytes!("../../assets/ui/goods/tools.png"),
    include_bytes!("../../assets/ui/goods/yarn.png"),
    include_bytes!("../../assets/ui/goods/fish.png"),
    include_bytes!("../../assets/ui/goods/potatoes.png"),
    include_bytes!("../../assets/ui/goods/ale.png"),
    include_bytes!("../../assets/ui/goods/hay.png"),
    include_bytes!("../../assets/ui/goods/barrels.png"),
    include_bytes!("../../assets/ui/goods/carts.png"),
    include_bytes!("../../assets/ui/goods/horse_carts.png"),
    include_bytes!("../../assets/ui/goods/bows.png"),
    include_bytes!("../../assets/ui/goods/arrows.png"),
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
    include_bytes!("../../assets/ui/goods/bricks.png"),
    include_bytes!("../../assets/ui/goods/wood_spears.png"),
    include_bytes!("../../assets/ui/goods/wood_shields.png"),
    include_bytes!("../../assets/ui/goods/sulphur.png"),
    include_bytes!("../../assets/ui/goods/black_powder.png"),
    include_bytes!("../../assets/ui/goods/cannons.png"),
    include_bytes!("../../assets/ui/goods/fire_shells.png"),
    include_bytes!("../../assets/ui/goods/crystals.png"),
    include_bytes!("../../assets/ui/goods/rune_stones.png"),
    include_bytes!("../../assets/ui/goods/thunder_shells.png"),
    include_bytes!("../../assets/ui/goods/horse_armour.png"),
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
/// `tools/building_icons.txt`), painted at 56x56: `BUILDING_ICON` pixels of the layout, one
/// finer pixel to a painted one.
/// The pictures, each by its name (`BUILDING_NAMES`, the file's), looked up
/// by name (`ui::menu_picture`) - their order no longer the menu's (the
/// owner, 2026-11-26: the menu reordered, the bridge showed a graveyard).
macro_rules! building_pictures {
    ($($name:literal),* $(,)?) => {
        const BUILDINGS: [&[u8]; [$($name),*].len()] = [$(include_bytes!(concat!("../../assets/ui/buildings/", $name, ".png"))),*];
        pub const BUILDING_NAMES: [&str; [$($name),*].len()] = [$($name),*];
    };
}
building_pictures!(
    "house",
    "town_house",
    "fire_pit",
    "alehouse",
    "market",
    "farm",
    "forager",
    "mushroom_farm",
    "hunter",
    "hay_cutter",
    "sheep_farm",
    "pig_farm",
    "fishery",
    "mill",
    "bakery",
    "brewery",
    "woodcutter",
    "clay_pit",
    "quarry",
    "coal_mine",
    "iron_mine",
    "sulphur_mine",
    "crystal_mine",
    "smithy",
    "carpenter",
    "smelter",
    "charcoal",
    "tannery",
    "spinner",
    "weaver",
    "tile_kiln",
    "horse_farm",
    "logistics",
    "barn",
    "yard",
    "small_yard",
    "armory",
    "arrow_supply",
    "explosive_storage",
    "bridge",
    "fire_brigade",
    "town_planner",
    "paving_yard",
    "mason",
    "clear",
    "woodwright",
    "weaponsmith",
    "arrowsmith",
    "leatherworker",
    "powder_maker",
    "cannon_maker",
    "bomb_forge",
    "stone_circle",
    "garrison",
    "stone_wall",
    "moat",
    "stakes",
    "powder_mine",
    "gatehouse",
    "tower",
    "ballista",
    "training_ground",
    "ramparts",
    "cannon_tower",
    "mage_tower",
    "thunder_mortar",
    "town_hall",
);
pub const BUILDING_ICON: i32 = 14;

/// The build menu's tab pictures (`assets/ui/tabs/`, `tools/tab_icons.txt`), in its order.
const TABS: [&[u8]; 10] = [
    include_bytes!("../../assets/ui/tabs/homes.png"),
    include_bytes!("../../assets/ui/tabs/harvest.png"),
    include_bytes!("../../assets/ui/tabs/kitchens.png"),
    include_bytes!("../../assets/ui/tabs/resources.png"),
    include_bytes!("../../assets/ui/tabs/industry.png"),
    include_bytes!("../../assets/ui/tabs/storage.png"),
    include_bytes!("../../assets/ui/tabs/town.png"),
    include_bytes!("../../assets/ui/tabs/arms.png"),
    include_bytes!("../../assets/ui/tabs/military.png"),
    include_bytes!("../../assets/ui/tabs/walls.png"),
];
/// The left-hand buttons' pictures (`assets/ui/side/`, `tools/side_icons.txt`):
/// the town hall (the town screen), statistics, the war panel, help; and the
/// settings' gear.
const SIDE: [&[u8]; 5] = [
    include_bytes!("../../assets/ui/side/hall.png"),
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

/// A build menu tab's picture at any size (the minimap's home: the Homes tab's house).
pub fn tab_icon_sized(frame: &mut Frame, i: usize, x: i32, y: i32, size: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &TABS, 32)[i], x, y, size);
}

/// A left-hand button's picture, its top left at (x, y).
pub fn side_icon(frame: &mut Frame, i: usize, x: i32, y: i32, size: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &SIDE, 32)[i], x, y, size);
}

/// A build menu entry's picture (by its place in `BUILDING_NAMES`), its top left at (x, y).
pub fn building_icon(frame: &mut Frame, i: usize, x: i32, y: i32) {
    static ICONS: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&ICONS, &BUILDINGS, BUILDING_ICON * crate::config::UI_DETAIL as i32)[i], x, y, BUILDING_ICON);
}

/// The size the top bar's icons take: half the goods icons', so 32x32 finer
/// pixels, each the most common colour of a 2x2 patch as painted.
pub const TOP_ICON: i32 = 8;
const TOP_FINE: i32 = TOP_ICON * crate::config::UI_DETAIL as i32;

/// The top bar's own pictures (`assets/ui/top/`, from `tools/top_icons.txt`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pic {
    /// The market's stall (its building's picture): a gold coin pile till
    /// 2026-12-02, when gold was taken out (the owner's).
    Market,
    People,
    NoWork,
    Bed,
    Homeless,
    Skull,
    Necromancer,
    /// A horse, for the raiders' (the horse farm's picture).
    Horse,
}

const PICS: [&[u8]; 8] = [
    include_bytes!("../../assets/ui/buildings/market.png"),
    include_bytes!("../../assets/ui/top/people.png"),
    include_bytes!("../../assets/ui/top/no_work.png"),
    include_bytes!("../../assets/ui/top/bed.png"),
    include_bytes!("../../assets/ui/top/homeless.png"),
    include_bytes!("../../assets/ui/top/skull.png"),
    include_bytes!("../../assets/ui/top/necromancer.png"),
    include_bytes!("../../assets/ui/buildings/horse_farm.png"),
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
    pic_faded(frame, which, x, y, 255);
}

/// `pic`, see-through: `a` of 255 as it is, 0 not there at all.
pub fn pic_faded(frame: &mut Frame, which: Pic, x: i32, y: i32, a: u32) {
    static PIECES: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon_faded(frame, &fitted(&PIECES, &PICS, TOP_FINE)[which as usize], x, y, TOP_ICON, a);
}

/// One of the top bar's pictures at a good's icon's size, `ICON` square (a
/// tower's kills by its chart: the skull).
pub fn pic_large(frame: &mut Frame, which: Pic, x: i32, y: i32) {
    static PIECES: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&PIECES, &PICS, ICON_FINE)[which as usize], x, y, ICON);
}

/// The troops' pictures, in `war::Arm` order (`assets/ui/troops/`, from
/// `tools/troop_icons.txt`; the owner, 2026-12-01).
const TROOPS: [&[u8]; 4] = [include_bytes!("../../assets/ui/troops/bowman.png"), include_bytes!("../../assets/ui/troops/swordsman.png"), include_bytes!("../../assets/ui/troops/militia.png"), include_bytes!("../../assets/ui/troops/raider.png")];

/// A troop's picture (by `war::Arm`), at a good's icon's size, `ICON` square.
pub fn troop_icon(frame: &mut Frame, arm: usize, x: i32, y: i32) {
    static PIECES: OnceLock<Vec<Sprite>> = OnceLock::new();
    icon(frame, &fitted(&PIECES, &TROOPS, ICON_FINE)[arm], x, y, ICON);
}

/// `s` drawn `size` pixels square, its top left at (x, y), into the finer pixels.
fn icon(frame: &mut Frame, s: &Sprite, x: i32, y: i32, size: i32) {
    icon_faded(frame, s, x, y, size, 255);
}

/// `icon`, see-through: `a` of 255 as it is.
fn icon_faded(frame: &mut Frame, s: &Sprite, x: i32, y: i32, size: i32, a: u32) {
    let side = size * frame.detail as i32;
    let (fx, fy) = (x * frame.detail as i32, y * frame.detail as i32);
    // (The piece's pixel under each finer one - `u * s.w / side`, and so
    // down - stepped along, not divided out for every pixel.)
    let (mut sv, mut left_v) = (0, 0);
    for v in 0..side {
        let (mut su, mut left_u) = (0, 0);
        for u in 0..side {
            let c = s.at(su, sv);
            frame.paint_fine(fx + u, fy + v, [c[0], c[1], c[2], (c[3] as u32 * a / 255) as u8]);
            left_u += s.w;
            while left_u >= side {
                (left_u, su) = (left_u - side, su + 1);
            }
        }
        left_v += s.h;
        while left_v >= side {
            (left_v, sv) = (left_v - side, sv + 1);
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
    Cold,
    Disabled,
}

const SIGNS: [&[u8]; 6] = [
    include_bytes!("../../assets/ui/status/fire.png"),
    include_bytes!("../../assets/ui/status/damaged.png"),
    include_bytes!("../../assets/ui/status/no_workers.png"),
    include_bytes!("../../assets/ui/status/full.png"),
    include_bytes!("../../assets/ui/status/cold.png"),
    include_bytes!("../../assets/ui/status/disabled.png"),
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

/// A small one-colour picture from rows of '#' (the library's check, cross,
/// arrow, plus and minus), its top left at (x, y).
pub fn glyph(frame: &mut Frame, rows: &[&str], x: i32, y: i32, c: pal::Rgb) {
    for (v, row) in rows.iter().enumerate() {
        for (u, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                frame.put(x + u as i32, y + v as i32, c);
            }
        }
    }
}

/// The red of pulling down: stronger than the palette's danger, which
/// reads as a warning; and its light, for the cross's core.
pub const PULL_DOWN: pal::Rgb = [0xE6, 0x1E, 0x1E];
pub const PULL_DOWN_LIGHT: pal::Rgb = [0xFF, 0x78, 0x6A];

/// The demolish tool's cross (the owner, 2026-11-24: "more red, directly
/// on the cursor ... a strong X at least" - the pick's picture beside the
/// cursor was too discreet): a bold red X centred on (cx, cy), its arms
/// `r` out, three pixels thick, edged dark so it reads on grass, roofs and
/// snow alike.
pub fn pull_down_cross(frame: &mut Frame, cx: i32, cy: i32, r: i32) {
    for (thick, colour) in [(2, pal::EDGE), (1, PULL_DOWN)] {
        for t in -r..=r {
            // (The dark edge a pixel past each arm's end too.)
            for d in -thick..=thick {
                for (x, y) in [(t + d, t), (t, t + d), (t + d, -t), (t, -t + d)] {
                    frame.put(cx + x, cy + y, colour);
                }
            }
        }
    }
    // (A lighter line down the middle of each arm: it catches the eye.)
    for t in -(r - 1)..r {
        frame.put(cx + t, cy + t, PULL_DOWN_LIGHT);
        frame.put(cx + t, cy - t, PULL_DOWN_LIGHT);
    }
}

pub const CHECK: [&str; 6] = ["......#", ".....##", "#...##.", "##.##..", ".###...", "..#...."];
pub const CROSS: [&str; 5] = ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"];
/// A pushpin: its head, the plate under it and the needle.
pub const PIN: [&str; 6] = [".###.", ".###.", ".###.", "#####", "..#..", "..#.."];
/// An eye: its lids and the pupil (a company shown on the map).
pub const EYE: [&str; 5] = ["..#####..", ".#..#..#.", "#..###..#", ".#..#..#.", "..#####.."];
pub const ARROW_DOWN: [&str; 3] = ["#####", ".###.", "..#.."];
pub const ARROW_UP: [&str; 3] = ["..#..", ".###.", "#####"];
pub const PLUS: [&str; 5] = ["..#..", "..#..", "#####", "..#..", "..#.."];
pub const MINUS: [&str; 1] = ["#####"];
/// A warning: a gold triangle with a dark mark in it (`warning`).
const TRIANGLE: [&str; 8] = ["....#....", "...###...", "...###...", "..#####..", "..#####..", ".#######.", ".#######.", "#########"];

/// The warning sign: a gold triangle, outlined, a dark "!" in it; 9 x 8.
pub fn warning(frame: &mut Frame, x: i32, y: i32) {
    glyph(frame, &TRIANGLE, x, y, pal::WARNING);
    for v in 3..6 {
        frame.put(x + 4, y + v, pal::EDGE);
    }
    frame.put(x + 4, y + 7, pal::EDGE);
}

/// A square badge `size` across in `colour`, as the library's status
/// badges: an outline, lit along its top and left, shaded along its bottom
/// and right.
pub fn badge_box(frame: &mut Frame, x: i32, y: i32, size: i32, colour: pal::Rgb) {
    for v in 0..size {
        for u in 0..size {
            let c = if u == 0 || v == 0 || u == size - 1 || v == size - 1 {
                rgb(pal::EDGE)
            } else if u == 1 || v == 1 {
                add(colour, 40)
            } else if u == size - 2 || v == size - 2 {
                add(colour, -40)
            } else {
                rgb(colour)
            };
            put(frame, x + u, y + v, c);
        }
    }
}

const BADGE_GREEN: pal::Rgb = [0x3C, 0x8A, 0x3C];
const BADGE_RED: pal::Rgb = [0xB8, 0x3A, 0x2A];
const BADGE_BLUE: pal::Rgb = [0x2E, 0x78, 0xC8];
const INFO_I: [&str; 6] = ["#", ".", "#", "#", "#", "#"];

/// A green plank button (OK): green wood, a lit top edge and a shaded
/// bottom, an outline and a bronze rim - gold when lit.
pub fn green_button(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, lit: bool) {
    let base: pal::Rgb = if lit { [0x4E, 0xA2, 0x4E] } else { BADGE_GREEN };
    for v in 0..h {
        for u in 0..w {
            let edge = u == 0 || v == 0 || u == w - 1 || v == h - 1;
            let rim = u == 1 || v == 1 || u == w - 2 || v == h - 2;
            let c = if edge { rgb(pal::EDGE) } else if rim { rgb(if lit { pal::TRIM_LIGHT } else { pal::TRIM }) } else if v == 2 { add(base, 30) } else if v == h - 3 { add(base, -24) } else { rgb(base) };
            put(frame, x + u, y + v, c);
        }
    }
}

/// The check on a green badge, 10 x 10 (a notice that went well, "OK").
pub fn ok_sign(frame: &mut Frame, x: i32, y: i32) {
    badge_box(frame, x, y, 10, BADGE_GREEN);
    glyph(frame, &CHECK, x + 2, y + 2, pal::TEXT);
}

/// A cross on a red badge, 10 x 10 (something wrong, or "no").
pub fn danger_sign(frame: &mut Frame, x: i32, y: i32) {
    badge_box(frame, x, y, 10, BADGE_RED);
    glyph(frame, &CROSS, x + 3, y + 3, pal::TEXT);
}

/// An "i" on a blue badge, 10 x 10 (something to know).
pub fn info_sign(frame: &mut Frame, x: i32, y: i32) {
    badge_box(frame, x, y, 10, BADGE_BLUE);
    glyph(frame, &INFO_I, x + 4, y + 2, pal::TEXT);
    frame.put(x + 5, y + 4, pal::TEXT);
}

/// A count on a small gold-rimmed plaque, its top left at (x, y), as the
/// library's "12" badge.
pub fn count_badge(frame: &mut Frame, x: i32, y: i32, n: u32) {
    let label = n.to_string();
    let w = crate::render::font::text_width(&label) + 5;
    let h = crate::render::font::CHAR_H + 4;
    slot_box(frame, x, y, w, h, Tone::Lit);
    crate::render::font::text(frame, x + 3, y + 2, &label, pal::TEXT);
}

/// The plate a status sign stands on over the dimmed world: dark, ringed in
/// `rim` (red for what burns or is down, gold for the rest).
pub fn sign_plate(frame: &mut Frame, x: i32, y: i32, size: i32, rim: pal::Rgb) {
    frame.rect(x, y, size, size, [0x24, 0x18, 0x11]);
    frame.outline(x, y, size, size, rim);
    frame.outline(x - 1, y - 1, size + 2, size + 2, pal::EDGE);
}

/// A slider: a groove `w` long, gold up to `value` (0 to 1), and a gold knob
/// there, 7 x 11, its top at `y`; the knob lighter when pointed at.
pub fn slider(frame: &mut Frame, x: i32, y: i32, w: i32, value: f32, lit: bool) {
    slot_box(frame, x, y + 3, w, 5, Tone::Plain);
    let fill = ((w - 2) as f32 * value.clamp(0.0, 1.0)).round() as i32;
    frame.rect(x + 1, y + 4, fill, 3, pal::TRIM);
    frame.rect(x + 1, y + 4, fill, 1, pal::TRIM_LIGHT);
    let kx = x + 1 + fill - 3;
    frame.rect(kx, y, 7, 11, if lit { pal::TRIM_LIGHT } else { pal::TRIM });
    frame.rect(kx + 1, y + 1, 5, 1, pal::TRIM_LIGHT);
    frame.rect(kx + 1, y + 9, 5, 1, [0x9A, 0x66, 0x38]);
    frame.outline(kx, y, 7, 11, pal::EDGE);
    frame.rect(kx + 3, y + 3, 1, 5, [0x9A, 0x66, 0x38]);
}

/// A toggle, 18 x 9: a rounded track, gold with the knob at the right when
/// on, dark with it at the left when off.
pub fn toggle(frame: &mut Frame, x: i32, y: i32, on: bool, lit: bool) {
    let track = if on { pal::TRIM } else { [0x30, 0x24, 0x1C] };
    // The track, its ends rounded off.
    for v in 0..9 {
        let cut = if v == 0 || v == 8 { 2 } else if v == 1 || v == 7 { 1 } else { 0 };
        for u in cut..18 - cut {
            let edge = v == 0 || v == 8 || u == cut || u == 17 - cut;
            frame.put(x + u, y + v, if edge { pal::EDGE } else { track });
        }
    }
    // The knob: a round of light gold or grey.
    let kx = if on { x + 10 } else { x + 1 };
    let knob = if on { pal::TEXT } else if lit { pal::TEXT_DIM } else { [0x8A, 0x84, 0x7C] };
    for v in 1..8 {
        let cut = if v == 1 || v == 7 { 2 } else if v == 2 || v == 6 { 1 } else { 0 };
        for u in cut..7 - cut {
            frame.put(kx + u, y + v, knob);
        }
    }
}

/// A checkbox, 10 x 10: a recess rimmed in the buttons' bronze (warm gold
/// when pointed at, not the fields' pale gold: the owner, 2026-12-06), a
/// green check in it when ticked.
pub fn checkbox(frame: &mut Frame, x: i32, y: i32, on: bool, lit: bool) {
    slot_box(frame, x, y, 10, 10, Tone::Plain);
    frame.outline(x, y, 10, 10, if lit { pal::TRIM } else { [0x9A, 0x66, 0x38] });
    if on {
        glyph(frame, &CHECK, x + 2, y + 2, pal::SUCCESS);
    }
}

/// A dropdown's box: a recess `w` x `h` with a gold arrow at its right;
/// the writing is the caller's.
pub fn dropdown(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32, lit: bool) {
    slot_box(frame, x, y, w, h, if lit { Tone::Lit } else { Tone::Plain });
    glyph(frame, &ARROW_DOWN, x + w - 9, y + (h - 3) / 2, pal::TRIM_LIGHT);
}

/// A plaque set into the HUD, as the library's "common widgets": an
/// outline, a gold rim lit along its top and left, a dark inset within it,
/// a gold stud in each corner - the top bar's figures, the clock, the
/// build menu's board.
pub fn plaque(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    if w >= 6 && h >= 6 {
        kept(frame, 0, (x, y, w, h), |frame| draw_plaque(frame, x, y, w, h));
    }
}

fn draw_plaque(frame: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    planks(frame, x + 3, y + 3, w - 6, h - 6, [0x2A, 0x1B, 0x13]);
    for v in 0..h {
        for u in 0..w {
            let d = u.min(v).min(w - 1 - u).min(h - 1 - v);
            let lit = u.min(v) == d;
            let c = match d {
                0 => rgb(pal::EDGE),
                1 => rgb(if lit { pal::TRIM_LIGHT } else { pal::TRIM }),
                2 => rgb(pal::EDGE),
                _ => continue,
            };
            put(frame, x + u, y + v, c);
        }
    }
    for (cu, cv) in [(1, 1), (w - 3, 1), (1, h - 3), (w - 3, h - 3)] {
        put(frame, x + cu, y + cv, add(pal::TRIM_LIGHT, 20));
        put(frame, x + cu + 1, y + cv, rgb(pal::TRIM_LIGHT));
        put(frame, x + cu, y + cv + 1, rgb(pal::TRIM_LIGHT));
        put(frame, x + cu + 1, y + cv + 1, rgb(pal::TRIM));
    }
}
