# Architecture

One cargo package: a library with everything, and a small binary. Only `src/app.rs` uses
macroquad, so the simulation and the renderer run the same with or without a window. That is
what makes headless screenshots and tests possible.

## World

A square pixel map (default 4096×4096) stored as four byte layers:

| Layer | Holds |
|---|---|
| `ground` | grass, dry grass, bare dirt, rock, sand, water |
| `cover` | fields (sown, stubble) and building materials |
| `wear` | how trodden each pixel is, 0–255 |
| `canopy` | tree crowns: species and shade |

Nothing follows a tile grid. Buildings are rotated rectangles rasterised into `cover`; a house
placed on a field simply overwrites the wheat. Seasons never rewrite the world: they only change
the palette the renderer uses.

The map is cut into 64×64 chunks carrying two flags: *worn* (wear decay only visits these) and
*dirty* (navigation costs need recomputing).

## Simulation

Fixed step, 20 ticks per second of game time; the speed setting runs more ticks per frame.
The simulation is single-threaded and deterministic: the same seed and the same player actions
give the same world (`Game::checksum`, tested). Player actions are applied between ticks, so
building works while paused.

A day is 3,600 ticks (3 minutes at ×1), a season 3 days, a year 12 days.

## Roads

Each footstep adds wear to the pixel stepped on and a little to its neighbours. Wear decays
*proportionally*, so it settles at a level that reflects traffic: a faint trace for one walker,
packed dirt for a main street, and nothing a year after a path is abandoned. Wear kills crops
and, at high levels, tree canopy — so forest trails become visible.

Worn ground is cheaper to walk, which is the feedback loop that turns traffic into roads. Three
measures keep it from degenerating into grid staircases or a star of separate lines:

- Wear is blurred across neighbouring cells before it becomes a cost, so nearby trails merge.
- Worn ground is at most twice as cheap as grass. More gives absurd detours.
- Grid paths are replaced by straight chords wherever the chord costs no more (string pulling),
  and each walker strays a pixel or two, so busy roads widen instead of becoming a 1-pixel line.

## Navigation

A cost grid of 4×4-pixel cells. A cell is blocked when 7 or more of its 16 pixels are built on.

Every shared destination — the town hall, each fire pit, each farm — has a **flow field**: for
each cell, the direction of the next step toward it (one Dijkstra with a bucket queue). The town
hall's field covers the whole map; the others a window of 144 cells around them. Fields are
rebuilt on a fixed cadence on background threads from a snapshot of the cost grid and installed
at a fixed later tick, which keeps the simulation deterministic.

Houses have no field. The walk home from a hub is that hub's field traced from the house door
and reversed. So every trip a villager makes is a short trace through an existing field; there
is no per-villager pathfinding. *(The original plan had A\* for home↔farm trips. Windowed fields
for farms made it unnecessary, which is simpler and cheaper.)*

When a building is placed, villagers whose remaining path crosses it stop and re-plan once the
fields have been rebuilt around it.

## Villagers

A small state machine per villager (`sim/npc.rs`):

| Time | What they do |
|---|---|
| Day | Work their farm if it has work; otherwise build on a site; otherwise sit by a fire |
| Evening | Carry the harvest to the town hall, eat, gather at the fire pit |
| Night | Home (the homeless stay by the fire) |

Goods are carried physically. A villager who finds no food grows hungry and starves after four
days.

## Building — a god, not a ruler

Placing a building only marks a **site**. Villagers with nothing more urgent walk to the nearest
site and add one tick of labour each per tick; the building rises in stages and starts working
when finished.

Villagers also found sites themselves (`sim/settle.rs`), one at a time and never more than four
open at once, so the player's sites come first:

| Need | Response |
|---|---|
| More homeless than beds | A house next to existing ones, close to the centre, door toward the nearest path |
| More than 20 people per farm | A farm where there is the most open ground |
| A home with no fire within 200 px | A fire pit nearby |

They keep clear of fields, paths and other buildings. Newcomers arrive from the map edges
whenever there is food to spare, without waiting for a bed.

## Farms

Each spring a farm sweeps outward from the barn, best-first by distance bent with noise, sowing
free ground up to a yearly cap. In autumn the same sweep harvests. The sweep stops at worn
ground, so paths bound fields, and a busy footpath tramples a lane through one.

## Renderer

The framebuffer is the window divided by the pixel size (default 4: 480×270 at 1080p).
Per frame:

1. **World** — for each framebuffer pixel: canopy, else cover, else ground by wear level, with
   per-pixel grain and a tiling noise that makes snow, ripening and tone come in patches.
   Zoomed-out views take the *maximum* wear of the block they cover, so thin paths never vanish.
2. **People** — a head and a body; hidden under tree canopy.
3. **Smoke and flecks** — puffs from fires and chimneys on a wandering wind; ash; snowfall.
4. **Light** — ambient day/night colour, plus warm glow from fires and doors cut into dithered
   bands, plus a vignette. Embers and lit doors ignore darkness.
5. **HUD** — drawn last, in a 3×5 pixel font.

## Tunables

Every number that shapes the game lives in `src/config.rs`.
