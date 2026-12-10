# Cut stone road

The owner, 2026-12-06: "Make the stone texture to be more "cut stone" i mean the texture for
the stone road, it feals of nboe so redo it with a slighly mroe cut stone instead." Then: "give
me a artifact for it".

## Asked and answered

- **Which view:** both - the painted texture and the pixel art, so they match (recommended).
- **The cut:** setts in rows - squared stones about twice as long as wide, laid in rows across
  the road, each row offset like brickwork, the lengths a little uneven; tight dark joints, a
  touch of moss; corners slightly worn, not round (recommended).

## What there is

- Pixel art (`render::cobble`): round cobbles in a honeycomb, `COBBLE` 4 px apart, each a
  little out of its row, between darker joints; lit on the side toward the light.
- Painted (`assets/painted/paving.png`, 512 px for 128 world pixels): round river cobbles with
  brown earth and moss between, from PixelLab's text-to-image by tools in `~/ashenfort-hd`
  (`ground/make.py`, `ground/prep.py`), not on this machine.

## Work

1. The pixel art: `cobble` lays setts in rows instead - each row its own offset, each stone its
   own length, its own shade, lit along its edges toward the light.
2. The painted texture: made anew with PixelLab (a tool in `tools/`, as the other ground was:
   seamless, graded to the pixel art's colours), looked at before it goes in.
3. Shots: the `paved` scenario, plain and painted; an artifact page with the before and after.

## Built (2026-12-06)

- Pixel art: `render::cobble` lays setts - rows `SETT_ROW` (4) px apart across the map, the
  last pixel the joint; each row set over by half a stone from the last; each stone's start a
  joint, `SETT_LONG` (7) px apart and a pixel out of place or not, so 4 to 8 px long and 3
  high; each its own shade, lit along its top and left edges, darker along its bottom and
  right. Integer, from the pixel's place alone, as cheap as the cobbles were.
- Painted: `assets/painted/paving.png` made anew by `tools/paint_paving.py` (PixelLab, 100
  generations over four tries; the third, seed 2, kept): a guide of the same setts, seamless
  over 64 world px, painted by edit by text; the middle period cut out, its edges joined, laid
  2 by 2 for 128 world px. The first try painted the guide's stones too clean; the second
  painted them twice the size, which a 5 px road would show as half a row.
- The rows go by the map's axes, not each road's: a slanted road's edge steps. (The owner,
  2026-11-24, had the cobbles made "less direction dependent"; he chose the rows now from
  their picture.)
- Shots: `dokumentation/roads/` (`paved`, `paved_snow`, the window plain and painted; the
  cobbles kept as `paved_cobbles*`).

## Tight cobbles instead (2026-12-06, later)

The owner, on the setts: "i want the pictures to be in the high end pixel version of the game,
right of the bat the old texture looked better, can we try to get cobble stone that is tighter
in the textyure,. less dirt,maybe even a lightly edgy". Asked and answered (all recommended):

- **Pictures:** in the painted view only.
- **Pixel art:** back to the honeycomb cobbles, packed tighter - thinner joints - and slightly
  angular, to match the painted.
- **The painted texture:** three candidates - a guide of tight, slightly angular cobbles
  painted by PixelLab in the old texture's colours, at different tightness and edge - shown
  in the painted view in an artifact; the owner picks one.

Work: `tools/paint_paving.py` lays cobbles (cells about points, as the pixel art) instead of
setts; three paintings; each in the window, painted; the artifact; the pick in, merged.

## Built (2026-12-07)

- Pixel art: `render::cobble` is a honeycomb of cobbles again, `COBBLE` 5 px apart, each
  strayed by up to `COBBLE_STRAY` (0.6) of that; the joint a band 0.8 px wide along the line
  halfway between the two nearest stones, so straight edges and sharp corners. 30% of the
  pixels are joints (the round cobbles' 36%); the test `a_stone_roads_cobbles_are_tight`.
- Painted: `tools/paint_paving.py` presets `tight`, `small` and `edgy` (25 PixelLab
  generations each). The owner chose `tight` (2026-12-07, asked: merge with it, recommended), which is in
  `assets/painted/paving.png`. `small` and `edgy` were not kept in the repository; the
  candidates are in the artifact "Ashenfort cut stone road".
- Shots: `dokumentation/roads/` (`paved`, `paved_snow`, `window_cobbles`,
  `window_cobbles_painted`; the setts kept as `paved_setts*` and `window_setts*`).

## Half the size, painted (2026-12-07)

The owner: "half the size of the cobble stone, i mean so it gets 2x dense, so the texture repeast
ofthe i want the stone size smaller." Asked and answered (both recommended):

- **How:** the `tight` painting shrunk to half and laid 2 by 2 in the same 512 px file
  (`tools/paint_paving.py half IN OUT`), no PixelLab, no code: stones about 2.5 world px, two or
  so across a 5 px road. Each stone has half the painted detail; the joints come out thinner and
  softer.
- **Pixel art:** kept at 5 px; a 2.5 px stone would be mostly joint. The two views now differ
  in stone size.
- Shot: `dokumentation/roads/window_cobbles_painted.png` (the 5 px painting kept as
  `window_cobbles_painted_5px.png`).

## Checked from afar and under snow (2026-12-07)

- From afar: at 1:1 the painted road is fine grey stone, at 1:2 and 1:4 a smooth grey band; no
  pattern in any still (panning not judged from stills). The owner, on the slider: the halved
  stones are the better looking.
- Under snow: road snow lies only where the frame has a joint (`render::world_pixel`, the
  `snowed` mask's `G_PAVED` arm), so the painted road, its stones smaller than and out of line
  with those joints, shows mostly bare stone with soft drifts while the frame's looks snowed
  over. The owner: leave it (a walked, cleared road).
- `dokumentation/painted/paving.png` and `paving_snow.png` taken again (PR #389).
