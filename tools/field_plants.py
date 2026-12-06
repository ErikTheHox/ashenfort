#!/usr/bin/env python3
"""Cuts the painted fields' single plants out of the fields' tiled pictures
(assets/painted/wheat_*.png, potato_*.png, hemp_*.png, stubble.png) into
assets/painted/field_plants.png: a row of CELL x CELL pictures (VARIANTS
each) for each crop young, growing and ripe - a clump of its row, the soil
round it see-through - then stubble's tufts and a piece of furrow (the dark
earth between two rows, fading out at its ends and sides). Needs Pillow.
The owner, 2026-12-06: "can we go back to handle more like individual
plants or how does the houses do it".

    python3 tools/field_plants.py [SHEET.png]

With SHEET.png, also writes the atlas enlarged on earth, to look at.
"""
import math
import sys

from PIL import Image

DIR = "assets/painted/"
OUT = DIR + "field_plants.png"
SIZE = 256
CELL = 32
VARIANTS = 4


def green(margin):
    return lambda r, g, b: g > r + margin and g > b


def gold(r, g, b):
    return r > 150 and g > 105 and b < 120 and r + g > 290


def pale(r, g, b):
    """Potato tops yellowed: pale leaves on grey-brown soil."""
    return g > 135 and r > 125 and b < 150 and g + r > 2 * b + 60


# Each row of the atlas: the picture, what is plant in it, how far out from
# a clump's middle it is cut (in the picture's pixels, four to a world
# pixel), and whether a clump is the most plant in its disk (a row's band)
# or a shoot or two on bare soil.
ROWS = [
    ("wheat_young", lambda r, g, b: g > r + 12 and g > b + 30, 6, False),
    ("wheat_growing", green(14), 12, True),
    ("wheat_ripe", gold, 14, True),
    ("potato_young", green(10), 7, False),
    ("potato_growing", green(8), 12, True),
    ("potato_ripe", pale, 13, True),
    ("hemp_young", green(12), 6, False),
    ("hemp_growing", green(16), 12, True),
    ("hemp_ripe", green(10), 14, True),
]


def load(name):
    return Image.open(DIR + name + ".png").convert("RGB").load()


def mask_of(px, test):
    """What is plant, small holes in it closed (a leaf's dark outline)."""
    m = [[test(*px[x, y]) for x in range(SIZE)] for y in range(SIZE)]
    near = lambda x, y: sum(m[(y + dy) % SIZE][(x + dx) % SIZE] for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dx or dy)
    return [[m[y][x] or near(x, y) >= 5 for x in range(SIZE)] for y in range(SIZE)]


def centres(m, radius, dense):
    """The middles of VARIANTS clumps, each at least two radii from the
    next: where the most of a disk is plant - or, for shoots on bare soil,
    where the most of a small disk is, so a shoot sits in the middle."""
    r = radius if dense else max(radius - 2, 3)
    disk = [(dx, dy) for dy in range(-r, r + 1) for dx in range(-r, r + 1) if dx * dx + dy * dy <= r * r]
    score = []
    for y in range(0, SIZE, 2):
        for x in range(0, SIZE, 2):
            n = sum(m[(y + dy) % SIZE][(x + dx) % SIZE] for dx, dy in disk)
            # (A dense clump from its band's middle: as much above as below.)
            if dense:
                up = sum(m[(y + dy) % SIZE][(x + dx) % SIZE] for dx, dy in disk if dy < 0)
                n -= abs(2 * up - n)
            score.append((n, x, y))
    score.sort(reverse=True)
    found = []
    for n, x, y in score:
        # (The pictures repeat every 128 across.)
        far = lambda fx, fy: min(math.hypot(x - fx + sx, y - fy + sy) for sx in (-256, -128, 0, 128, 256) for sy in (-SIZE, 0, SIZE))
        if all(far(fx, fy) >= 2.5 * radius for fx, fy in found):
            found.append((x, y))
        if len(found) == VARIANTS:
            break
    return found


