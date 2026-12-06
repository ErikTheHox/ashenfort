#!/usr/bin/env python3
"""Draws the plans of the people's parts and the animals (two sheep, two pigs,
two cows, two horses: 2026-12-06) for `paint_parts.py`: flat shapes on white, 128 px, seen
from straight above, facing up the picture (north).

Run: python3 tools/people_plans.py OUT_DIR
"""
import math
import os
import sys

from PIL import Image, ImageDraw

S = 128
LINEN, LINEN_EDGE = (196, 184, 150), (120, 105, 80)
HAIR, SKIN = (96, 70, 46), (204, 164, 124)
WOOD, IRON = (130, 95, 60), (110, 110, 118)
BARK, CUT, ROPE = (110, 80, 50), (190, 150, 100), (170, 150, 110)
BONE, BONE_EDGE = (222, 214, 192), (150, 140, 118)
RUST, GUARD, GRIP = (140, 104, 80), (90, 70, 50), (70, 50, 35)


def canvas():
    im = Image.new("RGB", (S, S), (255, 255, 255))
    return im, ImageDraw.Draw(im)


def body():
    # Shoulders and the upper back, arms down at the sides.
    im, d = canvas()
    d.ellipse((16, 40, 112, 88), fill=LINEN, outline=LINEN_EDGE, width=3)
    d.line((64, 46, 64, 84), fill=LINEN_EDGE, width=2)
    return im


def head():
    # The crown of the head, the face's brow and nose just showing in front.
    im, d = canvas()
    d.ellipse((50, 36, 78, 52), fill=SKIN)
    d.ellipse((46, 42, 82, 82), fill=HAIR)
    return im


def hand():
    im, d = canvas()
    d.ellipse((52, 52, 76, 76), fill=SKIN, outline=(150, 112, 80), width=2)
    return im


def axe():
    # The handle up the picture, the head at its top end, the blade to the right.
    im, d = canvas()
    d.rectangle((60, 16, 68, 116), fill=WOOD)
    d.polygon([(56, 14), (92, 6), (96, 34), (56, 30)], fill=IRON)
    return im


def logs():
    # Three split logs side by side, lying up the picture, tied with two ropes.
    im, d = canvas()
    for x in (34, 56, 78):
        d.rounded_rectangle((x - 10, 16, x + 10, 112), radius=6, fill=BARK)
        d.ellipse((x - 9, 14, x + 9, 24), fill=CUT)
    for y in (44, 84):
        d.rectangle((22, y, 106, y + 5), fill=ROPE)
    return im


def bones():
    # A skeleton's shoulders from above: the collarbones, the shoulder blades
    # and the spine between them.
    im, d = canvas()
    d.arc((16, 36, 112, 92), 200, 340, fill=BONE, width=7)
    d.polygon([(30, 54), (56, 50), (52, 84), (34, 76)], fill=BONE, outline=BONE_EDGE)
    d.polygon([(98, 54), (72, 50), (76, 84), (94, 76)], fill=BONE, outline=BONE_EDGE)
    for y in range(44, 92, 7):
        d.ellipse((60, y, 68, y + 6), fill=BONE, outline=BONE_EDGE)
    return im


def skull():
    im, d = canvas()
    d.ellipse((46, 38, 82, 82), fill=BONE, outline=BONE_EDGE, width=2)
    d.line((60, 48, 66, 60, 62, 70), fill=BONE_EDGE, width=2)
    return im


def bony_hand():
    im, d = canvas()
    d.ellipse((54, 56, 74, 76), fill=BONE, outline=BONE_EDGE, width=2)
    for x in (56, 61, 66, 71):
        d.line((x, 56, x - 1, 46), fill=BONE, width=3)
    return im


def blade():
    # A rusted short sword, its point up the picture.
    im, d = canvas()
    d.polygon([(59, 14), (64, 6), (69, 14), (69, 88), (59, 88)], fill=RUST)
    d.rectangle((48, 88, 80, 94), fill=GUARD)
    d.rectangle((60, 94, 68, 116), fill=GRIP)
    return im


WOOL, WOOL_EDGE, CREAM = (236, 232, 220), (170, 164, 150), (226, 210, 176)
DARK_FACE, TAN_FACE = (40, 36, 34), (150, 110, 76)
PINK, PINK_EDGE, SNOUT, SPOT = (232, 170, 160), (176, 112, 106), (214, 136, 136), (60, 48, 46)
RED_BROWN, WHITE, BLACK, HORN = (140, 82, 50), (240, 236, 226), (34, 32, 32), (210, 196, 160)


