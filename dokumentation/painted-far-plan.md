# The painted world far out, and single plants (plan, 2026-12-06)

The owner (2026-12-06): "i want the high resolution perfect pixel look for everything. i want to
render textures like the farms as induvidual crops, same for trees. but it should still stay
pixel graphic the high resolution kind. right now it colapses on the higher zooms, yes we wmight
need somthing like "LOD" levels to handkle it and i am totaly in for it to minimize the sprites.
but the limit now is high zoom levels." - "rotating picutres of trees and crops, i want the 2d
top down look we have now" - "how to solve it i mean 3d games exist?"

## The owner's answers (2026-12-06)

- **One look:** the painted world (F3) is the game's look; the far-zoom speed is done for it
  only. The pixel art stays, at today's speed, for the headless pictures and the tests.
- **Order:** the far zooms' frame rate first, fields as single plants after.
- **Draft #319** (painted-colour, another agent's) lands before the crops' code is touched.

## What is slow (measured)

A 3D game is fast because the graphics card draws every pixel and the processor only says what
goes where. Here the processor works out every pixel of the screen every frame - also under the
painting, to say where it shows and how it is lit - and hands the card finished bytes: at
3840 x 2070 a frame is 32 MB, the light another 32, the woods' mask another 32.

A painted `--town 100` (560 people, wooded, on the default 16,384 map: the map fills the screen
to 1:4 and half of it at 1:8) at 3840 x 2070, the game running, milliseconds a frame on the
processor, per step of the zoom ladder (`render::view_ladder`; at 4K it ends at 1:8 - 1:16 and
1:32 are never shown there):

| | 1x | 1:2 | 1:4 | 1:8 | what it is |
|---|---|---|---|---|---|
| `world_pass` | 28-33 | 57-69 | 50-119 | 57-154 | each pixel: ground, hole or not, the masks |
| `light_pass` | 9-11 | 10-11 | 8-28 | 9-38 | night, lamps, vignette |
| `clouds_pass` | 7-11 | 10-14 | 7-39 | - | not drawn beyond 1:4 |
| `cracks_pass` | 1 | 3-4 | 6-7 | 14-30 | each ore node in view |
| the light's bytes and upload | 15-18 | 16 | 13-44 | 16-55 | `Painted::draw` |
| the land's textures | 21-30 | 13-27 | 1-7 | 2 | remade in a third of the frames at 1x |
| single trees | 43-57 | 117-123 | - | - | 186,848 a frame at 1x, 411,601 at 1:2 |
| the woods' mask | - | - | 29-75 | 33-96 | each pixel, 9 reads |

**How far to trust it.** The machine was at load 24 to 65 from other agents while this ran (the
later steps the worst), on the hidden screen, so a column says what is large beside what, not
what the owner's PC takes; the card's own time and the uploads are not measured at all (his F8
STATS, FRAME RATE and PAINTING, are). The tree loop and the uploads run on one core, the pixel
passes on all: on his 24 threads the single-core work weighs more than here. The probe:
`perf-probe5-zooms.diff` (not in the repository).

**Three things follow.**
1. **Everything that costs is the processor's**, per pixel or per tree. Nothing is the card's.
2. **On the owner's 4,096 map, from 1:2 out most of a 4K screen is the dark beyond the map's
   edge** (the map fills 53% of it at 1:2, 13% at 1:4, 3% at 1:8), and every pass but the cracks
   worked all of it (phase A).
3. **Single pictures cost by their number**: 0.2 to 0.3 microseconds each through macroquad's
   `draw_texture_ex`, twice by day (the shadow) - 120 ms for the 411,601 trees in view at 1:2. Single
   crops the same way would be worse: so the pictures must be handed to the card once and kept
   there, not each frame.

**What a pixel's light is made of** (`world_pixel`'s hole, `clouds_pass`, `light_pass`), by how
often it changes - only the last needs work every frame:
- *never (the land's shape):* the slopes' shading;
- *with the hour or slower:* the sun's shadows of what stands (eight steps toward the sun over
  the heights), the day's and the season's colours, snow, wetness;
