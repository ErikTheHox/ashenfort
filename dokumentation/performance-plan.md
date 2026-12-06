# Performance: 100,000 villagers on 16+ cores (plan)

Status: research 2026-11-18, measured on the owner's WSL machine (24 hardware threads). Nothing
built yet; the owner's choices go at the end of this file.

The owner's ask (2026-11-18): how many cores is the game made for? It should run on a 16+ core
machine, get as much out of the villagers as it can - 100,000 is the goal. Render what the
player sees; what he does not see he does not know: villagers off screen may be updated less
often as long as they keep their speed. "Any lie that is not directly visible is encouraged",
off screen or zoomed out.

## Where it stands

**Cores.** The simulation's tick runs on **one core**. Only these use the others (rayon):
the flow fields (built in the background), the world pass of the renderer, the nav cost refresh
and making the map. So a 16-core machine today runs the villagers no faster than a 4-core one.

**Measured** with `--headless --scenario bench` (a ready-made town, paced as speed x8), the
town's size scaled with a temporary switch:

| Villagers | Tick, mean | Median | p99 | Worst |
|---|---|---|---|---|
| 10,390 | 6.8 ms | 5.7 ms | 17.6 ms | 640 ms |
| 30,530 | 21.0 ms | 19.0 ms | 62 ms | 915 ms |

The cost grows in step with the villagers (about 0.65 µs a villager a tick), so **100,000 would
take about 70 ms a tick**. Speed x1 is 20 ticks a second (1.4 s of work every second: too slow
even at x1); speed x8 is 160 (11 s every second). Drawing a frame takes 9-12 ms at any zoom.

**The target.** 100,000 villagers at x8 and 60 frames a second leaves about 6.5 ms of a frame
for 2.7 ticks, after the drawing: about **2.5 ms a tick - 26 times faster than today**.

**Where the time goes** (a profile of 3,000 ticks at 10,390 villagers, all threads):

- The tick, on the main thread: a third of all CPU time. Of the tick, **85% is the villagers'
  own step**:
  - walking, 31% - half of it laying wear where they step;
  - children picking where to play, 31% - each pick checks lines of sight;
  - deciding what to do next, 26% - and of that, 41% is `edible()`, which adds up every
    building's food for each villager who decides, and 34% is looking for loose stones.
