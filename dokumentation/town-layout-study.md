# The owner's town, studied (2026-12-01)

The owner: "analyze my current save, check how buildings where placed, what was close to each
other, how close where the building, check paths how large are the dirt roads. we would like
to make towns more like this when auto building. think what learnings you can find on the save
and implement what you can do."

His save (a valley, day 34, 340 people): 229 buildings, walls and moats left out - **every one
placed by him** (none marked by the villagers, `Building::founded`). Set beside it, a town the
villagers built alone on another map in the same 34 days (the `settle` scenario, 4,096 px,
seed 3: 213 people, 179 buildings). Pictures in [town-layout/](town-layout/README.md).

## How it was measured

A throwaway test read each save: every building's footprint laid on a grid, a spread out from
each footprint to find where two meet - the **gap** between two buildings, wall to wall, not
middle to middle; the dirt roads as the ground worn to `WEAR_DIRT` (80) and on, old roads and
stone roads, outside the buildings, and their **width** at their middle line (twice the
distance to the road's edge there); houses' turn; what stands nearest what.

## What the two towns are like

| | The owner's | The villagers' (before) |
|---|---|---|
| A home's nearest building: gap, median (90%) | 2 px (11) | 2 px (17) |
| A workshop's | 2 px (14) | 4 px (19) |
| A store's (warehouse, yard, armory, hauler) | **2 px (22)** | **13 px (none within 80 px for 3 of 19)** |
| A gatherer's (lodge, mine, dock, clay pit) | **11 px (19)** | **29 px (74)** |
| A common's (well, fire pit, market, tavern) | **3 px (5)** | **14 px (54)** |
| Close pairs of homes turned alike | **40 of 86** | **67 of 73** |
| Dirt road width at its middle, median (90%) | 5 px (15) | 5 px (19) |
| Built over within 150 / 300 px of the hall | **34% / 16%** | **20% / 12%** |
| A home to the nearest store, median | 79 px | 91 px |
| A workshop to the nearest store, median | 68 px | 80 px |

What the picture adds (`owners_town.png` against `villagers_before.png`):

- **Hamlets at the ends of the roads.** Out on each road the owner put a little knot: a house
  or two, a store, and the foragers and hunters round it. The villagers' lodges stood alone in
  the woods, their stores alone in the fields.
- **Stores against what they serve.** His yards and barns touch the workshops, mines and lodges
  they serve; at the hall they touch the hall.
- **Houses along the roads, not in one grid.** His houses stand in pairs and short rows on
  either side of the main roads, each turned to its road - the roads run several ways, so the
  houses do. The villagers' blocks lie in one grid, all turned alike, in one corner of the hall.
- **A full middle.** His hall stands among houses and stores; the villagers' stood on the edge
  of a trodden square.
- **Animal farms in rows.** His henhouses and pig farms stand in lines along the roads.
- **The same roads.** Dirt road was as wide in both - the paths are walked, not laid, and the
  walking is the same.

## Built (`settle.rs`; gameplay.md, *Built tight*)

1. **A store stands against what it serves.** A barn or storage yard the villagers found for
   far workplaces (`found_warehouse`) is set in against the building nearest it (`snug`), as
   every other town building is since 2026-11-23; a storage yard placed any other way too (it
   was left loose till now). A spot with nothing near enough to stand against counts
   `STORE_ALONE` less, so a store goes out on its own only where no spot looked at had a
   neighbour.
2. **Lodges in hamlets.** A woodcutter's, forager's, hunter's or charcoal burner's lodge, with
   another trade out there (a lodge, a mine, a store) within `HAMLET_REACH` (90 px) of a spot,
   counts that spot `HAMLET_WORTH` (a quarter of its ring wooded) better and is set in against
   its neighbour - never nearer a home than `LODGE_FROM_HOMES`, as before.

The villagers' town again, the same map and days (`villagers_after.png`):

| | Before | After | The owner's |
|---|---|---|---|
| A store's gap, median (75%) | 13 px (53) | **7 px (18)** | 2 px (13) |
| Stores with nothing within 80 px | 3 of 19 | **1 of 22** | 0 |
| A gatherer's gap, median | 29 px | **7 px** | 11 px |
| Pairs of gatherers within 16 px | 0 | **3** | 10 |
| A workshop to the nearest store, median | 80 px | **65 px** | 68 px |

Each a single run - how a town grows is chance (`tests/blocks.rs`) - but every figure moved
the owner's way, and the picture shows the hamlets: a store, its lodges and a house or two at
the ends of the roads.

## Not built: for the owner to say

- **Houses turned to their road.** The blocks of 2026-11-23 (rows of six back to back, streets
  door to door) are the owner's own rules, and the blocks test holds them; his own houses
  stand rather in pairs and short rows along the roads, turned every way the roads run. Building
  rows along the most walked path, turned to it, would follow his town more closely.
- **A full middle.** The ground the villagers walk most is kept clear (`free_ground`: worn ground
  is a path), so round the hall a trodden square stays empty. He builds up to the hall.
- **Commons among the homes.** Wells, fire pits and markets are left loose (wells and fire pits
  want room round them); his stand 3 px from the next building.
- **Animal farms in rows** along the roads, as his henhouses and pig farms stand.
