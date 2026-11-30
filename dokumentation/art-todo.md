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
   (`./target/release/ashenfort --headless --scenario ui --size 2048 --out shots`), and look
   at where the good shows (the top bar, a store's card), so it sits well beside the others.
5. Commit the PNG, note the generations used in the commit message, and take the entry off
   this list.

## Waiting

- **The eggs** (`assets/ui/goods/eggs.png`, 2026-11-28): a stand-in drawn by hand (no key on the
  VM). Description in `tools/goods_icons.txt` (`eggs`); the command in the skill's *Goods icons*.

- **The build menu's henhouse** (`assets/ui/buildings/henhouse.png`, 2026-11-28): a stand-in, a
  copy of the pig farm's (no key on the VM). Description in `tools/building_icons.txt`
  (`henhouse`), its command on the file's first lines.

- **The build menu's woodwright** (`assets/ui/buildings/woodwright.png`, 2026-11-26): a stand-in,
  a copy of the carpenter's (no key on the VM). Description in `tools/building_icons.txt`
  (`woodwright`), its command on the file's first lines.

- **Food's mushroom** (`assets/ui/goods/mushroom.png`, 2026-11-26): a stand-in drawn by hand (no
  key on the VM). Description in `tools/goods_icons.txt` (`food`):
  `python3 tools/pixellab.py pixflux assets/ui/goods/mushroom.png 64 64 "pixel art inventory icon of a single red fly agaric mushroom with white spots on its cap and a pale stem, single item, large, filling the frame, centered, dark outline, no background, no text" 3`

- **The top bar's necromancer** (`assets/ui/top/necromancer.png`, 2026-11-25): a stand-in drawn
  by hand (no key on the VM). Description in `tools/top_icons.txt` (`necromancer`):
  `python3 tools/pixellab.py pixflux assets/ui/top/necromancer.png 32 32 "pixel art game icon of a hooded necromancer in a dark purple robe, face hidden in shadow with two glowing green eyes, holding a wooden staff topped with a glowing green orb, single subject, large, centered, dark outline, no background, no text" 7`

- **The build menu's gatehouse** (`assets/ui/buildings/gatehouse.png`, 2026-11-29): still the
  wooden gatehouse's picture, though the gatehouse is of stone since that day (no key in the
  session that changed it). Description in `tools/building_icons.txt` (`gatehouse`), its
  command on the file's second line with NAME `gatehouse`.
- **The build menu's Resources tab** (`assets/ui/tabs/resources.png`, 2026-11-21): a stand-in, the
  stone goods icon halved (`tools/halve.py`). Description in `tools/tab_icons.txt`:
  `python3 tools/pixellab.py pixflux assets/ui/tabs/resources.png 32 32 "pixel art game icon of a grey stone block and a log crossed with a pickaxe, single subject, large, centered, dark outline, no background, no text" 7`

- **The cannon's shot and the fire shell's burst** (`assets/audio/sfx/cannon.ogg`, `blast.ogg`,
  2026-11-30): not made - the VM's `STABILITY_API_KEY` was refused (HTTP 401). The game plays
  `wall_falls` and `alight` in their place (`audio::file_of`). Their descriptions are in
  `tools/sounds.txt`; with a working key (and `c2patool`, now installed on the VM):
  `python3 tools/stability.py batch cannon blast`, look at their levels, commit each `.ogg` with
  its `.c2pa`, and change `file_of` to `"cannon"` and `"blast"`.
