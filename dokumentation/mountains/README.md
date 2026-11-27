# The mountains' own height map

The owner, 2026-11-27: "Plan on how to make the vast gray mountain ranges look more appealing, by
using height maps, but still keeping the area unusable." Answers: drawing only (the map and the
saves as they were); alpine zones (scree and heath low, rock, pale rock and snow high; no trees);
the pictures first, the rest once the look is approved.

**State (2026-11-27): the look, for the owner to approve.** Built: the height map (`peaks.rs`),
the mountain shader (`render::mountain_pixel`), a test. Still to do once approved: the frame's
cost measured (`--scenario bench`), tarns and glaciers, the other docs and screenshots
(`world-types/`, gameplay.md, running.md).

## Why the ranges looked bad

- **No shape.** A walled range was a plateau with ridged noise on it (`wall_top`): nothing tied
  ridges to valleys.
- **Too coarse.** The only height map was the land's own (`World::relief`): 16 px squares, a
  range some 80 steps high - a blur close up.
- **The light.** One difference along the diagonal, cut off at +-45% in five steps: black and
  white blotches, no way to tell a ridge from a valley.
- **One colour** for half the map.
- **From far out** every pixel of the frame took one pixel's light: noise.

## How it is made now

A second height map, only for drawing (`World::peaks`, 8 px squares, made at the end of
`generate_laid` from the finished ground, not saved): each range rises from its foot, rain is
run over it (`terrain::drain`), and every slope rises from the nearest stream bed or from the
foot, so ridges stand between valleys that run out to the foot; gullies on that
(`terrain::erode`). The shader lights each face from the north-west, colours it by how high it
stands, and from far out reads a coarser copy. Details: [architecture.md](../architecture.md),
*The mountains' own height map*.

**Still unusable:** the ground layer is not touched - a range is `G_MOUNTAIN` pixel for pixel as
before, the map of a seed is the same, saves load as they did. The game reads nothing of
`World::peaks`.

Cost: the height map takes 0.1-0.2 s on a normal (8192) map and 0.9 s on a large one (of 10.5 s
to make it), and 4 MB / 34 MB of memory.

## Before and after

All of seed 1, the valley, an 8192 map (`--scenario map --layout valley --size 8192`): a spot
deep in the north range.

| | Before | After |
|---|---|---|
| The whole map | ![](before_map.png) | ![](after_map.png) |
| Zoom 16 | ![](before_z16.png) | ![](after_z16.png) |
| Zoom 4 | ![](before_z4.png) | ![](after_z4.png) |
| Zoom 4, winter | ![](before_winter_z4.png) | ![](after_winter_z4.png) |
| Zoom 1 | ![](before_z1.png) | ![](after_z1.png) |

Zoom 2 (new shot): ![](after_z2.png)

A lone ridge on open land (seed 1, `--layout open`), zoom 4: ![](after_open_ridge_z4.png)
