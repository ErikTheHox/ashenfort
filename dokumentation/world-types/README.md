# Generated maps

Screenshots of the world generator since the valley was dropped (2026-11-18). How it works:
[architecture.md](../architecture.md) (*The land's height*, *Mountain ranges*); the rules:
[gameplay.md](../gameplay.md) (*Mountains*, *The land*); the plan and research:
[world-generation-plan.md](../world-generation-plan.md) (*Second round*).

The atlases are written by `final-defense --headless --scenario map --seed N --out DIR`
(`map_atlas.png`): a pixel for each 16 px square of the 16384 map, its ground coloured
(mountain light grey, rock grey-brown, water blue, marsh dull green, old roads orange), darker
under trees and lighter the higher the land.

## Phase 1: mountains anywhere

Seed 1 and seed 2. Ranges wind across the map in patches, with saddles; lakes lie in the troughs
between them; the start in the middle is clear, and the four old roads come in from the edges
through the passes left for them.

![Seed 1](atlas_seed1.png)

![Seed 2](atlas_seed2.png)

The highest peak of seed 2 at midsummer, and from further out:

![Peak](peak.png)

![Peak, further out](peak_z4.png)
