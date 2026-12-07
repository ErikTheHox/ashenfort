#!/usr/bin/env python3
"""Paints the stone road's texture, `assets/painted/paving.png`: tight,
slightly angular cobbles (the owner, 2026-12-06: "cobble stone that is
tighter ... less dirt, maybe even a lightly edgy"; setts in rows for an
afternoon before; dokumentation/cut-stone-road-plan.md).

1. A guide: cobbles laid as the pixel art lays them (`render::cobble`) - a
   honeycomb, each stone strayed from its place, a pixel its nearest
   stone's, the joint a thin band along the line halfway between two stones,
   so they meet in straight edges - on a grid that wraps, seamless over
   PERIOD world px. Each stone a colour of the old cobble texture's stones,
   a bevel along each edge lit or shaded by which way it faces the light
   (the north-west); the joints dark, no earth between.
2. Four of it, 2 by 2, painted by PixelLab's edit by text (`paint_building.edit`).
3. The middle period cut out, its edges joined to what the painting runs on
   into past them, so it wraps; laid 2 by 2 into 512 px for 128 world px.

PRESET is one of PRESETS: the stones across a period, the rows, how far a
stone strays, the joint's half width and the bevel's width (world px).

The token is read from the PIXELLAB_SECRET environment variable; it is never
printed or written anywhere.

Run:
  python3 tools/paint_paving.py OUT.png PRESET [seed] [GUIDE.png]
  python3 tools/paint_paving.py half IN.png OUT.png

`half` (the owner, 2026-12-07: the stones half the size, twice as dense): a
painting made as above shrunk to half and laid 2 by 2, so the stones are about
2.5 world px; no PixelLab. `paving.png` is `tight`, seed 1, halved.
"""
import math
import os
import random
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint_building import edit  # noqa: E402

PERIOD = 64  # world px the pattern repeats over
T = 4  # texels a world px
P = PERIOD * T  # 256
BAND = 24  # texels over which the cut edges are joined

# (stones across, rows (even, so the honeycomb wraps), stray, joint, bevel, words)
TIGHT = "tightly packed cobblestones fitted close together, slightly angular with chipped edges"
EDGY = "angular faceted cobblestones with chiseled flat faces and sharp edges, tightly fitted"
PRESETS = {
    "tight": (12, 14, 0.6, 0.3, 0.5, TIGHT),
    "small": (14, 16, 0.6, 0.25, 0.4, TIGHT),
    "edgy": (12, 14, 0.85, 0.3, 0.75, EDGY),
}
WORDS = (
    "top-down view straight from above of a road paved with {}, each stone exactly where the guide "
    "has it, the same size, weathered warm grey and beige granite, thin dark joints with almost no "
    "dirt between, painterly, even soft light, no shadows cast, seamless texture"
)

# The old cobble texture's stones (2026-12-05, the owner liked them), and a dark joint.
STONES = [(138, 138, 129), (158, 149, 136), (160, 162, 153), (172, 172, 157), (183, 184, 171), (119, 111, 99), (198, 198, 180)]
JOINT_C = (55, 49, 49)


