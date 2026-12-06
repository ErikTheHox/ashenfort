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
