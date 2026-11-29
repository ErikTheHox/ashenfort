# The siege: paths, packs, the hall, the bones (plan, 2026-11-29)

Status: the plan, approved by the owner 2026-11-29. **Built: R1** (2026-11-29, as planned;
architecture.md, *Clear of rock and water*, has what was measured). **Dropped: R1b** (why:
under its heading). **Built: R2** (2026-11-29; architecture.md, *A wave in several bodies*;
two things other than planned: the rests are not observed during the first four raids, which
keep their ways in turn as before - a test of the walled maps held that - and on open land
no way is small, every side being alike, so rests are a matter of the maps of passes).
**Built: R3** (2026-11-29; architecture.md, *Packs*) - **not as planned:** the packs are
gaps in one body's front, not bodies that lean to points of their own. That was built
first, three ways, and measured: far out a pack walked aside is led back onto the one line
every way to the hall's door runs into; and a body in packs of their own did not keep to
its slowest (the rule merged from main the same day), its packs without a giant standing
before the town a thousand ticks ahead of the rest. One body, its front laid out in packs
by the wave's dice, gives the look - several places of the wall struck, ground between
them, another weight another wave - with the code there was.
**Built: B** (2026-11-29; architecture.md, *Health, tearing down, the hall*), as planned but:
a building mends whether or not it has people of its own (simpler, and a wall mends too);
the armory counts with the soldiers' buildings; the pull works only for one free to go - not
out of its rank before the horn - and at the raid's pace, so the raid still comes on as one
(main's rule of the same day).
**Built: C** (2026-11-29; architecture.md, the paragraph on `Game::foes`), as planned: bones a
day, the ground black eight, the mass grave gone. A stain is drawn as a ragged blotch, not a
square (looked at: `life_fallen.png`, `life_fallen_gone.png` of the `life` scenario).
**Built: F, in part** (2026-11-29; architecture.md, *Ragged ranks*): the ranks are ragged and
sway. Not built: a lag and a pace of its own for each group at the horn (the owner's ruling
for main the same day went the other way: the raid comes on as one, the skeletons with the
giants), and a push along the wall's face (the push apart does it already).
**With that the plan is done** but R4 (ways read off the far field: only if play asks) and
the balance, which is the owner's to play: phase B makes games shorter. Each phase says
here when it is built and what was measured. It follows [horde-plan.md](horde-plan.md) (the
dead as a tide, built the same day) and changes none of the owner's answers there.

## Context

A play tester's list (the owner's `/plan` prompt, 2026-11-29) asks for: army pathfinding that
keeps clear of mountains and rivers; many attack paths with random weights per wave; a halt
outside range and a storm all at once; the town hall as the goal, the game lost when it falls;
buildings with health that skeletons tear down and giants smash; enemy bones left to lie and
fade, the ground black. The owner asked for a plan, and for what would make the horde feel
like "half mindless beasts".

What the code does today (read 2026-11-29):

