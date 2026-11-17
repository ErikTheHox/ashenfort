# Twice the scale: villagers, buildings, roads and bridges

Screenshots from branch `scale-x2` (2026-11-16), taken with the headless scenarios
(`--scenario gallery`, `--scenario look`). "Before" is `main` at `39073bf`.
What changed and why is in [roadmap.md](../roadmap.md) (*Size of things*).

At the new scale: the grown villagers, every building, and roads and bridges.

- **Roads** wear in about ten pixels wide: a 2×2 footstep, and walkers straying up to three pixels.
- **Walking speed** is doubled to 1.4 px a tick, so walks across the doubled town take as long as before.
- **Bridges:** old roads are six pixels across, old bridges thirteen wide, and the player's bridge seventeen.

Still at the old scale: trees, animals and the map generator. The map stays 16384 across, so it plays like a map half that size.


## War: levies, orders and the war panel (2026-11-17)

- **War stable** (`war_stable.png`): ten raiders at drill on their horses in the fenced riding ground behind the stable, two rows of six places, the hay rack at the back.
- **Goods carried** (`carry.png`): a warehouse going up in a wood, the trees felled for its site stacked by its door for its builders; a fire pit lit from logs carried to it. Nothing is taken from the hall at a distance any more.
- **Drain mill** (`drain_ditches.png`, `drain_half.png`, `drain_done.png`): a drain mill on a river bank at a marsh - its six ditches dug out through the marsh; half a year on, the far marsh dry and only the half-circle round the mill left; done, lush grass with the ditches left as streams, and the mill a windmill.
- **War map** (`map_default.png`, `map_war.png`, `map_war_winter.png`, `map_war_night.png`): the same view zoomed out, plain and as the war map - garrisons as blue squares, the soldiers at their rally point blue, a raid party coming from the east red - in autumn, in winter snow and at night.
- **War stats** (`war_panel.png`): the next raid's day and side, what is on the map, and the totals so far, at the top of the war panel.
- **Moat** (`moat.png`): dug along a wall at one click, on its outside, with a gap before the gate.
- **Flip** (`flip.png`): a horse farm, a brewery and a war stable, each placed plain (left) and flipped with R/F (right). The war stable is the same flipped, so R/F turn it instead.
- **Curved wall** (`wall_curve.png`): a length bent by dragging the click that ends it, laid in pieces along the curve.
- **Wall going up** (`wall_site.png`): a length marked out, a trench dug along its line - no frame round each piece any more.
- **Gate** (`gate_open.png`): an open passage of trodden earth through the palisade between two posts, the leaves swung back, the way worn in on both sides.
- **Rally point** (`war_rally.png`): spearmen and bowmen standing in formation at their rally flag, by day. The field camp they pitched the night before is behind them.
- **Field camp** (`war_camp.png`): the same by night, three tents with a fire lighting the line. Carts keep the camp supplied with food and water.
- **War panel** (`war_panel.png`): soldiers in total, and those who can be spared. Below that, the spawn point, then each garrison with its soldiers raised of the levy. Clickable parts: -5, +5, whether working folk may be taken, the mode (hold, close, world), the rally point, and call in.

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

## Small buildings

Market, stable, well, guard post and storage yard, facing south and turned, and a fishing dock with its pier out over a pond.

- **Market:** striped stalls with stock behind them. The extra stalls round it grow as it fills.
- **Stable:** the paddock behind it, and a trough and hay in front.
- **Well:** coursed stone round the water, with the windlass beam across it.
- **Guard post:** a crenellated stone tower with its banner.
- **Dock:** a planked pier, with barrels for the catch.

![Small buildings](small.png)

![Small buildings at night](small_night.png)

## House, fire pit, woodcutter, forager at four angles

Before: the old gallery, every building at the old scale. After: the house, the fire pit (with logs round it to sit on), the woodcutter (cabin, stone tower, split logs) and the forager (thatched hut, hide tent, drying rack). The other buildings have their own sections above.

| Before | After |
|---|---|
| ![](gallery_before.png) | ![](gallery_after.png) |

## The village, spring noon and night

| Before | After |
|---|---|
| ![](village_noon_before.png) | ![](village_noon_after.png) |
| ![](village_night_before.png) | ![](village_night_after.png) |

In summer, with the roads worn in:

| Before | After |
|---|---|
| ![](village_summer_before.png) | ![](village_summer_after.png) |

## Economy, phase 1 (2026-11-16)

Since this phase the village pictures above also show:
- **The settlers' own start:** two houses, a fire pit and a woodcutter's, marked beside the hall on the first day.
- **Rows of up to six houses.**