def sheep(fleece, face):
    # Head up the picture: the face and ears ahead of a body of lumpy wool.
    def draw():
        im, d = canvas()
        d.ellipse((38, 26, 90, 116), fill=fleece, outline=WOOL_EDGE, width=2)
        for k in range(18):
            a = k / 18 * 2 * math.pi
            x, y = 64 + 25 * math.cos(a), 71 + 44 * math.sin(a)
            d.ellipse((x - 7, y - 7, x + 7, y + 7), fill=fleece, outline=WOOL_EDGE, width=1)
        d.ellipse((52, 8, 76, 36), fill=face)
        d.ellipse((40, 18, 54, 26), fill=face)
        d.ellipse((74, 18, 88, 26), fill=face)
        return im
    return draw


def pig(skin, spots):
    # Head up the picture: the snout's disc, two ears forward, a curly tail.
    def draw():
        im, d = canvas()
        d.ellipse((36, 22, 92, 116), fill=skin, outline=PINK_EDGE, width=2)
        d.ellipse((46, 8, 82, 40), fill=skin, outline=PINK_EDGE, width=2)
        d.ellipse((56, 2, 72, 14), fill=SNOUT, outline=PINK_EDGE, width=2)
        d.polygon([(46, 22), (36, 30), (50, 34)], fill=SNOUT)
        d.polygon([(82, 22), (92, 30), (78, 34)], fill=SNOUT)
        d.arc((58, 108, 70, 122), 0, 300, fill=PINK_EDGE, width=3)
        for (x, y, r) in spots:
            d.ellipse((x - r, y - r, x + r, y + r), fill=SPOT)
        return im
    return draw


def cow(hide, patches, face):
    # Head up the picture: horns and ears, the long back, the tail.
    def draw():
        im, d = canvas()
        d.rounded_rectangle((36, 30, 92, 118), radius=22, fill=hide, outline=(110, 100, 90), width=2)
        for (x0, y0, x1, y1) in patches:
            d.ellipse((x0, y0, x1, y1), fill=BLACK if hide == WHITE else WHITE)
        d.rounded_rectangle((50, 6, 78, 38), radius=10, fill=face)
        d.line((50, 12, 40, 6), fill=HORN, width=4)
        d.line((78, 12, 88, 6), fill=HORN, width=4)
        d.ellipse((38, 16, 50, 24), fill=hide)
        d.ellipse((78, 16, 90, 24), fill=hide)
        d.line((64, 118, 64, 126), fill=BLACK, width=3)
        return im
    return draw


BAY, CHESTNUT, MANE, BLAZE = (128, 84, 52), (150, 92, 54), (40, 30, 26), (236, 230, 216)


def horse(hide, mane, blaze):
    # Head up the picture: the long head and ears, the mane down the neck,
    # the barrel of the body, the tail.
    def draw():
        im, d = canvas()
        d.ellipse((44, 40, 84, 112), fill=hide, outline=(80, 56, 38), width=2)
        d.polygon([(56, 46), (72, 46), (68, 22), (60, 22)], fill=hide)
        d.rounded_rectangle((56, 2, 72, 30), radius=7, fill=hide, outline=(80, 56, 38), width=2)
        if blaze:
            d.line((64, 6, 64, 24), fill=BLAZE, width=4)
        d.polygon([(57, 6), (53, 0), (60, 3)], fill=hide)
        d.polygon([(71, 6), (75, 0), (68, 3)], fill=hide)
        d.line((64, 26, 64, 52), fill=mane, width=6)
        d.line((64, 108, 64, 127), fill=mane, width=7)
        return im
    return draw


PARTS = {"body": body, "head": head, "hand": hand, "axe": axe, "logs": logs, "bones": bones, "skull": skull, "bony_hand": bony_hand, "blade": blade,
         "sheep_0": sheep(WOOL, DARK_FACE), "sheep_1": sheep(CREAM, TAN_FACE),
         "pig_0": pig(PINK, []), "pig_1": pig(PINK, [(52, 60, 9), (76, 88, 11), (60, 100, 6)]),
         "cow_0": cow(RED_BROWN, [(52, 56, 70, 74)], WHITE), "cow_1": cow(WHITE, [(40, 44, 66, 74), (70, 80, 90, 108), (44, 92, 60, 112)], BLACK),
         "horse_0": horse(BAY, MANE, False), "horse_1": horse(CHESTNUT, MANE, True)}

if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    os.makedirs(out, exist_ok=True)
    for name, f in PARTS.items():
        f().save(os.path.join(out, name + ".png"))
        print(name)
