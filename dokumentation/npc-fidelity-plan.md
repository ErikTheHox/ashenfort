# The people drawn finer (research, 2026-12-05)

The owner, 2026-12-05: "lets look into npcs, how can we do this! reserch what you think is the
best option to handle these we ofcourse what better fidality". Till now (painted-plan.md, the
owner's answer of the same day) villagers, soldiers, animals, the dead and carts stay pixel art
drawn over the painted world.

**Status: the owner chose painted parts seen from straight above; the prototype is built (villagers and plain skeletons, with the painting on, `F3`). The pens' and pastures' sheep, pigs and cattle painted the same way since 2026-12-06 (*The animals* below), and the horses and carts. On 2026-12-07 the owner went on to the soldiers and the dead ("lets start the renderings for soldiers, and the skeleton army"): the soldiers built (*The soldiers* below), and all of the dead (*The dead* below). Then the
villagers' tools and loads ("lets start texturing wild animals, fishing boats, vilagers tools and
loads. also do the small things on yards and work areas"; *Tools and loads* below), the first of
four, the boats and the animals about the houses (*Boats and the animals about the houses*
below) the second, the goods lying out (*Goods* below) the third, the things by the doors and the
smithy's anvil (*Yard things* below) the fourth.**

Recommended: **painted cut-out figures seen from straight above** (way A below).

## How they are drawn now (read in the code)

- **A villager** (`render/figure.rs`) is 4 world pixels across the shoulders and 3 deep, seen
  from straight above: two head pixels, two shoulder pixels, two hands. It faces one of four
  ways (the other two are the first turned half round). 18 acts (`figure::Act`): stand, walk,
  chop, hammer, slash, shoot, sow, mow, pump, crank, saw, stir, scrape, dig, whittle, peel,
  knead, pitch - each 1 to 5 frames at 2 to 10 a second, the tool a line of 1 to 5 pixels from
  the hand, in the figure's own terms (to its right, ahead, length). A load is one colour in
  front of the chest; the watch's lamp a glow in the left hand.
- **A soldier** is the same figure: head and body coloured by arm and armour (leather brown,
  mail grey), with a sword and a red shield, a bow, or a spear (`figure::Kit`).
- **The dead** (`render/mod.rs`, `dead_pass`): a skeleton, an armoured skeleton and the
  necromancer are the villager figure in bone colours; the giant, the hound, the bloated dead
  and the carrion crow are drawn pixel by pixel of their own (`draw_giant`, `draw_hound`, ...).
- **Animals** in a pen are 1 to 3 pixels (`animals_pass`); horses, carts, boats, children at
  play and the wild's critters have passes of their own.
- **Further out** a villager is a head and a body pixel, then a single pixel.
- **On screen**: at the default pixel size (4 screen pixels to a world pixel at the nearest
  view) a villager is 16 x 12 screen pixels; magnified (the step in past it, since 2026-12-05)
  32 x 24; one and two steps out 8 x 6 and 4 x 3. The painted buildings beside it are 512-pixel
  pictures - some 8 to 10 picture pixels to a world pixel - so at the nearest views the people
  are the one thing still in blocks.
- **The painted world** is drawn by the graphics card under the frame, which leaves holes for it
  (`painted.rs`, `Frame::hollow`); the light (night, lamps, fire, fog) reaches it through the
  frame's holes. The people are drawn into the frame, on the processor, over it.

## What decides it

- **The view.** The world is seen from straight above: the painted buildings are their roofs in
  plan (painted-plan.md). A figure seen from straight above is head, shoulders, arms and what
  it holds - and it can be **turned to any heading** on the graphics card, one picture for all
  directions. A figure seen at an angle (PixelLab's "high top-down", RimWorld's way) shows a
  face and a body, but needs a picture for every direction (8 for smooth turning), and stands
  on the roofs' plan view at another angle.
- **The many acts and looks.** 18 acts, some 20 trades with their tools, 45 goods carried,
  three arms with two armours, seven kinds of the dead, pigs, sheep, cattle and horses. A way
  that needs a separate drawing per look x act x direction multiplies; one that puts parts
  together does not.
- **The numbers on screen.** Hundreds of villagers and soldiers and waves of hundreds of the
  dead. On the graphics card a figure is a few textured quads from one atlas, drawn in one
  batch: thousands are cheap. (On the VM, with no graphics card, the painting already halves
  the frame rate: `painted-plan.md`, *Speed*.)
