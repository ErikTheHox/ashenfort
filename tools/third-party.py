#!/usr/bin/env python3
"""Writes THIRD-PARTY.md: every crate the game is built from (on any of its targets),
with its version, its licence and where it comes from, as `cargo metadata` tells it.
Run from the repository's root after a change to Cargo.toml or Cargo.lock:
    python3 tools/third-party.py
"""
import json
import subprocess

meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1"], capture_output=True, check=True).stdout)
own = {p["id"] for p in meta["packages"] if p["source"] is None and p["name"] == "ashenfort"}
rows = sorted((p["name"].lower(), p["name"], p["version"], p.get("license") or "(see its repository)", p.get("repository") or "", p["source"] is None) for p in meta["packages"] if p["id"] not in own)
licences = {}
for _, _, _, lic, _, _ in rows:
    licences[lic] = licences.get(lic, 0) + 1

out = ["# Third-party code", "",
       "Ashenfort itself is under the MIT licence (`LICENSE`). It is built from the crates below, each",
       "under its own licence; nothing here is changed by Ashenfort's. Written by",
       "`tools/third-party.py` from `cargo metadata`: every crate of every target (Windows, Linux, the",
       "browser), so a given build holds only some of them.", "",
       "- **miniquad** is built from `vendor/miniquad` (its own licence files are there): version",
       "  0.4.11 with one fix for ARM64 Windows.",
       "- **`gl.js`**, the loader the browser build is started by, is miniquad's (`vendor/miniquad/js`).",
       "- The art and the sound are not code: see `ASSETS.md`.", "",
       f"{len(rows)} crates. By licence: " + "; ".join(f"{k} ({v})" for k, v in sorted(licences.items(), key=lambda kv: -kv[1])) + ".", "",
       "| Crate | Version | Licence | From |", "|---|---|---|---|"]
for _, name, version, lic, repo, local in rows:
    out.append(f"| {name} | {version} | {lic} | {'`vendor/` (see above)' if local else repo} |")
open("THIRD-PARTY.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
print(f"THIRD-PARTY.md: {len(rows)} crates")
for k, v in sorted(licences.items(), key=lambda kv: -kv[1]):
    print(f"  {v:3}  {k}")
