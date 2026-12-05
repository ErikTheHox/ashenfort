# The painted world (plan, 2026-12-05; part 1 built)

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

## The parts

1. **The painted layer** (built, 2026-12-05): the ground and the roads, the four trees, under
   the game's light, night, firelight, shadows, clouds and fog. `F3`, the setting, `--painted`.
2. **The buildings:** their pictures, laid on their footprints by the building's pose (turn and
   mirror), the frame's pixels under them left open for them.
3. **The seasons:** the trees' and the ground's season pictures, and the change from one to the
   next.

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
- **The rest:** rock, sand, water, fields, floors, yards, walls, people, clutter, snow where it
  lies, buildings: pixel art as before, drawn over the painting.

## Where it shows

Only at the zoom steps with one world pixel to a frame pixel (`config::PAINTED_ZOOM`; at pixel
size 4 the first three steps out from 1:1) and not zoomed in past 1:1. Further out the world is
drawn as it always was.

## Known limits of the test

- **Winter:** the trees stay green until part 3; snow on the ground shows as pixel art.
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
`maple_0`-`1`, `spruce_0`-`3`. The prompts and the preview page's sources are kept outside the
repository (`~/ashenfort-hd` on the Linux VM).
