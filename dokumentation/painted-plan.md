# The painted world (plan, 2026-12-05; parts 1 to 3 built)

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
  reset. A building with no picture yet is drawn as before. Later that day the account became
  Tier 2 ("the account is tier 2, you can test it out"): 5,000 generations a month, so all of
  it fits this month.
- **Zoom:** painted at every zoom, not only close in (the trees drawn in bulk from far out;
  pixel art far out only if that proves too slow).

## The parts

1. **The painted layer** (built, PR #298): the ground and the roads, the four trees, under the
   game's light, night, firelight, shadows, clouds and fog. `F3`, the setting, `--painted`.
2. **Buildings in the painted layer** (built, PR #299): a picture laid on its building's
   footprint, turned and mirrored as the building stands; the three pictures that keep to their
   plans - the town hall, the L cottage under tiles, the tower.
3. **The pictures, in batches:** the cottages, all three shapes under all three roofs (PR
   #300); the farm, the barn and 16 workshops (PR #302); the gatherers, the mines and
   quarries, the town's buildings, the animal farms and the fishery (PR #304); the defences,
   the black powder workshops, the stone circle and a company's camp (built, 2026-12-05).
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
  that picture, turned and mirrored as it is. Only what stands up of it is painted - roof,
  walls, chimney: a cottage's beds, kitchen garden, woodbox and porch, the benches, barrels and
  crates by a door are the game's pixel art as before, so they are where the building has them
  (painted with the ground, part 5). So is a work floor - a smithy's, a mason's or a
  tannery's yard - with what stands and lies on it: the anvil, the vats, the goods. A cottage
  is painted in its shape and under its roof, as its roof shows its tier (thatch, shingles,
  tiles), and so is a town house; a building with more than one layout (the smithy, the
  brewery, the alehouse, the fishery) in its own. A farm is
  painted only as farms stand since 2026-11-25: one in an older save, standing another way, is
  pixel art. The other buildings' roofs (thatch or shingles at random) are only a look: their
  picture shows its own. A site, until it is
  finished, is pixel art. At night its lit windows and door glow over the picture; its shadow
  on the ground is the frame's, as before. A burning building chars in the frame's ash, pixel by
  pixel, over its picture. The towers' weapons - the ballista, the cannon, the thunder mortar -
  turn on their painted platforms, drawn by the frame as before.
- **The rest:** rock, sand, water, fields, floors, yards, walls, people, clutter, snow where it
  lies, the buildings with no picture yet: pixel art as before, drawn over the painting.

## Where it shows

Only at the zoom steps with one world pixel to a frame pixel (`config::PAINTED_ZOOM`; at pixel
size 4 the first three steps out from 1:1) and not zoomed in past 1:1. Further out the world is
drawn as it always was.

## Known limits of the test

- **Winter:** the trees stay green and the painted roofs take no snow until the seasons; snow
  on the ground shows as pixel art.
- **Buildings:** every one with something standing. The training ground, the yard and the
  large yard have nothing standing on them to paint, nor a salvage stack or a powder mine:
  pixel art until the ground (part 5), as the walls, gates in them, moats and bridges. The
  garrison's drill yard is painted as trodden earth, darker than the frame's.
- **Colour:** the painted grass is greener and brighter than the pixel ground, and has no
  season tint yet.
- **Fog:** dims the painting but does not grey it.
- **Speed:** measured on the Linux VM (4 cores, no graphics card: the graphics are done on the
  processor), a town's edge at 1280 x 720 in a dense wood: a frame's work on the processor 1.3
  ms before, 1.6 to 1.8 ms painted; the frame rate 60 before, 28 painted, the software renderer
  filling the screen five times over. A graphics card does that in a fraction of a
  millisecond; measure on the owner's PC.
- **Size:** the textures are in the game itself, whether the painted world is on or not, the
  browser's too: 8.5 MB of pictures on 2026-12-05, every building's (a building's about 80
  KB).

## Making a picture (since 2026-12-05)

PixelLab's text-to-image with the plan as a reference image kept to the plan only half the
time (the T cottage, the farm and the smithy did not). What keeps to the plan is an **edit by
text of the plan itself**:

1. The game draws the building at its first pose, in each of its layouts (a test, as for the
   plans): its plan, and a mask of what stands up of it (`world::stands_up`) but its floors
   (`world::floor`, `Pose::floor_part`). Things under two pixels across (a post) are left out.
2. Only the masked pixels of the plan, cropped to their box and padded square (a sixteenth of
   the side each way), scaled to 512: the plan fills the canvas, so the edit has nothing to
   frame anew. (Given the whole plan, the edit zoomed and stretched it.)
3. `edit-images-v2`, `edit_with_text`: "Repaint this as the red-brown clay tile roof of ...,
   keeping its outline, every shape where it is and the same size, filling the picture as it
   does" and the shape in words, on a plain white background (kept); 25 generations, two
   near-identical pictures. The roof comes back where the plan's was, to the pixel.
4. The white background cleared where the canvas's edge reaches it (between a rack's bars
   too), laid back on the plan's canvas, cut by the mask (its edge softened), made 512 across.

A picture that comes back as blocky pixel art, smaller than its plan or with white closed in
(of 20 workshops: the windmill, the smelter, the tannery, the fletcher, the woodwright) is made
again with another seed and "a smooth painting with fine detail, not pixel art" - asked from
the first since (of the next 28, three made again: a herb rack and a hide frame with white
closed in, a sty longer than its plan; of the last 17, none). White closed in by a frame or a wheel's rim can also
be taken out by its colour (the hunter's frame, the coal and iron mines' wheels).
The L and T cottages were made with PixelLab taking the background away, which crops the result
to its top-left: their content's box was laid on the mask's box instead. On the narrow cottage
it took the plain roof for background, so the background is kept since. PixelLab's inpainting
(Tier 2) was tried on the T cottage: it paints pixel art in the plan's big blocks, and left the
roof empty. The scripts are kept with the textures outside the repository
(`~/ashenfort-hd/batch2` to `batch4`: `paint.py`, the list `jobs.txt`, `run.sh`; the
plan-and-mask tests `zz_guides2.rs.txt` to `zz_guides4.rs.txt`).

## The textures

`assets/painted/`, made with PixelLab (2026-12-04; `ASSETS.md`): `grass.png` and `dirt.png`,
512 px and seamless (the earth's patches flattened, so it repeats without a pattern); the trees
at 128 px, cropped to their crowns and graded to one light: `oak_0`-`1`, `birch_0`-`2`,
`maple_0`-`1`, `spruce_0`-`3`. The buildings in `assets/painted/buildings/`, 512 px: the town
hall (64 world pixels across) and the tower (48), each painted over its plan as the game draws
it at its first pose (`render::pictures`), and the cottages (48),
`house_{l,t,narrow}_{thatch,shingles,tiles}` and `town_house_{thatch,shingles,tiles}`, and
the rest (32 to 128), named as in the plans, one a layout (`alehouse_0`-`2`, `brewery_0`-`1`,
`fishery_0`-`1`, `smithy_0`-`1`), made as above. The prompts, the
plans, each building's span (`sides.txt`) and the preview page's sources are kept outside the
repository (`~/ashenfort-hd` on the Linux VM); the plans were made again on 2026-12-05 and were
the same, pixel for pixel.