- *every frame:* the clouds' drift (a noise), the fires' flicker, the lamps (a few hundred
  circles), the vignette.

## The way

As the 3D games: the standing world is kept on the card in pieces of the map and made again
only where it changes; what there is much of is handed over once and drawn in bulk; far out the
card shows smaller pieces made from the same pictures (the LOD levels); the light is the card's.

### Phase A - nothing worked out beyond the map's edge (small, first)

**Built** (2026-12-06). The frame's pixels on the map are `render::on_map`; beyond them
`world_pass` copies the dark in (`Beyond`: its grain of four near-blacks, the same every 256
pixels, no longer a hash a pixel), the clouds' shadows are not worked out, the light copies the
lit grain in wherever nothing was drawn on the dark and no lamp reaches (pixel by pixel
elsewhere, to the same values), and `Painted::draw` fills the light's bytes and the woods' mask
there without working them out.

- **The picture:** on the map the same byte for byte (the owner's autosave at 3840 x 2070,
  1x, 1:2, 1:4 and 1:8, night and day, old against new). Beyond the edge the dark has no
  clouds' shadow and no darker corners, and its grain repeats: at most 5 levels of 255 apart
  from before, on near-black.
- **The gain,** a painted `--town 100 --size 4096` at 3840 x 2070, old and new in turn, the
  machine at load 18 to 27: nothing to tell at 1:2 (the dark is 47% of the screen, the runs
  differ more than that); at 1:4 the drawing 36-38 to 29-30 ms, the light's bytes 9 to 6, the
  woods' mask 26-28 to 14-15; at 1:8 the drawing 29 to 24-26, the mask 28 to 13. Less than
  hoped: what is left there is no longer worked out but still filled and sent - 32 MB each for
  the frame, the light and the mask, whatever is on them. Phase B takes the mask away, C the
  light's bytes, D the frame's. Nothing on a 16,384 map, which fills the screen to 1:4.
- **Seen on the way:** the fog of war lets the dark beyond the map's edge show wherever the
  edge itself is explored, as a faint band out to the screen's edge (before this too;
  `owner-backlog.md`).

### Phase B - the standing world kept on the card (a prototype first)

The map in pieces, each kept as a texture the card painted itself: the ground and the land's
kinds, the fields, the woods and each tree's picture, turned as today. A frame then draws the
few dozen pieces in view; the processor looks only for pieces that changed.

- **One level to a step of the zoom ladder**, at that step's own density (4, 2 and 1 painted
  pixels to a world pixel, then 1:2, 1:4, 1:8...), drawn one to one: a level stretched to serve
  another would soften the pixel-perfect steps (PR #343). No seam at a piece's edge.
- **Far levels from the same pictures** as the near ones, so stepping out never swaps one
  picture of the woods for another (today: single trees to 1:2, `forest_*.png` from 1:4).
- **What changed** is found without touching the game or the saves: the world's layers are
  plain vectors written from all over the sim, so each piece in view has its layers summed
  (a hash) in turn, a few a frame, and is made again when the sum differs. Far pieces may lag
  ("lie wherever it cannot be seen").
- **Not baked in** (drawn or tinted when the piece is drawn, or made again on a budget - the
  prototype says which): the trees' shadows (each offset by its tree's size, turning with the
  hour), a tree's fade from one season's look to the next (each tree its own moment), snow,
  wetness, the water's drift and glint. Wherever the picture changes, the owner sees it first.
- **Memory:** a cap on the pieces kept and the oldest dropped (a 16,384 map at one to one is
  1 GB, so never the whole map at a near level); smaller in a browser.
- **macroquad:** no instancing, and a mesh holds about 16,000 pictures (16-bit indices): a
  piece's trees in a few meshes, or its buffers kept on the card through the vendored miniquad.
