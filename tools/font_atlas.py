#!/usr/bin/env python3
"""Writes src/render/font_atlas.rs from a PixelLab font's glyph atlas
(assets/ui/font/a_bold12.png: generate-font-pro, "bold medieval fantasy game
UI font, clean and very readable, sturdy even strokes, warm and friendly",
Bold, 12 px, seed 1, 2026-11-20). The atlas is 8 x 10 cells of 12 x 12 in the
order below; each glyph is cropped to its ink left and right, rows kept whole
so all share one baseline. Run: python3 tools/font_atlas.py"""
import os
from PIL import Image

ORDER = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.,!?:;'\"-+()0123456789/%*=_$"
PX = 12
here = os.path.dirname(os.path.abspath(__file__))
im = Image.open(os.path.join(here, "..", "assets", "ui", "font", "a_bold12.png")).convert("RGBA")
cols = im.width // PX
glyphs = {}
for k, ch in enumerate(ORDER):
    cx, cy = (k % cols) * PX, (k // cols) * PX
    on = lambda x, y: im.getpixel((cx + x, cy + y))[3] > 100
    xs = [x for x in range(PX) for y in range(PX) if on(x, y)]
    x0, x1 = min(xs), max(xs)
    rows = []
    for y in range(PX):
        bits = 0
        for x in range(x0, x1 + 1):
            if on(x, y):
                bits |= 1 << (x - x0)
        rows.append(bits)
    glyphs[ord(ch)] = (x1 - x0 + 1, rows)
# The Swedish letters, which the font has not, made from its own: the i's dot (2 x 2, rows
# 1-2) over a and o; over A and O, whose tops start at row 1, a row of the letter's top is
# left out to make room for one-row dots, and A's ring stands on its apex (its first two
# rows written anew). For the website's Swedish headings; the game's own text is ASCII.
def made(base, drop, marks):
    w, rows = glyphs[ord(base)]
    rows = rows[:]
    if drop is not None:
        rows = [0] + rows[:drop] + rows[drop + 1:]
    for y, x, bits in marks:
        rows[y] = bits << x
    return (w, rows)
dots = lambda x1, x2, ys: [(y, x1, 3 | 3 << (x2 - x1)) for y in ys]
extra = {
    "Å": made("A", None, [(0, 3, 0b1111), (1, 3, 0b1001)]),
    "Ä": made("A", 2, dots(2, 6, [0])),
    "Ö": made("O", 5, dots(2, 6, [0])),
    "å": made("a", None, [(0, 2, 0b0110), (1, 2, 0b1001), (2, 2, 0b0110)]),
    "ä": made("a", None, dots(1, 5, [1, 2])),
    "ö": made("o", None, dots(1, 5, [1, 2])),
}
# The capitals' top and bottom rows (H).
h = glyphs[ord("H")][1]
cap_top = next(y for y in range(PX) if h[y])
cap_bottom = max(y for y in range(PX) if h[y])
out = [
    "// Written by tools/font_atlas.py from assets/ui/font/a_bold12.png - do not edit.",
    "",
    "/// The rows the capitals take in a glyph's 12-pixel cell.",
    f"pub const CAP_TOP: i32 = {cap_top};",
    f"pub const CAP_BOTTOM: i32 = {cap_bottom};",
    "",
    "/// Each printable ASCII character's glyph, if the font has it: its width,",
    "/// and its rows as bits (bit 0 the leftmost pixel).",
    "pub static ATLAS: [Option<(u8, [u16; 12])>; 95] = [",
]
for c in range(32, 127):
    if c in glyphs:
        w, rows = glyphs[c]
        out.append(f"    Some(({w}, [{', '.join(str(r) for r in rows)}])), // {chr(c)!r}")
    else:
        out.append(f"    None, // {chr(c)!r}")
out.append("];")
out += [
    "",
    "/// Letters beyond ASCII, made from the font's own (`EXTRA_CHARS`, in order). The website",
    "/// sets its Swedish headings with them; the game's text is ASCII and does not draw them.",
    "#[allow(dead_code)]",
    f"pub const EXTRA_CHARS: &str = {''.join(extra)!r};".replace("'", '"'),
    "#[allow(dead_code)]",
    f"pub static EXTRA: [Option<(u8, [u16; 12])>; {len(extra)}] = [",
]
for ch, (w, rows) in extra.items():
    out.append(f"    Some(({w}, [{', '.join(str(r) for r in rows)}])), // {ch!r}")
out.append("];")
open(os.path.join(here, "..", "src", "render", "font_atlas.rs"), "w").write("\n".join(out) + "\n")
print(f"{len(glyphs)} glyphs, capitals rows {cap_top}..{cap_bottom}")
