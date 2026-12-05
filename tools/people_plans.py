#!/usr/bin/env python3
"""Draws the plans of the people's parts for `paint_parts.py`: flat shapes on
white, 128 px, seen from straight above, facing up the picture (north).

Run: python3 tools/people_plans.py OUT_DIR
"""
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


PARTS = {"body": body, "head": head, "hand": hand, "axe": axe, "logs": logs, "bones": bones, "skull": skull, "bony_hand": bony_hand, "blade": blade}

if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    os.makedirs(out, exist_ok=True)
    for name, f in PARTS.items():
        f().save(os.path.join(out, name + ".png"))
        print(name)