- **In its own file** (beside `painted.rs`): drafts #319 and #359 are in `painted.rs`, #359
  and #362 in `render/mod.rs`.

The prototype (the ground and the trees, behind a flag, the old way beside it to compare)
answers four figures before the rest is built: a full 4K screen made from nothing at 1x; a
frame of kept pieces; pieces made again a second in a running town; the picture against
today's at each step.

#### Step 1, built: the trees (2026-12-06, `painted/woods.rs`)

Every standing tree is kept on the card in pieces of the map, 256 texels across, one set to
a step of the zoom ladder, painted by the card with the same pictures at every step
(`architecture.md`, *Kept on the graphics card*; `--trees-each-frame` is the old way, to
compare). What the prototype answered:

- **A frame of kept pieces.** The trees' share of a frame on the processor, a painted
  `--town 100` at 3840 x 2070, milliseconds, each frame's against kept (once painted; the
  machine at load 10 to 27):

  | map | | 1x | 1:2 | 1:4 | 1:8 |
  |---|---|---|---|---|---|
  | 16,384 | each frame | 33 (155,319 trees) | 140 (582,412) | 26 (the mask) | 17 |
  | | kept | 1.9 | 1.5 | 1.3 | 1.1 |
  | 4,096 | each frame | 28 (140,184) | 70 (299,990) | 11 | 11 |
  | | kept | 2.5 | 2.2 | 2.0 | 2.0 |

  What is left is nearly all the looking for changed trees (`WOODS_LOOKED` squares of the
  tree map summed a frame); laying the pieces is 0.1 to 0.25 ms. At 1:2 on the large map a
  whole frame's work went from 289 to 121 ms; the rest is the per-pixel passes (phase C)
  and the frame's own upload (D).
- **A screen from nothing.** Painted all in one frame it stood still: `Woods::keep` took
  1.9 s for a 4K screen of forest at 1:2 and 3.4 s for the large map straight to 1:8 (the
  machine at load 26 to 55). So a frame with a bare piece in view paints `WOODS_BARE`
  (240,000) pictures of those pieces, from the view's middle out, and the woods fill in over
  a few frames: the longest `keep` then 0.2 to 0.35 s (load 15 to 18; the first frame makes
  the textures too), 12 to 24 ms a frame after. Stepping out by the wheel shows none of it:
  the next level out is painted ahead (a quarter of a frame's share) and the last level's
  pieces are shown shrunk meanwhile - the frame after a step from 1x to 1:2 or 1:2 to 1:4
  was the settled picture, a step in showed the coarser pieces stretched for a few frames.
- **Pieces painted again in a running town:** 0.03 to 0.07 a frame (trees felled and grown),
  71 to 5,280 pictures a frame; none at all in most 5-second windows.
- **The shadows had to come out of the pieces.** Painted in, each step of the sun painted
  every piece in view again: at 1:2 the full 24,000 pictures a frame without end. Now a
  near piece keeps its trees' shapes by size (four sizes in a second texture's channels)
  and the card casts them when the pieces are laid, the sun's angle and height two numbers.
- **The season's turn** does paint pieces again: while the trees fade (one day in a
  season's eight) every piece in view every 112 ticks (5.6 s at the game's own speed), at
  most `WOODS_PICTURES` a frame - at 1:2 on the large map that was every frame of the turn
  at the hidden screen's 3 to 6 frames a second (at 60 it is computed, not measured, at a
  quarter of them). So further out the steps are coarser: every 224 ticks at 1:2, 448 from
  1:4 out, where a tree is a pixel or two. Mid-fade in autumn, at the leaves' fall and
  under snow the kept picture is the old one (the owner's save moved to days 16, 24 and
  26: a mean of 0.07 to 0.41 levels of 255 apart at 4x, 1x and 1:4). Found on the way: the
  first spring, which has no winter before it, was repainting for nothing.
