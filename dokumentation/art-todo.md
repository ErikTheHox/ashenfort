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

Three, drawn by a script on 2026-12-04 for want of the key; each made by the command its list gives:

- `assets/ui/buildings/stakes.png` and `assets/ui/buildings/powder_mine.png` (`tools/building_icons.txt`)
- `assets/ui/tabs/walls.png` (`tools/tab_icons.txt`): the stone wall's picture made smaller

Three since 2026-12-16 (raiders), stand-ins in their place:

- `assets/ui/goods/horse_armour.png` (a copy of `mail.png`): horse armour, a horse's mail
  caparison of iron rings over leather
- `assets/ui/troops/raider.png` (a copy of `swordsman.png`): a raider, a helmed rider with sword,
  shield and bow on a horse
- a horse icon (`art::Pic::Horse`, the garrison's RAIDERS row and the war marks): the horse
  farm's building picture (`assets/ui/buildings/horse_farm.png`) stands in

One more since 2026-12-07, no stand-in drawn - the picture in the game is the old one:

- `assets/ui/buildings/ramparts.png` (`tools/building_icons.txt`, the line `ramparts`): WALL
  STAIRS in the Walls tab. It still shows the ramparts' wooden staircase leaning against the
  wall; the building is now a flight of stone steps lying along the wall, and its line in
  the list says so.

Before them (2026-11-30): the last seven - the eggs, food's mushroom, the henhouse, the woodwright,
the stone gatehouse, the top bar's necromancer and the Resources tab - were generated with
PixelLab that day, from their lines in `tools/*_icons.txt` with the commands those files give,
seeds 3, 7, 11, 5, 11, 7 and 3 (the mushroom, woodwright and tab on a second seed: the first had
a weak outline, no spears or shields, and log and stone run together). Food's mushroom was
made again later that day as two brown ceps, at the owner's word ("redo icon fore mushroom"):
its line in `tools/goods_icons.txt` is the ceps'.