Not visible in these scenes:
- **Fishing:** docks fish within 200 px of the pier's tip, and their boats go out to that water. The `boats_fish_far_out` test checks it.
- **Foragers:** they gather more, and a basket shows in their hands.

## Economy, phase 2: farms side by side (2026-11-16)

Three farms built next to each other: wheat, potatoes and hemp. Each sows only the ground nearer its own barn than any other. The middle one, hemmed in, reaches out in a long strip to get its full field. Each still sows the whole 3,000 pixels.

| End of sowing | Summer, part reaped |
|---|---|
| ![](farms_sown.png) | ![](farms_summer.png) |

Also in this phase:
- **Off-season clearing:** a farm short of land clears forest on it in autumn and winter.
- **Helpers released:** extra hands are let go once sowing or reaping is done.
- **Crop choice:** a farm chooses its crop once a year. This removed the tick spikes: the 99th percentile fell from 64.7 to 11.9 ms.

## Economy, phase 3: loose stones and the storage yard (2026-11-16)

- **Storage yard:** a fenced yard of trodden earth at the right of the small-buildings picture above (key `5`). It holds wood, stone, coal and iron, drawn as piles in four bays, each as high as the village's stock of it is full. Villagers found one beside a woodcutter or mine that is far from any store.
- **Loose stones:** they lie on rock, gravel and poor ground. Villagers with nothing better to do pick them up, and once gathered they're gone for good. In the village pictures the stones near the town have mostly been gathered by spring.

## Economy, phase 4: every store holds its own goods (2026-11-16)

- **Own goods:** the town hall, warehouses and storage yards each hold their own goods. The village's figures are the sum.
- **Where people go:** they hand in what they gather at the nearest store with room for it, eat at the nearest store that has food, and fetch sacks and fuel where there are some.
- **Evening out:** idle villagers move goods from a store that is nearly full to one with room, and bring food to a store that has run low.
- **What you can see:** a storage yard's piles show its own stock (the small-buildings picture above), and pointing at a store shows what it holds.

## Houses, a villagers' market, tight workshops (2026-11-16)

- **Houses** (`market_loose.png`): 19 px instead of 21, in four shapes on the same plot. Some have a hipped roof, some the same with crates behind, some are L-shaped with a woodshed in the corner, and some are gabled with a woodshed lean-to. Some are mirrored.
- **Villagers' market** (same picture): one stall, with the others set out on open ground about it, each turned square to the nearest house.
- **Self-built village** (`village_settled_after.png`): the market at the top, workshops placed tight against their neighbours, and mixed house shapes.

## Tavern (2026-11-16)

- **Tavern** (`big.png`, right): a smaller inn with a drinking yard in front, two rows of tables and an aisle to the door.
- **Hitching yard:** behind the inn, between the storehouse and the stable, a rail where travellers' horses are tied for the night. Hay is set out for them only when the stores can supply it.

## Rivers, lakes and marsh (2026-11-16)

- **Map 2 at 1:8** (`map_rivers_lakes.png`): lakes lie apart from the rivers and are larger. A river runs through only its own pools, one way in and one way out.
- **Marsh** lies along the riverbanks, with half as many trees as before.

## Woodcutter, dock and fishing boats (2026-11-16)

- **Woodcutter** (`top_after.png`, third column): the round tower is gone. In its place is the cutting line, logs laid end to end between poles. A woodpile stands behind the cabin and a round chopping block before it.
- **Dock** (`small.png`, by the pond): the pier is half as long, with a deck of planks between the hut and the water. Two boats lie moored either side of the pier. Barrels stand along the hut's side and crates of gear by the door.
- **Fishing boats** row out from their mooring to the water being fished and back, instead of appearing out there.

## Old roads: four, with few and short bridges (2026-11-16)

- **Longest bridge** (`old_road_bridge.png`): the longest old bridge on map 1 now crosses where a river narrows into the lake. The roads go round the lake itself.
- **Fewer roads:** four old roads, one from each side of the map, instead of six.
- **Fewer bridges:** on two maps, 14 bridges over 732 px of water, where there were 63 over 5,177 px.

## Economy, phase 7b: carts and the logistics center (2026-11-16)

- **Horse cart** (`carts_on_the_way.png`): a logistics hauler bringing wood from the yard by the woodcutter, at the right edge. The driver leads, then the horse, then the wagon with its load. A hand cart is a small box on two wheels behind its hauler.
- **Logistics center** (`carts_on_the_way.png` bottom, `small.png` right): a cart shed with a stable behind it. The spare horses stand tied at the hitching rail, noses in the hay.
- **Loads:** a hand cart carries three loads and a horse cart six, faster. Each horse cart in use needs a spare horse that was fed that day.

## Life, part 4: the market and going home together (2026-11-16)

