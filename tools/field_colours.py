#!/usr/bin/env python3
"""The painted fields' colours matched to the pixel art's (the owner, 2026-12-05;
dokumentation/painted-plan.md, *The textures*).

Each field picture in assets/painted/ is recoloured so that its mean is the
frame's mean colour for what it shows (`render::palette` `crop`, `soil`,
`stubble`, and `world_pixel`'s rows): its light and dark kept as they are,
the hue the frame's, its own colour play kept round it. Run it again after a
field picture is made anew; on one already matched it changes nothing. Needs
numpy and ffmpeg.

    python3 tools/field_colours.py
"""
import subprocess
import numpy as np

SOIL, SHOOTS = [90, 68, 48], [104, 96, 58]
# The crops' young, full, turning and ripe colours (`palette.rs`, `crop`).
WHEAT = [[112, 126, 66], [84, 122, 52], [146, 144, 64], [196, 164, 80]]
POTATO = [[86, 112, 60], [58, 96, 52], [70, 104, 60], [96, 124, 84]]
HEMP = [[84, 124, 84], [50, 104, 78], [44, 96, 74], [58, 112, 96]]
# The frame's grain darkens by about 1% on average (`world_pixel`, `f`).
GRAIN = 0.99


def mean(*cs):
    return np.mean(np.array(cs, float), 0)


def stages(crop):
    young, full, turning, ripe = map(np.array, crop)
    # Stages 1-2 (soil, shoots), 3-5 (young, between, full), 6-7 (turning, ripe).
    return mean(SOIL, SHOOTS), mean(young, (young + full) / 2, full), mean(turning, ripe)


def targets():
    t = {}
    for name, crop in (("wheat", WHEAT), ("potato", POTATO), ("hemp", HEMP)):
        for look, c in zip(("young", "growing", "ripe"), stages(crop)):
            up = look != "young"
            if name == "wheat":
                # Every other row a little darker, at every stage.
                c = c * (0.5 + 0.5 * 232 / 256)
            elif name == "potato" and up:
                # Every third row bare soil between the ridges.
                c = c * 2 / 3 + np.array(SOIL) / 3
            elif name == "hemp" and up:
                # Every other line darker.
                c = c * (0.5 + 0.5 * 200 / 256)
            t[f"{name}_{look}"] = c
    # Stubble: two straws, a third of it the darker, in summer and autumn
    # (when fields are reaped) alike.
    a = mean([108, 100, 62], [152, 134, 86])
    b = mean([96, 80, 56], [98, 82, 58])
    t["stubble"] = a * 2 / 3 + b / 3
    # A kitchen garden: a third of it soil, the rest leaves with something
    # red or yellow ripening one pixel in eight.
    leaves = np.array(POTATO[1]) * 7 / 8 + mean([190, 60, 44], [214, 178, 84]) / 8
    t["garden"] = np.array(SOIL) / 3 + leaves * 2 / 3
    return {k: v * GRAIN for k, v in t.items()}


def luma(c):
    return c @ np.array([0.299, 0.587, 0.114])


def recolour(px, target):
    m = px.reshape(-1, 3).mean(0)
    lum = luma(px)[..., None] / luma(m)
    # The frame's hue at each pixel's own lightness, and the picture's own
    # colour play about its mean (so a picture already matched is left as it is).
    return target * lum + (px - m * lum) * luma(target) / luma(m)


def main():
    for name, target in targets().items():
        path = f"assets/painted/{name}.png"
        w, h = map(int, subprocess.check_output(["ffprobe", "-v", "error", "-show_entries", "stream=width,height", "-of", "csv=p=0", path]).decode().split(","))
        raw = subprocess.check_output(["ffmpeg", "-v", "error", "-i", path, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        px = np.frombuffer(raw, np.uint8).reshape(h, w, 3).astype(float)
        out = np.clip(recolour(px, target), 0, 255).round().astype(np.uint8)
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{w}x{h}", "-i", "-", path], input=out.tobytes(), check=True)
        print(f"{name:15} {px.reshape(-1, 3).mean(0).round()} -> {out.reshape(-1, 3).mean(0).round()} (the frame's {target.round()})")


if __name__ == "__main__":
    main()
