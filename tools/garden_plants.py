#!/usr/bin/env python3
"""Cuts the painted kitchen garden's single plants out of its old tiled
picture (tools/garden_rows.png, once assets/painted/garden.png) into assets/painted/garden_plants.png:
one row of CELL x CELL pictures each for cabbages, red berry bushes, leafy
greens and tomato bushes (VARIANTS each), the soil between them see-through.
A cabbage is the disk round its own head; a bush, a clump of its hedge.
Needs ImageMagick (convert). The owner, 2026-12-06: "place the things
individualy do lines of them, scale the cabbage down 50%".

    python3 tools/garden_plants.py
"""
import math
import subprocess

SRC = "tools/garden_rows.png"
OUT = "assets/painted/garden_plants.png"
SIZE = 256
CELL = 20
VARIANTS = 4

raw = subprocess.run(["convert", SRC, "-depth", "8", "rgba:-"], capture_output=True, check=True).stdout


def px(x, y):
    i = ((y % SIZE) * SIZE + (x % SIZE)) * 4
    return raw[i], raw[i + 1], raw[i + 2]


def plant(x, y):
    """Leaf or fruit, not the dark soil."""
    r, g, b = px(x, y)
    return g > r + 6 or r > 130 or (r + g + b) > 330


def head(x, y):
    """A cabbage's pale leaves."""
    r, g, b = px(x, y)
    return g > r + 10 and (r + g + b) > 330


# Each row of the picture: its band (top, bottom), what to look for, and how
# far out from a clump's middle it is cut.
ROWS = [
    ("cabbage", (10, 45), head, 6),
    ("berry", (217, 242), plant, 8.5),
    ("greens", (80, 106), plant, 8.5),
    ("tomato", (104, 130), plant, 8.5),
]


def centres(band, test, radius):
    """The middles of the plants in a band: where most of a disk (a
    cabbage's: its pale middle, within its darker outline) is plant, each at
    least 1.5 radii from the next. (The picture repeats every 128 across.)"""
    top, bottom = band
    r = int(radius)
    found = []
    score = []
    for y in range(top + r, bottom - r + 1):
        for x in range(0, SIZE // 2):
            n = sum(test(x + dx, y + dy) for dy in range(-r, r + 1) for dx in range(-r, r + 1) if dx * dx + dy * dy <= r * r)
            score.append((n, x, y))
    score.sort(reverse=True)
    for n, x, y in score:
        if all(min(math.hypot(x - fx + s, y - fy) for s in (-128, 0, 128)) >= 1.5 * radius for fx, fy, _ in found):
            found.append((x, y, n))
        if len(found) == VARIANTS:
            break
    return found


atlas = bytearray(CELL * VARIANTS * CELL * len(ROWS) * 4)
for row, (name, band, test, radius) in enumerate(ROWS):
    for k, (cx, cy, n) in enumerate(centres(band, test, radius)):
        print(f"{name} {k}: ({cx}, {cy}), {n} of its disk")
        for j in range(CELL):
            for i in range(CELL):
                dx, dy = i - CELL / 2 + 0.5, j - CELL / 2 + 0.5
                x, y = cx + round(dx), cy + round(dy)
                d = math.hypot(dx, dy)
                # (Its leaves only: a cabbage within its disk, a bush's edge
                # ragged as they fall.)
                keep = plant(x, y) and d <= (radius + 1.5 if name == "cabbage" else radius + (hash((x, y)) % 3 - 1))
                if keep:
                    o = ((row * CELL + j) * CELL * VARIANTS + k * CELL + i) * 4
                    atlas[o:o + 3] = bytes(px(x, y))
                    atlas[o + 3] = 255

subprocess.run(["convert", "-size", f"{CELL * VARIANTS}x{CELL * len(ROWS)}", "-depth", "8", "rgba:-", OUT], input=bytes(atlas), check=True)
print(OUT)
