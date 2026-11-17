#!/usr/bin/env python3
"""Halves a pixel-art PNG (32x32 -> 16x16) keeping hard pixels: each 2x2
block becomes its most common opaque colour (clear if most of it is clear),
preferring the darkest colour on a tie so outlines survive.
Run: python3 tools/halve.py IN.png OUT.png"""
import sys
from collections import Counter
from PIL import Image

def halve(src, dst):
    im = Image.open(src).convert("RGBA")
    w, h = im.size
    out = Image.new("RGBA", (w // 2, h // 2), (0, 0, 0, 0))
    px, op = im.load(), out.load()
    for y in range(h // 2):
        for x in range(w // 2):
            block = [px[2 * x + dx, 2 * y + dy] for dy in (0, 1) for dx in (0, 1)]
            solid = [c for c in block if c[3] >= 128]
            if len(solid) < 2:
                continue
            counts = Counter(c[:3] for c in solid)
            best = max(counts.items(), key=lambda kv: (kv[1], -sum(kv[0])))[0]
            op[x, y] = best + (255,)
    out.save(dst)

if __name__ == "__main__":
    halve(sys.argv[1], sys.argv[2])
