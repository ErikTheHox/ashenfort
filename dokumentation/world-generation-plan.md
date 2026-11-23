# World generation: research and plan

The second round (2026-11-18, the valley dropped) is at the end: *Second round: no valley, fjords,
streams, map types*. The first round (2026-11-17) follows.

## First round (2026-11-17)

Status: **built 2026-11-17** on branch `world-gen-plan`, phases 0-4, with the four decisions
below taken as recommended. The owner also said the old world-generation rules could be dropped,
so the old river rules (edge to edge, pools, sand bars, no lake near a river) are gone. What came
of each phase is under *Outcome* at the end. How it works now: [architecture.md](architecture.md)
(*The land's height*); the rules: [gameplay.md](gameplay.md) (*The valley*, *The land*).

Goal (owner, 2026-11-17): a better looking world. Mountains and rivers that look real, built from a
height map during creation. A smaller ocean: it is not really part of the game, only an obstacle.

## What we have now

`World::generate` (`src/world.rs`) paints every pixel from independent rules, with no shared
height behind them. The overview in `valley/overview.png` (removed with the valley on 2026-11-18;
in git history) showed the result:

| Feature | How it is made today | Why it looks off |
|---|---|---|
| Sea | `Valley::coast`: a noisy line 1750 px out from the start; everything beyond it is sea, to the map edge | The sea is a band about 6,400 px wide: **39 % of the 16384 map** (29 % of the 8192 map). A flat blue third of the world |
| Mountains | `Valley::ridge`: distance to a 6-point spine, warped by noise, 70-190 px across | A thin wall. No foothills, no massif, no peaks; it reads as a stone fence |
| Rivers | `River::new`: a centre line per step across the map, `fbm` swing plus wiggle, two arms | They do not follow the land, because there is no land height. The two valley rivers run parallel, edge to edge, like ruled lines |
| Lakes | `fbm` below a threshold, kept away from rivers | Blobs that are not fed by anything and drain nowhere |
| Relief (`World::relief`, 16-px cells) | Worked out last, from the same hill noise plus the ridge | Only used for shading mountains and snow; nothing else follows it |

## Research

### Minecraft (Java 1.18 and later)

- The height of the land comes from separate noise "parameters". **Continentalness** says how far
  inland a point is (ocean, coast, inland). **Erosion** says how flat or mountainous it is (high
  erosion = flat). **Peaks and valleys** (derived from "weirdness") adds ridges and the valleys
  between them.
- **Splines** turn those parameter values into height. They are hand-tuned curves, so designers can
  put steep cliffs and plateaus exactly where they want them, which plain noise cannot do.
- **Rivers in Minecraft are not hydrological.** They are a biome placed where the peaks-and-valleys
  value is near zero: a band of noise, carved down to sea level. They do not collect water or flow
  downhill to the sea. That is the same idea as our current rivers, and it is why ours look
  ruled: **Minecraft is the wrong model for real-looking rivers.**

What we take from it: build height from a few designed fields mapped through curves, not from one
noise. Our fields are not random like Minecraft's; they come from the valley's layout, because the
game needs a valley that three walls can shut.

### Rivers that follow the land (mapgen4 and terrain-analysis tools)

- Red Blob Games' **mapgen4** settled on *noise → elevation → coastline and rivers*. The author
  tried making rivers first and fitting mountains to them, and dropped it. Mountains are distance
  fields around points, refined with noise. Rivers are drawn where enough rain has collected,
  only the larger ones shown.
- **Priority-Flood** (Barnes et al.) fills pits in a height map from its edges inward with a
  priority queue. After the fill, every cell drains to the edge (here: to the sea). The reference
  implementation is under 100 lines.
- **Flow accumulation**: visit cells from high to low and add each cell's water to the one it
  drains to. The count is how much land drains through a cell. A river is wherever it passes a
  threshold, and its width grows with the count, so tributaries join and the river widens below
  each join on its own. A pit that the fill had to raise is a lake, and it always has exactly one
  outlet.
- Reported weakness: rivers traced on a coarse grid run straight from cell to cell, with no
  meanders. Fix: smooth the path and add a little sideways noise (our current bend code can be
  reused for this).

### Mountains that look eroded

- **Ridged noise** (`1 - |noise|`, several octaves) gives sharp crests. **Domain warping** (noise
  that moves the input point) bends the ranges so they are not straight.
- **Fast and Gorgeous Erosion Filter** (Rune Skovbo Johansen, March 2026) is a filter over any
  height function. It gives branching gullies and ridges that run down the slope, and each point is
  computed on its own, without a simulation. The Shadertoy code is under MPL-2.0. It is only a
  look: it does not move sediment.
- **Simulated erosion** (Cordonnier et al. 2016: tectonic uplift plus the stream power law; a
  faster analytic follow-up in 2024) gives the most realistic river networks and ridges. It is too
  heavy for us: a simulation over the whole map at every map creation, and hard to keep the three
  ways in exactly where the game needs them.

## The plan

### Principle

**One height map first, everything else read from it.** The valley's layout (spine, passes, ways
in, gates) stays as it is: it is the gameplay guarantee that three walls shut the valley. What
changes is that the layout now **shapes a height map**, and sea, mountains, rivers, lakes and
ground types are read from that height.