atlas = Image.new("RGBA", (CELL * VARIANTS, CELL * (len(ROWS) + 2)), (0, 0, 0, 0))
out = atlas.load()
for row, (name, test, radius, dense) in enumerate(ROWS):
    px = load(name)
    m = mask_of(px, test)
    for k, (cx, cy) in enumerate(centres(m, radius, dense)):
        kept = 0
        for j in range(CELL):
            for i in range(CELL):
                dx, dy = i - CELL / 2 + 0.5, j - CELL / 2 + 0.5
                x, y = (cx + round(dx)) % SIZE, (cy + round(dy)) % SIZE
                # (A clump's edge ragged, as its leaves fall.)
                if m[y][x] and math.hypot(dx, dy) <= radius + (hash((x, y, row)) % 3 - 1):
                    out[k * CELL + i, row * CELL + j] = px[x, y] + (255,)
                    kept += 1
        print(f"{name} {k}: ({cx}, {cy}), {kept} px")

# Stubble: the tufts and straws that stand out from the bare field - darker
# or paler than the earth round them - not its stones (grey, bright).
px = load("stubble")
lum = [[sum(px[x, y]) / 3 for x in range(SIZE)] for y in range(SIZE)]


def around(x, y, r=5):
    v = sorted(lum[(y + dy) % SIZE][(x + dx) % SIZE] for dy in range(-r, r + 1, 2) for dx in range(-r, r + 1, 2))
    return v[len(v) // 2]


def tuft(x, y):
    r, g, b = px[x, y]
    stone = r - b < 28 and lum[y][x] > 120
    d = lum[y][x] - around(x, y)
    return not stone and (d < -16 or d > 22)


m = [[tuft(x, y) for x in range(SIZE)] for y in range(SIZE)]
row = len(ROWS)
# (A wide patch of them, so that tuft on tuft along a row strews it.)
for k, (cx, cy) in enumerate(centres(m, 14, False)):
    kept = 0
    for j in range(CELL):
        for i in range(CELL):
            dx, dy = i - CELL / 2 + 0.5, j - CELL / 2 + 0.5
            x, y = (cx + round(dx)) % SIZE, (cy + round(dy)) % SIZE
            if m[y][x] and math.hypot(dx, dy) <= 14 + (hash((x, y, row)) % 3 - 1):
                out[k * CELL + i, row * CELL + j] = px[x, y] + (255,)
                kept += 1
    print(f"stubble {k}: ({cx}, {cy}), {kept} px")

# A piece of furrow: the darkest band of the just-sown wheat's earth, a
# cell long, fading out toward its ends and its sides.
px = load("wheat_young")
HIGH = 8
rows = [sum(sum(px[x, y]) for x in range(SIZE)) for y in range(SIZE)]
top = min(range(SIZE), key=lambda y: sum(rows[(y + d) % SIZE] for d in range(HIGH)))
row = len(ROWS) + 1
for k in range(VARIANTS):
    for j in range(HIGH):
        for i in range(CELL):
            r, g, b = px[(k * 61 + i) % SIZE, (top + j) % SIZE]
            # (Green shoots out: earth only.)
            if g > r + 6:
                continue
            ends = min(i + 0.5, CELL - i - 0.5) / 9
            sides = min(j + 0.5, HIGH - j - 0.5) / 3.5
            a = 0.6 * min(1.0, ends) * min(1.0, sides)
            out[k * CELL + i, row * CELL + (CELL - HIGH) // 2 + j] = (r, g, b, round(255 * a))
print(f"furrow: rows {top} to {top + HIGH}")

# What is see-through takes its cell's mean colour, so a picture drawn small
# or between two of its pixels has no fringe of another colour.
for cy in range(0, atlas.height, CELL):
    for cx in range(0, atlas.width, CELL):
        cell = [(x, y) for y in range(cy, cy + CELL) for x in range(cx, cx + CELL)]
        solid = [out[x, y] for x, y in cell if out[x, y][3] > 128]
        if solid:
            mean = tuple(sum(c[k] for c in solid) // len(solid) for k in range(3))
            for x, y in cell:
                if out[x, y][3] == 0:
                    out[x, y] = mean + (0,)

atlas.save(OUT)
print(OUT)
if len(sys.argv) > 1:
    earth = Image.open(DIR + "dirt.png").convert("RGBA").resize((atlas.width, atlas.width)).crop((0, 0, atlas.width, atlas.width))
    sheet = Image.new("RGBA", atlas.size)
    for y in range(0, atlas.height, atlas.width):
        sheet.paste(earth, (0, y))
    sheet.alpha_composite(atlas)
    sheet.resize((atlas.width * 4, atlas.height * 4), Image.NEAREST).save(sys.argv[1])
