#!/usr/bin/env python3
"""Paints the stone road's texture, `assets/painted/paving.png`, as cut setts
in rows (the owner, 2026-12-06: "more cut stone"; dokumentation/cut-stone-road-plan.md).

1. A guide: setts in rows across, each row set over by half a stone from the
   last, as the pixel art lays them (`render::cobble`): rows 4 world px apart,
   stones 5 to 9 px long, tight joints; in the pixel art's stone road colours
   times 1.15, as the other ground. Seamless over PERIOD world px.
2. Four of it, 2 by 2, painted by PixelLab's edit by text (`paint_building.edit`).
3. The middle period cut out, its edges joined to what the painting runs on
   into past them, so it wraps; laid 2 by 2 into 512 px for 128 world px.

The token is read from the PIXELLAB_SECRET environment variable; it is never
printed or written anywhere.

Run:
  python3 tools/paint_paving.py OUT.png [seed] [GUIDE.png]
"""
import os
import random
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint_building import edit  # noqa: E402

PERIOD = 64  # world px the pattern repeats over
T = 4  # texels a world px
P = PERIOD * T  # 256
ROW = 4 * T  # a row of setts, joint and all
JOINT = 3  # texels
BAND = 24  # texels over which the cut edges are joined

WORDS = (
    "top-down view straight from above of a road paved with many small cut granite setts, each stone "
    "exactly where the guide has it, the same size, rectangular dressed stones in staggered rows like "
    "brickwork, weathered flat tops, chipped corners, fine cracks, tight dark joints, a little moss in "
    "some joints, muted grey stone with faint warm and cool tints, painterly, even soft light, no "
    "shadows cast, seamless texture"
)


def shade(lvl):
    """The pixel art's stone road shade `lvl` (0 the joints to 15 the palest), times 1.15."""
    t = lvl / 15.0
    return tuple(min(255, round((a + (b - a) * t) * 1.15)) for a, b in zip((80, 82, 86), (160, 162, 166)))


def guide(rng):
    img = Image.new("RGB", (P, P), shade(0))
    px = img.load()
    for j in range(P // ROW):
        # Lengths 5 to 9 world px that fill the period exactly (the last
        # one up to 12, a short end joined to it).
        lens = []
        while sum(lens) < PERIOD:
            lens.append(rng.randint(5, 9))
        lens[-1] -= sum(lens) - PERIOD
        if lens[-1] < 4:
            tail = lens.pop()
            lens[-1] += tail
        assert sum(lens) == PERIOD
        start = (j % 2) * 3 * T + rng.randint(0, 1) * T
        for n in lens:
            base = rng.randint(8, 12)
            tint = rng.choice([(4, 2, -3), (0, 0, 0), (-3, 0, 4), (2, 2, 0)])
            w = n * T - JOINT
            for dy in range(ROW - JOINT):
                for dx in range(w):
                    lit = (dy < 2) + (dx < 2) - (dy >= ROW - JOINT - 2) - (dx >= w - 2)
                    c = shade(max(0, min(15, base + 2 * max(-1, min(1, lit)))))
                    x, y = (start + JOINT + dx) % P, j * ROW + dy
                    px[x, y] = tuple(max(0, min(255, a + b)) for a, b in zip(c, tint))
            start += n * T
    # A little moss in the joints.
    for _ in range(140):
        x, y = rng.randrange(P), rng.randrange(P)
        if px[x, y] == shade(0):
            for dx in range(rng.randint(2, 6)):
                if px[(x + dx) % P, y] == shade(0):
                    px[(x + dx) % P, y] = (86, 104, 62)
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


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out_f = sys.argv[1]
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    g = guide(random.Random(seed))
    if len(sys.argv) > 3:
        g.save(sys.argv[3])
    canvas = Image.new("RGB", (2 * P, 2 * P))
    for k in range(4):
        canvas.paste(g, ((k % 2) * P, (k // 2) * P))
    painted = edit(canvas.convert("RGBA"), WORDS, seed).convert("RGB")
    tile = match(wrap(painted), g)
    out = Image.new("RGB", (2 * P, 2 * P))
    for k in range(4):
        out.paste(tile, ((k % 2) * P, (k // 2) * P))
    out.save(out_f, optimize=True)
    print(out_f)


if __name__ == "__main__":
    main()