- **Winter dusk** (`village_winter_dusk_after.png`): the village after all four parts. Fires have benches, workplaces with nobody in them are dark, and people stand talking in the firelight.
- **Market:** haulers now stock it like any other load, and only while someone minds a stall.
- **Going home:** the people of one fire leave in three bands, so the dark ways are walked in company.

## Life, part 3: watching and moments (2026-11-16)

- **Watching** (`life_moment_watching.png`): a house frame going up, builders at its door, and a villager standing off to the side turned to the work.
- **Finished** (`life_moment_finished.png`): the same house a moment after the last plank. A flag flies from the roof, and the people round the fire next door have turned to it with hearts and exclamation marks over their heads.

## Life, part 2: places to be (2026-11-16)

- **Tavern** (`life_tavern_lanterns.png`, right): four lanterns along the front light the tables, where people sit of an evening.
- **Lamps:** in the same picture the farm and the warehouse are dark, because nobody is at work there. Only the town hall, the tavern, ovens, forges and burning fire pits are always lit.
- **Fire pits** (`village_spring_dusk_after.png`): each has four benches round the fire; people sit on them facing it.
- **Breaks:** mills, bakeries, smithies, breweries, carpenters' and mines have a bench by the door, where workers sit down now and then.

## Life, part 1: bubbles, talk and rhythm (2026-11-16)

- **Talk** (`life_talk_winter_dusk.png`): by the town hall door three villagers have stopped to talk. The bubbles over them show a farmer's sheaf and two hearts.
- **Bubbles** are 7x7, drawn over the night's darkness so they stay readable. At most twelve show at once, and none when zoomed out.
- **Own hours:** the houses light up and go dark one by one, because each villager keeps slightly different hours.

## Settlers in groups, wagons and camps (2026-11-16)

- **On the road** (`settlers_wagon.png`): ten settlers walking in by day. The last of them drives a horse-drawn wagon under canvas; the others walk ahead.
- **Camp** (`settlers_camp.png`): a group caught far from the village at bedtime. Five tents for ten people, round a fire that lights the ground. They walk on in the morning.
- **Town hall panel** (`store_panel_hall.png`): the hall now shows `A-KEEP` for goods that are only made near it, instead of `A-EMPTY`.

## Economy, phase 7a: what stores gather and send away (2026-11-16)

- **Store panel** (`store_panel_hall.png`, `store_panel_yard.png`): click a store to open it. Each good shows what the store holds, its room, and its setting. Green gathers the good, orange sends it away, grey keeps it.
- **Settings:** `A-` marks a setting the store worked out itself from what stands around it. Click a line to set it yourself: pull, empty, keep, back to auto.
- **Hover note** (`store_hover.png`): pointing at a store lists what it gathers and sends away.
- **Haulers:** the settings give them their loads, toward the people and workshops that use the goods.

## Economy, phase 6: the carpenter (2026-11-16)

- **Carpenter** (the rightmost building in the workshops picture): a planked workshop with an open lean-to (a sawhorse with a log across it). Barrels and a cart's frame stand by the door, with boards stacked at the end.
- **What it makes:** barrels, carts or horse carts, whichever the village is furthest short of.
- **Barrels:** the brewery fills one with every batch. They give a store more room for food and ale, and keep fish and meat from spoiling.
- **Self-built village:** `village_settled_after.png` shows a village that built itself. At about 230 people it had founded a carpenter's, which had made about 220 barrels and 10 carts.

## Economy, phase 5: hay and horses (2026-11-16)

- **Horse gins:** each mine has one past its shed, a fenced ring round a pole. Two horses walk it while the miners work, which you can see in the top row of the mines picture. Otherwise they rest in the pen beside it, by the hay and a trough.
- **Horse farm:** it has a fenced pen behind it. Its spare horses go about the pen in pairs between the grass and the hay bales (the small-buildings picture).
- **Feed:** horses eat hay, or grain if there's none. A farm mows its grass for hay in summer while there are horses to feed, and wheat leaves straw.

## What to look at

- **Villager size (4×3):**
  - The sword slash reads clearly.
  - The axe chop reads, mostly in the strike frame.
  - The two walking frames are mirror images: one hand forward and the other back, then the other way round.
- **Job colour:** seen from above, the head covers the middle of the shoulders. A villager's job colour now shows on 2 of the figure's 8 pixels, against 2 of 4 on the old 2×2 villager.
- **Houses (21×21):** hip lines, roof textures, roof windows, a 3×3 chimney, the porch with a bench in front, and the woodbox, kitchen garden and washing line behind.
- **Not done yet:** trees, animals and the map generator, at the new scale.
- **Light at night:** fire pits, doors and lit homes cast pools twice as wide, in the same proportion to the buildings as before.
