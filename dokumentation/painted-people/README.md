# The painted people (prototype)

The villagers and the plain skeletons drawn from painted parts at the nearest view, with the
painting on (2026-12-05, the owner's choice: `../npc-fidelity-plan.md`, *The prototype*).
Magnified (8 screen pixels to a world pixel), from the window under Xvfb.

- `parts.png` - the nine parts: above, each plan as `tools/people_plans.py` draws it; below,
  as PixelLab's edit by text painted it (`tools/paint_parts.py`). A villager's body, head, hand,
  axe and log bundle; a skeleton's shoulders, skull, hand and rusted blade.
- `woodcutters.png` - woodcutters at a tree, three times enlarged: left, the frame's pixel
  figures; right, the painted ones, each turned to the trunk with the axe in the right hand.
  (Two runs of the test town: the camera went to the first woodcutter at a tree, not the same
  one each time.)
- `skeletons.png` - six skeletons by the town hall, twice enlarged: above, the pixel figures;
  below, the painted ones, each turned to where it walks.
- `town_hall.png` - the whole window round the town hall, as `skeletons.png` was taken: the six
  painted skeletons left of the hall's door, among the frame's pixel art.

The animals (2026-12-06, `../npc-fidelity-plan.md`, *The animals*):

- `animals.png` - the six pictures: above, the plans (`tools/people_plans.py`); below, as
  PixelLab painted them. Two sheep, two pigs, two cows.
- `sheep.png` - a sheep farm's pen of 14, magnified: left, the frame's pixel sheep; right, the
  painted ones, each turned the way it wanders.
- `pigs_cattle.png` - above, a pig farm's pen of 12; below, a pasture's cattle (set on a test
  farm's field by the patch, so on rock); left pixel art, right painted.
- `animals_1x.png` - the two pens at 1x (a screen pixel to a world pixel), four times enlarged.
- `pens_moving.png` - a sheep farm's 16, a pig farm's 12 and a horse farm's 6 at 1x, five times
  enlarged; above the frame's, below the painting's (2026-12-06): the sheep a flock
  (`render/herd.rs`), the horses painted.
- `horses.png` - the two horses' plans (above) and as PixelLab painted them (below), on grass.
- `horse_sizes.png` - the two drawn as in the game, turned: 7 pixels long (a pen's), 9 (a
  cart's), and both magnified; a cow at the end.

- `carts.png` - the five carts and the load heap: above, each plan (`tools/people_plans.py`);
  below, as PixelLab painted it (2026-12-06): a horse cart, the settlers' covered wagon, the
  fire wagon, a hand cart, the water cart, the heap a load's colour tints.
- `carts_window.png` - carts on a test town, magnified: above, the frame's; below, the
  painting's. Top row, horse carts with logs, with stone (a grey heap), the covered wagon and the
  fire wagon; bottom row, hand carts with logs, food, coal and the water cart. (A patch put eight
  haulers there, on the hall's roof among other places, and made a far house a fire brigade.)

The soldiers (2026-12-07, `../npc-fidelity-plan.md`, *The soldiers*):

- `soldier_parts.png` - the ten parts: above, each plan (`tools/people_plans.py`); below, as
  PixelLab painted it. An iron cap, a hood, a steel sword, the red shield, the shield of planks,
  a bow (the first painting, its stave too thin; the one in the game is thicker), a spear, a
  staff, mail, leather.
- `soldiers.png` - three rows of six by a test town's hall, at the nearest view (4 screen
  pixels to a world pixel), twice enlarged; above the frame's, below the painting's. Top,
  swordsmen; middle, bowmen; bottom, militia; in each row the first three standing (cloth,
  leather, mail), the last three fighting. Under them the dead in a row (the plain skeletons
  painted, the rest still pixel art).

The armoured dead and the necromancer (2026-12-07, `../npc-fidelity-plan.md`, *The dead*):

- `dead_parts.png` - the three parts: above, each plan; below, as PixelLab painted it. A rusted
  helm, rusted plate over the bones, a ragged robe of pale wool (tinted purple in the game).
- `dead.png` - a row of the dead at the nearest view, four times enlarged; above the frame's,
  below the painting's. From the left two plain skeletons (beside the hand carts), two of the
  armoured (the second striking), the necromancer (its light at the staff's head), the hound
  and the bloated dead (still pixel art).

The dead's beasts (2026-12-07, `../npc-fidelity-plan.md`, *The dead's beasts*):

- `dead_beasts_parts.png` - the six pictures: above, each plan; below, as PixelLab painted it. A
  giant, its club, a hound, one of the bloated dead, a crow with its wings spread and folded.
- `dead_beasts.png` - a row of them at the nearest view, twice enlarged; above the frame's, below
  the painting's. From the left two hounds (beside the hand carts), one of the bloated dead, a
  crow flying (its shadow on the ground under it) and one pecking, a giant with its club at rest
  over its shoulder and one half through its blow (the club out to its side).

The villagers' tools and loads (2026-12-07, `../npc-fidelity-plan.md`, *Tools and loads*):

- `tools_and_loads_parts.png` - the seventeen pictures: above, each plan; below, as PixelLab
  painted it. A pick, a hammer, a scythe, a saw, a stirring paddle, a fleshing knife, a knife, a
  peel, a pitchfork; a sack, a basket, meat, fish, a rolled hide, stone, a bucket, a bundle.
- `tools_and_loads.png` - villagers at the nearest view, four times enlarged, the painting's.
  The first two rows facing up the picture at their work: a miner with the pick, a woodcutter
  with the axe, then the hammer, the scythe, the saw; the paddle, the fleshing knife, the knife,
  the peel, the pitchfork. The last two facing down with their loads: logs, a basket, meat, fish,
  a rolled hide, stone; a bucket, a bundle, a smith's bar, a sack of another good, a sack of coal.
  (Stood there by a patch, not kept, as the soldiers were.)

The boats and the animals about the houses (2026-12-07, `../npc-fidelity-plan.md`, *Boats and
the animals about the houses*):

- `boats_and_animals_parts.png` - the seven pictures: above, each plan; below, as PixelLab
  painted it. A rowing boat empty and with its fisher, one upturned, the nets on their poles, a
  hen, a dog standing and one lying curled.
- `boats.png` - a fishery on a pond at the nearest view, twice enlarged (the headless `docks`
  scenario's pond and dock, set up in the window by a patch, not kept). From the left: in summer
  the frame's (its moored boats under the deck, their ends showing) and the painting's (the two
  boats moored bow out off the deck, the nets before the hut); in winter at midday the frame's
  and the painting's (the boats upturned on the shore below the hut).
- `goods_parts.png` - the goods' six new pictures (2026-12-07, `../npc-fidelity-plan.md`,
  *Goods*): above, each plan; below, as PixelLab painted it. An open crate, a closed one, a loose
  heap, a barrel, loaves, iron bars.
- `goods.png` - above, a storage yard of the test town at the nearest view, four times
  enlarged, the frame's beside the painting's (its crates open, the goods' colour in them);
  below, a bakery, twice enlarged, its piles full (a patch, not kept, filled every workshop's
  piles): the painting's loaves on the cooling rack and flour sacks by the oven, beside the
  frame's coloured pixels.
- `yard_things_parts.png` - the things by the doors' 11 new pictures (2026-12-07,
  `../npc-fidelity-plan.md`, *Yard things*): above, each plan; below, as PixelLab painted it. A
  bench, a washing line, a hay bale, a trough, a woodpile, a chopping block, a hive, an alehouse's
  table, a log seat, a smoking rack, an anvil.
- `yard_things.png` - the test towns at the nearest view (four screen pixels a world pixel), each
  pair the frame's pixels beside the painting's, twice enlarged. Left: a woodcutter's woodpile and
  its chopping block; an alehouse's tables; a cottage's barrel, its crates behind it and its
  washing line; a smithy's anvil. Right: a fire pit's seats (two whole; one on its door's side
  stays pixels); a farm's hay bales, its water barrel and a barrel; a hunter's smoking rack, its
  embers the frame's; a forager's basket (the other, cut by the door's cell, pixels).
- `house_animals.png` - a house of the test town at the nearest view, three times enlarged, the
  frame's beside the painting's: its dog lying curled on the porch, brown hens before the house,
  crows wheeling over one fallen there (a patch, not kept, laid a body by the camera) - their
  shadows on the ground, the birds 12 pixels above them.

Made with the selftest on a test town (`--selftest FILE --town 40 --painted`) and a patch,
not kept, that put the camera on a woodcutter or set six skeletons by the hall (the soldiers': a
garrison and the hall each raised a company at once, the eighteen stood in rows, the game
paused); the animals'
on a town of 2 houses (`--town 2 --size 3072 --seed 3`), the patch placing a sheep farm and a
pig farm with full pens and a farm whose field was made a fenced pasture of 8 cattle.
