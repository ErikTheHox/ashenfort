#!/usr/bin/env python3
"""Generates the game's sounds and music with Stability AI's Stable Audio 3.0 API and
saves them as Ogg Vorbis files, loudness-matched with ffmpeg.

Why this beside tools/elevenlabs.py: Stability's terms assign what is made to the one who
made it and do not forbid giving the files out on their own, so they can lie in a public
repository (dokumentation/audio-plan.md, the last section).

The key is read from the STABILITY_API_KEY environment variable; it is never printed or
written anywhere. A generation costs 8 credits (1 credit = $0.01), whatever its length.

Run:
  python3 tools/stability.py balance
  python3 tools/stability.py sfx OUT.ogg SECONDS "description" [--loop] [--seed N] [--whole]
  python3 tools/stability.py music OUT.ogg SECONDS "prompt" [--seed N]
  python3 tools/stability.py batch [--out DIR] [--seed N] [--whole] [NAME ...]   # tools/sounds.txt
  python3 tools/stability.py tunes [--out DIR] [--seed N] [NAME ...]             # tools/music.txt

batch and tunes make those not yet in DIR (default assets/audio/sfx and assets/audio/music),
or the NAMEs given, again. The lists are the ones tools/elevenlabs.py reads:
`name|seconds|loop|description` and `name|seconds|prompt`. Every line printed tells the seed
a sound was made from: --seed N makes that one again. --whole leaves a short sound's second
blow in (a saw going back and forth).

What the API does not do itself is done here with ffmpeg:
  - the shortest it makes is a second, and it fills that second: a sound of a second or less
    (a blow, on the stroke of a tool) starts where its blow does, and should a second blow as
    loud follow the first, it ends before that one;
  - it has no loops: a looping sound is made a little longer and its end faded over its
    start, so the end runs into the beginning without a seam;
  - a sound is as loud as the game's file of its name (the one it takes the place of), so the
    game's mix stays as it was set by ear; a new sound is as loud as LOUDNESS says.
"""
import array
import hashlib
import json
import math
import os
import random
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid

API = "https://api.stability.ai"
MODEL = "stable-audio-3"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SOUNDS = os.path.join(ROOT, "tools", "sounds.txt")
MUSIC = os.path.join(ROOT, "tools", "music.txt")
SFX_DIR = os.path.join(ROOT, "assets", "audio", "sfx")
MUSIC_DIR = os.path.join(ROOT, "assets", "audio", "music")
# How loud (LUFS) a sound with none before it is: effects louder than the music.
LOUDNESS = {"sfx": -16, "music": -20}
# No sound's peak comes nearer full scale than this (dB).
HEADROOM = -1.5
# A blow (a sound of BLOW seconds or less) starts where it first comes within ONSET dB of its
# peak; one that has died away by FELL dB, SAME seconds or more after it started (a knock
# just before the blow is part of it), and comes back within AGAIN dB of the peak is a second blow.
BLOW, ONSET, FELL, AGAIN, SAME = 1.0, 12, 20, 6, 0.15
# The API's shortest and longest (seconds).
SHORTEST, LONGEST = 1.0, 380.0
# A loop's end is faded over its start for this long (seconds).
CROSSFADE = 2.0
# Seconds between asking whether a generation is done, and how long to keep asking.
ASK_EVERY, GIVE_UP = 4, 900
# What the API made is kept here as it came (WAV, by prompt, length and seed): the same asked
# again with --seed costs nothing, however the shaping below has changed since.
KEPT = os.path.join(os.environ.get("XDG_CACHE_HOME") or os.path.expanduser("~/.cache"), "ashenfort-audio")


def call(method, path, fields=None, accept="application/json"):
    """One request: (status, headers, body). Anything but 200 and 202 ends the run."""
    key = os.environ.get("STABILITY_API_KEY")
    if not key:
        sys.exit("STABILITY_API_KEY is not set")
    req = urllib.request.Request(API + path, method=method)
    req.add_header("authorization", "Bearer " + key)
    req.add_header("accept", accept)
    req.add_header("User-Agent", "audio-assets/1")
    data = None
    if fields is not None:
        # The API takes a form in parts (multipart/form-data), not JSON.
        mark = uuid.uuid4().hex
        parts = []
        for name, value in fields.items():
            parts.append(f'--{mark}\r\nContent-Disposition: form-data; name="{name}"\r\n\r\n{value}\r\n')
        data = ("".join(parts) + f"--{mark}--\r\n").encode()
        req.add_header("Content-Type", "multipart/form-data; boundary=" + mark)
    try:
        with urllib.request.urlopen(req, data, timeout=120) as r:
            return r.status, r.headers, r.read()
    except urllib.error.HTTPError as e:
        sys.exit(f"Stability {path.split('/results/')[0]}: HTTP {e.code} {e.read().decode(errors='replace')[:400]}")