- **The look.** The painted world is smooth paint, not pixel art: PixelLab pictures that came
  back blocky were made again (painted-plan.md). PixelLab's characters are pixel art.

## The ways it could be done

**A. Painted parts, seen from straight above, put together and moved by the game
(recommended).** A body (shoulders and clothes, painted pale and tinted per trade, arm and
armour), heads and hats, hands, each tool, the kit (sword, shields, bow, spear), the loads (a
log bundle, a sack, a basket, a crate, a barrel... tinted per good), the dead's bone, rusted
iron and robe, the giant, the hound and the beasts in parts or a few frames. Each a small
painting, made as the buildings were: the game draws the part's plan, PixelLab's
`edit_with_text` repaints it keeping its outline (25 generations; painted-plan.md, *Making a
picture*). Drawn by the graphics card at the nearest views as rotated quads from one
atlas, lit by the same light as the painting.
- *Animation*: the acts' tables already move the figure as parts - a tool's direction and
  length from the hand each frame (`figure::CHOP` ...). The same tables move the painted
  parts, with the frames eased into each other, the figure turned smoothly to where it walks,
  the shoulders swaying and the arms swinging. A new act or tool is a table and a part.
- *Cost*: some 80 to 120 parts, 2,000 to 3,000 generations (Tier 2 has 5,000 a month); the
  code a new pass in `painted.rs` and the frame leaving holes for the figures.
- *Limit*: from straight above a person is mostly head and shoulders: finer, not taller.

**B. PixelLab characters with its animations, at an angle.** `create-character-with-8-directions`
(16 to 128 px, 1 generation), `animate-character` (templates: walking, running, idle, attack -
no chop, dig, carry or sow: those by text or skeleton, 1 to 4 generations a direction),
equipment and outfits kept by its experimental endpoints. A face and a body, but: every look x
act x 8 directions - about 25 looks x 17 acts x 8 = 3,400 clips, some 3,400 to 13,600
generations, kept alike over months; pixel art in a painted world; and at an angle over roofs
drawn flat.

