# The painted world (plan, 2026-12-05; parts 1 to 6 built)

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
  pixel art far out only if that proves too slow). Built so: the woods a texture from afar.

## The parts

1. **The painted layer** (built, PR #298): the ground and the roads, the four trees, under the
   game's light, night, firelight, shadows, clouds and fog. `F3`, the setting, `--painted`.
2. **Buildings in the painted layer** (built, PR #299): a picture laid on its building's
   footprint, turned and mirrored as the building stands; the three pictures that keep to their
   plans - the town hall, the L cottage under tiles, the tower. (The town hall's north arm was
   painted 7 px longer than its footprint, so the trim took its stone end and it looked cut off;
   on 2026-12-06, the owner: "it is like it is cut, would be nice with stone on that side as
   well", its stone end was moved down to the footprint's edge, the roof between dropped.)
3. **The pictures, in batches:** the cottages, all three shapes under all three roofs (PR
   #300); the farm, the barn and 16 workshops (PR #302); the gatherers, the mines and
   quarries, the town's buildings, the animal farms and the fishery (PR #304); the defences,
   the black powder workshops, the stone circle and a company's camp (built, 2026-12-05).
4. **Every zoom** (built, 2026-12-05): painted at every zoom step and magnified; from
   `FOREST_ZOOM` out the woods are a texture (below).
5. **The ground and the walls** (built, 2026-12-05): rock, sand, gravel, paving and water;
   walls, moats, stakes and bridges; fields, kitchen gardens and yards. Snow goes with the
   seasons (part 6).
6. **The seasons:** the trees' and the ground's season pictures, snow on the roofs, and the
   change from one season to the next. In three steps (2026-12-05): the trees' seasons
   (built), snow and ice (built), the grass's season tint (built; the earth's too).

## How it looks (part 1)

Screenshots in [painted/](painted/README.md).

- **The ground:** grass, and bare earth where the ground is dirt or a road, or worn (from
  trampled, a little, to packed, all earth). The edge between the two is softened over a few
  pixels and broken by a noise, so a road's edge wanders rather than steps. The grass is lighter
  and darker in broad patches. Both pictures repeat every 128 world pixels, set off one from the
  other so their seams never meet. **The seasons** (part 6): both are painted as in summer and
  turn as the frame's grass and earth turn, each colour scaled by the frame's colour now over
  its summer's (`palette::turned`): darker and lusher in spring, olive in autumn, grey-green in
  winter, the roads' earth greyer; between two seasons as the frame blends them
  (`time::season_pos`). Each pixel keeps as much of its own colour off the picture's mean as
  the frame's ground keeps of its colour over summer's (`palette::keeps`, since 2026-12-05):
  all of it in spring and summer, about a quarter of it in winter, when the frame's grass is
  near grey - the mean itself as turned. Rock, sand and gravel, painted in spring's colours, turn the same way
  (greyer in winter). **Rain:** wet, the painted ground - grass, earth, rock, sand, gravel,
  paving - is darker by as much as the frame's (up to 14%, drying over a third of a day), and
  the buildings' pictures by as much as the frame's roofs (up to 10%).
- **The land** (part 5): rock, sand, gravel and paving each its own painted texture, laid
  over the grass with the same ragged, softened edge. **Coal and iron** (2026-12-05, the
  owner: "coal looks like an amature can we make it half rock and make coal part of it, more
  like veins this time. i love the stone/ mountina areas"; the same for iron, his choice):
  a seam is the painted rock with veins running through it - coal in near-black bands, about
  half of it deep in a seam, roughly parallel and wandering, fine veins between; iron in
  rust-red veins staining the rock round them. Toward a seam's edge the veins thin out, the
  finest first, the broadest running on a little into the rock round it, so a seam has no
  edge of its own: it is the rock's. Drawn from noise over the rock's own picture, not
  painted (no generations); the same veins all year, greyed with the rock in winter.
  The water is painted too, shallow (a lake, a river,
  a stream's thin top) and deep (the sea too), each its texture twice at two scales drifting
  apart, so its ripples move - with the world's time, so they stand still while the game is
  paused. Surf on a shore, a trickle down a mountainside and rain rippling the water stay
  the frame's bright pixels over the painted water. In winter the lakes, the rivers and the
  streams turn to painted ice, as far as the snow lies (`palette::ice`, `time::snow_at`): none
  in autumn, freezing as the snow builds over winter's first days and thawing as it melts before
  spring (since 2026-12-16, the owner: "there is no snow, so I don't want ice in autumn"; till
  then it came with the seasons' blend, from some 40% into autumn, half frozen as winter began,
  with no snow yet). The sea and a moat never freeze, as in the frame.
- **Snow** (part 6): painted snow lies wherever the frame would draw snow - on the open
  ground, rock, sand and gravel as it comes, in patches, to the open land first and to the
  roads and walls last; on stubble and kitchen gardens; on a cold roof in patches (a heated
  one stays clear, as in the frame); on the ground in a wood; on a stone road where the
  frame has it in the joints, there lying among the cobbles. Trodden snow is greyer; a road
  worn to earth stays earth. The trees take snow on their lit parts, the spruces' needles
  white-tipped and the bare broadleaves whitened, as much as the frame whitens its crowns;
  from afar the woods whiten the same way. Stone walls take none, as in the frame.
- **Walls, stakes, moats and bridges** (part 5, the owner's choice: strips along the line): a
  stone wall, a row of stakes and a bridge's deck are each a painted strip laid along its
  line - bending as the wall bends, its stones and merlons following it, the merlons on the
  side toward the dead - shown over its finished sections: not over one still going up or
  breached (pixel art until it stands, as a building's site), a gap, a gatehouse (its own
  picture) or the tails carried into rock and water. A
  moat's water is the painted deep water, drifting; its banks stay the frame's. A wall's
  stairs stay pixel art.
- **Fields, gardens and yards** (part 5): each crop - wheat, potatoes, hemp - is painted in
  three looks as it grows: just sown, its shoots in the furrows (the frame's stages 1 and
  2), growing (3 to 5) and ripe (6 and 7); stubble once reaped. **Near** (closer than
  `FIELD_ZOOM`, 4 world pixels to a frame pixel) a field is its plants, one by one, on tilled
  earth (since 2026-12-06, the owner: "they look like I-frame that the farm fields are not
  part of this world ... handle more like individual plants or how does the houses do it ...
  none straight lines close to straight but it it is manual work not industry"): rows along
  the farm as it stands, the way its hands work the field, 4 to 5 world pixels apart, a
  plant every 2.6 (wheat) or 3.4. A row wanders up to some 3 px to either side over 40 or
  so, together with the rows beside it, a little more by itself, and a field's rows bow a
  little from end to end; the gaps between rows are uneven; each plant stands a little off
  its place, larger or smaller than the next, turned a little, one of four pictures. A plant
  stands where the pixel under its middle bears its crop, in the look that pixel has come
  to, so a field half sown, half grown or half reaped shows it plant by plant; between two
  rows lie pieces of furrow (none from 2 world pixels to a frame pixel out, where one would
  be thinner than a screen pixel). The earth under a crop is the painted earth, darker than
  a path; reaped land and mown grass the same earth paler and yellower, a field's strewn
  along its rows with stubble (patches of the stubble picture's straws and cut stalks, one
  over the next). The snow lies on reaped land and not on a standing crop, as in the frame:
  a crop left out keeps its plants all winter, the stubble goes under the snow. **From
  `FIELD_ZOOM` out** the
  tiled pictures as before - each pixel's own look, softened into one another where two
  meet, repeating every 64 world pixels - but blurred, so a field is its crop's colour: the
  pictures' rows, which run across the screen whichever way the field lies, no longer show.
  (Till then the tiled pictures at every distance: `painted/field_plants.png`.) Where one
  farm's land meets the next's, and a farm's first crop its second, the line wanders: the
  game's rule, in both looks (`land::bent`, `farm-borders/README.md`; straight till then).
  A farm's rows bear whatever crop stands on its land - a neighbour's too, on a strip that
  came to it when the line moved - in the rows of its first crop. A kitchen
  garden's beds (behind a cottage and in its corners) are dug earth, its plants drawn on it
  one by one (since 2026-12-06, the owner: "they are not in the world ... align them with the
  buildings rotation ... place the things individualy do lines of them, scale the cabbage
  down 50%"): rows along the cottage as it stands, 3.4 world pixels apart, from its back
  cabbages (2.5 px, half the old picture's), red berry bushes, leafy greens and tomato bushes
  (3.6 px), again and again; each plant a little off its place, turned a little and one of
  four pictures, every plant whose middle lies on a bed, so they spill past its edge; and
  planted by hand (later that day, the owner on the fields' rows: "same goes for hoses
  farms"): a bed's rows wander up to a pixel and a half to either side as they go, together,
  the gaps between them uneven, no two plants the same size (`painted/field_plants_gardens.png`:
  on beds this small it shows as less ruled, not as a curve). None
  under the snow. (Till then a tiled picture of rows, clipped to the beds and running across
  the screen; its leek rows were covered by berry and greens rows the same morning, the
  owner: "the leaks or onion thing ... has to much angle".) A work floor or a yard is bare painted earth, as the frame draws it as
  well-worn ground. Where snow shows on stubble or a garden, the frame's snow stays.
- **The trees:** every standing tree's crown is a painted tree: a conifer a spruce; of the
  map's two broadleaf kinds the rarer (two trees in five) a birch, the other an oak or, one in
  four, a maple. Which picture
  of its kind, and how it is turned, comes from where the tree stands, so a tree is the same
  tree every frame. By day each casts a soft shadow the way the frame's own shadows fall,
  longer when the sun is low. A burnt or cleared tree is gone at once, as in the frame. **A
  felled tree** lies where it fell till it is chopped up, as the frame draws it (since
  2026-12-06, the owner: "we need a picture for felled trees, still uses the old design"): its
  trunk painted from the stump the way it fell (a broadleaf's grey-brown, a spruce's red-brown,
  the sawn foot pale), as long as the tree was wide and a quarter as wide as long, and at the
  far end its crown - the tree's own picture, in the season's look, turned as it stood - under
  the standing trees and their shadows, casting none of its own. **The logs lying**, stacked
  where a group camped (darkening as they rot) and felled at a building waiting to be fetched,
  are a painted stack of four logs, as long as the frame's rows. All three pictures are in
  `assets/painted/felled.png` (`tools/felled.py`: plans painted by `tools/paint_parts.py`,
  seed 1, 70 to 95 generations each, about 195 in all); the frame's pixel trunks and stacks
  are left out while painting (`life::clutter_pass`, `yards_pass`).
  **The seasons** (part 6): the oak, the birch and the maple green in spring and summer,
  turned in autumn (an oak rust and brown, a maple red, a birch golden), bare in winter; the
  spruce the same all year. Since 2026-12-05 (the owner: "maybe even fading +-(1/2) days
  around fall") each look holds its whole season and a tree changes over the day round the
  season's first moment, half a day before and half after: each tree fades from one look to
  the next over a quarter of a day at its own moment in that day, so a wood turns tree by tree
  (the leaves fade off the bare branches, and back on them). From afar the woods blend over
  the whole day. A new game starts green (no winter before it). Before, a tree's look
  followed the frame's crowns, changing over the days between two seasons' middles. The
  maples were autumn's colours all year until 2026-12-05; they are green in spring and summer
  since.
- **The light:** everything the frame does to the ground's light holds for the painting: the
  slopes' shading, the shadows of buildings and people, night, the lamps' and fires' glow, the
  clouds' shadows, the fog of war (greyed and dimmed as the frame is since 2026-12-05; dimmed
  only till then).
- **The buildings** (part 2): a finished building with a picture of it as it stands is drawn as
  that picture, turned and mirrored as it is. Only what stands up of it is painted - roof,
  walls, chimney: a cottage's beds, kitchen garden, woodbox and porch are the game's pixel art
  as before, so they are where the building has them (painted with the ground, part 5); the
  benches, barrels, crates and the rest by a door are painted pictures at the nearest view since
  2026-12-07, where the building stamps them (`npc-fidelity-plan.md`, *Yard things*). So is a
  work floor - a smithy's, a mason's or a tannery's yard - with what stands on it: the vats (the
  goods lying on it and a smithy's anvil painted since 2026-12-07: `npc-fidelity-plan.md`,
  *Goods*, *Yard things*). A cottage
  is painted in its shape and under its roof, as its roof shows its tier (thatch, shingles,
  tiles), and so is a town house; a building with more than one layout (the smithy, the
  brewery, the alehouse, the fishery) in its own. A farm is
  painted only as farms stand since 2026-11-25: one in an older save, standing another way, is
  pixel art. The other buildings' roofs (thatch or shingles at random) are only a look: their
  picture shows its own. **A site** (since 2026-12-05, the owner: "som houses are realy
  nicely pixelated but soem are like the belong to the old game ... they are "under
  construction" how can we solve this?"; his choice, rising as it is built) is bare earth
  with its building's picture rising over it as the work goes on - drawn from the picture's
  top as far down as the share of the work done, a faint band of what comes next ahead of it
  - and whole when finished; a site of a building with no picture yet, or a wall's, stakes'
  or a gatehouse's, is pixel art. At night its lit windows and door glow over the picture; its shadow
  on the ground is the frame's, as before. **Its fire** (since 2026-12-08, the owner: "fire in
  bakery lacks resolution") is its picture's own - an oven's, a forge's, a smelter's, a fire
  pit's, a camp fire's: the frame leaves its embers open, alight the whole fire brightening and
  dimming with the flicker (`ember_hole`), gone out the picture dulled to dark coals; and the ash
  of its plan (a fire's bed, a forge's soot bands) too (`cut` 5, `Pose::own_ash`). Till then the
  frame's ember pixels lay over the painted fire, an orange square. A burning building chars in the frame's ash, pixel by
  pixel, over its picture. The towers' weapons - the ballista, the cannon, the thunder mortar -
  turn on their painted platforms, drawn by the frame as before.
- **The rest:** mountains (their relief, tarns and streams are the frame's own, lit by their
  height map, `mountain_pixel`), coal seams and iron veins (to be read as such), fences, a
  wall's stairs, a moat's banks, clutter, snow where it lies: pixel art as before, drawn over
  the painting (people, animals, boats, the goods on yards and the things by the doors painted
  since: `npc-fidelity-plan.md`).

## Kilns, racks, rails and work floors (2026-12-08)

The owner, 2026-12-08: "lets fix "charcol burner" its texture is not up to date, we need high
resolution and we need it also for the "mushroom farms" outside area ... yard has also some low
resolution and smiths outdoors area as well". What still lay as the frame's pixels over the
painting there is painted at the nearest view, as the goods and the things by the doors are
(`npc-fidelity-plan.md`; pictures in `people.png`, plans in `tools/people_plans.py`):

- **A charcoal kiln** (`kilns_pass`): its wood stacked - billets on end in rings round a flue -
  as wide as the frame's stack as it fills; earthed over and burning, a dome of earth and turf
  sods with embers in its vents and a dull glow at night (a lamp, `light.rs`); burnt out, its coal
  a loose heap tinted to coal, as wide as the frame's. Each casts its shadow.
- **A mushroom farm's racks** (`Pose::mushroom_racks`, `Thing::MushroomRacks`): both racks one
  picture - the poles behind, seven logs leaned on each, white and brown caps - laid over the 13
  by 7 pixels the frame stamps, which it leaves open (`whole_things`).
- **Rails** (`Pose::rails`, `whole_rails`, `figure::RAIL`): a yard's and a large yard's rail of
  planks, and the split rail on posts along a work floor's outer sides (a smithy's, a
  weaponsmith's, a smelter's, a carpenter's, a woodwright's, a leatherworker's), each straight
  side a painted strip - the band across a rail picture's middle (8 world pixels along, 2 or 1
  across) laid end to end along it, as long as the frame's pixels of it and 30% as thick
  (`RAIL_THICK`, since 2026-12-09, the owner: "the yards wooden perimiter is to thick, make it
  30% of the width"; each piece as long as at the full thickness, the painted ground showing
  either side), each piece lit where it lies. A side with a pixel charred or under another building stays the frame's.
  The split rail's picture darkened to 0.6, as pale as the frame's timber.
- **Work floors** (`Pose::floor_things`): on a smithy's and a weaponsmith's floor the quenching
  trough (the trough's picture), the coal by the forge (a loose heap tinted to coal) and the
  rack of tools along its front (a plank with tongs, hammers and a file); a weaponsmith's
  grindstone and its stand of mail; on a smelter's its heaps of ore and coal and its slag. The
  anvil was painted before (`npc-fidelity-plan.md`).


At every zoom step, and magnified (since 2026-12-05). Close in each standing tree is its own
picture; from `config::FOREST_ZOOM` (4 world pixels to a frame pixel: at pixel size 4 the last
two steps out) a tree is two to four screen pixels across and every step out has four times as
many, so there the woods are a painted texture laid where the frame has crowns, a wood for
each kind of crown - oak with its maples, birch, spruce - lighter and darker as the tree map's
crowns are lit (`world::crown_shade`). It is made of the game's own tree pictures, grown as
the tree map grows them (`tools/forest_tiles.py`), and matches the trees drawn one by one in
colour. A road through a wood shows from there, as in the pixel art; close in the crowns
hang over it. At the step before (2 world pixels to a frame pixel) the texture was tried
too: blurrier, the woods' edges stepped, a lone tree a smudge - so the trees stay pictures
there.

## Known limits of the test

- **Buildings:** every one with something standing. The training ground, the yard and the
  large yard are painted earth, as a work floor is (`M_YARD`), what stands and lies on them
  pixel art (a yard's rail painted since 2026-12-08, *Kilns, racks, rails and work floors*); so is the garrison's drill yard, darker than the frame's. A powder mine is the
  frame's churned earth, as stakes half raised are.
- **Walls:** a wall's painted strip is its 16 world pixels across, straight-edged, where the
  frame's band steps; at a join of two lines each lays its own strip, the later over the
  earlier. The wall repeats every 35 world pixels, a merlon every 7 (the frame's every 6).
- **Colour:** the painted grass and crops are 10 to 15% brighter and greener than the pixel
  ground, by design: the textures are graded to 1.15 times the frame's colours (measured
  2026-12-05, paused captures side by side at noon in each season). Ripe hemp is blue-green
  as the frame's since 2026-12-05 (it was yellow-green), and growing hemp's shadows a dark
  green-grey (they were navy blue).
- **Speed** (2026-12-05, later): the land's, water's and fields' textures are worked out only
  for the codes in view (`shares`), not all five every frame: at 1280 x 720, 1.6 ms of the
  processor's work with their uploads 0.8, where it was 3.2 to 4.0 in all. Still the most: at
  2 world pixels to a frame pixel, 88,000 trees in view on a 3,072 map, 2 ms to list and 6 ms
  to hand to the graphics card, every frame. The painting is drawn to a texture of the
  window's size, then lit and fogged onto the window in one pass (the light's pass before):
  on the VM's software renderer the frame rate is as before, but the frame's measured work
  grows, as the renderer finishes the painting before it is read rather than after.
- **Speed:** measured on the Linux VM (4 cores, no graphics card: the graphics are done on the
  processor), a town's edge at 1280 x 720 in a dense wood: a frame's work on the processor 1.3
  ms before, 1.6 to 1.8 ms painted; the frame rate 60 before, 28 painted, the software renderer
  filling the screen five times over. A graphics card does that in a fraction of a
  millisecond; measure on the owner's PC. Further out (2026-12-05, a two-house town on a
  3,072 map, 1280 x 720, a frame's work in ms, before / painted): at 1 world pixel to a frame
  pixel 6.2 / 10.3; at 2, 7.8 / 20.0 (every tree a picture); at 4, 7.5 / 12.7; at 8 (the
  whole map), 5.2 / 9.5. With every tree a picture the last two were 32 and 31 ms, and grow
  with the map: about 280,000 trees stand on a 3,072 map. The land and the water (part 5)
  add some 2.5 ms on the VM where they are in view (map seed 3 by its lake: 1 world pixel to
  a frame pixel 6.5 / 13.1, 4 world pixels 8.0 / 15.2). A wall, stakes and a moat in view
  (a 120-pixel arc of each, 1 world pixel to a frame pixel, pixel size 4) add 0.2 ms of the
  processor's work; on the VM's software renderer the strips take the frame rate from 59 to
  56, and the moat's water to 44, as any water in view does. Fields of all three crops in
  view take it from 46 to 30 (each crop's fields a pass over the screen) and add 0.8 ms of
  the processor's work at 2 world pixels to a frame pixel, nothing at 1. Snow and ice (map
  seed 3 on day 28, deep winter, `main` before and after, 1 world pixel to a frame pixel at
  pixel size 2): the processor's work 4.9 / 5.1 ms in the town, 5.1 / 5.4 in a wood, and at
  4 world pixels 17.4 / 18.8; the software renderer's frame rate 25 / 17, 18 / 11 and
  22 / 16 (the snow a pass over the screen, the ice a texture more in the water's).
- **Size:** on the desktop the textures are in the game itself, whether the painted world is
  on or not, and decoded the first time it shows; in a browser they are files beside the page
  (`painted/`, `tools/build.sh web`), fetched only the first time the painted world is
  switched on (2026-12-05, the owner's choice: the desktop stays one file; *In a browser* in
  [architecture.md](architecture.md)). Till then the browser's game was 37.5 MB, 6.2 MB
  before the painted world: the buildings' pictures were built in three times over
  (`PICTURES` a `const`, copied at each of its three uses; a `static` since), 15 MB in every
  build. Since: the browser's 6.5 MB, the Linux build 64 MB (79.4 MB before). 12.9 MB of pictures on 2026-12-05, every building's (a building's about 80
  KB), the three woods (about 600 KB each), the land's six (1 MB together), the three
  strips (0.4 MB), the fields' eleven (1.2 MB), the broadleaves' autumn and winter pictures
  (0.5 MB) and their woods from afar in those seasons (2.2 MB), snow and ice (0.2 MB): 15.9 MB.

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

Since 2026-12-06 the same is in the repository: `tests/painted_plans.rs` draws a picture's plan
and mask (`PLAN_FILE=barn PLAN_OUT=DIR cargo test --release --test painted_plans -- --ignored`,
the plan in the materials' flat colours), and `tools/paint_building.py` paints it (steps 2 to 4,
`edit_with_text` on white; with KEEP and KEEP_MASK a part of the old picture goes into the plan
before the edit, for the new to match, and over the result after it). So were the barn (one
shingled gable, its plan's cross beams gone; "warm dark brown ... both slopes the same tone",
the first try, "grey-brown", came back pale on one slope) and the forester's cutting line (a
long shingled roof, the cabin kept) repainted (the owner's, 2026-12-06; `yard-edges-roofs-plan.md`).
The stone quarry too (the owner's, 2026-12-06: an open pit with a derrick in place of its shaft
house and headframe): over its new plan - the pit and the derrick's ground are painted, though
walked (`world::is_quarry`) - its old tool shed kept (KEEP_MASK: the plan's mask in the shed's
box), seed 1, the first try (25 generations). The words: "Repaint this as a top-down view of a
medieval stone quarry, keeping its outline, every shape where it is and the same size, filling
the picture as it does", then the pit (two square steps cut in pale limestone, block joints,
blocks on the ledge and floor), the derrick (mast, two legs, boom over the pit to a hanging
block), the shed and the yard, "a smooth painting with fine detail, not pixel art, on a plain
white background".
The tower too, the same day: its first picture (2026-12-05) was 29% larger than its plan and without the three merlons between its corner turrets, so the trim
to the footprint (`painted.rs` `trimmed`) cut 18% of it - its turrets' outer edges and its
walls. Painted again over its plan with its old roof kept (KEEP: the old picture scaled by
192/252 so its roof fills the plan's, world pixels 15 to 32), seed 3 of two (25 generations
each); the new walls came back pale and were graded to the old walls' colours (each channel's
mean and spread). Nothing of it is trimmed now (`painted/tower_whole.png`). A plain repaint
over the plan, without the old roof, came back paler and flatter (two seeds, not used).

## The textures

`assets/painted/`, made with PixelLab (2026-12-04; `ASSETS.md`): `grass.png` and `dirt.png`,
512 px and seamless (the earth's patches flattened, so it repeats without a pattern); the trees
at 128 px, cropped to their crowns and graded to one light: `oak_0`-`1`, `birch_0`-`2`,
`maple_0`-`1` (green since 2026-12-05, below), `spruce_0`-`3`. The buildings in `assets/painted/buildings/`, 512 px: the town
hall (64 world pixels across) and the tower (48), each painted over its plan as the game draws
it at its first pose (`render::pictures`), and the cottages (48),
`house_{l,t,narrow}_{thatch,shingles,tiles}` and `town_house_{thatch,shingles,tiles}`, and
the rest (32 to 128), named as in the plans, one a layout (`alehouse_0`-`2`, `brewery_0`-`1`,
`fishery_0`-`1`, `smithy_0`-`1`), made as above. The prompts, the
plans, each building's span (`sides.txt`) and the preview page's sources are kept outside the
repository (`~/ashenfort-hd` on the Linux VM); the plans were made again on 2026-12-05 and were
the same, pixel for pixel. The woods from afar, `forest_oak`, `forest_birch` and `forest_spruce`
(512 px for 256 world pixels), are made of those tree pictures by `tools/forest_tiles.py`:
a tree in nineteen cells of twenty, 5 world pixels apart, crowns 3.4 to 6.6 in radius, each
turned its own way, an oak wood with a maple in four, their shadows under them on the
grass's colour in the shade; seamless. Run it again after a tree picture changes. The land (part 5): `rock`, `sand`,
`gravel`, `paving`, `water` and `deep`, 512 px for 128 world pixels, from PixelLab's
text-to-image (`ground/make.py` in `~/ashenfort-hd`, the grass as its style; the water
without it, as the grass put tufts in it), made seamless over a copy of themselves rolled
half their size and joined along a wavy line (a wide cross-fade doubled the rock's cracks),
graded to 1.15 times the pixel art's spring colours, the cobbles halved (`ground/prep.py`).
The paving was made anew on 2026-12-06 as tight, slightly angular cobbles (the owner's,
after an afternoon of cut setts; `cut-stone-road-plan.md`) by `tools/paint_paving.py tight`:
a guide of cobbles as the pixel art lays them, about 5 world px across, on a grid that wraps,
seamless over 64, in the old cobble texture's stone colours with dark joints and no earth
(then halved and laid 2 by 2 on 2026-12-07, `paint_paving.py half`: stones about 2.5 world px);
four of it painted
by PixelLab's edit by text; the middle period cut out, its edges joined to what the painting
runs on into past them, and laid 2 by 2.
The deep water is the lake's at half its ripples. The strips (part 5): `wall`, `stakes` and
`bridge`, 512 px along by 128 across, each painted by PixelLab's edit by text over a guide
of the game's own pattern drawn straight (`strips/guides.py`: the wall's merlons, walkway
and parapet, the stakes' rows, the bridge's planks and rails; 72 world pixels along,
repeating every 64), then cut out (`strips/paint.py`): the stakes and the bridge cut to the
guide's band, their last 8 world pixels folded into their first, the white between the
bridge's planks darkened; the wall (`strips/wall.py`) cut to all it painted (its merlons
stood out of the band) between two merlon gaps five merlons apart, the white round the
merlons the embrasures' dark, a joint drawn across the cut. The fields (part 5): each crop
`young`, `growing` and `ripe` (`wheat_*`, `potato_*`, `hemp_*`), `stubble` and the garden
(now `tools/garden_rows.png`, whose plants `tools/garden_plants.py` cuts into
`garden_plants.png`: each cabbage the disk round its own head, each bush a clump of its
hedge, the soil see-through; and, since 2026-12-06, `field_plants.png`, 128 x 352, which
`tools/field_plants.py` cuts from the crops' pictures and the stubble's: four clumps of
each crop young, growing and ripe, four tufts of stubble, four pieces of furrow, the soil
round each see-through and given the clump's mean colour - run it again when those pictures
change, and set `painted.rs`'s `SOIL` and `STRAW` again, which are the just-sown pictures'
and the stubble's mean colour over the earth's (`dirt.png`): today 112, 93, 61 and 149, 129,
88 over 168, 128, 94), from PixelLab's text-to-image with the grass as its style (`fields/make.py`; a yard's
picture was made too and not used: the earth serves), made seamless by `fields/prep.py`:
cut at the height whose rows best match its first rows, so the wrap joins like rows, and
joined across over a copy rolled half across along a wavy line down it, so the rows run on;
graded to 1.15 times the pixel art's brightness, its hue followed a little (ripe hemp
re-graded on 2026-12-05, its red 0.6 and its blue 0.85 of its green, to the frame's
blue-green; growing hemp's blue held to 0.9 of its green and 10, its navy shadows gone); 256 px for 64
world pixels. The trees' seasons (part 6): `oak_0_autumn` ... `maple_1_winter`, each summer
picture on white at 512 px repainted by PixelLab's edit by text ("the same oak tree in
autumn: its leaves turned rust orange and brown" and in winter "bare: no leaves at all, only
its dark grey-brown trunk, thick crooked branches and fine twigs"; 25 generations each), made
128 again (`seasons/paint.py` in `~/ashenfort-hd`): autumn's cut by its summer picture's
outline, near-white between the leaves see-through (one maple's pale specks too); winter's
lifted off its white (each pixel as see-through as it is near white, the white taken back out
of its colour) within the summer crown's reach. `forest_oak_autumn` to `forest_birch_winter`
by `tools/forest_tiles.py`, each tree where it stands in summer's wood. The maples' own
pictures, orange and green-and-orange, were autumn's all year; on 2026-12-05 (the owner: "for
the automn trees we need versions of it during the summer and spring") they were repainted
green the same way ("the same maple tree in summer: all its leaves fresh deep green ...",
outline kept, 50 generations) and graded to the oaks' mean green (`seasons/grade.py`); the
old pictures had given the autumn and winter ones. Snow and ice
(part 6): `snow` and `ice`, from PixelLab's text-to-image without the grass as its style
(`ground/make.py`: fresh snow in shallow drifts with a few tufts; the frozen lake's ice,
cracked every way - a first try came back as pixel art with one large star of cracks, made
again "a smooth painting ..., no large crack, no centre"), made seamless and graded by
`ground/prep.py` to the frame's snow and to its winter water, 512 px for 128 world pixels.
