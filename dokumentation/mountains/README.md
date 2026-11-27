# The mountains' own height map

The owner, 2026-11-27: "Plan on how to make the vast gray mountain ranges look more appealing, by
using height maps, but still keeping the area unusable." Answers: drawing only (the map and the
saves as they were); alpine zones (scree and heath low, rock, pale rock and snow high; no trees);
the pictures first, the rest once the look is approved.

**State: built (2026-11-27).** The owner on the pictures: "yes this looks awsome" - and yes to
turning the lowland's slope light to the north-west in the same PR (it was lit from the
south-east, against its own comment and against the trees, stones and roofs). Not done, and not
asked for: squares of 4 px for more detail at zoom 1 (four times the memory and the making).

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
(`terrain::erode`); a tarn here and there in a high valley. The shader lights each face from the north-west, colours it by how high it
stands (scree and heath, rock, pale rock, snow; ice down the high valleys), and from far out
reads a coarser copy. Details: [architecture.md](../architecture.md),
*The mountains' own height map*.

**Still unusable:** the ground layer is not touched - a range is `G_MOUNTAIN` pixel for pixel as
before, the map of a seed is the same, saves load as they did. The game reads nothing of
`World::peaks`.

Cost: the height map takes 0.1-0.2 s on a normal (8192) map and 0.9 s on a large one (of 10.5 s
to make it), and 8 MB / 34 MB of memory. A frame of nothing but mountain (480 x 270, the VM's 4
cores, `mountain render ms` of the `map` scenario): 1.9 ms at zoom 4 and 16, as before (2.0-2.2);
2.8 ms at zoom 1, where the faces are sharpened and the ledges drawn, against 1.6-2.4.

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

Zoom 2 (new shot), two tarns in it: ![](after_z2.png)

The lowland's slopes, now lit from the north-west like everything else (zoom 4 at the start):

| Before | After |
|---|---|
| ![](before_lowland_z4.png) | ![](after_lowland_z4.png) |

A lone ridge on open land (seed 1, `--layout open`), zoom 4: ![](after_open_ridge_z4.png)