**C. Figures rendered from 3D models (Factorio's way).** Free CC0 models with their
animations - KayKit's characters (walk, melee, bow, digging, hammering, pickaxe, "generic
working"), KayKit's skeletons, Quaternius' farm animals - rendered in Blender to sprite sheets
from straight above or at an angle, with armour and colour as separate layers (Factorio renders
its player so: 8 directions, 22 to 26 frames an act, over 4,000 sprites). The most motion for
the least drawing once it runs, but: their look is chunky low-poly, not this world's; the acts
the packs lack (sowing, kneading, stirring, the peel) are animated in Blender by hand; and it is
a Blender pipeline to build and keep.

**D. The pixel figures made finer.** The same figures drawn with more pixels at the nearest
views (the frame can draw finer than a world pixel: `Frame::detail`), more frames. The
cheapest, and true to the pixel art - but still pixel art beside the paintings.

A 2D rig (Spine and the like) is left out: a rig for each direction, for figures 16 to 32
pixels across; the parts of A, turned on the card, need neither.

## The first step, if A is chosen

1. One woodcutter (body, head, hands, axe, a log bundle) and one skeleton, painted; drawn at
   the nearest two views and magnified, with the painting on (`F3`), pixel art further out.
2. Screenshots beside the pixel figures; the frame time measured with 500 of each on screen.
3. Then the owner judges the look before the rest is made.

## The owner's choices (2026-12-05)

1. The view: **straight above** (asked against at an angle; as recommended).
2. The way: **A, painted parts** (as recommended).
3. **The prototype first** (as recommended): one woodcutter and one skeleton, then the owner
   judges the look.

## The prototype (built 2026-12-05)

**The parts.** Nine, each 128 pixels, seen from straight above with the front up the picture:
a villager's body (shoulders and back in undyed linen), head (the crown of the hair), hand,
axe and log bundle; a skeleton's shoulders, skull, hand and rusted blade. Each drawn as a
plan of flat shapes on white (`tools/people_plans.py`) and repainted by PixelLab's edit by
text (`tools/paint_parts.py`: `edit-images-v2`, `edit_with_text`, its background taken away;
the picture comes back cropped to its top-left and is laid back on the plan's box). 10
generations a part, 90 for the nine. The building pictures' own scripts are not in the repository (kept with
the textures on another machine), so these are new, after `painted-plan.md`, *Making a
picture*. `tools/people_atlas.py` lays them into `assets/painted/people.png` (512 pixels,
four cells to a row) and prints the body's, head's and hand's own colours for
`painted.rs`'s `LINEN`, `HAIR` and `SKIN`.

**Where they are drawn.** At the nearest view (zoom 1, and magnified), with the painting on,
`people_pass` and `dead_pass` hand each villager and each plain skeleton to
`Renderer::figures` (`figure::Painted`: where, the very heading, the frame figure, how far
into its frame) instead of drawing it into the frame; the window draws them **over** the
frame (`Painted::people`, after the frame in `app.rs`). Over, not under: under the frame a
figure would be hidden wherever the frame draws a floor, a yard or a pile. Each is lit by
the light where it stands (the light the painting is shaded by, `Painted::draw`) and drawn
with the painting's `over` material, keeping the screen's alpha whole. Further out, and with
the painting off, the frame draws them as before.

**How they move.** Turned to the very heading (where they walk, work or shoot), not one of
four. Walking, the hands swing in turn and the shoulders turn with them. A tool is swung by
the frame figure's own tables (`figure::swing`, shared): its direction and length from the
hand each frame, eased into the next frame's over the second half of each, so a stroke
passes through the hand as it is raised (seen from above, shorter). The axe and the pick
instead turn about the hand all through the stroke (`figure::chop`, since 2026-12-09:
[axe-swing-plan.md](axe-swing-plan.md)), the axe's picture mirrored so its edge leads. The axe, the blade and
each trade's tool are their own pictures, stretched along their length (*Tools and loads*); a
pump's or a crank's handle, sowing and kneading a wooden haft (the axe's). A load of wood is the
log bundle across the arms; the others each their own picture. A
villager's body and hair are the parts tinted toward the frame figure's colours (a trade's,
an arm's); the tint only darkens.

**Not yet** (the prototype; the soldiers, all of the dead, the horses, the boats and the animals
about the houses since painted, below): the cats' eyes at night stay the frame's glow; the
watch's lamp is not drawn; a villager's hat is the hair tinted. Over the frame, a
figure is over the frame's rain, smoke, fog and speech bubbles too.

**How it looks**: screenshots beside the pixel figures in [painted-people/](painted-people/README.md).

**Speed** (the VM, no graphics card: the window drawn in software under Xvfb; the test town of
40 houses, the nearest view, 500 figures added in view - half walking, half chopping, a third
skeletons; frames a second, and a frame's work on the processor):

| Added | Frames a second | A frame's work |
|---|---|---|
| none | 33 | 3.5 ms |
| 500 pixel figures | 29 to 32 | 3.6 to 3.8 ms |
| 500 painted figures | 26 | 3.8 to 4.1 ms |

On the processor the painted figures cost about what the pixel ones do (each a few numbers
pushed, not pixels drawn); the frames lost are the drawing of some 3,500 small pictures, done
here in software. On a graphics card that is little: they are one picture's pieces, drawn in
one batch.

The four the owner asked for on 2026-12-07 are built (below): the tools and loads, the boats and
the animals about the houses, the goods, the things by the doors. Left the frame's: fences, rails,
pit props, spoil, a pig's and a horse gin's trough, lanterns, a carpenter's boards, a weaponsmith's
grindstone and stand, a tannery's vats and the rest of the work floors.

## Tools and loads (built 2026-12-07)

The owner, 2026-12-07: "lets start texturing wild animals, fishing boats, vilagers tools and
loads. also do the small things on yards and work areas"; the answers: the goods on yards and
the 15 most-seen things of the yards (not all some 50), and to stop and ask before 500
generations. Four pull requests; this the first.

**The pictures.** Seventeen, as the axe and the logs are: nine tools, each its handle up the
middle of the picture, held at its foot, its head at the top - a miner's pick, a hammer, a
scythe, a saw, a stirring paddle, a tanner's fleshing knife, a knife, a baker's peel, a
pitchfork - and eight loads, each as carried in both arms, its far side up - a sack, a basket of
mushrooms and berries, a haunch of meat, three fish on a cord, a rolled hide, a block of stone, a
bucket of water, a bundle tied in a blanket. Plans in `tools/people_plans.py`, painted by
`tools/paint_parts.py`, all good at the first seed: 170 generations; cells 42 to 58; 777 of the
month's left.

**Which tool.** By the act (`figure::swing`'s tables), as the frame's: chopping the axe - a
miner's turn at the face the pick (`Labour::Pick`, until now the woodcutter's axe: `Kit::Pick`,
which the frame draws as the axe's stroke) - hammering the hammer (builders, smiths, masons),
mowing and reaping the scythe, sawing and planing the saw, stirring the paddle (brewers,
tanners), scraping the fleshing knife (tanners, and a groom at the stable), whittling the
knife (fletchers), at the oven the peel, pitching hay and tipping ore the pitchfork. Nobody digs.

**Which load.** By its colour, each a constant in `figure` (`FOOD_LOAD` and on, as `WOOD_LOAD`):
food a basket, meat, fish, leather the rolled hide, stone the block, a bucket line's bucket, a
family moving its bundle, a smith's bar or work a reddened rod across the arms (the axe's haft,
tinted); any other good the sack, tinted to the good's colour (`SACK_OWN`). Held out ahead of the
hands (1.9 world pixels, 2.9 across) so the head hides little of it; logs as before.

**At the nearest view** a tool is 1.5 to 7.5 world pixels long (6 to 30 screen pixels) and a load
3: the head of a pick, a hammer or a peel and the scythe's curve read, a knife hardly.

Test: `painted_quarrymen_swing_a_pick`. Screenshots: `tools_and_loads_parts.png`,
`tools_and_loads.png`.

## Boats and the animals about the houses (built 2026-12-07)

The second of the four (*Tools and loads* above). There are no wild animals in the game: what
lives about the town is the hens and dogs at the houses, the cats (only their eyes, at night) and
the crows, on the farms' stubble in autumn and winter and wheeling over the fallen.

**The pictures.** Seven, as the animals are (`figure::Beast`), each seen from straight above, its
front up the picture: a clinker rowing boat empty and one with a fisher at the oars (the coiled
net in its stern), one upturned (the tarred bottom, the keel), the nets hung between two poles, a
white hen, and a pale dog standing and lying curled asleep. Plans in `tools/people_plans.py`,
painted by `tools/paint_parts.py`, all good at the first seed: 70 generations; cells 59 to 65;
707 of the month's left. The crows are the dead's crow (*The dead's beasts*), drawn small.

**How they are drawn** (each over its shadow, lit where it stands), to the frame's measures:
- **A boat** 9 world pixels long (`figure::BOAT`; `pick` 0 moored, 1 out with its fisher),
  rowing out and back along its heading as the frame's. With its middle under a bridge it is the
  frame's still, hidden by the deck. A moored one lies just off a fishery's deck, out on the water
  bow out (searched up to 12 pixels out from its mooring till its whole length is clear of the
  planks); the frame's lies under the deck, its ends showing.
- **In winter** the boats upturned on the shore beside the hut (`figure::UPTURNED`); the holes in
  the ice stay the frame's.
- **The nets** on their rack before the hut, 7 world pixels between the poles (`figure::NETS`),
  where both poles stand on land.
- **A hen** some 2.5 world pixels from beak to tail, tinted to her colour (white, brown or black;
  the tint darkens the comb with her), turned the way she faces and ducking forward a little to
  peck (`figure::HEN`, `Beast::load` her colour).
- **A dog** 5.5 world pixels standing at the children's heels, curled up on the porch (a little
  smaller), tinted to its coat (`figure::DOG`, `pick` 1 lying).
- **The crows** (`figure::CROW`, `Beast::scale` 0.45: some 3.5 world pixels across): on the
  stubble folded, flying to where they settle with their wings beating, wheeling 12 pixels over
  the fallen along their circle, each over its shadow on the ground.

**Where.** `boats_pass` and `life::critters_pass` hand them to `Renderer::beasts` at the nearest
view with the painting on; further out, and with the painting off, the frame draws them as
before. Test: `painted_boats_are_left_to_the_window`. Screenshots: `boats_and_animals_parts.png`,
`boats.png`, `house_animals.png`.

## Goods (built 2026-12-07)

The third of the four: the goods lying out - a storage yard's crates and heaps, a salvaged
stack's heaps, the piles on the work floors and by the stores (`Pose::piles`: a mill's sacks, a
bakery's loaves, a brewery's barrels, a dock's catch on its racks, a market's counter).

**The pictures.** Six new, each seen from straight above: an open crate (its dark inside empty),
a closed crate, a loose heap of pale lumps, a barrel standing, four loaves, iron bars in two
crossed layers. Plans in `tools/people_plans.py`, painted by `tools/paint_parts.py`, all good at
the first seed: 60 generations; cells 66 to 71; 647 of the month's left. The rest are the loads'
pictures (*Tools and loads*: the sack, the basket, meat, fish, the rolled hide, the stone block)
and the logs and the cart's heap of sacks and crates.

**Which picture** (`render::good_look`): food a basket, wood logs, stone a block, iron bars,
bread loaves, meat, fish, hides and leather the rolled hide; coal, ore, sulphur, crystals,
clay, hay, hemp, roof tiles and rune stones a loose heap; ale, barrels, powder and honey a
barrel; grain, flour, potatoes, wool and yarn a sack; the rest - tools, arms, armour, clothes,
carts, shells - a closed crate. A sack, a loose heap and the cart's heap are tinted to the
good's colour (`load_tone`: the frame's lumps averaged; `SACK_OWN`, `LOOSE_OWN`, `HEAP_OWN`).

**How they are drawn** (`figure::Beast`, kind `GOOD`: `pick` the picture, `load` the good's
colour, `scale` how many world pixels across; each over its shadow, lit where it lies):
- **A storage yard's crate** an open crate 3.4 world pixels across where the frame's is 3, the
  cart's heap of sacks and crates laid in it, tinted to the good; turned with the yard.
- **A yard's coal or ore** the loose heap tinted to it, as wide as the frame's heap (its three
  sizes as it fills) and a little more.
- **A salvaged stack's heap** the cart's heap tinted to the good, or for what is tipped out, wood
  and stone their own pictures, as wide as the frame's square and a little more, each turned its
  own way.
- **A pile's item** its picture 1.5 world pixels across where the frame's is one pixel, so the
  items of a pile lie against each other; turned with the building. At the nearest view that is
  6 screen pixels: a round loaf or barrel, a pale sack, a crate's square read, little more. The
  frame's snow on a pile's top row is not drawn.

**Where.** `yards_pass`, `stacks_pass` and `piles_pass` hand them to `Renderer::beasts` at the
nearest view with the painting on; further out, and with the painting off, the frame draws them
as before. Test: `painted_goods_are_left_to_the_window`. Screenshots: `goods_parts.png`,
`goods.png`.

## Yard things (built 2026-12-07)

The fourth of the four: what stands by the doors, which `Pose::yard` stamps into the map as
pixels (the villagers walk round them), and a smithy's anvil on its work floor. Before building
it the owner chose "Door-side + anvil (Recommended)" over the door-side things alone or stopping.

**The pictures.** 11 new, each seen from straight above, its long side across the picture: a
bench, a washing line, a hay bale (end on), a trough, a woodpile, a chopping block, a box hive
with its dark lid, an alehouse's table with a bench along each side, a fire pit's log seat, a
smoking rack, an anvil. Plans in `tools/people_plans.py`, painted by `tools/paint_parts.py`, all
good at the first seed: 110 generations; cells 72 to 82; 537 of the month's left. Barrels,
crates, a mine's crates of stone (open, the stone in them) and a forager's baskets are the goods'
pictures.

**Which things.** `Pose::yard_things` is `yard` with each pixel's thing (`Piece`: what it is, a
number shared by its pixels, whether its long side lies along the building's v): every barrel and
crate stamped (a house's, a farm's, a warehouse's, a market's, a dock's, a carpenter's, a
brewery's, a mine's), a farm's water barrel, the workshops' benches and the dark ones on a porch
and by the town hall's door, a cottage's washing line, a farm's and a stable's hay bales, a sheep
farm's and a stable's trough, a woodcutter's woodpile and chopping block, a forager's baskets, a
hunter's smoking rack (its embers stay the frame's: they glow), an alehouse's tables, a fire pit's
four seats. A farm's hives (`Pose::hives`) and a smithy's or a weaponsmith's anvil (`Pose::anvil`,
the floor's cells `material` draws it in) too. What `yard` stamps is the same pixel for pixel as
before (checked for every kind at three poses, three layouts each).

**Only whole.** A thing is painted only where every pixel of it lies on the map as stamped
(`render::whole_things`): the stamp leaves out the cell a door opens onto and anything under
another building, and a thing cut so stays the frame's pixels as before - a fire pit's seat on its
door's side, often a woodcutter's chopping block, a farm's bale under its barn when the farm
stands on a whole pixel. (A smithy standing on a half pixel has no anvil in the frame either: its
floor's middle rounds past the anvil's cells - as before.)

**How they are drawn.** The frame leaves a whole thing's pixels open at the nearest view
(`painted_buildings`, `cut` 4: the ground's painting under them, the kept tiles' too), and
`things_pass` hands each to `Renderer::beasts` as `figure::THING`: in the middle of its pixels,
turned with the building (its long side along u or v), as long as it is stamped and a third of a
pixel more. The window draws it as a good, lit where it lies, with no shadow of its own - the
frame's shadow of its pixels falls round it for the hour, as a building's does. A dark bench is
the bench's picture tinted darker, an alehouse's table warmer. The frame's snow on them is not
drawn. Further out, and with the painting off, the frame draws them as before. Test:
`painted_yard_things_are_left_to_the_window`. Screenshots: `yard_things_parts.png`,
`yard_things.png`.

## The soldiers (built 2026-12-07)

The owner, 2026-12-07: "lets start the renderings for soldiers, and the skeleton army"; the
answers: all of the dead too, a pull request each (the soldiers first), and armour as painted
bodies of its own, not the cloth tinted.

**The pictures.** Ten parts, each 128 pixels, seen from straight above with the front up the
picture, drawn to the villager's parts' measures so they lie where those do: an iron cap (a
steel dome, a ridge, a riveted rim, the nasal ahead), a hood of pale wool (its point down the
back), a steel sword (laid out as the skeleton's blade, the hilt at the same place), the
swordsman's round shield (red, a brass rim, an iron boss) and the militia's of planks (a rope
rim, two battens), a bow (the stave bent forward), the militia's wooden spear (its point
charred), a mage's crooked staff, and mail and leather over the shoulders (in the body's
shape: rings; pauldrons and a strap). Plans in `tools/people_plans.py`, painted by
`tools/paint_parts.py` ("..., seen from directly overhead, a smooth painting with fine detail,
not pixel art, plain white background, no shadow"), all good at the first seed: 100
generations; the bow painted again with a stave twice as thick (10 more) - drawn 4 world pixels
across, the first one's stave was under a screen pixel and could not be seen. In the atlas's
cells 23 to 32 (`tools/people_atlas.py`; `people.png` now nine rows), the hood's own colour
`HOOD_OWN`. 1,037 of the month's generations left after them.

**Who wears what** (`figure::Look::Soldier`: a head and an armour; the frame figure's colours
as before):

| | Head | Body | In hand |
|---|---|---|---|
| A swordsman | the iron cap | the linen tinted red; leather or mail as it has it | the sword, the red shield on the left arm |
| A bowman | the hood tinted green | the linen tinted green; leather or mail | the bow across the front |
| The militia | the hair | the linen tinted homespun; leather or mail | the spear, the shield of planks if it has one |
| A mage | the hood tinted red | the linen tinted to its red robe | the staff |
| The watch | the iron cap | the linen tinted red | the sword (and the lamp, not drawn) |

A ballista's crew and a recruit not yet armed hold nothing, as in the frame; a villager with a
bow (on a tower, or their own) holds the painted bow too.

**How they move.** As the villagers (*The prototype*): turned to the very way they go or look,
knocked back when struck. The sword swings by the frame's tables, the steel sword's picture
in place of the rusted one. The bow is held across the front at its grip in the left hand; on
the loosing beat an arrow lies on it. The spear and the staff are held ahead and a little out
in the right hand, not swung: thrust out a pixel and a bit in a fight (a mage's as it casts).
The shield is on the left arm, ahead of it, its face tilted to the front and out: the round
picture drawn three and a half pixels across and one and a half deep.

**Where.** `soldiers_pass` hands every soldier it would draw as a figure (the nearest view) to
`Renderer::figures` with the painting on, as `people_pass` and `dead_pass` do; further out, and
with the painting off, the frame draws them as before. Test: `painted_soldiers_are_left_to_the_window`.
Screenshots: [painted-people/](painted-people/README.md), `soldier_parts.png`, `soldiers.png`.

## The dead (built 2026-12-07)

The owner's "skeleton army" (2026-12-07), in two pull requests: the armoured dead and the
necromancer, then the giant, the hound, the bloated dead and the crow (*The dead's beasts*).

**The pictures.** Three parts, as the soldiers' were (plans in `tools/people_plans.py`, painted
by `tools/paint_parts.py`, all good at the first seed, 30 generations; cells 33 to 35, 1,007 of
the month's left): a rusted iron helm (a dented dome, a broken rim, rust running down it), rusted
plate over a skeleton's shoulders (a pauldron on each, a back plate, the spine's bones below
it), and a ragged robe of pale wool, tinted in the game as the linen is (`ROBE_OWN`, its own).

**Who wears what** (`figure::Look::Armoured`, `Look::Necromancer`):
- **One of the armoured dead:** the rusted helm and plate, the skeleton's bony hands, its rusted
  blade swung by the frame's tables as a plain skeleton's.
- **The necromancer:** the hood tinted a purple darker than its robe, the robe tinted its purple
  (the frame's), bony hands, the staff held ahead as a mage's, and at the staff's head its pale
  green light - a soft round light 3.4 world pixels across with a pale core, unlit by the world's
  light (it is a light); while it raises the fallen the staff is thrust out and the light flares
  to 5.6. The frame's pale head is the hood: from above a robed caster reads better than a
  skull, which every plain skeleton has.

**Where.** `dead_pass` hands a plain skeleton, one of the armoured and the necromancer to
`Renderer::figures` at the nearest view with the painting on - the necromancer's staff and light
too, which the frame draws only without it. Test: `painted_dead_are_left_to_the_window`.
Screenshots: `dead_parts.png`, `dead.png`.

### The dead's beasts

**The pictures.** Six, each the beast whole as the animals are (a giant's club its own), seen
from straight above, its front up the picture: a giant (hunched grey-green shoulders and back,
the bald head a little forward, the arms at its sides), its club (a rough log, the knotted end
up), a hound (a dog's skeleton running), one of the bloated dead (a swollen, blotched body, a
small pale head), and a crow with its wings spread and with them folded. Plans in
`tools/people_plans.py`, painted by `tools/paint_parts.py`, all good at the first seed: 60
generations; cells 36 to 41; 947 of the month's left.

**How they are drawn** (`figure::Beast`, kinds `HOUND`, `BLOATED`, `CROW`, `GIANT`; each over
its shadow, down and to the right, lit where it stands), to the frame's measures:
- **A giant**, 19 world pixels across its arms (the frame's 15 across the shoulders and its
  arms either side), its shadow further off. Its club (10 world pixels) is held in its right hand
  and goes as the frame's: back over the shoulder at rest, swung over in an arc out to the side
  to lie on the ground ahead as it strikes (`Beast::club`, how far it has come down).
- **A hound**, 8 world pixels nose to tail, lunging half a pixel as it bites.
- **One of the bloated dead**, 7 across, swaying a pixel from side to side and back as it
  lumbers, smoothly where the frame's steps.
- **A crow** flies 5 world pixels over its shadow (`config::CROW_LIFT`, `Beast::lift`), its
  wings spread and folded in turn as they beat; pecking, folded, a pixel over the ground.

**Where.** `dead_pass` hands them to `Renderer::beasts` at the nearest view with the painting on,
as the pens' animals and the carts are; further out, and with the painting off, the frame draws
them as before. Test: `painted_beasts_of_the_dead_are_left_to_the_window`. Screenshots:
`dead_beasts_parts.png`, `dead_beasts.png`.

## The animals (built 2026-12-06)

The owner, 2026-12-06: "sheeps and pigs in the game needs a better texture"; the answers:
painted like the people, and sheep, pigs and cattle (horses already had a finer sprite).

**The pictures.** Six, two of each, seen from straight above with the head up the picture: a
white sheep with a black face and a cream one with a tan face; a pink pig and a spotted one; a
red-brown cow with a white face and a black-and-white one. Plans in `tools/people_plans.py`,
painted by `tools/paint_parts.py` as the people's parts were ("a smooth painting with fine
detail, not pixel art" from the first); 260 generations for the six. `tools/people_atlas.py`
lays them into the free cells of `people.png` (cells 9 to 14); a part not given keeps its cell
from the atlas, so the people's nine stayed as they were.

**Where they are drawn.** The animals of a sheep farm's and a pig farm's pen (`horses_pass`)
and of a fenced pasture (`animals_pass`: cattle, sheep or pigs) go to `Renderer::beasts`
(`figure::Beast`: where, the heading, sheep, pig or cow, which picture) instead of the frame,
at the nearest zoom (`cam.zoom` 1: 1x and nearer) with the painting on. `Painted::people`
draws them first, so a villager among them is over them: each its picture turned to where its
wander takes it next (the same path the frame's pixels follow, a moment on), with a shadow
down and to the right, lit by the light where it stands. A sheep or a pig is about 5 world
pixels from nose to tail, a cow about 6.5 (`BEAST_SIDE`, the cell's side; a horse is 7 to 9).
Further out, and with the painting off, the frame draws them as before.

Screenshots in [painted-people/](painted-people/README.md): `animals.png`, `sheep.png`,
`pigs_cattle.png`, `animals_1x.png`.

**On the move** (the owner, 2026-12-06: "lets make pigs and sheep move, sheep can stay close
to eachother like a flock"; the answer: in the pens and in the pastures). `render/herd.rs`,
from the time alone as the horse farms' pairs (nothing kept, nothing saved), the same for the
frame's pixels and the painting's pictures:
- **A pig** walks from one spot of its fence to another every 9 seconds, at some 5 pixels a
  second, and stands rooting there, its head swinging.
- **A flock** walks together every 22 seconds, at some 4 pixels a second: each sheep at its
  own place on a spiral round the flock's middle, 2.7 pixels apart (`herd::SPACING`), so none
  stands on another, those further out a little behind. Stopped, each turns its own way to
  graze. The flock's middle is kept as far inside the fence as the flock reaches
  (`herd::flock_reach`), so all of it stays inside.
- Each turns to its new way over a second and a half; none jumps or turns at once
  (`herd`'s test). Cattle still go round a spot of their own.

**The horses** (the owner: "the horses also needs a rerender with the new system. we will
need this for all scenarios with horses"; the answer: every horse, those in a wagon's
shafts too, the wagons left pixel art; the carts painted the same evening:
`painted-carts-plan.md`). Two pictures, a bay and a chestnut with a white blaze
(`tools/people_plans.py`, 30 generations), in the atlas's cells 15 and 16 (its fifth row).
Every horse drawn goes through `render::steed`: at the mines' gins and pens, a horse farm's
pairs, a farm's spare horses, a logistics center's rail, a mason's, a fire brigade's and a
mine's horse carts at home, horses led to where they are kept, a settler's horse, a hauler's
horse cart on the road and parked at home, and the carts passing through. At the nearest view
with the painting on it is the painting's (`figure::Beast`, kind `HORSE`, `scale` its length
over a pen horse's 7 pixels: 9 in a cart's shafts), else the frame's. Screenshots:
`pens_moving.png`, `horses.png`, `horse_sizes.png`.

## Sources (looked up 2026-12-05)

- PixelLab's API: https://api.pixellab.ai/v2/openapi.json and https://api.pixellab.ai/mcp/docs
  (characters in 4 or 8 directions, views side / low top-down / high top-down, the animation
  templates, the equipment and outfit endpoints, their costs in generations).
- Factorio's rendered player: https://factorio.com/blog/post/fff-218 and its
  `character-animations.lua` (github.com/wube/factorio-data).
- CC0 models: https://kaylousberg.itch.io/kaykit-character-animations,
  https://kaylousberg.itch.io/kaykit-skeletons,
  https://opengameart.org/content/lowpoly-animated-farm-animal-pack.
- Spine's advice on directions: https://esotericsoftware.com/forum/d/24092-best-practices-of-rigging-8-directional-character-in-spine-2d.
- Not found: how They Are Billions makes its units, or their size on screen.
