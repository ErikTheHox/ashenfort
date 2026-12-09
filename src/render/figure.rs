//! A grown villager at full zoom: four pixels across the shoulders and three
//! deep, seen from straight above, facing one of four ways, with a tool swung
//! frame by frame.

use super::Frame;
use super::palette::Rgb;

/// What a villager's hands are doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Stand,
    /// Arms swinging: one hand forward, then the other.
    Walk,
    /// An axe turned from behind the right shoulder to straight ahead,
    /// gathering speed, and lifted back: a woodcutter at a tree (`chop`).
    Chop,
    /// A short hammer: a builder on a site.
    Hammer,
    /// A sword swept from the right side across to the left.
    Slash,
    /// A bow drawn, an arrow on the string, and loosed.
    Shoot,
    /// Seed cast from the right hand: forward, out to the side and back.
    Sow,
    /// A scythe swept low from right to left: mowing or reaping.
    Mow,
    /// Both hands on a handle, pushed down and let up: bellows or a pump.
    Pump,
    /// A hand turning a handle round: a grindstone or a windlass.
    Crank,
    /// A blade drawn back and forth: sawing, or a plane.
    Saw,
    /// A paddle stirred round: a vat or a tanning pit.
    Stir,
    /// Short strokes side to side: scraping a hide.
    Scrape,
    /// A spade driven down and a spadeful lifted: digging.
    Dig,
    /// A knife drawn in short strokes toward the body: fletching.
    Whittle,
    /// A long paddle pushed in and drawn out: a baker's peel at the oven.
    Peel,
    /// Both hands pressed down and drawn back: kneading.
    Knead,
    /// A fork lifted from the ground over the shoulder: pitching hay.
    Pitch,
}

/// What a soldier carries: nothing, a bow in the left hand, or a sword
/// with a shield on the left arm.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kit {
    None,
    Bow,
    Sword,
    /// A wooden spear held upright, and a wooden shield if there is one
    /// (the militia's, 2026-11-26).
    Spear(bool),
    /// A mage's staff: drawn by the frame as a spear without its shield;
    /// painted, a staff of its own.
    Staff,
    /// A miner's pick, swung as an axe is (`Act::Chop`): the frame draws the
    /// stroke alone; painted, the pick's picture where a woodcutter's is the
    /// axe's.
    Pick,
}

