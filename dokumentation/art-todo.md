# Art to generate

Images in the game today that are **stand-ins**, made without the PixelLab API (no
`PIXELLAB_SECRET` on the machine that made them). Each must be generated with PixelLab and put
in place of the stand-in. This list is written for whoever does it, person or AI: read
`.claude/skills/pixellab/SKILL.md` first (the token, the commands, one job at a time), then work
down the list. When an image is done, take its entry off this list in the same commit.

## How

1. Check the key is there, without printing it: `[ -n "$PIXELLAB_SECRET" ] && echo set`.
   If it is not set, ask the owner (the skill gives the one command for WSL).
2. Run the command given for the image, from the repository root. It overwrites the stand-in.
3. **Look at the PNG** (open or Read it). It must be one item, filling the frame, with a
   transparent background, no text, and in the style of the other icons in its folder. If it is
   muddy, off-style or has a background, run it again with another seed.
4. Build (`cargo build --release`) and run the `ui` scenario
   (`./target/release/final-defense --headless --scenario ui --size 2048 --out shots`), and look
   at where the good shows (the top bar, a store's card), so it sits well beside the others.
5. Commit the PNG, note the generations used in the commit message, and take the entry off
   this list.

## Waiting

### Wool (goods icon)

- **File:** `assets/ui/goods/wool.png`, 64x64, transparent background.
- **What it is:** a fleece of raw sheep's wool (`Cargo::Wool`), shorn at the sheep farm: an
  off-white, curly fleece, not spun. It must not look like yarn (`yarn.png`, a ball) or cloth.
- **Stand-in:** drawn with PIL (a cloud of curls), 2026-11-19.

### Coats (goods icon)

- **File:** `assets/ui/goods/coats.png`, 64x64, transparent background.
- **What it is:** a leather coat lined with wool (`Cargo::Coats`), from the leatherworker: brown
  leather, a pale fleece collar and cuffs, closed with toggles. Not leather armour (`leather.png`,
  a vest), not clothes (`clothes.png`, a tunic).
- **Stand-in:** drawn with PIL, 2026-11-19.

### Clothes (goods icon)

- **File:** `assets/ui/goods/clothes.png`, 64x64, transparent background.
- **What it is:** a set of everyday clothes woven at the weaver's (`Cargo::Clothes`): a plain
  tunic of undyed linen or wool, folded or laid flat, with a belt. Not armour, not a coat.
- **Stand-in:** drawn with PIL (a tunic), 2026-11-19.

### Sheep farm (build menu picture)

- **File:** `assets/ui/buildings/sheep_farm.png`, the size of the other pictures there (56x56).
- **Prompt:** the `sheep_farm` line in `tools/building_icons.txt`.
- **Stand-in:** a copy of `horse_farm.png`, 2026-11-19.

### Weaver (build menu picture)

- **File:** `assets/ui/buildings/weaver.png`, the size of the other pictures there (56x56).
- **Prompt:** the `weaver` line in `tools/building_icons.txt`.
- **Stand-in:** a copy of `arrowsmith.png`, 2026-11-19.

### Leather (goods icon)

- **File:** `assets/ui/goods/tanned_leather.png`, 64x64, transparent background.
- **What it is:** leather, the new good from the tannery (`Cargo::Leather`): hides tanned, for
  the leatherworker's armour. It is not leather armour (`leather.png`, a vest) and not hides
  (`hides.png`, a pelt with its legs spread): it must not look like either.
- **Stand-in today:** a tied roll of brown leather, its spiral end showing, drawn by hand with
  Pillow (2026-11-18). Keep that idea - a roll is told apart from the pelt at a glance.
- **Description** (already in `tools/goods_icons.txt`, line `tanned_leather`): a tied roll of
  tanned brown leather lying on its side, the spiral end showing.
- **Command:**
  `python3 tools/pixellab.py pixflux assets/ui/goods/tanned_leather.png 64 64 "pixel art inventory icon of a tied roll of tanned brown leather lying on its side, the spiral end showing, single item, large, filling the frame, centered, dark outline, no background, no text" 7`
- **Wired in:** `src/render/art.rs` `GOODS` (the last entry, by `Cargo::ALL` order), so only the
  file needs replacing.
