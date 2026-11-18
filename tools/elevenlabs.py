#!/usr/bin/env python3
"""Generates the game's sounds and music with the ElevenLabs API and saves them as
Ogg Vorbis files, loudness-matched with ffmpeg.

The key is read from the ELEVENLABS_API_KEY environment variable; it is never
printed or written anywhere. The generated files are committed under
assets/audio/, so building and playing the game never needs the API.

Run:
  python3 tools/elevenlabs.py balance
  python3 tools/elevenlabs.py sfx OUT.ogg SECONDS "description" [--loop]
  python3 tools/elevenlabs.py music OUT.ogg SECONDS "prompt"
  python3 tools/elevenlabs.py batch [NAME ...]   # tools/sounds.txt: those not made yet (or NAMEs)

tools/sounds.txt holds one sound a line: `name|seconds|loop|description`
(loop 1 for ambience that repeats); a name ending in _1, _2 ... is one of
several takes the game picks between.
"""
import json
import os
import subprocess
import sys
import tempfile
import urllib.request

API = "https://api.elevenlabs.io/v1"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SOUNDS = os.path.join(ROOT, "tools", "sounds.txt")
OUT_DIR = os.path.join(ROOT, "assets", "audio", "sfx")
# Effects louder than the music's level; music a little under it.
LOUDNESS = {"sfx": -16, "music": -20}


def call(path, body=None, raw=False):
    key = os.environ.get("ELEVENLABS_API_KEY")
    if not key:
        sys.exit("ELEVENLABS_API_KEY is not set")
    req = urllib.request.Request(API + path, method="POST" if body is not None else "GET")
    req.add_header("xi-api-key", key)
    req.add_header("User-Agent", "final-defense-assets")
    data = None
    if body is not None:
        req.add_header("Content-Type", "application/json")
        data = json.dumps(body).encode()
    try:
        with urllib.request.urlopen(req, data, timeout=600) as r:
            return r.read() if raw else json.load(r)
    except urllib.error.HTTPError as e:
        sys.exit(f"ElevenLabs {path}: HTTP {e.code} {e.read().decode(errors='replace')[:400]}")


def to_ogg(audio, out, kind):
    """Writes the API's MP3 as loudness-matched Ogg Vorbis."""
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    with tempfile.NamedTemporaryFile(suffix=".mp3") as tmp:
        tmp.write(audio)
        tmp.flush()
        loud = f"loudnorm=I={LOUDNESS[kind]}:TP=-1.5:LRA=11"
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", tmp.name, "-af", loud, "-ar", "44100", "-c:a", "libvorbis", "-q:a", "4", out], check=True)


def sfx(out, seconds, desc, loop=False):
    body = {"text": desc, "duration_seconds": seconds, "prompt_influence": 0.5, "loop": loop}
    to_ogg(call("/sound-generation?output_format=mp3_44100_128", body, raw=True), out, "sfx")
    print(f"{out}: {seconds} s{' loop' if loop else ''}")


def music(out, seconds, prompt):
    body = {"prompt": prompt, "music_length_ms": int(seconds * 1000), "force_instrumental": True}
    to_ogg(call("/music?output_format=mp3_44100_128", body, raw=True), out, "music")
    print(f"{out}: {seconds} s of music")


def batch(names):
    for line in open(SOUNDS):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        name, seconds, loop, desc = line.split("|", 3)
        out = os.path.join(OUT_DIR, name + ".ogg")
        if (names and name not in names) or (not names and os.path.exists(out)):
            continue
        sfx(out, float(seconds), desc, loop == "1")


def main():
    args = sys.argv[1:]
    if not args or args[0] == "balance":
        sub = call("/user/subscription")
        print({k: sub.get(k) for k in ("tier", "character_count", "character_limit", "next_character_count_reset_unix")})
    elif args[0] == "sfx":
        sfx(args[1], float(args[2]), args[3], "--loop" in args)
    elif args[0] == "music":
        music(args[1], float(args[2]), args[3])
    elif args[0] == "batch":
        batch(args[1:])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
