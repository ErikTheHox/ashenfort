#!/usr/bin/env python3
"""Lays the people's painted parts (`paint_parts.py`) into one atlas for the
game, `assets/painted/people.png`: 512 px wide, 128-pixel cells four to a row, in
`painted.rs`'s order. Prints the average colour of the body, head, hand and a
cart's load heap, for `painted.rs`'s LINEN, HAIR, HEAP, HOOD_OWN, ROBE_OWN, SACK_OWN, HEN_OWN, DOG_OWN, LOOSE_OWN, BENCH_OWN and TABLE_OWN (the hand's is not used). A part not in PAINTED_DIR keeps its cell
from OUT.png as it is (the people's own painted parts are not kept here: the
animals were laid in beside them so, 2026-12-06).

Run: python3 tools/people_atlas.py PAINTED_DIR OUT.png
"""
import os
import sys

from PIL import Image

ORDER = ["body", "head", "hand", "axe", "logs", "bones", "skull", "bony_hand", "blade",
         "sheep_0", "sheep_1", "pig_0", "pig_1", "cow_0", "cow_1", "horse_0", "horse_1",
         "wagon", "wagon_canvas", "fire_wagon", "hand_cart", "water_cart", "heap",
         "helm", "hood", "sword", "shield", "plank_shield", "bow", "spear", "staff", "mail", "leather",
         "rusty_helm", "rusty_plate", "robe",
         "giant", "club", "hound", "bloated", "crow", "crow_shut",
         "pick", "hammer", "scythe", "saw", "paddle", "scraper", "knife", "peel", "fork",
         "sack", "basket", "meat", "fish", "hide_roll", "stone", "bucket", "bundle",
         "boat", "boat_manned", "upturned", "nets", "hen", "dog", "dog_lying",
         "open_crate", "crate", "loose_heap", "barrel_top", "loaves", "ingots",
         "bench", "washing_line", "hay_bale", "trough", "woodpile", "chopping_block", "hive", "ale_table",
         "log_seat", "smoking_rack", "anvil", "kiln_wood", "kiln_mound", "mushroom_racks",
         "tool_rack", "grindstone", "mail_stand", "plank_rail", "split_rail"]
CELL = 128


def average(im):
    px = [p for p in im.getdata() if p[3] > 200]
    return [round(sum(p[k] for p in px) / max(len(px), 1)) for k in range(3)]


def main():
    src, out = sys.argv[1], sys.argv[2]
    atlas = Image.new("RGBA", (4 * CELL, (len(ORDER) + 3) // 4 * CELL), (0, 0, 0, 0))
    old = Image.open(out).convert("RGBA") if os.path.exists(out) else None
    for i, name in enumerate(ORDER):
        at = (i % 4) * CELL, (i // 4) * CELL
        path = os.path.join(src, name + ".png")
        if not os.path.exists(path):
            if old is None:
                sys.exit(f"no {path}, and no atlas to keep it from")
            atlas.alpha_composite(old.crop((at[0], at[1], at[0] + CELL, at[1] + CELL)), at)
            continue
        im = Image.open(path).convert("RGBA").resize((CELL, CELL), Image.LANCZOS)
        atlas.alpha_composite(im, at)
        if name in ("body", "head", "hand", "heap", "hood", "robe", "sack", "hen", "dog", "loose_heap", "bench", "ale_table"):
            print(name, average(im))
    atlas.save(out, optimize=True)
    print(out, os.path.getsize(out), "bytes")


if __name__ == "__main__":
    main()