def guide(rng, cols, rows, stray, joint, bevel):
    c, rise = PERIOD / cols, PERIOD / rows
    at, tone = {}, {}
    for j in range(rows):
        for i in range(cols):
            at[i, j] = ((i + 0.5 * (j & 1) + 0.5 + (rng.random() - 0.5) * stray) * c, (j + 0.5 + (rng.random() - 0.5) * stray) * rise)
            tone[i, j] = (rng.choice(STONES), rng.uniform(-8, 8))
    img = Image.new("RGB", (P, P))
    px = img.load()
    for ty in range(P):
        for tx in range(P):
            x, y = (tx + 0.5) / T, (ty + 0.5) / T
            row = math.floor(y / rise)
            near = []
            for j in range(row - 1, row + 2):
                col = math.floor(x / c - 0.5 * (j & 1))
                for i in range(col - 1, col + 2):
                    # (A stone past the period's edge: the one at the far side, moved round.)
                    k = (i % cols, j % rows)
                    sx = at[k][0] + (i - k[0]) * c
                    sy = at[k][1] + (j - k[1]) * rise
                    near.append(((sx - x) ** 2 + (sy - y) ** 2, k, (sx, sy)))
            near.sort()
            (d1, k, a), (d2, _, b) = near[0], near[1]
            apart = math.hypot(b[0] - a[0], b[1] - a[1])
            gap = (d2 - d1) / (2 * apart)
            if gap < joint:
                px[tx, ty] = JOINT_C
                continue
            base, lift = tone[k]
            # A bevel along the edge: lit where the stone next to it lies toward the light.
            if gap < joint + bevel:
                faces = ((b[0] - a[0]) * -1 + (b[1] - a[1]) * -1) / apart
                lift += 26 * faces
            px[tx, ty] = tuple(max(0, min(255, round(v + lift))) for v in base)
    return img


def wrap(painted):
    """The middle period of a 2 by 2 painting, its edges joined over BAND to
    the painting past the opposite edge, so that it tiles."""
    big = painted.resize((2 * P, 2 * P), Image.LANCZOS)
    out = big.crop((P // 2, P // 2, P // 2 + P, P // 2 + P))
    src, dst = big.load(), out.load()
    for y in range(P):
        for k in range(BAND):
            a = k / BAND  # 0 at the edge: wholly what runs on past the far edge
            past = src[P // 2 + P + k, P // 2 + y]
            dst[k, y] = tuple(round(p * (1 - a) + q * a) for p, q in zip(past, dst[k, y]))
    for x in range(P):
        for k in range(BAND):
            a = k / BAND
            past = src[P // 2 + x, P // 2 + P + k]
            dst[x, k] = tuple(round(p * (1 - a) + q * a) for p, q in zip(past, dst[x, k]))
    return out


def match(img, ref):
    """Each channel's mean moved to the guide's."""
    def mean(im, c):
        h = im.getchannel(c).histogram()
        return sum(i * n for i, n in enumerate(h)) / max(1, sum(h))
    bands = [im.point(lambda v, d=mean(ref, c) - mean(img, c): max(0, min(255, round(v + d)))) for c, im in zip("RGB", img.split())]
    return Image.merge("RGB", bands)


def half(in_f, out_f):
    """IN shrunk to half and laid 2 by 2: the same size, its stones half as big."""
    img = Image.open(in_f).convert("RGB")
    w, h = img.size
    small = img.resize((w // 2, h // 2), Image.LANCZOS)
    out = Image.new("RGB", (w, h))
    for k in range(4):
        out.paste(small, ((k % 2) * (w // 2), (k // 2) * (h // 2)))
    out.save(out_f, optimize=True)
    print(out_f)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    if sys.argv[1] == "half":
        if len(sys.argv) != 4:
            sys.exit(__doc__)
        return half(sys.argv[2], sys.argv[3])
    if len(sys.argv) < 3 or sys.argv[2] not in PRESETS:
        sys.exit(__doc__)
    out_f, (cols, rows, stray, joint, bevel, kind) = sys.argv[1], PRESETS[sys.argv[2]]
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    g = guide(random.Random(seed), cols, rows, stray, joint, bevel)
    if len(sys.argv) > 4:
        g.save(sys.argv[4])
    canvas = Image.new("RGB", (2 * P, 2 * P))
    for k in range(4):
        canvas.paste(g, ((k % 2) * P, (k // 2) * P))
    painted = edit(canvas.convert("RGBA"), WORDS.format(kind), seed).convert("RGB")
    tile = match(wrap(painted), g)
    out = Image.new("RGB", (2 * P, 2 * P))
    for k in range(4):
        out.paste(tile, ((k % 2) * P, (k // 2) * P))
    out.save(out_f, optimize=True)
    print(out_f)


if __name__ == "__main__":
    main()
