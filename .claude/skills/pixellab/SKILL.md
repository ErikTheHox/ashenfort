---
name: pixellab
description: Generate or regenerate Ashenfort pixel art (goods icons, top-bar pictures, UI pieces) with the PixelLab API via tools/pixellab.py. Use when an icon or UI piece is missing, a stand-in should be replaced, or the owner asks for new art.
---

# PixelLab art for Ashenfort

All UI art in `assets/ui/` was made with the PixelLab API by `tools/pixellab.py`. The PNGs are
committed and built into the game (`include_bytes!` in `src/render/art.rs`), so playing never
needs the API.

## The token

- The API key is in the environment variable `PIXELLAB_SECRET` (set in `~/.bashrc` on the
  owner's WSL machine and on the VM). **Never print it, echo it, log it or write it to a file.**
  Check it exists with `[ -n "$PIXELLAB_SECRET" ] && echo set`.
- If it is missing, ask the owner to add it (one command, in WSL):
  `N=PIXELLAB_SECRET; read -rsp "Token for $N: " T; echo; grep -q "^export $N=" ~/.bashrc || printf "export %s='%s'\n" "$N" "$T" >> ~/.bashrc`

## Commands

- Balance: `python3 tools/pixellab.py balance` (cost is counted in generations; the USD balance
  reads 0. Tier 1 has 2,000 generations a month.)
- Generate: `python3 tools/pixellab.py pixflux OUT.png WIDTH HEIGHT "DESCRIPTION" [SEED] [--palette REF.png]`
  - Uses v1 `generate-image-pixflux`: minimum 32x32, transparent background up to 200x200.
  - `--palette REF.png` passes `color_image` so a piece takes the shared oak/iron/parchment
    colours of a reference piece. (Bitforge's `style_image` must equal the output size, so the
    tool uses `color_image` instead.)
  - One job at a time: a second request while one runs returns HTTP 429. Run them one after
    another, never in parallel.
  - Images go to the API as `{"type": "base64", "base64": ...}`.

## Goods icons

- One per `Cargo`, in `Cargo::ALL` order, listed in `src/render/art.rs` `GOODS`
  (`assets/ui/goods/NAME.png`). The descriptions are kept in `tools/goods_icons.txt`
  (`name|description`); edit the line there first.
- Generate at 64x64:
  `python3 tools/pixellab.py pixflux assets/ui/goods/NAME.png 64 64 "pixel art inventory icon of DESCRIPTION, single item, large, filling the frame, centered, dark outline, no background, no text" SEED`
- Food (forage) shows as a mushroom (`mushroom.png`, the owner's choice 2026-11-26; bread before); iron ore uses `iron.png`
  (the ore lump), iron ingots `iron_ingots.png`.

## Build menu pictures

- One per build menu entry, in the menu's order (`ui::MENU` read through), listed in
  `src/render/art.rs` `BUILDINGS` (`assets/ui/buildings/NAME.png`); descriptions in
  `tools/building_icons.txt`, whose first line holds the command (56x56, seed 11, the building in
  three-quarter view). The build fails if the menu and the list differ in length.

## Top-bar pictures and UI pieces

- Troop pictures (the garrison's and militia hall's build menu bands): `assets/ui/troops/`, 64x64 from `tools/troop_icons.txt` (the command at its top).
- Top-bar pictures: `assets/ui/top/` (descriptions in `tools/top_icons.txt`), generated at 32x32
  and fitted at load; `tools/halve.py` halves a 32x32 to 16x16 keeping hard pixels.
- UI pieces (`panel.png`, `frame.png`, `button.png`, `bar.png`, `slot.png`) are drawn 9-sliced
  (`art::nine`); the owner chose clean oak with round iron bolts, and parchment with dark ink.
  Generate new pieces with `--palette assets/ui/panel.png` so the colours match.

## Images waiting to be generated

Stand-ins made where there was no key are listed in `dokumentation/art-todo.md`, each with its
description and command. Generate them, then take the entry off that list in the same commit.

## Checklist

1. Write or edit the description; generate; **look at the PNG** (Read it) before using it.
   Regenerate with another seed if it is muddy, off-style, or has a background.
2. Wire it in (`art.rs`, and `ui.rs` for a new good), build, and run the `ui` headless
   scenario to see it in place.
3. Commit the PNG with the code; note the generations used in the commit message; update
   `dokumentation/architecture.md` (*UI art*) if anything about the process changed.