The height map is `World::relief`, at the 16-px cells it already uses: 1024 × 1024 cells on the
16384 map, 512 × 512 on the 8192 map. It is worked out in `f32` while generating and stored as
`u8` as now. All the river work happens on this grid, so it stays cheap. Pixels are drawn from
it at full size afterwards.

### Height, in layers

1. **Lowland**: gentle, broad noise, domain-warped, tilted slightly down toward the sea, with a
   small raised plateau at the start so no river runs through it.
2. **The range**: ridged noise around the existing spine. The massif is broad (about 600-1000 px on
   the 16384 map) with foothills, but **only the crest above a set height is `G_MOUNTAIN`**
   (impassable). The slopes below are rock, scree, gravel and dry grass, which can be built on and
   mined. So the mountains look big but block as little as now.
3. **Passes**: a saddle cut down to below the crest height along each way in, about 70 px wide as
   now. `Valley::ways` keeps saying where they are.
4. **The sea as a bay**: the shore stays about 1750 px from the start inside the valley (the third
   way in is still the gap between shore and range). Beyond the range ends, the coast turns away
   toward the map edge, so the sea is a bay with the valley at its head, not a band along the
   whole edge. Estimate: **about 10-12 % of the map instead of 39 %**.
5. **Erosion filter** over the range and the hills: gullies and spurs running down the slopes,
   which the mountain shading and snow line follow automatically, because `mountain_pixel` already
   shades from `World::height`.

### Water, from the height

1. Priority-Flood from the sea (and from the map edges outside the valley) fills the pits.
2. Flow direction and accumulation on the 16-px grid.
3. **Rivers** wherever the accumulation passes a threshold. The main river and its tributaries
   rise in the range and run downhill to the sea, joining as they go. Width grows with the
   accumulation. Paths are smoothed and given a little meander at full size. Sand bars on the
   inside of bends and wider water on bends are kept, with curvature measured along the new path.
4. **Lakes** where the fill raised a pit by more than a set depth and area: a lake sits where
   water would really pool, with one river out.
5. **Marsh** on low, flat ground next to rivers and lakes.

### Ground from height and slope

Steep slopes are rock (with coal and iron veins as now); high ground is dry grass; low ground near
water is lush. Coal and iron outcrops near the start stay forced, as now. Optionally, faint
hill-shading on all land, not just on mountains.

### What must still hold (tests are the acceptance criteria)

- `tests/valley.rs`: three ways in; walled, the valley is shut; each way open alone leads out;
  mountains under 5 % of the map. That limit still fits, since only the crest is `G_MOUNTAIN`.
