//! A 5x7 pixel font covering ASCII 32..=126, with lowercase and descenders
//! (`font_glyphs`, drawn in `tools/font5x7.py`).
//!
//! The UI's strings are written in capitals; they are shown in sentence
//! case (`shown`): a capital to begin a sentence, and after a colon; keys
//! and figures - words with a digit, single letters, the pause sign - kept
//! as written.

use super::Frame;
use super::font_glyphs::GLYPHS;

/// A letter's advance (5 pixels and a gap), the capitals' height, and the
/// height of a line of text (with room for descenders).
pub const CHAR_W: i32 = 6;
pub const CHAR_H: i32 = 7;
pub const LINE: i32 = 10;

pub fn text_width(s: &str) -> i32 {
    (s.len() as i32 * CHAR_W - 1).max(0)
}

/// How a UI string is shown: in sentence case. The same length as `s`, so
/// positions counted in letters still hold.
pub fn shown(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    // A capital is due: at the start, and after the end of a sentence.
    let mut capital = true;
    for word in s.split_inclusive(' ') {
        let bare = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let letters = bare.chars().filter(|c| c.is_ascii_alphabetic()).count();
        // Keys and figures as written: F8, X2, Y1, 606/1100, M, (M), II.
        // (But "a" is a word.)
        let keep = bare.chars().any(|c| c.is_ascii_digit()) || (letters == 1 && bare != "A") || bare == "II";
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

/// Draws text exactly as given: for part of a line already `shown`.
pub fn text_as_is(frame: &mut Frame, x: i32, y: i32, s: &str, color: [u8; 3]) {
    let mut cx = x;
    for ch in s.bytes() {
        if (32..127).contains(&ch) {
            let glyph = &GLYPHS[(ch - 32) as usize];
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if bits & (0b10000 >> col) != 0 {
                        frame.put(cx + col, y + row as i32, color);
                    }
                }
            }
        }
        cx += CHAR_W;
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
        assert_eq!(shown("F8 SPEARMEN"), "F8 Spearmen");
        assert_eq!(shown("MAP: DEFAULT (M)"), "Map: Default (M)");
        assert_eq!(shown("Y1 SPRING 5  12:00"), "Y1 Spring 5  12:00");
        assert_eq!(shown("II"), "II");
        assert_eq!(shown("HOLDS 606/1100 FORAGE. THE VILLAGE"), "Holds 606/1100 forage. The village");
        assert_eq!(shown("ON THE MAP: 0 OF THE DEAD"), "On the map: 0 of the dead");
        assert_eq!(shown("CLICK A LINE - PRESS T"), "Click a line - press T");
    }
}
