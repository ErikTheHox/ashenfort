# Yard edges, the woodwright's floor, the barn's and forester's roofs

**Status: built (2026-12-06).**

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

## Built

1. **The yards**: a border of planks laid flat, two pixels deep, all round, the gate too
   (`M_PLANK`: two shades of board, one per board at random, and a dark joint every fifth
   pixel; `Building::yard_plank`). They are `world::floor` - walked over as the earth is - and
   lie flat: they take shadows and cast none. Painted, they are the frame's, over the painted
   earth.
2. **The work floor** (carpenter and woodwright, one plan): its rail on its outer sides stands
   on a post every fourth pixel from the far corner (`M_STAKE`), casting its shadow on the
   floor; at the back a log on the sawhorse, its cut ends pale, each trestle a bar across under
   it; a box in the corner between the workshop and the store, its lid in two boards; the bench;
   the cart's frame open. The work spots are where they were (`work_yard_spots_and_legs_are_open`
   passes). Square to the world, set on a pixel's corner, a floor's pixels lie half way between
   whole `pu`, `pv` and round past 0; on a pixel's middle, on them: the things read on both
   grids, the box laid by where they lie, three by three either way. Turned, the small things
   blur, as every work floor's do.
3. **The barn**: one shingled gable along its length (`gable_u(1)`, the forester's cabin's);
   repainted - the first try's lit slope came back pale grey, the second, asked for "warm dark
   brown ... both slopes the same tone", matches the forester.
4. **The forester's cutting line**: a shingled roof, its ridge along it (`gable_v(1)`); repainted
   with the old picture's cabin in the plan and laid back over the result, so the cabin is as it
   was and the new roof matches it.
5. The tools are in the repository now (`painted-plan.md`, *Making a picture*):
   `tests/painted_plans.rs` (run by hand) and `tools/paint_building.py`. 75 PixelLab
   generations (three edits).
6. A save's yards, work floors, barns and foresters standing are drawn anew as it is loaded
   (`save.rs`, `restamp`), as a save keeps the pixels it was made with; but one charred by
   fire, which keeps its ash.
7. Test `a_yards_edge_is_planks_walked_over` (`tests/sim.rs`): every pixel of a yard, large or
   small, square or turned, is floor, its outer pixels planks; it fails with the planks left
   out of `world::floor`.
