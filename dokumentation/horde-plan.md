# The horde as a tide (research and plan, 2026-11-29)

Status: the owner has answered the questions (section 9), and all of it is **built** but the
balance (phases 1 to 5: section 10, *As built*, with what was measured after). **How a raid
comes on was changed the same day** (section 11, *The march as a drop*): the owner saw it in
his own town and did not like the long line; **and again** (section 12): the dead wade rivers,
the skeletons go in first, and forty raids at a time are run to see that they hold together.
What comes after it - paths clear of rock, several bodies and ways, packs, the hall, the
bones - is [siege-plan.md](siege-plan.md) (2026-11-29). Still to come:
the balance, played (phase 6, the owner's) - the waves' sizes are untouched, and a broad
front that arrives together is harder to hold. Sections 1 to
8 are the research and the plan as written before any of it was built; where what was built
differs, section 10 says so.

The owner's ask (2026-11-29): "make the enemy swarm the walls like a flow of water, they
should try to match up to the wall, but when they get engaged they will swarm like a flow of
water, try to push them apart, but we want stupid charge against the walls, like a mindless
horde of skeletons. [...] if buildings are targetable and no real enemies to the skeleton then
they go for buildings, npc, if no real threat to them are close. they should try to aim for
large concentrations of military might based on player density but still. if we can make them
engage an entire wall line at the same time that would be optimal, walk close then engage the
entire defense system at the same time like a tidal wave. check for physics and method to do
this."

In short, five things: **a front as wide as the wall**, **all of it arriving at once**,
**flowing like water once engaged**, **mindless**, and **drawn to where the soldiers are
thickest - with buildings and villagers for when no soldier is near**.

## 1. How the dead move today

All of it is `src/sim/dead.rs`; the figures are `config.rs`.

- **One goal.** Every walker follows one flow field, `Game::dead_far`: the way to the *town
  hall's door* over the dead's own costs (`Nav::dead_costs`: every open cell alike, a wall's
  or a moat's cell dear, not shut), made anew every 1,800 ticks. On open ground the field's
  eight directions are smoothed (`smooth_way`).
- **Arrayed on the march.** A raid comes in bands of 25, five abreast, the bands side by side
  24 px apart (`Muster::arrayed`): its width is set by its numbers, not by what it attacks.
  Each walker is pushed sideways to its place across the front, 0.25 px a tick
  (`keeps_rank`).
- **A halt, a horn, a storm.** Within 256 px of the town's works (`RAID_MUSTER`; by squares of
  64 px, `muster_reach`) the raid halts till four fifths and every giant are up, or 1,500
  ticks have passed; at the horn each sets off after a delay worked out from its straight
  distance to the nearest work's middle, so that they come up together (`keep_musters`).
- **Pushed apart.** Each is pushed away from the others within 8 px (`spread`, a grid of
  squares: `Crowd`).
- **Whom they go for.** Every 10 ticks each looks for the nearest villager or soldier within
  48 px - over every villager and soldier on the map (`nearest_prey`) - and goes for that one;
  else it keeps to the field. In the town it goes to the building that pulls hardest (a
  garrison 50, a home 1 for each living there, over the distance: `pulled_to`, over every
  building) and sets it alight.
- **At a wall.** A stone wall stops a skeleton. With a way in for the living somewhere (a
  gate) it follows the field to that gate and batters it. With none (`cut_off`) it crowds in
  front of the nearest giant, which clubs a section down - or, with no giant, climbs over at a
  crawl where it stands (6% of its pace). The bloated burst at the wall; hounds run along it.

So much of the ask is half there already: they are pushed apart, they gather, they storm on a
horn. What is missing is in the first line: **one goal, a point.**

## 2. Measured: a queue, not a tide

`--headless --scenario assault` (running.md): a town hall inside a closed square of stone
wall, 640 px a side, on flat open ground; a wave rises at the east edge, 670 px out. Nobody
defends unless asked for. Every 100 ticks it counts the dead at the wall and how much of the
east face they cover (its forty 16 px stretches).

| Case | East face covered, at most | Within 48 px of its middle, at most | From the first at the wall to half of them / nine in ten | What became of them |
|---|---|---|---|---|
| No gate, 300 skeletons | **15%** | **292 of 300** | 235 / 483 ticks | all over the wall at one spot, 1,600 ticks on |
| No gate, 3,000 | 65% | 2,032 of 3,000 | 325 / 634 | all over at the middle, 2,000 ticks on |
| A gate, 300 | 58% | 117 of the 261 at the wall | 630 / 898 | the first inside some 750 ticks after the first at the wall, the gatehouse battered down; 288 through it |
| A gate, 1,000 | 58% | 268 of 772 | 929 / 1,335 | 832 through the gate |
| A gate, 300, bowmen up on one stretch (27 of a company of 40) | 42% | 33 of 135 | 2,056 / never | 191 shot, 109 through the gate |
| No gate, 300 and four giants | 12% | - | 614 / 2,064 | came to another side of the ring behind the giants (why was not looked into); 212 inside |

(`dokumentation/horde/`: the first and the fourth in pictures, `before_*.png`.)

Against a sealed wall the whole wave walks in **one column** and meets the wall on a sixth of
its face. With a gate it is **a queue**: one file through the gatehouse, a thin line
shuffling along the face to join it, half the wall never touched. A defender needs men at one
spot. And it does not come together: nine in ten take 500 to 1,300 ticks from the first.

The cost, on the same runs (an empty town, one thread for the dead): 0.8 to 1.1 ms a tick
with 300 of the dead, 3.2 with 1,000, **17.8 with 3,000** - five to six times the cost for
three times the dead. A wave of 20,000 would not run.

## 3. The methods there are

- **Flow fields** (a Dijkstra map from the goal, every walker reading its cell): what the game
  has, and what large-crowd strategy games use - the cost is by the map's cells, not by the
  walkers. Emerson's flow-field tiles (*Game AI Pro*, 2013; Supreme Commander 2) add local
  steering on top. Nothing in it says the goal must be one cell: seeded from *every* cell of a
  wall, the same pass gives each walker the way to the stretch nearest it. That is the one
  change that makes a column a front.
- **Continuum crowds** (Treuille, Cooper, Popović, SIGGRAPH 2006): the crowd as a fluid - a
  potential field made anew each step from the goal *and the crowd's own density*, everyone
  walking down its slope. Lanes form, crowds part round each other, and nobody is caught in a
  dead end, since the potential has no pits but the goals. Its weakness is the cost of making
  the field anew every step, and very dense crowds.
- **Aggregate dynamics** (Narain et al., SIGGRAPH Asia 2009): for the dense case - a cap on
  how many a cell holds, and the crowd squeezed sideways where it is full, as water that
  cannot be compressed.
- **The social force model** (Helbing, Molnár, 1995) and **boids** (Reynolds, 1987): each
  walker a particle - a pull toward its goal, a push from its neighbours and from walls. The
  game's `spread` is the push. Helbing, Farkas and Vicsek (Nature, 2000) showed what such
  crowds do at a narrow opening: they clog in an arch before it and come through in bursts,
  slower the harder they press. That is a breach in a wall, and it is wanted.
- **Influence maps** (the usual tool of strategy-game AI): a coarse grid of how much of
  something is near each spot - here soldiers - spread out by a blur; cheap, and read like any
  field.

**The picture that joins them is water.** Give the land round the town a height: zero at the
defences, rising with the walking distance from them. The dead are poured on at the edge and
run downhill. Water does not aim at a point: it meets a dam along its whole length, rises
against it evenly, and where the dam has a hole it pours through - as fast as the hole lets
it, the rest still standing against the dam. Every part of the ask is one property of that
height:

| The ask | In the water picture | In the game |
|---|---|---|
| A front as wide as the wall | The dam is the goal, all of it | One field seeded from every work's face (4.1) |
| Engage the whole line at once | The water stands along a contour, then is let go | The raid halts on the 256 px contour, and the horn's delays are read off the same field (4.2) |
| Flow like water once engaged | It runs downhill, and levels | Down the slope, and aside where it is crowded (4.3) |
| Push them apart | It does not compress | `spread`, as now, and the crowding term |
| Mindless | Water does not plan | No retreat, no going round: each takes the next step downhill |
| Toward the soldiers | The ground dips where they stand | A coarse map of soldiers lowers the height there (4.4) |
| A breach | A hole in the dam | The field made anew round it: the town behind is lower still (4.5) |

## 4. The design

### 4.1 The assault field: the whole defence is the goal

A second field beside `dead_far`, over a window round the town (its buildings' bounds and
600 px more), on the 4 px walking grid, made by the same bucket-queue Dijkstra
(`nav::FieldWork`) with two differences:

- **Many seeds.** Every open cell beside a standing work - a wall's section, a gatehouse, a
  tower, a ballista (`Kind::work`) - starts at 0. With no works at all, every building's edge
  does: an open town is flooded from all sides as it is.
- **The distance is kept** (a `u16` a cell, in walking cost), not only the direction: the
  contours and the arrival times of 4.2 are read off it.

Standing works are *shut* in it, not dear: from outside, the nearest goal is always the
stretch of wall straight ahead, never the hall behind it. Inside the works the same pass
seeds the town's own prizes (4.5).

It changes only when a work is built, breached or pulled down, so it is made on the fields'
threads when that happens and installed at a set tick, as every field is. Beyond the window
the dead come by `dead_far` as now (far off and unseen they still hop eight cells a tick).

### 4.2 Matched to the wall, and all at once

- **Width from the wall, not from the numbers.** When a raid comes within the window, the
  stretch of the 256 px contour that lies between it and the town is measured (the contour's
  cells, sorted by how far to the side of the raid's way they lie - a cross product; no
  angles, so every machine agrees). The raid's width is that stretch, but never thinner than
  one walker every 16 px. Its bands are given up: each walker's place across the front
  (`Muster::slots`, the `across` it already has) is set from that width, those already to the
  left staying left so no two cross. The push that takes them there is the one they have
  today; the march in is long enough for it (a raid rises at the map's edge - 670 px out even
  on the small ground of the measure, where a walker has 1,900 ticks to come 480 px aside).
- **Halting on the contour.** A walker halts where the assault field reads 256 px, to the
  cell - not by 64 px squares. The halted line then has the wall's own shape, whatever that
  is: straight before a straight wall, bent round a corner, drawn in where a tower stands
  forward.
- **The horn by the field.** At the horn each walker's delay is its own walking time to the
  wall, read off the field, against the slowest's. Today's is a straight line to a section's
  middle, which is wrong by half a section's length.
- **After the horn, no ranks.** The rank-keeping that held them stops there. It is also what
  has made them stand for good, more than once (military.md, *The dead stuck on their way
  in*).

From 256 px a skeleton walks 731 ticks to the wall, the armoured 853, the bloated 1,024, a
giant 1,422 - the giants must set off 690 ticks before the skeletons, inside the 900 the horn
allows. Each rank comes 20 ticks behind the one before it (7 px at 0.35 px a tick), so a wave
ten ranks deep breaks on the wall over 200 ticks: ten seconds at the game's own pace. That is
the tidal wave, in figures.

### 4.3 Flowing: down the slope, and aside

After the horn a walker's step is the same every tick: of the nine cells round it, to the one
where **height plus crowding** is least. Height is the assault field. Crowding is how many of
the dead stand in a cell and its neighbours (a grid counted afresh each tick from where they
stood as the tick began, as `spread` reads them), times a weight set so that one more walker
ahead costs as much as one cell's walk: it then steps to the emptier side rather than queue.

- On open ground the slope wins: straight for the nearest stretch of wall.
- At the wall's face every cell is at height nought, so only the crowding counts: they slide
  along the face till it is evenly lined, as water levels against a dam.
- Before a breach they clog and come through in bursts, and those who cannot get in slide on
  along the wall - no rule needed for it.

Evenly matched cells would make them step to and fro; a walker keeps the side it last chose
unless the other is better by a margin, and ties go by its id (as `spread` does today).

### 4.4 Whom they go for: threat first, then the town

- **A soldier within sight (48 px) before anything**, the nearest - as now, but found on a
  grid of where the living stand, not by a pass over every one of them.
- **Shot at from a work**: bowmen up on a wall, a tower's or a ballista's crew within their
  range of it. They cannot be reached, so the *work* is the prey: the walker makes for its
  face and does there what its kind does (4.6). Today the dead walk on past a tower that is
  killing them.
- **Else a villager within sight**; **else the building beside it**, set alight; **else the
  slope.**
- **Toward the soldiers, from afar.** A coarse grid (32 px) counts the soldiers out of doors
  and up on the works, blurred over 100 px, made anew every 20 ticks. It is used twice: when
  the raid's places along the contour are dealt out (4.2), half as many again stand opposite
  where the defenders are thickest - still someone at every stretch; and in the flow it
  lowers the height a little where they stand. A company out in the field so draws a part of
  the wave onto itself.

### 4.5 A breach is a hole in the dam

Inside the works the field is seeded too, lower than the wall's face: the hall, the
garrisons, each home by how many live in it (today's pulls, as starting heights). While the
wall stands whole none of that can be reached and it changes nothing. When a section or a
gatehouse falls, the field is made anew round it (a few milliseconds for a town's window),
and from the hole a valley opens into the town: the dead within some 300 px of it turn and
pour through, as fast as its width lets them (two abreast through a 16 px gap, some two a
second at the game's own pace), and the rest keep to the wall. Once inside they are in an open town, flooded as in
4.1.

### 4.6 At the wall: what each kind does

| Kind | At a standing stone wall |
|---|---|
| Skeletons, the armoured | Climb it where they stand, at the crawl they climb at now (a 16 px wall in some 760 ticks; since later that day 400 ticks at its foot and then over it at a walk, [military.md](military.md)) - today only when the wall has no way in at all; a gatehouse they batter, as now |
| Giants | Club the section before them, as now - but each its own stretch, spread along the front, so several breaches open |
| The bloated | Burst at it, as now |
| Hounds | Along it, as now; through a breach first of all |
| Necromancers | Stay at the contour |
| Crows | As now: they have their own way to the soldiers already |

## 5. Does the physics hold?

- **Room at the wall.** A walker takes 8 px of face. A 640 px face holds 80 in its first
  rank: 300 are four ranks deep, 3,000 forty. The crowding term keeps the ranks behind from
  pushing into the first.
- **Never stuck.** A Dijkstra field has no pit but its goals: from every cell that can reach
  the defence at all, some next cell is lower. Crowding moves and so can only hold a walker
  for a moment. Where the field does not reach (an island, a pocket) the walker falls back on
  `dead_far`. `tests/dead_stuck.rs` and `tests/pathing.rs` stay as they are and must pass.
- **The same on every machine.** The fields are whole numbers; the counts are whole numbers;
  nothing is worked out with angles; ties go by id. Each walker reads only how things stood
  as the tick began, so the order they are stepped in does not matter - which is also what
  lets them be stepped on every core.
- **Under fire.** A tower's bows reach 175 px: the wave is under them for 500 ticks, all
  along the wall at once and not one column after another. The same arrows are spread over
  the whole front. **This makes a wave of the same size a good deal harder to hold** - the
  waves' sizes will want looking at again (section 8).
- **Where they gather.** At 256 px they stand inside a ballista's reach (270 px) for up to
  1,500 ticks. Today too; question 4.

## 6. What it costs

Today's cost grows faster than the dead do (section 2) because each walker looks over the
whole town: every villager and soldier for its prey, every building for what pulls it. The
tide reads fields instead:

| Part | Work | When |
|---|---|---|
| The assault field | The window's cells once: some 600,000 for a large town, about 80 ms on a field thread (the hall's map-wide field: 16.7 million cells in 2.2 s) | When a work is built or falls |
| Crowding | One count a walker | Each tick |
| A step | Nine cells read (today's smoothed way reads twenty-five) | Each tick |
| Prey | The squares round the walker on the grid of the living | Every 10 ticks |
| Soldiers' map | 4,000 cells for a large town | Every 20 ticks |

All of it is by the walker, none by walker times town. A target, to be measured on the
owner's 24 threads once it is built: 5,000 of the dead in under 2 ms a tick, 20,000 in under
8. (Running at ×8 and 60 frames a second wants 2.7 ticks a frame.)

## 7. Phases (one pull request each: tests, documents, pictures)

0. **The measure** - done: the `assault` scenario and the table in section 2. Each phase
   below is held to it, and a test is made of its figure.
1. **A front as wide as the wall, all at once** (4.1, 4.2): the assault field; the raid's
   width from the contour; halting on it; the horn by it. *Held to:* no gate, 300 - the east
   face 80% covered (15% today), nine in ten at the wall within 250 ticks of the first (483).
2. **The flow** (4.3, 4.6): down the slope and aside after the horn; climbing where they
   stand; no ranks after the horn. *Held to:* a gate, 1,000 - no more than a quarter of those
   at the wall within 48 px of the gate (a third to nearly half today), 80% of the face
   covered.
3. **Threat first** (4.4): prey by rank, the grid of the living, the shooters' work as prey,
   the soldiers' map. *Held to:* forty bowmen on one stretch - half as many again of the dead
   before it as before the rest, the face still 80% covered.
4. **The breach** (4.5): the field anew when a work falls; the giants along the front.
   *Held to:* a section knocked out mid-assault - the dead within 300 px through it, the rest
   still on the wall; none standing still.
5. **Speed**: the dead stepped on every core, the passes over the whole town gone. *Held to:*
   the figures of section 6, on the owner's machine.
6. **The balance, played**: the waves' sizes against the broad front, on the peaceful town
   with the debug tools (F8), and with two unattended towns as before. The owner's.

Each phase can be tried in a minute: load the peaceful town, place a wall with instant
build, raise the companies with instant garrison, spawn a wave from ENEMIES.

## 8. Risks

- **Harder, at once.** A broad front that arrives together splits the defenders' fire and
  finds every unmanned stretch. With today's sizes towns will fall earlier. Phase 6 is not
  optional, and phases 1 to 4 should each be played before the next.
- **The dead standing for good.** The fault this code has had most. The field cannot cause
  it (section 5), but the halt and the places across the front can, as they have: the halt
  keeps its 1,500 ticks' end, and a walker that cannot come to its place gives it up.
- **Walled maps.** In the valley the wall may run from range to range, a couple of thousand
  pixels: one walker every 16 px there takes 125 and more, so early waves stand thin, or
  short of the whole wall (question 3).
- **Saves.** The new fields are made anew on loading, as the others are; `Muster` keeps its
  shape, so a save made in the middle of a raid loads.

## 9. Questions for the owner (the recommended answer first) - answered 2026-11-29

The owner: "1, yes they climb. 2. just another stretch of the wall. 3 never thinner than 16
px. 4 yes 30px outside ballista range. 5 just a slight pull, a wall and soldiers should not
really differ, if a wall then that is a good target, but if there is a straight line to town,
enemies should not go out of their way to hit it, part of the horde yes, but not all, straight
line to town part will go to town." So: 1 climb everywhere; 2 no; 3 one every 16 px at the
thinnest; 4 gather, 300 px out (a ballista reaches 270); 5 a slight pull only - and a wall is
stormed by those it lies before, never sought out.

1. **At a standing stone wall with no hole in it, do skeletons climb?**
   *Climb it everywhere, at a crawl* (recommended): it is what they do today when a wall has
   no way in, and it is what gives a broad front something to do - the soldiers on the
   walkway cut them down as they come over. Or: only giants and the bloated open a wall, and
   skeletons stand before it till they do.
2. **Does a gatehouse still draw them from afar?**
   *No* (recommended): it is one more stretch of the face, battered by those who come to it -
   300 of them are through it within 800 ticks as it is. Or: as now, the whole wave to the gate.
3. **How thin may the front stand?**
   *Never thinner than one every 16 px* (recommended): a small wave takes a part of a long
   wall, a large one all of it. Or: always the whole wall, however thin.
4. **Do they still gather before they charge, and where?**
   *Yes, just outside a ballista's reach* (recommended: 288 px, not 256), 1,500 ticks at the
   most. Or: as now, inside its reach. Or: no gathering at all - straight in as they come.
5. **How hard are they drawn to the soldiers?**
   *Half as many again opposite the thickest defence* (recommended): the whole line is still
   engaged. Or: evenly along the wall. Or: as much as onto the strongest point alone.

## 10. As built (2026-11-29)

`src/sim/tide.rs`, and in `src/sim/dead.rs` the formation (`Muster::fronted`), the halt
(`at_muster`), the horn (`keep_musters`) and the step (`step_skeleton`); architecture.md, *The
tide*, says how; military.md, *The tide*, what the player sees. Where it differs from the plan:

- **The town is the goal, not the works' faces alone** (4.1). The owner's fifth answer: with a
  straight line to the town nobody goes out of the way to hit a wall. So the height is how far
  it is *into the town* - the ground behind its walls, or about its buildings' doors - and only
  a wall that shuts the town off is a dam, its foot at one height all along. A wall that shuts
  nothing off hardly counts: it is climbed where it lies across the straight way, and passed
  where it does not. (Tried first with such a wall dear to cross, as on the way to the hall:
  the whole raid walked round its ends - too clever for a mindless horde.)
- **The raid's width from the town's breadth** seen from where it rises (4.2), not from the
  contour: simpler, and the same for a walled town.
- **A straight charge** (4.3): on open ground each goes straight for the nearest of the town
  or of the wall's foot, as the crow flies (`Tide::aim_at`). The field's own eight ways run
  together into lines before every corner and bump of the town's edge - a first cut came on in
  as many files as the town had houses, in blocks with gaps before a wall's stairs. The
  crowding term of 4.3 is not built: with the straight charge the wave lines the wall evenly
  as it is (below), and `spread` does the rest.
- **The halt is short of the works and of the houses alike** (4.2): short of the works alone,
  the wings of a front broader than a wall walked on into the town while its middle waited.
- **A hole draws from 256 px** (4.5; `TIDE_WALL`), about what a wall takes to climb.
- **Giants** (4.6): spread along the front by the formation; the skeletons step out of a
  walking giant's way (they were driven on before it), and a giant gives way to giants alone
  (it could not get through the ranks waiting for the horn). Necromancers still walk with the
  raid; staying at the contour is not built.

- **Speed** (section 6, phase 5): the three things that grew with the town or the raid are
  gone - a map of lists for the push apart, a look over every building for the one beside each
  of the dead at a wall, a look over every building each tick by each one standing idle in
  the town - and the living and the dead are found by square. The push apart and the
  footsteps are shared out over the cores; the step itself is not yet.
- **Whom they go for** (4.4, phase 3): a soldier in sight before a villager; a tower or a
  ballista before the town is part of the town's ground (a door, as a house has), so it is
  gone for and burnt, not walked past - simpler than making the shooters' work the prey of
  those it shoots at, and the same to see; and the pull toward the soldiers is the owner's
  "slight" one: no places dealt out along the front by where the defenders stand, only each
  walker's charge bent by up to a seventh of its step toward where they stand thickest within
  some 250 px (`tide::Might`). Forty swordsmen on one stretch draw 113 of 300 to it, against 92
  to the stretch opposite. The grid of the living for finding prey is phase 5's.

Measured again, the same scenario (`assault`; pictures in `dokumentation/horde/`):

| Case | East face covered, at most | Within 48 px of its middle, at most | From the first at the wall to half of them / nine in ten | What became of them |
|---|---|---|---|---|
| No gate, 300 skeletons | **100%** (15%) | 40 of 300 (292) | **59 / 93** ticks (235 / 483) | all up on the wall at once, over it 800 ticks on |
| No gate, 3,000 | 100% (65%) | 428 of 3,000 (2,032) | 173 / 296 (325 / 634) | all over |
| A gate, 1,000 | 100% (58%) | 141 of 1,000 (268 of 772) | 107 / 184 (929 / 1,335) | over the wall all along; the gatehouse battered down 900 ticks on, a stream through it |
| A gate, 300, bowmen up on one stretch (27) | 98% (42%) | 39 | 53 / 95 (2,056 / never) | 129 shot (191), 171 over the wall (109 through the gate) |
| No gate, 300 and four giants | 100% (12%) | 39 | 391 / 421 after the first few; the wave and the giants within 100 ticks | each giant at its own stretch, 170 px apart |
| No gate, 300, a section knocked out as they arrive | 100% | 39 | 59 / 93 | 53 through the gap, 247 over the wall |
| A wall before a third of the town's breadth, 300 | 95% of the wall | - | - | 109 over the wall, 191 past it to the town |

The cost on these runs, after phase 5 (architecture.md, *The dead by the thousand*): 0.6 ms a
tick with 300 of the dead, 1.5 with 1,000, 3.1 with 3,000 - in step with their number, a
microsecond each (0.8 to 1.1, 3.2 and 17.8 before any of this). What section 6 set as a
target - 5,000 under 2 ms, 20,000 under 8 - is for the owner's 24 threads and is not met by
the figures of this laptop (some 5 and 20 ms by the same count): the push apart and the
footsteps go on every core, which this machine under WSL does not reward, and each of the
dead's own step is still taken in its turn (the next thing to share out, if it is wanted).

On a real map (the `wave` scenario on the peaceful town: 767 people, 443 buildings, 7 towers,
no walls, an 8,192 px map): the tide's window is 3,096 by 3,168 px and is made in some 100 ms
on a thread of its own; 300 from the east halt in one long line along the town's own outline,
300 px out, storm 250 ticks after the last came up, and are all in the town 1,250 ticks after
the horn, none left standing on the way; 600 and three giants from the south the same, at the
giants' pace (the horn a day after they rose). 2.0 to 2.8 ms a tick, the town's own life in
it. One fault it found: four skeletons pushed one another into a pond and stood there
(architecture.md, *The tide*, `spread`).

**It is harder to hold**, as section 8 said it would be: with 27 bowmen on one stretch of the
wall, 171 of 300 got over it where 109 got through the gate before. The waves' sizes have not
been touched (phase 6, the owner's).

Known limits: a town inside two rings is stormed as a tide at the outer one only - once behind
it, the dead go for the inner one as they did before, by its gatehouse; the tide is made for
the buildings within 4,096 px of the hall (east-west and north-south), a town broader than
that is come at by the way to the hall beyond it.

## 11. The march as a drop (2026-11-29, later the same day)

The owner, of a raid on his own town - a wall across a gap between a mountain and a lake, the
dead coming over a stream by its bridge: "they line up in a strange angel, follow the river, if
its a mountain they will do the same. i want a nice flow of the enemy trops, then creating this
strange line, if the line was the shape of the wall, i could see a reason, but whn they run
over a bridge they should all continue straight toward the wall and then spread out, still
bunched and not individuals on a long line. more like a shape of a drop that expands toward
the wall, maybe some groupings, think out why we get this strange line that intersects with
mountains and rivers".

**Why the line.** Section 10's front was as broad as the town *from the moment the raid rose*,
and thin where the raid was small (question 3: never thinner than one every 16 px). His raid
was 99 dead: one rank, 1,552 px from end to end. And the front was a **ruler**: each walker
kept to a place across *the way the raid's middle was heading*, the middle that of all of
them. So the line lay across whatever land the middle was passing - over the stream, up
against the mountain, 400 px longer than the gap the wall stands in - and turned with every
bend of the way, at an angle that had nothing to do with the wall. It took the wall's shape
only once it stood, 300 px out; and standing, every rank closed up to that one line.
(`march_before_99.png`.)

**What it is now** (`dead::Muster::fronted`, `dead::Fold`, `Game::room_before`, `mustered`):

| | Till then | Now |
|---|---|---|
| The front | As broad as the town; a small raid one walker every 16 px | **Deep before broad:** `RAID_DEEP` (5) ranks at the least, 8 px apart - only a raid with the numbers fills the breadth; no fewer abreast than twice the square root of their number; in groups, a 16 px gap after every so many files |
| On the march | That front, from where it rose | **A column:** as many abreast as the square root of its number (no deeper than 24 ranks) - the front folded, each slice's files one behind another |
| Before the town | The same | **It opens like a drop:** each walker from the column's place to the front's over the last stretch before the halt (2 px of the way for each px the outermost steps aside, 480 px at the most), by how far it has to go itself - the head before the tail |
| How broad | The town's buildings, across the line to the hall | No broader than **the open ground where it halts**: the stretch of the halt's line unbroken by water and rock, through where the raid's way meets it; and as it opens it moves aside as far as it needs to stand clear of what is close on one side |
| The halt | All ranks on the one line, 300 px out | Each rank its own depth further out: **ranks, one behind another**, the first on the line (a giant too: the slowest, it has the longest walk from there) |

**Measured** (`tests/raid_march.rs`: the square of wall 640 px a side, the wave risen 1,700 px
east of it):

| | Broad on the march | Deep on the march | Broad at the horn | Deep at the horn |
|---|---|---|---|---|
| 99 | 54 px | 92 px | 163 px | 48 px |
| 300 | 108 px | 119 px | 472 px | 55 px |
| 1,000, the ground before the wall 400 px broad between rock | 127 px | 263 px | 400 px | 131 px |

Opening, the 300 stood 248 px broad at their head and 123 at their tail. Against the sealed
wall (the `assault` scenario) 300 still take 88% of its face, nine in ten of them within 93
ticks of the first (100% and 93 with the broad front); a thousand before the gated wall take
all of it. A tick costs what it did (0.80, 1.78 and 3.39 ms with 300, 1,000 and 3,000 dead;
0.74, 1.66 and 3.30 before).

**In the owner's town** (`raidmap` scenario on his save: `march_after_99.png`,
`march_after_1000.png`): the 99 cross the bridge, march as a body some 80 px across, open
before the halt's line and stand there 184 px broad in five ranks. A thousand cross as one
mass, fan out from the bridge and stand along the halt's line - the wall's own shape - from
the mountain's foot down, nine ranks deep, 1,168 px of ground between the mountain and the
lake found for them (1,736 px as broad as the town: up on the rock).

**A raid on its way when a save was written** by a build before this is given its new front
when the save is loaded, if it has not halted yet (`Muster::shaped`).

**What it does not do.** The opening front is still a straight line across the way the raid
is heading, moved aside as a whole: it takes the wall's curve only as it halts, rank by rank.
A raid with giants still outruns them on a long march, halts and waits for them (1,500 ticks
at the most) - as before. And the groups are gaps in one front, not bodies that go for
stretches of their own.

## 12. Rivers, who goes first, and the raid trials (2026-11-29, the same day again)

The owner: "run tests for end game, check that the enemies holds together before they hit the
wal, run tests, simulations. I say that we make the enemy be able to walk rivers, but not
lakes, they will just be slow like in the moats. walls needs to be build over the rivers now.
make it so, the wall gate needs to be stone. then run the simulatiosn check that enemies hold
togher so no enemy runs ahead and dies alone, make sure they dont ahve strange lines, crows
the mountains, dont get stuck. run may simulatiosn for this." And while it was being done:
"giants can keep there speed threw rivers, or just like 20-25% slower"; "high end units should
not go first ... make the base skeleton hit the meat grinder first"; "make sure that moat
works, that they can traverse them"; "the skeletons can keep the same speed as the giants
stay with them while getting closer".

**What was changed**

| | Till then | Now |
|---|---|---|
| Rivers | Crossed by bridge alone (a stream up to 6 px waded) | **The dead wade a river** - water up to 48 px across, shallow or deep, at 30% of their pace; a giant at 78% of its own. A lake stops them, its rim and its ends too: a river is a channel (`nav::narrow`, `RIVER_COURSE`). Soldiers and villagers keep to the bridges. A town's wall has to go over its rivers (it may: up to 60 px) |
| The gatehouse | Timber towers, 15 wood | **Of stone**, the wall's own masonry: 30 stone, no wood; a skeleton climbs its towers as it does the wall, and batters its leaves as before |
| A moat | Its muddy banks stopped the dead: of 300 before a moated wall some 250 stood on the outer bank | **Waded**, by all of them (`walled`, `moat_bank`) |
| The march | Each held to the middle of all: the skeletons were before the town 1,500 ticks ahead of a giant, waited their time out and stormed without it | **It keeps to its slowest** (`Front::slow`): a raid with giants marches at their pace and comes before the town together |
| Who goes first | The slowest set off first at the horn, so that all came to the walls at once - a giant walked the 300 px before everyone; the armoured stood in the first ranks | **The skeletons**: in the first ranks; the armoured, the giants, the bloated and the necromancers behind them; on the march a giant goes four ranks behind the column's head |
| After the horn | Each at its own pace | **As one, at the pace of its slowest** (`Game::hurry`): the skeletons no faster than the giants, some 200 ticks' walk ahead of the rest - at the wall first, the giants right behind them. Twice as long over the last 300 px for a raid with giants, under the bows the whole way |
| The halt | A walker could be pushed inside the line; the horn waited for the last giant to the pixel | Nobody is pushed inside it, and one pressed in steps back out; a giant within 100 px of its place is not waited for |

**What the trials found** (`raidtrials`: `running.md`). Forty raids at a time - 300 and 1,000
skeletons with what a late raid brings (a fifth as many armoured, giants, the bloated,
necromancers) - on twelve maps made for it, three of each kind, a walled and garrisoned town
of 1,700 on each, and on the owner's two saved towns from all four sides. Each fault below
was found by them, in this order, and is mended:

1. **The horn after the whole wait, in every raid with a giant.** The skeletons outran it.
   Hence *it keeps to its slowest*; and the giants hurry to their place while a raid just
   risen forms up (`Front::hurry`), where else all of it stood there a thousand ticks.
2. **A raid that never came** (Fjord coast, seed 3: 13,000 ticks before a stream). Its giant
   in the water went two steps on and was pushed three back by the step aside toward its
   place in the front - and the raid was keeping to its giant. The step aside is no longer
   made while a walker wades or climbs, nor straight back against its own way.
3. **Seventy of a thousand inside the halt's line before the horn.** The step aside is across
   a straight line and the line bends with the wall; and the press behind pushes the first
   ranks in. Neither now.
4. **A tenth of a raid gone into the town alone, in the owner's town.** The rim of every lake
   passed for a river (a run through it, cutting the shore's curve, is as short as a river is
   broad): they waded along the shores, stood in the water where no way led on, were taken
   for arrived, and went on by themselves. A river is a channel now.
5. **The horn after the whole wait again, a thousand before the owner's town.** One giant,
   bound for the far wing of the front and walking aslant, was the one waited for.
6. **Moats** (the owner asked): not waded at all, but for a trickle.
7. **Sixty-five of a thousand 40 px inside the halt's line again** (the owner's peaceful
   town, from one side). The step back out (3) went against the way a walker charges, which
   is the way to the work its way leads to - not always the nearest of the town; there it
   led further in. It goes up the tide's measure of how far the town is now.
8. **A giant a thousand ticks behind its raid at the wall.** The owner, told of it: the
   skeletons keep the giants' pace. After the horn the raid comes on as one.

**The last forty**, on this branch's code before main's margin from rock and water came into
it (the picture of one: `horde/trial_east_1000.png`).
None with a fault. Every raid is together as the horn blows - at the least 98 in a hundred of
it within 250 px of the halt's line. The horn comes 134 to 506 ticks after the first halted
for a raid of 300, 437 to 1,500 for one of a thousand (the whole wait twice, both before the
owner's town: below). The first tenth is at the works 1,068 to 1,306 ticks after the horn -
300 px at a giant's pace - and nine in ten 245 to 548 ticks after that tenth. Of the 31,680
that came in the forty raids, two were ever 40 px inside the line before the horn, five were
slain before it, and eight alone ahead of their raid (six of them in one, the thousand from
the south of the owner's town). None stood on rock, in water the dead do not wade, or stuck;
none marched as a line. A tick cost 3.8 ms with 365 of them and 6.8 ms with 1,219, on the
ARM64 laptop, the town and its garrison with it.

| Town | From | Skeletons | Horn after the first halted | Together at the horn | At the works after the horn: a tenth, nine in ten | Inside the line before the horn | Slain: all, before the horn, alone ahead | Left, in the town | Held up on the way |
|---|---|---|---|---|---|---|---|---|---|
| The owner's town | east | 300 | 367 | 361 of 365 | 1,275, 1,520 | 0 | 214, 0, 0 | 151, 145 | 0 |
| The owner's town | east | 1,000 | 1,500 | 1,210 of 1,219 | 1,252, 1,800 | 1 | 585, 0, 0 | 634, 620 | 0 |
| The owner's town | south | 300 | 485 | 357 of 364 | 1,101, 1,515 | 0 | 40, 1, 0 | 325, 325 | 0 |
| The owner's town | south | 1,000 | 514 | 1,205 of 1,217 | 1,068, 1,501 | 0 | 53, 2, 6 | 1,166, 1,161 | 1 |
| The owner's town | west | 300 | 506 | 365 of 365 | 1,125, 1,519 | 0 | 6, 0, 0 | 359, 358 | 0 |
| The owner's town | west | 1,000 | 1,225 | 1,219 of 1,219 | 1,140, 1,561 | 0 | 30, 0, 0 | 1,189, 1,184 | 0 |
| The owner's town | north | 300 | 355 | 359 of 365 | 1,277, 1,528 | 0 | 244, 0, 0 | 121, 115 | 0 |
| The owner's town | north | 1,000 | 1,500 | 1,210 of 1,219 | 1,259, 1,803 | 1 | 616, 0, 0 | 603, 590 | 0 |
| His peaceful town | east | 300 | 438 | 365 of 365 | 1,140, 1,516 | 0 | 9, 0, 0 | 356, 355 | 0 |
| His peaceful town | east | 1,000 | 890 | 1,218 of 1,219 | 1,099, 1,516 | 0 | 17, 0, 0 | 1,202, 1,200 | 0 |
| His peaceful town | south | 300 | 494 | 365 of 365 | 1,124, 1,511 | 0 | 9, 0, 0 | 356, 355 | 0 |
| His peaceful town | south | 1,000 | 783 | 1,216 of 1,217 | 1,148, 1,624 | 0 | 31, 2, 1 | 1,188, 1,186 | 13 |
| His peaceful town | west | 300 | 274 | 364 of 365 | 1,306, 1,598 | 0 | 4, 0, 0 | 361, 360 | 0 |
| His peaceful town | west | 1,000 | 785 | 1,212 of 1,219 | 1,146, 1,558 | 0 | 14, 0, 0 | 1,205, 1,203 | 0 |
| His peaceful town | north | 300 | 438 | 365 of 365 | 1,138, 1,517 | 0 | 14, 0, 0 | 351, 350 | 0 |
| His peaceful town | north | 1,000 | 941 | 1,217 of 1,219 | 1,103, 1,525 | 0 | 31, 0, 0 | 1,188, 1,183 | 0 |
| Fjord coast 1 | east | 300 | 134 | 362 of 365 | 1,144, 1,530 | 0 | 3, 0, 0 | 362, 362 | 0 |
| Fjord coast 1 | north | 1,000 | 1,183 | 1,209 of 1,219 | 1,118, 1,591 | 0 | 152, 0, 0 | 1,067, 1,058 | 0 |
| Fjord coast 2 | south | 300 | 194 | 363 of 365 | 1,149, 1,552 | 0 | 51, 0, 0 | 314, 313 | 0 |
| Fjord coast 2 | east | 1,000 | 602 | 1,218 of 1,219 | 1,158, 1,608 | 0 | 3, 0, 0 | 1,216, 1,216 | 0 |
| Fjord coast 3 | west | 300 | 331 | 365 of 365 | 1,138, 1,523 | 0 | 31, 0, 0 | 334, 333 | 0 |
| Fjord coast 3 | south | 1,000 | 437 | 1,211 of 1,219 | 1,159, 1,626 | 0 | 85, 0, 0 | 1,134, 1,129 | 0 |
| Highlands 1 | east | 300 | 142 | 364 of 365 | 1,143, 1,525 | 0 | 2, 0, 0 | 363, 362 | 0 |
| Highlands 1 | north | 1,000 | 633 | 1,219 of 1,219 | 1,186, 1,662 | 0 | 206, 0, 0 | 1,013, 1,008 | 0 |
| Highlands 2 | south | 300 | 301 | 362 of 365 | 1,149, 1,563 | 0 | 43, 0, 0 | 322, 321 | 0 |
| Highlands 2 | east | 1,000 | 627 | 1,218 of 1,219 | 1,149, 1,585 | 0 | 131, 0, 0 | 1,088, 1,087 | 0 |
| Highlands 3 | west | 300 | 269 | 365 of 365 | 1,144, 1,518 | 0 | 164, 0, 0 | 201, 200 | 0 |
| Highlands 3 | south | 1,000 | 647 | 1,216 of 1,219 | 1,128, 1,615 | 0 | 113, 0, 0 | 1,106, 1,101 | 0 |
| Lake land 1 | east | 300 | 182 | 364 of 365 | 1,141, 1,525 | 0 | 2, 0, 0 | 363, 362 | 0 |
| Lake land 1 | north | 1,000 | 704 | 1,212 of 1,219 | 1,171, 1,647 | 0 | 115, 0, 0 | 1,104, 1,099 | 0 |
| Lake land 2 | south | 300 | 277 | 360 of 365 | 1,169, 1,530 | 0 | 59, 0, 1 | 306, 302 | 0 |
| Lake land 2 | east | 1,000 | 444 | 1,219 of 1,219 | 1,135, 1,612 | 0 | 82, 0, 0 | 1,137, 1,134 | 0 |
| Lake land 3 | west | 300 | 229 | 361 of 365 | 1,136, 1,514 | 0 | 4, 0, 0 | 361, 360 | 0 |
| Lake land 3 | south | 1,000 | 560 | 1,215 of 1,219 | 1,190, 1,671 | 0 | 0, 0, 0 | 1,219, 1,215 | 0 |
| River plains 1 | east | 300 | 160 | 365 of 365 | 1,145, 1,524 | 0 | 1, 0, 0 | 364, 364 | 0 |
| River plains 1 | north | 1,000 | 581 | 1,216 of 1,219 | 1,142, 1,605 | 0 | 147, 0, 0 | 1,072, 1,064 | 0 |
| River plains 2 | south | 300 | 153 | 362 of 365 | 1,144, 1,492 | 0 | 53, 0, 0 | 312, 309 | 0 |
| River plains 2 | east | 1,000 | 628 | 1,219 of 1,219 | 1,144, 1,599 | 0 | 3, 0, 0 | 1,216, 1,216 | 0 |
| River plains 3 | west | 300 | 202 | 362 of 365 | 1,159, 1,544 | 0 | 37, 0, 0 | 328, 327 | 0 |
| River plains 3 | south | 1,000 | 740 | 1,207 of 1,219 | 1,145, 1,644 | 0 | 32, 0, 0 | 1,187, 1,184 | 145 |

(*Held up*: stood still 1,500 ticks on the way and came on - at a narrow place, behind the
raid's slowest. *Left, in the town*: when the following ended, 3,000 ticks after the horn;
the owner's town shoots half a thousand down from the east and from the north and next to
none from the south and the west; the made-up towns have twenty bowmen a side, his peaceful
town nobody.)

**And sixteen again, after main's margin from rock and water was merged in** (siege-plan R1,
the same day: the dead's ways keep clear of both, and a front stands clear of them - narrower
before a mountain or a shore, and so deeper): the owner's town from all four sides, 300 and a
thousand, and the thousands on the eight maps of seeds 1 and 3. None with a fault. Together as
the horn blows: 1,207 and more of 1,219, 361 and more of 365. One was ever inside the line;
none stuck, on rock or in water; five slain alone ahead of their raid at the most. The
arrival is longer for the deeper fronts - nine in ten of a thousand on the maps 467 to 740
ticks after the first tenth (245 to 548 before), which is 133 px of raid at a giant's pace
at the most. The trials measure a strung-out arrival by that length now - 210 px at the pace
the raid storms at, not 600 ticks, which were 210 px at a skeleton's pace when a raid
stormed at that.

**Looked into and left** - *the horn after the whole wait, a third of a thousand in one bunch
where the column came to the line* (the owner's town, from the east and from the north).
Three mendings were tried and taken out again, none of them changing it: a step aside that
goes along the halt's line where it would lead inside it; those near the line going along it
to their places at their own pace; a step aside into a cell whose way turns by one step of
the eight (that one slowed the march by a thousand ticks). A probe of the raid 1,400 ticks
after its first halted showed nothing refusing anyone's step: 252 of 1,219 were on their
places, 949 within 150 px short of theirs and 300 px aside of them in the mean, 18 further
off. The front it is given there is 1,296 px broad along a line that bends like an S, and
stands 426 px aside of where the column comes to it, a mountain on the one hand; and the
raid, at its giants' pace, is a column that takes the whole wait to close up. So the horn
blows on the time, with the raid together - in a bunch, not on its places - and it storms as
one. The trials no longer call that a fault: they count how many are within 250 px of the
line as the horn blows, and it is one when fewer than four in five are. (Nor do they call
one of the dead at a building or a site going up stuck - it is striking it - nor one that
stood still on the way and is walking again when the following ends: the last of a column,
late.) What would make it
stand to its places: a front no broader than it can open into on the way (a breadth's cap),
or a longer wait for a raid with giants (`RAID_MUSTER_TICKS`).

**Still so.** The opened front of a large raid is a straight band until it halts (it takes the
line's shape rank by rank as it stands); on a way with a narrow place - between two outcrops
of rock, over a stream - the raid stands while its slowest come through, a thousand ticks and
more (the trials print how many were so held up; it is not counted a fault when they all come
on). Hounds and crows run free, as they always did. A necromancer stands by the fallen while
it has them to raise, and is not counted stuck.

## 13. The wide berth (2026-12-01)

The owner, on the valley map: "check why the enemy walks into the mountains, and then drag the
army along the mountain ... it would be better if they walked in the forest, even if it is
slower, keeping away from the mountain should be promoted ... with large enemy forces, they
drag on the mountain walls ... try to make them walk quite some distance so the army does not
scrape the walls but have quite some free space to the mountains even from the enemy npcs
that are at the boundary of the death ball ... when they get closer to our fortification then
they can go toward the gathering point on the wall section they want to attack". And:
"testing different method and scoring how cleanly they walk and not hitting lakes/mountains";
"create a valley like S curved, 2 lakes ... close to north and one to the southern mountain
wall"; "passing through gorges is important, that shall not change, just the placement in the
valley".

**Why they scraped.** The dead's ways kept 12 px off rock (section 12, siege-plan R1) and the
forest costs them no more than grass, so the way ran 12 px off the inside of every bend. A
marching column is as many abreast as the square root of its number or a 24th of it, the more
- 42 files, 336 px, for a thousand; 125 files for three thousand, more than a valley's
breadth - so with its middle on that way its flank lay on the rock, and the push to their
places held it there.

**The trial.** `--scenario svalley`: the S valley (`headless::s_valley_town`) - a map 4,096 px
across, all mountain but a basin in the west with a walled town and a valley 460 px broad in
one whole S from it to the east edge, two lakes against its north wall and one against its
south each taking a third of its breadth, an 80 px gorge near the way in; variant 2 mirrored.
A mixed wave of 300, 1,000 and 3,000 from the east, all of the map in sight (out of sight and
far out the dead are hurried on in one file, so the march was not walked at all: a run with
nothing in sight said "fine" of what a player watching would call scraping). For each: how
many walkers ever stood beside rock or a lake on the march, and the scrape score - the
share of walker-ticks within 8, 16 and 32 px of rock or a lake, 4, 2 and 1 times. Both count
only where the land left room to keep off (a cell 48 px clear within 80 px): in the gorge a
touch is no fault of the way. A picture of the whole march (`svalley_V_N_trail.png`, touches
in yellow); maps every `AF_EVERY` ticks. The raid trials take `--layout valley`, `AF_SEEN=1`
(all in sight) and `AF_FROM`, and print the score too.

| method | S valley: score, walkers touching (of 8,600) | valleys of the trials: score, faults (of 12) |
|---|---|---|
| as it was | 94.0, 15,174 | 17.3, 5 |
| a wider margin (24 or 32 cells), the flank not pushed across into it | 18.0 to 15.4, 5,256 to 4,576 | - |
| and the flank steps off it (12 to 24 cells, 0.15 to 0.3 px a tick) | 8.1 to 3.1, 1,507 to 374 | 0.2, 7 |
| as built: the berth no wider than the pass, measured to rivers too | 3.3, 441 | 0.2, 5 |
| the same, milder (24 cells, 60 more at most, the flank 16) | 4.3, 552 | 0.3, 6 |

**As built.** The wide berth (`nav::wide`, `WIDE_*` in `config.rs`; architecture.md): a cell
costs the dead up to 90 more beside rock or a lake, falling off as the square to nothing at
128 px - within the middle of the valley or pass it lies in (`ridge`): through a pass narrower
than that its middle line costs what it did, so which way they go through the land is as it
was. (Measured from rock alone, the strip between a mountain and a river looked broad, its rock
side dear and the far bank free: half a raid waded over to walk the far bank, split from the
rest, and came strung out - so the pass is measured to the rivers the dead wade too.) It fades
by the town, whole from 400 px of the town's works and doors and gone within 100 px, so there
they go for their stretch of wall. On the march the flank keeps it too: nobody is pushed to
their place in the column nearer the rock than 96 px (no more than half the room the pass's
middle has), and one nearer steps off at up to 0.3 px a tick - the column narrows and runs
deeper where the valley is narrow, a block with open ground both sides.

**What it costs.** The march is longer: on the trials' valleys nine in ten were at the works
from 250 ticks sooner to 1,270 later than before (Highlands 2 at a thousand), some 250 later in
the mean; on the S valley the raid halted about a thousand ticks later. The faults stayed five
of twelve but changed: Lake land 1 at a thousand no longer walked in water nobody wades;
Highlands 2 at three thousand now came strung out (nine in ten 864 ticks after the first tenth
- its second body keeps off the mountain's face where it cut along it before, and is later),
as Highlands 1 and 3 at three thousand were already. Where a gorge opens the column still
brushes its mouth; it is narrower than the column there.

## 14. A stretch of their own (2026-12-01)

The owner, of his valley: "can we spread them out against the wall, pick parts that is not
fastest to walk by, but are possible to attack. that the attack path does not make sense,
makes it behave better". Every raid met his town where its way met the halt's line - and the
ways in a valley are few - so all of them stood at one of two places, before the south end of
his wall or beside the rock island south of it. Moving the front aside over the open ground
(the first try: `aside` rolled by the dice) changed nothing: a walker's place is kept from the
front's own middle, so the whole front moved with it, and where they halted was still where
the first of them met the line (the halts of eight raids within 10 px of before).

**As built** (walled maps only; military.md, architecture.md): each body picks a spot on its
halt's line, by its dice, within 800 px along the town of where its way meets the line; on
the 320 px of ground outside the line it walks along the town to it, each at its own distance
out (down the counts of a walk over that band only where that is barred - so the raid does not
come along in one file down the line's edge, as the first try of it did); come to it, its front
stands there, and it storms from there. On open land nothing changed - the tide tests and the
march's are as they were: there a raid comes from a side of its own, and the drop before the
town is the owner's of 2026-11-29. On the owner's valley the raids halted 100 to 600 px from
where they did.

**Stuck short of the line** (2026-12-02, the owner: "Check why my enemy army got stuck on my
latest save"). Raid 5 of his save, 44 skeletons and a giant, stood 80 px short of its halt's
line, stepping half a pixel to and fro each tick, never halting, never storming. Its spot lay
by a spur of rock, more than 400 px out from his wall, where the wide berth is whole and the
dead's own way runs along the line to keep off the rock, not in to it. Come within the front's
half breadth of the spot, one walked its own way - out of the spot's reach - and `aim_step`
brought it back, tick after tick. And where the front at the spot faced along the line (the
dead's own way there, on a map built for the test), all come up from that side stood as ahead
of it. Now the front at the spot faces straight in (down the slope of how far the town is), and
one come to the spot but not yet at its halt steps straight in while its own way leads off
more than 60°. His raid halted and stormed within 500 ticks;
`dead::tests::a_raid_whose_way_leads_off_by_its_spot_still_gathers_there_and_storms` (a walled
town, rock to the north-east, the spot by it) halts 240 ticks after the first comes to its
spot, 4,145 before (the front's facing);
`dead::tests::a_raid_set_down_by_its_spot_where_its_way_leads_off_comes_in_to_the_line` (a
ridge of rock inside the line before the wall, so the way near the line leads out from its
face; 44 set down by the spot where their way leads 135° off straight in) halts in 29 ticks,
and without the step in not in 1,500 (the owner's stall: the owner asked for it, "now did you
create a test for this").

## Sources

- Treuille, Cooper, Popović, "Continuum Crowds", ACM Transactions on Graphics 25(3), SIGGRAPH
  2006: <https://grail.cs.washington.edu/projects/continuum-crowds>
- Narain, Golas, Curtis, Lin, "Aggregate Dynamics for Dense Crowd Simulation", SIGGRAPH Asia
  2009.
- Emerson, "Crowd Pathfinding and Steering Using Flow Field Tiles", *Game AI Pro* (2013), also
  in *Game AI Pro 360: Guide to Movement and Pathfinding* (2019).
- Helbing, Molnár, "Social Force Model for Pedestrian Dynamics", Physical Review E 51 (1995):
  <https://arxiv.org/abs/cond-mat/9805244>
- Helbing, Farkas, Vicsek, "Simulating Dynamical Features of Escape Panic", Nature 407 (2000).
- Reynolds, "Flocks, Herds, and Schools: A Distributed Behavioral Model", SIGGRAPH 1987.