- The flow fields, in the background: **45% of all CPU time**. Up to 96 fields every 120 ticks
  (each town building's), and the map-wide field (16.7 million cells, 2.2 s on one core) every
  1,800 ticks.
- **Freezes.** Fields are installed at a fixed tick so the game stays deterministic; if they are
  not done by then, the tick waits for them. That is the 0.6-0.9 s worst ticks above.
- **The frame loop** runs up to 40 ticks a frame however long they take: at 100,000 villagers a
  frame would take seconds instead of the game slowing down.
- Making a 16,384 px map takes about 35-40 s at the start.

## The lies (what the player cannot see)

Allowed by the owner. Each keeps the outcome - goods made, roads worn, arrivals - the same on
average; only how finely it is worked out changes.

1. **Off screen, villagers step less often but further.** Every 4-8 ticks, that many steps at
   once along their path: same speed, same arrival within a few ticks. A band round the screen
   keeps the full rate, so nobody jumps at its edge; anyone coming into view switches back.
2. **Zoomed out, "visible" means screen pixels.** At 1:8 a walking villager crosses a screen
   pixel every ~11 ticks, so even on screen they step every 8; at 1:16 and out, every 16.
3. **Sleepers sleep.** A villager asleep, working inside, or sitting at a fire has nothing to
   do until a known tick: parked on a timer and not looked at until then. At night nearly
   everyone is parked.
4. **Footsteps in batches.** Wear is laid every few steps, that many steps' worth at once: the
   same roads form.
5. **Children off screen do not pick play spots** or run their games: they stand with their
   gang and move only when seen.
6. **Work rounds off screen are timers**: a smith walking between anvil and forge, a miner's
   round, a stall-keeper - the same output at the same pace, no walking worked out.
7. **Chats and loitering off screen** are not paired or placed.
8. **Roads pull traffic a little later.** Fields whose ground changed (a building placed) are
   rebuilt at once; those that only changed by wear, every few minutes instead of every
   6 seconds. The map-wide field is worked out on a coarse grid far from the town.
9. **Drawing**: the renderer already draws only what is on screen; it will also cull villagers
   before any other work, and when zoomed far out draw them as dots without their animation.

**Not lied about**: anything on screen (with the band round it), the figures in the top bar and
the cards, and outcomes over time.

This changes the rule "nothing teleports" (`CLAUDE.md`) to "nothing visibly teleports".

## The phases (one PR each)

1. **Quick wins, no change to behaviour.** Figures worked out once a tick, not per villager
   (`edible`, what the markets hold, each good's room); a spatial grid for nearest-thing
   searches (stones, stores, markets, houses and work in `assign`, play spots); the frame loop
   ticks only as long as the frame has time, so the game slows rather than stutters; field
   installs never wait (tests keep waiting, so they stay deterministic); fields rebuilt only when
   their ground changed, the map-wide one coarse. *Expected about 2-3x on the tick, and the
   freezes gone.*
2. **Sleepers** (lie 3). *Most of the night's work gone, a good share of the day's.*
3. **Off screen and zoomed out** (lies 1, 2, 4-7, 9). *Expected 4-8x on the villagers when
   zoomed in.*
4. **All cores.** Each villager's tick split in two: a read-only part run on all cores at once
   (moving along the path, following fields, choosing a spot, the checks before deciding),
   giving an intent; then a short part in villager order on one core applying what touches
   shared things (taking goods, claiming a job or an errand, placing). The result is the same
   whatever the number of cores. Footsteps and other world writes are gathered per thread and
   applied in order. The villagers' data split into what every tick touches and the rest, and
   paths kept inline instead of a heap allocation each. *Expected 6-10x on 16 cores.*
5. **Measure at 100,000**: the bench takes a town size; a test that fails if a tick at 30,000
   gets slower than its budget.

Together these should reach the 26x needed, with room to spare; each phase is measured with the
bench before the next.

## Questions for the owner

1. **Determinism.** Today the same seed and orders give the same world. Phase 4 keeps that for
   the villagers whatever the core count. Phases 1-3 make the field installs depend on timing,
   and the off-screen lies on where the camera is - outcomes the same on average, not bit for
   bit. Recommended: allow that in the game, keep tests deterministic (headless runs count as
   "nothing on screen", fields wait).
2. **The target.** Recommended: 100,000 at x8, 60 fps, on 16 cores - or 100,000 at x1-x2 and
   30,000 at x8, if the first costs too much.
3. **The order.** Recommended 1 -> 2 -> 3 -> 4: the cheap wins first, and the parallel step last
   because it is the biggest change and gains the most once the rest is lean.

## Phase 1 built (2026-11-18)

Measured at 10,400 villagers (bench, paced as x8): mean tick 6.8 -> 5.1 ms, median 5.7 -> 4.5,
p99 17.6 -> 15.4, worst 640 -> 153 ms. About 1.3x, less than hoped: what is left is the
villagers walking (wear underfoot) and the children's play, which phases 2 and 3 take on.
- Per-tick figures (`edible`, the stores' room, the markets' food) counted once a tick;
  `stock()` without building an array each call; a gang's meeting point once per spell; each
  chunk's stones listed once.
- A frame ticks for at most `TICK_BUDGET_MS` (8 ms).
- In the window no tick waits for the fields (`never_wait`); the fields on a pool of their own.
- At most 8 fields a round rebuilt only for wear; those whose ground changed always.
- The worst ticks found: the farms' sweeps all beginning on one tick at midnight (now spread over
  their own turns and run on every core), the cost refresh every 120 ticks (40-50 ms; next).

## Phases 2 and 3 built (2026-11-19)

Bench, daytime: 10,400 villagers 1.8 ms a tick (median 1.4) - 3.8x the start; 30,900 villagers
4.1 ms (median 3.6) - 5.1x. Without the off-screen stepping (`AF_LOD=0`) 3.2 and 8.4 ms. At
this rate 100,000 would take about 13 ms: phase 4 (all cores) and villagers off screen kept as
rows in a table (lie 1 carried further) are next.
- **Dozing (phase 2):** at home or in a tent by night, chatting, waiting out a pause - nothing
  worked out until the tick they wake, or anything changes their state (`Npc::doze`). Over a
  whole day this gained only about 1%: the sleepers were already cheap.
- Workmates numbered every 20 ticks, not every tick (it sorted everyone each tick).
- **Off screen and zoomed out (phase 3):** a villager only walking, playing, idling, at home or
  chatting is stepped every `LOD_OFF_SCREEN` (8) ticks off screen, every 2-8 on screen zoomed
  out from 1:4, standing for the ticks between (`Npc::lod`, `npc::lod_of`, `View`): walking
  that far along the path, drifting that far, timers and turns counted through. Anyone at work
  is stepped every tick, so nothing is made slower. Their footsteps every 2 px at twice the wear.
  Children unseen re-aim for their gang every 120 ticks only. On in the window and the bench
  (`Game::lod`), off in tests.
- Markets listed once a tick; the stores' room counted over the stores only.

## The owner's answers (2026-11-18)

- **Determinism:** allow it in the game - outcomes the same on average, the off-screen lies
  depending on the camera; headless tests count as "nothing on screen" and wait for fields, so
  they stay exactly reproducible.
- **Target:** 100,000 villagers at x8, 60 fps, on 16 cores.
- **Order:** 1 quick fixes, 2 sleepers, 3 off screen, 4 all cores; each merged and measured.
- **Growth (asked after phase 1):** the town grows on its own by about **7% a day** - 50 people to
  100,000 in ~110 days (about 1.5 hours at x8): arrivals scale with the town in large waves, the
  homeless go to tent cities instead of stopping arrivals, and villagers start as many sites as
  the newcomers need. Built after the performance phases 2 and 3.
  The check against it (the owner, 2026-11-18): **while too many of the dead are near the town,
  no newcomers come** - a town that cannot hold its ground dies a slow, painful death.

## The long check (2026-11-21)

An 80-day `winter` run on the 16,384 px map (about 250 people) costs about 1.3 ms a tick
headless, nearly all of it waiting for the two map-wide fields (`far` and `dead_far`, about 2.2 s
each, every `FAR_REFRESH_TICKS`): headless runs install fields at a fixed tick, waiting for them.
The game does not wait, but the fields still keep a core busy. The villagers' own work at that
size is about 0.1 ms a tick. `build_field` now works on a copy of the window's costs with a border
of shut cells, so a neighbour is a fixed step away (no bounds checks, no division): a map-wide
field on a 4,096-cell grid went from 0.65 s to 0.45 s, the same field cell for cell
(`tests/field_speed.rs`).

## The villagers' speed, round 1 (2026-11-22)

The owner's rule (2026-11-22): **nothing is made faster without a test that shows it is**. So
each thing made faster keeps a switch back to the plain way it was done (`Game::plain`, the
`PLAIN_*` bits in `sim/mod.rs`), and `tests/npc_speed.rs` runs the same town both ways: the game
must come out the same to the pixel (`Game::checksum`), and the faster way must be faster by a
set margin. What is tried and is not faster is taken out again.

**How it was found.** `perf` on the bench (`sudo perf record -e cpu-clock --call-graph fp -p PID`
on a build with `-C force-frame-pointers=yes`; the VM has no hardware counters). The first
bench's town has work for nobody but its farmers (8,900 of 10,400 jobless), which hid most of
the cost: `AF_WORK=1` (`headless::ready_town`) puts stores and workplaces among the houses - 527
of them - and that town cost 5.7 ms a tick against the idle one's 1.0.

**What was slow, and is now a list:**

| What | The plain way | Now | Alone | Of the tick |
|---|---|---|---|---|
| What the garrisons want, what a smith or carpenter makes next (`arm_wants`, `arming`, `carpentry_but`) | each asking looked at every building a dozen times, for every smith and carpenter, every tick | the built buildings of each kind are listed once a tick (`Game::kinds`, `built_of`), added to as one is finished, each entry checked still to stand | 80x | 4.7x |
| What the stores have room for (`capacity`) | added up over every building | over the built stores (`Game::roomy`); a kind's room looked up in a table (`Kind::store_room`, made of `store_room_plain`) | 11x, 3.7x | 1.5x |
| Each farm's neighbours (`update_farms`) | every farm looked through every building | the farms listed once (`all_farms`, `farm_land_among`) | 8-10x | within the noise at mid-morning (5% of an idle town's tick) |
| The stocktake's room (`take_stock`) | each store asked good by good - a yard or barn adding up its goods for each | every good at once, added up once (`Building::rooms`) | 2.7x | within the noise |

