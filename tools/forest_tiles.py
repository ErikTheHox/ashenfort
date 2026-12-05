#!/usr/bin/env python3
"""The painted woods seen from afar (dokumentation/painted-plan.md, part 4):
a wood of each canopy kind - oak with a maple in four, birch, spruce - made
of the game's own tree pictures (assets/painted/) the way the tree map
grows them: a tree in nineteen cells of twenty, five world pixels apart,
crowns 3.4 to 6.6 world pixels in radius, each turned its own way, their
shadows under them. Seamless; 512 px for 256 world pixels. The oak and the
birch woods in autumn and winter too (part 6), of those seasons' pictures
(`NAME_autumn.png`, `NAME_winter.png`), each tree where it stands in summer,
so the window can blend one season's wood into the next's.

    python3 tools/forest_tiles.py      (writes assets/painted/forest_*.png)
"""
import random
from PIL import Image

ASSETS = 'assets/painted/'
SIDE, PX = 512, 2  # texture pixels across, and to a world pixel
CELLS = 50  # across the tile: 5.12 world pixels a cell (config::TREE_CELL is 5)
CROWN = 2.35  # config::PAINTED_CROWN: a picture's width over its crown's radius
WOODS = {'oak': [('oak', 2, 3), ('maple', 2, 1)], 'birch': [('birch', 3, 1)], 'spruce': [('spruce', 4, 1)]}
# (The spruce is the same all year.)
SEASONS = {'oak': ['', '_autumn', '_winter'], 'birch': ['', '_autumn', '_winter'], 'spruce': ['']}


def wood(name, kinds, ground, season=''):
    rnd = random.Random(name)
    pictures = [[Image.open(f'{ASSETS}{k}_{i}{season}.png').convert('RGBA') for i in range(n)] for k, n, _ in kinds]
    weights = [w for _, _, w in kinds]
    cell = SIDE / CELLS
    trees = []
    for j in range(CELLS):
        for i in range(CELLS):
            if rnd.random() < 0.95:
                kind = rnd.choices(range(len(kinds)), weights)[0]
                picture = rnd.choice(pictures[kind])
                r = 1.0 + rnd.randint(6, 14) * 0.4
                d = max(2, round(r * CROWN * PX))
                img = picture.resize((d, d), Image.LANCZOS).rotate(rnd.uniform(0, 360), Image.BICUBIC, expand=True)
                trees.append(((i + rnd.random()) * cell, (j + rnd.random()) * cell, r, img))
    tile = Image.new('RGBA', (SIDE, SIDE), ground + (255,))

    def lay(img, x, y):
        # (Again a tile over where it crosses an edge, so the wood repeats seamlessly.)
        w, h = img.size
        for dx in (-SIDE, 0, SIDE):
            for dy in (-SIDE, 0, SIDE):
                left, top = round(x - w / 2) + dx, round(y - h / 2) + dy
                if left < SIDE and top < SIDE and left + w > 0 and top + h > 0:
                    tile.alpha_composite(img, (max(left, 0), max(top, 0)), (max(-left, 0), max(-top, 0)))

    # Their shadows first, as by day in the game (`painted.rs`), the sun high.
    for x, y, r, img in trees:
        shadow = Image.new('RGBA', img.size, (0, 0, 0, 0))
        shadow.putalpha(img.getchannel('A').point(lambda a: a * 38 // 100))
        lay(shadow, x, y - r * 0.5 * PX)
    for x, y, r, img in trees:
        lay(img, x, y)
    tile.convert('RGB').save(f'{ASSETS}forest_{name}{season}.png', optimize=True)


def main():
    # The ground under a wood: the grass's mean colour, in the shade.
    grass = Image.open(f'{ASSETS}grass.png').convert('RGB').resize((1, 1), Image.BOX).getpixel((0, 0))
    ground = tuple(round(c * 0.45) for c in grass)
    for name, kinds in WOODS.items():
        for season in SEASONS[name]:
            wood(name, kinds, ground, season)


if __name__ == '__main__':
    main()