def generate(prompt, seconds, seed=0):
    """Asks for a sound and waits for it: (WAV bytes, the seed it was made from)."""
    seconds = min(max(seconds, SHORTEST), LONGEST)
    # The result does not say which seed a random one was: it is picked here, to be told.
    seed = seed or random.randint(1, 4294967294)
    kept = os.path.join(KEPT, hashlib.sha256(f"{MODEL}|{seconds:g}|{seed}|{prompt}".encode()).hexdigest()[:24] + ".wav")
    if os.path.exists(kept):
        with open(kept, "rb") as f:
            return f.read(), seed
    fields = {"prompt": prompt, "duration": f"{seconds:g}", "model": MODEL, "output_format": "wav", "seed": seed}
    status, _, body = call("POST", "/v2beta/audio/stable-audio/text-to-audio", fields)
    if status != 202:
        sys.exit(f"Stability: expected 202, got {status} {body[:200]!r}")
    made = json.loads(body)["id"]
    waited = 0
    while waited < GIVE_UP:
        time.sleep(ASK_EVERY)
        waited += ASK_EVERY
        status, _, body = call("GET", "/v2beta/audio/results/" + made, accept="audio/*")
        if status == 200:
            os.makedirs(KEPT, exist_ok=True)
            with open(kept, "wb") as f:
                f.write(body)
            return body, seed
    sys.exit(f"Stability: not done after {GIVE_UP} s")


def ffmpeg(*args):
    subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *args], check=True)


def measure(path):
    """How loud a file is: (LUFS, peak in dB). Padded to three seconds, so that the shortest
    blow is measured as a long sound is."""
    said = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", path, "-af", "apad=whole_dur=3,ebur128=peak=true",
                           "-f", "null", "-"], capture_output=True, text=True).stderr
    said = said[said.rfind("Summary:"):]
    loud = re.search(r"\bI:\s+(-?[\d.]+) LUFS", said)
    peak = re.search(r"\bPeak:\s+(-?[\d.]+) dBFS", said)
    if not loud or not peak:
        sys.exit(f"could not measure {path}")
    return float(loud.group(1)), float(peak.group(1))