Mid-morning, 10,635 villagers, everyone stepped every tick, 4 cores (`the_figures`): **6.3 ms a
tick with everything the plain way, 1.2 ms now (5.3x)**, the same game either way. The bench
(paced, off-screen villagers stepped every 8th tick): with work 5.67 -> 1.11 ms; the idle town
0.97 -> 0.70 ms.

**Tried and taken out:** a footstep's wear laid row by row (`World::footstep_times`): the same
ground to the pixel, but 9% slower than the pixel-by-pixel way in the test, so not kept. The
wear underfoot is still a fifth of the tick; it is memory, not arithmetic - twelve pixels in
four layers a step.

**What the profile shows next** (share of the tick now, the town with work):

- Wear underfoot, 21%: fewer, heavier footsteps for everyone (every 2 px at twice the wear, as
  off screen already) would halve it - a visible-to-nobody lie, but it changes worn ground
  bit for bit, so it is the owner's call.
- Planning a way (`Nav::route`), 10%: its vectors grow as they fill; a buffer kept between calls.
- The tick's own loops (`take_stock`'s lists of stores, inns, wells - made anew every tick
  though they change only when something is built), 10%.
- A workshop's worker asking each tick what to make (`recipe_of`, `can_process`, `has_work`),
  ~10%: asked once a building a tick, or only when its stock changes.
- Children at play, 8% (60% of a town are children).
- Placing: `Pose::can_place` looks at every building - the bench's town takes 20 s to set up,
  and the villagers' own foundings (`settle`) pay the same for every spot tried. A grid of
  buildings by place.
- **All cores** (phase 4 above) is still the large one: the tick runs on one core. Measured here
  on 4 cores only; the owner's machine has 16 with hyper-threading.

## The villagers' speed, round 2 (2026-11-22)

