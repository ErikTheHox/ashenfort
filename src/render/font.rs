//! The UI's font: PixelLab's bold 12-pixel font (`font_atlas`, cut from
//! `assets/ui/font/a_bold12.png` by `tools/font_atlas.py`), each letter its
//! own width, drawn in the UI layer's finer pixels at two screen pixels a
//! font pixel. The few marks it lacks (`>`, `#`, `&`, ...) are drawn from
//! the old hand-made 5x7 font (`font_glyphs`, `tools/font5x7.py`) at three
//! screen pixels a pixel, to stand as tall.
//!
//! The UI's strings are written in capitals; they are shown in sentence
//! case (`shown`): a capital to begin a sentence, and after a colon; keys
//! and figures - words with a digit, single letters, the pause sign - kept
//! as written.

use super::font_atlas::{ATLAS, CAP_BOTTOM, CAP_TOP};
use super::font_glyphs::GLYPHS;
use super::Frame;
use crate::config::UI_DETAIL;

/// In UI pixels: an average letter's advance (a unit for gaps and columns),
/// the capitals' height, and the height of a line of text (with room for
/// descenders).
pub const CHAR_W: i32 = 4;
pub const CHAR_H: i32 = (CAP_BOTTOM - CAP_TOP + 1) * FONT_SCALE / UI_DETAIL as i32;
pub const LINE: i32 = 8;

/// Finer pixels (screen pixels) to a font pixel, and to a pixel of an old
/// 5x7 mark, on the UI layer.
const FONT_SCALE: i32 = 2;
const OLD_SCALE: i32 = 3;
/// A space, and the gap after a letter, in font pixels.
const SPACE: i32 = 4;
const GAP: i32 = 1;

/// How far `ch` moves the pen, in the UI layer's finer pixels.
fn advance(ch: u8) -> i32 {
    match ch {
        b' ' => SPACE * FONT_SCALE,
        32..=126 => match &ATLAS[(ch - 32) as usize] {
            Some((w, _)) => (*w as i32 + GAP) * FONT_SCALE,
            None => 5 * OLD_SCALE + GAP * FONT_SCALE,
        },
        _ => SPACE * FONT_SCALE,
    }
}

/// How wide `s` is drawn by `text` (in sentence case), in UI pixels.
pub fn text_width(s: &str) -> i32 {
    width_as_is(&shown(s))
}

/// Where the pen stands after `s` drawn exactly as given (gap included),
/// in whole UI pixels: where text placed right after it starts.
pub fn pen_as_is(s: &str) -> i32 {
    s.bytes().map(advance).sum::<i32>() / UI_DETAIL as i32
}

/// How wide `s` is drawn exactly as given, in UI pixels.
pub fn width_as_is(s: &str) -> i32 {
    let fine: i32 = s.bytes().map(advance).sum();
    let d = UI_DETAIL as i32;
    ((fine - GAP * FONT_SCALE).max(0) + d - 1) / d
}

/// How a UI string is shown: in sentence case. The same length as `s`, so
/// positions counted in letters still hold. One whose first word is in lower
/// case goes on from a line above (`ui::wrap`), and starts with no capital.
pub fn shown(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    // A capital is due: at the start, and after the end of a sentence.
    let mut capital = !s.chars().find(char::is_ascii_alphabetic).is_some_and(|c| c.is_ascii_lowercase());
    for word in s.split_inclusive(' ') {
        let bare = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let letters = bare.chars().filter(|c| c.is_ascii_alphabetic()).count();
        // Keys and figures as written: F8, X2, Y1, 606/1100, M, (M), II.
        // (But "a" is a word.)
        let keep = bare.chars().any(|c| c.is_ascii_digit()) || (letters == 1 && !bare.eq_ignore_ascii_case("A")) || bare.eq_ignore_ascii_case("II");
        let mut first = true;
        for c in word.chars() {
            if c.is_ascii_alphabetic() {
                let upper = keep || (capital && first);
                out.push(if upper { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() });
                first = false;
            } else {
                out.push(c);
            }
        }
        // A word, or a bare number, takes the capital; a key (F8, Y1) leaves it
        // for the word after.
        if (letters > 0 && !keep) || (letters == 0 && !bare.is_empty()) {
            capital = false;
        }
        // A new sentence after a full stop, a question or a colon.
        if word.trim_end().ends_with(['.', '!', '?', ':']) {
            capital = true;
        }
    }
    out
}

