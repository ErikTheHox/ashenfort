# Yard edges, the woodwright's floor, the barn's and forester's roofs

**Status: being worked on (2026-12-06).**

The owner, 2026-12-06:

- "Large yard and yard needs new texture for there edges, can just be plans place on the dirt
  marking of the yard area. woodwrights out door area needs retexturing as well, have a "såg
  bock" on the outside that was a swedish word for it. and a box in on corner and ad some wood
  across the edges like in the "air""
- "The barns "chingles" they look bad redoe them, it looks now with the beams that it is a
  indor area we are watching, make it more like the foresters roof"
- "the foresters long roof or the small building give it also chingles have the roof nock
  along the long part"

Asked, and answered: the edge wood a raised rail on posts; the carpenter, which shares the
woodwright's plan, changed as well; the roofs in the plan and the painting both; the yards'
planks all round.

## What there is

- **The yards** (`Kind::Yard`, `Kind::StorageYard`): trodden earth (`M_YARD`) inside a one-pixel
  low rail (`M_RAIL`), open at the gate in front (`Building::material`, the outline). Painted
  (F3), the earth is painted and the rail stays a thin tan line of pixel art.
- **The carpenter's and woodwright's work floor** (`CARPENTER`, part 2): a log on a sawhorse at
  the back, a bench, a cart's frame; a flat rail on its outer sides (`M_FRAME`, the railed work
  yards). Pixel art in both views.
- **The barn** (`Kind::Warehouse`): a plank roof (`gable_u(3)`) with a ridge band every 8 px
  across it, which its painting (`assets/painted/buildings/barn.png`) turned into a grid of
  beams.
- **The forester** (`Kind::Woodcutter`): a shingled cabin, and beside it the cutting line, logs
  along a row of poles (part 1), painted as a stack of logs (`forester.png`).

## To do

1. The yards: a border of planks laid flat, two pixels wide, all round (a new floor material,
   `M_PLANK` and its joint): walked over as the rail was, no shadow of its own.
2. The work floor (carpenter and woodwright): a raised rail on posts along its outer sides,
   with its shadow; a sawhorse (sågbock) with a log on it; a box in one corner. The workers'
   spots (`CARPENTER_SPOTS`) kept where they saw and hammer.
3. The barn: one shingled gable along its length, like the forester's cabin, no cross bands;
   repainted.
4. The forester's cutting line: a shingled roof, its ridge along its length; repainted.
5. Look at each, plain and painted (selftest under Xvfb); docs (`gameplay.md`'s building table,
   `painted-plan.md`, `ASSETS.md`); a test only where there is a rule to keep (the planks walked
   over).