The same rule: a test for each, the plain way kept behind a switch. Measured as the game is
played - the screen on the town's middle, those off it stepped every 8th tick (`AF_VIEW=1`) -
since that is where nearly everyone is: off screen. `the_figures` now times a whole day and its
mid-morning hour, and takes `AF_ONLY=16,32` to measure a few switches alone.

| What | The plain way | Now | Alone |
|---|---|---|---|
| An off-screen step's footsteps (`World::footsteps`, `PLAIN_STEPS`) | a step standing for 8 ticks laid its 5-9 footsteps one by one on the spot where it ends: 60-108 visits to a pixel | laid as one, each of the 12 pixels underfoot visited once, worn by what the footsteps before it left (`add_wear_times`): the same ground to the pixel | walking off screen 1.9x |
| Tracing a way (`Nav::route`, `PLAIN_ROUTE`) | two lists made anew for every way, growing as they fill | the thread's own lists, kept between ways (`TRACE`) | 1.12x |
| A good waiting where it was made (`producer_with`, `nearest_source`, `PLAIN_MADE`) - asked by every workshop short of its input, every tick | every building looked at | the workplaces of the five kinds that keep their output (`PRODUCERS`), from the lists by kind | 28x |
| Whether a building fits a spot (`Pose::can_place_by`) | every building asked, for every pixel of the footprint, whether it keeps that ground | the few that keep any (taverns, alehouses, trading posts) picked out once | 66x: 1.9 ms -> 0.03 ms a spot in a town of some 900 buildings |

The last is not in the tick's every-turn work but in what the villagers found (`settle`) and in
the ghost under the pointer; it also takes the 10,000 town's setting up from 27 s to 4 s, so
every figure below is quicker to take.

**On the whole tick** (10,635 villagers, as played, a day: `AF_VIEW=1`, `the_figures`): 0.89 ms
a tick with everything fast, 3.37 ms with everything the plain way (3.8x; 7.6x at mid-morning,
0.85 against 6.46 ms) - the same game. Nearly all of it is round 1's lists by kind (3.5x alone)
and the stores' room (1.3x); round 2's four, each faster alone, are 0-3% of a tick each, within
the noise of the measure. The profile is flat now: no one thing left is a tenth of the tick but
the wear underfoot, which is memory (the same share laid as one as one by one, when the tick is
paced and the ground cold).

**Looked at and left** (measured, 2026-11-22):

- The tick's lists (`take_stock`): 20 us of a 900 us tick over 3,061 buildings - 2%. Keeping
  them between ticks would need every place a building is finished, taken down or changed to
  say so; not worth a fiftieth.
- The stores' room asked live (`capacity`), 4%: it changes as goods are set down within a tick,
  so a figure kept for the tick would be another game.
- Children at play, 4% off screen: they re-aim once in 120 ticks there already.

**Asked for and not done: fewer, heavier footsteps for everyone** (a footstep every 4 px at four
times the wear, on screen as off). Tried: walking on screen 1.57x faster, but the wear comes in
lumps - 7, 7, 2, 2 along the line where it was 4.3 at every pixel - and a pixel past WEAR_DIRT
wears in full, so new paths take hold at some 60% of the traffic: in
`people_keep_to_the_road_round_a_corner` those cutting the corner went from 2% to 4.3% (the
test allows 4%; at every 2 or 3 px, 6%). It failed a test, so it is out. Nothing is lost by
it: on screen there are a few hundred walkers at most, and off screen - everyone else - the
footsteps were heavy already, and are now laid as one, exactly.

## All cores, first step: the walkers (2026-11-22)

Phase 4 begun, with the part that splits cleanly: **walking**. Each tick, before anyone's turn,
whoever is only walking a way and due a step (`walks_ahead`: on the way to work, a store, home,
a spot - not with a cart, not coming in or leaving) is moved, each by itself, reading only the
ground and writing only itself (`walk_on` over a `Footing`); the marks they leave (`Mark`:
footsteps piled on a spot) are gathered in the villagers' order and put on the ground together
(`World::mark_all`): the map in bands of chunks, each band's pixels worn by its own thread in
that order, so the ground comes out the same to the pixel as one by one. Then the turns, as
before; a walker's turn finds it walked (`Npc::walked`) and goes on to what arriving means.

