#!/usr/bin/env python3
"""The painted world's felled trees and log stacks (`assets/painted/felled.png`,
`src/painted.rs`): plans to paint over, and the atlas of the paintings.

  python3 tools/felled.py plans DIR   # DIR/{log_broad,log_spruce,stack}_plan.png
  (each painted by tools/paint_parts.py into DIR/NAME.png)
  python3 tools/felled.py atlas DIR   # assets/painted/felled.png

A trunk lies up the picture, its sawn foot at the bottom; the stack is four logs
across, one above the other. In the atlas (384 x 256): the broadleaf trunk in
the first 64 px, the spruce's in the next, each cropped to itself and 256 tall;
the stack in the last 256, cropped to itself and as wide as its cell.
"""
import sys

from PIL import Image, ImageDraw

OUT = "assets/painted/felled.png"


def plans(d):
    def log(name, bark, dark, end):
        im = Image.new("RGB", (512, 512), "white")
        g = ImageDraw.Draw(im)
        g.polygon([(206, 470), (306, 470), (290, 40), (222, 40)], fill=bark)
        g.polygon([(270, 470), (306, 470), (290, 40), (276, 40)], fill=dark)
        g.rectangle((206, 462, 306, 476), fill=end)
        im.save(f"{d}/{name}_plan.png")

    log("log_broad", (124, 92, 60), (96, 70, 46), (214, 186, 140))
    log("log_spruce", (88, 62, 42), (70, 50, 34), (210, 176, 128))
    im = Image.new("RGB", (512, 512), "white")
    g = ImageDraw.Draw(im)
    for k in range(4):
        y = 120 + k * 72
        g.rectangle((96, y, 416, y + 60), fill=(126, 92, 58))
        g.rectangle((96, y + 40, 416, y + 60), fill=(96, 70, 44))
        for x in (90, 410):
            g.ellipse((x - 14, y, x + 14, y + 60), fill=(214, 186, 140), outline=(150, 112, 70))
    im.save(f"{d}/stack_plan.png")


def atlas(d):
    out = Image.new("RGBA", (384, 256), (0, 0, 0, 0))
    for k, name in enumerate(["log_broad", "log_spruce"]):
        im = Image.open(f"{d}/{name}.png").convert("RGBA")
        im = im.crop(im.getchannel("A").getbbox())
        w = round(im.width * 256 / im.height)
        out.alpha_composite(im.resize((w, 256), Image.LANCZOS), (k * 64 + (64 - w) // 2, 0))
    im = Image.open(f"{d}/stack.png").convert("RGBA")
    im = im.crop(im.getchannel("A").getbbox())
    h = round(im.height * 256 / im.width)
    out.alpha_composite(im.resize((256, h), Image.LANCZOS), (128, (256 - h) // 2))
    out.save(OUT, optimize=True)
    print(OUT)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("plans", "atlas"):
        sys.exit(__doc__)
    {"plans": plans, "atlas": atlas}[sys.argv[1]](sys.argv[2])
