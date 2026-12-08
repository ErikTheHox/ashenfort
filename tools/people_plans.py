#!/usr/bin/env python3
"""Draws the plans of the people's parts and the animals (two sheep, two pigs,
two cows, two horses: 2026-12-06), the carts and a cart's load (2026-12-06,
painted-carts-plan.md) for `paint_parts.py`: flat shapes on white, 128 px, seen
from straight above, facing up the picture (north) - a cart's shafts up.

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


PLANK, PLANK_LIGHT, RIM, WHEEL = (138, 104, 66), (160, 124, 82), (104, 74, 46), (40, 30, 24)
CANVAS, CANVAS_HOOP, FIRE_RED = (214, 204, 176), (180, 170, 146), (176, 52, 40)
STAVE, HOOP, WATER = (98, 68, 40), (74, 76, 82), (70, 112, 152)


def bed(d, x0, y0, x1, y1, rim, rim_c):
    """A cart's bed: the rim, planks along it within."""
    d.rectangle((x0, y0, x1, y1), fill=rim_c)
    for k, x in enumerate(range(x0 + rim, x1 - rim + 1, 6)):
        d.rectangle((x, y0 + rim, min(x + 5, x1 - rim), y1 - rim), fill=PLANK if k % 2 else PLANK_LIGHT)


