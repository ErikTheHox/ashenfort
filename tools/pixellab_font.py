#!/usr/bin/env python3
"""Generates one PixelLab pixel font (v2 generate-font-pro, 15 generations):
  python3 tools/pixellab_font.py OUT_DIR NAME Bold|Regular GLYPH_PX "description"
Writes NAME.png (the 80-glyph atlas), NAME.ttf and NAME.json to OUT_DIR. The token
is read from PIXELLAB_SECRET (never printed). The game's font is
assets/ui/font/a_bold12.png; after replacing it run tools/font_atlas.py."""
import json, os, sys, time, urllib.error, urllib.request
API = "https://api.pixellab.ai/v2"
def call(path, body=None):
    req = urllib.request.Request(API + path, method="POST" if body is not None else "GET")
    req.add_header("Authorization", "Bearer " + os.environ["PIXELLAB_SECRET"])
    req.add_header("User-Agent", "final-defense-assets")
    data = None
    if body is not None:
        req.add_header("Content-Type", "application/json")
        data = json.dumps(body).encode()
    try:
        with urllib.request.urlopen(req, data, timeout=120) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        if e.code == 423:  # The job is still being made.
            return {"status": "processing"}
        sys.exit(f"{path}: HTTP {e.code} {e.read().decode(errors='replace')[:500]}")
def fetch(url, out):
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "final-defense-assets"}), timeout=120) as r:
        open(out, "wb").write(r.read())
out, name, weight, px, desc = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
job = call("/generate-font-pro", {"description": desc, "weight": weight, "glyph_px": px, "seed": 1, "font_name": name})
jid = job.get("background_job_id") or job.get("job_id")
print(name, "job", jid, flush=True)
for _ in range(120):
    time.sleep(8)
    st = call(f"/generate-font-pro/{jid}")
    if st["status"] == "completed":
        json.dump(st, open(os.path.join(out, name + ".json"), "w"))
        fetch(st["download_atlas_url"], os.path.join(out, name + ".png"))
        fetch(st["download_ttf_url"], os.path.join(out, name + ".ttf"))
        print(name, "done", st.get("usage"), flush=True)
        break
    if st["status"] == "failed":
        sys.exit(f"{name}: failed {st}")
else:
    sys.exit(f"{name}: timed out")