impl Act {
    /// Frames in one loop, and frames per second.
    pub fn frames(self) -> (u32, f32) {
        match self {
            Act::Stand => (1, 1.0),
            Act::Walk => (2, 5.0),
            Act::Chop => (CHOP.len() as u32, 10.0),
            Act::Hammer => (HAMMER.len() as u32, 4.0),
            Act::Slash => (SLASH.len() as u32, 10.0),
            Act::Shoot => (2, 2.0),
            Act::Sow => (SOW.len() as u32, 4.0),
            Act::Mow => (MOW.len() as u32, 3.0),
            Act::Pump => (PUMP.len() as u32, 3.0),
            Act::Crank => (CRANK.len() as u32, 6.0),
            Act::Saw => (SAW.len() as u32, 5.0),
            Act::Stir => (STIR.len() as u32, 3.0),
            Act::Scrape => (SCRAPE.len() as u32, 6.0),
            Act::Dig => (DIG.len() as u32, 3.0),
            Act::Whittle => (WHITTLE.len() as u32, 5.0),
            Act::Peel => (PEEL.len() as u32, 2.0),
            Act::Knead => (KNEAD.len() as u32, 4.0),
            Act::Pitch => (PITCH.len() as u32, 3.0),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Figure {
    /// 0 south, 1 east, 2 north, 3 west.
    pub face: u8,
    pub act: Act,
    /// Which frame of the act.
    pub step: u32,
    pub head: Rgb,
    pub body: Rgb,
    /// What is held in front in both hands, if anything.
    pub load: Option<Rgb>,
    /// The watch's lamp, carried in the left hand.
    pub lamp: bool,
    pub kit: Kit,
}

/// An adult facing south and facing east: `o` head, `#` shoulders, `R` the
/// right hand (it holds the tool), `h` the left, `c` where a load is carried,
/// and `r` and `l` the right and left hands swung back while walking.
/// North and west are these turned half round.
const SOUTH: [&str; 3] = ["rool", "#oo#", "Rcch"];
const EAST: [&str; 4] = ["l#h", "ooc", "ooc", "r#R"];
/// One step forward for each facing. The right-hand side is (-y, x) of it.
const FORWARD: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

/// Each frame of a swing: the tool's direction in the villager's own terms
/// (to their right, forward: each -1, 0 or 1) and its length in pixels. The
/// last pixel is the axe's or hammer's head.
///
/// The axe's: `chop` at the start of each of its eight frames, to the nearest
/// eighth of a turn (a diagonal a pixel shorter, so as long) - the blow, the
/// lift, the top held, then right, ahead-right and the blow again.
const CHOP: [(i32, i32, i32); 8] = [(0, 1, 3), (1, 0, 3), (1, -1, 2), (1, -1, 2), (1, -1, 2), (1, -1, 2), (1, 0, 3), (1, 1, 2)];
const HAMMER: [(i32, i32, i32); 2] = [(0, -1, 1), (0, 1, 2)];
const SLASH: [(i32, i32, i32); 5] = [(1, 0, 4), (1, 1, 3), (0, 1, 4), (-1, 1, 3), (-1, 0, 4)];
const SOW: [(i32, i32, i32); 3] = [(0, 1, 1), (1, 1, 2), (1, 0, 2)];
const MOW: [(i32, i32, i32); 3] = [(1, 1, 3), (0, 1, 4), (-1, 1, 3)];
const PUMP: [(i32, i32, i32); 2] = [(0, 1, 2), (0, 1, 1)];
const CRANK: [(i32, i32, i32); 4] = [(1, 0, 1), (1, 1, 1), (0, 1, 1), (-1, 1, 1)];
const SAW: [(i32, i32, i32); 2] = [(0, 1, 3), (0, 1, 1)];
const STIR: [(i32, i32, i32); 4] = [(1, 1, 3), (0, 1, 3), (-1, 1, 3), (0, 1, 2)];
const SCRAPE: [(i32, i32, i32); 2] = [(1, 1, 2), (-1, 1, 2)];
const DIG: [(i32, i32, i32); 3] = [(0, 1, 3), (0, 1, 2), (1, 0, 3)];
const WHITTLE: [(i32, i32, i32); 2] = [(0, 1, 2), (0, 1, 1)];
const PEEL: [(i32, i32, i32); 2] = [(0, 1, 5), (0, 1, 3)];
const KNEAD: [(i32, i32, i32); 2] = [(0, 1, 1), (0, 1, 2)];
const PITCH: [(i32, i32, i32); 3] = [(0, 1, 3), (1, 1, 3), (1, -1, 3)];

const SKIN: Rgb = [204, 164, 124];
/// A load of wood: logs (painted, a log bundle: `painted.rs`).
pub const WOOD_LOAD: Rgb = [126, 92, 58];
/// The other loads with a painted picture of their own (2026-12-07): a
/// basket of food, meat, fish, a roll of leather, a block of stone, a
/// bucket in a bucket line, all a family owns in a bundle, and a smith's bar
/// or work; any other good a sack tinted to its colour. The frame draws
/// each as a lump of its colour.
pub const FOOD_LOAD: Rgb = [176, 128, 74];
pub const MEAT_LOAD: Rgb = [150, 62, 52];
pub const FISH_LOAD: Rgb = [170, 184, 192];
pub const LEATHER_LOAD: Rgb = [150, 96, 56];
pub const STONE_LOAD: Rgb = [140, 138, 132];
pub const BUCKET_LOAD: Rgb = [96, 140, 180];
pub const BUNDLE_LOAD: Rgb = [198, 170, 120];
pub const BAR_LOAD: Rgb = [150, 92, 70];
const SHIELD: Rgb = [150, 44, 40];
const SHIELD_RIM: Rgb = [220, 180, 80];
const BOW: Rgb = [150, 104, 58];
const STRING: Rgb = [220, 214, 196];
const SHAFT: Rgb = [112, 82, 52];
/// A wooden spear's fire-hardened point.
const SPEAR_TIP: Rgb = [58, 42, 30];
const STEEL: Rgb = [184, 186, 192];
const IRON: Rgb = [72, 72, 78];
const SEED: Rgb = [214, 196, 120];

/// One step forward from where the villager stands, in the direction it faces.
pub fn forward(face: u8) -> (i32, i32) {
    FORWARD[face as usize % 4]
}

/// A figure the painted window draws over the frame (`painted.rs`,
/// `Painted::people`) instead of the frame: at world (x, y), turned to
/// `heading` (radians, 0 east, y down), `t` how far into its frame, `look`
/// which parts it is made of.
#[derive(Clone, Copy)]
pub struct Painted {
    pub x: f32,
    pub y: f32,
    pub heading: f32,
    pub t: f32,
    pub look: Look,
    pub fig: Figure,
}

/// Which painted parts a figure is made of (`painted.rs`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// A villager, a militiaman too: the linen body tinted to the figure's
    /// body colour, the hair to its head's.
    Villager,
    /// A plain skeleton: bone, a rusted blade.
    Skeleton,
    /// A soldier, the watch or a mage: `head` the hair, an iron cap or a
    /// hood (tinted to the figure's head colour); over the body (tinted to
    /// its body colour) `armour` 1 leather, 2 mail, as `war::Soldier`'s.
    Soldier { head: Head, armour: u8 },
    /// One of the armoured dead: bone under a rusted helm and rusted
    /// plate, a rusted blade.
    Armoured,
    /// The necromancer: a dark hood and a ragged robe (tinted to the
    /// figure's head and body colours), bony hands, a staff with a pale
    /// green light at its head, flaring while it raises the fallen (its
    /// act then `Slash`, the staff thrust out).
    Necromancer,
}

/// A painted soldier's head (`Look::Soldier`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Head {
    Hair,
    Helm,
    Hood,
}

/// A sheep, pig or cow of a pen or pasture, a horse, or a cart, handed to
/// the painting at the nearest view (`Painted::beasts`, the owner,
/// 2026-12-06) instead of the frame's few pixels: at world (x, y), turned to
/// `heading` (radians, 0 east, y down; a cart's shafts that way); `kind` 0 a
/// sheep, 1 a pig, 2 a cow, 3 a horse (`HORSE`), or a cart (`WAGON` on);
/// `pick` which of an animal's two pictures; `scale` its size over its
/// kind's (a horse in a cart's shafts is larger than one in a pen, as the
/// frame's); `load` what lies in a cart's bed, in its colour (`WOOD_LOAD`
/// logs), if it shows. The dead's beasts too (2026-12-07, `HOUND` on):
/// `lift` how high a crow flies over its shadow, world pixels; `club` how
/// far a giant's club has come down (0 held up over its shoulder, 1 struck).
#[derive(Clone, Copy)]
pub struct Beast {
    pub x: f32,
    pub y: f32,
    pub heading: f32,
    pub kind: u8,
    pub pick: u8,
    pub scale: f32,
    pub load: Option<Rgb>,
    pub lift: f32,
    pub club: f32,
}

/// `Beast::kind`: a horse; the carts - a horse cart, the settlers' covered
/// wagon, the fire brigade's fire wagon, a hand cart and its water cart -
/// in the painted atlas's order.
pub const HORSE: u8 = 3;
pub const WAGON: u8 = 4;
pub const COVERED: u8 = 5;
pub const FIRE_WAGON: u8 = 6;
pub const HAND_CART: u8 = 7;
pub const WATER_CART: u8 = 8;
/// `Beast::kind`: the dead's beasts - a hound, one of the bloated dead, a
/// carrion crow (`pick` 0 its wings spread, 1 folded) and a giant.
pub const HOUND: u8 = 9;
pub const BLOATED: u8 = 10;
pub const CROW: u8 = 11;
pub const GIANT: u8 = 12;
/// `Beast::kind`: a dock's rowing boat (`pick` 0 moored empty, 1 a fisher at
/// the oars), one upturned on the shore in winter, the nets drying on their
/// poles (2026-12-07); a hen and a dog (`pick` 0 standing, 1 lying curled),
/// each tinted to its colour, `load`. The crows of the fields and over the
/// fallen are `CROW`s, drawn smaller (`scale`).
pub const BOAT: u8 = 13;
pub const UPTURNED: u8 = 14;
pub const NETS: u8 = 15;
pub const HEN: u8 = 16;
pub const DOG: u8 = 17;
/// `Beast::kind`: a good lying out (2026-12-07) - an item of a work floor's
/// pile, a storage yard's crate or heap, a salvaged stack's heap. `pick` its
/// look (`GOOD_SACK` and on), `load` the good's colour (a sack, a heap and
/// an open crate's contents tinted to it), `scale` how many world pixels
/// across.
pub const GOOD: u8 = 18;
pub const GOOD_SACK: u8 = 0;
pub const GOOD_BARREL: u8 = 1;
pub const GOOD_CRATE: u8 = 2;
pub const GOOD_OPEN_CRATE: u8 = 3;
pub const GOOD_HEAP: u8 = 4;
pub const GOOD_PILE: u8 = 5;
pub const GOOD_LOGS: u8 = 6;
pub const GOOD_STONE: u8 = 7;
pub const GOOD_FISH: u8 = 8;
pub const GOOD_MEAT: u8 = 9;
pub const GOOD_HIDE: u8 = 10;
pub const GOOD_BREAD: u8 = 11;
pub const GOOD_IRON: u8 = 12;
pub const GOOD_BASKET: u8 = 13;
/// `Beast::kind`: a thing by a door, or a smithy's anvil (2026-12-07,
/// `Pose::yard_things`) - drawn as a good is, its look in `pick` (a barrel,
/// a crate, an open crate of stone, a basket: the goods' own looks; the
/// rest `THING_BENCH` and on), `load` a bench's darker wood or a table's
/// warmer, with no shadow
/// of its own: the frame casts the hour's shadow of its pixels.
pub const THING: u8 = 19;
pub const THING_BENCH: u8 = 14;
pub const THING_WASHING: u8 = 15;
pub const THING_HAY: u8 = 16;
pub const THING_TROUGH: u8 = 17;
pub const THING_WOODPILE: u8 = 18;
pub const THING_BLOCK: u8 = 19;
pub const THING_HIVE: u8 = 20;
pub const THING_TABLE: u8 = 21;
pub const THING_SEAT: u8 = 22;
pub const THING_RACK: u8 = 23;
pub const THING_ANVIL: u8 = 24;
/// `Beast::kind` `THING` too (2026-12-08): a mushroom farm's two racks of
/// logs; and a charcoal kiln - its wood stacked, earthed over and burning
/// (`kilns_pass`). A kiln's coal is a loose heap, `GOOD_HEAP`.
pub const THING_MUSHROOM_RACKS: u8 = 25;
pub const THING_KILN_WOOD: u8 = 26;
pub const THING_KILN_MOUND: u8 = 27;
/// `THING` too (2026-12-08): on a smithy's work floor the rack of tools, on
/// a weaponsmith's its grindstone and its stand of mail.
pub const THING_TOOL_RACK: u8 = 28;
pub const THING_GRINDSTONE: u8 = 29;
pub const THING_MAIL_STAND: u8 = 30;
/// `Beast::kind`: a straight side of a yard's rail of planks (`pick` 0) or
/// of a work floor's split rail (1), a painted strip laid along `heading`
/// from its middle: `lift` world pixels long, `scale` across (2026-12-08,
/// `render::whole_rails`).
pub const RAIL: u8 = 20;

/// The heading (radians, 0 east, y down) of a facing.
pub fn heading(face: u8) -> f32 {
    let (x, y) = forward(face);
    (y as f32).atan2(x as f32)
}

/// Where the axe's stroke starts: behind the right shoulder, 135 degrees
/// from ahead (the owner, 2026-12-09).
const CHOP_TOP: f32 = 0.75 * std::f32::consts::PI;
/// The share of a stroke spent lifting the axe back to the top (0.3 of its
/// 0.8 s); the rest is the swing down.
const CHOP_LIFT: f32 = 0.375;
/// The axe's length from the hand, as `CHOP`'s straight frames.
const CHOP_LONG: f32 = 3.0;

/// The axe's (and a pick's) direction and length from the hand (to the
/// right, ahead), `u` of the way through a stroke (0 to 1; the blow at 0,
/// as the stroke is heard): turned about the hand through the right side,
/// never drawn in. Lifted back to the top behind the right shoulder,
/// slowing into it, then swung down to straight ahead gathering speed, its
/// angle by the square of the time (the owner, 2026-12-09: "a rotation
/// from behind right shoulder to straight forward, make it accelerate,
/// then repeat it"). The painted figure is turned by it smoothly; the
/// frame's steps through `CHOP`.
pub fn chop(u: f32) -> (f32, f32) {
    let u = u.rem_euclid(1.0);
    let rest = if u < CHOP_LIFT { u / CHOP_LIFT - 1.0 } else { (u - CHOP_LIFT) / (1.0 - CHOP_LIFT) };
    let angle = CHOP_TOP * (1.0 - rest * rest);
    (CHOP_LONG * angle.sin(), CHOP_LONG * angle.cos())
}

/// The tool's direction and length at a frame of a swing (to the right,
/// forward, pixels), if the act swings one.
pub fn swing(act: Act, step: u32) -> Option<(i32, i32, i32)> {
    let table: &[(i32, i32, i32)] = match act {
        Act::Chop => &CHOP,
        Act::Hammer => &HAMMER,
        Act::Slash => &SLASH,
        Act::Sow => &SOW,
        Act::Mow => &MOW,
        Act::Pump => &PUMP,
        Act::Crank => &CRANK,
        Act::Saw => &SAW,
        Act::Stir => &STIR,
        Act::Scrape => &SCRAPE,
        Act::Dig => &DIG,
        Act::Whittle => &WHITTLE,
        Act::Peel => &PEEL,
        Act::Knead => &KNEAD,
        Act::Pitch => &PITCH,
        Act::Stand | Act::Walk | Act::Shoot => return None,
    };
    Some(table[step as usize % table.len()])
}

/// Draws `f` standing at framebuffer pixel (x, y).
pub fn draw(frame: &mut Frame, x: i32, y: i32, f: &Figure) {
    let rows: &[&str] = if f.face % 2 == 0 { &SOUTH } else { &EAST };
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let turned = f.face >= 2;
    // Both shapes are 12 cells.
    let mut marks = [(0, 0, b'.'); 12];
    for (r, row) in rows.iter().enumerate() {
        for (c, mark) in row.bytes().enumerate() {
            let k = r * w as usize + c;
            let (c, r) = if turned { (w - 1 - c as i32, h - 1 - r as i32) } else { (c as i32, r as i32) };
            marks[k] = (x + c - w / 2, y + r - h / 2, mark);
        }
    }
    let swing = swing(f.act, f.step);
    // Walking empty-handed, the arms swing in turn: one hand forward and the
    // other back, then the other way round.
    let walking = f.act == Act::Walk && f.load.is_none();
    let left_forward = f.step % 2 == 1;
    let colour = |mark: u8| match mark {
        b'o' => Some(f.head),
        b'#' => Some(f.body),
        b'R' | b'l' if walking && left_forward => None,
        b'h' | b'r' if walking && !left_forward => None,
        b'r' | b'l' if !walking => None,
        b'R' | b'h' | b'r' | b'l' => Some(SKIN),
        b'c' => f.load,
        _ => None,
    };
    for &(px, py, mark) in &marks {
        if colour(mark).is_some() {
            frame.blend(px + 1, py + 1, [0, 0, 0], 70);
        }
    }
    for &(px, py, mark) in &marks {
        if let Some(c) = colour(mark) {
            frame.put(px, py, c);
        }
    }
    let hand = |which: u8| marks.iter().find(|m| m.2 == which).map(|m| (m.0, m.1)).unwrap_or((x, y));
    if let Some((right, ahead, len)) = swing {
        let (fx, fy) = forward(f.face);
        let (dx, dy) = (right * -fy + ahead * fx, right * fx + ahead * fy);
        // A sword crossing to the left is held in the left hand's place.
        let (hx, hy) = hand(if right < 0 { b'h' } else { b'R' });
        for k in 1..=len {
            let tip = k == len;
            let c = match f.act {
                Act::Slash => STEEL,
                Act::Hammer if tip => IRON,
                // The hand, and the seed flying from it.
                Act::Sow if tip => SEED,
                Act::Sow => SKIN,
                Act::Pump | Act::Crank | Act::Stir | Act::Peel => SHAFT,
                Act::Knead => SKIN,
                Act::Saw | Act::Scrape => STEEL,
                _ if tip => STEEL,
                _ => SHAFT,
            };
            frame.put(hx + dx * k, hy + dy * k, c);
        }
    }
    if f.lamp {
        let (lx, ly) = hand(b'h');
        frame.glow(lx, ly, [255, 214, 120]);
    }
    let (fx, fy) = forward(f.face);
    // To the soldier's right.
    let (rx, ry) = (-fy, fx);
    match f.kit {
        Kit::None | Kit::Pick => {}
        Kit::Sword => {
            // The shield on the left arm; the blade held up in the right hand,
            // unless it is being swung (drawn with the swing).
            let (lx, ly) = hand(b'h');
            frame.put(lx - rx, ly - ry, SHIELD);
            frame.put(lx - rx + fx, ly - ry + fy, SHIELD_RIM);
            frame.put(lx + fx, ly + fy, SHIELD_RIM);
            if f.act != Act::Slash {
                let (hx, hy) = hand(b'R');
                for k in 1..=3 {
                    frame.put(hx + fx * k, hy + fy * k, STEEL);
                }
            }
        }
        Kit::Spear(_) | Kit::Staff => {
            // The shield of planks on the left arm; the spear upright in
            // the right hand, its point blackened in the fire.
            if f.kit == Kit::Spear(true) {
                let (lx, ly) = hand(b'h');
                frame.put(lx - rx, ly - ry, BOW);
                frame.put(lx - rx + fx, ly - ry + fy, SHAFT);
                frame.put(lx + fx, ly + fy, SHAFT);
            }
            let (hx, hy) = hand(b'R');
            for k in -1..=3 {
                frame.put(hx + rx, hy + ry - k, if k == 3 { SPEAR_TIP } else { SHAFT });
            }
        }
        Kit::Bow => {
            // The bow across the front, held in the left hand; drawn, an
            // arrow lies on the string.
            let (lx, ly) = hand(b'h');
            let (bx, by) = (lx + fx, ly + fy);
            for k in -1..=1 {
                frame.put(bx + rx * k, by + ry * k, BOW);
            }
            if f.act == Act::Shoot && f.step.is_multiple_of(2) {
                frame.put(bx + fx, by + fy, STEEL);
                frame.put(bx, by, STRING);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The axe turns about the hand through the right side, as long all the
    /// way: ahead at the blow, behind the right shoulder at the top, each
    /// step of the swing down longer than the last; and the frame's steps
    /// (`CHOP`) are that turn to the nearest eighth.
    #[test]
    fn the_axe_turns_from_behind_the_shoulder_gathering_speed() {
        let angle = |u: f32| {
            let (r, a) = chop(u);
            assert!((r.hypot(a) - CHOP_LONG).abs() < 1e-4, "as long at {u}");
            assert!(r > -1e-4, "on the right at {u}");
            r.atan2(a)
        };
        assert!(angle(0.0).abs() < 1e-4 && angle(1.0).abs() < 1e-4, "the blow ahead");
        assert!((angle(CHOP_LIFT) - CHOP_TOP).abs() < 1e-4, "the top behind the shoulder");
        let n = 40;
        let down: Vec<f32> = (0..=n).map(|k| angle(CHOP_LIFT + (1.0 - CHOP_LIFT) * k as f32 / n as f32)).collect();
        let steps: Vec<f32> = down.windows(2).map(|w| w[0] - w[1]).collect();
        assert!(steps.iter().all(|&d| d > 0.0), "always toward ahead");
        assert!(steps.windows(2).all(|w| w[1] > w[0]), "faster every step");
        for (k, &(r, a, _)) in CHOP.iter().enumerate() {
            let eighth = (angle(k as f32 / CHOP.len() as f32) / std::f32::consts::FRAC_PI_4).round();
            assert!(((r as f32).atan2(a as f32) / std::f32::consts::FRAC_PI_4 - eighth).abs() < 1e-4, "frame {k}");
        }
    }
}