- **The same game whatever the number of cores** (tested on 1, 2, 3 and 4 threads: a crowd of
  8,000 walkers, and a town's morning). Few walkers (under 256 marks last tick) are moved by one
  thread in the pass over everyone that was made anyway - the same result, no threads woken.
- **Another game than before** (`PLAIN_CORES` walks each in their turn, as it was): a walker's
  pace is now that of the ground before this tick's footsteps, where it was the ground the
  walkers ahead of it in the list had just trodden. Seen by nobody; the owner allowed "the same
  on average" (2026-11-18). The suite is its check: all of it passes on the new way, with one
  test restated - the dead reach the hall at the same tick either way, but when the first house
  burns hangs on who steps out past them (6,500 ticks on the old way, 15,300 the new), so
  `the_dead_rise_at_the_map_edge_and_hurry_unseen` now asks for the hall within the day and a
  fire within three.

Measured, 4 cores (the VM; the owner's 16 not measured):

| | each in turn | moved ahead | |
|---|---|---|---|
| 8,000 walking, every tick (`walkers_are_moved_ahead_on_all_cores`) | 224 ms | 69-76 ms | 3.0-3.4x |
| Town of 10,635, as played, a day | 0.90 ms a tick | 0.91 | the same (too few walk at once to wake the threads) |
| Town of 10,635, everyone stepped | 1.22-1.23 | 1.15 | 1.06x |
| Town of 31,590, as played (`AF_SIZE=8192 AF_HOUSES=6000`) | 2.37 | 2.21 | 1.07x |

So it pays from some 20,000-30,000 villagers up, as the plan's target needs, and costs nothing
below. A town of 31,590 at 2.2 ms a tick is 70 ns a villager; 100,000 would be about 7 ms.

**What is left on one core** is everything that changes shared things in its turn: deciding
(with its way-finding, 14%), work and the workshops' questions (17%), children at play (8%),
the pass over everyone (12%). The plan's split of each of those into a read-only part and a
short part in turn is the rest of phase 4; walking was a third of the tick and is the only part
that needed no change to what the others do.

## The owner's machine measured: the walkers do not scale (2026-11-22)

Everything above was measured on the agents' 4-core VM. The same tests on the machine the game
is played on - a Ryzen 9 3900X (12 cores, 24 threads; rayon's pool is 24), 2 x 16 GB of DDR4 at
2400 MHz - under WSL (`cargo test --release`) and **natively on Windows**, as the game is played
(`cargo xwin test --release --target x86_64-pc-windows-msvc --test npc_speed --no-run`, the exe
run from WSL with the `FD_*` names in `WSLENV`).

**8,000 walking, 300 ticks** (`walkers_are_moved_ahead_on_all_cores`):

| | each in turn | moved ahead | |
|---|---|---|---|
| The VM, 4 cores | 224 ms | 69-76 ms | 3.0-3.4x |
| Windows, 24 threads | 454 ms | 304 ms | 1.49x |
| WSL, 24 threads | 984-1,028 ms | 967-975 ms | 1.02-1.06x - **the test fails here** (it asks 1.25x) |

By the number of threads (the same walk, the pool made that size; each in turn 465 ms on
Windows, about 1,000 under WSL):

| Threads | 1 | 2 | 4 | 8 | 12 | 24 |
|---|---|---|---|---|---|---|
| Windows, moved ahead | 668 ms | 387 | **268** | 290 | 286 | 304 |
| WSL, moved ahead | 934 ms | 518 | **447** | 556 | 697 | 982 |

**The town of 31,590, as played, a day** (`AF_SIZE=8192 AF_HOUSES=6000 AF_VIEW=1 AF_ONLY=128`,
`the_figures`):

| | each in turn | moved ahead | |
|---|---|---|---|
| The VM, 4 cores | 2.37 ms a tick | 2.21 | 1.07x |
| Windows, 24 threads | 4.55 | 4.45 | 1.02x |
| WSL, 24 threads | 6.86 | 9.39 | 0.73x - slower |

What it says:

- **Little or nothing is gained past 4 threads.** On the test's 2,048 px map walking is 1.7x
  faster at 4 threads on Windows and no faster at 8, 12 or 24; under WSL every thread past 4
  makes it slower, until 24 are no faster than one. On the town as it is played, moving the
  walkers ahead gains nothing on Windows and loses a quarter under WSL.
- **There is a floor of about 1 ms a tick under 8,000 walkers** that no number of threads gets
  below (300 ms the 300 ticks, on any map from 2,048 px up). Timed apart on Windows, 4 against
  24 threads: the villagers' own steps 55 against 85 ms, the footsteps in bands 176 against 160,
  the bands' lists (made on one core) 25 against 40. The work is handed out in shares of
  40-70 us, twice a tick; a profile under WSL on 24 threads has a third of all CPU time in the
  kernel and 15% in rayon's own bookkeeping (looking for work to steal), against a quarter in
  the walking itself.
- **This machine's tick is half as fast as the VM's** (4.5 ms against 2.4 for the same town,
  each in turn; a third as fast under WSL), and walking, at least, is bound by memory: the same
  8,000 walkers, each in turn, on one core, take 337 ms on a 1,024 px map, 474 on 2,048, 990 on
  4,096 and 1,115 on 8,192 - 3.3 times slower once the ground no longer fits the cache. Where
  the memory is cold the cores help more - on the 8,192 px map moved ahead is 3.0x faster at 4
  threads and 3.6x at 24 - but that is walkers spread evenly over the map; a town's walk its
  roads, and the town gained 1.02x.
- **100,000 villagers at this rate are about 14 ms a tick here**, not 7: the 2.5 ms of the
  target is 5.6 times away.
- Where the tick goes on this machine (a profile of the same town with one thread for the
  walkers, under WSL; the fields and the cost refresh left out): walking 41% (the footsteps in
  bands 17%, the steps moved ahead 15%, those walked in their turn 9%), deciding 18% (tracing
  ways is 12% of the tick), the tick's own loops 14%, the stores' room 7%, children picking
  where to play 5%.

**So the rest of phase 4 is not begun** (the brief's own condition: not if walking does not
scale past 4 cores). Walking was the part that split cleanly and the largest; the four parts
left (deciding 14%, work 17%, play 8%, the pass 12% on the VM) are each smaller, each needs a
half applied in turn on one core, and each would hand out less work a tick than the walkers do.
Were all four made to cost nothing, the tick would be twice as fast; the target needs 5.6x.

**The pool at 4 threads** (`RAYON_NUM_THREADS=4`, the same town): under WSL 6.23 ms a tick moved
ahead against 6.31 each in turn - the quarter lost on 24 threads is back, and each in turn is
itself faster than on 24 (6.31 against 6.86: the cost refresh and the farms' sweeps are handed
out on the same pool). On Windows 4.79 against 5.02 (1.05x), both slower than on 24 threads
(4.45, 4.55). So a share of 4 threads for the walkers alone would mend the test and the loss
under WSL and change nothing on Windows; it is not built - the owner's call.

**What would reach the target instead** is less work, not more cores: as it is played nearly
everyone is off screen, and walking is two fifths of the tick and bound by memory. The plan's
own next step for that (villagers off screen kept as rows in a table: a way walked as a timer,
its footsteps laid along it in one go) is not measured yet and is the owner's call.

## Slow frames in a town of 500 (2026-11-24)

The owner: "see if there still is some hitches, or frame spikes when around 500 villagers".
Measured on the owner's own save (day 21, 491 people, a 4,096 px valley) with the window's loop
run headless (`--scenario frames`, `running.md`): 3,600 frames a 60th of a second apart at x8 -
a minute, 1.3 days of the game - on this machine under WSL.

**The tick is not the load**: 0.4-0.5 ms on average, 1.1-1.3 ms a frame at x8. A frame at the
nearest view is 12 ms: 6 the world, 5 the interface, 1 the ticks. What stood out were single
frames:

| What | A frame's worth, before | After | How |
|---|---|---|---|
| Villagers looking for a site (`Game::settle`, every 100 ticks) | 25-47 ms in one tick whenever a search found nowhere: a smithy 16 ms, an alehouse 10, a fire brigade 8, each again 100 ticks later | 0.1-1 ms each; the tick 6-18 ms | A spot the pull rules out is looked at no closer (`found_scored`): nine in ten were, each after being fitted in against a neighbour a pixel at a time |
| The walking costs (`Nav::refresh`, every 120 ticks) | 7-10 ms | 4 ms | The blur of the wear in two passes (`block_costs`), the same costs |
| The autosave, as a day begins | 230-280 ms | 75 ms | Packed and written on a thread of its own (`save::write_behind`); a chunk's bytes copied row by row |

| 3,600 frames at x8 | Slowest | Over 33 ms | Over 50 ms | One in a hundred over |
|---|---|---|---|---|
| Nearest view (480 x 270), before | 59 ms | 13 | 4 | 23 ms |
| after | 31 ms | 0 | 0 | 19 ms |
| One step out (960 x 540), before | 61 ms | 18 | 5 | 30 ms |
| after | 37 ms | 3 | 0 | 24 ms |

**What is left**, not built:

- **Site searches that find nowhere, again every 100 ticks**: a farm 3.6 ms (looked for twice
  a pass), a fishery 3.3 ms; and a search that finds a place 10-18 ms (a hauler's, a
  forester's), a few times a day. A kind that found nowhere could be left alone for a while -
  but that is a tick remembered in `Game` (older saves refused) and other draws from the dice,
  so the towns in the tests grow another way.
- **The autosave's 75 ms** is the game written out as bincode: 26 of its 31 MB are the hubs' flow
  fields, a byte at a time. Written as blocks, or left out and worked out again on loading,
  it would be a few ms - either way older saves are refused.
- **The walking costs a few chunks a tick** was built and dropped: no tick does them all, but
  the costs then change at other ticks, the town grows another way, and three tests of what a
  town comes to (`tests/blocks.rs`, two in `tests/sim.rs`) no longer held.
- **The interface is 5 ms of every frame**, whatever is on screen: the left-hand buttons and
  the minimap 2.3 ms (the minimap laid a finer pixel at a time, and looked up again from the
  world every 40 ticks - four times a second at x8), the notices 1.0, the build menu 0.9, the
  clearing of its layer 0.6. Not a spike, but a third of a 60th of a second.
- **Drawing the world zoomed out** is 20 ms at 1920 x 1080 (9 at 960 x 540, 6 at 480 x 270), the
  same over empty land as over the town: two steps out or more no frame is done within a 60th
  of a second on this machine, until the window halves the detail (`DRAW_SLOW_MS`).

## The steady cost of a frame (2026-11-24)

The owner, of what the section above left: "do 2 and 3, skip 1 for now" - the interface's 5 ms
of every frame, and drawing the world zoomed out. Nothing here is a lie: every change draws
the same pixels as before with less work. Checked by drawing 136 pictures with the build
before and the build after and comparing the files byte for byte (`--scenario village`, a
year at two zooms; `map`, all six zooms and the four seasons; `gallery`, with its nights;
`ui`, every panel): all the same but the one that prints how long drawing took. No saved type
changed.

**Measured on the owner's Windows itself**, not under WSL: the Windows build's `--scenario
frames` run from WSL (`running.md`) on a town made ready (`AF_TOWN=100`: 560 people on a 4,096
map), 600 frames at x8, as on a 1920 x 1080 screen at pixel size 4. (Under WSL a pass over a
small frame on all 24 threads took 2 ms where Windows takes 0.3: the section above, measured
there, overstated the near views' drawing.)

| View, by day | A frame before | After | The world | The interface | Frames over a 60th, of 600 |
|---|---|---|---|---|---|
| Nearest (480 x 270) | 7.0 ms | 3.7 | 2.0 to 1.6 | 4.6 to 1.7 | 2 to 1 |
| One step out (960 x 540) | 9.3 | 5.2 | 4.3 to 3.0 | 4.5 to 1.8 | 3 to 1 |
| Two (1920 x 1080, 1:1) | 18.1 | 9.4 | 12.8 to 7.1 | 4.9 to 1.8 | 567 to 7 |
| Three (1:2) | 19.7 | 11.5 | 14.3 to 9.1 | 4.9 to 1.9 | 600 to 17 |
| Four (1:4) | 15.5 | 9.1 | 10.3 to 6.9 | 4.8 to 1.8 | 56 to 4 |
| Five (1:8) | 10.4 | 5.6 | 5.4 to 3.7 | 4.7 to 1.6 | 10 to 1 |

At night (`AF_SKIP=4200`): the nearest 7.8 to 3.7 ms, two steps out 18.4 to 9.3, three 19.0 to
10.6. (On a 4,096 map the two furthest views are mostly the dark beyond the map's edges.)

**The world** - three passes go over every pixel of the frame, on all cores:

| Pass | On one core, 1920 x 1080 | After | How |
|---|---|---|---|
| The ground (`world_pass`) | 120 ms | 54 | The land's height was asked three times of every pixel (`World::height`: where it stands, and to either side for the slope) - 68 of the 120 ms. Now a row at a time (`World::height_row`), the row's part of the sums once, the points a cell of the relief at a time, and only for the part of the frame on the map |
| The light (`light_pass`) | 22 ms | 8 | A pixel's light is one of 10 steps of firelight and 7 of the vignette: what each makes of a channel's 256 values is worked out once a frame, and a pixel is three look-ups. By day no firelight is added up; by night each row adds up the lights that reach it on its own core (`Lamp::shine`) - before, one core did them all into a buffer the size of the frame |
| The clouds' shadows (`clouds_pass`) | 21 ms | 15 | The row's part of the noise once; a pixel under too thin a cloud left before its dither is drawn |

**The interface** drew the same pieces again every frame, a pixel at a time:

| Piece | Before | After | How |
|---|---|---|---|
| The minimap | 2.0 ms | 0.4 | Its frame (`art::library_frame`) looked at each of the 166,000 finer pixels inside it to draw its rim - that, not the map, was most of it; the ring's pixels are now kept for each size of frame. The map itself is laid a row at a time (`Frame::blit_fine`) |
| The build menu | 0.9 ms | 0.3 | A plank or a plaque is kept as it was drawn, by what it is and where (`art::kept`), and laid back a row at a time |
| The top bar, the left-hand buttons | 0.5 ms | 0.2 | The same; an icon scaled by stepping, a solid pixel copied straight (`Frame::paint_fine`) |
| A card under the mouse | 0.5 ms | 0.2 | Its frame's ring kept |

**What is left**, two steps out by day, of 9.4 ms: the world 7.1 (on one core the ground is
54 ms of its 78, the clouds 15, the light 8), the interface 1.8 (0.5 of it clearing its layer,
8 MB), the ticks 0.5.

- **The ground pass is still half a frame.** Of its 54 ms on one core, the shadows are 9 (up
  to eight looks toward the sun for every pixel of open ground) and the ruts 4; the rest is
  the pixel itself. The next step is the lie: the ground changes little from frame to frame,
  so a frame could keep the last one's ground and draw only what the view moved onto and what
  changed - a larger piece of work, and one that can show (a path worn a moment late).
- **The window's own part is not in these figures**: the two textures sent to the screen each
  frame (8 MB each at 1920 x 1080). `--scenario frames` has no window.
- **Clearing the interface's layer** every frame could be done only where something was drawn,
  if every way of drawing on a frame kept count; `Frame::px` is open to all, so it was left.

## The searches that find nowhere, and the autosave (2026-11-24)

The owner: "do 1 now" - the first of what *Slow frames in a town of 500* left: a kind of site
left alone after a search finds nowhere, and the save's flow fields written as blocks. Both
change what a save holds (`Game::sought`; `save::bytes` on `Field::dir`), so saves from
before are refused. Measured with the Windows build on the owner's machine, on the owner's
own save (500 people) read by a copy of the old build with the change laid on.

**The autosave** held a frame for 61 ms; now 16 (45 the first time in a session):

| Part of `save::take` | Before | After | How |
|---|---|---|---|
| The game as bincode, 40 MB | 63 ms | 9 | The flow fields (26 MB) and the changed chunks (8 MB) were handed to bincode a byte at a time; now each as one block (`save::bytes`), the same bytes in the file. And 16 of the 25 ms left were fresh memory for the buffer: it is kept for the next save (`save::SPARE`) |
| The chunks' hashes, the changed chunks copied | 10 ms | 10 | As they were |

(The parts under WSL, the totals on Windows.)

**The searches**: over 1.3 days of the save at x8, 16 searches for a fishing dock found
nowhere, 3.5 ms each; with the wait (`Game::seek`) there were 4.
The frames changed little, for there was little left to change on Windows: 2 frames of 3,600
over a 60th of a second before and after, the slowest 21 ms and 20, the eighth slowest 12.3
ms and 9.2.

**Does the wait hold the town back?** Not that it can be told: `--scenario village`, a year
on 11 maps of 2,048 px with nobody playing, ended at 270 people on average with the wait and
277 without - and between 71 and 476 from map to map. A variant that never waits for houses
did no better (237 against 242 without any wait, on eight of the maps).

**What is left** in a pass are the searches that find a place: in those 1.3 days a hauler's
13 ms, a hunter's and a forager's 9 to 10, a farm's 7, a market's and a barn's 3 to 5 - seven
in all. No wait takes those away; they would have to be made cheaper one by one (a lodge
looks at the forest about ten spots in each of four rings, a farm weighs the soil of 16).

One test moved to another seed (`haulers_cart_the_dead_and_villagers_found_a_graveyard`): on
its old one the villagers, by the new draws, marked a site in the street between the dead,
and a cart goes on to the next of them only by a clear way. Of 12 seeds tried the dead were
buried on all 12 and carted more than one at a time on 9 (12 without the wait).


## The render on the graphics card (2026-12-06)

The owner: "reserch how we can do the render better, how can we render the world faster, do we
need the graphic card, if it is not used?" - "it is the higher out world zooms i think on".

**Where it stands.** The pixel look is drawn whole by the processor; the graphics card only
takes the finished frame (and the interface's layer), 8 MB each at 1920 x 1080, and stretches it
on the screen - any card, a built-in one too, does that. The painted look (F3) is the card's
work, and on the VM's software rendering it halves the frame rate. From two steps out the frame
is 1920 x 1080 (16 times the nearest's pixels), every pixel worked out anew each frame.

**Measured** (the VM's 4 cores, `--scenario frames`, `AF_TOWN=100` on a 4,096 map, before PR
#343's zoom steps): the drawing at the nearest view 1.9 ms, three steps out (1:2) 19.2 ms, of it
the ground pass 12.4, the fog of war 2.5, the clouds' shadows 2.2, the light 1.4 (on one core
43.0, 8.5, 7.4 and 4.8 of 64.6).

**Ways on**, as given to the owner:
1. The fog, the clouds and the light by the graphics card: each only darkens or tints what is
   drawn. **Chosen** ("do toyr recomendations and continue"); the fog first, built - see
   `architecture.md`, *Renderer*. On current main (after #343), 4 cores, the drawing with the fog
   on the processor and without: two steps out 13.7 to 12.2 ms, three 17.9 to 15.4, four 14.4 to
   12.1. On the owner's 24 threads the fog is perhaps half a millisecond; the card's share is not
   measured (no card here) and is two texture reads a screen pixel.
2. The ground kept from frame to frame, drawn only where the view moved or the world changed: the
   most on the processor, but a lie that can show (rain, ember flicker, the sun's shadows).
3. The ground itself by the graphics card: the world's layers as textures, a shader for
   `world_pixel` - the most of all, and a rewrite, with the headless pictures needing the
   processor's copy kept beside it.
4. Fewer pixels far out: against the owner's ruling, and since #343 never made coarser.

**The clouds and the light are not drop-ins** (left for later, each its own decision): both feed
the painted look through the frame's holes (the light the painting is lit by), so `SHADE` would
need them too; the clouds are drawn before the smoke, rain, snow and light, and on the card would
shade those as well; their dither is `hash2`, which a WebGL 1 shader (no integer bits) cannot
repeat; the light has its lamps row by row, its bands with a Bayer dither, `EMISSIVE` and
`Frame::under`. Moving them changes the picture a little: to be shown to the owner first.