def barrel(d, x0, y0, x1, y1, hoops):
    """A barrel or tank lying along a cart: staves, iron hoops across, the
    water at the filling hole."""
    d.rounded_rectangle((x0, y0, x1, y1), radius=(x1 - x0) // 3, fill=STAVE, outline=(60, 40, 24), width=2)
    for x in range(x0 + 6, x1 - 3, 7):
        d.line((x, y0 + 4, x, y1 - 4), fill=(80, 54, 32), width=1)
    for y in hoops:
        d.rectangle((x0 + 1, y - 2, x1 - 1, y + 2), fill=HOOP)
    m = (x0 + x1) // 2
    d.ellipse((m - 5, (y0 + y1) // 2 - 5, m + 5, (y0 + y1) // 2 + 5), fill=WATER, outline=HOOP, width=2)


def wagon(top):
    # A horse cart (render::wagon), 14 world px to the cell: the bed nine
    # long and five wide, four wheels outside it, shafts ahead; `top` the
    # bare planks, "canvas" over hoops, or the fire wagon's red rim and tank.
    def draw():
        im, d = canvas()
        for y in (39, 89):
            d.rectangle((34, y - 2, 94, y + 2), fill=WHEEL)
            for x in (37, 91):
                d.rounded_rectangle((x - 4, y - 15, x + 4, y + 15), radius=4, fill=WHEEL)
                d.rectangle((x - 1, y - 12, x + 1, y + 12), fill=(70, 56, 44))
        for x in (50, 78):
            d.rectangle((x - 2, 4, x + 2, 26), fill=WOOD, outline=RIM)
        d.rectangle((50, 8, 78, 11), fill=WOOD)
        bed(d, 41, 23, 87, 105, 5, FIRE_RED if top == "fire" else RIM)
        if top == "canvas":
            d.rounded_rectangle((38, 31, 90, 97), radius=10, fill=CANVAS, outline=CANVAS_HOOP, width=2)
            for y in range(40, 96, 13):
                d.line((40, y, 88, y), fill=CANVAS_HOOP, width=3)
        elif top == "fire":
            barrel(d, 48, 29, 80, 99, (34, 52, 76, 94))
        return im
    return draw


def hand_cart(water):
    # A hand cart (render::hand_cart), 8 world px to the cell: the bed four
    # by four, a wheel either side, the shafts ahead to the hauler's hands;
    # the fire brigade's with a barrel lying along it.
    def draw():
        im, d = canvas()
        d.rectangle((26, 62, 102, 66), fill=WHEEL)
        for x in (104, 24):
            d.rounded_rectangle((x - 6, 44, x + 6, 84), radius=6, fill=WHEEL)
            d.rectangle((x - 1, 48, x + 1, 80), fill=(70, 56, 44))
        for x in (40, 88):
            d.rectangle((x - 3, 4, x + 3, 36), fill=WOOD, outline=RIM)
            d.rectangle((x - 4, 4, x + 4, 12), fill=(96, 70, 46))
        bed(d, 32, 32, 96, 96, 7, RIM)
        if water:
            barrel(d, 44, 36, 84, 92, (42, 52, 76, 86))
        return im
    return draw


def heap():
    # A cart's load (painted.rs tints it to the good's colour): sacks and
    # crates heaped, pale, filling the cell as they fill a cart's bed.
    im, d = canvas()
    sack, crate, tie = (226, 216, 190), (214, 196, 160), (176, 164, 136)
    d.rounded_rectangle((6, 6, 122, 122), radius=14, fill=(200, 190, 164))
    for (x0, y0, x1, y1) in ((10, 10, 58, 54), (62, 70, 118, 118)):
        d.rectangle((x0, y0, x1, y1), fill=crate, outline=tie, width=3)
        d.line((x0, y0, x1, y1), fill=tie, width=3)
        d.line((x0, y1, x1, y0), fill=tie, width=3)
    for (x, y, rx, ry) in ((92, 30, 26, 22), (34, 92, 24, 26), (66, 58, 22, 20), (24, 66, 16, 12), (96, 62, 20, 12)):
        d.ellipse((x - rx, y - ry, x + rx, y + ry), fill=sack, outline=tie, width=2)
        d.line((x - 4, y - ry + 2, x + 4, y - ry + 2), fill=tie, width=3)
    return im


# The soldiers' parts (2026-12-07, npc-fidelity-plan.md, *The soldiers*): each
# to the measures of the villager's own parts, so they lie where those do.
STEEL, STEEL_EDGE, DARK_IRON = (168, 170, 178), (96, 98, 106), (78, 78, 86)
CLOTH, CLOTH_EDGE, BRASS = (200, 188, 158), (130, 118, 94), (220, 180, 80)
SHIELD_RED, BOW_WOOD, STRING = (150, 44, 40), (150, 104, 58), (220, 214, 196)
MAIL, MAIL_EDGE, LEATHER, LEATHER_DARK = (128, 130, 138), (80, 82, 90), (118, 82, 50), (84, 56, 32)


def helm():
    # An iron cap from above, over the head's place: the dome, a ridge from
    # front to back, the rim, the nasal guard ahead.
    im, d = canvas()
    d.ellipse((40, 34, 88, 88), fill=DARK_IRON)
    d.ellipse((43, 37, 85, 85), fill=STEEL, outline=STEEL_EDGE, width=2)
    d.line((64, 38, 64, 84), fill=STEEL_EDGE, width=3)
    d.rectangle((61, 28, 67, 42), fill=DARK_IRON)
    for a in range(0, 360, 45):
        x, y = 64 + 22.5 * math.cos(math.radians(a)), 61 + 24.5 * math.sin(math.radians(a))
        d.ellipse((x - 2, y - 2, x + 2, y + 2), fill=(200, 200, 206))
    return im


def hood():
    # A cloth hood from above (tinted per arm in the game: pale wool), over
    # the head's place, its point falling down the back, the face's
    # opening a shadow ahead.
    im, d = canvas()
    d.polygon([(50, 76), (78, 76), (64, 106)], fill=CLOTH, outline=CLOTH_EDGE)
    d.ellipse((42, 36, 86, 86), fill=CLOTH, outline=CLOTH_EDGE, width=2)
    d.ellipse((54, 34, 74, 46), fill=(96, 84, 68))
    d.line((64, 48, 64, 104), fill=CLOTH_EDGE, width=2)
    return im


def sword():
    # A steel arming sword, its point up the picture, laid out as the
    # skeleton's blade is (the hilt at the same place).
    im, d = canvas()
    d.polygon([(59, 14), (64, 6), (69, 14), (69, 88), (59, 88)], fill=STEEL, outline=STEEL_EDGE)
    d.line((64, 16, 64, 84), fill=(206, 208, 214), width=2)
    d.rectangle((46, 88, 82, 94), fill=DARK_IRON)
    d.rectangle((60, 94, 68, 110), fill=(96, 62, 40))
    d.ellipse((58, 109, 70, 118), fill=DARK_IRON)
    return im


def shield():
    # A swordsman's round shield, face on: red, a brass rim, an iron boss.
    im, d = canvas()
    d.ellipse((12, 12, 116, 116), fill=BRASS)
    d.ellipse((19, 19, 109, 109), fill=SHIELD_RED)
    for x in (42, 64, 86):
        d.line((x, 22, x, 106), fill=(128, 36, 34), width=2)
    d.ellipse((52, 52, 76, 76), fill=STEEL, outline=DARK_IRON, width=3)
    return im


def plank_shield():
    # The militia's shield of planks, face on: boards side by side, two
    # battens across, a rope rim.
    im, d = canvas()
    d.ellipse((14, 14, 114, 114), fill=ROPE)
    for k, x in enumerate(range(20, 108, 16)):
        d.rectangle((x, 18, x + 15, 110), fill=PLANK if k % 2 else PLANK_LIGHT)
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).ellipse((20, 20, 108, 108), fill=255)
    rope = Image.new("RGB", (S, S), ROPE)
    ImageDraw.Draw(rope).ellipse((14, 14, 114, 114), outline=(130, 110, 80), width=2)
    im = Image.composite(im, rope, mask)
    white = Image.new("L", (S, S), 255)
    ImageDraw.Draw(white).ellipse((14, 14, 114, 114), fill=0)
    im.paste((255, 255, 255), (0, 0), white)
    d = ImageDraw.Draw(im)
    for y in (44, 84):
        d.rectangle((26, y, 102, y + 6), fill=RIM)
    return im


def bow():
    # A bow held across the front, seen from above: the stave bent forward
    # (up the picture), the string straight behind it, the grip wrapped.
    # (The stave thick: drawn some 4 world pixels across, a thinner one
    # came out under a screen pixel and was lost.)
    im, d = canvas()
    d.arc((6, 30, 122, 150), 200, 340, fill=BOW_WOOD, width=16)
    d.line((12, 70, 116, 70), fill=STRING, width=3)
    d.rectangle((55, 28, 73, 46), fill=(84, 56, 32))
    return im


def spear():
    # The militia's wooden spear, its point up the picture: a long shaft,
    # the point fire-hardened, charred black, a binding below it.
    im, d = canvas()
    d.rectangle((61, 20, 67, 124), fill=WOOD, outline=RIM)
    d.polygon([(60, 26), (64, 2), (68, 26)], fill=(58, 42, 30))
    d.rectangle((60, 30, 68, 36), fill=ROPE)
    return im


def staff():
    # A mage's (and the necromancer's) staff, its head up the picture: a
    # crooked length of wood, a knot at the top.
    im, d = canvas()
    pts = [(64 + 3 * math.sin(y / 9.0), y) for y in range(20, 126, 4)]
    d.line(pts, fill=(104, 76, 50), width=7, joint="curve")
    d.ellipse((55, 6, 73, 26), fill=(84, 60, 40), outline=(60, 42, 28), width=2)
    return im


def mail():
    # Mail over the shoulders and back, in the body's shape: iron rings.
    im, d = canvas()
    d.ellipse((16, 40, 112, 88), fill=MAIL, outline=MAIL_EDGE, width=3)
    for y in range(46, 86, 5):
        for x in range(22 + (y // 5 % 2) * 2, 108, 5):
            if ((x - 64) / 46) ** 2 + ((y - 64) / 22) ** 2 < 0.9:
                d.ellipse((x - 2, y - 2, x + 2, y + 2), outline=MAIL_EDGE)
    d.line((64, 46, 64, 84), fill=MAIL_EDGE, width=2)
    return im


def leather():
    # Leather armour over the shoulders and back, in the body's shape:
    # pauldrons over the shoulders, a strap across, stitching.
    im, d = canvas()
    d.ellipse((16, 40, 112, 88), fill=LEATHER, outline=LEATHER_DARK, width=3)
    d.ellipse((12, 44, 44, 82), fill=LEATHER_DARK)
    d.ellipse((84, 44, 116, 82), fill=LEATHER_DARK)
    d.line((34, 48, 94, 82), fill=LEATHER_DARK, width=6)
    for x in range(30, 100, 8):
        d.line((x, 52, x + 3, 52), fill=(160, 124, 84), width=1)
    return im


# The dead's (2026-12-07, npc-fidelity-plan.md, *The dead*): the armoured
# dead's rusted iron, the necromancer's robe (pale, tinted in the game).
RUSTY, RUSTY_EDGE, RUST_SPOT = (128, 96, 72), (78, 56, 40), (156, 86, 44)
ROBE, ROBE_EDGE = (196, 186, 166), (120, 108, 90)


def rusty_helm():
    # A rusted iron helm over the skull's place: a dented dome, a broken rim,
    # rust running down it.
    im, d = canvas()
    d.ellipse((40, 34, 88, 88), fill=RUSTY_EDGE)
    d.ellipse((43, 37, 85, 85), fill=RUSTY)
    d.line((64, 38, 64, 84), fill=RUSTY_EDGE, width=3)
    d.chord((40, 34, 88, 88), 300, 340, fill=(255, 255, 255))
    for (x, y, r) in ((54, 50, 5), (74, 66, 4), (58, 74, 3), (70, 46, 3)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=RUST_SPOT)
    d.ellipse((66, 56, 76, 64), fill=(104, 78, 58))
    return im


def rusty_plate():
    # Rusted plate over a skeleton's shoulders: a pauldron on each, a back
    # plate between, the spine's bones showing at the gaps.
    im, d = canvas()
    for y in range(44, 94, 7):
        d.ellipse((60, y, 68, y + 6), fill=BONE, outline=BONE_EDGE)
    d.ellipse((12, 42, 48, 86), fill=RUSTY, outline=RUSTY_EDGE, width=3)
    d.ellipse((80, 42, 116, 86), fill=RUSTY, outline=RUSTY_EDGE, width=3)
    d.rounded_rectangle((46, 46, 82, 80), radius=8, fill=RUSTY, outline=RUSTY_EDGE, width=3)
    for (x, y, r) in ((26, 56, 5), (100, 70, 5), (58, 58, 4), (72, 72, 3), (34, 74, 3)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=RUST_SPOT)
    for (x, y) in ((30, 50), (98, 50), (52, 52), (76, 52)):
        d.ellipse((x - 2, y - 2, x + 2, y + 2), fill=(170, 150, 120))
    return im


def robe():
    # A robe over the shoulders, seen from above (pale: tinted in the game),
    # ragged where it hangs, a seam down the back.
    im, d = canvas()
    d.ellipse((14, 38, 114, 92), fill=ROBE, outline=ROBE_EDGE, width=3)
    teeth = [(18, 76)] + [(x, 92 + (6 if k % 2 else -2)) for k, x in enumerate(range(24, 108, 8))] + [(110, 76)]
    d.polygon(teeth, fill=ROBE, outline=ROBE_EDGE)
    d.line((64, 44, 64, 96), fill=ROBE_EDGE, width=2)
    for x in (36, 92):
        d.line((x, 50, x + (4 if x < 64 else -4), 86), fill=ROBE_EDGE, width=2)
    return im


# The dead's beasts (2026-12-07, npc-fidelity-plan.md, *The dead*), each
# its whole self in one picture (a giant's club its own), facing up the
# picture, to the frame's measures: a giant's cell 20 world px across, a
# hound's 8, the bloated dead's 7, a crow's 8.
GIANT_SKIN, GIANT_BACK, GIANT_EDGE, GIANT_HEAD = (130, 128, 112), (104, 102, 90), (58, 56, 50), (176, 168, 144)
BLOAT, BLOTCH = (184, 176, 124), (132, 118, 80)
CROW_BLACK, CROW_WING, BEAK = (20, 18, 22), (40, 36, 44), (212, 200, 164)


def giant():
    # A giant from above: hunched shoulders and back, the bald head a little
    # forward of the middle, the arms hanging at its sides.
    im, d = canvas()
    for x in (14, 114):
        d.ellipse((x - 8, 52, x + 8, 76), fill=GIANT_SKIN, outline=GIANT_EDGE, width=2)
    d.ellipse((18, 38, 110, 90), fill=GIANT_SKIN, outline=GIANT_EDGE, width=3)
    d.chord((18, 38, 110, 90), 0, 180, fill=GIANT_BACK, outline=GIANT_EDGE, width=3)
    d.ellipse((48, 40, 80, 72), fill=GIANT_EDGE)
    d.ellipse((51, 43, 77, 69), fill=GIANT_HEAD)
    return im


def club():
    # A giant's club: a rough-hewn log, its heavy knotted end up the picture.
    im, d = canvas()
    d.polygon([(58, 122), (70, 122), (76, 44), (52, 44)], fill=(110, 78, 48), outline=(70, 50, 32))
    d.ellipse((42, 6, 86, 52), fill=(96, 68, 42), outline=(70, 50, 32), width=3)
    for (x, y) in ((52, 20), (76, 28), (62, 40), (70, 12)):
        d.ellipse((x - 4, y - 4, x + 4, y + 4), fill=(70, 50, 32))
    return im


def hound():
    # A hound of the dead from above: a long skull ahead, the spine, the ribs
    # either side, four legs splayed as it runs, a tail.
    im, d = canvas()
    d.line((64, 100, 60, 126), fill=BONE, width=4)
    for (x0, y0, x1, y1) in ((52, 46, 30, 30), (76, 46, 98, 34), (52, 88, 32, 104), (76, 88, 96, 108)):
        d.line((x0, y0, x1, y1), fill=BONE, width=5)
    for y in range(44, 98, 9):
        d.arc((44, y - 6, 84, y + 10), 200, 340, fill=BONE, width=4)
        d.arc((44, y - 6, 84, y + 10), 20, 160, fill=(70, 64, 58), width=2)
    for y in range(36, 104, 6):
        d.ellipse((60, y, 68, y + 6), fill=BONE, outline=BONE_EDGE)
    d.polygon([(56, 38), (72, 38), (70, 10), (64, 2), (58, 10)], fill=BONE, outline=BONE_EDGE)
    d.ellipse((58, 18, 62, 24), fill=(40, 36, 34))
    d.ellipse((66, 18, 70, 24), fill=(40, 36, 34))
    return im


def bloated():
    # One of the bloated dead from above: a swollen round body, blotched,
    # a small pale head ahead.
    im, d = canvas()
    d.ellipse((22, 30, 106, 114), fill=BLOAT, outline=BLOTCH, width=3)
    for (x, y, r) in ((44, 56, 9), (80, 70, 11), (56, 92, 8), (86, 98, 6), (38, 84, 6), (70, 46, 5)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=BLOTCH)
    d.ellipse((52, 10, 76, 36), fill=(200, 196, 172), outline=BLOTCH, width=2)
    return im


def crow(open_wings):
    # A carrion crow from above, its beak up the picture: wings spread, or
    # folded along its back as it pecks.
    def draw():
        im, d = canvas()
        if open_wings:
            for side in (-1, 1):
                pts = [(64 + side * 8, 44), (64 + side * 58, 58), (64 + side * 60, 72), (64 + side * 44, 74), (64 + side * 8, 70)]
                d.polygon(pts, fill=CROW_WING, outline=CROW_BLACK)
                for k in range(3):
                    x = 64 + side * (30 + 10 * k)
                    d.line((x, 50 + 2 * k, x + side * 4, 74), fill=CROW_BLACK, width=2)
        d.polygon([(56, 92), (72, 92), (80, 122), (48, 122)], fill=CROW_BLACK)
        d.ellipse((50 if not open_wings else 54, 30, 78 if not open_wings else 74, 98), fill=CROW_BLACK, outline=CROW_WING, width=2)
        d.ellipse((55, 16, 73, 36), fill=CROW_BLACK)
        d.polygon([(60, 18), (64, 2), (68, 18)], fill=BEAK)
        return im
    return draw



# The villagers' tools and loads (2026-12-07, npc-fidelity-plan.md, *Tools
# and loads*). A tool as the axe: its handle up the middle of the picture,
# held at the foot (row 116), its head at the top (row 6); drawn as long as
# the swing reaches, as wide as a figure. A load as the logs: what is carried
# in both arms ahead of the body, its far side up the picture.
STEEL_DARK, ASH, TINE = (96, 98, 106), (150, 116, 76), (120, 120, 126)


def pick():
    # A miner's pick: an iron head across the top, pointed both ends.
    im, d = canvas()
    d.rectangle((60, 22, 68, 116), fill=WOOD)
    d.polygon([(10, 26), (40, 12), (64, 10), (88, 12), (118, 26), (88, 22), (64, 24), (40, 22)], fill=IRON)
    d.rectangle((58, 10, 70, 28), fill=STEEL_DARK)
    return im


def hammer():
    # A builder's and smith's hammer: a short haft, a heavy head across it.
    im, d = canvas()
    d.rectangle((60, 30, 68, 116), fill=WOOD)
    d.rectangle((40, 6, 88, 34), fill=IRON)
    d.rectangle((40, 6, 48, 34), fill=STEEL_DARK)
    return im


def scythe():
    # A scythe: a long snath up the picture, the curved blade at its top
    # sweeping out to the left, a grip half way.
    im, d = canvas()
    d.rectangle((60, 12, 68, 116), fill=ASH)
    d.rectangle((52, 62, 76, 68), fill=WOOD)
    d.polygon([(66, 8), (50, 6), (30, 8), (12, 14), (4, 22), (20, 18), (40, 16), (66, 18)], fill=IRON)
    d.line((6, 21, 30, 15, 50, 14, 64, 14), fill=(176, 178, 186), width=2)
    return im


def saw():
    # A carpenter's saw: a broad steel blade up the picture, its teeth down
    # the left edge, the wooden handle at the foot.
    im, d = canvas()
    d.polygon([(56, 6), (78, 6), (82, 86), (52, 86)], fill=IRON)
    for y in range(8, 86, 6):
        d.polygon([(56 - (y - 6) * 4 // 80, y), (50 - (y - 6) * 4 // 80, y + 3), (56 - (y - 6) * 4 // 80, y + 6)], fill=STEEL_DARK)
    d.rounded_rectangle((50, 84, 82, 116), radius=6, fill=WOOD)
    d.rectangle((60, 92, 72, 108), fill=(255, 255, 255))
    return im


def paddle():
    # A brewer's and tanner's stirring paddle: a long pole, a flat blade.
    im, d = canvas()
    d.rectangle((60, 40, 68, 116), fill=WOOD)
    d.rounded_rectangle((50, 6, 78, 46), radius=6, fill=ASH)
    return im


def scraper():
    # A tanner's fleshing knife: a curved blade across the top, a short haft.
    im, d = canvas()
    d.rectangle((60, 30, 68, 116), fill=WOOD)
    d.arc((24, 4, 104, 60), 200, 340, fill=IRON, width=12)
    return im


def knife():
    # A knife: a short blade, its point up, a wooden handle.
    im, d = canvas()
    d.polygon([(60, 70), (60, 14), (64, 6), (70, 18), (70, 70)], fill=IRON)
    d.rectangle((58, 70, 72, 116), fill=WOOD)
    return im


def peel():
    # A baker's peel: a long pole, a broad flat board at its end.
    im, d = canvas()
    d.rectangle((60, 40, 68, 116), fill=ASH)
    d.rounded_rectangle((38, 6, 90, 46), radius=10, fill=(196, 166, 120))
    return im


def fork():
    # A pitchfork: a long haft, three iron tines at its end.
    im, d = canvas()
    d.rectangle((60, 34, 68, 116), fill=ASH)
    d.rectangle((42, 30, 86, 38), fill=TINE)
    for x in (44, 61, 78):
        d.polygon([(x, 34), (x + 6, 34), (x + 4, 6), (x + 2, 6)], fill=TINE)
    return im


SACKCLOTH, SACK_TIE = (224, 210, 172), (160, 140, 100)


def sack():
    # A full sack, tied at its far end (painted.rs tints it to what is in it).
    im, d = canvas()
    d.rounded_rectangle((22, 24, 106, 116), radius=30, fill=SACKCLOTH, outline=SACK_TIE, width=3)
    d.polygon([(52, 26), (64, 8), (76, 26)], fill=SACKCLOTH, outline=SACK_TIE)
    d.rectangle((54, 22, 74, 28), fill=SACK_TIE)
    return im


def basket():
    # A round wicker basket heaped with mushrooms and berries.
    im, d = canvas()
    d.ellipse((10, 10, 118, 118), fill=(150, 110, 60), outline=(100, 70, 40), width=6)
    for (x, y, r) in ((44, 46, 16), (80, 40, 14), (70, 76, 18), (40, 84, 12), (90, 86, 10)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=(196, 150, 100), outline=(130, 90, 60), width=2)
    for (x, y) in ((58, 56), (62, 62), (54, 64), (96, 60), (100, 66), (30, 64), (60, 100), (66, 96)):
        d.ellipse((x - 5, y - 5, x + 5, y + 5), fill=(120, 30, 50))
    d.arc((20, 20, 108, 108), 250, 290, fill=(100, 70, 40), width=8)
    return im


def meat():
    # A haunch of meat, the bone's end showing at the near side.
    im, d = canvas()
    d.ellipse((22, 8, 106, 100), fill=(160, 60, 52), outline=(110, 40, 36), width=3)
    d.ellipse((40, 24, 80, 60), fill=(236, 214, 200))
    d.rectangle((58, 96, 70, 118), fill=(232, 222, 200))
    d.ellipse((54, 108, 74, 124), fill=(232, 222, 200))
    return im


def fish():
    # Three fish strung by their gills, heads up the picture.
    im, d = canvas()
    for x, top in ((40, 10), (64, 4), (88, 12)):
        d.ellipse((x - 11, top, x + 11, top + 84), fill=(170, 184, 192), outline=(100, 110, 120), width=2)
        d.polygon([(x, top + 80), (x - 12, top + 104), (x + 12, top + 104)], fill=(140, 150, 160))
        d.ellipse((x - 4, top + 10, x + 2, top + 16), fill=(30, 30, 34))
    d.line((30, 22, 98, 22), fill=ROPE, width=3)
    return im


def hide_roll():
    # A rolled hide of leather, tied round twice, lying across the arms.
    im, d = canvas()
    d.rounded_rectangle((8, 40, 120, 88), radius=22, fill=(150, 96, 56), outline=(100, 60, 34), width=3)
    d.ellipse((4, 40, 30, 88), fill=(176, 120, 76), outline=(100, 60, 34), width=3)
    for x in (44, 90):
        d.rectangle((x, 38, x + 6, 90), fill=ROPE)
    return im


def stone():
    # A squared block of stone, its top face lit.
    im, d = canvas()
    d.polygon([(18, 30), (104, 20), (112, 96), (24, 108)], fill=(140, 138, 132), outline=(96, 94, 90))
    d.polygon([(18, 30), (104, 20), (100, 34), (24, 42)], fill=(170, 168, 160))
    return im


def bucket():
    # A wooden bucket full of water, iron hoops, a rope handle across it.
    im, d = canvas()
    d.ellipse((14, 14, 114, 114), fill=(120, 86, 56), outline=(70, 70, 76), width=6)
    d.ellipse((26, 26, 102, 102), fill=(96, 140, 180))
    d.line((14, 64, 114, 64), fill=ROPE, width=4)
    return im


def bundle():
    # All a family owns tied up in a blanket, its knot at the top.
    im, d = canvas()
    d.rounded_rectangle((14, 30, 114, 116), radius=24, fill=(198, 170, 120), outline=(140, 110, 70), width=3)
    d.line((18, 70, 110, 76), fill=(140, 110, 70), width=3)
    d.polygon([(48, 34), (64, 10), (80, 34)], fill=(180, 150, 100), outline=(140, 110, 70))
    d.ellipse((56, 20, 72, 36), fill=(160, 130, 86))
    return im


# The boats and the animals about the houses (2026-12-07, npc-fidelity-plan.md,
# *Boats and the animals about the houses*): a boat's bow up the picture.
TAR, PLANK, PLANK_EDGE, THWART = (52, 44, 38), (130, 94, 60), (86, 62, 40), (150, 112, 72)
TUNIC = (62, 96, 124)


def boat_hull(d):
    # A clinker rowing boat, its bow up the picture: the hull, the planks'
    # lines along it, three thwarts across.
    d.polygon([(64, 6), (80, 22), (86, 50), (86, 96), (80, 116), (48, 116), (42, 96), (42, 50), (48, 22)], fill=PLANK, outline=PLANK_EDGE)
    d.polygon([(64, 14), (76, 28), (80, 52), (80, 94), (76, 110), (52, 110), (48, 94), (48, 52), (52, 28)], fill=(112, 80, 52))
    for y in (40, 66, 94):
        d.rectangle((48, y, 80, y + 6), fill=THWART)


def boat(manned):
    def f():
        im, d = canvas()
        boat_hull(d)
        if manned:
            # A fisher at the oars on the middle thwart, facing the stern;
            # the oars out over each side.
            d.line((8, 60, 120, 72), fill=WOOD, width=5)
            d.ellipse((50, 56, 78, 80), fill=TUNIC)
            d.ellipse((56, 60, 72, 76), fill=HAIR)
            d.rectangle((54, 96, 74, 104), fill=(170, 160, 140))
        return im
    return f


def upturned():
    # A rowing boat lying upturned on the shore, its bow up the picture:
    # the tarred bottom, the keel along its middle.
    im, d = canvas()
    d.polygon([(64, 6), (80, 22), (86, 50), (86, 96), (80, 116), (48, 116), (42, 96), (42, 50), (48, 22)], fill=TAR, outline=(30, 26, 22))
    d.line((64, 8, 64, 114), fill=(90, 74, 56), width=4)
    for x in (52, 76):
        d.line((x, 26, x, 108), fill=(66, 56, 46), width=2)
    return im


def nets():
    # Nets hung to dry between two poles, lying across the picture.
    im, d = canvas()
    for x in (8, 112):
        d.ellipse((x, 54, x + 8, 62), fill=WOOD)
    d.polygon([(14, 52), (116, 52), (110, 78), (64, 84), (20, 78)], fill=(200, 190, 160))
    for k in range(0, 104, 8):
        d.line((14 + k, 52, 20 + k * 0.9, 82), fill=(150, 140, 116), width=1)
    for y in (60, 68, 76):
        d.line((16, y, 114, y), fill=(150, 140, 116), width=1)
    d.line((12, 54, 116, 54), fill=ROPE, width=3)
    return im


def hen():
    # A white hen from above, her head up the picture: the red comb, the
    # wings folded, the tail feathers behind (painted.rs tints her).
    im, d = canvas()
    d.ellipse((34, 34, 94, 110), fill=(236, 232, 222), outline=(170, 164, 150), width=2)
    d.polygon([(48, 96), (64, 124), (80, 96)], fill=(220, 214, 200))
    d.ellipse((50, 12, 78, 44), fill=(240, 236, 226))
    d.polygon([(58, 10), (64, 2), (70, 10), (66, 20), (62, 20)], fill=(196, 48, 40))
    d.polygon([(60, 12), (64, 4), (68, 12)], fill=(220, 170, 60))
    return im


DOG, DOG_EDGE = (214, 196, 160), (150, 130, 100)


def dog(lying):
    # A pale dog from above (painted.rs tints it to the coat): standing, its
    # head up the picture, ears, the tail behind; or lying curled round.
    def f():
        im, d = canvas()
        if lying:
            d.ellipse((24, 30, 104, 104), fill=DOG, outline=DOG_EDGE, width=2)
            d.arc((30, 36, 98, 98), 120, 330, fill=DOG_EDGE, width=3)
            d.ellipse((60, 62, 92, 92), fill=(226, 210, 176), outline=DOG_EDGE)
            d.polygon([(64, 66), (60, 54), (70, 62)], fill=DOG_EDGE)
            d.polygon([(86, 66), (92, 54), (94, 66)], fill=DOG_EDGE)
        else:
            d.ellipse((46, 36, 82, 104), fill=DOG, outline=DOG_EDGE, width=2)
            d.ellipse((50, 10, 78, 42), fill=(226, 210, 176), outline=DOG_EDGE)
            d.polygon([(50, 22), (46, 10), (56, 16)], fill=DOG_EDGE)
            d.polygon([(78, 22), (82, 10), (72, 16)], fill=DOG_EDGE)
            d.ellipse((60, 4, 68, 12), fill=(60, 50, 44))
            d.line((64, 102, 62, 124), fill=DOG, width=6)
        return im
    return f


# The goods on yards, stacks and the work floors' piles (2026-12-07,
# npc-fidelity-plan.md, *Goods*): each seen from straight above.
CRATE_WOOD, CRATE_EDGE, CRATE_DARK = (176, 136, 90), (110, 80, 50), (70, 52, 34)


def open_crate():
    # A storage yard's crate, its lid off: the boards round its rim, the
    # dark inside where its goods lie (painted.rs lays them in it).
    im, d = canvas()
    d.rectangle((10, 10, 118, 118), fill=CRATE_WOOD, outline=CRATE_EDGE, width=3)
    d.rectangle((24, 24, 104, 104), fill=CRATE_DARK)
    for x in (10, 112):
        d.rectangle((x, 10, x + 6, 118), fill=CRATE_EDGE)
    return im


def crate():
    # A closed crate: its lid of three boards, a batten across them.
    im, d = canvas()
    d.rectangle((10, 10, 118, 118), fill=CRATE_WOOD, outline=CRATE_EDGE, width=3)
    for y in (46, 82):
        d.line((12, y, 116, y), fill=CRATE_EDGE, width=3)
    d.line((14, 14, 114, 114), fill=CRATE_EDGE, width=6)
    return im


def loose_heap():
    # A loose heap of rough lumps, pale (painted.rs tints it: coal, ore,
    # stone, sulphur, crystals, hay).
    im, d = canvas()
    d.ellipse((8, 8, 120, 120), fill=(200, 198, 192), outline=(150, 148, 142), width=2)
    for (x, y, r) in ((44, 40, 14), (78, 36, 12), (60, 64, 16), (34, 74, 12), (88, 72, 14), (56, 96, 12), (86, 98, 10), (24, 50, 8), (102, 50, 8)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=(224, 222, 216), outline=(160, 158, 152), width=2)
    return im


def barrel_top():
    # A barrel standing, seen from above: its lid, the staves' ends, two
    # iron hoops round it.
    im, d = canvas()
    d.ellipse((10, 10, 118, 118), fill=(120, 86, 54), outline=(70, 70, 76), width=6)
    d.ellipse((24, 24, 104, 104), fill=(146, 110, 70), outline=(70, 70, 76), width=4)
    for x in (48, 64, 80):
        d.line((x, 26, x, 102), fill=(110, 80, 50), width=2)
    return im


def loaves():
    # Four round loaves of bread, crusts browned.
    im, d = canvas()
    for (x, y) in ((40, 40), (88, 40), (40, 88), (88, 88)):
        d.ellipse((x - 26, y - 24, x + 26, y + 24), fill=(196, 136, 70), outline=(140, 90, 40), width=3)
        d.line((x - 12, y - 6, x + 12, y - 6), fill=(230, 190, 130), width=3)
    return im


def ingots():
    # Iron bars stacked in two crossed layers.
    im, d = canvas()
    for y in (22, 52, 82):
        d.rectangle((14, y, 114, y + 22), fill=(100, 100, 108), outline=(60, 60, 66), width=2)
    for x in (30, 76):
        d.rectangle((x, 12, x + 22, 116), fill=(126, 126, 134), outline=(70, 70, 76), width=2)
    return im

# The things by the doors and the smithy's anvil (2026-12-07): each lies
# with its long side across the picture, as `Pose::yard_things` stamps it
# along the building's u.
PALE_WOOD, PALE_EDGE = (176, 150, 112), (120, 96, 66)
STRAW, STRAW_EDGE = (214, 184, 100), (160, 130, 60)


def bench():
    # A plain bench: a seat of two planks, its legs' ends at either end.
    im, d = canvas()
    d.rectangle((4, 48, 124, 80), fill=PALE_WOOD, outline=PALE_EDGE, width=3)
    d.line((6, 64, 122, 64), fill=PALE_EDGE, width=2)
    for x in (14, 106):
        d.rectangle((x, 50, x + 8, 78), fill=PALE_EDGE)
    return im


def washing_line():
    # A line between two posts, linen pegged along it.
    im, d = canvas()
    for x in (2, 116):
        d.rectangle((x, 56, x + 10, 66), fill=WOOD)
    d.line((8, 61, 120, 61), fill=ROPE, width=2)
    for x0, x1, c in ((18, 34, (232, 228, 214)), (38, 56, (90, 110, 150)), (60, 72, (232, 228, 214)),
                      (76, 94, (170, 70, 60)), (98, 110, (200, 190, 150))):
        d.rectangle((x0, 54, x1, 74), fill=c, outline=(120, 110, 96), width=1)
    return im


def hay_bale():
    # A bale of straw, end on: two bands of twine round it.
    im, d = canvas()
    d.rectangle((26, 10, 102, 118), fill=STRAW, outline=STRAW_EDGE, width=3)
    for y in (40, 88):
        d.line((26, y, 102, y), fill=(140, 110, 60), width=3)
    for k in range(6):
        d.line((34 + k * 12, 14, 30 + k * 12, 114), fill=(196, 166, 86), width=1)
    return im


def trough():
    # A long trough of thick planks, water in it.
    im, d = canvas()
    d.rectangle((4, 40, 124, 88), fill=PALE_WOOD, outline=PALE_EDGE, width=3)
    d.rectangle((16, 52, 112, 76), fill=(70, 100, 116), outline=PALE_EDGE, width=2)
    return im


def woodpile():
    # Split firewood stacked side by side along it, a stake at each end.
    im, d = canvas()
    d.rectangle((6, 48, 122, 80), fill=BARK)
    for x in range(10, 118, 8):
        d.rectangle((x, 50, x + 6, 78), fill=CUT if x % 16 == 10 else (150, 110, 70), outline=BARK, width=1)
    for x in (0, 120):
        d.rectangle((x, 46, x + 8, 82), fill=WOOD, outline=(80, 60, 40), width=1)
    return im


def chopping_block():
    # A stump to split logs on: its cut top pale, rings in it, bark round it.
    im, d = canvas()
    d.ellipse((12, 12, 116, 116), fill=BARK, outline=(80, 60, 40), width=3)
    d.ellipse((24, 24, 104, 104), fill=CUT)
    for r in (28, 18, 8):
        d.ellipse((64 - r, 64 - r, 64 + r, 64 + r), outline=(160, 120, 80), width=2)
    d.line((40, 52, 84, 70), fill=(120, 90, 60), width=3)
    return im


def hive():
    # A box hive of pale boards, its dark lid on top.
    im, d = canvas()
    d.rectangle((12, 12, 116, 116), fill=(214, 200, 160), outline=(150, 130, 96), width=4)
    d.rectangle((38, 38, 90, 90), fill=(110, 80, 50), outline=(80, 60, 40), width=3)
    for y in (26, 102):
        d.line((16, y, 112, y), fill=(170, 150, 110), width=2)
    return im


def ale_table():
    # A table of worn planks, a dark bench along each long side.
    im, d = canvas()
    for y in (8, 100):
        d.rectangle((6, y, 122, y + 20), fill=(110, 76, 48), outline=(70, 50, 34), width=2)
    d.rectangle((2, 36, 126, 92), fill=(160, 120, 80), outline=(100, 72, 46), width=3)
    for y in (54, 74):
        d.line((4, y, 124, y), fill=(120, 88, 56), width=2)
    return im


def log_seat():
    # A log split along its length, lying flat side up: a seat by a fire.
    im, d = canvas()
    d.rounded_rectangle((4, 50, 124, 78), radius=12, fill=BARK, outline=(80, 60, 40), width=2)
    d.rounded_rectangle((10, 54, 118, 74), radius=8, fill=CUT)
    for y in (60, 68):
        d.line((16, y, 112, y), fill=(160, 120, 80), width=1)
    return im


def smoking_rack():
    # A pole between two posts, strips of meat hung along it to smoke.
    im, d = canvas()
    for x in (2, 116):
        d.rectangle((x, 44, x + 10, 54), fill=WOOD)
    d.line((8, 49, 120, 49), fill=WOOD, width=4)
    for k, x in enumerate(range(18, 112, 12)):
        d.rectangle((x, 46, x + 8, 80 if k % 2 else 74), fill=(130, 40, 36) if k % 2 else (100, 34, 30), outline=(70, 26, 22), width=1)
    return im


def anvil():
    # A smith's anvil: its dark iron body, the horn to one end, the flat face.
    im, d = canvas()
    d.polygon([(4, 64), (34, 46), (110, 46), (124, 52), (124, 76), (110, 82), (34, 82)], fill=(70, 70, 76), outline=(40, 40, 46))
    d.rectangle((44, 52, 112, 76), fill=(120, 122, 128), outline=(60, 60, 66), width=2)
    return im


# The charcoal kiln and the mushroom farm's racks (2026-12-08, painted-plan.md,
# *Kilns and racks*): seen from straight above, the kiln round, filling the
# picture; a rack with its long side across the picture, as a yard thing.
def kiln_wood():
    # A charcoal burner's stack before it is covered: billets stood on end
    # close together in rings round a dark flue in the middle.
    im, d = canvas()
    d.ellipse((6, 6, 122, 122), fill=BARK, outline=(80, 60, 40), width=3)
    for ring, (r, n) in enumerate(((50, 26), (38, 20), (26, 14), (15, 8))):
        for k in range(n):
            a = (k + ring * 0.5) / n * math.tau
            x, y = 64 + r * math.cos(a), 64 + r * math.sin(a)
            e = 6 if ring < 2 else 5
            d.ellipse((x - e, y - e, x + e, y + e), fill=CUT if (k + ring) % 3 else (170, 130, 86), outline=(120, 90, 60), width=1)
    d.ellipse((56, 56, 72, 72), fill=(40, 30, 24))
    return im


def kiln_mound():
    # The stack earthed over and burning: a low dome of dark earth and turf
    # sods, a vent at its top with embers glowing in it, a few small vents
    # round it smoking red.
    im, d = canvas()
    d.ellipse((6, 6, 122, 122), fill=(78, 64, 50), outline=(50, 40, 32), width=3)
    for (x, y, r) in ((40, 36, 12), (86, 40, 13), (32, 80, 12), (92, 84, 12), (62, 98, 11), (60, 30, 9)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=(70, 86, 52), outline=(56, 66, 42), width=2)
    d.ellipse((52, 52, 76, 76), fill=(36, 28, 24))
    d.ellipse((57, 57, 71, 71), fill=(220, 100, 40))
    for (x, y) in ((30, 58), (98, 62), (64, 20), (66, 112)):
        d.ellipse((x - 4, y - 4, x + 4, y + 4), fill=(190, 70, 36))
    return im


def mushroom_racks():
    # A mushroom farm's two racks side by side, as the frame stamps them
    # (13 world pixels along, 7 deep: 9 of the picture's to a world pixel):
    # each a pole on two posts, seven short logs leaned against it with a
    # gap between each, white and brown caps growing out of them.
    im, d = canvas()
    for top in (33, 69):
        for x in (6, 114):
            d.rectangle((x, top - 2, x + 8, top + 10), fill=WOOD)
        d.rectangle((8, top, 120, top + 7), fill=WOOD, outline=(80, 60, 40), width=1)
        for k in range(7):
            x = 64 + (k * 2 - 6) * 9 - 4
            d.rectangle((x, top + 8, x + 9, top + 26), fill=BARK, outline=(80, 60, 40), width=1)
            for j, y in enumerate((top + 12, top + 20)):
                c = (232, 226, 210) if (k + j) % 2 else (150, 100, 64)
                side = x - 3 if (k + j) % 2 else x + 7
                d.ellipse((side, y - 3, side + 5, y + 2), fill=c, outline=(110, 90, 70), width=1)
    return im


# The yards' and the work floors' rails and what stands on a smithy's floor
# (2026-12-08, painted-plan.md, *Rails and work floors*). A rail is a band
# across the middle of the picture, laid end to end along a side (painted.rs
# `RAILS`): the plank rail 8 world pixels along by 2 across (rows 48 to 80),
# the split rail 8 by 1 (rows 56 to 72), each its ends alike so they join.
def plank_rail():
    # A yard's low rail of planks, seen from above: two boards along it, a
    # post every four world pixels.
    im, d = canvas()
    for y0 in (48, 64):
        d.rectangle((0, y0, 127, y0 + 15), fill=PALE_WOOD, outline=PALE_EDGE, width=2)
    for x in (0, 64):
        d.rectangle((x, 46, x + 10, 82), fill=WOOD, outline=(80, 60, 40), width=2)
    return im


def split_rail():
    # A work floor's rail: a split log along it on posts, bark on its edges.
    im, d = canvas()
    d.rectangle((0, 57, 127, 71), fill=PALE_WOOD, outline=BARK, width=3)
    d.line((0, 64, 127, 64), fill=PALE_EDGE, width=1)
    for x in (2, 66):
        d.rectangle((x, 55, x + 8, 73), fill=BARK, outline=(80, 60, 40), width=1)
    return im


def tool_rack():
    # A smith's rack along the front of the floor: a plank, tongs, hammers
    # and a file laid on it.
    im, d = canvas()
    d.rectangle((4, 52, 124, 76), fill=PALE_WOOD, outline=PALE_EDGE, width=2)
    for x, kind in ((14, "tongs"), (40, "hammer"), (62, "tongs"), (88, "hammer"), (108, "file")):
        if kind == "tongs":
            d.line((x, 55, x + 6, 73), fill=IRON, width=3)
            d.line((x + 10, 55, x + 4, 73), fill=IRON, width=3)
        elif kind == "hammer":
            d.line((x + 6, 58, x + 6, 74), fill=WOOD, width=3)
            d.rectangle((x, 54, x + 12, 60), fill=(80, 80, 88))
        else:
            d.rectangle((x, 56, x + 4, 72), fill=(90, 90, 98))
    return im


def grindstone():
    # A grindstone in its frame: the round stone, its axle across, a crank.
    im, d = canvas()
    d.rectangle((8, 56, 120, 72), fill=WOOD, outline=(80, 60, 40), width=2)
    d.ellipse((34, 30, 94, 98), fill=(150, 146, 136), outline=(100, 96, 90), width=3)
    d.ellipse((58, 58, 70, 70), fill=(90, 86, 80))
    d.line((94, 64, 116, 64), fill=IRON, width=4)
    d.rectangle((112, 56, 120, 72), fill=IRON)
    return im


def mail_stand():
    # A stand with a shirt of mail hung on it, its arms out.
    im, d = canvas()
    d.rectangle((14, 58, 114, 70), fill=WOOD, outline=(80, 60, 40), width=2)
    d.rounded_rectangle((34, 30, 94, 98), radius=14, fill=(120, 122, 128), outline=(70, 70, 76), width=3)
    for y in range(38, 96, 8):
        d.line((38, y, 90, y), fill=(96, 98, 104), width=1)
    d.ellipse((56, 56, 72, 72), fill=WOOD)
    return im

PARTS = {"body": body, "head": head, "hand": hand, "axe": axe, "logs": logs, "bones": bones, "skull": skull, "bony_hand": bony_hand, "blade": blade,
         "sheep_0": sheep(WOOL, DARK_FACE), "sheep_1": sheep(CREAM, TAN_FACE),
         "pig_0": pig(PINK, []), "pig_1": pig(PINK, [(52, 60, 9), (76, 88, 11), (60, 100, 6)]),
         "cow_0": cow(RED_BROWN, [(52, 56, 70, 74)], WHITE), "cow_1": cow(WHITE, [(40, 44, 66, 74), (70, 80, 90, 108), (44, 92, 60, 112)], BLACK),
         "horse_0": horse(BAY, MANE, False), "horse_1": horse(CHESTNUT, MANE, True),
         "wagon": wagon(None), "wagon_canvas": wagon("canvas"), "fire_wagon": wagon("fire"),
         "hand_cart": hand_cart(False), "water_cart": hand_cart(True), "heap": heap,
         "helm": helm, "hood": hood, "sword": sword, "shield": shield, "plank_shield": plank_shield,
         "bow": bow, "spear": spear, "staff": staff, "mail": mail, "leather": leather,
         "rusty_helm": rusty_helm, "rusty_plate": rusty_plate, "robe": robe,
         "giant": giant, "club": club, "hound": hound, "bloated": bloated, "crow": crow(True), "crow_shut": crow(False),
         "pick": pick, "hammer": hammer, "scythe": scythe, "saw": saw, "paddle": paddle, "scraper": scraper, "knife": knife, "peel": peel, "fork": fork,
         "sack": sack, "basket": basket, "meat": meat, "fish": fish, "hide_roll": hide_roll, "stone": stone, "bucket": bucket, "bundle": bundle,
         "boat": boat(False), "boat_manned": boat(True), "upturned": upturned, "nets": nets, "hen": hen, "dog": dog(False), "dog_lying": dog(True),
         "open_crate": open_crate, "crate": crate, "loose_heap": loose_heap, "barrel_top": barrel_top, "loaves": loaves, "ingots": ingots,
         "bench": bench, "washing_line": washing_line, "hay_bale": hay_bale, "trough": trough, "woodpile": woodpile,
         "chopping_block": chopping_block, "hive": hive, "ale_table": ale_table, "log_seat": log_seat,
         "smoking_rack": smoking_rack, "anvil": anvil,
         "kiln_wood": kiln_wood, "kiln_mound": kiln_mound, "mushroom_racks": mushroom_racks,
         "plank_rail": plank_rail, "split_rail": split_rail, "tool_rack": tool_rack, "grindstone": grindstone, "mail_stand": mail_stand}

if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    os.makedirs(out, exist_ok=True)
    for name, f in PARTS.items():
        f().save(os.path.join(out, name + ".png"))
        print(name)