/// Draws text with its top-left corner (the top of a capital) at (x, y),
/// in sentence case (`shown`).
pub fn text(frame: &mut Frame, x: i32, y: i32, s: &str, color: [u8; 3]) {
    text_as_is(frame, x, y, &shown(s), color);
}

/// Draws text exactly as given: for part of a line already `shown`. In the
/// frame's finer pixels, the capitals' top at UI pixel row `y`. (On a frame
/// with no finer pixels, a font pixel is a pixel.)
pub fn text_as_is(frame: &mut Frame, x: i32, y: i32, s: &str, color: [u8; 3]) {
    let d = frame.detail as i32;
    let (k, old) = ((FONT_SCALE * d / UI_DETAIL as i32).max(1), (OLD_SCALE * d / UI_DETAIL as i32).max(1));
    let c = [color[0], color[1], color[2], 255];
    let block = |frame: &mut Frame, fx: i32, fy: i32, n: i32| {
        for v in 0..n {
            for u in 0..n {
                frame.paint_fine(fx + u, fy + v, c);
            }
        }
    };
    let (mut fx, fy) = (x * d, y * d);
    for ch in s.bytes() {
        if (33..127).contains(&ch) {
            match &ATLAS[(ch - 32) as usize] {
                Some((w, rows)) => {
                    for (r, bits) in rows.iter().enumerate() {
                        for col in 0..*w as i32 {
                            if bits >> col & 1 != 0 {
                                block(frame, fx + col * k, fy + (r as i32 - CAP_TOP) * k, k);
                            }
                        }
                    }
                }
                // A mark the font lacks: the old one, as tall as a capital.
                None => {
                    for (row, bits) in GLYPHS[(ch - 32) as usize].iter().enumerate() {
                        for col in 0..5 {
                            if bits & (0b10000 >> col) != 0 {
                                block(frame, fx + col * old, fy + row as i32 * old, old);
                            }
                        }
                    }
                }
            }
        }
        fx += advance(ch) * d / UI_DETAIL as i32;
    }
}

/// Text with a dark drop shadow, readable over the world.
pub fn text_shadow(frame: &mut Frame, x: i32, y: i32, s: &str, color: [u8; 3]) {
    text(frame, x + 1, y + 1, s, [12, 10, 10]);
    text(frame, x, y, s, color);
}

#[cfg(test)]
mod tests {
    use super::shown;

    #[test]
    fn sentence_case_keeps_keys_and_figures() {
        assert_eq!(shown("PEOPLE 41"), "People 41");
        assert_eq!(shown("WAR - CLICK FOR THE WAR PANEL"), "War - click for the war panel");
        assert_eq!(shown("F8 SWORDSMEN"), "F8 Swordsmen");
        assert_eq!(shown("MAP: DEFAULT (M)"), "Map: Default (M)");
        assert_eq!(shown("Y1 SPRING 5  12:00"), "Y1 Spring 5  12:00");
        assert_eq!(shown("II"), "II");
        assert_eq!(shown("HOLDS 606/1100 FORAGE. THE VILLAGE"), "Holds 606/1100 forage. The village");
        assert_eq!(shown("ON THE MAP: 0 OF THE DEAD"), "On the map: 0 of the dead");
        assert_eq!(shown("CLICK A LINE - PRESS T"), "Click a line - press T");
        assert_eq!(shown("civil ONE: THE VILLAGE"), "civil one: The village", "a line gone on from the one above");
    }
}
