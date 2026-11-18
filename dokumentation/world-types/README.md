# Generated maps

Screenshots of the world generator since the valley was dropped (2026-11-18). How it works:
[architecture.md](../architecture.md) (*The land's height*, *Mountain ranges*); the rules:
[gameplay.md](../gameplay.md) (*Mountains*, *The land*); the plan and research:
[world-generation-plan.md](../world-generation-plan.md) (*Second round*).

The atlases are written by `final-defense --headless --scenario map --seed N --out DIR`
(`map_atlas.png`): a pixel for each 16 px square of the 16384 map, its ground coloured
(mountain light grey, rock grey-brown, water blue, marsh dull green, old roads orange), darker
under trees and lighter the higher the land.

## Mountains anywhere and the fjord coast (phases 1 and 2)

Seeds 1 and 2: the sea along the south edge, fjords cut in from it between mountain walls, each
ending in a point; a fork on seed 2. Ranges wind across the map in patches, with saddles; lakes
lie in the troughs between them; the start in the middle is clear, and the three old roads come
in from the land edges through the passes left for them.

![Seed 1](atlas_seed1.png)

![Seed 2](atlas_seed2.png)

Seed 4: the sea along the west edge.

![Seed 4](atlas_seed4.png)

A fjord's head on seed 4, close up and from further out: it narrows to a point, a strip of
shore below the mountain walls.

![Fjord head](fjord_head.png)

![Fjord, further out](fjord_z4.png)

## Streams (phase 3)

A trickle running down a mountainside on seed 1, white water between the rock, meeting the brook
below:

![Trickle](trickle.png)

The wadeable stretch of a stream nearest the start on seed 2: a thin brook through the forest,
no crown over it.

![Ford](ford.png)

The highest peak of seed 2 at midsummer, and from further out:

![Peak](peak.png)

![Peak, further out](peak_z4.png)
