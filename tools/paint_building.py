#!/usr/bin/env python3
"""Paints a building's picture over its plan (dokumentation/painted-plan.md,
*Making a picture*): the plan and mask from `tests/painted_plans.rs`.

1. The plan's masked pixels, cropped to their box, padded square (a sixteenth
   of the side each way, white), scaled to 512.
2. PixelLab's edit by text (`edit_with_text`) on the white background, kept.
3. The white reaching the canvas's edge cleared, the result laid back on the
   plan's 512 canvas, cut by the mask (its edge softened).

With KEEP.png (a picture of it already made) and KEEP_MASK.png, those pixels
of the old picture go into the plan before the edit, for the new to match,
and over the result after it: a part kept as it was.

The token is read from the PIXELLAB_SECRET environment variable; it is never
printed or written anywhere.

Run:
  python3 tools/paint_building.py PLAN.png MASK.png OUT.png "words" [seed] [KEEP.png KEEP_MASK.png]
"""
import base64
import io
import os
import sys
import time

from PIL import Image, ImageChops, ImageDraw, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint_parts import call  # noqa: E402

N = 512


def edit(img, words, seed):
    buf = io.BytesIO()
    img.save(buf, "PNG")
    data = {"type": "base64", "base64": base64.b64encode(buf.getvalue()).decode(), "format": "png"}
    before = call("/balance")["subscription"]["generations"]
    job = call("/edit-images-v2", {
        "method": "edit_with_text",
        "edit_images": [{"image": data, "width": N, "height": N}],
        "image_size": {"width": N, "height": N},
        "description": words,
        "seed": seed,
        "no_background": False,
    })["background_job_id"]
    while True:
        time.sleep(6)
        r = call(f"/background-jobs/{job}")
        if r["status"] == "completed":
            break
        if r["status"] == "failed":
            sys.exit("the edit failed")
    images = r["last_response"].get("images") or []
    if not images:
        sys.exit("no image came back")
    got = images[0]["base64"] if isinstance(images[0], dict) else images[0]
    after = call("/balance")["subscription"]["generations"]
    print(f"{before - after:g} generations ({after:g} left)")
    return Image.open(io.BytesIO(base64.b64decode(got.split(",")[-1]))).convert("RGBA")


def clear_white(img):
    """The white reaching the canvas's edge, see-through."""
    img = img.copy()
    w, h = img.size
    for x, y in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)]:
        if img.getpixel((x, y))[3] and min(img.getpixel((x, y))[:3]) > 235:
            ImageDraw.floodfill(img, (x, y), (255, 255, 255, 0), thresh=40)
    return img


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    plan_f, mask_f, out_f, words = sys.argv[1:5]
    seed = int(sys.argv[5]) if len(sys.argv) > 5 else 1
    keep = (Image.open(sys.argv[6]).convert("RGBA"), Image.open(sys.argv[7]).convert("L")) if len(sys.argv) > 7 else None
    plan = Image.open(plan_f).convert("RGBA")
    mask = Image.open(mask_f).convert("L")
    if keep:
        plan.paste(keep[0], (0, 0), keep[1])
    box = mask.getbbox()
    side = max(box[2] - box[0], box[3] - box[1])
    pad = side // 16
    side += 2 * pad
    cx, cy = (box[0] + box[2]) // 2, (box[1] + box[3]) // 2
    square = (cx - side // 2, cy - side // 2, cx - side // 2 + side, cy - side // 2 + side)
    white = Image.new("RGBA", plan.size, (255, 255, 255, 255))
    white.paste(plan, (0, 0), mask)
    canvas = Image.new("RGBA", (side, side), (255, 255, 255, 255))
    # (Past the plan's canvas, white.)
    crop = white.crop(square)
    canvas.paste(crop, (0, 0), crop)
    painted = clear_white(edit(canvas.resize((N, N), Image.NEAREST), words, seed))
    out = Image.new("RGBA", plan.size, (0, 0, 0, 0))
    out.paste(painted.resize((side, side), Image.LANCZOS), square[:2])
    out.putalpha(ImageChops.darker(out.getchannel("A"), mask.filter(ImageFilter.GaussianBlur(1.5))))
    if keep:
        out.paste(keep[0], (0, 0), keep[1])
    out.save(out_f, optimize=True)
    print(out_f)


if __name__ == "__main__":
    main()
