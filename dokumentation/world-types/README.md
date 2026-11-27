# Generated maps

Screenshots of the world generator since the valley was dropped (2026-11-18). How it works:
[architecture.md](../architecture.md) (*The land's height*, *Mountain ranges*, *Map kinds*); the
rules: [gameplay.md](../gameplay.md) (*Kinds of map*, *Mountains*, *The fjord coast*, *The
land*); the plan and research: [world-generation-plan.md](../world-generation-plan.md) (*Second
round*).

The atlases are written by `final-defense --headless --scenario map --map KIND --seed 1 --out DIR`
(`map_atlas.png`): a pixel for each 16 px square of the 16384 map, its ground coloured
(mountain light grey, rock grey-brown, water blue, old roads orange), darker
under trees and lighter the higher the land.

## The layouts (2026-11-23)

How the mountains stand round the map (`--layout`; *Map layouts* in gameplay.md), on 8192 maps.

**Valley** (seed 1): a range along the north and one along the south; the one old road in
from the west, the dead from the east.

![Valley](layout_valley.png)

**Passes** (seed 5): ranges all round, the north side open and a pass through the west and the
south; an old road by each.

![Passes](layout_passes.png)

Open land is the map as before: the four kinds below.

## The four kinds of map

**Fjord coast** (seed 6): the sea along the west edge, fjords cut in from it between mountain
walls, each ending in a point; ranges inland.

![Fjord coast](type_fjord.png)

**Highlands** (seed 11): no sea; broken ranges everywhere (about 7% of the map), lakes in the
troughs between them, many streams.

![Highlands](type_highlands.png)

**Lake land** (seed 1): no sea; low land with many lakes, large and small, and hardly a
mountain (under 1%).

![Lake land](type_lakes.png)

**River plains** (seed 4): the sea along the west edge with a fjord; broad, meandering rivers;
the ranges standing on the far side, away from the sea.

![River plains](type_plains.png)

## Close up

(Shot again 2026-11-27, the mountains drawn from their own height map -
[mountains/](../mountains/README.md): `--scenario map --map fjord --seed 1 --layout open`,
which makes seed 6.)

A fjord's head: it narrows to a point, a strip of shore below the mountain walls; and from further
out.

![Fjord head](fjord_head.png)

![Fjord, further out](fjord_z4.png)

The highest peak of a map at midsummer, and from further out:

![Peak](peak.png)

![Peak, further out](peak_z4.png)

A trickle running down a mountainside, white water between the rock, meeting the brook below:

![Trickle](trickle.png)

The wadeable stretch of a stream: a thin brook through the forest, no crown over it.

![Ford](ford.png)
