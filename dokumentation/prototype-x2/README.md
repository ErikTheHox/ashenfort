# Twice the scale: villagers, homes, town hall, farm, warehouse, tavern, workshops, mines

Screenshots from branch `scale-x2` (2026-11-16), taken with the headless scenarios
(`--scenario gallery`, `--scenario look`). "Before" is `main` at `39073bf`.
What changed and why is in [roadmap.md](../roadmap.md) (*Size of things*).

At the new scale so far:
- the grown villagers
- the homes
- the town hall, farm, warehouse and tavern
- the workshops (mill, bakery, smithy, brewery)
- the mines

Still at the old scale: woodcutter, forager, market, dock, stable, fire pit, well, guard post, bridge, and the trees, animals, roads and map generator.

## Every pose of a grown villager

A row for each facing: south, east, north, west. The columns, left to right:

- standing
- walking, two frames
- carrying a load
- axe chop, four frames: wind-up, overhead, strike, hold
- hammer, two frames
- sword slash, five frames: right side to left side

![Every pose, close up](poses.png)

## The homes, with the villagers to scale

A house facing south and one turned, then a town house.

- **Roofs:** wood shingle in staggered rows (left), thatch in streaks down the slope (middle), clay tile in ribs (the town house). Weathered patches show on the faces turned from the light, and soot round the chimney.
- **Roof windows:** two on a house, four on a town house.
- **Yard:** a dark bench on every porch, a rain barrel at about half the homes, and a washing line with laundry across the far end of most gardens.

![Homes and poses](homes_and_poses.png)

At night the roof windows glow, as the doors do:

![Homes at night](homes_night.png)

## Town hall, farm, warehouse, tavern

Facing south and turned (there is only one town hall).

- **Town hall:** a tiled cross within walls of coursed stone, a banner over the crossing, a chimney, windows along the hall, and benches by the door.
- **Farm:** a planked barn, and the silo with its golden cap. Hay bales stand in front.
- **Warehouse:** planks in bays between beams, with crates and barrels by the door.
- **Tavern:** thatch, two chimneys, a row of windows and the red sign, with the storehouse and stable behind and tables with benches in front.

![Town hall, farm, warehouse, tavern](big.png)

At night the windows and doors glow, and the town hall and tavern light the ground in front:

![The same at night](big_night.png)

## Workshops

- **Mill:** a red tiled cap. Its windmill sails have a row of cloth.
- **Bakery:** a stone oven with its fire, and firewood beside it.
- **Smithy:** a soot-banded roof, a stone forge, an anvil and a trough.
- **Brewery:** copper vats, and barrels in front.

![Workshops](workshops.png)

![Workshops at night](workshops_night.png)

## Mines

Stone, coal and iron, each on its ore. Each has a stone shaft house round the shaft, the headframe's spoked wheel, a tool shed, and an ore cart and pit props in front. The yard fills slot by slot: one slot is full in the top row and two in the bottom.

![Mines](mines.png)

## The buildings still at the old scale

Before: every building at the old scale. After: only those not yet doubled, since the doubled ones have their own sections above.

| Before | After |
|---|---|
| ![](gallery_before.png) | ![](gallery_after.png) |

## The village, spring noon and night

| Before | After |
|---|---|
| ![](village_noon_before.png) | ![](village_noon_after.png) |
| ![](village_night_before.png) | ![](village_night_after.png) |

## What to look at

- **Villager size (4×3):**
  - The sword slash reads clearly.
  - The axe chop reads, mostly in the strike frame.
  - The two walking frames are mirror images: one hand forward and the other back, then the other way round.
- **Job colour:** seen from above, the head covers the middle of the shoulders. A villager's job colour now shows on 2 of the figure's 8 pixels, against 2 of 4 on the old 2×2 villager.
- **Houses (21×21):** hip lines, roof textures, roof windows, a 3×3 chimney, the porch with a bench in front, and the woodbox, kitchen garden and washing line behind.
- **Not done yet:** woodcutter, forager, market, dock, stable, fire pit, well, guard post and bridge, and the trees, animals, roads and map generator, at the new scale.
