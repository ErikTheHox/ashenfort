#!/usr/bin/env python3
"""Generates the game's UI pieces with the PixelLab API and saves them as PNGs.

The token is read from the PIXELLAB_SECRET environment variable; it is never
printed or written anywhere. The generated PNGs are committed under assets/,
so building and playing the game never needs the API.

Run:
  python3 tools/pixellab.py balance
  python3 tools/pixellab.py pixflux OUT.png WIDTH HEIGHT "description" [seed] [--palette REF.png]
  python3 tools/pixellab.py bitforge OUT.png WIDTH HEIGHT "description" [seed] [--style REF.png [--strength 0-100]] [--init REF.png [--init-strength 1-999]]

--style takes a reference piece's look (scaled to the output's size, as Bitforge wants it);
--init starts from an image, kept as much as --init-strength says.

--palette forces the colours of a reference piece (the chosen style), so
every piece shares one set of oak, iron and parchment colours.
"""
import base64
import json
import os
import sys
import urllib.request

API = "https://api.pixellab.ai/v1"


def call(path, body=None):
    token = os.environ.get("PIXELLAB_SECRET")
    if not token:
        sys.exit("PIXELLAB_SECRET is not set")
    req = urllib.request.Request(API + path, method="POST" if body is not None else "GET")
    req.add_header("Authorization", "Bearer " + token)
    req.add_header("User-Agent", "final-defense-assets")
    data = None
    if body is not None:
        req.add_header("Content-Type", "application/json")
        data = json.dumps(body).encode()
    try:
        with urllib.request.urlopen(req, data, timeout=180) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        detail = e.read().decode(errors="replace")
        # (Without the image data an error may echo back.)
        detail = __import__("re").sub(r'"input":"[A-Za-z0-9+/=]{40,}"', '"input":"<image>"', detail)
        sys.exit(f"PixelLab {path}: HTTP {e.code} {detail[:400]}")


def save(image, out):
    b64 = image["base64"]
    if b64.startswith("data:"):
        b64 = b64.split(",", 1)[1]
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    with open(out, "wb") as f:
        f.write(base64.b64decode(b64))


def b64file(path):
    """An image as the API takes it."""
    with open(path, "rb") as f:
        return {"type": "base64", "base64": base64.b64encode(f.read()).decode()}


# Every piece shares these: flat, readable pixel art for a game UI.
COMMON = {"outline": "single color black outline", "shading": "basic shading", "detail": "medium detail", "view": "side", "no_background": True}


def main():
    args = sys.argv[1:]
    if not args or args[0] == "balance":
        print(call("/balance"))
        return
    kind, out, w, h, desc = args[0], args[1], int(args[2]), int(args[3]), args[4]
    rest = args[5:]
    seed = int(rest[0]) if rest and not rest[0].startswith("--") else None
    palette = rest[rest.index("--palette") + 1] if "--palette" in rest else None
    body = dict(COMMON, description=desc, image_size={"width": w, "height": h})
    if seed is not None:
        body["seed"] = seed
    if palette:
        body["color_image"] = b64file(palette)
    # Bitforge: a style image (scaled here to the output's size, as the API
    # wants it), how strongly to follow it, and an image to start from.
    opt = lambda name: rest[rest.index(name) + 1] if name in rest else None
    for flag, field in (("--style", "style_image"), ("--init", "init_image")):
        ref = opt(flag)
        if ref:
            sized = f"/tmp/pixellab-{field}-{w}x{h}.png"
            import subprocess
            subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", ref, "-vf", f"scale={w}:{h}:flags=area", sized], check=True)
            body[field] = b64file(sized)
    # --background: keep the piece's own middle (a filled button), not a transparent one.
    if "--background" in rest:
        body["no_background"] = False
    if opt("--style"):
        body["style_strength"] = float(opt("--strength") or 60)
    if opt("--init"):
        body["init_image_strength"] = int(opt("--init-strength") or 300)
    r = call("/generate-image-" + kind, body)
    save(r["image"], out)
    print(f"{out}: {w}x{h}, cost {r.get('usage')}")


if __name__ == "__main__":
    main()
