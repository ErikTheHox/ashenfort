# The painted world (plan, 2026-12-05; parts 1 and 2 built)

The owner (2026-12-04): "lets remake the game in higher definition with real textures. like a
million orcs". The textures were made with PixelLab and shown on a preview page; of five kinds
of tree the owner kept four, oak, spruce, birch and maple ("the "simple" is just to simple so
we are not using it"), and asked for a test version in the game (2026-12-05).

## The owner's answers (2026-12-05)

- **A switch:** `F3`, and PAINTED WORLD (TEST) in the settings, off by default; merged to `main`.
- **What is painted:** the ground, the roads, the four trees and six buildings (the L, T and
  narrow houses, the town hall, the farm, the smithy in both layouts, the tower). Everything else
  is drawn as it always was, over the painting.
- **Seasons:** oak, birch and maple green in spring and summer, each in its own colours in
  autumn, bare with snow in winter; the spruce green, with snow in winter; the ground snowy in
  winter. About 130 PixelLab generations.
- **Buildings:** the T house, the farm and the smithy made again; new pictures for the narrow
  house and the smithy's second layout. About 125 generations.

## The owner's answers, later the same day (2026-12-05)

"yes lets continue by converting everything":

- **What:** the world, not the living - every building, the walls, towers, gates and bridges,
  and the ground (rock, sand, water, fields, snow). Villagers, soldiers, animals, the dead and
  carts stay pixel art over the painting.
- **The generations:** about 70 building pictures (the farm has 6 layouts, the alehouse 3, the
  cottage 3 shapes, the brewery, the smithy and the dock 2 each), 25 PixelLab generations each
  and some tried again: 1,800 to 2,500. On 2026-12-05 1,303 of the month's 2,000 were left. So
  over two months: the most-seen buildings first, black powder and magic after the monthly
  reset. A building with no picture yet is drawn as before.
- **Zoom:** painted at every zoom, not only close in (the trees drawn in bulk from far out;
  pixel art far out only if that proves too slow).

## The parts

1. **The painted layer** (built, PR #298): the ground and the roads, the four trees, under the
   game's light, night, firelight, shadows, clouds and fog. `F3`, the setting, `--painted`.
2. **Buildings in the painted layer** (built, 2026-12-05): a picture laid on its building's
   footprint, turned and mirrored as the building stands; the three pictures that keep to their
   plans - the town hall, the L cottage under tiles, the tower.
3. **The pictures, in batches:** the cottages' other shapes and roofs, the T cottage, the farm
   and the smithy made again, the stores and workshops; black powder and magic after the reset.
4. **Every zoom.**
5. **The ground and the walls:** rock, sand, water, fields, kitchen gardens, yards and snow;
   walls, gates and bridges.
6. **The seasons:** the trees' and the ground's season pictures, snow on the roofs, and the
   change from one season to the next.

## How it looks (part 1)

Screenshots in [painted/](painted/README.md).

- **The ground:** grass, and bare earth where the ground is dirt or a road, or worn (from
  trampled, a little, to packed, all earth). The edge between the two is softened over a few
  pixels and broken by a noise, so a road's edge wanders rather than steps. The grass is lighter
  and darker in broad patches. Both pictures repeat every 128 world pixels, set off one from the
  other so their seams never meet.
- **The trees:** every standing tree's crown is a painted tree: a conifer a spruce; of the
  map's two broadleaf kinds the rarer (two trees in five) a birch, the other an oak or, one in
  four, a maple. Which picture
  of its kind, and how it is turned, comes from where the tree stands, so a tree is the same
  tree every frame. By day each casts a soft shadow the way the frame's own shadows fall,
  longer when the sun is low. A felled, burnt or cleared tree is gone at once, as in the frame.
- **The light:** everything the frame does to the ground's light holds for the painting: the
  slopes' shading, the shadows of buildings and people, night, the lamps' and fires' glow, the
  clouds' shadows, the fog of war (it dims the painting; it does not grey it yet).
- **The buildings** (part 2): a finished building with a picture of it as it stands is drawn as
  that picture, turned and mirrored as it is. Only its footprint is painted: a cottage's
  kitchen garden, woodbox and porch, the benches, barrels and crates by a door are the game's
  pixel art as before, so they are where the building has them. (A work yard inside a
  footprint, with goods drawn on it, is to be looked at with the first picture that has one.) A cottage is
  painted only in a shape and under a roof there is a picture of, as its roof shows its tier
  (thatch, shingles, tiles): so far the L under tiles. The other buildings' roofs (thatch or
  shingles at random) are only a look: their picture shows its own. A site, until it is
  finished, is pixel art. At night its lit windows and door glow over the picture; its shadow
  on the ground is the frame's, as before.
- **The rest:** rock, sand, water, fields, floors, yards, walls, people, clutter, snow where it
  lies, the buildings with no picture yet: pixel art as before, drawn over the painting.

## Where it shows

Only at the zoom steps with one world pixel to a frame pixel (`config::PAINTED_ZOOM`; at pixel
size 4 the first three steps out from 1:1) and not zoomed in past 1:1. Further out the world is
drawn as it always was.

## Known limits of the test

- **Winter:** the trees stay green and the painted roofs take no snow until the seasons; snow
  on the ground shows as pixel art.
- **Buildings:** only three pictures so far (above); a street of cottages is painted and pixel
  art mixed until the other shapes and roofs come.
- **Colour:** the painted grass is greener and brighter than the pixel ground, and has no
  season tint yet.
- **Fog:** dims the painting but does not grey it.
- **Speed:** measured on the Linux VM (4 cores, no graphics card: the graphics are done on the
  processor), a town's edge at 1280 x 720 in a dense wood: a frame's work on the processor 1.3
  ms before, 1.6 to 1.8 ms painted; the frame rate 60 before, 28 painted, the software renderer
  filling the screen five times over. A graphics card does that in a fraction of a
  millisecond; measure on the owner's PC.
- **Size:** the textures are in the game itself: the download is about 0.9 MB larger, the
  browser's too, whether the painted world is on or not.

## The textures

`assets/painted/`, made with PixelLab (2026-12-04; `ASSETS.md`): `grass.png` and `dirt.png`,
512 px and seamless (the earth's patches flattened, so it repeats without a pattern); the trees
at 128 px, cropped to their crowns and graded to one light: `oak_0`-`1`, `birch_0`-`2`,
`maple_0`-`1`, `spruce_0`-`3`. The buildings in `assets/painted/buildings/`, 512 px: the town
hall (64 world pixels across), the L cottage under tiles (48) and the tower (48), each painted
over its plan as the game draws it at its first pose (`render::pictures`). The prompts, the
plans, each building's span (`sides.txt`) and the preview page's sources are kept outside the
repository (`~/ashenfort-hd` on the Linux VM); the plans were made again on 2026-12-05 and were
the same, pixel for pixel.
