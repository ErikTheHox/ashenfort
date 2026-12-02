# Side gorges in the valley (plan, 2026-11-30)

Status: the plan, from the owner's answers of 2026-11-30. **Built: phase 1** (2026-11-30;
architecture.md, *a valley's side gorges*), not quite as planned: the line runs on the
straight way from the east range to the floor, kept off the floor's edge, not through the
middle of the rock between the edge and the floor (that dived to the map's edge and back, a
long loop no walker would take); the spur stands beyond where the range is full (lift 0.98),
not where it starts (0.5), which left some openings run together with the mouth's; and
`MAP_TURN` is raised to 7, so a save from before has its map made anew (every layout's: the
turn is one number). A stream often runs down a gorge. What the gorges do, measured with
phase 1 alone (the shares not yet capped): see *Phase 1, measured* below.
**Built: phase 2** (2026-11-30; architecture.md, *A wave in several bodies*), as planned: a
gorge comes after the mouth in a wave's ways, so a wave under 200 comes by the mouth alone,
and a gorge's share is cut to `RAID_GORGE_SHARE_MOST` (a fifth), the rest to the mouth.
**Undone 2026-12-01** (the owner: "make the spawn location random and not fixed on the east
side, this will make the enemy attack different parts of the wall"; asked, "mouth and gorges
equal"): the third and fourth raids come by a gorge, the whole wave, and from the fifth a gorge
leads a wave as often as the mouth and may carry the whole of it, and a wave rises anywhere across its way's opening (military.md, *Skeletons*).
**Phase 3, measured** (below): the code does what was ruled, but with the town at the valley's
start the gorges do not reliably make the player defend more of the wall - the mouth's own
body already strikes two sectors there. What to do about it is the owner's (*Open*, below).
Pictures in [valley-ways/](valley-ways/README.md). The raid trials now measure a wave's breadth
on the march body by body (two bodies from the east were taken for one broad line).

The owner asked: does a wave strike different parts of the wall, or the same spot every wave?
On open land it strikes different parts. In a valley it strikes the same stretch every time,
because the dead have one way in. Side gorges let part of a large wave come down on the town's
flank, so the player has to spread the defence along the wall.

## What was measured (2026-11-30)

Two throwaway headless scenarios (never merged): `wallspread` rebuilds the raid trials' town
(300 houses, a ring of 24 stone wall lengths, four gatehouses, 60 bowmen) for each of 20 waves
of 300 skeletons plus a late raid's others (365 in all). Each wave rises where the game would
send that raid (`wave_bodies`, path rests carried over). The scenario records the wall length
each walker first reaches. `wayscan` finds every map-edge spot from which the dead's far way
(`dead_far`) reaches the town, groups the spots into openings, and follows the way from each
spot to where it comes within 300 px of the wall.

**Open land, 4096 px, seed 1, four map kinds.** The stretch struck hardest moved: 9 to 10
different wall lengths out of 24 over 20 waves, the same length twice in a row 1 to 4 times,
and 21 to 24 lengths each struck by at least one wave. A wave of 300 comes by two ways and
covers 6 to 9 lengths. From wave 4 it can come from any side; from the same side it strikes the
same stretch.

**Valley, 4096 px, seed 1, four map kinds.** One stretch, every wave. The main length never
moved on three maps and moved only between lengths 21 and 2 on the fourth. Waves 0 to 2 were exact copies of each
other; from wave 3 the packs (siege-plan R3) moved the edges of the attack, and its centre by
about 20 degrees at the most. Overlap with the wave before: 72 to 100%.

**Valley ways, 4 kinds x 5 seeds, 4096 and 8192 px, town at the middle or at the start.**
- No side paths. The dead reach the town from the east mouth only. The north and south ranges
  are closed everywhere (`valley_floor`, `VALLEY_RIM`). The west edge is open, but it is the
  safe land the dead never come from (`Layout::ways`: `raid: false`).
- At 8192 px the mouth is often split by rock outcrops into 2 to 5 openings, 32 to 3,300 px
  wide. At 4096 px it is always one opening (1,470 to 1,700 px).
- Every opening's way joins the others in the valley floor before the town: all came within
  about 25 degrees of due east. Rising at another opening of the mouth would not move the
  attack.
- A valley wave never splits. `wave_bodies` splits a wave from 200 strong (`RAID_WAYS_FROM`)
  over the mapped ways, and a valley has one. The ruling "in the same valley the wave is spread
  over the paths that are close, from wave 4" (siege-plan, ruling 4) was built as packs in one
  body's front (R3), and measured above.

## The owner's answers (2026-11-30)

1. **The gorges branch off the mouth.** The dead still enter only from the east (the ruling of
   2026-11-23 and the valley's start text stand). A gorge runs behind the range and comes down on
   the town's flank.
2. **A gorge takes at most 20% of a wave, never the whole army.** Several ways only when the
   wave is large enough.
3. **This plan first (merged), then build.**

## Design

**The fork is at the edge.** A gorge has its own narrow opening in the east range, just north or
south of the mouth, with a rock spur between them. It does not fork from inside the mouth: every
body follows the one field to the hall (`dead_far`, and the tide near the town), so a body that
rises in the mouth takes the shortest way. A fork inside the mouth would carry nobody, or
everybody. With an opening of its own, a body that rises there takes the gorge, as long as the
gorge is its shortest way to the town. Phase 1 measures that this holds on every map.

**Its course.** From its opening the gorge runs west through the east range, then behind the
valley's north (or south) range, beyond the floor's edge, and turns down into the floor
`GORGE_EXIT` (0.06 to 0.16 of the side, by the seed) east of the start. A town near the start
is struck on its north-east or south-east wall. A town built far east of the start may be
struck from the gorge's side, or from behind if the gorge comes down west of it (accepted:
the player picks where to settle).

## Phases (one pull request each: tests, documents, merged when green)

### Phase 1: the gorges (map making, `src/world.rs`)

- `Layout::ways` for Valley: one or two gorges by the seed, on the north or south side of the
  mouth or one on each. Each is a `Way { side: 3, raid: true, road: false }` with a new
  `gorge: bool`, its opening at least `RAID_WAYS_APART` (600 px) from the mouth's middle along
  the edge, with a spur of at least 0.03 of the side between them. Gorges are kept out of the
  rim (`VALLEY_RIM`): when one side has no room, the gorge goes on the other side.
- The mouth stays first in `raid_ways`. The ways are sorted by x, and every way on the east
  edge has the same x, so the mouth is put first explicitly: `wave_bodies` and `raid_bearing`
  take index 0 for the first raids.
- `wall_lift`: the gorge is cut out of the lift along its course, a polyline of three or four
  points (the opening, the inner edge of the east range, behind the side range, down to the
  floor), the same way the mouth is cut (`smoothstep(half, half + WAY_FADE, distance + wander)`).
  Half-width `GORGE_HALF`: 0.035 of the side, never under 130 px (287 px across at 4096, 573
  at 16384), which keeps it clear of the dead's 120 px rock margin (siege-plan R1).
- `World.raid_ways` and `raid_sizes` gain the gorges. Their size is the gorge's breadth, so
  `small` holds (under `RAID_SMALL_WAY`, 20% of the ways' breadth) and the 2 to 4 wave rests
  apply. A `World.raid_gorge: Vec<bool>` marks them for phase 2.
- The course is added to the road lines (`roads` in `World::generate_laid`), so no lake or fjord
  forms in the gorge and the general mountains leave a pass along it.
- Tests: on every map kind x seeds 1 to 5, at 4096 and 8192 px, each gorge is passable to the
  dead (`dead_far` reaches its opening), and the way from its opening comes to the town by the
  gorge: on the gorge's side of the floor's middle, west of the east range.

#### Phase 1, measured (2026-11-30)

`wayscan` (4 kinds x seeds 1 to 5, 4096 and 8192 px, the town at the start): every gorge's
opening is a stretch of the east edge of its own (384 to 416 px across at 4096, 700 to 900
at 8192), with rock between it and the mouth's, and the dead's far way reaches the town from
each. Followed by the far way alone, every way still comes to the town from about 6 degrees:
the gorge comes down into the floor and the way runs on along it to the hall's door.

`wallspread` (4096, the four kinds, seed 1, 12 waves of 365, the town at the start; the shares
as they were, up to 59% by a gorge): a body by the **south** gorge strikes the south-east and
south of the ring (lengths 4 to 6), apart from the mouth's (lengths 18 to 20, the north,
where the floor brings it) - a second front, as wanted. A body by the **north** gorge strikes
the mouth's stretch: the mouth's way already comes to the north face. So a gorge opens a
second front only when it comes down on another side of the town than the floor does.

### Phase 2: never the whole army (`wave_bodies`, `src/sim/dead.rs`)

- A wave under 200 strong (one way) never comes by a gorge: the first way that is not a gorge.
- `RAID_GORGE_SHARE_MOST = 0.2`: once the shares are rolled, a gorge's share is cut to that at
  the most, and what is cut goes to the mouth. With `RAID_BODY_LEAST` (12), a gorge body of a
  small wave walks with the mouth's.
- From 200 strong a wave may split over the mouth and one gorge; from 600, over the mouth and
  two (`RAID_WAYS_FROM`, as now).
- Only valley gorges. The maps of passes keep the play tester's rolled shares ("the smallest path
  can take up to 4x one wave"); their small ways are not gorges.
- The first four raids keep their ways in turn and ignore rests (R2, a walled-map test pins it).
  On a valley the first raids still come by the mouth: for raids 2 and 3, index 1 is a gorge,
  and under 200 it is passed over.
- The war map already marks a skull at each way and says SEVERAL SIDES when a wave comes by
  more than one. In a valley every way is east, so the panel keeps THE EAST.
- Tests: over 200 seeds x waves 0 to 30 x strengths 100, 300, 1,000 and 3,000, no gorge body
  is over 20% (with rounding, a walker), no wave of under 200 has one, and no wave is all gorge.

### Phase 3: measure, document

- Run the wall simulation again on valley maps (4096 and 8192, four kinds, 20 waves). Expected:
  waves of 200 and more strike two sectors of the ring, the hardest-struck length changes from
  wave to wave, and the mouth's stretch takes 80% or more.
- Run `raidtrials` on valley saves with a wave from each gorge: no FAULT lines (above all,
  none stuck in a gorge).
- Pictures of a gorge (the `map` scenario at 4096 and 8192) in `dokumentation/valley-ways/`.
- `gameplay.md` (the valley: a mouth and its gorges, who comes by them), `architecture.md`
  (`raid_gorge`, the share cap), `running.md` (the tests), this plan's status.

#### Phase 3, measured (2026-11-30)

`wallspread` (4096, River plains, seeds 1 to 5, 20 waves of 365, the town at the start), the
code before the gorges against phases 1 and 2 - how many of the ring's 24 lengths were struck
(by 2% of a wave or more) in three waves or more:

| Seed | Before | With the gorges |
|---|---|---|
| 1 | 9 | 11 |
| 2 | 7 | 10 |
| 3 | 8 | 13 |
| 4 | 14 | 11 |
| 5 | 11 | 10 |

- **The first measure misled.** The town in the middle of the map (the first valley runs) was
  struck on one stretch; with the town at the start, where a valley's town stands, the mouth's
  own body strikes two sectors every wave even without a gorge - the north-east (lengths 18
  to 0) and the south-east (3 to 5) - the floor being broad there and the tide taking each
  walker to the nearest of the wall.
- **The gorges, capped at a fifth, mostly feed those two sectors**: wider on three seeds (2 to
  5 lengths more), narrower on two (1 to 3 fewer, the packs' dice). A gorge's body took 11 to
  20% of a wave in about half of the waves.
- `raidtrials` on a two-year valley town (`peaceful`, 4096, seed 1), raids 4, 7 and 9, 300
  and 1,000 strong, every body by the town's ways and the gorges: nobody stuck, none slain
  alone ahead, no line on the march (once each body was measured on its own). Two of the six,
  1,000 strong in three bodies, were strung out by 1 and 5 px of walking over the 210 px
  allowed (1,172 and 1,194 ticks); a wave of one body there was not. The code from before the
  gorges (an older build: not a clean comparison) was strung out by 1,847 ticks at 300.

## Open (the owner's)

The gorges do not yet force a defence of more of the wall. Ways it could, cheapest first:
1. **A larger share**, a third or half from 600 strong: more weight on the sector a gorge
   strikes, but the same sectors.
2. **Gorges that come down further west**, beside or behind the start (`GORGE_EXIT` below
   nought): their bodies would strike the town's north or south side, or its back, which the
   mouth's never reach. This turns against "the safe land to the west" a little.
3. **Leave it**: on a valley the mouth's body already strikes two sectors with the town at
   the start, and moves between them from wave to wave.

## Not planned

- **Rising at other openings of the mouth.** It costs little, but every opening's way joins the
  others before the town (measured above), so the stretch struck would not move.
- **Gorges from the north and south edges.** The owner chose openings in the east range: the
  dead come only from the east.
- **A field of its own for each gorge.** Siege-plan rejected one field per path (memory, and the
  tide takes over near the town anyway). A gorge works with the one field because it is the
  shortest way from its own opening.

## Seen on the way, not fixed

- Waves 0 and 1 (meant to come from the east, `RAIDS_EAST`) at 200 or more on open land get a
  second, randomly placed way. Shares are rolled and sorted by size, so the random way can carry
  most of the wave: seed 1's wave 0 rose 79% from the north. Early waves in play are probably
  under 200, so this may never show. The owner's to judge.
