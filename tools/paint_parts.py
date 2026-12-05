#!/usr/bin/env python3
"""Paints the people's parts (dokumentation/npc-fidelity-plan.md) over their plans.

Each part is drawn as a plan - flat shapes on white, seen from straight above,
facing up the picture (north) - and repainted by PixelLab's edit by text
(`/v2/edit-images-v2`, `edit_with_text`), which keeps its outline, as the
buildings' pictures were (painted-plan.md, *Making a picture*). The white
round it comes back cleared.

The token is read from the PIXELLAB_SECRET environment variable; it is never
printed or written anywhere.

Run:
  python3 tools/paint_parts.py PLAN.png OUT.png "description" [seed]
"""
import base64
import json
import os
import sys
import time
import urllib.error
import urllib.request

API = "https://api.pixellab.ai/v2"


def call(path, body=None):
    token = os.environ.get("PIXELLAB_SECRET")
    if not token:
        sys.exit("PIXELLAB_SECRET is not set")
    req = urllib.request.Request(API + path, method="POST" if body is not None else "GET")
    req.add_header("Authorization", "Bearer " + token)
    req.add_header("User-Agent", "ashenfort-assets")
    data = None
    if body is not None:
        req.add_header("Content-Type", "application/json")
        data = json.dumps(body).encode()
    try:
        with urllib.request.urlopen(req, data, timeout=180) as r:
            return json.loads(r.read())
    except urllib.error.HTTPError as e:
        sys.exit(f"{path}: HTTP {e.code}: {e.read()[:400].decode(errors='replace')}")


def place(plan, out):
    """With its background taken away the picture comes back cropped to its
    top-left: laid back on the plan's box (what is not white), at its size."""
    from PIL import Image
    p = Image.open(plan).convert("RGB")
    box = Image.eval(p, lambda v: 255 - v).getbbox()
    got = Image.open(out).convert("RGBA")
    have = got.getbbox()
    if not box or not have:
        return
    part = got.crop(have).resize((box[2] - box[0], box[3] - box[1]), Image.LANCZOS)
    canvas = Image.new("RGBA", p.size, (0, 0, 0, 0))
    canvas.alpha_composite(part, (box[0], box[1]))
    canvas.save(out)


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    plan, out, words = sys.argv[1], sys.argv[2], sys.argv[3]
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    from PIL import Image
    w, h = Image.open(plan).size
    img = {"type": "base64", "base64": base64.b64encode(open(plan, "rb").read()).decode(), "format": "png"}
    before = call("/balance")["subscription"]["generations"]
    job = call("/edit-images-v2", {
        "method": "edit_with_text",
        "edit_images": [{"image": img, "width": w, "height": h}],
        "image_size": {"width": w, "height": h},
        "description": words,
        "seed": seed,
        "no_background": True,
    })["background_job_id"]
    while True:
        time.sleep(6)
        r = call(f"/background-jobs/{job}")
        if r["status"] == "completed":
            break
        if r["status"] == "failed":
            sys.exit(f"failed: {json.dumps(r.get('last_response'))[:400]}")
    images = r["last_response"].get("images") or []
    if not images:
        sys.exit(f"no image: {json.dumps(r['last_response'])[:400]}")
    data = images[0]["base64"] if isinstance(images[0], dict) else images[0]
    open(out, "wb").write(base64.b64decode(data.split(",")[-1]))
    place(plan, out)
    after = call("/balance")["subscription"]["generations"]
    print(f"{out}: {Image.open(out).size}, {before - after:g} generations ({after:g} left)")


if __name__ == "__main__":
    main()