- **Already in the game** (horde-plan.md sections 10 and 11; PRs #6, #8, #24, today): the halt
  300 px out (30 px beyond a ballista), the horn, every walker timed to reach the wall
  together, a front as broad as the open ground, the column that opens like a drop. The
  tester's "hold up outside attack range and throw in everything at the same time" is built.
- **Why they hug rock and shores:** the dead's costs (`src/sim/nav.rs` `dead_cost`) make every
  open cell 20 with no margin from rock or water, so each route is a taut string round every
  corner; near an obstacle `smooth_way` and the straight charge switch off and the walker
  traces the contour cell by cell.
- **One path:** a raid rises at one edge spot (`raid_bearing`, `raid_from_by`), is one
  `Muster`, follows one field (`dead_far`, to the hall's door) and halts where that way meets
  the halt line. Nothing is random but the side.
- **Buildings:** no health shown. `Building.progress` is health in fact (giants and
  gate-battering lower it; nothing mends it). Skeletons only set alight (24 h to burn down).
  Nothing can harm the hall; the game ends when nobody is left alive (`score.rs`
  `keep_score`). Hounds and crows already harm no building.
- **Bones:** `Game::foes` lie for ever until mass grave diggers cart them off
  (`npc.rs` `mass_bury`); no fading, no cap.

## The owner's rulings (2026-11-29)

1. **The hall falls, the town falls.** At least 2 game hours (600 ticks: 30 s at x1) however
   many tear at it, 4 hours while soldiers stand by it. Nobody left alive still ends it.
2. **Skeletons tear down and set alight**, both.
3. **The mass grave goes.** Bones fade after 24 game hours; the ground stays dark.
4. **One way per wave; split over several ways only from 200 strong. In the same valley the
   wave is spread over the paths that are close, from wave 4.**
5. **Small paths are not used every wave:** a small path used then rests 2 to 4 waves.

## What I think makes them beasts (asked for)

Ranked by what it does for the look against what it costs:

1. **Pressure at the wall.** Water piles up against a dam and spills sideways. Today each
   walker goes straight at its nearest stretch and stops; nothing pushes the mass along the
   face (horde-plan 4.3's crowding was never built). This is the one thing that reads as a
   tide. Phase F.
2. **Ragged, not drilled.** Ranks 8 px by 7 px on a ruler read as an army. Jitter every
   place, let the line sway while it waits, and at the horn give each clump its own lag and
   pace so the front is lumpy; on average they still arrive together. Phase F.
3. **They lunge at what is near.** A knot peels off to swarm a farmhouse while the rest flow
   past (the 50 px pull, at most ten on a building). Phase B.
4. **Tearing with their hands.** Health going down under a swarm and the building falling in
   half an hour is beast work. Phase B.
5. **The same runs every time.** Routes that follow the land only and never react to what is
   built: the player learns the runs and builds kill zones on them. Phase R1b.
6. **Nobody tidies up.** Bones before the wall, black ground for days. Phase C.
7. **A roar** that grows with the number charging: only if a sound we may use exists. Not
   planned here.

**Not recommended:**
- **A navigation mesh per army type.** The 4 px cost grid with flow fields already is the
  army's map; a mesh is a second system to keep true. One army grid serves every kind.
- **Rock margins shut** (the tester's "not walkable"). Dear instead: shut margins close
  narrow passes and leave a walker pushed into one with no way out.
- **A field of its own per attack path.** Reviewed and dropped: near the town the tide takes
  every walker over, holding a band to its own field means changes at about nine places
  where the dead have stood stuck before, about 100 MB of working memory a field on the
  large map, and a back way round the town is "going round", which the owner ruled out
  (horde-plan section 9). Packs that lean (R3) give the look on the one field.

## Phases (one pull request each: tests, scenario pictures, documents; merged when green)

### R1. Clear of rock and shore

- `src/sim/nav.rs`: rock and a house look alike to the grid today (shut, unmarked), so
  `scan_cell` gets a mark for natural hard ground (rock, water); `Nav` keeps a clearance
  layer (cells to natural hard ground), filled in `rebuild` and patched in `refresh` /
  `rebuild_rect` (a bridge changes it). `dead_cost` adds a surcharge to open and wade cells:
  beside rock 120 / 60 / 30 for 1 / 2 / 3 cells (the tester's 10 px), a bank 60 (his 5 px).
  Bridge decks exempt (or the raid leaves the bridge to wade). No cost may equal 240 or 254:
  the tide tells walls by those values. `COST_WADE` stays (soldiers share it; wading already
  costs 56 against 20).
- `src/sim/dead.rs`: the lane push (`keeps_rank`) and the halt's room (`room_before`) stop at
  the margin, so a column narrows in a tight place.
- Constants in `src/config.rs`: `CLEAR_ROCK`, `CLEAR_BANK`.
- Honest limit: a column is 108 to 127 px broad; 12 px of clearance moves its middle, the
  flanks still meet rock in narrow ground (their cells now lead away from it).
- Tests: `nav.rs` unit tests (costs at 1 to 4 cells from rock; none beside a house or wall;
  a deck stays 20; a gap two cells wide is still reached); `tests/pathing.rs` - a raid round
  a lake and through a ridge keeps a median 12 px off hard ground (today's figure measured
  first); `tests/raid_march.rs`, `tests/dead_stuck.rs`, `tests/tide.rs` green.
- Pictures: `raidmap` on the owner's save, before and after. Measure: `Nav::new` on the
  16,384 px map, `dead_costs()` (on the sim thread: about 10 ms today), a tick with 300 /
  1,000 / 3,000 dead.

### R1b. The far way blind to what is built (my choice: the tester's "without walls in mind")

**Not built, on a closer look (2026-11-29).** The far way is blind to walls already wherever a
raid marches by it: the tide's window is the box round every building within 4,096 px of the
hall, walls among them, and 600 px more (`Game::tide_ask`), and inside it the tide leads
(`way_at`), not `dead_far`. Outside it there are no walls to bend the way. Making walls
cheap in `dead_far` would change one thing only - how the dead go on between two rings of
wall, where they follow `dead_far` to the inner one's gatehouse today: they would walk into
the inner wall instead, hounds and the bloated left standing before it. A risk for no gain
in what the tester asked for: the runs outside the town follow the land alone as it is. As
planned it read:

- `Nav::dead_costs` only: wall, gate and moat cells cost as open ground. The tide near the
  town (`dead_costs_in`) stays as tuned. Small in effect (a wall bends the far way only
  toward gaps within about 100 px today) but it makes the runs fixed.
- Test: the far way beyond the tide's window is the same before and after a wall with a gap
  150 px aside. `draw_dead_route`'s note corrected.

### R2. A wave of several bodies, one horn; several ways from 200 strong

- `dead.rs`: `Muster` gets `wave` and `part` (zero in an old save: alone and whole;
  `Muster.raid` is no wave number, a hand-spawned wave reuses it). `RaidMix::split` by
  largest remainder. `raise_dead` raises each body with `raise_wave` at its own edge spot;
  the horn sounds once.
- **One horn:** `keep_musters` decides per wave - every body gathered (four fifths and its
  giants each), or a body shot down a tenth, or the time out (1,500 ticks once all have
  halted, 3,000 at the most: a body the player watches walks where an unseen one hops, and
  comes late). Each walker's start is timed against the slowest of the whole wave. (Later
  that day, with the raid at its slowest's pace after the horn - horde-plan.md, section 12 -
  each *body* sets off as one, timed against the body with the longest walk.)
- **Ways:** under 200 strong, one way, as today (east for the first two, then south or
  north). From 200 two ways, from 600 three, from 2,000 four at the most, at least 600 px
  apart. A way's share is its size times a roll 0 to 4 (`hash01(seed, wave, salt)`), tiny
  shares folded into the largest. On a walled map the ways are its mouths with their widths
  (`Way.half`, kept by the generator from now on); on open land every side counts alike.
- **Small ways rest:** a way under a fifth of the whole, used by a wave, is left out of the
  next 2 to 4 waves (`Game::path_rests`, saved, empty in an old save).
- `next_wave_spots`, the war map's skulls, the war panel's line and the route drawn name
  every way; `raid_from` stays the largest body's spot.
- Tests (`tests/sim.rs`): a wave of 150 rises at one spot, one of 300 at two, 600 px apart,
  the same on two runs; shares follow the dice; a small way rests at least two waves; all
  bodies of a wave storm on one tick and reach the wall within 300 ticks of one another; an
  old save's muster storms alone. Scenario: `wave`, `raidmap`.

### R3. Packs that lean: the close paths of one valley (from wave 4)

- Each way's body is dealt into packs (bodies of the same way: about one to every 40, six
  at the most). A pack gets a lean, drawn by the wave's dice: a fixed point along the halt
  line's open ground, 24 px and more from the next pack's (the tester's 20 to 30 px). The
  machinery is there: `keep_musters` works out an `aside` every 64 ticks and `keeps_rank`
  pushes toward it; the lean only changes what `aside` aims at. The packs share the trunk
  and part over the last 1,200 px, to other stretches of the wall each wave. A lean not
  closed on in 600 ticks is given up (a shore in the way).
- This is what horde-plan section 11 lists as not done: "bodies that go for stretches of
  their own". It places a pack; it seeks no wall.
- Tests (`tests/raid_march.rs`): 99 dead in wave 4 stand as bunches 250 px apart at the horn
  and all come to the wall; between rock 400 px apart none is stuck; before an open town a
  leaning pack does not circle; two waves take different stretches.

### R4. Only if play asks: ways read off the far field

Trace every edge spot down `dead_far` to the halt's reach and cluster the arrivals: true
sizes for every way on open land too, and sides that funnel through one gap counted as one.
No new fields.

### B. Health, tearing down, the hall

- Health is `Building.progress` out of `build_work()` (no new saved field).
- `dead.rs` `step_skeleton`: a skeleton or an armoured one beside a finished building strikes
  it (`batter(b, SKELETON_BLOW)`: 32 blows, so ten of them 38 game minutes) **and** sets it
  alight. Towers, ballistas, garrisons and militia halls take a quarter of that blow (my
  choice). Stone walls are climbed and gates battered, as today. Hounds, crows,
  necromancers: nothing, as today, now pinned by a test.
- Giants: one blow fells any building that is not a wall, gate, tower, ballista, garrison,
  militia hall or the hall; those keep the eight blows.
- **The pull:** a walker within 50 px of a building it can harm, with fewer than ten on it
  already (twenty on the hall), turns to it; looked for every 10 ticks by the buildings'
  squares (`src/sim/squares.rs`). The rest go on.
- **The hall** can be struck, not burnt. It loses at most 1/600 of its health a tick, 1/1200
  while a soldier is within 96 px (my figure). At nought `Game::over` is set
  (`score.rs`); the page (`src/ui/menu.rs` `Board`) says THE TOWN HALL FELL. The hall is not
  pulled down (`pull_down` refuses it): it stands as a wreck.
- Fire: `BURN_TICKS` 7,200 to 4,200 (14 game hours).
- Mending (my choice): a damaged building with people of its own mends a quarter of its
  health a day while none of the dead are within 64 px. One smashed is marked out again as
  one burnt down is (`rebuilds`; today only burnt ones are).
- `src/ui/card.rs`: a HEALTH bar on every building's card (`Row::Bar`), and on the hover
  card (`Card::glance`) while it is damaged.
- What cannot be harmed today besides the hall (armory, bridge, well, fire pit, rampart)
  stays so.
- Tests (`tests/sim.rs`): ten skeletons fell a house within the hour; a giant fells a house
  in one blow and a tower in eight; the hall holds 600 ticks, 1,200 with a soldier by it; the
  town falls with its hall; a damaged house mends; a smashed one is marked out again; hounds
  and crows harm nothing. Changed: `the_dead_come_and_houses_burn`, the giants' tests.
- **This shortens games.** Wave sizes and the first wave are the owner's to play after it.

### C. Bones fade, the ground blackens, the mass grave goes

- `src/sim/remember.rs`: a fallen enemy's `Body` carries its tick; `foes` older than
  `DAY_TICKS` are dropped (every 60 ticks). Necromancers raise them meanwhile, as now.
- Where one fell the ground is stained: `Game::stains`, one to a 16 px square (a kill zone is
  bounded by its ground, not its dead), fading over 8 days (my figure), drawn in
  `src/render/life.rs` `clutter_pass` as scorch and ruins are (a dark blend, never on a
  building). Render only: no world layer, no nav, no saved chunks.
- `Kind::MassGrave` removed with its diggers (`mass_bury`, `pit_cart`), its founding
  (`settle.rs`), menu entry, card line, icon, constants and three tests (38 mentions in 11
  files). A save's mass graves are pulled down by the loader (`Game::after_load`), as any
  kind gone.
- Tests: bones gone after a day, the stain after eight; a save with a mass grave loads.

### F. The feel: ragged ranks, pressure along the wall

- Places jittered and swaying at the halt; at the horn each group of files its own lag (0 to
  40 ticks) and pace (a tenth either way).
- At a wall's face a walker with the press behind it and no room ahead is pushed along the
  face, away from the thickest.
- Pictures and a clip (`assault`); the arrival figures of `tests/tide.rs` moved only as far
  as measured.

### Order

R1, R2, R3, then B, C, F (R1b dropped). R4 only if wanted after play. Each phase stands alone and is
merged before the next starts.

## My choices where you have not ruled (say if wrong)

- (The far way ignoring walls, gates and moats, R1b: dropped, see there.)
- A valley map keeps its one way in (east); its packs spread across the floor (R3).
- Ways at 200 / 600 / 2,000 strong: two / three / four.
- A small way: under a fifth of the whole.
- Works and soldiers' buildings four times as tough under skeletons' hands.
- Mending by a building's own people, no goods; soldiers "by the hall" within 96 px; stains
  8 days; ten on a building, twenty on the hall.

## Documents

This file (linked from `dokumentation/README.md` and horde-plan.md). Each phase updates `gameplay.md`, `military.md`,
`architecture.md` and `running.md` (scenarios, the test list) in its own commit, and corrects
what is out of date already (gameplay.md: bones "gone after four days"; walls-plan.md: burnt
walls).

## Critical files

`src/sim/nav.rs`, `src/sim/dead.rs`, `src/sim/tide.rs`, `src/sim/mod.rs`, `src/config.rs`,
`src/sim/building.rs`, `src/sim/score.rs`, `src/sim/remember.rs`, `src/sim/npc.rs`,
`src/sim/settle.rs`, `src/render/life.rs`, `src/ui/card.rs`, `src/ui/menu.rs`, `src/ui.rs`,
`src/world.rs`, `src/headless.rs`, `tests/sim.rs`, `tests/raid_march.rs`, `tests/pathing.rs`.

## Verification

- `cargo test --release` green after every phase; the browser build
  (`cargo build --release --target wasm32-unknown-unknown`) too.
- The stuck check (`tests/dead_stuck.rs`) on seeds 1 to 8 of each layout in R1, R2 and R3:
  the dead standing for good is the first risk of every routing change.
- Pictures read before each merge: `--headless --scenario raidmap` (the owner's save),
  `assault`, `wave`; for B and C the `ui` scenario's cards and a `life` snapshot.
- Measured and written into the documents: a tick's cost with 300 / 1,000 / 3,000 dead before
  and after each routing phase; save size with stains.

Not verified when the plan was written: the timings quoted (2.2 s a map-wide field, 10 ms
for `dead_costs`) are the code's and documents' own figures; nothing was built or run for it.