def blow(path):
    """A short sound's blow: (where it starts, where it must end or None), in seconds."""
    raw = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", path, "-ac", "1", "-ar", "44100", "-f", "s16le", "-"],
                         check=True, capture_output=True).stdout
    wave = array.array("h")
    wave.frombytes(raw[:len(raw) // 2 * 2])
    step = 441  # a hundredth of a second
    top = [max(1, max(abs(v) for v in wave[i:i + step])) for i in range(0, len(wave) - step + 1, step)]
    under = [20 * math.log10(max(top) / t) for t in top]  # dB under the peak
    first = next(i for i, u in enumerate(under) if u <= ONSET)
    quiet = None
    for i in range(first + round(SAME / 0.01), len(under)):
        if under[i] >= FELL:
            quiet = i
        elif quiet is not None and under[i] <= AGAIN:
            return max(0, first - 1) * 0.01, (quiet + 1) * 0.01
    return max(0, first - 1) * 0.01, None


def to_ogg(audio, out, kind, shape):
    """Writes the API's WAV as Ogg Vorbis: shaped by ffmpeg filters (`shape`, or a function
    of the WAV's path that gives them), then made as loud as the game's file of its name.
    Returns a few words on what was done."""
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    before = os.path.join(SFX_DIR if kind == "sfx" else MUSIC_DIR, os.path.basename(out))
    with tempfile.TemporaryDirectory() as tmp:
        raw, shaped = os.path.join(tmp, "raw.wav"), os.path.join(tmp, "shaped.wav")
        with open(raw, "wb") as f:
            f.write(audio)
        said = ""
        if callable(shape):
            shape, said = shape(raw)
        ffmpeg("-i", raw, "-filter_complex", f"[0:a]{shape}[a]", "-map", "[a]", "-ar", "44100", "-c:a", "pcm_s24le", shaped)
        if os.path.exists(before):
            want, as_what = measure(before)[0], "as the one before it"
        else:
            want, as_what = LOUDNESS[kind], "a new sound's"
        loud, peak = measure(shaped)
        gain = min(want - loud, HEADROOM - peak)
        ffmpeg("-i", shaped, "-af", f"volume={gain:.2f}dB", "-c:a", "libvorbis", "-q:a", "4", out)
        held = f", {want - loud - gain:.1f} dB under it for its peak" if gain < want - loud - 0.05 else ""
        return f"{want:.1f} LUFS, {as_what}{held}{said}"


def sfx(out, seconds, desc, loop=False, seed=0, whole=False):
    if loop:
        # Made CROSSFADE longer: [head][body][tail] becomes [tail fading into head][body], so the
        # body's end runs into the tail's start as it did when made.
        x, whole = CROSSFADE, seconds + CROSSFADE
        audio, seed = generate(desc, whole, seed)
        shape = (f"asplit=3[h][b][t];[h]atrim=0:{x},asetpts=PTS-STARTPTS,afade=t=in:st=0:d={x}:curve=qsin[h1];"
                 f"[b]atrim={x}:{seconds},asetpts=PTS-STARTPTS[b1];"
                 f"[t]atrim={seconds}:{whole},asetpts=PTS-STARTPTS,afade=t=out:st=0:d={x}:curve=qsin[t1];"
                 f"[t1][h1]amix=inputs=2:normalize=0:duration=longest[x];[x][b1]concat=n=2:v=0:a=1")
    elif seconds <= BLOW:
        audio, seed = generate(desc, seconds, seed)

        def shape(raw):
            start, end = blow(raw)
            end = None if whole else end
            length = min(seconds, end - start) if end else seconds
            fade = min(0.5, length * 0.15)
            said = f"; a second blow cut away, {length:.2f} s left" if end and end - start < seconds else ""
            return (f"atrim=start={start:.2f},asetpts=PTS-STARTPTS,atrim=0:{length:.2f},afade=t=in:st=0:d=0.003,"
                    f"afade=t=out:st={length - fade:.3f}:d={fade:.3f}"), said
    else:
        audio, seed = generate(desc, seconds, seed)
        fade = min(0.5, seconds * 0.15)
        shape = (f"silenceremove=start_periods=1:start_threshold=-45dB,atrim=0:{seconds},"
                 f"afade=t=out:st={seconds - fade:g}:d={fade:g}")
    said = to_ogg(audio, out, "sfx", shape)
    print(f"{out}: {seconds:g} s{' loop' if loop else ''} (seed {seed}; {said})", flush=True)


def music(out, seconds, prompt, seed=0):
    audio, seed = generate(prompt, seconds, seed)
    # Should a tune not have come to its own end, it does not stop dead.
    said = to_ogg(audio, out, "music", f"afade=t=out:st={seconds - 4:g}:d=4")
    print(f"{out}: {seconds:g} s of music (seed {seed}; {said})", flush=True)


def lines(path, fields):
    for line in open(path):
        line = line.strip()
        if line and not line.startswith("#"):
            yield line.split("|", fields - 1)


def wanted(name, out, names):
    return name in names if names else not os.path.exists(out)


def batch(names, out_dir, seed, whole):
    for name, seconds, loop, desc in lines(SOUNDS, 4):
        out = os.path.join(out_dir or SFX_DIR, name + ".ogg")
        if wanted(name, out, names):
            sfx(out, float(seconds), desc, loop == "1", seed, whole)


def tunes(names, out_dir, seed):
    for name, seconds, prompt in lines(MUSIC, 3):
        out = os.path.join(out_dir or MUSIC_DIR, name + ".ogg")
        if wanted(name, out, names):
            music(out, float(seconds), prompt, seed)


def option(args, name, default=None):
    """Takes `name VALUE` out of the arguments."""
    if name in args:
        at = args.index(name)
        value = args[at + 1]
        del args[at:at + 2]
        return value
    return default


def main():
    args = sys.argv[1:]
    seed = int(option(args, "--seed", 0))
    out_dir = option(args, "--out")
    whole = "--whole" in args
    args = [a for a in args if a != "--whole"]
    if not args or args[0] == "balance":
        print({"credits": json.loads(call("GET", "/v1/user/balance")[2]).get("credits")})
    elif args[0] == "sfx":
        loop = "--loop" in args
        args = [a for a in args if a != "--loop"]
        sfx(args[1], float(args[2]), args[3], loop, seed, whole)
    elif args[0] == "music":
        music(args[1], float(args[2]), args[3], seed)
    elif args[0] == "batch":
        batch(args[1:], out_dir, seed, whole)
    elif args[0] == "tunes":
        tunes(args[1:], out_dir, seed)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