- **A bug the review found:** the pieces' trees were summed again starting from every
  seventh piece each frame; with 7 or 14 pieces across (and far out a frame's share covers
  fewer than seven) some were never reached - felled woods would have stood from afar.
  Now on from the piece the last frame stopped in (`in_turn`, with a test).
- **The picture:** as before at 4, 2, 1 screen pixels to a world pixel and at 1:2 but for
  the shadows' edges (a shadow up to 0.6 world pixels times the sun's lowness from where
  it was). **From 1:4 out it changes:** the woods are the same trees grown small, not the
  tiled picture of a wood - nothing swaps on the way out any more.
- **Memory:** a 4K screen keeps about 190 pieces of its level and the next level out,
  0.25 MB each and as much again for a near piece's shadows; `WOODS_KEPT` 1,024 at most.

Still open in step 1: the looking for changed trees (2 ms a frame, one core) could be told
by the game instead of found; a piece is painted whole when one tree in it changes (far
out a piece is 2,048 world pixels: 67,000 trees for one felled).

#### Step 2, built: the ground (2026-12-07, `render/kept.rs`, `painted/ground.rs`)

Measured on the owner's Windows (`--measure`, `running.md`; 3900X, RTX 2070 SUPER, 3840 x 2160,
the owner's town of 200 at night), the painted world took 101 to 117 ms a frame at one screen pixel to
a world pixel and 145 gliding: the land's shares alone, made again whenever the view moved, 43
to 58. The card's own work is under a millisecond; all of it is the processor's work per pixel
and what is handed over.

- **The standing world kept in tiles** (`Kept`): what `world_pass` makes of a pixel - its
  colour or the light in its hole, how bare, which land - kept for the view in tiles of
  `KEPT_TILE` (128) frame pixels, each at its place on the map modulo the buffers' size, so a
  glide makes only the tiles that come into view. A tile is made again when a building or a
  strip in it changes (at once), when a fire in it flickers (each flicker), and in turn, every
  tile once in `KEPT_ROUND` (30) frames - so the sun's shadows, the season, the snow, rain's
  ripples follow within half a second. The frame is filled from them by copying.
- **The land's masks by tile** (`Ground`): the shares and the softened bare ground made of a
  tile's pixels and its neighbours' edge, only for tiles `Kept` made anew, handed to the card
  as parts of textures laid out as `Kept`'s buffers, which repeat - the shaders read them at
  the frame's place on the map (`kept`).
- **The interface's layer tracked** (`Frame::marks`, `src/sparse.rs`): cleared, and handed to
  the card, only in the squares of 64 pixels drawn on: 10 ms of a 4K frame to 1.5.

After it (ms a frame, still and gliding): 4:1 14 and 16 (was 24), 1:1 56 and 58 (was 101 to
117 and 145), 1:2 52 (was 94 and 124), 1:8 39 (was 47 and 104). The pictures are the same as
before it, at night, noon and in winter (`--shots`), but for ore's stray veins on plain rock,
which the whole frame's shares painted wherever any ore was in view (the shader now leaves
them out either way).

What a 4K frame at 1:1 still takes: the ticks 0.6; tiles made 4.6 and their masks 5; the frame
filled 4, cleared 2.3; things, particles, cracks 4; the clouds 2 to 4.6; the light 6; the
light's bytes 6.6 and their upload 5.8; the frame's upload 5.6; the card catching up on those
uploads 4.2; the trees 1.3; the interface 1.5.

### Phase C, built - the light by the card (2026-12-07, `painted/lit.rs`)

Kept, the light on the painting is no longer the frame's holes read back and handed over
(a pass over every pixel and 33 MB a frame at 4K, 13 ms, and 4 more of the card catching up):

- **The land's own light** - the slopes' shading, the shadows - is the tiles': a texture laid
  out as theirs (`Ground::light`; a solid pixel has the light of the nearest hole to its left
  in its tile, so it shades smoothly up to it; its alpha how bare the ground is, softened).
