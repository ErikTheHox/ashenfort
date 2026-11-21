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
4.1 ms (median 3.6) - 5.1x. Without the off-screen stepping (`FD_LOD=0`) 3.2 and 8.4 ms. At
this rate 100,000 would take about 13 ms: phase 4 (all cores) and villagers off screen kept as
rows in a table (lie 1 carried further) are next.
- **Dozing (phase 2):** at home or in a tent by night, chatting, waiting out a pause - nothing
  worked out until the tick they wake, or anything changes their state (`Npc::doze`). Over a
  whole day this gained only about 1%: the sleepers were already cheap.
- Workmates numbered every 20 ticks, not every tick (it sorted everyone each tick).
- **Off screen and zoomed out (phase 3):** a villager only walking, playing, idling, at home or
  chatting is stepped every `LOD_OFF_SCREEN` (8) ticks off screen, every 2-8 on screen zoomed
  out from 1:4, standing for the ticks between (`Npc::lod`, `Game::lod_period`, `View`): walking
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