- `tests/old_roads.rs`: old roads bridge seldom and short. A real river network has more branches,
  so this is the test most at risk; the threshold that decides which streams are drawn is the
  control.
- The river never runs through the start; no fords; the dead are held by rivers until bridged.
- Generation stays deterministic: ties in the priority queue are broken by cell index.
- Generation time: **not measured yet**. Phase 0 measures it, and the new map should not add more
  than about a second on the 16384 map.

### Phases (one PR each, screenshots of seeds 1 and 2 in `dokumentation/valley/` each time, since removed)

| Phase | What | Visible result |
|---|---|---|
| 0 | Measure generation time; take before screenshots | Baseline |
| 1 | Height map in layers (lowland, broad range, saddles, bay); sea, mountain and beach read from it; rivers and lakes unchanged | Real mountain massifs; sea down to about a tenth of the map |
| 2 | Erosion filter on the range and hills | Branching gullies and spurs, snow in the gullies |
| 3 | Rivers and lakes from drainage; replaces `River` and the noise lakes; marsh from height | Rivers that rise in the mountains, join and widen toward the sea; lakes where water pools |
| 4 | Ground types from height and slope; optional hill-shading on all land | The land reads as hills and lowland, not even noise |

Small maps (under `VALLEY_MIN`, used by tests) keep today's generator through phases 1-2. Phase 3
gives them the same drainage on a plain tilted height map, so the old `River` code can be removed.

## Decisions for the owner

1. **Sea as a bay at the valley mouth** (recommended), or a narrower band along the whole map
   edge? A narrow band needs the valley to reach much further toward the sea, or the start moved off
   the map centre, which many systems assume.
2. **Broad mountains with only the crest impassable** (recommended), or keep today's thin
   impassable band and only improve its look?
3. **Lakes on rivers**: real lakes have rivers in and one out. Today's rule is "no lake within 150
   px of a river". Recommended: drop that rule.
4. **How many rivers in the valley**: one main river with two or three tributaries (recommended),
   or more?

## Sources