- **What changes each frame is the shader's** (`LIGHT`, in `SHADE` and `SOLID`): the clouds'
  shadows from their noise (a texture, read as `clouds_pass` reads it; the dither another
  hash), the hour's light, the firelight - every lamp (`light::lamps`) a round patch added
  into a render target a pixel to a frame pixel (`Lit::glow`, 1.2 as 1) - and the corners' murk.
- The figures' light (`Painted::people`) is worked out the same way for where each stands.
- The status overlay dims the painting through `Renderer::dim`.

The picture is the frame's within a rounding (`--shots`, against `--ground-each-frame`, at
night, noon and in winter: under 0.2% of the pixels more than 16 of 255 apart, the clouds'
dither on snow).

### Phase D, built - what moves (2026-12-07)

Kept, the standing world is not in the frame at all:

- **Its solid pixels** - what is not painted: a wall's stones, embers, the dark beyond the
  map - are the tiles' pixels on the card (`Ground::base`), drawn over the painting by `SOLID`:
  lit as `light_pass` lights a pixel (the firelight and the murk in its dithered bands,
  `light::BAYER` as a texture; a pixel that shines by its own light not) and fogged as the
  frame is.
- **The frame is a tracked layer** (`Frame::marks`), clear but for what `Renderer::render`
  draws after the standing world: people, carts, smoke, rain, sites' stakes, the war map. It is
  cleared, shaded by the clouds, lit and handed to the card only in the squares drawn on, and
  of those only the ones whose pixels are not what the card has (`Sparse::sent`) - a pile of
  crates is the same each frame. What is blended on lies see-through over what the card drew.
- A tile made again in its turn that comes out as it was (most do) keeps its stamp: no masks
  made for it, nothing handed over.

In heavy rain every square is drawn on: the frame is then cleared, lit and handed over whole
(`Frame::clear` and `Sparse` when more than half the squares are) - what is saved is the
standing world only.

**Measured** (the owner's Windows, 3840 x 2160, the owner's town; ms a frame not held back for
the screen, still and gliding 6 frame pixels a frame):

| view | before (2026-12-07) | step 2 (ground kept) | C and D, night | noon | winter | heavy rain |
|---|---|---|---|---|---|---|
| 4:1 | 24 | 14, 16 | 6.6, 7.7 | 7.9, 8.4 | 7.7, 7.9 | 7.2, 7.9 |
| 2:1 | 39 | | 9.3, 10.5 | | | |
| 1:1 | 101 to 117, 145 | 56, 58 | 13.2, 15.6 | 16.0, 17.5 | 17.8, 21.5 | 22.3, 23.4 |
| 1:2 | 94, 124 | 52 | 11.4, 12.6 | 12.3, 13.7 | 13.5, 15.3 | 19.9, 20.4 |
| 1:4 | 52, 108 | 50 | 7.4, 8.6 | | | |
| 1:8 | 47, 104 | 39 | 6.5, 6.7 | 6.7, 6.9 | 6.1, 6.7 | 14.9, 15.5 |

Held back as
in play (`--as-played`: the 60 a second cap and vsync) every view holds 59 a second at night;
1:1 in winter and in rain does not quite (16.6 ms is the line), noon barely.

What a 4K frame at 1:1 still takes (13.2): the ticks 0.5; 20 tiles made in their turn 3 (on
every core: as long as one or two take) and the 5 of them that changed their masks 1.2; cracks
0.9, things 0.8, particles 1.1, the light 0.7; the interface 2; the trees 1; the frame's
upload 0.8; the card 1.

**A step of the zoom** makes every tile of the view at once (558 at 4K): 100 to 160 ms, as
long as one frame took before (the tiles 40 to 53, their masks 48 to 108 - the ore's veins
reach further the nearer - handed over in rows 38, the trees 11 to 27); the first time a
frame's size is seen its seven textures are made besides (110 ms more at 4K: `Ground::spare`
keeps them by size after).

