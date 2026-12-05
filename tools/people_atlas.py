#!/usr/bin/env python3
"""Lays the people's painted parts (`paint_parts.py`) into one atlas for the
game, `assets/painted/people.png`: 512 px, 128-pixel cells four to a row, in
`painted.rs`'s order. Prints the average colour of the body, head and hand,
for `painted.rs`'s LINEN, HAIR and SKIN.

Run: python3 tools/people_atlas.py PAINTED_DIR OUT.png
"""
import os
import sys

from PIL import Image

ORDER = ["body", "head", "hand", "axe", "logs", "bones", "skull", "bony_hand", "blade"]
CELL = 128


def average(im):
    px = [p for p in im.getdata() if p[3] > 200]
    return [round(sum(p[k] for p in px) / max(len(px), 1)) for k in range(3)]


def main():
    src, out = sys.argv[1], sys.argv[2]
    atlas = Image.new("RGBA", (4 * CELL, 4 * CELL), (0, 0, 0, 0))
    for i, name in enumerate(ORDER):
        im = Image.open(os.path.join(src, name + ".png")).convert("RGBA").resize((CELL, CELL), Image.LANCZOS)
        atlas.alpha_composite(im, ((i % 4) * CELL, (i // 4) * CELL))
        if name in ("body", "head", "hand"):
            print(name, average(im))
    atlas.save(out, optimize=True)
    print(out, os.path.getsize(out), "bytes")


if __name__ == "__main__":
    main()