- Minecraft Wiki, [World generation](https://minecraft.wiki/w/World_generation),
  [Terrain features](https://minecraft.wiki/w/Terrain),
  [Custom world generation](https://minecraft.wiki/w/Tutorial%3ACustom_world_generation)
- [How Minecraft generates worlds you want to explore](https://dawnosaur.substack.com/p/how-minecraft-generates-worlds-you)
- Red Blob Games: [mapgen4](https://www.redblobgames.com/maps/mapgen4),
  [mapgen4 elevation](https://simblob.blogspot.com/2018/08/mapgen4-elevation.html),
  [Procedural river drainage basins](https://www.redblobgames.com/x/1723-procedural-river-growing/),
  [Elevation from rivers](https://www.redblobgames.com/x/1724-elevation-from-rivers)
- Barnes et al., [Priority-Flood](https://ar5iv.arxiv.org/html/1511.04463);
  [Landlab PriorityFlood flow router](https://landlab.readthedocs.io/en/latest/tutorials/flow_direction_and_accumulation/the_Flow_Director_Accumulator_PriorityFlood.html);
  [How rivers find their way](https://alexlaverty.github.io/blog/how-rivers-find-their-way/)
- Rune Skovbo Johansen, [Fast and Gorgeous Erosion Filter](https://blog.runevision.com/2026/03/)
  ([summary on 80.lv](https://80.lv/articles/fast-terrain-erosion-filter-that-emulates-erosion-without-simulation))
- Cordonnier et al. 2016, [Large Scale Terrain Generation from Tectonic Uplift and Fluvial Erosion](https://hal.archives-ouvertes.fr/hal-01262376)

## Outcome

Measured on this VM (4 threads), `--scenario map`, 16384 map; "generated in" covers making the
map and setting up the game:

| | Before | After |
|---|---|---|
| Sea | 38.9 % (seed 1), 39.2 % (seed 2) | 15.0 %, 14.5 % |
| Mountain (impassable) | 0.5 %, 0.4 % | 1.2 %, 1.2 % |
| Lakes and rivers | 4.5 %, 4.3 % | 5.0 %, 5.8 % |
| Old roads' bridges (both seeds) | 5, 106 px of water | 14, 265 px, longest 27 px |
| Generated in | 13.6 s, 13.1 s | 17.2 s, 17.3 s |

- Phase 0: the baseline above.
- Phase 1 (ddc61bc): height grid; massif and crest band; the bay. More land costs more per pixel
  than sea, which is most of the extra time.
- Phase 2 (d1cd65e): erosion filter; the massif made a broad shoulder so it shows; bare slopes
  above a treeline; stronger slope shading high up. The valley test's mountain limit went from 5 %
  to 8 % of its 8192 map, because the same range takes four times the share of a quarter-size map.
- Phase 3 (a51dfb5): drainage rivers and lakes; the land tilts toward the sea and the map's edges
  (without it, hollows filled into lakes over a fifth of the map); lakes kept off old roads' lines
  (one road bridged 276 px of lake).
- Phase 4 (a5b2946): ground from height, steepness and water.

Not done: rivers still show a short straight run here and there where the 16-px grid shows
through; a finer relief grid (8 px) would help both that and the erosion detail.

## Second round: no valley, fjords, streams, map types (2026-11-18)

Goal (owner, 2026-11-18): the world is stale and samey. Drop the boxed-in valley; mountains can
form anywhere; the sea as fjords from the south or west, ending in a point; rivers from the
height map, thinner, wadeable on short thin stretches, running 1-2 px wide a little way up
mountain sides; marsh only where it can drain into a body of water; and more variety, with
several versions of the generator.

### Research

- **Fjords:** there is no game-ready procedural fjord algorithm. The physical model (glacial
  erosion, Cordonnier et al. 2023) needs an ice-flow solver over geological time and is far too
  heavy; its authors note no procedural method targets glacial features. The practical route is to
  carve U-shaped troughs along chosen lines below sea level, then fill pits and set the sea:
  long, narrow, steep-sided inlets that taper to a head.
- **Mountains anywhere:** ridged noise (`1 - |noise|`) gives crest lines; domain warping (noise
  that moves the input point, low-frequency offsets) bends ranges so they are not grid-like, at
  several times the cost of the base noise, so it runs on the 16 px grid only. A slow mask decides
  where ranges stand. Stream-power style erosion gives ridges and drainage fast; our erosion filter
  already covers the look.
- **Map types:** Factorio's map generator offers presets that are parameter sets over one
  pipeline: water scale and coverage are separate knobs, and cliffs and water are coupled through
  elevation (its "water" slider is really the elevation frequency). So one pipeline with a table
  of map types gives real variety without separate generators.

### Decisions (owner, 2026-11-18)

1. Wading: the thin top stretch of a stream only, capped at about 150 px; big rivers never.
2. Who wades: everyone, slowly, the dead included.
3. Map types: all four - Fjord coast, Highlands, Lake land, River plains; the seed picks one,
   `--map` forces one.
4. Sea: only on Fjord coast and River plains.
5. Marsh only where it can drain into a body of water.

### Phases (one PR each)

| Phase | What |
|---|---|
| 1 | The valley out; mountain ranges anywhere (uplift mask, ridged crests, saddles), clear round the start and along the old roads' lines; four old roads from the edges; marsh only where it touches water; `tests/land.rs` |
| 2 | Fjord coast from the south or west: fjords tapering to a point, mountains along their sides |
| 3 | Streams: thinner, trickles up mountain sides, wadeable thin stretches (`G_DITCH`) |
| 4 | Map types: Fjord coast, Highlands, Lake land, River plains; `--map`; an atlas per type |

### Outcome

- Phase 1: generation 13.3 s on the 16384 map (17.2 s with the valley); seed 1: mountains 2.1 %,
  water 10.1 %, marsh 2.4 %; seed 2: mountains 2.8 %, water 9.6 %, marsh 2.9 %. On three 8192
  maps the mountains wall off at most 0.02 % of the land. Old roads on seeds 1 and 2: 26 bridges
  over 579 px of water (every river now runs out at a map edge). Screenshots in
  [world-types/](world-types/README.md).
- Phase 2: the fjord coast. Seeds 1 and 2 (16384): the sea along the south edge, 2.6 % and 2.5 %
  of the map; seed 4 along the west. On three 8192 maps 4 to 6 fjords (arms counted), the sea
  5-6 % of the map, the nearest 1,580 px from the start. Old roads on seeds 1 and 2: 17 bridges
  over 350 px. Generation 13.2-14.0 s.
- Phase 3: streams. Thinner tops above every river (`TRICKLE_FLOW` 1600, two fifths of a
  river's); 7 of 33 streams on an 8192 map start up a mountainside; 240 wadeable stretches on two
  8192 maps; old roads on seeds 1 and 2: 24 bridges over 340 px, the extra ones over thin
  streams. Generation 12.6-12.8 s.
- Phase 4: map kinds. `MapKind` lives in `world.rs` with the other generator settings, not in
  `config.rs` as planned. `--map` searches up from the seed for one of the kind, so a seed alone
  says which map it is. Full maps: Fjord coast (seed 6) mountains 2.4 %, water 15.5 %, sea 2.3 %;
  Highlands (seed 11) mountains 7.2 %, water 14.5 %; Lake land (seed 1) mountains 0.7 %, water
  15.0 % in many more small lakes (its land tilts a quarter as much); River plains (seed 4)
  mountains 2.3 %, sea 2.2 %, rivers up to 40 px wide. Generation 12.6-13.5 s.

### Sources (second round)

- Cordonnier et al. 2023, [Forming terrains by glacial erosion](https://history.siggraph.org/learning/forming-terrains-by-glacial-erosion-by-cordonnier-jouvet-peytavie-braun-cani-et-al/)
- mewo2, [Generating fantasy maps](https://mewo2.com/notes/terrain)
- Galin et al., [terrain generation lecture notes: ridged noise and warping](https://perso.liris.cnrs.fr/egalin/M2/Landscapes/2-generation.pdf)
- [Procedural eroded terrain: theory, techniques and field notes](https://getbutterfly.com/procedural-eroded-terrain-in-three-js-theory-techniques-field-notes/)
- Factorio Wiki, [Map generator](https://wiki.factorio.com/Map_generator); forum,
  [the water slider is elevation frequency](https://forums.factorio.com/viewtopic.php?p=626002)

## Third round: layouts the player picks (2026-11-23)

Goal (owner, 2026-11-23): a new game picks its map - an easy valley (mountains north and south,
roads only from the west, the dead only from the east), a normal map with mountains on two or
three sides and three or four openings that close 50-70% of the ways in, and the hard open
land of the second round - in three sizes (16384, 8192 the default, 4096), with a difficulty
for the dead; and no marsh or drain mill, too confusing for new players.

Decisions (owner, 2026-11-23): the sizes are square, the side halving; open land is the second
round's generator unchanged, the valley and the passes are mountain walls laid over it, inland;
through the passes the dead come by one way first, then all; the difficulty changes the raids'
size and growth only.

Outcome:

- Phase 1 (PR #348): marsh, polder, dike and the drain mill out.
- Phase 2: `Layout`, the ways in and `wall_lift` (architecture.md, *Map layouts*). Unlike the
  first round's valley (a thin spine of noise-warped distance), the walls are height: a band
  of lift along a side, so erosion, streams, the treeline and the shading treat them as any
  range. Mountains cover 20-26% of a walled map. 8192 maps generate in 3-4 s, 4096 in under
  1 s, 16384 in 13-16 s. On seven test maps under 0.6% of the land is cut off. Pictures in
  [world-types/](world-types/README.md).