**Gliding as fast as the keys pan** (2026-12-07, after the above; 17 frame pixels a frame at
4K from 1:1 out - the measure's gliding leg since, it was 6): the slowest frame in a hundred
was 31 ms at 1:1 against a mean of 15.5, and what it went on was not the tiles but the
trees' pieces (`woods`), 11 to 39 ms of it: while the season turns there is always a stale
piece in view, the pieces round the view came after the stale ones and were never reached, so
each row of them came into view bare and was painted at once. Now:

- the pieces round the view not painted yet come before the stale ones, with a quarter of a
  frame's share (`Woods::keep`);
- the tiles of the ring round the view are made ahead, `KEPT_AHEAD` (12) a frame (`Kept::keep`;
  the buffers a tile more on every side), and their masks with them;
- a tile whose edge alone is to soften into a tile newly kept beside it (`Have::near`, in place
  of making every neighbour of a new tile again at once) and a tile round the view have their
  masks made 12 a frame; only a tile in view made since is done at once.

(In a browser no ring: its buffers are a power of two across, and two tiles more would double
them.)

Gliding at the keys' speed, the slowest frame in a hundred, ms, main's code against this, two
runs of each: 4:1 17 against 17 to 20 (no gain); 2:1 25 against 20; 1:1 31 against 24 to 28;
1:2 21 to 27 against 17 to 18; 1:4 15 to 17 against 13 to 14; 1:8 11 to 13 against 12; the
magnified view 30 either way. The mean at 1:1 half a millisecond more (15.9 to 16.1 - 16.6):
the tiles made ahead. Six tiles ahead a frame measured no better than twelve. Held back as in
play, gliding: 59 a second in every view but 1:1, 55 there (the slowest in a hundred 28 ms).

**Still open**:
- Gliding at 1:1 still hitches: the slowest frame in a hundred 24 to 28 ms against a mean of
  16, 20 at 2:1 against 10.5, 30 in the magnified view. The slowest 1:1 frame still spends
  11 ms on the trees' pieces (a quarter share does not keep up over thick forest) and makes
  30 tiles; by day and in winter the mean itself is over 16.6 ms.

- The step of the zoom, above: the tiles of the steps to either side made ahead, or the old
  step's shown stretched till the new one's are made.
- Rain and snow as the card's, so the frame stays clear in them.
- The browser's build is built and its shaders checked as GLSL ES 100 (`glslangValidator`),
  not run in a browser.

### Phase E - fields as single plants (after draft #319)

(2026-12-06, later: another session built the near part the same day, PR #368 - each crop's
plants one by one in wandering rows, cut from the field pictures, kept as meshes a farm and
drawn from them each frame; from `FIELD_ZOOM` out the tiled picture blurred. What is left of
this phase: the far levels from the same plants, and the plants kept on the card as the trees.)

Each plant its own picture, turned, at a place fixed by a hash of where it stands; its crop
and how grown it is read from the field's own pixels, so sowing and reaping still sweep across
the field. Only the drawing: no rule of the game and no save changes. Kept on the card as the
trees are, far levels from the same pictures. The pictures: cut from the fields' nine painted
today, as the garden's were (`tools/garden_plants.py`), if they cut cleanly - no new PixelLab
generations; else about 25 a picture, some 225.

## What each phase takes away

| | A | B | C | D |
|---|---|---|---|---|
| `world_pass` | beyond the map | the masks | the rest under the painting | |
| the land's textures, the woods' mask | beyond the map | all | | |
| single trees | | all | | |
| `clouds_pass`, `light_pass`, the light's bytes | beyond the map | | all | |
| `cracks_pass` | | with the pieces | | |
| the frame's upload | | | | most |

## Still to measure

- The owner's PC: FRAME RATE, A FRAME and PAINTING at 1x over forest and over open ground,
  running and paused, on the build with PR #361.
- A 16,384 map at 1:8 and on a screen whose ladder reaches 1:16 and 1:32.
- Each phase's gain, as it is built, in this file.
